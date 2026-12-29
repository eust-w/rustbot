//! Generated from `bot/modules/answers.py` by tools/py2rs.py.
//!
//! Answers everyday requests from the knowledge base (bot/knowledge).
//!
//! This is the one module that turns a line into a knowledge answer. It reads the shared
//! reading in memory["understood"] rather than its own keywords, asks the maths domain for a
//! computed answer when the line is a calculation, then asks bot.knowledge.lookup for the
//! entry the line is really about. It stays out of the way (returns None) when nothing fits
//! well: a wrong answer is worse than letting another module, or an honest "I don't know",
//! take the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 431;
const K: u32 = 66277;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 32440;
    pub const G_difflib: u32 = 32441;
    pub const G_re: u32 = 32442;
    pub const G_string: u32 = 32443;
    pub const G_mem: u32 = 32444;
    pub const G_NEGATORS: u32 = 32445;
    pub const G_goodnews: u32 = 32446;
    pub const G_lead: u32 = 32447;
    pub const G_pick: u32 = 32448;
    pub const G_with_name: u32 = 32449;
    pub const G_shapes: u32 = 32450;
    pub const G_amends_to: u32 = 32451;
    pub const G_trouble_reading: u32 = 32452;
    pub const G_by_topic: u32 = 32453;
    pub const G_cooking: u32 = 32454;
    pub const G_dishes: u32 = 32455;
    pub const G_entertainment: u32 = 32456;
    pub const G_all_entries: u32 = 32457;
    pub const G_freshness: u32 = 32458;
    pub const G_home: u32 = 32459;
    pub const G_meat_in_a_card: u32 = 32460;
    pub const G_pets: u32 = 32461;
    pub const G_shopping: u32 = 32462;
    pub const G_topics: u32 = 32463;
    pub const G_work: u32 = 32464;
    pub const G_EXPLAIN_FILLER: u32 = 32465;
    pub const G_EXPLAIN_LEADS: u32 = 32466;
    pub const G_about_the_chat: u32 = 32467;
    pub const G_about_the_topic: u32 = 32468;
    pub const G_find: u32 = 32469;
    pub const G_leans_on_a_subject: u32 = 32470;
    pub const G_names_its_own_subject: u32 = 32471;
    pub const G_names_nothing_of_its_own: u32 = 32472;
    pub const G_lookup_entry: u32 = 32473;
    pub const G_ack: u32 = 32474;
    pub const G_deadline: u32 = 32475;
    pub const G_healing: u32 = 32476;
    pub const G_named: u32 = 32477;
    pub const G_length: u32 = 32478;
    pub const G_onset: u32 = 32479;
    pub const G_prefer: u32 = 32480;
    pub const G_repeat: u32 = 32481;
    pub const G_taste: u32 = 32482;
    pub const G_when: u32 = 32483;
    pub const G_a_wish: u32 = 32484;
    pub const G_matters: u32 = 32485;
    pub const G_memory_topics: u32 = 32486;
    pub const G_solve: u32 = 32487;
    pub const G_ANSWERING_A_QUOTED_ASK: u32 = 32488;
    pub const G_SUMMONS_WHO: u32 = 32489;
    pub const G_a_year_of_birth: u32 = 32490;
    pub const G_baking: u32 = 32491;
    pub const G_doing_it: u32 = 32492;
    pub const G_trips: u32 = 32493;
    pub const G_outfit: u32 = 32494;
    pub const G_followup_reading: u32 = 32495;
    pub const G_keywords: u32 = 32496;
    pub const G_recall: u32 = 32497;
    pub const G_remember_answer: u32 = 32498;
    pub const G_resize: u32 = 32499;
    pub const G_same_as_before: u32 = 32500;
    pub const G_the_ask_about_the_thing_it_points_at: u32 = 32501;
    pub const G_stuck_line: u32 = 32502;
    pub const G_same_again: u32 = 32503;
    pub const G_NOTHING_MORE: u32 = 32504;
    pub const G_AGAIN_HELP: u32 = 32505;
    pub const G_DETAIL_AGAIN: u32 = 32506;
    pub const G_SAME_ADVICE: u32 = 32507;
    pub const G_said_topic: u32 = 32508;
    pub const G_AMOUNT: u32 = 32509;
    pub const G_ASK_ONLY: u32 = 32510;
    pub const G_already_said: u32 = 32511;
    pub const G_pairing: u32 = 32512;
    pub const G_stem: u32 = 32513;
    pub const G_kinds: u32 = 32514;
    pub const G_VAGUE: u32 = 32515;
    pub const G_the_topic: u32 = 32516;
    pub const G_is_follow_up: u32 = 32517;
    pub const G_tried: u32 = 32518;
    pub const G_more: u32 = 32519;
    pub const G_returned: u32 = 32520;
    pub const G_went_back: u32 = 32521;
    pub const G_limit: u32 = 32522;
    pub const G_whereabout: u32 = 32523;
    pub const G_a_price: u32 = 32524;
    pub const G_a_detail_of_the_thing_we_hold: u32 = 32525;
    pub const G_answers_about_another_creature: u32 = 32526;
    pub const G_swap: u32 = 32527;
    pub const G_the_animal_the_subject_is: u32 = 32528;
    pub const G_the_thing_a_detail_belongs_to: u32 = 32529;
    pub const G_CAUSE: u32 = 32530;
    pub const G_RATE: u32 = 32531;
    pub const G_SIGNALS: u32 = 32532;
    pub const G_asks_a_part: u32 = 32533;
    pub const G_flat: u32 = 32534;
    pub const G_asked_kind: u32 = 32535;
    pub const G_narrow: u32 = 32536;
    pub const G_the_outcome_asked: u32 = 32537;
    pub const G_the_part_asked: u32 = 32538;
    pub const G_words_of: u32 = 32539;
    pub const G_understand: u32 = 32540;
    pub const G_PRIORITY: u32 = 32541;
    pub const G_GENERIC_KEEPING: u32 = 32542;
    pub const G_ANSWERS: u32 = 32543;
    pub const G_REFERRING: u32 = 32544;
    pub const G_ABOUT_YOU: u32 = 32545;
    pub const G__the_new_part: u32 = 32546;
    pub const G__BARE_VERDICT: u32 = 32547;
    pub const G__without_the_verdict: u32 = 32548;
    pub const G__CARD_OPENINGS: u32 = 32549;
    pub const G__card_openings: u32 = 32550;
    pub const G__without_a_lead: u32 = 32551;
    pub const G__opening: u32 = 32552;
    pub const G__most_of_it_said: u32 = 32553;
    pub const G__said_before: u32 = 32554;
    pub const G_AGAIN: u32 = 32555;
    pub const G_WORD: u32 = 32556;
    pub const G_NOT_A_DETAIL: u32 = 32557;
    pub const G_BACK_POINTS: u32 = 32558;
    pub const G_ASK_VERB: u32 = 32559;
    pub const G_DETERMINER_BEFORE_DETAIL: u32 = 32560;
    pub const G_DETERMINERS: u32 = 32561;
    pub const G_STOP_BEFORE_A_PART: u32 = 32562;
    pub const G_SENTENCE: u32 = 32563;
    pub const G_PRAISE_WORD: u32 = 32564;
    pub const G_NOTHING_WORD: u32 = 32565;
    pub const G_SUBJECT_WORD: u32 = 32566;
    pub const G_FILLER_WORD: u32 = 32567;
    pub const G_A_QUALITY_WORD: u32 = 32568;
    pub const G_A_PLACE_IN_IT: u32 = 32569;
    pub const G_A_JOINING_WORD: u32 = 32570;
    pub const G_A_PLEA_FOR_TIPS: u32 = 32571;
    pub const G_NOT_IN_A_NAME: u32 = 32572;
    pub const G__in_short: u32 = 32573;
    pub const G__same_as_the_last_answer: u32 = 32574;
    pub const G_PICKED: u32 = 32575;
    pub const G__the_same_answer_in_other_words: u32 = 32576;
    pub const G__flat: u32 = 32577;
    pub const G_A_SENTENCE_BREAK: u32 = 32578;
    pub const G_A_CLAUSE_FINE: u32 = 32579;
    pub const G_A_CLAUSE_BREAK: u32 = 32580;
    pub const G_A_OPENS_A_CLAUSE: u32 = 32581;
    pub const G_A_SAYS_NOTHING: u32 = 32582;
    pub const G_A_SAYS_SOMETHING: u32 = 32583;
    pub const G__says_something: u32 = 32584;
    pub const G__the_part_in_the_answer: u32 = 32585;
    pub const G__names_it: u32 = 32586;
    pub const G_SAID_ABOVE: u32 = 32587;
    pub const G_NOTHING_SEPARATE: u32 = 32588;
    pub const G_ASKS_ABOUT_HOW_IT_TURNED_OUT: u32 = 32589;
    pub const G__a_part_named_in_the_line: u32 = 32590;
    pub const G__short_form_of_the_last: u32 = 32591;
    pub const G__answer_said: u32 = 32592;
    pub const G_BARE: u32 = 32593;
    pub const G__carries: u32 = 32594;
    pub const G__the_sentence_asked: u32 = 32595;
    pub const G__the_sentence_naming: u32 = 32596;
    pub const G__repeat_short: u32 = 32597;
    pub const G_NO_FIGURE: u32 = 32598;
    pub const G_STEP_END: u32 = 32599;
    pub const G_SPOKEN: u32 = 32600;
    pub const G_TIMEISH: u32 = 32601;
    pub const G_NO_STEP: u32 = 32602;
    pub const G__JOINED_ON: u32 = 32603;
    pub const G__first_step: u32 = 32604;
    pub const G__figure_missing: u32 = 32605;
    pub const G__figures_changed: u32 = 32606;
    pub const G__same_answer: u32 = 32607;
    pub const G__asks_of_another_subject: u32 = 32608;
    pub const G__asked_again: u32 = 32609;
    pub const G__ask_verb: u32 = 32610;
    pub const G__the_outcome_owed: u32 = 32611;
    pub const G__said_before_now: u32 = 32612;
    pub const G_A_CORRECTION_WORD: u32 = 32613;
    pub const G__a_fact_about_the_person: u32 = 32614;
    pub const G__the_detail_named: u32 = 32615;
    pub const G__a_restatement_of_the_answer: u32 = 32616;
    pub const G__all_of_it_in_the_answer: u32 = 32617;
    pub const G_CLAUSE_OPENER: u32 = 32618;
    pub const G_CLAUSE_SUBJECT: u32 = 32619;
    pub const G_NUMBER_OR_OWNER: u32 = 32620;
    pub const G__the_clause_s_verb: u32 = 32621;
    pub const G__the_part_named: u32 = 32622;
    pub const G__only_a_quality_name: u32 = 32623;
    pub const G_MODIFIER_WORDS: u32 = 32624;
    pub const G__named_whole: u32 = 32625;
    pub const G_FIRST_PERSON: u32 = 32626;
    pub const G__their_own_state: u32 = 32627;
    pub const G__named_in: u32 = 32628;
    pub const G_similar: u32 = 32629;
    pub const G__entry_words: u32 = 32630;
    pub const G__what_they_typed: u32 = 32631;
    pub const G__covered: u32 = 32632;
    pub const G__a_question_about_another_thing: u32 = 32633;
    pub const G_A_SMALL_OPENER: u32 = 32634;
    pub const G__small_letter: u32 = 32635;
    pub const G__times_the_answer_was_said: u32 = 32636;
    pub const G__with_detail: u32 = 32637;
    pub const G__a_yes_no_ask: u32 = 32638;
    pub const G_MORE_ASK: u32 = 32639;
    pub const G__asks_for_more: u32 = 32640;
    pub const G__nothing_more_said_again: u32 = 32641;
    pub const G__the_detail_said_again: u32 = 32642;
    pub const G__detail_lead_in: u32 = 32643;
    pub const G__the_answer_on_screen: u32 = 32644;
    pub const G__the_part_said_again: u32 = 32645;
    pub const G__already_said: u32 = 32646;
    pub const G__the_same_sentences: u32 = 32647;
    pub const G_WHO_IS_THE_BOT: u32 = 32648;
    pub const G__asks_who_the_bot_is: u32 = 32649;
    pub const G_LENGTH_WORDS: u32 = 32650;
    pub const G__A_LENGTH: u32 = 32651;
    pub const G__A_DURATION: u32 = 32652;
    pub const G__DEFINES_THE_UNIT: u32 = 32653;
    pub const G__answers_a_length: u32 = 32654;
    pub const G__written_ask_with_an_answer: u32 = 32655;
    pub const G__the_article: u32 = 32656;
    pub const G__with_subject: u32 = 32657;
    pub const G_PROPERTY: u32 = 32658;
    pub const G__about_subject: u32 = 32659;
    pub const G_SOMETHING_FOR: u32 = 32660;
    pub const G_SOMETHING_FOR_PEOPLE: u32 = 32661;
    pub const G_SOMETHING_FOR_FILLER: u32 = 32662;
    pub const G_SOMETHING_FOR_TAIL: u32 = 32663;
    pub const G__OCCASION_WORDS: u32 = 32664;
    pub const G_SOMETHING_FOR_STATE: u32 = 32665;
    pub const G_SOMETHING_FOR_GIVEN_TO: u32 = 32666;
    pub const G__keyed_on_the_person: u32 = 32667;
    pub const G__something_for: u32 = 32668;
    pub const G_PLAN_RECALL: u32 = 32669;
    pub const G__keeps_a_plan: u32 = 32670;
    pub const G_RECALL: u32 = 32671;
    pub const G_WHEN_AM_I: u32 = 32672;
    pub const G_ASKS_MEMORY: u32 = 32673;
    pub const G__with_subject_tail: u32 = 32674;
    pub const G__subject_tails: u32 = 32675;
    pub const G_CHOOSING: u32 = 32676;
    pub const G_CHOOSING_PRONOUN: u32 = 32677;
    pub const G_PREPOSITION_OF: u32 = 32678;
    pub const G__prep: u32 = 32679;
    pub const G__verbs: u32 = 32680;
    pub const G__verb: u32 = 32681;
    pub const G_HOLDING_A_NUMBER: u32 = 32682;
    pub const G_WHEN_WORDS: u32 = 32683;
    pub const G__bare_subject: u32 = 32684;
    pub const G_MODAL: u32 = 32685;
    pub const G_MODALS: u32 = 32686;
    pub const G_MONTH: u32 = 32687;
    pub const G_TIME_WORD: u32 = 32688;
    pub const G__the_month: u32 = 32689;
    pub const G_TRIP_TOPICS: u32 = 32690;
    pub const G__a_trip: u32 = 32691;
    pub const G_FINITE: u32 = 32692;
    pub const G__a_clause: u32 = 32693;
    pub const G__choosing: u32 = 32694;
    pub const G__only_a_size_of: u32 = 32695;
    pub const G_QUALIFIER_OPEN: u32 = 32696;
    pub const G_QUALIFIER_MAX_WORDS: u32 = 32697;
    pub const G__choice_words: u32 = 32698;
    pub const G__qualifier_rewrites: u32 = 32699;
    pub const G_REFUSE_OPEN: u32 = 32700;
    pub const G_REFUSE_CHOICE: u32 = 32701;
    pub const G_REFUSE_WISH: u32 = 32702;
    pub const G_REFUSAL_ACK: u32 = 32703;
    pub const G_WEAK_ACKS: u32 = 32704;
    pub const G_CHOICE_NOUNS: u32 = 32705;
    pub const G_SAID_POLITELY: u32 = 32706;
    pub const G__a_lack_not_a_refusal: u32 = 32707;
    pub const G__refused: u32 = 32708;
    pub const G__ASKS_AFTER_A_TASTE: u32 = 32709;
    pub const G__says_it_leaves_it_out: u32 = 32710;
    pub const G__hands_back_the_refusal: u32 = 32711;
    pub const G_LACK_OPEN: u32 = 32712;
    pub const G__about_a_lack: u32 = 32713;
    pub const G__key_words: u32 = 32714;
    pub const G_OWN_THING_AT: u32 = 32715;
    pub const G_OWN_THING_SCAN: u32 = 32716;
    pub const G_POSSESSIVE: u32 = 32717;
    pub const G_PERSON_WORDS: u32 = 32718;
    pub const G__names_a_thing: u32 = 32719;
    pub const G__own_thing: u32 = 32720;
    pub const G__thing_named_in: u32 = 32721;
    pub const G__new_thing: u32 = 32722;
    pub const G__the_run_said: u32 = 32723;
    pub const G__head_thing: u32 = 32724;
    pub const G_DESCRIBING: u32 = 32725;
    pub const G__the_same_kind_of_thing: u32 = 32726;
    pub const G__reaches_another_subject: u32 = 32727;
    pub const G_DETAIL_OF: u32 = 32728;
    pub const G_ASK_OF: u32 = 32729;
    pub const G_OBJECT_PRONOUN: u32 = 32730;
    pub const G_DO_VERBS: u32 = 32731;
    pub const G_REPORT_WORDS: u32 = 32732;
    pub const G_ASK_WORDS: u32 = 32733;
    pub const G_SAID_OF_THE_THING: u32 = 32734;
    pub const G__off_the_topic: u32 = 32735;
    pub const G__from_another_domain: u32 = 32736;
    pub const G__names_a_topic_word: u32 = 32737;
    pub const G_BARE_GENERIC: u32 = 32738;
    pub const G_ASKING: u32 = 32739;
    pub const G_SPEECH: u32 = 32740;
    pub const G_TIME_WORDS: u32 = 32741;
    pub const G__topic_words: u32 = 32742;
    pub const G__lent_words: u32 = 32743;
    pub const G__same_word: u32 = 32744;
    pub const G__writes_its_own_reply: u32 = 32745;
    pub const G_ASKING_VERBS: u32 = 32746;
    pub const G__leans_on: u32 = 32747;
    pub const G__is_about: u32 = 32748;
    pub const G_PLACE_WORDS: u32 = 32749;
    pub const G_SUM_TABLE: u32 = 32750;
    pub const G_FEELINGS: u32 = 32751;
    pub const G_PROPERTY_WORDS: u32 = 32752;
    pub const G__only_a_property: u32 = 32753;
    pub const G_PROPERTY_WORD_THAT_NAMES_A_THING: u32 = 32754;
    pub const G__a_property_word_names_a_thing: u32 = 32755;
    pub const G_MONEY_ASK: u32 = 32756;
    pub const G__a_money_question: u32 = 32757;
    pub const G__remember_answer: u32 = 32758;
    pub const G__last_answer: u32 = 32759;
    pub const G__asks_part: u32 = 32760;
    pub const G_YES_NO_ABOUT_A_THING: u32 = 32761;
    pub const G_ASKING_FRESH: u32 = 32762;
    pub const G_OPTION_TIMING: u32 = 32763;
    pub const G_DIGIT_OR_SPAN: u32 = 32764;
    pub const G_DEPENDENT_SENTENCE: u32 = 32765;
    pub const G_ABOUT_THE_ANSWER: u32 = 32766;
    pub const G__the_sentence_about: u32 = 32767;
    pub const G_WHO_TO_CALL: u32 = 32768;
    pub const G_A_TRADE: u32 = 32769;
    pub const G_CONDITIONS_THE_LINE: u32 = 32770;
    pub const G_OPENING_CONNECTIVE: u32 = 32771;
    pub const G_SAYS_TO_GET_SOMEBODY: u32 = 32772;
    pub const G_SOMEONE_TO_GET: u32 = 32773;
    pub const G_STOCK_ACKNOWLEDGEMENT: u32 = 32774;
    pub const G_ACK_MODULES: u32 = 32775;
    pub const G_MOST_ACKS: u32 = 32776;
    pub const G_MOST_WORDS_OF_AN_ACK: u32 = 32777;
    pub const G__a_stock_acknowledgement: u32 = 32778;
    pub const G__the_person_to_call: u32 = 32779;
    pub const G_CLAUSE_BREAK: u32 = 32780;
    pub const G_LONG_SENTENCE_WORDS: u32 = 32781;
    pub const G__the_clause_that_says_who: u32 = 32782;
    pub const G_WHO_ASK_WORDS: u32 = 32783;
    pub const G_CHOICE_ASK: u32 = 32784;
    pub const G_CHOICE_CONTEXT: u32 = 32785;
    pub const G_A_SPEC: u32 = 32786;
    pub const G_CHOICE_TAIL: u32 = 32787;
    pub const G_CHOICE_CUT: u32 = 32788;
    pub const G_CHOICE_SHORTEST: u32 = 32789;
    pub const G__the_clause_that_picks: u32 = 32790;
    pub const G_CHOICE_FIGURE: u32 = 32791;
    pub const G_CHOICE_LIST_HEAD: u32 = 32792;
    pub const G_CHOICE_ITEM: u32 = 32793;
    pub const G_CHOICE_LEAD_VERB: u32 = 32794;
    pub const G_CHOICE_CONDITION: u32 = 32795;
    pub const G_CHOICE_COST: u32 = 32796;
    pub const G_CHOICE_PRICE_OPENS: u32 = 32797;
    pub const G_CHOICE_PRICE_ONLY: u32 = 32798;
    pub const G__a_list_of_things: u32 = 32799;
    pub const G__the_thing_that_picks: u32 = 32800;
    pub const G_CHOICE_NOT_A_THING: u32 = 32801;
    pub const G__a_price_and_nothing_else: u32 = 32802;
    pub const G__the_composer_has_options: u32 = 32803;
    pub const G__AN_ALTERNATIVE: u32 = 32804;
    pub const G__NOT_AN_OPTION: u32 = 32805;
    pub const G__the_option_that_decides: u32 = 32806;
    pub const G__the_answer_to_a_choice_behind: u32 = 32807;
    pub const G__the_one_to_pick: u32 = 32808;
    pub const G__DISH_TIME: u32 = 32809;
    pub const G__WORD_NUMBER: u32 = 32810;
    pub const G__A_WHOLE_TIME: u32 = 32811;
    pub const G__A_BARE_TIME: u32 = 32812;
    pub const G__A_LABELLED_TIME: u32 = 32813;
    pub const G__RATE: u32 = 32814;
    pub const G__TIME_TAIL: u32 = 32815;
    pub const G__HOW_LONG_ONLY: u32 = 32816;
    pub const G__one_total: u32 = 32817;
    pub const G__the_dish_time: u32 = 32818;
    pub const G_CORRECTION_FRAME: u32 = 32819;
    pub const G_A_BARE_FIGURE: u32 = 32820;
    pub const G_A_UNIT: u32 = 32821;
    pub const G_UNIT_WORDS: u32 = 32822;
    pub const G__the_unit_last_said: u32 = 32823;
    pub const G__the_figure_they_meant: u32 = 32824;
    pub const G__amount_asked: u32 = 32825;
    pub const G_SIZE_REPLACED: u32 = 32826;
    pub const G__the_amount_they_named_again: u32 = 32827;
    pub const G_MACHINE_ASKING: u32 = 32828;
    pub const G__the_machine_follow_up: u32 = 32829;
    pub const G_WHEN_OF_THE_DAY: u32 = 32830;
    pub const G__part_asked: u32 = 32831;
    pub const G_PROPORTION: u32 = 32832;
    pub const G_MEASURE: u32 = 32833;
    pub const G__AMOUNT_BEFORE: u32 = 32834;
    pub const G__PROPORTION_PHRASE: u32 = 32835;
    pub const G__amount_for_the_name: u32 = 32836;
    pub const G_CLAUSE_SEAM: u32 = 32837;
    pub const G_KIND_SAID: u32 = 32838;
    pub const G_JOINING_WORD: u32 = 32839;
    pub const G__sentence_naming_the_part: u32 = 32840;
    pub const G_COUNTS_THE_CAUSES: u32 = 32841;
    pub const G_NAMES_NO_CAUSE: u32 = 32842;
    pub const G__names_no_cause: u32 = 32843;
    pub const G__cause_part: u32 = 32844;
    pub const G__reason_again: u32 = 32845;
    pub const G_ASKS_A_MEASURE: u32 = 32846;
    pub const G_A_MEASURE: u32 = 32847;
    pub const G_A_LEAD_TIME: u32 = 32848;
    pub const G_ASKS_A_SPAN: u32 = 32849;
    pub const G_WHEN_IS_A_CONDITION: u32 = 32850;
    pub const G_A_WARNING: u32 = 32851;
    pub const G__asked_figure: u32 = 32852;
    pub const G__the_figure: u32 = 32853;
    pub const G__sentence_with: u32 = 32854;
    pub const G__part_not_repeated: u32 = 32855;
    pub const G_GENERIC_ASK: u32 = 32856;
    pub const G_WHERE_WORDS: u32 = 32857;
    pub const G_NOT_NEW: u32 = 32858;
    pub const G__names_a_property: u32 = 32859;
    pub const G_BARE_ASK: u32 = 32860;
    pub const G__with_bare_subject: u32 = 32861;
    pub const G__the_things_to_try: u32 = 32862;
    pub const G__the_answer_from_thing: u32 = 32863;
    pub const G__with_the_thing: u32 = 32864;
    pub const G__care_holds: u32 = 32865;
    pub const G__named_by: u32 = 32866;
    pub const G__the_answer_was_about_the_subject: u32 = 32867;
    pub const G_ADDING_TO_THE_SUBJECT: u32 = 32868;
    pub const G_A_MEASURE_OF_THE_SUBJECT: u32 = 32869;
    pub const G_GENERIC: u32 = 32870;
    pub const G__HOURS_AND_MINUTES: u32 = 32871;
    pub const G__minutes_in: u32 = 32872;
    pub const G__a_figure_apart: u32 = 32873;
    pub const G__only_a_figure: u32 = 32874;
    pub const G_FIGURE: u32 = 32875;
    pub const G__figures: u32 = 32876;
    pub const G__NAME_WORDS: u32 = 32877;
    pub const G__NAME_DOMAINS: u32 = 32878;
    pub const G_FEW_ENTRIES: u32 = 32879;
    pub const G_WHEN_NOT_A_THING: u32 = 32880;
    pub const G__name_words: u32 = 32881;
    pub const G__filler: u32 = 32882;
    pub const G__left_out: u32 = 32883;
    pub const G__keyed_on_the_line: u32 = 32884;
    pub const G__shares_a_word: u32 = 32885;
    pub const G_FIGURE_ASKS: u32 = 32886;
    pub const G__answers_the_figure: u32 = 32887;
    pub const G_SAY_IT: u32 = 32888;
    pub const G__asks_how_to_say_it: u32 = 32889;
    pub const G__in_the_subjects_field: u32 = 32890;
    pub const G__ASKING_ONLY: u32 = 32891;
    pub const G__own_thing_words: u32 = 32892;
    pub const G__about_the_talk: u32 = 32893;
    pub const G__agrees_with_its_own_field: u32 = 32894;
    pub const G__the_field_on_the_screen: u32 = 32895;
    pub const G__last_turn_answered_from_the_field: u32 = 32896;
    pub const G__says_a_subject_phrase: u32 = 32897;
    pub const G_OPENS_WITH_AN_AUXILIARY: u32 = 32898;
    pub const G_NAMING: u32 = 32899;
    pub const G__names_the_entry: u32 = 32900;
    pub const G_DEFINITION_WORD_AT: u32 = 32901;
    pub const G__a_definition_of_the_entry: u32 = 32902;
    pub const G_HANDOVER_FILLER: u32 = 32903;
    pub const G__says_the_ask_whole: u32 = 32904;
    pub const G__a_why_line_that_names: u32 = 32905;
    pub const G__names_the_thing_apart_from_the_talk: u32 = 32906;
    pub const G_CHOICE_KINDS: u32 = 32907;
    pub const G__a_choice_with_one_thing_left_out: u32 = 32908;
    pub const G_THING_AFTER: u32 = 32909;
    pub const G_AFTER_A_PLACE: u32 = 32910;
    pub const G_NO_THING_NAMED: u32 = 32911;
    pub const G__AUXILIARY: u32 = 32912;
    pub const G__ADJECTIVE_ENDINGS: u32 = 32913;
    pub const G_ASKS_A_QUANTITY: u32 = 32914;
    pub const G__describes_the_thing: u32 = 32915;
    pub const G_DESCRIBES_ONE: u32 = 32916;
    pub const G__said_in_the_talk: u32 = 32917;
    pub const G__already_in_the_talk: u32 = 32918;
    pub const G__names_its_own_thing: u32 = 32919;
    pub const G__the_topic_rules_it_out: u32 = 32920;
    pub const G__in_context: u32 = 32921;
    pub const G__from_rewrite: u32 = 32922;
    pub const G_KEEPS: u32 = 32923;
    pub const G__NOT_THE_FRIDGE: u32 = 32924;
    pub const G_STORING: u32 = 32925;
    pub const G__asks_storing: u32 = 32926;
    pub const G__keeping_thing: u32 = 32927;
    pub const G__the_plan_keeps: u32 = 32928;
    pub const G__keeping_entry: u32 = 32929;
    pub const G__in_this_conversation: u32 = 32930;
    pub const G__in_bare_context: u32 = 32931;
    pub const G__reply_of: u32 = 32932;
    pub const G_A_FIGURE: u32 = 32933;
    pub const G_NUMBER_IN_TEXT: u32 = 32934;
    pub const G__figures_of: u32 = 32935;
    pub const G__new_figure: u32 = 32936;
    pub const G__adds_a_figure: u32 = 32937;
    pub const G_A_PUT_RIGHT: u32 = 32938;
    pub const G__a_figure_put_right: u32 = 32939;
    pub const G__without_the_figures: u32 = 32940;
    pub const G__the_entry_asked_again: u32 = 32941;
    pub const G__the_part_a_longer_variant_adds: u32 = 32942;
    pub const G__payload: u32 = 32943;
    pub const G__the_sentence_owed: u32 = 32944;
    pub const G_STAND_IN_WORDS: u32 = 32945;
    pub const G_STAND_IN_PHRASES: u32 = 32946;
    pub const G_STAND_IN_TARGET: u32 = 32947;
    pub const G__wants_a_stand_in: u32 = 32948;
    pub const G__a_swap_row: u32 = 32949;
    pub const G_PRICE_LIMIT: u32 = 32950;
    pub const G_PRICE_NOT_OVER: u32 = 32951;
    pub const G_PRICE_BARE: u32 = 32952;
    pub const G_PRICE_OVER: u32 = 32953;
    pub const G_PRICE_WORDS: u32 = 32954;
    pub const G_CHEAPER: u32 = 32955;
    pub const G_LIMIT_SHAPE: u32 = 32956;
    pub const G_LIMIT_ONLY: u32 = 32957;
    pub const G_INTEREST_ALIASES: u32 = 32958;
    pub const G__price_limit: u32 = 32959;
    pub const G_GIFT_WORD: u32 = 32960;
    pub const G__only_a_limit: u32 = 32961;
    pub const G__a_gift_entry: u32 = 32962;
    pub const G__a_gift_just_answered: u32 = 32963;
    pub const G__asks_what_to_give: u32 = 32964;
    pub const G__the_interests: u32 = 32965;
    pub const G__the_entry_reply: u32 = 32966;
    pub const G__the_present_with_a_price: u32 = 32967;
    pub const G__HOW_TO_SHAPES: u32 = 32968;
    pub const G_HOW_TO: u32 = 32969;
    pub const G_MONEY_SAID: u32 = 32970;
    pub const G_PRICE_FILLER: u32 = 32971;
    pub const G_PRICE_VERBS: u32 = 32972;
    pub const G__asks_a_price: u32 = 32973;
    pub const G__names_what_it_wants_priced: u32 = 32974;
    pub const G_SAME_WHERE: u32 = 32975;
    pub const G_LEAD_PREPOSITION: u32 = 32976;
    pub const G_MOST_SAME: u32 = 32977;
    pub const G_DETERMINER: u32 = 32978;
    pub const G_NOT_A_THING: u32 = 32979;
    pub const G_ONLY_THE_ASK: u32 = 32980;
    pub const G_CLAUSE_START: u32 = 32981;
    pub const G_SAME_PLAIN: u32 = 32982;
    pub const G__same_where_they_asked: u32 = 32983;
    pub const G__mid_sentence: u32 = 32984;
    pub const G_ROOMS: u32 = 32985;
    pub const G_NAMED_PLACES: u32 = 32986;
    pub const G__holds_where_they_asked: u32 = 32987;
    pub const G__the_method_in: u32 = 32988;
    pub const G__room_they_asked_about: u32 = 32989;
    pub const G__a_place_of_the_same_kind: u32 = 32990;
    pub const G__a_place_they_asked: u32 = 32991;
    pub const G__key_terms: u32 = 32992;
    pub const G__written_for: u32 = 32993;
    pub const G__more_than_the_thing: u32 = 32994;
    pub const G__about_the_rest_of_the_question: u32 = 32995;
    pub const G__offer: u32 = 32996;
    pub const G_KEEPING_FROM_THE_ANSWER: u32 = 32997;
    pub const G__keeping_in_the_answer_before: u32 = 32998;
    pub const G_KEEPING_CLAUSE: u32 = 32999;
    pub const G_KEEPS_A_FIGURE: u32 = 33000;
    pub const G__keeping_reader: u32 = 33001;
    pub const G_DEGREES: u32 = 33002;
    pub const G_COOKED_THING: u32 = 33003;
    pub const G__cooked_thing: u32 = 33004;
    pub const G__the_plan_for: u32 = 33005;
    pub const G_COOK_VERB: u32 = 33006;
    pub const G_KEEPS_ANSWER: u32 = 33007;
    pub const G_KEEPS_ASK: u32 = 33008;
    pub const G_PRONOUN_OBJECTS: u32 = 33009;
    pub const G_REHEAT_ASK: u32 = 33010;
    pub const G_REHEAT_REPLY: u32 = 33011;
    pub const G__names_another_food: u32 = 33012;
    pub const G_KEEPING_WORD: u32 = 33013;
    pub const G__the_food_named: u32 = 33014;
    pub const G__a_cooking_ask_after_a_keeping_answer: u32 = 33015;
    pub const G__the_plan_answers_this: u32 = 33016;
    pub const G__the_plan_said_again: u32 = 33017;
    pub const G__filling_in_an_emergency: u32 = 33018;
    pub const G__usable: u32 = 33019;
    pub const G__next_usable: u32 = 33020;
    pub const G__without_names: u32 = 33021;
    pub const G_REWORD_ASKS: u32 = 33022;
    pub const G_CHECK_ASKS: u32 = 33023;
    pub const G_TONE_WORDS: u32 = 33024;
    pub const G_TONING_WORDS: u32 = 33025;
    pub const G_JOINING_WORDS: u32 = 33026;
    pub const G_TONE_DESCRIPTORS: u32 = 33027;
    pub const G__only_the_tone: u32 = 33028;
    pub const G_DEMANDS: u32 = 33029;
    pub const G__reword_ask: u32 = 33030;
    pub const G__tone_of: u32 = 33031;
    pub const G__softened: u32 = 33032;
    pub const G_CONTINUED: u32 = 33033;
    pub const G__last_rewrite: u32 = 33034;
    pub const G_HARD_TO_SAY: u32 = 33035;
    pub const G__hard_to_say: u32 = 33036;
    pub const G__rewritten: u32 = 33037;
    pub const G_THEIR_EAT: u32 = 33038;
    pub const G_COOK_WORD: u32 = 33039;
    pub const G_SAID_WORD: u32 = 33040;
    pub const G_EAT_VERB: u32 = 33041;
    pub const G_DIET_WORDS: u32 = 33042;
    pub const G_NOT_THE_THING: u32 = 33043;
    pub const G__asks_about_a_food: u32 = 33044;
    pub const G__someones_else_diet: u32 = 33045;
    pub const G__a_guest_restriction: u32 = 33046;
    pub const G_MEAT_FREE: u32 = 33047;
    pub const G__names_someone_else: u32 = 33048;
    pub const G_WRITE_OBJECT: u32 = 33049;
    pub const G__a_writing_job: u32 = 33050;
    pub const G_A_TASTE_OF_THEIRS: u32 = 33051;
    pub const G__asks_about_their_taste: u32 = 33052;
    pub const G__about_them_alone: u32 = 33053;
    pub const G_COMPLAINT: u32 = 33054;
    pub const G_HEALTH_DOMAINS: u32 = 33055;
    pub const G__HEALTH: u32 = 33056;
    pub const G__health_entries: u32 = 33057;
    pub const G__names_a_typed_word: u32 = 33058;
    pub const G_DETAIL_LINE: u32 = 33059;
    pub const G_CIRCUMSTANCE: u32 = 33060;
    pub const G__circumstances: u32 = 33061;
    pub const G_DETAIL_FRAMES: u32 = 33062;
    pub const G__detail_frame: u32 = 33063;
    pub const G__a_figure_the_answer_has: u32 = 33064;
    pub const G__a_detail_answered: u32 = 33065;
    pub const G__a_complaint_answered: u32 = 33066;
    pub const G__a_dish_was_offered: u32 = 33067;
    pub const G_observe: u32 = 33068;
    pub const G_LENGTH_SAID: u32 = 33069;
    pub const G__asks_only_the_length: u32 = 33070;
    pub const G_TAKES_AS_IT_COMES: u32 = 33071;
    pub const G_claims_instead: u32 = 33072;
    pub const G_CLAIMS_INSTEAD: u32 = 33073;
    pub const G__a_limit_on_the_plan: u32 = 33074;
    pub const G_THEIR_OWN_ASK: u32 = 33075;
    pub const G__a_bare_thanks: u32 = 33076;
    pub const G__a_judgement_of_the_figure_on_the_table: u32 = 33077;
    pub const G__AN_ANSWER: u32 = 33078;
    pub const G__the_bot_has_something_to_go_over: u32 = 33079;
    pub const G__the_line_asks_what_this_one_meant: u32 = 33080;
    pub const G_respond: u32 = 33081;
    pub const G__the_question_with_the_place_on_it: u32 = 33082;
    pub const G__TURN_ONLY: u32 = 33083;
    pub const G__of_its_own: u32 = 33084;
    pub const G__keep_the_answer: u32 = 33085;
    pub const G__the_sentence_it_names: u32 = 33086;
    pub const G__fitted_to_what_they_eat: u32 = 33087;
    pub const G__DISH_NAME_IN_TEXT: u32 = 33088;
    pub const G__the_dish_by_name: u32 = 33089;
    pub const G__the_same_answer_again: u32 = 33090;
    pub const G__the_figure_the_thing_we_are_on_holds: u32 = 33091;
    pub const G__a_length_ask_with_no_figure: u32 = 33092;
    pub const G__a_city_card_asks_which_first: u32 = 33093;
    pub const G__the_answer_in_front: u32 = 33094;
    pub const G_TAKEN_BACK_OPENER: u32 = 33095;
    pub const G_LEAD_ASK: u32 = 33096;
    pub const G_LEAD_ROWS: u32 = 33097;
    pub const G_LEAD_VERB: u32 = 33098;
    pub const G_LEAD_ANY: u32 = 33099;
    pub const G__a_lead_time: u32 = 33100;
    pub const G__the_thing_has_got_better: u32 = 33101;
    pub const G_A_CASE_ASK: u32 = 33102;
    pub const G_A_CASE_STOP: u32 = 33103;
    pub const G__a_case_of_the_answer_in_hand: u32 = 33104;
    pub const G__answer: u32 = 33105;
    pub const G__A_CLAUSE_OF_THE_ANSWER: u32 = 33106;
    pub const G__a_measure_about_the_subject: u32 = 33107;
    pub const G__A_SHORT_ANSWER: u32 = 33108;
    pub const G__the_line_already_has_its_answer: u32 = 33109;
    pub const G__A_HOW_LONG: u32 = 33110;
    pub const G__A_REPAIR: u32 = 33111;
    pub const G__names_a_repair: u32 = 33112;
    pub const G__the_entry_names: u32 = 33113;
    pub const G__the_plan_said: u32 = 33114;
    pub const G__PART_OF: u32 = 33115;
    pub const G__the_part_is_what_answers: u32 = 33116;
    pub const G__PART_OF_WORDS: u32 = 33117;
    pub const G__ATTACHED_TO_THE_LAST_TURN: u32 = 33118;
    pub const G__the_part_of_the_thing_they_named: u32 = 33119;
    pub const G__the_report_is_answered: u32 = 33120;
    pub const G_A_DEGREE: u32 = 33121;
    pub const G__the_fact_is_what_is_answered: u32 = 33122;
    pub const G__ask_a_line_of_its_own: u32 = 33123;
    pub const G__the_entry_key_words: u32 = 33124;
    pub const G__the_practice_is_answered: u32 = 33125;
    pub const G__A_YES_NO_ASK: u32 = 33126;
    pub const G_MOAN_STOP: u32 = 33127;
    pub const G__the_ask_behind_a_moan: u32 = 33128;
    pub const G_MOAN_VERB_WORDS: u32 = 33129;
    pub const G__ask_a_rewritten_line: u32 = 33130;
    pub const G__A_PERIOD: u32 = 33131;
    pub const G_BARE_SAY_NO: u32 = 33132;
    pub const G__turns_on_this_line: u32 = 33133;
    pub const G__without_lead_in: u32 = 33134;
    pub const G_A_CALL_ASK: u32 = 33135;
    pub const G__the_line_again: u32 = 33136;
    pub const G__FRAME: u32 = 33137;
    pub const G__MINE: u32 = 33138;
    pub const G__SLOT_KEYS: u32 = 33139;
    pub const G__STORED_VALUE: u32 = 33140;
    pub const G__HOW_TO: u32 = 33141;
    pub const G__COPULA: u32 = 33142;
    pub const G__stated_with_copula: u32 = 33143;
    pub const G__nothing_but_the_slot: u32 = 33144;
    pub const G__COOKING_DOMAIN: u32 = 33145;
    pub const G__the_food_they_do_not_eat: u32 = 33146;
    pub const G__store_keeps_the_line: u32 = 33147;
    pub const G__OVEN_CHECK_WORDS: u32 = 33148;
    pub const G__OVEN_WORDS: u32 = 33149;
    pub const G__PROPERTY_WORDS: u32 = 33150;
    pub const G__says_line: u32 = 33151;
    pub const G_PICK_FRAME: u32 = 33152;
    pub const G__a_pick_is_asked: u32 = 33153;
    pub const G__the_line_as_said: u32 = 33154;
    pub const G_OFFICE_WHO: u32 = 33155;
    pub const G_OFFICE_ASKING: u32 = 33156;
    pub const G__only_the_office: u32 = 33157;
    pub const G__a_food_named_of_its_own: u32 = 33158;
    pub const G__keeping_about_the_food_there: u32 = 33159;
    pub const G__the_answer_on_the_table: u32 = 33160;
    pub const G__already_on_the_screen: u32 = 33161;
    pub const G__READ_AGAIN: u32 = 33162;
    pub const G__VERSE_FORM_WORD: u32 = 33163;
    pub const G__the_verse_said_again: u32 = 33164;
    pub const G__REPEAT_OPENS: u32 = 33165;
    pub const G__A_BARE_MEASURE: u32 = 33166;
    pub const G__the_sentence_around: u32 = 33167;
    pub const G__the_sentence_with_a_figure: u32 = 33168;
    pub const G_SAID_OUT_LOUD: u32 = 33169;
    pub const G_A_PERSON: u32 = 33170;
    pub const G_SAYING_IT_TO: u32 = 33171;
    pub const G_YOUR_PERSON: u32 = 33172;
    pub const G__TWO_SENTENCES: u32 = 33173;
    pub const G__puts_it_to_someone: u32 = 33174;
    pub const G__the_ask_is_for_words: u32 = 33175;
    pub const G__respond: u32 = 33176;
    pub const G__never_twice: u32 = 33177;
    pub const G_paragraph: u32 = 33178;
}


/// The part of the reply the last answer did not already say, when it stands on its own.
///
/// "how long to boil chicken legs" then "does that change if theyre from frozen" reaches the
/// same entry, and the entry has a sentence for the frozen case: the two answers open the same
/// way and the second goes on. Declined as a repeat, the turn had no answer at all. Said whole,
/// the person hears the paragraph they just read again. The sentence that was not in the last
/// answer is the answer to this line, so that is what comes back.
pub fn _the_new_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_added = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_mine = crate::memory::narrow::flat(&[v_said.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    'l4: for x2 in rt::iter(&rt::slice(&{ let o3 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
        v_turn = x2;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l4;
        }
        v_before = rt::strip(&rt::str(&{ let o5 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?;
        v_opening = crate::memory::narrow::flat(&[v_before.clone()])?;
        if (!rt::truthy(&v_opening) || !rt::truthy(&rt::method(&v_mine, "startswith", &[v_opening.clone()], &[])?) || rt::le(&V::int(rt::len(&v_mine)?), &rt::add(&V::int(rt::len(&v_opening)?), &V::Int(15))?)?) {
            continue 'l4;
        }
        if !rt::truthy(&rt::method(&v_said, "startswith", &[v_before.clone()], &[])?) {
            continue 'l4;
        }
        v_added = rt::strip(&rt::slice(&v_said, &V::int(rt::len(&v_before)?), &V::None, &V::None)?)?;
        if (rt::truthy(&rt::method(&rt::slice(&v_added, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&rt::method(&v_added, "endswith", &[rt::k(K + 3).clone()], &[])?)) {
            return Ok(v_added.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_new_part: rt::Sig = rt::Sig { name: "_the_new_part", params: &["reply", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

/// The reply without a sentence-long verdict in front of it.
pub fn _without_the_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G__BARE_VERDICT), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_said.clone());
    }
    v_head = rt::lower(&rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(6))? {
        return Ok(v_said.clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5).clone(), v_head.clone()], &[])?) {
        return Ok(v_said.clone());
    }
    return Ok(rt::method(&rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[], &[])?);
}
static SIG__without_the_verdict: rt::Sig = rt::Sig { name: "_without_the_verdict", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first few words of every card in the knowledge base, read once.
pub fn _card_openings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_heads = V::Undef;
    let mut v_item = V::Undef;
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    if rt::is_none(&rt::g(n::G__CARD_OPENINGS)) {
        v_heads = rt::b(B::set, &[], &[])?;
        let r7: Result<(), rt::Exc> = 't7: {
            let _ = rt::tr!('t7, rt::import_from(crate::knowledge::ID, "entries"));
            'l9: for x8 in rt::tr!('t7, rt::iter(&rt::tr!('t7, crate::knowledge::entries(&[])))) {
                v_item = x8;
                v_said = rt::tr!('t7, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[]));
                if rt::isa(&v_said, &[B::str]) {
                    v_flat = rt::tr!('t7, rt::method(rt::k(K + 4 /*   */), "join", &[rt::tr!('t7, rt::split(&v_said))], &[]));
                    if rt::truthy(&v_flat) {
                        let _ = rt::tr!('t7, rt::method(&v_heads, "add", &[rt::tr!('t7, rt::lower(&rt::tr!('t7, rt::slice(&v_flat, &V::None, &V::Int(40), &V::None))))], &[]));
                    }
                }
            }
            Ok(())
        };
        if let Err(e7) = r7 {
            {
                v_heads = rt::b(B::set, &[], &[])?;
            }
        }
        rt::gset(n::G__CARD_OPENINGS, v_heads.clone());
    }
    return Ok(rt::g(n::G__CARD_OPENINGS));
}
static SIG__card_openings: rt::Sig = rt::Sig { name: "_card_openings", params: &[], positional: 0, vararg: false, kwarg: false };

/// The reply without a sentence a row declared in front of one of its own cards.
///
/// A row may declare the sentence a kind of line asks for (`entry(..., lead=("yesno", "Yes"))`,
/// `bot/compose/lead.py`), and the reply the person heard is that sentence and then the card.
/// The sentence answers the line it was read for: it is not part of the card, so a later turn
/// that repeats the card does not repeat the sentence ("Same as before: No." answers a question
/// nobody asked). Only a sentence in front of a known card is read off - a card of its own that
/// opens "No - leave them whole." keeps its own words (`_without_the_verdict`).
pub fn _without_a_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G__BARE_VERDICT), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_said.clone());
    }
    v_rest = rt::method(&rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[], &[])?;
    if (!rt::truthy(&v_rest) || !rt::contains(&self::_card_openings(&[])?, &rt::lower(&rt::slice(&v_rest, &V::None, &V::Int(40), &V::None)?)?)?) {
        return Ok(v_said.clone());
    }
    v_head = self::_without_the_verdict(&[v_said.clone()])?;
    return Ok(if (rt::truthy(&v_head) && !rt::eq(&v_head, &v_said)) { v_head.clone() } else { v_said.clone() });
}
static SIG__without_a_lead: rt::Sig = rt::Sig { name: "_without_a_lead", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first few words of a reply: two answers that open the same way are the same answer.
///
/// A card read out to a why line has its cause sentence moved to the front
/// (`bot/compose/lead.cause_first`), and it is still the card that opened on its fix a turn ago.
/// So a leading sentence that names itself as the cause is stepped over before the opening is
/// read: without that, "why is my drain slow" then "how do i fix it" handed the whole card back
/// a second time, because the repeat reading no longer recognised the answer it had just given.
pub fn _opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    v_said = { let o11 = self::_without_the_verdict(&[v_text.clone()])?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } };
    v_parts = rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_said)?], &[])?;
    'l12: loop {
        if !(rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::truthy(&rt::method(&rt::g(crate::compose::lead::n::G__CAUSE_SENTENCE), "match", &[rt::index(&v_parts, &V::Int(0))?], &[])?)) { break 'l12; }
        let _ = rt::method(&v_parts, "pop", &[V::Int(0)], &[])?;
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?)?)?, &V::None, &v_words, &V::None)?], &[])?);
}
static SIG__opening: rt::Sig = rt::Sig { name: "_opening", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when a whole sentence of this answer is a sentence the bot has already given.
///
/// A card can answer a fact with the answer it gave a turn ago and a lead-in on the front
/// ("Nothing separate for stone - it is the same advice: ..."), which is the same paragraph a
/// second time. A lead-in is not new advice, so it does not save the sentence.
pub fn _most_of_it_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_least = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_part = V::Undef;
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::slice(&rt::method(&{ let o16 = v_memory.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* turns */).clone(), rt::k(K + 8).clone()], &[])?, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
    let v_turn = x14;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l13.push(rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l13 })?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_said = self::_flat(&[v_said.clone()])?;
    'l20: for x18 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 9 /* (?<=[.;!?])\\s+ */).clone(), rt::str(&{ let o19 = v_reply.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_sentence = x18;
        'l22: for x21 in rt::iter(&V::tuple(vec![v_sentence.clone(), rt::index(&rt::b(B::re_split, &[rt::k(K + 10 /* [:;]\\s+|\\s+[-—]\\s+ */).clone(), v_sentence.clone()], &[])?, &V::Int(-1))?]))? {
            v_part = x21;
            if (rt::ge(&V::int(rt::len(&v_part)?), &v_least)? && rt::truthy(&self::_flat(&[v_part.clone()])?) && rt::contains(&v_said, &self::_flat(&[v_part.clone()])?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__most_of_it_said: rt::Sig = rt::Sig { name: "_most_of_it_said", params: &["reply", "memory", "keep", "least"], positional: 4, vararg: false, kwarg: false };

/// True when the bot has already given this answer (or one that opens the same way).
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = { let o23 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o23) { o23 } else { V::list(vec![]) } };
    v_mine = self::_opening(&[v_reply.clone(), V::Int(8)])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l25: for x24 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
        v_turn = x24;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l25;
        }
        if rt::eq(&self::_opening(&[rt::get(&v_turn, rt::k(K + 2 /* bot */))?, V::Int(8)])?, &v_mine) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["reply", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

/// The first sentence of an answer, or the first two when the first is only a lead-in.
///
/// Asked the same thing twice, a friend repeats the short form, not the whole paragraph; the
/// long answer is still there on the next ask (AGAIN_HELP), so nothing is lost.
///
/// A sentence a row declared for an earlier line ("No.", "Usually, yes.") is not part of the
/// short form either: this line asks something else, and "Same as before: No." answers a
/// question the person did not ask (see `_without_a_lead`).
pub fn _in_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_parts = V::Undef;
    v_reply = self::_without_a_lead(&[v_reply.clone()])?;
    v_parts = crate::memory::quotes::sentences(&[v_reply.clone(), rt::g(n::G_SENTENCE)])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::str(&{ let o26 = v_reply.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } }));
    }
    if (rt::ge(&V::int(rt::len(&rt::index(&v_parts, &V::Int(0))?)?), &V::Int(60))? || rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1))) {
        return Ok(rt::strip(&rt::index(&v_parts, &V::Int(0))?)?);
    }
    return Ok(rt::strip(&rt::add(&rt::add(&rt::index(&v_parts, &V::Int(0))?, rt::k(K + 4 /*   */))?, &rt::index(&v_parts, &V::Int(1))?)?)?);
}
static SIG__in_short: rt::Sig = rt::Sig { name: "_in_short", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when this answer is the one the person has just been given, in any words.
///
/// Word for word is the plain case. A list of picks is the same list when it names the same
/// things, even where an entry words the ones it has picked differently ("*Groundhog Day*
/// (funny)" and "*Groundhog Day* for comedy" are the same film), because what the person is
/// owed for a taste they have just named is a pick they have not had.
pub fn _same_as_the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_named_now = V::Undef;
    v_last = { let o27 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::truthy(&v_last) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&self::_flat(&[v_text.clone()])?, &self::_flat(&[v_last.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_named_now = rt::b(B::set, &[rt::method(&rt::g(n::G_PICKED), "findall", &[v_text.clone()], &[])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_named_now) && rt::eq(&v_named_now, &rt::b(B::set, &[rt::method(&rt::g(n::G_PICKED), "findall", &[v_last.clone()], &[])?], &[])?))));
}
static SIG__same_as_the_last_answer: rt::Sig = rt::Sig { name: "_same_as_the_last_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this answer says what is already on the screen, close enough to notice.
///
/// A carried ask ("what else", "and a pudding") has to buy the person something they have not
/// just had. An entry that words its list differently and keeps two of its three dishes hands
/// back the answer they have just read: "Quick: tuna pasta in 15, macaroni cheese in 25, or a
/// chicken traybake if you have 40 minutes" after "Quick: tuna pasta in 15, a frittata in 20, or
/// a chicken traybake if you have 40 minutes". On that pair the overlap is 0.92, while the film
/// list's second evening is 0.03 and a card where a punt was is 0.25, so 0.7 tells them apart.
pub fn _the_same_answer_in_other_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    v_last = { let o28 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::truthy(&v_last) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&rt::b(B::difflib_SequenceMatcher, &[V::None, self::_flat(&[v_text.clone()])?, self::_flat(&[v_last.clone()])?], &[])?, &V::Float(0.7))?));
}
static SIG__the_same_answer_in_other_words: rt::Sig = rt::Sig { name: "_the_same_answer_in_other_words", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line reduced to its words, so a repeated question matches whatever its punctuation.
pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o29 = v_text.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the clause reads as a sentence rather than a list with the sentence taken off.
pub fn _says_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_SAYS_SOMETHING), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), v_clause.clone()], &[])?))));
}
static SIG__says_something: rt::Sig = rt::Sig { name: "_says_something", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clause of `answer` that names the detail, said as its own sentence, or "".
///
/// A follow-up that names a part of the last answer is owed the part. The answer above is on the
/// screen, so the clause is not read out again - but a sentence about the conversation instead of
/// about the thing ("Everything about insurance is in what I said above - there is no more than
/// that") is what a person gets when the turn cannot find the clause, and it withholds the only
/// line that answers them. Here it is found by name and handed back on its own.
///
/// Only a clause that stands up as a sentence is used: four words or more, not opening on a
/// joining word, and not a bare pronoun. A fragment is worse than the pointer.
pub fn _the_part_in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_words = V::Undef;
    let mut v_splitter = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_body = V::Undef;
    v_last = rt::lower(&rt::index(&{ let o30 = rt::split(&v_detail)?; if rt::truthy(&o30) { o30 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(-1))?)?;
    if rt::lt(&V::int(rt::len(&v_last)?), &V::Int(3))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o31 = v_answer.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(5))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l33: for x32 in rt::iter(&V::tuple(vec![rt::g(n::G_A_CLAUSE_BREAK), rt::g(n::G_A_CLAUSE_FINE)]))? {
        v_splitter = x32;
        'l36: for x34 in rt::iter(&rt::method(&rt::g(n::G_A_SENTENCE_BREAK), "split", &[rt::str(&{ let o35 = v_answer.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
            v_sentence = x34;
            'l38: for x37 in rt::iter(&rt::method(&v_splitter, "split", &[v_sentence.clone()], &[])?)? {
                v_clause = x37;
                v_clause = rt::method(&v_clause, "strip", &[rt::k(K + 12 /*  ,;:-— */).clone()], &[])?;
                if !rt::truthy(&v_clause) {
                    continue 'l38;
                }
                v_body = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_clause)?], &[])?;
                if !{ let mut r39 = false;
                'g39: for x40 in rt::iter(&v_body)? {
                let v_word = x40;
                if rt::truthy(&self::_names_it(&[v_word.clone(), v_last.clone()])?) { r39 = true; break 'g39; }
                }
r39 } {
                    continue 'l38;
                }
                if (rt::lt(&V::int(rt::len(&v_body)?), &V::Int(4))? || rt::gt(&V::int(rt::len(&v_body)?), &V::Int(18))?) {
                    continue 'l38;
                }
                if rt::truthy(&rt::method(&rt::g(n::G_A_OPENS_A_CLAUSE), "match", &[v_clause.clone()], &[])?) {
                    continue 'l38;
                }
                if rt::contains(&rt::g(n::G_A_SAYS_NOTHING), &rt::index(&v_body, &V::Int(0))?)? {
                    continue 'l38;
                }
                if !rt::truthy(&self::_says_something(&[v_clause.clone()])?) {
                    continue 'l38;
                }
                v_clause = rt::add(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
                if !rt::contains(rt::k(K + 13 /* .!? */), &rt::index(&v_clause, &V::Int(-1))?)? {
                    let z41 = rt::k(K + 14 /* . */).clone();
                    rt::iadd(&mut v_clause, &z41)?;
                }
                return Ok(v_clause.clone());
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_part_in_the_answer: rt::Sig = rt::Sig { name: "_the_part_in_the_answer", params: &["answer", "detail"], positional: 2, vararg: false, kwarg: false };

/// Whether a word of the answer is the detail by name, or the stem of it.
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_last = a[1].clone();
    if rt::eq(&v_word, &v_last) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::lt(&V::int(rt::len(&v_last)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o42 = rt::method(&v_word, "startswith", &[v_last.clone()], &[])?; if rt::truthy(&o42) { o42 } else { rt::method(&v_last, "startswith", &[v_word.clone()], &[])? } });
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["word", "last"], positional: 2, vararg: false, kwarg: false };

/// The part a follow-up names in the plural ("the pubs", "the trams"), or "".
///
/// `_the_detail_named` keeps the words of the line as they were typed and looks for each of them
/// among the keywords, which are stems, so a part named in the plural is never found: "what about
/// the pubs" is looked for as "pubs" against "pub", and the turn gets no lead-in at all. Only a
/// plural is read here - a word ending in "s" whose stem is one of the keywords - and only when
/// the answer names it, because then the lead-in can say the answer covers it ("Same for the
/// pubs: ..."). Anything else is the job of `_the_detail_named`, whose verb tests a bare ending
/// never gets: "how do i make it work" names no part, and "work" is not one.
pub fn _a_part_named_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_raw = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_already = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_words = V::Undef;
    let mut v_before = V::Undef;
    let mut v_name = V::Undef;
    v_raw = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_wanted = V::set({ let mut t44 = rt::Set::default();
    for x45 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
    let v_word = x45;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)?) { continue; }
    let y44 = v_word.clone();
    rt::set_put(&mut t44, y44)?;
    }
t44 });
    v_already = self::_said_before_now(&[v_text.clone(), v_memory.clone()])?;
    'l47: for x46 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_raw)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x46;
        v_word = rt::index(&v_raw, &v_index)?;
        if (rt::contains(&v_already, &v_word)? || rt::contains(&rt::g(n::G_PRAISE_WORD), &v_word)? || rt::contains(&rt::g(n::G_NOTHING_WORD), &v_word)?) {
            continue 'l47;
        }
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 15 /* s */).clone()], &[])?)) {
            continue 'l47;
        }
        v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        if !rt::contains(&v_wanted, &v_stem)? {
            continue 'l47;
        }
        if !rt::truthy(&self::_named_in(&[v_answer.clone(), v_word.clone()])?) {
            continue 'l47;
        }
        v_words = V::list(vec![v_word.clone()]);
        v_before = rt::sub(&v_index, &V::Int(1))?;
        'l48: loop {
            if !(rt::ge(&v_before, &V::Int(0))? && rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? && !rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_raw, &v_before)?)? && !rt::contains(&rt::g(n::G_ASK_ONLY), &rt::index(&v_raw, &v_before)?)? && !rt::contains(&rt::g(n::G_STOP_BEFORE_A_PART), &rt::index(&v_raw, &v_before)?)? && !rt::contains(&rt::g(n::G_PRAISE_WORD), &rt::index(&v_raw, &v_before)?)? && !rt::contains(&rt::g(n::G_NOT_IN_A_NAME), &rt::index(&v_raw, &v_before)?)? && !rt::contains(&rt::g(n::G_A_QUALITY_WORD), &rt::index(&v_raw, &v_before)?)?) { break 'l48; }
            let _ = rt::method(&v_words, "insert", &[V::Int(0), rt::index(&v_raw, &v_before)?], &[])?;
            let z49 = V::Int(1);
            rt::isub(&mut v_before, &z49)?;
        }
        if { let mut r50 = false;
        'g50: for x51 in rt::iter(&v_words)? {
        let v_word = x51;
        if rt::contains(&rt::g(n::G_SUBJECT_WORD), &v_word)? { r50 = true; break 'g50; }
        }
r50 } {
            continue 'l47;
        }
        v_name = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
        if (rt::ge(&v_before, &V::Int(0))? && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_raw, &v_before)?)?) {
            return Ok(rt::add(&rt::add(&rt::index(&v_raw, &v_before)?, rt::k(K + 4 /*   */))?, &v_name)?);
        }
        return Ok(v_name.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_part_named_in_the_line: rt::Sig = rt::Sig { name: "_a_part_named_in_the_line", params: &["text", "memory", "answer"], positional: 3, vararg: false, kwarg: false };

/// The answer last turn, when this turn's answer is only its opening, else "".
pub fn _short_form_of_the_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_mine = V::Undef;
    v_last = rt::strip(&rt::str(&{ let o52 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o52) { o52 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_mine = self::_flat(&[v_answer.clone()])?;
    if (!rt::truthy(&v_last) || !rt::truthy(&v_mine) || rt::eq(&v_mine, &self::_flat(&[v_last.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&self::_flat(&[v_last.clone()])?, "startswith", &[v_mine.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_last.clone());
}
static SIG__short_form_of_the_last: rt::Sig = rt::Sig { name: "_short_form_of_the_last", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many of the turns just before this one already gave the plan's sentence.
///
/// A follow-up asks the property in different words each time ("what temperature?" after "what
/// temperature for a cake"), so the line is not the same twice and the count of the same line
/// is 0. What is the same is the sentence we answered with, framed or not.
pub fn _answer_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_count = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_module = V::Undef;
    v_mine = self::_flat(&[v_plan.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Int(0));
    }
    v_count = V::Int(0);
    'l55: for x53 in rt::iter(&rt::b(B::reversed, &[{ let o54 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o54) { o54 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x53;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::contains(&self::_flat(&[rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?, &v_mine)?) {
            break 'l55;
        }
        v_module = rt::get(&v_turn, rt::k(K + 16 /* module */))?;
        if (rt::isa(&v_module, &[B::str]) && rt::truthy(&v_module) && !rt::eq_str(&v_module, "answers")) {
            continue 'l55;
        }
        let z56 = V::Int(1);
        rt::iadd(&mut v_count, &z56)?;
    }
    return Ok(v_count.clone());
}
static SIG__answer_said: rt::Sig = rt::Sig { name: "_answer_said", params: &["plan", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of a line that say what it is about.
pub fn _carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t57 = rt::Set::default();
    for x58 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o59 = v_text.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x58;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_BARE), &v_word)?) { continue; }
    let y57 = v_word.clone();
    rt::set_put(&mut t57, y57)?;
    }
t57 }));
}
static SIG__carries: rt::Sig = rt::Sig { name: "_carries", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of an answer that answers a line asking for one part of it.
///
/// A repeated question is answered again, and a friend gives the part asked rather than the
/// whole of a two-part answer: "can i make the frosting the day before", asked again, is the
/// plan's sentence about the day, not the keeps-sentence in front of it that the person has
/// already read. The sentence that shares the most words with the line is that part, and the
/// first sentence is the answer when no sentence shares anything with it.
pub fn _the_sentence_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_sentences = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_best_length = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_score = V::Undef;
    let mut v_joined = V::Undef;
    v_sentences = V::list({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o62 = v_reply.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_part = x61;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l60.push(v_part.clone());
    }
l60 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_wanted = self::_carries(&[v_text.clone()])?;
    let p63_0 = V::None;
    let p63_1 = V::Int(0);
    let p63_2 = V::int(rt::len(&rt::index(&v_sentences, &V::Int(0))?)?);
    v_best = p63_0;
    v_best_score = p63_1;
    v_best_length = p63_2;
    'l65: for x64 in rt::iter(&v_sentences)? {
        v_sentence = x64;
        v_score = V::int(rt::len(&rt::bit_and(&v_wanted, &self::_carries(&[v_sentence.clone()])?)?)?);
        if (rt::truthy(&v_score) && (rt::gt(&v_score, &v_best_score)? || (rt::eq(&v_score, &v_best_score) && rt::lt(&V::int(rt::len(&v_sentence)?), &v_best_length)?))) {
            let p66_0 = v_sentence.clone();
            let p66_1 = v_score.clone();
            let p66_2 = V::int(rt::len(&v_sentence)?);
            v_best = p66_0;
            v_best_score = p66_1;
            v_best_length = p66_2;
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    v_joined = rt::method(&rt::g(n::G__JOINED_ON), "match", &[rt::strip(&v_best)?], &[])?;
    if rt::truthy(&v_joined) {
        v_best = rt::slice(&rt::strip(&v_best)?, &rt::method(&v_joined, "end", &[], &[])?, &V::None, &V::None)?;
        v_best = rt::add(&rt::method(&rt::slice(&v_best, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_best, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_best.clone());
}
static SIG__the_sentence_asked: rt::Sig = rt::Sig { name: "_the_sentence_asked", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// The later sentence of the answer that carries the part the line names, or None.
///
/// A follow-up that names a part of the thing ("it catches at the top" after the sticking door)
/// reaches the same entry, and the entry has one paragraph for the whole subject: held to the
/// opening, the second turn handed back the general cause - damp, or a screw pulled out - which
/// the person had just read, and said nothing about the top. The card does speak to the top: a
/// later sentence has the hinge to tighten. That sentence is what the person asked for, so it is
/// the one said again.
///
/// The part is read by `_the_detail_named`, so a word the person has used before in this chat is
/// not a part ("how do i clean my boots" asked twice names the whole thing, not a piece of it),
/// and neither is the verb of the ask or a word that names no thing. Those turns keep the
/// opening, which is the answer they asked for the first time.
pub fn _the_sentence_naming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_detail = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_word = V::Undef;
    let mut v_sentence = V::Undef;
    v_detail = self::_the_detail_named(&[v_text.clone(), v_memory.clone(), V::Bool(false)])?;
    if !rt::truthy(&v_detail) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o69 = v_reply.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_part = x68;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l67.push(rt::strip(&v_part)?);
    }
l67 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_word = rt::index(&rt::split(&v_detail)?, &V::Int(-1))?;
    'l71: for x70 in rt::iter(&rt::slice(&v_sentences, &V::Int(1), &V::None, &V::None)?)? {
        v_sentence = x70;
        if { let mut r72 = false;
        'g72: for x73 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_sentence)?], &[])?)? {
        let v_other = x73;
        if rt::truthy(&self::similar(&[v_word.clone(), v_other.clone()])?) { r72 = true; break 'g72; }
        }
r72 } {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_sentence_naming: rt::Sig = rt::Sig { name: "_the_sentence_naming", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The short form of an answer given a second time: the part the line asks, or the opening.
///
/// A sentence a row declared for the first turn's line ("No.", "Usually, yes.") belongs to that
/// line, not to this one: repeated behind "Same as before:" it answers a question nobody asked
/// again, and a line that wants a time would be told "No." So a declared sentence is read off
/// before the answer is repeated (`_without_a_lead`).
pub fn _repeat_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_part = V::Undef;
    v_reply = self::_without_a_lead(&[v_reply.clone()])?;
    v_part = if rt::truthy(&crate::memory::narrow::kind_of(&[v_text.clone()])?) { self::_the_sentence_asked(&[v_reply.clone(), v_text.clone()])? } else { V::None };
    return Ok({ let o75 = v_part.clone(); if rt::truthy(&o75) { o75 } else { { let o74 = self::_the_sentence_naming(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o74) { o74 } else { self::_in_short(&[v_reply.clone()])? } } } });
}
static SIG__repeat_short: rt::Sig = rt::Sig { name: "_repeat_short", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The first step of an answer, short enough to say on its own.
pub fn _first_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_opening = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_first = V::Undef;
    let mut v_piece = V::Undef;
    v_opening = rt::strip(&rt::index(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o76 = v_reply.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, &V::Int(0))?)?;
    v_joined = rt::method(&rt::g(n::G__JOINED_ON), "match", &[v_opening.clone()], &[])?;
    if rt::truthy(&v_joined) {
        v_opening = rt::slice(&v_opening, &rt::method(&v_joined, "end", &[], &[])?, &V::None, &V::None)?;
        v_opening = rt::add(&rt::method(&rt::slice(&v_opening, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_opening, &V::Int(1), &V::None, &V::None)?)?;
    }
    if !rt::truthy(&v_opening) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::le(&V::int(rt::len(&rt::split(&v_opening)?)?), &V::Int(16))? {
        return Ok(if rt::contains(rt::k(K + 13 /* .!? */), &rt::slice(&v_opening, &V::Int(-1), &V::None, &V::None)?)? { v_opening.clone() } else { rt::add(&v_opening, rt::k(K + 14 /* . */))? });
    }
    v_first = 'n77: {     for x78 in rt::iter(&rt::method(&rt::g(n::G_STEP_END), "split", &[v_opening.clone()], &[])?)? {
    let v_one = x78;
    if !rt::truthy(&rt::method(&v_one, "strip", &[rt::k(K + 18 /*  ,;: */).clone()], &[])?) { continue; }
    break 'n77 rt::method(&v_one, "strip", &[rt::k(K + 18 /*  ,;: */).clone()], &[])?;
    }
rt::k(K + 0 /*  */).clone() };
    'l80: for x79 in rt::iter(&V::tuple(vec![v_first.clone(), rt::index(&rt::method(&v_first, "split", &[rt::k(K + 19 /* :  */).clone()], &[])?, &V::Int(-1))?]))? {
        v_piece = x79;
        if { let c81_0 = V::Int(4); let c81_1 = V::int(rt::len(&rt::split(&v_piece)?)?); rt::le(&c81_0, &c81_1)? && { let c81_2 = V::Int(20); rt::le(&c81_1, &c81_2)? } } {
            return Ok(if rt::contains(rt::k(K + 13 /* .!? */), &rt::slice(&v_piece, &V::Int(-1), &V::None, &V::None)?)? { v_piece.clone() } else { rt::add(&v_piece, rt::k(K + 14 /* . */))? });
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__first_step: rt::Sig = rt::Sig { name: "_first_step", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The honest short line for a figure the answer does not hold, or None.
///
/// Only the property the line asks for counts: an answer with no time in it is no answer to
/// "how long", but it is the right answer to "how do i", so this is used on the repeats and
/// follow-ups that ask for one part of an answer, never on the first ask.
pub fn _figure_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_step = V::Undef;
    v_kind = crate::memory::narrow::kind_of(&[v_text.clone()])?;
    if !rt::contains(&rt::g(n::G_NO_FIGURE), &v_kind)? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_answers_the_figure(&[v_text.clone(), v_reply.clone()])?) {
        return Ok(V::None);
    }
    if (rt::contains(rt::k(K + 20), &v_kind)? && (rt::truthy(&rt::method(&rt::g(n::G_SPOKEN), "search", &[rt::str(&{ let o82 = v_reply.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TIMEISH), "search", &[rt::str(&{ let o83 = v_reply.clone(); if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } })], &[])?))) {
        return Ok(V::None);
    }
    v_step = self::_first_step(&[v_reply.clone()])?;
    if !rt::truthy(&v_step) {
        return Ok(rt::add(&rt::index(&rt::g(n::G_NO_FIGURE), &v_kind)?, &rt::g(n::G_NO_STEP))?);
    }
    return Ok(rt::add(&rt::add(&rt::index(&rt::g(n::G_NO_FIGURE), &v_kind)?, &rt::lower(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__figure_missing: rt::Sig = rt::Sig { name: "_figure_missing", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// True when both carry figures and the answer has one the earlier line did not.
pub fn _figures_changed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    v_mine = rt::b(B::set, &[rt::method(&rt::g(n::G_NUMBER_IN_TEXT), "findall", &[rt::str(&{ let o84 = v_reply.clone(); if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } })], &[])?], &[])?;
    v_theirs = rt::b(B::set, &[rt::method(&rt::g(n::G_NUMBER_IN_TEXT), "findall", &[rt::str(&{ let o85 = v_said.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } })], &[])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_mine) && rt::truthy(&v_theirs) && rt::truthy(&rt::sub(&v_mine, &v_theirs)?))));
}
static SIG__figures_changed: rt::Sig = rt::Sig { name: "_figures_changed", params: &["reply", "said"], positional: 2, vararg: false, kwarg: false };

/// True when `said` is this answer, or the short form of it, with or without a lead-in.
///
/// A repeated answer comes back in three shapes: the whole paragraph again, the paragraph behind
/// a lead-in ("Same as before: <answer>"), or the one sentence of it a friend repeats. The
/// opening alone does not cover the third: a two-part answer asked a third time is repeated as
/// its second sentence first ("how much water should i drink" answers with the six-to-eight
/// glasses sentence, then the tea-and-coffee one), so a count read from the opening alone saw a
/// new question and started the lead-in over at the long answer.
pub fn _same_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_part = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_cut = V::Undef;
    v_mine = self::_flat(&[v_reply.clone()])?;
    v_theirs = self::_flat(&[v_said.clone()])?;
    if (!rt::truthy(&v_mine) || !rt::truthy(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_theirs, &self::_opening(&[v_mine.clone(), V::Int(8)])?)? {
        return Ok(V::Bool(!rt::truthy(&self::_figures_changed(&[v_reply.clone(), v_said.clone()])?)));
    }
    'l88: for x86 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o87 = v_reply.clone(); if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_sentence = x86;
        v_part = self::_flat(&[v_sentence.clone()])?;
        if (rt::gt(&V::int(rt::len(&v_part)?), &V::Int(20))? && rt::contains(&v_theirs, &v_part)?) {
            return Ok(V::Bool(!rt::truthy(&self::_figures_changed(&[v_reply.clone(), v_said.clone()])?)));
        }
    }
    'l91: for x89 in rt::iter(&rt::method(&rt::str(&{ let o90 = v_said.clone(); if rt::truthy(&o90) { o90 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 21 /* : */).clone()], &[])?)? {
        v_clause = x89;
        v_cut = self::_flat(&[v_clause.clone()])?;
        if (rt::ge(&V::int(rt::len(&rt::split(&v_cut)?)?), &V::Int(6))? && rt::contains(&v_mine, &v_cut)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_answer: rt::Sig = rt::Sig { name: "_same_answer", params: &["reply", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line, read on its own, belongs to a different subject than the one it leans on.
///
/// "what should i see there", after a city was described, is about that city: read alone it is
/// still a travel question, and the answer on the screen is the answer. "what is there to eat"
/// is about food: read alone it is a food question that only borrowed its "there" from the
/// travel turn, and handing back the paragraph about the tram tells a person nothing they asked
/// for (STYLE.md prefers the honest hedge to an answer that does not fit). What separates them
/// is the subject the words carry by themselves, not the shape of the line.
pub fn _asks_of_another_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_alone = V::Undef;
    let mut v_own = V::Undef;
    let mut v_held = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::strip(&rt::str(&{ let o92 = v_text.clone(); if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
        return Ok(V::Bool(false));
    }
    v_alone = { let o94 = crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?; if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } };
    v_own = { let o96 = rt::get(&v_alone, rt::k(K + 22 /* topic */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } };
    v_held = { let o97 = rt::get(&{ let o99 = rt::get(&v_understood, rt::k(K + 23 /* leans_on */))?; if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* topic */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool((rt::truthy(&v_own) && rt::truthy(&v_held) && !rt::eq(&v_own, &v_held))));
}
static SIG__asks_of_another_subject: rt::Sig = rt::Sig { name: "_asks_of_another_subject", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many times this same line was asked before and given this same answer: 0 when it is
/// a new question, 1 on the first repeat, 2 on the second. A count rather than a flag so the
/// wording can move on with each repeat (STYLE.md, "Never answer the same way twice in a row").
pub fn _asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_count = V::Undef;
    let mut v_turn = V::Undef;
    v_wanted = self::_flat(&[v_text.clone()])?;
    v_mine = self::_opening(&[self::_flat(&[v_reply.clone()])?, V::Int(8)])?;
    if (!rt::truthy(&v_wanted) || !rt::truthy(&v_mine)) {
        return Ok(V::Int(0));
    }
    v_count = V::Int(0);
    'l102: for x100 in rt::iter(&rt::b(B::reversed, &[{ let o101 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o101) { o101 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x100;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l102;
        }
        if !rt::eq(&self::_flat(&[rt::get(&v_turn, rt::k(K + 24 /* user */))?])?, &v_wanted) {
            break 'l102;
        }
        if !rt::truthy(&self::_same_answer(&[v_reply.clone(), rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?) {
            break 'l102;
        }
        let z103 = V::Int(1);
        rt::iadd(&mut v_count, &z103)?;
    }
    return Ok(v_count.clone());
}
static SIG__asked_again: rt::Sig = rt::Sig { name: "_asked_again", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// The verb the ask leans its question on ("stop" in "how do i stop that"), or "".
pub fn _ask_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_ASK_VERB), "search", &[rt::str(&{ let o104 = v_text.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::lower(&rt::str(&{ let o105 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o105) { o105 } else { rt::k(K + 0 /*  */).clone() } }))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__ask_verb: rt::Sig = rt::Sig { name: "_ask_verb", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence this row owes a line that asks how its subject turns out, or None.
///
/// "will it be alright" after the phone went in the sink asks about the subject the last answer
/// was about, and every sentence that answers it is already on the screen. A row that declares
/// one (`entry(..., outcomes=(("survives", "..."),))`) has written that answer as a line of its
/// own, so the turn gives the person that instead of a paragraph they have read.
pub fn _the_outcome_owed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_which = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_sentence = V::Undef;
    v_which = crate::memory::narrow::the_outcome_asked(&[v_text.clone()])?;
    if (!rt::truthy(&v_which) || rt::is_none(&v_item)) {
        return Ok(V::None);
    }
    'l108: for x106 in rt::iter(&{ let o107 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 25 /* outcomes */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o107) { o107 } else { rt::k(K + 8).clone() } })? {
        let w109 = x106;
        let u109 = rt::unpack(&w109, 2)?;
        v_shape = u109[0].clone();
        v_sentence = u109[1].clone();
        if (rt::eq(&v_shape, &v_which) && rt::truthy(&rt::strip(&rt::str(&{ let o110 = v_sentence.clone(); if rt::truthy(&o110) { o110 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_outcome_owed: rt::Sig = rt::Sig { name: "_the_outcome_owed", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// The words the person has already used in this chat, before this line.
pub fn _said_before_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    v_seen = rt::b(B::set, &[], &[])?;
    'l115: for x111 in rt::iter(&{ let o112 = rt::get(&{ let o114 = v_memory.clone(); if rt::truthy(&o114) { o114 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o112) { o112 } else { V::list(vec![]) } })? {
        v_turn = x111;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_seen, "update", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o116 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
        }
    }
    return Ok(v_seen.clone());
}
static SIG__said_before_now: rt::Sig = rt::Sig { name: "_said_before_now", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line states something about the person rather than asking about a part.
///
/// The detail frame is for a follow-up that names a part of the answer being pointed at ("what
/// about the trams"). A line that says something about the person - "i work nights", "i have a
/// toddler", "we live in a flat" - names no part of any answer, and a fact about themselves is the
/// one thing a friend never hands back. The reading says which it is, so no word list has to guess;
/// the part-name reading still gets its turn first, so a real part is never lost to this.
pub fn _a_fact_about_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "statement") && !rt::truthy(&rt::get(&v_understood, rt::k(K + 30 /* asks */))?) && rt::truthy(&rt::get(&v_understood, rt::k(K + 27 /* first_person */))?))));
}
static SIG__a_fact_about_the_person: rt::Sig = rt::Sig { name: "_a_fact_about_the_person", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The part a follow-up names, or "" when it names nothing the answer has not already said.
///
/// A follow-up that names a part of the answer worth its own sentence is framed as one ("Same for
/// the trams: ..."). A follow-up that says the thing again in more words names no new part, and
/// the frame announced the answer back at the person: after the banging card, "its a banging sound
/// when the heating comes on" came back "Same for the heating: a knocking that comes at the end of
/// a burn is limescale on the heat exchanger..." - a different fault, invented out of a word the
/// answer had just used. If every word of the part is already in the answer above it, there is
/// nothing separate being named, and the reply is found without the frame.
pub fn _the_detail_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_with_quality = a[2].clone();
    let mut v_named = V::Undef;
    v_named = self::_the_part_named(&[v_text.clone(), v_memory.clone(), v_with_quality.clone()])?;
    if (rt::truthy(&v_named) && rt::truthy(&self::_a_restatement_of_the_answer(&[v_memory.clone()])?) && rt::truthy(&self::_all_of_it_in_the_answer(&[v_named.clone(), v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_named.clone());
}
static SIG__the_detail_named: rt::Sig = rt::Sig { name: "_the_detail_named", params: &["text", "memory", "with_quality"], positional: 3, vararg: false, kwarg: false };

/// True when the line tells the bot something rather than asking about a part of the answer.
///
/// A question about a part ("what about the crate") is the framing's whole use, so it is never
/// taken from it. A statement is the person adding what they know to the same subject, and what it
/// names is the subject, not a part - the same test `_a_fact_about_the_person` makes.
pub fn _a_restatement_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "statement") && !rt::truthy(&rt::get(&v_understood, rt::k(K + 30 /* asks */))?))));
}
static SIG__a_restatement_of_the_answer: rt::Sig = rt::Sig { name: "_a_restatement_of_the_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the answer just given already says every word of the part named.
pub fn _all_of_it_in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o117 = crate::memory::last_bot(&[if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }])?; if rt::truthy(&o117) { o117 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_words = V::list({ let mut l119: Vec<V> = Vec::new();
    for x120 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o121 = v_named.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x120;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_A_JOINING_WORD), &v_word)?) { continue; }
    l119.push(v_word.clone());
    }
l119 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r124 = true;
    'g124: for x125 in rt::iter(&v_words)? {
    let v_word = x125;
    if !(rt::contains(&v_said, &v_word)? || rt::contains(&v_said, &crate::memory::topics::stem(&[v_word.clone()])?)?) { r124 = false; break 'g124; }
    }
r124 })));
}
static SIG__all_of_it_in_the_answer: rt::Sig = rt::Sig { name: "_all_of_it_in_the_answer", params: &["named", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the word at `index` is the verb of a when-or-if clause, whatever the word is.
pub fn _the_clause_s_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_index = a[1].clone();
    if (rt::ge(&v_index, &V::Int(2))? && rt::contains(&rt::g(n::G_CLAUSE_OPENER), &rt::index(&v_raw, &rt::sub(&v_index, &V::Int(2))?)?)? && rt::contains(&rt::g(n::G_CLAUSE_SUBJECT), &rt::index(&v_raw, &rt::sub(&v_index, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::ge(&v_index, &V::Int(3))? && rt::contains(&rt::g(n::G_CLAUSE_OPENER), &rt::index(&v_raw, &rt::sub(&v_index, &V::Int(3))?)?)? && rt::contains(&rt::g(n::G_NUMBER_OR_OWNER), &rt::index(&v_raw, &rt::sub(&v_index, &V::Int(2))?)?)?)));
}
static SIG__the_clause_s_verb: rt::Sig = rt::Sig { name: "_the_clause_s_verb", params: &["raw", "index"], positional: 2, vararg: false, kwarg: false };

/// The word a follow-up names as the part of the thing it asks about ("the biting"), or "".
///
/// `with_quality` reads the line the way it was read before a quality word was known to name no
/// part, so the caller can see what the name would have been and answer the repeat rather than
/// stand down (see `_only_a_quality_name`).
///
/// The word is kept with the word in front of it when that is a determiner, so the lead-in reads
/// "Same for the biting" rather than "Same for biting".
///
/// Three words are not a detail, and each of them made a wrong reply:
/// * the verb of the ask itself - `stop` in "how do i stop that" - because "Same for stop:" is
///   not a sentence;
/// * a word the person has already used in this chat - `sofa` in "what about the sofa" after "my
///   cat keeps scratching the sofa" - because the answer is already about that, so there is
///   nothing new to say about it and the lead-in would announce the thing itself;
/// * a word that names no thing at all - `else` in "what else can i do with it" - because there is
///   no part of the answer called "else" and the lead-in came out as "Nothing different for else".
/// A line that only goes back to a thing ("back to lisbon", "about the boiler") names no part of
/// an answer either - the word read as the part was the return itself ("Nothing separate for
/// back"), which is why the guard on the shape is here rather than at each reader.
pub fn _the_part_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_with_quality = a[2].clone();
    let mut v_raw = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_already = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_whole = V::Undef;
    if rt::truthy(&crate::memory::returns::a_bare_return(&[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::None }])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_raw = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o126 = v_text.clone(); if rt::truthy(&o126) { o126 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_raw) && { let mut r127 = true;
    'g127: for x128 in rt::iter(&v_raw)? {
    let v_word = x128;
    if !rt::contains(&rt::g(n::G_ONLY_THE_ASK), &v_word)? { r127 = false; break 'g127; }
    }
r127 }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_wanted = V::set({ let mut t129 = rt::Set::default();
    for x130 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
    let v_word = x130;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_DETAIL), &v_word)? && !rt::contains(&rt::g(n::G_A_CORRECTION_WORD), &v_word)?) { continue; }
    let y129 = v_word.clone();
    rt::set_put(&mut t129, y129)?;
    }
t129 });
    if !rt::truthy(&v_wanted) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_verb = self::_ask_verb(&[v_text.clone()])?;
    v_already = self::_said_before_now(&[v_text.clone(), v_memory.clone()])?;
    'l132: for x131 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_raw)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x131;
        v_word = rt::index(&v_raw, &v_index)?;
        if rt::contains(&rt::g(n::G_A_JOINING_WORD), &v_word)? {
            continue 'l132;
        }
        if (!rt::contains(&v_wanted, &v_word)? && !rt::contains(&v_wanted, &crate::memory::topics::stem(&[v_word.clone()])?)?) {
            continue 'l132;
        }
        if (rt::contains(&rt::g(n::G_PRAISE_WORD), &v_word)? || rt::contains(&rt::g(n::G_NOTHING_WORD), &v_word)? || rt::contains(&rt::g(n::G_FILLER_WORD), &v_word)? || (rt::contains(&rt::g(n::G_A_QUALITY_WORD), &v_word)? && !rt::truthy(&v_with_quality))) {
            continue 'l132;
        }
        if (rt::truthy(&v_verb) && (rt::eq(&v_word, &v_verb) || rt::truthy(&rt::method(&v_word, "startswith", &[v_verb.clone()], &[])?) || rt::truthy(&rt::method(&v_verb, "startswith", &[v_word.clone()], &[])?))) {
            continue 'l132;
        }
        if (!rt::contains(&rt::g(n::G_DETERMINER_BEFORE_DETAIL), &rt::index(&v_raw, &rt::sub(&v_index, &V::Int(1))?)?)? && (rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_THIRD), &v_word)? || rt::truthy(&self::_the_clause_s_verb(&[v_raw.clone(), v_index.clone()])?) || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 31).clone()], &[])?)))) {
            continue 'l132;
        }
        if rt::contains(&v_already, &v_word)? {
            continue 'l132;
        }
        if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_raw)?))? && rt::eq_str(&rt::index(&v_raw, &rt::add(&v_index, &V::Int(1))?)?, "to")) {
            continue 'l132;
        }
        v_behind = if rt::truthy(&v_index) { rt::index(&v_raw, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::contains(&rt::g(n::G_A_PLACE_IN_IT), &v_word)? && rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_raw)?))? && rt::eq_str(&rt::index(&v_raw, &rt::add(&v_index, &V::Int(1))?)?, "of") && rt::contains(&rt::g(n::G_BACK_POINTS), &rt::index(&v_raw, &rt::add(&v_index, &V::Int(2))?)?)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if rt::contains(rt::k(K + 34), &v_behind)? {
            return Ok(rt::add(&rt::add(&v_behind, rt::k(K + 4 /*   */))?, &v_word)?);
        }
        v_whole = self::_named_whole(&[v_raw.clone(), v_index.clone()])?;
        if rt::truthy(&v_whole) {
            return Ok(v_whole.clone());
        }
        if (!rt::contains(&v_wanted, &v_word)? && !rt::truthy(&self::_named_in(&[crate::memory::last_bot(&[{ let o134 = v_memory.clone(); if rt::truthy(&o134) { o134 } else { V::dict(rt::Dict::default()) } }])?, v_word.clone()])?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(v_word.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_part_named: rt::Sig = rt::Sig { name: "_the_part_named", params: &["text", "memory", "with_quality"], positional: 3, vararg: false, kwarg: false };

/// Whether the part the line names is a quality word and nothing else ("a new"), or False.
///
/// A quality word says what the thing is like and names no piece of what the answer says about
/// it, so such a line names no part at all. The caller still has to know that a part *was* read
/// there: a repeat of a question the answer already covers must be answered as a repeat, not
/// stood down to a search hedge, and reading the line the old way says which lines those are.
pub fn _only_a_quality_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    v_named = self::_the_detail_named(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l135: Vec<V> = Vec::new();
    for x136 in rt::iter(&rt::split(&v_named)?)? {
    let v_word = x136;
    if !!rt::contains(&rt::g(n::G_DETERMINERS), &v_word)? { continue; }
    l135.push(v_word.clone());
    }
l135 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r139 = true;
    'g139: for x140 in rt::iter(&v_words)? {
    let v_word = x140;
    if !rt::contains(&rt::g(n::G_A_QUALITY_WORD), &v_word)? { r139 = false; break 'g139; }
    }
r139 })));
}
static SIG__only_a_quality_name: rt::Sig = rt::Sig { name: "_only_a_quality_name", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The determiner and the words between it and `raw[index]`, when they name one part, or "".
///
/// Only a determiner close in front of the word counts, and only when every word between them is
/// a plain one: a preposition, a back-pointing word or a verb means the line has moved on, and the
/// word on its own is what it is.
pub fn _named_whole(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_back = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_raw)?))? && rt::contains(&rt::g(n::G_BACK_POINTS), &rt::index(&v_raw, &rt::add(&v_index, &V::Int(1))?)?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_head = rt::index(&v_raw, &v_index)?;
    if (rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_head)? || rt::contains(&rt::g(n::G_NEGATORS), &v_head)? || (rt::gt(&V::int(rt::len(&v_head)?), &V::Int(4))? && rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 35).clone()], &[])?))) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r141 = false;
    'g141: for x142 in rt::iter(&rt::slice(&v_raw, &rt::b(B::max, &[rt::sub(&rt::sub(&v_index, &rt::g(n::G_MODIFIER_WORDS))?, &V::Int(1))?, V::Int(0)], &[])?, &v_index, &V::None)?)? {
    let v_word = x142;
    if rt::contains(&rt::g(n::G_NEGATORS), &v_word)? { r141 = true; break 'g141; }
    }
r141 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l144: for x143 in rt::iter(&rt::b(B::range, &[rt::sub(&v_index, &V::Int(1))?, rt::b(B::max, &[rt::sub(&rt::sub(&v_index, &V::Int(1))?, &rt::g(n::G_MODIFIER_WORDS))?, V::Int(-1)], &[])?, V::Int(-1)], &[])?)? {
        v_back = x143;
        v_word = rt::index(&v_raw, &v_back)?;
        v_before = if rt::truthy(&v_back) { rt::index(&v_raw, &rt::sub(&v_back, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        if rt::contains(&rt::g(n::G_DETERMINER_BEFORE_DETAIL), &v_before)? {
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_raw, &rt::sub(&v_back, &V::Int(1))?, &rt::add(&v_index, &V::Int(1))?, &V::None)?], &[])?);
        }
        if (rt::contains(&rt::g(n::G_STOP_BEFORE_A_PART), &v_word)? || rt::contains(&rt::g(n::G_BACK_POINTS), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_DETAIL), &v_word)? || rt::contains(&rt::g(n::G_FILLER_WORD), &v_word)? || rt::contains(&rt::g(n::G_NOTHING_WORD), &v_word)? || rt::contains(&rt::g(n::G_PRAISE_WORD), &v_word)? || rt::contains(&rt::g(n::G_NOT_IN_A_NAME), &v_word)? || rt::contains(&rt::g(n::G_A_QUALITY_WORD), &v_word)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if (rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)? || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 31).clone()], &[])?))) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__named_whole: rt::Sig = rt::Sig { name: "_named_whole", params: &["raw", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about the person themselves and asks nothing of the thing.
///
/// A follow-up that names no part of the answer and says how the person is ("i dont know why",
/// "im not sure why") has nothing to be told about: the card on the screen above is not a second
/// answer, and reading part of it out again is the bot talking at somebody who has just said
/// they do not know.
pub fn _their_own_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_raw = V::Undef;
    v_text = rt::str(&{ let o145 = v_text.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_HOW_IT_TURNED_OUT), "search", &[v_text.clone()], &[])?) || rt::truthy(&self::_ask_verb(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_raw = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_text)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_raw) && rt::contains(&rt::g(n::G_FIRST_PERSON), &rt::index(&v_raw, &V::Int(0))?)?)));
}
static SIG__their_own_state: rt::Sig = rt::Sig { name: "_their_own_state", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when `part` says the detail by name, so a lead-in may say the answer covers it.
///
/// A word of three letters or more is the detail itself when it is the word, whole: the check
/// used to need four letters, so "should i ring the vet" after the vet answer was told
/// "Nothing separate for the vet" by an answer whose every other word is about the vet. The
/// prefix reading is for the word that carries an ending ("bite" in "biting"), and it needs four
/// letters on both sides, because three is where "cat", "gas" and "bin" start matching things
/// that are not them.
pub fn _named_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_word = V::Undef;
    v_last = rt::index(&{ let o146 = rt::split(&v_detail)?; if rt::truthy(&o146) { o146 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(-1))?;
    if rt::lt(&V::int(rt::len(&v_last)?), &V::Int(3))? {
        return Ok(V::Bool(false));
    }
    'l149: for x147 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o148 = v_part.clone(); if rt::truthy(&o148) { o148 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        v_word = x147;
        if rt::eq(&v_word, &v_last) {
            return Ok(V::Bool(true));
        }
        if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::ge(&V::int(rt::len(&v_last)?), &V::Int(4))? && (rt::truthy(&rt::method(&v_word, "startswith", &[rt::slice(&v_last, &V::None, &V::Int(4), &V::None)?], &[])?) || rt::truthy(&rt::method(&v_last, "startswith", &[rt::slice(&v_word, &V::None, &V::Int(4), &V::None)?], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__named_in: rt::Sig = rt::Sig { name: "_named_in", params: &["part", "detail"], positional: 2, vararg: false, kwarg: false };

/// Two words that are the same thing for this purpose: equal, or one carrying the other.
///
/// "snails" and "snail" are one thing; "slug" and "slugs" are; "clean" and "cleaner" are not
/// compared here, because the caller only passes words long enough for the stem to matter.
pub fn similar(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    if rt::eq(&v_word, &v_other) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::lt(&V::int(rt::len(&v_other)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o150 = rt::method(&v_word, "startswith", &[v_other.clone()], &[])?; if rt::truthy(&o150) { o150 } else { rt::method(&v_other, "startswith", &[v_word.clone()], &[])? } });
}
static SIG_similar: rt::Sig = rt::Sig { name: "similar", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// The words the entry that has just answered is keyed on, all of them.
///
/// Kept on the answer itself (`bot/memory/topics.remember_answer`), so a line naming another of
/// the things that entry answers can be recognised without looking the entry up again.
pub fn _entry_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_others = V::Undef;
    let mut v_words = V::Undef;
    let mut v_record = V::Undef;
    let mut v_key = V::Undef;
    v_kept = V::list(vec![]);
    v_answer = rt::get(&{ let o152 = v_memory.clone(); if rt::truthy(&o152) { o152 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 36 /* entry_answer */))?;
    if rt::isa(&v_answer, &[B::dict]) {
        let _ = rt::method(&v_kept, "append", &[v_answer.clone()], &[])?;
    }
    v_others = rt::get(&{ let o154 = v_memory.clone(); if rt::truthy(&o154) { o154 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* entry_answers */))?;
    if rt::isa(&v_others, &[B::list]) {
        let _ = rt::method(&v_kept, "extend", &[rt::generator({ let mut l155: Vec<V> = Vec::new();
        for x156 in rt::iter(&v_others)? {
        let v_record = x156;
        if !rt::isa(&v_record, &[B::dict]) { continue; }
        l155.push(v_record.clone());
        }
l155 })], &[])?;
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l158: for x157 in rt::iter(&v_kept)? {
        v_record = x157;
        'l161: for x159 in rt::iter(&{ let o160 = rt::get(&v_record, rt::k(K + 38 /* keys */))?; if rt::truthy(&o160) { o160 } else { rt::k(K + 8).clone() } })? {
            v_key = x159;
            let _ = rt::method(&v_words, "update", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&v_key))?], &[])?], &[])?;
        }
    }
    return Ok(v_words.clone());
}
static SIG__entry_words: rt::Sig = rt::Sig { name: "_entry_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words the person typed, given a reading with an earlier turn in front of it.
///
/// The turn's own line is widened for a follow-up by putting the conversation's topic in front
/// ("im learning to drive" + "how many lessons will i need"), and the knowledge base is then
/// handed a line nobody typed (see `chat._follow_up_reading`). Everything below reads the
/// person's own words for what the line names, so under that reading the topic comes back off
/// the front: "how much does a puppy cost how much does a tattoo cost" is the tattoo question,
/// and the puppy's answer is not about it.
pub fn _what_they_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_line = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::get(&v_memory, rt::k(K + 39 /* joined_read */))?)) {
        return Ok(v_text.clone());
    }
    v_read = if rt::isa(&rt::get(&v_memory, rt::k(K + 26 /* understood */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::dict(rt::Dict::default()) };
    v_topic = rt::strip(&rt::str(&{ let o163 = rt::get(&{ let o165 = rt::get(&v_read, rt::k(K + 23 /* leans_on */))?; if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))?; if rt::truthy(&o163) { o163 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_line = rt::strip(&rt::str(&{ let o166 = v_text.clone(); if rt::truthy(&o166) { o166 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::truthy(&v_topic) && rt::truthy(&rt::method(&rt::lower(&v_line)?, "startswith", &[rt::lower(&v_topic)?], &[])?)) {
        return Ok(rt::strip(&rt::slice(&v_line, &V::int(rt::len(&v_topic)?), &V::None, &V::None)?)?);
    }
    return Ok(v_text.clone());
}
static SIG__what_they_typed: rt::Sig = rt::Sig { name: "_what_they_typed", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer on the screen is about everything the line names.
///
/// A line can reach its entry only through the words of the last turn: "how do i clean my boots"
/// after the fruit-fly answer finds that answer on the word "clean", and the words of the line's
/// own - the boots - are in it nowhere. Then the paragraph is not the answer to this line, so it
/// is not handed back framed as a repeat of it either; nothing is said and another module speaks.
/// A detail the line names ("what about the biting") is the exception: the answer having nothing
/// separate for it is exactly what the lead-in is allowed to say.
///
/// The exception is for a part of the thing the answer is about, and not for a thing of its own.
/// "how much does a puppy cost" then "how much does a tattoo cost" is a price question about a
/// tattoo, and reading the tattoo as a detail let the puppy's answer pass as one that covers the
/// line, so the person was told "There is nothing separate on a tattoo". A line whose own subject
/// is not the subject the answer is about (`_asks_of_another_subject`) names a thing, not a part.
pub fn _covered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_words = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o167 = v_reply.clone(); if rt::truthy(&o167) { o167 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_read = v_understood.clone();
    if !rt::isa(&v_read, &[B::dict]) {
        v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o169 = v_memory.clone(); if rt::truthy(&o169) { o169 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* understood */))? } else { V::None };
    }
    v_typed = self::_what_they_typed(&[v_text.clone(), v_memory.clone()])?;
    v_detail = if rt::truthy(&self::_asks_of_another_subject(&[v_typed.clone(), v_read.clone()])?) { rt::k(K + 0 /*  */).clone() } else { self::_the_detail_named(&[v_typed.clone(), v_memory.clone(), V::Bool(false)])? };
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o170 = v_text.clone(); if rt::truthy(&o170) { o170 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if { let mut r171 = false;
    'g171: for x172 in rt::iter(&v_words)? {
    let v_word = x172;
    if rt::contains(&rt::g(n::G_BACK_POINTS), &v_word)? { r171 = true; break 'g171; }
    }
r171 } {
        return Ok(V::Bool(true));
    }
    v_verb = self::_ask_verb(&[v_text.clone()])?;
    v_entry = self::_entry_words(&[v_memory.clone()])?;
    'l174: for x173 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
        v_word = x173;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? || rt::contains(&rt::split(&v_detail)?, &v_word)?) {
            continue 'l174;
        }
        if (rt::truthy(&v_verb) && (rt::eq(&v_word, &v_verb) || rt::truthy(&rt::method(&v_word, "startswith", &[v_verb.clone()], &[])?) || rt::truthy(&rt::method(&v_verb, "startswith", &[v_word.clone()], &[])?))) {
            continue 'l174;
        }
        if rt::contains(&rt::g(n::G_ASKING_VERBS), &v_word)? {
            continue 'l174;
        }
        if { let mut r175 = false;
        'g175: for x176 in rt::iter(&v_said)? {
        let v_other = x176;
        if rt::truthy(&self::similar(&[v_word.clone(), v_other.clone()])?) { r175 = true; break 'g175; }
        }
r175 } {
            continue 'l174;
        }
        if { let mut r177 = false;
        'g177: for x178 in rt::iter(&v_entry)? {
        let v_other = x178;
        if rt::truthy(&self::similar(&[v_word.clone(), v_other.clone()])?) { r177 = true; break 'g177; }
        }
r177 } {
            continue 'l174;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__covered: rt::Sig = rt::Sig { name: "_covered", params: &["text", "reply", "memory", "understood"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks its own question about a thing the answer on the screen never names.
///
/// "how much does a puppy cost" then "how much does a tattoo cost" reached the puppy's price row
/// through the conversation and handed the puppy paragraph back framed as the answer to a tattoo:
/// "Nothing separate for a tattoo - it is the same advice: A puppy is about 800 to 3,000 pounds".
/// The line has a subject of its own - a thing, not a part of the thing in hand - and the answer
/// is about another thing altogether, so it is not this line's answer however it is framed. A
/// friend says what they do not know (STYLE.md prefers the honest hedge to an answer that does
/// not fit), so the module stands down and the composer's own line takes the turn.
///
/// The thing has to be named by the line, as a thing (`_the_detail_named` gives "a tattoo",
/// "the passport"), and it has to be unknown to both the answer and the row that gave it. Two
/// questions lean on the answer without naming anything of their own and keep it:
/// - "how much should i expect to pay" after the brakes failed an MOT is the brake price; every
///   word of it is asking, so it names no thing at all;
/// - "how much should i budget for a van" is the money-plan card's line on the word budget, and
///   a row keyed on a word the line asks by name is answering it, whether or not it says the
///   line's other word.
///
/// Only a question, too: a line that names a thing and asks nothing ("its an old oak floor")
/// leans on the answer without asking anything of it, and the acknowledgement is the right reply.
pub fn _a_question_about_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_own = a[4].clone();
    let mut v_item = a[5].clone();
    let mut v_typed = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_held = V::Undef;
    let mut v_named = V::Undef;
    if rt::truthy(&v_own) {
        return Ok(V::Bool(false));
    }
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::Bool(false));
    }
    v_typed = self::_what_they_typed(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::_asks_of_another_subject(&[v_typed.clone(), v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_thing = self::_the_detail_named(&[v_typed.clone(), v_memory.clone(), V::Bool(false)])?;
    if !rt::eq(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(2)) {
        return Ok(V::Bool(false));
    }
    v_word = rt::index(&rt::split(&v_thing)?, &V::Int(-1))?;
    if { let mut r179 = false;
    'g179: for x180 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_reply)?], &[])?)? {
    let v_other = x180;
    if rt::truthy(&self::similar(&[v_word.clone(), v_other.clone()])?) { r179 = true; break 'g179; }
    }
r179 } {
        return Ok(V::Bool(false));
    }
    v_held = rt::b(B::set, &[self::_entry_words(&[v_memory.clone()])?], &[])?;
    if !rt::is_none(&v_item) {
        let z181 = self::_key_words(&[v_item.clone()])?;
        rt::ior(&mut v_held, &z181)?;
    }
    if { let mut r182 = false;
    'g182: for x183 in rt::iter(&v_held)? {
    let v_other = x183;
    if rt::truthy(&self::similar(&[v_word.clone(), v_other.clone()])?) { r182 = true; break 'g182; }
    }
r182 } {
        return Ok(V::Bool(false));
    }
    v_named = V::list({ let mut l184: Vec<V> = Vec::new();
    for x185 in rt::iter(&crate::memory::topics::keywords(&[v_typed.clone()])?)? {
    let v_one = x185;
    if !(rt::gt(&V::int(rt::len(&v_one)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_one)?) { continue; }
    l184.push(v_one.clone());
    }
l184 });
    if { let mut r186 = false;
    'g186: for x187 in rt::iter(&v_named)? {
    let v_one = x187;
    for x188 in rt::iter(&v_held)? {
    let v_other = x188;
    if rt::truthy(&self::similar(&[v_one.clone(), v_other.clone()])?) { r186 = true; break 'g186; }
    }
    }
r186 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_question_about_another_thing: rt::Sig = rt::Sig { name: "_a_question_about_another_thing", params: &["text", "reply", "understood", "memory", "own", "item"], positional: 6, vararg: false, kwarg: false };

/// `body` with a sentence-opening pronoun, article or verb put in lower case after a lead-in.
pub fn _small_letter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_first = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_bare = V::Undef;
    let w189 = rt::method(&v_body, "partition", &[rt::k(K + 4 /*   */).clone()], &[])?;
    let u189 = rt::unpack(&w189, 3)?;
    v_first = u189[0].clone();
    v__ = u189[1].clone();
    v_rest = u189[2].clone();
    v_bare = rt::method(&v_first, "rstrip", &[rt::k(K + 42 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_A_SMALL_OPENER), &rt::lower(&v_bare)?)? {
        return Ok(rt::add(&rt::lower(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (rt::truthy(&rt::method(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 43 /* (?<![A-Za-z])%s(?![A-Za-z]) */), &rt::b(B::re_escape, &[rt::lower(&v_bare)?], &[])?)?, v_rest.clone()], &[])?)) {
        return Ok(rt::add(&rt::lower(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(v_body.clone());
}
static SIG__small_letter: rt::Sig = rt::Sig { name: "_small_letter", params: &["body"], positional: 1, vararg: false, kwarg: false };

/// How many turns in a row the chat has just had this answer, counted before this one.
pub fn _times_the_answer_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_times = V::Undef;
    let mut v_turn = V::Undef;
    v_times = V::Int(0);
    'l192: for x190 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o191 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o191) { o191 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x190;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&self::_same_answer(&[v_reply.clone(), rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?)) {
            break 'l192;
        }
        let z193 = V::Int(1);
        rt::iadd(&mut v_times, &z193)?;
    }
    return Ok(v_times.clone());
}
static SIG__times_the_answer_was_said: rt::Sig = rt::Sig { name: "_times_the_answer_was_said", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// `part` with the detail in front of it, said as what it is: the subject, or the same advice.
pub fn _with_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_times = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_card = a[5].clone();
    let mut v_body = V::Undef;
    let mut v_underneath = V::Undef;
    let mut v_named = V::Undef;
    let mut v_pool = V::Undef;
    v_body = rt::strip(&rt::str(&{ let o194 = v_part.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_detail) || !rt::truthy(&v_body)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_underneath = crate::memory::again::the_same_thing_underneath(&[v_text.clone(), v_body.clone(), v_times.clone(), v_memory.clone()])?;
    if rt::truthy(&v_underneath) {
        return Ok(v_underneath.clone());
    }
    if rt::contains(&rt::g(n::G_NOT_A_DETAIL), &rt::index(&rt::split(&v_detail)?, &V::Int(-1))?)? {
        return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_AGAIN), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(crate::memory::again::n::G_AGAIN))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", v_body.clone())])?);
    }
    v_named = crate::memory::again::the_name_the_answer_says(&[v_body.clone(), v_detail.clone(), v_card.clone()])?;
    if (!rt::truthy(&v_named) && rt::truthy(&self::_a_yes_no_ask(&[v_memory.clone()])?)) {
        return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_AGAIN), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(crate::memory::again::n::G_AGAIN))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", v_body.clone())])?);
    }
    v_pool = if rt::truthy(&v_named) { rt::g(n::G_DETAIL_AGAIN) } else { rt::g(n::G_SAME_ADVICE) };
    return Ok(rt::method(&rt::index(&v_pool, &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&v_pool)?)], &[])?, &V::Int(1))?)?, "format", &[], &[("detail", { let o195 = v_named.clone(); if rt::truthy(&o195) { o195 } else { v_detail.clone() } }), ("reply", self::_small_letter(&[v_body.clone()])?)])?);
}
static SIG__with_detail: rt::Sig = rt::Sig { name: "_with_detail", params: &["detail", "part", "times", "text", "memory", "card"], positional: 6, vararg: false, kwarg: false };

/// True when the line asks yes or no ("would a service help").
pub fn _a_yes_no_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&{ let o196 = rt::get(&v_understood, rt::k(K + 30 /* asks */))?; if rt::truthy(&o196) { o196 } else { rt::k(K + 8).clone() } }, rt::k(K + 44 /* yesno */))?));
}
static SIG__a_yes_no_ask: rt::Sig = rt::Sig { name: "_a_yes_no_ask", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the rest of the answer rather than about a part of it.
pub fn _asks_for_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool({ let mut r197 = false;
    'g197: for x198 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
    let v_word = x198;
    if rt::contains(&rt::g(n::G_MORE_ASK), &v_word)? { r197 = true; break 'g197; }
    }
r197 }));
}
static SIG__asks_for_more: rt::Sig = rt::Sig { name: "_asks_for_more", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same answer for a line that names no part of it, said as nothing further, or "".
pub fn _nothing_more_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_times = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_short = V::Undef;
    let mut v_underneath = V::Undef;
    if !rt::truthy(&self::_asks_for_more(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_times = V::Int(0);
    'l201: for x199 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o200 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o200) { o200 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x199;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&self::_same_answer(&[v_reply.clone(), rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?)) {
            break 'l201;
        }
        let z202 = V::Int(1);
        rt::iadd(&mut v_times, &z202)?;
    }
    if !rt::truthy(&v_times) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_short = { let o203 = self::_in_short(&[v_reply.clone()])?; if rt::truthy(&o203) { o203 } else { v_reply.clone() } };
    v_underneath = crate::memory::again::the_same_thing_underneath(&[v_text.clone(), v_short.clone(), v_times.clone(), v_memory.clone()])?;
    if rt::truthy(&v_underneath) {
        return Ok(v_underneath.clone());
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_NOTHING_MORE), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(n::G_NOTHING_MORE))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", v_short.clone())])?);
}
static SIG__nothing_more_said_again: rt::Sig = rt::Sig { name: "_nothing_more_said_again", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The same answer given again for a detail named inside it, or None.
///
/// The answer is on the screen and the entry has nothing new, so the paragraph is not printed
/// twice word for word: the detail the line named is said in the lead-in, the way a friend
/// answers "what about the biting" with "same for the biting - plenty of chew toys".
pub fn _the_detail_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_detail = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_times = V::Undef;
    let mut v_underneath = V::Undef;
    let mut v_short = V::Undef;
    v_detail = self::_the_detail_named(&[v_text.clone(), v_memory.clone(), V::Bool(false)])?;
    if !rt::truthy(&v_detail) {
        v_picked = if rt::truthy(&crate::memory::narrow::kind_of(&[v_text.clone()])?) { self::_the_sentence_asked(&[v_reply.clone(), v_text.clone()])? } else { V::None };
        if (rt::isa(&v_picked, &[B::str]) && rt::truthy(&rt::strip(&v_picked)?) && !rt::eq(&crate::memory::narrow::flat(&[v_picked.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
            v_times = self::_times_the_answer_was_said(&[v_reply.clone(), v_memory.clone()])?;
            if rt::truthy(&v_times) {
                v_underneath = crate::memory::again::the_same_thing_underneath(&[v_text.clone(), v_picked.clone(), v_times.clone(), v_memory.clone()])?;
                if rt::truthy(&v_underneath) {
                    return Ok(v_underneath.clone());
                }
                return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_AGAIN), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(crate::memory::again::n::G_AGAIN))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", v_picked.clone())])?);
            }
        }
        return Ok(self::_nothing_more_said_again(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?);
    }
    v_times = self::_times_the_answer_was_said(&[v_reply.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_times) {
        return Ok(V::None);
    }
    v_short = { let o204 = crate::memory::narrow::narrow(&[v_reply.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?; if rt::truthy(&o204) { o204 } else { rt::k(K + 0 /*  */).clone() } };
    if (!rt::isa(&v_short, &[B::str]) || !rt::truthy(&rt::strip(&v_short)?) || rt::eq(&crate::memory::narrow::flat(&[v_short.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
        v_short = { let o205 = self::_repeat_short(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o205) { o205 } else { v_reply.clone() } };
    }
    return Ok(self::_with_detail(&[v_detail.clone(), v_short.clone(), v_times.clone(), v_text.clone(), v_memory.clone(), v_reply.clone()])?);
}
static SIG__the_detail_said_again: rt::Sig = rt::Sig { name: "_the_detail_said_again", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// `part` with the detail the line named in front of it, when the part is already on screen.
pub fn _detail_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_detail = V::Undef;
    let mut v_said = V::Undef;
    let mut v_times = V::Undef;
    let mut v_turn = V::Undef;
    v_detail = self::_the_detail_named(&[v_text.clone(), v_memory.clone(), V::Bool(false)])?;
    if (!rt::truthy(&v_detail) || !rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = crate::memory::narrow::flat(&[v_part.clone()])?;
    v_times = V::Int(0);
    'l208: for x206 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o207 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o207) { o207 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x206;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l208;
        }
        if (rt::truthy(&v_said) && rt::contains(&crate::memory::narrow::flat(&[rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?, &v_said)?) {
            let z209 = V::Int(1);
            rt::iadd(&mut v_times, &z209)?;
            continue 'l208;
        }
        break 'l208;
    }
    if !rt::truthy(&v_times) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_with_detail(&[v_detail.clone(), v_part.clone(), v_times.clone(), v_text.clone(), v_memory.clone(), self::_the_answer_on_screen(&[v_memory.clone()])?])?);
}
static SIG__detail_lead_in: rt::Sig = rt::Sig { name: "_detail_lead_in", params: &["text", "part", "memory"], positional: 3, vararg: false, kwarg: false };

/// The whole answer the person is looking at, which is the dictionary a lead-in may name from.
pub fn _the_answer_on_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    'l212: for x210 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o211 = v_turns.clone(); if rt::truthy(&o211) { o211 } else { rt::k(K + 8).clone() } }], &[])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x210;
        if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 2 /* bot */))?, &[B::str]) && rt::truthy(&rt::strip(&rt::index(&v_turn, rt::k(K + 2 /* bot */))?)?)) {
            return Ok(rt::index(&v_turn, rt::k(K + 2 /* bot */))?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_answer_on_screen: rt::Sig = rt::Sig { name: "_the_answer_on_screen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The part of the last answer, with the detail the line named in front of it when needed.
///
/// The part asked for is usually a sentence of the answer just given, so said plainly it is the
/// same sentence twice in a row - which STYLE.md says never to do. When the line named a detail
/// of the animal they told us about ("what about the chewing" after the chewing answer), that
/// detail is what the lead-in names.
pub fn _the_part_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_lead = V::Undef;
    if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?) && rt::truthy(&crate::memory::topics::a_detail_of_the_thing_we_hold(&[v_understood.clone(), v_memory.clone()])?)) {
        v_lead = self::_detail_lead_in(&[v_text.clone(), v_part.clone(), v_memory.clone()])?;
        if rt::truthy(&v_lead) {
            return Ok(v_lead.clone());
        }
    }
    return Ok(v_part.clone());
}
static SIG__the_part_said_again: rt::Sig = rt::Sig { name: "_the_part_said_again", params: &["part", "text", "understood", "memory"], positional: 4, vararg: false, kwarg: false };

/// True when the bot has just given this answer, with only a lead-in in front of it.
///
/// A composer may put a sentence of its own before an entry's body ("Nerves before an
/// interview are normal. Prepare four stories..."), and then the same answer comes back word
/// for word without the openings matching. A reply that a recent answer *ends* with is that
/// case. A reply the earlier answer only starts with is a part of it, which is how a follow-up
/// is answered ("How do I fix it?" gets the steps of the last answer).
pub fn _already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_bot = V::Undef;
    v_mine = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o213 = v_reply.clone(); if rt::truthy(&o213) { o213 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l216: for x214 in rt::iter(&rt::slice(&{ let o215 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o215) { o215 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
        v_turn = x214;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l216;
        }
        v_bot = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o217 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o217) { o217 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_bot) && (rt::eq(&v_bot, &v_mine) || rt::truthy(&rt::method(&v_bot, "endswith", &[v_mine.clone()], &[])?) || rt::truthy(&self::_the_same_sentences(&[v_bot.clone(), v_mine.clone()])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_said: rt::Sig = rt::Sig { name: "_already_said", params: &["reply", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

/// True when two replies are the same sentences with one of them moved to the front.
///
/// A row that declares the sentence it owes a whether-line (`lead=("yesno", sentence)`) answers
/// with that sentence first and the rest of the card after it, so the card that is on the screen
/// is the entry's own reply with its sentences in a different order. Read as a string that is not
/// the answer already given, and a follow-up about the card reaches it again as if new: "can i
/// compost cooked food" / "and bones?" lost "The same goes for the bones: no cooked food or meat"
/// and got the whole paragraph back instead.
pub fn _the_same_sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_others = V::Undef;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_mine) || rt::eq(&v_said, &v_mine)) {
        return Ok(V::Bool(false));
    }
    v_parts = V::list({ let mut l218: Vec<V> = Vec::new();
    for x219 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_part = x219;
    if !rt::truthy(&v_part) { continue; }
    l218.push(rt::lower(&v_part)?);
    }
l218 });
    v_others = V::list({ let mut l220: Vec<V> = Vec::new();
    for x221 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), v_mine.clone()], &[])?)? {
    let v_part = x221;
    if !rt::truthy(&v_part) { continue; }
    l220.push(rt::lower(&v_part)?);
    }
l220 });
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::eq(&V::int(rt::len(&v_parts)?), &V::int(rt::len(&v_others)?)) && rt::eq(&rt::b(B::sorted, &[v_parts.clone()], &[])?, &rt::b(B::sorted, &[v_others.clone()], &[])?))));
}
static SIG__the_same_sentences: rt::Sig = rt::Sig { name: "_the_same_sentences", params: &["said", "mine"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks who or what the bot is, not what the last answer was about.
pub fn _asks_who_the_bot_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = a[1].clone();
    v_text = { let o222 = v_text.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 0 /*  */).clone() } };
    if (rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_A_QUOTED_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WHO_IS_THE_BOT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 45 /* about_bot */))?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHO_IS_THE_BOT), "search", &[v_text.clone()], &[])?)));
}
static SIG__asks_who_the_bot_is: rt::Sig = rt::Sig { name: "_asks_who_the_bot_is", params: &["understood", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether this entry answers a length ask: its own key asks one and its answer gives one.
pub fn _answers_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    v_reply = rt::str(&{ let o223 = v_reply.clone(); if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_reply) || { let mut r224 = false;
    'g224: for x225 in rt::iter(rt::k(K + 46))? {
    let v_mark = x225;
    if rt::contains(&v_reply, &v_mark)? { r224 = true; break 'g224; }
    }
r224 }) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DEFINES_THE_UNIT), "match", &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH), "search", &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l228: for x226 in rt::iter(&{ let o227 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o227) { o227 } else { rt::k(K + 8).clone() } })? {
        v_part = x226;
        'l230: for x229 in rt::iter(&v_part)? {
            v_phrase = x229;
            if rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&v_phrase))?)?], &[])?, &rt::g(n::G_LENGTH_WORDS))? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__answers_a_length: rt::Sig = rt::Sig { name: "_answers_a_length", params: &["item", "reply"], positional: 2, vararg: false, kwarg: false };

/// The duration ask written out with the action the chat is on, when an entry answers it.
///
/// "how long will it take" after "im learning to drive" is the driving entry's question, and
/// neither the line nor the subject put back in ("how long will it take learning to drive")
/// reaches it. The written-out ask is only worth taking the turn when it lands somewhere: after
/// "i want to grow tomatoes" it asks "how long will it take to grow tomatoes?", no entry answers
/// that, and the turn then fell to repeating the answer before it ("Same as before: Give them
/// sun, a big pot...") where the person used to get an honest "that's beyond what I know well".
/// None when the line is not a duration ask, or the action it names has no answer.
pub fn _written_ask_with_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_written = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_found_reply = V::Undef;
    v_written = crate::memory::topics::written_out(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_written) {
        return Ok(V::None);
    }
    let r231: Result<(), rt::Exc> = 't231: {
        v_asked = rt::tr!('t231, crate::understanding::understand(&[v_written.clone(), v_memory.clone()]));
        let w232 = rt::tr!('t231, self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[v_asked.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.clone()]));
        let u232 = rt::tr!('t231, rt::unpack(&w232, 2));
        v_found = u232[0].clone();
        v_found_reply = u232[1].clone();
        if !rt::truthy(&rt::tr!('t231, self::_answers_a_length(&[v_found.clone(), v_found_reply.clone()]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e231) = r231 {
        {
            return Ok(V::None);
        }
    }
    return Ok(v_written.clone());
}
static SIG__written_ask_with_an_answer: rt::Sig = rt::Sig { name: "_written_ask_with_an_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The article a rewritten line puts in front of the thing: "the " or, for a name, nothing.
///
/// "im going to rome in june" then "is it expensive" is written out as "is rome expensive",
/// because a name takes no article. "is the rome expensive" is not only wrong English, it is
/// read as a different question: the price word is all the reading is about, so the domain the
/// answer is in (travel) is one the reading never touched, the day rate is passed over, and the
/// person gets the search hedge. Only the head of the subject is asked about, and only names the
/// store has met count as names - a place, a person, a pet, the person themselves.
pub fn _the_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_user = V::Undef;
    let mut v_names = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_found = V::Undef;
    v_head = rt::lower(&rt::method(&rt::index(&{ let o233 = rt::split(&v_subject)?; if rt::truthy(&o233) { o233 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?, "strip", &[rt::k(K + 48 /* .,!?;:'\" */).clone()], &[])?)?;
    if !rt::truthy(&v_head) {
        return Ok(rt::k(K + 49 /* the  */).clone());
    }
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(rt::k(K + 49 /* the  */).clone());
    }
    v_names = rt::b(B::set, &[], &[])?;
    'l235: for x234 in rt::iter(rt::k(K + 50))? {
        v_key = x234;
        v_value = rt::get(&v_user, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            let _ = rt::method(&v_names, "update", &[rt::generator({ let mut l236: Vec<V> = Vec::new();
            for x237 in rt::iter(&rt::split(&v_value)?)? {
            let v_word = x237;
            l236.push(rt::lower(&v_word)?);
            }
l236 })], &[])?;
        }
    }
    'l239: for x238 in rt::iter(rt::k(K + 51))? {
        v_key = x238;
        v_found = rt::get(&v_user, &v_key)?;
        if rt::isa(&v_found, &[B::list, B::tuple]) {
            'l241: for x240 in rt::iter(&v_found)? {
                v_value = x240;
                if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
                    let _ = rt::method(&v_names, "update", &[rt::generator({ let mut l242: Vec<V> = Vec::new();
                    for x243 in rt::iter(&rt::split(&v_value)?)? {
                    let v_word = x243;
                    l242.push(rt::lower(&v_word)?);
                    }
l242 })], &[])?;
                }
            }
        }
    }
    return Ok(if !rt::contains(&v_names, &v_head)? { rt::k(K + 49 /* the  */).clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_article: rt::Sig = rt::Sig { name: "_the_article", params: &["subject", "memory"], positional: 2, vararg: false, kwarg: false };

/// The follow-up written out with the thing it refers to: "how long will it take?" ->
/// "how long will the birthday cake take?". The line itself when it names its own subject.
pub fn _with_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_written = V::Undef;
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_said = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    v_written = self::_written_ask_with_an_answer(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_written) {
        return Ok(v_written.clone());
    }
    v_words = rt::split(&v_text)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))? {
        return Ok(v_text.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_YOU), "search", &[v_text.clone()], &[])?) {
        return Ok(v_text.clone());
    }
    v_subject = if rt::is_none(&v_about) { crate::memory::topics::subject(&[v_memory.clone()])? } else { v_about.clone() };
    if !rt::truthy(&v_subject) {
        return Ok(v_text.clone());
    }
    v_wanted = V::list({ let mut l244: Vec<V> = Vec::new();
    for x245 in rt::iter(&rt::split(&v_subject)?)? {
    let v_w = x245;
    l244.push(rt::lower(&rt::method(&v_w, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
    }
l244 });
    v_said = V::list({ let mut l246: Vec<V> = Vec::new();
    for x247 in rt::iter(&v_words)? {
    let v_w = x247;
    l246.push(rt::lower(&rt::method(&v_w, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
    }
l246 });
    if { let mut r248 = false;
    'g248: for x249 in rt::iter(&v_wanted)? {
    let v_word = x249;
    if rt::contains(&v_said, &v_word)? { r248 = true; break 'g248; }
    }
r248 } {
        return Ok(v_text.clone());
    }
    'l251: for x250 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w252 = x250;
        let u252 = rt::unpack(&w252, 2)?;
        v_i = u252[0].clone();
        v_word = u252[1].clone();
        if rt::contains(&rt::g(n::G_REFERRING), &v_word)? {
            let w253 = rt::add(&self::_the_article(&[v_subject.clone(), v_memory.clone()])?, &v_subject)?;
            rt::set_index(&v_words, &v_i, w253)?;
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?);
        }
    }
    return Ok(v_text.clone());
}
static SIG__with_subject: rt::Sig = rt::Sig { name: "_with_subject", params: &["text", "memory", "about"], positional: 3, vararg: false, kwarg: false };

/// "What temperature should the oven be?" -> "... for the birthday cake?".
pub fn _about_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_asks_which_one = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_wanted = V::Undef;
    v_asks_which_one = rt::method(&rt::g(crate::memory::n::G_KIND_ASK), "search", &[v_text.clone()], &[])?;
    if (rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(14))? || !(rt::truthy(&rt::method(&rt::g(n::G_PROPERTY), "search", &[v_text.clone()], &[])?) || rt::truthy(&v_asks_which_one))) {
        return Ok(v_text.clone());
    }
    v_subject = if rt::is_none(&v_about) { crate::memory::topics::subject(&[v_memory.clone()])? } else { v_about.clone() };
    if (!rt::truthy(&v_subject) || !rt::truthy(&crate::memory::topics::current(&[v_memory.clone()])?)) {
        return Ok(v_text.clone());
    }
    v_wanted = V::list({ let mut l254: Vec<V> = Vec::new();
    for x255 in rt::iter(&rt::split(&v_subject)?)? {
    let v_word = x255;
    l254.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
    }
l254 });
    if { let mut r256 = false;
    'g256: for x257 in rt::iter(&v_wanted)? {
    let v_word = x257;
    if rt::contains(&rt::lower(&v_text)?, &v_word)? { r256 = true; break 'g256; }
    }
r256 } {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&v_text, "rstrip", &[rt::k(K + 53 /* ?.!  */).clone()], &[])?, rt::k(K + 54 /*  for  */))?, &self::_the_article(&[v_subject.clone(), v_memory.clone()])?)?, &v_subject)?, rt::k(K + 55 /* ? */))?);
}
static SIG__about_subject: rt::Sig = rt::Sig { name: "_about_subject", params: &["text", "memory", "about"], positional: 3, vararg: false, kwarg: false };

/// Whether the entry answers for this kind of person, not just for the word in the line.
///
/// "can i give my son anything for a cold" reached the cool-bag entry on the words "can" and
/// "cold", and that entry says nothing about a son. Only an entry whose own key names the
/// person (a child, a baby, a toddler) is that person's answer.
pub fn _keyed_on_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_person = V::Undef;
    let mut v_child = V::Undef;
    if !rt::truthy(&v_who) {
        return Ok(V::Bool(false));
    }
    v_keys = self::_key_words(&[v_item.clone()])?;
    v_person = rt::method(&v_who, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    if rt::contains(&v_keys, &v_person)? {
        return Ok(V::Bool(true));
    }
    v_child = rt::const_set(rt::k(K + 56), true);
    return Ok({ let o258 = V::Bool(rt::meets(&v_keys, &v_child)?); if !rt::truthy(&o258) { o258 } else { V::Bool((rt::contains(&v_child, &v_person)? || rt::contains(rt::k(K + 57), &v_person)?)) } });
}
static SIG__keyed_on_the_person: rt::Sig = rt::Sig { name: "_keyed_on_the_person", params: &["item", "who"], positional: 2, vararg: false, kwarg: false };

/// The problem from "i need something for a headache" as a question, or "".
///
/// "something for a headache" -> "what helps headache": the entries are keyed on the problem and
/// an ask word, and this is the same ask in the words the tables use.
pub fn _something_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_SOMETHING_FOR), "search", &[self::_flat(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = V::list({ let mut l259: Vec<V> = Vec::new();
    for x260 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 58 /* \\s+ */).clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 59 /*  ?.! */).clone()], &[])?], &[])?)? {
    let v_word = x260;
    if !rt::truthy(&v_word) { continue; }
    l259.push(v_word.clone());
    }
l259 });
    'l261: loop {
        if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_SOMETHING_FOR_TAIL), &rt::index(&v_rest, &V::Int(-1))?)?) { break 'l261; }
        v_rest = rt::slice(&v_rest, &V::None, &V::Int(-1), &V::None)?;
    }
    'l262: loop {
        if !(rt::truthy(&v_rest) && rt::contains(rt::k(K + 60), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l262; }
        v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
    }
    if !{ let c263_0 = V::Int(1); let c263_1 = V::int(rt::len(&v_rest)?); rt::le(&c263_0, &c263_1)? && { let c263_2 = V::Int(6); rt::le(&c263_1, &c263_2)? } } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r264 = true;
    'g264: for x265 in rt::iter(&v_rest)? {
    let v_word = x265;
    if !(rt::contains(&rt::g(n::G__OCCASION_WORDS), &v_word)? || rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 61 /* \\d{1,3}(?:st|nd|rd|th)? */).clone(), v_word.clone()], &[])?)) { r264 = false; break 'g264; }
    }
r264 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::meets(&V::set({ let mut t266 = rt::Set::default();
    for x267 in rt::iter(&v_rest)? {
    let v_word = x267;
    let y266 = v_word.clone();
    rt::set_put(&mut t266, y266)?;
    }
t266 }), &rt::g(n::G_SOMETHING_FOR_PEOPLE))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&V::list({ let mut l268: Vec<V> = Vec::new();
    for x269 in rt::iter(&v_rest)? {
    let v_word = x269;
    if !(rt::contains(&v_word, rt::k(K + 62 /* pregnan */))? || rt::contains(&rt::g(n::G_SOMETHING_FOR_STATE), &v_word)?) { continue; }
    l268.push(v_word.clone());
    }
l268 })) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&V::list({ let mut l270: Vec<V> = Vec::new();
    for x271 in rt::iter(&v_rest)? {
    let v_word = x271;
    if !!rt::contains(&rt::g(n::G_SOMETHING_FOR_FILLER), &v_word)? { continue; }
    l270.push(v_word.clone());
    }
l270 })) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_rest.clone()], &[])?);
}
static SIG__something_for: rt::Sig = rt::Sig { name: "_something_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the store holds a plan to say back. A recall line with nothing kept stays here,
/// where the topic's advice is better than "you haven't told me a plan".
pub fn _keeps_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    v_known = { let o273 = rt::get(&{ let o275 = v_memory.clone(); if rt::truthy(&o275) { o275 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?; if rt::truthy(&o273) { o273 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool((rt::truthy(&rt::get(&v_known, rt::k(K + 63 /* plan */))?) || rt::truthy(&rt::get(&v_known, rt::k(K + 64 /* plans */))?))));
}
static SIG__keeps_a_plan: rt::Sig = rt::Sig { name: "_keeps_a_plan", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The follow-up with what the conversation is about put on the end: "where do i start"
/// after "I'm trying to save money" becomes "where do i start save money", which the knowledge
/// base can answer. Empty when there is nothing to add, so the line is left alone.
pub fn _with_subject_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_tails = V::Undef;
    v_tails = self::_subject_tails(&[v_text.clone(), v_memory.clone(), v_understood.clone()])?;
    return Ok(if rt::truthy(&v_tails) { rt::index(&v_tails, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__with_subject_tail: rt::Sig = rt::Sig { name: "_with_subject_tail", params: &["text", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// The line with the subject on the end, longest subject first, then shorter runs of it.
///
/// "what do i wear" after "a job interview at a warehouse on friday" is about the interview,
/// but the whole gist ("job interview warehouse friday") can land on an entry already
/// answered, so the shorter runs ("interview warehouse friday", "warehouse friday") are tried
/// too and the first one that finds a new entry is the one used.
pub fn _subject_tails(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_subject = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_tails = V::Undef;
    let mut v_start = V::Undef;
    let mut v_tail = V::Undef;
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = V::dict(rt::Dict::default());
    }
    if (!rt::truthy(&v_subject) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(10))? || rt::gt(&V::int(rt::len(&rt::split(&v_subject)?)?), &V::Int(4))?) {
        return Ok(V::list(vec![]));
    }
    if (rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "statement") || !rt::truthy(&rt::get(&v_understood, rt::k(K + 30 /* asks */))?)) {
        return Ok(V::list(vec![]));
    }
    if (rt::truthy(&rt::get(&v_understood, rt::k(K + 45 /* about_bot */))?) || rt::truthy(&rt::method(&rt::g(n::G_ABOUT_YOU), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 65 /* \\s*(?:what|which|how|who|when|where|why)\\b */).clone(), v_subject.clone(), V::Int(2)], &[])?) {
        return Ok(V::list(vec![]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RECALL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_MEMORY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_said = V::set({ let mut t277 = rt::Set::default();
    for x278 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x278;
    let y277 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t277, y277)?;
    }
t277 });
    if rt::meets(&v_said, &V::set({ let mut t279 = rt::Set::default();
    for x280 in rt::iter(&rt::split(&v_subject)?)? {
    let v_word = x280;
    let y279 = rt::lower(&v_word)?;
    rt::set_put(&mut t279, y279)?;
    }
t279 }))? {
        return Ok(V::list(vec![]));
    }
    v_words = rt::split(&v_subject)?;
    if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
        return Ok(V::list(vec![rt::add(&rt::add(&rt::method(&v_text, "rstrip", &[rt::k(K + 66 /* ?.,!  */).clone()], &[])?, rt::k(K + 4 /*   */))?, &rt::index(&v_words, &V::Int(0))?)?]));
    }
    v_tails = V::list(vec![]);
    'l282: for x281 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::b(B::max, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(0)], &[])?], &[])?)? {
        v_start = x281;
        v_tail = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_words, &v_start, &V::None, &V::None)?], &[])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(2))? {
            break 'l282;
        }
        let _ = rt::method(&v_tails, "append", &[rt::add(&rt::add(&rt::method(&v_text, "rstrip", &[rt::k(K + 66 /* ?.,!  */).clone()], &[])?, rt::k(K + 4 /*   */))?, &v_tail)?], &[])?;
    }
    return Ok(v_tails.clone());
}
static SIG__subject_tails: rt::Sig = rt::Sig { name: "_subject_tails", params: &["text", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// The subject without the words that say when or how many: "rome july" -> "rome".
///
/// "mum 80th" is a question about mum, and an entry about presents for a mum is the one to answer
/// it, so the number goes with the date.
pub fn _bare_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l283: Vec<V> = Vec::new();
    for x284 in rt::iter(&rt::split(&{ let o285 = v_subject.clone(); if rt::truthy(&o285) { o285 } else { rt::k(K + 0 /*  */).clone() } })?)? {
    let v_word = x284;
    if !(!rt::contains(&rt::g(n::G_WHEN_WORDS), &rt::lower(&v_word)?)? && !rt::truthy(&rt::method(&rt::g(n::G_HOLDING_A_NUMBER), "match", &[v_word.clone()], &[])?)) { continue; }
    l283.push(v_word.clone());
    }
l283 });
    return Ok({ let o287 = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?; if rt::truthy(&o287) { o287 } else { { let o286 = v_subject.clone(); if rt::truthy(&o286) { o286 } else { rt::k(K + 0 /*  */).clone() } } } });
}
static SIG__bare_subject: rt::Sig = rt::Sig { name: "_bare_subject", params: &["subject"], positional: 1, vararg: false, kwarg: false };

pub fn _the_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_MONTH), "search", &[{ let o288 = v_text.clone(); if rt::truthy(&o288) { o288 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_month: rt::Sig = rt::Sig { name: "_the_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the conversation is about going somewhere, so a month means a season there.
///
/// The last few user lines are read, not just the last one: "we're going to lisbon in may" is
/// followed by "it's me and my wife" often enough, and the trip is still the conversation.
pub fn _a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_text = V::Undef;
    v_lines = V::list(vec![{ let o289 = rt::get(&{ let o291 = crate::memory::topics::current(&[v_memory.clone()])?; if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))?; if rt::truthy(&o289) { o289 } else { rt::k(K + 0 /*  */).clone() } }]);
    v_recent = crate::memory::last_user(&[v_memory.clone(), V::Int(5)])?;
    let _ = rt::method(&v_lines, "extend", &[if rt::isa(&v_recent, &[B::list, B::tuple]) { v_recent.clone() } else { V::list(vec![v_recent.clone()]) }], &[])?;
    'l293: for x292 in rt::iter(&v_lines)? {
        v_text = x292;
        if (!rt::truthy(&v_text) || !rt::isa(&v_text, &[B::str])) {
            continue 'l293;
        }
        if { let mut r294 = false;
        'g294: for x295 in rt::iter(&{ let o296 = rt::get(&crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?, rt::k(K + 67 /* topics */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 8).clone() } })? {
        let v_topic = x295;
        if rt::contains(&rt::g(n::G_TRIP_TOPICS), &v_topic)? { r294 = true; break 'g294; }
        }
r294 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_trip: rt::Sig = rt::Sig { name: "_a_trip", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the subject carries a verb, so a preposition cannot be hung on it.
pub fn _a_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    return Ok(V::Bool({ let mut r297 = false;
    'g297: for x298 in rt::iter(&rt::split(&rt::str(&{ let o299 = v_subject.clone(); if rt::truthy(&o299) { o299 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x298;
    if rt::contains(&rt::g(n::G_FINITE), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 42 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)?)? { r297 = true; break 'g297; }
    }
r297 }));
}
static SIG__a_clause: rt::Sig = rt::Sig { name: "_a_clause", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// The entry a bare choosing question is about, with the reading and the reply.
///
/// "what should i see" after "i'm going to rome in july" is "what should i see in rome", which
/// the entries answer. Only tried when the line on its own found nothing, and the entry has to be
/// keyed by the thing itself, so nothing is answered about a neighbour. The reading comes back
/// with it because the entry builds its answer from that reading: the city guide needs the city.
pub fn _choosing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_a_clause = V::Undef;
    let mut v_prep = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_recent_user = V::Undef;
    let mut v_month = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_declined = V::Undef;
    let mut v_said = V::Undef;
    let mut v_modal = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_part = V::Undef;
    let mut v_honest = V::Undef;
    v_match = rt::method(&rt::g(n::G_CHOOSING), "search", &[rt::strip(&v_text)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_subject = self::_bare_subject(&[{ let o300 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o300) { o300 } else { rt::k(K + 0 /*  */).clone() } }])?;
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TIME_WORD), "match", &[rt::strip(&v_subject)?], &[])?) {
        return Ok(V::None);
    }
    v_a_clause = self::_a_clause(&[v_subject.clone()])?;
    v_prep = rt::index(&rt::g(n::G_PREPOSITION_OF), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 68 /* verb */).clone()], &[])?)?)?;
    v_shapes = V::list(vec![rt::add(&v_prep, rt::k(K + 69 /*  {s} */))?]);
    if rt::eq_str(&v_prep, "to") {
        let _ = rt::method(&v_shapes, "append", &[rt::k(K + 70 /* to a {s} */).clone()], &[])?;
    }
    v_recent_user = crate::memory::last_user(&[v_memory.clone(), V::Int(3)])?;
    v_recent_user = if rt::isa(&v_recent_user, &[B::list]) { rt::method(rt::k(K + 4 /*   */), "join", &[v_recent_user.clone()], &[])? } else { rt::str(&{ let o301 = v_recent_user.clone(); if rt::truthy(&o301) { o301 } else { rt::k(K + 0 /*  */).clone() } }) };
    v_month = { let o304 = self::_the_month(&[v_text.clone()])?; if rt::truthy(&o304) { o304 } else { { let o302 = self::_the_month(&[{ let o303 = crate::memory::topics::topic_text(&[v_memory.clone()])?; if rt::truthy(&o303) { o303 } else { rt::k(K + 0 /*  */).clone() } }])?; if rt::truthy(&o302) { o302 } else { self::_the_month(&[v_recent_user.clone()])? } } } };
    if (rt::truthy(&v_month) && rt::truthy(&self::_a_trip(&[v_memory.clone()])?)) {
        v_shapes = rt::add(&V::list({ let mut l305: Vec<V> = Vec::new();
        for x306 in rt::iter(&v_shapes)? {
        let v_shape = x306;
        l305.push(rt::add(&rt::add(&v_shape, rt::k(K + 71 /*  in  */))?, &v_month)?);
        }
l305 }), &v_shapes)?;
    }
    v_stem = rt::strip(&rt::method(&rt::method(&rt::g(n::G_CHOOSING_PRONOUN), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&v_text)?], &[])?, "rstrip", &[rt::k(K + 55 /* ? */).clone()], &[])?)?;
    v_declined = rt::b(B::set, &[], &[])?;
    v_said = V::None;
    'l308: for x307 in rt::iter(&rt::g(n::G_MODALS))? {
        v_modal = x307;
        v_asked = rt::method(&rt::g(n::G_MODAL), "sub", &[v_modal.clone(), v_stem.clone()], &[])?;
        'l312: for x309 in { let mut l310: Vec<V> = Vec::new();
        for x311 in rt::iter(&v_shapes)? {
        let v_shape = x311;
        l310.push(rt::add(&rt::add(&v_asked, rt::k(K + 4 /*   */))?, &rt::method(&v_shape, "format", &[], &[("s", v_subject.clone())])?)?);
        }
l310 }.into_iter() {
            v_fuller = x309;
            v_reading = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
            v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
            if (rt::is_none(&v_item) || rt::contains(&v_declined, &rt::getattr(&v_item, "id")?)?) {
                continue 'l312;
            }
            if !(rt::truthy(&self::_is_about(&[v_item.clone(), v_subject.clone()])?) || (rt::truthy(&v_month) && rt::truthy(&self::_a_trip(&[v_memory.clone()])?) && rt::truthy(&self::_is_about(&[v_item.clone(), v_month.clone()])?))) {
                continue 'l312;
            }
            if (rt::truthy(&v_a_clause) && !rt::truthy(&crate::knowledge::lookup::about_the_topic(&[v_item.clone(), v_reading.clone()])?)) {
                continue 'l312;
            }
            v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_reading.clone()])?;
            if !rt::truthy(&rt::strip(&v_reply)?) {
                let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
                continue 'l312;
            }
            if rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) {
                v_part = crate::memory::narrow::narrow(&[v_reply.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
                if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?) && !rt::eq(&crate::memory::narrow::flat(&[v_part.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?) && !rt::truthy(&self::_said_before(&[v_part.clone(), v_memory.clone(), V::Int(3)])?)) {
                    return Ok(V::tuple(vec![v_reading.clone(), v_item.clone(), v_part.clone()]));
                }
                if rt::is_none(&v_said) {
                    v_said = V::tuple(vec![v_reading.clone(), v_item.clone(), v_reply.clone()]);
                }
                continue 'l312;
            }
            return Ok(V::tuple(vec![v_reading.clone(), v_item.clone(), v_reply.clone()]));
        }
    }
    if (!rt::is_none(&v_said) && rt::truthy(&self::_asked_again(&[v_text.clone(), rt::index(&v_said, &V::Int(2))?, v_memory.clone()])?)) {
        let w313 = v_said.clone();
        let u313 = rt::unpack(&w313, 3)?;
        v_reading = u313[0].clone();
        v_item = u313[1].clone();
        v_reply = u313[2].clone();
        if rt::truthy(&self::_asks_only_the_length(&[v_text.clone()])?) {
            v_honest = self::_figure_missing(&[v_reply.clone(), v_text.clone()])?;
            if rt::truthy(&v_honest) {
                return Ok(V::tuple(vec![v_reading.clone(), v_item.clone(), v_honest.clone()]));
            }
        }
        return Ok(V::tuple(vec![v_reading.clone(), v_item.clone(), rt::method(&rt::index(&rt::g(n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", self::_in_short(&[v_reply.clone()])?)])?]));
    }
    return Ok(V::None);
}
static SIG__choosing: rt::Sig = rt::Sig { name: "_choosing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when every word of the line is this entry's own, a size, or the ask itself.
///
/// "how long for 250g" is the chicken question about another weight, so its rate answers it.
/// "how long do i roast a 2kg leg of lamb" names a thing this entry is not about, so the
/// chicken rate must not be worked out for it.
pub fn _only_a_size_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = self::_key_words(&[v_item.clone()])?;
    'l315: for x314 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
        v_word = x314;
        if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_AMOUNT), "search", &[v_word.clone()], &[])?) || rt::contains(&v_words, &v_word)?) {
            continue 'l315;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__only_a_size_of: rt::Sig = rt::Sig { name: "_only_a_size_of", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// The domain the chat is in and the word naming what it is choosing between.
///
/// The head of the first key part of the entry that answered the topic: "film" for a film
/// question, "meal" for a question about dinner. Nothing comes from the line itself, so a
/// qualifier that names no thing is only ever rewritten towards the thing already being chosen.
/// The topic is the line before this one: the store has already noted this line as the current
/// topic, so reading that back would only hand the qualifier its own words.
pub fn _choice_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_found = V::Undef;
    let mut v_item = V::Undef;
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    let mut v_word = V::Undef;
    let mut v_domain = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o316 = v_text.clone(); if rt::truthy(&o316) { o316 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    v_earlier = V::list({ let mut l317: Vec<V> = Vec::new();
    for x318 in rt::iter(&crate::memory::topics::context(&[v_memory.clone(), V::Int(3)])?)? {
    let v_one = x318;
    if !!rt::eq(&rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&v_one))?], &[])?)?, &v_line) { continue; }
    l317.push(v_one.clone());
    }
l317 });
    v_topic = if rt::truthy(&v_earlier) { rt::index(&v_earlier, &V::Int(-1))? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_topic) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    v_found = V::list(vec![]);
    v_item = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_topic.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    'l321: for x319 in rt::iter(&{ let o320 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o320) { o320 } else { rt::k(K + 8).clone() } })? {
        v_part = x319;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l323: for x322 in rt::iter(&v_options)? {
            v_option = x322;
            if rt::isa(&v_option, &[B::str]) {
                'l325: for x324 in rt::iter(&rt::slice(&rt::split(&v_option)?, &V::None, &V::Int(1), &V::None)?)? {
                    v_word = x324;
                    if !rt::contains(&v_found, &rt::lower(&v_word)?)? {
                        let _ = rt::method(&v_found, "append", &[rt::lower(&v_word)?], &[])?;
                    }
                }
            }
        }
        break 'l321;
    }
    v_domain = if !rt::is_none(&v_item) { rt::getattr(&v_item, "domain")? } else { V::None };
    return Ok(V::tuple(vec![v_domain.clone(), V::list({ let mut l326: Vec<V> = Vec::new();
    for x327 in rt::iter(&v_found)? {
    let v_word = x327;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l326.push(v_word.clone());
    }
l326 })]));
}
static SIG__choice_words: rt::Sig = rt::Sig { name: "_choice_words", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The qualifier line with one word of the choice added, one rewrite per candidate word.
pub fn _qualifier_rewrites(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rewrites = V::Undef;
    let mut v_word = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &rt::g(n::G_QUALIFIER_MAX_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_QUALIFIER_OPEN), "match", &[rt::lower(&v_clean)?], &[])?)) {
        return Ok(V::list(vec![]));
    }
    if !rt::truthy(&crate::memory::topics::current(&[v_memory.clone()])?) {
        return Ok(V::list(vec![]));
    }
    let w328 = self::_choice_words(&[v_text.clone(), v_memory.clone()])?;
    let u328 = rt::unpack(&w328, 2)?;
    v_domain = u328[0].clone();
    v_words = u328[1].clone();
    v_said = V::set({ let mut t329 = rt::Set::default();
    for x330 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x330;
    let y329 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t329, y329)?;
    }
t329 });
    v_rewrites = V::list(vec![]);
    'l332: for x331 in rt::iter(&v_words)? {
        v_word = x331;
        if !rt::contains(&v_said, &v_word)? {
            let _ = rt::method(&v_rewrites, "append", &[V::tuple(vec![rt::add(&rt::add(&rt::method(&v_clean, "rstrip", &[rt::k(K + 53 /* ?.!  */).clone()], &[])?, rt::k(K + 4 /*   */))?, &v_word)?, v_word.clone(), v_domain.clone()])], &[])?;
        }
    }
    return Ok(v_rewrites.clone());
}
static SIG__qualifier_rewrites: rt::Sig = rt::Sig { name: "_qualifier_rewrites", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the words after the negated word say what is missing, not what to leave out.
pub fn _a_lack_not_a_refusal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_word = V::Undef;
    'l334: for x333 in rt::iter(&rt::split(&rt::method(&rt::slice(&v_flat, &v_end, &V::None, &V::None)?, "strip", &[rt::k(K + 72 /*  .,!?;:'\" */).clone()], &[])?)?)? {
        v_word = x333;
        v_word = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 48 /* .,!?;:'\" */).clone()], &[])?)?;
        if (rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_CHOICE_NOUNS), &v_word)? && !rt::contains(&rt::g(n::G_SAID_POLITELY), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_lack_not_a_refusal: rt::Sig = rt::Sig { name: "_a_lack_not_a_refusal", params: &["flat", "end"], positional: 2, vararg: false, kwarg: false };

/// The word a line like "nothing funny" or "anything but a horror" rules out, if any.
pub fn _refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_flat = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o335 = v_text.clone(); if rt::truthy(&o335) { o335 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_match = rt::method(&rt::g(n::G_REFUSE_CHOICE), "match", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::method(&rt::g(n::G_REFUSE_OPEN), "match", &[v_flat.clone()], &[])?;
        if rt::truthy(&v_match) {
            if rt::truthy(&self::_a_lack_not_a_refusal(&[v_flat.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        } else {
            v_match = rt::method(&rt::g(n::G_REFUSE_WISH), "match", &[v_flat.clone()], &[])?;
            if (rt::truthy(&v_match) && rt::truthy(&self::_a_lack_not_a_refusal(&[v_flat.clone(), rt::method(&v_match, "end", &[], &[])?])?) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER_A_TASTE), "search", &[rt::slice(&v_flat, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        }
    }
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?;
    return Ok(if rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { v_word.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__refused: rt::Sig = rt::Sig { name: "_refused", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer says the refused thing is left out, not merely uses the same words.
///
/// "i dont like mushrooms what can i cook" reached the mushrooms row and was told "Wipe rather
/// than wash them", which is how the answer describes a pan: the refusal acknowledgement was
/// found in a sentence about something else, and the person who said they did not like the food
/// got a recipe for it. A real acknowledgement says it about the thing the line refused - "No
/// mushrooms then", "skip horror and gore", "without the cream" - so the phrase has to stand
/// next to the refused word to count.
pub fn _says_it_leaves_it_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_refused = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o336 = v_reply.clone(); if rt::truthy(&o336) { o336 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o337 = v_refused.clone(); if rt::truthy(&o337) { o337 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_text) || !rt::truthy(&v_word)) {
        return Ok(V::Bool(false));
    }
    v_named = rt::b(B::re_compile, &[rt::rem(rt::k(K + 73 /* \\b%s\\w*\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?], &[])?;
    'l339: for x338 in rt::iter(&rt::method(&rt::g(n::G_REFUSAL_ACK), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x338;
        if !rt::contains(&rt::g(n::G_WEAK_ACKS), &rt::method(&v_found, "group", &[V::Int(0)], &[])?)? {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&v_named, "search", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &V::Int(40))?, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&v_named, "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &V::Int(30))?], &[])?, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_it_leaves_it_out: rt::Sig = rt::Sig { name: "_says_it_leaves_it_out", params: &["reply", "refused"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is the thing the line ruled out and its answer does not skip it.
pub fn _hands_back_the_refusal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_refused = a[1].clone();
    let mut v_reply = V::Undef;
    if (!rt::truthy(&v_refused) || !rt::truthy(&self::_is_about(&[v_item.clone(), v_refused.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_about_a_lack(&[v_item.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_says_it_leaves_it_out(&[v_reply.clone(), v_refused.clone()])?)));
}
static SIG__hands_back_the_refusal: rt::Sig = rt::Sig { name: "_hands_back_the_refusal", params: &["item", "refused"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed on a thing being missing, not on choosing one.
pub fn _about_a_lack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    'l342: for x340 in rt::iter(&{ let o341 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o341) { o341 } else { rt::k(K + 8).clone() } })? {
        v_part = x340;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l344: for x343 in rt::iter(&v_options)? {
            v_option = x343;
            if (rt::isa(&v_option, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_LACK_OPEN), "match", &[rt::strip(&v_option)?], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_a_lack: rt::Sig = rt::Sig { name: "_about_a_lack", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Every word an entry says it is about.
pub fn _key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l347: for x345 in rt::iter(&{ let o346 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o346) { o346 } else { rt::k(K + 8).clone() } })? {
        v_part = x345;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l349: for x348 in rt::iter(&v_options)? {
            v_option = x348;
            'l351: for x350 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_option))?)?)? {
                v_word = x350;
                let _ = rt::method(&v_found, "add", &[{ let o352 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o352) { o352 } else { v_word.clone() } }], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__key_words: rt::Sig = rt::Sig { name: "_key_words", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when the line names something other than a person: the juice in "my son spilt juice
/// on it", the knee in "my knee keeps clicking".
pub fn _names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_ent = V::Undef;
    'l355: for x353 in rt::iter(&{ let o354 = rt::get(&v_understood, rt::k(K + 74 /* entities */))?; if rt::truthy(&o354) { o354 } else { V::list(vec![]) } })? {
        v_ent = x353;
        if (rt::isa(&v_ent, &[B::dict]) && !rt::contains(rt::k(K + 75), &rt::str(&{ let o356 = rt::get(&v_ent, rt::k(K + 76 /* type */))?; if rt::truthy(&o356) { o356 } else { rt::k(K + 0 /*  */).clone() } }))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_thing: rt::Sig = rt::Sig { name: "_names_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The thing the line itself opens with, when it opens with one.
///
/// A line can lean on the last topic and still start a subject of its own: after a friend who
/// keeps cancelling, "my knee keeps clicking, is that normal" is a knee question, and after a
/// bottle of wine it is still a knee question. Nothing is named here for a line that only asks
/// about the old thing ("how long will it take?", "he's allergic to nuts").
///
/// A person is not that subject when the line names a thing as well: "my son spilt juice on it"
/// after a sofa-cleaning turn is still a question about the juice, and the cleaning answer is the
/// right one. A person on their own ("my mum keeps forgetting things") is a subject, and it is
/// not the last topic.
pub fn _own_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_person = V::Undef;
    let mut v_ent = V::Undef;
    let mut v_at = V::Undef;
    let mut v_text = V::Undef;
    let mut v_boilerplate = V::Undef;
    let mut v_word = V::Undef;
    let mut v_span = V::Undef;
    let mut v_named = V::Undef;
    let mut v_second = V::Undef;
    v_person = rt::k(K + 0 /*  */).clone();
    'l359: for x357 in rt::iter(&{ let o358 = rt::get(&v_understood, rt::k(K + 74 /* entities */))?; if rt::truthy(&o358) { o358 } else { V::list(vec![]) } })? {
        v_ent = x357;
        if !rt::isa(&v_ent, &[B::dict]) {
            continue 'l359;
        }
        v_at = rt::get(&v_ent, rt::k(K + 77 /* at */))?;
        if (rt::isa(&v_at, &[B::int]) && { let c360_0 = V::Int(0); let c360_1 = v_at.clone(); rt::le(&c360_0, &c360_1)? && { let c360_2 = rt::g(n::G_OWN_THING_AT); rt::le(&c360_1, &c360_2)? } }) {
            v_text = rt::str(&{ let o361 = rt::get(&v_ent, rt::k(K + 40 /* text */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 0 /*  */).clone() } });
            if rt::eq_str(&rt::str(&{ let o362 = rt::get(&v_ent, rt::k(K + 76 /* type */))?; if rt::truthy(&o362) { o362 } else { rt::k(K + 0 /*  */).clone() } }), "person") {
                v_person = { let o363 = v_person.clone(); if rt::truthy(&o363) { o363 } else { v_text.clone() } };
                continue 'l359;
            }
            return Ok(v_text.clone());
        }
    }
    if rt::truthy(&v_person) {
        return Ok(if rt::truthy(&self::_names_a_thing(&[v_understood.clone()])?) { rt::k(K + 0 /*  */).clone() } else { v_person.clone() });
    }
    v_boilerplate = rt::split(&rt::str(&{ let o365 = rt::get(&v_understood, rt::k(K + 79 /* clean */))?; if rt::truthy(&o365) { o365 } else { { let o364 = rt::get(&v_understood, rt::k(K + 40 /* text */))?; if rt::truthy(&o364) { o364 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    'l367: for x366 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_boilerplate, &V::None, &rt::g(n::G_OWN_THING_SCAN), &V::None)?], &[])?)? {
        let w368 = x366;
        let u368 = rt::unpack(&w368, 2)?;
        v_at = u368[0].clone();
        v_word = u368[1].clone();
        if !rt::contains(&rt::g(n::G_POSSESSIVE), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?)? {
            continue 'l367;
        }
        if rt::ge(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_boilerplate)?))? {
            break 'l367;
        }
        v_span = V::list({ let mut l369: Vec<V> = Vec::new();
        for x370 in rt::iter(&rt::slice(&v_boilerplate, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?)? {
        let v_w = x370;
        l369.push(rt::lower(&rt::method(&v_w, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
        }
l369 });
        if (!rt::truthy(&v_span) || rt::contains(&rt::g(n::G_REFERRING), &rt::index(&v_span, &V::Int(0))?)?) {
            continue 'l367;
        }
        v_named = self::_thing_named_in(&[v_understood.clone(), v_span.clone()])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
        v_second = rt::method(&rt::index(&v_boilerplate, &rt::add(&v_at, &V::Int(1))?)?, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::lower(&v_second)?)? && rt::truthy(&self::_names_a_thing(&[v_understood.clone()])?)) {
            continue 'l367;
        }
        if rt::truthy(&v_second) {
            return Ok(rt::lower(&v_second)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__own_thing: rt::Sig = rt::Sig { name: "_own_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The thing the understanding engine named among these words, if it named one.
pub fn _thing_named_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_span = a[1].clone();
    let mut v_ent = V::Undef;
    let mut v_text = V::Undef;
    let mut v_i = V::Undef;
    'l373: for x371 in rt::iter(&{ let o372 = rt::get(&v_understood, rt::k(K + 74 /* entities */))?; if rt::truthy(&o372) { o372 } else { V::list(vec![]) } })? {
        v_ent = x371;
        if !rt::isa(&v_ent, &[B::dict]) {
            continue 'l373;
        }
        v_text = V::list({ let mut l374: Vec<V> = Vec::new();
        for x375 in rt::iter(&rt::split(&rt::str(&{ let o376 = rt::get(&v_ent, rt::k(K + 40 /* text */))?; if rt::truthy(&o376) { o376 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
        let v_w = x375;
        l374.push(rt::lower(&v_w)?);
        }
l374 });
        if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&v_text)?), &V::int(rt::len(&v_span)?))?) {
            continue 'l373;
        }
        'l378: for x377 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_span)?), &V::int(rt::len(&v_text)?))?, &V::Int(1))?], &[])?)? {
            v_i = x377;
            if !rt::eq(&rt::slice(&v_span, &v_i, &rt::add(&v_i, &V::int(rt::len(&v_text)?))?, &V::None)?, &v_text) {
                continue 'l378;
            }
            if (rt::eq_str(&rt::str(&{ let o379 = rt::get(&v_ent, rt::k(K + 76 /* type */))?; if rt::truthy(&o379) { o379 } else { rt::k(K + 0 /*  */).clone() } }), "person") && rt::truthy(&self::_names_a_thing(&[v_understood.clone()])?)) {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
            return Ok(rt::index(&v_text, &V::Int(-1))?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__thing_named_in: rt::Sig = rt::Sig { name: "_thing_named_in", params: &["understood", "span"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a thing the answer never mentions: a knee is not leftovers.
///
/// "my knee keeps clicking, is that normal" after a leftovers answer leaned on the last topic and
/// came back with the sentence about how long they keep, because "keeps" was the only word the
/// two lines had in common.
pub fn _new_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&v_own) {
        return Ok(V::Bool(false));
    }
    v_words = V::set({ let mut t380 = rt::Set::default();
    for x381 in rt::iter(&rt::split(&rt::str(&v_answer))?)? {
    let v_word = x381;
    let y380 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t380, y380)?;
    }
t380 });
    return Ok(V::Bool(!{ let mut r382 = false;
    'g382: for x383 in rt::iter(&rt::split(&rt::lower(&v_own)?)?)? {
    let v_word = x383;
    if (rt::contains(&v_words, &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? || rt::contains(&v_words, &v_word)?) { r382 = true; break 'g382; }
    }
r382 }));
}
static SIG__new_thing: rt::Sig = rt::Sig { name: "_new_thing", params: &["own", "answer"], positional: 2, vararg: false, kwarg: false };

/// What this run of answers has said, read as one answer.
///
/// A follow-up can follow a follow-up: "how do i make pancakes for four", "how many eggs is
/// that", "and how much flour". The third line names a thing from the first answer, not from
/// the short line just before it ("2 eggs." does not mention flour), so asking whether the
/// line names something new has to read the whole run, or every second follow-up looks like a
/// new question and drops to the fallback.
pub fn _the_run_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_extra = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    v_said = V::list(vec![rt::str(&{ let o384 = v_extra.clone(); if rt::truthy(&o384) { o384 } else { rt::k(K + 0 /*  */).clone() } })]);
    v_answered = V::Int(0);
    if rt::isa(&v_turns, &[B::list]) {
        'l386: for x385 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
            v_turn = x385;
            if !rt::isa(&v_turn, &[B::dict]) {
                break 'l386;
            }
            if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 16 /* module */))?, "answers") {
                if rt::truthy(&v_answered) {
                    break 'l386;
                }
                continue 'l386;
            }
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o388 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o388) { o388 } else { { let o387 = rt::get(&v_turn, rt::k(K + 6 /* reply */))?; if rt::truthy(&o387) { o387 } else { rt::k(K + 0 /*  */).clone() } } } })], &[])?;
            let z389 = V::Int(1);
            rt::iadd(&mut v_answered, &z389)?;
            if rt::ge(&v_answered, &V::Int(4))? {
                break 'l386;
            }
        }
    }
    return Ok(rt::join(rt::k(K + 4 /*   */), { let mut l390: Vec<V> = Vec::new();
    for x391 in rt::iter(&v_said)? {
    let v_part = x391;
    if !rt::truthy(&v_part) { continue; }
    l390.push(v_part.clone());
    }
l390 })?);
}
static SIG__the_run_said: rt::Sig = rt::Sig { name: "_the_run_said", params: &["memory", "extra"], positional: 2, vararg: false, kwarg: false };

/// The thing a subject names, when it names one: "my sourdough keeps going flat" is the
/// sourdough. A subject that names no thing ("im training for a marathon" is about the
/// training) gives nothing back, and the subject's own words are all the reading there is.
pub fn _head_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    return Ok(if rt::truthy(&v_subject) { self::_own_thing(&[crate::understanding::understand(&[v_subject.clone(), V::None])?])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__head_thing: rt::Sig = rt::Sig { name: "_head_thing", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// True when the entry's domain answers the topic the chat is on.
///
/// The thing in hand is read by the understanding engine ("my back hurts" is a health line) and
/// every knowledge domain declares the topics it answers (bot/knowledge.by_topic), so an entry
/// whose domain answers that topic is about the same kind of thing as the chat however few
/// words the two happen to share.
///
/// The thing in hand is the one the follow-up is about, and a turn that adds a detail moves the
/// topic onto the detail: "my back hurts" then "i use a strap already" then "do i need to see a
/// physio" is still a question about the back, but the topic the store is on by then is the
/// strap, which no health entry answers. A detail is recorded with the thing it is a detail of
/// (`of`, see bot/memory/topics), so the line is read back through that chain, which is what
/// `topics.carried_topic` does for the rest of the reader.
pub fn _the_same_kind_of_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_domain = V::Undef;
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    let mut v_about = V::Undef;
    let r392: Result<(), rt::Exc> = 't392: {
        v_domain = rt::str(&{ let o393 = rt::tr!('t392, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])); if rt::truthy(&o393) { o393 } else { rt::k(K + 0 /*  */).clone() } });
        if !rt::truthy(&v_domain) {
            return Ok(V::Bool(false));
        }
        v_record = { let o394 = if rt::truthy(&v_text) { rt::tr!('t392, crate::memory::topics::carried_topic(&[v_memory.clone(), v_text.clone()])) } else { V::None }; if rt::truthy(&o394) { o394 } else { rt::tr!('t392, crate::memory::topics::current(&[v_memory.clone()])) } };
        v_said = rt::str(&{ let o395 = rt::tr!('t392, rt::get(&{ let o397 = v_record.clone(); if rt::truthy(&o397) { o397 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))); if rt::truthy(&o395) { o395 } else { rt::k(K + 0 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            return Ok(V::Bool(false));
        }
        v_about = rt::str(&{ let o398 = rt::tr!('t392, rt::get(&{ let o400 = rt::tr!('t392, crate::understanding::understand(&[v_said.clone(), V::dict(rt::Dict::default())])); if rt::truthy(&o400) { o400 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* topic */))); if rt::truthy(&o398) { o398 } else { rt::k(K + 0 /*  */).clone() } });
        return Ok(V::Bool((rt::truthy(&v_about) && rt::tr!('t392, rt::contains(&rt::tr!('t392, rt::method(&rt::tr!('t392, crate::knowledge::by_topic(&[V::None])), "get", &[v_domain.clone(), rt::k(K + 8).clone()], &[])), &v_about)))));
        Ok(())
    };
    if let Err(e392) = r392 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_same_kind_of_thing: rt::Sig = rt::Sig { name: "_the_same_kind_of_thing", params: &["item", "memory", "text"], positional: 3, vararg: false, kwarg: false };

/// True when the entry the line reaches is about something the conversation is not.
///
/// A follow-up names no thing of its own, so it is answered on its bare words: "any other
/// ideas" is the key word of the quick-dinners entry and of nothing else, so a chat about films
/// got "Quick: tuna pasta in 15, macaroni cheese in 25". The check is on the words around the
/// line - the current topic's own words and the subject's - against the entry's: when the entry
/// shares none of them it is a different subject, and no wording makes that the answer.
pub fn _reaches_another_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_around = V::Undef;
    let mut v_keys = V::Undef;
    let r402: Result<(), rt::Exc> = 't402: {
        if !rt::truthy(&rt::tr!('t402, crate::memory::topics::is_follow_up(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::str(&{ let o403 = rt::tr!('t402, rt::get(&{ let o405 = rt::tr!('t402, crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])); if rt::truthy(&o405) { o405 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* topic */))); if rt::truthy(&o403) { o403 } else { rt::k(K + 0 /*  */).clone() } })) {
            return Ok(V::Bool(false));
        }
        if !rt::truthy(&if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t402, rt::get(&v_memory, rt::k(K + 1 /* turns */))) } else { V::None }) {
            return Ok(V::Bool(false));
        }
        v_around = V::set({ let mut t407 = rt::Set::default();
        for x408 in rt::tr!('t402, rt::iter(&{ let o409 = rt::tr!('t402, rt::get(&{ let o411 = rt::tr!('t402, crate::memory::topics::current(&[v_memory.clone()])); if rt::truthy(&o411) { o411 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* words */))); if rt::truthy(&o409) { o409 } else { rt::k(K + 8).clone() } })) {
        let v_word = x408;
        let y407 = rt::tr!('t402, rt::lower(&rt::str(&v_word)));
        rt::tr!('t402, rt::set_put(&mut t407, y407));
        }
t407 });
        let z412 = V::set({ let mut t413 = rt::Set::default();
        for x414 in rt::tr!('t402, rt::iter(&rt::tr!('t402, crate::memory::topics::keywords(&[{ let o415 = rt::tr!('t402, crate::memory::topics::subject(&[v_memory.clone()])); if rt::truthy(&o415) { o415 } else { rt::k(K + 0 /*  */).clone() } }])))) {
        let v_word = x414;
        let y413 = rt::tr!('t402, rt::lower(&rt::str(&v_word)));
        rt::tr!('t402, rt::set_put(&mut t413, y413));
        }
t413 });
        rt::tr!('t402, rt::ior(&mut v_around, &z412));
        if !rt::truthy(&v_around) {
            return Ok(V::Bool(false));
        }
        v_keys = rt::tr!('t402, rt::b(B::set, &[rt::tr!('t402, crate::memory::topics::keywords(&[rt::tr!('t402, rt::join(rt::k(K + 4 /*   */), { let mut l416: Vec<V> = Vec::new();
        for x417 in rt::tr!('t402, rt::iter(&rt::tr!('t402, self::_key_words(&[v_item.clone()])))) {
        let v_word = x417;
        l416.push(rt::str(&v_word));
        }
l416 }))]))], &[]));
        v_around = V::set({ let mut t418 = rt::Set::default();
        for x419 in rt::tr!('t402, rt::iter(&v_around)) {
        let v_word = x419;
        if !!rt::tr!('t402, rt::contains(&rt::g(n::G_VAGUE), &v_word)) { continue; }
        let y418 = v_word.clone();
        rt::tr!('t402, rt::set_put(&mut t418, y418));
        }
t418 });
        v_keys = V::set({ let mut t420 = rt::Set::default();
        for x421 in rt::tr!('t402, rt::iter(&v_keys)) {
        let v_word = x421;
        if !!rt::tr!('t402, rt::contains(&rt::g(n::G_VAGUE), &v_word)) { continue; }
        let y420 = v_word.clone();
        rt::tr!('t402, rt::set_put(&mut t420, y420));
        }
t420 });
        if rt::truthy(&rt::tr!('t402, self::_the_same_kind_of_thing(&[v_item.clone(), v_memory.clone(), v_text.clone()]))) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::tr!('t402, self::_a_definition_of_the_entry(&[v_text.clone(), v_item.clone()]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool((rt::truthy(&v_keys) && !rt::tr!('t402, rt::meets(&v_keys, &v_around)))));
        Ok(())
    };
    if let Err(e402) = r402 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__reaches_another_subject: rt::Sig = rt::Sig { name: "_reaches_another_subject", params: &["text", "item", "memory"], positional: 3, vararg: false, kwarg: false };

/// (the topic's key words, the domain of the entry that answers it, whether the line says what
/// the thing is) when this line is a detail about that topic, else (empty, "", False).
///
/// The third part is what tells a detail that names something of its own from a detail that only
/// says what was done: "i painted it green last year" says what the room is, and the salad in the
/// fridge was answering it; "i painted it last year" says what they did, and leaves the subject
/// to the chat - so the fence below is only thrown around the line that says what the thing is.
pub fn _off_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_allowed = V::Undef;
    let mut v_says_what_it_is = V::Undef;
    let mut v_word = V::Undef;
    let mut v_leans_on = V::Undef;
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_home = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::tuple(vec![rt::b(B::frozenset, &[], &[])?, rt::k(K + 0 /*  */).clone(), V::Bool(false)]));
    }
    v_text = { let o423 = rt::get(&v_understood, rt::k(K + 79 /* clean */))?; if rt::truthy(&o423) { o423 } else { { let o422 = rt::get(&v_understood, rt::k(K + 40 /* text */))?; if rt::truthy(&o422) { o422 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_detail = V::Bool((!rt::contains(&v_text, rt::k(K + 55 /* ? */))? && rt::truthy(&rt::method(&rt::g(n::G_DETAIL_OF), "search", &[v_text.clone()], &[])?)));
    v_asking = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ASK_OF), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OBJECT_PRONOUN), "search", &[v_text.clone()], &[])?)));
    if !(rt::truthy(&v_detail) || rt::truthy(&v_asking)) {
        return Ok(V::tuple(vec![rt::b(B::frozenset, &[], &[])?, rt::k(K + 0 /*  */).clone(), V::Bool(false)]));
    }
    v_allowed = rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g(n::G_REPORT_WORDS), &rt::g(n::G_DO_VERBS))?, &if rt::truthy(&v_asking) { rt::g(n::G_ASK_WORDS) } else { rt::b(B::frozenset, &[], &[])? })?, &if rt::truthy(&v_detail) { rt::g(n::G_SAID_OF_THE_THING) } else { rt::b(B::frozenset, &[], &[])? })?;
    v_says_what_it_is = V::Bool(false);
    'l425: for x424 in rt::iter(&crate::memory::topics::words(&[v_text.clone()])?)? {
        v_word = x424;
        if (rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) || rt::contains(&v_allowed, &v_word)? || rt::meets(&rt::sub(&crate::memory::topics::forms(&[v_word.clone()])?, &rt::set(vec![v_word.clone()])?)?, &v_allowed)?) {
            if (rt::truthy(&v_detail) && rt::contains(&rt::g(n::G_SAID_OF_THE_THING), &v_word)?) {
                v_says_what_it_is = V::Bool(true);
            }
            continue 'l425;
        }
        return Ok(V::tuple(vec![rt::b(B::frozenset, &[], &[])?, rt::k(K + 0 /*  */).clone(), V::Bool(false)]));
    }
    v_leans_on = rt::get(&v_understood, rt::k(K + 23 /* leans_on */))?;
    if !rt::isa(&v_leans_on, &[B::dict]) {
        return Ok(V::tuple(vec![rt::b(B::frozenset, &[], &[])?, rt::k(K + 0 /*  */).clone(), V::Bool(false)]));
    }
    v_said = rt::str(&{ let o426 = rt::get(&v_leans_on, rt::k(K + 40 /* text */))?; if rt::truthy(&o426) { o426 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::tuple(vec![rt::b(B::frozenset, &[], &[])?, rt::k(K + 0 /*  */).clone(), V::Bool(false)]));
    }
    v_last = if rt::isa(&rt::get(&v_memory, rt::k(K + 82 /* last_answer */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 82 /* last_answer */))? } else { V::dict(rt::Dict::default()) };
    v_domain = rt::str(&{ let o428 = rt::get(&v_last, rt::k(K + 80 /* domain */))?; if rt::truthy(&o428) { o428 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_domain) {
        v_home = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_said.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
        v_domain = rt::str(&{ let o429 = rt::b(B::getattr_, &[v_home.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o429) { o429 } else { rt::k(K + 0 /*  */).clone() } });
    }
    v_words = V::set({ let mut t430 = rt::Set::default();
    for x431 in rt::iter(&crate::memory::topics::keywords(&[v_said.clone()])?)? {
    let v_word = x431;
    if !(!rt::contains(&rt::g(n::G_REPORT_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_DO_VERBS), &v_word)? && !rt::contains(&rt::g(n::G_ASK_WORDS), &v_word)?) { continue; }
    let y430 = v_word.clone();
    rt::set_put(&mut t430, y430)?;
    }
t430 });
    return Ok(V::tuple(vec![rt::b(B::frozenset, &[v_words.clone()], &[])?, v_domain.clone(), v_says_what_it_is.clone()]));
}
static SIG__off_the_topic: rt::Sig = rt::Sig { name: "_off_the_topic", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is about neither the topic's words nor the topic's own kind of thing.
pub fn _from_another_domain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_off_topic = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_domain = V::Undef;
    let p432_0 = rt::index(&v_off_topic, &V::Int(0))?;
    let p432_1 = rt::index(&v_off_topic, &V::Int(1))?;
    v_words = p432_0;
    v_domain = p432_1;
    if (rt::truthy(&v_domain) && rt::eq(&rt::str(&{ let o433 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o433) { o433 } else { rt::k(K + 0 /*  */).clone() } }), &v_domain)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_names_a_topic_word(&[v_item.clone(), v_words.clone()])?)));
}
static SIG__from_another_domain: rt::Sig = rt::Sig { name: "_from_another_domain", params: &["item", "off_topic"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed on one of the words, in any of their forms.
///
/// Only the word itself or its stem: a looser match makes "plant" and "plan" the same thing,
/// and the meal plan came back as an answer about tomato plants that way.
pub fn _names_a_topic_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_word = V::Undef;
    v_keys = V::set({ let mut t434 = rt::Set::default();
    for x435 in rt::iter(&self::_key_words(&[v_item.clone()])?)? {
    let v_key = x435;
    let y434 = rt::lower(&rt::str(&v_key))?;
    rt::set_put(&mut t434, y434)?;
    }
t434 });
    'l437: for x436 in rt::iter(&v_wanted)? {
        v_word = x436;
        if (rt::contains(&v_keys, &v_word)? || rt::contains(&v_keys, &crate::memory::topics::stem(&[v_word.clone()])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_topic_word: rt::Sig = rt::Sig { name: "_names_a_topic_word", params: &["item", "wanted"], positional: 2, vararg: false, kwarg: false };

/// The words of the topic this line carries on from, without the words the line already
/// says and without the words that only say when: those name nothing the entry can be about.
pub fn _topic_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_record = V::Undef;
    v_said = rt::b(B::set, &[crate::memory::topics::content(&[v_line.clone()])?], &[])?;
    v_record = { let o439 = crate::memory::topics::carried_topic(&[{ let o441 = v_memory.clone(); if rt::truthy(&o441) { o441 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?; if rt::truthy(&o439) { o439 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::list({ let mut l442: Vec<V> = Vec::new();
    for x443 in rt::iter(&crate::memory::topics::content(&[{ let o444 = rt::get(&v_record, rt::k(K + 40 /* text */))?; if rt::truthy(&o444) { o444 } else { rt::k(K + 0 /*  */).clone() } }])?)? {
    let v_word = x443;
    if !(!rt::contains(&v_said, &v_word)? && !rt::contains(&rt::g(n::G_BARE_GENERIC), &v_word)? && !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)?) { continue; }
    l442.push(v_word.clone());
    }
l442 }));
}
static SIG__topic_words: rt::Sig = rt::Sig { name: "_topic_words", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words the topic lent this line when it was read with it.
///
/// The topic can be the last line, which says little ("something funny but not stupid"), or the
/// question two turns back that it belongs to ("what should I watch tonight"): the reading that
/// was widened is the one that knows which of them the ask is really on, so its added words are
/// what the entry has to be about.
pub fn _lent_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_wider = V::Undef;
    let mut v_added = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::str(&{ let o446 = rt::get(&v_reading, rt::k(K + 79 /* clean */))?; if rt::truthy(&o446) { o446 } else { { let o445 = rt::get(&v_reading, rt::k(K + 40 /* text */))?; if rt::truthy(&o445) { o445 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_said = rt::b(B::set, &[crate::memory::topics::content(&[v_line.clone()])?], &[])?;
    v_wider = crate::memory::topics::followup_reading(&[v_reading.clone(), { let o448 = v_memory.clone(); if rt::truthy(&o448) { o448 } else { V::dict(rt::Dict::default()) } }])?;
    v_added = if rt::isa(&v_wider, &[B::dict]) { rt::str(&{ let o450 = rt::get(&v_wider, rt::k(K + 79 /* clean */))?; if rt::truthy(&o450) { o450 } else { { let o449 = rt::get(&v_wider, rt::k(K + 40 /* text */))?; if rt::truthy(&o449) { o449 } else { rt::k(K + 0 /*  */).clone() } } } }) } else { rt::k(K + 0 /*  */).clone() };
    v_words = V::list({ let mut l451: Vec<V> = Vec::new();
    for x452 in rt::iter(&crate::memory::topics::content(&[v_added.clone()])?)? {
    let v_word = x452;
    if !!rt::contains(&v_said, &v_word)? { continue; }
    l451.push(v_word.clone());
    }
l451 });
    if !rt::truthy(&v_words) {
        return Ok(self::_topic_words(&[v_line.clone(), v_memory.clone()])?);
    }
    return Ok(V::list({ let mut l453: Vec<V> = Vec::new();
    for x454 in rt::iter(&v_words)? {
    let v_word = x454;
    if !(!rt::contains(&rt::g(n::G_BARE_GENERIC), &v_word)? && !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)?) { continue; }
    l453.push(v_word.clone());
    }
l453 }));
}
static SIG__lent_words: rt::Sig = rt::Sig { name: "_lent_words", params: &["reading", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when two words are the same word, endings and all: "friend" is not "friendship" but
/// "friend" and "friends" are, and "ruin" and "ruining" are.
pub fn _same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = a[1].clone();
    if rt::eq(&v_word, &v_said) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::lt(&V::int(rt::len(&v_said)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o455 = rt::method(&v_word, "startswith", &[v_said.clone()], &[])?; if rt::truthy(&o455) { o455 } else { rt::method(&v_said, "startswith", &[v_word.clone()], &[])? } });
}
static SIG__same_word: rt::Sig = rt::Sig { name: "_same_word", params: &["word", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the entry writes its answer from the reading instead of storing one.
///
/// The weather answers are a function of the place and the month ("May in Rome is usually about
/// 15 to 24C"), so the entry's own text has the topic's words nowhere in it: `hits` is empty
/// for every one of them however well the entry fits, and the check that an entry is about the
/// topic cannot be made against the reply. Such an entry is reached only by the place and the
/// month in the reading, which is the topic's own word, so it is about the topic by
/// construction - and without this, "whats the weather like there" after "im going to rome in
/// may" stopped being the figures and became "No live weather here, sorry" (main, where the
/// only match was the widening and the guard turned it down).
pub fn _writes_its_own_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    return Ok(rt::b(B::callable, &[rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?], &[])?);
}
static SIG__writes_its_own_reply: rt::Sig = rt::Sig { name: "_writes_its_own_reply", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when an entry reached only with the last topic belongs to the line's own words too.
///
/// A short question with no subject of its own is read with the topic, which is what makes
/// "what should I wear" an outfit question after a wedding. A question that names something of
/// its own ("what could I bake for a birthday") must not be carried off to whatever the last
/// turn was about: the entry has to be about one of the line's own words, in its keys or in
/// what it says. And a line asking what to *say* needs an entry about words, not about clothes.
pub fn _leans_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_line_words = V::Undef;
    let mut v_own = V::Undef;
    let mut v_vague = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_says = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_topic_text = V::Undef;
    let mut v_subject_of_the_topic = V::Undef;
    let mut v_about = V::Undef;
    let mut v_about_text = V::Undef;
    let mut v_lent = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_avoid = V::Undef;
    let mut v_named = V::Undef;
    let mut v_names_it = V::Undef;
    let mut v__it_says_it_is_not = V::Undef;
    let mut v_ask_side = V::Undef;
    v_line = { let o457 = rt::get(&v_reading, rt::k(K + 79 /* clean */))?; if rt::truthy(&o457) { o457 } else { { let o456 = rt::get(&v_reading, rt::k(K + 40 /* text */))?; if rt::truthy(&o456) { o456 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_line_words = crate::memory::topics::content(&[v_line.clone()])?;
    v_own = V::list({ let mut l458: Vec<V> = Vec::new();
    for x459 in rt::iter(&v_line_words)? {
    let v_word = x459;
    if !(!rt::contains(&rt::g(n::G_ASKING), &v_word)? && !rt::contains(&rt::g(n::G_BARE_GENERIC), &v_word)? && !rt::contains(&rt::g(n::G_ASKING_VERBS), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_MONTH_NAMES), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_SEASONS), &v_word)?) { continue; }
    l458.push(v_word.clone());
    }
l458 });
    v_vague = V::Bool((!rt::truthy(&v_own) && { let mut r462 = false;
    'g462: for x463 in rt::iter(&v_line_words)? {
    let v_word = x463;
    if rt::contains(&rt::g(n::G_BARE_GENERIC), &v_word)? { r462 = true; break 'g462; }
    }
r462 }));
    v_keyed = self::_key_words(&[v_item.clone()])?;
    v_says = rt::b(B::set, &[v_keyed.clone()], &[])?;
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::isa(&v_reply, &[B::str]) {
        let z464 = V::set({ let mut t465 = rt::Set::default();
        for x466 in rt::iter(&rt::split(&rt::lower(&v_reply)?)?)? {
        let v_word = x466;
        let y465 = rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 42 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
        rt::set_put(&mut t465, y465)?;
        }
t465 });
        rt::ior(&mut v_says, &z464)?;
    }
    v_topic = self::_topic_words(&[v_line.clone(), v_memory.clone()])?;
    v_carried = { let o467 = rt::get(&{ let o469 = crate::memory::topics::carried_topic(&[{ let o471 = v_memory.clone(); if rt::truthy(&o471) { o471 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?; if rt::truthy(&o469) { o469 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))?; if rt::truthy(&o467) { o467 } else { rt::k(K + 0 /*  */).clone() } };
    v_topic_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_carried))?)?], &[])?;
    v_subject_of_the_topic = if rt::truthy(&v_carried) { V::list({ let mut l472: Vec<V> = Vec::new();
    for x473 in rt::iter(&crate::memory::topics::key_subject(&[v_carried.clone(), v_memory.clone()])?)? {
    let v_word = x473;
    l472.push(rt::lower(&rt::str(&v_word))?);
    }
l472 }) } else { V::list(vec![]) };
    v_about = { let o474 = v_subject_of_the_topic.clone(); if rt::truthy(&o474) { o474 } else { v_topic.clone() } };
    v_about_text = { let o475 = rt::method(rt::k(K + 4 /*   */), "join", &[v_subject_of_the_topic.clone()], &[])?; if rt::truthy(&o475) { o475 } else { v_topic_text.clone() } };
    v_lent = self::_lent_words(&[v_reading.clone(), v_memory.clone()])?;
    v_hits = V::set({ let mut t476 = rt::Set::default();
    for x477 in rt::iter(&v_lent)? {
    let v_word = x477;
    if !{ let mut r478 = false;
    'g478: for x479 in rt::iter(&v_says)? {
    let v_other = x479;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_other.clone()])?) { r478 = true; break 'g478; }
    }
r478 } { continue; }
    let y476 = v_word.clone();
    rt::set_put(&mut t476, y476)?;
    }
t476 });
    v_avoid = { let o480 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 83 /* avoid */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o480) { o480 } else { rt::k(K + 8).clone() } };
    v_named = { let o481 = V::list({ let mut l482: Vec<V> = Vec::new();
    for x483 in rt::iter(&v_own)? {
    let v_word = x483;
    if !!rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)? { continue; }
    l482.push(v_word.clone());
    }
l482 }); if rt::truthy(&o481) { o481 } else { v_own.clone() } };
    v_names_it = V::Bool({ let mut r484 = false;
    'g484: for x485 in rt::iter(&v_named)? {
    let v_word = x485;
    for x486 in rt::iter(&v_keyed)? {
    let v_said = x486;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_said.clone()])?) { r484 = true; break 'g484; }
    }
    }
r484 });
    v__it_says_it_is_not = { static SIG: rt::Sig = rt::Sig { name: "_it_says_it_is_not", params: &["phrase"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_about = v_about.clone(); let v_about_text = v_about_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    v_phrase = rt::lower(&rt::strip(&v_phrase)?)?;
    if (!rt::truthy(&v_phrase) || rt::contains(&rt::g(n::G_FEELINGS), &v_phrase)?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o487 = V::Bool(rt::contains(&v_about, &v_phrase)?); if rt::truthy(&o487) { o487 } else { V::Bool((rt::contains(&v_phrase, rt::k(K + 4 /*   */))? && rt::contains(&v_about_text, &v_phrase)?)) } });
}) };
    if { let mut r488 = false;
    'g488: for x489 in rt::iter(&v_avoid)? {
    let v_word = x489;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    if rt::truthy(&rt::call(&v__it_says_it_is_not.clone(), &[v_word.clone()], &[])?) { r488 = true; break 'g488; }
    }
r488 } {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&v_own) {
        return Ok(V::Bool(rt::ge(&V::int(rt::len(&v_hits)?), &if rt::truthy(&v_vague) { V::Int(2) } else { V::Int(1) })?));
    }
    v_ask_side = V::list({ let mut l490: Vec<V> = Vec::new();
    for x491 in rt::iter(&v_own)? {
    let v_word = x491;
    if !!rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)? { continue; }
    l490.push(v_word.clone());
    }
l490 });
    if !rt::truthy(&v_ask_side) {
        return Ok(V::Bool(rt::truthy(&v_hits)));
    }
    if !{ let mut r492 = false;
    'g492: for x493 in rt::iter(&v_own)? {
    let v_word = x493;
    for x494 in rt::iter(&v_says)? {
    let v_said = x494;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_said.clone()])?) { r492 = true; break 'g492; }
    }
    }
r492 } {
        if !rt::truthy(&self::_a_money_question(&[v_own.clone(), v_keyed.clone()])?) {
            return Ok(V::Bool(false));
        }
    }
    if (!rt::truthy(&v_hits) && !rt::truthy(&self::_writes_its_own_reply(&[v_item.clone()])?) && rt::is_none(&crate::memory::topics::next_slot_reading(&[v_reading.clone(), { let o496 = v_memory.clone(); if rt::truthy(&o496) { o496 } else { V::dict(rt::Dict::default()) } }])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_line)?)?], &[])?, &rt::g(n::G_SPEECH))? && !rt::meets(&v_says, &rt::g(n::G_SPEECH))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__leans_on: rt::Sig = rt::Sig { name: "_leans_on", params: &["reading", "item", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the entry is about the thing, not about a neighbour: a stew is not a steak.
pub fn _is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    let mut v_named = V::Undef;
    let mut v_keys = V::Undef;
    v_words = { let o497 = V::list({ let mut l498: Vec<V> = Vec::new();
    for x499 in rt::iter(&rt::split(&v_subject)?)? {
    let v_word = x499;
    if !!rt::contains(&rt::g(n::G_DESCRIBING), &v_word)? { continue; }
    l498.push(v_word.clone());
    }
l498 }); if rt::truthy(&o497) { o497 } else { rt::split(&v_subject)? } };
    v_head = rt::index(&{ let o500 = v_words.clone(); if rt::truthy(&o500) { o500 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(-1))?;
    v_head = { let o501 = rt::method(&v_head, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o501) { o501 } else { v_head.clone() } };
    if (!rt::truthy(&v_head) || !rt::contains(&self::_key_words(&[v_item.clone()])?, &v_head)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_head)? || (rt::gt(&V::int(rt::len(&v_head)?), &V::Int(4))? && rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 31).clone()], &[])?))) {
        v_named = V::list({ let mut l502: Vec<V> = Vec::new();
        for x503 in rt::iter(&v_words)? {
        let v_word = x503;
        if !(!rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)? && !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 31).clone()], &[])?))) { continue; }
        l502.push(v_word.clone());
        }
l502 });
        v_keys = self::_key_words(&[v_item.clone()])?;
        return Ok(V::Bool({ let mut r504 = false;
        'g504: for x505 in rt::iter(&v_named)? {
        let v_word = x505;
        if (rt::contains(&v_keys, &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? || rt::contains(&v_keys, &v_word)?) { r504 = true; break 'g504; }
        }
r504 }));
    }
    return Ok(V::Bool(true));
}
static SIG__is_about: rt::Sig = rt::Sig { name: "_is_about", params: &["item", "subject"], positional: 2, vararg: false, kwarg: false };

/// True when the line names no subject, only the property it asks about.
pub fn _only_a_property(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_words) && !rt::truthy(&V::list({ let mut l508: Vec<V> = Vec::new();
    for x509 in rt::iter(&v_words)? {
    let v_word = x509;
    if !!rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)? { continue; }
    l508.push(v_word.clone());
    }
l508 })))));
}
static SIG__only_a_property: rt::Sig = rt::Sig { name: "_only_a_property", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a property word in the line is the thing the line is about, not the ask.
///
/// "how long does a cold last" is the cold's question; "how cold is it" is the sky's. Only a
/// line that is otherwise all property words needs this test, so it is cheap.
pub fn _a_property_word_names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PROPERTY_WORD_THAT_NAMES_A_THING), "search", &[rt::str(&{ let o510 = v_text.clone(); if rt::truthy(&o510) { o510 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_property_word_names_a_thing: rt::Sig = rt::Sig { name: "_a_property_word_names_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what a thing costs and the entry is keyed on what a thing costs.
///
/// The keys, not the answer's words: a bike-buying entry says "worth" and "check" and talks about
/// a price in its answer, and it is not the price row the pronoun question is asking for.
pub fn _a_money_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own = a[0].clone();
    let mut v_keyed = a[1].clone();
    return Ok(V::Bool((rt::meets(&rt::b(B::set, &[v_own.clone()], &[])?, &rt::g(n::G_MONEY_ASK))? && rt::meets(&rt::b(B::set, &[v_keyed.clone()], &[])?, &rt::g(n::G_MONEY_ASK))?)));
}
static SIG__a_money_question: rt::Sig = rt::Sig { name: "_a_money_question", params: &["own", "keyed"], positional: 2, vararg: false, kwarg: false };

/// Keep what a follow-up can ask about again: the answer, what it is about, its turn.
///
/// `keys` is for an answer that came from no entry: the words the answer was chosen for, when
/// there is no entry to take them from.
pub fn _remember_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_keys = a[3].clone();
    let mut v_turns = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    let w513 = { let mut d511 = rt::Dict::default();
rt::dict_put(&mut d511, rt::k(K + 6 /* reply */).clone(), v_reply.clone())?;
rt::dict_put(&mut d511, rt::k(K + 38 /* keys */).clone(), rt::b(B::sorted, &[rt::bit_or(&self::_key_words(&[v_item.clone()])?, &rt::b(B::set, &[v_keys.clone()], &[])?)?], &[])?)?;
rt::dict_put(&mut d511, rt::k(K + 84 /* id */).clone(), rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?)?;
rt::dict_put(&mut d511, rt::k(K + 80 /* domain */).clone(), { let o512 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o512) { o512 } else { rt::k(K + 0 /*  */).clone() } })?;
rt::dict_put(&mut d511, rt::k(K + 85 /* turn */).clone(), if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) })?;
V::dict(d511) };
    rt::set_index(&v_memory, rt::k(K + 82 /* last_answer */), w513)?;
    Ok(V::None)
}
static SIG__remember_answer: rt::Sig = rt::Sig { name: "_remember_answer", params: &["memory", "item", "reply", "keys"], positional: 4, vararg: false, kwarg: false };

/// The answer just given, while the conversation is still about the same thing.
///
/// The answer has to be recent and from this module. A new topic ends the run, so "how long
/// should I rest it" after a knee statement cannot reach the potatoes from three turns back.
/// A detail line that stays on the subject ("my oven is fan assisted") does not end it: the
/// answer is still about what is being said when the entry and the line share a word.
pub fn _last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_here = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 82 /* last_answer */))?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 6 /* reply */))?)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_turn = rt::get(&v_record, rt::k(K + 85 /* turn */))?;
    if (!rt::isa(&v_turn, &[B::int]) || rt::lt(&v_turn, &V::Int(0))? || rt::ge(&v_turn, &V::int(rt::len(&v_turns)?))?) {
        return Ok(V::None);
    }
    if rt::gt(&rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_turn)?, &V::Int(4))? {
        return Ok(V::None);
    }
    v_said = if rt::isa(&rt::index(&v_turns, &v_turn)?, &[B::dict]) { rt::index(&v_turns, &v_turn)? } else { V::dict(rt::Dict::default()) };
    if !rt::eq_str(&rt::get(&v_said, rt::k(K + 16 /* module */))?, "answers") {
        return Ok(V::None);
    }
    v_topic = crate::memory::topics::current(&[v_memory.clone()])?;
    if (!rt::isa(&v_topic, &[B::dict]) || !rt::isa(&rt::get(&v_topic, rt::k(K + 85 /* turn */))?, &[B::int])) {
        return Ok(V::None);
    }
    if rt::gt(&rt::index(&v_topic, rt::k(K + 85 /* turn */))?, &v_turn)? {
        v_here = rt::b(B::set, &[crate::memory::topics::keywords(&[{ let o515 = rt::get(&v_topic, rt::k(K + 40 /* text */))?; if rt::truthy(&o515) { o515 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?;
        if !rt::meets(&v_here, &rt::b(B::set, &[{ let o516 = rt::get(&v_record, rt::k(K + 38 /* keys */))?; if rt::truthy(&o516) { o516 } else { rt::k(K + 8).clone() } }], &[])?)? {
            return Ok(V::None);
        }
    }
    return Ok(v_record.clone());
}
static SIG__last_answer: rt::Sig = rt::Sig { name: "_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for one part of the answer and names no subject of its own.
pub fn _asks_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "cause") && !rt::truthy(&crate::memory::topics::keywords(&[v_text.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&crate::memory::narrow::kind_of(&[v_text.clone()])?) {
        return Ok(self::_only_a_property(&[crate::memory::topics::keywords(&[v_text.clone()])?])?);
    }
    return Ok(crate::memory::narrow::asks_a_part(&[v_text.clone()])?);
}
static SIG__asks_part: rt::Sig = rt::Sig { name: "_asks_part", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the last answer that answers a yes/no about a thing it named, or None.
///
/// "will salt work" after the red-wine carpet answer is answered by the sentence that names
/// salt; the whole paragraph again is not, and a shrug is worse than both. The guards keep it
/// to a follow-up: a short line, a yes/no shape, and every word of the line but the ones about
/// the answer itself already in the answer, so a line naming a new thing ("will a dehumidifier
/// help") is left for the entries.
pub fn _the_sentence_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_said_so_far = V::Undef;
    let mut v_asked_fresh = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_other = V::Undef;
    let mut v_word = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_holding = V::Undef;
    let mut v_part = V::Undef;
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_reply = { let o517 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o517) { o517 } else { rt::k(K + 0 /*  */).clone() } };
    if (!rt::truthy(&rt::strip(&v_reply)?) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(7))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DIGIT_OR_SPAN), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_said_so_far = crate::memory::narrow::words_of(&[v_text.clone()])?;
    v_asked_fresh = rt::method(&rt::g(n::G_ASKING_FRESH), "intersection", &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), crate::memory::narrow::flat(&[v_text.clone()])?], &[])?], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_YES_NO_ABOUT_A_THING), "search", &[crate::memory::narrow::flat(&[v_text.clone()])?], &[])?) || (rt::le(&V::int(rt::len(&v_said_so_far)?), &V::Int(3))? && !rt::truthy(&v_asked_fresh))) {
        return Ok(V::None);
    }
    v_said = rt::bit_or(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?, &rt::b(B::set, &[{ let o518 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o518) { o518 } else { rt::k(K + 8).clone() } }], &[])?)?;
    let p519_0 = V::list(vec![]);
    let p519_1 = V::Bool(false);
    v_named = p519_0;
    v_other = p519_1;
    'l521: for x520 in rt::iter(&crate::memory::narrow::words_of(&[v_text.clone()])?)? {
        v_word = x520;
        if (rt::contains(&rt::g(n::G_ABOUT_THE_ANSWER), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
            continue 'l521;
        }
        if rt::contains(&v_said, &v_word)? {
            let _ = rt::method(&v_named, "append", &[v_word.clone()], &[])?;
        } else {
            v_other = V::Bool(true);
        }
    }
    if (!rt::truthy(&v_named) || rt::truthy(&v_other)) {
        return Ok(V::None);
    }
    v_sentences = crate::memory::quotes::sentences(&[v_reply.clone(), rt::g(n::G_SENTENCE)])?;
    v_holding = V::list({ let mut l522: Vec<V> = Vec::new();
    for x523 in rt::iter(&v_sentences)? {
    let v_one = x523;
    if !{ let mut r524 = true;
    'g524: for x525 in rt::iter(&v_named)? {
    let v_word = x525;
    if !rt::contains(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_one.clone()])?], &[])?, &v_word)? { r524 = false; break 'g524; }
    }
r524 } { continue; }
    l522.push(v_one.clone());
    }
l522 });
    if (!rt::eq(&V::int(rt::len(&v_holding)?), &V::Int(1)) || rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_part = rt::index(&v_holding, &V::Int(0))?;
    if rt::eq(&crate::memory::narrow::flat(&[v_part.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    if rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G_OPTION_TIMING), "findall", &[v_part.clone()], &[])?)?), &V::Int(2))? {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DEPENDENT_SENTENCE), "match", &[v_part.clone()], &[])?) || rt::lt(&V::int(rt::len(&v_part)?), &V::Int(40))?) {
        return Ok(V::None);
    }
    return Ok(self::_part_not_repeated(&[v_part.clone(), v_reply.clone(), v_memory.clone()])?);
}
static SIG__the_sentence_about: rt::Sig = rt::Sig { name: "_the_sentence_about", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the turn `back` from the end only handed part of the chat back, and nothing more.
///
/// Two shapes: the store saying the person's own detail back ("Got it - it's a worcester
/// bosch"), and the bot repeating a sentence of the answer before it ("A whistling boiler is
/// usually the same pump or a flow problem"). Neither is a new answer, so the ask behind it is
/// still about the answer before them.
pub fn _a_stock_acknowledgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_before = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    v_turn = rt::index(&v_turns, &rt::sub(&V::Int(-1), &v_back)?)?;
    if !rt::isa(&v_turn, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::strip(&rt::str(&{ let o526 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o526) { o526 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_ACK_MODULES), &rt::get(&v_turn, rt::k(K + 16 /* module */))?)? && rt::le(&V::int(rt::len(&rt::split(&v_reply)?)?), &rt::g(n::G_MOST_WORDS_OF_AN_ACK))?) {
        if rt::truthy(&rt::method(&rt::g(n::G_STOCK_ACKNOWLEDGEMENT), "match", &[v_reply.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    v_before = if rt::gt(&V::int(rt::len(&v_turns)?), &rt::add(&V::Int(1), &v_back)?)? { rt::index(&v_turns, &rt::sub(&V::Int(-2), &v_back)?)? } else { V::None };
    if rt::isa(&v_before, &[B::dict]) {
        v_earlier = crate::memory::narrow::flat(&[rt::str(&{ let o527 = rt::get(&v_before, rt::k(K + 2 /* bot */))?; if rt::truthy(&o527) { o527 } else { rt::k(K + 0 /*  */).clone() } })])?;
        v_said = crate::memory::narrow::flat(&[v_reply.clone()])?;
        if (rt::truthy(&v_earlier) && rt::truthy(&v_said) && rt::ge(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(4))? && rt::contains(&v_earlier, &v_said)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_stock_acknowledgement: rt::Sig = rt::Sig { name: "_a_stock_acknowledgement", params: &["turns", "back"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the last answer that says who to get, for a "who should I call", or None.
///
/// Only a line that is the asking and nothing else: a word of its own ("who should i call about
/// my car") names a thing the entries answer, and the sentence of an unrelated answer is a
/// worse reply than leaving the turn alone.
pub fn _the_person_to_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_spare = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_skipped = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_holding = V::Undef;
    let mut v_getting = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_stating = V::Undef;
    let mut v_up_front = V::Undef;
    let mut v_ordered = V::Undef;
    let mut v_named = V::Undef;
    let mut v_part = V::Undef;
    let mut v_stripped = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_WHO_TO_CALL), "search", &[crate::memory::narrow::flat(&[v_text.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_spare = V::list({ let mut l528: Vec<V> = Vec::new();
    for x529 in rt::iter(&crate::memory::narrow::words_of(&[v_text.clone()])?)? {
    let v_word = x529;
    if !(!rt::contains(&rt::g(n::G_WHO_ASK_WORDS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l528.push(v_word.clone());
    }
l528 });
    if rt::truthy(&v_spare) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq_str(&rt::get(&v_last, rt::k(K + 16 /* module */))?, "answers") {
        v_skipped = V::Int(0);
        'l530: loop {
            if !(rt::lt(&v_skipped, &rt::g(n::G_MOST_ACKS))? && rt::ge(&rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_skipped)?, &V::Int(0))? && rt::truthy(&self::_a_stock_acknowledgement(&[v_turns.clone(), v_skipped.clone()])?)) { break 'l530; }
            let z531 = V::Int(1);
            rt::iadd(&mut v_skipped, &z531)?;
        }
        if (!rt::truthy(&v_skipped) || rt::lt(&rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_skipped)?, &V::Int(0))?) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_turns, &rt::sub(&V::Int(-1), &v_skipped)?)?;
        if !rt::eq_str(&rt::get(&v_last, rt::k(K + 16 /* module */))?, "answers") {
            return Ok(V::None);
        }
    }
    v_reply = rt::strip(&rt::str(&{ let o532 = rt::get(&v_last, rt::k(K + 2 /* bot */))?; if rt::truthy(&o532) { o532 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l533: Vec<V> = Vec::new();
    for x534 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_reply.clone()], &[])?)? {
    let v_one = x534;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l533.push(rt::strip(&v_one)?);
    }
l533 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_holding = V::list({ let mut l535: Vec<V> = Vec::new();
    for x536 in rt::iter(&v_sentences)? {
    let v_one = x536;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "intersection", &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_one)?], &[])?], &[])?) { continue; }
    l535.push(v_one.clone());
    }
l535 });
    if !rt::truthy(&v_holding) {
        return Ok(V::None);
    }
    v_getting = V::list({ let mut l537: Vec<V> = Vec::new();
    for x538 in rt::iter(&v_holding)? {
    let v_one = x538;
    if !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_TO_GET), "search", &[v_one.clone()], &[])?) { continue; }
    l537.push(v_one.clone());
    }
l537 });
    v_pool = { let o539 = v_getting.clone(); if rt::truthy(&o539) { o539 } else { v_holding.clone() } };
    v_stating = V::list({ let mut l540: Vec<V> = Vec::new();
    for x541 in rt::iter(&v_pool)? {
    let v_one = x541;
    if !!rt::truthy(&rt::method(&rt::g(n::G_CONDITIONS_THE_LINE), "match", &[v_one.clone()], &[])?) { continue; }
    l540.push(v_one.clone());
    }
l540 });
    v_pool = { let o542 = v_stating.clone(); if rt::truthy(&o542) { o542 } else { v_pool.clone() } };
    v_up_front = V::list({ let mut l543: Vec<V> = Vec::new();
    for x544 in rt::iter(&v_pool)? {
    let v_one = x544;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAYS_TO_GET_SOMEBODY), "match", &[v_one.clone()], &[])?) { continue; }
    l543.push(v_one.clone());
    }
l543 });
    v_ordered = rt::add(&v_up_front, &V::list({ let mut l545: Vec<V> = Vec::new();
    for x546 in rt::iter(&v_pool)? {
    let v_one = x546;
    if !!rt::contains(&v_up_front, &v_one)? { continue; }
    l545.push(v_one.clone());
    }
l545 }))?;
    v_named = V::list({ let mut l547: Vec<V> = Vec::new();
    for x548 in rt::iter(&v_ordered)? {
    let v_one = x548;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "intersection", &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_one)?], &[])?], &[])?) { continue; }
    l547.push(v_one.clone());
    }
l547 });
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_part = rt::index(&v_named, &V::Int(0))?;
    v_stripped = rt::strip(&rt::method(&rt::g(n::G_OPENING_CONNECTIVE), "sub", &[rt::k(K + 0 /*  */).clone(), v_part.clone()], &[])?)?;
    if (!rt::eq(&v_stripped, &v_part) && rt::truthy(&v_stripped)) {
        v_part = rt::add(&rt::method(&rt::slice(&v_stripped, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_stripped, &V::Int(1), &V::None, &V::None)?)?;
    }
    if (rt::lt(&V::int(rt::len(&v_part)?), &V::Int(25))? || !rt::truthy(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEPENDENT_SENTENCE), "match", &[v_part.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_part = self::_the_clause_that_says_who(&[v_part.clone()])?;
    return Ok(self::_part_not_repeated(&[v_part.clone(), v_reply.clone(), v_memory.clone()])?);
}
static SIG__the_person_to_call: rt::Sig = rt::Sig { name: "_the_person_to_call", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The clause of a long sentence that names who to get, or the sentence as it stands.
///
/// Only a clause that both names a trade and says to get them will do, and only when the
/// sentence is long enough that handing it all back is repeating the answer. A short sentence
/// is already the one thing the ask wants.
pub fn _the_clause_that_says_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_named = V::Undef;
    if rt::le(&V::int(rt::len(&rt::split(&v_part)?)?), &rt::g(n::G_LONG_SENTENCE_WORDS))? {
        return Ok(v_part.clone());
    }
    v_pieces = V::list({ let mut l549: Vec<V> = Vec::new();
    for x550 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "split", &[v_part.clone()], &[])?)? {
    let v_one = x550;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l549.push(rt::strip(&v_one)?);
    }
l549 });
    'l552: for x551 in rt::iter(&rt::b(B::reversed, &[v_pieces.clone()], &[])?)? {
        v_piece = x551;
        v_named = rt::method(&rt::g(n::G_A_TRADE), "intersection", &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_piece)?], &[])?], &[])?;
        if (rt::truthy(&v_named) && rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_TO_GET), "search", &[v_piece.clone()], &[])?)) {
            v_piece = { let o553 = rt::strip(&rt::method(&rt::g(n::G_OPENING_CONNECTIVE), "sub", &[rt::k(K + 0 /*  */).clone(), v_piece.clone()], &[])?)?; if rt::truthy(&o553) { o553 } else { v_piece.clone() } };
            return Ok(rt::add(&rt::method(&rt::slice(&v_piece, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_piece, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(v_part.clone());
}
static SIG__the_clause_that_says_who: rt::Sig = rt::Sig { name: "_the_clause_that_says_who", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The first clause of a long sentence, when the rest of it is a second thought.
pub fn _the_clause_that_picks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_start = V::Undef;
    if rt::le(&V::int(rt::len(&v_sentence)?), &V::Int(150))? {
        return Ok(v_sentence.clone());
    }
    'l555: for x554 in rt::iter(&rt::method(&rt::g(n::G_CHOICE_CUT), "finditer", &[v_sentence.clone()], &[])?)? {
        v_found = x554;
        v_start = rt::method(&v_found, "start", &[], &[])?;
        if rt::ge(&v_start, &rt::g(n::G_CHOICE_SHORTEST))? {
            return Ok(rt::method(&rt::slice(&v_sentence, &V::None, &v_start, &V::None)?, "strip", &[rt::k(K + 88 /*  ,; */).clone()], &[])?);
        }
    }
    return Ok(v_sentence.clone());
}
static SIG__the_clause_that_picks: rt::Sig = rt::Sig { name: "_the_clause_that_picks", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when a clause lists three or more things, each a phrase of its own.
///
/// A list of things to get is a run of short noun phrases ("a proper thermos, a voucher for the
/// place she likes, a photo book of the family"). A sentence explaining why the advice is right
/// splits on the same commas ("a 30 pound supermarket one sits too high off the neck, hurts your
/// fingers and is why people stop after a fortnight") and every item in it is a whole clause, so
/// an item longer than a phrase rules the list out.
pub fn _a_list_of_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tail = a[0].clone();
    let mut v_items = V::Undef;
    v_items = V::list({ let mut l556: Vec<V> = Vec::new();
    for x557 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 89 /* ,\\s*|\\s+and\\s+ */).clone(), v_tail.clone()], &[])?)? {
    let v_one = x557;
    l556.push(rt::method(&v_one, "strip", &[rt::k(K + 90 /*  .!? */).clone()], &[])?);
    }
l556 });
    v_items = V::list({ let mut l558: Vec<V> = Vec::new();
    for x559 in rt::iter(&v_items)? {
    let v_one = x559;
    if !rt::truthy(&v_one) { continue; }
    l558.push(rt::b(B::re_sub, &[rt::k(K + 91 /* ^(?:or|and)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_one.clone()], &[])?);
    }
l558 });
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_items)?), &V::Int(3))? && { let mut r563 = true;
    'g563: for x564 in rt::iter(&v_items)? {
    let v_one = x564;
    if !{ let c565_0 = V::Int(2); let c565_1 = V::int(rt::len(&rt::split(&v_one)?)?); rt::le(&c565_0, &c565_1)? && { let c565_2 = V::Int(11); rt::le(&c565_1, &c565_2)? } } { r563 = false; break 'g563; }
    }
r563 })));
}
static SIG__a_list_of_things: rt::Sig = rt::Sig { name: "_a_list_of_things", params: &["tail"], positional: 1, vararg: false, kwarg: false };

/// The shortest span of a deciding sentence that names the thing to take, or None.
///
/// A recommendation has two halves when it has a colon at all: the things to get, and either the
/// reason for them ("the running cost over ten years beats the purchase price difference") or
/// the list itself ("a proper thermos, a voucher, a photo book"). Which half decides is read off
/// the sentence: a list of things after an instruction is the list, otherwise the half with the
/// figures in it wins. What comes back is one thing to take - never the whole sentence, because
/// the whole sentence is the last turn said again - and None when the sentence names nothing a
/// person could choose on.
pub fn _the_thing_that_picks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_span = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_first = V::Undef;
    let mut v_takes_the_figure = V::Undef;
    let mut v_conditional = V::Undef;
    v_span = rt::strip(&v_sentence)?;
    let q566 = V::Bool(false);
    v_listed = q566.clone();
    v_sized = q566.clone();
    if rt::contains(&v_span, rt::k(K + 19 /* :  */))? {
        let w567 = rt::method(&v_span, "split", &[rt::k(K + 19 /* :  */).clone(), V::Int(1)], &[])?;
        let u567 = rt::unpack(&w567, 2)?;
        v_head = u567[0].clone();
        v_tail = u567[1].clone();
        let p568_0 = rt::strip(&v_head)?;
        let p568_1 = rt::strip(&v_tail)?;
        v_head = p568_0;
        v_tail = p568_1;
        if rt::ge(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(3))? {
            if (rt::truthy(&rt::method(&rt::g(n::G_CHOICE_LIST_HEAD), "search", &[v_head.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "search", &[v_head.clone()], &[])?) && rt::truthy(&self::_a_list_of_things(&[v_tail.clone()])?)) {
                let p569_0 = v_tail.clone();
                let p569_1 = V::Bool(true);
                v_span = p569_0;
                v_listed = p569_1;
            } else {
                if rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "findall", &[v_head.clone()], &[])?)?), &V::int(rt::len(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "findall", &[v_tail.clone()], &[])?)?))? {
                    let p570_0 = v_head.clone();
                    let p570_1 = V::Bool(true);
                    v_span = p570_0;
                    v_sized = p570_1;
                } else {
                    if rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "findall", &[v_tail.clone()], &[])?)?), &V::int(rt::len(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "findall", &[v_head.clone()], &[])?)?))? {
                        let p571_0 = v_tail.clone();
                        let p571_1 = V::Bool(true);
                        v_span = p571_0;
                        v_sized = p571_1;
                    } else {
                        v_span = v_head.clone();
                    }
                }
            }
        }
    }
    v_first = rt::method(&rt::g(n::G_CHOICE_ITEM), "split", &[v_span.clone(), V::Int(1)], &[])?;
    v_takes_the_figure = { let o573 = V::Bool(rt::eq(&V::int(rt::len(&v_first)?), &V::Int(2))); if !rt::truthy(&o573) { o573 } else { { let o572 = rt::method(&rt::g(n::G_CHOICE_FIGURE), "search", &[v_span.clone()], &[])?; if !rt::truthy(&o572) { o572 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "search", &[rt::index(&v_first, &V::Int(0))?], &[])?)) } } } };
    if rt::eq(&V::int(rt::len(&v_first)?), &V::Int(2)) {
        if rt::lt(&V::int(rt::len(&rt::split(&rt::index(&v_first, &V::Int(0))?)?)?), &V::Int(2))? {
            return Ok(V::None);
        }
        if rt::truthy(&v_takes_the_figure) {
        } else {
            v_span = rt::index(&v_first, &V::Int(0))?;
        }
    }
    v_span = rt::method(&rt::g(n::G_CHOICE_LEAD_VERB), "sub", &[rt::k(K + 0 /*  */).clone(), v_span.clone()], &[])?;
    v_conditional = rt::method(&rt::g(n::G_CHOICE_CONDITION), "search", &[v_span.clone()], &[])?;
    if (rt::truthy(&v_conditional) && rt::ge(&rt::method(&v_conditional, "start", &[], &[])?, &V::Int(8))?) {
        v_span = rt::slice(&v_span, &V::None, &rt::method(&v_conditional, "start", &[], &[])?, &V::None)?;
    }
    v_span = rt::method(&self::_the_clause_that_picks(&[v_span.clone()])?, "strip", &[rt::k(K + 92 /*  ,;:.!? */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_span)?)?), &V::Int(2))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_price_and_nothing_else(&[v_span.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_listed) {
        return Ok(v_span.clone());
    }
    if (rt::truthy(&v_sized) || rt::truthy(&rt::method(&rt::g(n::G_CHOICE_FIGURE), "search", &[v_span.clone()], &[])?)) {
        return Ok(v_span.clone());
    }
    return Ok(V::None);
}
static SIG__the_thing_that_picks: rt::Sig = rt::Sig { name: "_the_thing_that_picks", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when the span is a price rather than a thing, so it answers "how much", not "which".
///
/// Three shapes of it: nothing but the figure and the words people put around a price ("About 100
/// pounds", "90 to 130 pounds" - a figure beside a noun is a thing sized by that figure, so
/// "16GB of RAM" passes); a price that opens the span and is then explained ("About 50 pounds is
/// the usual gift"); and a price at the very end ("A good one is about 100 pounds"), where the
/// span is only a way of getting to the number.
pub fn _a_price_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_span = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_ends = V::Undef;
    v_rest = rt::method(&rt::g(n::G_CHOICE_PRICE_ONLY), "sub", &[rt::k(K + 4 /*   */).clone(), v_span.clone()], &[])?;
    if !{ let mut r574 = false;
    'g574: for x575 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z]{2,} */).clone(), rt::lower(&v_rest)?], &[])?)? {
    let v_word = x575;
    if !rt::contains(&rt::g(n::G_CHOICE_NOT_A_THING), &v_word)? { r574 = true; break 'g574; }
    }
r574 } {
        return Ok(V::Bool(true));
    }
    v_bare = rt::method(&v_span, "rstrip", &[rt::k(K + 90 /*  .!? */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_CHOICE_PRICE_OPENS), "match", &[v_bare.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_ends = rt::method(&rt::g(n::G_CHOICE_COST), "search", &[v_bare.clone()], &[])?;
    if (rt::truthy(&v_ends) && rt::truthy(&rt::method(&rt::slice(&v_bare, &rt::method(&v_ends, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 94 /*  .,!? */).clone()], &[])?)) {
        v_ends = V::None;
    }
    return Ok(V::Bool(rt::truthy(&v_ends)));
}
static SIG__a_price_and_nothing_else: rt::Sig = rt::Sig { name: "_a_price_and_nothing_else", params: &["span"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last answer offered named options the composer can pick between.
pub fn _the_composer_has_options(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let r576: Result<(), rt::Exc> = 't576: {
        let _ = rt::tr!('t576, rt::import_from(crate::compose::ID, "fallback"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t576, crate::compose::fallback::_offered(&[v_memory.clone()])))));
        Ok(())
    };
    if let Err(e576) = r576 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_composer_has_options: rt::Sig = rt::Sig { name: "_the_composer_has_options", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The option of theirs the answer opened with, or '' when it opened with something else.
pub fn _the_option_that_decides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_in_the_question = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_head = rt::index(&rt::b(B::re_split, &[rt::k(K + 95 /* [.!?\\u2014:;] */).clone(), rt::strip(&rt::str(&{ let o577 = v_reply.clone(); if rt::truthy(&o577) { o577 } else { rt::k(K + 0 /*  */).clone() } }))?, V::Int(1)], &[])?, &V::Int(0))?;
    v_in_the_question = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 96 /* [a-z][a-z'\\u2019-]* */).clone(), rt::lower(&v_said)?], &[])?], &[])?;
    'l579: for x578 in rt::iter(&rt::slice(&rt::b(B::re_findall, &[rt::k(K + 97 /* [A-Za-z][A-Za-z'\\u2019-]* */).clone(), v_head.clone()], &[])?, &V::None, &V::Int(5), &V::None)?)? {
        v_word = x578;
        v_low = rt::lower(&v_word)?;
        if (rt::contains(&v_in_the_question, &v_low)? && !rt::contains(&rt::g(n::G__NOT_AN_OPTION), &v_low)?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_option_that_decides: rt::Sig = rt::Sig { name: "_the_option_that_decides", params: &["said", "reply"], positional: 2, vararg: false, kwarg: false };

/// The answer that decided between two things the person put up, or None.
///
/// A choice is not always asked again on the next turn. "should we go to spain or italy" is
/// answered "Italy", then a detail about the kids, then "so which one" - and the answer on the
/// screen is about the kids. Reading only that answer refused a choice the bot had already
/// made. A line that offered two things is the one to read, and its answer's first word is the
/// pick when it is one of those two.
pub fn _the_answer_to_a_choice_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_row = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_option = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    'l581: for x580 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { rt::k(K + 8).clone() }], &[])?)? {
        v_row = x580;
        if !rt::isa(&v_row, &[B::dict]) {
            continue 'l581;
        }
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o582 = rt::get(&v_row, rt::k(K + 24 /* user */))?; if rt::truthy(&o582) { o582 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        v_reply = rt::strip(&rt::str(&{ let o583 = rt::get(&v_row, rt::k(K + 2 /* bot */))?; if rt::truthy(&o583) { o583 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || !rt::truthy(&v_reply) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(16))?) {
            continue 'l581;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__AN_ALTERNATIVE), "search", &[v_said.clone()], &[])?) {
            continue 'l581;
        }
        v_option = self::_the_option_that_decides(&[v_said.clone(), v_reply.clone()])?;
        if !rt::truthy(&v_option) {
            continue 'l581;
        }
        return Ok({ let mut s584 = String::new(); rt::push_str(&mut s584, &rt::method(&rt::slice(&v_option, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?); rt::push_str(&mut s584, &rt::slice(&v_option, &V::Int(1), &V::None, &V::None)?); s584.push_str(". That is the one I would go for."); V::from(s584) });
    }
    return Ok(V::None);
}
static SIG__the_answer_to_a_choice_behind: rt::Sig = rt::Sig { name: "_the_answer_to_a_choice_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the last answer that decides which one of the things to take.
pub fn _the_one_to_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_choose_from = V::Undef;
    let mut v_best = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_tail = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o585 = v_text.clone(); if rt::truthy(&o585) { o585 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_CHOICE_ASK), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::contains(&{ let mut s586 = String::new(); s586.push_str(" "); rt::push_str(&mut s586, &v_clean); s586.push_str(" "); V::from(s586) }, rt::k(K + 98 /*  or  */))? || rt::contains(&{ let mut s587 = String::new(); s587.push_str(" "); rt::push_str(&mut s587, &v_clean); s587.push_str(" "); V::from(s587) }, rt::k(K + 99 /*  vs  */))? || rt::contains(&v_clean, rt::k(K + 100 /* better */))?) {
        return Ok(V::None);
    }
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(self::_the_answer_to_a_choice_behind(&[v_memory.clone()])?);
    }
    v_turns = { let o588 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o588) { o588 } else { V::list(vec![]) } };
    v_turn = rt::get(&v_earlier, rt::k(K + 85 /* turn */))?;
    v_before = rt::k(K + 0 /*  */).clone();
    if (rt::isa(&v_turn, &[B::int]) && { let c589_0 = V::Int(0); let c589_1 = v_turn.clone(); rt::le(&c589_0, &c589_1)? && { let c589_2 = V::int(rt::len(&v_turns)?); rt::lt(&c589_1, &c589_2)? } } && rt::isa(&rt::index(&v_turns, &v_turn)?, &[B::dict])) {
        v_before = rt::lower(&rt::str(&{ let o591 = rt::get(&rt::index(&v_turns, &v_turn)?, rt::k(K + 24 /* user */))?; if rt::truthy(&o591) { o591 } else { { let o590 = rt::get(&rt::index(&v_turns, &v_turn)?, rt::k(K + 40 /* text */))?; if rt::truthy(&o590) { o590 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_CHOICE_CONTEXT), "search", &[v_before.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_composer_has_options(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_reply = rt::strip(&rt::str(&{ let o592 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o592) { o592 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l593: Vec<V> = Vec::new();
    for x594 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_reply.clone()], &[])?)? {
    let v_one = x594;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l593.push(rt::strip(&v_one)?);
    }
l593 });
    if !rt::truthy(&v_sentences) {
        return Ok(V::None);
    }
    v_choose_from = V::list({ let mut l595: Vec<V> = Vec::new();
    for x596 in rt::iter(&v_sentences)? {
    let v_one = x596;
    if !!rt::truthy(&rt::method(&rt::method(&v_one, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 55 /* ? */).clone()], &[])?) { continue; }
    l595.push(v_one.clone());
    }
l595 });
    if !rt::truthy(&v_choose_from) {
        return Ok(V::None);
    }
    v_best = rt::index(&v_choose_from, &V::Int(0))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SPEC), "search", &[v_best.clone()], &[])?) {
        'l598: for x597 in rt::iter(&rt::slice(&v_choose_from, &V::Int(1), &V::None, &V::None)?)? {
            v_sentence = x597;
            if rt::truthy(&rt::method(&rt::g(n::G_A_SPEC), "search", &[v_sentence.clone()], &[])?) {
                v_best = v_sentence.clone();
                break 'l598;
            }
        }
    }
    v_said = self::_flat(&[v_best.clone()])?;
    if (!rt::truthy(&v_said) || rt::eq(&v_said, &self::_flat(&[{ let o599 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o599) { o599 } else { rt::k(K + 0 /*  */).clone() } }])?)) {
        return Ok(V::None);
    }
    v_pick = self::_the_thing_that_picks(&[v_best.clone()])?;
    if (!rt::truthy(&v_pick) || rt::lt(&V::int(rt::len(&rt::split(&v_pick)?)?), &V::Int(2))? || rt::eq(&self::_flat(&[v_pick.clone()])?, &self::_flat(&[{ let o600 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o600) { o600 } else { rt::k(K + 0 /*  */).clone() } }])?)) {
        return Ok(V::None);
    }
    v_tail = rt::index(&rt::g(n::G_CHOICE_TAIL), &rt::rem(&V::int(rt::len(&v_said)?), &V::int(rt::len(&rt::g(n::G_CHOICE_TAIL))?))?)?;
    v_pick = { let o601 = rt::method(&v_pick, "rstrip", &[rt::k(K + 101 /* .  */).clone()], &[])?; if rt::truthy(&o601) { o601 } else { rt::method(&v_pick, "rstrip", &[], &[])? } };
    return Ok({ let mut s602 = String::new(); rt::push_str(&mut s602, &rt::method(&rt::slice(&v_pick, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?); rt::push_str(&mut s602, &rt::slice(&v_pick, &V::Int(1), &V::None, &V::None)?); s602.push_str(". "); rt::push_str(&mut s602, &v_tail); V::from(s602) });
}
static SIG__the_one_to_pick: rt::Sig = rt::Sig { name: "_the_one_to_pick", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether what follows a figure in its sentence leaves that figure as the one total.
///
/// Three ways the rest of a sentence takes the figure back: the time carries on with a number of
/// its own ("1 hour 40"), a rate follows it ("per 500g", "for each kilo"), or the same clause
/// gives another figure of its own ("6 minutes for a runny yolk, 7 for jammy, 9 to 10 for hard
/// boiled" is a range written out, not one total). A second clause after a semicolon is a
/// different way of doing the same dish and leaves the first figure where it is ("20 to 25
/// minutes at 200C from frozen, turning once; an air fryer does them in 12 to 15"), and a
/// temperature is not a time, so "25 minutes at 200C" is still 25 minutes.
pub fn _one_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_whole_sentence = a[1].clone();
    v_rest = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o603 = v_rest.clone(); if rt::truthy(&o603) { o603 } else { rt::k(K + 0 /*  */).clone() } }), "strip", &[rt::k(K + 102 /*  .,;:!?- */).clone()], &[])?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::slice(&v_rest, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__RATE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 103 /* \\b\\d+(?:\\.\\d+)?(?![\\w\\u00b0]) */).clone(), rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 104 /* ; */).clone()], &[])?, &V::Int(0))?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_whole_sentence) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__TIME_TAIL), "match", &[v_rest.clone()], &[])?)));
    }
    return Ok(V::Bool(true));
}
static SIG__one_total: rt::Sig = rt::Sig { name: "_one_total", params: &["rest", "whole_sentence"], positional: 2, vararg: false, kwarg: false };

/// The whole-dish time in the answer just given, when the line asks for it.
///
/// A meal answer gives its total in one of three shapes, and each is read in turn because each
/// is more certain than the next:
///
/// * the bracket: "I'd do tuna pasta (15 minutes): stir a tin of tuna through hot pasta".
/// * a sentence that states nothing but the time: "About 30 minutes.", "35 minutes, give or
///   take.", "Twenty minutes, no packet needed."
/// * a name and then the time in the very next words: "Curry: 35 to 45 minutes from scratch:
///   10 minutes of frying the onions and spices, then 25 to 30 minutes simmering." A label in
///   front of a list of three ("Quick: tuna pasta in 15, a frittata in 20, or ...") is not this
///   one: the time has to be the first thing the label says.
///
/// A count inside a step is a step, which is why the shapes are read in that order, and a figure
/// only counts when the rest of its sentence leaves it as the one total: "About 20 minutes per
/// 500g plus 20 minutes at 190C, so a 2kg bird takes 1 hour 40" opens with a rate and "6 minutes
/// for a runny yolk, 7 for jammy" opens with half of a range, so neither is a whole-dish time.
/// Unless one of them names a single total, the answer does not give the dish's time and the
/// turn is left to the reader it had.
pub fn _the_dish_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_bracketed = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_part = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_labelled = V::Undef;
    let mut v_first = V::Undef;
    let mut v_food = V::Undef;
    v_text = rt::str(&{ let o604 = rt::get(&{ let o606 = v_understood.clone(); if rt::truthy(&o606) { o606 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 79 /* clean */))?; if rt::truthy(&o604) { o604 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time") {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l607: Vec<V> = Vec::new();
    for x608 in rt::iter(&{ let o609 = rt::get(&{ let o611 = v_understood.clone(); if rt::truthy(&o611) { o611 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* words */))?; if rt::truthy(&o609) { o609 } else { rt::k(K + 8).clone() } })? {
    let v_word = x608;
    l607.push(rt::lower(&rt::str(&v_word))?);
    }
l607 });
    if (!rt::truthy(&v_words) || rt::truthy(&V::list({ let mut l612: Vec<V> = Vec::new();
    for x613 in rt::iter(&v_words)? {
    let v_word = x613;
    if !!rt::contains(&rt::g(n::G__HOW_LONG_ONLY), &v_word)? { continue; }
    l612.push(v_word.clone());
    }
l612 }))) {
        return Ok(V::None);
    }
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_reply = rt::str(&{ let o614 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o614) { o614 } else { rt::k(K + 0 /*  */).clone() } });
    v_whole = V::None;
    v_bracketed = V::set({ let mut t615 = rt::Set::default();
    for x616 in rt::iter(&rt::method(&rt::g(n::G__DISH_TIME), "finditer", &[v_reply.clone()], &[])?)? {
    let v_one = x616;
    let y615 = rt::rem(rt::k(K + 106 /* %s %s */), &V::tuple(vec![rt::method(&v_one, "group", &[V::Int(1)], &[])?, rt::lower(&rt::method(&v_one, "group", &[V::Int(2)], &[])?)?]))?;
    rt::set_put(&mut t615, y615)?;
    }
t615 });
    if rt::eq(&V::int(rt::len(&v_bracketed)?), &V::Int(1)) {
        v_whole = rt::method(&v_bracketed, "pop", &[], &[])?;
    }
    if rt::is_none(&v_whole) {
        v_sentences = rt::b(B::set, &[], &[])?;
        'l618: for x617 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?)? {
            v_part = x617;
            v_bare = rt::method(&rt::g(n::G__A_BARE_TIME), "match", &[v_part.clone()], &[])?;
            if (rt::truthy(&v_bare) && rt::truthy(&self::_one_total(&[rt::slice(&v_part, &rt::method(&v_bare, "end", &[], &[])?, &V::None, &V::None)?, V::Bool(true)])?)) {
                let _ = rt::method(&v_sentences, "add", &[rt::method(&rt::method(&rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_bare, "group", &[V::Int(0)], &[])?)?)?], &[])?, "replace", &[rt::k(K + 107 /* about  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 108 /* roughly  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 109 /* around  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
            }
        }
        if rt::eq(&V::int(rt::len(&v_sentences)?), &V::Int(1)) {
            v_whole = rt::method(&v_sentences, "pop", &[], &[])?;
        }
    }
    if rt::is_none(&v_whole) {
        v_labelled = rt::method(&rt::g(n::G__A_LABELLED_TIME), "match", &[rt::strip(&v_reply)?], &[])?;
        if rt::truthy(&v_labelled) {
            v_first = rt::method(&rt::g(n::G__A_BARE_TIME), "match", &[rt::method(&v_labelled, "group", &[V::Int(1)], &[])?], &[])?;
            if (rt::truthy(&v_first) && rt::truthy(&self::_one_total(&[rt::slice(&rt::method(&v_labelled, "group", &[V::Int(1)], &[])?, &rt::method(&v_first, "end", &[], &[])?, &V::None, &V::None)?, V::Bool(false)])?)) {
                v_whole = rt::method(&rt::method(&rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_first, "group", &[V::Int(0)], &[])?)?)?], &[])?, "replace", &[rt::k(K + 107 /* about  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 108 /* roughly  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 109 /* around  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
            }
        }
    }
    if rt::is_none(&v_whole) {
        return Ok(V::None);
    }
    'l620: for x619 in rt::iter(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)? {
        v_food = x619;
        if !rt::contains(&rt::lower(&v_reply)?, &rt::lower(&rt::str(&v_food))?)? {
            return Ok(V::None);
        }
    }
    return Ok(rt::rem(rt::k(K + 110 /* About %s for that one, start to finish. */), &v_whole)?);
}
static SIG__the_dish_time: rt::Sig = rt::Sig { name: "_the_dish_time", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The unit of the last amount the conversation said, or None.
///
/// The person's own "its 2 kilos" is the amount a "sorry i meant 1.5" corrects, so their words
/// decide what the figure measures. A rate is not an amount to copy: the first figure in the
/// chicken answer is the "500g" of "20 minutes per 500g".
pub fn _the_unit_last_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_before = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    'l623: for x621 in rt::iter(&rt::b(B::reversed, &[{ let o622 = v_turns.clone(); if rt::truthy(&o622) { o622 } else { V::list(vec![]) } }], &[])?)? {
        v_said_turn = x621;
        v_said = rt::method(&rt::g(n::G_A_UNIT), "search", &[rt::str(&{ let o624 = rt::get(&v_said_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o624) { o624 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        if rt::truthy(&v_said) {
            return Ok(rt::lower(&rt::method(&v_said, "group", &[V::Int(1)], &[])?)?);
        }
    }
    'l627: for x625 in rt::iter(&rt::method(&rt::g(n::G_A_UNIT), "finditer", &[{ let o626 = v_reply.clone(); if rt::truthy(&o626) { o626 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_said = x625;
        v_before = rt::lower(&rt::method(&rt::slice(&{ let o628 = v_reply.clone(); if rt::truthy(&o628) { o628 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?)?;
        if rt::truthy(&rt::method(&v_before, "endswith", &[rt::k(K + 111 /* per */).clone()], &[])?) {
            continue 'l627;
        }
        return Ok(rt::lower(&rt::method(&v_said, "group", &[V::Int(1)], &[])?)?);
    }
    return Ok(V::None);
}
static SIG__the_unit_last_said: rt::Sig = rt::Sig { name: "_the_unit_last_said", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// The correction as the amount it corrects to ("and for 1.5 kilos"), or None.
///
/// Only a line that is a correction frame and then a figure, so "sorry i meant the other one"
/// is untouched, and only when the figure comes without a unit of its own and the conversation
/// has one to give it.
pub fn _the_figure_they_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_said_line = V::Undef;
    let mut v_body = V::Undef;
    let mut v_found = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_unit = V::Undef;
    v_said_line = rt::str(&{ let o629 = v_text.clone(); if rt::truthy(&o629) { o629 } else { rt::k(K + 0 /*  */).clone() } });
    v_body = rt::method(&rt::g(n::G_CORRECTION_FRAME), "sub", &[rt::k(K + 0 /*  */).clone(), v_said_line.clone()], &[])?;
    if rt::eq(&rt::strip(&v_body)?, &rt::strip(&v_said_line)?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_A_BARE_FIGURE), "match", &[v_body.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let p630_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p630_1 = rt::lower(&{ let o631 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o631) { o631 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_figure = p630_0;
    v_unit = p630_1;
    if !rt::contains(rt::k(K + 112), &v_unit)? {
        v_unit = self::_the_unit_last_said(&[v_memory.clone(), v_reply.clone()])?;
        if !rt::truthy(&v_unit) {
            return Ok(V::None);
        }
    }
    return Ok(rt::method(rt::k(K + 113 /* and for {} {} */), "format", &[v_figure.clone(), rt::method(&rt::g(n::G_UNIT_WORDS), "get", &[v_unit.clone(), v_unit.clone()], &[])?], &[])?);
}
static SIG__the_figure_they_meant: rt::Sig = rt::Sig { name: "_the_figure_they_meant", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

/// The figure for a new amount the line names, or None.
///
/// "how long for a 1.5kg one" after the 2kg bird names an amount the last answer does not
/// state: the sentence that carries the 2kg time is the wrong figure, and the rate in it ("20
/// minutes per 500g plus 20") is only useful worked out. Put the subject back in and let the
/// entry answer the new amount, then keep the part that answers this line ("1 hour 20"), never
/// the whole paragraph again.
pub fn _amount_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_amounts = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_replaced = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_item = V::Undef;
    let mut v_own = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_part = V::Undef;
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_reply = { let o632 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o632) { o632 } else { rt::k(K + 0 /*  */).clone() } };
    v_corrected = self::_the_figure_they_meant(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
    if rt::truthy(&v_corrected) {
        v_text = v_corrected.clone();
    } else {
        if (!rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time") && !rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_reply.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    v_clean = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(V::set({ let mut t633 = rt::Set::default();
    for x634 in rt::iter(&v_found)? {
    let v_one = x634;
    let y633 = rt::b(B::re_sub, &[rt::k(K + 58 /* \\s+ */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&rt::method(&v_one, "group", &[V::Int(0)], &[])?)?], &[])?;
    rt::set_put(&mut t633, y633)?;
    }
t633 }))
}) };
    v_amounts = V::list({ let mut l635: Vec<V> = Vec::new();
    for x636 in rt::iter(&rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_text.clone()], &[])?)? {
    let v_one = x636;
    l635.push(rt::method(&v_one, "group", &[V::Int(0)], &[])?);
    }
l635 });
    v_wanted = rt::call(&v_clean.clone(), &[rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_text.clone()], &[])?], &[])?;
    if (!rt::truthy(&v_wanted) || rt::le(&v_wanted, &rt::call(&v_clean.clone(), &[rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_reply.clone()], &[])?], &[])?)?) {
        return Ok(V::None);
    }
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    v_replaced = { let o638 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SIZE_REPLACED), "search", &[v_text.clone()], &[])?)); if !rt::truthy(&o638) { o638 } else { { let o637 = V::Bool(!rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time")); if !rt::truthy(&o637) { o637 } else { rt::method(&rt::g(n::G_RATE), "search", &[v_reply.clone()], &[])? } } } };
    if rt::truthy(&v_replaced) {
        v_fuller = rt::method(rt::k(K + 114 /* how long for {} {}? */), "format", &[rt::index(&v_amounts, &V::Int(0))?, v_subject.clone()], &[])?;
    } else {
        v_fuller = self::_with_subject(&[v_text.clone(), v_memory.clone(), V::None])?;
        if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&rt::str(&v_text))?) {
            v_fuller = self::_about_subject(&[v_text.clone(), v_memory.clone(), V::None])?;
        }
        if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&rt::str(&v_text))?) {
            v_fuller = rt::add(&rt::add(&rt::add(&rt::method(&rt::str(&v_text), "rstrip", &[rt::k(K + 53 /* ?.!  */).clone()], &[])?, rt::k(K + 115 /*  for the  */))?, &v_subject)?, rt::k(K + 55 /* ? */))?;
        }
    }
    v_reading = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
    v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
    if (rt::is_none(&v_item) || !rt::truthy(&self::_is_about(&[v_item.clone(), v_subject.clone()])?)) {
        return Ok(V::None);
    }
    v_own = if rt::truthy(&v_replaced) { V::None } else { crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])? };
    if (!rt::is_none(&v_own) && !rt::is(&v_own, &v_item)) {
        return Ok(V::None);
    }
    v_fresh = self::_payload(&[v_item.clone(), v_memory.clone(), v_reading.clone()])?;
    v_sized = crate::memory::topics::sized_reply(&[v_fresh.clone(), v_text.clone(), v_memory.clone(), self::_key_words(&[v_item.clone()])?])?;
    if rt::truthy(&v_sized) {
        return Ok(v_sized.clone());
    }
    v_part = { let o639 = crate::memory::narrow::narrow(&[v_fresh.clone(), v_fuller.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?; if rt::truthy(&o639) { o639 } else { crate::memory::narrow::narrow(&[v_fresh.clone(), rt::add(rt::k(K + 116 /* how long for  */), &rt::index(&v_amounts, &V::Int(0))?)?, rt::default(crate::memory::narrow::n::G_narrow, 2)])? } };
    if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?) && !rt::eq(&crate::memory::narrow::flat(&[v_part.clone()])?, &crate::memory::narrow::flat(&[v_fresh.clone()])?)) {
        return Ok(self::_part_not_repeated(&[v_part.clone(), v_fresh.clone(), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG__amount_asked: rt::Sig = rt::Sig { name: "_amount_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the last answer that gives the amount this line names, or None.
///
/// "make it 2kg instead" after the timing for a 2kg bird names the size the answer has already
/// worked out: there is no new figure to work out, and it is not a substitution - "instead" here
/// means "instead of the size you assumed". Nothing read it that way. The size was the only
/// content word left, so `_amount_asked` declined it (the answer already states 2kg) and the turn
/// fell through to the context reader, which writes the line out with the last subject on it
/// ("make the chicken oven 2kg instead"). The table's stand-in row is keyed on the word
/// "instead", so that reading answered "Swap in pulses: red lentils for mince". The figure the
/// person asked for is on the screen, so say the sentence of the answer that carries it.
pub fn _the_amount_they_named_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_amounts = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_carrying = V::Undef;
    let mut v_best = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_tail = V::Undef;
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    v_reply = rt::strip(&rt::str(&{ let o640 = rt::get(&{ let o642 = v_earlier.clone(); if rt::truthy(&o642) { o642 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* reply */))?; if rt::truthy(&o640) { o640 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_amounts = V::list({ let mut l643: Vec<V> = Vec::new();
    for x644 in rt::iter(&rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_text.clone()], &[])?)? {
    let v_one = x644;
    l643.push(rt::method(&v_one, "group", &[V::Int(0)], &[])?);
    }
l643 });
    if !rt::eq(&V::int(rt::len(&v_amounts)?), &V::Int(1)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_SIZE_REPLACED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 117 /* (?:^|[^\\w]) */), &rt::b(B::re_escape, &[rt::index(&v_amounts, &V::Int(0))?], &[])?)?, rt::k(K + 118 /* (?:[^\\w]|$) */))?, v_reply.clone(), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::swap::thing(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_own_thing(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])?) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l645: Vec<V> = Vec::new();
    for x646 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_reply.clone()], &[])?)? {
    let v_one = x646;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l645.push(v_one.clone());
    }
l645 });
    v_carrying = V::list({ let mut l647: Vec<V> = Vec::new();
    for x648 in rt::iter(&v_sentences)? {
    let v_one = x648;
    if !rt::truthy(&rt::b(B::re_search, &[rt::b(B::re_escape, &[rt::index(&v_amounts, &V::Int(0))?], &[])?, v_one.clone(), V::Int(2)], &[])?) { continue; }
    l647.push(v_one.clone());
    }
l647 });
    if !rt::truthy(&v_carrying) {
        return Ok(V::None);
    }
    v_best = rt::strip(&rt::b(B::min, &[v_carrying.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok(V::int(rt::len(&v_one)?))
}) })])?)?;
    'l650: for x649 in rt::iter(rt::k(K + 119))? {
        v_lead = x649;
        v_cut = rt::method(&v_best, "rfind", &[v_lead.clone()], &[])?;
        if rt::lt(&v_cut, &V::Int(0))? {
            continue 'l650;
        }
        v_tail = rt::strip(&rt::slice(&v_best, &rt::add(&v_cut, &V::int(rt::len(&v_lead)?))?, &V::None, &V::None)?)?;
        if rt::truthy(&rt::b(B::re_search, &[rt::b(B::re_escape, &[rt::index(&v_amounts, &V::Int(0))?], &[])?, v_tail.clone(), V::Int(2)], &[])?) {
            v_best = v_tail.clone();
            break 'l650;
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::add(&rt::method(&rt::slice(&v_best, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_best, &V::Int(1), &V::None, &V::None)?)? } else { V::None });
}
static SIG__the_amount_they_named_again: rt::Sig = rt::Sig { name: "_the_amount_they_named_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The decision about the machine the last line named, when this line names none of its own.
///
/// "the washing machine smells of damp" then "is it worth getting someone in" is a money question
/// about that washing machine, and the second line has neither the machine nor the fault in it,
/// so nothing in the knowledge base could reach the repair rule and the person got "not mine to
/// decide" straight after a good answer (sky-tuna, #answers). The machine and the fault are in
/// the line before, so the rule reads both lines. The same goes for "is it worth fixing" and
/// "shall i just replace it", which point back with a pronoun. A line that names a machine of its
/// own is left alone: that is its own entry's question.
pub fn _the_machine_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_part = V::Undef;
    let mut v_reply = V::Undef;
    v_line = self::_flat(&[v_text.clone()])?;
    if rt::truthy(&crate::knowledge::home::machine_named(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_MACHINE_ASKING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_asks = { let o652 = rt::method(&rt::g(crate::knowledge::home::n::G_CALLING_SOMEONE), "search", &[v_line.clone()], &[])?; if rt::truthy(&o652) { o652 } else { { let o651 = rt::method(&rt::g(crate::knowledge::home::n::G_FOLLOWING_IT), "search", &[v_line.clone()], &[])?; if !rt::truthy(&o651) { o651 } else { rt::method(&rt::g(crate::knowledge::home::n::G_DECIDING_NOW), "search", &[v_line.clone()], &[])? } } } };
    if !rt::truthy(&v_asks) {
        return Ok(V::None);
    }
    v_earlier = crate::knowledge::home::machine_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_part = crate::memory::narrow::narrow(&[{ let o653 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o653) { o653 } else { rt::k(K + 0 /*  */).clone() } }, v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
    if rt::truthy(&v_part) {
        return Ok(v_part.clone());
    }
    v_reply = crate::knowledge::home::the_machine_decision(&[v_memory.clone(), v_earlier.clone(), v_line.clone()])?;
    return Ok(if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) { v_reply.clone() } else { V::None });
}
static SIG__the_machine_follow_up: rt::Sig = rt::Sig { name: "_the_machine_follow_up", params: &["text", "reading", "memory"], positional: 3, vararg: false, kwarg: false };

/// The part of the last answer the line asks for, or None when it asks about something else.
pub fn _part_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_own_named = V::Undef;
    let mut v_earlier_keys = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_same_item = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_own = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_same = V::Undef;
    let mut v_other = V::Undef;
    let mut v_newly = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_own_price = V::Undef;
    let mut v_about = V::Undef;
    let mut v_part = V::Undef;
    if rt::truthy(&self::_a_property_word_names_a_thing(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHEN_OF_THE_DAY), "search", &[rt::str(&{ let o654 = v_text.clone(); if rt::truthy(&o654) { o654 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "date")) {
        return Ok(V::None);
    }
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&self::_asks_part(&[v_text.clone()])?) {
        if (rt::is_none(&v_earlier) || rt::is_none(&crate::memory::narrow::kind_of(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        v_said = rt::bit_or(&rt::b(B::set, &[crate::memory::narrow::words_of(&[{ let o655 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o655) { o655 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?, &rt::b(B::set, &[{ let o656 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o656) { o656 } else { rt::k(K + 8).clone() } }], &[])?)?;
        v_named = rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_NOT_NEW))?;
        if (rt::truthy(&v_named) && !rt::meets(&v_named, &v_said)?) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&crate::memory::topics::left_for_a_blank(&[v_memory.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_reply = { let o657 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o657) { o657 } else { rt::k(K + 0 /*  */).clone() } };
    if (rt::truthy(&rt::method(&rt::g(n::G_COOK_VERB), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_KEEPS_ASK), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_KEEPS_ANSWER), "search", &[v_reply.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COOK_VERB), "search", &[v_reply.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_SUM_TABLE), "findall", &[v_reply.clone()], &[])?)?), &V::Int(1))? && rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time")) {
        return Ok(V::None);
    }
    v_own_named = rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_NOT_NEW))?;
    v_earlier_keys = rt::b(B::set, &[{ let o658 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o658) { o658 } else { rt::k(K + 8).clone() } }], &[])?;
    if (rt::truthy(&v_own_named) && rt::truthy(&v_earlier_keys)) {
        v_reading = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
        v_same_item = V::list({ let mut l659: Vec<V> = Vec::new();
        for x660 in rt::iter(&crate::knowledge::entries(&[])?)? {
        let v_one = x660;
        if !rt::eq(&self::_key_words(&[v_one.clone()])?, &v_earlier_keys) { continue; }
        l659.push(v_one.clone());
        }
l659 });
        if (rt::truthy(&v_same_item) && rt::meets(&v_own_named, &self::_key_words(&[rt::index(&v_same_item, &V::Int(0))?])?)?) {
            v_fresh = self::_payload(&[rt::index(&v_same_item, &V::Int(0))?, v_memory.clone(), v_reading.clone()])?;
            if (!rt::truthy(&rt::strip(&{ let o661 = v_fresh.clone(); if rt::truthy(&o661) { o661 } else { rt::k(K + 0 /*  */).clone() } })?) || (!rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?) && rt::meets(&v_own_named, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_fresh.clone()])?], &[])?)?)) {
                return Ok(V::None);
            }
        }
    }
    v_named = rt::sub(&rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_PLACE_WORDS))?, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?)?, &rt::b(B::set, &[{ let o662 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o662) { o662 } else { rt::k(K + 8).clone() } }], &[])?)?;
    v_reading = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    v_own = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
    if (!rt::is_none(&v_own) && !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?)) {
        v_theirs = rt::sub(&self::_key_words(&[v_own.clone()])?, &rt::b(B::set, &[{ let o663 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o663) { o663 } else { rt::k(K + 8).clone() } }], &[])?)?;
        v_hit = rt::bit_and(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &v_theirs)?;
        if (rt::truthy(&v_hit) && !rt::meets(&v_hit, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?)?) {
            v_fresh = self::_payload(&[v_own.clone(), v_memory.clone(), v_reading.clone()])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && rt::meets(&v_hit, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_fresh.clone()])?], &[])?)?) {
                return Ok(V::None);
            }
        }
        if (rt::truthy(&v_hit) && rt::is_none(&crate::memory::narrow::kind_of(&[v_text.clone()])?) && !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, &rt::str(&{ let o664 = rt::get(&v_earlier, rt::k(K + 80 /* domain */))?; if rt::truthy(&o664) { o664 } else { rt::k(K + 0 /*  */).clone() } }))) {
            v_fresh = self::_payload(&[v_own.clone(), v_memory.clone(), v_reading.clone()])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?) && rt::meets(&v_hit, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_fresh.clone()])?], &[])?)?) {
                return Ok(V::None);
            }
        }
    }
    if rt::truthy(&v_named) {
        if (!rt::is_none(&v_own) && rt::meets(&v_named, &self::_key_words(&[v_own.clone()])?)?) {
            if !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?) {
                return Ok(V::None);
            }
            v_fresh = self::_payload(&[v_own.clone(), v_memory.clone(), v_reading.clone()])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                return Ok(V::None);
            }
        } else {
            if (!rt::is_none(&v_own) && !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?) && rt::truthy(&self::_keyed_on_the_line(&[v_own.clone(), v_text.clone()])?)) {
                v_fresh = self::_payload(&[v_own.clone(), v_memory.clone(), v_reading.clone()])?;
                if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                    return Ok(V::None);
                }
            }
        }
        if (!rt::is_none(&v_own) && !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?) && rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "search", &[v_reply.clone()], &[])?) && rt::truthy(&self::_keyed_on_the_line(&[v_own.clone(), v_text.clone()])?)) {
            return Ok(V::None);
        }
        if (!rt::is_none(&v_own) && rt::truthy(&self::_keyed_on_the_line(&[v_own.clone(), v_text.clone()])?)) {
            v_mine = { let o665 = rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o665) { o665 } else { rt::k(K + 0 /*  */).clone() } };
            v_theirs = rt::str(&{ let o666 = rt::get(&v_earlier, rt::k(K + 80 /* domain */))?; if rt::truthy(&o666) { o666 } else { rt::k(K + 0 /*  */).clone() } });
            if (rt::truthy(&v_mine) && rt::truthy(&v_theirs) && !rt::eq(&v_mine, &v_theirs)) {
                return Ok(V::None);
            }
        }
    }
    v_shared = if !rt::is_none(&v_own) { rt::bit_and(&rt::bit_and(&self::_key_words(&[v_own.clone()])?, &rt::b(B::set, &[{ let o667 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o667) { o667 } else { rt::k(K + 8).clone() } }], &[])?)?, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?)? } else { rt::b(B::set, &[], &[])? };
    if (rt::truthy(&v_shared) && !rt::eq(&rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?) && rt::truthy(&self::_keyed_on_the_line(&[v_own.clone(), v_text.clone()])?)) {
        v_mine = { let o668 = rt::b(B::getattr_, &[v_own.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o668) { o668 } else { rt::k(K + 0 /*  */).clone() } };
        v_theirs = rt::str(&{ let o669 = rt::get(&v_earlier, rt::k(K + 80 /* domain */))?; if rt::truthy(&o669) { o669 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&v_mine) && rt::truthy(&v_theirs) && !rt::eq(&v_mine, &v_theirs)) {
            v_fresh = self::_payload(&[v_own.clone(), v_memory.clone(), v_reading.clone()])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                return Ok(V::None);
            }
        }
    }
    v_same = if !rt::is_none(&v_own) { v_own.clone() } else { crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])? };
    if (!rt::is_none(&v_same) && rt::eq(&rt::b(B::getattr_, &[v_same.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?)) {
        v_named = rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_PLACE_WORDS))?, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?)?;
        if (rt::meets(&v_named, &self::_key_words(&[v_same.clone()])?)? || rt::truthy(&rt::sub(&self::_figures(&[v_text.clone()])?, &self::_figures(&[v_reply.clone()])?)?)) {
            v_fresh = self::_payload(&[v_same.clone(), v_memory.clone(), v_reading.clone()])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                return Ok(V::None);
            }
        }
    }
    v_other = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    if (!rt::is_none(&v_other) && !rt::eq(&rt::b(B::getattr_, &[v_other.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?)) {
        v_newly = rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_PLACE_WORDS))?, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?)?;
        if rt::meets(&v_newly, &self::_key_words(&[v_other.clone()])?)? {
            v_fresh = self::_payload(&[v_other.clone(), v_memory.clone(), crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])?;
            if (rt::isa(&v_fresh, &[B::str]) && rt::truthy(&rt::strip(&v_fresh)?) && !rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                return Ok(V::None);
            }
        }
    }
    if (rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 121 /* \\bleav(?:e|ing)\\b */).clone(), v_text.clone()], &[])?)) {
        'l671: for x670 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?)? {
            v_sentence = x670;
            if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 122 /* \\s*(?:if|unless)\\b */).clone(), v_sentence.clone(), V::Int(2)], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 123 /* \\d|\\ban?\\b */).clone(), v_sentence.clone()], &[])?)) {
                return Ok(rt::strip(&v_sentence)?);
            }
        }
    }
    v_sized = crate::memory::topics::sized_reply(&[v_reply.clone(), v_text.clone(), v_memory.clone(), rt::b(B::set, &[{ let o672 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o672) { o672 } else { rt::k(K + 8).clone() } }], &[])?])?;
    if rt::truthy(&v_sized) {
        return Ok(v_sized.clone());
    }
    v_own_price = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    if (!rt::is_none(&v_own_price) && !rt::eq(&rt::b(B::getattr_, &[v_own_price.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?) && rt::truthy(&self::_only_a_figure(&[crate::memory::narrow::narrow(&[v_reply.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_own_price) && !rt::eq(&rt::b(B::getattr_, &[v_own_price.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::get(&v_earlier, rt::k(K + 84 /* id */))?)) {
        v_theirs = rt::sub(&self::_key_words(&[v_own_price.clone()])?, &rt::b(B::set, &[{ let o673 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o673) { o673 } else { rt::k(K + 8).clone() } }], &[])?)?;
        v_hit = rt::bit_and(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &v_theirs)?;
        v_fresh = self::_payload(&[v_own_price.clone(), v_memory.clone(), crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])?;
        if (rt::truthy(&v_hit) && rt::isa(&v_fresh, &[B::str]) && rt::truthy(&self::_a_figure_apart(&[crate::memory::narrow::narrow(&[v_reply.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?, v_fresh.clone()])?)) {
            return Ok(V::None);
        }
    }
    v_about = rt::join(rt::k(K + 4 /*   */), { let mut l674: Vec<V> = Vec::new();
    for x675 in rt::iter(&{ let o676 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o676) { o676 } else { rt::k(K + 8).clone() } })? {
    let v_key = x675;
    l674.push(rt::str(&v_key));
    }
l674 })?;
    v_part = crate::memory::narrow::the_part_asked(&[v_reply.clone(), v_text.clone(), v_about.clone()])?;
    if !(rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?)) {
        v_part = self::_sentence_naming_the_part(&[v_reply.clone(), v_text.clone()])?;
    }
    if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?)) {
        v_said = rt::get(&rt::g(n::G_KIND_SAID), &crate::memory::narrow::kind_of(&[v_text.clone()])?)?;
        if (!rt::is_none(&v_said) && !rt::truthy(&rt::method(&v_said, "search", &[v_part.clone()], &[])?)) {
            v_part = V::None;
        } else {
            if (rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "time") && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 124 /* \\bbefore\\b */).clone(), v_text.clone(), V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_LEAD_TIME), "search", &[{ let o677 = self::_sentence_with(&[v_reply.clone(), v_part.clone()])?; if rt::truthy(&o677) { o677 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
                v_part = V::None;
            }
        }
    }
    if (rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "cause") && rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(self::_reason_again(&[self::_cause_part(&[v_part.clone()])?, { let o678 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o678) { o678 } else { rt::k(K + 0 /*  */).clone() } }])?);
    }
    return Ok(self::_part_not_repeated(&[v_part.clone(), { let o679 = crate::memory::topics::entry_answer(&[v_memory.clone(), v_text.clone()])?; if rt::truthy(&o679) { o679 } else { v_reply.clone() } }, v_memory.clone()])?);
}
static SIG__part_asked: rt::Sig = rt::Sig { name: "_part_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the clause ties a quantity to that very thing, not to a neighbour.
///
/// "Weigh the eggs and use the same weight of soft butter" gives an amount for the butter, so
/// "how many eggs" must not be answered with it; "three eggs fills two tins" does answer it.
/// The number or unit has to sit right before the word that was asked about, or a proportion
/// phrase has to lead to it a few words later.
///
/// The words are read with their joining words in ("the same weight of soft butter"), because
/// "of" and "same" are exactly what says the amount belongs to the thing after them.
pub fn _amount_for_the_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_named = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_thing = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::b(B::re_sub, &[rt::k(K + 125 /* [^a-z0-9. ]+ */).clone(), rt::k(K + 4 /*   */).clone(), rt::lower(&rt::str(&v_clause))?], &[])?)?, rt::k(K + 4 /*   */))?;
    'l683: for x680 in rt::iter(&V::set({ let mut t681 = rt::Set::default();
    for x682 in rt::iter(&v_named)? {
    let v_one = x682;
    let y681 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t681, y681)?;
    }
t681 }))? {
        v_name = x680;
        v_thing = rt::add(&rt::b(B::re_escape, &[rt::method(&v_name, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?], &[])?, rt::k(K + 126 /* s? */))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 127 /* \\b(?: */), &rt::g(n::G__AMOUNT_BEFORE))?, rt::k(K + 128 /* )\\s+(?:[a-z]+\\s+){0,2} */))?, &v_thing)?, rt::k(K + 129 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 127 /* \\b(?: */), &rt::g(n::G__PROPORTION_PHRASE))?, rt::k(K + 130 /* )\\s+(?:[a-z]+\\s+){0,3} */))?, &v_thing)?, rt::k(K + 129 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__amount_for_the_name: rt::Sig = rt::Sig { name: "_amount_for_the_name", params: &["clause", "named"], positional: 2, vararg: false, kwarg: false };

/// The clause of the answer that gives a quantity for the thing a follow-up asks about.
///
/// Some answers give a quantity by proportion instead of in figures: "how do i make a cake"
/// says to weigh four eggs and use the same weight of butter, sugar and flour, so "how much
/// sugar" has no number to read out and the figure reader returned nothing, and the question
/// got a shrug. The clause that gives it is the answer, and it is part of the answer just
/// given, not a new one.
///
/// The amount has to be for the thing that was named: a sentence that only mentions the word
/// ("Caster sugar and self-raising flour.") is not an amount, and a sentence whose amount
/// belongs to something else ("the same weight of soft butter" for "how many eggs") is a
/// wrong answer where a shrug was right.
pub fn _sentence_naming_the_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_named = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_flat_reply = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_part = V::Undef;
    v_kind = crate::memory::narrow::kind_of(&[v_text.clone()])?;
    if (rt::is_none(&v_kind) || rt::contains(rt::k(K + 131), &v_kind)?) {
        return Ok(V::None);
    }
    v_named = rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::narrow::words_of(&[v_text.clone()])?], &[])?, &rt::g(n::G_PROPERTY_WORDS))?, &rt::g(n::G_NOT_NEW))?, &rt::g(n::G_WHERE_WORDS))?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l684: Vec<V> = Vec::new();
    for x685 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o686 = v_reply.clone(); if rt::truthy(&o686) { o686 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_one = x685;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l684.push(rt::strip(&v_one)?);
    }
l684 });
    if !rt::truthy(&v_sentences) {
        return Ok(V::None);
    }
    v_flat_reply = self::_flat(&[v_reply.clone()])?;
    'l688: for x687 in rt::iter(&v_sentences)? {
        v_sentence = x687;
        'l690: for x689 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_SEAM), "split", &[v_sentence.clone()], &[])?)? {
            v_clause = x689;
            v_clause = rt::method(&v_clause, "strip", &[rt::k(K + 132 /*  ., */).clone()], &[])?;
            if (!rt::truthy(&v_clause) || !rt::meets(&v_named, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_clause.clone()])?], &[])?)?) {
                continue 'l690;
            }
            if !rt::truthy(&self::_amount_for_the_name(&[v_clause.clone(), v_named.clone()])?) {
                continue 'l690;
            }
            if (rt::lt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(4))? && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 133 /* \\b(?:of|to|per)\\b */).clone(), v_clause.clone()], &[])?)) {
                continue 'l690;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_JOINING_WORD), "match", &[v_clause.clone()], &[])?) {
                v_clause = rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 134 /* ,;:  */).clone()], &[])?;
                if rt::gt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(40))? {
                    continue 'l690;
                }
            } else {
                if rt::truthy(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "islower", &[], &[])?) {
                    v_clause = rt::add(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
                }
            }
            v_part = rt::add(&v_clause, &if rt::truthy(&rt::method(&v_clause, "endswith", &[rt::k(K + 3).clone()], &[])?) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 14 /* . */).clone() })?;
            if rt::eq(&self::_flat(&[v_part.clone()])?, &v_flat_reply) {
                return Ok(V::None);
            }
            return Ok(v_part.clone());
        }
    }
    return Ok(V::None);
}
static SIG__sentence_naming_the_part: rt::Sig = rt::Sig { name: "_sentence_naming_the_part", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// True for the head of a colon sentence that labels a cause without naming one.
pub fn _names_no_cause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    v_head = rt::str(&{ let o691 = v_head.clone(); if rt::truthy(&o691) { o691 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_COUNTS_THE_CAUSES), "match", &[v_head.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::b(B::set, &[crate::memory::topics::keywords(&[v_head.clone()])?], &[])?, &rt::g(n::G_NAMES_NO_CAUSE))?)));
}
static SIG__names_no_cause: rt::Sig = rt::Sig { name: "_names_no_cause", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// The side of a colon sentence that gives the reason, or the whole sentence when neither
/// side names a cause. A colon can open a list of causes, a step, or the advice that follows
/// the reason, so the side is chosen by what it says, not by its position.
pub fn _cause_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_candidate = V::Undef;
    v_part = rt::strip(&rt::str(&{ let o692 = v_part.clone(); if rt::truthy(&o692) { o692 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::contains(&v_part, rt::k(K + 21 /* : */))? {
        return Ok(v_part.clone());
    }
    let w693 = rt::method(&v_part, "split", &[rt::k(K + 21 /* : */).clone(), V::Int(1)], &[])?;
    let u693 = rt::unpack(&w693, 2)?;
    v_head = u693[0].clone();
    v_tail = u693[1].clone();
    'l695: for x694 in rt::iter(&V::tuple(vec![v_head.clone(), v_tail.clone()]))? {
        v_candidate = x694;
        if (rt::is(&v_candidate, &v_head) && rt::truthy(&self::_names_no_cause(&[v_head.clone()])?)) {
            continue 'l695;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_candidate.clone()], &[])?) {
            v_candidate = rt::method(&rt::strip(&v_candidate)?, "rstrip", &[rt::k(K + 135 /* ,; */).clone()], &[])?;
            if (rt::truthy(&v_candidate) && rt::truthy(&rt::method(&rt::index(&v_candidate, &V::Int(0))?, "islower", &[], &[])?)) {
                v_candidate = rt::add(&rt::method(&rt::index(&v_candidate, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_candidate, &V::Int(1), &V::None, &V::None)?)?;
            }
            return Ok(rt::add(&v_candidate, &if rt::truthy(&rt::method(&v_candidate, "endswith", &[rt::k(K + 3).clone()], &[])?) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 14 /* . */).clone() })?);
        }
    }
    return Ok(v_part.clone());
}
static SIG__cause_part: rt::Sig = rt::Sig { name: "_cause_part", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The same reason said another way when it was just given.
///
/// A cause answer says its subject and then the reason ("A sore knee is usually a strain...").
/// Asked again, the reason on its own reads better than the whole answer, and the short form
/// ("Usually a strain...") is not the same line again. The two forms alternate.
pub fn _reason_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reason = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_short = V::Undef;
    v_reason = rt::strip(&rt::str(&{ let o696 = v_reason.clone(); if rt::truthy(&o696) { o696 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_match = rt::b(B::re_match, &[rt::k(K + 136).clone(), v_reason.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_match) {
        v_short = rt::method(rt::k(K + 137 /* {} {} */), "format", &[rt::method(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "capitalize", &[], &[])?, rt::method(&v_match, "group", &[V::Int(3)], &[])?], &[])?;
        if !rt::eq(&self::_flat(&[v_short.clone()])?, &self::_flat(&[v_reason.clone()])?) {
            if rt::eq(&self::_flat(&[v_reason.clone()])?, &self::_flat(&[v_last.clone()])?) {
                return Ok(v_short.clone());
            }
            if rt::eq(&self::_flat(&[v_short.clone()])?, &self::_flat(&[v_last.clone()])?) {
                return Ok(v_reason.clone());
            }
        }
    }
    if (rt::eq(&self::_flat(&[v_reason.clone()])?, &self::_flat(&[v_last.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 138 /* ,\\s*so\\b */).clone(), v_reason.clone(), V::Int(2)], &[])?)) {
        v_short = rt::method(&rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 138 /* ,\\s*so\\b */).clone(), v_reason.clone(), V::Int(1)], &[("flags", V::Int(2))])?, &V::Int(0))?)?, "rstrip", &[rt::k(K + 135 /* ,; */).clone()], &[])?;
        let z697 = if rt::truthy(&rt::method(&v_short, "endswith", &[rt::k(K + 3).clone()], &[])?) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 14 /* . */).clone() };
        rt::iadd(&mut v_short, &z697)?;
        if !rt::eq(&self::_flat(&[v_short.clone()])?, &self::_flat(&[v_reason.clone()])?) {
            return Ok(v_short.clone());
        }
    }
    return Ok(v_reason.clone());
}
static SIG__reason_again: rt::Sig = rt::Sig { name: "_reason_again", params: &["reason", "last"], positional: 2, vararg: false, kwarg: false };

/// The sentence of `reply` that carries the figure this line asks for, or "".
///
/// Only when the entry just read has one and the other entry does not: "how much is a new one"
/// is the price they have already been told, and a fitting note is not the answer to it.
///
/// A conditional "when" asks for no figure at all: "it aches when i walk" does not want the
/// warning at the end of the last answer, it wants the advice that answer opened with, and the
/// warning is where the only number in it tends to sit. Skipping a sentence that only sends
/// them to a doctor leaves the rest of the answer to say its piece.
pub fn _asked_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_other_reply = a[2].clone();
    let mut v_condition = V::Undef;
    let mut v_sentence = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_MEASURE), "search", &[rt::str(&{ let o698 = v_text.clone(); if rt::truthy(&o698) { o698 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_condition = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHEN_IS_A_CONDITION), "search", &[rt::str(&{ let o699 = v_text.clone(); if rt::truthy(&o699) { o699 } else { rt::k(K + 0 /*  */).clone() } })], &[])?));
    if rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE), "search", &[rt::str(&{ let o700 = v_other_reply.clone(); if rt::truthy(&o700) { o700 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l703: for x701 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o702 = v_reply.clone(); if rt::truthy(&o702) { o702 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        v_sentence = x701;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE), "search", &[v_sentence.clone()], &[])?) {
            continue 'l703;
        }
        if (rt::truthy(&v_condition) && rt::truthy(&rt::method(&rt::g(n::G_A_WARNING), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l703;
        }
        return Ok(rt::strip(&v_sentence)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__asked_figure: rt::Sig = rt::Sig { name: "_asked_figure", params: &["text", "reply", "other_reply"], positional: 3, vararg: false, kwarg: false };

/// The sentence of `reply` carrying the figure this line asks for, or "".
pub fn _the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    return Ok(self::_asked_figure(&[v_text.clone(), v_reply.clone(), rt::k(K + 0 /*  */).clone()])?);
}
static SIG__the_figure: rt::Sig = rt::Sig { name: "_the_figure", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

/// The sentence of `reply` that `part` was cut from.
///
/// A sentence here is one a person would read as one, so a quotation is never split: the words
/// an answer hands over to say carry full stops of their own, and the sentence holding them ends
/// where the quote does (`same_again.quoted.sentences`).
pub fn _sentence_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_sentence = V::Undef;
    v_wanted = self::_flat(&[v_part.clone()])?;
    'l705: for x704 in rt::iter(&crate::memory::quotes::sentences(&[v_reply.clone(), rt::g(n::G_SENTENCE)])?)? {
        v_sentence = x704;
        if (rt::truthy(&v_wanted) && rt::contains(&self::_flat(&[v_sentence.clone()])?, &v_wanted)?) {
            return Ok(rt::strip(&v_sentence)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__sentence_with: rt::Sig = rt::Sig { name: "_sentence_with", params: &["reply", "part"], positional: 2, vararg: false, kwarg: false };

/// The part of an answer that answers this line, said another way if it was just said.
///
/// The same follow-up twice ("what temperature for roast potatoes", "what pressure should it
/// be?") gets the same figure twice, and a reply that repeats its own last words reads as
/// broken. The sentence the figure was cut from says it with its context, and the answer it
/// came from says it whole: either is the same answer without the same words.
pub fn _part_not_repeated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_whole = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_sentence = V::Undef;
    if (!rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(V::None);
    }
    if !rt::eq(&self::_flat(&[v_part.clone()])?, &self::_flat(&[{ let o706 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o706) { o706 } else { rt::k(K + 0 /*  */).clone() } }])?) {
        return Ok(rt::strip(&v_part)?);
    }
    v_whole = if (rt::isa(&v_whole, &[B::str]) && rt::truthy(&rt::strip(&v_whole)?)) { v_whole.clone() } else { v_part.clone() };
    if rt::eq(&self::_flat(&[v_whole.clone()])?, &self::_flat(&[{ let o707 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o707) { o707 } else { rt::k(K + 0 /*  */).clone() } }])?) {
        return Ok(V::None);
    }
    v_sentence = self::_sentence_with(&[v_whole.clone(), v_part.clone()])?;
    if (rt::truthy(&v_sentence) && !rt::eq(&self::_flat(&[v_sentence.clone()])?, &self::_flat(&[v_part.clone()])?)) {
        return Ok(v_sentence.clone());
    }
    if !rt::eq(&self::_flat(&[v_whole.clone()])?, &self::_flat(&[v_part.clone()])?) {
        return Ok(rt::strip(&v_whole)?);
    }
    return Ok(V::None);
}
static SIG__part_not_repeated: rt::Sig = rt::Sig { name: "_part_not_repeated", params: &["part", "whole", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line names a property of its own, not just a length or a price.
pub fn _names_a_property(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[crate::memory::topics::keywords(&[v_text.clone()])?], &[])?, &rt::sub(&rt::g(n::G_PROPERTY_WORDS), &rt::g(n::G_GENERIC_ASK))?)?));
}
static SIG__names_a_property: rt::Sig = rt::Sig { name: "_names_a_property", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A bare ask with the thing it is about on the end: "what should i see" -> "what should
/// i see rome". The words the entry matches on are in the subject, so the ask carries it.
pub fn _with_bare_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_subject = V::Undef;
    let mut v_wanted = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_BARE_ASK), "match", &[v_text.clone()], &[])?) {
        return Ok(v_text.clone());
    }
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    if (!rt::truthy(&v_subject) || rt::truthy(&rt::method(&rt::g(n::G_TIME_WORD), "match", &[rt::strip(&v_subject)?], &[])?)) {
        return Ok(v_text.clone());
    }
    v_wanted = V::list({ let mut l708: Vec<V> = Vec::new();
    for x709 in rt::iter(&rt::split(&v_subject)?)? {
    let v_word = x709;
    l708.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
    }
l708 });
    if { let mut r710 = false;
    'g710: for x711 in rt::iter(&v_wanted)? {
    let v_word = x711;
    if rt::contains(&rt::lower(&v_text)?, &v_word)? { r710 = true; break 'g710; }
    }
r710 } {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(&v_text, "rstrip", &[rt::k(K + 53 /* ?.!  */).clone()], &[])?, rt::k(K + 4 /*   */))?, &v_subject)?);
}
static SIG__with_bare_subject: rt::Sig = rt::Sig { name: "_with_bare_subject", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The things a "that" in the line could mean, newest first.
///
/// The subject is not always the newest thing: "we are going to rome" then "we are going to
/// lisbon" leaves the subject on Rome, and answering the second trip with the first trip's
/// figure is a wrong answer where a hedge is not. So the thing the last turn named is tried
/// first, then the thing the store resolved the pronoun to, then the subject. Each candidate
/// still has to reach an entry that is about it, so a word that is nobody's subject ("going")
/// finds nothing and the next one is tried.
pub fn _the_things_to_try(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_things = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_value = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_out = V::Undef;
    let mut v_thing = V::Undef;
    v_things = V::list(vec![]);
    v_leans = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 23 /* leans_on */))? } else { V::None };
    if rt::isa(&v_leans, &[B::dict]) {
        'l714: for x712 in rt::iter(&{ let o713 = rt::get(&v_leans, rt::k(K + 81 /* words */))?; if rt::truthy(&o713) { o713 } else { V::list(vec![]) } })? {
            v_word = x712;
            if (rt::isa(&v_word, &[B::str]) && rt::gt(&V::int(rt::len(&rt::strip(&v_word)?)?), &V::Int(2))?) {
                let _ = rt::method(&v_things, "append", &[rt::lower(&rt::strip(&v_word)?)?], &[])?;
            }
        }
    }
    v_ref = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 139 /* ref */))? } else { V::None };
    if rt::isa(&v_ref, &[B::dict]) {
        'l716: for x715 in rt::iter(rt::k(K + 140))? {
            v_word = x715;
            v_value = rt::get(&v_ref, &v_word)?;
            if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
                let _ = rt::method(&v_things, "append", &[rt::strip(&v_value)?], &[])?;
                break 'l716;
            }
        }
    }
    if rt::truthy(&crate::memory::topics::subject(&[v_memory.clone()])?) {
        let _ = rt::method(&v_things, "append", &[crate::memory::topics::subject(&[v_memory.clone()])?], &[])?;
    }
    let p717_0 = rt::b(B::set, &[], &[])?;
    let p717_1 = V::list(vec![]);
    v_seen = p717_0;
    v_out = p717_1;
    'l719: for x718 in rt::iter(&v_things)? {
        v_thing = x718;
        if (rt::truthy(&v_thing) && !rt::contains(&v_seen, &v_thing)?) {
            let _ = rt::method(&v_seen, "add", &[v_thing.clone()], &[])?;
            let _ = rt::method(&v_out, "append", &[v_thing.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_things_to_try: rt::Sig = rt::Sig { name: "_the_things_to_try", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The entry for `thing` and its reply to the line, or (None, None) when no entry answers it
/// as that thing. The line is written out with the thing in place of its "that".
pub fn _the_answer_from_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_fuller = V::Undef;
    let mut v_wider = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 141).clone());
    }
    v_fuller = if rt::eq(&v_thing, &crate::memory::topics::subject(&[v_memory.clone()])?) { self::_with_subject(&[v_text.clone(), v_memory.clone(), V::None])? } else { self::_with_the_thing(&[v_text.clone(), v_thing.clone()])? };
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&rt::str(&v_text))?) {
        return Ok(rt::k(K + 141).clone());
    }
    v_wider = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
    let w720 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_wider = v_wider.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    Ok(crate::knowledge::lookup::find(&[v_wider.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_wider.clone()])?;
    let u720 = rt::unpack(&w720, 2)?;
    v_found = u720[0].clone();
    v_said = u720[1].clone();
    if (rt::is_none(&v_found) || !rt::truthy(&self::_is_about(&[v_found.clone(), v_thing.clone()])?) || rt::truthy(&self::_said_before(&[v_said.clone(), v_memory.clone(), V::Int(3)])?)) {
        return Ok(rt::k(K + 141).clone());
    }
    return Ok(V::tuple(vec![v_found.clone(), v_said.clone()]));
}
static SIG__the_answer_from_thing: rt::Sig = rt::Sig { name: "_the_answer_from_thing", params: &["text", "thing", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line with its "that"/"it" written out as the thing: "...that cost" -> "...the rome
/// cost". The line itself when it has no such word.
pub fn _with_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&rt::str(&v_text))?;
    v_said = V::list({ let mut l721: Vec<V> = Vec::new();
    for x722 in rt::iter(&v_words)? {
    let v_word = x722;
    l721.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?);
    }
l721 });
    if !rt::truthy(&v_thing) {
        return Ok(v_text.clone());
    }
    'l724: for x723 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w725 = x723;
        let u725 = rt::unpack(&w725, 2)?;
        v_i = u725[0].clone();
        v_word = u725[1].clone();
        if rt::contains(&rt::g(n::G_REFERRING), &v_word)? {
            let w726 = rt::add(rt::k(K + 49 /* the  */), &v_thing)?;
            rt::set_index(&v_words, &v_i, w726)?;
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?);
        }
    }
    return Ok(v_text.clone());
}
static SIG__with_the_thing: rt::Sig = rt::Sig { name: "_with_the_thing", params: &["text", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the composer is already holding this line inside a safety thread.
///
/// A follow-up in a first-aid chat ("should i put butter on it" after a burn) is the composer's
/// turn: it has the careful continuation, and the knowledge base would have to widen the line
/// with the conversation's subject to reach an entry at all ("...on the oven"), which answers a
/// question nobody asked. One door, so the wording and the judgement of what still counts as the
/// same thread stay in bot/compose/.
pub fn _care_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r727: Result<(), rt::Exc> = 't727: {
        let _ = rt::tr!('t727, rt::import_from(crate::compose::ID, "fallback"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t727, crate::compose::fallback::careful(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e727) = r727 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__care_holds: rt::Sig = rt::Sig { name: "_care_holds", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the subject names the entry, not just brushes one of its words.
///
/// The subject put on the end of a follow-up is a gist, and a gist holds words that belong to
/// other things: "keep getting security code" shares "security" with the airport scanner entry,
/// which is not what the conversation is about. So the entry has to match a phrase of the
/// subject, or at least two of its words.
pub fn _named_by(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_low = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    let mut v_subject_keys = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    v_keys = self::_key_words(&[v_item.clone()])?;
    v_low = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&v_subject)?)?, rt::k(K + 4 /*   */))?;
    v_phrases = rt::b(B::set, &[], &[])?;
    'l730: for x728 in rt::iter(&{ let o729 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o729) { o729 } else { rt::k(K + 8).clone() } })? {
        v_part = x728;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l732: for x731 in rt::iter(&v_options)? {
            v_option = x731;
            v_option = rt::strip(&rt::lower(&rt::str(&v_option))?)?;
            if (rt::contains(&v_option, rt::k(K + 4 /*   */))? && rt::contains(&v_low, &v_option)?) {
                let _ = rt::method(&v_phrases, "add", &[v_option.clone()], &[])?;
            }
        }
    }
    if rt::truthy(&v_phrases) {
        return Ok(V::Bool(true));
    }
    v_subject_keys = rt::b(B::set, &[], &[])?;
    'l735: for x733 in rt::iter(&rt::slice(&{ let o734 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o734) { o734 } else { rt::k(K + 8).clone() } }, &V::None, &V::Int(1), &V::None)?)? {
        v_part = x733;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l737: for x736 in rt::iter(&v_options)? {
            v_option = x736;
            'l739: for x738 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_option))?)?)? {
                v_word = x738;
                let _ = rt::method(&v_subject_keys, "add", &[{ let o740 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o740) { o740 } else { v_word.clone() } }], &[])?;
            }
        }
    }
    if rt::eq(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(1)) {
        return Ok(V::Bool(rt::truthy(&v_subject_keys)));
    }
    v_found = V::Int(0);
    'l742: for x741 in rt::iter(&rt::split(&v_low)?)? {
        v_word = x741;
        v_word = rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::contains(&v_subject_keys, &v_word)?) {
            let z743 = V::Int(1);
            rt::iadd(&mut v_found, &z743)?;
        }
    }
    return Ok(V::Bool(rt::ge(&v_found, &V::Int(2))?));
}
static SIG__named_by: rt::Sig = rt::Sig { name: "_named_by", params: &["item", "subject"], positional: 2, vararg: false, kwarg: false };

/// True when the thing the chat is on is also what the last answer was about.
///
/// "and what about holidays" adds a dimension to the thing on screen, so the thing is read with
/// it - but only while the answer just given was about that thing. The chat on a dog went on to
/// "im going to italy in may", which the Italy entry answered, and the next line ("what about
/// money") was hung on the dog and got the price of a puppy. A stored subject can lag a topic
/// change by a turn; the answer that was just given does not.
pub fn _the_answer_was_about_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_subject = V::Undef;
    let mut v_last = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_words = V::Undef;
    v_subject = rt::lower(&rt::str(&{ let o744 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o744) { o744 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    v_last = rt::get(&v_memory, rt::k(K + 36 /* entry_answer */))?;
    v_keys = if rt::isa(&v_last, &[B::dict]) { rt::call(&rt::b(B::getattr_, &[v_last.clone(), rt::k(K + 142 /* get */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v__ = a[0].clone();
    Ok(V::None)
}) }], &[])?, &[rt::k(K + 38 /* keys */).clone()], &[])? } else { V::None };
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(true));
    }
    v_words = V::set({ let mut t745 = rt::Set::default();
    for x746 in rt::iter(&rt::split(&v_subject)?)? {
    let v_word = x746;
    let y745 = rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    rt::set_put(&mut t745, y745)?;
    }
t745 });
    return Ok(V::Bool(rt::meets(&v_words, &V::set({ let mut t747 = rt::Set::default();
    for x748 in rt::iter(&v_keys)? {
    let v_key = x748;
    let y747 = rt::method(&rt::lower(&rt::str(&v_key))?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    rt::set_put(&mut t747, y747)?;
    }
t747 }))?));
}
static SIG__the_answer_was_about_the_subject: rt::Sig = rt::Sig { name: "_the_answer_was_about_the_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Every length of time a piece of text states, in minutes, as (low, high) pairs.
pub fn _minutes_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stated = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(V::list(vec![]));
    }
    v_stated = rt::method(&rt::g(n::G__HOURS_AND_MINUTES), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::rem(rt::k(K + 143 /* %d minutes */), &rt::add(&rt::mul(&rt::b(B::int, &[rt::method(&v_m, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(60))?, &rt::b(B::int, &[rt::method(&v_m, "group", &[V::Int(2)], &[])?], &[])?)?)?)
}) }, v_text.clone()], &[])?;
    v_found = V::list(vec![]);
    'l750: for x749 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 144).clone(), v_stated.clone(), V::Int(2)], &[])?)? {
        v_match = x749;
        v_unit = if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?, "startswith", &[rt::k(K + 145).clone()], &[])?) { V::Int(60) } else { V::Int(1) };
        v_low = rt::mul(&rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?, &v_unit)?;
        v_high = rt::mul(&rt::b(B::int, &[{ let o751 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o751) { o751 } else { rt::method(&v_match, "group", &[V::Int(1)], &[])? } }], &[])?, &v_unit)?;
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_low.clone(), v_high.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__minutes_in: rt::Sig = rt::Sig { name: "_minutes_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when two answers give lengths of time that cannot both be about the same thing.
///
/// "40 minutes" and "1 hour 40 minutes" are two answers to "how long does this take", and a
/// bird cannot be both. Two answers are apart when one states a span the other's spans leave
/// out: a rate and a total ("20 minutes per 500g plus 20 minutes, so a 2kg bird takes about 1
/// hour 40") is apart from a short figure that is neither of them.
pub fn _a_figure_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_theirs = a[1].clone();
    let mut v_mine_spans = V::Undef;
    let mut v_their_spans = V::Undef;
    v_mine_spans = self::_minutes_in(&[v_mine.clone()])?;
    v_their_spans = self::_minutes_in(&[v_theirs.clone()])?;
    if (!rt::truthy(&v_mine_spans) || !rt::truthy(&v_their_spans)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r752 = false;
    'g752: for x753 in rt::iter(&v_mine_spans)? {
    let u754 = rt::unpack(&x753, 2)?;
    let v_low = u754[0].clone();
    let v_high = u754[1].clone();
    for x755 in rt::iter(&v_their_spans)? {
    let u756 = rt::unpack(&x755, 2)?;
    let v_low_other = u756[0].clone();
    let v_high_other = u756[1].clone();
    if (rt::lt(&v_high_other, &v_low)? || rt::lt(&v_high, &v_low_other)?) { r752 = true; break 'g752; }
    }
    }
r752 }));
}
static SIG__a_figure_apart: rt::Sig = rt::Sig { name: "_a_figure_apart", params: &["mine", "theirs"], positional: 2, vararg: false, kwarg: false };

/// True when the part is a sum of money and nothing else ("£800 to £1,200.").
pub fn _only_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(V::Bool(false));
    }
    v_words = crate::memory::narrow::words_of(&[v_part.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::k(K + 146 /* [\\u00a3$\\u20ac]|\\bpounds?\\b|\\bquid\\b */).clone(), v_part.clone()], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(6))?)));
}
static SIG__only_a_figure: rt::Sig = rt::Sig { name: "_only_a_figure", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The numbers a line states, comma or not: "£400,000" and "400000" are one figure.
pub fn _figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t757 = rt::Set::default();
    for x758 in rt::iter(&rt::method(&rt::g(n::G_FIGURE), "findall", &[rt::str(&{ let o759 = v_text.clone(); if rt::truthy(&o759) { o759 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_one = x758;
    let y757 = rt::method(&v_one, "replace", &[rt::k(K + 147 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    rt::set_put(&mut t757, y757)?;
    }
t757 }));
}
static SIG__figures: rt::Sig = rt::Sig { name: "_figures", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words that name a thing: keyed on by a handful of entries, not by the whole base.
///
/// Asking every word any entry is keyed on is too wide to be useful - "ive never done one
/// before" is four such words, and a guard that refuses a follow-up for any of them turns
/// ordinary chats into a punt ("how do i give a talk at work" then "ive never done one
/// before" lost its answer). A thing the base knows has a name, and a name keys a few entries:
/// "fluent" keys one, "pension" five, "presentation" nine. "put" keys 74 entries and "one" 99,
/// so neither is a name.
pub fn _name_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_counted = V::Undef;
    let mut v_domains = V::Undef;
    let mut v_one = V::Undef;
    let mut v_field = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&rt::g(n::G__NAME_WORDS)) {
        v_counted = V::dict(rt::Dict::default());
        v_domains = V::dict(rt::Dict::default());
        let r762: Result<(), rt::Exc> = 't762: {
            'l764: for x763 in rt::tr!('t762, rt::iter(&rt::tr!('t762, crate::knowledge::entries(&[])))) {
                v_one = x763;
                v_field = rt::tr!('t762, rt::b(B::getattr_, &[v_one.clone(), rt::k(K + 80 /* domain */).clone(), V::None], &[]));
                'l766: for x765 in rt::tr!('t762, rt::iter(&rt::tr!('t762, self::_key_words(&[v_one.clone()])))) {
                    v_word = x765;
                    let w767 = rt::tr!('t762, rt::add(&rt::tr!('t762, rt::method(&v_counted, "get", &[v_word.clone(), V::Int(0)], &[])), &V::Int(1)));
                    rt::tr!('t762, rt::set_index(&v_counted, &v_word, w767));
                    if rt::truthy(&v_field) {
                        let _ = rt::tr!('t762, rt::method(&rt::tr!('t762, rt::method(&v_domains, "setdefault", &[v_word.clone(), rt::tr!('t762, rt::b(B::set, &[], &[]))], &[])), "add", &[v_field.clone()], &[]));
                    }
                }
            }
            Ok(())
        };
        if let Err(e762) = r762 {
            {
                v_counted = V::dict(rt::Dict::default());
                v_domains = V::dict(rt::Dict::default());
            }
        }
        rt::gset(n::G__NAME_WORDS, V::set({ let mut t770 = rt::Set::default();
        for x771 in rt::iter(&rt::method(&v_counted, "items", &[], &[])?)? {
        let u772 = rt::unpack(&x771, 2)?;
        let v_word = u772[0].clone();
        let v_seen = u772[1].clone();
        if !rt::le(&v_seen, &rt::g(n::G_FEW_ENTRIES))? { continue; }
        let y770 = v_word.clone();
        rt::set_put(&mut t770, y770)?;
        }
t770 }));
        let _ = rt::method(&rt::g(n::G__NAME_DOMAINS), "clear", &[], &[])?;
        let _ = rt::method(&rt::g(n::G__NAME_DOMAINS), "update", &[{ let mut d773 = rt::Dict::default();
        for x774 in rt::iter(&rt::g(n::G__NAME_WORDS))? {
        let v_word = x774;
        let (a773, b773) = (v_word.clone(), rt::method(&v_domains, "get", &[v_word.clone(), rt::b(B::set, &[], &[])?], &[])?);
        rt::dict_put(&mut d773, a773, b773)?;
        }
V::dict(d773) }], &[])?;
    }
    return Ok(rt::g(n::G__NAME_WORDS));
}
static SIG__name_words: rt::Sig = rt::Sig { name: "_name_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// A word that says how a line is put, not what it is about: "until", "theyre", "should".
pub fn _filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_tail = V::Undef;
    if (rt::contains(&rt::g(n::G_GENERIC), &v_word)? || rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? || rt::contains(&rt::g(n::G_NOT_NEW), &v_word)?) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)? || rt::contains(&rt::g(n::G_WHEN_NOT_A_THING), &v_word)?) {
        return Ok(V::Bool(true));
    }
    'l776: for x775 in rt::iter(rt::k(K + 148))? {
        v_tail = x775;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_tail.clone()], &[])?) && rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__filler: rt::Sig = rt::Sig { name: "_filler", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a thing this entry never mentions.
///
/// A follow-up is written out with the subject on the end and the entry is read from that
/// rewrite, so nothing looked at the words the person actually typed: "how long until i'm
/// fluent" after "i practice on the bus" became "how long until i'm fluent for the practice
/// bus?" and the coach price (bus, how long) answered it. "fluent" is a word the knowledge base
/// keys an entry on - the language one - and the coach entry never says it, so the widening put
/// the wrong thing back. A name the base knows, that this entry does not say, is that case; the
/// words that only say how a line is put, and the common words that ride along in a key, are not
/// names and never block.
pub fn _left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_names = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_field = V::Undef;
    v_keys = self::_key_words(&[v_item.clone()])?;
    v_names = self::_name_words(&[])?;
    'l779: for x777 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o778 = v_text.clone(); if rt::truthy(&o778) { o778 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        v_word = x777;
        v_word = rt::method(&v_word, "rstrip", &[rt::k(K + 149 /* ' */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::truthy(&self::_filler(&[v_word.clone()])?)) {
            continue 'l779;
        }
        v_bare = { let o780 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o780) { o780 } else { v_word.clone() } };
        if (rt::contains(&v_keys, &v_bare)? || rt::contains(&v_keys, &v_word)?) {
            continue 'l779;
        }
        if (rt::contains(&v_names, &v_bare)? || rt::contains(&v_names, &v_word)?) {
            v_field = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), V::None], &[])?;
            if !{ let mut r781 = false;
            'g781: for x782 in rt::iter(&V::tuple(vec![v_word.clone(), v_bare.clone()]))? {
            let v_form = x782;
            if rt::contains(&rt::method(&rt::g(n::G__NAME_DOMAINS), "get", &[v_form.clone(), rt::k(K + 8).clone()], &[])?, &v_field)? { r781 = true; break 'g781; }
            }
r781 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__left_out: rt::Sig = rt::Sig { name: "_left_out", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed on a word the line itself says: "wear" in "what do i wear".
///
/// A word that only gives the shape of the ask names nothing of its own: "how long should i cook
/// it for next time" was keyed on "long" and on "next" - the words of the plan entry, whose keys
/// hold the length of a job and "next week" - so the line was read as a plan question from
/// another subject, and the rice answer came back whole instead of its twelve minutes.
pub fn _keyed_on_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_word = V::Undef;
    v_keys = self::_key_words(&[v_item.clone()])?;
    'l784: for x783 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_text))?], &[])?)? {
        v_word = x783;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_GENERIC), &v_word)? || rt::contains(&rt::g(n::G_NOT_NEW), &v_word)? || rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)?) {
            continue 'l784;
        }
        if rt::contains(&v_keys, &{ let o785 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o785) { o785 } else { v_word.clone() } })? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__keyed_on_the_line: rt::Sig = rt::Sig { name: "_keyed_on_the_line", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed on a word of the subject: "save money" is about saving.
pub fn _shares_a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_word = V::Undef;
    v_keys = self::_key_words(&[v_item.clone()])?;
    'l787: for x786 in rt::iter(&rt::split(&rt::lower(&v_subject)?)?)? {
        v_word = x786;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::contains(&v_keys, &{ let o788 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o788) { o788 } else { v_word.clone() } })?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__shares_a_word: rt::Sig = rt::Sig { name: "_shares_a_word", params: &["item", "subject"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks for a figure and the entry's answer names none of that kind.
///
/// Only an answer that holds no figure is turned away: one that states a figure in any of the
/// shapes a person writes it (£80 to £200, "20 to 30 minutes", "a couple of minutes")
/// is answering the line. An entry that answers a step or a reason is asked for one, so it
/// never comes here. A reply chosen later from a callable cannot be read, and is left alone.
pub fn _answers_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_one = V::Undef;
    let mut v_pattern = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::Bool(true));
    }
    v_kind = crate::memory::narrow::kind_of(&[v_text.clone()])?;
    if !rt::contains(&rt::g(n::G_FIGURE_ASKS), &v_kind)? {
        return Ok(V::Bool(true));
    }
    v_wanted = rt::set(vec![v_kind.clone()])?;
    if rt::contains(rt::k(K + 150), &v_kind)? {
        let _ = rt::method(&v_wanted, "add", &[rt::k(K + 151 /* money */).clone()], &[])?;
    }
    'l790: for x789 in rt::iter(&v_wanted)? {
        v_one = x789;
        v_pattern = rt::get(&rt::g(n::G_SIGNALS), &v_one)?;
        if (!rt::is_none(&v_pattern) && rt::truthy(&rt::method(&v_pattern, "search", &[v_reply.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__answers_the_figure: rt::Sig = rt::Sig { name: "_answers_the_figure", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks how to say something rather than what the thing is.
pub fn _asks_how_to_say_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SAY_IT), "search", &[{ let o791 = v_text.clone(); if rt::truthy(&o791) { o791 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__asks_how_to_say_it: rt::Sig = rt::Sig { name: "_asks_how_to_say_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the entry is in the same field as the thing the subject names, or has no field.
pub fn _in_the_subjects_field(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_field = V::Undef;
    v_field = rt::get(&if rt::truthy(&v_subject) { crate::understanding::understand(&[v_subject.clone(), V::None])? } else { V::dict(rt::Dict::default()) }, rt::k(K + 22 /* topic */))?;
    if !rt::truthy(&v_field) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::eq(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), V::None], &[])?, &v_field)));
}
static SIG__in_the_subjects_field: rt::Sig = rt::Sig { name: "_in_the_subjects_field", params: &["item", "subject"], positional: 2, vararg: false, kwarg: false };

/// The words in the line that name a thing of its own, not the ask or the subject on screen.
///
/// A question is not a follow-up just because it is a question: "how much is a tv licence" after
/// "what is a credit score" was read as one that had left its subject out, the credit score was
/// hung on the end of it, and "how much" is a property the credit entry knows - so the licence
/// question came back as the credit report, and so did a driving licence and a tip. The words
/// that make it a question (how, much, should) are not the thing asked about; "tv" and "licence"
/// are. A line that brings no such word ("and how much is that", "how long does it take") really
/// has left its subject out and keeps the follow-up.
pub fn _own_thing_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_understood = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    v_subject = rt::lower(&rt::str(&{ let o793 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o793) { o793 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_out = V::list(vec![]);
    'l796: for x794 in rt::iter(&{ let o795 = rt::get(&v_understood, rt::k(K + 152 /* keywords */))?; if rt::truthy(&o795) { o795 } else { V::list(vec![]) } })? {
        v_word = x794;
        v_low = rt::lower(&rt::str(&v_word))?;
        if (rt::contains(&rt::g(n::G__ASKING_ONLY), &v_low)? || rt::contains(&v_subject, &v_low)? || rt::truthy(&rt::method(&v_low, "isdigit", &[], &[])?) || rt::lt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
            continue 'l796;
        }
        let _ = rt::method(&v_out, "append", &[v_low.clone()], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__own_thing_words: rt::Sig = rt::Sig { name: "_own_thing_words", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// False when the entry is from a part of the knowledge base this talk never touched.
///
/// A follow-up names no thing of its own, so its bare words can look like a thing they are not:
/// "we got a puppy" and then "how long until he is house trained" reached the first-home entry
/// off "house" and answered with a deposit plan the puppy conversation had nothing to do with.
/// The entry has to be about the thing the conversation is on, or about a topic the line itself
/// names; when it is neither, this module steps aside and the one with the real answer gets it.
///
/// A line that says it is changing the subject is not a follow-up at all: "ok changing the
/// subject, im planning a curry tonight" after a dripping tap is about the curry, and reading
/// its words against the tap threw away the recipe that answers it. The person has told us the
/// old thing is done with, so nothing below treats them as still leaning on it.
pub fn _about_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reading = a[3].clone();
    let mut v_read = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_turns = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o798 = v_memory.clone(); if rt::truthy(&o798) { o798 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* understood */))? } else { V::None };
    if (rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 153 /* change_of_subject */))?)) {
        return Ok(V::Bool(true));
    }
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || rt::eq(&rt::get(&v_record, rt::k(K + 85 /* turn */))?, &V::int(rt::len(&{ let o799 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o799) { o799 } else { V::list(vec![]) } })?))) {
        return Ok(V::Bool(true));
    }
    v_thing = self::_head_thing(&[v_subject.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_is_about(&[v_item.clone(), v_thing.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_names_the_entry(&[v_text.clone(), v_item.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_definition_of_the_entry(&[v_text.clone(), v_item.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_names_the_thing_apart_from_the_talk(&[v_item.clone(), v_text.clone(), v_subject.clone(), v_reading.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_why_line_that_names(&[v_item.clone(), v_reading.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_field_on_the_screen(&[v_item.clone(), v_text.clone(), v_reading.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_says_the_ask_whole(&[v_text.clone(), v_item.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_names_its_own_thing(&[v_text.clone(), v_memory.clone()])?) && rt::truthy(&self::_agrees_with_its_own_field(&[v_item.clone(), v_reading.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::knowledge::lookup::about_the_topic(&[v_item.clone(), v_reading.clone()])?);
}
static SIG__about_the_talk: rt::Sig = rt::Sig { name: "_about_the_talk", params: &["item", "text", "memory", "reading"], positional: 4, vararg: false, kwarg: false };

/// True when the entry is in the field the line itself is read as, or in no field at all.
///
/// An entry that carries no topic cannot disagree with the line, and the entry the line's own
/// words reach is the entry for it.
pub fn _agrees_with_its_own_field(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    if rt::is_none(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 22 /* topic */).clone(), V::None], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::knowledge::lookup::about_the_topic(&[v_item.clone(), v_reading.clone()])?);
}
static SIG__agrees_with_its_own_field: rt::Sig = rt::Sig { name: "_agrees_with_its_own_field", params: &["item", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the entry's own subject and the entry is from the field on screen.
///
/// The field of the answer is a fact about the talk; the topic the line is read as is a guess
/// from its words, and one word can carry it into another field: "im skint this month" / "i get
/// paid on friday" / "what should i cut first" was read as a question about a body because
/// "cut" is a body word, so the money row that answers it was stood down as a field this talk
/// never touched and the person got a shrug for the step their own conversation had set up.
///
/// The line has to say one of the entry's own subject phrases, which is what keeps this from
/// lifting an entry in over the answer the line really asks for: after "my son is being
/// bullied", "how do i help with homework without fighting" says "cut first" to no card and
/// keeps the homework answer, while a family card that only shares the single word "fight" with
/// it is not the thing the line names.
pub fn _the_field_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_reading = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_last = V::Undef;
    let mut v_domain = V::Undef;
    if (!rt::isa(&v_reading, &[B::dict]) || !rt::eq_str(&rt::get(&v_reading, rt::k(K + 29 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 82 /* last_answer */))? } else { V::None };
    v_domain = if rt::isa(&v_last, &[B::dict]) { rt::str(&{ let o800 = rt::get(&v_last, rt::k(K + 80 /* domain */))?; if rt::truthy(&o800) { o800 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    if (!rt::truthy(&v_domain) || !rt::eq(&v_domain, &rt::str(&{ let o801 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o801) { o801 } else { rt::k(K + 0 /*  */).clone() } }))) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_last_turn_answered_from_the_field(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_says_a_subject_phrase(&[v_item.clone(), v_text.clone()])?);
}
static SIG__the_field_on_the_screen: rt::Sig = rt::Sig { name: "_the_field_on_the_screen", params: &["item", "text", "reading", "memory"], positional: 4, vararg: false, kwarg: false };

/// True when the turn before this one was the field's answer rather than an acknowledgement.
///
/// "im skint this month" / "i get paid on friday" / "what should i cut first" is a chat where the
/// middle line only said a detail ("Got it - you get paid on friday"), and the follow-up is the
/// field's own question. The connection chat is the other shape: the middle turn *was* the
/// answer, so the person is adding to what they were told.
pub fn _last_turn_answered_from_the_field(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::get(&v_memory, rt::k(K + 82 /* last_answer */))?;
    v_reply = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 6 /* reply */))? } else { v_last.clone() };
    v_said = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* bot */))? } else { V::None };
    if (!rt::isa(&v_reply, &[B::str]) || !rt::isa(&v_said, &[B::str])) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_same_answer(&[v_reply.clone(), v_said.clone()])?);
}
static SIG__last_turn_answered_from_the_field: rt::Sig = rt::Sig { name: "_last_turn_answered_from_the_field", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a subject of the entry in so many words, two words or more.
///
/// The first key part of an entry is its subject, and a phrase of it that the person wrote
/// ("cut first", "where can i save") is not a pairing two unrelated lines share by accident. A
/// single word is, which is why one is not enough here.
pub fn _says_a_subject_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_key = V::Undef;
    let mut v_first = V::Undef;
    let mut v_said = V::Undef;
    let mut v_option = V::Undef;
    let mut v_phrase = V::Undef;
    v_key = { let o802 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o802) { o802 } else { rt::k(K + 8).clone() } };
    if !rt::truthy(&v_key) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&v_key, &V::Int(0))?;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::b(B::re_findall, &[rt::k(K + 154 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o803 = v_text.clone(); if rt::truthy(&o803) { o803 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?)?, rt::k(K + 4 /*   */))?;
    'l805: for x804 in rt::iter(&if !rt::isa(&v_first, &[B::str]) { v_first.clone() } else { V::tuple(vec![v_first.clone()]) })? {
        v_option = x804;
        v_phrase = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_option))?)?], &[])?;
        if (rt::contains(&v_phrase, rt::k(K + 4 /*   */))? && rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_a_subject_phrase: rt::Sig = rt::Sig { name: "_says_a_subject_phrase", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the line names the thing this entry is about, with a determiner in front of it.
///
/// The entry's own subject words are the test, not the asks in the rest of its key
/// ("worth", "get", "buy"): a person saying "a smart meter" has named the meter, and the
/// entry is about the meter. This is what tells a real new subject from a word that only sits
/// inside another one: the puppy talk's "house trained" names no house, so the first-home
/// entry still stands down, and the washing machine talk's "a smart meter" does name one, so
/// the meter's entry answers instead of "that's your call, not mine".
pub fn _names_the_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_things = V::Undef;
    let mut v_heads = V::Undef;
    let mut v_option = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v__ = V::Undef;
    v_first = { let o806 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o806) { o806 } else { rt::k(K + 8).clone() } };
    v_things = if (rt::truthy(&v_first) && !rt::isa(&rt::index(&v_first, &V::Int(0))?, &[B::str])) { rt::index(&v_first, &V::Int(0))? } else { rt::k(K + 8).clone() };
    v_heads = rt::b(B::set, &[], &[])?;
    'l808: for x807 in rt::iter(&v_things)? {
        v_option = x807;
        v_words = rt::split(&rt::lower(&rt::str(&v_option))?)?;
        if rt::truthy(&v_words) {
            let _ = rt::method(&v_heads, "add", &[{ let o809 = rt::method(&rt::index(&v_words, &V::Int(-1))?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o809) { o809 } else { rt::index(&v_words, &V::Int(-1))? } }], &[])?;
        }
    }
    if !rt::truthy(&v_heads) {
        return Ok(V::Bool(false));
    }
    'l812: for x810 in rt::iter(&rt::method(&rt::g(n::G_NAMING), "finditer", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o811 = v_text.clone(); if rt::truthy(&o811) { o811 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)? {
        v_found = x810;
        'l814: for x813 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 155 /* [a-z-]+ */).clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?)? {
            v_word = x813;
            if rt::contains(&v_heads, &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? {
                return Ok(V::Bool(true));
            }
        }
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o815 = v_text.clone(); if rt::truthy(&o815) { o815 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_mine = rt::split(&v_said)?;
    'l817: for x816 in rt::iter(&rt::b(B::range, &[V::Int(2)], &[])?)? {
        v__ = x816;
        if (rt::truthy(&v_mine) && rt::contains(&rt::g(n::G_OPENS_WITH_AN_AUXILIARY), &rt::index(&v_mine, &V::Int(0))?)?) {
            v_mine = rt::slice(&v_mine, &V::Int(1), &V::None, &V::None)?;
        }
    }
    'l819: for x818 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 155 /* [a-z-]+ */).clone(), rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_mine, &V::None, &V::Int(2), &V::None)?], &[])?], &[])?)? {
        v_word = x818;
        if rt::contains(&v_heads, &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_entry: rt::Sig = rt::Sig { name: "_names_the_entry", params: &["text", "item"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what one of the entry's own words means ("what is inflation").
///
/// A request to explain a word names that word as plainly as "a smart meter" names the meter,
/// but it carries no determiner in front of it, so `_names_the_entry` does not see it and the
/// line was read as a follow-up that names nothing of its own. After any other turn the talk's
/// subject then stood the entry down - "my back hurts after sitting all day" then "what is
/// inflation" got the search hedge, "who invented the telephone" then "what is apr" too - and
/// the same line answered in one conversation and punted in another, which is the shape of
/// mistake STYLE.md calls out. The question is a new subject, so it is that entry's question
/// whatever the talk before it was on.
///
/// The words in front of the subject have to be the ask itself ("what", "whats", "explain",
/// "the meaning of"), which keeps "what is the best way to clean a sofa" off the sofa row:
/// "best", "way" and "clean" are not words of a request to explain a sofa.
pub fn _a_definition_of_the_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_things = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_option = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    v_words = V::list({ let mut l820: Vec<V> = Vec::new();
    for x821 in rt::iter(&rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o822 = v_text.clone(); if rt::truthy(&o822) { o822 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?)? {
    let v_word = x821;
    l820.push(rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?);
    }
l820 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::add(&rt::g(n::G_DEFINITION_WORD_AT), &V::Int(1))?)?) {
        return Ok(V::Bool(false));
    }
    v_first = { let o823 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o823) { o823 } else { rt::k(K + 8).clone() } };
    v_things = if (rt::truthy(&v_first) && !rt::isa(&rt::index(&v_first, &V::Int(0))?, &[B::str])) { rt::index(&v_first, &V::Int(0))? } else { rt::k(K + 8).clone() };
    v_subject = rt::b(B::set, &[], &[])?;
    'l825: for x824 in rt::iter(&v_things)? {
        v_option = x824;
        'l827: for x826 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_option))?)?)? {
            v_word = x826;
            let _ = rt::method(&v_subject, "add", &[{ let o828 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o828) { o828 } else { v_word.clone() } }], &[])?;
        }
    }
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    'l830: for x829 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w831 = x829;
        let u831 = rt::unpack(&w831, 2)?;
        v_at = u831[0].clone();
        v_word = u831[1].clone();
        if !rt::contains(&v_subject, &{ let o832 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o832) { o832 } else { v_word.clone() } })? {
            continue 'l830;
        }
        v_before = rt::slice(&v_words, &V::None, &v_at, &V::None)?;
        if (!rt::truthy(&v_before) || !{ let mut r833 = false;
        'g833: for x834 in rt::iter(&v_before)? {
        let v_one = x834;
        if rt::contains(&rt::g(n::G_EXPLAIN_LEADS), &v_one)? { r833 = true; break 'g833; }
        }
r833 }) {
            continue 'l830;
        }
        if { let mut r835 = true;
        'g835: for x836 in rt::iter(&v_before)? {
        let v_one = x836;
        if !rt::contains(&rt::g(n::G_EXPLAIN_FILLER), &v_one)? { r835 = false; break 'g835; }
        }
r835 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_definition_of_the_entry: rt::Sig = rt::Sig { name: "_a_definition_of_the_entry", params: &["text", "item"], positional: 2, vararg: false, kwarg: false };

/// True when the line is nothing but one of the entry's own key phrases.
///
/// The phrases are the entry's own wording, so a line that is exactly one of them is asking for
/// this thing and cannot be a detail of whatever the chat was on before. Only phrases of two
/// words or more count: a single key word is the loose match `_about_the_talk` is there to
/// distrust (a puppy's "house trained" holds "house").
pub fn _says_the_ask_whole(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    let mut v_phrase = V::Undef;
    v_said = V::list({ let mut l837: Vec<V> = Vec::new();
    for x838 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o839 = v_text.clone(); if rt::truthy(&o839) { o839 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x838;
    if !!rt::contains(&rt::g(n::G_HANDOVER_FILLER), &v_word)? { continue; }
    l837.push(v_word.clone());
    }
l837 });
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    'l842: for x840 in rt::iter(&{ let o841 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o841) { o841 } else { rt::k(K + 8).clone() } })? {
        v_part = x840;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l844: for x843 in rt::iter(&v_options)? {
            v_option = x843;
            v_phrase = V::list({ let mut l845: Vec<V> = Vec::new();
            for x846 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&v_option))?], &[])?)? {
            let v_word = x846;
            if !!rt::contains(&rt::g(n::G_HANDOVER_FILLER), &v_word)? { continue; }
            l845.push(v_word.clone());
            }
l845 });
            if (rt::ge(&V::int(rt::len(&v_phrase)?), &V::Int(2))? && rt::eq(&v_phrase, &v_said)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_the_ask_whole: rt::Sig = rt::Sig { name: "_says_the_ask_whole", params: &["text", "item"], positional: 2, vararg: false, kwarg: false };

/// True when a why-line names the subject of the entry it reached.
pub fn _a_why_line_that_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    if (!rt::isa(&v_reading, &[B::dict]) || !rt::contains(&{ let o847 = rt::get(&v_reading, rt::k(K + 30 /* asks */))?; if rt::truthy(&o847) { o847 } else { rt::k(K + 8).clone() } }, rt::k(K + 156 /* why */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(crate::knowledge::lookup::names_its_own_subject(&[v_item.clone(), v_reading.clone()])?);
}
static SIG__a_why_line_that_names: rt::Sig = rt::Sig { name: "_a_why_line_that_names", params: &["item", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line ends on this entry's own subject and says nothing of the talk's.
///
/// A subject the store carries forward is only evidence about the line when the line still
/// speaks to it. "i went to the shop today" and then "how do i build endurance" is a new
/// question with its own word in it ("endurance", the fitness row's own subject), and the shop
/// has no part in it; read against the shop's topic the row stood down and the person got a
/// hedge. The word the line ends on is the test, so a loose row still stands down: "how do i
/// bake brownies" ends on the brownies, not on "bake", and the row that answers how to start
/// baking does not take the turn from the brownie recipe. So does the loud case: "my kids wont
/// listen to me" and then "what can i do" names nothing of the music row's at all.
pub fn _names_the_thing_apart_from_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_subject = a[2].clone();
    let mut v_reading = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::isa(&v_reading, &[B::dict]) || !rt::eq_str(&rt::get(&v_reading, rt::k(K + 29 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&crate::knowledge::lookup::names_its_own_subject(&[v_item.clone(), v_reading.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = crate::memory::topics::words(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_is_about(&[v_item.clone(), rt::index(&v_said, &V::Int(-1))?])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_OBJECTS), "intersection", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o848 = v_text.clone(); if rt::truthy(&o848) { o848 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_thing = self::_head_thing(&[v_subject.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    v_words = V::set({ let mut t849 = rt::Set::default();
    for x850 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o851 = v_text.clone(); if rt::truthy(&o851) { o851 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x850;
    let y849 = { let o852 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o852) { o852 } else { v_word.clone() } };
    rt::set_put(&mut t849, y849)?;
    }
t849 });
    return Ok(V::Bool(!rt::contains(&v_words, &{ let o853 = rt::method(&v_thing, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o853) { o853 } else { v_thing.clone() } })?));
}
static SIG__names_the_thing_apart_from_the_talk: rt::Sig = rt::Sig { name: "_names_the_thing_apart_from_the_talk", params: &["item", "text", "subject", "reading"], positional: 4, vararg: false, kwarg: false };

/// True when the line narrows a choice ("i dont want a scary film", "i hate horror books").
pub fn _a_choice_with_one_thing_left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat_words = V::Undef;
    v_flat_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o854 = v_text.clone(); if rt::truthy(&o854) { o854 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?], &[])?], &[])?;
    if !rt::meets(&v_flat_words, &rt::g(n::G_CHOICE_KINDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_refused(&[v_text.clone()])?)));
}
static SIG__a_choice_with_one_thing_left_out: rt::Sig = rt::Sig { name: "_a_choice_with_one_thing_left_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word describes a thing rather than naming one.
pub fn _describes_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_NO_THING_NAMED), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r855 = false;
    'g855: for x856 in rt::iter(&rt::g(n::G__ADJECTIVE_ENDINGS))? {
    let v_ending = x856;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) { r855 = true; break 'g855; }
    }
r855 }));
}
static SIG__describes_the_thing: rt::Sig = rt::Sig { name: "_describes_the_thing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words of the last few turns, the bot's own included.
pub fn _said_in_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_side = V::Undef;
    v_said = rt::b(B::set, &[], &[])?;
    'l861: for x857 in rt::iter(&{ let o858 = rt::get(&{ let o860 = v_memory.clone(); if rt::truthy(&o860) { o860 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o858) { o858 } else { V::list(vec![]) } })? {
        v_turn = x857;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l861;
        }
        'l863: for x862 in rt::iter(rt::k(K + 157))? {
            v_side = x862;
            let _ = rt::method(&v_said, "update", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o864 = rt::get(&v_turn, &v_side)?; if rt::truthy(&o864) { o864 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__said_in_the_talk: rt::Sig = rt::Sig { name: "_said_in_the_talk", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the word, its plural or a longer form of it has been said in the talk.
pub fn _already_in_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = a[1].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_said, &v_word)? || rt::contains(&v_said, &rt::add(&v_word, rt::k(K + 15 /* s */))?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 15 /* s */).clone()], &[])?) && rt::contains(&v_said, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r865 = false;
    'g865: for x866 in rt::iter(&v_said)? {
    let v_one = x866;
    if rt::truthy(&rt::method(&v_one, "startswith", &[v_word.clone()], &[])?) { r865 = true; break 'g865; }
    }
r865 }));
}
static SIG__already_in_the_talk: rt::Sig = rt::Sig { name: "_already_in_the_talk", params: &["word", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a thing for itself rather than only what to do with the subject.
///
/// "is it worth fixing" is the subject's own question and the rewrite answers it; "is it worth
/// fixing my old laptop" names the laptop, so the last subject is not put back into it. A thing
/// the talk has already named is not a new subject: after "the washing machine smells" the
/// drawer it was answered about is part of the same machine, so "i think its the drawer" is
/// still answered about the machine and not as a question about drawers in general.
pub fn _names_its_own_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    v_said = if !rt::is_none(&v_memory) { self::_said_in_the_talk(&[v_memory.clone()])? } else { rt::b(B::set, &[], &[])? };
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_QUANTITY), "search", &[rt::str(&{ let o867 = v_text.clone(); if rt::truthy(&o867) { o867 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 154 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o868 = v_text.clone(); if rt::truthy(&o868) { o868 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    'l870: for x869 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w871 = x869;
        let u871 = rt::unpack(&w871, 2)?;
        v_index = u871[0].clone();
        v_word = u871[1].clone();
        if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 158 /* \\d+(?:s|st|nd|rd|th)? */).clone(), v_word.clone()], &[])?) {
            continue 'l870;
        }
        if (rt::contains(&rt::g(n::G_DESCRIBES_ONE), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_FORMS), &v_word)? || rt::contains(&rt::g(n::G__AUXILIARY), &v_word)?) {
            continue 'l870;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 159 /* e */).clone()], &[])?) && rt::contains(&rt::g(n::G_DESCRIBES_ONE), &rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 160 /* ing */))?)?) {
            continue 'l870;
        }
        if rt::truthy(&self::_describes_the_thing(&[v_word.clone()])?) {
            continue 'l870;
        }
        if { let mut r872 = false;
        'g872: for x873 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?)? {
        let v_word = x873;
        if rt::contains(rt::k(K + 161), &v_word)? { r872 = true; break 'g872; }
        }
r872 } {
            continue 'l870;
        }
        if rt::truthy(&self::_already_in_the_talk(&[v_word.clone(), v_said.clone()])?) {
            continue 'l870;
        }
        v_before = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?;
        if (rt::truthy(&rt::slice(&v_before, &V::Int(-1), &V::None, &V::None)?) && rt::contains(&rt::g(n::G_THING_AFTER), &rt::index(&v_before, &V::Int(-1))?)?) {
            if (rt::eq(&V::int(rt::len(&v_before)?), &V::Int(2)) && rt::contains(&rt::g(n::G_AFTER_A_PLACE), &rt::index(&v_before, &V::Int(0))?)?) {
                continue 'l870;
            }
            return Ok(V::Bool(true));
        }
        if (rt::eq(&V::int(rt::len(&v_before)?), &V::Int(2)) && rt::contains(&rt::g(n::G_THING_AFTER), &rt::index(&v_before, &V::Int(0))?)? && !rt::contains(&rt::g(n::G_THING_AFTER), &rt::index(&v_before, &V::Int(1))?)? && !rt::contains(&rt::g(n::G__AUXILIARY), &rt::index(&v_before, &V::Int(1))?)? && !rt::truthy(&self::_describes_the_thing(&[rt::index(&v_before, &V::Int(1))?])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_its_own_thing: rt::Sig = rt::Sig { name: "_names_its_own_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the topic's own words are on the entry's avoid list.
///
/// The knowledge base says which lines an entry is not about, and the topic is a line the
/// person said. An entry that stands down for it cannot be the answer to a follow-up that has
/// no subject of its own: nothing but the topic could have named it.
pub fn _the_topic_rules_it_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_topic = V::Undef;
    v_topic = if rt::isa(&v_memory, &[B::dict]) { crate::memory::topics::topic_text(&[v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_topic) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&crate::memory::topics::keeps_away(&[v_topic.clone(), v_topic.clone(), v_item.clone()])?)));
}
static SIG__the_topic_rules_it_out: rt::Sig = rt::Sig { name: "_the_topic_rules_it_out", params: &["item", "memory"], positional: 2, vararg: false, kwarg: false };

/// The knowledge entry a follow-up is about, by naming the thing it refers to.
///
/// "How long will it take, start to finish?" after a birthday cake is the question "how long
/// will the birthday cake take?", which the knowledge base answers. Only tried when the line
/// on its own found nothing, so a full question is never rewritten, and a follow-up never
/// gets the answer the bot has just given.
pub fn _in_context(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let v_reject = rt::cell(a[2].clone());
    let mut v_subject = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_refused = V::Undef;
    let v_inner = rt::cell(V::Undef);
    let mut v_understood = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_rewrite = V::Undef;
    let mut v_added = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_item = V::Undef;
    let mut v_skip = V::Undef;
    let mut v_after_used = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_reading_here = V::Undef;
    let mut v_want = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_about = V::Undef;
    let mut v_strict = V::Undef;
    let mut v_loose = V::Undef;
    let mut v_better = V::Undef;
    let mut v_own = V::Undef;
    let mut v_held = V::Undef;
    let mut v_here = V::Undef;
    let mut v_own_words = V::Undef;
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    v_thing = self::_head_thing(&[v_subject.clone()])?;
    v_refused = self::_refused(&[v_text.clone()])?;
    if rt::truthy(&v_refused) {
        v_inner.set(v_reject.get());
        v_reject.set({ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_inner = v_inner.clone(); let v_refused = v_refused.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_one = a[0].clone();
        Ok({ let o875 = self::_hands_back_the_refusal(&[v_one.clone(), v_refused.clone()])?; if rt::truthy(&o875) { o875 } else { { let o874 = V::Bool(!rt::is_none(&rt::bound(&v_inner.get(), "inner")?)); if !rt::truthy(&o874) { o874 } else { rt::call(&rt::bound(&v_inner.get(), "inner")?, &[v_one.clone()], &[])? } } } })
}) });
    }
    v_understood = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 163 /* intent */))?, "ack") {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_how_to_say_it(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::knowledge::lookup::leans_on_a_subject(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_its_own_thing(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_fuller = self::_with_subject(&[v_text.clone(), v_memory.clone(), V::None])?;
    if (rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) && !rt::truthy(&self::_own_thing_words(&[v_text.clone(), v_memory.clone()])?)) {
        v_fuller = self::_about_subject(&[v_text.clone(), v_memory.clone(), V::None])?;
    }
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) {
        v_fuller = self::_with_bare_subject(&[v_text.clone(), v_memory.clone()])?;
        'l877: for x876 in rt::iter(&self::_qualifier_rewrites(&[v_text.clone(), v_memory.clone()])?)? {
            let w878 = x876;
            let u878 = rt::unpack(&w878, 3)?;
            v_rewrite = u878[0].clone();
            v_added = u878[1].clone();
            v_domain = u878[2].clone();
            v_item = self::_from_rewrite(&[v_rewrite.clone(), v_text.clone(), v_memory.clone(), v_reject.get(), v_added.clone(), v_domain.clone()])?;
            if !rt::is_none(&v_item) {
                if rt::truthy(&self::_hands_back_the_refusal(&[v_item.clone(), self::_refused(&[v_text.clone()])?])?) {
                    continue 'l877;
                }
                return Ok(v_item.clone());
            }
        }
    }
    if (rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) && rt::truthy(&self::_the_answer_was_about_the_subject(&[v_memory.clone()])?) && (!rt::truthy(&self::_own_thing_words(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_ADDING_TO_THE_SUBJECT), "match", &[v_text.clone()], &[])?))) {
        v_skip = rt::b(B::set, &[], &[])?;
        v_after_used = V::Bool(false);
        'l880: for x879 in rt::iter(&self::_subject_tails(&[v_text.clone(), v_memory.clone(), crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])?)? {
            v_fuller = x879;
            v_reading = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
            v_after_used = V::Bool(false);
            'l881: loop {
                v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reject = v_reject.clone(); let v_skip = v_skip.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_one = a[0].clone();
                Ok({ let o883 = V::Bool(rt::contains(&v_skip, &rt::getattr(&v_one, "id")?)?); if rt::truthy(&o883) { o883 } else { { let o882 = V::Bool(!rt::is_none(&rt::bound(&v_reject.get(), "reject")?)); if !rt::truthy(&o882) { o882 } else { rt::call(&rt::bound(&v_reject.get(), "reject")?, &[v_one.clone()], &[])? } } } })
}) }, V::Bool(false)])?;
                if rt::is_none(&v_item) {
                    break 'l881;
                }
                let _ = rt::method(&v_skip, "add", &[rt::getattr(&v_item, "id")?], &[])?;
                if !rt::truthy(&self::_named_by(&[v_item.clone(), v_subject.clone()])?) {
                    continue 'l881;
                }
                if (rt::truthy(&v_thing) && !rt::truthy(&self::_is_about(&[v_item.clone(), v_thing.clone()])?)) {
                    continue 'l881;
                }
                v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_reading.clone()])?;
                if !rt::truthy(&rt::strip(&v_reply)?) {
                    continue 'l881;
                }
                if rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) {
                    v_after_used = V::Bool(true);
                    continue 'l881;
                }
                if !rt::truthy(&self::_answers_the_figure(&[v_text.clone(), v_reply.clone()])?) {
                    return Ok(V::None);
                }
                if (rt::truthy(&v_after_used) && !rt::truthy(&self::_keyed_on_the_line(&[v_item.clone(), v_text.clone()])?)) {
                    return Ok(V::None);
                }
                if rt::truthy(&self::_left_out(&[v_item.clone(), v_text.clone()])?) {
                    return Ok(V::None);
                }
                if rt::truthy(&self::_the_topic_rules_it_out(&[v_item.clone(), v_memory.clone()])?) {
                    return Ok(V::None);
                }
                return Ok(v_item.clone());
            }
        }
        return Ok(V::None);
    }
    if (!rt::truthy(&v_fuller) || rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_reading_here = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
    v_inner.set(v_reject.get());
    v_want = { let o884 = v_thing.clone(); if rt::truthy(&o884) { o884 } else { v_subject.clone() } };
    v_fits = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reading_here = v_reading_here.clone(); let v_want = v_want.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok({ let o885 = self::_is_about(&[v_one.clone(), v_want.clone()])?; if !rt::truthy(&o885) { o885 } else { crate::knowledge::lookup::about_the_topic(&[v_one.clone(), v_reading_here.clone()])? } })
}) };
    v_about = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reading_here = v_reading_here.clone(); let v_subject = v_subject.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok({ let o886 = self::_is_about(&[v_one.clone(), v_subject.clone()])?; if !rt::truthy(&o886) { o886 } else { crate::knowledge::lookup::about_the_topic(&[v_one.clone(), v_reading_here.clone()])? } })
}) };
    v_strict = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_fits = v_fits.clone(); let v_inner = v_inner.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok({ let o888 = V::Bool(!rt::truthy(&rt::call(&v_fits.clone(), &[v_one.clone()], &[])?)); if rt::truthy(&o888) { o888 } else { { let o887 = V::Bool(!rt::is_none(&rt::bound(&v_inner.get(), "inner")?)); if !rt::truthy(&o887) { o887 } else { rt::call(&rt::bound(&v_inner.get(), "inner")?, &[v_one.clone()], &[])? } } } })
}) };
    v_loose = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_about = v_about.clone(); let v_inner = v_inner.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok({ let o890 = V::Bool(!rt::truthy(&rt::call(&v_about.clone(), &[v_one.clone()], &[])?)); if rt::truthy(&o890) { o890 } else { { let o889 = V::Bool(!rt::is_none(&rt::bound(&v_inner.get(), "inner")?)); if !rt::truthy(&o889) { o889 } else { rt::call(&rt::bound(&v_inner.get(), "inner")?, &[v_one.clone()], &[])? } } } })
}) };
    v_item = crate::knowledge::lookup::find(&[v_reading_here.clone(), V::None, v_loose.clone(), V::Bool(false)])?;
    if (rt::is_none(&v_item) || !rt::truthy(&self::_in_the_subjects_field(&[v_item.clone(), v_subject.clone()])?)) {
        v_better = crate::knowledge::lookup::find(&[v_reading_here.clone(), V::None, v_strict.clone(), V::Bool(false)])?;
        if (!rt::is_none(&v_better) && (rt::is_none(&v_item) || rt::truthy(&self::_in_the_subjects_field(&[v_better.clone(), v_subject.clone()])?))) {
            v_item = v_better.clone();
        }
    }
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_own = if rt::truthy(&rt::method(&rt::g(crate::memory::n::G_KIND_ASK), "search", &[v_text.clone()], &[])?) { V::None } else { self::_own_thing(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])? };
    if (rt::truthy(&v_own) && !rt::truthy(&self::_is_about(&[v_item.clone(), v_own.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_left_out(&[v_item.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    v_reply = rt::getattr(&v_item, "reply")?;
    if (rt::isa(&v_reply, &[B::list, B::tuple]) || rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?)) {
        v_held = v_reading_here.clone();
        if rt::truthy(&self::_said_before(&[self::_payload(&[v_item.clone(), v_memory.clone(), v_reading_here.clone()])?, v_memory.clone(), V::Int(3)])?) {
            v_here = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
            v_own_words = self::_payload(&[v_item.clone(), v_memory.clone(), v_here.clone()])?;
            if (rt::truthy(&rt::strip(&v_own_words)?) && !rt::truthy(&self::_said_before(&[v_own_words.clone(), v_memory.clone(), V::Int(3)])?)) {
                v_held = v_here.clone();
            }
        }
        return Ok(V::tuple(vec![v_item.clone(), v_held.clone()]));
    }
    if rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_answers_the_figure(&[v_text.clone(), v_reply.clone()])?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_item.clone(), v_reading_here.clone()]));
}
static SIG__in_context: rt::Sig = rt::Sig { name: "_in_context", params: &["text", "memory", "reject"], positional: 3, vararg: false, kwarg: false };

/// The entry a rewritten line reaches, when it is about the last subject and is not a repeat.
///
/// `added` is the word the rewrite put in ("film"): an entry can be about the thing the chat is
/// choosing between without carrying the subject's own word, so either one makes it the entry.
pub fn _from_rewrite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fuller = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reject = a[3].clone();
    let mut v_added = a[4].clone();
    let mut v_domain = a[5].clone();
    let mut v_item = V::Undef;
    let mut v_own = V::Undef;
    let mut v_reply = V::Undef;
    v_item = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?, V::None, v_reject.clone(), V::Bool(false)])?;
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_domain) && !rt::eq(&rt::getattr(&v_item, "domain")?, &v_domain)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_is_about(&[v_item.clone(), crate::memory::topics::subject(&[v_memory.clone()])?])?) || (rt::truthy(&v_added) && rt::truthy(&self::_is_about(&[v_item.clone(), v_added.clone()])?))) {
        return Ok(V::None);
    }
    v_own = self::_own_thing(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?])?;
    if (rt::truthy(&v_own) && !rt::truthy(&self::_is_about(&[v_item.clone(), v_own.clone()])?)) {
        return Ok(V::None);
    }
    v_reply = rt::getattr(&v_item, "reply")?;
    if (rt::isa(&v_reply, &[B::list, B::tuple]) || rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?)) {
        return Ok(v_item.clone());
    }
    if rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) {
        return Ok(V::None);
    }
    return Ok(v_item.clone());
}
static SIG__from_rewrite: rt::Sig = rt::Sig { name: "_from_rewrite", params: &["fuller", "text", "memory", "reject", "added", "domain"], positional: 6, vararg: false, kwarg: false };

/// True when the line before was a how-to-store (or how-to-keep-fresh) question.
pub fn _asks_storing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&{ let o891 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o891) { o891 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_STORING), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__asks_storing: rt::Sig = rt::Sig { name: "_asks_storing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing a keeping follow-up is about, without the storing word the how-to line asked with.
pub fn _keeping_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&{ let o892 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o892) { o892 } else { rt::k(K + 0 /*  */).clone() } })?;
    'l893: loop {
        if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G_STORING), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(&rt::g(n::G_STORING), &rt::method(&rt::index(&v_words, &V::Int(0))?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)?)) { break 'l893; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__keeping_thing: rt::Sig = rt::Sig { name: "_keeping_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The keeping fact a dish the conversation planned says for itself: "it keeps 3 days".
///
/// "im making a beef stew" then "how long will it keep" is a question about that stew, and the
/// plan has its own answer for it. The general cooked-food line is the answer for a dish nobody
/// named, and a worse one for a dish we can name.
pub fn _the_plan_keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_words = V::set({ let mut t894 = rt::Set::default();
    for x895 in rt::iter(&{ let o896 = rt::get(&v_understood, rt::k(K + 81 /* words */))?; if rt::truthy(&o896) { o896 } else { rt::k(K + 8).clone() } })? {
    let v_word = x895;
    let y894 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t894, y894)?;
    }
t894 });
    if (!rt::eq_str(&crate::knowledge::dishes::ask_kind(&[v_understood.clone()])?, "keep") || !rt::meets(&v_words, &rt::const_set(rt::k(K + 165), true))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_own_thing(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__the_plan_keeps: rt::Sig = rt::Sig { name: "_the_plan_keeps", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The entry that says how long the topic keeps, when the knowledge base has one.
///
/// "how long does that keep" after a boiled egg is about the eggs, and the eggs have their own
/// answer (a week in the fridge). Only an answer that really talks about keeping counts, so a
/// recipe or a cupboard line cannot answer it.
pub fn _keeping_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_storing = a[3].clone();
    let mut v_fuller = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_said_already = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_figures = V::Undef;
    v_fuller = self::_with_subject(&[v_text.clone(), v_memory.clone(), v_thing.clone()])?;
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) {
        v_fuller = self::_about_subject(&[v_text.clone(), v_memory.clone(), V::None])?;
    }
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) {
        return Ok(V::None);
    }
    v_reading = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
    v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
    if (rt::is_none(&v_item) || !rt::truthy(&self::_is_about(&[v_item.clone(), crate::memory::topics::subject(&[v_memory.clone()])?])?)) {
        return Ok(V::None);
    }
    v_reply = self::_reply_of(&[v_item.clone(), v_reading.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_said_already = V::Bool((rt::truthy(&v_storing) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)));
    if (!rt::truthy(&rt::method(&rt::g(n::G_KEEPS), "search", &[v_reply.clone()], &[])?) && !rt::truthy(&v_said_already)) {
        return Ok(V::None);
    }
    v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
    if (rt::truthy(&v_subject) && rt::gt(&V::int(rt::len(&crate::knowledge::cooking::ingredients(&[crate::understanding::understand(&[v_subject.clone(), v_memory.clone()])?])?)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_said_already) {
        v_figures = V::list({ let mut l897: Vec<V> = Vec::new();
        for x898 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_reply.clone()], &[])?)? {
        let v_part = x898;
        if !rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[v_part.clone()], &[])?) { continue; }
        l897.push(rt::strip(&v_part)?);
        }
l897 });
        if rt::truthy(&v_figures) {
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_figures.clone()], &[])?);
        }
    }
    return Ok(v_reply.clone());
}
static SIG__keeping_entry: rt::Sig = rt::Sig { name: "_keeping_entry", params: &["text", "memory", "thing", "storing"], positional: 4, vararg: false, kwarg: false };

/// The caller's veto, and one of its own: a fact from another part of the knowledge base.
///
/// A bare ask leans on the words of the line before it, and one of those words sits in other
/// domains too: "my kids wont listen to me" and then "what can i do" reached the music entry
/// off the word "listen", and the parent was offered an album. A fact the conversation never
/// touched is passed over, so the search goes on to the domain it is actually about.
pub fn _in_this_conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_veto = V::Undef;
    v_veto = { static SIG: rt::Sig = rt::Sig { name: "veto", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reading = v_reading.clone(); let v_reject = v_reject.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    if !rt::truthy(&crate::knowledge::lookup::about_the_topic(&[v_item.clone(), v_reading.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?))));
}) };
    return Ok(v_veto.clone());
}
static SIG__in_this_conversation: rt::Sig = rt::Sig { name: "_in_this_conversation", params: &["reject", "reading"], positional: 2, vararg: false, kwarg: false };

/// The entry a bare ask reaches once the thing it is about is put on the end of it.
///
/// Kept apart from `_in_context` because it hands back the reading of the written-out line:
/// the entry phrases itself from that reading ("In Rome: the Colosseum ..." needs the city in
/// the line), where the pronoun and property rewrites are read from the line as it came in.
pub fn _in_bare_context(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reject = a[2].clone();
    let mut v_fuller = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    if rt::truthy(&self::_names_its_own_thing(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_fuller = self::_with_bare_subject(&[v_text.clone(), v_memory.clone()])?;
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text)?) {
        return Ok(V::None);
    }
    v_reading = crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?;
    v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, self::_in_this_conversation(&[v_reject.clone(), v_reading.clone()])?, V::Bool(false)])?;
    if (rt::is_none(&v_item) || !rt::truthy(&self::_is_about(&[v_item.clone(), crate::memory::topics::subject(&[v_memory.clone()])?])?)) {
        return Ok(V::None);
    }
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?;
    if !(rt::isa(&v_reply, &[B::list, B::tuple]) || rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?)) {
        if rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) {
            return Ok(V::None);
        }
    }
    return Ok(V::tuple(vec![v_item.clone(), v_reading.clone()]));
}
static SIG__in_bare_context: rt::Sig = rt::Sig { name: "_in_bare_context", params: &["text", "memory", "reject"], positional: 3, vararg: false, kwarg: false };

/// What this entry would say, without keeping it, so a reply can be read before it is given.
pub fn _reply_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?;
    if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
        let r899: Result<(), rt::Exc> = 't899: {
            v_reply = rt::tr!('t899, rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[]));
            Ok(())
        };
        if let Err(e899) = r899 {
            {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        }
    } else {
        if rt::isa(&v_reply, &[B::list, B::tuple]) {
            v_reply = rt::join(rt::k(K + 4 /*   */), { let mut l900: Vec<V> = Vec::new();
            for x901 in rt::iter(&v_reply)? {
            let v_one = x901;
            if !rt::isa(&v_one, &[B::str]) { continue; }
            l900.push(v_one.clone());
            }
l900 })?;
        }
    }
    return Ok(if rt::isa(&v_reply, &[B::str]) { v_reply.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__reply_of: rt::Sig = rt::Sig { name: "_reply_of", params: &["item", "reading", "memory"], positional: 3, vararg: false, kwarg: false };

/// The numbers a sentence carries, as words a set can hold.
pub fn _figures_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::b(B::set, &[rt::method(&rt::g(n::G_NUMBER_IN_TEXT), "findall", &[crate::memory::narrow::flat(&[{ let o902 = v_said.clone(); if rt::truthy(&o902) { o902 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?], &[])?);
}
static SIG__figures_of: rt::Sig = rt::Sig { name: "_figures_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer has a figure the one before it did not.
///
/// A line that adds a figure to the answer just given is worth a second answer only when the
/// figure changes it: the figure they gave that was already the one used ("its 2 kilos" after
/// the timing for a 2kg bird) leaves the paragraph saying what it already said.
pub fn _new_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fresh = a[0].clone();
    let mut v_before = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::sub(&self::_figures_of(&[v_fresh.clone()])?, &self::_figures_of(&[v_before.clone()])?)?)));
}
static SIG__new_figure: rt::Sig = rt::Sig { name: "_new_figure", params: &["fresh", "before"], positional: 2, vararg: false, kwarg: false };

/// Whether the line brings a number for the thing under discussion, and asks nothing.
///
/// A number on its own is not a line: "it says 1.8 kilos", "the gauge says 0.5", "we are six".
/// An ask with a number in it ("how long for 2 kilos") is read for an entry as usual.
pub fn _adds_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = crate::memory::narrow::flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 55 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?)));
}
static SIG__adds_a_figure: rt::Sig = rt::Sig { name: "_adds_a_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line moves a figure the chat already gave ("make it 150 instead").
pub fn _a_figure_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::str(&{ let o903 = v_text.clone(); if rt::truthy(&o903) { o903 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_PUT_RIGHT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), v_text.clone()], &[])?))));
}
static SIG__a_figure_put_right: rt::Sig = rt::Sig { name: "_a_figure_put_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The earlier line with its sums taken out, so only its words are handed on.
pub fn _without_the_figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 166 /* [£$]?\\b\\d[\\d,.]*\\b */).clone(), rt::k(K + 0 /*  */).clone(), rt::str(&{ let o904 = v_line.clone(); if rt::truthy(&o904) { o904 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)?], &[])?);
}
static SIG__without_the_figures: rt::Sig = rt::Sig { name: "_without_the_figures", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The entry that answered last, asked this line with its own subject still in it.
///
/// A line that only asks for a property ("how long will that take", "what temperature?") names
/// nothing of its own, so the entry is the one the last answer came from - but the entry cannot
/// see the ask when the subject is missing from the line ("how long will that take" carries no
/// word of a credit card). Read with the line it leans on in front, the entry answers the ask
/// it has an answer for, and when it has nothing to add it says the same answer again: that is
/// not a new reply, so this returns None and the rest of the module goes on as before.
pub fn _the_entry_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_entry_id = V::Undef;
    let mut v_item = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_new_part = V::Undef;
    v_record = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_record) {
        return Ok(V::None);
    }
    v_entry_id = rt::get(&v_record, rt::k(K + 84 /* id */))?;
    if !rt::truthy(&v_entry_id) {
        return Ok(V::None);
    }
    v_item = V::None;
    'l906: for x905 in rt::iter(&crate::knowledge::entries(&[])?)? {
        v_candidate = x905;
        if rt::eq(&rt::b(B::getattr_, &[v_candidate.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &v_entry_id) {
            v_item = v_candidate.clone();
            break 'l906;
        }
    }
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    v_turn = rt::get(&v_record, rt::k(K + 85 /* turn */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::isa(&v_turn, &[B::int]) || !{ let c907_0 = V::Int(0); let c907_1 = v_turn.clone(); rt::le(&c907_0, &c907_1)? && { let c907_2 = V::int(rt::len(&v_turns)?); rt::lt(&c907_1, &c907_2)? } }) {
        return Ok(V::None);
    }
    v_said = if rt::isa(&rt::index(&v_turns, &v_turn)?, &[B::dict]) { rt::index(&v_turns, &v_turn)? } else { V::dict(rt::Dict::default()) };
    v_line = rt::strip(&rt::str(&{ let o909 = rt::get(&v_said, rt::k(K + 24 /* user */))?; if rt::truthy(&o909) { o909 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_earlier = if rt::truthy(&self::_a_figure_put_right(&[v_text.clone()])?) { self::_without_the_figures(&[v_line.clone()])? } else { v_line.clone() };
    v_reading = crate::understanding::understand(&[rt::add(&rt::add(&v_earlier, rt::k(K + 4 /*   */))?, &v_text)?, v_memory.clone()])?;
    v_fresh = self::_payload(&[v_item.clone(), v_memory.clone(), v_reading.clone()])?;
    if (!rt::isa(&v_fresh, &[B::str]) || !rt::truthy(&rt::strip(&v_fresh)?)) {
        return Ok(V::None);
    }
    if rt::eq(&crate::memory::narrow::flat(&[v_fresh.clone()])?, &crate::memory::narrow::flat(&[{ let o910 = rt::get(&v_record, rt::k(K + 6 /* reply */))?; if rt::truthy(&o910) { o910 } else { rt::k(K + 0 /*  */).clone() } }])?) {
        return Ok(V::None);
    }
    v_new_part = self::_the_part_a_longer_variant_adds(&[v_fresh.clone(), rt::get(&v_record, rt::k(K + 6 /* reply */))?])?;
    if !rt::is_none(&v_new_part) {
        return Ok(v_new_part.clone());
    }
    return Ok(v_fresh.clone());
}
static SIG__the_entry_asked_again: rt::Sig = rt::Sig { name: "_the_entry_asked_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What a longer variant of the answer on the screen adds to it, or None.
///
/// The entry asked again with the line it answered still in front of it can pick a longer
/// variant, and the paragraph the person has just read goes out again with a sentence stuck on
/// the end: "how far should i go first" then "and how often" in a running chat came back as the
/// whole training-order paragraph plus "The best order is the one you will keep doing twice a
/// week." The answer is on the screen, so only the added sentences are owed here - STYLE.md
/// rules out the same words twice in a row, and a friend asked a second question about the same
/// answer says the part that answers it.
pub fn _the_part_a_longer_variant_adds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fresh = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_added = V::Undef;
    v_said = crate::memory::narrow::flat(&[v_said.clone()])?;
    v_mine = crate::memory::narrow::flat(&[v_fresh.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&v_mine, "startswith", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::slice(&v_mine, &V::int(rt::len(&v_said)?), &V::None, &V::None)?;
    if !rt::truthy(&rt::method(&v_rest, "startswith", &[rt::k(K + 4 /*   */).clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = V::int(rt::len(&rt::split(&v_said)?)?);
    v_added = rt::strip(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&rt::split(&rt::str(&v_fresh))?, &v_words, &V::None, &V::None)?], &[])?)?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_added)?)?), &V::Int(3))? {
        return Ok(V::None);
    }
    return Ok(v_added.clone());
}
static SIG__the_part_a_longer_variant_adds: rt::Sig = rt::Sig { name: "_the_part_a_longer_variant_adds", params: &["fresh", "said"], positional: 2, vararg: false, kwarg: false };

/// The entry's reply, chosen the way the composer will choose it, or "" if it declines.
pub fn _payload(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = a[2].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?;
    if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
        v_reply = rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[])?;
    } else {
        if rt::isa(&v_reply, &[B::list, B::tuple]) {
            v_reply = crate::compose::pick(&[v_reply.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?;
        }
    }
    return Ok(if rt::isa(&v_reply, &[B::str]) { v_reply.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__payload: rt::Sig = rt::Sig { name: "_payload", params: &["item", "memory", "reading"], positional: 3, vararg: false, kwarg: false };

/// The sentence the entry behind this reply owes the line, or None when it owes none.
///
/// The entry is the one the line's own reading reaches, and the reply has to open on that
/// entry's own words: a card narrowed to one of its sentences ("Do not stop suddenly on your
/// own: ..."), a card wrapped as the answer already given ("Same answer, and it covers this:
/// ..."), and a reply from another row are all left as they are, because the sentence the row
/// owes belongs in front of the card it belongs to.
pub fn _the_sentence_owed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_understood = V::Undef;
    let mut v_item = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_here = V::Undef;
    let mut v_at = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    let r911: Result<(), rt::Exc> = 't911: {
        v_item = rt::tr!('t911, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)]));
        Ok(())
    };
    if let Err(e911) = r911 {
        {
            return Ok(V::None);
        }
    }
    if (rt::is_none(&v_item) || !rt::truthy(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 167 /* lead */).clone(), V::None], &[])?)) {
        return Ok(V::None);
    }
    v_said = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?;
    if !rt::isa(&v_said, &[B::str]) {
        let r912: Result<(), rt::Exc> = 't912: {
            v_said = rt::tr!('t912, self::_payload(&[v_item.clone(), v_memory.clone(), v_understood.clone()]));
            Ok(())
        };
        if let Err(e912) = r912 {
            {
                return Ok(V::None);
            }
        }
    }
    v_plain = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o913 = v_said.clone(); if rt::truthy(&o913) { o913 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_here = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o914 = v_reply.clone(); if rt::truthy(&o914) { o914 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_plain) || !rt::truthy(&v_here)) {
        return Ok(V::None);
    }
    v_at = rt::method(&v_here, "find", &[rt::slice(&v_plain, &V::None, &V::Int(50), &V::None)?], &[])?;
    if !rt::eq(&v_at, &V::Int(0)) {
        return Ok(V::None);
    }
    return Ok(rt::getattr(&v_item, "lead")?);
}
static SIG__the_sentence_owed: rt::Sig = rt::Sig { name: "_the_sentence_owed", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks what to use in place of the thing it says it has none of.
pub fn _wants_a_stand_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o915 = rt::get(&v_reading, rt::k(K + 79 /* clean */))?; if rt::truthy(&o915) { o915 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G_STAND_IN_TARGET), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_asked = V::Bool({ let mut r916 = false;
    'g916: for x917 in rt::iter(&rt::g(n::G_STAND_IN_PHRASES))? {
    let v_phrase = x917;
    if rt::contains(&v_clean, &v_phrase)? { r916 = true; break 'g916; }
    }
r916 });
    if !rt::truthy(&v_asked) {
        v_words = rt::get(&v_reading, rt::k(K + 81 /* words */))?;
        if !rt::isa(&v_words, &[B::list, B::tuple]) {
            v_words = rt::split(&v_clean)?;
        }
        v_asked = V::Bool({ let mut r918 = false;
        'g918: for x919 in rt::iter(&v_words)? {
        let v_word = x919;
        if rt::contains(&rt::g(n::G_STAND_IN_WORDS), &rt::lower(&rt::str(&v_word))?)? { r918 = true; break 'g918; }
        }
r918 });
    }
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(((rt::truthy(&rt::method(&rt::g(n::G_REFUSE_OPEN), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REFUSE_WISH), "match", &[v_clean.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_REFUSE_CHOICE), "match", &[v_clean.clone()], &[])?))));
}
static SIG__wants_a_stand_in: rt::Sig = rt::Sig { name: "_wants_a_stand_in", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True for the table's stand-in rows, whose answer is the swapped ingredient by design.
///
/// The gate above belongs to them and to nothing else: "no alcohol what can i drink instead"
/// has the shape of a swap and is a question about alcohol, so the row that says alcohol back
/// - the sleep one - has to keep its refusal. A row without the prefix simply keeps the check,
/// which costs a stand-in at worst and never a confident answer about something else.
pub fn _a_swap_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    return Ok(rt::method(&rt::str(&{ let o920 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o920) { o920 } else { rt::k(K + 0 /*  */).clone() } }), "startswith", &[rt::k(K + 168 /* swap- */).clone()], &[])?);
}
static SIG__a_swap_row: rt::Sig = rt::Sig { name: "_a_swap_row", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// (the amount in pounds or None, whether the line asked for something cheaper).
pub fn _price_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_cheaper = V::Undef;
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_amount = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(rt::k(K + 169).clone());
    }
    v_flat = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    v_cheaper = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CHEAPER), "search", &[v_flat.clone()], &[])?));
    if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_OVER), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PRICE_NOT_OVER), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PRICE_LIMIT), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::tuple(vec![V::None, v_cheaper.clone()]));
    }
    v_match = { let o922 = rt::method(&rt::g(n::G_PRICE_NOT_OVER), "search", &[v_flat.clone()], &[])?; if rt::truthy(&o922) { o922 } else { { let o921 = rt::method(&rt::g(n::G_PRICE_LIMIT), "search", &[v_flat.clone()], &[])?; if rt::truthy(&o921) { o921 } else { rt::method(&rt::g(n::G_PRICE_BARE), "search", &[v_flat.clone()], &[])? } } } };
    if rt::truthy(&v_match) {
        let r923: Result<(), rt::Exc> = 't923: {
            return Ok(V::tuple(vec![rt::tr!('t923, rt::b(B::int, &[rt::tr!('t923, rt::b(B::float, &[rt::tr!('t923, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[]))], &[])), v_cheaper.clone()]));
            Ok(())
        };
        if let Err(e923) = r923 {
            if e923.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::tuple(vec![V::None, v_cheaper.clone()]));
            } else
            {
            return Err(e923);
            }
        }
        unreachable!();
    }
    'l925: for x924 in rt::iter(&rt::g(n::G_PRICE_WORDS))? {
        let w926 = x924;
        let u926 = rt::unpack(&w926, 2)?;
        v_phrase = u926[0].clone();
        v_amount = u926[1].clone();
        if rt::contains(&v_flat, &v_phrase)? {
            return Ok(V::tuple(vec![v_amount.clone(), v_cheaper.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, v_cheaper.clone()]));
}
static SIG__price_limit: rt::Sig = rt::Sig { name: "_price_limit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the limit and nothing else: "what about under 40 quid".
pub fn _only_a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l927: Vec<V> = Vec::new();
    for x928 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o929 = v_text.clone(); if rt::truthy(&o929) { o929 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)? {
    let v_word = x928;
    if !!rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { continue; }
    l927.push(v_word.clone());
    }
l927 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r932 = true;
    'g932: for x933 in rt::iter(&v_words)? {
    let v_word = x933;
    if !rt::contains(&rt::g(n::G_LIMIT_ONLY), &v_word)? { r932 = false; break 'g932; }
    }
r932 })));
}
static SIG__only_a_limit: rt::Sig = rt::Sig { name: "_only_a_limit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The present entry this line is about, if it is about one.
pub fn _a_gift_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_item = V::Undef;
    v_item = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
    return Ok(if rt::truthy(&rt::method(&rt::str(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])?), "startswith", &[rt::k(K + 170 /* gift- */).clone()], &[])?) { v_item.clone() } else { V::None });
}
static SIG__a_gift_entry: rt::Sig = rt::Sig { name: "_a_gift_entry", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The present entry one of the last few lines reached, while the chat is still on it.
pub fn _a_gift_just_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_item = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l935: for x934 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x934;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o936 = rt::get(&{ let o938 = v_turn.clone(); if rt::truthy(&o938) { o938 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?; if rt::truthy(&o936) { o936 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        if !rt::truthy(&v_said) {
            continue 'l935;
        }
        v_item = self::_a_gift_entry(&[crate::understanding::understand(&[v_said.clone(), v_memory.clone()])?])?;
        if !rt::is_none(&v_item) {
            return Ok(v_item.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_gift_just_answered: rt::Sig = rt::Sig { name: "_a_gift_just_answered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line is asking what to give somebody, with a person to give it to.
///
/// The same reading the gift rows ask before they answer (topics.gift_ask), so one rule decides
/// for the rows and for the band: "get her" and "what should i buy my husband" are presents,
/// "cheap running shoes under 40 pounds" and "get him tested" are not.
pub fn _asks_what_to_give(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let _ = rt::import_from(crate::understanding::ID, "topics")?;
    return Ok(crate::understanding::topics::gift_ask(&[v_reading.clone()])?);
}
static SIG__asks_what_to_give: rt::Sig = rt::Sig { name: "_asks_what_to_give", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The hobbies this present is for, as the table names them: said in the chat, or in the key.
///
/// "he likes fishing and gardening" a turn before the limit is what makes "what about under 40
/// quid" a question about a fisherman, so the words are read off the last few lines as well as
/// off this one, and off the entry's own key when the line named the hobby in the first place.
pub fn _the_interests(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_item = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_part = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "shopping")?;
    v_said = V::list(vec![]);
    v_lines = V::list(vec![]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if rt::isa(&v_turns, &[B::list]) {
        v_lines = V::list({ let mut l939: Vec<V> = Vec::new();
        for x940 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
        let v_turn = x940;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l939.push(rt::str(&{ let o941 = rt::get(&{ let o943 = v_turn.clone(); if rt::truthy(&o943) { o943 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?; if rt::truthy(&o941) { o941 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l939 });
    }
    'l946: for x944 in rt::iter(&rt::add(&v_lines, &V::list(vec![rt::str(&{ let o945 = v_text.clone(); if rt::truthy(&o945) { o945 } else { rt::k(K + 0 /*  */).clone() } })]))?)? {
        v_line = x944;
        'l948: for x947 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_line)?], &[])?)? {
            v_word = x947;
            v_name = rt::method(&rt::g(n::G_INTEREST_ALIASES), "get", &[v_word.clone(), v_word.clone()], &[])?;
            if (rt::contains(&rt::g(crate::knowledge::shopping::n::G_INTEREST_GIFTS), &v_name)? && !rt::contains(&v_said, &v_name)?) {
                let _ = rt::method(&v_said, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    if rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    'l951: for x949 in rt::iter(&{ let o950 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o950) { o950 } else { rt::k(K + 8).clone() } })? {
        v_part = x949;
        'l953: for x952 in rt::iter(&if rt::isa(&v_part, &[B::list, B::tuple, B::set]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_word = x952;
            v_name = rt::method(&rt::g(n::G_INTEREST_ALIASES), "get", &[rt::lower(&rt::str(&v_word))?, rt::lower(&rt::str(&v_word))?], &[])?;
            if (rt::contains(&rt::g(crate::knowledge::shopping::n::G_INTEREST_GIFTS), &v_name)? && !rt::contains(&v_said, &v_name)?) {
                let _ = rt::method(&v_said, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_interests: rt::Sig = rt::Sig { name: "_the_interests", params: &["text", "memory", "item"], positional: 3, vararg: false, kwarg: false };

/// What the entry says, without being said: the price it already names, or an empty string.
pub fn _the_entry_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = a[2].clone();
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    v_reply = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 6 /* reply */).clone(), V::None], &[])?;
    let r954: Result<(), rt::Exc> = 't954: {
        v_said = if rt::truthy(&rt::tr!('t954, rt::b(B::callable, &[v_reply.clone()], &[]))) { rt::tr!('t954, rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[])) } else { v_reply.clone() };
        Ok(())
    };
    if let Err(e954) = r954 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(if rt::isa(&v_said, &[B::str]) { v_said.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_entry_reply: rt::Sig = rt::Sig { name: "_the_entry_reply", params: &["item", "memory", "reading"], positional: 3, vararg: false, kwarg: false };

/// A present at the price the line gives, or the limit on the present just suggested.
///
/// Only a line that is a present question with a limit on it, or a limit on a present question a
/// line or two back, reads here; everything else passes, because an amount is in half the lines
/// ever typed ("my budget is 30 pounds" on its own is the money answer).
pub fn _the_present_with_a_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_money = V::Undef;
    let mut v_cheaper = V::Undef;
    let mut v_item = V::Undef;
    let mut v_only_a_limit = V::Undef;
    let mut v_interests = V::Undef;
    let w955 = self::_price_limit(&[v_text.clone()])?;
    let u955 = rt::unpack(&w955, 2)?;
    v_money = u955[0].clone();
    v_cheaper = u955[1].clone();
    if (rt::is_none(&v_money) && !rt::truthy(&v_cheaper)) {
        return Ok(V::None);
    }
    v_item = self::_a_gift_entry(&[v_reading.clone()])?;
    if (!rt::is_none(&v_item) && rt::contains(&self::_the_entry_reply(&[v_item.clone(), v_memory.clone(), v_reading.clone()])?, rt::k(K + 171 /* £ */))?) {
        return Ok(V::None);
    }
    v_only_a_limit = self::_only_a_limit(&[v_text.clone()])?;
    v_interests = self::_the_interests(&[v_text.clone(), v_memory.clone(), v_item.clone()])?;
    if rt::is_none(&v_item) {
        if rt::truthy(&v_only_a_limit) {
            v_item = self::_a_gift_just_answered(&[v_memory.clone()])?;
            if rt::is_none(&v_item) {
                return Ok(V::None);
            }
        } else {
            if (!rt::truthy(&rt::method(&rt::g(n::G_GIFT_WORD), "search", &[rt::lower(&rt::str(&{ let o956 = v_text.clone(); if rt::truthy(&o956) { o956 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) && !(rt::truthy(&v_interests) && rt::truthy(&self::_asks_what_to_give(&[v_reading.clone()])?))) {
                return Ok(V::None);
            }
        }
    }
    if (!rt::is_none(&v_item) && !rt::truthy(&v_only_a_limit) && !rt::truthy(&v_interests) && !rt::eq_str(&rt::str(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])?), "gift-generic")) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "shopping")?;
    if rt::is_none(&v_money) {
        return Ok(crate::knowledge::shopping::present_less(&[v_interests.clone()])?);
    }
    return Ok(crate::knowledge::shopping::present_within(&[v_money.clone(), v_interests.clone()])?);
}
static SIG__the_present_with_a_price: rt::Sig = rt::Sig { name: "_the_present_with_a_price", params: &["text", "reading", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the line asks what something costs, rather than how much of a thing there is.
///
/// "how much roughly to fix", "how much for a service", "how much would that be" want a
/// figure; "how much rice" and "how much water" want a quantity, and a recipe answers those.
pub fn _asks_a_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_low = crate::memory::narrow::flat(&[v_text.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 173).clone(), v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 174 /* \\bhow much\\b(.*)$ */).clone(), v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l958: for x957 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?)? {
        v_word = x957;
        if rt::contains(&rt::g(n::G_PRICE_FILLER), &v_word)? {
            continue 'l958;
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G_PRICE_VERBS), &v_word)?));
    }
    return Ok(V::Bool(true));
}
static SIG__asks_a_price: rt::Sig = rt::Sig { name: "_asks_a_price", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the price question says what it is for, rather than leaving it to the chat.
///
/// "how much does it cost to fix a dripping tap" names the tap, so the entry about the tap is
/// still an answer when nothing states money. "how much roughly to fix", "how much for it" and
/// "how much would that be" name nothing but the thing already said, and the entry that fits
/// those words is about the thing, not about the price of it: a diagnosis of a noise in the
/// brakes is not a price for repairing it.
pub fn _names_what_it_wants_priced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 174 /* \\bhow much\\b(.*)$ */).clone(), crate::memory::narrow::flat(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l960: for x959 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?)? {
        v_word = x959;
        if rt::contains(&rt::g(n::G_PRICE_FILLER), &v_word)? {
            continue 'l960;
        }
        if rt::contains(&rt::g(n::G_PRICE_VERBS), &v_word)? {
            continue 'l960;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_what_it_wants_priced: rt::Sig = rt::Sig { name: "_names_what_it_wants_priced", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of that answer the new thing has not been given yet, or "" for none left.
pub fn _same_where_they_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_room = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_part = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_line = V::Undef;
    v_thing = crate::memory::swap::thing(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r961 = true;
    'g961: for x962 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x962;
    if !rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? { r961 = false; break 'g961; }
    }
r961 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback::reads_as_a_judgement(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_clause = V::Bool((rt::truthy(&rt::slice(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_CLAUSE_START), &rt::index(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?, &V::Int(0))?)?));
    v_words = rt::split(&v_thing)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_LEAD_PREPOSITION), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_clause) && !rt::contains(&rt::g(n::G_DETERMINER), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? && !(rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(0))?, "endswith", &[rt::k(K + 160 /* ing */).clone()], &[])?))) {
        v_words = rt::add(&V::list(vec![rt::k(K + 175 /* the */).clone()]), &v_words)?;
    }
    v_thing = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
    v_room = 'n963: {     for x964 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x964;
    if !rt::contains(&rt::g(n::G_ROOMS), &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? { continue; }
    break 'n963 v_word.clone();
    }
rt::k(K + 0 /*  */).clone() };
    v_parts = V::list({ let mut l965: Vec<V> = Vec::new();
    for x966 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o967 = v_said.clone(); if rt::truthy(&o967) { o967 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_part = x966;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l965.push(rt::strip(&v_part)?);
    }
l965 });
    v_asked = V::set({ let mut t968 = rt::Set::default();
    for x969 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x969;
    let y968 = { let o970 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o970) { o970 } else { v_word.clone() } };
    rt::set_put(&mut t968, y968)?;
    }
t968 });
    'l972: for x971 in rt::iter(&v_parts)? {
        v_part = x971;
        'l974: for x973 in rt::iter(&self::_the_method_in(&[v_part.clone()])?)? {
            v_piece = x973;
            if (rt::lt(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(5))? || rt::lt(&V::int(rt::len(&v_piece)?), &V::Int(30))? || rt::gt(&V::int(rt::len(&v_piece)?), &rt::g(n::G_MOST_SAME))?) {
                continue 'l974;
            }
            if !rt::truthy(&self::_holds_where_they_asked(&[v_piece.clone(), v_asked.clone()])?) {
                continue 'l974;
            }
            v_line = self::_mid_sentence(&[rt::method(&v_piece, "rstrip", &[rt::k(K + 176 /*  . */).clone()], &[])?])?;
            v_line = self::_room_they_asked_about(&[v_line.clone(), v_asked.clone(), v_room.clone()])?;
            if !rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 3).clone()], &[])?) {
                let z975 = rt::k(K + 14 /* . */).clone();
                rt::iadd(&mut v_line, &z975)?;
            }
            if rt::truthy(&v_clause) {
                return Ok(rt::method(&rt::g(n::G_SAME_PLAIN), "format", &[], &[("said", self::_small_letter(&[v_line.clone()])?)])?);
            }
            return Ok(rt::method(&rt::g(n::G_SAME_WHERE), "format", &[], &[("thing", v_thing.clone()), ("said", self::_small_letter(&[v_line.clone()])?)])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__same_where_they_asked: rt::Sig = rt::Sig { name: "_same_where_they_asked", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The line with its opening capital taken off, when it is only a capital because it began.
///
/// A sentence that starts "The usual hiding places are the door seal" carries the same words in
/// lower case later on, which is how this knows the first word is not a name: "Paris is the one"
/// keeps its capital, because nothing later in the line says "paris".
pub fn _mid_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_tokens = V::Undef;
    v_tokens = rt::b(B::re_findall, &[rt::k(K + 177 /* [A-Za-z']+ */).clone(), v_part.clone()], &[])?;
    if (rt::lt(&V::int(rt::len(&v_tokens)?), &V::Int(2))? || !rt::truthy(&rt::method(&rt::index(&v_part, &V::Int(0))?, "isupper", &[], &[])?)) {
        return Ok(v_part.clone());
    }
    if rt::contains(&V::list({ let mut l976: Vec<V> = Vec::new();
    for x977 in rt::iter(&rt::slice(&v_tokens, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x977;
    l976.push(rt::lower(&v_word)?);
    }
l976 }), &rt::lower(&rt::index(&v_tokens, &V::Int(0))?)?)? {
        return Ok(rt::add(&rt::lower(&rt::index(&v_part, &V::Int(0))?)?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(v_part.clone());
}
static SIG__mid_sentence: rt::Sig = rt::Sig { name: "_mid_sentence", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Whether a sentence of the earlier answer is about the place asked about, or about none.
///
/// "on a lawn, feed and mow it properly ... on a patio, path or gravel, hoe or flame them young"
/// was handed to a flowerbed under "The same goes for the flowerbed:", which says the opposite of
/// what the sentence says. A sentence that names another place is only handed over when that
/// place is another of the same kind - a bedroom's advice in a bathroom.
pub fn _holds_where_they_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_named = V::Undef;
    v_named = rt::bit_and(&V::set({ let mut t978 = rt::Set::default();
    for x979 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o980 = v_part.clone(); if rt::truthy(&o980) { o980 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x979;
    let y978 = { let o981 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o981) { o981 } else { v_word.clone() } };
    rt::set_put(&mut t978, y978)?;
    }
t978 }), &rt::g(n::G_NAMED_PLACES))?;
    if (!rt::truthy(&v_named) || rt::meets(&v_named, &v_asked)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::meets(&v_named, &rt::g(n::G_ROOMS))? && rt::meets(&v_asked, &rt::g(n::G_ROOMS))?)));
}
static SIG__holds_where_they_asked: rt::Sig = rt::Sig { name: "_holds_where_they_asked", params: &["part", "asked"], positional: 2, vararg: false, kwarg: false };

/// The sentence, and the part of it after a colon when it has one.
///
/// A long opening sentence of an advice paragraph often carries the reason first and the thing
/// to do after a colon ("Condensation comes from warm wet air hitting cold surfaces ...: use the
/// extractor fan, open a window for 10 minutes a day"). The whole sentence is too long to hand
/// over, and the clause after the colon is the part a person can act on.
pub fn _the_method_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_pieces = V::Undef;
    v_pieces = V::list(vec![v_part.clone()]);
    if rt::contains(&v_part, rt::k(K + 19 /* :  */))? {
        let _ = rt::method(&v_pieces, "append", &[rt::index(&rt::method(&v_part, "split", &[rt::k(K + 19 /* :  */).clone(), V::Int(1)], &[])?, &V::Int(1))?], &[])?;
    }
    return Ok(v_pieces.clone());
}
static SIG__the_method_in: rt::Sig = rt::Sig { name: "_the_method_in", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The line with another room in it read as the one they asked about.
///
/// A sentence that holds anywhere in a house can still name where it was first written: the
/// dehumidifier line of the condensation answer says "in a bedroom that gets it badly", and
/// handed to a bathroom under "The same goes for the bathroom:" it says the opposite of what
/// the lead-in claims. The room they asked about is the room in the sentence when it is the
/// same kind of place, so the sentence is about the room they asked about.
pub fn _room_they_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_room = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_others = V::Undef;
    let mut v_other = V::Undef;
    let mut v_name = V::Undef;
    if (!rt::truthy(&v_room) || !rt::truthy(&v_asked)) {
        return Ok(v_line.clone());
    }
    v_found = rt::bit_and(&V::set({ let mut t982 = rt::Set::default();
    for x983 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o984 = v_line.clone(); if rt::truthy(&o984) { o984 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x983;
    let y982 = { let o985 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o985) { o985 } else { v_word.clone() } };
    rt::set_put(&mut t982, y982)?;
    }
t982 }), &rt::g(n::G_ROOMS))?;
    v_others = rt::sub(&v_found, &v_asked)?;
    if !rt::eq(&V::int(rt::len(&v_others)?), &V::Int(1)) {
        return Ok(v_line.clone());
    }
    v_other = rt::method(&v_others, "pop", &[], &[])?;
    v_name = { let o986 = rt::method(&v_room, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o986) { o986 } else { v_room.clone() } };
    return Ok(rt::b(B::re_sub, &[rt::rem(rt::k(K + 178 /* \\b%s(s?)\\b */), &rt::b(B::re_escape, &[v_other.clone()], &[])?)?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_name = v_name.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&v_name, &{ let o987 = rt::method(&v_m, "group", &[V::Int(1)], &[])?; if rt::truthy(&o987) { o987 } else { rt::k(K + 0 /*  */).clone() } })?)
}) }, v_line.clone()], &[("flags", V::Int(2))])?);
}
static SIG__room_they_asked_about: rt::Sig = rt::Sig { name: "_room_they_asked_about", params: &["line", "asked", "room"], positional: 3, vararg: false, kwarg: false };

/// True when the place they now ask about is another of the kind the answer was about.
///
/// The condensation advice is about a bedroom, so it is about a bathroom too and can be handed
/// over with the bathroom named. The fridge answer is about a fridge, which is not a room, so
/// "what about in the garage" is a different thing and gets the honest hedge rather than a
/// paragraph about door seals.
pub fn _a_place_of_the_same_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_earlier = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_keys = V::Undef;
    if !rt::isa(&v_earlier, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_asked = V::set({ let mut t988 = rt::Set::default();
    for x989 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&{ let o990 = crate::memory::swap::thing(&[v_text.clone()])?; if rt::truthy(&o990) { o990 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?)? {
    let v_word = x989;
    let y988 = { let o991 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?; if rt::truthy(&o991) { o991 } else { v_word.clone() } };
    rt::set_put(&mut t988, y988)?;
    }
t988 });
    v_keys = V::set({ let mut t992 = rt::Set::default();
    for x993 in rt::iter(&{ let o994 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o994) { o994 } else { rt::k(K + 8).clone() } })? {
    let v_word = x993;
    let y992 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t992, y992)?;
    }
t992 });
    return Ok(V::Bool((rt::meets(&v_asked, &rt::g(n::G_ROOMS))? && rt::meets(&v_keys, &rt::g(n::G_ROOMS))?)));
}
static SIG__a_place_of_the_same_kind: rt::Sig = rt::Sig { name: "_a_place_of_the_same_kind", params: &["earlier", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the follow-up names a place with a place's own preposition.
///
/// "and in the bathroom", "what about under the sink". A bare thing ("what about the cake",
/// "and what about a turkey") is not one: the answer about a table is not the answer about a
/// cake, and saying it again with the cake's name in front would be worse than a hedge.
pub fn _a_place_they_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&{ let o995 = crate::memory::swap::thing(&[v_text.clone()])?; if rt::truthy(&o995) { o995 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(crate::memory::swap::n::G_PREPOSITION), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 179 /* ?.!,;: */).clone()], &[])?)?)?)));
}
static SIG__a_place_they_asked: rt::Sig = rt::Sig { name: "_a_place_they_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every phrase the entry is keyed on, however deeply its key is nested.
///
/// An entry's `key` is a tuple of groups, but some entries are written with the phrases in the
/// tuple itself (`('slugs', 'snails', ('keep', 'stop', ...))`), so iterating it once gives the
/// letters of a phrase rather than the phrase. Walking it to the strings is what both readers
/// below need.
pub fn _key_terms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let v_walk = rt::cell(V::Undef);
    v_walk.set({ static SIG: rt::Sig = rt::Sig { name: "walk", params: &["node"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_walk = v_walk.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_node = a[0].clone();
    let mut v_children = V::Undef;
    let mut v_out = V::Undef;
    let mut v_child = V::Undef;
    if rt::isa(&v_node, &[B::str]) {
        return Ok(V::list(vec![v_node.clone()]));
    }
    let r996: Result<(), rt::Exc> = 't996: {
        v_children = rt::tr!('t996, rt::b(B::list, &[v_node.clone()], &[]));
        Ok(())
    };
    if let Err(e996) = r996 {
        if e996.is(&[rt::Kind::TypeError]) {
            return Ok(V::list(vec![]));
        } else
        {
        return Err(e996);
        }
    }
    v_out = V::list(vec![]);
    'l998: for x997 in rt::iter(&v_children)? {
        v_child = x997;
        let _ = rt::method(&v_out, "extend", &[rt::call(&rt::bound(&v_walk.get(), "walk")?, &[v_child.clone()], &[])?], &[])?;
    }
    return Ok(v_out.clone());
}) });
    return Ok(rt::call(&v_walk.get(), &[{ let o999 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), V::None], &[])?; if rt::truthy(&o999) { o999 } else { rt::k(K + 8).clone() } }], &[])?);
}
static SIG__key_terms: rt::Sig = rt::Sig { name: "_key_terms", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when one of the entry's own key words is the thing, or covers it.
///
/// The ants entry is keyed "ants" against "kitchen, bait, cupboard, sugar", and the fridge entry
/// is keyed "fridge, freezer" against "smell, stink". A follow-up that changes one of those
/// words ("what about the bathroom", "what about the freezer") reaches the same entry, and the
/// entry was written with both of them in mind.
pub fn _written_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_term = V::Undef;
    let mut v_own = V::Undef;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1000 = v_thing.clone(); if rt::truthy(&o1000) { o1000 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    'l1002: for x1001 in rt::iter(&self::_key_terms(&[v_item.clone()])?)? {
        v_term = x1001;
        v_own = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_term)?], &[])?], &[])?;
        if (rt::truthy(&v_own) && (rt::le(&v_words, &v_own)? || rt::le(&v_own, &v_words)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__written_for: rt::Sig = rt::Sig { name: "_written_for", params: &["item", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when a key of the entry also names something in the rest of the question.
///
/// "The smell in the shed" finds the entry for shedding weight, which is keyed "shed" - one word
/// shared by chance, and its answer is about eating. The sink entry reached by "and under the
/// sink" after the shower is keyed "sink" and "clean", and the question was a how-do-i-clean
/// one. One shared word is enough when it is the thing being asked about; a key word that the
/// rest of the question also says is what tells the two apart.
pub fn _more_than_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_rest = a[1].clone();
    let mut v_rest_words = V::Undef;
    let mut v_term = V::Undef;
    let mut v_own = V::Undef;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    v_rest_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1003 = v_rest.clone(); if rt::truthy(&o1003) { o1003 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_rest_words) {
        return Ok(V::Bool(false));
    }
    'l1005: for x1004 in rt::iter(&self::_key_terms(&[v_item.clone()])?)? {
        v_term = x1004;
        v_own = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_term)?], &[])?], &[])?;
        if (rt::truthy(&v_own) && rt::le(&v_own, &v_rest_words)? && !rt::le(&v_own, &rt::g(crate::memory::swap::n::G_STOP))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__more_than_the_thing: rt::Sig = rt::Sig { name: "_more_than_the_thing", params: &["item", "rest"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's own subject words are in the question besides the new thing.
///
/// An entry is reached by a question about the thing the follow-up named, and its reply names
/// the subject, not the room the subject is in: the ants entry answers "ants in the bathroom"
/// with "wipe the trail away ... do not spray the line they are following", which never says
/// either room. Reading the reply for the words of the question turned that answer down and
/// left the person with a search hedge, when the answer they already have is the answer.
///
/// The entry's own subject words say what it is about, and the rest of the question (the words
/// that are not the new thing) is what the follow-up kept asking about.
pub fn _about_the_rest_of_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_key = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_new_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_left = V::Undef;
    let mut v_term = V::Undef;
    let mut v_words = V::Undef;
    v_key = { let o1006 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 47 /* key */).clone(), V::None], &[])?; if rt::truthy(&o1006) { o1006 } else { rt::k(K + 8).clone() } };
    v_subject = if rt::truthy(&v_key) { rt::index(&v_key, &V::Int(0))? } else { rt::k(K + 8).clone() };
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    v_new_words = rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1007 = v_new.clone(); if rt::truthy(&o1007) { o1007 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_new_words) || !rt::contains(&rt::g(crate::memory::swap::n::G_PREPOSITION), &rt::index(&v_new_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1008 = v_question.clone(); if rt::truthy(&o1008) { o1008 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_left = rt::sub(&v_asked, &rt::b(B::set, &[v_new_words.clone()], &[])?)?;
    'l1010: for x1009 in rt::iter(&v_subject)? {
        v_term = x1009;
        v_words = rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1011 = v_term.clone(); if rt::truthy(&o1011) { o1011 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_words) && { let mut r1012 = true;
        'g1012: for x1013 in rt::iter(&v_words)? {
        let v_word = x1013;
        if !rt::contains(&v_left, &v_word)? { r1012 = false; break 'g1012; }
        }
r1012 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_the_rest_of_the_question: rt::Sig = rt::Sig { name: "_about_the_rest_of_the_question", params: &["item", "question", "new"], positional: 3, vararg: false, kwarg: false };

/// The first entry the reader offers whose reply stands, and that reply.
///
/// An entry can fit the words and still turn the line down, because the conversation says the
/// line is about something else: "how long do i cook it for", after a packet of mince, is a
/// question about the mince. A lower entry that can answer should still get its turn rather
/// than the whole turn shrugging.
pub fn _offer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reader = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = a[2].clone();
    let mut v_text_here = V::Undef;
    let mut v_names_it = V::Undef;
    let mut v_price_asked = V::Undef;
    let mut v_declined = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_fallback = V::Undef;
    let mut v_here = V::Undef;
    let mut v_now = V::Undef;
    let mut v_words_wanted = V::Undef;
    let mut v_words_fallback = V::Undef;
    let mut v_words_declines = V::Undef;
    let mut v_got = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_item = V::Undef;
    let mut v_held = V::Undef;
    let mut v_reply = V::Undef;
    v_text_here = if rt::isa(&v_reading, &[B::dict]) { rt::get(&v_reading, rt::k(K + 40 /* text */))? } else { rt::k(K + 0 /*  */).clone() };
    v_names_it = self::_names_what_it_wants_priced(&[v_text_here.clone()])?;
    v_price_asked = { static SIG: rt::Sig = rt::Sig { name: "price_asked", params: &["held"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text_here = v_text_here.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_held = a[0].clone();
    return Ok(self::_asks_a_price(&[if rt::isa(&v_held, &[B::dict]) { rt::get(&{ let o1015 = v_held.clone(); if rt::truthy(&o1015) { o1015 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))? } else { v_text_here.clone() }])?);
}) };
    v_declined = rt::b(B::set, &[], &[])?;
    v_refused = self::_refused(&[v_text_here.clone()])?;
    v_fallback = V::None;
    v_here = rt::lower(&rt::strip(&rt::str(&{ let o1016 = rt::get(&{ let o1018 = v_reading.clone(); if rt::truthy(&o1018) { o1018 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 180 /* plain */))?; if rt::truthy(&o1016) { o1016 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_now = if rt::isa(&v_memory, &[B::dict]) { rt::lower(&rt::strip(&rt::str(&{ let o1019 = rt::get(&rt::method(&{ let o1021 = v_memory.clone(); if rt::truthy(&o1021) { o1021 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 26 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 180 /* plain */))?; if rt::truthy(&o1019) { o1019 } else { rt::k(K + 0 /*  */).clone() } }))?)? } else { rt::k(K + 0 /*  */).clone() };
    v_words_wanted = if (!rt::truthy(&v_here) || !rt::truthy(&v_now) || rt::eq(&v_here, &v_now)) { self::_the_ask_is_for_words(&[v_reading.clone()])? } else { V::Bool(false) };
    v_words_fallback = V::None;
    v_words_declines = V::Int(0);
    'l1023: loop {
        v_got = rt::call(&v_reader.clone(), &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_declined = v_declined.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_one = a[0].clone();
        Ok(V::Bool(rt::contains(&v_declined, &rt::getattr(&v_one, "id")?)?))
}) }], &[])?;
        if rt::is_none(&v_got) {
            v_kept = { let o1024 = v_fallback.clone(); if rt::truthy(&o1024) { o1024 } else { v_words_fallback.clone() } };
            if rt::is_none(&v_kept) {
                return Ok(rt::k(K + 141).clone());
            }
            let w1025 = v_kept.clone();
            let u1025 = rt::unpack(&w1025, 2)?;
            v_item = u1025[0].clone();
            v_held = u1025[1].clone();
            v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_held.clone()])?;
            return Ok(if rt::truthy(&rt::strip(&v_reply)?) { V::tuple(vec![v_item.clone(), v_reply.clone()]) } else { rt::k(K + 141).clone() });
        }
        let w1026 = if rt::isa(&v_got, &[B::tuple]) { v_got.clone() } else { V::tuple(vec![v_got.clone(), v_reading.clone()]) };
        let u1026 = rt::unpack(&w1026, 2)?;
        v_item = u1026[0].clone();
        v_held = u1026[1].clone();
        if rt::truthy(&rt::call(&v_price_asked.clone(), &[v_held.clone()], &[])?) {
            v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_held.clone()])?;
            if (rt::truthy(&rt::strip(&v_reply)?) && !rt::truthy(&rt::method(&rt::g(n::G_MONEY_SAID), "search", &[v_reply.clone()], &[])?)) {
                if (rt::truthy(&v_names_it) && rt::is_none(&v_fallback) && !rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
                    v_fallback = V::tuple(vec![v_item.clone(), v_held.clone()]);
                }
                let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
                continue 'l1023;
            }
        }
        if (!(rt::truthy(&self::_wants_a_stand_in(&[v_reading.clone()])?) && rt::truthy(&self::_a_swap_row(&[v_item.clone()])?)) && rt::truthy(&self::_hands_back_the_refusal(&[v_item.clone(), v_refused.clone()])?)) {
            let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
            continue 'l1023;
        }
        v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_held.clone()])?;
        if (rt::truthy(&rt::strip(&v_reply)?) && rt::truthy(&v_refused) && !(rt::truthy(&self::_wants_a_stand_in(&[v_reading.clone()])?) && rt::truthy(&self::_a_swap_row(&[v_item.clone()])?)) && rt::truthy(&self::_is_about(&[v_item.clone(), v_refused.clone()])?) && !rt::truthy(&self::_says_it_leaves_it_out(&[v_reply.clone(), v_refused.clone()])?)) {
            let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
            continue 'l1023;
        }
        if (rt::truthy(&rt::strip(&v_reply)?) && rt::truthy(&v_words_wanted) && rt::lt(&v_words_declines, &V::Int(3))? && rt::is(&v_held, &v_reading) && !rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAID_OUT_LOUD), "search", &[v_reply.clone()], &[])?) && !rt::truthy(&self::_puts_it_to_someone(&[v_reply.clone()])?)) {
            if rt::is_none(&v_words_fallback) {
                v_words_fallback = V::tuple(vec![v_item.clone(), v_held.clone()]);
            }
            let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
            let z1027 = V::Int(1);
            rt::iadd(&mut v_words_declines, &z1027)?;
            continue 'l1023;
        }
        if rt::truthy(&rt::strip(&v_reply)?) {
            return Ok(V::tuple(vec![v_item.clone(), v_reply.clone()]));
        }
        let _ = rt::method(&v_declined, "add", &[rt::getattr(&v_item, "id")?], &[])?;
    }
}
static SIG__offer: rt::Sig = rt::Sig { name: "_offer", params: &["reader", "memory", "reading"], positional: 3, vararg: false, kwarg: false };

/// The sentence of the answer just given that says how long the thing in hand keeps, or "".
///
/// "i want to make stock from the chicken carcass" ends "it keeps 4 days in the fridge or 3
/// months frozen". Two steps of the same job later ("how long do i simmer it", "and how long do
/// i cool it for" - the second one answered with that whole sentence again) the person's "how
/// long does it keep" was answered from the general cooked-food table: a card about cooked food,
/// raw meat and rice, with neither the stock in it nor the 3 months. The table is the answer for
/// a thing we cannot name; here the answer just given already carries the figure, and a wide card
/// must not be handed over in place of it.
pub fn _keeping_in_the_answer_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_keep_at = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o1028 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1028) { o1028 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l1030: for x1029 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_said.clone()], &[])?)? {
        v_sentence = x1029;
        v_sentence = rt::strip(&v_sentence)?;
        if !(rt::truthy(&crate::knowledge::cooking::speaks_of_keeping(&[v_sentence.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_KEEPS_A_FIGURE), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l1030;
        }
        v_keep_at = rt::method(&rt::g(n::G_KEEPING_CLAUSE), "search", &[v_sentence.clone()], &[])?;
        if (rt::truthy(&v_keep_at) && rt::gt(&rt::method(&v_keep_at, "start", &[], &[])?, &V::Int(0))?) {
            v_lead = rt::method(&rt::slice(&v_sentence, &V::None, &rt::method(&v_keep_at, "start", &[], &[])?, &V::None)?, "rstrip", &[rt::k(K + 181 /*  ,;:- */).clone()], &[])?;
            if (rt::truthy(&v_lead) && (rt::contains(&v_lead, rt::k(K + 147 /* , */))? || rt::contains(&rt::lower(&v_lead)?, rt::k(K + 182 /*  and */))?)) {
                v_sentence = rt::slice(&v_sentence, &rt::method(&v_keep_at, "start", &[], &[])?, &V::None, &V::None)?;
                v_sentence = rt::add(&rt::method(&rt::slice(&v_sentence, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_sentence, &V::Int(1), &V::None, &V::None)?)?;
            }
        }
        if rt::eq(&rt::strip(&v_sentence)?, &rt::strip(&v_said)?) {
            continue 'l1030;
        }
        return Ok(rt::strip(&v_sentence)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__keeping_in_the_answer_before: rt::Sig = rt::Sig { name: "_keeping_in_the_answer_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reader for a line that asks how long something keeps rather than how long it cooks.
///
/// "how long does a cooked chicken last" reached the roast timetable, and "how long does a cooked
/// ham last" a shrug, though the knowledge base has an answer that says how long it keeps. The
/// keeping answer is the one the line asked for, so it is looked for first; when there is none,
/// the line is answered as it was before.
pub fn _keeping_reader(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_own = V::Undef;
    let v_keeps = rt::cell(V::Undef);
    let v_in_the_fridge = rt::cell(V::Undef);
    let v_with_the_thing = rt::cell(V::Undef);
    let mut v_reader = V::Undef;
    if !rt::truthy(&crate::knowledge::cooking::keeping_ask(&[v_reading.clone()])?) {
        return Ok({ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[v_reading.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) });
    }
    v_own = self::_own_thing(&[v_reading.clone()])?;
    v_keeps.set({ static SIG: rt::Sig = rt::Sig { name: "keeps", params: &["of", "reject"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_of = a[0].clone();
    let mut v_reject = a[1].clone();
    let mut v_not_about_keeping = V::Undef;
    v_not_about_keeping = { static SIG: rt::Sig = rt::Sig { name: "not_about_keeping", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone(); let v_of = v_of.clone(); let v_reject = v_reject.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    if rt::truthy(&rt::call(&v_reject.clone(), &[v_one.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::cooking::speaks_of_keeping(&[self::_payload(&[v_one.clone(), v_memory.clone(), v_of.clone()])?])?)));
}) };
    return Ok(crate::knowledge::lookup::find(&[v_of.clone(), V::None, v_not_about_keeping.clone(), V::Bool(false)])?);
}) });
    v_in_the_fridge.set({ static SIG: rt::Sig = rt::Sig { name: "in_the_fridge", params: &["of"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_of = a[0].clone();
    let mut v_cold = V::Undef;
    v_cold = rt::b(B::dict, &[v_of.clone()], &[])?;
    let w1033 = rt::add(&rt::str(&{ let o1032 = rt::get(&v_of, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1032) { o1032 } else { { let o1031 = rt::get(&v_of, rt::k(K + 40 /* text */))?; if rt::truthy(&o1031) { o1031 } else { rt::k(K + 0 /*  */).clone() } } } }), rt::k(K + 183 /*  in the fridge */))?;
    rt::set_index(&v_cold, rt::k(K + 79 /* clean */), w1033)?;
    let w1035 = rt::add(&rt::b(B::list, &[{ let o1034 = rt::get(&v_of, rt::k(K + 81 /* words */))?; if rt::truthy(&o1034) { o1034 } else { rt::k(K + 8).clone() } }], &[])?, &V::list(vec![rt::k(K + 184 /* in */).clone(), rt::k(K + 175 /* the */).clone(), rt::k(K + 185 /* fridge */).clone()]))?;
    rt::set_index(&v_cold, rt::k(K + 81 /* words */), w1035)?;
    return Ok(v_cold.clone());
}) });
    v_with_the_thing.set({ static SIG: rt::Sig = rt::Sig { name: "with_the_thing", params: &["of"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_of = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_fuller = V::Undef;
    v_said = rt::str(&{ let o1037 = rt::get(&v_of, rt::k(K + 40 /* text */))?; if rt::truthy(&o1037) { o1037 } else { { let o1036 = rt::get(&v_of, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1036) { o1036 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_fuller = self::_with_subject(&[v_said.clone(), v_memory.clone(), V::None])?;
    if (!rt::truthy(&rt::strip(&v_fuller)?) || rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_said)?)) {
        return Ok(V::None);
    }
    return Ok(crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?);
}) });
    v_reader = { static SIG: rt::Sig = rt::Sig { name: "reader", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_in_the_fridge = v_in_the_fridge.clone(); let v_keeps = v_keeps.clone(); let v_memory = v_memory.clone(); let v_own = v_own.clone(); let v_reading = v_reading.clone(); let v_with_the_thing = v_with_the_thing.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_cold = V::Undef;
    v_found = rt::call(&rt::bound(&v_keeps.get(), "keeps")?, &[v_reading.clone(), v_reject.clone()], &[])?;
    if rt::is_none(&v_found) {
        v_thing = rt::call(&rt::bound(&v_with_the_thing.get(), "with_the_thing")?, &[v_reading.clone()], &[])?;
        if !rt::is_none(&v_thing) {
            v_found = rt::call(&rt::bound(&v_keeps.get(), "keeps")?, &[v_thing.clone(), v_reject.clone()], &[])?;
        }
    }
    if (rt::is_none(&v_found) && !rt::truthy(&v_own) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
        v_kept = self::_keeping_in_the_answer_before(&[v_memory.clone()])?;
        if rt::truthy(&v_kept) {
            return Ok(crate::knowledge::lookup::entry(&[rt::g(n::G_KEEPING_FROM_THE_ANSWER), rt::k(K + 186).clone(), v_kept.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
        }
    }
    if (rt::is_none(&v_found) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
        v_cold = rt::call(&rt::bound(&v_keeps.get(), "keeps")?, &[rt::call(&rt::bound(&v_in_the_fridge.get(), "in_the_fridge")?, &[v_reading.clone()], &[])?, v_reject.clone()], &[])?;
        if (!rt::is_none(&v_cold) && rt::truthy(&v_own) && !rt::truthy(&self::_is_about(&[v_cold.clone(), v_own.clone()])?)) {
            v_cold = V::None;
        }
        v_found = v_cold.clone();
    }
    return Ok({ let o1038 = v_found.clone(); if rt::truthy(&o1038) { o1038 } else { crate::knowledge::lookup::find(&[v_reading.clone(), V::None, v_reject.clone(), V::Bool(false)])? } });
}) };
    return Ok(v_reader.clone());
}
static SIG__keeping_reader: rt::Sig = rt::Sig { name: "_keeping_reader", params: &["reading", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the thing the conversation is on has been cooked already.
pub fn _cooked_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::split(&{ let o1039 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1039) { o1039 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?, &rt::g(n::G_COOKED_THING))?));
}
static SIG__cooked_thing: rt::Sig = rt::Sig { name: "_cooked_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The dish plan's answer to a part question the last answer did not state, or None.
///
/// "what temperature should the oven be?" after a cake's baking time names no subject: the
/// time answer has no heat in it, and no other entry is about the cake. The dish the
/// conversation is on says the heat itself, so the plan answers for it.
pub fn _the_plan_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_answer = V::Undef;
    if !rt::truthy(&self::_the_plan_answers_this(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_answer = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::isa(&v_answer, &[B::str]) && rt::truthy(&rt::strip(&v_answer)?)) {
        return Ok(v_answer.clone());
    }
    return Ok(V::None);
}
static SIG__the_plan_for: rt::Sig = rt::Sig { name: "_the_plan_for", params: &["text", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// True when the line names a thing of its own that is not the food we are on.
///
/// The pronoun line ("how long do i reheat it for") names nothing, and the food named again
/// ("how long do i cook pasta for") names the same thing the keeping answer did - both are
/// follow-ups about this food. "how long do i reheat a pizza" is not: pizza is a new question,
/// and the entry that knows pizza is where it belongs.
pub fn _names_another_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_ent = V::Undef;
    let mut v_text = V::Undef;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::split(&v_subject)?], &[])?;
    'l1042: for x1040 in rt::iter(&{ let o1041 = rt::get(&v_understood, rt::k(K + 74 /* entities */))?; if rt::truthy(&o1041) { o1041 } else { V::list(vec![]) } })? {
        v_ent = x1040;
        if (!rt::isa(&v_ent, &[B::dict]) || rt::eq_str(&rt::str(&{ let o1043 = rt::get(&v_ent, rt::k(K + 76 /* type */))?; if rt::truthy(&o1043) { o1043 } else { rt::k(K + 0 /*  */).clone() } }), "person")) {
            continue 'l1042;
        }
        v_text = rt::strip(&rt::lower(&rt::str(&{ let o1044 = rt::get(&v_ent, rt::k(K + 40 /* text */))?; if rt::truthy(&o1044) { o1044 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_text) {
            continue 'l1042;
        }
        if (rt::contains(&rt::g(n::G_PRONOUN_OBJECTS), &v_text)? || rt::truthy(&rt::method(&rt::g(n::G_COOK_VERB), "search", &[v_text.clone()], &[])?)) {
            continue 'l1042;
        }
        if rt::meets(&v_words, &rt::b(B::set, &[rt::split(&v_text)?], &[])?)? {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_another_food: rt::Sig = rt::Sig { name: "_names_another_food", params: &["understood", "subject"], positional: 2, vararg: false, kwarg: false };

/// The subject without the keeping words in it: "cooked rice keep" -> "cooked rice".
pub fn _the_food_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    return Ok(rt::join(rt::k(K + 4 /*   */), { let mut l1045: Vec<V> = Vec::new();
    for x1046 in rt::iter(&rt::split(&rt::str(&{ let o1047 = v_subject.clone(); if rt::truthy(&o1047) { o1047 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x1046;
    if !!rt::truthy(&rt::method(&rt::g(n::G_KEEPING_WORD), "match", &[v_word.clone()], &[])?) { continue; }
    l1045.push(v_word.clone());
    }
l1045 })?);
}
static SIG__the_food_named: rt::Sig = rt::Sig { name: "_the_food_named", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// The method entry's answer to a "how long do i cook it for" after a keeping answer.
///
/// "how long does cooked chicken last" then "how long do i cook it for" said "3 days": the
/// keeping sentence was handed back as if it were a cooking time, because the follow-up names
/// no food and the last answer is what the conversation is on. The keeping question and the
/// cooking question are about the same food, so the line read with the food put back in ("how
/// long do i cook the chicken for") reaches the entry that knows the method, and that entry
/// answers. The food may have no method entry (mince, gammon), and then this says nothing.
pub fn _a_cooking_ask_after_a_keeping_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_food = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_readings = V::Undef;
    let mut v_fallback = V::Undef;
    let mut v_written = V::Undef;
    let v_reading = rt::cell(V::Undef);
    let mut v_item = V::Undef;
    let mut v_answer = V::Undef;
    v_line = rt::str(&{ let o1049 = rt::get(&v_understood, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1049) { o1049 } else { { let o1048 = rt::get(&v_understood, rt::k(K + 40 /* text */))?; if rt::truthy(&o1048) { o1048 } else { rt::k(K + 0 /*  */).clone() } } } });
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_COOK_VERB), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEPS_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o1050 = rt::get(&{ let o1052 = crate::memory::topics::answer_in_hand(&[v_memory.clone()])?; if rt::truthy(&o1052) { o1052 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1050) { o1050 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_KEEPS_ANSWER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_subject = rt::lower(&rt::str(&{ let o1053 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1053) { o1053 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&self::_names_another_food(&[v_understood.clone(), v_subject.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REHEAT_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_REHEAT_REPLY));
    }
    v_food = { let o1054 = self::_the_food_named(&[crate::memory::topics::subject(&[v_memory.clone()])?])?; if rt::truthy(&o1054) { o1054 } else { V::None } };
    v_fuller = self::_with_subject(&[v_line.clone(), v_memory.clone(), v_food.clone()])?;
    if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_line)?) {
        v_fuller = self::_about_subject(&[v_line.clone(), v_memory.clone(), v_food.clone()])?;
    }
    v_readings = if !rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_line)?) { V::list(vec![v_fuller.clone(), v_line.clone()]) } else { V::list(vec![v_line.clone()]) };
    v_readings = V::list({ let mut l1055: Vec<V> = Vec::new();
    for x1056 in rt::iter(&v_readings)? {
    let v_reading = x1056;
    l1055.push(rt::b(B::re_sub, &[rt::k(K + 187).clone(), rt::k(K + 0 /*  */).clone(), v_reading.clone()], &[("count", V::Int(1))])?);
    }
l1055 });
    v_fallback = V::None;
    'l1058: for x1057 in rt::iter(&v_readings)? {
        v_written = x1057;
        v_reading.set(crate::understanding::understand(&[v_written.clone(), v_memory.clone()])?);
        let w1059 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[rt::bound(&v_reading.get(), "reading")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_reading.get()])?;
        let u1059 = rt::unpack(&w1059, 2)?;
        v_item = u1059[0].clone();
        v_answer = u1059[1].clone();
        if (rt::is_none(&v_item) || !rt::isa(&v_answer, &[B::str]) || !rt::truthy(&rt::strip(&v_answer)?)) {
            continue 'l1058;
        }
        if rt::eq(&rt::strip(&v_answer)?, &rt::strip(&v_said)?) {
            continue 'l1058;
        }
        if rt::truthy(&self::_minutes_in(&[v_answer.clone()])?) {
            return Ok(v_answer.clone());
        }
        v_fallback = { let o1060 = v_fallback.clone(); if rt::truthy(&o1060) { o1060 } else { v_answer.clone() } };
    }
    return Ok(v_fallback.clone());
}
static SIG__a_cooking_ask_after_a_keeping_answer: rt::Sig = rt::Sig { name: "_a_cooking_ask_after_a_keeping_answer", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the last answer was about cooking the dish, so its plan is the answer here.
///
/// "how long?" after "what temperature for a cake" wants the plan's time. "how long?" after
/// "how long does chicken last in the fridge" does not: that conversation is about keeping
/// food, and the plan would say how long to roast it - a wrong answer, and worse than the
/// search hedge it replaced. The plan is about one oven at one heat, so it only answers while
/// the answer we are on was about that oven: a fridge-life answer has no heat in it, and an
/// air fryer answer has a different one.
pub fn _the_plan_answers_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o1061 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1061) { o1061 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::contains(&rt::lower(&v_said)?, rt::k(K + 188 /* air fryer */))? || rt::contains(&rt::lower(&v_said)?, rt::k(K + 189 /* airfryer */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DEGREES), "search", &[v_said.clone()], &[])?) || rt::truthy(&crate::memory::topics::has_time(&[v_said.clone()])?))));
}
static SIG__the_plan_answers_this: rt::Sig = rt::Sig { name: "_the_plan_answers_this", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The same property asked again about the plan we just gave, said as a repeat.
///
/// A bare ask ("what temperature?" after "what temperature for a cake") repeats the answer it is
/// about without repeating the line, so it is counted by the sentence we gave and not by the
/// line that asked for it. The answer comes whole, with the lead-in a repeated answer gets, and
/// this runs before the guard that sends a figure we do not have to a search: the plan is not
/// another entry guessing, it is the answer we already gave.
pub fn _the_plan_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_plan = V::Undef;
    let mut v_said = V::Undef;
    if !(rt::truthy(&crate::memory::topics::asks_only(&[v_understood.clone()])?) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_plan_answers_this(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_plan = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.clone()])?;
    if (!rt::isa(&v_plan, &[B::str]) || !rt::truthy(&rt::strip(&v_plan)?)) {
        return Ok(V::None);
    }
    v_said = if rt::truthy(&crate::memory::topics::pairing(&[v_text.clone()])?) { V::Int(0) } else { self::_answer_said(&[v_plan.clone(), v_memory.clone()])? };
    if rt::ge(&v_said, &V::Int(3))? {
        return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", v_plan.clone())])?);
    }
    if rt::truthy(&v_said) {
        return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_said, &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[v_plan.clone(), v_text.clone(), v_memory.clone()])?)])?);
    }
    return Ok(V::None);
}
static SIG__the_plan_said_again: rt::Sig = rt::Sig { name: "_the_plan_said_again", params: &["understood", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line only adds detail to a safety reply the bot has just given.
pub fn _filling_in_an_emergency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_signals = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l1062: Vec<V> = Vec::new();
    for x1063 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(1)])?)? {
    let v_turn = x1063;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1062.push(v_turn.clone());
    }
l1062 });
    if (!rt::truthy(&v_said) || !rt::eq_str(&rt::get(&rt::index(&v_said, &V::Int(-1))?, rt::k(K + 16 /* module */))?, "safety")) {
        return Ok(V::Bool(false));
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_signals = { let o1065 = rt::get(&v_understood, rt::k(K + 191 /* signals */))?; if rt::truthy(&o1065) { o1065 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(!(rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "question") || rt::truthy(&rt::get(&v_signals, rt::k(K + 192 /* question_mark */))?))));
}
static SIG__filling_in_an_emergency: rt::Sig = rt::Sig { name: "_filling_in_an_emergency", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// False when the answer needs something the line says the kitchen has not got.
pub fn _usable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_memory = a[2].clone();
    if rt::truthy(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 193 /* fault */).clone(), V::Bool(false)], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::cooking::unusable(&[self::_reply_of(&[v_item.clone(), v_reading.clone(), v_memory.clone()])?, v_reading.clone()])?)));
}
static SIG__usable: rt::Sig = rt::Sig { name: "_usable", params: &["item", "reading", "memory"], positional: 3, vararg: false, kwarg: false };

/// The best entry that answers the same line without what the line has not got.
pub fn _next_usable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_kept = V::Undef;
    v_kept = V::list({ let mut l1066: Vec<V> = Vec::new();
    for x1067 in rt::iter(&crate::knowledge::entries(&[])?)? {
    let v_one = x1067;
    if !(!rt::is(&v_one, &v_item) && rt::truthy(&self::_usable(&[v_one.clone(), v_reading.clone(), v_memory.clone()])?)) { continue; }
    l1066.push(v_one.clone());
    }
l1066 });
    return Ok(if rt::truthy(&v_kept) { crate::knowledge::lookup::find(&[v_reading.clone(), v_kept.clone(), V::None, V::Bool(false)])? } else { V::None });
}
static SIG__next_usable: rt::Sig = rt::Sig { name: "_next_usable", params: &["item", "reading", "memory"], positional: 3, vararg: false, kwarg: false };

/// The same reading with a place word the line uses as a name taken out.
///
/// "my mate paris is visiting for the weekend" is a friend coming over, and "my nan is called
/// florence" is a name: the city guide and the city weather are answers to a different question.
/// The understanding engine says which words those are, so every domain gets the same answer.
pub fn _without_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_drop = V::Undef;
    let mut v_narrowed = V::Undef;
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    v_names = V::list({ let mut l1068: Vec<V> = Vec::new();
    for x1069 in rt::iter(&{ let o1070 = rt::get(&v_reading, rt::k(K + 194 /* person_names */))?; if rt::truthy(&o1070) { o1070 } else { rt::k(K + 8).clone() } })? {
    let v_name = x1069;
    if !rt::isa(&v_name, &[B::str]) { continue; }
    l1068.push(v_name.clone());
    }
l1068 });
    if !rt::truthy(&v_names) {
        return Ok(v_reading.clone());
    }
    v_drop = rt::b(B::set, &[v_names.clone()], &[])?;
    v_narrowed = rt::b(B::dict, &[v_reading.clone()], &[])?;
    v_words = rt::get(&v_reading, rt::k(K + 81 /* words */))?;
    if rt::isa(&v_words, &[B::list]) {
        let w1073 = V::list({ let mut l1071: Vec<V> = Vec::new();
        for x1072 in rt::iter(&v_words)? {
        let v_word = x1072;
        if !!(rt::isa(&v_word, &[B::str]) && rt::contains(&v_drop, &rt::lower(&v_word)?)?) { continue; }
        l1071.push(v_word.clone());
        }
l1071 });
        rt::set_index(&v_narrowed, rt::k(K + 81 /* words */), w1073)?;
    }
    v_clean = rt::get(&v_reading, rt::k(K + 79 /* clean */))?;
    if (rt::isa(&v_clean, &[B::str]) && rt::truthy(&v_clean)) {
        let w1076 = rt::join(rt::k(K + 4 /*   */), { let mut l1074: Vec<V> = Vec::new();
        for x1075 in rt::iter(&rt::split(&v_clean)?)? {
        let v_word = x1075;
        if !!rt::contains(&v_drop, &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)? { continue; }
        l1074.push(v_word.clone());
        }
l1074 })?;
        rt::set_index(&v_narrowed, rt::k(K + 79 /* clean */), w1076)?;
    }
    return Ok(v_narrowed.clone());
}
static SIG__without_names: rt::Sig = rt::Sig { name: "_without_names", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the instruction is the tone again, not text to rewrite.
pub fn _only_the_tone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l1077: Vec<V> = Vec::new();
    for x1078 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o1079 = v_rest.clone(); if rt::truthy(&o1079) { o1079 } else { rt::k(K + 0 /*  */).clone() } }))?)?)? {
    let v_word = x1078;
    l1077.push(rt::method(&v_word, "strip", &[rt::k(K + 48 /* .,!?;:'\" */).clone()], &[])?);
    }
l1077 });
    v_words = V::list({ let mut l1080: Vec<V> = Vec::new();
    for x1081 in rt::iter(&v_words)? {
    let v_word = x1081;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_JOINING_WORDS), &v_word)?) { continue; }
    l1080.push(v_word.clone());
    }
l1080 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    'l1083: for x1082 in rt::iter(&v_words)? {
        v_word = x1082;
        if (rt::contains(&rt::g(n::G_TONE_DESCRIPTORS), &v_word)? || rt::truthy(&rt::method(&rt::g(n::G_CONTINUED), "search", &[v_word.clone()], &[])?)) {
            continue 'l1083;
        }
        if { let mut r1084 = false;
        'g1084: for x1085 in rt::iter(&rt::g(n::G_TONING_WORDS))? {
        let v_stem = x1085;
        if rt::contains(&v_word, &v_stem)? { r1084 = true; break 'g1084; }
        }
r1084 } {
            continue 'l1083;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__only_the_tone: rt::Sig = rt::Sig { name: "_only_the_tone", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The text the line wants rewritten, or None when the line is not a rewrite request.
///
/// An empty string means the line asks for a rewrite but hands over nothing to rewrite.
pub fn _reword_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_tone = V::Undef;
    let mut v_head = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_at = V::Undef;
    let mut v_found = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_where = V::Undef;
    let mut v_rest = V::Undef;
    let mut v__ = V::Undef;
    v_flat = self::_flat(&[v_text.clone()])?;
    v_lowered = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1086 = v_text.clone(); if rt::truthy(&o1086) { o1086 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_asked = V::Bool({ let mut r1087 = false;
    'g1087: for x1088 in rt::iter(&rt::g(n::G_REWORD_ASKS))? {
    let v_phrase = x1088;
    if rt::contains(&v_flat, &v_phrase)? { r1087 = true; break 'g1087; }
    }
r1087 });
    v_tone = V::Bool({ let mut r1089 = false;
    'g1089: for x1090 in rt::iter(&rt::method(&rt::g(n::G_TONE_WORDS), "values", &[], &[])?)? {
    let v_group = x1090;
    for x1091 in rt::iter(&v_group)? {
    let v_word = x1091;
    if rt::contains(&v_flat, &v_word)? { r1089 = true; break 'g1089; }
    }
    }
r1089 });
    if !(rt::truthy(&v_asked) && (rt::truthy(&v_tone) || rt::contains(&v_lowered, rt::k(K + 21 /* : */))?)) {
        return Ok(V::None);
    }
    let w1092 = rt::method(&v_lowered, "rpartition", &[rt::k(K + 21 /* : */).clone()], &[])?;
    let u1092 = rt::unpack(&w1092, 3)?;
    v_head = u1092[0].clone();
    v_sep = u1092[1].clone();
    v_tail = u1092[2].clone();
    if (rt::truthy(&v_sep) && rt::ge(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(2))? && { let mut r1093 = false;
    'g1093: for x1094 in rt::iter(&rt::g(n::G_REWORD_ASKS))? {
    let v_phrase = x1094;
    if rt::contains(&self::_flat(&[v_head.clone()])?, &v_phrase)? { r1093 = true; break 'g1093; }
    }
r1093 }) {
        return Ok(rt::method(&v_tail, "strip", &[rt::k(K + 195 /*  .\"' */).clone()], &[])?);
    }
    let p1095_0 = rt::add(&V::int(rt::len(&v_flat)?), &V::Int(1))?;
    let p1095_1 = rt::k(K + 0 /*  */).clone();
    v_at = p1095_0;
    v_found = p1095_1;
    'l1097: for x1096 in rt::iter(&rt::g(n::G_REWORD_ASKS))? {
        v_phrase = x1096;
        v_where = rt::method(&v_flat, "find", &[v_phrase.clone()], &[])?;
        if (rt::ge(&v_where, &V::Int(0))? && (rt::lt(&v_where, &v_at)? || (rt::eq(&v_where, &v_at) && rt::gt(&V::int(rt::len(&v_phrase)?), &V::int(rt::len(&v_found)?))?))) {
            let p1098_0 = v_where.clone();
            let p1098_1 = v_phrase.clone();
            v_at = p1098_0;
            v_found = p1098_1;
        }
    }
    v_rest = if rt::truthy(&v_found) { rt::slice(&v_flat, &rt::add(&v_at, &V::int(rt::len(&v_found)?))?, &V::None, &V::None)? } else { v_flat.clone() };
    v_rest = rt::b(B::re_sub, &[rt::k(K + 196 /* \\bso (it|that) (sounds?|reads?) (more |less )?.*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 197 /* \\bso (it|that) does ?n[o']?t sound .*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 198).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    'l1100: for x1099 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x1099;
        v_rest = rt::b(B::re_sub, &[rt::k(K + 199).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    }
    v_rest = rt::method(&v_rest, "strip", &[rt::k(K + 200 /*  .,:;\"' */).clone()], &[])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(3))? || rt::truthy(&self::_only_the_tone(&[v_rest.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_rest.clone());
}
static SIG__reword_ask: rt::Sig = rt::Sig { name: "_reword_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _tone_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_tones = V::Undef;
    let mut v_tone = V::Undef;
    let mut v_words = V::Undef;
    v_flat = self::_flat(&[v_text.clone()])?;
    v_tones = rt::b(B::set, &[], &[])?;
    'l1102: for x1101 in rt::iter(&rt::method(&rt::g(n::G_TONE_WORDS), "items", &[], &[])?)? {
        let w1103 = x1101;
        let u1103 = rt::unpack(&w1103, 2)?;
        v_tone = u1103[0].clone();
        v_words = u1103[1].clone();
        if { let mut r1104 = false;
        'g1104: for x1105 in rt::iter(&v_words)? {
        let v_word = x1105;
        if rt::contains(&v_flat, &v_word)? { r1104 = true; break 'g1104; }
        }
r1104 } {
            let _ = rt::method(&v_tones, "add", &[v_tone.clone()], &[])?;
        }
    }
    if rt::contains(&v_flat, rt::k(K + 201 /* less formal */))? {
        let _ = rt::method(&v_tones, "add", &[rt::k(K + 202 /* casual */).clone()], &[])?;
    }
    if ({ let mut r1106 = false;
    'g1106: for x1107 in rt::iter(&rt::g(n::G_CHECK_ASKS))? {
    let v_phrase = x1107;
    if rt::contains(&v_flat, &v_phrase)? { r1106 = true; break 'g1106; }
    }
r1106 } && !rt::truthy(&v_tones)) {
        let _ = rt::method(&v_tones, "add", &[rt::k(K + 203 /* check */).clone()], &[])?;
    }
    return Ok(v_tones.clone());
}
static SIG__tone_of: rt::Sig = rt::Sig { name: "_tone_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence with its demands asked instead, no shout in it, and the tone asked for.
pub fn _softened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_tones = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_better = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_proper = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    let mut v_cap_short = V::Undef;
    let mut v_cap_long = V::Undef;
    let mut v_name = V::Undef;
    v_out = rt::strip(&v_sentence)?;
    'l1109: for x1108 in rt::iter(&rt::g(n::G_DEMANDS))? {
        let w1110 = x1108;
        let u1110 = rt::unpack(&w1110, 2)?;
        v_pattern = u1110[0].clone();
        v_better = u1110[1].clone();
        v_out = rt::method(&v_pattern, "sub", &[v_better.clone(), v_out.clone()], &[])?;
    }
    v_out = rt::method(&v_out, "replace", &[rt::k(K + 204 /* ! */).clone(), rt::k(K + 14 /* . */).clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 205 /* \\bnow\\b(?=\\s*(?:[.,;!?]|$|or\\b|and\\b)) */).clone(), rt::k(K + 0 /*  */).clone(), v_out.clone()], &[])?;
    v_out = rt::method(&rt::b(B::re_sub, &[rt::k(K + 58 /* \\s+ */).clone(), rt::k(K + 4 /*   */).clone(), v_out.clone()], &[])?, "strip", &[rt::k(K + 88 /*  ,; */).clone()], &[])?;
    v_out = rt::b(B::re_sub, &[rt::k(K + 206 /* \\bi\\b */).clone(), rt::k(K + 207 /* I */).clone(), v_out.clone()], &[])?;
    'l1112: for x1111 in rt::iter(rt::k(K + 208))? {
        let w1113 = x1111;
        let u1113 = rt::unpack(&w1113, 2)?;
        v_bare = u1113[0].clone();
        v_proper = u1113[1].clone();
        v_out = rt::b(B::re_sub, &[rt::rem(rt::k(K + 209 /* \\b%s\\b */), &v_bare)?, v_proper.clone(), v_out.clone()], &[])?;
    }
    if (rt::truthy(&v_out) && rt::truthy(&rt::method(&rt::index(&v_out, &V::Int(0))?, "islower", &[], &[])?)) {
        v_out = rt::add(&rt::method(&rt::index(&v_out, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_out, &V::Int(1), &V::None, &V::None)?)?;
    }
    if rt::contains(&v_tones, rt::k(K + 210 /* formal */))? {
        'l1115: for x1114 in rt::iter(rt::k(K + 211))? {
            let w1116 = x1114;
            let u1116 = rt::unpack(&w1116, 2)?;
            v_short = u1116[0].clone();
            v_long = u1116[1].clone();
            v_out = rt::b(B::re_sub, &[rt::b(B::re_escape, &[v_short.clone()], &[])?, v_long.clone(), v_out.clone()], &[])?;
            let p1117_0 = rt::add(&rt::method(&rt::index(&v_short, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_short, &V::Int(1), &V::None, &V::None)?)?;
            let p1117_1 = rt::add(&rt::method(&rt::index(&v_long, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_long, &V::Int(1), &V::None, &V::None)?)?;
            v_cap_short = p1117_0;
            v_cap_long = p1117_1;
            v_out = rt::method(&v_out, "replace", &[v_cap_short.clone(), v_cap_long.clone()], &[])?;
        }
    }
    if rt::contains(&v_tones, rt::k(K + 202 /* casual */))? {
        'l1119: for x1118 in rt::iter(rt::k(K + 212))? {
            let w1120 = x1118;
            let u1120 = rt::unpack(&w1120, 2)?;
            v_long = u1120[0].clone();
            v_short = u1120[1].clone();
            v_out = rt::method(&v_out, "replace", &[v_long.clone(), v_short.clone()], &[])?;
        }
    }
    'l1122: for x1121 in rt::iter(rt::k(K + 213))? {
        v_name = x1121;
        v_out = rt::b(B::re_sub, &[rt::rem(rt::k(K + 209 /* \\b%s\\b */), &rt::lower(&v_name)?)?, v_name.clone(), v_out.clone()], &[])?;
    }
    v_out = rt::b(B::re_sub, &[rt::k(K + 214).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, rt::k(K + 4 /*   */))?, &rt::method(&rt::method(&v_m, "group", &[V::Int(2)], &[])?, "upper", &[], &[])?)?)
}) }, v_out.clone()], &[])?;
    if (rt::truthy(&v_out) && !rt::contains(rt::k(K + 215 /* .?! */), &rt::index(&v_out, &V::Int(-1))?)?) {
        let z1123 = rt::k(K + 14 /* . */).clone();
        rt::iadd(&mut v_out, &z1123)?;
    }
    return Ok(v_out.clone());
}
static SIG__softened: rt::Sig = rt::Sig { name: "_softened", params: &["sentence", "tones"], positional: 2, vararg: false, kwarg: false };

/// The text and tones of the rewrite before this turn, or None.
///
/// Only lines that handed text over count, so a follow-up after an ordinary answer is not read
/// as one about a sentence that was never there.
pub fn _last_rewrite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    v_turns = { let o1124 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1124) { o1124 } else { V::list(vec![]) } };
    'l1126: for x1125 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x1125;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1126;
        }
        v_said = rt::get(&v_turn, rt::k(K + 24 /* user */))?;
        v_asked = if rt::isa(&v_said, &[B::str]) { self::_reword_ask(&[v_said.clone()])? } else { V::None };
        if rt::truthy(&v_asked) {
            return Ok(V::tuple(vec![v_asked.clone(), self::_tone_of(&[v_said.clone()])?]));
        }
    }
    return Ok(V::None);
}
static SIG__last_rewrite: rt::Sig = rt::Sig { name: "_last_rewrite", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A known hard sentence, said properly, or None.
pub fn _hard_to_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_tail = V::Undef;
    v_flat = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_asked)?)?], &[])?;
    'l1128: for x1127 in rt::iter(&rt::g(n::G_HARD_TO_SAY))? {
        let w1129 = x1127;
        let u1129 = rt::unpack(&w1129, 3)?;
        v_pattern = u1129[0].clone();
        v_sentence = u1129[1].clone();
        v_tail = u1129[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?) {
            return Ok(V::tuple(vec![v_sentence.clone(), v_tail.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__hard_to_say: rt::Sig = rt::Sig { name: "_hard_to_say", params: &["asked"], positional: 1, vararg: false, kwarg: false };

/// The rewrite, phrased as the answer: the sentence, then what to leave in or out.
pub fn _rewritten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_tones = a[1].clone();
    let mut v_from_followup = a[2].clone();
    let mut v_body = V::Undef;
    let mut v_known = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_polite = V::Undef;
    let mut v_asking = V::Undef;
    v_body = self::_softened(&[v_asked.clone(), v_tones.clone()])?;
    v_known = self::_hard_to_say(&[v_asked.clone()])?;
    if rt::truthy(&v_from_followup) {
        v_known = V::None;
    }
    if (!rt::is_none(&v_known) && (rt::contains(&v_tones, rt::k(K + 216 /* warm */))? || rt::contains(&v_tones, rt::k(K + 217 /* short */))?)) {
        let w1130 = v_known.clone();
        let u1130 = rt::unpack(&w1130, 2)?;
        v_body = u1130[0].clone();
        v_tail = u1130[1].clone();
        return Ok(rt::rem(rt::k(K + 218 /* Softer, same point: \"%s\" %s */), &V::tuple(vec![v_body.clone(), v_tail.clone()]))?);
    }
    if rt::eq(&v_tones, &rt::const_set(rt::k(K + 219), false)) {
        return Ok(rt::rem(rt::k(K + 220), &v_body)?);
    }
    v_polite = V::Bool({ let mut r1131 = false;
    'g1131: for x1132 in rt::iter(rt::k(K + 221))? {
    let v_t = x1132;
    if rt::contains(&v_tones, &v_t)? { r1131 = true; break 'g1131; }
    }
r1131 });
    v_asking = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 222).clone(), rt::lower(&v_body)?], &[])?));
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 223 /* \\bneed to (tell|say|let)\\b */).clone(), rt::lower(&v_body)?], &[])?) {
        v_asking = V::Bool(false);
    }
    if (rt::truthy(&v_polite) && rt::truthy(&v_asking) && !rt::contains(&rt::lower(&v_body)?, rt::k(K + 224 /* please */))? && !rt::truthy(&rt::method(&v_body, "endswith", &[rt::k(K + 55 /* ? */).clone()], &[])?)) {
        v_body = if rt::truthy(&rt::method(&v_body, "endswith", &[rt::k(K + 14 /* . */).clone()], &[])?) { rt::add(&rt::slice(&v_body, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 225 /* , please. */))? } else { rt::add(&v_body, rt::k(K + 55 /* ? */))? };
    }
    if rt::contains(&v_tones, rt::k(K + 217 /* short */))? {
        v_body = rt::b(B::re_sub, &[rt::k(K + 226 /* \\b(just|really|actually|basically|obviously|literally)\\b ? */).clone(), rt::k(K + 0 /*  */).clone(), v_body.clone()], &[])?;
        v_body = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 58 /* \\s+ */).clone(), rt::k(K + 4 /*   */).clone(), v_body.clone()], &[])?)?;
    }
    v_tail = rt::k(K + 227).clone();
    if !rt::truthy(&v_asking) {
        v_tail = rt::k(K + 228).clone();
    }
    if rt::contains(&v_tones, rt::k(K + 210 /* formal */))? {
        v_tail = rt::k(K + 229).clone();
    } else {
        if rt::contains(&v_tones, rt::k(K + 202 /* casual */))? {
            v_tail = rt::k(K + 230).clone();
        } else {
            if rt::contains(&v_tones, rt::k(K + 217 /* short */))? {
                v_tail = rt::k(K + 231).clone();
            }
        }
    }
    return Ok(rt::rem(rt::k(K + 218 /* Softer, same point: \"%s\" %s */), &V::tuple(vec![v_body.clone(), v_tail.clone()]))?);
}
static SIG__rewritten: rt::Sig = rt::Sig { name: "_rewritten", params: &["asked", "tones", "from_followup"], positional: 3, vararg: false, kwarg: false };

/// Whether a question about someone puts a thing to eat after the verb ("can he eat cake").
pub fn _asks_about_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    v_found = rt::method(&rt::g(n::G_EAT_VERB), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l1133: Vec<V> = Vec::new();
    for x1134 in rt::iter(&rt::split(&rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)? {
    let v_word = x1134;
    l1133.push(rt::method(&v_word, "strip", &[rt::k(K + 48 /* .,!?;:'\" */).clone()], &[])?);
    }
l1133 });
    v_words = V::list({ let mut l1135: Vec<V> = Vec::new();
    for x1136 in rt::iter(&v_words)? {
    let v_word = x1136;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)?) { continue; }
    l1135.push(v_word.clone());
    }
l1135 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_DIET_WORDS), &rt::index(&v_words, &V::Int(0))?)?));
}
static SIG__asks_about_a_food: rt::Sig = rt::Sig { name: "_asks_about_a_food", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about what someone other than the person eats.
///
/// The memory store keeps a visitor's diet against the visitor and says it back with their name
/// ("Your mum doesn't eat meat."); the knowledge base has one answer for meat-free eating and it
/// is a request for dish ideas, so it reads both the fact and the question about it as a cooking
/// question. A statement about them, or a question about what is already known, is theirs.
pub fn _someones_else_diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1137 = v_text.clone(); if rt::truthy(&o1137) { o1137 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::g(n::G_COOK_WORD), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_THEIR_EAT), "search", &[v_low.clone()], &[])?) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_names_someone_else(&[v_low.clone()])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::get(&v_memory, rt::k(K + 232 /* others */))?) {
        return Ok(V::Bool(false));
    }
    if (!rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "question") && rt::truthy(&self::_a_guest_restriction(&[v_text.clone(), v_memory.clone(), v_understood.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "question") {
        if rt::truthy(&rt::method(&rt::g(n::G_SAID_WORD), "search", &[v_low.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_asks_about_a_food(&[v_low.clone()])?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::truthy(&self::_about_them_alone(&[v_low.clone()])?)));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MEAT_FREE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__someones_else_diet: rt::Sig = rt::Sig { name: "_someones_else_diet", params: &["text", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// Whether the kitchen has a cooking answer for the diet this line names for someone else.
///
/// One question, asked of the dish table: a diet the table has swaps for, or the meat-free
/// dinner, is a constraint on what to cook rather than a fact to keep. A line the table does
/// not answer is still the store's ("my mum ate dairy and was ill").
pub fn _a_guest_restriction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let r1138: Result<(), rt::Exc> = 't1138: {
        let _ = rt::tr!('t1138, rt::import_from(crate::knowledge::ID, "dishes"));
        Ok(())
    };
    if let Err(e1138) = r1138 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::truthy(&crate::knowledge::dishes::has_a_diet_reply(&[v_memory.clone(), v_understood.clone()])?) || rt::truthy(&crate::knowledge::dishes::has_a_veggie_reply(&[v_memory.clone(), v_understood.clone()])?))));
}
static SIG__a_guest_restriction: rt::Sig = rt::Sig { name: "_a_guest_restriction", params: &["text", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// Whether the line names or points at a person other than the speaker.
pub fn _names_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_relation = V::Undef;
    'l1140: for x1139 in rt::iter(&rt::g(crate::memory::facts::n::G_RELATIONS))? {
        v_relation = x1139;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 129 /* \\b */), &v_relation)?, rt::k(K + 129 /* \\b */))?, v_low.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 233 /* \\b(?:he|she|they|him|her|them|his|their)\\b */).clone(), v_low.clone()], &[])?)));
}
static SIG__names_someone_else: rt::Sig = rt::Sig { name: "_names_someone_else", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the words by naming the thing to write itself.
pub fn _a_writing_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_norm = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    v_norm = rt::b(B::list, &[{ let o1141 = rt::get(&{ let o1143 = v_understood.clone(); if rt::truthy(&o1143) { o1143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 234 /* norm */))?; if rt::truthy(&o1141) { o1141 } else { rt::k(K + 8).clone() } }], &[])?;
    'l1145: for x1144 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w1146 = x1144;
        let u1146 = rt::unpack(&w1146, 2)?;
        v_at = u1146[0].clone();
        v_word = u1146[1].clone();
        if !rt::contains(rt::k(K + 235), &v_word)? {
            continue 'l1145;
        }
        v_rest = V::list({ let mut l1147: Vec<V> = Vec::new();
        for x1148 in rt::iter(&rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_w = x1148;
        if !!rt::eq_str(&v_w, "you") { continue; }
        l1147.push(v_w.clone());
        }
l1147 });
        if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_WRITE_OBJECT), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_writing_job: rt::Sig = rt::Sig { name: "_a_writing_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks what somebody else likes or hates.
pub fn _asks_about_their_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_TASTE_OF_THEIRS), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1149 = v_text.clone(); if rt::truthy(&o1149) { o1149 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG__asks_about_their_taste: rt::Sig = rt::Sig { name: "_asks_about_their_taste", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "what can she eat" asks for the person; "my mum" is the guest, not the speaker.
pub fn _about_them_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_theirs = V::Undef;
    v_theirs = rt::method(rt::k(K + 237 /* | */), "join", &[rt::g(crate::memory::facts::n::G_RELATIONS)], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 238 /* \\b(?:my|our)\\s+(?: */), &v_theirs)?, rt::k(K + 239 /* )\\b */))?, v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 240 /* \\b(?:i|im|i'm|me|my|we|us|our)\\b */).clone(), v_low.clone()], &[])?)));
}
static SIG__about_them_alone: rt::Sig = rt::Sig { name: "_about_them_alone", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The answers about a person's own body, read once.
pub fn _health_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if !rt::truthy(&rt::g(n::G__HEALTH)) {
        let _ = rt::method(&rt::g(n::G__HEALTH), "extend", &[rt::generator({ let mut l1150: Vec<V> = Vec::new();
        for x1151 in rt::iter(&crate::knowledge::entries(&[])?)? {
        let v_one = x1151;
        if !rt::contains(&rt::g(n::G_HEALTH_DOMAINS), &{ let o1152 = rt::b(B::getattr_, &[v_one.clone(), rt::k(K + 80 /* domain */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o1152) { o1152 } else { rt::k(K + 0 /*  */).clone() } })? { continue; }
        l1150.push(v_one.clone());
        }
l1150 })], &[])?;
    }
    return Ok(rt::g(n::G__HEALTH));
}
static SIG__health_entries: rt::Sig = rt::Sig { name: "_health_entries", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the entry is about a word the person actually typed.
pub fn _names_a_typed_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::set({ let mut t1153 = rt::Set::default();
    for x1154 in rt::iter(&rt::split(&self::_flat(&[v_text.clone()])?)?)? {
    let v_word = x1154;
    let y1153 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 52 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t1153, y1153)?;
    }
t1153 });
    return Ok(V::Bool(rt::meets(&v_said, &self::_key_words(&[v_item.clone()])?)?));
}
static SIG__names_a_typed_word: rt::Sig = rt::Sig { name: "_names_a_typed_word", params: &["item", "text"], positional: 2, vararg: false, kwarg: false };

/// The circumstance family of every circumstance word in a line, and nothing else.
///
/// Only the words in `CIRCUMSTANCE` count. Starting from every word of the line made the join
/// between a detail and a sentence a shared pronoun: "it gets worse when its cold" and "It is
/// ready when a fork twists easily in the middle" met on "it" and "when", and the doneness line
/// of a slow roast was handed over as "the part for that" for a detail about the weather.
pub fn _circumstances(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_family = V::Undef;
    v_words = V::set({ let mut t1155 = rt::Set::default();
    for x1156 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_text))?], &[])?)? {
    let v_word = x1156;
    let y1155 = rt::method(&v_word, "strip", &[rt::k(K + 149 /* ' */).clone()], &[])?;
    rt::set_put(&mut t1155, y1155)?;
    }
t1155 });
    v_found = rt::b(B::set, &[], &[])?;
    'l1158: for x1157 in rt::iter(&rt::g(n::G_CIRCUMSTANCE))? {
        v_family = x1157;
        if rt::meets(&v_words, &rt::b(B::set, &[v_family.clone()], &[])?)? {
            let z1159 = rt::b(B::set, &[v_family.clone()], &[])?;
            rt::ior(&mut v_found, &z1159)?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__circumstances: rt::Sig = rt::Sig { name: "_circumstances", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _detail_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok(rt::method(&rt::index(&rt::g(n::G_DETAIL_FRAMES), &rt::rem(&V::int(rt::len(&v_part)?), &V::int(rt::len(&rt::g(n::G_DETAIL_FRAMES))?))?)?, "format", &[], &[("part", v_part.clone())])?);
}
static SIG__detail_frame: rt::Sig = rt::Sig { name: "_detail_frame", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the last answer that carries a figure this line names, or None.
pub fn _a_figure_the_answer_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::memory::ID, "detail")?;
    let r1160: Result<(), rt::Exc> = 't1160: {
        return Ok(rt::tr!('t1160, crate::memory::detail::the_fact_the_answer_has(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e1160) = r1160 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__a_figure_the_answer_has: rt::Sig = rt::Sig { name: "_a_figure_the_answer_has", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the last answer that speaks to this detail, or None.
pub fn _a_detail_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_want = V::Undef;
    let mut v_known_first = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_known = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_there = V::Undef;
    let mut v_score = V::Undef;
    let mut v_part = V::Undef;
    v_line = rt::str(&{ let o1161 = v_text.clone(); if rt::truthy(&o1161) { o1161 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_DETAIL_LINE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_reply = rt::str(&{ let o1162 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1162) { o1162 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_want = self::_circumstances(&[v_line.clone()])?;
    v_known_first = V::None;
    v_said = V::set({ let mut t1163 = rt::Set::default();
    for x1164 in rt::iter(&crate::memory::topics::keywords(&[v_line.clone()])?)? {
    let v_word = x1164;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    let y1163 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t1163, y1163)?;
    }
t1163 });
    let p1165_0 = rt::k(K + 0 /*  */).clone();
    let p1165_1 = V::Int(0);
    let p1165_2 = V::Bool(false);
    v_best = p1165_0;
    v_best_score = p1165_1;
    v_known = p1165_2;
    v_sentences = V::list({ let mut l1166: Vec<V> = Vec::new();
    for x1167 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), v_reply.clone()], &[])?)? {
    let v_part = x1167;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1166.push(rt::strip(&v_part)?);
    }
l1166 });
    'l1169: for x1168 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
        let w1170 = x1168;
        let u1170 = rt::unpack(&w1170, 2)?;
        v_index = u1170[0].clone();
        v_sentence = u1170[1].clone();
        if rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(6))? {
            continue 'l1169;
        }
        if (rt::eq(&v_index, &V::Int(0)) && rt::is_none(&v_known_first) && rt::truthy(&crate::memory::topics::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?)) {
            v_known_first = v_sentence.clone();
        }
        v_shared = rt::bit_and(&v_want, &self::_circumstances(&[v_sentence.clone()])?)?;
        if !rt::truthy(&v_shared) {
            continue 'l1169;
        }
        v_there = V::set({ let mut t1171 = rt::Set::default();
        for x1172 in rt::iter(&crate::memory::topics::keywords(&[v_sentence.clone()])?)? {
        let v_word = x1172;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
        let y1171 = crate::memory::topics::stem(&[v_word.clone()])?;
        rt::set_put(&mut t1171, y1171)?;
        }
t1171 });
        v_score = rt::add(&rt::mul(&V::Int(2), &V::int(rt::len(&v_shared)?))?, &V::int(rt::len(&rt::bit_and(&v_said, &v_there)?)?))?;
        if rt::gt(&v_score, &v_best_score)? {
            let p1173_0 = v_sentence.clone();
            let p1173_1 = v_score.clone();
            v_best = p1173_0;
            v_best_score = p1173_1;
            v_known = crate::memory::topics::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?;
        }
    }
    if (rt::truthy(&v_best) && rt::eq(&v_best, &v_known_first)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    if rt::ge(&rt::mul(&V::int(rt::len(&rt::split(&v_best)?)?), &V::Int(2))?, &V::int(rt::len(&rt::split(&rt::str(&v_reply))?)?))? {
        return Ok(V::None);
    }
    v_part = if rt::truthy(&rt::method(&rt::slice(&v_best, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::lower(&rt::index(&v_best, &V::Int(0))?)?, &rt::slice(&v_best, &V::Int(1), &V::None, &V::None)?)? } else { v_best.clone() };
    return Ok(self::_detail_frame(&[v_part.clone()])?);
}
static SIG__a_detail_answered: rt::Sig = rt::Sig { name: "_a_detail_answered", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The help a report of a sore or a trouble did not spell out, or None.
///
/// "i get heartburn after meals" reached nothing and got "I'm listening - say more if it
/// helps", which is what a person says when they have not heard you. The line is read as the
/// question a friend hears ("what can I do about heartburn"), against the health answers only.
pub fn _a_complaint_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_again = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_COMPLAINT), "search", &[self::_flat(&[v_text.clone()])?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[self::_flat(&[v_text.clone()])?, rt::get(&{ let o1175 = v_understood.clone(); if rt::truthy(&o1175) { o1175 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 81 /* words */))?, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::None);
    }
    if !rt::is_none(&crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)])?) {
        return Ok(V::None);
    }
    v_again = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1177 = rt::add(rt::k(K + 241 /* what can i do about  */), &rt::str(&{ let o1176 = rt::get(&v_understood, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1176) { o1176 } else { self::_flat(&[v_text.clone()])? } }))?;
    rt::set_index(&v_again, rt::k(K + 79 /* clean */), w1177)?;
    let w1180 = V::list({ let mut l1178: Vec<V> = Vec::new();
    for x1179 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::index(&v_again, rt::k(K + 79 /* clean */))?)?], &[])?)? {
    let v_word = x1179;
    if !rt::truthy(&v_word) { continue; }
    l1178.push(v_word.clone());
    }
l1178 });
    rt::set_index(&v_again, rt::k(K + 81 /* words */), w1180)?;
    let w1181 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_again = v_again.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    Ok(crate::knowledge::lookup::find(&[v_again.clone(), self::_health_entries(&[])?, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_again.clone()])?;
    let u1181 = rt::unpack(&w1181, 2)?;
    v_item = u1181[0].clone();
    v_reply = u1181[1].clone();
    if (rt::is_none(&v_item) || !rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_names_a_typed_word(&[v_item.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    let _ = crate::memory::topics::remember_answer(&[v_memory.clone(), v_reply.clone(), self::_key_words(&[v_item.clone()])?])?;
    let _ = self::_remember_answer(&[v_memory.clone(), v_item.clone(), v_reply.clone(), rt::default(n::G__remember_answer, 3)])?;
    return Ok(v_reply.clone());
}
static SIG__a_complaint_answered: rt::Sig = rt::Sig { name: "_a_complaint_answered", params: &["text", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the meal being planned has already been answered with food.
///
/// The line before a diet said of a guest is the difference between the two: straight after
/// "my mum is coming over on sunday for dinner" the diet is news about her, while after "what
/// should i cook" it is telling the bot what the dish has to be.
pub fn _a_dish_was_offered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&rt::get(&v_memory, rt::k(K + 242 /* meal */))?, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o1182 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1182) { o1182 } else { rt::k(K + 8).clone() } };
    return Ok(V::Bool((rt::truthy(&v_turns) && rt::eq_str(&rt::get(&{ let o1186 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o1186) { o1186 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* module */))?, "answers"))));
}
static SIG__a_dish_was_offered: rt::Sig = rt::Sig { name: "_a_dish_was_offered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Keep what the line says about the meal it is planning, for the next short line to narrow.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_plan = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    }
    let r1187: Result<(), rt::Exc> = 't1187: {
        let _ = rt::tr!('t1187, crate::memory::a_year_of_birth::observe(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1187) = r1187 {
        {
        }
    }
    let r1188: Result<(), rt::Exc> = 't1188: {
        v_plan = rt::tr!('t1188, crate::knowledge::cooking_more::remembered(&[v_understood.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1188) = r1188 {
        {
            return Ok(V::None);
        }
    }
    if rt::truthy(&v_plan) {
        let w1189 = v_plan.clone();
        rt::set_index(&v_memory, rt::k(K + 242 /* meal */), w1189)?;
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is every word of this line the length ask or a word pointing back at the answer?
pub fn _asks_only_the_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l1190: Vec<V> = Vec::new();
    for x1191 in rt::iter(&rt::split(&rt::str(&{ let o1192 = v_text.clone(); if rt::truthy(&o1192) { o1192 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x1191;
    l1190.push(rt::b(B::re_sub, &[rt::k(K + 243 /* [^a-z'] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&v_word)?], &[])?);
    }
l1190 });
    v_words = V::list({ let mut l1193: Vec<V> = Vec::new();
    for x1194 in rt::iter(&v_words)? {
    let v_word = x1194;
    if !rt::truthy(&v_word) { continue; }
    l1193.push(v_word.clone());
    }
l1193 });
    if (!rt::truthy(&v_words) || !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::const_set(rt::k(K + 244), true))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_LENGTH_SAID))?));
}
static SIG__asks_only_the_length: rt::Sig = rt::Sig { name: "_asks_only_the_length", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A request for less is answered with the answer they already have, cut down.
///
/// The arbiter passes over a reply that is the last answer said again (the never-repeat rule),
/// because a bare follow-up read as a fresh line comes back as "Same as before: <the opening>".
/// A request for less is the one line where that shape is the whole answer, so the module says
/// so on the line in front of it. Only where the hand-back is really there: on a request for
/// less with nothing to cut down, this module has no claim and the lookup's reply is its own.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&crate::memory::repeat::asks_for_less(&[v_text.clone()])?) && rt::truthy(&crate::memory::repeat::shorter_for(&[v_text.clone(), v_memory.clone()])?))));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The arbiter's `CLAIMS_INSTEAD`: a line asking how to answer somebody else's question.
///
/// "how do i answer what are your weaknesses" is the interview question said out loud, and the
/// composer reads the words in it as a question to the bot about itself, so the identity card
/// takes the turn as it comes and the person is told the bot has no news and no clock. The
/// knowledge base has the interview answer, so the module says the line is its own answer - only
/// where it really is: the frame is narrow, the bare identity ask is left alone, and a line the
/// knowledge base cannot answer keeps its turn.
pub fn claims_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_A_QUOTED_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHO_IS_THE_BOT), "search", &[v_text.clone()], &[])?) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    let r1195: Result<(), rt::Exc> = 't1195: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t1195, rt::call(&rt::g(n::G_respond), &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e1195) = r1195 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_claims_instead: rt::Sig = rt::Sig { name: "claims_instead", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is only a limit on the plan, which the composer answers itself.
///
/// Read through `bot/memory/ack.py`, which owns the frames and the "is it only a limit" test, so
/// the two answers for a limit cannot drift apart. A line that gives the store something of its
/// own (a person, a detail, a plan) is a fact of its own and keeps the knowledge base's answer.
pub fn _a_limit_on_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1196: Result<(), rt::Exc> = 't1196: {
        let _ = rt::tr!('t1196, rt::import_from(crate::memory::ID, "ack"));
        Ok(())
    };
    if let Err(e1196) = r1196 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r1197: Result<(), rt::Exc> = 't1197: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t1197, crate::memory::facts::a_limit_on_the_plan(&[v_text.clone()]))) && rt::truthy(&rt::tr!('t1197, crate::memory::ack::a_limit_reply(&[v_text.clone(), v_memory.clone()]))))));
        Ok(())
    };
    if let Err(e1197) = r1197 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_limit_on_the_plan: rt::Sig = rt::Sig { name: "_a_limit_on_the_plan", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a thank you and nothing else.
///
/// Read here rather than only where the lookup stands down, because the readers that draw on the
/// answer just given run in front of the lookup and answer a thank you as a follow-up to it: after
/// a recipe, "thats really kind thanks" was handed a second recipe. A thank you with a question
/// after it is still a question, and a writing job only opens with a thank you, so both are left
/// to the readers below. The kind is the reading that decides: a thanks line can still carry an
/// ask word it does not ask with ("thanks, that explains the boiler" carries "explains"), and a
/// thank you that really asks something is read as a question.
pub fn _a_bare_thanks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "thanks") && !rt::truthy(&self::_a_writing_job(&[v_understood.clone()])?))));
}
static SIG__a_bare_thanks: rt::Sig = rt::Sig { name: "_a_bare_thanks", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is only a doubt about a figure, and the reading can answer it.
///
/// The reading is imported here rather than at the top because it is the composer's and this
/// module must keep working if it raises: a doubt this cannot read is left to the card.
pub fn _a_judgement_of_the_figure_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1198: Result<(), rt::Exc> = 't1198: {
        let _ = rt::tr!('t1198, rt::import_from(crate::compose::ID, "reading"));
        return Ok(rt::tr!('t1198, crate::compose::reading::judges_the_figure_on_the_table(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e1198) = r1198 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_judgement_of_the_figure_on_the_table: rt::Sig = rt::Sig { name: "_a_judgement_of_the_figure_on_the_table", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when one of the bot's last lines explains something the ask could be pointing at.
///
/// A line that asks what the bot meant points at the answer just given, so there has to be one.
/// Very often there is not: "i got a payslip" is answered "Good to hear. What was the best bit?",
/// which is the bot asking rather than answering, and standing the knowledge base down for that
/// turn took away the card that answered well - "what does that mean for my pay" got "I haven't
/// put anything about it into words yet" instead of the gross/net card. So the reading is asked
/// only after the bot has said something to explain: the same test the store uses to decide a
/// line is thick enough to hand back (`bot/memory/meant.py`), read here so the two cannot
/// disagree about whether there was an answer.
pub fn _the_bot_has_something_to_go_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "meant")?;
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    'l1201: for x1199 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o1200 = v_turns.clone(); if rt::truthy(&o1200) { o1200 } else { V::list(vec![]) } }, &rt::neg(&rt::g(crate::memory::meant::n::G_LOOK_BACK_FAR))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x1199;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l1201;
        }
        v_said = rt::strip(&rt::str(&{ let o1202 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1202) { o1202 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&v_said) {
            continue 'l1201;
        }
        if rt::contains(&rt::g(crate::memory::meant::n::G_NOT_TO_REPEAT), &rt::str(&{ let o1203 = rt::get(&v_turn, rt::k(K + 16 /* module */))?; if rt::truthy(&o1203) { o1203 } else { rt::k(K + 0 /*  */).clone() } }))? {
            break 'l1201;
        }
        v_asked = rt::strip(&rt::str(&{ let o1204 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o1204) { o1204 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::meant::n::G_CONDOLENCE), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::meant::n::G_RECEIPT), "search", &[v_said.clone()], &[])?)) {
            continue 'l1201;
        }
        if (rt::contains(&rt::g(n::G__AN_ANSWER), &rt::str(&{ let o1205 = rt::get(&v_turn, rt::k(K + 16 /* module */))?; if rt::truthy(&o1205) { o1205 } else { rt::k(K + 0 /*  */).clone() } }))? || rt::truthy(&crate::memory::meant::_thick_enough(&[v_said.clone(), v_asked.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_bot_has_something_to_go_over: rt::Sig = rt::Sig { name: "_the_bot_has_something_to_go_over", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this turn asks what the bot's own last answer meant.
///
/// "what do you mean", "whats that supposed to mean", "wot u mean", "wdym": the line names
/// nothing of its own, so the answer is the last answer said again, which the store gives. The
/// reading settles it in every spelling (`understood["asks_what_was_meant"]`, see
/// `bot/understanding/kinds.py::_asks_what_was_meant`) so no list of spellings is kept here.
pub fn _the_line_asks_what_this_one_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_understood = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    if !(rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 246 /* asks_what_was_meant */))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_the_bot_has_something_to_go_over(&[v_memory.clone()])?);
}
static SIG__the_line_asks_what_this_one_meant: rt::Sig = rt::Sig { name: "_the_line_asks_what_this_one_meant", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's reply, with the name the person just gave in front of it.
///
/// A line that is only the thing again with "still" on it is not a new subject for whatever
/// card its one word opens - "still cold" after "my shower is cold" is the shower, not the
/// common cold - so the store's reading of it keeps the turn (`bot/memory/tried.py`).
///
/// A line that greets the bot and says what they are doing ("hi im jess, im saving for a car")
/// is answered by the entry - the substance - and the greeting is the part an entry cannot see,
/// so the composer puts the name in front of the answer rather than letting a welcome take the
/// turn (`bot/compose/__init__.py::with_name`).
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_dog_feed = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_resized = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_placed = V::Undef;
    let mut v_card = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "not_this")?;
    let _ = rt::import_from(crate::memory::ID, "portions")?;
    let _ = rt::import_from(crate::memory::ID, "size")?;
    let _ = rt::import_from(crate::memory::ID, "trips")?;
    let _ = rt::import_from(crate::memory::thread::ID, "only_the_arrival")?;
    let _ = rt::import_from(crate::compose::ID, "said_about_me")?;
    if rt::isa(&v_memory, &[B::dict]) {
        let w1206 = v_text.clone();
        rt::set_index(&v_memory, rt::k(K + 247 /* asked_now */), w1206)?;
    }
    if rt::truthy(&crate::memory::thread::only_the_arrival(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::said_about_me::answer_followup(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(crate::memory::trips::n::G_THE_JOURNEY_ASK), "search", &[{ let o1207 = v_text.clone(); if rt::truthy(&o1207) { o1207 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) && rt::truthy(&crate::memory::trips::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_line_asks_what_this_one_meant(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_judgement_of_the_figure_on_the_table(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_ASK), "search", &[{ let o1208 = v_text.clone(); if rt::truthy(&o1208) { o1208 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_A_PAY_WORD), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1209 = v_text.clone(); if rt::truthy(&o1209) { o1209 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?) && rt::truthy(&crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::portions::an_ask(&[{ let o1211 = v_text.clone(); if rt::truthy(&o1211) { o1211 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone()])?) || rt::truthy(&crate::memory::portions::a_count_to_fill(&[{ let o1212 = v_text.clone(); if rt::truthy(&o1212) { o1212 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone()])?) || rt::truthy(&crate::memory::portions::a_bare_count_to_fill(&[{ let o1213 = v_text.clone(); if rt::truthy(&o1213) { o1213 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 248 /* subject_unclear */))?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_bare_thanks(&[v_understood.clone()])?) && !(rt::isa(&v_text, &[B::str]) && rt::truthy(&crate::memory::repeat::after_an_ack(&[v_text.clone()])?))) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback::the_day_remarked(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::not_this::the_place_ruled_out(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    let r1214: Result<(), rt::Exc> = 't1214: {
        if rt::truthy(&rt::tr!('t1214, crate::memory::repeat::asks_what_that_costs(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e1214) = r1214 {
        {
        }
    }
    if rt::truthy(&crate::memory::facts::a_name_picked(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_dog_feed = crate::knowledge::pets::the_dog_feed_follow_up(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_dog_feed) {
        let _ = self::_remember_answer(&[v_memory.clone(), rt::g(crate::knowledge::pets::n::G_DOG_FEED_AMOUNT_ENTRY), v_dog_feed.clone(), rt::default(n::G__remember_answer, 3)])?;
        return Ok(v_dog_feed.clone());
    }
    v_limit = self::_a_limit_on_the_plan(&[v_text.clone(), v_memory.clone()])?;
    v_judged = crate::memory::price::judged(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_judged) {
        let _ = self::_keep_the_answer(&[v_text.clone(), v_judged.clone(), v_memory.clone()])?;
        return Ok(v_judged.clone());
    }
    v_resized = crate::memory::size::answer_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_resized) {
        let _ = self::_keep_the_answer(&[v_text.clone(), v_resized.clone(), v_memory.clone()])?;
        return Ok(v_resized.clone());
    }
    if rt::truthy(&crate::memory::tried::a_card_is_not_the_answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_reply = crate::compose::with_name(&[self::_the_dish_by_name(&[{ let o1215 = crate::memory::a_year_of_birth::reply(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1215) { o1215 } else { self::_answer(&[v_text.clone(), v_memory.clone()])? } }, v_memory.clone()])?, v_memory.clone()])?;
    v_judged = crate::memory::price::judged_with_the_card(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_judged) {
        let _ = self::_keep_the_answer(&[v_text.clone(), v_judged.clone(), v_memory.clone()])?;
        return Ok(v_judged.clone());
    }
    v_placed = self::_the_question_with_the_place_on_it(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
    if rt::truthy(&v_placed) {
        let _ = self::_keep_the_answer(&[v_text.clone(), v_placed.clone(), v_memory.clone()])?;
        return Ok(v_placed.clone());
    }
    if rt::truthy(&v_reply) {
        v_reply = self::_fitted_to_what_they_eat(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?;
    }
    if rt::truthy(&v_reply) {
        v_reply = self::_the_sentence_it_names(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?;
    }
    if rt::truthy(&v_reply) {
        v_reply = crate::compose::lead::answer_first(&[v_reply.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None }, v_text.clone()])?;
    }
    if rt::truthy(&v_reply) {
        v_reply = crate::compose::lead::shape(&[v_reply.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None }, v_text.clone()])?;
    }
    if rt::truthy(&v_reply) {
        v_reply = crate::compose::lead::the_sentence_owed(&[v_reply.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None }, self::_the_sentence_owed(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?])?;
    }
    if (!rt::truthy(&v_reply) && rt::truthy(&v_limit)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_reply) {
        v_card = crate::knowledge::shopping::the_card_after_a_present(&[V::None, v_memory.clone(), v_text.clone()])?;
        if (rt::truthy(&v_card) && rt::truthy(&crate::knowledge::shopping::a_present_was_answered(&[v_memory.clone()])?)) {
            v_reply = v_card.clone();
        }
    }
    if !rt::truthy(&v_reply) {
        v_reply = self::_the_one_to_pick(&[v_text.clone(), v_memory.clone()])?;
    }
    let _ = self::_keep_the_answer(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    return Ok(crate::memory::healing::vetted(&[v_text.clone(), v_memory.clone(), v_reply.clone(), rt::g(n::G__first_step)])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The last question asked again with the place this line says, answered; or "".
///
/// "any ideas for a cheap day out with kids" is answered with the free ones, and "near leeds" is
/// then the same question with a place on it: the knowledge base holds the day trips from Leeds,
/// and main answered the place with "I'm listening - say more if it helps", or with the free ones
/// again ("Near leeds - same answer: ..."). So the question is put back together and answered, and
/// kept only when that answer is new: a hedge, the answer already on screen, or the very line the
/// person's place was answered with, is nothing to hand the turn to.
pub fn _the_question_with_the_place_on_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_question = V::Undef;
    let mut v_said = V::Undef;
    let mut v_placed = V::Undef;
    let mut v_other = V::Undef;
    let mut v_flat_placed = V::Undef;
    let mut v_flat_other = V::Undef;
    v_question = crate::memory::whereabout::the_question_with_the_place(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_question) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_said = rt::str(&{ let o1216 = rt::get(&{ let o1218 = rt::get(&v_memory, rt::k(K + 82 /* last_answer */))?; if rt::truthy(&o1218) { o1218 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* reply */))?; if rt::truthy(&o1216) { o1216 } else { rt::k(K + 0 /*  */).clone() } });
    v_placed = crate::compose::with_name(&[self::_the_dish_by_name(&[self::_answer(&[v_question.clone(), self::_of_its_own(&[v_memory.clone()])?])?, v_memory.clone()])?, v_memory.clone()])?;
    if (!rt::truthy(&v_placed) || rt::contains(&rt::g(crate::compose::fallback::n::G_UNKNOWN), &v_placed)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l1220: for x1219 in rt::iter(&V::tuple(vec![v_said.clone(), v_reply.clone()]))? {
        v_other = x1219;
        if (rt::truthy(&v_other) && rt::eq(&rt::strip(&v_placed)?, &rt::strip(&rt::str(&v_other))?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_flat_placed = self::_flat(&[v_placed.clone()])?;
    'l1222: for x1221 in rt::iter(&V::tuple(vec![v_said.clone(), v_reply.clone()]))? {
        v_other = x1221;
        v_flat_other = self::_flat(&[rt::str(&{ let o1223 = v_other.clone(); if rt::truthy(&o1223) { o1223 } else { rt::k(K + 0 /*  */).clone() } })])?;
        if (rt::truthy(&v_flat_other) && rt::contains(&v_flat_placed, &v_flat_other)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if (rt::truthy(&v_flat_other) && rt::contains(&v_flat_placed, &rt::slice(&v_flat_other, &V::None, &V::Int(60), &V::None)?)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(v_placed.clone());
}
static SIG__the_question_with_the_place_on_it: rt::Sig = rt::Sig { name: "_the_question_with_the_place_on_it", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

/// The store with the last turn's reading taken out, so a question is answered on its words.
pub fn _of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_own = V::Undef;
    let mut v_key = V::Undef;
    v_own = if rt::isa(&v_memory, &[B::dict]) { rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])? } else { V::dict(rt::Dict::default()) };
    'l1226: for x1225 in rt::iter(&rt::g(n::G__TURN_ONLY))? {
        v_key = x1225;
        let _ = rt::method(&v_own, "pop", &[v_key.clone(), V::None], &[])?;
    }
    return Ok(v_own.clone());
}
static SIG__of_its_own: rt::Sig = rt::Sig { name: "_of_its_own", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Keep the answer this module gives, so the next line can be about it.
///
/// Every reader inside this module that answers from an entry records the turn itself, because
/// it knows the words the entry was keyed on. The readers that answer from something else - the
/// pantry table naming a dish from two foods in the line, a pick between the things the bot
/// offered - gave no record at all, so "how long does that take" a turn later had nothing to
/// read: "what can i do with mince and a tin of tomatoes" then "ok thanks" then "how long does
/// that take" got the search hedge, while the same ask straight after the answer got "Simmer
/// for at least 30 minutes". An answer is an answer whichever reader gave it, so the line's own
/// words are kept with it, and a record an entry already made this turn is left as it is: it
/// knows more about what the answer is about than the line does.
pub fn _keep_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_here = V::Undef;
    let mut v_kept = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    v_here = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
    v_kept = rt::get(&v_memory, rt::k(K + 82 /* last_answer */))?;
    if (rt::isa(&v_kept, &[B::dict]) && rt::eq(&rt::get(&v_kept, rt::k(K + 85 /* turn */))?, &v_here) && rt::truthy(&rt::get(&v_kept, rt::k(K + 6 /* reply */))?)) {
        return Ok(V::None);
    }
    let _ = self::_remember_answer(&[v_memory.clone(), V::None, v_reply.clone(), crate::memory::topics::keywords(&[v_text.clone()])?])?;
    Ok(V::None)
}
static SIG__keep_the_answer: rt::Sig = rt::Sig { name: "_keep_the_answer", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// `reply` cut to the sentence naming this line's own word, when the paragraph was said before.
///
/// Only a paragraph the bot has already given word for word in this chat is cut: everywhere else
/// the entry's own wording is the answer, and the readers above have already narrowed it where
/// the line asked for a part. The word has to be one the person has not used before this turn
/// ("primer" in "do i need a primer", not "paint" again), so a line that only says the subject
/// once more keeps the whole paragraph.
pub fn _the_sentence_it_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_named = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_cut = V::Undef;
    v_mine = self::_flat(&[v_reply.clone()])?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(v_reply.clone());
    }
    v_said_before = V::Bool({ let mut r1227 = false;
    'g1227: for x1228 in rt::iter(&{ let o1229 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1229) { o1229 } else { V::list(vec![]) } })? {
    let v_turn = x1228;
    if (rt::isa(&v_turn, &[B::dict]) && rt::eq(&self::_flat(&[rt::get(&v_turn, rt::k(K + 2 /* bot */))?])?, &v_mine)) { r1227 = true; break 'g1227; }
    }
r1227 });
    if !rt::truthy(&v_said_before) {
        return Ok(v_reply.clone());
    }
    v_named = rt::sub(&rt::b(B::set, &[crate::memory::topics::keywords(&[v_text.clone()])?], &[])?, &self::_said_before_now(&[v_text.clone(), v_memory.clone()])?)?;
    let z1230 = rt::b(B::set, &[crate::memory::narrow::words_of(&[v_reply.clone()])?], &[])?;
    rt::iand(&mut v_named, &z1230)?;
    if !rt::truthy(&v_named) {
        return Ok(v_reply.clone());
    }
    v_parts = V::list({ let mut l1231: Vec<V> = Vec::new();
    for x1232 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_reply))?], &[])?)? {
    let v_sentence = x1232;
    if !(rt::truthy(&rt::strip(&v_sentence)?) && rt::meets(&v_named, &rt::b(B::set, &[crate::memory::narrow::words_of(&[v_sentence.clone()])?], &[])?)?) { continue; }
    l1231.push(rt::strip(&v_sentence)?);
    }
l1231 });
    if !rt::truthy(&v_parts) {
        return Ok(v_reply.clone());
    }
    v_cut = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?], &[])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_cut)?)?), &V::Int(4))? || rt::ge(&V::int(rt::len(&v_cut)?), &V::int(rt::len(&rt::strip(&rt::str(&v_reply))?)?))?) {
        return Ok(v_reply.clone());
    }
    return Ok(v_cut.clone());
}
static SIG__the_sentence_it_names: rt::Sig = rt::Sig { name: "_the_sentence_it_names", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The answer with the food they do not eat taken out of it, or "" when it cannot be.
///
/// Every row in the knowledge base is written for everyone, and a row that fits the words can
/// still name the food the person has just ruled out: "im vegetarian" then "what can i do with a
/// swede" was "mashed with butter, alongside sausages", and "im vegan" then "what can i do with
/// spinach" was "a hot pan, a knob of butter". The choosing inside the kitchen reads the diet,
/// and the rows themselves do not, so the reply is read here against what the store knows the
/// person eats. A word with an everyday swap is swapped ("softened in butter" is "softened in
/// oil"), a row with a meat-free version of itself is served as that version, and a reply that
/// still names the food they said no to is handed back as no answer at all: the row below it, or
/// another module, may have one they can eat, and a shrug is a bad answer but the food they
/// refused is a worse one.
pub fn _fitted_to_what_they_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_avoided = V::Undef;
    let mut v_fitted = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_avoided = crate::knowledge::cooking::avoids(&[v_memory.clone(), V::None])?;
    v_reply = crate::knowledge::meat_in_a_card::swapped_out(&[v_reply.clone(), v_text.clone(), v_avoided.clone()])?;
    v_fitted = crate::knowledge::cooking::fits_the_diet(&[v_reply.clone(), v_avoided.clone(), v_text.clone()])?;
    if rt::is_none(&v_fitted) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_fitted = crate::knowledge::cooking::fitted_for_the_one_talked_about(&[v_fitted.clone(), crate::knowledge::cooking::avoids_for_the_one_talked_about(&[v_memory.clone()])?, v_text.clone()])?;
    if rt::is_none(&v_fitted) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_fitted.clone());
}
static SIG__fitted_to_what_they_eat: rt::Sig = rt::Sig { name: "_fitted_to_what_they_eat", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// A reply that points at the dish ("that one") says the dish's name instead.
///
/// "and i dont have any cheese" after a frittata was answered "Leave the cheese out of that one
/// and it still works.", where "that one" names nothing a person can see: the dish was the
/// subject of the answer before, and it is the one thing the sentence they now have to act on
/// has to say. The plan on the table knows which dish it was, so the name goes in where the
/// pointing word was.
pub fn _the_dish_by_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_dishes = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_screen = V::Undef;
    if (!rt::isa(&v_answer, &[B::str]) || !rt::contains(&rt::lower(&v_answer)?, rt::k(K + 249 /*  that one */))?) {
        return Ok(v_answer.clone());
    }
    v_plan = { let o1234 = crate::knowledge::cooking_more::plan_recent(&[v_memory.clone()])?; if rt::truthy(&o1234) { o1234 } else { V::dict(rt::Dict::default()) } };
    v_offered = V::list({ let mut l1235: Vec<V> = Vec::new();
    for x1236 in rt::iter(&{ let o1237 = rt::get(&v_plan, rt::k(K + 250 /* offered */))?; if rt::truthy(&o1237) { o1237 } else { rt::k(K + 8).clone() } })? {
    let v_name = x1236;
    if !rt::truthy(&v_name) { continue; }
    l1235.push(v_name.clone());
    }
l1235 });
    if !rt::truthy(&v_offered) {
        return Ok(v_answer.clone());
    }
    v_dishes = { let mut d1238 = rt::Dict::default();
    for x1239 in rt::iter(&rt::g(crate::knowledge::cooking::n::G_DISHES))? {
    let v_dish = x1239;
    let (a1238, b1238) = (rt::index(&v_dish, rt::k(K + 84 /* id */))?, v_dish.clone());
    rt::dict_put(&mut d1238, a1238, b1238)?;
    }
V::dict(d1238) };
    v_said = rt::method(&rt::g(n::G__DISH_NAME_IN_TEXT), "match", &[rt::str(&{ let o1240 = rt::get(&{ let o1242 = rt::get(&v_dishes, &rt::index(&v_offered, &V::Int(-1))?)?; if rt::truthy(&o1242) { o1242 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* text */))?; if rt::truthy(&o1240) { o1240 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    v_name = rt::k(K + 0 /*  */).clone();
    if (rt::truthy(&v_said) && rt::le(&V::int(rt::len(&rt::split(&rt::method(&v_said, "group", &[V::Int(1)], &[])?)?)?), &V::Int(5))?) {
        v_name = rt::lower(&rt::method(&v_said, "group", &[V::Int(1)], &[])?)?;
    }
    if !rt::truthy(&v_name) {
        v_shown = self::_last_answer(&[v_memory.clone()])?;
        v_shown = if rt::isa(&v_shown, &[B::dict]) { rt::get(&v_shown, rt::k(K + 6 /* reply */))? } else { v_shown.clone() };
        v_screen = rt::method(&rt::g(n::G__DISH_NAME_IN_TEXT), "match", &[rt::str(&{ let o1243 = v_shown.clone(); if rt::truthy(&o1243) { o1243 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        if (rt::truthy(&v_screen) && rt::le(&V::int(rt::len(&rt::split(&rt::method(&v_screen, "group", &[V::Int(1)], &[])?)?)?), &V::Int(5))?) {
            v_name = rt::lower(&rt::method(&v_screen, "group", &[V::Int(1)], &[])?)?;
        }
    }
    if !rt::truthy(&v_name) {
        return Ok(v_answer.clone());
    }
    return Ok(rt::b(B::re_sub, &[rt::k(K + 251 /* \\bthat one\\b */).clone(), rt::add(rt::k(K + 49 /* the  */), &v_name)?, v_answer.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?);
}
static SIG__the_dish_by_name: rt::Sig = rt::Sig { name: "_the_dish_by_name", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this answer says what the answer just given said, lead-in aside.
///
/// The lead-ins are stripped first ("Same answer, and it covers this: ..."), and the two are
/// compared by their openings, because the second telling is the first telling shortened rather
/// than repeated word for word.
pub fn _the_same_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_was = V::Undef;
    let mut v_now = V::Undef;
    v_was = self::_flat(&[{ let o1244 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1244) { o1244 } else { rt::k(K + 0 /*  */).clone() } }])?;
    v_now = self::_flat(&[self::_without_lead_in(&[v_answer.clone()])?])?;
    if (!rt::truthy(&v_was) || !rt::truthy(&v_now)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o1245 = rt::method(&v_now, "startswith", &[rt::slice(&v_was, &V::None, &V::Int(60), &V::None)?], &[])?; if rt::truthy(&o1245) { o1245 } else { rt::method(&v_was, "startswith", &[rt::slice(&v_now, &V::None, &V::Int(60), &V::None)?], &[])? } });
}
static SIG__the_same_answer_again: rt::Sig = rt::Sig { name: "_the_same_answer_again", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer the thing we are on gives this length ask, when it holds the time asked for.
///
/// "how long will it take, start to finish?" after "im making a birthday cake" and "he is
/// allergic to nuts": the answer just given is the cake's allergy variant and holds no time, so
/// the honest line said the steps are not a length - but the cake the chat is on has its
/// timings, and the ask read against it ("... cake") reaches them. The honest line is for a
/// length ask that no entry answers, not for one whose subject is a turn back.
pub fn _the_figure_the_thing_we_are_on_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_wider = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_wider = crate::memory::topics::followup_reading(&[v_understood.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_wider, &[B::dict]) || rt::is(&v_wider, &v_understood)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::eq(&self::_flat(&[rt::str(&{ let o1247 = rt::get(&v_wider, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1247) { o1247 } else { rt::k(K + 0 /*  */).clone() } })])?, &self::_flat(&[rt::str(&{ let o1246 = rt::get(&v_understood, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1246) { o1246 } else { rt::k(K + 0 /*  */).clone() } })])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w1248 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_wider = v_wider.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    Ok(crate::knowledge::lookup::find(&[v_wider.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_wider.clone()])?;
    let u1248 = rt::unpack(&w1248, 2)?;
    v_item = u1248[0].clone();
    v_reply = u1248[1].clone();
    v_reply = rt::strip(&rt::str(&{ let o1249 = v_reply.clone(); if rt::truthy(&o1249) { o1249 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::is_none(&v_item) || !rt::truthy(&v_reply)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(if rt::truthy(&self::_figure_missing(&[v_reply.clone(), v_text.clone()])?) { rt::k(K + 0 /*  */).clone() } else { v_reply.clone() });
}
static SIG__the_figure_the_thing_we_are_on_holds: rt::Sig = rt::Sig { name: "_the_figure_the_thing_we_are_on_holds", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest line for a length ask about an answer that holds no time.
///
/// "How long will that take" after the steps for a blocked sink shares no word with the steps, so
/// there is no sentence of the answer to quote: the lookup reaches nothing, and the whole
/// paragraph came back behind "Same as before". The arbiter passes an echo over as soon as
/// another module has anything fresh to say, and a search is fresher, so the person was told
/// "I'd rather not guess" about the job in front of them. A friend says the answer holds no time
/// and names the first step, so that line is built here, before the repeat is framed.
pub fn _a_length_ask_with_no_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_earlier = V::Undef;
    let mut v_last = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_honest = V::Undef;
    if (!rt::truthy(&self::_asks_only_the_length(&[v_text.clone()])?) || !rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
        return Ok(V::None);
    }
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    v_last = rt::str(&{ let o1250 = rt::get(&{ let o1252 = v_earlier.clone(); if rt::truthy(&o1252) { o1252 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* reply */))?; if rt::truthy(&o1250) { o1250 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_last)?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_answer) {
        v_opening = rt::slice(&self::_flat(&[v_last.clone()])?, &V::None, &V::Int(60), &V::None)?;
        if (!rt::truthy(&v_opening) || !rt::contains(&self::_flat(&[v_answer.clone()])?, &v_opening)?) {
            return Ok(V::None);
        }
    }
    v_honest = self::_figure_missing(&[v_last.clone(), v_text.clone()])?;
    if (!rt::truthy(&v_honest) || rt::eq(&self::_flat(&[v_honest.clone()])?, &self::_flat(&[v_answer.clone()])?)) {
        return Ok(V::None);
    }
    return Ok({ let o1253 = self::_the_figure_the_thing_we_are_on_holds(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1253) { o1253 } else { v_honest.clone() } });
}
static SIG__a_length_ask_with_no_figure: rt::Sig = rt::Sig { name: "_a_length_ask_with_no_figure", params: &["text", "memory", "answer"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks which of a city card's places comes first.
///
/// The city rows know their own list of places, so the card they wrote answers it; imported here
/// rather than at the top because this is the only place in this module that reads them.
pub fn _a_city_card_asks_which_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::knowledge::ID, "travel")?;
    return Ok({ let o1254 = crate::knowledge::travel::asks_which_one_first(&[v_text.clone()])?; if !rt::truthy(&o1254) { o1254 } else { crate::knowledge::travel::a_city_card_is_in_front(&[self::_the_answer_in_front(&[v_memory.clone()])?])? } });
}
static SIG__a_city_card_asks_which_first: rt::Sig = rt::Sig { name: "_a_city_card_asks_which_first", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply just given by the knowledge base, for a line asking which part of it to do.
///
/// Only a knowledge answer of the turn just before: a greeting, a hedge or a line of another
/// module has no steps in it, and reaching further back would hand over the wrong answer.
pub fn _the_answer_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    if !rt::eq_str(&rt::get(&v_said, rt::k(K + 16 /* module */))?, "answers") {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o1256 = rt::get(&v_said, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1256) { o1256 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_answer_in_front: rt::Sig = rt::Sig { name: "_the_answer_in_front", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to "how long before the day should we order it", or None.
///
/// Read before the lookup: the thing named in the line has a length entry of its own (a cake
/// keeps four days, parking is a price), and that entry answers a question about the thing
/// rather than about the job to do before the date.
pub fn _a_lead_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_act = V::Undef;
    let mut v_words = V::Undef;
    let mut v_needles = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_LEAD_ASK), "search", &[rt::lower(&v_text)?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_act = rt::join(rt::k(K + 4 /*   */), { let mut l1257: Vec<V> = Vec::new();
    for x1258 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_part = x1258;
    if !rt::truthy(&v_part) { continue; }
    l1257.push(v_part.clone());
    }
l1257 })?;
    if !rt::truthy(&rt::method(&rt::g(n::G_LEAD_VERB), "search", &[v_act.clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = V::set({ let mut t1259 = rt::Set::default();
    for x1260 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_text)?], &[])?)? {
    let v_word = x1260;
    let y1259 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    rt::set_put(&mut t1259, y1259)?;
    }
t1259 });
    'l1262: for x1261 in rt::iter(&rt::g(n::G_LEAD_ROWS))? {
        let w1263 = x1261;
        let u1263 = rt::unpack(&w1263, 2)?;
        v_needles = u1263[0].clone();
        v_answer = u1263[1].clone();
        if { let mut r1264 = false;
        'g1264: for x1265 in rt::iter(&v_needles)? {
        let v_needle = x1265;
        if rt::contains(&v_words, &rt::method(&v_needle, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? { r1264 = true; break 'g1264; }
        }
r1264 } {
            return Ok(v_answer.clone());
        }
    }
    return Ok(rt::g(n::G_LEAD_ANY));
}
static SIG__a_lead_time: rt::Sig = rt::Sig { name: "_a_lead_time", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line reports that the trouble has passed, so the advice would be stale.
///
/// "the pain has gone", "my knee has healed", "im over the flu now" and "its stopped now" are
/// reports on the answer above, not a second ask for it. `reads_as_recovery` reads the ones said
/// about the speaker, and `reads_as_settled` the ones said about a thing or a body - that one
/// needs a worry on the table, so "its stopped now" about a noise the car was making keeps its
/// own answer and does not become a medical relief.
pub fn _the_thing_has_got_better(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_got_better = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1266 = v_text.clone(); if rt::truthy(&o1266) { o1266 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 55 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_got_better = { let o1270 = crate::compose::goodnews::reads_as_recovery(&[v_clean.clone()])?; if rt::truthy(&o1270) { o1270 } else { { let o1269 = crate::compose::goodnews::reads_as_settled(&[v_clean.clone()])?; if !rt::truthy(&o1269) { o1269 } else { crate::compose::goodnews::worry_on_the_table(&[{ let o1268 = v_memory.clone(); if rt::truthy(&o1268) { o1268 } else { V::dict(rt::Dict::default()) } }, V::Int(4)])? } } } };
    return Ok({ let o1271 = V::Bool(rt::truthy(&v_got_better)); if !rt::truthy(&o1271) { o1271 } else { crate::compose::goodnews::the_news_is_the_whole_of_it(&[v_clean.clone()])? } });
}
static SIG__the_thing_has_got_better: rt::Sig = rt::Sig { name: "_the_thing_has_got_better", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of an answer on the screen that cover the case this line names, or "".
///
/// "how long do i boil an egg" gives 6 minutes for a runny yolk, 7 for jammy and 9 to 10 for hard
/// boiled, and "i want it soft" gives the soft one alone - so "and for a hard one" names a case
/// that is no longer in the last answer, and the bot answered it with a nod. A friend reads back
/// to the answer that covered it. `bot/memory/narrow.py` cuts the clause a line asks for out of a
/// paragraph, and it cuts "9 to 10 for hard boiled" out of that answer, so the case is read from
/// the answers still on the screen, newest first, and only from an answer of the knowledge base.
///
/// The part has to name what the line names - the word of the case itself - so that a figure out
/// of another answer cannot be handed over for a case nobody covered. Nothing is read when the
/// line is longer than a pointer ("and what about the soft boiled ones in the morning"), which is
/// a line with a question of its own.
pub fn _a_case_of_the_answer_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_after_a_case = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_part = V::Undef;
    let mut v_uncut = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o1272 = v_text.clone(); if rt::truthy(&o1272) { o1272 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(8))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_CASE_ASK), "match", &[rt::lower(&v_line)?], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_wanted = V::set({ let mut t1273 = rt::Set::default();
    for x1274 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_line)?], &[])?)? {
    let v_word = x1274;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_A_CASE_STOP), &v_word)?) { continue; }
    let y1273 = v_word.clone();
    rt::set_put(&mut t1273, y1273)?;
    }
t1273 });
    if !rt::truthy(&v_wanted) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_answers = V::list({ let mut l1275: Vec<V> = Vec::new();
    for x1276 in rt::iter(&rt::b(B::reversed, &[{ let o1277 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1277) { o1277 } else { rt::k(K + 8).clone() } }], &[])?)? {
    let v_turn = x1276;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 2 /* bot */))?) && rt::eq_str(&rt::get(&v_turn, rt::k(K + 16 /* module */))?, "answers")) { continue; }
    l1275.push(rt::str(&rt::get(&v_turn, rt::k(K + 2 /* bot */))?));
    }
l1275 });
    v_after_a_case = V::Bool((rt::truthy(&v_answers) && rt::le(&V::int(rt::len(&rt::split(&rt::index(&v_answers, &V::Int(0))?)?)?), &V::Int(12))?));
    'l1279: for x1278 in rt::iter(&rt::slice(&v_answers, &V::None, &V::Int(3), &V::None)?)? {
        v_answer = x1278;
        let r1280: Result<(), rt::Exc> = 't1280: {
            v_part = rt::tr!('t1280, crate::memory::narrow::narrow(&[v_answer.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)]));
            Ok(())
        };
        if let Err(e1280) = r1280 {
            {
                v_part = rt::k(K + 0 /*  */).clone();
            }
        }
        if (!rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
            v_part = rt::k(K + 0 /*  */).clone();
        }
        v_uncut = V::Bool((!rt::truthy(&v_part) || rt::eq(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_part)?)?], &[])?, &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&v_answer)?)?)?], &[])?)));
        if rt::truthy(&v_uncut) {
            v_part = if rt::le(&V::int(rt::len(&rt::split(&v_answer)?)?), &V::Int(30))? { rt::strip(&v_answer)? } else { rt::k(K + 0 /*  */).clone() };
        }
        if !rt::truthy(&v_part) {
            continue 'l1279;
        }
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), v_part.clone()], &[])?) {
            continue 'l1279;
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_part)?)?), &if rt::truthy(&v_after_a_case) { V::Int(30) } else { V::Int(14) })? {
            continue 'l1279;
        }
        if (rt::truthy(&v_after_a_case) && rt::gt(&V::int(rt::len(&V::list({ let mut l1281: Vec<V> = Vec::new();
        for x1282 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_part)?], &[])?)? {
        let v_s = x1282;
        if !rt::truthy(&rt::strip(&v_s)?) { continue; }
        l1281.push(v_s.clone());
        }
l1281 }))?), &V::Int(1))?) {
            continue 'l1279;
        }
        v_said = V::set({ let mut t1283 = rt::Set::default();
        for x1284 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_part)?], &[])?)? {
        let v_word = x1284;
        let y1283 = rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
        rt::set_put(&mut t1283, y1283)?;
        }
t1283 });
        if !{ let mut r1285 = false;
        'g1285: for x1286 in rt::iter(&v_wanted)? {
        let v_word = x1286;
        if rt::contains(&v_said, &rt::method(&v_word, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?)? { r1285 = true; break 'g1285; }
        }
r1285 } {
            continue 'l1279;
        }
        v_part = rt::strip(&v_part)?;
        if !rt::contains(rt::k(K + 13 /* .!? */), &rt::slice(&v_part, &V::Int(-1), &V::None, &V::None)?)? {
            let z1287 = rt::k(K + 14 /* . */).clone();
            rt::iadd(&mut v_part, &z1287)?;
        }
        return Ok(rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_case_of_the_answer_in_hand: rt::Sig = rt::Sig { name: "_a_case_of_the_answer_in_hand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The knowledge base's reply, or the answer last given when the line is that line again.
pub fn _answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_written = V::Undef;
    let mut v_said = V::Undef;
    let mut v_the_moan = V::Undef;
    let mut v_led = V::Undef;
    let mut v_own = V::Undef;
    let mut v_own_answers_the_length = V::Undef;
    let mut v_own_said = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_written_reply = V::Undef;
    let mut v_short = V::Undef;
    let mut v_agreed = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_back_to = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_step = V::Undef;
    let mut v_case = V::Undef;
    let mut v_again = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_again_told = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_day = V::Undef;
    let mut v_part_owned = V::Undef;
    let mut v_animal_line = V::Undef;
    let mut v_animal_answer = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_honest = V::Undef;
    let mut v_measure = V::Undef;
    let mut v_said_about_it = V::Undef;
    let mut v_short_of_it = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_part = V::Undef;
    let mut v_carried_on = V::Undef;
    let mut v_told = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_from_a_taste = V::Undef;
    let mut v_in_hand = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_practice = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_person = V::Undef;
    let mut v_said_on_the_table = V::Undef;
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&v_memory)) {
        let _ = rt::import_from(crate::memory::when::ID, "asks_what_today_is")?;
        if rt::truthy(&crate::memory::when::asks_what_today_is(&[v_text.clone()])?) {
            return Ok(self::_answer(&[v_text.clone(), V::dict(rt::Dict::default())])?);
        }
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&crate::memory::stuck::pool(&[v_text.clone(), v_memory.clone()])?) && !rt::truthy(&crate::memory::repeat::answer_for(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PLEA_FOR_TIPS), "match", &[rt::lower(&rt::strip(&rt::str(&{ let o1289 = v_text.clone(); if rt::truthy(&o1289) { o1289 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 163 /* intent */))?, "farewell")) {
        return Ok(V::None);
    }
    if rt::isa(&v_understood, &[B::dict]) {
        v_written = crate::memory::named::the_best_time_to_do_it(&[v_text.clone(), v_understood.clone(), v_memory.clone()])?;
        if rt::truthy(&v_written) {
            v_said = self::_ask_a_rewritten_line(&[v_written.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_said) && !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_said.clone()])?, v_memory.clone(), V::Int(3)])?)) {
                return Ok(v_said.clone());
            }
        }
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&self::_the_thing_has_got_better(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        v_the_moan = self::_the_ask_behind_a_moan(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_the_moan) {
            return Ok(v_the_moan.clone());
        }
    }
    v_led = self::_a_lead_time(&[v_text.clone()])?;
    if rt::truthy(&v_led) {
        return Ok(v_led.clone());
    }
    if rt::isa(&v_memory, &[B::dict]) {
        v_own = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_text.clone(), V::None])?, V::None, V::None, V::Bool(false)])?;
        v_own_answers_the_length = V::Bool(false);
        if !rt::is_none(&v_own) {
            v_own_said = self::_payload(&[v_own.clone(), v_memory.clone(), crate::understanding::understand(&[v_text.clone(), V::None])?])?;
            v_own_answers_the_length = V::Bool((rt::truthy(&self::_answers_a_length(&[v_own.clone(), v_own_said.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G__A_DURATION), "search", &[rt::str(&{ let o1290 = v_own_said.clone(); if rt::truthy(&o1290) { o1290 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
        }
        'l1292: for x1291 in rt::iter(&crate::memory::doing_it::written_out(&[v_text.clone(), v_memory.clone()])?)? {
            v_written = x1291;
            if rt::truthy(&v_own_answers_the_length) {
                break 'l1292;
            }
            v_reading = crate::understanding::understand(&[v_written.clone(), V::None])?;
            v_reached = crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)])?;
            if rt::is_none(&v_reached) {
                continue 'l1292;
            }
            if (!rt::is_none(&v_own) && rt::is(&v_reached, &v_own)) {
                continue 'l1292;
            }
            v_written_reply = self::_payload(&[v_reached.clone(), v_memory.clone(), v_reading.clone()])?;
            if !rt::truthy(&self::_answers_a_length(&[v_reached.clone(), v_written_reply.clone()])?) {
                continue 'l1292;
            }
            if rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_written_reply.clone()])?, v_memory.clone(), V::Int(3)])?) {
                v_short = crate::memory::narrow::narrow(&[v_written_reply.clone(), v_text.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
                if (rt::truthy(&v_short) && !rt::truthy(&self::_said_before(&[v_short.clone(), v_memory.clone(), V::Int(3)])?)) {
                    return Ok(v_short.clone());
                }
                continue 'l1292;
            }
            return Ok(v_written_reply.clone());
        }
    }
    if rt::truthy(&crate::memory::hope::reading(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&crate::memory::prefer::served_already(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_agreed = crate::memory::repeat::agreement_with_the_answer(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_agreed) {
        return Ok(v_agreed.clone());
    }
    if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_BARE_SAY_NO), "search", &[v_text.clone()], &[])?)) {
        return Ok({ let o1293 = self::_the_line_again(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1293) { o1293 } else { rt::g(crate::knowledge::work::n::G_SAY_NO_POLITELY) } });
    }
    v_shorter = if rt::isa(&v_memory, &[B::dict]) { crate::memory::repeat::shorter_for(&[v_text.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_shorter) {
        return Ok(v_shorter.clone());
    }
    v_dated = if rt::isa(&v_memory, &[B::dict]) { crate::memory::deadline::follow_up(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_dated) {
        v_answer = self::_ask_a_rewritten_line(&[v_dated.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_answer) && rt::truthy(&self::_the_same_answer_again(&[v_answer.clone(), v_memory.clone()])?)) {
            v_answer = V::None;
        }
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    v_animal = if rt::isa(&v_memory, &[B::dict]) { crate::memory::topics::the_animal_the_subject_is(&[v_understood.clone(), v_memory.clone()])? } else { V::None };
    v_back_to = if rt::isa(&v_memory, &[B::dict]) { crate::memory::topics::the_thing_asked_again(&[v_memory.clone(), v_text.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_back_to) {
        v_thing = crate::memory::topics::the_thing_went_back_to(&[v_memory.clone()])?;
        v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_back_to.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
        if (!rt::is_none(&v_reached) && { let mut r1294 = false;
        'g1294: for x1295 in rt::iter(&rt::split(&v_thing)?)? {
        let v_word = x1295;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
        if rt::truthy(&self::_the_entry_names(&[v_reached.clone(), v_word.clone()])?) { r1294 = true; break 'g1294; }
        }
r1294 }) {
            v_answer = self::_ask_a_rewritten_line(&[v_back_to.clone(), v_memory.clone()])?;
            if rt::truthy(&v_answer) {
                return Ok({ let o1296 = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1296) { o1296 } else { v_answer.clone() } });
            }
        }
    }
    if (rt::truthy(&crate::memory::repeat::asks_which_part(&[v_text.clone()])?) && !rt::truthy(&self::_a_city_card_asks_which_first(&[v_text.clone(), v_memory.clone()])?)) {
        v_step = crate::memory::repeat::the_move(&[v_text.clone(), self::_the_answer_in_front(&[v_memory.clone()])?, v_memory.clone()])?;
        if rt::truthy(&v_step) {
            return Ok(v_step.clone());
        }
    }
    v_case = if rt::isa(&v_memory, &[B::dict]) { self::_a_case_of_the_answer_in_hand(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_case) {
        return Ok(v_case.clone());
    }
    if rt::truthy(&crate::memory::limit::reads_the_answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TAKEN_BACK_OPENER), "match", &[rt::str(&{ let o1297 = v_text.clone(); if rt::truthy(&o1297) { o1297 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && !rt::contains(&rt::str(&{ let o1298 = v_text.clone(); if rt::truthy(&o1298) { o1298 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 55 /* ? */))? && rt::le(&V::int(rt::len(&rt::split(&rt::str(&{ let o1299 = v_text.clone(); if rt::truthy(&o1299) { o1299 } else { rt::k(K + 0 /*  */).clone() } }))?)?), &V::Int(5))?) {
        return Ok(V::None);
    }
    v_back_to = if rt::isa(&v_memory, &[B::dict]) { crate::memory::returns::a_return_to_the_topic(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_back_to) {
        v_answer = self::_ask_a_rewritten_line(&[v_back_to.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            if rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?) {
                return Ok(crate::memory::returns::as_the_same_answer(&[v_answer.clone(), v_text.clone(), self::_repeat_short(&[v_answer.clone(), v_back_to.clone(), V::None])?])?);
            }
            return Ok(v_answer.clone());
        }
    }
    v_again = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::a_measure_asked_again(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_again) {
        v_answer = self::_ask_a_line_of_its_own(&[v_again.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_answer) && !rt::truthy(&self::_the_same_answer_again(&[v_answer.clone(), v_memory.clone()])?)) {
            return Ok(v_answer.clone());
        }
    }
    v_trip = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::a_part_of_the_trip(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_trip) {
        v_answer = self::_ask_a_rewritten_line(&[v_trip.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            if !rt::truthy(&rt::method(&rt::g(n::G__A_YES_NO_ASK), "match", &[rt::strip(&rt::str(&{ let o1300 = v_text.clone(); if rt::truthy(&o1300) { o1300 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
                v_again_told = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?;
                if rt::truthy(&v_again_told) {
                    return Ok(v_again_told.clone());
                }
            }
            if !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?) {
                return Ok(v_answer.clone());
            }
        }
    }
    v_moved = if rt::isa(&v_memory, &[B::dict]) { crate::memory::when::a_plan_moved_to_a_day(&[v_text.clone()])? } else { V::None };
    if rt::truthy(&v_moved) {
        v_answer = self::_ask_a_rewritten_line(&[rt::index(&v_moved, rt::k(K + 253 /* line */))?, v_memory.clone()])?;
        if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?)) {
            v_day = rt::index(&v_moved, rt::k(K + 254 /* day */))?;
            return Ok(rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_day, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_day, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 255 /*  works.  */))?, &v_answer)?);
        }
    }
    if rt::truthy(&crate::memory::tried::reads_as_a_step_done(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_part_owned = self::_the_part_of_the_thing_they_named(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_part_owned) {
        return Ok(v_part_owned.clone());
    }
    v_animal_line = crate::knowledge::pets::the_animal_follow_up_line(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_animal_line) {
        v_animal_answer = self::_ask_a_rewritten_line(&[v_animal_line.clone(), v_memory.clone()])?;
        if rt::truthy(&v_animal_answer) {
            return Ok(v_animal_answer.clone());
        }
    }
    v_answer = self::_respond(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_animal) && (!rt::truthy(&v_answer) || rt::truthy(&crate::memory::topics::answers_about_another_creature(&[v_answer.clone(), { let o1301 = rt::get(&v_animal, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1301) { o1301 } else { rt::k(K + 0 /*  */).clone() } }])?))) {
        v_filled = self::_ask_a_rewritten_line(&[{ let o1302 = rt::get(&v_animal, rt::k(K + 79 /* clean */))?; if rt::truthy(&o1302) { o1302 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone()])?;
        if (rt::truthy(&v_filled) && !rt::truthy(&self::_the_same_answer_again(&[v_filled.clone(), v_memory.clone()])?)) {
            v_answer = v_filled.clone();
        }
    }
    if rt::truthy(&self::_asks_only_the_length(&[v_text.clone()])?) {
        v_honest = self::_a_length_ask_with_no_figure(&[v_text.clone(), v_memory.clone(), { let o1303 = v_answer.clone(); if rt::truthy(&o1303) { o1303 } else { rt::k(K + 0 /*  */).clone() } }])?;
        if rt::truthy(&v_honest) {
            return Ok(v_honest.clone());
        }
    }
    v_measure = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::about_the_subject(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_measure) {
        v_said_about_it = self::_a_measure_about_the_subject(&[v_measure.clone(), v_text.clone(), v_memory.clone(), v_answer.clone()])?;
        if rt::truthy(&v_said_about_it) {
            return Ok(v_said_about_it.clone());
        }
    }
    if rt::truthy(&v_answer) {
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G__A_BARE_MEASURE), "fullmatch", &[v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), rt::str(&v_answer)], &[])?) && (rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 256 /* amount */))?, "search", &[v_answer.clone()], &[])?) || rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 151 /* money */))?, "search", &[v_answer.clone()], &[])?))) {
            return Ok(v_answer.clone());
        }
        v_said = if rt::eq(&self::_flat(&[v_answer.clone()])?, &self::_flat(&[crate::memory::last_bot(&[v_memory.clone()])?])?) { self::_answer_said(&[v_answer.clone(), v_memory.clone()])? } else { V::Int(0) };
        if rt::truthy(&v_said) {
            if rt::ge(&v_said, &V::Int(3))? {
                return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", self::_repeat_short(&[self::_without_lead_in(&[v_answer.clone()])?, v_text.clone(), v_memory.clone()])?)])?);
            }
            return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_said, &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[self::_without_lead_in(&[v_answer.clone()])?, v_text.clone(), v_memory.clone()])?)])?);
        }
        v_short_of_it = self::_short_form_of_the_last(&[v_answer.clone(), v_memory.clone()])?;
        v_fact = { let o1304 = V::Bool(rt::truthy(&v_short_of_it)); if !rt::truthy(&o1304) { o1304 } else { self::_a_fact_about_the_person(&[v_memory.clone()])? } };
        v_detail = rt::k(K + 0 /*  */).clone();
        if (rt::truthy(&v_short_of_it) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_HOW_IT_TURNED_OUT), "search", &[v_text.clone()], &[])?)) {
            v_detail = { let o1305 = self::_a_part_named_in_the_line(&[v_text.clone(), v_memory.clone(), v_short_of_it.clone()])?; if rt::truthy(&o1305) { o1305 } else { if rt::truthy(&v_fact) { rt::k(K + 0 /*  */).clone() } else { self::_the_detail_named(&[v_text.clone(), v_memory.clone(), V::Bool(false)])? } } };
        }
        if rt::truthy(&v_detail) {
            if rt::truthy(&self::_named_in(&[v_short_of_it.clone(), v_detail.clone()])?) {
                v_part = self::_the_part_in_the_answer(&[v_short_of_it.clone(), v_detail.clone()])?;
                if rt::truthy(&v_part) {
                    return Ok(v_part.clone());
                }
            }
            return Ok(rt::method(&rt::index(&rt::g(n::G_NOTHING_SEPARATE), &V::Int(0))?, "format", &[], &[("detail", v_detail.clone())])?);
        }
        if (rt::truthy(&v_fact) && rt::truthy(&self::_only_a_quality_name(&[v_text.clone(), v_memory.clone()])?)) {
            return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", self::_repeat_short(&[v_short_of_it.clone(), v_text.clone(), v_memory.clone()])?)])?);
        }
        if rt::truthy(&v_fact) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_short_of_it) && rt::truthy(&self::_their_own_state(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(v_answer.clone());
    }
    v_carried_on = if rt::isa(&v_memory, &[B::dict]) { crate::memory::more::reply_for(&[v_text.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_carried_on) {
        return Ok(v_carried_on.clone());
    }
    if (rt::truthy(&crate::memory::tried::might_be_a_report(&[v_text.clone()])?) && rt::truthy(&crate::memory::tried::pool_for(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    }
    if rt::eq_str(&rt::get(&{ let o1307 = v_understood.clone(); if rt::truthy(&o1307) { o1307 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 29 /* kind */))?, "statement") {
        v_told = self::_a_complaint_answered(&[v_text.clone(), v_understood.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_told) {
            return Ok(v_told.clone());
        }
    }
    v_carried = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::follow_up(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    v_from_a_taste = V::Bool(false);
    if !rt::truthy(&v_carried) {
        v_carried = if rt::isa(&v_memory, &[B::dict]) { crate::memory::prefer::follow_up(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
        v_from_a_taste = V::Bool(rt::truthy(&v_carried));
    }
    if rt::truthy(&v_carried) {
        v_answer = self::_ask_a_rewritten_line(&[v_carried.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_answer) && (rt::truthy(&self::_same_as_the_last_answer(&[v_answer.clone(), v_memory.clone()])?) || rt::truthy(&self::_the_same_answer_in_other_words(&[v_answer.clone(), v_memory.clone()])?))) {
            v_answer = V::None;
        }
        if (rt::truthy(&v_answer) && rt::truthy(&v_from_a_taste) && !rt::truthy(&crate::memory::prefer::about_the_medium(&[v_answer.clone(), v_memory.clone()])?)) {
            v_answer = V::None;
        }
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    if rt::isa(&v_memory, &[B::dict]) {
        'l1309: for x1308 in rt::iter(&crate::memory::named::reported_states(&[v_text.clone(), v_memory.clone()])?)? {
            v_in_hand = x1308;
            v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_in_hand.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
            if !rt::truthy(&self::_the_report_is_answered(&[v_text.clone(), v_reached.clone()])?) {
                continue 'l1309;
            }
            v_answer = self::_ask_a_rewritten_line(&[v_in_hand.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?)) {
                return Ok({ let o1310 = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1310) { o1310 } else { v_answer.clone() } });
            }
        }
    }
    if rt::isa(&v_memory, &[B::dict]) {
        'l1312: for x1311 in rt::iter(&crate::memory::named::stated_about_the_person(&[v_text.clone(), v_memory.clone()])?)? {
            v_stated = x1311;
            v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_stated.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
            if !rt::truthy(&self::_the_fact_is_what_is_answered(&[v_text.clone(), v_stated.clone(), v_reached.clone(), v_memory.clone()])?) {
                continue 'l1312;
            }
            v_answer = self::_ask_a_rewritten_line(&[v_stated.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_answer) && rt::truthy(&self::_most_of_it_said(&[v_answer.clone(), v_memory.clone(), V::Int(3), V::Int(40)])?)) {
                continue 'l1312;
            }
            if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?)) {
                return Ok({ let o1313 = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1313) { o1313 } else { v_answer.clone() } });
            }
        }
    }
    if rt::isa(&v_memory, &[B::dict]) {
        'l1315: for x1314 in rt::iter(&crate::memory::named::care_reports(&[v_text.clone(), v_memory.clone()])?)? {
            v_practice = x1314;
            v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_practice.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
            if !rt::truthy(&self::_the_practice_is_answered(&[v_practice.clone(), v_reached.clone()])?) {
                continue 'l1315;
            }
            v_answer = self::_ask_a_rewritten_line(&[v_practice.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?)) {
                return Ok({ let o1316 = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1316) { o1316 } else { v_answer.clone() } });
            }
        }
    }
    v_bare = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::about_it(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_bare) {
        v_answer = self::_ask_a_rewritten_line(&[v_bare.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            v_short = { let o1317 = self::_the_sentence_about(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1317) { o1317 } else { self::_the_sentence_about(&[v_bare.clone(), v_memory.clone()])? } };
            if (rt::truthy(&v_short) && !rt::eq(&self::_flat(&[v_short.clone()])?, &self::_flat(&[v_answer.clone()])?)) {
                return Ok(v_short.clone());
            }
            if !rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?) {
                return Ok({ let o1318 = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1318) { o1318 } else { v_answer.clone() } });
            }
        }
    }
    v_part = if rt::isa(&v_memory, &[B::dict]) { crate::memory::named::about_the_thing(&[v_text.clone(), v_memory.clone(), rt::default(crate::memory::named::n::G_about_the_thing, 2)])? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_part) && rt::truthy(&self::_the_part_is_what_answers(&[v_part.clone(), v_memory.clone()])?)) {
        v_answer = self::_ask_a_rewritten_line(&[v_part.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[v_answer.clone(), v_memory.clone(), V::Int(3)])?)) {
            return Ok(v_answer.clone());
        }
    }
    v_person = if rt::isa(&v_memory, &[B::dict]) { crate::memory::matters::about_them(&[v_text.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_person) {
        v_answer = self::_ask_a_rewritten_line(&[v_person.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_answer) && !rt::truthy(&self::_said_before(&[v_answer.clone(), v_memory.clone(), V::Int(3)])?)) {
            return Ok(v_answer.clone());
        }
    }
    v_said_on_the_table = self::_the_answer_on_the_table(&[v_understood.clone(), v_memory.clone()])?;
    if rt::truthy(&v_said_on_the_table) {
        return Ok(v_said_on_the_table.clone());
    }
    return Ok(self::_the_line_again(&[v_text.clone(), v_memory.clone()])?);
}
static SIG__answer: rt::Sig = rt::Sig { name: "_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer to a measure ask that points back, asked about the subject of the chat.
///
/// "how much would that cost" after "im thinking of getting a dog" is a question about the dog,
/// and the entry that answers it ("pet-cost") is only reached when the subject is in the line. The
/// line on its own, with nothing of its own to match, reaches the entry the topic's newest words
/// fit ("it would be for the kids" gave the child bus fares) or nothing at all, which is the
/// search hedge. Three things have to hold before it takes the turn:
///
/// - the entry the written-in line reaches names the subject, not only the asking;
/// - the entry the line on its own reaches does not name the subject (so nothing that answers
///   today moves);
/// - where the subject alone is not enough, the plan the chat is on goes in as well: "how long
///   should the speech be" names no occasion, and "my sister is getting married in june" does.
pub fn _a_measure_about_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_measure = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_alone = a[3].clone();
    let mut v_word = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_faulty = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_phrased = V::Undef;
    let mut v_asked_lines = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_told = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_last_said = V::Undef;
    let mut v_whole_amount = V::Undef;
    let mut v_again_said = V::Undef;
    if (rt::truthy(&v_alone) && rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 257 /* \\s*how (?:much|many)\\s*[?.!]* */).clone(), rt::str(&{ let o1319 = v_text.clone(); if rt::truthy(&o1319) { o1319 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?) && rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "amount") && rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 256 /* amount */))?, "search", &[rt::str(&v_alone)], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = crate::memory::named::subject_word(&[v_memory.clone()])?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&crate::memory::named::a_newer_thing(&[v_memory.clone(), v_word.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_reached = V::None;
    v_faulty = crate::memory::named::a_faulty_thing(&[v_memory.clone()])?;
    if (rt::truthy(&v_faulty) && !rt::truthy(&rt::method(&rt::g(n::G__A_HOW_LONG), "search", &[v_measure.clone()], &[])?)) {
        v_faulty = V::Bool(false);
    }
    if rt::truthy(&v_faulty) {
        v_thing = crate::memory::named::the_thing(&[v_memory.clone()])?;
        v_phrased = v_measure.clone();
        if (rt::truthy(&v_thing) && rt::truthy(&v_word) && rt::contains(&v_measure, &rt::add(rt::k(K + 49 /* the  */), &v_word)?)? && !rt::eq(&v_thing, &v_word)) {
            v_phrased = rt::method(&v_measure, "replace", &[rt::add(rt::k(K + 49 /* the  */), &v_word)?, rt::add(rt::k(K + 49 /* the  */), &v_thing)?, V::Int(1)], &[])?;
        }
        v_asked_lines = V::list(vec![if (rt::truthy(&v_thing) && rt::contains(&v_phrased, &rt::add(rt::k(K + 49 /* the  */), &v_thing)?)?) { rt::method(&v_phrased, "replace", &[rt::add(rt::k(K + 49 /* the  */), &v_thing)?, rt::add(&rt::add(rt::k(K + 49 /* the  */), &v_thing)?, rt::k(K + 258 /*  repair */))?, V::Int(1)], &[])? } else { rt::add(&v_phrased, rt::k(K + 258 /*  repair */))? }, rt::add(&v_phrased, rt::k(K + 258 /*  repair */))?]);
        if rt::truthy(&v_thing) {
            let _ = rt::method(&v_asked_lines, "append", &[rt::add(&rt::add(rt::k(K + 259 /* how many days for a  */), &v_thing)?, rt::k(K + 258 /*  repair */))?], &[])?;
        }
        'l1321: for x1320 in rt::iter(&v_asked_lines)? {
            v_said = x1320;
            v_asked = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_said.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
            if !(!rt::is_none(&v_asked) && rt::truthy(&self::_the_entry_names(&[v_asked.clone(), v_word.clone()])?) && rt::truthy(&self::_names_a_repair(&[v_asked.clone()])?)) {
                continue 'l1321;
            }
            v_told = self::_ask_a_rewritten_line(&[v_said.clone(), v_memory.clone()])?;
            if (!rt::truthy(&v_told) || rt::eq(&self::_flat(&[v_told.clone()])?, &self::_flat(&[v_alone.clone()])?)) {
                continue 'l1321;
            }
            let p1322_0 = v_said.clone();
            let p1322_1 = v_asked.clone();
            v_measure = p1322_0;
            v_reached = p1322_1;
            break 'l1321;
        }
    }
    if rt::is_none(&v_reached) {
        v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_measure.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    }
    if (rt::truthy(&v_faulty) && rt::truthy(&rt::method(&rt::g(n::G__A_HOW_LONG), "search", &[v_measure.clone()], &[])?) && !rt::truthy(&self::_names_a_repair(&[v_reached.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::is_none(&v_reached) || !rt::truthy(&self::_the_entry_names(&[v_reached.clone(), v_word.clone()])?)) {
        if (rt::truthy(&crate::memory::named::is_a_progress_ask(&[v_text.clone()])?) && rt::truthy(&crate::memory::named::a_figure_on_the_doing(&[v_memory.clone(), v_word.clone()])?)) {
            v_told = self::_ask_a_rewritten_line(&[v_measure.clone(), v_memory.clone()])?;
            if rt::truthy(&v_told) {
                return Ok(v_told.clone());
            }
        }
        v_plan = self::_the_plan_said(&[v_memory.clone()])?;
        if !rt::truthy(&v_plan) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_measure = rt::add(&rt::add(&v_measure, rt::k(K + 4 /*   */))?, &v_plan)?;
        v_reached = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_measure.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    }
    if (rt::is_none(&v_reached) || !rt::truthy(&self::_the_entry_names(&[v_reached.clone(), v_word.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_the_entry_names(&[crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?, v_word.clone()])?) && !(rt::truthy(&v_faulty) && rt::truthy(&self::_names_a_repair(&[v_reached.clone()])?))) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&v_alone) && rt::contains(&self::_flat(&[v_alone.clone()])?, &v_word)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_answer = self::_ask_a_rewritten_line(&[v_measure.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_the_line_already_has_its_answer(&[v_alone.clone(), v_text.clone()])?) && !(rt::truthy(&v_faulty) && rt::truthy(&self::_names_a_repair(&[v_reached.clone()])?))) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&crate::memory::again::unframed(&[v_answer.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last_said = self::_flat(&[{ let o1323 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1323) { o1323 } else { rt::k(K + 0 /*  */).clone() } }])?;
    v_whole_amount = V::Bool((rt::eq_str(&crate::memory::narrow::kind_of(&[v_text.clone()])?, "amount") && !rt::is_none(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 256 /* amount */))?, "search", &[rt::str(&{ let o1325 = v_answer.clone(); if rt::truthy(&o1325) { o1325 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
    if (rt::truthy(&v_last_said) && rt::contains(&v_last_said, &self::_flat(&[v_answer.clone()])?)? && rt::lt(&V::int(rt::len(&rt::split(&self::_flat(&[v_answer.clone()])?)?)?), &rt::g(n::G__A_CLAUSE_OF_THE_ANSWER))? && !rt::truthy(&v_whole_amount)) {
        return Ok({ let o1326 = crate::memory::again::instead(&[rt::str(&{ let o1327 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1327) { o1327 } else { rt::k(K + 0 /*  */).clone() } }), v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1326) { o1326 } else { rt::k(K + 0 /*  */).clone() } });
    }
    v_again_said = crate::memory::again::instead(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_again_said) && !rt::truthy(&v_whole_amount)) {
        return Ok(v_again_said.clone());
    }
    if rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_answer.clone()])?, v_memory.clone(), V::Int(3)])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_answer.clone());
}
static SIG__a_measure_about_the_subject: rt::Sig = rt::Sig { name: "_a_measure_about_the_subject", params: &["measure", "text", "memory", "alone"], positional: 4, vararg: false, kwarg: false };

/// Whether a bare length ask already got a short answer with a figure in it.
///
/// Only a line that asks for nothing but the length, because that is the case this keeps safe: a
/// microwave asked how long takes the microwave's own time out of the answer above it, and that
/// figure is the answer. A measure ask about the subject - "how much would that cost" - is a
/// different case: the short figure the line gets on its own is a clause cut out of an older
/// answer ("£1,500 to £2,000." out of what a dog costs a year), and the written-in line reaches
/// the entry that answers the cost properly. A clause on its own is not a reply, so the rewrite
/// takes that turn.
pub fn _the_line_already_has_its_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_alone = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&self::_asks_only_the_length(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::_flat(&[{ let o1328 = v_alone.clone(); if rt::truthy(&o1328) { o1328 } else { rt::k(K + 0 /*  */).clone() } }])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G__A_SHORT_ANSWER))?));
}
static SIG__the_line_already_has_its_answer: rt::Sig = rt::Sig { name: "_the_line_already_has_its_answer", params: &["alone", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the entry is about getting the thing mended rather than about the thing itself.
pub fn _names_a_repair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_flat = V::Undef;
    if rt::is_none(&v_entry) {
        return Ok(V::Bool(false));
    }
    v_flat = rt::join(rt::k(K + 4 /*   */), { let mut l1329: Vec<V> = Vec::new();
    for x1330 in rt::iter(&{ let o1331 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1331) { o1331 } else { rt::k(K + 8).clone() } })? {
    let v_group = x1330;
    l1329.push(rt::str(&v_group));
    }
l1329 })?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_REPAIR), "search", &[v_flat.clone()], &[])?)));
}
static SIG__names_a_repair: rt::Sig = rt::Sig { name: "_names_a_repair", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// Whether the entry is keyed on the thing itself ("dog"), not only on the asking ("cost").
pub fn _the_entry_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_flat = V::Undef;
    if (rt::is_none(&v_entry) || !rt::truthy(&v_word)) {
        return Ok(V::Bool(false));
    }
    v_flat = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l1332: Vec<V> = Vec::new();
    for x1333 in rt::iter(&{ let o1334 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1334) { o1334 } else { rt::k(K + 8).clone() } })? {
    let v_group = x1333;
    l1332.push(rt::str(&v_group));
    }
l1332 })?)?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 129 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 260 /* \\w* */))?, v_flat.clone()], &[])?)));
}
static SIG__the_entry_names: rt::Sig = rt::Sig { name: "_the_entry_names", params: &["entry", "word"], positional: 2, vararg: false, kwarg: false };

/// The plan the chat is on, in the person's own words ("my sister is getting married in june").
pub fn _the_plan_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 24 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* user */))? } else { V::dict(rt::Dict::default()) };
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o1336 = rt::get(&v_known, rt::k(K + 63 /* plan */))?; if rt::truthy(&o1336) { o1336 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
}
static SIG__the_plan_said: rt::Sig = rt::Sig { name: "_the_plan_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The entry a part ask reaches has to be keyed on the part, not only on the subject.
///
/// "and the cost" after "my car is making a noise" is a price, and the entry the subject reaches
/// is the diagnosis: it says nothing about a price, so the part is not answered and the turn
/// falls back to the follow-up paths that were there before. "and the capital" after a trip to
/// Spain reaches the entry filed for "capital of spain", which is the part's own entry, and that
/// one takes the turn. A part with no entry of its own is left alone exactly as it was.
pub fn _the_part_is_what_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named_part = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_item = V::Undef;
    let mut v_said = V::Undef;
    v_named_part = rt::method(&rt::g(n::G__PART_OF), "match", &[{ let o1337 = v_part.clone(); if rt::truthy(&o1337) { o1337 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_named_part) {
        return Ok(V::Bool(true));
    }
    v_wanted = V::set({ let mut t1338 = rt::Set::default();
    for x1339 in rt::iter(&rt::method(&rt::g(n::G__PART_OF_WORDS), "findall", &[rt::method(&v_named_part, "group", &[rt::k(K + 261 /* part */).clone()], &[])?], &[])?)? {
    let v_word = x1339;
    let y1338 = v_word.clone();
    rt::set_put(&mut t1338, y1338)?;
    }
t1338 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(true));
    }
    v_item = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_part.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(true));
    }
    v_said = self::_key_words(&[v_item.clone()])?;
    return Ok(V::Bool(rt::meets(&v_wanted, &v_said)?));
}
static SIG__the_part_is_what_answers: rt::Sig = rt::Sig { name: "_the_part_is_what_answers", params: &["part", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer about a part of the thing the person named, or "".
///
/// A part follows the chat's subject for as long as the chat is about it, and the newest turn's
/// words are not always that subject: after "my washing machine smells" / "i clean the filter"
/// the reading joins "and the drawer every month" to "clean filter", which is no entry at all,
/// and the line falls to whatever is keyed on "drawer" alone. The machine is what the person
/// named, so the part is joined to that, and only an entry that is keyed on the part (the drawer
/// card, not the machine's smell card read out again) and an answer the person has not already
/// had takes the turn.
pub fn _the_part_of_the_thing_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_owner = V::Undef;
    let mut v_part = V::Undef;
    let mut v_on_its_own = V::Undef;
    let mut v_filled = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_owner = crate::memory::named::the_thing_named(&[v_memory.clone()])?;
    if !rt::truthy(&v_owner) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_part = crate::memory::named::about_the_thing(&[v_text.clone(), v_memory.clone(), v_owner.clone()])?;
    v_on_its_own = crate::memory::named::about_the_thing(&[v_text.clone(), v_memory.clone(), rt::default(crate::memory::named::n::G_about_the_thing, 2)])?;
    if (!rt::truthy(&v_part) || !rt::truthy(&v_on_its_own) || rt::eq(&v_part, &v_on_its_own)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__ATTACHED_TO_THE_LAST_TURN), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_the_part_is_what_answers(&[v_on_its_own.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_the_part_is_what_answers(&[v_part.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_filled = self::_ask_a_rewritten_line(&[v_part.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_filled) || rt::truthy(&self::_said_before(&[v_filled.clone(), v_memory.clone(), V::Int(3)])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_filled.clone());
}
static SIG__the_part_of_the_thing_they_named: rt::Sig = rt::Sig { name: "_the_part_of_the_thing_they_named", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The entry the report reaches has to be about the state, not only about the thing.
///
/// A report written with its thing in ("my phone is on 4%") reaches whatever the thing and one
/// other word fit, and that is not necessarily an answer: "my phone is fine now" reached a line
/// about skipping breakfast, and "my battery is on 4%" reached how a battery works. The state is
/// what the person said something about, so the entry has to be keyed on it too - the shape a
/// figure is read as ("4%" as a charge level), or the word the person used for it ("still",
/// "warm", "smells"). Where nothing is keyed on the state, the line keeps whatever answer it had.
pub fn _the_report_is_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_units = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_states = V::Undef;
    if rt::is_none(&v_entry) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1340 = v_text.clone(); if rt::truthy(&o1340) { o1340 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_keys = V::list(vec![]);
    'l1343: for x1341 in rt::iter(&{ let o1342 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1342) { o1342 } else { rt::k(K + 8).clone() } })? {
        v_part = x1341;
        'l1345: for x1344 in rt::iter(&if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1344;
            if rt::isa(&v_alternative, &[B::str]) {
                let _ = rt::method(&v_keys, "extend", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?;
            }
        }
    }
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(false));
    }
    v_figures = rt::b(B::re_findall, &[rt::k(K + 262).clone(), v_said.clone()], &[])?;
    if rt::truthy(&v_figures) {
        'l1348: for x1346 in rt::iter(&{ let o1347 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 263 /* shape */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1347) { o1347 } else { rt::k(K + 8).clone() } })? {
            v_shape = x1346;
            let r1349: Result<(), rt::Exc> = 't1349: {
                if rt::truthy(&rt::tr!('t1349, rt::call(&v_shape.clone(), &[v_said.clone()], &[]))) {
                    return Ok(V::Bool(true));
                }
                Ok(())
            };
            if let Err(e1349) = r1349 {
                {
                    continue 'l1348;
                }
            }
        }
        v_units = V::set({ let mut t1350 = rt::Set::default();
        for x1351 in rt::iter(&v_figures)? {
        let v_figure = x1351;
        for x1352 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 264 /* [a-z%]+ */).clone(), v_figure.clone()], &[])?)? {
        let v_word = x1352;
        let y1350 = v_word.clone();
        rt::set_put(&mut t1350, y1350)?;
        }
        }
t1350 });
        if rt::meets(&v_units, &rt::b(B::set, &[v_keys.clone()], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    v_said_words = V::set({ let mut t1353 = rt::Set::default();
    for x1354 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x1354;
    let y1353 = rt::method(&v_word, "strip", &[rt::k(K + 265 /* .,;:!?() */).clone()], &[])?;
    rt::set_put(&mut t1353, y1353)?;
    }
t1353 });
    v_states = rt::bit_and(&v_said_words, &rt::g(crate::memory::named::n::G_STATE_WORDS))?;
    return Ok(V::Bool({ let mut r1355 = false;
    'g1355: for x1356 in rt::iter(&v_states)? {
    let v_state = x1356;
    if { let mut r1357 = false;
    'g1357: for x1358 in rt::iter(&v_keys)? {
    let v_key = x1358;
    if rt::eq(&rt::slice(&v_key, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_state, &V::None, &V::Int(4), &V::None)?) { r1357 = true; break 'g1357; }
    }
r1357 } { r1355 = true; break 'g1355; }
    }
r1355 }));
}
static SIG__the_report_is_answered: rt::Sig = rt::Sig { name: "_the_report_is_answered", params: &["text", "entry"], positional: 2, vararg: false, kwarg: false };

/// The entry a stated fact reaches has to be keyed on the fact, and on the subject too.
///
/// Written with the subject in front, the line can reach any row that shares a single word with
/// it, and that is not an answer: "lawn i work shifts" reached the stop-smoking card, "phone i
/// work shifts" the stain one and "bike we rent" the rent-or-buy-a-house one. The entry that
/// holds both halves of what the person said is the one that needs them - the pension card for
/// the self employed, the bike card for a child - so the fact has to be in the key and so does
/// the subject. A word is compared by its first four letters, because a key holds one form of a
/// word ("years") and the line another ("year").
pub fn _the_fact_is_what_is_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stated = a[1].clone();
    let mut v_entry = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    let mut v_hold = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_tells = V::Undef;
    let mut v_told = V::Undef;
    let mut v_subject = V::Undef;
    if rt::is_none(&v_entry) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1359 = v_text.clone(); if rt::truthy(&o1359) { o1359 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    let r1360: Result<(), rt::Exc> = 't1360: {
        v_said = V::list({ let mut l1361: Vec<V> = Vec::new();
        for x1362 in rt::tr!('t1360, rt::iter(&rt::tr!('t1360, rt::slice(&rt::tr!('t1360, rt::method(&{ let o1364 = v_memory.clone(); if rt::truthy(&o1364) { o1364 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* turns */).clone(), rt::k(K + 8).clone()], &[])), &V::Int(-3), &V::None, &V::None)))) {
        let v_turn = x1362;
        l1361.push(rt::tr!('t1360, rt::lower(&rt::str(&{ let o1365 = rt::tr!('t1360, rt::get(&v_turn, rt::k(K + 24 /* user */))); if rt::truthy(&o1365) { o1365 } else { rt::k(K + 0 /*  */).clone() } }))));
        }
l1361 });
        Ok(())
    };
    if let Err(e1360) = r1360 {
        if e1360.is(&[rt::Kind::AttributeError, rt::Kind::TypeError]) {
            v_said = V::list(vec![]);
        } else
        {
        return Err(e1360);
        }
    }
    v_low = rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_said, &V::list(vec![v_low.clone()]))?], &[])?;
    'l1368: for x1366 in rt::iter(&{ let o1367 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 83 /* avoid */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1367) { o1367 } else { rt::k(K + 8).clone() } })? {
        v_hold = x1366;
        if (rt::isa(&v_hold, &[B::str]) && rt::truthy(&v_hold) && rt::contains(&v_low, &rt::lower(&v_hold)?)?) {
            return Ok(V::Bool(false));
        }
    }
    v_keys = V::list(vec![]);
    'l1371: for x1369 in rt::iter(&{ let o1370 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1370) { o1370 } else { rt::k(K + 8).clone() } })? {
        v_part = x1369;
        'l1373: for x1372 in rt::iter(&if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1372;
            if rt::isa(&v_alternative, &[B::str]) {
                let _ = rt::method(&v_keys, "append", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?], &[])?;
            }
        }
    }
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(false));
    }
    v_tells = { static SIG: rt::Sig = rt::Sig { name: "tells", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_keys = v_keys.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool({ let mut r1374 = false;
    'g1374: for x1375 in rt::iter(&v_keys)? {
    let v_key = x1375;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 129 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 266 /* (?:s|es)?\\b */))?, v_key.clone()], &[])?) { r1374 = true; break 'g1374; }
    }
r1374 }));
}) };
    v_said = V::list({ let mut l1376: Vec<V> = Vec::new();
    for x1377 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 154 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o1378 = v_text.clone(); if rt::truthy(&o1378) { o1378 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x1377;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::named::n::G_FACT_FILLER), &v_word)? && !rt::contains(&rt::g(crate::memory::named::n::G_JOINING), &v_word)?) { continue; }
    l1376.push(v_word.clone());
    }
l1376 });
    v_told = V::list({ let mut l1379: Vec<V> = Vec::new();
    for x1380 in rt::iter(&v_said)? {
    let v_word = x1380;
    if !rt::truthy(&rt::call(&v_tells.clone(), &[v_word.clone()], &[])?) { continue; }
    l1379.push(v_word.clone());
    }
l1379 });
    if (!rt::truthy(&v_told) || { let mut r1381 = true;
    'g1381: for x1382 in rt::iter(&v_told)? {
    let v_word = x1382;
    if !rt::contains(&rt::g(n::G_A_DEGREE), &v_word)? { r1381 = false; break 'g1381; }
    }
r1381 }) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::split(&rt::lower(&rt::str(&{ let o1383 = v_stated.clone(); if rt::truthy(&o1383) { o1383 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_subject = if rt::truthy(&v_subject) { rt::index(&v_subject, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
    return Ok({ let o1384 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o1384) { o1384 } else { rt::call(&v_tells.clone(), &[v_subject.clone()], &[])? } });
}
static SIG__the_fact_is_what_is_answered: rt::Sig = rt::Sig { name: "_the_fact_is_what_is_answered", params: &["text", "stated", "entry", "memory"], positional: 4, vararg: false, kwarg: false };

/// The answer to a line asked with nothing on the table, as if it were the first thing said.
///
/// The line here is one the person did not type - it is their own line written out ("how long
/// does it take to fit a new one" asked as "how long does it take to fit a new boiler"). Read
/// with the chat's topic still in memory it reaches the entry the topic is on (how long a boiler
/// is built for) rather than the one its own words fit (how long a fitting takes), so the topic
/// the bot remembers is left out and the entry that answers the words is asked.
pub fn _ask_a_line_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_spoke = V::Undef;
    v_spoke = { let mut d1385 = rt::Dict::default();
    for x1386 in rt::iter(&rt::method(&v_memory, "items", &[], &[])?)? {
    let u1387 = rt::unpack(&x1386, 2)?;
    let v_key = u1387[0].clone();
    let v_value = u1387[1].clone();
    if !!rt::contains(rt::k(K + 267), &v_key)? { continue; }
    let (a1385, b1385) = (v_key.clone(), v_value.clone());
    rt::dict_put(&mut d1385, a1385, b1385)?;
    }
V::dict(d1385) };
    return Ok(self::_ask_a_rewritten_line(&[v_line.clone(), v_spoke.clone()])?);
}
static SIG__ask_a_line_of_its_own: rt::Sig = rt::Sig { name: "_ask_a_line_of_its_own", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// Every word an entry is keyed on, in one flat list.
pub fn _the_entry_key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_keys = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    v_keys = V::list(vec![]);
    'l1390: for x1388 in rt::iter(&{ let o1389 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 47 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1389) { o1389 } else { rt::k(K + 8).clone() } })? {
        v_part = x1388;
        'l1392: for x1391 in rt::iter(&if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1391;
            if rt::isa(&v_alternative, &[B::str]) {
                let _ = rt::method(&v_keys, "extend", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?;
            }
        }
    }
    return Ok(v_keys.clone());
}
static SIG__the_entry_key_words: rt::Sig = rt::Sig { name: "_the_entry_key_words", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// The entry the practice reaches has to be about the practice and about the thing.
///
/// A line written with its thing in front ("tomatoes feed every week") reaches whatever the thing
/// and one other word fit, and an entry that only says what the thing is is no answer to what the
/// person does to it: "tomatoes feed every week" reaching the sowing answer would tell them when
/// to sow a plant they already have. The practice is what they said something about, so the entry
/// has to be keyed on the care verb too ("feed", "water").
///
/// It has to be keyed on the thing as well, and that is the half that is easy to lose. The person
/// said the practice about *their* plant or *their* dog, and an entry that shares only the verb is
/// some other question about the same word: "chillies feed every two weeks" met the meal plan,
/// because chillies are a dinner, and "dog walk twice a day" met the step count, because walking
/// is how the steps are counted. Both are fluent answers about something else, so both are worse
/// than the plain "Got it" they replace. The thing is the words in front of the verb in the
/// rewrite, which is the shape `named.care_reports` writes.
pub fn _the_practice_is_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_practice = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_verbs = V::Undef;
    let mut v_at = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_same = V::Undef;
    if rt::is_none(&v_entry) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_split, &[rt::k(K + 268 /* [^a-z]+ */).clone(), rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1393 = v_practice.clone(); if rt::truthy(&o1393) { o1393 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    v_verbs = V::list({ let mut l1394: Vec<V> = Vec::new();
    for x1395 in rt::iter(&v_words)? {
    let v_word = x1395;
    if !rt::contains(&rt::g(crate::memory::named::n::G_CARE_VERBS), &v_word)? { continue; }
    l1394.push(v_word.clone());
    }
l1394 });
    if !rt::truthy(&v_verbs) {
        return Ok(V::Bool(false));
    }
    v_at = rt::method(&v_words, "index", &[rt::index(&v_verbs, &V::Int(0))?], &[])?;
    v_thing = V::list({ let mut l1396: Vec<V> = Vec::new();
    for x1397 in rt::iter(&rt::slice(&v_words, &V::None, &v_at, &V::None)?)? {
    let v_word = x1397;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l1396.push(v_word.clone());
    }
l1396 });
    v_keys = self::_the_entry_key_words(&[v_entry.clone()])?;
    if (!rt::truthy(&v_keys) || !rt::truthy(&v_thing)) {
        return Ok(V::Bool(false));
    }
    v_same = V::Bool({ let mut r1398 = false;
    'g1398: for x1399 in rt::iter(&v_keys)? {
    let v_key = x1399;
    for x1400 in rt::iter(&v_thing)? {
    let v_word = x1400;
    if rt::truthy(&self::_same_word(&[v_key.clone(), v_word.clone()])?) { r1398 = true; break 'g1398; }
    }
    }
r1398 });
    if !rt::truthy(&v_same) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1401 = false;
    'g1401: for x1402 in rt::iter(&v_keys)? {
    let v_key = x1402;
    for x1403 in rt::iter(&v_verbs)? {
    let v_verb = x1403;
    if rt::truthy(&self::_same_word(&[v_key.clone(), v_verb.clone()])?) { r1401 = true; break 'g1401; }
    }
    }
r1401 }));
}
static SIG__the_practice_is_answered: rt::Sig = rt::Sig { name: "_the_practice_is_answered", params: &["practice", "entry"], positional: 2, vararg: false, kwarg: false };

/// The answer to the how-to ask behind "i always get rice wrong", or "".
///
/// The frame says the thing they do comes out badly, and the thing named is what they want to do
/// properly, so the ask behind it is the how-to about that thing. It is only taken when its
/// answer is about the thing the person named: read loosely, "how do i get the kids to bed
/// right" reaches the frost card, and a card about the wrong thing is worse than the line that
/// asked for help.
pub fn _the_ask_behind_a_moan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_written = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_head = V::Undef;
    let mut v_answered = V::Undef;
    v_written = crate::memory::doing_it::the_ask_behind_a_moan(&[v_text.clone()])?;
    if !rt::truthy(&v_written) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = self::_ask_a_rewritten_line(&[v_written.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = rt::index(&rt::method(&rt::slice(&v_written, &V::int(rt::len(rt::k(K + 269 /* how do i  */))?), &V::None, &V::None)?, "rsplit", &[rt::k(K + 270 /*  right? */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
    v_named = V::list({ let mut l1404: Vec<V> = Vec::new();
    for x1405 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_thing)?], &[])?)? {
    let v_word = x1405;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_MOAN_STOP), &v_word)? && !rt::contains(&rt::g(n::G_MOAN_VERB_WORDS), &v_word)?) { continue; }
    l1404.push(v_word.clone());
    }
l1404 });
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_head = crate::memory::topics::stem(&[rt::index(&v_named, &V::Int(-1))?])?;
    v_answered = V::set({ let mut t1406 = rt::Set::default();
    for x1407 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_said)?], &[])?)? {
    let v_word = x1407;
    let y1406 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t1406, y1406)?;
    }
t1406 });
    if !rt::contains(&v_answered, &v_head)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_said_before(&[self::_without_lead_in(&[v_said.clone()])?, v_memory.clone(), V::Int(3)])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__the_ask_behind_a_moan: rt::Sig = rt::Sig { name: "_the_ask_behind_a_moan", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer to a line the person did not type, read with their own reading replaced.
///
/// The shape of answer the turn asked for is carried onto the fresh reading: the reading of the
/// rewrite never passes through `bot/modules/intent.py`, which is what writes `wants`, so a module
/// underneath saw a line that asked for nothing. "and for 3kg" after a chicken time lost its
/// time, and the second "what should i cook tonight" in a chat lost its pick.
pub fn _ask_a_rewritten_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_was = V::Undef;
    let mut v_want = V::Undef;
    let mut v_fresh = V::Undef;
    v_was = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
    v_want = if rt::isa(&v_was, &[B::dict]) { rt::get(&v_was, rt::k(K + 271 /* wants */))? } else { V::None };
    let f1408: Result<Option<V>, rt::Exc> = 't1408: {
        v_fresh = rt::tr!('t1408, crate::understanding::understand(&[v_line.clone(), v_memory.clone()]));
        if (rt::truthy(&v_want) && rt::isa(&v_fresh, &[B::dict])) {
            let w1409 = v_want.clone();
            rt::tr!('t1408, rt::set_index(&v_fresh, rt::k(K + 271 /* wants */), w1409));
        }
        let w1410 = v_fresh.clone();
        rt::tr!('t1408, rt::set_index(&v_memory, rt::k(K + 26 /* understood */), w1410));
        break 't1408 Ok(Some(rt::tr!('t1408, self::_respond(&[v_line.clone(), v_memory.clone()]))));
        Ok(None)
    };
    if rt::is_none(&v_was) {
        let _ = rt::method(&v_memory, "pop", &[rt::k(K + 26 /* understood */).clone(), V::None], &[])?;
    } else {
        let w1411 = v_was.clone();
        rt::set_index(&v_memory, rt::k(K + 26 /* understood */), w1411)?;
    }
    match f1408 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    unreachable!();
}
static SIG__ask_a_rewritten_line: rt::Sig = rt::Sig { name: "_ask_a_rewritten_line", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many turns in a row, just before this one, asked the same line.
pub fn _turns_on_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_count = V::Undef;
    let mut v_turn = V::Undef;
    v_wanted = self::_flat(&[v_text.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Int(0));
    }
    v_count = V::Int(0);
    'l1414: for x1412 in rt::iter(&rt::b(B::reversed, &[{ let o1413 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1413) { o1413 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x1412;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l1414;
        }
        if !rt::eq(&self::_flat(&[rt::get(&v_turn, rt::k(K + 24 /* user */))?])?, &v_wanted) {
            break 'l1414;
        }
        let z1415 = V::Int(1);
        rt::iadd(&mut v_count, &z1415)?;
    }
    return Ok(v_count.clone());
}
static SIG__turns_on_this_line: rt::Sig = rt::Sig { name: "_turns_on_this_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer with a repeat lead-in taken off, so a third repeat does not stack them.
pub fn _without_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_frame = V::Undef;
    let mut v_head = V::Undef;
    'l1417: for x1416 in rt::iter(&rt::add(&rt::g(n::G_AGAIN), &V::tuple(vec![rt::g(n::G_AGAIN_HELP)]))?)? {
        v_frame = x1416;
        v_head = rt::index(&rt::method(&v_frame, "split", &[rt::k(K + 272 /* {reply} */).clone()], &[])?, &V::Int(0))?;
        if rt::truthy(&rt::method(&v_answer, "startswith", &[v_head.clone()], &[])?) {
            return Ok(rt::strip(&rt::slice(&v_answer, &V::int(rt::len(&v_head)?), &V::None, &V::None)?)?);
        }
    }
    return Ok({ let o1418 = crate::memory::again::unframed(&[v_answer.clone()])?; if rt::truthy(&o1418) { o1418 } else { v_answer.clone() } });
}
static SIG__without_lead_in: rt::Sig = rt::Sig { name: "_without_lead_in", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The answer just given, said again with the lead-in a repeat gets, or None.
///
/// This is the last thing the knowledge base does: when nothing in it answers the line the
/// second time, the answer the person has already been given is still the answer, and a shrug
/// is the one reply a repeated question must not get - "im making a cake" then "frosting" twice
/// gave the frosting recipe and then "Thanks for telling me - I'm here if you want to dig into
/// any of that". Only an answer of ours is repeated, so a repeated "no" or "thanks" is left to
/// the small talk, and a line asking about a step already taken ("i tried that") keeps its
/// next step from `chat`.
pub fn _the_line_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_behind = V::Undef;
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&v_memory, rt::k(K + 273 /* frequency_reply */))?) {
        v_behind = rt::strip(&rt::str(&{ let o1419 = rt::get(&v_memory, rt::k(K + 274 /* frequency_answer */))?; if rt::truthy(&o1419) { o1419 } else { rt::k(K + 0 /*  */).clone() } }))?;
        v_read = rt::get(&v_memory, rt::k(K + 26 /* understood */))?;
        if (rt::truthy(&v_behind) && rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 275 /* followup */))?) && !rt::truthy(&rt::get(&v_read, rt::k(K + 153 /* change_of_subject */))?) && !rt::truthy(&rt::get(&v_read, rt::k(K + 276 /* subject */))?) && !rt::contains(&{ let o1420 = rt::get(&v_read, rt::k(K + 30 /* asks */))?; if rt::truthy(&o1420) { o1420 } else { rt::k(K + 8).clone() } }, rt::k(K + 277 /* recommend */))? && !rt::meets(&rt::g(n::G_A_CALL_ASK), &rt::b(B::set, &[{ let o1421 = rt::get(&v_read, rt::k(K + 81 /* words */))?; if rt::truthy(&o1421) { o1421 } else { rt::k(K + 8).clone() } }], &[])?)?) {
            return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", self::_repeat_short(&[v_behind.clone(), v_text.clone(), v_memory.clone()])?)])?);
        }
    }
    if !rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers") {
        return Ok(V::None);
    }
    v_said = self::_turns_on_this_line(&[v_text.clone(), v_memory.clone()])?;
    v_answer = self::_without_lead_in(&[rt::strip(&rt::str(&{ let o1422 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1422) { o1422 } else { rt::k(K + 0 /*  */).clone() } }))?])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_answer)) {
        return Ok(V::None);
    }
    if rt::ge(&v_said, &V::Int(3))? {
        return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", v_answer.clone())])?);
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_said, &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[v_answer.clone(), v_text.clone(), v_memory.clone()])?)])?);
}
static SIG__the_line_again: rt::Sig = rt::Sig { name: "_the_line_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the value is given with "is"/"was" in front of it, not with "of" or a verb.
///
/// "my budget is 400 pounds" and "my food budget is 60 a week" hand over a figure; "i set
/// myself a budget of 200" and "my budget of 200" are plans, and on main they keep the
/// worksheet, which is what a person asking how to budget wants.
pub fn _stated_with_copula(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_value_words = V::Undef;
    let mut v_start = V::Undef;
    v_words = rt::split(&self::_flat(&[v_text.clone()])?)?;
    v_value_words = rt::split(&self::_flat(&[rt::str(&v_value)])?)?;
    if (!rt::truthy(&v_words) || !rt::truthy(&v_value_words)) {
        return Ok(V::Bool(false));
    }
    'l1424: for x1423 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_value_words)?))?, &V::Int(1))?], &[])?)? {
        v_start = x1423;
        if rt::eq(&rt::slice(&v_words, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_value_words)?))?, &V::None)?, &v_value_words) {
            return Ok(V::Bool((rt::gt(&v_start, &V::Int(0))? && rt::contains(&rt::g(n::G__COPULA), &rt::index(&v_words, &rt::sub(&v_start, &V::Int(1))?)?)?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__stated_with_copula: rt::Sig = rt::Sig { name: "_stated_with_copula", params: &["text", "value"], positional: 2, vararg: false, kwarg: false };

/// Whether the line, with the value taken out, is no more than the slot's own word.
///
/// "my budget of 200" is the same line as "my budget is 200" and main reads it back, while
/// "i set myself a budget of 200" has words of its own ("set", "myself") and keeps the
/// worksheet there. So the copula is not the whole test; this is the other half of it.
pub fn _nothing_but_the_slot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_value_words = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    let mut v_left = V::Undef;
    v_rest = rt::b(B::list, &[v_said.clone()], &[])?;
    'l1426: for x1425 in rt::iter(&v_value_words)? {
        v_word = x1425;
        if rt::contains(&v_rest, &v_word)? {
            let _ = rt::method(&v_rest, "remove", &[v_word.clone()], &[])?;
        }
    }
    v_left = V::list({ let mut l1427: Vec<V> = Vec::new();
    for x1428 in rt::iter(&v_rest)? {
    let v_word = x1428;
    if !!rt::contains(&rt::g(n::G__FRAME), &v_word)? { continue; }
    l1427.push(v_word.clone());
    }
l1427 });
    return Ok(V::Bool((rt::truthy(&v_left) && { let mut r1431 = true;
    'g1431: for x1432 in rt::iter(&v_left)? {
    let v_word = x1432;
    if !rt::contains(&v_about, &v_word)? { r1431 = false; break 'g1431; }
    }
r1431 })));
}
static SIG__nothing_but_the_slot: rt::Sig = rt::Sig { name: "_nothing_but_the_slot", params: &["said", "value_words", "about"], positional: 3, vararg: false, kwarg: false };

/// Whether the line only states a food somebody does not eat, and the entry is not about food.
///
/// "my son doesnt eat fish" is the son's diet: the store says it back, and the pet answer - test
/// the water, it is nearly always ammonia - is about a fish that has stopped feeding. The same
/// line worded as a limit on the person - "my son cant eat fish", "my wife cannot eat gluten" -
/// is the same fact, and the store keeps it as their allergy. A line that asks something as well
/// keeps its answer ("my son doesnt eat fish, what can i cook"), and so does any domain that
/// answers with food, because a dinner round a diet is the better reply than the fact said back:
/// "my son doesnt eat meat" still gets the vegetarian dinner and "my son doesnt eat eggs" the
/// egg-free swap.
pub fn _the_food_they_do_not_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_item = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || rt::truthy(&rt::method(&rt::g(n::G__HOW_TO), "search", &[self::_flat(&[v_text.clone()])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    if (rt::truthy(&rt::get(&v_reading, rt::k(K + 30 /* asks */))?) || rt::eq_str(&rt::get(&v_reading, rt::k(K + 29 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    v_stated = crate::memory::facts::extract(&[v_text.clone(), V::Bool(false)])?;
    if !rt::truthy(&crate::memory::facts::foods_ruled_out(&[v_stated.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_item = crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)])?;
    return Ok(V::Bool((!rt::is_none(&v_item) && !rt::contains(&rt::g(n::G__COOKING_DOMAIN), &rt::getattr(&v_item, "domain")?)?)));
}
static SIG__the_food_they_do_not_eat: rt::Sig = rt::Sig { name: "_the_food_they_do_not_eat", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line hands the store a value the entry is about, or asks for one back.
///
/// A person who says "my budget is 400 pounds" is telling the bot something, and a person who
/// says "whats my budget" is asking the bot what it kept. Both are the store's turns, and an
/// entry about budgeting that answers either one is a how-to for a question they did not ask.
/// The entry still answers every line that is a question about budgeting itself ("my budget is
/// a mess", "help me with my budget", "how do i make a budget"), because those state no value
/// and ask for none.
///
/// The comparison is against the entry's own key words, so a statement about something else
/// keeps its answer: "im 34 and thinking of going back to uni" states an age, no entry about
/// university is about age, and the answer is unchanged. A value has to be a part of the line
/// rather than the line itself, because "i want to plan meals for the week" is filed as a plan
/// and the plan is what the meal-plan entry is there to answer.
pub fn _store_keeps_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_item = V::Undef;
    let mut v_about = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_said = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_value = V::Undef;
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_item = crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    v_about = self::_key_words(&[v_item.clone()])?;
    if !rt::truthy(&v_about) {
        return Ok(V::Bool(false));
    }
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    if rt::eq_str(&rt::get(&v_reading, rt::k(K + 29 /* kind */))?, "statement") {
        v_stated = crate::memory::facts::extract(&[v_text.clone(), V::Bool(false)])?;
        v_said = rt::split(&self::_flat(&[v_text.clone()])?)?;
        if rt::isa(&v_stated, &[B::dict]) {
            'l1436: for x1435 in rt::iter(&rt::method(&v_stated, "items", &[], &[])?)? {
                let w1437 = x1435;
                let u1437 = rt::unpack(&w1437, 2)?;
                v_slot = u1437[0].clone();
                v_value = u1437[1].clone();
                v_words = rt::split(&self::_flat(&[rt::str(&v_value)])?)?;
                if !rt::contains(&rt::method(&rt::g(n::G__STORED_VALUE), "get", &[v_slot.clone(), rt::k(K + 8).clone()], &[])?, &rt::getattr(&v_item, "id")?)? {
                    continue 'l1436;
                }
                if (rt::truthy(&v_words) && !rt::eq(&v_words, &v_said) && rt::lt(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_said)?))? && (rt::truthy(&self::_stated_with_copula(&[v_text.clone(), v_value.clone()])?) || rt::truthy(&self::_nothing_but_the_slot(&[v_said.clone(), v_words.clone(), v_about.clone()])?))) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    v_asked = crate::memory::recall::ask(&[v_text.clone(), V::Bool(false)])?;
    if (rt::truthy(&v_asked) && !rt::truthy(&rt::method(&rt::g(n::G__HOW_TO), "search", &[self::_flat(&[v_text.clone()])?], &[])?)) {
        return Ok(V::Bool(rt::contains(&v_about, &v_asked)?));
    }
    v_said = V::list({ let mut l1438: Vec<V> = Vec::new();
    for x1439 in rt::iter(&rt::split(&self::_flat(&[v_text.clone()])?)?)? {
    let v_word = x1439;
    if !!rt::contains(&rt::g(n::G__FRAME), &v_word)? { continue; }
    l1438.push(v_word.clone());
    }
l1438 });
    if (!rt::truthy(&v_said) || !{ let mut r1440 = true;
    'g1440: for x1441 in rt::iter(&v_said)? {
    let v_word = x1441;
    if !rt::contains(&v_about, &v_word)? { r1440 = false; break 'g1440; }
    }
r1440 }) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r1442 = false;
    'g1442: for x1443 in rt::iter(&rt::split(&self::_flat(&[v_text.clone()])?)?)? {
    let v_word = x1443;
    if rt::contains(&rt::g(n::G__MINE), &v_word)? { r1442 = true; break 'g1442; }
    }
r1442 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1444 = true;
    'g1444: for x1445 in rt::iter(&v_said)? {
    let v_word = x1445;
    if !rt::contains(&rt::g(n::G__SLOT_KEYS), &v_word)? { r1444 = false; break 'g1444; }
    }
r1444 }));
}
static SIG__store_keeps_the_line: rt::Sig = rt::Sig { name: "_store_keeps_the_line", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when any phrase in `words` is in the line.
pub fn _says_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r1446 = false;
    'g1446: for x1447 in rt::iter(&v_words)? {
    let v_phrase = x1447;
    if rt::contains(&v_text, &v_phrase)? { r1446 = true; break 'g1446; }
    }
r1446 }));
}
static SIG__says_line: rt::Sig = rt::Sig { name: "_says_line", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks what to watch, read or listen to, so a taste is a constraint.
pub fn _a_pick_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PICK_FRAME), "search", &[rt::str(&{ let o1448 = v_text.clone(); if rt::truthy(&o1448) { o1448 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_pick_is_asked: rt::Sig = rt::Sig { name: "_a_pick_is_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with a filler it opens with taken off, as the understanding engine read it.
///
/// People open a line with "like" the way they open it with "so" or "well", and the word is a
/// real one, so a reader that matches it as typed takes "like my back hurts" for a taste of
/// theirs ("i like...") and hands the turn to the store. The engine drops the filler and keeps
/// the rest, so the readers that go by a phrase ask the line as it was said.
pub fn _the_line_as_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(v_text.clone());
    }
    let _ = rt::import_from(crate::understanding::normalize::ID, "_a_leading_like_is_a_filler")?;
    return Ok(crate::understanding::normalize::_a_leading_like_is_a_filler(&[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?])?);
}
static SIG__the_line_as_said: rt::Sig = rt::Sig { name: "_the_line_as_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the entry this line reaches answers on the summons' office and nothing else.
pub fn _only_the_office(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_item = V::Undef;
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_shared = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&rt::get(&v_understood, rt::k(K + 278 /* summons */))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::get(&v_understood, rt::k(K + 30 /* asks */))?) || rt::eq_str(&rt::get(&v_understood, rt::k(K + 29 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    v_item = crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    v_said = V::set({ let mut t1449 = rt::Set::default();
    for x1450 in rt::iter(&self::_key_words(&[v_item.clone()])?)? {
    let v_word = x1450;
    let y1449 = rt::method(&rt::lower(&rt::str(&v_word))?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    rt::set_put(&mut t1449, y1449)?;
    }
t1449 });
    v_typed = V::set({ let mut t1451 = rt::Set::default();
    for x1452 in rt::iter(&{ let o1453 = rt::get(&v_understood, rt::k(K + 152 /* keywords */))?; if rt::truthy(&o1453) { o1453 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1452;
    let y1451 = rt::method(&rt::lower(&rt::str(&v_word))?, "rstrip", &[rt::k(K + 15 /* s */).clone()], &[])?;
    rt::set_put(&mut t1451, y1451)?;
    }
t1451 });
    v_shared = rt::bit_and(&v_said, &v_typed)?;
    return Ok(V::Bool((rt::truthy(&v_shared) && !rt::truthy(&rt::sub(&rt::sub(&v_shared, &rt::g(n::G_OFFICE_WHO))?, &rt::g(n::G_OFFICE_ASKING))?))));
}
static SIG__only_the_office: rt::Sig = rt::Sig { name: "_only_the_office", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a food of its own that is not the food in hand.
///
/// A keeping question is only a follow-up when the food in it is the one the store is holding.
/// "how long can i keep cooked chicken in the fridge" a turn after the rice was answered is a
/// question about the chicken: it names its own food, so nothing has to be put back in, and the
/// chicken's own entry is the answer. Read as a bare "how long does that keep" it was put back
/// together with the food the store held - "how long does cooked rice keep in the fridge" - and
/// the chicken question came back with the rice paragraph behind "Same as before", which is
/// the one answer nobody can use. Only a line that brings no other food leans on the one in hand.
pub fn _a_food_named_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_name = V::Undef;
    v_held = rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&{ let o1454 = v_food.clone(); if rt::truthy(&o1454) { o1454 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_held) {
        return Ok(V::Bool(false));
    }
    'l1457: for x1455 in rt::iter(&{ let o1456 = crate::knowledge::cooking::ingredients(&[v_understood.clone()])?; if rt::truthy(&o1456) { o1456 } else { rt::k(K + 8).clone() } })? {
        v_name = x1455;
        if !rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&v_name))?)?], &[])?, &v_held)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_food_named_of_its_own: rt::Sig = rt::Sig { name: "_a_food_named_of_its_own", params: &["understood", "food"], positional: 2, vararg: false, kwarg: false };

/// The keeping fact for the food the chat has moved to, when a bare line asks about "it".
///
/// "im making a cake" / "frosting" / "i burnt the rice" then "can i still eat it" is a keeping
/// question about the rice, and the rice's own entry says 24 hours in the fridge. The line names
/// nothing, though, so the entries never reach it: the dish follow-up answers instead from the
/// last *dish* the store heard of, which here is the cake two turns back, and "3 days in a tin"
/// is a keeping fact about the wrong food. Where the chat has moved to a food with no plan of its
/// own, the question is put with that food in it and the entries answer - they are where the
/// keeping facts live.
///
/// Only when there is a dish for the store to answer from. With no dish in the chat, nothing
/// hands out a fact about another food: "i burnt the rice" / "can i still eat it" is about the
/// rice in front of them, and the answer already on the table - take it off the heat, lift the
/// burnt bits out - covers it. A freshness figure is a different question about a different
/// thing, and the repeat says more than the figure does - main's own "Same answer" path already
/// hands that answer back, so this stands aside and lets it.
pub fn _keeping_about_the_food_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_food = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::eq_str(&crate::knowledge::dishes::ask_kind(&[v_understood.clone()])?, "keep") {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::knowledge::dishes::dish_for(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_food = crate::memory::named::the_food_it_is_about(&[v_understood.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_food) || rt::truthy(&crate::knowledge::dishes::dish_in(&[v_food.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_food_named_of_its_own(&[v_understood.clone(), v_food.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::knowledge::cooking::ingredients(&[crate::understanding::understand(&[v_food.clone(), v_memory.clone()])?])?) {
        return Ok(V::None);
    }
    v_asked = crate::understanding::understand(&[rt::add(&rt::add(rt::k(K + 279 /* how long does cooked  */), &v_food)?, rt::k(K + 280 /*  keep in the fridge */))?, v_memory.clone()])?;
    let w1458 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    Ok(crate::knowledge::lookup::find(&[v_asked.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.clone()])?;
    let u1458 = rt::unpack(&w1458, 2)?;
    v_item = u1458[0].clone();
    v_reply = u1458[1].clone();
    if rt::contains(&rt::g(n::G_GENERIC_KEEPING), &rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)? {
        return Ok(V::None);
    }
    return Ok(if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) { v_reply.clone() } else { V::None });
}
static SIG__keeping_about_the_food_there: rt::Sig = rt::Sig { name: "_keeping_about_the_food_there", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer already on the screen, when the keeping question is about the food in it.
///
/// "i burnt the rice" / "can i still eat it" names no food, so no entry reaches it, there is no
/// dish for the store to answer from, and the turn fell through to a search hedge with a
/// paragraph about the rice sitting right above it. The food the chat is on is the food the last
/// answer was about, so that answer is said again - but only when it answers the *trouble* the
/// person named ("burnt" is in it), never when it is how to cook the thing: after "i cooked too
/// much pasta" the answer on the table is the pan and the timing, and saying it again does not
/// say whether the pasta can still be eaten, so a hedge is the honest reply and a confident
/// repeat is not.
///
/// This is the last resort of `_respond`: an entry that can answer the line as it stands always
/// beats a repeat of the turn above it ("i burnt the toast" / "can i still eat it" is a direct
/// yes, and it must stay one).
pub fn _the_answer_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_food = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_trouble = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::eq_str(&crate::knowledge::dishes::ask_kind(&[v_understood.clone()])?, "keep") {
        return Ok(V::None);
    }
    v_food = crate::memory::named::the_food_it_is_about(&[v_understood.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_food) || !rt::contains(&rt::lower(&rt::str(&{ let o1459 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o1459) { o1459 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_food)?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_food_named_of_its_own(&[v_understood.clone(), v_food.clone()])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    v_last = if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::None };
    if (!rt::truthy(&v_last) || !rt::eq_str(&rt::get(&v_last, rt::k(K + 16 /* module */))?, "answers")) {
        return Ok(V::None);
    }
    v_said_back = rt::str(&{ let o1460 = rt::get(&v_last, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1460) { o1460 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_said_back)?) {
        return Ok(V::None);
    }
    v_trouble = rt::bit_and(&rt::sub(&rt::sub(&self::_carries(&[crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?])?, &V::set({ let mut t1461 = rt::Set::default();
    for x1462 in rt::iter(&rt::split(&v_food)?)? {
    let v_word = x1462;
    let y1461 = rt::lower(&v_word)?;
    rt::set_put(&mut t1461, y1461)?;
    }
t1461 }))?, &self::_carries(&[v_food.clone()])?)?, &self::_carries(&[v_said_back.clone()])?)?;
    if !rt::truthy(&v_trouble) {
        return Ok(V::None);
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", self::_in_short(&[v_said_back.clone()])?)])?);
}
static SIG__the_answer_on_the_table: rt::Sig = rt::Sig { name: "_the_answer_on_the_table", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this reply is an answer the person already has, word for word.
pub fn _already_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_mine = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o1463 = v_reply.clone(); if rt::truthy(&o1463) { o1463 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(true));
    }
    v_seen = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if !rt::isa(&v_seen, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l1465: for x1464 in rt::iter(&rt::slice(&v_seen, &rt::neg(&v_turns)?, &V::None, &V::None)?)? {
        v_turn = x1464;
        if rt::isa(&v_turn, &[B::dict]) {
            v_said = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o1466 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1466) { o1466 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
            if (rt::truthy(&v_said) && rt::eq(&v_said, &v_mine)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_on_the_screen: rt::Sig = rt::Sig { name: "_already_on_the_screen", params: &["reply", "memory", "turns"], positional: 3, vararg: false, kwarg: false };

/// The verse the last turn gave, said once more, or None when the last turn was not one.
///
/// Only a verse counts: a lead with lines under it. A hedge, an idea or a piece of advice about
/// a poem is not something to read out again, and a verse from three turns back is not what
/// "read it again" points at.
pub fn _the_verse_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_lines = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::method(&rt::g(n::G__READ_AGAIN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l1467: Vec<V> = Vec::new();
    for x1468 in rt::iter(&{ let o1469 = rt::get(&{ let o1471 = v_memory.clone(); if rt::truthy(&o1471) { o1471 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o1469) { o1469 } else { V::list(vec![]) } })? {
    let v_turn = x1468;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1467.push(v_turn.clone());
    }
l1467 });
    'l1473: for x1472 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x1472;
        v_said = rt::str(&{ let o1474 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1474) { o1474 } else { rt::k(K + 0 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l1473;
        }
        v_asked = rt::str(&{ let o1475 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o1475) { o1475 } else { rt::k(K + 0 /*  */).clone() } });
        if (!(rt::truthy(&rt::method(&rt::g(n::G__VERSE_FORM_WORD), "search", &[v_asked.clone()], &[])?) || rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 281 /* Once more */).clone()], &[])?)) || !rt::contains(&v_said, rt::k(K + 282 /* \n */))?) {
            return Ok(V::None);
        }
        v_said = if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 281 /* Once more */).clone()], &[])?) { rt::slice(&v_said, &rt::add(&rt::method(&v_said, "index", &[rt::k(K + 282 /* \n */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)? } else { v_said.clone() };
        let w1476 = rt::method(&v_said, "split", &[rt::k(K + 282 /* \n */).clone(), V::Int(1)], &[])?;
        let u1476 = rt::unpack(&w1476, 2)?;
        v_lead = u1476[0].clone();
        v_lines = u1476[1].clone();
        if rt::truthy(&rt::method(&rt::method(&v_lead, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 21 /* : */).clone()], &[])?) {
            return Ok(rt::add(rt::k(K + 283 /* Once more.\n */), &v_lines)?);
        }
        return Ok(rt::add(rt::k(K + 284 /* Once more, then:\n */), &v_said)?);
    }
    return Ok(V::None);
}
static SIG__the_verse_said_again: rt::Sig = rt::Sig { name: "_the_verse_said_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The whole sentence of `text` that holds `fragment`, or "" when it does not hold it.
///
/// "The limit for an adult is 6g of salt a day." is a cut of the card's first sentence, and the
/// rest of that sentence ("about a level teaspoon, and most people eat 8g") is what a friend
/// says. A figure sentence inside a longer answer is widened the same way, so the warning that
/// happens to share the word "take" is not handed back as the dose.
pub fn _the_sentence_around(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fragment = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_flat_fragment = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_where = V::Undef;
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_end = V::Undef;
    v_fragment = rt::strip(&rt::str(&{ let o1477 = v_fragment.clone(); if rt::truthy(&o1477) { o1477 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_text = rt::str(&{ let o1478 = v_text.clone(); if rt::truthy(&o1478) { o1478 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_fragment) || !rt::truthy(&v_text)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_flat_fragment = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_fragment)?], &[])?, "rstrip", &[rt::k(K + 14 /* . */).clone()], &[])?;
    v_lowered = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    v_where = rt::method(&rt::lower(&v_lowered)?, "find", &[rt::lower(&v_flat_fragment)?], &[])?;
    if rt::lt(&v_where, &V::Int(0))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_start = V::Int(0);
    'l1480: for x1479 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::slice(&v_lowered, &V::None, &v_where, &V::None)?], &[])?)? {
        v_match = x1479;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    v_end = V::int(rt::len(&v_lowered)?);
    v_match = rt::b(B::re_search, &[rt::k(K + 285 /* [.!?](?=\\s|$) */).clone(), rt::slice(&v_lowered, &rt::add(&v_where, &V::int(rt::len(&v_flat_fragment)?))?, &V::None, &V::None)?], &[])?;
    if rt::truthy(&v_match) {
        v_end = rt::add(&rt::add(&v_where, &V::int(rt::len(&v_flat_fragment)?))?, &rt::method(&v_match, "end", &[], &[])?)?;
    }
    return Ok(rt::strip(&rt::slice(&v_lowered, &v_start, &v_end, &V::None)?)?);
}
static SIG__the_sentence_around: rt::Sig = rt::Sig { name: "_the_sentence_around", params: &["fragment", "text"], positional: 2, vararg: false, kwarg: false };

/// The first sentence of `text` that carries a figure and says what the figure is of.
///
/// A bare "how much" after "A banana is about 105 calories (a medium one)." is the figure
/// already on the screen. The shared-word reader has nothing to match and the repeat reader
/// framed that sentence as "Same as before: ...", which points at the answer instead of giving
/// it. The sentence itself is the answer, and it is the sentence a how-much line gets.
pub fn _the_sentence_with_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_said = V::Undef;
    'l1483: for x1481 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o1482 = v_text.clone(); if rt::truthy(&o1482) { o1482 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_sentence = x1481;
        v_said = rt::strip(&v_sentence)?;
        if (rt::truthy(&v_said) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), v_said.clone()], &[])?) && (rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 256 /* amount */))?, "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 151 /* money */))?, "search", &[v_said.clone()], &[])?))) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_sentence_with_a_figure: rt::Sig = rt::Sig { name: "_the_sentence_with_a_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply already says how to put this to a person rather than what the thing is.
pub fn _puts_it_to_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_opening = V::Undef;
    v_words = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o1484 = v_reply.clone(); if rt::truthy(&o1484) { o1484 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G__TWO_SENTENCES), "match", &[v_words.clone()], &[])?;
    v_opening = if rt::truthy(&v_found) { rt::method(&v_found, "group", &[V::Int(0)], &[])? } else { v_words.clone() };
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SAYING_IT_TO), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_YOUR_PERSON), "search", &[v_opening.clone()], &[])?))));
}
static SIG__puts_it_to_someone: rt::Sig = rt::Sig { name: "_puts_it_to_someone", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when this line asks what to say rather than what to do (see `compose.fit`).
pub fn _the_ask_is_for_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let r1485: Result<(), rt::Exc> = 't1485: {
        return Ok(rt::tr!('t1485, crate::compose::fit::asks_for_words(&[v_reading.clone()])));
        Ok(())
    };
    if let Err(e1485) = r1485 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_ask_is_for_words: rt::Sig = rt::Sig { name: "_the_ask_is_for_words", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let v_text = rt::cell(a[0].clone());
    let mut v_memory = a[1].clone();
    let mut v_verse = V::Undef;
    let mut v_baked = V::Undef;
    let v_asked = rt::cell(V::Undef);
    let mut v_item = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_outfitted = V::Undef;
    let mut v_attributed = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_another = V::Undef;
    let mut v_priced = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_same = V::Undef;
    let mut v_read = V::Undef;
    let v_understood = rt::cell(V::Undef);
    let mut v_introduction = V::Undef;
    let mut v_intro = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_reread = V::Undef;
    let mut v_left_out = V::Undef;
    let mut v_readied = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_calculated = V::Undef;
    let mut v_began = V::Undef;
    let mut v_helped = V::Undef;
    let v_again = rt::cell(V::Undef);
    let mut v_other = V::Undef;
    let mut v_said = V::Undef;
    let mut v_given_to = V::Undef;
    let mut v_own = V::Undef;
    let mut v_own_said = V::Undef;
    let v_reading = rt::cell(V::Undef);
    let mut v_before = V::Undef;
    let mut v_tones = V::Undef;
    let mut v_short_line = V::Undef;
    let mut v_cooked_ask = V::Undef;
    let v_pointed = rt::cell(V::Undef);
    let mut v_side = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_suits = V::Undef;
    let mut v_without = V::Undef;
    let mut v_named_foods = V::Undef;
    let mut v_cooked = V::Undef;
    let mut v_about_the_food = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_specific = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_ours = V::Undef;
    let mut v_timed = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_announced = V::Undef;
    let v_meal = rt::cell(V::Undef);
    let mut v__meal_entry = V::Undef;
    let mut v__meal_reply = V::Undef;
    let mut v_asks_a_part = V::Undef;
    let mut v_part = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_newer = V::Undef;
    let mut v_newer_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_honest = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_written = V::Undef;
    let mut v_PLAN_FIRST = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_off_topic = V::Undef;
    let v__guard = rt::cell(V::Undef);
    let mut v_keeping = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_beside = V::Undef;
    let mut v_vouched = V::Undef;
    let mut v_head = V::Undef;
    let v_other_food = rt::cell(V::Undef);
    let mut v_defined = V::Undef;
    let mut v_follow_up = V::Undef;
    let mut v_resized = V::Undef;
    let mut v_older = V::Undef;
    let mut v_readings = V::Undef;
    let mut v_handed = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_same_answer = V::Undef;
    let mut v_thing_words = V::Undef;
    let mut v_parting = V::Undef;
    let mut v_about_someone = V::Undef;
    let mut v_PLAN_KINDS = V::Undef;
    let mut v_care = V::Undef;
    let mut v_own_thing = V::Undef;
    let mut v_owed = V::Undef;
    let v_wider = rt::cell(V::Undef);
    let mut v_wider_item = V::Undef;
    let mut v_wider_reply = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_written_out = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_about = V::Undef;
    let mut v_use_up = V::Undef;
    let mut v_followed = V::Undef;
    let mut v_thinking = V::Undef;
    let mut v_kitchen = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_same_line = V::Undef;
    let mut v_move = V::Undef;
    let mut v_framed = V::Undef;
    let mut v_added = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_bare_ask = V::Undef;
    if rt::isa(&v_text.get(), &[B::str]) {
        v_verse = self::_the_verse_said_again(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_verse) {
            return Ok(v_verse.clone());
        }
    }
    if rt::isa(&v_text.get(), &[B::str]) {
        v_baked = crate::memory::baking::written_out(&[v_text.get(), v_memory.clone()])?;
        if (rt::truthy(&v_baked) && !rt::eq(&v_baked, &v_text.get())) {
            v_asked.set(crate::understanding::understand(&[v_baked.clone(), v_memory.clone()])?);
            let w1486 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_asked.get(), "asked")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.get()])?;
            let u1486 = rt::unpack(&w1486, 2)?;
            v_item = u1486[0].clone();
            v_reply = u1486[1].clone();
            if (!rt::is_none(&v_item) && rt::truthy(&v_reply) && !rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone(), V::Int(4)])?)) {
                return Ok(v_reply.clone());
            }
        }
        v_covered = crate::memory::outfit::the_sentence_answered(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_covered) {
            return Ok(v_covered.clone());
        }
        v_outfitted = crate::memory::outfit::written_out(&[v_text.get(), v_memory.clone()])?;
        if (rt::truthy(&v_outfitted) && !rt::eq(&v_outfitted, &v_text.get())) {
            v_asked.set(crate::understanding::understand(&[v_outfitted.clone(), v_memory.clone()])?);
            let w1487 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_asked.get(), "asked")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.get()])?;
            let u1487 = rt::unpack(&w1487, 2)?;
            v_item = u1487[0].clone();
            v_reply = u1487[1].clone();
            if (!rt::is_none(&v_item) && rt::truthy(&v_reply) && !rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone(), V::Int(4)])?)) {
                return Ok(v_reply.clone());
            }
        }
        v_attributed = crate::memory::topics::attribute_of_the_thing(&[v_text.get(), v_memory.clone()])?;
        if (rt::truthy(&v_attributed) && !rt::eq(&v_attributed, &v_text.get())) {
            v_asked.set(crate::understanding::understand(&[v_attributed.clone(), v_memory.clone()])?);
            let w1488 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_asked.get(), "asked")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.get()])?;
            let u1488 = rt::unpack(&w1488, 2)?;
            v_item = u1488[0].clone();
            v_reply = u1488[1].clone();
            if (!rt::is_none(&v_item) && rt::truthy(&v_reply)) {
                if rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone(), V::Int(4)])?) {
                    return Ok(rt::method(&crate::compose::pick(&[rt::g(crate::memory::again::n::G_SHORT_AGAIN), v_memory.clone(), v_text.get()])?, "format", &[], &[("reply", v_reply.clone())])?);
                }
                return Ok(rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?);
            }
        }
    }
    if (rt::isa(&v_text.get(), &[B::str]) && rt::truthy(&crate::memory::trips::the_bag_beats_the_list(&[v_text.get(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_only_the_office(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::isa(&v_text.get(), &[B::str]) {
        v_verdict = crate::knowledge::shopping::the_verdict_on_a_present(&[v_memory.clone(), crate::understanding::understand(&[v_text.get(), v_memory.clone()])?])?;
        if rt::truthy(&v_verdict) {
            return Ok(v_verdict.clone());
        }
        v_longer = crate::knowledge::entertainment::the_verse_longer(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_longer) {
            return Ok(v_longer.clone());
        }
        v_another = crate::knowledge::entertainment::the_next_verse(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_another) {
            return Ok(v_another.clone());
        }
    }
    if (rt::isa(&v_text.get(), &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_LIMIT_SHAPE), "search", &[v_text.get()], &[])?)) {
        v_priced = self::_the_present_with_a_price(&[v_text.get(), crate::understanding::understand(&[v_text.get(), v_memory.clone()])?, v_memory.clone()])?;
        if rt::truthy(&v_priced) {
            return Ok(v_priced.clone());
        }
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers") && rt::isa(&rt::get(&v_memory, rt::k(K + 26 /* understood */))?, &[B::dict]) && rt::truthy(&crate::memory::topics::asks_only(&[rt::index(&v_memory, rt::k(K + 26 /* understood */))?])?) && !rt::truthy(&rt::get(&rt::index(&v_memory, rt::k(K + 26 /* understood */))?, rt::k(K + 153 /* change_of_subject */))?) && rt::contains(rt::k(K + 150), &crate::memory::narrow::kind_of(&[v_text.get()])?)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 286 /* \\bhow much\\b */).clone(), rt::str(&{ let o1489 = v_text.get(); if rt::truthy(&o1489) { o1489 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 287 /* \\b(?:cost|costs|costing|price|prices|charge|charges)\\b */).clone(), rt::str(&{ let o1490 = v_text.get(); if rt::truthy(&o1490) { o1490 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?)) {
        v_stated = crate::memory::topics::same_as_before(&[rt::index(&v_memory, rt::k(K + 26 /* understood */))?, v_memory.clone()])?;
        if (rt::truthy(&v_stated) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), rt::str(&v_stated)], &[])?) && !rt::eq(&crate::memory::narrow::flat(&[v_stated.clone()])?, &crate::memory::narrow::flat(&[{ let o1491 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1491) { o1491 } else { rt::k(K + 0 /*  */).clone() } }])?) && (rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 151 /* money */))?, "search", &[v_stated.clone()], &[])?) || rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 256 /* amount */))?, "search", &[v_stated.clone()], &[])?))) {
            if rt::truthy(&rt::method(&rt::g(n::G__REPEAT_OPENS), "match", &[rt::str(&v_stated)], &[])?) {
                v_stated = rt::method(&rt::method(&rt::g(n::G__REPEAT_OPENS), "sub", &[rt::k(K + 0 /*  */).clone(), rt::str(&v_stated)], &[])?, "lstrip", &[rt::k(K + 288 /*  :,- */).clone()], &[])?;
            }
            v_whole = self::_the_sentence_around(&[v_stated.clone(), { let o1492 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1492) { o1492 } else { rt::k(K + 0 /*  */).clone() } }])?;
            if (rt::truthy(&v_whole) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\d */).clone(), rt::slice(&v_whole, &V::int(rt::len(&v_stated)?), &V::None, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__REPEAT_OPENS), "match", &[v_whole.clone()], &[])?)) {
                return Ok(v_whole.clone());
            }
            return Ok(v_stated.clone());
        }
        v_same = if rt::truthy(&rt::method(&rt::g(n::G__A_BARE_MEASURE), "fullmatch", &[rt::strip(&rt::str(&{ let o1493 = v_text.get(); if rt::truthy(&o1493) { o1493 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) { self::_the_sentence_with_a_figure(&[crate::memory::last_bot(&[v_memory.clone()])?])? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::truthy(&v_same) && !rt::truthy(&rt::method(&rt::g(n::G__REPEAT_OPENS), "match", &[v_same.clone()], &[])?)) {
            return Ok(v_same.clone());
        }
    }
    if rt::truthy(&self::_asks_who_the_bot_is(&[rt::get(&v_memory, rt::k(K + 26 /* understood */))?, v_text.get()])?) {
        return Ok(V::None);
    }
    if (rt::isa(&v_text.get(), &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_PLAN_RECALL), "search", &[v_text.get()], &[])?) && rt::truthy(&self::_keeps_a_plan(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::limit::reads_the_answer(&[v_text.get(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::tried::might_be_a_report(&[v_text.get()])?) && rt::truthy(&crate::memory::tried::pool_for(&[v_text.get(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::returned::pool_for(&[v_text.get(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::narrow::only_a_length(&[v_text.get()])?) && rt::truthy(&crate::memory::ack::reply(&[v_text.get(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::facts::a_name_picked(&[v_text.get(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::lookup::about_the_chat(&[v_text.get()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::taste::asks_about_a_taste(&[self::_the_line_as_said(&[v_text.get()])?])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::recall::ask(&[v_text.get(), V::Bool(false)])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[self::_flat(&[v_text.get()])?], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::taste::only_a_taste(&[self::_the_line_as_said(&[v_text.get()])?])?) && !rt::truthy(&self::_a_pick_is_asked(&[v_text.get()])?)) {
        v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 26 /* understood */))? } else { V::None };
        if !rt::isa(&v_read, &[B::dict]) {
            v_read = crate::understanding::understand(&[v_text.get(), v_memory.clone()])?;
        }
        if !(rt::truthy(&crate::knowledge::dishes::has_a_diet_reply(&[v_memory.clone(), v_read.clone()])?) || rt::truthy(&crate::knowledge::dishes::has_a_dislike_reply(&[v_memory.clone(), v_read.clone()])?) || rt::truthy(&self::_a_choice_with_one_thing_left_out(&[v_text.get()])?)) {
            return Ok(V::None);
        }
    }
    v_understood.set(rt::get(&v_memory, rt::k(K + 26 /* understood */))?);
    if !rt::isa(&v_understood.get(), &[B::dict]) {
        v_understood.set(crate::understanding::understand(&[v_text.get(), v_memory.clone()])?);
    }
    v_introduction = crate::memory::topics::introduction_question(&[v_text.get(), v_memory.clone()])?;
    if rt::truthy(&v_introduction) {
        v_intro = crate::understanding::understand(&[v_introduction.clone(), v_memory.clone()])?;
        let w1494 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_intro = v_intro.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[v_intro.clone(), V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_intro.clone()])?;
        let u1494 = rt::unpack(&w1494, 2)?;
        v_item = u1494[0].clone();
        v_reply = u1494[1].clone();
        if !rt::is_none(&v_item) {
            return Ok(v_reply.clone());
        }
    }
    if rt::truthy(&self::_the_food_they_do_not_eat(&[v_text.get(), v_understood.get()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_store_keeps_the_line(&[v_text.get(), v_understood.get()])?) {
        return Ok(V::None);
    }
    if (rt::isa(&v_text.get(), &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_RECALL), "search", &[v_text.get()], &[])?) && !rt::truthy(&crate::memory::recall::asks_for_a_word(&[v_text.get()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_bare_thanks(&[v_understood.get()])?) {
        v_rest = if rt::isa(&v_text.get(), &[B::str]) { crate::memory::repeat::after_an_ack(&[v_text.get()])? } else { rt::k(K + 0 /*  */).clone() };
        v_reread = if rt::truthy(&v_rest) { crate::understanding::understand(&[v_rest.clone(), V::None])? } else { V::None };
        if (!rt::isa(&v_reread, &[B::dict]) || rt::truthy(&rt::get(&v_reread, rt::k(K + 289 /* agrees_to_try */))?) || rt::contains(rt::k(K + 290), &rt::get(&v_reread, rt::k(K + 29 /* kind */))?)?) {
            return Ok(V::None);
        }
        let p1495_0 = v_rest.clone();
        let p1495_1 = v_reread.clone();
        v_text.set(p1495_0);
        v_understood.set(p1495_1);
    }
    v_left_out = crate::knowledge::freshness::says_a_food_was_left_out(&[v_text.get()])?;
    if !rt::truthy(&v_left_out) {
        v_verdict = crate::knowledge::freshness::the_still_ok_follow_up(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_verdict) {
            return Ok(v_verdict.clone());
        }
    }
    if (!rt::truthy(&v_left_out) && rt::eq_str(&crate::knowledge::dishes::ask_kind(&[{ let o1497 = v_understood.get(); if rt::truthy(&o1497) { o1497 } else { V::dict(rt::Dict::default()) } }])?, "done")) {
        v_readied = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.get()])?;
        if (rt::isa(&v_readied, &[B::str]) && rt::truthy(&rt::strip(&v_readied)?)) {
            return Ok(v_readied.clone());
        }
    }
    if (!rt::truthy(&v_left_out) && rt::truthy(&self::_a_dish_was_offered(&[v_memory.clone()])?)) {
        v_planned = crate::knowledge::cooking_more::follow_up(&[v_understood.get(), v_memory.clone()])?;
        if (rt::isa(&v_planned, &[B::str]) && rt::truthy(&rt::strip(&v_planned)?)) {
            return Ok(v_planned.clone());
        }
    }
    if rt::truthy(&self::_someones_else_diet(&[v_text.get(), v_memory.clone(), v_understood.get()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_about_their_taste(&[v_text.get()])?) {
        return Ok(V::None);
    }
    v_calculated = crate::knowledge::maths::solve(&[v_text.get(), v_understood.get(), v_memory.clone()])?;
    if (rt::isa(&v_calculated, &[B::str]) && rt::truthy(&rt::strip(&v_calculated)?)) {
        return Ok(v_calculated.clone());
    }
    if rt::truthy(&self::_filling_in_an_emergency(&[v_understood.get(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_began = crate::memory::onset::reply(&[v_text.get(), v_memory.clone()])?;
    if rt::truthy(&v_began) {
        return Ok(v_began.clone());
    }
    v_helped = self::_something_for(&[v_text.get()])?;
    if rt::truthy(&v_helped) {
        v_again.set(crate::understanding::understand(&[rt::add(rt::k(K + 292 /* what helps  */), &v_helped)?, v_memory.clone()])?);
        let w1498 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_again = v_again.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[rt::bound(&v_again.get(), "again")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_again.get()])?;
        let u1498 = rt::unpack(&w1498, 2)?;
        v_other = u1498[0].clone();
        v_said = u1498[1].clone();
        if (!rt::is_none(&v_other) && rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            v_given_to = rt::method(&rt::g(n::G_SOMETHING_FOR_GIVEN_TO), "search", &[rt::lower(&self::_flat(&[v_text.get()])?)?], &[])?;
            if rt::truthy(&v_given_to) {
                let w1499 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_understood = v_understood.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_reject = a[0].clone();
                Ok(crate::knowledge::lookup::find(&[rt::bound(&v_understood.get(), "understood")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_understood.get()])?;
                let u1499 = rt::unpack(&w1499, 2)?;
                v_own = u1499[0].clone();
                v_own_said = u1499[1].clone();
                if (!rt::is_none(&v_own) && !rt::is(&v_own, &v_other) && rt::isa(&v_own_said, &[B::str]) && rt::truthy(&rt::strip(&v_own_said)?) && rt::truthy(&self::_keyed_on_the_person(&[v_own.clone(), rt::method(&v_given_to, "group", &[V::Int(1)], &[])?])?)) {
                    return Ok(v_own_said.clone());
                }
            }
            return Ok(v_said.clone());
        }
    }
    v_planned = if rt::truthy(&v_left_out) { V::None } else { { let o1500 = crate::knowledge::cooking_more::follow_up(&[v_understood.get(), v_memory.clone()])?; if rt::truthy(&o1500) { o1500 } else { crate::knowledge::cooking_more::first_plan(&[v_understood.get(), v_memory.clone()])? } } };
    if (rt::isa(&v_planned, &[B::str]) && rt::truthy(&rt::strip(&v_planned)?)) {
        return Ok(v_planned.clone());
    }
    v_reading.set(self::_without_names(&[v_understood.get()])?);
    v_asked.set(self::_reword_ask(&[v_text.get()])?);
    if !rt::is_none(&v_asked.get()) {
        if !rt::truthy(&v_asked.get()) {
            v_before = self::_last_rewrite(&[v_memory.clone()])?;
            if rt::is_none(&v_before) {
                return Ok(rt::k(K + 293).clone());
            }
            let w1501 = v_before.clone();
            let u1501 = rt::unpack(&w1501, 2)?;
            v_asked.set(u1501[0].clone());
            v_tones = u1501[1].clone();
            return Ok(self::_rewritten(&[v_asked.get(), rt::bit_or(&v_tones, &self::_tone_of(&[v_text.get()])?)?, V::Bool(true)])?);
        }
        return Ok(self::_rewritten(&[v_asked.get(), self::_tone_of(&[v_text.get()])?, V::Bool(false)])?);
    }
    v_short_line = V::Bool(rt::le(&V::int(rt::len(&rt::split(&self::_flat(&[v_text.get()])?)?)?), &V::Int(4))?);
    if (rt::truthy(&v_short_line) && rt::truthy(&rt::method(&rt::g(n::G_CONTINUED), "search", &[self::_flat(&[v_text.get()])?], &[])?)) {
        v_before = self::_last_rewrite(&[v_memory.clone()])?;
        if !rt::is_none(&v_before) {
            let w1502 = v_before.clone();
            let u1502 = rt::unpack(&w1502, 2)?;
            v_asked.set(u1502[0].clone());
            v_tones = u1502[1].clone();
            return Ok(self::_rewritten(&[v_asked.get(), rt::bit_or(&v_tones, &self::_tone_of(&[v_text.get()])?)?, V::Bool(true)])?);
        }
    }
    v_own = self::_own_thing(&[v_understood.get()])?;
    v_cooked_ask = self::_a_cooking_ask_after_a_keeping_answer(&[v_understood.get(), v_memory.clone()])?;
    if rt::truthy(&v_cooked_ask) {
        return Ok(v_cooked_ask.clone());
    }
    v_pointed.set(crate::knowledge::cooking::pointed(&[v_memory.clone(), v_understood.get()])?);
    if (!rt::is_none(&v_pointed.get()) && rt::truthy(&crate::memory::topics::pairing(&[v_text.get()])?) && rt::truthy(&rt::method(&rt::g(crate::knowledge::cooking::n::G_SIDE_ASKS), "search", &[rt::lower(&self::_flat(&[v_text.get()])?)?], &[])?)) {
        v_side = crate::knowledge::cooking::side_for(&[v_memory.clone(), self::_flat(&[v_text.get()])?])?;
        if rt::truthy(&v_side) {
            return Ok(v_side.clone());
        }
    }
    if !rt::is_none(&v_pointed.get()) {
        v_said = V::tuple({ let mut l1503: Vec<V> = Vec::new();
        for x1504 in rt::iter(&{ let o1506 = crate::knowledge::cooking::recent_replies(&[v_memory.clone(), V::Int(2)])?; if rt::truthy(&o1506) { o1506 } else { V::tuple(vec![{ let o1505 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1505) { o1505 } else { rt::k(K + 0 /*  */).clone() } }]) } })? {
        let v_text = x1504;
        if !rt::truthy(&v_text) { continue; }
        l1503.push(v_text.clone());
        }
l1503 });
        v_picked = { let o1507 = crate::knowledge::cooking::dish(&[v_pointed.get(), v_said.clone(), V::None])?; if rt::truthy(&o1507) { o1507 } else { crate::knowledge::cooking::meal(&[v_pointed.get(), V::Bool(false), V::None, V::None, V::None, V::None, v_said.clone(), V::Bool(true)])? } };
        if (!(rt::isa(&v_picked, &[B::str]) && rt::truthy(&rt::strip(&v_picked)?)) && !rt::truthy(&rt::get(&v_pointed.get(), rt::k(K + 294 /* new_dish_only */))?)) {
            v_picked = crate::knowledge::cooking::dish(&[v_pointed.get(), rt::default(crate::knowledge::cooking::n::G_dish, 1), V::None])?;
            if !(rt::isa(&v_picked, &[B::str]) && rt::truthy(&rt::strip(&v_picked)?)) {
                v_again.set(crate::knowledge::cooking::meal(&[v_pointed.get(), V::Bool(false), V::None, V::None, V::None, V::None, rt::default(crate::knowledge::cooking::n::G_meal, 6), V::Bool(false)])?);
                if (rt::isa(&v_again.get(), &[B::str]) && rt::truthy(&rt::strip(&v_again.get())?)) {
                    v_picked = if rt::contains(&v_said, &v_again.get())? { rt::add(&rt::add(rt::k(K + 295 /* The one I'd go back to:  */), &rt::lower(&rt::index(&v_again.get(), &V::Int(0))?)?)?, &rt::slice(&v_again.get(), &V::Int(1), &V::None, &V::None)?)? } else { v_again.get() };
                }
            }
        }
        if (rt::isa(&v_picked, &[B::str]) && rt::truthy(&rt::strip(&v_picked)?) && !rt::truthy(&crate::knowledge::cooking::unusable(&[v_picked.clone(), v_pointed.get()])?)) {
            return Ok(v_picked.clone());
        }
    }
    v_suits = crate::knowledge::cooking::suits_them(&[v_understood.get(), v_memory.clone()])?;
    if (rt::isa(&v_suits, &[B::str]) && rt::truthy(&rt::strip(&v_suits)?)) {
        return Ok(v_suits.clone());
    }
    v_without = crate::knowledge::cooking::a_dinner_without(&[v_understood.get(), v_memory.clone()])?;
    if (rt::isa(&v_without, &[B::str]) && rt::truthy(&rt::strip(&v_without)?)) {
        return Ok(v_without.clone());
    }
    v_named_foods = crate::knowledge::cooking::ingredients(&[v_reading.get()])?;
    if (rt::gt(&V::int(rt::len(&v_named_foods)?), &V::Int(1))? && !rt::truthy(&crate::knowledge::cooking_more::asks_a_food_fact(&[v_understood.get()])?)) {
        v_cooked = { let o1508 = crate::knowledge::cooking::dish(&[v_understood.get(), v_memory.clone(), V::None])?; if rt::truthy(&o1508) { o1508 } else { crate::knowledge::cooking::meal(&[v_understood.get(), V::Bool(false), V::None, V::None, V::None, v_memory.clone(), rt::default(crate::knowledge::cooking::n::G_meal, 6), V::Bool(false)])? } };
        if (rt::isa(&v_cooked, &[B::str]) && rt::truthy(&rt::strip(&v_cooked)?) && !rt::truthy(&crate::knowledge::cooking::unusable(&[v_cooked.clone(), v_understood.get()])?)) {
            return Ok(v_cooked.clone());
        }
    }
    v_about_the_food = self::_keeping_about_the_food_there(&[v_memory.clone(), v_understood.get()])?;
    if rt::truthy(&v_about_the_food) {
        return Ok(v_about_the_food.clone());
    }
    v_amount = self::_amount_asked(&[v_text.get(), v_memory.clone()])?;
    if rt::truthy(&v_amount) {
        return Ok(v_amount.clone());
    }
    v_again.set(self::_the_amount_they_named_again(&[v_text.get(), v_memory.clone()])?);
    if rt::truthy(&v_again.get()) {
        return Ok(v_again.get());
    }
    if (rt::truthy(&crate::knowledge::cooking::keeping_ask(&[v_understood.get()])?) && rt::truthy(&self::_asks_storing(&[v_memory.clone()])?)) {
        v_specific = self::_keeping_entry(&[v_text.get(), v_memory.clone(), self::_keeping_thing(&[v_memory.clone()])?, V::Bool(true)])?;
        if (rt::isa(&v_specific, &[B::str]) && rt::truthy(&rt::strip(&v_specific)?)) {
            v_planned = self::_the_plan_keeps(&[v_understood.get(), v_memory.clone()])?;
            if (rt::truthy(&v_planned) && !rt::eq(&self::_opening(&[v_planned.clone(), V::Int(8)])?, &self::_opening(&[v_specific.clone(), V::Int(8)])?)) {
                return Ok(v_planned.clone());
            }
            return Ok(v_specific.clone());
        }
    }
    v_kept = crate::knowledge::cooking::keeping_followup(&[v_understood.get(), v_memory.clone()])?;
    if (rt::isa(&v_kept, &[B::str]) && rt::truthy(&rt::strip(&v_kept)?)) {
        v_specific = self::_keeping_entry(&[v_text.get(), v_memory.clone(), V::None, V::Bool(false)])?;
        if (rt::isa(&v_specific, &[B::str]) && rt::truthy(&rt::strip(&v_specific)?)) {
            return Ok(v_specific.clone());
        }
        v_planned = self::_the_plan_keeps(&[v_understood.get(), v_memory.clone()])?;
        if rt::truthy(&v_planned) {
            return Ok(v_planned.clone());
        }
        return Ok(v_kept.clone());
    }
    v_ours = self::_the_dish_time(&[v_understood.get(), v_memory.clone()])?;
    if rt::truthy(&v_ours) {
        return Ok(v_ours.clone());
    }
    v_timed = crate::knowledge::cooking::timing_followup(&[v_understood.get(), v_memory.clone()])?;
    if (rt::isa(&v_timed, &[B::str]) && rt::truthy(&rt::strip(&v_timed)?)) {
        return Ok(v_timed.clone());
    }
    v_repaired = self::_the_machine_follow_up(&[v_text.get(), v_reading.get(), v_memory.clone()])?;
    if rt::truthy(&v_repaired) {
        return Ok(v_repaired.clone());
    }
    if !rt::truthy(&self::_care_holds(&[v_text.get(), v_memory.clone()])?) {
        v_announced = crate::knowledge::dishes::announced_part(&[v_memory.clone(), v_understood.get()])?;
        if rt::truthy(&v_announced) {
            return Ok(v_announced.clone());
        }
    }
    v_meal.set(crate::memory::topics::meal_follow_up(&[v_understood.get(), v_memory.clone()])?);
    if !rt::is_none(&v_meal.get()) {
        let w1509 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_meal = v_meal.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[rt::bound(&v_meal.get(), "meal")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_meal.get()])?;
        let u1509 = rt::unpack(&w1509, 2)?;
        v__meal_entry = u1509[0].clone();
        v__meal_reply = u1509[1].clone();
        if rt::truthy(&v__meal_reply) {
            return Ok(v__meal_reply.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PERIOD), "search", &[rt::str(&{ let o1510 = v_text.get(); if rt::truthy(&o1510) { o1510 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        v_asks_a_part = V::Bool(false);
    } else {
        v_asks_a_part = V::Bool(!(rt::truthy(&v_own) && rt::truthy(&self::_new_thing(&[v_own.clone(), self::_the_run_said(&[v_memory.clone(), { let o1511 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1511) { o1511 } else { rt::k(K + 0 /*  */).clone() } }])?])?) && !rt::truthy(&crate::memory::topics::asks_only(&[v_understood.get()])?)));
    }
    if (rt::truthy(&v_asks_a_part) && rt::truthy(&crate::memory::named::asks_a_part_of_the_trip(&[v_text.get(), v_memory.clone()])?)) {
        v_asks_a_part = V::Bool(false);
    }
    if (rt::truthy(&v_asks_a_part) && rt::truthy(&crate::memory::topics::answer_about(&[v_text.get(), v_memory.clone()])?)) {
        v_asks_a_part = V::Bool(false);
    }
    if (rt::truthy(&v_asks_a_part) && !rt::is_none(&crate::knowledge::lookup::find(&[v_understood.get(), V::None, V::None, V::Bool(false)])?) && rt::truthy(&rt::get(&v_understood.get(), rt::k(K + 74 /* entities */))?)) {
        v_asks_a_part = V::Bool(false);
    }
    v_part = if rt::truthy(&v_asks_a_part) { self::_part_asked(&[v_text.get(), v_memory.clone()])? } else { V::None };
    if (rt::truthy(&v_part) && rt::truthy(&crate::knowledge::cooking::keeping_ask(&[v_understood.get()])?) && !rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[v_part.clone()], &[])?)) {
        v_part = V::None;
    }
    if rt::truthy(&v_part) {
        return Ok(self::_the_part_said_again(&[v_part.clone(), v_text.get(), v_understood.get(), v_memory.clone()])?);
    }
    v_again.set(self::_the_plan_said_again(&[v_understood.get(), v_text.get(), v_memory.clone()])?);
    if rt::truthy(&v_again.get()) {
        return Ok(v_again.get());
    }
    v_earlier = self::_last_answer(&[v_memory.clone()])?;
    if (rt::truthy(&v_earlier) && rt::truthy(&crate::memory::narrow::kind_of(&[v_text.get()])?) && rt::truthy(&self::_names_a_property(&[v_text.get()])?) && rt::truthy(&self::_only_a_property(&[crate::memory::topics::keywords(&[v_text.get()])?])?) && !rt::truthy(&self::_a_property_word_names_a_thing(&[v_text.get()])?) && !rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_text.get()], &[])?)) {
        v_plan = self::_the_plan_for(&[v_text.get(), v_memory.clone(), v_understood.get()])?;
        if rt::truthy(&v_plan) {
            return Ok(v_plan.clone());
        }
        v_subject = crate::memory::topics::subject(&[v_memory.clone()])?;
        let w1512 = if rt::truthy(&v_earlier) { self::_the_answer_from_thing(&[v_text.get(), v_subject.clone(), v_memory.clone()])? } else { rt::k(K + 141).clone() };
        let u1512 = rt::unpack(&w1512, 2)?;
        v_found = u1512[0].clone();
        v_said = u1512[1].clone();
        if !rt::is_none(&v_found) {
            'l1514: for x1513 in rt::iter(&self::_the_things_to_try(&[v_understood.get(), v_memory.clone()])?)? {
                v_thing = x1513;
                if rt::eq(&v_thing, &v_subject) {
                    break 'l1514;
                }
                let w1515 = self::_the_answer_from_thing(&[v_text.get(), v_thing.clone(), v_memory.clone()])?;
                let u1515 = rt::unpack(&w1515, 2)?;
                v_newer = u1515[0].clone();
                v_newer_said = u1515[1].clone();
                if !rt::is_none(&v_newer) {
                    return Ok(v_newer_said.clone());
                }
            }
            return Ok(v_said.clone());
        }
        v_words = rt::b(B::set, &[crate::memory::topics::keywords(&[v_text.get()])?], &[])?;
        v_keys = rt::b(B::set, &[{ let o1516 = rt::get(&v_earlier, rt::k(K + 38 /* keys */))?; if rt::truthy(&o1516) { o1516 } else { rt::k(K + 8).clone() } }], &[])?;
        if (!rt::truthy(&v_words) || !rt::le(&v_words, &v_keys)?) {
            if !rt::truthy(&self::_asks_only_the_length(&[v_text.get()])?) {
                return Ok(V::None);
            }
            v_part = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
            if rt::truthy(&v_part) {
                return Ok(v_part.clone());
            }
            v_honest = self::_figure_missing(&[{ let o1517 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o1517) { o1517 } else { rt::k(K + 0 /*  */).clone() } }, v_text.get()])?;
            if rt::truthy(&v_honest) {
                return Ok(v_honest.clone());
            }
            return Ok(V::None);
        }
        v_fuller = self::_with_subject(&[v_text.get(), v_memory.clone(), V::None])?;
        if rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text.get())?) {
            v_fuller = if rt::truthy(&crate::memory::topics::written_out(&[v_text.get(), v_memory.clone()])?) { v_text.get() } else { self::_about_subject(&[v_text.get(), v_memory.clone(), V::None])? };
        }
        v_same = if !rt::eq(&rt::strip(&v_fuller)?, &rt::strip(&v_text.get())?) { crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?, V::None, V::None, V::Bool(false)])? } else { V::None };
        if (rt::is_none(&v_same) || !rt::truthy(&self::_is_about(&[v_same.clone(), crate::memory::topics::subject(&[v_memory.clone()])?])?)) {
            v_written = self::_written_ask_with_an_answer(&[v_text.get(), v_memory.clone()])?;
            if rt::truthy(&v_written) {
                v_fuller = v_written.clone();
            } else {
                if !rt::truthy(&self::_asks_only_the_length(&[v_text.get()])?) {
                    return Ok(V::None);
                }
                v_part = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
                if rt::truthy(&v_part) {
                    return Ok(v_part.clone());
                }
                v_honest = self::_figure_missing(&[{ let o1518 = rt::get(&v_earlier, rt::k(K + 6 /* reply */))?; if rt::truthy(&o1518) { o1518 } else { rt::k(K + 0 /*  */).clone() } }, v_text.get()])?;
                if rt::truthy(&v_honest) {
                    return Ok(v_honest.clone());
                }
                return Ok(V::None);
            }
        }
        v_reading.set(crate::understanding::understand(&[v_fuller.clone(), v_memory.clone()])?);
    }
    v_PLAN_FIRST = rt::k(K + 296).clone();
    v_kind = crate::knowledge::dishes::ask_kind(&[v_understood.get()])?;
    v_words = V::set({ let mut t1519 = rt::Set::default();
    for x1520 in rt::iter(&{ let o1521 = rt::get(&v_understood.get(), rt::k(K + 81 /* words */))?; if rt::truthy(&o1521) { o1521 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1520;
    let y1519 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t1519, y1519)?;
    }
t1519 });
    if (rt::eq_str(&v_kind, "keep") && rt::meets(&v_words, &rt::const_set(rt::k(K + 165), true))?) {
        if (rt::truthy(&self::_the_plan_answers_this(&[v_memory.clone()])?) || rt::truthy(&self::_cooked_thing(&[v_memory.clone()])?)) {
            let z1522 = rt::k(K + 297).clone();
            rt::iadd(&mut v_PLAN_FIRST, &z1522)?;
        }
    }
    if (rt::eq_str(&v_kind, "temp") && rt::truthy(&self::_the_plan_answers_this(&[v_memory.clone()])?) && rt::truthy(&self::_says_line(&[v_text.get(), rt::g(n::G__OVEN_WORDS)])?) && !rt::truthy(&self::_says_line(&[v_text.get(), rt::g(n::G__OVEN_CHECK_WORDS)])?)) {
        let z1523 = rt::k(K + 299).clone();
        rt::iadd(&mut v_PLAN_FIRST, &z1523)?;
        if (rt::truthy(&v_own) && rt::contains(&rt::g(n::G__PROPERTY_WORDS), &rt::lower(&rt::str(&v_own))?)?) {
            v_own = V::None;
        }
    }
    if (!rt::truthy(&v_own) && rt::contains(&v_PLAN_FIRST, &v_kind)? && !rt::truthy(&self::_care_holds(&[v_text.get(), v_memory.clone()])?)) {
        v_plan = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.get()])?;
        if rt::truthy(&v_plan) {
            return Ok(v_plan.clone());
        }
    }
    v_off_topic = self::_off_the_topic(&[v_understood.get(), v_memory.clone()])?;
    v__guard.set({ static SIG: rt::Sig = rt::Sig { name: "_guard", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_off_topic = v_off_topic.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    if (!rt::truthy(&rt::index(&v_off_topic, &V::Int(1))?) && !rt::truthy(&rt::index(&v_off_topic, &V::Int(2))?)) {
        return Ok(v_reject.clone());
    }
    return Ok({ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_off_topic = v_off_topic.clone(); let v_reject = v_reject.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok({ let o1524 = rt::call(&v_reject.clone(), &[v_one.clone()], &[])?; if rt::truthy(&o1524) { o1524 } else { self::_from_another_domain(&[v_one.clone(), v_off_topic.clone()])? } })
}) });
}) });
    v_keeping = self::_keeping_reader(&[v_reading.get(), v_memory.clone()])?;
    let w1525 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_keeping = v_keeping.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reject = a[0].clone();
    Ok(rt::call(&v_keeping.clone(), &[rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?], &[])?)
}) }, v_memory.clone(), v_reading.get()])?;
    let u1525 = rt::unpack(&w1525, 2)?;
    v_item = u1525[0].clone();
    v_reply = u1525[1].clone();
    if (!rt::is_none(&v_item) && rt::eq(&rt::getattr(&v_item, "id")?, &rt::g(n::G_KEEPING_FROM_THE_ANSWER))) {
        return Ok(v_reply.clone());
    }
    if (!rt::truthy(&v_own) && rt::eq_str(&rt::get(&{ let o1527 = v_understood.get(); if rt::truthy(&o1527) { o1527 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 29 /* kind */))?, "statement")) {
        v_detail = self::_a_detail_answered(&[v_text.get(), v_memory.clone()])?;
        if !rt::is_none(&v_detail) {
            return Ok(v_detail.clone());
        }
        v_figure = self::_a_figure_the_answer_has(&[v_text.get(), v_memory.clone()])?;
        if !rt::is_none(&v_figure) {
            return Ok(v_figure.clone());
        }
    }
    if !rt::truthy(&v_own) {
        v_beside = crate::memory::topics::the_thing_a_detail_belongs_to(&[v_understood.get(), v_memory.clone()])?;
        if !rt::is_none(&v_beside) {
            v_vouched = crate::knowledge::lookup::find(&[v_beside.clone(), V::None, V::None, V::Bool(false)])?;
            let w1528 = self::_offer(&[self::_keeping_reader(&[v_beside.clone(), v_memory.clone()])?, v_memory.clone(), v_beside.clone()])?;
            let u1528 = rt::unpack(&w1528, 2)?;
            v_other = u1528[0].clone();
            v_said = u1528[1].clone();
            if (!rt::is_none(&v_other) && !rt::is_none(&v_vouched) && !rt::eq(&rt::b(B::getattr_, &[v_other.clone(), rt::k(K + 47 /* key */).clone(), V::None], &[])?, &rt::b(B::getattr_, &[v_vouched.clone(), rt::k(K + 47 /* key */).clone(), V::None], &[])?)) {
                let p1529_0 = V::None;
                let p1529_1 = rt::k(K + 0 /*  */).clone();
                v_other = p1529_0;
                v_said = p1529_1;
            }
            if !rt::is_none(&v_other) {
                if (rt::truthy(&self::_said_before(&[v_said.clone(), v_memory.clone(), V::Int(3)])?) || rt::truthy(&self::_already_said(&[v_said.clone(), v_memory.clone(), V::Int(3)])?)) {
                    v_again.set(self::_the_detail_said_again(&[v_said.clone(), v_text.get(), v_memory.clone()])?);
                    if rt::truthy(&v_again.get()) {
                        let _ = crate::memory::topics::remember_answer(&[v_memory.clone(), v_said.clone(), self::_key_words(&[v_other.clone()])?])?;
                        let _ = self::_remember_answer(&[v_memory.clone(), v_other.clone(), v_said.clone(), rt::default(n::G__remember_answer, 3)])?;
                        return Ok(v_again.get());
                    }
                }
                if !rt::eq(&rt::b(B::getattr_, &[v_other.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?, &rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 84 /* id */).clone(), V::None], &[])?) {
                    let p1530_0 = v_other.clone();
                    let p1530_1 = v_said.clone();
                    let p1530_2 = v_beside.clone();
                    v_item = p1530_0;
                    v_reply = p1530_1;
                    v_reading.set(p1530_2);
                }
            }
        }
    }
    if (!rt::is_none(&v_item) && !rt::truthy(&v_own)) {
        v_head = self::_head_thing(&[crate::memory::topics::subject(&[v_memory.clone()])?])?;
        v_other_food.set(self::_names_another_food(&[v_understood.get(), rt::lower(&rt::str(&{ let o1531 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1531) { o1531 } else { rt::k(K + 0 /*  */).clone() } }))?])?);
        v_defined = self::_a_definition_of_the_entry(&[v_text.get(), v_item.clone()])?;
        if (rt::truthy(&v_head) && !rt::truthy(&v_other_food.get()) && !rt::truthy(&v_defined) && !rt::truthy(&self::_is_about(&[v_item.clone(), v_head.clone()])?)) {
            let w1532 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(self::_in_context(&[rt::bound(&v_text.get(), "text")?, v_memory.clone(), rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?])?)
}) }, v_memory.clone(), v_reading.get()])?;
            let u1532 = rt::unpack(&w1532, 2)?;
            v_other = u1532[0].clone();
            v_said = u1532[1].clone();
            if !rt::is_none(&v_other) {
                let p1533_0 = v_other.clone();
                let p1533_1 = v_said.clone();
                v_item = p1533_0;
                v_reply = p1533_1;
            }
        }
    }
    if (!rt::is_none(&v_item) && !rt::truthy(&v_own) && !rt::truthy(&self::_about_the_talk(&[v_item.clone(), v_text.get(), v_memory.clone(), v_reading.get()])?)) {
        let p1534_0 = V::None;
        let p1534_1 = V::None;
        v_item = p1534_0;
        v_reply = p1534_1;
    }
    v_follow_up = V::Bool(false);
    if rt::is_none(&v_item) {
        v_resized = crate::memory::resize::rewritten(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_resized) {
            v_again.set(crate::understanding::understand(&[v_resized.clone(), v_memory.clone()])?);
            v_calculated = crate::knowledge::maths::solve(&[v_resized.clone(), v_again.get(), v_memory.clone()])?;
            if (rt::isa(&v_calculated, &[B::str]) && rt::truthy(&rt::strip(&v_calculated)?) && !rt::eq(&crate::memory::narrow::flat(&[v_calculated.clone()])?, &crate::memory::narrow::flat(&[{ let o1535 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1535) { o1535 } else { rt::k(K + 0 /*  */).clone() } }])?)) {
                return Ok(v_calculated.clone());
            }
            let w1536 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_again = v_again.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_again.get(), "again")?, V::None, rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, V::Bool(false)])?)
}) }, v_memory.clone(), v_again.get()])?;
            let u1536 = rt::unpack(&w1536, 2)?;
            v_item = u1536[0].clone();
            v_reply = u1536[1].clone();
            if !rt::is_none(&v_item) {
                let p1537_0 = v_again.get();
                let p1537_1 = self::_own_thing(&[v_again.get()])?;
                v_reading.set(p1537_0);
                v_own = p1537_1;
            }
        }
        if rt::is_none(&v_item) {
            if (rt::truthy(&rt::method(&rt::g(n::G_ADDING_TO_THE_SUBJECT), "match", &[v_text.get()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE_OF_THE_SUBJECT), "match", &[v_text.get()], &[])?) && rt::truthy(&self::_the_answer_was_about_the_subject(&[v_memory.clone()])?)) {
                let w1538 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_reject = a[0].clone();
                Ok(self::_in_context(&[rt::bound(&v_text.get(), "text")?, v_memory.clone(), rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?])?)
}) }, v_memory.clone(), v_reading.get()])?;
                let u1538 = rt::unpack(&w1538, 2)?;
                v_other = u1538[0].clone();
                v_said = u1538[1].clone();
                if !rt::is_none(&v_other) {
                    let p1539_0 = v_other.clone();
                    let p1539_1 = v_said.clone();
                    v_item = p1539_0;
                    v_reply = p1539_1;
                }
            }
        }
        if rt::is_none(&v_item) {
            v_older = crate::memory::swap::rewritten(&[v_text.get(), v_memory.clone()])?;
            v_readings = if rt::truthy(&crate::memory::swap::is_repair(&[v_text.get()])?) { crate::memory::swap::candidates(&[v_text.get(), v_memory.clone(), V::Int(3)])? } else { V::list(vec![]) };
            if (rt::truthy(&v_older) && { let mut r1540 = true;
            'g1540: for x1541 in rt::iter(&v_readings)? {
            let v_read = x1541;
            if !!rt::eq(&rt::index(&v_read, &V::Int(0))?, &rt::index(&v_older, &V::Int(0))?) { r1540 = false; break 'g1540; }
            }
r1540 }) {
                let _ = rt::method(&v_readings, "append", &[v_older.clone()], &[])?;
            }
            if (!rt::truthy(&v_readings) && rt::truthy(&v_older)) {
                v_readings = V::list(vec![v_older.clone()]);
            }
            v_handed = V::None;
            'l1543: for x1542 in rt::iter(&v_readings)? {
                v_swapped = x1542;
                v_again.set(crate::understanding::understand(&[rt::index(&v_swapped, &V::Int(0))?, v_memory.clone()])?);
                let w1544 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_again = v_again.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_reject = a[0].clone();
                Ok(crate::knowledge::lookup::find(&[rt::bound(&v_again.get(), "again")?, V::None, rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, V::Bool(false)])?)
}) }, v_memory.clone(), v_again.get()])?;
                let u1544 = rt::unpack(&w1544, 2)?;
                v_other = u1544[0].clone();
                v_said = u1544[1].clone();
                v_same_answer = { let o1545 = self::_already_said(&[v_said.clone(), v_memory.clone(), V::Int(3)])?; if !rt::truthy(&o1545) { o1545 } else { self::_written_for(&[v_other.clone(), rt::index(&v_swapped, &V::Int(1))?])? } };
                v_thing = crate::memory::swap::thing(&[v_text.get()])?;
                v_thing_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1546 = v_thing.clone(); if rt::truthy(&o1546) { o1546 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
                v_rest = rt::join(rt::k(K + 4 /*   */), { let mut l1547: Vec<V> = Vec::new();
                for x1548 in rt::iter(&rt::split(&rt::index(&v_swapped, &V::Int(0))?)?)? {
                let v_word = x1548;
                if !rt::truthy(&rt::sub(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 87 /* [a-z']+ */).clone(), rt::lower(&v_word)?], &[])?], &[])?, &v_thing_words)?) { continue; }
                l1547.push(v_word.clone());
                }
l1547 })?;
                v_kept = { let o1549 = self::_written_for(&[v_other.clone(), v_thing.clone()])?; if !rt::truthy(&o1549) { o1549 } else { self::_more_than_the_thing(&[v_other.clone(), v_rest.clone()])? } };
                if (!rt::is_none(&v_other) && (rt::truthy(&v_same_answer) || rt::truthy(&v_kept) || rt::truthy(&crate::memory::swap::names(&[rt::index(&v_swapped, &V::Int(1))?, v_said.clone(), v_text.get(), v_memory.clone(), rt::index(&v_swapped, &V::Int(0))?])?) || rt::truthy(&self::_about_the_rest_of_the_question(&[v_other.clone(), rt::index(&v_swapped, &V::Int(0))?, crate::memory::swap::thing(&[v_text.get()])?])?))) {
                    if (rt::truthy(&v_same_answer) || rt::truthy(&self::_already_said(&[v_said.clone(), v_memory.clone(), V::Int(3)])?)) {
                        v_said = { let o1550 = self::_same_where_they_asked(&[v_text.get(), v_said.clone()])?; if rt::truthy(&o1550) { o1550 } else { v_said.clone() } };
                    }
                    let p1551_0 = v_other.clone();
                    let p1551_1 = v_said.clone();
                    let p1551_2 = v_again.get();
                    v_item = p1551_0;
                    v_reply = p1551_1;
                    v_reading.set(p1551_2);
                    v_handed = V::tuple(vec![v_other.clone(), v_said.clone(), v_again.get()]);
                    break 'l1543;
                }
            }
            if (rt::is_none(&v_handed) && rt::truthy(&self::_a_place_they_asked(&[v_text.get()])?) && rt::truthy(&self::_a_place_of_the_same_kind(&[v_earlier.clone(), v_text.get()])?)) {
                v_parting = self::_same_where_they_asked(&[v_text.get(), { let o1552 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1552) { o1552 } else { rt::k(K + 0 /*  */).clone() } }])?;
                if rt::truthy(&v_parting) {
                    return Ok(v_parting.clone());
                }
            }
        }
        if rt::is_none(&v_item) {
            v_about_someone = crate::memory::swap::rewritten_person(&[v_text.get(), v_memory.clone()])?;
            if rt::truthy(&v_about_someone) {
                v_again.set(crate::understanding::understand(&[rt::index(&v_about_someone, &V::Int(0))?, v_memory.clone()])?);
                let w1553 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_again = v_again.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_reject = a[0].clone();
                Ok(crate::knowledge::lookup::find(&[rt::bound(&v_again.get(), "again")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_again.get()])?;
                let u1553 = rt::unpack(&w1553, 2)?;
                v_other = u1553[0].clone();
                v_said = u1553[1].clone();
                if (!rt::is_none(&v_other) && rt::truthy(&crate::memory::swap::names_person(&[rt::index(&v_about_someone, &V::Int(1))?, v_said.clone(), v_text.get(), crate::memory::last_bot(&[v_memory.clone()])?])?)) {
                    let p1554_0 = v_other.clone();
                    let p1554_1 = v_said.clone();
                    let p1554_2 = v_again.get();
                    v_item = p1554_0;
                    v_reply = p1554_1;
                    v_reading.set(p1554_2);
                }
            }
        }
    }
    v_PLAN_KINDS = rt::k(K + 300).clone();
    v_care = { let o1555 = V::Bool(rt::is_none(&v_item)); if !rt::truthy(&o1555) { o1555 } else { self::_care_holds(&[v_text.get(), v_memory.clone()])? } };
    if (rt::is_none(&v_item) && !rt::truthy(&v_care)) {
        if rt::contains(&v_PLAN_KINDS, &crate::knowledge::dishes::ask_kind(&[v_understood.get()])?)? {
            v_plan = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.get()])?;
            if rt::truthy(&v_plan) {
                return Ok(v_plan.clone());
            }
        }
        if (rt::truthy(&crate::memory::topics::asks_only(&[v_understood.get()])?) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers")) {
            v_cooked = self::_a_cooking_ask_after_a_keeping_answer(&[v_understood.get(), v_memory.clone()])?;
            if rt::truthy(&v_cooked) {
                return Ok(v_cooked.clone());
            }
            v_other_food.set(self::_names_another_food(&[v_understood.get(), rt::lower(&rt::str(&{ let o1556 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1556) { o1556 } else { rt::k(K + 0 /*  */).clone() } }))?])?);
            if (rt::truthy(&crate::memory::topics::has_time(&[crate::memory::last_bot(&[v_memory.clone()])?])?) && !rt::truthy(&v_other_food.get())) {
                v_said = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
                if (rt::truthy(&v_said) && !rt::eq(&v_said, &crate::memory::last_bot(&[v_memory.clone()])?)) {
                    return Ok(v_said.clone());
                }
            }
            v_again.set(self::_the_entry_asked_again(&[v_text.get(), v_memory.clone()])?);
            if rt::truthy(&v_again.get()) {
                return Ok(v_again.get());
            }
        }
        if (!rt::truthy(&v_care) && rt::eq_str(&crate::memory::last_module(&[v_memory.clone()])?, "answers") && rt::truthy(&self::_adds_a_figure(&[v_text.get()])?)) {
            v_again.set(self::_the_entry_asked_again(&[v_text.get(), v_memory.clone()])?);
            if (rt::truthy(&v_again.get()) && rt::truthy(&self::_new_figure(&[v_again.get(), crate::memory::last_bot(&[v_memory.clone()])?])?)) {
                return Ok(v_again.get());
            }
            if (rt::truthy(&self::_the_plan_answers_this(&[v_memory.clone()])?) && !rt::truthy(&crate::memory::topics::pairing(&[v_text.get()])?)) {
                v_plan = crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.get()])?;
                if rt::truthy(&v_plan) {
                    v_said = if rt::truthy(&crate::memory::topics::pairing(&[v_text.get()])?) { V::Int(0) } else { self::_answer_said(&[v_plan.clone(), v_memory.clone()])? };
                    if rt::ge(&v_said, &V::Int(3))? {
                        return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", v_plan.clone())])?);
                    }
                    if rt::truthy(&v_said) {
                        return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_said, &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[v_plan.clone(), v_text.get(), v_memory.clone()])?)])?);
                    }
                    return Ok(v_plan.clone());
                }
            }
        }
        v_follow_up = V::Bool(true);
        if rt::truthy(&rt::method(&rt::g(n::G_WHEN_AM_I), "search", &[v_text.get()], &[])?) {
            return Ok(V::None);
        }
        v_meal.set(crate::memory::topics::meal_follow_up(&[v_understood.get(), v_memory.clone()])?);
        if !rt::is_none(&v_meal.get()) {
            v_reading.set(v_meal.get());
        }
        v_other_food.set(self::_names_another_food(&[v_understood.get(), rt::lower(&rt::str(&{ let o1557 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1557) { o1557 } else { rt::k(K + 0 /*  */).clone() } }))?])?);
        v_own_thing = self::_names_its_own_thing(&[v_text.get(), v_memory.clone()])?;
        let w1558 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_other_food = v_other_food.clone(); let v_own_thing = v_own_thing.clone(); let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::knowledge::lookup::find(&[rt::bound(&v_reading.get(), "reading")?, V::None, rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, V::Bool((!rt::truthy(&rt::bound(&v_other_food.get(), "other_food")?) && !rt::truthy(&v_own_thing)))])?)
}) }, v_memory.clone(), v_reading.get()])?;
        let u1558 = rt::unpack(&w1558, 2)?;
        v_item = u1558[0].clone();
        v_reply = u1558[1].clone();
        if !rt::is_none(&v_item) {
            v_owed = self::_the_outcome_owed(&[v_item.clone(), v_text.get()])?;
            if (rt::truthy(&v_owed) && (rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) || rt::truthy(&crate::knowledge::lookup::names_nothing_of_its_own(&[v_reading.get()])?))) {
                return Ok(v_owed.clone());
            }
        }
        if (!rt::is_none(&v_item) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
            v_wider.set(crate::memory::topics::followup_reading(&[v_understood.get(), v_memory.clone()])?);
            if (rt::isa(&v_wider.get(), &[B::dict]) && !rt::is(&v_wider.get(), &v_understood.get())) {
                let w1559 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_wider = v_wider.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_reject = a[0].clone();
                Ok(crate::knowledge::lookup::find(&[rt::bound(&v_wider.get(), "wider")?, V::None, rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, V::Bool(false)])?)
}) }, v_memory.clone(), v_wider.get()])?;
                let u1559 = rt::unpack(&w1559, 2)?;
                v_wider_item = u1559[0].clone();
                v_wider_reply = u1559[1].clone();
                if (!rt::is_none(&v_wider_item) && !rt::eq(&rt::getattr(&v_wider_item, "key")?, &rt::getattr(&v_item, "key")?)) {
                    let p1560_0 = v_wider.get();
                    let p1560_1 = v_wider_item.clone();
                    let p1560_2 = v_wider_reply.clone();
                    v_reading.set(p1560_0);
                    v_item = p1560_1;
                    v_reply = p1560_2;
                }
            }
        }
        if (!rt::is_none(&v_item) && !rt::truthy(&self::_about_the_talk(&[v_item.clone(), v_text.get(), v_memory.clone(), v_reading.get()])?)) {
            let w1561 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_other_food = v_other_food.clone(); let v_own_thing = v_own_thing.clone(); let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_reading.get(), "reading")?, V::None, self::_in_this_conversation(&[rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, rt::bound(&v_reading.get(), "reading")?])?, V::Bool((!rt::truthy(&rt::bound(&v_other_food.get(), "other_food")?) && !rt::truthy(&v_own_thing)))])?)
}) }, v_memory.clone(), v_reading.get()])?;
            let u1561 = rt::unpack(&w1561, 2)?;
            v_item = u1561[0].clone();
            v_reply = u1561[1].clone();
        }
        if rt::is_none(&v_item) {
            let w1562 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(self::_in_context(&[rt::bound(&v_text.get(), "text")?, v_memory.clone(), rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?])?)
}) }, v_memory.clone(), v_reading.get()])?;
            let u1562 = rt::unpack(&w1562, 2)?;
            v_item = u1562[0].clone();
            v_reply = u1562[1].clone();
            v_chosen = self::_choosing(&[v_text.get(), v_memory.clone()])?;
            if !rt::is_none(&v_chosen) {
                let w1563 = v_chosen.clone();
                let u1563 = rt::unpack(&w1563, 3)?;
                v_reading.set(u1563[0].clone());
                v_item = u1563[1].clone();
                v_reply = u1563[2].clone();
            }
        }
    }
    if rt::is_none(&v_item) {
        let w1564 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(self::_in_bare_context(&[rt::bound(&v_text.get(), "text")?, v_memory.clone(), rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?])?)
}) }, v_memory.clone(), v_reading.get()])?;
        let u1564 = rt::unpack(&w1564, 2)?;
        v_item = u1564[0].clone();
        v_reply = u1564[1].clone();
        v_follow_up = V::Bool(!rt::is_none(&v_item));
    }
    v_bare = V::Bool(false);
    if (rt::is_none(&v_item) && !rt::truthy(&v_care)) {
        v_wider.set(crate::memory::topics::followup_reading(&[v_understood.get(), v_memory.clone()])?);
        if !rt::is(&v_wider.get(), &v_understood.get()) {
            v_reading.set(v_wider.get());
            let w1565 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v__guard = v__guard.clone(); let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_reading.get(), "reading")?, V::None, rt::call(&rt::bound(&v__guard.get(), "_guard")?, &[v_reject.clone()], &[])?, V::Bool(false)])?)
}) }, v_memory.clone(), v_reading.get()])?;
            let u1565 = rt::unpack(&w1565, 2)?;
            v_item = u1565[0].clone();
            v_reply = u1565[1].clone();
            v_bare = crate::memory::topics::bare_question(&[v_understood.get(), v_memory.clone()])?;
            if (!rt::is_none(&v_item) && rt::truthy(&v_bare)) {
                v_figure = self::_asked_figure(&[v_text.get(), v_reply.clone(), V::None])?;
                if rt::truthy(&v_figure) {
                    v_reply = v_figure.clone();
                }
            }
            if (!rt::is_none(&v_item) && rt::truthy(&v_own) && !rt::truthy(&self::_is_about(&[v_item.clone(), v_own.clone()])?)) {
                let p1566_0 = V::None;
                let p1566_1 = V::None;
                let p1566_2 = v_understood.get();
                v_item = p1566_0;
                v_reply = p1566_1;
                v_reading.set(p1566_2);
            }
            v_written_out = V::Bool((!rt::is(&v_understood.get(), &v_reading.get()) && !rt::is_none(&crate::memory::topics::the_prognosis_the_line_asks(&[v_understood.get(), v_memory.clone()])?)));
            if (!rt::is_none(&v_item) && !rt::truthy(&v_written_out) && !rt::truthy(&self::_leans_on(&[v_understood.get(), v_item.clone(), v_memory.clone()])?) && rt::eq_str(&rt::get(&v_understood.get(), rt::k(K + 29 /* kind */))?, "question")) {
                v_someone = self::_the_person_to_call(&[v_text.get(), v_memory.clone()])?;
                if rt::truthy(&v_someone) {
                    return Ok(v_someone.clone());
                }
                return Ok(V::None);
            }
            v_follow_up = V::Bool(!rt::is_none(&v_item));
        }
    }
    if (rt::is_none(&v_item) && !rt::truthy(&v_care)) {
        v_written = self::_written_ask_with_an_answer(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_written) {
            v_asked.set(crate::understanding::understand(&[v_written.clone(), v_memory.clone()])?);
            let w1567 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_asked.get(), "asked")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_asked.get()])?;
            let u1567 = rt::unpack(&w1567, 2)?;
            v_item = u1567[0].clone();
            v_reply = u1567[1].clone();
            if (!rt::is_none(&v_item) && !rt::truthy(&self::_is_about(&[v_item.clone(), crate::memory::topics::subject(&[v_memory.clone()])?])?)) {
                let p1568_0 = V::None;
                let p1568_1 = V::None;
                v_item = p1568_0;
                v_reply = p1568_1;
            }
            if (!rt::is_none(&v_item) && !rt::truthy(&self::_answers_a_length(&[v_item.clone(), v_reply.clone()])?)) {
                let p1569_0 = V::None;
                let p1569_1 = V::None;
                v_item = p1569_0;
                v_reply = p1569_1;
            }
            if !rt::is_none(&v_item) {
                let p1570_0 = v_asked.get();
                let p1570_1 = V::Bool(true);
                v_reading.set(p1570_0);
                v_follow_up = p1570_1;
            }
        }
    }
    if (rt::is_none(&v_item) && !rt::truthy(&v_care) && rt::truthy(&crate::memory::topics::written_out(&[v_text.get(), v_memory.clone()])?) && !rt::truthy(&crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::is_none(&v_item) {
        v_about = self::_the_sentence_about(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_about) {
            return Ok(v_about.clone());
        }
        v_someone = self::_the_person_to_call(&[v_text.get(), v_memory.clone()])?;
        if rt::truthy(&v_someone) {
            return Ok(v_someone.clone());
        }
        v_use_up = V::Bool({ let mut r1571 = false;
        'g1571: for x1572 in rt::iter(&rt::g(crate::knowledge::dishes::n::G_USE_UP_PHRASES))? {
        let v_phrase = x1572;
        if rt::contains(&rt::lower(&v_text.get())?, &v_phrase)? { r1571 = true; break 'g1571; }
        }
r1571 });
        v_followed = if (rt::truthy(&v_use_up) || rt::truthy(&v_bare)) { V::None } else { crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])? };
        if (rt::isa(&v_followed, &[B::str]) && rt::truthy(&rt::strip(&v_followed)?) && !rt::truthy(&self::_new_thing(&[v_own.clone(), v_followed.clone()])?)) {
            return Ok(self::_the_part_said_again(&[v_followed.clone(), v_text.get(), v_understood.get(), v_memory.clone()])?);
        }
        v_thinking = crate::knowledge::cooking::considered(&[v_understood.get(), v_memory.clone()])?;
        if rt::truthy(&v_thinking) {
            return Ok(v_thinking.clone());
        }
        v_meal.set(if rt::truthy(&crate::compose::repair::amends_to(&[v_text.get()])?) { V::None } else { crate::knowledge::cooking::meal(&[v_understood.get(), V::Bool(false), v_text.get(), V::None, V::None, v_memory.clone(), rt::default(crate::knowledge::cooking::n::G_meal, 6), V::Bool(false)])? });
        if (rt::isa(&v_meal.get(), &[B::str]) && rt::truthy(&rt::strip(&v_meal.get())?) && !rt::truthy(&crate::knowledge::cooking::unusable(&[v_meal.get(), v_understood.get()])?)) {
            return Ok(v_meal.get());
        }
        v_pointed.set(crate::memory::topics::the_ask_about_the_thing_it_points_at(&[v_understood.get(), v_memory.clone()])?);
        if !rt::is_none(&v_pointed.get()) {
            let w1573 = self::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_pointed = v_pointed.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_reject = a[0].clone();
            Ok(crate::knowledge::lookup::find(&[rt::bound(&v_pointed.get(), "pointed")?, V::None, v_reject.clone(), V::Bool(false)])?)
}) }, v_memory.clone(), v_pointed.get()])?;
            let u1573 = rt::unpack(&w1573, 2)?;
            v_item = u1573[0].clone();
            v_reply = u1573[1].clone();
            if (!rt::is_none(&v_item) && rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) {
                return Ok(v_reply.clone());
            }
        }
        return Ok(crate::knowledge::cooking::without(&[v_understood.get()])?);
    }
    if rt::truthy(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 193 /* fault */).clone(), V::Bool(false)], &[])?) {
        v_kitchen = crate::knowledge::cooking::without(&[v_reading.get()])?;
        if (rt::isa(&v_kitchen, &[B::str]) && rt::truthy(&rt::strip(&v_kitchen)?)) {
            return Ok(v_kitchen.clone());
        }
    }
    if !rt::truthy(&self::_usable(&[v_item.clone(), v_reading.get(), v_memory.clone()])?) {
        v_kitchen = crate::knowledge::cooking::without(&[v_reading.get()])?;
        if (rt::isa(&v_kitchen, &[B::str]) && rt::truthy(&rt::strip(&v_kitchen)?)) {
            return Ok(v_kitchen.clone());
        }
        v_item = self::_next_usable(&[v_item.clone(), v_reading.get(), v_memory.clone()])?;
        if rt::is_none(&v_item) {
            return Ok(v_kitchen.clone());
        }
        v_reply = self::_payload(&[v_item.clone(), v_memory.clone(), v_reading.get()])?;
        if (!(rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) && rt::isa(&v_kitchen, &[B::str])) {
            if rt::truthy(&rt::strip(&v_kitchen)?) {
                return Ok(v_kitchen.clone());
            }
        }
    }
    if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) {
        if (!rt::truthy(&v_own) && rt::truthy(&self::_reaches_another_subject(&[v_text.get(), v_item.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        v_said = if (rt::truthy(&crate::memory::topics::asks_only(&[v_understood.get()])?) && !rt::truthy(&crate::memory::topics::pairing(&[v_text.get()])?)) { self::_answer_said(&[v_reply.clone(), v_memory.clone()])? } else { V::Int(0) };
        if ((!rt::truthy(&v_own) || rt::truthy(&self::_is_about(&[v_item.clone(), v_own.clone()])?)) && rt::truthy(&self::_only_a_size_of(&[v_item.clone(), v_text.get()])?)) {
            v_sized = crate::memory::topics::sized_reply(&[v_reply.clone(), v_text.get(), v_memory.clone(), self::_key_words(&[v_item.clone()])?])?;
            if rt::truthy(&v_sized) {
                let _ = crate::memory::topics::remember_answer(&[v_memory.clone(), v_reply.clone(), self::_key_words(&[v_item.clone()])?])?;
                return Ok(v_sized.clone());
            }
        }
        if (!rt::truthy(&v_said) && !rt::truthy(&v_follow_up) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
            v_part = crate::memory::narrow::narrow(&[v_reply.clone(), v_text.get(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
            if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?) && !rt::eq(&crate::memory::narrow::flat(&[v_part.clone()])?, &crate::memory::narrow::flat(&[v_reply.clone()])?)) {
                v_part = self::_part_not_repeated(&[v_part.clone(), v_reply.clone(), v_memory.clone()])?;
                if rt::truthy(&v_part) {
                    v_again.set(self::_the_detail_said_again(&[v_reply.clone(), v_text.get(), v_memory.clone()])?);
                    if rt::truthy(&v_again.get()) {
                        return Ok(v_again.get());
                    }
                    return Ok(v_part.clone());
                }
            }
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CHOICE_ASK), "match", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1574 = v_text.get(); if rt::truthy(&o1574) { o1574 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?) {
            v_picked = self::_the_one_to_pick(&[v_text.get(), v_memory.clone()])?;
            if rt::truthy(&v_picked) {
                return Ok(v_picked.clone());
            }
        }
        v_same_line = self::_asked_again(&[v_text.get(), v_reply.clone(), v_memory.clone()])?;
        if (!rt::truthy(&v_own) && !rt::truthy(&v_same_line) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) && !rt::truthy(&self::_names_another_food(&[v_understood.get(), rt::lower(&rt::str(&{ let o1575 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o1575) { o1575 } else { rt::k(K + 0 /*  */).clone() } }))?])?) && (!rt::truthy(&crate::memory::topics::written_out(&[v_text.get(), v_memory.clone()])?) || rt::truthy(&crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?))) {
            v_part = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
            if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?) && !rt::eq(&crate::memory::narrow::flat(&[v_part.clone()])?, &crate::memory::narrow::flat(&[{ let o1576 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o1576) { o1576 } else { rt::k(K + 0 /*  */).clone() } }])?)) {
                return Ok(v_part.clone());
            }
        }
        if (rt::truthy(&v_said) && rt::truthy(&crate::memory::topics::written_out(&[v_text.get(), v_memory.clone()])?) && !rt::truthy(&crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        v_asked.set(rt::b(B::max, &[v_same_line.clone(), v_said.clone()], &[])?);
        if (rt::truthy(&v_asked.get()) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
            v_move = crate::memory::repeat::the_move(&[v_text.get(), v_reply.clone(), v_memory.clone()])?;
            if rt::truthy(&v_move) {
                return Ok(v_move.clone());
            }
            if rt::ge(&v_asked.get(), &V::Int(3))? {
                return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", v_reply.clone())])?);
            }
            v_honest = self::_figure_missing(&[v_reply.clone(), v_text.get()])?;
            if rt::truthy(&v_honest) {
                return Ok(v_honest.clone());
            }
            return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_asked.get(), &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[v_reply.clone(), v_text.get(), v_memory.clone()])?)])?);
        }
        v_framed = crate::memory::topics::said_again(&[v_reply.clone(), v_memory.clone(), if rt::truthy(&crate::memory::topics::names_nothing(&[v_text.get()])?) { V::None } else { v_text.get() }])?;
        if rt::truthy(&v_framed) {
            return Ok(v_framed.clone());
        }
        v_added = if (rt::truthy(&v_follow_up) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) { self::_the_new_part(&[v_reply.clone(), v_memory.clone(), V::Int(3)])? } else { V::None };
        if rt::truthy(&v_added) {
            let _ = crate::memory::topics::remember_answer(&[v_memory.clone(), v_reply.clone(), self::_key_words(&[v_item.clone()])?])?;
            let _ = self::_remember_answer(&[v_memory.clone(), v_item.clone(), v_reply.clone(), rt::default(n::G__remember_answer, 3)])?;
            return Ok(v_added.clone());
        }
        if (rt::truthy(&v_follow_up) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
            if rt::truthy(&self::_a_question_about_another_thing(&[v_text.get(), v_reply.clone(), v_understood.get(), v_memory.clone(), v_own.clone(), v_item.clone()])?) {
                return Ok(V::None);
            }
            v_figure = self::_the_figure(&[v_text.get(), v_reply.clone()])?;
            if rt::truthy(&v_figure) {
                return Ok(v_figure.clone());
            }
            v_chosen = self::_choosing(&[v_text.get(), v_memory.clone()])?;
            if (!rt::is_none(&v_chosen) && !rt::truthy(&self::_said_before(&[rt::index(&v_chosen, &V::Int(2))?, v_memory.clone(), V::Int(3)])?)) {
                return Ok(rt::index(&v_chosen, &V::Int(2))?);
            }
            v_same = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
            if rt::truthy(&v_same) {
                return Ok(v_same.clone());
            }
            v_sentence = self::_the_sentence_about(&[v_text.get(), v_memory.clone()])?;
            if rt::truthy(&v_sentence) {
                return Ok(v_sentence.clone());
            }
            if (rt::isa(&v_understood.get(), &[B::dict]) && rt::eq_str(&rt::get(&v_understood.get(), rt::k(K + 29 /* kind */))?, "question") && rt::truthy(&self::_covered(&[v_text.get(), v_reply.clone(), v_memory.clone(), v_understood.get()])?) && !rt::truthy(&self::_asks_of_another_subject(&[v_text.get(), v_understood.get()])?)) {
                v_bare_ask = V::Bool((!rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_YES_NO), "search", &[rt::str(&{ let o1580 = rt::get(&v_understood.get(), rt::k(K + 79 /* clean */))?; if rt::truthy(&o1580) { o1580 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && !rt::truthy(&V::list({ let mut l1581: Vec<V> = Vec::new();
                for x1582 in rt::iter(&crate::memory::topics::content(&[rt::str(&{ let o1583 = rt::get(&v_understood.get(), rt::k(K + 79 /* clean */))?; if rt::truthy(&o1583) { o1583 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
                let v_word = x1582;
                if !(!rt::contains(&rt::g(n::G_ASKING), &v_word)? && !rt::contains(&rt::g(n::G_BARE_GENERIC), &v_word)? && !rt::contains(&rt::g(n::G_ASKING_VERBS), &v_word)? && !rt::contains(&rt::g(n::G_PROPERTY_WORDS), &v_word)?) { continue; }
                l1581.push(v_word.clone());
                }
l1581 }))));
                if (rt::truthy(&v_bare_ask) && rt::isa(&v_understood.get(), &[B::dict]) && rt::eq_str(&rt::get(&v_understood.get(), rt::k(K + 29 /* kind */))?, "question") && !rt::truthy(&self::_asks_of_another_subject(&[v_text.get(), v_understood.get()])?)) {
                    return Ok({ let o1584 = crate::memory::again::instead(&[v_reply.clone(), v_text.get(), v_memory.clone()])?; if rt::truthy(&o1584) { o1584 } else { crate::memory::topics::said_again(&[v_reply.clone(), v_memory.clone(), v_text.get()])? } });
                }
                return Ok(crate::memory::topics::said_again(&[v_reply.clone(), v_memory.clone(), v_text.get()])?);
            }
            return Ok(crate::memory::repeat::the_move(&[v_text.get(), v_reply.clone(), v_memory.clone()])?);
        }
        if (!rt::truthy(&v_asked.get()) && rt::truthy(&v_follow_up) && rt::truthy(&self::_already_said(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?)) {
            v_figure = self::_the_figure(&[v_text.get(), v_reply.clone()])?;
            if rt::truthy(&v_figure) {
                return Ok(v_figure.clone());
            }
            v_same = crate::memory::topics::same_as_before(&[v_understood.get(), v_memory.clone()])?;
            if rt::truthy(&v_same) {
                return Ok(v_same.clone());
            }
            if (rt::isa(&v_understood.get(), &[B::dict]) && rt::eq_str(&rt::get(&v_understood.get(), rt::k(K + 29 /* kind */))?, "question") && !rt::truthy(&self::_asks_of_another_subject(&[v_text.get(), v_understood.get()])?)) {
                return Ok(crate::memory::topics::said_again(&[v_reply.clone(), v_memory.clone(), v_text.get()])?);
            }
            return Ok(crate::memory::repeat::the_move(&[v_text.get(), v_reply.clone(), v_memory.clone()])?);
        }
        if rt::ge(&v_asked.get(), &V::Int(3))? {
            return Ok(rt::method(&rt::g(n::G_AGAIN_HELP), "format", &[], &[("reply", v_reply.clone())])?);
        }
        if rt::truthy(&v_asked.get()) {
            v_honest = self::_figure_missing(&[v_reply.clone(), v_text.get()])?;
            if rt::truthy(&v_honest) {
                return Ok(v_honest.clone());
            }
            return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &rt::sub(&v_asked.get(), &V::Int(1))?)?, "format", &[], &[("reply", self::_repeat_short(&[v_reply.clone(), v_text.get(), v_memory.clone()])?)])?);
        }
        if (!rt::truthy(&v_own) && rt::truthy(&self::_said_before(&[v_reply.clone(), v_memory.clone(), V::Int(3)])?) && rt::truthy(&self::_covered(&[v_text.get(), v_reply.clone(), v_memory.clone(), v_understood.get()])?)) {
            v_again.set(self::_the_detail_said_again(&[v_reply.clone(), v_text.get(), v_memory.clone()])?);
            if rt::truthy(&v_again.get()) {
                return Ok(v_again.get());
            }
            v_framed = crate::memory::topics::said_again(&[v_reply.clone(), v_memory.clone(), V::None])?;
            if rt::truthy(&v_framed) {
                return Ok(v_framed.clone());
            }
        }
        if rt::truthy(&self::_a_question_about_another_thing(&[v_text.get(), v_reply.clone(), v_understood.get(), v_memory.clone(), v_own.clone(), v_item.clone()])?) {
            return Ok(V::None);
        }
        let _ = crate::memory::topics::remember_answer(&[v_memory.clone(), v_reply.clone(), self::_key_words(&[v_item.clone()])?])?;
        let _ = self::_remember_answer(&[v_memory.clone(), v_item.clone(), v_reply.clone(), rt::default(n::G__remember_answer, 3)])?;
        return Ok({ let o1585 = crate::memory::again::instead(&[v_reply.clone(), v_text.get(), v_memory.clone()])?; if rt::truthy(&o1585) { o1585 } else { v_reply.clone() } });
    }
    return Ok(V::None);
}
static SIG__respond: rt::Sig = rt::Sig { name: "_respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_mem, rt::import_from(crate::ID, "memory")?);
    rt::gset(n::G_NEGATORS, rt::import_from(crate::compose::ID, "NEGATORS")?);
    rt::gset(n::G_goodnews, rt::import_from(crate::compose::ID, "goodnews")?);
    rt::gset(n::G_lead, rt::import_from(crate::compose::ID, "lead")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_with_name, rt::import_from(crate::compose::ID, "with_name")?);
    rt::gset(n::G_shapes, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_amends_to, rt::import_from(crate::compose::repair::ID, "amends_to")?);
    rt::gset(n::G_trouble_reading, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_by_topic, rt::import_from(crate::knowledge::ID, "by_topic")?);
    rt::gset(n::G_cooking, rt::import_from(crate::knowledge::ID, "cooking")?);
    rt::gset(n::G_dishes, rt::import_from(crate::knowledge::ID, "dishes")?);
    rt::gset(n::G_entertainment, rt::import_from(crate::knowledge::ID, "entertainment")?);
    rt::gset(n::G_all_entries, rt::import_from(crate::knowledge::ID, "entries")?);
    rt::gset(n::G_freshness, rt::import_from(crate::knowledge::ID, "freshness")?);
    rt::gset(n::G_home, rt::import_from(crate::knowledge::ID, "home")?);
    rt::gset(n::G_meat_in_a_card, rt::import_from(crate::knowledge::ID, "meat_in_a_card")?);
    rt::gset(n::G_pets, rt::import_from(crate::knowledge::ID, "pets")?);
    rt::gset(n::G_shopping, rt::import_from(crate::knowledge::ID, "shopping")?);
    rt::gset(n::G_topics, rt::import_from(crate::knowledge::ID, "topics")?);
    rt::gset(n::G_work, rt::import_from(crate::knowledge::ID, "work")?);
    rt::gset(n::G_EXPLAIN_FILLER, rt::import_from(crate::knowledge::lookup::ID, "EXPLAIN_FILLER")?);
    rt::gset(n::G_EXPLAIN_LEADS, rt::import_from(crate::knowledge::lookup::ID, "EXPLAIN_LEADS")?);
    rt::gset(n::G_about_the_chat, rt::import_from(crate::knowledge::lookup::ID, "about_the_chat")?);
    rt::gset(n::G_about_the_topic, rt::import_from(crate::knowledge::lookup::ID, "about_the_topic")?);
    rt::gset(n::G_find, rt::import_from(crate::knowledge::lookup::ID, "find")?);
    rt::gset(n::G_leans_on_a_subject, rt::import_from(crate::knowledge::lookup::ID, "leans_on_a_subject")?);
    rt::gset(n::G_names_its_own_subject, rt::import_from(crate::knowledge::lookup::ID, "names_its_own_subject")?);
    rt::gset(n::G_names_nothing_of_its_own, rt::import_from(crate::knowledge::lookup::ID, "names_nothing_of_its_own")?);
    rt::gset(n::G_lookup_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_deadline, rt::import_from(crate::memory::ID, "deadline")?);
    rt::gset(n::G_healing, rt::import_from(crate::memory::ID, "healing")?);
    rt::gset(n::G_named, rt::import_from(crate::memory::ID, "named")?);
    rt::gset(n::G_length, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_onset, rt::import_from(crate::memory::ID, "onset")?);
    rt::gset(n::G_prefer, rt::import_from(crate::memory::ID, "prefer")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_taste, rt::import_from(crate::memory::ID, "taste")?);
    rt::gset(n::G_when, rt::import_from(crate::memory::ID, "when")?);
    rt::gset(n::G_a_wish, rt::import_from(crate::memory::ID, "hope")?);
    rt::gset(n::G_matters, rt::import_from(crate::memory::ID, "matters")?);
    rt::gset(n::G_memory_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_solve, rt::import_from(crate::knowledge::maths::ID, "solve")?);
    rt::gset(n::G_ANSWERING_A_QUOTED_ASK, rt::import_from(crate::understanding::kinds::ID, "ANSWERING_A_QUOTED_ASK")?);
    rt::gset(n::G_SUMMONS_WHO, rt::import_from(crate::understanding::kinds::ID, "SUMMONS_WHO")?);
    rt::gset(n::G_a_year_of_birth, rt::import_from(crate::memory::ID, "a_year_of_birth")?);
    rt::gset(n::G_baking, rt::import_from(crate::memory::ID, "baking")?);
    rt::gset(n::G_doing_it, rt::import_from(crate::memory::ID, "doing_it")?);
    rt::gset(n::G_trips, rt::import_from(crate::memory::ID, "trips")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_outfit, rt::import_from(crate::memory::ID, "outfit")?);
    rt::gset(n::G_followup_reading, rt::import_from(crate::memory::ID, "followup_reading")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::ID, "keywords")?);
    rt::gset(n::G_recall, rt::import_from(crate::memory::ID, "recall")?);
    rt::gset(n::G_remember_answer, rt::import_from(crate::memory::ID, "remember_answer")?);
    rt::gset(n::G_resize, rt::import_from(crate::memory::ID, "resize")?);
    rt::gset(n::G_same_as_before, rt::import_from(crate::memory::ID, "same_as_before")?);
    rt::gset(n::G_the_ask_about_the_thing_it_points_at, rt::import_from(crate::memory::ID, "the_ask_about_the_thing_it_points_at")?);
    rt::gset(n::G_stuck_line, rt::import_from(crate::memory::ID, "stuck")?);
    rt::gset(n::G_same_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_NOTHING_MORE, rt::import_from(crate::memory::again::ID, "NOTHING_MORE")?);
    rt::gset(n::G_AGAIN_HELP, rt::import_from(crate::memory::again::ID, "AGAIN_HELP")?);
    rt::gset(n::G_DETAIL_AGAIN, rt::import_from(crate::memory::again::ID, "DETAIL_AGAIN")?);
    rt::gset(n::G_SAME_ADVICE, rt::import_from(crate::memory::again::ID, "SAME_ADVICE")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_said_topic, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_AMOUNT, rt::import_from(crate::memory::topics::ID, "AMOUNT")?);
    rt::gset(n::G_ASK_ONLY, rt::import_from(crate::memory::topics::ID, "ASK_ONLY")?);
    rt::gset(n::G_already_said, rt::import_from(crate::memory::topics::ID, "already_said")?);
    rt::gset(n::G_pairing, rt::import_from(crate::memory::topics::ID, "pairing")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::topics::ID, "stem")?);
    rt::gset(n::G_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_VAGUE, rt::import_from(crate::memory::ack::ID, "VAGUE")?);
    rt::gset(n::G_the_topic, rt::import_from(crate::memory::topics::ID, "current")?);
    rt::gset(n::G_is_follow_up, rt::import_from(crate::memory::topics::ID, "is_follow_up")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_tried, rt::import_from(crate::memory::ID, "tried")?);
    rt::gset(n::G_more, rt::import_from(crate::memory::ID, "more")?);
    rt::gset(n::G_returned, rt::import_from(crate::memory::ID, "returned")?);
    rt::gset(n::G_went_back, rt::import_from(crate::memory::ID, "returns")?);
    rt::gset(n::G_limit, rt::import_from(crate::memory::ID, "limit")?);
    rt::gset(n::G_whereabout, rt::import_from(crate::memory::ID, "whereabout")?);
    rt::gset(n::G_a_price, rt::import_from(crate::memory::ID, "price")?);
    rt::gset(n::G_a_detail_of_the_thing_we_hold, rt::import_from(crate::memory::ID, "a_detail_of_the_thing_we_hold")?);
    rt::gset(n::G_answers_about_another_creature, rt::import_from(crate::memory::ID, "answers_about_another_creature")?);
    rt::gset(n::G_followup_reading, rt::import_from(crate::memory::ID, "followup_reading")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::ID, "keywords")?);
    rt::gset(n::G_remember_answer, rt::import_from(crate::memory::ID, "remember_answer")?);
    rt::gset(n::G_resize, rt::import_from(crate::memory::ID, "resize")?);
    rt::gset(n::G_same_as_before, rt::import_from(crate::memory::ID, "same_as_before")?);
    rt::gset(n::G_swap, rt::import_from(crate::memory::ID, "swap")?);
    rt::gset(n::G_the_animal_the_subject_is, rt::import_from(crate::memory::ID, "the_animal_the_subject_is")?);
    rt::gset(n::G_the_thing_a_detail_belongs_to, rt::import_from(crate::memory::ID, "the_thing_a_detail_belongs_to")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_CAUSE, rt::import_from(crate::memory::narrow::ID, "CAUSE")?);
    rt::gset(n::G_RATE, rt::import_from(crate::memory::narrow::ID, "RATE")?);
    rt::gset(n::G_SIGNALS, rt::import_from(crate::memory::narrow::ID, "SIGNALS")?);
    rt::gset(n::G_asks_a_part, rt::import_from(crate::memory::narrow::ID, "asks_a_part")?);
    rt::gset(n::G_flat, rt::import_from(crate::memory::narrow::ID, "flat")?);
    rt::gset(n::G_asked_kind, rt::import_from(crate::memory::narrow::ID, "kind_of")?);
    rt::gset(n::G_narrow, rt::import_from(crate::memory::narrow::ID, "narrow")?);
    rt::gset(n::G_the_outcome_asked, rt::import_from(crate::memory::narrow::ID, "the_outcome_asked")?);
    rt::gset(n::G_the_part_asked, rt::import_from(crate::memory::narrow::ID, "the_part_asked")?);
    rt::gset(n::G_words_of, rt::import_from(crate::memory::narrow::ID, "words_of")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_PRIORITY, V::Int(0));
    rt::gset(n::G_GENERIC_KEEPING, rt::k(K + 301).clone());
    rt::gset(n::G_ANSWERS, crate::knowledge::topics(&[V::None])?);
    rt::gset(n::G_REFERRING, rt::b(B::frozenset, &[rt::split(rt::k(K + 302 /* it its that this them they one ones there these those */))?], &[])?);
    rt::gset(n::G_ABOUT_YOU, rt::pattern(rt::k(K + 303), &V::Int(2))?);
    rt::gset(n::G__the_new_part, rt::def(&SIG__the_new_part, vec![V::Undef, V::Undef, V::Int(3)], self::_the_new_part));
    rt::gset(n::G__BARE_VERDICT, rt::pattern(rt::k(K + 304 /* ^[^.?!]{0,40}[.?!]\\s+(?=.) */), &V::Int(16))?);
    rt::gset(n::G__without_the_verdict, rt::def(&SIG__without_the_verdict, vec![], self::_without_the_verdict));
    rt::gset(n::G__CARD_OPENINGS, V::None);
    rt::gset(n::G__card_openings, rt::def(&SIG__card_openings, vec![], self::_card_openings));
    rt::gset(n::G__without_a_lead, rt::def(&SIG__without_a_lead, vec![], self::_without_a_lead));
    rt::gset(n::G__opening, rt::def(&SIG__opening, vec![V::Undef, V::Int(8)], self::_opening));
    rt::gset(n::G__most_of_it_said, rt::def(&SIG__most_of_it_said, vec![V::Undef, V::Undef, V::Int(3), V::Int(40)], self::_most_of_it_said));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![V::Undef, V::Undef, V::Int(3)], self::_said_before));
    rt::gset(n::G_AGAIN, rt::add(&rt::b(B::tuple, &[rt::g_checked(crate::memory::topics::n::G_REPEAT, "REPEAT")?], &[])?, &rt::g_checked(crate::memory::again::n::G_LIKE_I_SAID, "LIKE_I_SAID")?)?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 154 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_DETAIL, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 305))?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 306))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 307))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 308))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 309))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 310))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 311))?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 312))?], &[])?)?);
    rt::gset(n::G_BACK_POINTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G_ASK_VERB, rt::pattern(rt::k(K + 314), &V::Int(2))?);
    rt::gset(n::G_DETERMINER_BEFORE_DETAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 315 /* the my his her their your our a an some both */))?], &[])?);
    rt::gset(n::G_DETERMINERS, rt::g_checked(n::G_DETERMINER_BEFORE_DETAIL, "DETERMINER_BEFORE_DETAIL")?);
    rt::gset(n::G_STOP_BEFORE_A_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 316))?], &[])?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 7 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_PRAISE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 317))?], &[])?);
    rt::gset(n::G_NOTHING_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 318))?], &[])?);
    rt::gset(n::G_SUBJECT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 319))?], &[])?);
    rt::gset(n::G_FILLER_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 320))?], &[])?);
    rt::gset(n::G_A_QUALITY_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 321))?], &[])?);
    rt::gset(n::G_A_PLACE_IN_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 322))?], &[])?);
    rt::gset(n::G_A_JOINING_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 323))?], &[])?);
    rt::gset(n::G_A_PLEA_FOR_TIPS, rt::pattern(rt::k(K + 324), &V::Int(2))?);
    rt::gset(n::G_NOT_IN_A_NAME, rt::bit_or(&rt::g_checked(n::G_A_JOINING_WORD, "A_JOINING_WORD")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 325))?], &[])?)?);
    rt::gset(n::G__in_short, rt::def(&SIG__in_short, vec![], self::_in_short));
    rt::gset(n::G__same_as_the_last_answer, rt::def(&SIG__same_as_the_last_answer, vec![], self::_same_as_the_last_answer));
    rt::gset(n::G_PICKED, rt::pattern(rt::k(K + 326 /* \\*([^*\\n]{2,60})\\* */), &V::Int(0))?);
    rt::gset(n::G__the_same_answer_in_other_words, rt::def(&SIG__the_same_answer_in_other_words, vec![], self::_the_same_answer_in_other_words));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_A_SENTENCE_BREAK, rt::pattern(rt::k(K + 7 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_A_CLAUSE_FINE, rt::pattern(rt::k(K + 327 /* [,;:]\\s+|\\s+\\u2014\\s+ */), &V::Int(0))?);
    rt::gset(n::G_A_CLAUSE_BREAK, rt::pattern(rt::k(K + 328), &V::Int(0))?);
    rt::gset(n::G_A_OPENS_A_CLAUSE, rt::pattern(rt::k(K + 329 /* ^(?:and|plus|but|so|which|then|with|also|also\\s)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_SAYS_NOTHING, rt::b(B::frozenset, &[rt::k(K + 330).clone()], &[])?);
    rt::gset(n::G_A_SAYS_SOMETHING, rt::pattern(rt::k(K + 331), &V::Int(2))?);
    rt::gset(n::G__says_something, rt::def(&SIG__says_something, vec![], self::_says_something));
    rt::gset(n::G__the_part_in_the_answer, rt::def(&SIG__the_part_in_the_answer, vec![], self::_the_part_in_the_answer));
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G_SAID_ABOVE, rt::k(K + 332).clone());
    rt::gset(n::G_NOTHING_SEPARATE, rt::k(K + 333).clone());
    rt::gset(n::G_ASKS_ABOUT_HOW_IT_TURNED_OUT, rt::pattern(rt::k(K + 334), &V::Int(2))?);
    rt::gset(n::G__a_part_named_in_the_line, rt::def(&SIG__a_part_named_in_the_line, vec![], self::_a_part_named_in_the_line));
    rt::gset(n::G__short_form_of_the_last, rt::def(&SIG__short_form_of_the_last, vec![], self::_short_form_of_the_last));
    rt::gset(n::G__answer_said, rt::def(&SIG__answer_said, vec![], self::_answer_said));
    rt::gset(n::G_BARE, rt::b(B::set, &[rt::split(rt::k(K + 335))?], &[])?);
    rt::gset(n::G__carries, rt::def(&SIG__carries, vec![], self::_carries));
    rt::gset(n::G__the_sentence_asked, rt::def(&SIG__the_sentence_asked, vec![], self::_the_sentence_asked));
    rt::gset(n::G__the_sentence_naming, rt::def(&SIG__the_sentence_naming, vec![V::Undef, V::Undef, V::None], self::_the_sentence_naming));
    rt::gset(n::G__repeat_short, rt::def(&SIG__repeat_short, vec![V::Undef, V::Undef, V::None], self::_repeat_short));
    rt::gset(n::G_NO_FIGURE, rt::k(K + 336).clone());
    rt::gset(n::G_STEP_END, rt::pattern(rt::k(K + 337 /* ;\\s+|,\\s+(?:and|then|but)\\s+|\\.\\s+|\\.$ */), &V::Int(0))?);
    rt::gset(n::G_SPOKEN, rt::pattern(rt::k(K + 338), &V::Int(2))?);
    rt::gset(n::G_TIMEISH, rt::pattern(rt::k(K + 339), &V::Int(2))?);
    rt::gset(n::G_NO_STEP, rt::k(K + 340 /* what I said there is the steps, not how long they take. */).clone());
    rt::gset(n::G__JOINED_ON, rt::pattern(rt::k(K + 341 /* ^(?:and|then|so|but|also|now|next)(?:\\s*,\\s*|\\s+) */), &V::Int(2))?);
    rt::gset(n::G__first_step, rt::def(&SIG__first_step, vec![], self::_first_step));
    rt::gset(n::G__figure_missing, rt::def(&SIG__figure_missing, vec![], self::_figure_missing));
    rt::gset(n::G__figures_changed, rt::def(&SIG__figures_changed, vec![], self::_figures_changed));
    rt::gset(n::G__same_answer, rt::def(&SIG__same_answer, vec![], self::_same_answer));
    rt::gset(n::G__asks_of_another_subject, rt::def(&SIG__asks_of_another_subject, vec![], self::_asks_of_another_subject));
    rt::gset(n::G__asked_again, rt::def(&SIG__asked_again, vec![], self::_asked_again));
    rt::gset(n::G__ask_verb, rt::def(&SIG__ask_verb, vec![], self::_ask_verb));
    rt::gset(n::G__the_outcome_owed, rt::def(&SIG__the_outcome_owed, vec![], self::_the_outcome_owed));
    rt::gset(n::G__said_before_now, rt::def(&SIG__said_before_now, vec![], self::_said_before_now));
    rt::gset(n::G_A_CORRECTION_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 342))?], &[])?);
    rt::gset(n::G__a_fact_about_the_person, rt::def(&SIG__a_fact_about_the_person, vec![], self::_a_fact_about_the_person));
    rt::gset(n::G__the_detail_named, rt::def(&SIG__the_detail_named, vec![V::Undef, V::None, V::Bool(false)], self::_the_detail_named));
    rt::gset(n::G__a_restatement_of_the_answer, rt::def(&SIG__a_restatement_of_the_answer, vec![], self::_a_restatement_of_the_answer));
    rt::gset(n::G__all_of_it_in_the_answer, rt::def(&SIG__all_of_it_in_the_answer, vec![], self::_all_of_it_in_the_answer));
    rt::gset(n::G_CLAUSE_OPENER, rt::b(B::frozenset, &[rt::split(rt::k(K + 343 /* when whenever if once after before while until as */))?], &[])?);
    rt::gset(n::G_CLAUSE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 344 /* i you he she it we they u */))?], &[])?);
    rt::gset(n::G_NUMBER_OR_OWNER, rt::b(B::frozenset, &[rt::split(rt::k(K + 345 /* the my your his her their our this that a an */))?], &[])?);
    rt::gset(n::G__the_clause_s_verb, rt::def(&SIG__the_clause_s_verb, vec![], self::_the_clause_s_verb));
    rt::gset(n::G__the_part_named, rt::def(&SIG__the_part_named, vec![V::Undef, V::None, V::Bool(false)], self::_the_part_named));
    rt::gset(n::G__only_a_quality_name, rt::def(&SIG__only_a_quality_name, vec![V::Undef, V::None], self::_only_a_quality_name));
    rt::gset(n::G_MODIFIER_WORDS, V::Int(2));
    rt::gset(n::G__named_whole, rt::def(&SIG__named_whole, vec![], self::_named_whole));
    rt::gset(n::G_FIRST_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 346 /* i im ive id ill i'm i've i'd */))?], &[])?);
    rt::gset(n::G__their_own_state, rt::def(&SIG__their_own_state, vec![], self::_their_own_state));
    rt::gset(n::G__named_in, rt::def(&SIG__named_in, vec![], self::_named_in));
    rt::gset(n::G_similar, rt::def(&SIG_similar, vec![], self::similar));
    rt::gset(n::G__entry_words, rt::def(&SIG__entry_words, vec![], self::_entry_words));
    rt::gset(n::G__what_they_typed, rt::def(&SIG__what_they_typed, vec![], self::_what_they_typed));
    rt::gset(n::G__covered, rt::def(&SIG__covered, vec![V::Undef, V::Undef, V::None, V::None], self::_covered));
    rt::gset(n::G__a_question_about_another_thing, rt::def(&SIG__a_question_about_another_thing, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None, V::None], self::_a_question_about_another_thing));
    rt::gset(n::G_A_SMALL_OPENER, rt::b(B::frozenset, &[rt::split(rt::k(K + 347))?], &[])?);
    rt::gset(n::G__small_letter, rt::def(&SIG__small_letter, vec![], self::_small_letter));
    rt::gset(n::G__times_the_answer_was_said, rt::def(&SIG__times_the_answer_was_said, vec![], self::_times_the_answer_was_said));
    rt::gset(n::G__with_detail, rt::def(&SIG__with_detail, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), V::None, rt::k(K + 0 /*  */).clone()], self::_with_detail));
    rt::gset(n::G__a_yes_no_ask, rt::def(&SIG__a_yes_no_ask, vec![], self::_a_yes_no_ask));
    rt::gset(n::G_MORE_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 348))?], &[])?);
    rt::gset(n::G__asks_for_more, rt::def(&SIG__asks_for_more, vec![], self::_asks_for_more));
    rt::gset(n::G__nothing_more_said_again, rt::def(&SIG__nothing_more_said_again, vec![], self::_nothing_more_said_again));
    rt::gset(n::G__the_detail_said_again, rt::def(&SIG__the_detail_said_again, vec![], self::_the_detail_said_again));
    rt::gset(n::G__detail_lead_in, rt::def(&SIG__detail_lead_in, vec![], self::_detail_lead_in));
    rt::gset(n::G__the_answer_on_screen, rt::def(&SIG__the_answer_on_screen, vec![], self::_the_answer_on_screen));
    rt::gset(n::G__the_part_said_again, rt::def(&SIG__the_part_said_again, vec![], self::_the_part_said_again));
    rt::gset(n::G__already_said, rt::def(&SIG__already_said, vec![V::Undef, V::Undef, V::Int(3)], self::_already_said));
    rt::gset(n::G__the_same_sentences, rt::def(&SIG__the_same_sentences, vec![], self::_the_same_sentences));
    rt::gset(n::G_WHO_IS_THE_BOT, rt::pattern(rt::k(K + 349), &V::Int(2))?);
    rt::gset(n::G__asks_who_the_bot_is, rt::def(&SIG__asks_who_the_bot_is, vec![], self::_asks_who_the_bot_is));
    rt::gset(n::G_LENGTH_WORDS, rt::b(B::frozenset, &[rt::k(K + 350).clone()], &[])?);
    rt::gset(n::G__A_LENGTH, rt::pattern(rt::k(K + 351), &V::Int(2))?);
    rt::gset(n::G__A_DURATION, rt::pattern(rt::k(K + 352 /* \\b(?:minutes?|mins?|hours?|hrs?)\\b */), &V::Int(2))?);
    rt::gset(n::G__DEFINES_THE_UNIT, rt::pattern(rt::k(K + 353), &V::Int(2))?);
    rt::gset(n::G__answers_a_length, rt::def(&SIG__answers_a_length, vec![], self::_answers_a_length));
    rt::gset(n::G__written_ask_with_an_answer, rt::def(&SIG__written_ask_with_an_answer, vec![], self::_written_ask_with_an_answer));
    rt::gset(n::G__the_article, rt::def(&SIG__the_article, vec![], self::_the_article));
    rt::gset(n::G__with_subject, rt::def(&SIG__with_subject, vec![V::Undef, V::Undef, V::None], self::_with_subject));
    rt::gset(n::G_PROPERTY, rt::pattern(rt::k(K + 354), &V::Int(2))?);
    rt::gset(n::G__about_subject, rt::def(&SIG__about_subject, vec![V::Undef, V::Undef, V::None], self::_about_subject));
    rt::gset(n::G_SOMETHING_FOR, rt::pattern(rt::k(K + 355), &V::Int(2))?);
    rt::gset(n::G_SOMETHING_FOR_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 356))?], &[])?);
    rt::gset(n::G_SOMETHING_FOR_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 357))?], &[])?);
    rt::gset(n::G_SOMETHING_FOR_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 358 /* \nplease pls fast quickly quick now asap soon\n */))?], &[])?);
    rt::gset(n::G__OCCASION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 359))?], &[])?);
    rt::gset(n::G_SOMETHING_FOR_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 360))?], &[])?);
    rt::gset(n::G_SOMETHING_FOR_GIVEN_TO, rt::pattern(rt::k(K + 361), &V::Int(0))?);
    rt::gset(n::G__keyed_on_the_person, rt::def(&SIG__keyed_on_the_person, vec![], self::_keyed_on_the_person));
    rt::gset(n::G__something_for, rt::def(&SIG__something_for, vec![], self::_something_for));
    rt::gset(n::G_PLAN_RECALL, rt::pattern(rt::k(K + 362), &V::Int(2))?);
    rt::gset(n::G__keeps_a_plan, rt::def(&SIG__keeps_a_plan, vec![], self::_keeps_a_plan));
    rt::gset(n::G_RECALL, rt::pattern(rt::k(K + 363), &V::Int(2))?);
    rt::gset(n::G_WHEN_AM_I, rt::pattern(rt::k(K + 364), &V::Int(2))?);
    rt::gset(n::G_ASKS_MEMORY, rt::pattern(rt::k(K + 365), &V::Int(2))?);
    rt::gset(n::G__with_subject_tail, rt::def(&SIG__with_subject_tail, vec![V::Undef, V::Undef, V::None], self::_with_subject_tail));
    rt::gset(n::G__subject_tails, rt::def(&SIG__subject_tails, vec![V::Undef, V::Undef, V::None], self::_subject_tails));
    rt::gset(n::G_CHOOSING, rt::pattern(rt::k(K + 366), &V::Int(2))?);
    rt::gset(n::G_CHOOSING_PRONOUN, rt::pattern(rt::k(K + 367 /* \\s+(?:her|him|them|there)\\s*\\??$ */), &V::Int(2))?);
    rt::gset(n::G_PREPOSITION_OF, V::dict(rt::Dict::default()));
    'l1588: for x1587 in rt::iter(rt::k(K + 368))? {
        let w1589 = x1587;
        let u1589 = rt::unpack(&w1589, 2)?;
        rt::gset(n::G__prep, u1589[0].clone());
        rt::gset(n::G__verbs, u1589[1].clone());
        'l1591: for x1590 in rt::iter(&rt::split(&rt::g_checked(n::G__verbs, "_verbs")?)?)? {
            rt::gset(n::G__verb, x1590);
            let w1592 = rt::g_checked(n::G__prep, "_prep")?;
            rt::set_index(&rt::g_checked(n::G_PREPOSITION_OF, "PREPOSITION_OF")?, &rt::g_checked(n::G__verb, "_verb")?, w1592)?;
        }
    }
    rt::gset(n::G_HOLDING_A_NUMBER, rt::pattern(rt::k(K + 369 /* ^\\d+(?:st|nd|rd|th)?$ */), &V::Int(0))?);
    rt::gset(n::G_WHEN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 370))?], &[])?);
    rt::gset(n::G__bare_subject, rt::def(&SIG__bare_subject, vec![], self::_bare_subject));
    rt::gset(n::G_MODAL, rt::pattern(rt::k(K + 371 /* \\b(?:should|could|can|would|shall|do)\\b */), &V::Int(2))?);
    rt::gset(n::G_MODALS, rt::k(K + 372).clone());
    rt::gset(n::G_MONTH, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G_TIME_WORD, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G__the_month, rt::def(&SIG__the_month, vec![], self::_the_month));
    rt::gset(n::G_TRIP_TOPICS, rt::k(K + 375).clone());
    rt::gset(n::G__a_trip, rt::def(&SIG__a_trip, vec![], self::_a_trip));
    rt::gset(n::G_FINITE, rt::b(B::frozenset, &[rt::split(rt::k(K + 376))?], &[])?);
    rt::gset(n::G__a_clause, rt::def(&SIG__a_clause, vec![], self::_a_clause));
    rt::gset(n::G__choosing, rt::def(&SIG__choosing, vec![], self::_choosing));
    rt::gset(n::G__only_a_size_of, rt::def(&SIG__only_a_size_of, vec![], self::_only_a_size_of));
    rt::gset(n::G_QUALIFIER_OPEN, rt::pattern(rt::k(K + 377 /* ^(?:something|anything|nothing|everything)\\b */), &V::Int(0))?);
    rt::gset(n::G_QUALIFIER_MAX_WORDS, V::Int(9));
    rt::gset(n::G__choice_words, rt::def(&SIG__choice_words, vec![], self::_choice_words));
    rt::gset(n::G__qualifier_rewrites, rt::def(&SIG__qualifier_rewrites, vec![], self::_qualifier_rewrites));
    rt::gset(n::G_REFUSE_OPEN, rt::pattern(rt::k(K + 378), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_REFUSE_CHOICE, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G_REFUSE_WISH, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G_REFUSAL_ACK, rt::pattern(rt::k(K + 381), &V::Int(0))?);
    rt::gset(n::G_WEAK_ACKS, rt::b(B::frozenset, &[rt::k(K + 382).clone()], &[])?);
    rt::gset(n::G_CHOICE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 383))?], &[])?);
    rt::gset(n::G_SAID_POLITELY, rt::b(B::frozenset, &[rt::split(rt::k(K + 384 /* please thanks ta though */))?], &[])?);
    rt::gset(n::G__a_lack_not_a_refusal, rt::def(&SIG__a_lack_not_a_refusal, vec![], self::_a_lack_not_a_refusal));
    rt::gset(n::G__refused, rt::def(&SIG__refused, vec![], self::_refused));
    rt::gset(n::G__ASKS_AFTER_A_TASTE, rt::pattern(rt::k(K + 385), &V::Int(2))?);
    rt::gset(n::G__says_it_leaves_it_out, rt::def(&SIG__says_it_leaves_it_out, vec![], self::_says_it_leaves_it_out));
    rt::gset(n::G__hands_back_the_refusal, rt::def(&SIG__hands_back_the_refusal, vec![], self::_hands_back_the_refusal));
    rt::gset(n::G_LACK_OPEN, rt::pattern(rt::k(K + 386 /* ^(?:no|not|nothing|without)\\b */), &V::Int(2))?);
    rt::gset(n::G__about_a_lack, rt::def(&SIG__about_a_lack, vec![], self::_about_a_lack));
    rt::gset(n::G__key_words, rt::def(&SIG__key_words, vec![], self::_key_words));
    rt::gset(n::G_OWN_THING_AT, V::Int(3));
    rt::gset(n::G_OWN_THING_SCAN, V::Int(12));
    rt::gset(n::G_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 387 /* my our his her their */))?], &[])?);
    rt::gset(n::G_PERSON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 388))?], &[])?);
    rt::gset(n::G__names_a_thing, rt::def(&SIG__names_a_thing, vec![], self::_names_a_thing));
    rt::gset(n::G__own_thing, rt::def(&SIG__own_thing, vec![], self::_own_thing));
    rt::gset(n::G__thing_named_in, rt::def(&SIG__thing_named_in, vec![], self::_thing_named_in));
    rt::gset(n::G__new_thing, rt::def(&SIG__new_thing, vec![], self::_new_thing));
    rt::gset(n::G__the_run_said, rt::def(&SIG__the_run_said, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_run_said));
    rt::gset(n::G__head_thing, rt::def(&SIG__head_thing, vec![], self::_head_thing));
    rt::gset(n::G_DESCRIBING, rt::b(B::frozenset, &[rt::split(rt::k(K + 389))?], &[])?);
    rt::gset(n::G__the_same_kind_of_thing, rt::def(&SIG__the_same_kind_of_thing, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_same_kind_of_thing));
    rt::gset(n::G__reaches_another_subject, rt::def(&SIG__reaches_another_subject, vec![], self::_reaches_another_subject));
    rt::gset(n::G_DETAIL_OF, rt::pattern(rt::k(K + 390), &V::Int(2))?);
    rt::gset(n::G_ASK_OF, rt::pattern(rt::k(K + 391), &V::Int(2))?);
    rt::gset(n::G_OBJECT_PRONOUN, rt::pattern(rt::k(K + 392 /* \\b(?:it|them|that|this|those|these|one)\\b */), &V::Int(2))?);
    rt::gset(n::G_DO_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 393))?], &[])?);
    rt::gset(n::G_REPORT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 394))?], &[])?);
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 395))?], &[])?);
    rt::gset(n::G_SAID_OF_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 396))?], &[])?);
    rt::gset(n::G__off_the_topic, rt::def(&SIG__off_the_topic, vec![], self::_off_the_topic));
    rt::gset(n::G__from_another_domain, rt::def(&SIG__from_another_domain, vec![], self::_from_another_domain));
    rt::gset(n::G__names_a_topic_word, rt::def(&SIG__names_a_topic_word, vec![], self::_names_a_topic_word));
    rt::gset(n::G_BARE_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 397))?], &[])?);
    rt::gset(n::G_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 398))?], &[])?);
    rt::gset(n::G_SPEECH, rt::b(B::frozenset, &[rt::split(rt::k(K + 399))?], &[])?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 400))?], &[])?);
    rt::gset(n::G__topic_words, rt::def(&SIG__topic_words, vec![], self::_topic_words));
    rt::gset(n::G__lent_words, rt::def(&SIG__lent_words, vec![], self::_lent_words));
    rt::gset(n::G__same_word, rt::def(&SIG__same_word, vec![], self::_same_word));
    rt::gset(n::G__writes_its_own_reply, rt::def(&SIG__writes_its_own_reply, vec![], self::_writes_its_own_reply));
    rt::gset(n::G_ASKING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 401))?], &[])?);
    rt::gset(n::G__leans_on, rt::def(&SIG__leans_on, vec![V::Undef, V::Undef, V::None], self::_leans_on));
    rt::gset(n::G__is_about, rt::def(&SIG__is_about, vec![], self::_is_about));
    rt::gset(n::G_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 402))?], &[])?);
    rt::gset(n::G_SUM_TABLE, rt::pattern(rt::k(K + 403 /* £[\\d,]+ a month is \\d */), &V::Int(0))?);
    rt::gset(n::G_FEELINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 404))?], &[])?);
    rt::gset(n::G_PROPERTY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 405))?], &[])?);
    rt::gset(n::G__only_a_property, rt::def(&SIG__only_a_property, vec![], self::_only_a_property));
    rt::gset(n::G_PROPERTY_WORD_THAT_NAMES_A_THING, rt::pattern(rt::k(K + 406), &V::Int(2))?);
    rt::gset(n::G__a_property_word_names_a_thing, rt::def(&SIG__a_property_word_names_a_thing, vec![], self::_a_property_word_names_a_thing));
    rt::gset(n::G_MONEY_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 407))?], &[])?);
    rt::gset(n::G__a_money_question, rt::def(&SIG__a_money_question, vec![], self::_a_money_question));
    rt::gset(n::G__remember_answer, rt::def(&SIG__remember_answer, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 8).clone()], self::_remember_answer));
    rt::gset(n::G__last_answer, rt::def(&SIG__last_answer, vec![], self::_last_answer));
    rt::gset(n::G__asks_part, rt::def(&SIG__asks_part, vec![], self::_asks_part));
    rt::gset(n::G_YES_NO_ABOUT_A_THING, rt::pattern(rt::k(K + 408), &V::Int(2))?);
    rt::gset(n::G_ASKING_FRESH, rt::b(B::frozenset, &[rt::split(rt::k(K + 409))?], &[])?);
    rt::gset(n::G_OPTION_TIMING, rt::pattern(rt::k(K + 410 /* \\bin\\s+\\d+\\b */), &V::Int(2))?);
    rt::gset(n::G_DIGIT_OR_SPAN, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G_DEPENDENT_SENTENCE, rt::pattern(rt::k(K + 412), &V::Int(2))?);
    rt::gset(n::G_ABOUT_THE_ANSWER, rt::b(B::frozenset, &[rt::split(rt::k(K + 413))?], &[])?);
    rt::gset(n::G__the_sentence_about, rt::def(&SIG__the_sentence_about, vec![], self::_the_sentence_about));
    rt::gset(n::G_WHO_TO_CALL, rt::pattern(rt::k(K + 414), &V::Int(2))?);
    rt::gset(n::G_A_TRADE, rt::b(B::frozenset, &[rt::split(rt::k(K + 415))?], &[])?);
    rt::gset(n::G_CONDITIONS_THE_LINE, rt::pattern(rt::k(K + 416 /* ^\\s*(?:if|when|unless|where|in\\s+case)\\b */), &V::Int(2))?);
    rt::gset(n::G_OPENING_CONNECTIVE, rt::pattern(rt::k(K + 417 /* ^(?:then|and|so|but|now|next|first|also)[\\s,]+ */), &V::Int(2))?);
    rt::gset(n::G_SAYS_TO_GET_SOMEBODY, rt::pattern(rt::k(K + 418), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_TO_GET, rt::pattern(rt::k(K + 419), &V::Int(2))?);
    rt::gset(n::G_STOCK_ACKNOWLEDGEMENT, rt::pattern(rt::k(K + 420), &V::Int(2))?);
    rt::gset(n::G_ACK_MODULES, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 421), false)], &[])?);
    rt::gset(n::G_MOST_ACKS, V::Int(2));
    rt::gset(n::G_MOST_WORDS_OF_AN_ACK, V::Int(24));
    rt::gset(n::G__a_stock_acknowledgement, rt::def(&SIG__a_stock_acknowledgement, vec![], self::_a_stock_acknowledgement));
    rt::gset(n::G__the_person_to_call, rt::def(&SIG__the_person_to_call, vec![], self::_the_person_to_call));
    rt::gset(n::G_CLAUSE_BREAK, rt::pattern(rt::k(K + 422 /* \\s*[,;:]\\s*|\\s+(?:and|but|then|so)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_LONG_SENTENCE_WORDS, V::Int(24));
    rt::gset(n::G__the_clause_that_says_who, rt::def(&SIG__the_clause_that_says_who, vec![], self::_the_clause_that_says_who));
    rt::gset(n::G_WHO_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 423))?], &[])?);
    rt::gset(n::G_CHOICE_ASK, rt::pattern(rt::k(K + 424), &V::Int(0))?);
    rt::gset(n::G_CHOICE_CONTEXT, rt::pattern(rt::k(K + 425), &V::Int(0))?);
    rt::gset(n::G_A_SPEC, rt::pattern(rt::k(K + 426), &V::Int(0))?);
    rt::gset(n::G_CHOICE_TAIL, rt::k(K + 427).clone());
    rt::gset(n::G_CHOICE_CUT, rt::pattern(rt::k(K + 428 /* ,?\\s+(?:and |but |so |which |because )|;\\s+ */), &V::Int(0))?);
    rt::gset(n::G_CHOICE_SHORTEST, V::Int(60));
    rt::gset(n::G__the_clause_that_picks, rt::def(&SIG__the_clause_that_picks, vec![], self::_the_clause_that_picks));
    rt::gset(n::G_CHOICE_FIGURE, rt::pattern(rt::k(K + 429), &V::Int(2))?);
    rt::gset(n::G_CHOICE_LIST_HEAD, rt::pattern(rt::k(K + 430), &V::Int(2))?);
    rt::gset(n::G_CHOICE_ITEM, rt::pattern(rt::k(K + 431 /* ,\\s+ */), &V::Int(0))?);
    rt::gset(n::G_CHOICE_LEAD_VERB, rt::pattern(rt::k(K + 432), &V::Int(2))?);
    rt::gset(n::G_CHOICE_CONDITION, rt::pattern(rt::k(K + 433 /* \\s+(?:if|unless|when)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_CHOICE_COST, rt::pattern(rt::k(K + 434), &V::Int(2))?);
    rt::gset(n::G_CHOICE_PRICE_OPENS, rt::pattern(rt::k(K + 435), &V::Int(2))?);
    rt::gset(n::G_CHOICE_PRICE_ONLY, rt::pattern(rt::k(K + 436), &V::Int(2))?);
    rt::gset(n::G__a_list_of_things, rt::def(&SIG__a_list_of_things, vec![], self::_a_list_of_things));
    rt::gset(n::G__the_thing_that_picks, rt::def(&SIG__the_thing_that_picks, vec![], self::_the_thing_that_picks));
    rt::gset(n::G_CHOICE_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 437))?], &[])?);
    rt::gset(n::G__a_price_and_nothing_else, rt::def(&SIG__a_price_and_nothing_else, vec![], self::_a_price_and_nothing_else));
    rt::gset(n::G__the_composer_has_options, rt::def(&SIG__the_composer_has_options, vec![], self::_the_composer_has_options));
    rt::gset(n::G__AN_ALTERNATIVE, rt::pattern(rt::k(K + 438 /* \\b(?:or|vs\\.?)\\b */), &V::Int(2))?);
    rt::gset(n::G__NOT_AN_OPTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 439))?], &[])?);
    rt::gset(n::G__the_option_that_decides, rt::def(&SIG__the_option_that_decides, vec![], self::_the_option_that_decides));
    rt::gset(n::G__the_answer_to_a_choice_behind, rt::def(&SIG__the_answer_to_a_choice_behind, vec![], self::_the_answer_to_a_choice_behind));
    rt::gset(n::G__the_one_to_pick, rt::def(&SIG__the_one_to_pick, vec![], self::_the_one_to_pick));
    rt::gset(n::G__DISH_TIME, rt::pattern(rt::k(K + 440 /* \\(\\s*(\\d+)\\s*(minutes?|mins?|hours?|hrs?)\\s*\\) */), &V::Int(0))?);
    rt::gset(n::G__WORD_NUMBER, rt::k(K + 441).clone());
    rt::gset(n::G__A_WHOLE_TIME, rt::pattern(&rt::method(rt::k(K + 442), "replace", &[rt::k(K + 443 /* __N__ */).clone(), rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?], &[])?, &V::Int(2))?);
    rt::gset(n::G__A_BARE_TIME, rt::pattern(&rt::rem(rt::k(K + 444 /* ^\\s*(?:about\\s+|roughly\\s+|around\\s+)?(?:%s) */), &rt::getattr(&rt::g_checked(n::G__A_WHOLE_TIME, "_A_WHOLE_TIME")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G__A_LABELLED_TIME, rt::pattern(rt::k(K + 445 /* ^\\s*[A-Z][\\w' -]{0,40}:\\s*([^:.;\\n]{0,90}) */), &V::Int(0))?);
    rt::gset(n::G__RATE, rt::pattern(rt::k(K + 446 /* \\b(?:per|each)\\b|\\ba\\s+\\d+(?:\\.\\d+)?\\s*(?:g|kg|lb|oz)\\b */), &V::Int(2))?);
    rt::gset(n::G__TIME_TAIL, rt::pattern(rt::k(K + 447), &V::Int(2))?);
    rt::gset(n::G__HOW_LONG_ONLY, rt::b(B::frozenset, &[rt::k(K + 448).clone()], &[])?);
    rt::gset(n::G__one_total, rt::def(&SIG__one_total, vec![V::Undef, V::Bool(false)], self::_one_total));
    rt::gset(n::G__the_dish_time, rt::def(&SIG__the_dish_time, vec![], self::_the_dish_time));
    rt::gset(n::G_CORRECTION_FRAME, rt::pattern(rt::k(K + 449), &V::Int(2))?);
    rt::gset(n::G_A_BARE_FIGURE, rt::pattern(rt::k(K + 450 /* ^\\s*(\\d+(?:\\.\\d+)?)\\s*([a-z]{0,6})?\\s*[.!]?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_A_UNIT, rt::pattern(rt::k(K + 451), &V::Int(2))?);
    rt::gset(n::G_UNIT_WORDS, rt::k(K + 452).clone());
    rt::gset(n::G__the_unit_last_said, rt::def(&SIG__the_unit_last_said, vec![], self::_the_unit_last_said));
    rt::gset(n::G__the_figure_they_meant, rt::def(&SIG__the_figure_they_meant, vec![], self::_the_figure_they_meant));
    rt::gset(n::G__amount_asked, rt::def(&SIG__amount_asked, vec![], self::_amount_asked));
    rt::gset(n::G_SIZE_REPLACED, rt::pattern(rt::k(K + 453 /* \\b(?:instead|now|this\\s+time)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_amount_they_named_again, rt::def(&SIG__the_amount_they_named_again, vec![], self::_the_amount_they_named_again));
    rt::gset(n::G_MACHINE_ASKING, rt::pattern(rt::k(K + 454), &V::Int(0))?);
    rt::gset(n::G__the_machine_follow_up, rt::def(&SIG__the_machine_follow_up, vec![], self::_the_machine_follow_up));
    rt::gset(n::G_WHEN_OF_THE_DAY, rt::pattern(rt::k(K + 455), &V::Int(2))?);
    rt::gset(n::G__part_asked, rt::def(&SIG__part_asked, vec![], self::_part_asked));
    rt::gset(n::G_PROPORTION, rt::pattern(rt::k(K + 456), &V::Int(2))?);
    rt::gset(n::G_MEASURE, rt::pattern(rt::k(K + 457), &V::Int(2))?);
    rt::gset(n::G__AMOUNT_BEFORE, rt::k(K + 458).clone());
    rt::gset(n::G__PROPORTION_PHRASE, rt::k(K + 459).clone());
    rt::gset(n::G__amount_for_the_name, rt::def(&SIG__amount_for_the_name, vec![], self::_amount_for_the_name));
    rt::gset(n::G_CLAUSE_SEAM, rt::pattern(rt::k(K + 460 /* (?:(?<=\\D)[:,;]|[:,;](?=\\D))|\\bthen\\b */), &V::Int(0))?);
    rt::gset(n::G_KIND_SAID, { let mut d1593 = rt::Dict::default();
rt::dict_put(&mut d1593, rt::k(K + 105 /* time */).clone(), rt::pattern(rt::k(K + 461), &V::Int(2))?)?;
rt::dict_put(&mut d1593, rt::k(K + 151 /* money */).clone(), rt::pattern(rt::k(K + 462 /* £\\s*\\d|\\b\\d[\\d,.]*\\s*(?:pounds?|quid|dollars?|euros?)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d1593, rt::k(K + 463 /* heat */).clone(), rt::pattern(rt::k(K + 464 /* \\d\\s*(?:°|degrees?|gas mark|C\\b|F\\b) */), &V::Int(2))?)?;
rt::dict_put(&mut d1593, rt::k(K + 465 /* distance */).clone(), rt::pattern(rt::k(K + 466), &V::Int(2))?)?;
rt::dict_put(&mut d1593, rt::k(K + 467 /* clock */).clone(), rt::pattern(rt::k(K + 468), &V::Int(2))?)?;
V::dict(d1593) });
    rt::gset(n::G_JOINING_WORD, rt::pattern(rt::k(K + 469), &V::Int(2))?);
    rt::gset(n::G__sentence_naming_the_part, rt::def(&SIG__sentence_naming_the_part, vec![], self::_sentence_naming_the_part));
    rt::gset(n::G_COUNTS_THE_CAUSES, rt::pattern(rt::k(K + 470), &V::Int(2))?);
    rt::gset(n::G_NAMES_NO_CAUSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 471))?], &[])?);
    rt::gset(n::G__names_no_cause, rt::def(&SIG__names_no_cause, vec![], self::_names_no_cause));
    rt::gset(n::G__cause_part, rt::def(&SIG__cause_part, vec![], self::_cause_part));
    rt::gset(n::G__reason_again, rt::def(&SIG__reason_again, vec![], self::_reason_again));
    rt::gset(n::G_ASKS_A_MEASURE, rt::pattern(rt::k(K + 472), &V::Int(2))?);
    rt::gset(n::G_A_MEASURE, rt::pattern(rt::k(K + 473), &V::Int(2))?);
    rt::gset(n::G_A_LEAD_TIME, rt::pattern(rt::k(K + 474), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_SPAN, rt::pattern(rt::k(K + 475 /* \\bhow\\s+(?:long|many\\s+(?:minutes|hours|days|weeks))\\b */), &V::Int(2))?);
    rt::gset(n::G_WHEN_IS_A_CONDITION, rt::pattern(rt::k(K + 476), &V::Int(2))?);
    rt::gset(n::G_A_WARNING, rt::pattern(rt::k(K + 477), &V::Int(2))?);
    rt::gset(n::G__asked_figure, rt::def(&SIG__asked_figure, vec![], self::_asked_figure));
    rt::gset(n::G__the_figure, rt::def(&SIG__the_figure, vec![], self::_the_figure));
    rt::gset(n::G__sentence_with, rt::def(&SIG__sentence_with, vec![], self::_sentence_with));
    rt::gset(n::G__part_not_repeated, rt::def(&SIG__part_not_repeated, vec![], self::_part_not_repeated));
    rt::gset(n::G_GENERIC_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 478))?], &[])?);
    rt::gset(n::G_WHERE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 479))?], &[])?);
    rt::gset(n::G_NOT_NEW, rt::b(B::frozenset, &[rt::split(rt::k(K + 480))?], &[])?);
    rt::gset(n::G__names_a_property, rt::def(&SIG__names_a_property, vec![], self::_names_a_property));
    rt::gset(n::G_BARE_ASK, rt::pattern(rt::k(K + 481), &V::Int(2))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__with_bare_subject, rt::def(&SIG__with_bare_subject, vec![], self::_with_bare_subject));
    rt::gset(n::G__the_things_to_try, rt::def(&SIG__the_things_to_try, vec![], self::_the_things_to_try));
    rt::gset(n::G__the_answer_from_thing, rt::def(&SIG__the_answer_from_thing, vec![], self::_the_answer_from_thing));
    rt::gset(n::G__with_the_thing, rt::def(&SIG__with_the_thing, vec![], self::_with_the_thing));
    rt::gset(n::G__care_holds, rt::def(&SIG__care_holds, vec![], self::_care_holds));
    rt::gset(n::G__named_by, rt::def(&SIG__named_by, vec![], self::_named_by));
    rt::gset(n::G__the_answer_was_about_the_subject, rt::def(&SIG__the_answer_was_about_the_subject, vec![], self::_the_answer_was_about_the_subject));
    rt::gset(n::G_ADDING_TO_THE_SUBJECT, rt::pattern(rt::k(K + 482), &V::Int(2))?);
    rt::gset(n::G_A_MEASURE_OF_THE_SUBJECT, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G_GENERIC, rt::const_set(rt::k(K + 484), true));
    rt::gset(n::G__HOURS_AND_MINUTES, rt::pattern(rt::k(K + 485 /* \\b(\\d+)\\s*(?:hours?|hrs?)\\s*(\\d+)\\s*(?:minutes?|mins?) */), &V::Int(2))?);
    rt::gset(n::G__minutes_in, rt::def(&SIG__minutes_in, vec![], self::_minutes_in));
    rt::gset(n::G__a_figure_apart, rt::def(&SIG__a_figure_apart, vec![], self::_a_figure_apart));
    rt::gset(n::G__only_a_figure, rt::def(&SIG__only_a_figure, vec![], self::_only_a_figure));
    rt::gset(n::G_FIGURE, rt::pattern(rt::k(K + 486 /* \\d[\\d,]*(?:\\.\\d+)? */), &V::Int(0))?);
    rt::gset(n::G__figures, rt::def(&SIG__figures, vec![], self::_figures));
    rt::gset(n::G__NAME_WORDS, V::None);
    rt::gset(n::G__NAME_DOMAINS, V::dict(rt::Dict::default()));
    rt::gset(n::G_FEW_ENTRIES, V::Int(12));
    rt::gset(n::G_WHEN_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 487 /* \nuntil till since while during before after within ago\n */))?], &[])?);
    rt::gset(n::G__name_words, rt::def(&SIG__name_words, vec![], self::_name_words));
    rt::gset(n::G__filler, rt::def(&SIG__filler, vec![], self::_filler));
    rt::gset(n::G__left_out, rt::def(&SIG__left_out, vec![], self::_left_out));
    rt::gset(n::G__keyed_on_the_line, rt::def(&SIG__keyed_on_the_line, vec![], self::_keyed_on_the_line));
    rt::gset(n::G__shares_a_word, rt::def(&SIG__shares_a_word, vec![], self::_shares_a_word));
    rt::gset(n::G_FIGURE_ASKS, rt::k(K + 488).clone());
    rt::gset(n::G__answers_the_figure, rt::def(&SIG__answers_the_figure, vec![], self::_answers_the_figure));
    rt::gset(n::G_SAY_IT, rt::pattern(rt::k(K + 489), &V::Int(2))?);
    rt::gset(n::G__asks_how_to_say_it, rt::def(&SIG__asks_how_to_say_it, vec![], self::_asks_how_to_say_it));
    rt::gset(n::G__in_the_subjects_field, rt::def(&SIG__in_the_subjects_field, vec![], self::_in_the_subjects_field));
    rt::gset(n::G__ASKING_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 490))?], &[])?);
    rt::gset(n::G__own_thing_words, rt::def(&SIG__own_thing_words, vec![], self::_own_thing_words));
    rt::gset(n::G__about_the_talk, rt::def(&SIG__about_the_talk, vec![], self::_about_the_talk));
    rt::gset(n::G__agrees_with_its_own_field, rt::def(&SIG__agrees_with_its_own_field, vec![], self::_agrees_with_its_own_field));
    rt::gset(n::G__the_field_on_the_screen, rt::def(&SIG__the_field_on_the_screen, vec![], self::_the_field_on_the_screen));
    rt::gset(n::G__last_turn_answered_from_the_field, rt::def(&SIG__last_turn_answered_from_the_field, vec![], self::_last_turn_answered_from_the_field));
    rt::gset(n::G__says_a_subject_phrase, rt::def(&SIG__says_a_subject_phrase, vec![], self::_says_a_subject_phrase));
    rt::gset(n::G_OPENS_WITH_AN_AUXILIARY, rt::b(B::frozenset, &[rt::split(rt::k(K + 491 /* is are was were can could should do does did will would */))?], &[])?);
    rt::gset(n::G_NAMING, rt::pattern(rt::k(K + 492), &V::Int(0))?);
    rt::gset(n::G__names_the_entry, rt::def(&SIG__names_the_entry, vec![], self::_names_the_entry));
    rt::gset(n::G_DEFINITION_WORD_AT, V::Int(6));
    rt::gset(n::G__a_definition_of_the_entry, rt::def(&SIG__a_definition_of_the_entry, vec![], self::_a_definition_of_the_entry));
    rt::gset(n::G_HANDOVER_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 493))?], &[])?);
    rt::gset(n::G__says_the_ask_whole, rt::def(&SIG__says_the_ask_whole, vec![], self::_says_the_ask_whole));
    rt::gset(n::G__a_why_line_that_names, rt::def(&SIG__a_why_line_that_names, vec![], self::_a_why_line_that_names));
    rt::gset(n::G__names_the_thing_apart_from_the_talk, rt::def(&SIG__names_the_thing_apart_from_the_talk, vec![], self::_names_the_thing_apart_from_the_talk));
    rt::gset(n::G_CHOICE_KINDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 494))?], &[])?);
    rt::gset(n::G__a_choice_with_one_thing_left_out, rt::def(&SIG__a_choice_with_one_thing_left_out, vec![], self::_a_choice_with_one_thing_left_out));
    rt::gset(n::G_THING_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 495))?], &[])?);
    rt::gset(n::G_AFTER_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 496))?], &[])?);
    rt::gset(n::G_NO_THING_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 497))?], &[])?);
    rt::gset(n::G__AUXILIARY, rt::b(B::frozenset, &[rt::split(rt::k(K + 498))?], &[])?);
    rt::gset(n::G__ADJECTIVE_ENDINGS, rt::k(K + 499).clone());
    rt::gset(n::G_ASKS_A_QUANTITY, rt::pattern(rt::k(K + 500 /* \\bhow (?:much|many)\\b|\\bhow (?:long|far|often)\\b */), &V::Int(2))?);
    rt::gset(n::G__describes_the_thing, rt::def(&SIG__describes_the_thing, vec![], self::_describes_the_thing));
    rt::gset(n::G_DESCRIBES_ONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 501))?], &[])?);
    rt::gset(n::G__said_in_the_talk, rt::def(&SIG__said_in_the_talk, vec![], self::_said_in_the_talk));
    rt::gset(n::G__already_in_the_talk, rt::def(&SIG__already_in_the_talk, vec![], self::_already_in_the_talk));
    rt::gset(n::G__names_its_own_thing, rt::def(&SIG__names_its_own_thing, vec![V::Undef, V::None], self::_names_its_own_thing));
    rt::gset(n::G__the_topic_rules_it_out, rt::def(&SIG__the_topic_rules_it_out, vec![], self::_the_topic_rules_it_out));
    rt::gset(n::G__in_context, rt::def(&SIG__in_context, vec![V::Undef, V::Undef, V::None], self::_in_context));
    rt::gset(n::G__from_rewrite, rt::def(&SIG__from_rewrite, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), V::None], self::_from_rewrite));
    rt::gset(n::G_KEEPS, rt::pattern(rt::k(K + 502 /* \\b(?:keep|keeps|keeping|fridge|freezer|freeze|lasts?)\\b */), &V::Int(2))?);
    rt::gset(n::G_FIGURE, rt::pattern(rt::k(K + 503), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_FRIDGE, rt::pattern(rt::k(K + 504), &V::Int(2))?);
    rt::gset(n::G_STORING, rt::b(B::frozenset, &[rt::split(rt::k(K + 505 /* \nstore stores stored storing keep keeps kept keeping\n */))?], &[])?);
    rt::gset(n::G__asks_storing, rt::def(&SIG__asks_storing, vec![], self::_asks_storing));
    rt::gset(n::G__keeping_thing, rt::def(&SIG__keeping_thing, vec![], self::_keeping_thing));
    rt::gset(n::G__the_plan_keeps, rt::def(&SIG__the_plan_keeps, vec![], self::_the_plan_keeps));
    rt::gset(n::G__keeping_entry, rt::def(&SIG__keeping_entry, vec![V::Undef, V::Undef, V::None, V::Bool(false)], self::_keeping_entry));
    rt::gset(n::G__in_this_conversation, rt::def(&SIG__in_this_conversation, vec![], self::_in_this_conversation));
    rt::gset(n::G__in_bare_context, rt::def(&SIG__in_bare_context, vec![V::Undef, V::Undef, V::None], self::_in_bare_context));
    rt::gset(n::G__reply_of, rt::def(&SIG__reply_of, vec![], self::_reply_of));
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 506), &V::Int(2))?);
    rt::gset(n::G_NUMBER_IN_TEXT, rt::pattern(rt::k(K + 507 /* \\d+(?:\\.\\d+)? */), &V::Int(0))?);
    rt::gset(n::G__figures_of, rt::def(&SIG__figures_of, vec![], self::_figures_of));
    rt::gset(n::G__new_figure, rt::def(&SIG__new_figure, vec![], self::_new_figure));
    rt::gset(n::G__adds_a_figure, rt::def(&SIG__adds_a_figure, vec![], self::_adds_a_figure));
    rt::gset(n::G_A_PUT_RIGHT, rt::pattern(rt::k(K + 508), &V::Int(2))?);
    rt::gset(n::G__a_figure_put_right, rt::def(&SIG__a_figure_put_right, vec![], self::_a_figure_put_right));
    rt::gset(n::G__without_the_figures, rt::def(&SIG__without_the_figures, vec![], self::_without_the_figures));
    rt::gset(n::G__the_entry_asked_again, rt::def(&SIG__the_entry_asked_again, vec![], self::_the_entry_asked_again));
    rt::gset(n::G__the_part_a_longer_variant_adds, rt::def(&SIG__the_part_a_longer_variant_adds, vec![], self::_the_part_a_longer_variant_adds));
    rt::gset(n::G__payload, rt::def(&SIG__payload, vec![], self::_payload));
    rt::gset(n::G__the_sentence_owed, rt::def(&SIG__the_sentence_owed, vec![], self::_the_sentence_owed));
    rt::gset(n::G_STAND_IN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 509))?], &[])?);
    rt::gset(n::G_STAND_IN_PHRASES, rt::k(K + 510).clone());
    rt::gset(n::G_STAND_IN_TARGET, rt::pattern(rt::k(K + 511), &V::Int(2))?);
    rt::gset(n::G__wants_a_stand_in, rt::def(&SIG__wants_a_stand_in, vec![], self::_wants_a_stand_in));
    rt::gset(n::G__a_swap_row, rt::def(&SIG__a_swap_row, vec![], self::_a_swap_row));
    rt::gset(n::G_PRICE_LIMIT, rt::pattern(rt::k(K + 512), &V::Int(2))?);
    rt::gset(n::G_PRICE_NOT_OVER, rt::pattern(rt::k(K + 513), &V::Int(2))?);
    rt::gset(n::G_PRICE_BARE, rt::pattern(rt::k(K + 514 /* \\b(\\d{1,4})(?:\\.\\d\\d?)?\\s*(?:pounds?|quid|\\u00a3)\\b */), &V::Int(2))?);
    rt::gset(n::G_PRICE_OVER, rt::pattern(rt::k(K + 515), &V::Int(2))?);
    rt::gset(n::G_PRICE_WORDS, rt::k(K + 516).clone());
    rt::gset(n::G_CHEAPER, rt::pattern(rt::k(K + 517 /* \\b(?:cheaper|more affordable|less expensive)\\b */), &V::Int(2))?);
    rt::gset(n::G_LIMIT_SHAPE, rt::pattern(rt::k(K + 518 /* \\d|\\btenner\\b|\\bfiver\\b|\\bcheaper\\b|affordable */), &V::Int(2))?);
    rt::gset(n::G_LIMIT_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 519))?], &[])?);
    rt::gset(n::G_INTEREST_ALIASES, rt::k(K + 520).clone());
    rt::gset(n::G__price_limit, rt::def(&SIG__price_limit, vec![], self::_price_limit));
    rt::gset(n::G_GIFT_WORD, rt::pattern(rt::k(K + 521 /* \\b(?:present|presents|gift|gifts)\\b */), &V::Int(0))?);
    rt::gset(n::G__only_a_limit, rt::def(&SIG__only_a_limit, vec![], self::_only_a_limit));
    rt::gset(n::G__a_gift_entry, rt::def(&SIG__a_gift_entry, vec![], self::_a_gift_entry));
    rt::gset(n::G__a_gift_just_answered, rt::def(&SIG__a_gift_just_answered, vec![], self::_a_gift_just_answered));
    rt::gset(n::G__asks_what_to_give, rt::def(&SIG__asks_what_to_give, vec![], self::_asks_what_to_give));
    rt::gset(n::G__the_interests, rt::def(&SIG__the_interests, vec![], self::_the_interests));
    rt::gset(n::G__the_entry_reply, rt::def(&SIG__the_entry_reply, vec![], self::_the_entry_reply));
    rt::gset(n::G__the_present_with_a_price, rt::def(&SIG__the_present_with_a_price, vec![], self::_the_present_with_a_price));
    rt::gset(n::G__HOW_TO_SHAPES, rt::k(K + 522).clone());
    rt::gset(n::G_HOW_TO, rt::pattern(&rt::g_checked(n::G__HOW_TO_SHAPES, "_HOW_TO_SHAPES")?, &V::Int(0))?);
    rt::gset(n::G_MONEY_SAID, rt::pattern(rt::k(K + 523), &V::Int(2))?);
    rt::gset(n::G_PRICE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 524))?], &[])?);
    rt::gset(n::G_PRICE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 525))?], &[])?);
    rt::gset(n::G__asks_a_price, rt::def(&SIG__asks_a_price, vec![], self::_asks_a_price));
    rt::gset(n::G__names_what_it_wants_priced, rt::def(&SIG__names_what_it_wants_priced, vec![], self::_names_what_it_wants_priced));
    rt::gset(n::G_SAME_WHERE, rt::k(K + 526 /* The same goes for {thing}: {said} */).clone());
    rt::gset(n::G_LEAD_PREPOSITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 527))?], &[])?);
    rt::gset(n::G_MOST_SAME, V::Int(220));
    rt::gset(n::G_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 528 /* the a an my our your his her its their this that these those */))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 529 /* again pardon sorry eh huh */))?], &[])?);
    rt::gset(n::G_ONLY_THE_ASK, rt::bit_or(&rt::g_checked(n::G_NOT_A_THING, "NOT_A_THING")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 530))?], &[])?)?);
    rt::gset(n::G_CLAUSE_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 531))?], &[])?);
    rt::gset(n::G_SAME_PLAIN, rt::k(K + 532 /* Then the same holds: {said} */).clone());
    rt::gset(n::G__same_where_they_asked, rt::def(&SIG__same_where_they_asked, vec![], self::_same_where_they_asked));
    rt::gset(n::G__mid_sentence, rt::def(&SIG__mid_sentence, vec![], self::_mid_sentence));
    rt::gset(n::G_ROOMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 533))?], &[])?);
    rt::gset(n::G_NAMED_PLACES, rt::bit_or(&rt::g_checked(n::G_ROOMS, "ROOMS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 534))?], &[])?)?);
    rt::gset(n::G__holds_where_they_asked, rt::def(&SIG__holds_where_they_asked, vec![], self::_holds_where_they_asked));
    rt::gset(n::G__the_method_in, rt::def(&SIG__the_method_in, vec![], self::_the_method_in));
    rt::gset(n::G__room_they_asked_about, rt::def(&SIG__room_they_asked_about, vec![], self::_room_they_asked_about));
    rt::gset(n::G__a_place_of_the_same_kind, rt::def(&SIG__a_place_of_the_same_kind, vec![], self::_a_place_of_the_same_kind));
    rt::gset(n::G__a_place_they_asked, rt::def(&SIG__a_place_they_asked, vec![], self::_a_place_they_asked));
    rt::gset(n::G__key_terms, rt::def(&SIG__key_terms, vec![], self::_key_terms));
    rt::gset(n::G__written_for, rt::def(&SIG__written_for, vec![], self::_written_for));
    rt::gset(n::G__more_than_the_thing, rt::def(&SIG__more_than_the_thing, vec![], self::_more_than_the_thing));
    rt::gset(n::G__about_the_rest_of_the_question, rt::def(&SIG__about_the_rest_of_the_question, vec![], self::_about_the_rest_of_the_question));
    rt::gset(n::G__offer, rt::def(&SIG__offer, vec![], self::_offer));
    rt::gset(n::G_KEEPING_FROM_THE_ANSWER, rt::k(K + 535 /* keeping-from-the-answer */).clone());
    rt::gset(n::G__keeping_in_the_answer_before, rt::def(&SIG__keeping_in_the_answer_before, vec![], self::_keeping_in_the_answer_before));
    rt::gset(n::G_KEEPING_CLAUSE, rt::pattern(rt::k(K + 536), &V::Int(2))?);
    rt::gset(n::G_KEEPS_A_FIGURE, rt::pattern(rt::k(K + 537), &V::Int(2))?);
    rt::gset(n::G__keeping_reader, rt::def(&SIG__keeping_reader, vec![], self::_keeping_reader));
    rt::gset(n::G_DEGREES, rt::pattern(rt::k(K + 538 /* \\b(\\d{2,3})\\s*(?:c\\b|degrees) */), &V::Int(2))?);
    rt::gset(n::G_COOKED_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 539))?], &[])?);
    rt::gset(n::G__cooked_thing, rt::def(&SIG__cooked_thing, vec![], self::_cooked_thing));
    rt::gset(n::G__the_plan_for, rt::def(&SIG__the_plan_for, vec![], self::_the_plan_for));
    rt::gset(n::G_COOK_VERB, rt::pattern(rt::k(K + 540), &V::Int(2))?);
    rt::gset(n::G_KEEPS_ANSWER, rt::pattern(rt::k(K + 541 /* \\b(?:keeps?|lasts?|freezes?|fridge|freezer|cooler)\\b */), &V::Int(2))?);
    rt::gset(n::G_KEEPS_ASK, rt::pattern(rt::k(K + 542), &V::Int(2))?);
    rt::gset(n::G_PRONOUN_OBJECTS, rt::b(B::frozenset, &[rt::k(K + 543).clone()], &[])?);
    rt::gset(n::G_REHEAT_ASK, rt::pattern(rt::k(K + 544), &V::Int(2))?);
    rt::gset(n::G_REHEAT_REPLY, rt::k(K + 545).clone());
    rt::gset(n::G__names_another_food, rt::def(&SIG__names_another_food, vec![], self::_names_another_food));
    rt::gset(n::G_KEEPING_WORD, rt::pattern(rt::k(K + 546), &V::Int(2))?);
    rt::gset(n::G__the_food_named, rt::def(&SIG__the_food_named, vec![], self::_the_food_named));
    rt::gset(n::G__a_cooking_ask_after_a_keeping_answer, rt::def(&SIG__a_cooking_ask_after_a_keeping_answer, vec![], self::_a_cooking_ask_after_a_keeping_answer));
    rt::gset(n::G__the_plan_answers_this, rt::def(&SIG__the_plan_answers_this, vec![], self::_the_plan_answers_this));
    rt::gset(n::G__the_plan_said_again, rt::def(&SIG__the_plan_said_again, vec![], self::_the_plan_said_again));
    rt::gset(n::G__filling_in_an_emergency, rt::def(&SIG__filling_in_an_emergency, vec![], self::_filling_in_an_emergency));
    rt::gset(n::G__usable, rt::def(&SIG__usable, vec![], self::_usable));
    rt::gset(n::G__next_usable, rt::def(&SIG__next_usable, vec![], self::_next_usable));
    rt::gset(n::G__without_names, rt::def(&SIG__without_names, vec![], self::_without_names));
    rt::gset(n::G_REWORD_ASKS, rt::k(K + 547).clone());
    rt::gset(n::G_CHECK_ASKS, rt::k(K + 548).clone());
    rt::gset(n::G_TONE_WORDS, rt::k(K + 549).clone());
    rt::gset(n::G_TONING_WORDS, rt::freeze({ let mut t1595 = rt::Set::default();
    for x1596 in rt::iter(&rt::method(&rt::g_checked(n::G_TONE_WORDS, "TONE_WORDS")?, "values", &[], &[])?)? {
    let v_words = x1596;
    for x1597 in rt::iter(&v_words)? {
    let v_word = x1597;
    let y1595 = v_word.clone();
    rt::set_put(&mut t1595, y1595)?;
    }
    }
t1595 }));
    rt::gset(n::G_JOINING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 550))?], &[])?);
    rt::gset(n::G_TONE_DESCRIPTORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 551))?], &[])?);
    rt::gset(n::G__only_the_tone, rt::def(&SIG__only_the_tone, vec![], self::_only_the_tone));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_DEMANDS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 552 /* \\bi want\\b */), &V::Int(2))?, rt::k(K + 553 /* I'd like */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 554 /* \\bi need you to\\b */), &V::Int(2))?, rt::k(K + 555 /* Could you */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 556 /* \\bi demand\\b */), &V::Int(2))?, rt::k(K + 557 /* I'd ask for */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 558 /* \\bgive me\\b */), &V::Int(2))?, rt::k(K + 559 /* could I have */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 560 /* \\byou need to\\b */), &V::Int(2))?, rt::k(K + 561 /* could you */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 562 /* \\byou must\\b */), &V::Int(2))?, rt::k(K + 563 /* would you be able to */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 564 /* \\byou never\\b */), &V::Int(2))?, rt::k(K + 565 /* it sometimes feels like you don't */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 566 /* \\byou always\\b */), &V::Int(2))?, rt::k(K + 567 /* it sometimes feels like you always */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 568 /* \\bi'm sick of\\b */), &V::Int(2))?, rt::k(K + 569 /* I'm fed up with */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 570 /* \\bi am sick of\\b */), &V::Int(2))?, rt::k(K + 569 /* I'm fed up with */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 571 /* \\bi'm fed up of\\b */), &V::Int(2))?, rt::k(K + 569 /* I'm fed up with */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 572 /* \\bsort it out\\b */), &V::Int(2))?, rt::k(K + 573 /* look into it */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 574 /* \\bright now\\b */), &V::Int(2))?, rt::k(K + 0 /*  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 575 /* \\bimmediately\\b */), &V::Int(2))?, rt::k(K + 576 /* as soon as you can */).clone()])]));
    rt::gset(n::G__reword_ask, rt::def(&SIG__reword_ask, vec![], self::_reword_ask));
    rt::gset(n::G__tone_of, rt::def(&SIG__tone_of, vec![], self::_tone_of));
    rt::gset(n::G__softened, rt::def(&SIG__softened, vec![], self::_softened));
    rt::gset(n::G_CONTINUED, rt::pattern(rt::k(K + 577), &V::Int(0))?);
    rt::gset(n::G__last_rewrite, rt::def(&SIG__last_rewrite, vec![], self::_last_rewrite));
    rt::gset(n::G_HARD_TO_SAY, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 578), &V::Int(0))?, rt::k(K + 579).clone(), rt::k(K + 580).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 581 /* \\b(pay me|owe me|my money|the money back|refund|invoice)\\b */), &V::Int(0))?, rt::k(K + 582 /* I'd like to sort out what I'm owed, please. */).clone(), rt::k(K + 583).clone()])]));
    rt::gset(n::G__hard_to_say, rt::def(&SIG__hard_to_say, vec![], self::_hard_to_say));
    rt::gset(n::G__rewritten, rt::def(&SIG__rewritten, vec![V::Undef, V::Undef, V::Bool(false)], self::_rewritten));
    rt::gset(n::G_THEIR_EAT, rt::pattern(rt::k(K + 584), &V::Int(2))?);
    rt::gset(n::G_COOK_WORD, rt::pattern(rt::k(K + 585), &V::Int(2))?);
    rt::gset(n::G_SAID_WORD, rt::pattern(rt::k(K + 586), &V::Int(2))?);
    rt::gset(n::G_EAT_VERB, rt::pattern(rt::k(K + 587), &V::Int(0))?);
    rt::gset(n::G_DIET_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 588))?], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 589))?], &[])?);
    rt::gset(n::G__asks_about_a_food, rt::def(&SIG__asks_about_a_food, vec![], self::_asks_about_a_food));
    rt::gset(n::G__someones_else_diet, rt::def(&SIG__someones_else_diet, vec![], self::_someones_else_diet));
    rt::gset(n::G__a_guest_restriction, rt::def(&SIG__a_guest_restriction, vec![], self::_a_guest_restriction));
    rt::gset(n::G_MEAT_FREE, rt::pattern(rt::k(K + 590), &V::Int(2))?);
    rt::gset(n::G__names_someone_else, rt::def(&SIG__names_someone_else, vec![], self::_names_someone_else));
    rt::gset(n::G_WRITE_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 591))?], &[])?);
    rt::gset(n::G__a_writing_job, rt::def(&SIG__a_writing_job, vec![], self::_a_writing_job));
    rt::gset(n::G_A_TASTE_OF_THEIRS, rt::pattern(rt::k(K + 592), &V::Int(2))?);
    rt::gset(n::G__asks_about_their_taste, rt::def(&SIG__asks_about_their_taste, vec![], self::_asks_about_their_taste));
    rt::gset(n::G__about_them_alone, rt::def(&SIG__about_them_alone, vec![], self::_about_them_alone));
    rt::gset(n::G_COMPLAINT, rt::pattern(rt::k(K + 593), &V::Int(2))?);
    rt::gset(n::G_HEALTH_DOMAINS, rt::b(B::frozenset, &[rt::k(K + 594).clone()], &[])?);
    rt::gset(n::G__HEALTH, V::list(vec![]));
    rt::gset(n::G__health_entries, rt::def(&SIG__health_entries, vec![], self::_health_entries));
    rt::gset(n::G__names_a_typed_word, rt::def(&SIG__names_a_typed_word, vec![], self::_names_a_typed_word));
    rt::gset(n::G_DETAIL_LINE, rt::pattern(rt::k(K + 595), &V::Int(2))?);
    rt::gset(n::G_CIRCUMSTANCE, rt::k(K + 596).clone());
    rt::gset(n::G__circumstances, rt::def(&SIG__circumstances, vec![], self::_circumstances));
    rt::gset(n::G_DETAIL_FRAMES, rt::k(K + 597).clone());
    rt::gset(n::G__detail_frame, rt::def(&SIG__detail_frame, vec![], self::_detail_frame));
    rt::gset(n::G__a_figure_the_answer_has, rt::def(&SIG__a_figure_the_answer_has, vec![], self::_a_figure_the_answer_has));
    rt::gset(n::G__a_detail_answered, rt::def(&SIG__a_detail_answered, vec![], self::_a_detail_answered));
    rt::gset(n::G__a_complaint_answered, rt::def(&SIG__a_complaint_answered, vec![], self::_a_complaint_answered));
    rt::gset(n::G__a_dish_was_offered, rt::def(&SIG__a_dish_was_offered, vec![], self::_a_dish_was_offered));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_LENGTH_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 598))?], &[])?);
    rt::gset(n::G__asks_only_the_length, rt::def(&SIG__asks_only_the_length, vec![], self::_asks_only_the_length));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_claims_instead, rt::def(&SIG_claims_instead, vec![V::Undef, V::None], self::claims_instead));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::g(n::G_claims_instead));
    rt::gset(n::G__a_limit_on_the_plan, rt::def(&SIG__a_limit_on_the_plan, vec![], self::_a_limit_on_the_plan));
    rt::gset(n::G_THEIR_OWN_ASK, rt::pattern(rt::k(K + 599), &V::Int(2))?);
    rt::gset(n::G__a_bare_thanks, rt::def(&SIG__a_bare_thanks, vec![], self::_a_bare_thanks));
    rt::gset(n::G__a_judgement_of_the_figure_on_the_table, rt::def(&SIG__a_judgement_of_the_figure_on_the_table, vec![], self::_a_judgement_of_the_figure_on_the_table));
    rt::gset(n::G__AN_ANSWER, rt::b(B::frozenset, &[rt::k(K + 600).clone()], &[])?);
    rt::gset(n::G__the_bot_has_something_to_go_over, rt::def(&SIG__the_bot_has_something_to_go_over, vec![], self::_the_bot_has_something_to_go_over));
    rt::gset(n::G__the_line_asks_what_this_one_meant, rt::def(&SIG__the_line_asks_what_this_one_meant, vec![], self::_the_line_asks_what_this_one_meant));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__the_question_with_the_place_on_it, rt::def(&SIG__the_question_with_the_place_on_it, vec![], self::_the_question_with_the_place_on_it));
    rt::gset(n::G__TURN_ONLY, rt::k(K + 601).clone());
    rt::gset(n::G__of_its_own, rt::def(&SIG__of_its_own, vec![], self::_of_its_own));
    rt::gset(n::G__keep_the_answer, rt::def(&SIG__keep_the_answer, vec![], self::_keep_the_answer));
    rt::gset(n::G__the_sentence_it_names, rt::def(&SIG__the_sentence_it_names, vec![], self::_the_sentence_it_names));
    rt::gset(n::G__fitted_to_what_they_eat, rt::def(&SIG__fitted_to_what_they_eat, vec![], self::_fitted_to_what_they_eat));
    rt::gset(n::G__DISH_NAME_IN_TEXT, rt::pattern(rt::k(K + 602), &V::Int(2))?);
    rt::gset(n::G__the_dish_by_name, rt::def(&SIG__the_dish_by_name, vec![], self::_the_dish_by_name));
    rt::gset(n::G__the_same_answer_again, rt::def(&SIG__the_same_answer_again, vec![], self::_the_same_answer_again));
    rt::gset(n::G__the_figure_the_thing_we_are_on_holds, rt::def(&SIG__the_figure_the_thing_we_are_on_holds, vec![], self::_the_figure_the_thing_we_are_on_holds));
    rt::gset(n::G__a_length_ask_with_no_figure, rt::def(&SIG__a_length_ask_with_no_figure, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_a_length_ask_with_no_figure));
    rt::gset(n::G__a_city_card_asks_which_first, rt::def(&SIG__a_city_card_asks_which_first, vec![], self::_a_city_card_asks_which_first));
    rt::gset(n::G__the_answer_in_front, rt::def(&SIG__the_answer_in_front, vec![], self::_the_answer_in_front));
    rt::gset(n::G_TAKEN_BACK_OPENER, rt::pattern(rt::k(K + 603), &V::Int(2))?);
    rt::gset(n::G_LEAD_ASK, rt::pattern(rt::k(K + 604), &V::Int(0))?);
    rt::gset(n::G_LEAD_ROWS, rt::k(K + 605).clone());
    rt::gset(n::G_LEAD_VERB, rt::pattern(rt::k(K + 606), &V::Int(0))?);
    rt::gset(n::G_LEAD_ANY, rt::k(K + 607).clone());
    rt::gset(n::G__a_lead_time, rt::def(&SIG__a_lead_time, vec![], self::_a_lead_time));
    rt::gset(n::G__the_thing_has_got_better, rt::def(&SIG__the_thing_has_got_better, vec![], self::_the_thing_has_got_better));
    rt::gset(n::G_A_CASE_ASK, rt::pattern(rt::k(K + 608), &V::Int(2))?);
    rt::gset(n::G_A_CASE_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 609))?], &[])?);
    rt::gset(n::G__a_case_of_the_answer_in_hand, rt::def(&SIG__a_case_of_the_answer_in_hand, vec![], self::_a_case_of_the_answer_in_hand));
    rt::gset(n::G__answer, rt::def(&SIG__answer, vec![], self::_answer));
    rt::gset(n::G__A_CLAUSE_OF_THE_ANSWER, V::Int(14));
    rt::gset(n::G__a_measure_about_the_subject, rt::def(&SIG__a_measure_about_the_subject, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_a_measure_about_the_subject));
    rt::gset(n::G__A_SHORT_ANSWER, V::Int(12));
    rt::gset(n::G__the_line_already_has_its_answer, rt::def(&SIG__the_line_already_has_its_answer, vec![], self::_the_line_already_has_its_answer));
    rt::gset(n::G__A_HOW_LONG, rt::pattern(rt::k(K + 610 /* \\bhow\\s+long\\b */), &V::Int(2))?);
    rt::gset(n::G__A_REPAIR, rt::pattern(rt::k(K + 611), &V::Int(2))?);
    rt::gset(n::G__names_a_repair, rt::def(&SIG__names_a_repair, vec![], self::_names_a_repair));
    rt::gset(n::G__the_entry_names, rt::def(&SIG__the_entry_names, vec![], self::_the_entry_names));
    rt::gset(n::G__the_plan_said, rt::def(&SIG__the_plan_said, vec![], self::_the_plan_said));
    rt::gset(n::G__PART_OF, rt::pattern(rt::k(K + 612 /* ^\\s*(?P<part>[a-z][a-z -]{1,24}?)\\s+of\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_part_is_what_answers, rt::def(&SIG__the_part_is_what_answers, vec![], self::_the_part_is_what_answers));
    rt::gset(n::G__PART_OF_WORDS, rt::pattern(rt::k(K + 613 /* [a-z]{3,} */), &V::Int(0))?);
    rt::gset(n::G__ATTACHED_TO_THE_LAST_TURN, rt::pattern(rt::k(K + 614), &V::Int(2))?);
    rt::gset(n::G__the_part_of_the_thing_they_named, rt::def(&SIG__the_part_of_the_thing_they_named, vec![], self::_the_part_of_the_thing_they_named));
    rt::gset(n::G__the_report_is_answered, rt::def(&SIG__the_report_is_answered, vec![], self::_the_report_is_answered));
    rt::gset(n::G_A_DEGREE, rt::b(B::frozenset, &[rt::split(rt::k(K + 615))?], &[])?);
    rt::gset(n::G__the_fact_is_what_is_answered, rt::def(&SIG__the_fact_is_what_is_answered, vec![V::Undef, V::Undef, V::Undef, V::None], self::_the_fact_is_what_is_answered));
    rt::gset(n::G__ask_a_line_of_its_own, rt::def(&SIG__ask_a_line_of_its_own, vec![], self::_ask_a_line_of_its_own));
    rt::gset(n::G__the_entry_key_words, rt::def(&SIG__the_entry_key_words, vec![], self::_the_entry_key_words));
    rt::gset(n::G__the_practice_is_answered, rt::def(&SIG__the_practice_is_answered, vec![], self::_the_practice_is_answered));
    rt::gset(n::G__A_YES_NO_ASK, rt::pattern(rt::k(K + 616), &V::Int(2))?);
    rt::gset(n::G_MOAN_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 617))?], &[])?);
    rt::gset(n::G__the_ask_behind_a_moan, rt::def(&SIG__the_ask_behind_a_moan, vec![], self::_the_ask_behind_a_moan));
    rt::gset(n::G_MOAN_VERB_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 618 /* get do make cook pick find manage */))?], &[])?);
    rt::gset(n::G__ask_a_rewritten_line, rt::def(&SIG__ask_a_rewritten_line, vec![], self::_ask_a_rewritten_line));
    rt::gset(n::G__A_PERIOD, rt::pattern(rt::k(K + 619), &V::Int(2))?);
    rt::gset(n::G_BARE_SAY_NO, rt::pattern(rt::k(K + 620), &V::Int(2))?);
    rt::gset(n::G__turns_on_this_line, rt::def(&SIG__turns_on_this_line, vec![], self::_turns_on_this_line));
    rt::gset(n::G__without_lead_in, rt::def(&SIG__without_lead_in, vec![], self::_without_lead_in));
    rt::gset(n::G_A_CALL_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 621))?], &[])?);
    rt::gset(n::G__the_line_again, rt::def(&SIG__the_line_again, vec![], self::_the_line_again));
    rt::gset(n::G__FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 622))?], &[])?);
    rt::gset(n::G__MINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 623 /* my our i me mine ours */))?], &[])?);
    rt::gset(n::G__SLOT_KEYS, rt::freeze({ let mut t1598 = rt::Set::default();
    for x1599 in rt::iter(&rt::g_checked(crate::memory::recall::n::G_SUBJECTS, "SUBJECTS")?)? {
    let u1600 = rt::unpack(&x1599, 2)?;
    let v_key = u1600[0].clone();
    let v__ = u1600[1].clone();
    let y1598 = v_key.clone();
    rt::set_put(&mut t1598, y1598)?;
    }
t1598 }));
    rt::gset(n::G__STORED_VALUE, { let mut d1601 = rt::Dict::default();
rt::dict_put(&mut d1601, rt::k(K + 624 /* budget */).clone(), rt::b(B::frozenset, &[rt::k(K + 625).clone()], &[])?)?;
V::dict(d1601) });
    rt::gset(n::G__HOW_TO, rt::pattern(rt::k(K + 626 /* \\b(?:how|help|make|sort|fix|plan|start|do)\\b */), &V::Int(0))?);
    rt::gset(n::G__COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 627 /* is are was were s */))?], &[])?);
    rt::gset(n::G__stated_with_copula, rt::def(&SIG__stated_with_copula, vec![], self::_stated_with_copula));
    rt::gset(n::G__nothing_but_the_slot, rt::def(&SIG__nothing_but_the_slot, vec![], self::_nothing_but_the_slot));
    rt::gset(n::G__COOKING_DOMAIN, rt::b(B::frozenset, &[rt::k(K + 628).clone()], &[])?);
    rt::gset(n::G__the_food_they_do_not_eat, rt::def(&SIG__the_food_they_do_not_eat, vec![], self::_the_food_they_do_not_eat));
    rt::gset(n::G__store_keeps_the_line, rt::def(&SIG__store_keeps_the_line, vec![], self::_store_keeps_the_line));
    rt::gset(n::G__OVEN_CHECK_WORDS, rt::k(K + 629).clone());
    rt::gset(n::G__OVEN_WORDS, rt::k(K + 630).clone());
    rt::gset(n::G__PROPERTY_WORDS, rt::k(K + 631).clone());
    rt::gset(n::G__says_line, rt::def(&SIG__says_line, vec![], self::_says_line));
    rt::gset(n::G_PICK_FRAME, rt::pattern(rt::k(K + 632), &V::Int(2))?);
    rt::gset(n::G__a_pick_is_asked, rt::def(&SIG__a_pick_is_asked, vec![], self::_a_pick_is_asked));
    rt::gset(n::G__the_line_as_said, rt::def(&SIG__the_line_as_said, vec![], self::_the_line_as_said));
    rt::gset(n::G_OFFICE_WHO, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_SUMMONS_WHO, "SUMMONS_WHO")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 633))?], &[])?)?);
    rt::gset(n::G_OFFICE_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 634))?], &[])?);
    rt::gset(n::G__only_the_office, rt::def(&SIG__only_the_office, vec![], self::_only_the_office));
    rt::gset(n::G__a_food_named_of_its_own, rt::def(&SIG__a_food_named_of_its_own, vec![], self::_a_food_named_of_its_own));
    rt::gset(n::G__keeping_about_the_food_there, rt::def(&SIG__keeping_about_the_food_there, vec![], self::_keeping_about_the_food_there));
    rt::gset(n::G__the_answer_on_the_table, rt::def(&SIG__the_answer_on_the_table, vec![], self::_the_answer_on_the_table));
    rt::gset(n::G__already_on_the_screen, rt::def(&SIG__already_on_the_screen, vec![V::Undef, V::Undef, V::Int(4)], self::_already_on_the_screen));
    rt::gset(n::G__READ_AGAIN, rt::pattern(rt::k(K + 635), &V::Int(2))?);
    rt::gset(n::G__VERSE_FORM_WORD, rt::pattern(rt::k(K + 636), &V::Int(2))?);
    rt::gset(n::G__the_verse_said_again, rt::def(&SIG__the_verse_said_again, vec![], self::_the_verse_said_again));
    rt::gset(n::G__REPEAT_OPENS, rt::pattern(rt::k(K + 637), &V::Int(2))?);
    rt::gset(n::G__A_BARE_MEASURE, rt::pattern(rt::k(K + 638), &V::Int(2))?);
    rt::gset(n::G__the_sentence_around, rt::def(&SIG__the_sentence_around, vec![], self::_the_sentence_around));
    rt::gset(n::G__the_sentence_with_a_figure, rt::def(&SIG__the_sentence_with_a_figure, vec![], self::_the_sentence_with_a_figure));
    rt::gset(n::G_SAID_OUT_LOUD, rt::pattern(rt::k(K + 639), &V::Int(2))?);
    rt::gset(n::G_A_PERSON, rt::k(K + 640).clone());
    rt::gset(n::G_SAYING_IT_TO, rt::pattern(&rt::add(&rt::add(rt::k(K + 641), &rt::g_checked(n::G_A_PERSON, "A_PERSON")?)?, rt::k(K + 642 /* \\b(?!['\\u2019]s) */))?, &V::Int(2))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_YOUR_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 643 /* \\byour\\s+ */), &rt::g_checked(n::G_A_PERSON, "A_PERSON")?)?, rt::k(K + 642 /* \\b(?!['\\u2019]s) */))?, &V::Int(2))?);
    rt::gset(n::G__TWO_SENTENCES, rt::pattern(rt::k(K + 644 /* \\s*(?:[^.!?]*[.!?]){1,2} */), &V::Int(0))?);
    rt::gset(n::G__puts_it_to_someone, rt::def(&SIG__puts_it_to_someone, vec![], self::_puts_it_to_someone));
    rt::gset(n::G__the_ask_is_for_words, rt::def(&SIG__the_ask_is_for_words, vec![], self::_the_ask_is_for_words));
    rt::gset(n::G__respond, rt::def(&SIG__respond, vec![], self::_respond));
    rt::gset(n::G__never_twice, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_respond, crate::memory::again::replied(&[rt::g_checked(n::G_respond, "respond")?])?);
    rt::gset(n::G_paragraph, rt::import_from(crate::memory::ID, "paragraph")?);
    rt::gset(n::G_respond, crate::memory::paragraph::then_framed(&[rt::g_checked(n::G_respond, "respond")?])?);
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
