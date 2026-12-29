//! Generated from `bot/modules/memory_store.py` by tools/py2rs.py.
//!
//! The memory store at work: remember what the user says, and answer questions about it.
//!
//! PRIORITY 7000 (README routing bands: memory recall that must lead). It observes every line and
//! keeps the shared keys in bot/memory/; it only proposes a reply when the user asks about the
//! conversation itself ("what did I say my job was?", "what were we talking about?"), so it passes
//! on every ordinary question.
//!
//! One exception, in the same spirit: when the person hands a choice back ("you pick", "your
//! call"), the answer is one of the options the bot itself offered a turn ago, so the store reads
//! the bot's own last reply for them (bot/memory/choice.py).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 464;
const K: u32 = 69788;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 35429;
    pub const G_datetime: u32 = 35430;
    pub const G_random: u32 = 35431;
    pub const G_re: u32 = 35432;
    pub const G_pick: u32 = 35433;
    pub const G_with_a_tail: u32 = 35434;
    pub const G_content: u32 = 35435;
    pub const G_current: u32 = 35436;
    pub const G_forget: u32 = 35437;
    pub const G_forms: u32 = 35438;
    pub const G_is_follow_up: u32 = 35439;
    pub const G_keywords: u32 = 35440;
    pub const G_last_bot: u32 = 35441;
    pub const G_last_module: u32 = 35442;
    pub const G_last_user: u32 = 35443;
    pub const G_log: u32 = 35444;
    pub const G_name: u32 = 35445;
    pub const G_note: u32 = 35446;
    pub const G_others: u32 = 35447;
    pub const G_plan_line: u32 = 35448;
    pub const G_plan_sentence: u32 = 35449;
    pub const G_recent: u32 = 35450;
    pub const G_remember: u32 = 35451;
    pub const G_remember_answer: u32 = 35452;
    pub const G_remember_other: u32 = 35453;
    pub const G_resumed: u32 = 35454;
    pub const G_return_target: u32 = 35455;
    pub const G_stem: u32 = 35456;
    pub const G_thread: u32 = 35457;
    pub const G_user: u32 = 35458;
    pub const G_you: u32 = 35459;
    pub const G_ack: u32 = 35460;
    pub const G_A_QUESTION_ASKED: u32 = 35461;
    pub const G_NOT_A_PLACE_VALUE: u32 = 35462;
    pub const G_OTHER_PLACE: u32 = 35463;
    pub const G_OTHER_PLACE_PRONOUN: u32 = 35464;
    pub const G_PLACE_ENDS: u32 = 35465;
    pub const G__a_place: u32 = 35466;
    pub const G__a_town_moved: u32 = 35467;
    pub const G__asked_person: u32 = 35468;
    pub const G__other_place: u32 = 35469;
    pub const G__said_places: u32 = 35470;
    pub const G__the_place_alone: u32 = 35471;
    pub const G_a_change: u32 = 35472;
    pub const G_a_reason: u32 = 35473;
    pub const G__spoken_as_numbers: u32 = 35474;
    pub const G_pending: u32 = 35475;
    pub const G_second_half: u32 = 35476;
    pub const G_choose: u32 = 35477;
    pub const G_condition: u32 = 35478;
    pub const G_decided: u32 = 35479;
    pub const G_company: u32 = 35480;
    pub const G_spent: u32 = 35481;
    pub const G_family_name: u32 = 35482;
    pub const G_without_filler: u32 = 35483;
    pub const G_without_the_end_shrug: u32 = 35484;
    pub const G_guest: u32 = 35485;
    pub const G_plans: u32 = 35486;
    pub const G_carries_a_name: u32 = 35487;
    pub const G_ASKS_ABOUT_A_TASTE: u32 = 35488;
    pub const G_ASKS_FOR_TASTES: u32 = 35489;
    pub const G_TASTE_ASKED_ABOUT: u32 = 35490;
    pub const G_read_tastes: u32 = 35491;
    pub const G_extract: u32 = 35492;
    pub const G_cooking: u32 = 35493;
    pub const G_units: u32 = 35494;
    pub const G_solve: u32 = 35495;
    pub const G_how_many: u32 = 35496;
    pub const G_rates_reader: u32 = 35497;
    pub const G__keep_the_times: u32 = 35498;
    pub const G__the_time_they_said: u32 = 35499;
    pub const G__a_plain_time_ask: u32 = 35500;
    pub const G_history: u32 = 35501;
    pub const G_narrow: u32 = 35502;
    pub const G_hours_after: u32 = 35503;
    pub const G_named_thing: u32 = 35504;
    pub const G_recall: u32 = 35505;
    pub const G_reminded: u32 = 35506;
    pub const G_about_the_choice: u32 = 35507;
    pub const G_resize: u32 = 35508;
    pub const G_turned_down: u32 = 35509;
    pub const G_a_repair: u32 = 35510;
    pub const G_told_about: u32 = 35511;
    pub const G_a_hurting_part: u32 = 35512;
    pub const G_already_answer: u32 = 35513;
    pub const G_asks_what_today_is: u32 = 35514;
    pub const G_the_part_asked: u32 = 35515;
    pub const G_until_answer: u32 = 35516;
    pub const G_when_answer: u32 = 35517;
    pub const G_ACKS: u32 = 35518;
    pub const G_GREET: u32 = 35519;
    pub const G_STOPWORDS: u32 = 35520;
    pub const G__topics: u32 = 35521;
    pub const G__HEDGE: u32 = 35522;
    pub const G_repeat_the_line: u32 = 35523;
    pub const G_topic_subject: u32 = 35524;
    pub const G__about_the_chat: u32 = 35525;
    pub const G_breeds: u32 = 35526;
    pub const G_understand: u32 = 35527;
    pub const G_fix_typo: u32 = 35528;
    pub const G_normalise: u32 = 35529;
    pub const G_the_manners_question: u32 = 35530;
    pub const G_PLACES: u32 = 35531;
    pub const G_PRIORITY: u32 = 35532;
    pub const G_ANSWERS: u32 = 35533;
    pub const G_RECALL_HINTS: u32 = 35534;
    pub const G_SELF: u32 = 35535;
    pub const G_NOT_THE_PLAN: u32 = 35536;
    pub const G_NOT_ON_A_MEDIUM: u32 = 35537;
    pub const G_REPEAT_ADVERB: u32 = 35538;
    pub const G_LIMITS: u32 = 35539;
    pub const G_DENIAL_SAY: u32 = 35540;
    pub const G_CORRECTED_SAY: u32 = 35541;
    pub const G_RETRACT_SAY: u32 = 35542;
    pub const G_NOT_RETRACTED: u32 = 35543;
    pub const G__FACT_SLOT: u32 = 35544;
    pub const G_PET_AGE_FIX_WORDS: u32 = 35545;
    pub const G_OTHER_SAID: u32 = 35546;
    pub const G_OTHER_KIND_SAY: u32 = 35547;
    pub const G_AGE_FIX_WORDS: u32 = 35548;
    pub const G_NAME_FIX_WORDS: u32 = 35549;
    pub const G_NAME_GIVEN_WORDS: u32 = 35550;
    pub const G_UNIT_FAMILY: u32 = 35551;
    pub const G_FACT_FAMILY: u32 = 35552;
    pub const G_NOT_A_UNIT: u32 = 35553;
    pub const G_AMOUNT_WORD: u32 = 35554;
    pub const G_SPELLING_APART: u32 = 35555;
    pub const G_CORRECTION_SAY_DROP: u32 = 35556;
    pub const G_DROP_LISTS: u32 = 35557;
    pub const G_CORRECTION_SAY: u32 = 35558;
    pub const G_CORRECTION_SAY_PAIR: u32 = 35559;
    pub const G_PET_RENAMED_SAY: u32 = 35560;
    pub const G_BARE_ECHO_ONLY: u32 = 35561;
    pub const G_CORRECTION_BACK: u32 = 35562;
    pub const G_AT_TIME_VALUE: u32 = 35563;
    pub const G_KIN_ASK: u32 = 35564;
    pub const G_IN_LAW_AFTER_TEXT: u32 = 35565;
    pub const G_PRONOUN_FITS: u32 = 35566;
    pub const G_CHILD_RELATIONS: u32 = 35567;
    pub const G__ABOUT_WHO: u32 = 35568;
    pub const G_CHILD: u32 = 35569;
    pub const G_CHILD_OF: u32 = 35570;
    pub const G_FAMILY_GROUP: u32 = 35571;
    pub const G_FOOD_PHRASES: u32 = 35572;
    pub const G_ADVICE_MODULES: u32 = 35573;
    pub const G_SLOT_KEY: u32 = 35574;
    pub const G_BARE_SLOTS: u32 = 35575;
    pub const G_WHERE_ASK: u32 = 35576;
    pub const G_KIN: u32 = 35577;
    pub const G_BAD_NEWS: u32 = 35578;
    pub const G__UNIT_SAID: u32 = 35579;
    pub const G__AMOUNTS: u32 = 35580;
    pub const G__AMOUNT_WORDS: u32 = 35581;
    pub const G__COUNT_WORD: u32 = 35582;
    pub const G__CONVERT: u32 = 35583;
    pub const G__WEEKLY: u32 = 35584;
    pub const G_FIGURE_UNITS: u32 = 35585;
    pub const G_FIGURE_TIME: u32 = 35586;
    pub const G_FIGURE_NUMBER: u32 = 35587;
    pub const G_FIGURE_QUALIFIER: u32 = 35588;
    pub const G_LOOK_BACK_FIGURE: u32 = 35589;
    pub const G_FIGURE_ANSWER_LEN: u32 = 35590;
    pub const G_COUNT_WORD: u32 = 35591;
    pub const G_PLACE_NOT: u32 = 35592;
    pub const G_TURNED: u32 = 35593;
    pub const G_PART_HELD: u32 = 35594;
    pub const G_PART_KEYS: u32 = 35595;
    pub const G_KEPT_THINGS: u32 = 35596;
    pub const G_NAMED_BY: u32 = 35597;
    pub const G_RESTATED_KEYS: u32 = 35598;
    pub const G_SWAPPABLE: u32 = 35599;
    pub const G__TENS_WORDS: u32 = 35600;
    pub const G_CORRECTED_AGAIN: u32 = 35601;
    pub const G_CORRECTED_AGAIN_WHO: u32 = 35602;
    pub const G_CORRECTED_WHICH_PERSON: u32 = 35603;
    pub const G_CAT_NAMES: u32 = 35604;
    pub const G_DOG_NAMES: u32 = 35605;
    pub const G_SMALL_NAMES: u32 = 35606;
    pub const G_NAME_ADVICE: u32 = 35607;
    pub const G_RESUME: u32 = 35608;
    pub const G_NO_PLANS_REPLY: u32 = 35609;
    pub const G_WEEK: u32 = 35610;
    pub const G_TAIL_WINDOW: u32 = 35611;
    pub const G_PLURAL_PEOPLE: u32 = 35612;
    pub const G_DIET_RULES_OUT: u32 = 35613;
    pub const G_DENIAL_WORDS: u32 = 35614;
    pub const G_DENIAL_STEMS: u32 = 35615;
    pub const G_GROUP_OF: u32 = 35616;
    pub const G_RELATION_ALIKE: u32 = 35617;
    pub const G_MONTH_ORDER: u32 = 35618;
    pub const G_HAVE_ANY_WORDS: u32 = 35619;
    pub const G_HER_WORD: u32 = 35620;
    pub const G_DIET_FOOD: u32 = 35621;
    pub const G_PERSON_GROUP: u32 = 35622;
    pub const G_OWNED_BY_THE_VERB: u32 = 35623;
    pub const G_PREGNANT_OWN_SAY: u32 = 35624;
    pub const G_PREGNANT_SAY: u32 = 35625;
    pub const G_PREGNANT_WEEKS_SAY: u32 = 35626;
    pub const G_LIMIT_SAY: u32 = 35627;
    pub const G_FEEDING_SAY: u32 = 35628;
    pub const G_STATE_WAS_SAY: u32 = 35629;
    pub const G_PET_WORDS: u32 = 35630;
    pub const G_PRONOUN_PEOPLE: u32 = 35631;
    pub const G_SAME_FACT_THEIR_OWN: u32 = 35632;
    pub const G_CONDITION_RULES_OUT: u32 = 35633;
    pub const G_CONDITION_KEEPS_DOWN: u32 = 35634;
    pub const G_CAR_CAPS: u32 = 35635;
    pub const G_NUMBER_WORDS: u32 = 35636;
    pub const G__SUBJECT_KEYS: u32 = 35637;
    pub const G_PLURAL_PETS: u32 = 35638;
    pub const G_COUNT_WORDS: u32 = 35639;
    pub const G_A_SHORT_ANSWER: u32 = 35640;
    pub const G_KEY_SLOT: u32 = 35641;
    pub const G_CONCEPTS: u32 = 35642;
    pub const G_POSSESSIVE: u32 = 35643;
    pub const G_QUOTE_LEADS: u32 = 35644;
    pub const G_ASKED_LEADS: u32 = 35645;
    pub const G_NOTHING_STARTED: u32 = 35646;
    pub const G_POINTS_BACK_NOTHING: u32 = 35647;
    pub const G_POINTING_WORD_NOTHING: u32 = 35648;
    pub const G_WHAT_I_SAID_NOTHING: u32 = 35649;
    pub const G_RESTRICT_OPENS: u32 = 35650;
    pub const G_CALL_LEADS: u32 = 35651;
    pub const G_LENGTH: u32 = 35652;
    pub const G_WORD_NUMBERS: u32 = 35653;
    pub const G_UNIT_SECONDS: u32 = 35654;
    pub const G_BUDGET_FITS: u32 = 35655;
    pub const G_BUDGET_MORE: u32 = 35656;
    pub const G_BUDGET_TIGHT: u32 = 35657;
    pub const G_ANY_FIGURE: u32 = 35658;
    pub const G_HELD_THREAD: u32 = 35659;
    pub const G_GRIEF_WORDS: u32 = 35660;
    pub const G_CLOSE_PLAIN: u32 = 35661;
    pub const G_CLOSE_HEAVY: u32 = 35662;
    pub const G_CHANGE_PLAIN: u32 = 35663;
    pub const G_CHANGE_HEAVY: u32 = 35664;
    pub const G_CHECK_NOTHING_SAID: u32 = 35665;
    pub const G_CHECK_A_FEELING: u32 = 35666;
    pub const G_CHECK_A_QUESTION: u32 = 35667;
    pub const G_CHECK_PLAIN: u32 = 35668;
    pub const G_CLOCK_SAID: u32 = 35669;
    pub const G_ROUTINE_SUBJECT: u32 = 35670;
    pub const G_ROUTINE_SAY_BACK: u32 = 35671;
    pub const G_enough_reply: u32 = 35672;
    pub const G__amounts: u32 = 35673;
    pub const G__near_bare_range: u32 = 35674;
    pub const G__target: u32 = 35675;
    pub const G__enough_reply: u32 = 35676;
    pub const G_ABOUT_PERSON_ASK: u32 = 35677;
    pub const G_AGE_ADVERB: u32 = 35678;
    pub const G_AGE_AGAIN: u32 = 35679;
    pub const G_AGE_ASK: u32 = 35680;
    pub const G_AGE_AS_A_CAUSE: u32 = 35681;
    pub const G_AGE_COPULA: u32 = 35682;
    pub const G_AGE_DETERMINER: u32 = 35683;
    pub const G_AGE_PERSON_WORD: u32 = 35684;
    pub const G_AGE_RULE_WORD: u32 = 35685;
    pub const G_AGE_SAID: u32 = 35686;
    pub const G_AGE_WORD: u32 = 35687;
    pub const G_AGE_YOU_SAY: u32 = 35688;
    pub const G_ANOTHER_PERSON: u32 = 35689;
    pub const G_BREED_ASK: u32 = 35690;
    pub const G_CHAT_TAIL: u32 = 35691;
    pub const G_CHILD_WORD: u32 = 35692;
    pub const G_GROUP_ASK: u32 = 35693;
    pub const G_GROUP_NAMES_TYPED: u32 = 35694;
    pub const G_GROUP_NAME_ASK: u32 = 35695;
    pub const G_GROUP_WORDS: u32 = 35696;
    pub const G_HAVE_ANY: u32 = 35697;
    pub const G_NAME_AGAIN: u32 = 35698;
    pub const G_PERSON_AFTER: u32 = 35699;
    pub const G_PET_ASK: u32 = 35700;
    pub const G_PLURAL_ANIMAL: u32 = 35701;
    pub const G_THEIR_AGE: u32 = 35702;
    pub const G_THEIR_JOB: u32 = 35703;
    pub const G_THEIR_NAME: u32 = 35704;
    pub const G_THEIR_TASTE_A_YES_NO: u32 = 35705;
    pub const G_THEIR_TASTE_INTO: u32 = 35706;
    pub const G_THEIR_TASTE_WHAT: u32 = 35707;
    pub const G_THEY_ARE_NAMED: u32 = 35708;
    pub const G_THE_KIDS: u32 = 35709;
    pub const G__PET_WORD: u32 = 35710;
    pub const G__PLURAL: u32 = 35711;
    pub const G__a: u32 = 35712;
    pub const G__a_kept_person: u32 = 35713;
    pub const G__a_list_of_names: u32 = 35714;
    pub const G__a_list_of_words: u32 = 35715;
    pub const G__a_or_any: u32 = 35716;
    pub const G__a_person_in_the_store: u32 = 35717;
    pub const G__a_pet_age: u32 = 35718;
    pub const G__a_plural_list: u32 = 35719;
    pub const G__a_word_the_store_knows: u32 = 35720;
    pub const G__age_is_about_a_person: u32 = 35721;
    pub const G__ages_reply: u32 = 35722;
    pub const G__ages_sentence: u32 = 35723;
    pub const G__animal_family: u32 = 35724;
    pub const G__ask_gender: u32 = 35725;
    pub const G__called: u32 = 35726;
    pub const G__canon_relation: u32 = 35727;
    pub const G__continues_an_about_ask: u32 = 35728;
    pub const G__did_you_mean: u32 = 35729;
    pub const G__every_line: u32 = 35730;
    pub const G__folded: u32 = 35731;
    pub const G__gender_of: u32 = 35732;
    pub const G__in_the_group: u32 = 35733;
    pub const G__just_gave_an_age: u32 = 35734;
    pub const G__kin_forms: u32 = 35735;
    pub const G__mentioned_the_group: u32 = 35736;
    pub const G__more_than_one: u32 = 35737;
    pub const G__more_than_one_word: u32 = 35738;
    pub const G__named_person: u32 = 35739;
    pub const G__newest_first: u32 = 35740;
    pub const G__one_age: u32 = 35741;
    pub const G__person_from_pronoun: u32 = 35742;
    pub const G__pet_age_reply: u32 = 35743;
    pub const G__pet_ages: u32 = 35744;
    pub const G__pet_ages_sentence: u32 = 35745;
    pub const G__pet_named: u32 = 35746;
    pub const G__plural_person: u32 = 35747;
    pub const G__pronoun_fits: u32 = 35748;
    pub const G__pronoun_for: u32 = 35749;
    pub const G__relation_reply: u32 = 35750;
    pub const G__relations_of: u32 = 35751;
    pub const G__same_as_last: u32 = 35752;
    pub const G__same_name: u32 = 35753;
    pub const G__same_name_however_they_wrote_it: u32 = 35754;
    pub const G__same_thing: u32 = 35755;
    pub const G__the_group_names_typed: u32 = 35756;
    pub const G__the_group_was_said: u32 = 35757;
    pub const G__the_group_word: u32 = 35758;
    pub const G__the_names_a_pronoun_gave: u32 = 35759;
    pub const G__the_names_of_the_group: u32 = 35760;
    pub const G__the_names_they_typed: u32 = 35761;
    pub const G__their_job: u32 = 35762;
    pub const G__their_taste: u32 = 35763;
    pub const G__they_like_sentence: u32 = 35764;
    pub const G__tidy_name: u32 = 35765;
    pub const G__whether_they_have: u32 = 35766;
    pub const G__with_article: u32 = 35767;
    pub const G_ASK_WITHOUT_MY: u32 = 35768;
    pub const G_CALENDAR_SAID: u32 = 35769;
    pub const G_COUNT_ANIMAL: u32 = 35770;
    pub const G_COUNT_BARE: u32 = 35771;
    pub const G_DAY_ASKS: u32 = 35772;
    pub const G_DAY_IT: u32 = 35773;
    pub const G_DAY_OF_MONTH: u32 = 35774;
    pub const G_DAY_THING: u32 = 35775;
    pub const G_ELIDED_AGAIN: u32 = 35776;
    pub const G_ELIDED_ASK: u32 = 35777;
    pub const G_ELIDED_NAMES: u32 = 35778;
    pub const G_ELIDED_NOT_SURE: u32 = 35779;
    pub const G_ELIDED_WORDS: u32 = 35780;
    pub const G_HOW_MANY_OF_MINE: u32 = 35781;
    pub const G_MEMORY_POINTER: u32 = 35782;
    pub const G_MISSED_CATCH_UP: u32 = 35783;
    pub const G_PLAN_ASKS: u32 = 35784;
    pub const G_PLAN_MINE: u32 = 35785;
    pub const G_POINTS_BACK: u32 = 35786;
    pub const G_SAID_ASK: u32 = 35787;
    pub const G_SAID_AS_A_SENTENCE: u32 = 35788;
    pub const G_THAT_DATE: u32 = 35789;
    pub const G_TIME_ASKS: u32 = 35790;
    pub const G_TIME_IT: u32 = 35791;
    pub const G_TIME_THING: u32 = 35792;
    pub const G_TOPIC_ASK: u32 = 35793;
    pub const G_WEEKDAY_WORD: u32 = 35794;
    pub const G_WHAT_I_SAID: u32 = 35795;
    pub const G_WHEN_ASKS: u32 = 35796;
    pub const G_WHEN_END_ASK: u32 = 35797;
    pub const G_WHEN_END_WORD: u32 = 35798;
    pub const G_WHEN_INVERTED: u32 = 35799;
    pub const G_WHEN_INVERTED_SUBJECT: u32 = 35800;
    pub const G_WHEN_PLAN: u32 = 35801;
    pub const G_WHEN_QUALITY: u32 = 35802;
    pub const G_WHEN_START_ASK: u32 = 35803;
    pub const G_WHEN_THING: u32 = 35804;
    pub const G_WHEN_THING_VERB: u32 = 35805;
    pub const G_WHEN_VAGUE: u32 = 35806;
    pub const G_WHEN_VERB: u32 = 35807;
    pub const G_WHERE_PLAN: u32 = 35808;
    pub const G_REMIND_QUESTION: u32 = 35809;
    pub const G_NOT_A_FACT: u32 = 35810;
    pub const G__a_kept_fact_read: u32 = 35811;
    pub const G__their_own_line_ask: u32 = 35812;
    pub const G_NOT_FROM_THE_REPAIR: u32 = 35813;
    pub const G__with_repaired: u32 = 35814;
    pub const G_NOT_A_NAME_BEFORE: u32 = 35815;
    pub const G_THE_PLACE_IS_NAMED: u32 = 35816;
    pub const G__the_places_are_written_as_names: u32 = 35817;
    pub const G_note_the_hours: u32 = 35818;
    pub const G__a_detail_does_not_replace_the_job: u32 = 35819;
    pub const G_ASK_OPENERS: u32 = 35820;
    pub const G__without_the_shrug_at_the_end: u32 = 35821;
    pub const G_observe: u32 = 35822;
    pub const G_after: u32 = 35823;
    pub const G_AGES_IN_WORDS: u32 = 35824;
    pub const G__the_ages_of_the_children: u32 = 35825;
    pub const G__the_count_was_the_line_before: u32 = 35826;
    pub const G__the_pets_on_record: u32 = 35827;
    pub const G__note_a_pet_that_is_new: u32 = 35828;
    pub const G__observe: u32 = 35829;
    pub const G__a_trip_booked_named: u32 = 35830;
    pub const G__this_line_put_something_right: u32 = 35831;
    pub const G__on_record_before: u32 = 35832;
    pub const G__forget_denied: u32 = 35833;
    pub const G__the_back_on_the_plate: u32 = 35834;
    pub const G__the_one_they_are_back_on: u32 = 35835;
    pub const G__off_their_list: u32 = 35836;
    pub const G__the_diet_they_are_back_on: u32 = 35837;
    pub const G__the_last_line: u32 = 35838;
    pub const G__losses_taking: u32 = 35839;
    pub const G__last_stated: u32 = 35840;
    pub const G__retract_last: u32 = 35841;
    pub const G__reads_the_store: u32 = 35842;
    pub const G_NAMED_FACT_ASK: u32 = 35843;
    pub const G__the_plan_they_took_back: u32 = 35844;
    pub const G__the_clock_in_their_line: u32 = 35845;
    pub const G_ASK_ABOUT_THEM: u32 = 35846;
    pub const G__an_ask_about_someone_else: u32 = 35847;
    pub const G__the_take_back_about_someone: u32 = 35848;
    pub const G__the_part_that_hurts_asked: u32 = 35849;
    pub const G__the_store_readings: u32 = 35850;
    pub const G_PERSON_ADVICE_ASK: u32 = 35851;
    pub const G__their_fact_ask: u32 = 35852;
    pub const G__name_the_last_pet: u32 = 35853;
    pub const G__the_animals_named: u32 = 35854;
    pub const G__the_name_it_had: u32 = 35855;
    pub const G__names_a_pet_here: u32 = 35856;
    pub const G_CORRECTS_A_NAME: u32 = 35857;
    pub const G_CORRECTS_A_NAME_POSSESSIVE: u32 = 35858;
    pub const G_AGE_IN_WORDS: u32 = 35859;
    pub const G__the_figure_said: u32 = 35860;
    pub const G_PET_NAME_AGE: u32 = 35861;
    pub const G_PET_LEAD_IN: u32 = 35862;
    pub const G__without_a_lead_in: u32 = 35863;
    pub const G__put_a_pets_age: u32 = 35864;
    pub const G__age_the_named_pet: u32 = 35865;
    pub const G__fix_a_pets_age: u32 = 35866;
    pub const G_PET_AGE_ANSWER: u32 = 35867;
    pub const G__age_said_of_the_only_animal: u32 = 35868;
    pub const G__age_they_answered: u32 = 35869;
    pub const G__their_name_answered: u32 = 35870;
    pub const G_AMOUNT: u32 = 35871;
    pub const G_ANY_NUMBER: u32 = 35872;
    pub const G_ASK_START: u32 = 35873;
    pub const G_AT_TIME: u32 = 35874;
    pub const G_A_DAY_BEFORE_A_MONTH: u32 = 35875;
    pub const G_A_DAY_SAID_LONG: u32 = 35876;
    pub const G_A_UNIT_SAID: u32 = 35877;
    pub const G_BARE_HOUR: u32 = 35878;
    pub const G_BARE_NEW_COUNT: u32 = 35879;
    pub const G_CORRECTABLE: u32 = 35880;
    pub const G_COUNT_SAID: u32 = 35881;
    pub const G_CURRENCY: u32 = 35882;
    pub const G_DATE_DAY: u32 = 35883;
    pub const G_DATE_PHRASE: u32 = 35884;
    pub const G_DAY_WORD: u32 = 35885;
    pub const G_MADE_OF_A_VALUE: u32 = 35886;
    pub const G_MONTHS: u32 = 35887;
    pub const G_MONTH_ALT: u32 = 35888;
    pub const G_MONTH_WORD: u32 = 35889;
    pub const G_MONTH_WORDS: u32 = 35890;
    pub const G_NAMING_VERB: u32 = 35891;
    pub const G_NOT_A_FACT_OF_THEIRS: u32 = 35892;
    pub const G_NO_SUBJECT_OF_ITS_OWN: u32 = 35893;
    pub const G_NUMBER_DIGITS: u32 = 35894;
    pub const G_NUMBER_VALUE: u32 = 35895;
    pub const G_NUMBER_WORD: u32 = 35896;
    pub const G_OTHER_BARE_NUMBER: u32 = 35897;
    pub const G_RELATIVE_MONTH: u32 = 35898;
    pub const G_STILL_THE_SAME_PERSON: u32 = 35899;
    pub const G__a_bare_hour: u32 = 35900;
    pub const G__a_birthday_for_somebody: u32 = 35901;
    pub const G__a_birthday_on_the_last_line: u32 = 35902;
    pub const G__a_count: u32 = 35903;
    pub const G__a_day_in_the_kind: u32 = 35904;
    pub const G__a_day_written_the_way_the_store_writes_it: u32 = 35905;
    pub const G__a_name_for_a_person: u32 = 35906;
    pub const G__a_name_the_store_keeps: u32 = 35907;
    pub const G__a_new_name_was_said: u32 = 35908;
    pub const G__a_relative_line: u32 = 35909;
    pub const G__a_relative_month: u32 = 35910;
    pub const G__a_spelling_of: u32 = 35911;
    pub const G__a_word_of_a_name: u32 = 35912;
    pub const G__an_amount_on_the_measure: u32 = 35913;
    pub const G__apply_correction: u32 = 35914;
    pub const G__asks: u32 = 35915;
    pub const G__birthday_words: u32 = 35916;
    pub const G__carries: u32 = 35917;
    pub const G__clock_key: u32 = 35918;
    pub const G__correct_a_persons_name: u32 = 35919;
    pub const G__correct_birthday: u32 = 35920;
    pub const G__correct_clock: u32 = 35921;
    pub const G__correct_count: u32 = 35922;
    pub const G__correct_date: u32 = 35923;
    pub const G__correct_fact: u32 = 35924;
    pub const G__correct_number: u32 = 35925;
    pub const G__correct_other: u32 = 35926;
    pub const G__correct_plan: u32 = 35927;
    pub const G__correct_the_count_on_the_table: u32 = 35928;
    pub const G__correct_their_birthday: u32 = 35929;
    pub const G__correct_when: u32 = 35930;
    pub const G__count_said: u32 = 35931;
    pub const G__date_in_plan: u32 = 35932;
    pub const G__date_said: u32 = 35933;
    pub const G__date_word: u32 = 35934;
    pub const G__date_word_case: u32 = 35935;
    pub const G__denies_and_names: u32 = 35936;
    pub const G__drop_wrong: u32 = 35937;
    pub const G__fact_naming: u32 = 35938;
    pub const G__keep_unit: u32 = 35939;
    pub const G__kind_of_value: u32 = 35940;
    pub const G__letters_apart: u32 = 35941;
    pub const G__make_corrects: u32 = 35942;
    pub const G__many: u32 = 35943;
    pub const G__measured_the_same: u32 = 35944;
    pub const G__names_a_half_of_the_day: u32 = 35945;
    pub const G__number_belongs_to_that_age: u32 = 35946;
    pub const G__number_in: u32 = 35947;
    pub const G__plan_saying: u32 = 35948;
    pub const G__plan_the_line_named: u32 = 35949;
    pub const G__plan_told_line: u32 = 35950;
    pub const G__stated_families: u32 = 35951;
    pub const G__stated_last: u32 = 35952;
    pub const G__stated_plan: u32 = 35953;
    pub const G__swap_in: u32 = 35954;
    pub const G__the_line_is_about_that_birthday: u32 = 35955;
    pub const G__the_person_the_plan_is_about: u32 = 35956;
    pub const G__the_plan_before: u32 = 35957;
    pub const G__the_plan_on_the_table: u32 = 35958;
    pub const G__the_topic_with_the_new_clock: u32 = 35959;
    pub const G__the_unit: u32 = 35960;
    pub const G__what_took_its_place: u32 = 35961;
    pub const G__without_the_naming_verb: u32 = 35962;
    pub const G_A_HAVE_QUESTION: u32 = 35963;
    pub const G__a_bare_limit_ask: u32 = 35964;
    pub const G_ACTIVITY_ASK: u32 = 35965;
    pub const G_ANSWER_MODULES: u32 = 35966;
    pub const G_BARE_WHAT_I_DO: u32 = 35967;
    pub const G_CANT_HAVE: u32 = 35968;
    pub const G_CAN_HAVE: u32 = 35969;
    pub const G_CAN_THEY_HAVE: u32 = 35970;
    pub const G_CAN_THEY_HAVE_A_FOOD: u32 = 35971;
    pub const G_CHECK_FOLLOWED: u32 = 35972;
    pub const G_EAT_ASK: u32 = 35973;
    pub const G_FIRST_ASK: u32 = 35974;
    pub const G_NO_RECORD: u32 = 35975;
    pub const G_OTHER_FACT: u32 = 35976;
    pub const G_POINTS_BACK_AT_IT: u32 = 35977;
    pub const G_THEM: u32 = 35978;
    pub const G_WHOLE_ASK: u32 = 35979;
    pub const G_YES_NO_ASK: u32 = 35980;
    pub const G__RELATION: u32 = 35981;
    pub const G__a_feeling_about_what_they_said: u32 = 35982;
    pub const G__a_limit_kept_for_them: u32 = 35983;
    pub const G__a_number: u32 = 35984;
    pub const G__a_state_that_was: u32 = 35985;
    pub const G__a_thing: u32 = 35986;
    pub const G__a_whole_answer_to_hand_back: u32 = 35987;
    pub const G__about_the_bot_here: u32 = 35988;
    pub const G__about_this_chat: u32 = 35989;
    pub const G__activity_line: u32 = 35990;
    pub const G__after_the_yes_no_frame: u32 = 35991;
    pub const G__age_compare: u32 = 35992;
    pub const G__asks_about_someone: u32 = 35993;
    pub const G__at_the_clock: u32 = 35994;
    pub const G__bare: u32 = 35995;
    pub const G__behind_a_remembering_frame: u32 = 35996;
    pub const G__can_close: u32 = 35997;
    pub const G__corrects: u32 = 35998;
    pub const G__count_of_a_kind: u32 = 35999;
    pub const G__diet_reply: u32 = 36000;
    pub const G__halves: u32 = 36001;
    pub const G__how_far_along: u32 = 36002;
    pub const G__is_or_are: u32 = 36003;
    pub const G__kind: u32 = 36004;
    pub const G__longest: u32 = 36005;
    pub const G__name_they_answered: u32 = 36006;
    pub const G__names_its_thing: u32 = 36007;
    pub const G__names_minutes: u32 = 36008;
    pub const G__names_the_thing: u32 = 36009;
    pub const G__other_person_reply: u32 = 36010;
    pub const G__plain_line: u32 = 36011;
    pub const G__plans_reply: u32 = 36012;
    pub const G__reads_as_the_invitation: u32 = 36013;
    pub const G__remembers_fact: u32 = 36014;
    pub const G__repeat_ask: u32 = 36015;
    pub const G__restated: u32 = 36016;
    pub const G__says_something: u32 = 36017;
    pub const G__says_the_verb: u32 = 36018;
    pub const G__seconds: u32 = 36019;
    pub const G__sentences: u32 = 36020;
    pub const G__someone_else_named: u32 = 36021;
    pub const G__statement: u32 = 36022;
    pub const G__summary_reply: u32 = 36023;
    pub const G__swapped_lines: u32 = 36024;
    pub const G__the_animal_of_the_pick: u32 = 36025;
    pub const G__the_back_this_turn: u32 = 36026;
    pub const G__the_bot_name: u32 = 36027;
    pub const G__the_budget_on_the_answer: u32 = 36028;
    pub const G__the_call_from_the_advice: u32 = 36029;
    pub const G__the_condition: u32 = 36030;
    pub const G__the_job_was_just_said: u32 = 36031;
    pub const G__the_limit_the_last_line_gave: u32 = 36032;
    pub const G__the_limit_they_share: u32 = 36033;
    pub const G__the_person_still_in_hand: u32 = 36034;
    pub const G__the_plans_in_date_order: u32 = 36035;
    pub const G__the_prep_day: u32 = 36036;
    pub const G_STATES_A_LIMIT: u32 = 36037;
    pub const G__the_same_fact_about_someone: u32 = 36038;
    pub const G__the_store_reply: u32 = 36039;
    pub const G__the_things: u32 = 36040;
    pub const G__told_phrase: u32 = 36041;
    pub const G__vary: u32 = 36042;
    pub const G__which_comes_first: u32 = 36043;
    pub const G__who_is_the_name_reply: u32 = 36044;
    pub const G__yours: u32 = 36045;
    pub const G_REPEAT_WORDS: u32 = 36046;
    pub const G_asks_again: u32 = 36047;
    pub const G_AGE_FIX: u32 = 36048;
    pub const G_CORRECTING: u32 = 36049;
    pub const G__fix_a_persons_age: u32 = 36050;
    pub const G_WEEKS_FIX: u32 = 36051;
    pub const G__fix_the_weeks_of_a_pregnancy: u32 = 36052;
    pub const G_PREGNANCY_SAID_AGAIN: u32 = 36053;
    pub const G_NAME_FIX: u32 = 36054;
    pub const G_NAME_NOT_A_NAME: u32 = 36055;
    pub const G_A_NAME_AFTER_A_PRONOUN: u32 = 36056;
    pub const G_A_NAME_WITH_ITS_VERB: u32 = 36057;
    pub const G__fix_a_pets_name: u32 = 36058;
    pub const G_ANOTHER_ANIMAL: u32 = 36059;
    pub const G__pets_of: u32 = 36060;
    pub const G__a_pet_new_this_line: u32 = 36061;
    pub const G__another_animal_is_named: u32 = 36062;
    pub const G__two_of_the_animal_are_kept: u32 = 36063;
    pub const G__the_turn_before_said: u32 = 36064;
    pub const G_CORRECTS_A_MAKE: u32 = 36065;
    pub const G__fix_the_make_of_a_thing: u32 = 36066;
    pub const G__fix_a_persons_name: u32 = 36067;
    pub const G_NAME_GIVEN: u32 = 36068;
    pub const G_NOT_A_NAME_AFTER_CALLED: u32 = 36069;
    pub const G__the_name_they_gave_to_the_person_they_mean: u32 = 36070;
    pub const G_NUMBER: u32 = 36071;
    pub const G__a_person: u32 = 36072;
    pub const G_PAIR_WITHOUT_A_MARKER: u32 = 36073;
    pub const G_NOT_A_NEW_VALUE: u32 = 36074;
    pub const G__a_correction_without_a_marker: u32 = 36075;
    pub const G__a_person_called: u32 = 36076;
    pub const G__stated_value: u32 = 36077;
    pub const G_TOO_AS_WELL: u32 = 36078;
    pub const G__a_second_persons_limit: u32 = 36079;
    pub const G__drop_value: u32 = 36080;
    pub const G__plan_names: u32 = 36081;
    pub const G__drop_from_plan: u32 = 36082;
    pub const G__names_this: u32 = 36083;
    pub const G__budget_sign: u32 = 36084;
    pub const G_OTHER_NOUNS: u32 = 36085;
    pub const G__a_feeling_about_their_own_news: u32 = 36086;
    pub const G_takes_as_it_comes: u32 = 36087;
    pub const G__the_ask_about_how_it_went: u32 = 36088;
    pub const G__a_count_from_the_date: u32 = 36089;
    pub const G_FIGURE_MONEY: u32 = 36090;
    pub const G_FIGURE_ASK: u32 = 36091;
    pub const G_FIGURE_FILLER: u32 = 36092;
    pub const G_FIGURE_AFTER: u32 = 36093;
    pub const G__the_unit_asked: u32 = 36094;
    pub const G_ACTION_DURATION: u32 = 36095;
    pub const G_ACTION_AMOUNT: u32 = 36096;
    pub const G__the_clause: u32 = 36097;
    pub const G_A_MONEY_FIGURE: u32 = 36098;
    pub const G_A_PERCENT_FIGURE: u32 = 36099;
    pub const G__the_money_figures: u32 = 36100;
    pub const G__the_figures_in: u32 = 36101;
    pub const G__the_figure_the_answer_names: u32 = 36102;
    pub const G__a_figure_of_those_units: u32 = 36103;
    pub const G_LISTED_FIGURE: u32 = 36104;
    pub const G_A_RATE_ASK: u32 = 36105;
    pub const G_A_RATE_STATED: u32 = 36106;
    pub const G__the_time_they_put_right: u32 = 36107;
    pub const G_respond: u32 = 36108;
    pub const G__asks_to_hear_it_again: u32 = 36109;
    pub const G__asks_about_someone_else: u32 = 36110;
    pub const G_SAID_AGAIN: u32 = 36111;
    pub const G_SORRY_OPENS_A_CORRECTION: u32 = 36112;
    pub const G__note_a_corrected_fact: u32 = 36113;
    pub const G__note_a_fact_moved: u32 = 36114;
    pub const G_RECALL_WRAPPER: u32 = 36115;
    pub const G_RECALL_SLOTS: u32 = 36116;
    pub const G_RECALL_POSSESSIVE: u32 = 36117;
    pub const G_RECALL_SLOTS_BY_POSSESSIVE: u32 = 36118;
    pub const G_SHE_OR_HE: u32 = 36119;
    pub const G_SLOT_WORDS: u32 = 36120;
    pub const G__a_word_for_the_slot: u32 = 36121;
    pub const G__the_ask_behind_the_recall: u32 = 36122;
    pub const G_TAKES_AS_IT_COMES: u32 = 36123;
    pub const G_WORK_ON_IT: u32 = 36124;
    pub const G__about_the_verb: u32 = 36125;
    pub const G__remember_dislikes: u32 = 36126;
    pub const G_FACT_WORDS: u32 = 36127;
    pub const G__a_fact_word: u32 = 36128;
    pub const G__a_callback_that_names_its_thing: u32 = 36129;
    pub const G__concept: u32 = 36130;
    pub const G__words: u32 = 36131;
    pub const G__word: u32 = 36132;
    pub const G__country: u32 = 36133;
    pub const G__points_back_at_nothing: u32 = 36134;
    pub const G__a_recall_about_nothing: u32 = 36135;
    pub const G_A_RECALL_IN_ANOTHER_SHAPE: u32 = 36136;
    pub const G_RECALL_NAMES_NOTHING: u32 = 36137;
    pub const G__names_nothing_in_a_recall: u32 = 36138;
    pub const G__a_recall_frame_about_nothing: u32 = 36139;
    pub const G__an_ask_about_nothing: u32 = 36140;
    pub const G__the_last_ask_about_the_bot: u32 = 36141;
    pub const G__fits: u32 = 36142;
    pub const G__asks_whether_we_followed: u32 = 36143;
    pub const G__the_group_size_ask: u32 = 36144;
}


/// True when the line asks back a fact they gave, in whatever words, and the store has it.
///
/// "my budget is 300" ... "im going to rome in may" ... "whats my budget" was answered with
/// the cost of a day in Rome. The ask carries no topic of its own, so the arbiter read the
/// conversation's topic on it and handed the turn to the module that declares that topic. A
/// recall of a fact they gave is not about the topic in the air, so the store takes it as it
/// comes - the same rule a plan asked for and the line they said already have.
///
/// The key is read by `recall.ask`, which knows the shapes and not the store, so the fact has
/// to be one the store really holds: with nothing kept the line is left to the entries, which
/// can answer it as advice.
pub fn _a_kept_fact_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !(rt::truthy(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?) || rt::truthy(&V::dict(rt::Dict::default())))) {
        return Ok(V::Bool(false));
    }
    let r2: Result<(), rt::Exc> = 't2: {
        if !rt::truthy(&rt::tr!('t2, rt::method(&rt::g(n::G_recall), "ask", &[v_text.clone()], &[]))) {
            return Ok(V::Bool(false));
        }
        v_said = rt::tr!('t2, self::respond(&[v_text.clone(), rt::tr!('t2, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[]))]));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::strip(&rt::str(&v_said))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G_NOT_A_FACT), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__a_kept_fact_read: rt::Sig = rt::Sig { name: "_a_kept_fact_read", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True on the one ask the store must win even against a topic entry: their own line back.
///
/// "what was my plan?" is read as the topic the plan is about ("what paint should i use for a
/// hallway?" then "what was my plan?" was answered by the money entry), and the store's own plan
/// line is the answer.
///
/// "what was i cooking?" is read as a cooking line, and the cooking entry answers a different
/// question - a chilli recipe for a chilli they had already told us they were making, and the
/// recipe's timings for "how long does that take" after it. The person asked what they said,
/// not what to do. The store answers only from a line they really said, so this is said for
/// exactly the asks whose answer is that line, and every other line the store proposes on is
/// left to the arbiter's own rules.
pub fn _their_own_line_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let r3: Result<(), rt::Exc> = 't3: {
        v_low = { let o4 = rt::tr!('t3, crate::memory::store_replies::_bare(&[v_text.clone()])); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } };
        if rt::truthy(&rt::tr!('t3, rt::method(&rt::g(n::G_PLAN_MINE), "search", &[v_low.clone()], &[]))) {
            return Ok(V::Bool((rt::truthy(&rt::tr!('t3, rt::get(&{ let o6 = rt::tr!('t3, rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* plans */)))) || rt::truthy(&rt::tr!('t3, rt::get(&{ let o8 = rt::tr!('t3, rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* plan */)))))));
        }
        if !rt::truthy(&rt::tr!('t3, rt::method(&rt::g(n::G_ACTIVITY_ASK), "search", &[v_low.clone()], &[]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t3, crate::memory::store_replies::_activity_line(&[v_memory.clone()])))));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__their_own_line_ask: rt::Sig = rt::Sig { name: "_their_own_line_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The facts the understanding engine's own repairs make plain.
///
/// The store read the line as it was typed, so a word the engine had already repaired hid the
/// fact from it: "im alergic to peanuts" filed nothing at all, and "im alergic to peanits" filed
/// a food called "peanits". The repaired line is read as well, and a fact is taken from it only
/// where the typed line gave nothing for that key - so this can add what a typo hid, and cannot
/// overwrite what they actually said.
pub fn _with_repaired(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_kind = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_more = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_known = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    v_plain = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 4 /* plain */))? } else { V::None };
    if (!rt::isa(&v_plain, &[B::str]) || !rt::truthy(&rt::strip(&v_plain)?)) {
        return Ok(v_found.clone());
    }
    if rt::eq(&v_plain, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&v_text))?], &[])?) {
        return Ok(v_found.clone());
    }
    v_more = { let o10 = rt::method(&rt::g(n::G_extract), "extract", &[v_plain.clone()], &[("question", V::Bool(rt::eq_str(&v_kind, "question")))])?; if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } };
    'l12: for x11 in rt::iter(&rt::method(&v_more, "items", &[], &[])?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_key = u13[0].clone();
        v_value = u13[1].clone();
        if (!rt::contains(&rt::g(n::G_NOT_FROM_THE_REPAIR), &v_key)? && !rt::truthy(&rt::get(&v_found, &v_key)?) && rt::truthy(&v_value)) {
            let w14 = v_value.clone();
            rt::set_index(&v_found, &v_key, w14)?;
        }
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 7 /* others */))?) && rt::truthy(&rt::get(&v_more, rt::k(K + 7 /* others */))?)) {
        'l16: for x15 in rt::iter(&rt::index(&v_more, rt::k(K + 7 /* others */))?)? {
            v_entry = x15;
            if (!rt::isa(&v_entry, &[B::dict]) || !rt::truthy(&rt::get(&v_entry, rt::k(K + 8 /* who */))?)) {
                continue 'l16;
            }
            v_known = 'n17: {             for x18 in rt::iter(&rt::index(&v_found, rt::k(K + 7 /* others */))?)? {
            let v_one = x18;
            if !(rt::isa(&v_one, &[B::dict]) && rt::eq(&rt::get(&v_one, rt::k(K + 8 /* who */))?, &rt::index(&v_entry, rt::k(K + 8 /* who */))?)) { continue; }
            break 'n17 v_one.clone();
            }
V::None };
            if rt::is_none(&v_known) {
                let _ = rt::method(&rt::index(&v_found, rt::k(K + 7 /* others */))?, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
                continue 'l16;
            }
            'l20: for x19 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
                let w21 = x19;
                let u21 = rt::unpack(&w21, 2)?;
                v_key = u21[0].clone();
                v_value = u21[1].clone();
                if (!rt::eq_str(&v_key, "who") && !rt::truthy(&rt::get(&v_known, &v_key)?)) {
                    let w22 = v_value.clone();
                    rt::set_index(&v_known, &v_key, w22)?;
                }
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__with_repaired: rt::Sig = rt::Sig { name: "_with_repaired", params: &["found", "text", "memory", "kind"], positional: 4, vararg: false, kwarg: false };

/// A place the store holds is written the way the store holds it.
///
/// A plan is kept and quoted in the words they typed, which is right for the plan and wrong for
/// the name in it: "we r going 2 spain in may" came back as "You r going 2 spain in may.", and
/// "im going to lisbon in may" as "You're going to lisbon in may." The line that named the place
/// told the store the name ("Spain", "Lisbon"), so the reply is written with it. Only a place the
/// store is holding is touched, and a determiner in front of the word says it is a common noun,
/// not a place: "You're planning a bath and an early night" is not the city of Bath.
pub fn _the_places_are_written_as_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_names = V::Undef;
    let mut v_city = V::Undef;
    let mut v_out = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
    if (!rt::isa(&v_known, &[B::dict]) || !rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_names = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&{ let o25 = rt::get(&v_known, rt::k(K + 9 /* places */))?; if rt::truthy(&o25) { o25 } else { V::list(vec![]) } })? {
    let v_name = x24;
    if !(rt::isa(&v_name, &[B::str]) && rt::truthy(&rt::strip(&v_name)?)) { continue; }
    l23.push(v_name.clone());
    }
l23 });
    v_city = rt::get(&v_known, rt::k(K + 10 /* city */))?;
    if (rt::isa(&v_city, &[B::str]) && rt::truthy(&rt::strip(&v_city)?) && !rt::contains(&v_names, &v_city)?) {
        let _ = rt::method(&v_names, "append", &[v_city.clone()], &[])?;
    }
    if !rt::truthy(&v_names) {
        return Ok(v_reply.clone());
    }
    v_out = v_reply.clone();
    'l27: for x26 in rt::iter(&v_names)? {
        v_name = x26;
        v_pattern = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 11 /* (?<![\\w']) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 12 /* (?![\\w']) */))?, V::Int(2)], &[])?;
        v_swap = { static SIG: rt::Sig = rt::Sig { name: "swap", params: &["match", "name"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, v_name.clone()]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_match = a[0].clone();
        let mut v_name = a[1].clone();
        let mut v_before = V::Undef;
        v_before = rt::slice(&rt::getattr(&v_match, "string")?, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(28))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_NAME_BEFORE), "search", &[v_before.clone()], &[])?) {
            return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_THE_PLACE_IS_NAMED), "search", &[v_before.clone()], &[])?) {
            return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
        }
        return Ok(v_name.clone());
}) };
        v_out = rt::method(&v_pattern, "sub", &[v_swap.clone(), v_out.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_places_are_written_as_names: rt::Sig = rt::Sig { name: "_the_places_are_written_as_names", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep the kind of week the line names, for the follow-up on the next turn.
///
/// The reading is bot/memory/ack.py's (`_hours_family`), so the six shapes are written down in
/// one place: a night shift, an early start, a late finish, long shifts, a rota that moves, and
/// working from home. Asked here rather than in the reply, because the hours are often answered
/// by a knowledge entry that never reaches the ack module, and the following line - "does that
/// get easier", "i never know when to stop" - is the same follow-up however it was answered.
pub fn note_the_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_family = V::Undef;
    let mut v__pool = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if rt::isa(&v_understood, &[B::dict]) {
        v_topic = rt::get(&v_understood, rt::k(K + 13 /* topic */))?;
        if (rt::truthy(&v_topic) && !rt::eq_str(&v_topic, "work")) {
            return Ok(V::None);
        }
    }
    let r28: Result<(), rt::Exc> = 't28: {
        let _ = rt::tr!('t28, rt::import_from(crate::memory::ID, "ack"));
        let w29 = rt::tr!('t28, crate::memory::ack::_hours_family(&[rt::tr!('t28, rt::lower(&v_text))]));
        let u29 = rt::tr!('t28, rt::unpack(&w29, 2));
        v_family = u29[0].clone();
        v__pool = u29[1].clone();
        Ok(())
    };
    if let Err(e28) = r28 {
        {
            return Ok(V::None);
        }
    }
    if rt::truthy(&v_family) {
        let _ = crate::memory::hours::note(&[v_memory.clone(), v_family.clone()])?;
    }
    Ok(V::None)
}
static SIG_note_the_hours: rt::Sig = rt::Sig { name: "note_the_hours", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line that only says when or where they work keeps the job they already gave.
///
/// "im a nurse" then "i work nights" put "nights" in the store as their job and dropped the
/// nurse, so "and my job?" answered "You work nights" and the one fact they had given was gone.
/// A shift is a detail of the work, and a detail does not take the place of the fact.
///
/// The same for where they work: "im a teacher" then "i work in a school" said back "You work in
/// a school" and the teacher was gone, so "what do you know about me" lost the role altogether.
/// A place is a detail beside the role, and the summary now says both.
pub fn _a_detail_does_not_replace_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_held_frame = V::Undef;
    let mut v_said = V::Undef;
    let mut v_said_frame = V::Undef;
    let mut v_said_weight = V::Undef;
    let mut v_kept = V::Undef;
    if !rt::contains(&v_found, rt::k(K + 15 /* job */))? {
        return Ok(v_found.clone());
    }
    v_held = rt::get(&{ let o31 = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?; if rt::truthy(&o31) { o31 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* job */))?;
    v_held_frame = rt::str(&{ let o32 = rt::get(&{ let o34 = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?; if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* job_frame */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } });
    v_said = rt::get(&v_found, rt::k(K + 15 /* job */))?;
    if (!rt::truthy(&v_held) || !rt::truthy(&v_said) || rt::eq(&rt::str(&v_held), &rt::str(&v_said))) {
        return Ok(v_found.clone());
    }
    v_said_frame = rt::str(&{ let o35 = rt::get(&v_found, rt::k(K + 16 /* job_frame */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } });
    v_said_weight = rt::method(&rt::g(n::G_extract), "work_weight", &[v_said.clone(), v_said_frame.clone()], &[])?;
    if rt::lt(&v_said_weight, &rt::method(&rt::g(n::G_extract), "work_weight", &[v_held.clone(), v_held_frame.clone()], &[])?)? {
        v_kept = rt::b(B::dict, &[v_found.clone()], &[])?;
        let _ = rt::method(&v_kept, "pop", &[rt::k(K + 15 /* job */).clone(), V::None], &[])?;
        let _ = rt::method(&v_kept, "pop", &[rt::k(K + 16 /* job_frame */).clone(), V::None], &[])?;
        if rt::eq(&v_said_weight, &V::Int(2)) {
            let w36 = rt::strip(&rt::add(&rt::add(&v_said_frame, rt::k(K + 5 /*   */))?, &rt::str(&v_said))?)?;
            rt::set_index(&v_kept, rt::k(K + 17 /* workplace */), w36)?;
        } else {
            let w37 = v_said.clone();
            rt::set_index(&v_kept, rt::k(K + 18 /* shift */), w37)?;
        }
        return Ok(v_kept.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_extract), "is_a_place_of_work", &[v_held_frame.clone()], &[])?) && rt::is_none(&rt::get(&v_found, rt::k(K + 16 /* job_frame */))?)) {
        if !rt::truthy(&rt::get(&{ let o39 = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?; if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* workplace */))?) {
            let w40 = rt::strip(&rt::add(&rt::add(&v_held_frame, rt::k(K + 5 /*   */))?, &rt::str(&v_held))?)?;
            rt::set_index(&v_found, rt::k(K + 17 /* workplace */), w40)?;
        }
    }
    if !rt::contains(&v_found, rt::k(K + 16 /* job_frame */))? {
        let _ = rt::method(&{ let o42 = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?; if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, "pop", &[rt::k(K + 16 /* job_frame */).clone(), V::None], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__a_detail_does_not_replace_the_job: rt::Sig = rt::Sig { name: "_a_detail_does_not_replace_the_job", params: &["found", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line without the chat-speak hung on the end of it, when that leaves words behind.
///
/// `bot/memory/filler` holds the shrugs people put on the end of a line, and everything the store
/// says back reads a line through it. What the store *files* did not, so the shrug became part of
/// the thing told: "how old is my son by the way" reached no reader at all and was answered with
/// the search hedge, and "when do we go to cornwall by the way" filed a place called "cornwall
/// bies the way" and said it back: "You go to cornwall bies the way in August."
pub fn _without_the_shrug_at_the_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_words = rt::split(&rt::method(&rt::lower(&v_said)?, "strip", &[rt::k(K + 19 /*  .,!;: */).clone()], &[])?)?;
    if (!rt::contains(&v_said, rt::k(K + 20 /* ? */))? && !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ASK_OPENERS), &rt::index(&v_words, &V::Int(0))?)?)) {
        return Ok(v_said.clone());
    }
    v_clean = crate::memory::filler::without_the_end_shrug(&[v_said.clone()])?;
    return Ok(if (rt::truthy(&v_clean) && !rt::eq(&v_clean, &v_said)) { v_clean.clone() } else { v_said.clone() });
}
static SIG__without_the_shrug_at_the_end: rt::Sig = rt::Sig { name: "_without_the_shrug_at_the_end", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Remember what the line says, and note a second animal of a kind as the turn's news.
///
/// Everything below writes what the line says. This wrapper is here because the one thing the
/// store does with the result is not a fact but the turn: a line that leaves the store holding
/// two cats called Milo and Max is a line about the two of them, and the reply should say so.
/// The wording is not read - "no my other cat is called max", "no we also have a cat called max"
/// and "i also have a cat called tom" all file the second cat, and all three were left to the
/// greeting, which answered with the person's own line and "Got it" in front of it. A rule per
/// phrasing would have covered two of the three; the store's own record covers every phrasing.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_hurt_before = V::Undef;
    v_before = self::_the_pets_on_record(&[v_memory.clone()])?;
    let w44 = v_before.clone();
    rt::set_index(&v_memory, rt::k(K + 21 /* _pets_before */), w44)?;
    v_hurt_before = crate::memory::whathurts::before(&[v_memory.clone()])?;
    let f45: Result<Option<V>, rt::Exc> = 't45: {
        let _ = rt::tr!('t45, self::_observe(&[v_text.clone(), v_memory.clone()]));
        Ok(None)
    };
    let _ = rt::method(&v_memory, "pop", &[rt::k(K + 21 /* _pets_before */).clone(), V::None], &[])?;
    match f45 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    let _ = crate::memory::whathurts::after(&[v_memory.clone(), v_hurt_before.clone()])?;
    let _ = self::_note_a_pet_that_is_new(&[v_text.clone(), v_memory.clone(), v_before.clone()])?;
    let r46: Result<(), rt::Exc> = 't46: {
        let _ = rt::tr!('t46, crate::memory::store_replies::_the_limit_they_share(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e46) = r46 {
        {
        }
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep a correction the chat was given, whichever module gave the reply to it.
///
/// "how long does a chicken take to roast" / "i meant a turkey" reads right on the turn that says
/// it - the turkey row answers the correction by itself - and the chat was still on the chicken:
/// asked "what about a duck" the next line reached no row at all and got a search hedge. Whether
/// the bookkeeping happened used to depend on which module won the turn, because each module
/// replies to its own copy of the memory and only the winner's copy is kept. The correction is
/// the chat's, not the reply's, so it happens here, once, after the reply has been chosen.
pub fn after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let r47: Result<(), rt::Exc> = 't47: {
        let _ = rt::tr!('t47, crate::memory::repair::keep_the_correction(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e47) = r47 {
        {
        }
    }
    Ok(V::None)
}
static SIG_after: rt::Sig = rt::Sig { name: "after", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply for the ages of the children the store counts, given one at a time, or "".
///
/// "i have two kids" then "ones 7 and ones 4": the second line names no group word, so every
/// reader for a group passes it on, the store kept nothing, and the composer handed the line back
/// ("Got it - ones 7 and ones 4."). The ages are the answer to "how old are they?", so they are
/// kept and said as ages. A bare list of figures is read only when the line before counted the
/// children, because "7 and 4" on its own could be anything.
pub fn _the_ages_of_the_children(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_held = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 22 /* kids */))?;
    if (!rt::isa(&v_held, &[B::int]) || rt::lt(&v_held, &V::Int(2))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r48 = false;
    'g48: for x49 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
    let v_entry = x49;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    if rt::gt(&V::int(rt::len(&{ let o50 = rt::get(&v_entry, rt::k(K + 24 /* ages */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 23).clone() } })?), &V::Int(1))? { r48 = true; break 'g48; }
    }
r48 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_ages = rt::method(&rt::g(n::G_extract), "ages_said_one_by_one", &[v_text.clone(), v_held.clone()], &[])?;
    if !rt::truthy(&v_ages) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_extract), "the_ones_are_given_one_at_a_time", &[v_text.clone()], &[])?) || rt::truthy(&self::_the_count_was_the_line_before(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::call(&rt::g(n::G_remember_other), &[v_memory.clone(), { let mut d51 = rt::Dict::default();
rt::dict_put(&mut d51, rt::k(K + 8 /* who */).clone(), rt::k(K + 22 /* kids */).clone())?;
rt::dict_put(&mut d51, rt::k(K + 24 /* ages */).clone(), v_ages.clone())?;
V::dict(d51) }, v_text.clone()], &[])?;
    v_words = V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&v_ages)? {
    let v_age = x53;
    l52.push(rt::method(&rt::g(n::G_AGES_IN_WORDS), "get", &[v_age.clone(), rt::str(&v_age)], &[])?);
    }
l52 });
    v_said = if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? { rt::add(&rt::add(&rt::method(rt::k(K + 25 /* ,  */), "join", &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 26 /*  and  */))?, &rt::index(&v_words, &V::Int(-1))?)? } else { rt::method(rt::k(K + 26 /*  and  */), "join", &[v_words.clone()], &[])? };
    return Ok(rt::call(&rt::g(n::G_pick), &[V::list(vec![rt::method(rt::k(K + 27 /* {} — got it. */), "format", &[rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?], &[])?, rt::method(rt::k(K + 28 /* Got it — {}. */), "format", &[v_said.clone()], &[])?, rt::method(rt::k(K + 29 /* {}. */), "format", &[rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?], &[])?]), v_memory.clone()], &[])?);
}
static SIG__the_ages_of_the_children: rt::Sig = rt::Sig { name: "_the_ages_of_the_children", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one counted the children, so a bare list of ages is theirs.
pub fn _the_count_was_the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o54 = rt::get(&{ let o56 = rt::get(&v_memory, rt::k(K + 13 /* topic */))?; if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 30 /* text */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31 /* \\b(?:kids?|children|child)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)));
}
static SIG__the_count_was_the_line_before: rt::Sig = rt::Sig { name: "_the_count_was_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The (animal, name) pairs the store holds, for comparing one turn with the next.
pub fn _the_pets_on_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_pet = V::Undef;
    v_held = rt::b(B::set, &[], &[])?;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(v_held.clone());
    }
    'l59: for x57 in rt::iter(&{ let o58 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 23).clone() } })? {
        v_pet = x57;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l59;
        }
        let _ = rt::method(&v_held, "add", &[V::tuple(vec![rt::lower(&rt::strip(&rt::str(&{ let o60 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::lower(&rt::strip(&rt::str(&{ let o61 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } }))?)?])], &[])?;
    }
    return Ok(v_held.clone());
}
static SIG__the_pets_on_record: rt::Sig = rt::Sig { name: "_the_pets_on_record", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line that leaves two of an animal on record is answered as a line about the two.
///
/// Nothing is read out of the words: the store is compared with itself, so a phrasing nobody
/// wrote a rule for is answered the same as the ones people type most. A first pet is left
/// alone - bot/memory/ack.py already answers the line that gives one ("A cat called Milo.
/// What's it like to live with?") - and so is a rename, which leaves one animal behind.
pub fn _note_a_pet_that_is_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_held = V::Undef;
    let mut v_added = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_name = V::Undef;
    let mut v_same = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_held = rt::get(&v_memory, rt::k(K + 35 /* correction */))?;
    if (rt::isa(&v_held, &[B::dict]) && rt::eq(&rt::get(&v_held, rt::k(K + 36 /* said */))?, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o62 = v_text.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)) {
        return Ok(V::None);
    }
    v_added = rt::sub(&self::_the_pets_on_record(&[v_memory.clone()])?, &v_before)?;
    v_pets = V::list({ let mut l63: Vec<V> = Vec::new();
    for x64 in rt::iter(&{ let o65 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 23).clone() } })? {
    let v_pet = x64;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l63.push(v_pet.clone());
    }
l63 });
    'l67: for x66 in rt::iter(&rt::b(B::sorted, &[v_added.clone()], &[])?)? {
        let w68 = x66;
        let u68 = rt::unpack(&w68, 2)?;
        v_animal = u68[0].clone();
        v_name = u68[1].clone();
        if (!rt::truthy(&v_animal) || !rt::truthy(&v_name)) {
            continue 'l67;
        }
        v_same = V::list({ let mut l69: Vec<V> = Vec::new();
        for x70 in rt::iter(&v_pets)? {
        let v_pet = x70;
        if !(rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o71 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &v_animal) && rt::truthy(&rt::get(&v_pet, rt::k(K + 34 /* name */))?)) { continue; }
        l69.push(v_pet.clone());
        }
l69 });
        if rt::lt(&V::int(rt::len(&v_same)?), &V::Int(2))? {
            continue 'l67;
        }
        let w74 = { let mut d72 = rt::Dict::default();
rt::dict_put(&mut d72, rt::k(K + 37 /* key */).clone(), rt::k(K + 38 /* pets_more */).clone())?;
rt::dict_put(&mut d72, rt::k(K + 39 /* value */).clone(), v_name.clone())?;
rt::dict_put(&mut d72, rt::k(K + 33 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d72, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o73 = v_text.clone(); if rt::truthy(&o73) { o73 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
rt::dict_put(&mut d72, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d72) };
        rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w74)?;
        return Ok(rt::index(&v_memory, rt::k(K + 35 /* correction */))?);
    }
    return Ok(V::None);
}
static SIG__note_a_pet_that_is_new: rt::Sig = rt::Sig { name: "_note_a_pet_that_is_new", params: &["text", "memory", "before"], positional: 3, vararg: false, kwarg: false };

pub fn _observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_found = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_budget = V::Undef;
    let mut v_sign = V::Undef;
    let mut v_correction = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_retracted = V::Undef;
    let mut v_more = V::Undef;
    let mut v_held = V::Undef;
    let mut v_named_here = V::Undef;
    let mut v_second = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_age = V::Undef;
    let mut v_who = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_known = V::Undef;
    let mut v_was = V::Undef;
    let mut v_held_name = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_fixed = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "not_this")?;
    if rt::truthy(&crate::memory::not_this::the_place_ruled_out(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    let _ = self::note_the_hours(&[v_text.clone(), v_memory.clone()])?;
    let _ = rt::method(&rt::g(n::G_how_many), "observe", &[v_text.clone(), v_memory.clone()], &[])?;
    let _ = rt::method(&rt::g(n::G_family_name), "observe", &[v_text.clone(), v_memory.clone()], &[])?;
    v_planned = if rt::isa(&v_text, &[B::str]) { rt::method(&rt::g(n::G_plans), "answer", &[v_text.clone(), v_memory.clone()], &[])? } else { V::None };
    if rt::truthy(&v_planned) {
        let w76 = { let mut d75 = rt::Dict::default();
rt::dict_put(&mut d75, rt::k(K + 30 /* text */).clone(), v_planned.clone())?;
rt::dict_put(&mut d75, rt::k(K + 40 /* user */).clone(), v_text.clone())?;
V::dict(d75) };
        rt::set_index(&v_memory, rt::k(K + 41 /* plan_answer */), w76)?;
    }
    v_kind = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 42 /* kind */))? } else { V::None };
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_said = crate::memory::store_replies::_behind_a_remembering_frame(&[v_text.clone()])?;
    if rt::truthy(&v_said) {
        v_text = v_said.clone();
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_recall), "ask", &[v_text.clone()], &[])?) || rt::truthy(&self::_reads_the_store(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REMIND_QUESTION), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_about_someone_else(&[v_text.clone()])?) {
        v_rest = crate::memory::store_replies::_after_the_yes_no_frame(&[v_text.clone()])?;
        if !rt::truthy(&v_rest) {
            return Ok(V::None);
        }
        v_text = v_rest.clone();
    }
    if (rt::isa(&v_text, &[B::str]) && rt::truthy(&crate::memory::store_replies::_statement(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    let _ = rt::method(&rt::g(n::G_decided), "observe", &[v_text.clone(), v_memory.clone()], &[])?;
    let _ = rt::method(&rt::g(n::G_company), "observe", &[v_text.clone(), v_memory.clone()], &[])?;
    let _ = rt::method(&v_memory, "pop", &[rt::k(K + 43 /* pet_age */).clone(), V::None], &[])?;
    let _ = crate::memory::times::keep(&[v_text.clone(), v_memory.clone()])?;
    let _ = rt::method(&rt::g(n::G_rates_reader), "keep", &[v_text.clone(), v_memory.clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_extract), "extract", &[v_text.clone()], &[("question", V::Bool(rt::eq_str(&v_kind, "question")))])?;
    if !rt::truthy(&v_found) {
        v_found = rt::method(&rt::g(n::G_extract), "a_correction_without_a_subject", &[v_text.clone(), rt::call(&rt::g(n::G_last_user), &[v_memory.clone()], &[])?], &[])?;
    }
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 34 /* name */))?) {
        v_answered = self::_their_name_answered(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answered) {
            let w77 = v_answered.clone();
            rt::set_index(&v_found, rt::k(K + 34 /* name */), w77)?;
        }
    }
    v_found = self::_with_repaired(&[v_found.clone(), v_text.clone(), v_memory.clone(), v_kind.clone()])?;
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 22 /* kids */))?) {
        v_counted = rt::method(&rt::g(n::G_extract), "count_of_the_people", &[v_text.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_counted) {
            let w78 = v_counted.clone();
            rt::set_index(&v_found, rt::k(K + 22 /* kids */), w78)?;
        }
    }
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 44 /* budget */))?) {
        v_folded = rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?;
        if (rt::truthy(&v_folded) && !rt::eq(&v_folded, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?)) {
            v_budget = rt::get(&rt::method(&rt::g(n::G_extract), "extract", &[v_folded.clone()], &[("question", V::Bool(rt::eq_str(&v_kind, "question")))])?, rt::k(K + 44 /* budget */))?;
            if rt::truthy(&v_budget) {
                let w79 = v_budget.clone();
                rt::set_index(&v_found, rt::k(K + 44 /* budget */), w79)?;
            }
        }
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 44 /* budget */))?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* [\\u00a3$\\u20ac] */).clone(), rt::index(&v_found, rt::k(K + 44 /* budget */))?], &[])?)) {
        v_budget = rt::str(&rt::index(&v_found, rt::k(K + 44 /* budget */))?);
        v_sign = self::_budget_sign(&[v_text.clone(), v_budget.clone()])?;
        if rt::truthy(&v_sign) {
            let w80 = rt::add(&v_sign, &rt::method(&v_budget, "lstrip", &[], &[])?)?;
            rt::set_index(&v_found, rt::k(K + 44 /* budget */), w80)?;
        }
    }
    v_correction = rt::method(&v_found, "pop", &[rt::k(K + 35 /* correction */).clone(), V::None], &[])?;
    if rt::is_none(&v_correction) {
        v_correction = self::_a_correction_without_a_marker(&[v_text.clone(), v_memory.clone()])?;
    }
    v_dropped = rt::method(&v_found, "pop", &[rt::k(K + 46 /* drop */).clone(), V::None], &[])?;
    v_retracted = rt::method(&v_found, "pop", &[rt::k(K + 47 /* retract */).clone(), V::None], &[])?;
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 48 /* allergies */))?) {
        v_more = rt::method(&rt::g(n::G_extract), "one_more", &[v_text.clone()], &[])?;
        v_held = { let o81 = rt::get(&{ let o83 = rt::get(&v_memory, rt::k(K + 40 /* user */))?; if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 48 /* allergies */))?; if rt::truthy(&o81) { o81 } else { V::list(vec![]) } };
        if (rt::truthy(&v_more) && rt::truthy(&v_held)) {
            let w86 = V::list({ let mut l84: Vec<V> = Vec::new();
            for x85 in rt::iter(&v_more)? {
            let v_item = x85;
            if !!rt::contains(&v_held, &v_item)? { continue; }
            l84.push(v_item.clone());
            }
l84 });
            rt::set_index(&v_found, rt::k(K + 48 /* allergies */), w86)?;
        }
    }
    v_named_here = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&{ let o89 = rt::get(&v_found, rt::k(K + 49 /* people */))?; if rt::truthy(&o89) { o89 } else { V::list(vec![]) } })? {
    let v_who = x88;
    if !rt::isa(&v_who, &[B::str]) { continue; }
    l87.push(v_who.clone());
    }
l87 });
    let _ = self::_remember_dislikes(&[v_text.clone(), v_memory.clone(), v_named_here.clone()])?;
    v_second = self::_a_second_persons_limit(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_second) {
        let _ = rt::method(&rt::method(&v_found, "setdefault", &[rt::k(K + 7 /* others */).clone(), V::list(vec![])], &[])?, "append", &[v_second.clone()], &[])?;
    }
    'l92: for x90 in rt::iter(&{ let o91 = rt::method(&v_found, "pop", &[rt::k(K + 7 /* others */).clone(), V::list(vec![])], &[])?; if rt::truthy(&o91) { o91 } else { V::list(vec![]) } })? {
        v_entry = x90;
        v_pronoun = rt::method(&v_entry, "pop", &[rt::k(K + 50 /* pronoun */).clone(), V::None], &[])?;
        if !rt::truthy(&rt::get(&v_entry, rt::k(K + 8 /* who */))?) {
            if (rt::truthy(&v_pronoun) && !rt::contains(rt::k(K + 51), &v_pronoun)?) {
                v_age = crate::memory::store_replies::_a_number(&[rt::get(&v_entry, rt::k(K + 52 /* age */))?])?;
                if rt::truthy(&v_age) {
                    let w95 = { let mut d93 = rt::Dict::default();
rt::dict_put(&mut d93, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
rt::dict_put(&mut d93, rt::k(K + 53 /* turns */).clone(), { let o94 = rt::get(&v_entry, rt::k(K + 53 /* turns */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 0 /*  */).clone() } })?;
V::dict(d93) };
                    rt::set_index(&v_memory, rt::k(K + 54 /* their_age */), w95)?;
                }
                continue 'l92;
            }
            v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_text.clone(), v_memory.clone(), v_named_here.clone()], &[])?;
            if rt::truthy(&v_pronoun) {
                v_fits = if rt::eq_str(&v_pronoun, "she") { rt::getattr(&rt::g(n::G_extract), "SHE")? } else { rt::getattr(&rt::g(n::G_extract), "HE")? };
                v_who = if rt::truthy(&crate::memory::relations::_pronoun_fits(&[v_who.clone(), v_fits.clone()])?) { v_who.clone() } else { rt::k(K + 0 /*  */).clone() };
            }
            if !rt::truthy(&v_who) {
                if (rt::contains(rt::k(K + 51), &v_pronoun)? && rt::isa(&rt::get(&v_entry, rt::k(K + 56 /* months */))?, &[B::int])) {
                    let w96 = v_pronoun.clone();
                    rt::set_index(&v_entry, rt::k(K + 50 /* pronoun */), w96)?;
                    let _ = rt::call(&rt::g(n::G_remember_other), &[v_memory.clone(), v_entry.clone(), v_text.clone()], &[])?;
                }
                continue 'l92;
            }
            let w97 = v_who.clone();
            rt::set_index(&v_entry, rt::k(K + 8 /* who */), w97)?;
        }
        if (rt::truthy(&v_pronoun) && rt::contains(&v_entry, rt::k(K + 52 /* age */))? && rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[rt::str(&{ let o98 = v_text.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
            v_known = 'n99: {             for x100 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
            let v_one = x100;
            if !rt::eq(&rt::get(&v_one, rt::k(K + 8 /* who */))?, &rt::index(&v_entry, rt::k(K + 8 /* who */))?) { continue; }
            break 'n99 v_one.clone();
            }
V::None };
            if !(rt::truthy(&v_known) && rt::contains(&v_known, rt::k(K + 52 /* age */))?) {
                continue 'l92;
            }
        }
        v_was = 'n101: {         for x102 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        let v_one = x102;
        if !rt::eq(&rt::get(&v_one, rt::k(K + 8 /* who */))?, &rt::get(&v_entry, rt::k(K + 8 /* who */))?) { continue; }
        break 'n101 rt::b(B::dict, &[v_one.clone()], &[])?;
        }
V::None };
        let _ = rt::call(&rt::g(n::G_remember_other), &[v_memory.clone(), v_entry.clone(), v_text.clone()], &[])?;
        let _ = self::_note_a_corrected_fact(&[v_memory.clone(), v_text.clone(), v_entry.clone(), v_was.clone()])?;
        let _ = self::_note_a_fact_moved(&[v_memory.clone(), v_text.clone(), v_entry.clone(), v_was.clone()])?;
    }
    v_found = self::_a_detail_does_not_replace_the_job(&[v_found.clone(), v_memory.clone()])?;
    v_held_name = rt::str(&{ let o103 = rt::get(&{ let o105 = rt::get(&v_memory, rt::k(K + 40 /* user */))?; if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* name */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 0 /*  */).clone() } });
    'l107: for x106 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
        let w108 = x106;
        let u108 = rt::unpack(&w108, 2)?;
        v_key = u108[0].clone();
        v_value = u108[1].clone();
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), v_key.clone(), v_value.clone(), v_text.clone()], &[])?;
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 34 /* name */))?) && rt::truthy(&v_held_name) && !rt::eq(&rt::lower(&rt::str(&rt::index(&v_found, rt::k(K + 34 /* name */))?))?, &rt::lower(&v_held_name)?)) {
        let w111 = { let mut d109 = rt::Dict::default();
rt::dict_put(&mut d109, rt::k(K + 34 /* name */).clone(), rt::str(&rt::index(&v_found, rt::k(K + 34 /* name */))?))?;
rt::dict_put(&mut d109, rt::k(K + 57 /* from */).clone(), v_held_name.clone())?;
rt::dict_put(&mut d109, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o110 = v_text.clone(); if rt::truthy(&o110) { o110 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d109) };
        rt::set_index(&v_memory, rt::k(K + 58 /* name_fixed */), w111)?;
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 15 /* job */))?) && !rt::truthy(&rt::get(&v_found, rt::k(K + 16 /* job_frame */))?)) {
        let _ = rt::method(&{ let o113 = rt::get(&v_memory, rt::k(K + 40 /* user */))?; if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, "pop", &[rt::k(K + 16 /* job_frame */).clone(), V::None], &[])?;
    }
    let _ = self::_fix_a_pets_name(&[v_text.clone(), v_memory.clone()])?;
    if !rt::contains(&v_found, rt::k(K + 32 /* pets */))? {
        let _ = self::_name_the_last_pet(&[v_text.clone(), v_memory.clone()])?;
        let _ = self::_age_the_named_pet(&[v_text.clone(), v_memory.clone()])?;
        let _ = self::_age_they_answered(&[v_text.clone(), v_memory.clone()])?;
        let _ = self::_age_said_of_the_only_animal(&[v_text.clone(), v_memory.clone()])?;
        let _ = self::_fix_a_pets_age(&[v_text.clone(), v_memory.clone()])?;
    }
    let _ = self::_fix_a_persons_age(&[v_text.clone(), v_memory.clone()])?;
    let _ = self::_fix_the_weeks_of_a_pregnancy(&[v_text.clone(), v_memory.clone()])?;
    v_fixed = self::_fix_a_persons_name(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_fixed) {
        let w115 = rt::b(B::dict, &[v_fixed.clone()], &[("said", rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o114 = v_text.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)])?;
        rt::set_index(&v_memory, rt::k(K + 58 /* name_fixed */), w115)?;
    }
    if !rt::contains(&v_found, rt::k(K + 59 /* owns */))? {
        let _ = self::_fix_the_make_of_a_thing(&[v_text.clone(), v_memory.clone()])?;
    }
    let _ = self::_the_name_they_gave_to_the_person_they_mean(&[v_text.clone(), v_memory.clone()])?;
    let _ = self::_a_trip_booked_named(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_correction) {
        let _ = crate::memory::corrected::_apply_correction(&[v_memory.clone(), v_correction.clone(), v_text.clone()])?;
        let _ = self::_fix_a_pets_name(&[v_text.clone(), v_memory.clone()])?;
        return Ok(V::None);
    }
    if (rt::truthy(&v_dropped) && rt::truthy(&self::_drop_value(&[v_memory.clone(), v_dropped.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_retracted) && rt::truthy(&self::_retract_last(&[v_memory.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    let _ = self::_forget_denied(&[v_text.clone(), v_memory.clone()])?;
    let _ = self::_the_back_on_the_plate(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&crate::memory::store_replies::_about_this_chat(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_told_about), "a_callback_the_chat_has", &[v_text.clone(), v_memory.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_this_line_put_something_right(&[v_memory.clone(), v_text.clone()])?) {
        let _ = rt::call(&rt::g(n::G_note), &[v_memory.clone(), v_text.clone(), v_kind.clone()], &[])?;
    }
    Ok(V::None)
}
static SIG__observe: rt::Sig = rt::Sig { name: "_observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A trip that is already booked is a trip the chat is on, and the store keeps it.
///
/// "we booked a cottage in cornwall for august" was answered about Cornwall and then kept
/// nothing: "where are we going" said "You haven't said - where are you going?", and a correction
/// after it had no plan to land on. The place is filed, and the plan in the shape the other trips
/// are kept in ("Cornwall in August"), unless the store is already on that plan.
pub fn _a_trip_booked_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_place = V::Undef;
    let mut v_when = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_places = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "trips")?;
    let w116 = crate::memory::trips::the_trip_they_booked(&[v_text.clone()])?;
    let u116 = rt::unpack(&w116, 2)?;
    v_place = u116[0].clone();
    v_when = u116[1].clone();
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(V::None);
    }
    v_place = rt::add(&rt::method(&rt::slice(&v_place, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_place, &V::Int(1), &V::None, &V::None)?)?;
    v_plan = if rt::truthy(&v_when) { rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&{ let mut s117 = String::new(); rt::push_str(&mut s117, &v_place); s117.push_str(" in "); rt::push_str(&mut s117, &v_when); V::from(s117) })?], &[])? } else { v_place.clone() };
    v_places = V::list({ let mut l118: Vec<V> = Vec::new();
    for x119 in rt::iter(&{ let o120 = rt::get(&v_known, rt::k(K + 9 /* places */))?; if rt::truthy(&o120) { o120 } else { V::list(vec![]) } })? {
    let v_one = x119;
    if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
    l118.push(rt::str(&v_one));
    }
l118 });
    if !rt::contains(&V::set({ let mut t121 = rt::Set::default();
    for x122 in rt::iter(&v_places)? {
    let v_one = x122;
    let y121 = rt::lower(&v_one)?;
    rt::set_put(&mut t121, y121)?;
    }
t121 }), &rt::lower(&v_place)?)? {
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 9 /* places */).clone(), v_place.clone(), v_text.clone()], &[])?;
    }
    if !rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o123 = rt::get(&v_known, rt::k(K + 2 /* plan */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &rt::lower(&v_plan)?) {
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 2 /* plan */).clone(), v_plan.clone(), v_text.clone()], &[])?;
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 1 /* plans */).clone(), v_plan.clone(), v_text.clone()], &[])?;
    }
    Ok(V::None)
}
static SIG__a_trip_booked_named: rt::Sig = rt::Sig { name: "_a_trip_booked_named", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this very line is the correction one of the readers has just applied.
pub fn _this_line_put_something_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_kept = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o124 = v_text.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l126: for x125 in rt::iter(rt::k(K + 60))? {
        v_key = x125;
        v_kept = rt::get(&v_memory, &v_key)?;
        if (rt::isa(&v_kept, &[B::dict]) && rt::eq(&v_said, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o127 = rt::get(&v_kept, rt::k(K + 36 /* said */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__this_line_put_something_right: rt::Sig = rt::Sig { name: "_this_line_put_something_right", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The animals an earlier line put on record, out of the ones this line has just taken back.
///
/// A take-back only says itself when there was something to take back. "i dont have a rabbit"
/// from someone who has a cat is a thing they never had, and "Right — no rabbit, then."
/// answers a line they did not say; the ordinary answer to it is the one they get.
pub fn _on_record_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_records = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_record = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::join(rt::k(K + 5 /*   */), { let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&{ let o130 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o130) { o130 } else { V::list(vec![]) } })? {
    let v_turn = x129;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l128.push(rt::lower(&rt::str(&{ let o131 = rt::get(&{ let o133 = v_turn.clone(); if rt::truthy(&o133) { o133 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* user */))?; if rt::truthy(&o131) { o131 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l128 })?;
    v_words = V::set({ let mut t134 = rt::Set::default();
    for x135 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 61 /* [a-z']+ */).clone(), v_said.clone()], &[])?)? {
    let v_word = x135;
    let y134 = rt::call(&rt::g(n::G_stem), &[v_word.clone()], &[])?;
    rt::set_put(&mut t134, y134)?;
    }
t134 });
    v_kept = V::list(vec![]);
    'l138: for x136 in rt::iter(&{ let o137 = v_records.clone(); if rt::truthy(&o137) { o137 } else { V::list(vec![]) } })? {
        v_record = x136;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l138;
        }
        'l140: for x139 in rt::iter(&V::tuple(vec![rt::get(&v_record, rt::k(K + 33 /* animal */))?, rt::get(&v_record, rt::k(K + 34 /* name */))?]))? {
            v_word = x139;
            if (rt::truthy(&v_word) && rt::contains(&v_words, &rt::call(&rt::g(n::G_stem), &[rt::lower(&rt::str(&v_word))?], &[])?)?) {
                let _ = rt::method(&v_kept, "append", &[v_record.clone()], &[])?;
                break 'l140;
            }
        }
    }
    return Ok(v_kept.clone());
}
static SIG__on_record_before: rt::Sig = rt::Sig { name: "_on_record_before", params: &["memory", "records"], positional: 2, vararg: false, kwarg: false };

/// A line that says they do not have a fact takes the old one out of the store.
///
/// "im coeliac" and then "im not coeliac", "im allergic to peanuts and nuts" and then "im not
/// allergic to nuts": the same fact being taken back. A store that keeps it goes on warning
/// about, or cooking around, the thing the person has just said they are fine with.
pub fn _forget_denied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_denied = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_died = V::Undef;
    let mut v_given = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_taken = V::Undef;
    v_held = { let o141 = rt::get(&{ let o143 = rt::get(&v_memory, rt::k(K + 40 /* user */))?; if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 32 /* pets */))?; if rt::truthy(&o141) { o141 } else { V::list(vec![]) } };
    v_denied = rt::method(&rt::g(n::G_extract), "denials", &[v_text.clone(), v_held.clone()], &[])?;
    v_theirs = if rt::isa(&v_denied, &[B::dict]) { rt::method(&v_denied, "pop", &[rt::k(K + 62 /* theirs */).clone(), V::None], &[])? } else { V::None };
    v_died = V::list({ let mut l144: Vec<V> = Vec::new();
    for x145 in rt::iter(&self::_losses_taking(&[v_text.clone(), v_held.clone(), v_memory.clone()])?)? {
    let v_pet = x145;
    if !!rt::contains(&V::list({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&{ let o148 = rt::get(&v_denied, rt::k(K + 32 /* pets */))?; if rt::truthy(&o148) { o148 } else { V::list(vec![]) } })? {
    let v_item = x147;
    l146.push(rt::call(&rt::g(n::G__kind), &[v_item.clone()], &[])?);
    }
l146 }), &rt::str(&{ let o149 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 0 /*  */).clone() } }))? { continue; }
    l144.push(v_pet.clone());
    }
l144 });
    v_given = V::list({ let mut l150: Vec<V> = Vec::new();
    for x151 in rt::iter(&rt::method(&rt::g(n::G_extract), "given_away_one", &[v_text.clone(), v_held.clone()], &[])?)? {
    let v_pet = x151;
    if !!rt::contains(&V::list({ let mut l152: Vec<V> = Vec::new();
    for x153 in rt::iter(&{ let o154 = rt::get(&v_denied, rt::k(K + 32 /* pets */))?; if rt::truthy(&o154) { o154 } else { V::list(vec![]) } })? {
    let v_item = x153;
    if !rt::isa(&v_item, &[B::dict]) { continue; }
    l152.push(v_item.clone());
    }
l152 }), &v_pet)? { continue; }
    l150.push(v_pet.clone());
    }
l150 });
    if (!rt::truthy(&v_denied) && !rt::truthy(&v_theirs) && !rt::truthy(&v_died) && !rt::truthy(&v_given)) {
        return Ok(V::None);
    }
    v_gone = V::dict(rt::Dict::default());
    'l157: for x156 in rt::iter(&rt::method(&v_denied, "items", &[], &[])?)? {
        let w158 = x156;
        let u158 = rt::unpack(&w158, 2)?;
        v_key = u158[0].clone();
        v_value = u158[1].clone();
        if rt::eq_str(&v_key, "diet") {
            v_value = self::_the_diet_they_are_back_on(&[v_memory.clone(), v_value.clone()])?;
        }
        v_dropped = rt::call(&rt::g(n::G_forget), &[v_memory.clone(), v_key.clone(), v_value.clone(), rt::k(K + 64 /* gone */).clone()], &[])?;
        if rt::eq_str(&v_key, "pets") {
            v_dropped = self::_on_record_before(&[v_memory.clone(), v_dropped.clone()])?;
        }
        if rt::truthy(&v_dropped) {
            let w159 = v_dropped.clone();
            rt::set_index(&v_gone, &v_key, w159)?;
            if (rt::eq_str(&v_key, "pets") && rt::contains(&V::list({ let mut l160: Vec<V> = Vec::new();
            for x161 in rt::iter(&v_value)? {
            let v_item = x161;
            l160.push(rt::str(&v_item));
            }
l160 }), rt::k(K + 65 /* * */))?) {
                let w162 = V::Bool(true);
                rt::set_index(&v_gone, rt::k(K + 66 /* pets_all */), w162)?;
            }
        }
    }
    if (rt::truthy(&v_died) && rt::truthy(&rt::call(&rt::g(n::G_forget), &[v_memory.clone(), rt::k(K + 32 /* pets */).clone(), v_died.clone(), rt::k(K + 67 /* died */).clone()], &[])?)) {
        let w163 = V::Bool(true);
        rt::set_index(&v_gone, rt::k(K + 68 /* pets_died */), w163)?;
    }
    if (rt::truthy(&v_given) && rt::truthy(&rt::call(&rt::g(n::G_forget), &[v_memory.clone(), rt::k(K + 32 /* pets */).clone(), v_given.clone(), rt::k(K + 69 /* given away */).clone()], &[])?)) {
        let w164 = V::Bool(true);
        rt::set_index(&v_gone, rt::k(K + 70 /* pets_given */), w164)?;
    }
    'l167: for x165 in rt::iter(&{ let o166 = v_theirs.clone(); if rt::truthy(&o166) { o166 } else { V::list(vec![]) } })? {
        v_entry = x165;
        v_taken = self::_off_their_list(&[v_memory.clone(), v_entry.clone(), v_text.clone()])?;
        if rt::truthy(&v_taken) {
            let _ = rt::method(&v_gone, "update", &[v_taken.clone()], &[])?;
            break 'l167;
        }
    }
    if !rt::truthy(&v_gone) {
        return Ok(V::None);
    }
    let w169 = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o168 = v_text.clone(); if rt::truthy(&o168) { o168 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    rt::set_index(&v_gone, rt::k(K + 36 /* said */), w169)?;
    let w170 = v_gone.clone();
    rt::set_index(&v_memory, rt::k(K + 71 /* denial */), w170)?;
    return Ok(v_gone.clone());
}
static SIG__forget_denied: rt::Sig = rt::Sig { name: "_forget_denied", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line that puts back what somebody else does not eat takes it off their record.
///
/// "my son doesnt eat fish" then "actually he eats fish": the store kept "no fish" against him
/// and went on answering "what does my son eat" with "Your son doesn't eat fish.", which is the
/// opposite of the last thing the person said. A taste is the same shape - "my wife hates
/// mushrooms" then "actually she loves them" puts mushrooms on her likes and off her dislikes.
/// Only what is already on that person's record is lifted, so a line that describes somebody for
/// the first time ("my son eats fish") is left to the modules that read it on its own.
pub fn _the_back_on_the_plate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_record = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_food = V::Undef;
    let mut v_held = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_likes = V::Undef;
    'l172: for x171 in rt::iter(&rt::method(&rt::g(n::G_extract), "their_back", &[v_text.clone()], &[])?)? {
        v_said = x171;
        v_who = { let o173 = rt::strip(&rt::str(&{ let o174 = rt::get(&v_said, rt::k(K + 8 /* who */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } }))?; if rt::truthy(&o173) { o173 } else { rt::call(&rt::g(n::G__person_from_pronoun), &[v_text.clone(), v_memory.clone()], &[])? } };
        if !rt::truthy(&v_who) {
            continue 'l172;
        }
        'l176: for x175 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
            v_record = x175;
            if !rt::eq(&rt::lower(&rt::str(&{ let o177 = rt::get(&v_record, rt::k(K + 8 /* who */))?; if rt::truthy(&o177) { o177 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_who)?) {
                continue 'l176;
            }
            v_kind = rt::get(&v_said, rt::k(K + 42 /* kind */))?;
            v_food = rt::strip(&rt::str(&{ let o178 = rt::get(&v_said, rt::k(K + 72 /* food */))?; if rt::truthy(&o178) { o178 } else { rt::k(K + 0 /*  */).clone() } }))?;
            if rt::contains(rt::k(K + 73), &rt::lower(&v_food)?)? {
                v_food = self::_the_one_they_are_back_on(&[v_record.clone(), v_kind.clone()])?;
            }
            if !rt::truthy(&v_food) {
                continue 'l176;
            }
            if rt::eq_str(&v_kind, "diet") {
                v_held = rt::lower(&rt::str(&{ let o179 = rt::get(&v_record, rt::k(K + 63 /* diet */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 0 /*  */).clone() } }))?;
                if !rt::contains(&V::tuple(vec![rt::add(rt::k(K + 74 /* no  */), &rt::lower(&v_food)?)?, rt::add(&rt::add(rt::k(K + 74 /* no  */), &rt::lower(&v_food)?)?, rt::k(K + 75 /* s */))?]), &v_held)? {
                    continue 'l176;
                }
                let w180 = rt::add(rt::k(K + 76 /* eats  */), &v_food)?;
                rt::set_index(&v_record, rt::k(K + 63 /* diet */), w180)?;
            } else {
                v_gone = V::list({ let mut l181: Vec<V> = Vec::new();
                for x182 in rt::iter(&{ let o183 = rt::get(&v_record, rt::k(K + 77 /* dislikes */))?; if rt::truthy(&o183) { o183 } else { V::list(vec![]) } })? {
                let v_item = x182;
                l181.push(rt::str(&v_item));
                }
l181 });
                if !rt::contains(&V::list({ let mut l184: Vec<V> = Vec::new();
                for x185 in rt::iter(&v_gone)? {
                let v_item = x185;
                l184.push(rt::lower(&v_item)?);
                }
l184 }), &rt::lower(&v_food)?)? {
                    continue 'l176;
                }
                let w188 = V::list({ let mut l186: Vec<V> = Vec::new();
                for x187 in rt::iter(&v_gone)? {
                let v_item = x187;
                if !!rt::eq(&rt::lower(&v_item)?, &rt::lower(&v_food)?) { continue; }
                l186.push(v_item.clone());
                }
l186 });
                rt::set_index(&v_record, rt::k(K + 77 /* dislikes */), w188)?;
                v_likes = V::list({ let mut l189: Vec<V> = Vec::new();
                for x190 in rt::iter(&{ let o191 = rt::get(&v_record, rt::k(K + 78 /* likes */))?; if rt::truthy(&o191) { o191 } else { V::list(vec![]) } })? {
                let v_item = x190;
                l189.push(rt::str(&v_item));
                }
l189 });
                if !rt::contains(&V::list({ let mut l192: Vec<V> = Vec::new();
                for x193 in rt::iter(&v_likes)? {
                let v_item = x193;
                l192.push(rt::lower(&v_item)?);
                }
l192 }), &rt::lower(&v_food)?)? {
                    let _ = rt::method(&v_likes, "append", &[v_food.clone()], &[])?;
                }
                let w194 = v_likes.clone();
                rt::set_index(&v_record, rt::k(K + 78 /* likes */), w194)?;
            }
            let w197 = { let mut d195 = rt::Dict::default();
rt::dict_put(&mut d195, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d195, rt::k(K + 72 /* food */).clone(), v_food.clone())?;
rt::dict_put(&mut d195, rt::k(K + 42 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d195, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o196 = v_text.clone(); if rt::truthy(&o196) { o196 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d195) };
            rt::set_index(&v_memory, rt::k(K + 79 /* reversal */), w197)?;
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_back_on_the_plate: rt::Sig = rt::Sig { name: "_the_back_on_the_plate", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The one thing on a person's record a "them" can point at, or "" when there are two.
///
/// "my wife hates mushrooms" then "actually she loves them" is mushrooms because they are the
/// only thing she does not like; with mushrooms and olives both on the list the pointing word
/// says nothing, and guessing one of them would put a taste in her mouth she never gave.
pub fn _the_one_they_are_back_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_gone = V::Undef;
    if rt::eq_str(&v_kind, "diet") {
        v_held = rt::strip(&rt::str(&{ let o198 = rt::get(&v_record, rt::k(K + 63 /* diet */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } }))?;
        return Ok(if rt::truthy(&rt::method(&rt::lower(&v_held)?, "startswith", &[rt::k(K + 74 /* no  */).clone()], &[])?) { rt::strip(&rt::slice(&v_held, &V::Int(3), &V::None, &V::None)?)? } else { rt::k(K + 0 /*  */).clone() });
    }
    v_gone = V::list({ let mut l199: Vec<V> = Vec::new();
    for x200 in rt::iter(&{ let o201 = rt::get(&v_record, rt::k(K + 77 /* dislikes */))?; if rt::truthy(&o201) { o201 } else { V::list(vec![]) } })? {
    let v_item = x200;
    l199.push(rt::str(&v_item));
    }
l199 });
    return Ok(if rt::eq(&V::int(rt::len(&v_gone)?), &V::Int(1)) { rt::index(&v_gone, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_one_they_are_back_on: rt::Sig = rt::Sig { name: "_the_one_they_are_back_on", params: &["record", "kind"], positional: 2, vararg: false, kwarg: false };

/// The take-back a line makes about somebody else, taken off the record kept for them.
///
/// "my son is allergic to nuts" then "he isnt allergic to nuts": the store files facts about
/// other people under their own entry, so the denial has to find that entry and name the person
/// it belongs to when it says the note back - "Nuts back on the table, then." reads as the
/// speaker's own allergy, which they never mentioned.
///
/// The note is said even when they never had it on record: "my daughter is 6" then "she isnt
/// allergic to eggs" is a thing the person said about her, and the fallback's "I'm listening"
/// is no answer to it.
pub fn _off_their_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_items = V::Undef;
    let mut v_who = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_record = V::Undef;
    let mut v_held = V::Undef;
    let mut v_left = V::Undef;
    v_items = V::list({ let mut l202: Vec<V> = Vec::new();
    for x203 in rt::iter(&{ let o204 = rt::get(&v_entry, rt::k(K + 48 /* allergies */))?; if rt::truthy(&o204) { o204 } else { V::list(vec![]) } })? {
    let v_item = x203;
    if !rt::truthy(&rt::str(&v_item)) { continue; }
    l202.push(rt::str(&v_item));
    }
l202 });
    if !rt::truthy(&v_items) {
        return Ok(V::None);
    }
    v_who = { let o205 = rt::str(&{ let o206 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 0 /*  */).clone() } }); if rt::truthy(&o205) { o205 } else { rt::call(&rt::g(n::G__person_from_pronoun), &[v_text.clone(), v_memory.clone()], &[])? } };
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    v_taken = V::list(vec![]);
    'l208: for x207 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_record = x207;
        if !rt::eq(&rt::str(&{ let o209 = rt::get(&v_record, rt::k(K + 8 /* who */))?; if rt::truthy(&o209) { o209 } else { rt::k(K + 0 /*  */).clone() } }), &v_who) {
            continue 'l208;
        }
        v_held = V::list({ let mut l210: Vec<V> = Vec::new();
        for x211 in rt::iter(&{ let o212 = rt::get(&v_record, rt::k(K + 48 /* allergies */))?; if rt::truthy(&o212) { o212 } else { V::list(vec![]) } })? {
        let v_item = x211;
        l210.push(rt::str(&v_item));
        }
l210 });
        v_left = V::list({ let mut l213: Vec<V> = Vec::new();
        for x214 in rt::iter(&v_held)? {
        let v_item = x214;
        if !!rt::contains(&V::set({ let mut t215 = rt::Set::default();
        for x216 in rt::iter(&v_items)? {
        let v_one = x216;
        let y215 = rt::lower(&v_one)?;
        rt::set_put(&mut t215, y215)?;
        }
t215 }), &rt::lower(&v_item)?)? { continue; }
        l213.push(v_item.clone());
        }
l213 });
        if rt::eq(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_held)?)) {
            continue 'l208;
        }
        let _ = rt::method(&v_taken, "extend", &[rt::generator({ let mut l217: Vec<V> = Vec::new();
        for x218 in rt::iter(&v_held)? {
        let v_item = x218;
        if !!rt::contains(&v_left, &v_item)? { continue; }
        l217.push(v_item.clone());
        }
l217 })], &[])?;
        let w219 = v_left.clone();
        rt::set_index(&v_record, rt::k(K + 48 /* allergies */), w219)?;
    }
    return Ok({ let mut d220 = rt::Dict::default();
rt::dict_put(&mut d220, rt::k(K + 48 /* allergies */).clone(), v_items.clone())?;
rt::dict_put(&mut d220, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
V::dict(d220) });
}
static SIG__off_their_list: rt::Sig = rt::Sig { name: "_off_their_list", params: &["memory", "entry", "text"], positional: 3, vararg: false, kwarg: false };

/// The diet as the store holds it, when the take-back names only the food.
///
/// "im cutting out sugar" is kept as that whole phrase, and the line that takes it back can
/// name nothing but the food - "im back on sugar", "im eating bread again". Matched against the
/// phrase word by word, or `forget` finds nothing and the store goes on telling them to avoid
/// what they eat now.
pub fn _the_diet_they_are_back_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_said = V::Undef;
    v_held = rt::get(&{ let o222 = rt::get(&v_memory, rt::k(K + 40 /* user */))?; if rt::truthy(&o222) { o222 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 63 /* diet */))?;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o223 = v_value.clone(); if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::isa(&v_held, &[B::str]) || !rt::truthy(&v_said)) {
        return Ok(v_value.clone());
    }
    if rt::contains(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_held)?)?], &[])?, &v_said)? {
        return Ok(v_held.clone());
    }
    return Ok(v_value.clone());
}
static SIG__the_diet_they_are_back_on: rt::Sig = rt::Sig { name: "_the_diet_they_are_back_on", params: &["memory", "value"], positional: 2, vararg: false, kwarg: false };

/// The line just before this one, so a bare "he died" can point back at what it named.
///
/// "i have a dog" then "he died" is the dog; "my grandad is in hospital" then "he died" is the
/// grandad. Without the turn behind it a "he" says too little, and taking the only animal off the
/// store on that is the worst thing this reader could do.
pub fn _the_last_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o224 = rt::get(&{ let o226 = v_memory.clone(); if rt::truthy(&o226) { o226 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 53 /* turns */))?; if rt::truthy(&o224) { o224 } else { V::list(vec![]) } };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o227 = rt::get(&{ let o229 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o229) { o229 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* user */))?; if rt::truthy(&o227) { o227 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_last_line: rt::Sig = rt::Sig { name: "_the_last_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The animals a line about a death takes off the store, one record at a time.
///
/// "my cat died" from someone with two cats is one of them: the store keeps the other instead of
/// answering "you haven't told me about a pet yet" a turn after they grieved one. "both cats
/// died" is the whole lot.
pub fn _losses_taking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_held = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_everything = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_before = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_same = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o230 = v_text.clone(); if rt::truthy(&o230) { o230 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_everything = V::Bool(rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_extract), "LOSS_ALL")?, "search", &[v_said.clone()], &[])?));
    v_taken = V::list(vec![]);
    v_before = self::_the_last_line(&[v_memory.clone()])?;
    'l232: for x231 in rt::iter(&rt::method(&rt::g(n::G_extract), "losses", &[v_text.clone(), v_held.clone(), v_before.clone()], &[])?)? {
        v_kind = x231;
        v_same = V::list({ let mut l233: Vec<V> = Vec::new();
        for x234 in rt::iter(&v_held)? {
        let v_pet = x234;
        if !(rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::call(&rt::g(n::G__animal_family), &[rt::get(&v_pet, rt::k(K + 33 /* animal */))?], &[])?, &rt::call(&rt::g(n::G__animal_family), &[v_kind.clone()], &[])?)) { continue; }
        l233.push(v_pet.clone());
        }
l233 });
        if !rt::truthy(&v_same) {
            continue 'l232;
        }
        if rt::truthy(&v_everything) {
            let _ = rt::method(&v_taken, "extend", &[rt::generator({ let mut l235: Vec<V> = Vec::new();
            for x236 in rt::iter(&v_same)? {
            let v_pet = x236;
            if !!rt::contains(&v_taken, &v_pet)? { continue; }
            l235.push(v_pet.clone());
            }
l235 })], &[])?;
            continue 'l232;
        }
        v_named = V::list({ let mut l237: Vec<V> = Vec::new();
        for x238 in rt::iter(&v_same)? {
        let v_pet = x238;
        if !(rt::truthy(&rt::get(&v_pet, rt::k(K + 34 /* name */))?) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::str(&rt::index(&v_pet, rt::k(K + 34 /* name */))?))?], &[])?)?, rt::k(K + 80 /* \\b */))?, v_said.clone()], &[])?)) { continue; }
        l237.push(v_pet.clone());
        }
l237 });
        let _ = rt::method(&v_taken, "append", &[if rt::truthy(&v_named) { rt::index(&v_named, &V::Int(-1))? } else { rt::index(&v_same, &V::Int(-1))? }], &[])?;
    }
    return Ok(v_taken.clone());
}
static SIG__losses_taking: rt::Sig = rt::Sig { name: "_losses_taking", params: &["text", "held", "memory"], positional: 3, vararg: false, kwarg: false };

/// The facts the line before this one put in the store.
pub fn _last_stated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_entry = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o239 = rt::call(&rt::g(n::G_last_user), &[v_memory.clone()], &[])?; if rt::truthy(&o239) { o239 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::list(vec![]));
    }
    v_kept = V::list(vec![]);
    'l241: for x240 in rt::iter(&crate::memory::log(&[v_memory.clone()])?)? {
        v_entry = x240;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l241;
        }
        if !rt::eq(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o242 = rt::get(&v_entry, rt::k(K + 30 /* text */))?; if rt::truthy(&o242) { o242 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_said) {
            continue 'l241;
        }
        let _ = rt::method(&v_kept, "append", &[v_entry.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__last_stated: rt::Sig = rt::Sig { name: "_last_stated", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line that takes back the last thing they said without naming it: "take that back", "scratch
/// that".
///
/// "im allergic to peanuts and shellfish" then "take that back" left the allergy on record and the
/// next ask answered "You told me you're allergic to peanuts, shellfish" - a note they had just
/// asked to take off. A retraction names no value, so the only thing it can be about is the line
/// before it: every fact that line put in the store goes. A taste or a fact about someone else is
/// left alone - those are not what "take that back" means, and losing them silently would be worse
/// than keeping them.
pub fn _retract_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_known = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_dropped = V::Undef;
    let p243_0 = V::list(vec![]);
    let p243_1 = V::list(vec![]);
    v_gone = p243_0;
    v_shown = p243_1;
    'l245: for x244 in rt::iter(&self::_last_stated(&[v_memory.clone()])?)? {
        v_entry = x244;
        v_key = rt::get(&v_entry, rt::k(K + 37 /* key */))?;
        v_value = rt::get(&v_entry, rt::k(K + 39 /* value */))?;
        if rt::eq_str(&v_key, "pet") {
            v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
            v_pets = V::list({ let mut l246: Vec<V> = Vec::new();
            for x247 in rt::iter(&{ let o248 = rt::get(&v_known, rt::k(K + 32 /* pets */))?; if rt::truthy(&o248) { o248 } else { V::list(vec![]) } })? {
            let v_pet = x247;
            if !(!rt::is(&v_pet, &v_value) && !rt::eq(&v_pet, &v_value)) { continue; }
            l246.push(v_pet.clone());
            }
l246 });
            if !rt::eq(&V::int(rt::len(&v_pets)?), &V::int(rt::len(&{ let o249 = rt::get(&v_known, rt::k(K + 32 /* pets */))?; if rt::truthy(&o249) { o249 } else { V::list(vec![]) } })?)) {
                if rt::truthy(&v_pets) {
                    let w250 = v_pets.clone();
                    rt::set_index(&v_known, rt::k(K + 32 /* pets */), w250)?;
                } else {
                    let _ = rt::method(&v_known, "pop", &[rt::k(K + 32 /* pets */).clone(), V::None], &[])?;
                }
                let _ = rt::method(&v_gone, "append", &[rt::k(K + 32 /* pets */).clone()], &[])?;
                v_animal = { let o254 = rt::get(&{ let o256 = v_value.clone(); if rt::truthy(&o256) { o256 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* animal */))?; if rt::truthy(&o254) { o254 } else { { let o251 = rt::get(&{ let o253 = v_value.clone(); if rt::truthy(&o253) { o253 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* name */))?; if rt::truthy(&o251) { o251 } else { rt::k(K + 81 /* pet */).clone() } } } };
                let _ = rt::method(&v_shown, "append", &[rt::str(&v_animal)], &[])?;
            }
            continue 'l245;
        }
        if rt::eq_str(&v_key, "plans") {
            v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
            if rt::truthy(&rt::call(&rt::g(n::G_forget), &[v_memory.clone(), rt::k(K + 1 /* plans */).clone(), V::list(vec![v_value.clone()])], &[])?) {
                let _ = rt::method(&v_gone, "append", &[rt::k(K + 1 /* plans */).clone()], &[])?;
                let _ = rt::method(&v_shown, "append", &[rt::str(&v_value)], &[])?;
            }
            if rt::eq(&rt::get(&v_known, rt::k(K + 2 /* plan */))?, &v_value) {
                let _ = rt::method(&v_known, "pop", &[rt::k(K + 2 /* plan */).clone(), V::None], &[])?;
            }
            continue 'l245;
        }
        if rt::contains(&rt::g(n::G_NOT_RETRACTED), &v_key)? {
            continue 'l245;
        }
        v_dropped = rt::call(&rt::g(n::G_forget), &[v_memory.clone(), v_key.clone(), v_value.clone()], &[])?;
        if rt::truthy(&v_dropped) {
            let _ = rt::method(&v_gone, "append", &[v_key.clone()], &[])?;
            let _ = rt::method(&v_shown, "extend", &[rt::generator({ let mut l257: Vec<V> = Vec::new();
            for x258 in rt::iter(&v_dropped)? {
            let v_item = x258;
            if !!rt::isa(&v_item, &[B::dict]) { continue; }
            l257.push(rt::str(&v_item));
            }
l257 })], &[])?;
        }
    }
    if !rt::truthy(&v_gone) {
        return Ok(V::None);
    }
    if { let mut r259 = false;
    'g259: for x260 in rt::iter(&v_gone)? {
    let v_key = x260;
    if rt::contains(rt::k(K + 82), &v_key)? { r259 = true; break 'g259; }
    }
r259 } {
        let w261 = rt::str(&rt::index(&v_shown, &V::Int(0))?);
        rt::set_index(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 83 /* plan_dropped */), w261)?;
    }
    let w264 = { let mut d262 = rt::Dict::default();
rt::dict_put(&mut d262, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o263 = v_text.clone(); if rt::truthy(&o263) { o263 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
rt::dict_put(&mut d262, rt::k(K + 84 /* keys */).clone(), v_gone.clone())?;
rt::dict_put(&mut d262, rt::k(K + 85 /* shown */).clone(), v_shown.clone())?;
V::dict(d262) };
    rt::set_index(&v_memory, rt::k(K + 86 /* retraction */), w264)?;
    return Ok(rt::index(&v_memory, rt::k(K + 86 /* retraction */))?);
}
static SIG__retract_last: rt::Sig = rt::Sig { name: "_retract_last", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True for a line that only asks for something already kept, so it states nothing new.
///
/// `facts` extracts what a line mentions, and an ask mentions the very thing it wants back:
/// "i'm allergic to nuts" then "am i allergic to peanuts or shellfish?" used to keep both and
/// answer *you're allergic to nuts, peanuts or shellfish* - a claim they never made.
///
/// An ask about a person's allergy or a food they cannot have is the same kind of line: it
/// names nothing of its own and asks for a fact the store keeps ("my son is allergic to nuts"
/// then "what is he allergic to" was answered with what an allergy is, by a topic entry that
/// matched the word). Said with nobody the store knows, it claims nothing.
pub fn _reads_the_store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = crate::memory::store_replies::_bare(&[rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NAMED_FACT_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TOPIC_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_WITHOUT_MY), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_OF_MINE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_OTHER_FACT), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_HAVE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAN_HAVE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAN_THEY_HAVE), "search", &[v_low.clone()], &[])?) || rt::truthy(&crate::memory::store_replies::_a_bare_limit_ask(&[v_low.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&crate::memory::store_replies::_asks_about_someone(&[v_low.clone(), v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_whole = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o265 = v_text.clone(); if rt::truthy(&o265) { o265 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_STATES_A_LIMIT), "search", &[v_whole.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_HAVE_QUESTION), "search", &[v_whole.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_said = crate::memory::store_replies::_other_person_reply(&[{ let o267 = v_memory.clone(); if rt::truthy(&o267) { o267 } else { V::dict(rt::Dict::default()) } }, v_low.clone()])?;
    return Ok(V::Bool(rt::truthy(&v_said)));
}
static SIG__reads_the_store: rt::Sig = rt::Sig { name: "_reads_the_store", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A where ask about a trip they have just taken back is the store's line, not a repeat.
///
/// "im going to lisbon in may" / "take it back" / "where am i going" was answered "Same as
/// before: In Lisbon: Alfama on foot and the 28 tram..." - the trip's paragraph read back to
/// someone the bot had just told "Right, that place is off the record, then." The ask names no
/// subject of its own, so the knowledge base leaned on the topic record for the line they had
/// just retracted and the answer on the screen came back. The store is the one part that knows
/// the plan went: its own answer to a where ask names what was taken back ("Lisbon is off, then
/// - where are you going?"). Only a where ask, and only while the thing they took back is the
/// newest thing in the store, so every other line after a take-back is read exactly as before.
pub fn _the_plan_they_took_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_low = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_gone = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 83 /* plan_dropped */))?;
    if (!rt::isa(&v_gone, &[B::str]) || !rt::truthy(&rt::strip(&v_gone)?)) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o268 = v_text.clone(); if rt::truthy(&o268) { o268 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHERE_PLAN), "search", &[v_low.clone()], &[])?)));
}
static SIG__the_plan_they_took_back: rt::Sig = rt::Sig { name: "_the_plan_they_took_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the ask wants a clock or a day the person gave, and the store can place it.
///
/// "what time is my appointment" after "i have a dentist appointment on friday at 3" was
/// answered "Ring practices near you and ask straight out whether they take new NHS patients":
/// the store had the hour and proposed it, but the claim that hands the store its own asks was
/// gated on the word "when", so a clock ask fell to the knowledge base's entry about the same
/// noun. The hour or the day is in what the person said, so the ask is the store's - and every
/// such ask it cannot place (no plan naming it, nothing to read the hour off) is left alone,
/// which keeps "what time do i start work" with whoever can answer it.
pub fn _the_clock_in_their_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let r269: Result<(), rt::Exc> = 't269: {
        v_low = rt::tr!('t269, rt::lower(&v_text));
        if !(rt::truthy(&rt::tr!('t269, rt::method(&rt::g(n::G_TIME_ASKS), "search", &[v_low.clone()], &[]))) || rt::truthy(&rt::tr!('t269, rt::method(&rt::g(n::G_TIME_THING), "search", &[v_low.clone()], &[]))) || rt::truthy(&rt::tr!('t269, rt::method(&rt::g(n::G_TIME_IT), "search", &[v_low.clone()], &[]))) || rt::truthy(&rt::tr!('t269, rt::method(&rt::g(n::G_DAY_THING), "search", &[v_low.clone()], &[]))) || rt::truthy(&rt::tr!('t269, rt::method(&rt::g(n::G_DAY_IT), "search", &[v_low.clone()], &[])))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t269, crate::memory::store_replies::_plans_reply(&[v_memory.clone(), v_low.clone()])))));
        Ok(())
    };
    if let Err(e269) = r269 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_clock_in_their_line: rt::Sig = rt::Sig { name: "_the_clock_in_their_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a fact the store keeps for someone else.
///
/// "i'm cooking for my mother in law on sunday" then "shes vegetarian" then "is she vegetarian"
/// is an ask about the mother in law, and the diet is on record; the knowledge base reads the
/// word "vegetarian" and offers a curry instead, so the store has to say the line is its own
/// (`TAKES_AS_IT_COMES` below). Only a line that names or points at a person whose fact is on
/// record is claimed: with nothing stored for them the ask goes to whoever can answer it.
pub fn _an_ask_about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ASK_ABOUT_THEM), "search", &[rt::strip(&v_text)?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_keys = V::list(vec![]);
    if rt::truthy(&rt::method(&rt::g(n::G_OTHER_FACT), "search", &[v_text.clone()], &[])?) {
        let _ = rt::method(&v_keys, "append", &[rt::k(K + 48 /* allergies */).clone()], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EAT_ASK), "search", &[v_text.clone()], &[])?) {
        let _ = rt::method(&v_keys, "append", &[rt::k(K + 63 /* diet */).clone()], &[])?;
    }
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(false));
    }
    let r270: Result<(), rt::Exc> = 't270: {
        v_who = rt::tr!('t270, crate::memory::store_replies::_someone_else_named(&[rt::tr!('t270, crate::memory::store_replies::_bare(&[rt::tr!('t270, rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[]))])), v_memory.clone()]));
        Ok(())
    };
    if let Err(e270) = r270 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_who) {
        return Ok(V::Bool(false));
    }
    'l272: for x271 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x271;
        if rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) {
            return Ok(V::Bool({ let mut r273 = false;
            'g273: for x274 in rt::iter(&v_keys)? {
            let v_key = x274;
            if rt::truthy(&rt::get(&v_known, &v_key)?) { r273 = true; break 'g273; }
            }
r273 }));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_ask_about_someone_else: rt::Sig = rt::Sig { name: "_an_ask_about_someone_else", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line that takes a fact back off somebody else's list is the store's, not the topic's.
///
/// "my son is allergic to nuts" then "he isnt allergic to nuts" was answered with the nut-free
/// lecture from the knowledge base: the line names nuts, so `answers` read food on it and took
/// the turn from the store that had just taken them off his list. The store's note is about
/// what the chat keeps, not about nuts, so it says so in front of its reply.
pub fn _the_take_back_about_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_gone = V::Undef;
    v_gone = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 71 /* denial */))? } else { V::None };
    if (!rt::isa(&v_gone, &[B::dict]) || !rt::truthy(&rt::get(&v_gone, rt::k(K + 8 /* who */))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::get(&v_gone, rt::k(K + 36 /* said */))?, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o275 = v_text.clone(); if rt::truthy(&o275) { o275 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)));
}
static SIG__the_take_back_about_someone: rt::Sig = rt::Sig { name: "_the_take_back_about_someone", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask for the part that hurts, and the side it was said with.
///
/// "my knee hurts", then "its on the outside of the knee", then "and which knee was it" is
/// answered from what the person said, so nothing that only echoes their last line can take the
/// turn: `You said: "its on the outside of the knee"` says their own words again and answers
/// nothing. The claim is made for every line the hurting-part reader can answer, and for no
/// other.
pub fn _the_part_that_hurts_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o276 = v_text.clone(); if rt::truthy(&o276) { o276 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_low) && rt::truthy(&crate::memory::whathurts::the_part_asked(&[v_memory.clone(), v_low.clone()])?))));
}
static SIG__the_part_that_hurts_asked: rt::Sig = rt::Sig { name: "_the_part_that_hurts_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines this store read for certain: a read of what it keeps, the ask whose answer is a
/// line they said themselves, a `when` ask it can place, and a question about what the chat
/// already holds. All are answered from what the person said, so a topic the knowledge base
/// declares must not take the turn.
///
/// This is a reading, not the hook: the exported name is `TAKES_AS_IT_COMES` at the end of the
/// file, and it asks this one first. A module's name is bound once, at import, so a second `def`
/// of the exported name is not an addition - it is a whole new hook, and everything under the
/// first one stops answering without a single test going red.
///
/// "when is that again" after "i've got a dentist appointment on tuesday" was answered
/// "Same as before: Ring practices near you and ask straight out whether they take new NHS
/// patients..." - the knowledge answer that happened to be the turn before, said again behind a
/// repeat lead-in. The date is in what the person said, so this is the memory store's line and
/// it says so in front of it. Every ask it cannot place is left alone.
///
/// "have we talked about food" is the same kind of line: the answers lane proposed from the word
/// `food` and won before the store was asked, so the person asking the bot to remember got a
/// recipe list instead.
pub fn _the_store_readings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    if (rt::truthy(&self::_reads_the_store(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::_their_own_line_ask(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::_the_part_that_hurts_asked(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::_their_fact_ask(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::_a_kept_fact_read(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_decided), "asks", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_told_about), "ABOUT_THE_CHAT", &[v_text.clone(), v_memory.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_told_about), "A_CALLBACK", &[v_text.clone(), v_memory.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHOLE_ASK), "match", &[rt::lower(&rt::strip(&rt::str(&{ let o277 = v_text.clone(); if rt::truthy(&o277) { o277 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?) && rt::truthy(&crate::memory::store_replies::_a_whole_answer_to_hand_back(&[v_memory.clone(), v_text.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_a_state_that_was(&[v_text.clone(), v_memory.clone(), rt::k(K + 0 /*  */).clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_feeling_about_their_own_news(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_plan_they_took_back(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_take_back_about_someone(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_can_close(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_the_call_from_the_advice(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_asks_whether_we_followed(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_rates_reader), "is_a_rate_ask", &[v_text.clone(), v_memory.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::times::is_a_time_ask(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_an_ask_about_someone_else(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_group_size_ask(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&crate::memory::repeat::how_long_its_been(&[v_text.clone()])?) && rt::truthy(&crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_figure_the_answer_names(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_the_budget_on_the_answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_the_back_this_turn(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::store_replies::_the_same_fact_about_someone(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    let r278: Result<(), rt::Exc> = 't278: {
        if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
            return Ok(V::Bool(false));
        }
        v_line = rt::tr!('t278, crate::memory::store_replies::_bare(&[rt::tr!('t278, rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[]))]));
        if ((rt::truthy(&rt::tr!('t278, rt::method(&rt::g(n::G_POINTS_BACK_AT_IT), "search", &[v_line.clone()], &[]))) || rt::truthy(&rt::tr!('t278, rt::method(&rt::g(n::G_WORK_ON_IT), "search", &[v_line.clone()], &[])))) && !rt::truthy(&rt::tr!('t278, crate::memory::store_replies::_the_prep_day(&[v_memory.clone(), v_line.clone()])))) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::tr!('t278, self::_the_clock_in_their_line(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if !rt::tr!('t278, rt::contains(&rt::tr!('t278, rt::lower(&v_text)), rt::k(K + 87 /* when */))) {
            return Ok(rt::tr!('t278, self::_a_count_from_the_date(&[v_text.clone(), v_memory.clone()])));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t278, rt::call(&rt::g(n::G_when_answer), &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e278) = r278 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_store_readings: rt::Sig = rt::Sig { name: "_the_store_readings", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a line that only asks back a fact kept about someone else.
pub fn _their_fact_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_undeclared = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = crate::memory::store_replies::_bare(&[rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_PERSON_ADVICE_ASK), "match", &[v_low.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_CAN_THEY_HAVE), "search", &[v_low.clone()], &[])?) && rt::truthy(&crate::memory::store_replies::_a_limit_kept_for_them(&[v_low.clone(), v_memory.clone()])?))) {
        return Ok(V::Bool(false));
    }
    v_undeclared = crate::memory::store_replies::_the_person_still_in_hand(&[v_low.clone(), v_memory.clone()])?;
    if !(rt::truthy(&v_undeclared) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_FACT), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EAT_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_HAVE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAN_HAVE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CAN_THEY_HAVE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&v_undeclared) || rt::truthy(&rt::call(&rt::g(n::G__asks), &[v_low.clone()], &[])?) || rt::contains(&v_text, rt::k(K + 20 /* ? */))? || rt::truthy(&self::_asks_about_someone_else(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&v_undeclared) || rt::truthy(&rt::method(&rt::g(n::G_THEM), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::call(&rt::g(n::G__named_person), &[v_low.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 88 /* \\bmy\\s+(?: */), &rt::g(n::G__RELATION))?, rt::k(K + 89 /* )\\b(?!'s|s\\b)(?!s\\b) */))?, v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CAN_THEY_HAVE_A_FOOD), "search", &[v_low.clone()], &[])?) && !rt::truthy(&crate::memory::store_replies::_a_limit_kept_for_them(&[v_low.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_said = crate::memory::store_replies::_other_person_reply(&[v_memory.clone(), v_low.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NO_RECORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__their_fact_ask: rt::Sig = rt::Sig { name: "_their_fact_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "we've also got a cat" then "and her name is Biscuit" is one cat with a name.
///
/// A name given a second time is a correction when the line opens like one - "sorry, his name
/// is milo" after "we have a dog called max". The store kept the first name and said it back
/// ("You've got a dog called Max") while the person had already taken it back, and the same line
/// with the old name on the end ("sorry, his name is milo not max") was read as not having a dog
/// at all. Only the opener makes it a rename: "we have a dog called max / his name is milo" on
/// its own is the same dog said twice as easily as a correction.
pub fn _name_the_last_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pets = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_last = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_before = V::Undef;
    let mut v_was = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_pets = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?;
    v_named = if (rt::isa(&v_pets, &[B::list]) && rt::truthy(&v_pets) && rt::isa(&rt::index(&v_pets, &V::Int(-1))?, &[B::dict])) { rt::index(&v_pets, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_name = { let o280 = rt::method(&rt::g(n::G_extract), "pet_name_only", &[v_text.clone()], &[("lower", V::Bool(rt::truthy(&v_named)))])?; if rt::truthy(&o280) { o280 } else { crate::memory::store_replies::_name_they_answered(&[v_text.clone(), v_memory.clone()])? } };
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    if (!rt::isa(&v_pets, &[B::list]) || !rt::truthy(&v_pets)) {
        v_animal = crate::memory::store_replies::_the_animal_of_the_pick(&[v_memory.clone()])?;
        if (!rt::truthy(&v_animal) || rt::eq_str(&v_animal, "pet")) {
            return Ok(V::None);
        }
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 32 /* pets */).clone(), V::list(vec![{ let mut d281 = rt::Dict::default();
rt::dict_put(&mut d281, rt::k(K + 33 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d281, rt::k(K + 34 /* name */).clone(), v_name.clone())?;
V::dict(d281) }]), v_text.clone()], &[])?;
        return Ok(V::None);
    }
    v_last = rt::index(&v_pets, &V::Int(-1))?;
    if (rt::isa(&v_last, &[B::dict]) && !rt::truthy(&rt::get(&v_last, rt::k(K + 34 /* name */))?)) {
        let w282 = v_name.clone();
        rt::set_index(&v_last, rt::k(K + 34 /* name */), w282)?;
        v_kept = { let mut d283 = rt::Dict::default();
rt::dict_put(&mut d283, rt::k(K + 33 /* animal */).clone(), rt::method(&v_last, "get", &[rt::k(K + 33 /* animal */).clone(), rt::k(K + 81 /* pet */).clone()], &[])?)?;
rt::dict_put(&mut d283, rt::k(K + 34 /* name */).clone(), v_name.clone())?;
V::dict(d283) };
        if (rt::isa(&rt::get(&v_last, rt::k(K + 90 /* count */))?, &[B::int]) && rt::gt(&rt::index(&v_last, rt::k(K + 90 /* count */))?, &V::Int(1))?) {
            let w284 = rt::index(&v_last, rt::k(K + 90 /* count */))?;
            rt::set_index(&v_kept, rt::k(K + 90 /* count */), w284)?;
        }
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 32 /* pets */).clone(), V::list(vec![v_kept.clone()]), v_text.clone()], &[])?;
        return Ok(V::None);
    }
    if (rt::isa(&v_last, &[B::dict]) && !rt::eq(&rt::lower(&rt::str(&{ let o285 = rt::get(&v_last, rt::k(K + 34 /* name */))?; if rt::truthy(&o285) { o285 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_name)?) && (rt::truthy(&rt::method(&rt::g(n::G_CORRECTS_A_NAME), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CORRECTS_A_NAME_POSSESSIVE), "match", &[v_text.clone()], &[])?)) && !rt::truthy(&self::_names_a_pet_here(&[v_text.clone(), v_memory.clone()])?)) {
        v_before = rt::str(&{ let o286 = rt::get(&v_last, rt::k(K + 34 /* name */))?; if rt::truthy(&o286) { o286 } else { rt::k(K + 0 /*  */).clone() } });
        let w287 = v_name.clone();
        rt::set_index(&v_last, rt::k(K + 34 /* name */), w287)?;
        let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d288 = rt::Dict::default();
rt::dict_put(&mut d288, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d288, rt::k(K + 39 /* value */).clone(), { let mut d289 = rt::Dict::default();
rt::dict_put(&mut d289, rt::k(K + 33 /* animal */).clone(), rt::get(&v_last, rt::k(K + 33 /* animal */))?)?;
rt::dict_put(&mut d289, rt::k(K + 34 /* name */).clone(), v_name.clone())?;
V::dict(d289) })?;
rt::dict_put(&mut d288, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o290 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o290) { o290 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d288, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d288) }], &[])?;
        if (rt::truthy(&v_before) && !rt::eq(&rt::lower(&v_before)?, &rt::lower(&v_name)?)) {
            v_was = V::list({ let mut l291: Vec<V> = Vec::new();
            for x292 in rt::iter(&{ let o293 = rt::get(&v_last, rt::k(K + 92 /* was */))?; if rt::truthy(&o293) { o293 } else { V::list(vec![]) } })? {
            let v_old = x292;
            if !!rt::eq(&rt::lower(&rt::str(&v_old))?, &rt::lower(&v_name)?) { continue; }
            l291.push(rt::str(&v_old));
            }
l291 });
            let w294 = rt::add(&v_was, &V::list(vec![v_before.clone()]))?;
            rt::set_index(&v_last, rt::k(K + 92 /* was */), w294)?;
        }
        if rt::truthy(&v_before) {
            let w298 = { let mut d295 = rt::Dict::default();
rt::dict_put(&mut d295, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d295, rt::k(K + 39 /* value */).clone(), v_name.clone())?;
rt::dict_put(&mut d295, rt::k(K + 33 /* animal */).clone(), { let o296 = rt::get(&v_last, rt::k(K + 33 /* animal */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 81 /* pet */).clone() } })?;
rt::dict_put(&mut d295, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o297 = v_text.clone(); if rt::truthy(&o297) { o297 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d295) };
            rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w298)?;
        }
    }
    Ok(V::None)
}
static SIG__name_the_last_pet: rt::Sig = rt::Sig { name: "_name_the_last_pet", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The animals of the store's pets the line names: "no the cat is called tom" names the cat.
pub fn _the_animals_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_here = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o299 = v_text.clone(); if rt::truthy(&o299) { o299 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_here = rt::b(B::set, &[], &[])?;
    'l302: for x300 in rt::iter(&{ let o301 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o301) { o301 } else { rt::k(K + 23).clone() } })? {
        v_pet = x300;
        if (!rt::isa(&v_pet, &[B::dict]) || !rt::truthy(&rt::get(&v_pet, rt::k(K + 33 /* animal */))?)) {
            continue 'l302;
        }
        v_animal = rt::lower(&rt::str(&rt::index(&v_pet, rt::k(K + 33 /* animal */))?))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[v_animal.clone()], &[])?)?, rt::k(K + 93 /* s?\\b */))?, v_low.clone()], &[])?) {
            let _ = rt::method(&v_here, "add", &[v_animal.clone()], &[])?;
        }
    }
    return Ok(v_here.clone());
}
static SIG__the_animals_named: rt::Sig = rt::Sig { name: "_the_animals_named", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The name the store had for this animal before the line that named it again.
pub fn _the_name_it_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    let mut v_name = V::Undef;
    'l305: for x303 in rt::iter(&rt::b(B::reversed, &[{ let o304 = crate::memory::log(&[v_memory.clone()])?; if rt::truthy(&o304) { o304 } else { rt::k(K + 23).clone() } }], &[])?)? {
        v_entry = x303;
        v_value = if rt::isa(&v_entry, &[B::dict]) { rt::get(&v_entry, rt::k(K + 39 /* value */))? } else { V::None };
        if !rt::isa(&v_value, &[B::dict]) {
            continue 'l305;
        }
        if !rt::eq(&rt::lower(&rt::str(&{ let o306 = rt::get(&v_value, rt::k(K + 33 /* animal */))?; if rt::truthy(&o306) { o306 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_animal) {
            continue 'l305;
        }
        v_name = rt::str(&{ let o307 = rt::get(&v_value, rt::k(K + 34 /* name */))?; if rt::truthy(&o307) { o307 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&v_name) && !rt::eq(&rt::lower(&v_name)?, &rt::lower(&rt::str(&{ let o308 = v_said.clone(); if rt::truthy(&o308) { o308 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_name_it_had: rt::Sig = rt::Sig { name: "_the_name_it_had", params: &["animal", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the line names an animal the store keeps a pet of ("the cat", "the dogs").
pub fn _names_a_pet_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_pet = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o309 = v_text.clone(); if rt::truthy(&o309) { o309 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    'l312: for x310 in rt::iter(&{ let o311 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 23).clone() } })? {
        v_pet = x310;
        if (!rt::isa(&v_pet, &[B::dict]) || !rt::truthy(&rt::get(&v_pet, rt::k(K + 33 /* animal */))?)) {
            continue 'l312;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::str(&rt::index(&v_pet, rt::k(K + 33 /* animal */))?))?], &[])?)?, rt::k(K + 93 /* s?\\b */))?, v_low.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_pet_here: rt::Sig = rt::Sig { name: "_names_a_pet_here", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The age a reader's own regex caught, as a number, whether it was digits or a word.
pub fn _the_figure_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o313 = rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?; if rt::truthy(&o313) { o313 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_value = crate::memory::store_replies::_a_number(&[rt::method(&rt::getattr(&rt::g(n::G_extract), "FIGURE_WORDS")?, "get", &[v_said.clone(), v_said.clone()], &[])?])?;
    return Ok(if rt::isa(&v_value, &[B::int]) { v_value.clone() } else { V::None });
}
static SIG__the_figure_said: rt::Sig = rt::Sig { name: "_the_figure_said", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The line with the lead-ins people open a short sentence with taken off.
pub fn _without_a_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v__ = V::Undef;
    let mut v_shorter = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o314 = v_text.clone(); if rt::truthy(&o314) { o314 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l316: for x315 in rt::iter(&rt::b(B::range, &[V::Int(4)], &[])?)? {
        v__ = x315;
        v_shorter = rt::method(&rt::g(n::G_PET_LEAD_IN), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[("count", V::Int(1))])?;
        if rt::eq(&v_shorter, &v_said) {
            break 'l316;
        }
        v_said = rt::strip(&v_shorter)?;
    }
    return Ok(v_said.clone());
}
static SIG__without_a_lead_in: rt::Sig = rt::Sig { name: "_without_a_lead_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Store an age on one animal, or None when it already says exactly that.
pub fn _put_a_pets_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_age = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_text = a[3].clone();
    if (rt::eq(&rt::get(&v_pet, rt::k(K + 52 /* age */))?, &v_age) && rt::eq(&rt::str(&{ let o317 = rt::get(&v_pet, rt::k(K + 94 /* unit */))?; if rt::truthy(&o317) { o317 } else { rt::k(K + 0 /*  */).clone() } }), &v_unit)) {
        return Ok(V::None);
    }
    let w318 = v_age.clone();
    rt::set_index(&v_pet, rt::k(K + 52 /* age */), w318)?;
    let _ = rt::method(&v_pet, "pop", &[rt::k(K + 94 /* unit */).clone(), V::None], &[])?;
    if rt::truthy(&v_unit) {
        let w319 = v_unit.clone();
        rt::set_index(&v_pet, rt::k(K + 94 /* unit */), w319)?;
    }
    return Ok({ let mut d320 = rt::Dict::default();
rt::dict_put(&mut d320, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d320, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_pet.clone()], &[])?)?;
rt::dict_put(&mut d320, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d320) });
}
static SIG__put_a_pets_age: rt::Sig = rt::Sig { name: "_put_a_pets_age", params: &["pet", "age", "unit", "text"], positional: 4, vararg: false, kwarg: false };

/// "my dog is called fred" then "fred is 5" is an age for the dog, not a fact about nobody.
///
/// The line names no animal at all, only the name the store has for one, so the store is what
/// says whose age it is. Without this the 5 went nowhere and "how old is fred" had no answer.
pub fn _age_the_named_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_pet = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_low = rt::lower(&self::_without_a_lead_in(&[v_text.clone()])?)?;
    v_match = rt::method(&rt::g(n::G_PET_NAME_AGE), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = self::_the_figure_said(&[v_match.clone()])?;
    if !{ let c321_0 = V::Int(0); let c321_1 = v_age.clone(); rt::lt(&c321_0, &c321_1)? && { let c321_2 = V::Int(30); rt::le(&c321_1, &c321_2)? } } {
        return Ok(V::None);
    }
    v_unit = if rt::truthy(&rt::method(&rt::lower(&rt::str(&{ let o322 = rt::method(&v_match, "group", &[rt::k(K + 94 /* unit */).clone()], &[])?; if rt::truthy(&o322) { o322 } else { rt::k(K + 0 /*  */).clone() } }))?, "startswith", &[rt::k(K + 95 /* month */).clone()], &[])?) { rt::k(K + 56 /* months */).clone() } else { rt::k(K + 0 /*  */).clone() };
    v_said = if rt::truthy(&rt::strip(&v_low)?) { rt::method(&rt::index(&rt::split(&rt::strip(&v_low)?)?, &V::Int(0))?, "strip", &[rt::k(K + 96 /* .,!? */).clone()], &[])? } else { rt::k(K + 0 /*  */).clone() };
    v_pets = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?;
    if !rt::isa(&v_pets, &[B::list]) {
        return Ok(V::None);
    }
    'l324: for x323 in rt::iter(&rt::b(B::reversed, &[v_pets.clone()], &[])?)? {
        v_pet = x323;
        if (!rt::isa(&v_pet, &[B::dict]) || !rt::eq(&rt::lower(&rt::str(&{ let o325 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o325) { o325 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said)) {
            continue 'l324;
        }
        return Ok(self::_put_a_pets_age(&[v_pet.clone(), v_age.clone(), v_unit.clone(), v_text.clone()])?);
    }
    return Ok(V::None);
}
static SIG__age_the_named_pet: rt::Sig = rt::Sig { name: "_age_the_named_pet", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "my dog is 5" then "sorry he is 6": the correction goes on the animal it corrects.
///
/// The line names no animal - it names a pronoun and a figure - and the store already has one
/// age for the animal the chat is on, so that is the age the figure replaces. Read the same way
/// a person's corrected age is read (`_fix_a_persons_age`): only a short line, only with a
/// correction word in it, and only when there is an age stored to replace, because a
/// correction replaces a fact rather than being the first one said.
///
/// Without this the store kept the old figure and the bot said it as fact: "my dog is 5" /
/// "sorry he is 6" / "how old is my dog" answered "Your dog is 5." after the person had said 6.
pub fn _fix_a_pets_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_who = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_aged = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o326 = v_text.clone(); if rt::truthy(&o326) { o326 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_low = self::_without_a_lead_in(&[v_said.clone()])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_PET_AGE_FIX_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PET_WORD), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_AGE_FIX), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = self::_the_figure_said(&[v_match.clone()])?;
    if !{ let c327_0 = V::Int(0); let c327_1 = v_age.clone(); rt::lt(&c327_0, &c327_1)? && { let c327_2 = V::Int(30); rt::le(&c327_1, &c327_2)? } } {
        return Ok(V::None);
    }
    v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_low.clone(), v_memory.clone()], &[])?;
    if (rt::truthy(&v_who) && { let mut r328 = false;
    'g328: for x329 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
    let v_known = x329;
    if (rt::eq(&rt::str(&{ let o330 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o330) { o330 } else { rt::k(K + 0 /*  */).clone() } }), &v_who) && rt::contains(&v_known, rt::k(K + 52 /* age */))?) { r328 = true; break 'g328; }
    }
r328 }) {
        return Ok(V::None);
    }
    v_unit = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 97 /* \\bmonths?\\b */).clone(), v_low.clone()], &[])?) { rt::k(K + 56 /* months */).clone() } else { rt::k(K + 0 /*  */).clone() };
    v_aged = V::list({ let mut l331: Vec<V> = Vec::new();
    for x332 in rt::iter(&{ let o333 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o333) { o333 } else { V::list(vec![]) } })? {
    let v_pet = x332;
    if !(rt::isa(&v_pet, &[B::dict]) && !rt::is_none(&rt::get(&v_pet, rt::k(K + 52 /* age */))?)) { continue; }
    l331.push(v_pet.clone());
    }
l331 });
    if !rt::eq(&V::int(rt::len(&v_aged)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(self::_put_a_pets_age(&[rt::index(&v_aged, &V::Int(0))?, v_age.clone(), v_unit.clone(), v_text.clone()])?);
}
static SIG__fix_a_pets_age: rt::Sig = rt::Sig { name: "_fix_a_pets_age", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "i have a greyhound called sid" then "hes 6": the figure is that animal's age.
///
/// `_age_they_answered` reads a bare figure only when the bot asked for one, so a figure the
/// person volunteers ("hes 6", "shes 12 now") went nowhere and "how old is sid" answered that
/// they had never said. It is only read when the line before it named an animal or the one the
/// store knows by name, and when the chat holds one animal - with two, "hes 6" says nothing
/// about which one.
pub fn _age_said_of_the_only_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_called = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_unit = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o334 = v_text.clone(); if rt::truthy(&o334) { o334 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(5))?) {
        return Ok(V::None);
    }
    v_previous = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o335 = rt::call(&rt::g(n::G_last_user), &[v_memory.clone()], &[])?; if rt::truthy(&o335) { o335 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_pets = V::list({ let mut l336: Vec<V> = Vec::new();
    for x337 in rt::iter(&{ let o338 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o338) { o338 } else { V::list(vec![]) } })? {
    let v_pet = x337;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l336.push(v_pet.clone());
    }
l336 });
    if rt::eq(&V::int(rt::len(&v_pets)?), &V::Int(1)) {
        v_pet = rt::index(&v_pets, &V::Int(0))?;
    } else {
        v_named = V::list({ let mut l339: Vec<V> = Vec::new();
        for x340 in rt::iter(&v_pets)? {
        let v_one = x340;
        if !(rt::gt(&V::int(rt::len(&rt::strip(&rt::str(&{ let o341 = rt::get(&v_one, rt::k(K + 34 /* name */))?; if rt::truthy(&o341) { o341 } else { rt::k(K + 0 /*  */).clone() } }))?)?), &V::Int(2))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::strip(&rt::str(&rt::index(&v_one, rt::k(K + 34 /* name */))?))?)?], &[])?)?, rt::k(K + 80 /* \\b */))?, v_previous.clone()], &[])?)) { continue; }
        l339.push(v_one.clone());
        }
l339 });
        if !rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
            return Ok(V::None);
        }
        v_pet = rt::index(&v_named, &V::Int(0))?;
    }
    if rt::gt(&rt::b(B::int, &[{ let o342 = rt::get(&v_pet, rt::k(K + 90 /* count */))?; if rt::truthy(&o342) { o342 } else { V::Int(1) } }], &[])?, &V::Int(1))? {
        return Ok(V::None);
    }
    v_name = rt::lower(&rt::strip(&rt::str(&{ let o343 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_called = V::list({ let mut l344: Vec<V> = Vec::new();
    for x345 in rt::iter(rt::k(K + 98))? {
    let v_word = x345;
    l344.push(rt::lower(&rt::strip(&rt::str(&{ let o346 = rt::get(&v_pet, &v_word)?; if rt::truthy(&o346) { o346 } else { rt::k(K + 0 /*  */).clone() } }))?)?);
    }
l344 });
    if !(rt::truthy(&rt::method(&rt::g(n::G__PET_WORD), "search", &[v_previous.clone()], &[])?) || (rt::gt(&V::int(rt::len(&v_name)?), &V::Int(2))? && rt::contains(&v_previous, &v_name)?) || { let mut r347 = false;
    'g347: for x348 in rt::iter(&v_called)? {
    let v_word = x348;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::contains(&v_previous, &v_word)?) { r347 = true; break 'g347; }
    }
r347 }) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 99 /* \\b(?:he|she|it|they)(?:'s|s|\\s+is|\\s+are)?\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_PET_AGE_ANSWER), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = self::_the_figure_said(&[v_match.clone()])?;
    if !{ let c349_0 = V::Int(0); let c349_1 = v_age.clone(); rt::lt(&c349_0, &c349_1)? && { let c349_2 = V::Int(30); rt::le(&c349_1, &c349_2)? } } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&rt::g(n::G__person_from_pronoun), &[v_said.clone(), v_memory.clone()], &[])?) {
        return Ok(V::None);
    }
    v_unit = rt::lower(&rt::str(&{ let o350 = rt::method(&v_match, "group", &[rt::k(K + 94 /* unit */).clone()], &[])?; if rt::truthy(&o350) { o350 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_unit = if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 95 /* month */).clone()], &[])?) { rt::k(K + 56 /* months */).clone() } else { if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 100 /* week */).clone()], &[])?) { rt::k(K + 101 /* weeks */).clone() } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(self::_put_a_pets_age(&[v_pet.clone(), v_age.clone(), v_unit.clone(), v_text.clone()])?);
}
static SIG__age_said_of_the_only_animal: rt::Sig = rt::Sig { name: "_age_said_of_the_only_animal", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bot asked how old their animal was, so the figure in this line is that animal's age:
///
///     i have a dog / You haven't told me how old your dog is. / hes 3
///
/// A bare age names nobody, so it is read only when the reply before it asked, the same way a
/// bare name is only read when the bot asked for one.
pub fn _age_they_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_names = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_pet = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 53 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_asked = rt::str(&{ let o351 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 102 /* bot */))?; if rt::truthy(&o351) { o351 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::contains(&rt::lower(&v_asked)?, rt::k(K + 103 /* how old */))? {
        return Ok(V::None);
    }
    v_pets = V::list({ let mut l352: Vec<V> = Vec::new();
    for x353 in rt::iter(&{ let o354 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o354) { o354 } else { V::list(vec![]) } })? {
    let v_pet = x353;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l352.push(v_pet.clone());
    }
l352 });
    if !rt::truthy(&v_pets) {
        return Ok(V::None);
    }
    v_names = V::list({ let mut l355: Vec<V> = Vec::new();
    for x356 in rt::iter(&v_pets)? {
    let v_pet = x356;
    l355.push(rt::lower(&rt::strip(&rt::str(&{ let o357 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o357) { o357 } else { rt::k(K + 0 /*  */).clone() } }))?)?);
    }
l355 });
    if !(rt::truthy(&rt::method(&rt::g(n::G__PET_WORD), "search", &[v_asked.clone()], &[])?) || { let mut r358 = false;
    'g358: for x359 in rt::iter(&v_names)? {
    let v_name = x359;
    if (rt::truthy(&v_name) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 80 /* \\b */))?, rt::lower(&v_asked)?], &[])?)) { r358 = true; break 'g358; }
    }
r358 }) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_PET_AGE_ANSWER), "match", &[rt::str(&{ let o360 = v_text.clone(); if rt::truthy(&o360) { o360 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = self::_the_figure_said(&[v_match.clone()])?;
    if !{ let c361_0 = V::Int(0); let c361_1 = v_age.clone(); rt::lt(&c361_0, &c361_1)? && { let c361_2 = V::Int(30); rt::le(&c361_1, &c361_2)? } } {
        return Ok(V::None);
    }
    v_unit = rt::lower(&rt::str(&{ let o362 = rt::method(&v_match, "group", &[rt::k(K + 94 /* unit */).clone()], &[])?; if rt::truthy(&o362) { o362 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_unit = if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 95 /* month */).clone()], &[])?) { rt::k(K + 56 /* months */).clone() } else { if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 100 /* week */).clone()], &[])?) { rt::k(K + 101 /* weeks */).clone() } else { rt::k(K + 0 /*  */).clone() } };
    'l364: for x363 in rt::iter(&rt::b(B::reversed, &[v_pets.clone()], &[])?)? {
        v_pet = x363;
        if (rt::eq(&rt::get(&v_pet, rt::k(K + 52 /* age */))?, &v_age) && rt::eq(&rt::str(&{ let o365 = rt::get(&v_pet, rt::k(K + 94 /* unit */))?; if rt::truthy(&o365) { o365 } else { rt::k(K + 0 /*  */).clone() } }), &v_unit)) {
            return Ok(V::None);
        }
        let w366 = v_age.clone();
        rt::set_index(&v_pet, rt::k(K + 52 /* age */), w366)?;
        let _ = rt::method(&v_pet, "pop", &[rt::k(K + 94 /* unit */).clone(), V::None], &[])?;
        if rt::truthy(&v_unit) {
            let w367 = v_unit.clone();
            rt::set_index(&v_pet, rt::k(K + 94 /* unit */), w367)?;
        }
        let w368 = rt::b(B::dict, &[v_pet.clone()], &[])?;
        rt::set_index(&v_memory, rt::k(K + 43 /* pet_age */), w368)?;
        return Ok({ let mut d369 = rt::Dict::default();
rt::dict_put(&mut d369, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d369, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_pet.clone()], &[])?)?;
rt::dict_put(&mut d369, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d369) });
    }
    return Ok(V::None);
}
static SIG__age_they_answered: rt::Sig = rt::Sig { name: "_age_they_answered", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person's own name, given as the answer to the bot's own question:
///
///     can you remember my name / I don't know it yet - you haven't said / sam
///     can you remember my name / I don't know it yet - you haven't said / its sam
///
/// A word on its own says nothing, so it is read as a name only when the reply right before it
/// asked for one, and only when no name is on record yet ("sam" to a bot that already has the
/// name is something else). "its" in front of the word is only an introduction there.
pub fn _their_name_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_match = V::Undef;
    let mut v_last = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 53 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 34 /* name */))?) {
        return Ok(V::None);
    }
    v_asked = rt::str(&{ let o370 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 102 /* bot */))?; if rt::truthy(&o370) { o370 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::eq_str(&rt::get(&v_memory, rt::k(K + 104 /* asked_for */))?, "name") || !rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_extract), "USER_NAME_ASKED")?, "search", &[v_asked.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_answered = rt::method(&rt::g(n::G_extract), "without_the_hedges", &[v_text.clone()], &[])?;
    v_match = rt::method(&rt::getattr(&rt::g(n::G_extract), "NAME_ANSWER_ANNOUNCED")?, "match", &[v_answered.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::method(&rt::g(n::G_extract), "reads_as_a_name", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?);
    }
    v_last = rt::method(&rt::getattr(&rt::g(n::G_extract), "NAME_ANSWER_ANNOUNCED_LAST")?, "search", &[v_answered.clone()], &[])?;
    if rt::truthy(&v_last) {
        return Ok(rt::method(&rt::g(n::G_extract), "reads_as_a_name", &[rt::method(&v_last, "group", &[V::Int(1)], &[])?], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G_extract), "reads_as_a_name", &[v_answered.clone()], &[])?);
}
static SIG__their_name_answered: rt::Sig = rt::Sig { name: "_their_name_answered", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Put a corrected age on the person the pronoun points at.
///
/// "my son is 7" then "actually hes 8" leaves the store saying 7 while the bot has already said
/// "Got it - he's 8.", so the person thinks the correction landed. The line names no relation,
/// so who it is about comes from the pronoun, and the age it replaces has to be one the store
/// already has.
pub fn _fix_a_persons_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o371 = v_text.clone(); if rt::truthy(&o371) { o371 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_AGE_FIX_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_AGE_FIX), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = self::_the_figure_said(&[v_match.clone()])?;
    if !{ let c372_0 = V::Int(0); let c372_1 = v_age.clone(); rt::le(&c372_0, &c372_1)? && { let c372_2 = V::Int(120); rt::le(&c372_1, &c372_2)? } } {
        return Ok(V::None);
    }
    v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_low.clone(), v_memory.clone()], &[])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    'l374: for x373 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x373;
        if (rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) && rt::contains(&v_known, rt::k(K + 52 /* age */))?) {
            let w375 = v_age.clone();
            rt::set_index(&v_known, rt::k(K + 52 /* age */), w375)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
            let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d376 = rt::Dict::default();
rt::dict_put(&mut d376, rt::k(K + 37 /* key */).clone(), rt::k(K + 105 /* other */).clone())?;
rt::dict_put(&mut d376, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_known.clone()], &[])?)?;
rt::dict_put(&mut d376, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o377 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o377) { o377 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d376, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d376) }], &[])?;
            return Ok(v_known.clone());
        }
    }
    return Ok(V::None);
}
static SIG__fix_a_persons_age: rt::Sig = rt::Sig { name: "_fix_a_persons_age", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Move the length the store holds to the one this line gives, for the person it points at.
pub fn _fix_the_weeks_of_a_pregnancy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_said_mine = V::Undef;
    let mut v_said_theirs = V::Undef;
    let mut v_own = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o378 = v_text.clone(); if rt::truthy(&o378) { o378 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_WEEKS_FIX), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PREGNANCY_SAID_AGAIN), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_weeks = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 101 /* weeks */).clone()], &[])?], &[])?;
    if !{ let c379_0 = V::Int(1); let c379_1 = v_weeks.clone(); rt::le(&c379_0, &c379_1)? && { let c379_2 = V::Int(45); rt::le(&c379_1, &c379_2)? } } {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 106 /* \\b(?:now|today)\\b */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said_mine = rt::b(B::re_search, &[rt::k(K + 107 /* \\b(?:im|i'm|i am|i)\\b */).clone(), v_low.clone()], &[])?;
    v_said_theirs = rt::b(B::re_search, &[rt::k(K + 108 /* \\b(?:my|our|she|he|they|her|his|their|hers)\\b */).clone(), v_low.clone()], &[])?;
    v_own = { let o381 = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?; if rt::truthy(&o381) { o381 } else { V::dict(rt::Dict::default()) } };
    if (rt::truthy(&v_said_mine) && !rt::truthy(&v_said_theirs) && rt::truthy(&rt::get(&v_own, rt::k(K + 109 /* pregnant */))?)) {
        let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 101 /* weeks */).clone(), v_weeks.clone(), v_text.clone()], &[])?;
        return Ok(rt::b(B::dict, &[v_own.clone()], &[("weeks", v_weeks.clone())])?);
    }
    v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_low.clone(), v_memory.clone()], &[])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    'l383: for x382 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x382;
        if (rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) && rt::truthy(&rt::get(&v_known, rt::k(K + 109 /* pregnant */))?) && rt::contains(&v_known, rt::k(K + 101 /* weeks */))?) {
            let w384 = v_weeks.clone();
            rt::set_index(&v_known, rt::k(K + 101 /* weeks */), w384)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
            let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d385 = rt::Dict::default();
rt::dict_put(&mut d385, rt::k(K + 37 /* key */).clone(), rt::k(K + 105 /* other */).clone())?;
rt::dict_put(&mut d385, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_known.clone()], &[])?)?;
rt::dict_put(&mut d385, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o386 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o386) { o386 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d385, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d385) }], &[])?;
            return Ok(v_known.clone());
        }
    }
    return Ok(V::None);
}
static SIG__fix_the_weeks_of_a_pregnancy: rt::Sig = rt::Sig { name: "_fix_the_weeks_of_a_pregnancy", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A pet's name put right in the sentence moves the name on the pet.
///
/// "my cat is called milo" then "no hes called max": the person correction path needs a pointer
/// to a relation and a name that is a spelling of the old one, and a pet is neither, so the store
/// kept Milo and the next ask answered Milo. The pet is the animal the line names, or else the
/// pet the turn before was about.
pub fn _fix_a_pets_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_moves = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_named = V::Undef;
    let mut v_target = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_filed = V::Undef;
    let mut v_older = V::Undef;
    let mut v_was = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_here = V::Undef;
    let mut v_key = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_kept_note = V::Undef;
    let mut v_other = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "rename")?;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o387 = v_text.clone(); if rt::truthy(&o387) { o387 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_moves = crate::memory::rename::moves(&[v_low.clone()])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_NAME_FIX_WORDS))? || !(rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_low.clone()], &[])?) || rt::truthy(&v_moves))) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_A_NAME_WITH_ITS_VERB), "search", &[v_low.clone()], &[])?;
    v_raw = rt::k(K + 0 /*  */).clone();
    if rt::truthy(&v_match) {
        v_raw = { let o388 = rt::method(&v_match, "group", &[rt::k(K + 34 /* name */).clone()], &[])?; if rt::truthy(&o388) { o388 } else { rt::k(K + 0 /*  */).clone() } };
    } else {
        if rt::truthy(&v_moves) {
            v_raw = crate::memory::rename::the_name_a_line_moved_on(&[v_low.clone(), rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?, V::Bool(rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_extract), "PETS")?, "search", &[v_low.clone()], &[])?))])?;
        }
    }
    if !rt::truthy(&v_raw) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::g(n::G_extract), "_finish", &[v_raw.clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_extract), "_not_a_name", &[v_raw.clone()], &[("strict_ly", V::Bool(false))])?)) {
        return Ok(V::None);
    }
    v_pets = V::list({ let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&{ let o391 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o391) { o391 } else { rt::k(K + 23).clone() } })? {
    let v_pet = x390;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l389.push(v_pet.clone());
    }
l389 });
    v_named = V::list({ let mut l392: Vec<V> = Vec::new();
    for x393 in rt::iter(&v_pets)? {
    let v_pet = x393;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 34 /* name */))?) { continue; }
    l392.push(v_pet.clone());
    }
l392 });
    v_target = V::None;
    if rt::truthy(&self::_names_a_pet_here(&[v_text.clone(), v_memory.clone()])?) {
        if rt::truthy(&self::_another_animal_is_named(&[v_text.clone()])?) {
            return Ok(V::None);
        }
        'l395: for x394 in rt::iter(&rt::b(B::sorted, &[self::_the_animals_named(&[v_text.clone(), v_memory.clone()])?], &[])?)? {
            v_animal = x394;
            v_kept = self::_pets_of(&[v_animal.clone(), v_pets.clone()])?;
            if !rt::truthy(&v_kept) {
                continue 'l395;
            }
            v_filed = V::list({ let mut l396: Vec<V> = Vec::new();
            for x397 in rt::iter(&v_kept)? {
            let v_pet = x397;
            if !rt::truthy(&self::_a_pet_new_this_line(&[v_pet.clone(), v_memory.clone()])?) { continue; }
            l396.push(v_pet.clone());
            }
l396 });
            v_older = V::list({ let mut l398: Vec<V> = Vec::new();
            for x399 in rt::iter(&v_kept)? {
            let v_pet = x399;
            if !!rt::truthy(&self::_a_pet_new_this_line(&[v_pet.clone(), v_memory.clone()])?) { continue; }
            l398.push(v_pet.clone());
            }
l398 });
            if rt::truthy(&v_older) {
                v_target = rt::index(&v_older, &V::Int(-1))?;
                if !rt::eq(&rt::lower(&rt::str(&{ let o400 = rt::get(&v_target, rt::k(K + 34 /* name */))?; if rt::truthy(&o400) { o400 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_said)?) {
                    let w401 = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
                    rt::set_index(&v_target, rt::k(K + 34 /* name */), w401)?;
                    let _ = rt::method(&v_target, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
                    v_was = self::_the_name_it_had(&[v_animal.clone(), v_said.clone(), v_memory.clone()])?;
                    if (rt::truthy(&v_was) && !(rt::isa(&rt::get(&v_memory, rt::k(K + 35 /* correction */))?, &[B::dict]) && rt::eq(&rt::get(&rt::index(&v_memory, rt::k(K + 35 /* correction */))?, rt::k(K + 36 /* said */))?, &v_low))) {
                        let w403 = { let mut d402 = rt::Dict::default();
rt::dict_put(&mut d402, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d402, rt::k(K + 39 /* value */).clone(), rt::index(&v_target, rt::k(K + 34 /* name */))?)?;
rt::dict_put(&mut d402, rt::k(K + 110 /* wrong */).clone(), rt::add(&rt::method(&rt::slice(&v_was, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_was, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d402, rt::k(K + 33 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d402, rt::k(K + 36 /* said */).clone(), v_low.clone())?;
rt::dict_put(&mut d402, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d402) };
                        rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w403)?;
                    }
                }
                'l405: for x404 in rt::iter(&v_filed)? {
                    v_pet = x404;
                    if (!rt::is(&v_pet, &v_target) && rt::contains(&{ let o406 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?; if rt::truthy(&o406) { o406 } else { rt::k(K + 23).clone() } }, &v_pet)?) {
                        let _ = rt::method(&rt::index(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */))?, "remove", &[v_pet.clone()], &[])?;
                    }
                }
                return Ok(V::None);
            }
            'l408: for x407 in rt::iter(&v_filed)? {
                v_pet = x407;
                let w409 = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
                rt::set_index(&v_pet, rt::k(K + 34 /* name */), w409)?;
                v_was = self::_the_name_it_had(&[v_animal.clone(), v_said.clone(), v_memory.clone()])?;
                if (rt::truthy(&v_was) && !(rt::isa(&rt::get(&v_memory, rt::k(K + 35 /* correction */))?, &[B::dict]) && rt::eq(&rt::get(&rt::index(&v_memory, rt::k(K + 35 /* correction */))?, rt::k(K + 36 /* said */))?, &v_low))) {
                    let w411 = { let mut d410 = rt::Dict::default();
rt::dict_put(&mut d410, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d410, rt::k(K + 39 /* value */).clone(), rt::index(&v_pet, rt::k(K + 34 /* name */))?)?;
rt::dict_put(&mut d410, rt::k(K + 110 /* wrong */).clone(), rt::add(&rt::method(&rt::slice(&v_was, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_was, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d410, rt::k(K + 33 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d410, rt::k(K + 36 /* said */).clone(), v_low.clone())?;
rt::dict_put(&mut d410, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d410) };
                    rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w411)?;
                }
            }
            return Ok(V::None);
        }
    }
    if rt::truthy(&self::_another_animal_is_named(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_here = V::list({ let mut l412: Vec<V> = Vec::new();
    for x413 in rt::iter(&v_pets)? {
    let v_pet = x413;
    if !(rt::truthy(&rt::get(&v_pet, rt::k(K + 33 /* animal */))?) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::str(&rt::index(&v_pet, rt::k(K + 33 /* animal */))?))?], &[])?)?, rt::k(K + 93 /* s?\\b */))?, v_low.clone()], &[])?)) { continue; }
    l412.push(v_pet.clone());
    }
l412 });
    v_here = V::list({ let mut l414: Vec<V> = Vec::new();
    for x415 in rt::iter(&v_here)? {
    let v_pet = x415;
    if !!rt::eq(&rt::lower(&rt::str(&{ let o416 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o416) { o416 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_said)?) { continue; }
    l414.push(v_pet.clone());
    }
l414 });
    if rt::eq(&V::int(rt::len(&v_here)?), &V::Int(1)) {
        v_target = rt::index(&v_here, &V::Int(0))?;
    } else {
        'l418: for x417 in rt::iter(rt::k(K + 111))? {
            v_key = x417;
            v_found = V::list({ let mut l419: Vec<V> = Vec::new();
            for x420 in rt::iter(&v_named)? {
            let v_pet = x420;
            if !rt::truthy(&self::_the_turn_before_said(&[rt::get(&v_pet, &v_key)?, v_memory.clone()])?) { continue; }
            l419.push(v_pet.clone());
            }
l419 });
            if rt::truthy(&v_found) {
                v_target = rt::index(&v_found, &V::Int(-1))?;
                break 'l418;
            }
        }
    }
    if rt::is_none(&v_target) {
        return Ok(V::None);
    }
    v_before = rt::str(&{ let o421 = rt::get(&v_target, rt::k(K + 34 /* name */))?; if rt::truthy(&o421) { o421 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::eq(&rt::lower(&v_before)?, &rt::lower(&v_said)?) {
        return Ok(V::None);
    }
    let w422 = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    rt::set_index(&v_target, rt::k(K + 34 /* name */), w422)?;
    let _ = rt::method(&v_target, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
    v_kept_note = rt::get(&v_memory, rt::k(K + 35 /* correction */))?;
    if !(rt::isa(&v_kept_note, &[B::dict]) && rt::eq(&rt::get(&v_kept_note, rt::k(K + 36 /* said */))?, &v_low)) {
        let w425 = { let mut d423 = rt::Dict::default();
rt::dict_put(&mut d423, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d423, rt::k(K + 39 /* value */).clone(), rt::index(&v_target, rt::k(K + 34 /* name */))?)?;
rt::dict_put(&mut d423, rt::k(K + 110 /* wrong */).clone(), rt::add(&rt::method(&rt::slice(&v_before, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_before, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d423, rt::k(K + 33 /* animal */).clone(), rt::str(&{ let o424 = rt::get(&v_target, rt::k(K + 33 /* animal */))?; if rt::truthy(&o424) { o424 } else { rt::k(K + 81 /* pet */).clone() } }))?;
rt::dict_put(&mut d423, rt::k(K + 36 /* said */).clone(), v_low.clone())?;
rt::dict_put(&mut d423, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d423) };
        rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w425)?;
    }
    v_animal = rt::lower(&rt::str(&{ let o426 = rt::get(&v_target, rt::k(K + 33 /* animal */))?; if rt::truthy(&o426) { o426 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l428: for x427 in rt::iter(&rt::b(B::list, &[v_pets.clone()], &[])?)? {
        v_other = x427;
        if rt::is(&v_other, &v_target) {
            continue 'l428;
        }
        if (rt::eq(&rt::lower(&rt::str(&{ let o429 = rt::get(&v_other, rt::k(K + 33 /* animal */))?; if rt::truthy(&o429) { o429 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_animal) && rt::eq(&rt::lower(&rt::str(&{ let o430 = rt::get(&v_other, rt::k(K + 34 /* name */))?; if rt::truthy(&o430) { o430 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_said)?)) {
            let _ = rt::method(&v_pets, "remove", &[v_other.clone()], &[])?;
        }
    }
    let w431 = v_pets.clone();
    rt::set_index(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 32 /* pets */), w431)?;
    let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d432 = rt::Dict::default();
rt::dict_put(&mut d432, rt::k(K + 37 /* key */).clone(), rt::k(K + 81 /* pet */).clone())?;
rt::dict_put(&mut d432, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_target.clone()], &[])?)?;
rt::dict_put(&mut d432, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o433 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o433) { o433 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d432, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d432) }], &[])?;
    return Ok(v_target.clone());
}
static SIG__fix_a_pets_name: rt::Sig = rt::Sig { name: "_fix_a_pets_name", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pets of one animal in the store's list, in the order the store keeps them.
pub fn _pets_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_pets = a[1].clone();
    return Ok(V::list({ let mut l434: Vec<V> = Vec::new();
    for x435 in rt::iter(&v_pets)? {
    let v_pet = x435;
    if !(rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o436 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o436) { o436 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &v_animal)) { continue; }
    l434.push(v_pet.clone());
    }
l434 }));
}
static SIG__pets_of: rt::Sig = rt::Sig { name: "_pets_of", params: &["animal", "pets"], positional: 2, vararg: false, kwarg: false };

/// Whether this pet entry was filed by the line being read.
///
/// The store before the line was read is carried in the memory for the length of the turn
/// (`_pets_before`), so an entry that was not there before is the line's own: it is the name
/// the line said, filed beside the pets it was filed with, and not a pet of its own.
pub fn _a_pet_new_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 21 /* _pets_before */))? } else { V::None };
    if (!rt::isa(&v_held, &[B::set]) || !rt::isa(&v_pet, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&v_held, &V::tuple(vec![rt::lower(&rt::strip(&rt::str(&{ let o437 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o437) { o437 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::lower(&rt::strip(&rt::str(&{ let o438 = rt::get(&v_pet, rt::k(K + 34 /* name */))?; if rt::truthy(&o438) { o438 } else { rt::k(K + 0 /*  */).clone() } }))?)?]))?));
}
static SIG__a_pet_new_this_line: rt::Sig = rt::Sig { name: "_a_pet_new_this_line", params: &["pet", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line says the name belongs to another animal, not the one on record.
pub fn _another_animal_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ANOTHER_ANIMAL), "search", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o439 = v_text.clone(); if rt::truthy(&o439) { o439 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG__another_animal_is_named: rt::Sig = rt::Sig { name: "_another_animal_is_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the store holds more than one pet of this animal.
///
/// When it does, a name filed against that animal was filed beside the pet already there. A
/// rename leaves one entry (the rename drops the echo the same line filed), so two entries of
/// the animal said with the new name is the store keeping both, not one name put right.
pub fn _two_of_the_animal_are_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pets = a[0].clone();
    let mut v_animal = a[1].clone();
    let mut v_kept = V::Undef;
    v_kept = V::list({ let mut l440: Vec<V> = Vec::new();
    for x441 in rt::iter(&v_pets)? {
    let v_pet = x441;
    if !(rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::lower(&rt::str(&{ let o442 = rt::get(&v_pet, rt::k(K + 33 /* animal */))?; if rt::truthy(&o442) { o442 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_animal)) { continue; }
    l440.push(v_pet.clone());
    }
l440 });
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))?));
}
static SIG__two_of_the_animal_are_kept: rt::Sig = rt::Sig { name: "_two_of_the_animal_are_kept", params: &["pets", "animal"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one said this word about the pet in question.
pub fn _the_turn_before_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 53 /* turns */))?;
    if (!rt::truthy(&v_word) || !rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = 'n443: {     for x444 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
    let v_turn = x444;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    break 'n443 v_turn.clone();
    }
V::None };
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o445 = rt::get(&{ let o447 = v_last.clone(); if rt::truthy(&o447) { o447 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* user */))?; if rt::truthy(&o445) { o445 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::str(&v_word))?], &[])?)?, rt::k(K + 93 /* s?\\b */))?, v_said.clone()], &[])?)));
}
static SIG__the_turn_before_said: rt::Sig = rt::Sig { name: "_the_turn_before_said", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// A correction that names only the make goes on the last thing the store was told about.
///
/// "my car is a ford fiesta" and then "sorry, its a focus" is one car with its make put right,
/// and a store that keeps the fiesta answers the next ask with a car they have just corrected.
pub fn _fix_the_make_of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_held = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_name = V::Undef;
    let mut v_last_said = V::Undef;
    let mut v_entry = V::Undef;
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o448 = v_text.clone(); if rt::truthy(&o448) { o448 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_CORRECTS_A_MAKE), "search", &[rt::lower(&v_line)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_held = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 59 /* owns */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&v_held)) {
        return Ok(V::None);
    }
    v_fits = V::dict(rt::Dict::default());
    'l451: for x450 in rt::iter(&v_held)? {
        v_thing = x450;
        v_name = rt::method(&rt::g(n::G_extract), "_the_model", &[rt::method(&v_match, "group", &[rt::k(K + 39 /* value */).clone()], &[])?, v_thing.clone()], &[])?;
        if rt::truthy(&v_name) {
            let w452 = v_name.clone();
            rt::set_index(&v_fits, &v_thing, w452)?;
        }
    }
    if !rt::truthy(&v_fits) {
        return Ok(V::None);
    }
    v_last_said = V::list(vec![]);
    'l454: for x453 in rt::iter(&crate::memory::log(&[v_memory.clone()])?)? {
        v_entry = x453;
        if rt::eq_str(&rt::get(&v_entry, rt::k(K + 37 /* key */))?, "owns") {
            let _ = rt::method(&v_last_said, "extend", &[{ let o456 = rt::get(&v_entry, rt::k(K + 39 /* value */))?; if rt::truthy(&o456) { o456 } else { V::dict(rt::Dict::default()) } }], &[])?;
        }
    }
    v_thing = 'n457: {     for x458 in rt::iter(&rt::b(B::reversed, &[v_last_said.clone()], &[])?)? {
    let v_one = x458;
    if !rt::contains(&v_fits, &v_one)? { continue; }
    break 'n457 v_one.clone();
    }
rt::b(B::next, &[rt::b(B::iter, &[v_fits.clone()], &[])?, rt::k(K + 0 /*  */).clone()], &[])? };
    v_name = rt::method(&v_fits, "get", &[v_thing.clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (!rt::truthy(&v_name) || rt::eq(&v_name, &rt::get(&v_held, &v_thing)?)) {
        return Ok(V::None);
    }
    let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 59 /* owns */).clone(), { let mut d459 = rt::Dict::default();
rt::dict_put(&mut d459, v_thing.clone(), v_name.clone())?;
V::dict(d459) }, v_text.clone()], &[])?;
    Ok(V::None)
}
static SIG__fix_the_make_of_a_thing: rt::Sig = rt::Sig { name: "_fix_the_make_of_a_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Put a corrected name on the person the pronoun points at.
///
/// "my sister is called meg" then "actually she's called maggie" left the store saying Meg, so
/// the ask after it answered with the name the person had just put right. The line names no
/// relation, so who it is about comes from the pronoun, and the name it replaces has to be one
/// the store already has: a correction replaces a fact, it is not the first one said.
pub fn _fix_a_persons_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_about = V::Undef;
    let mut v_who = V::Undef;
    let mut v_named = V::Undef;
    let mut v_known = V::Undef;
    let mut v_before = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o460 = v_text.clone(); if rt::truthy(&o460) { o460 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_NAME_FIX_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_NAME_FIX), "search", &[v_low.clone()], &[])?;
    v_bare = V::None;
    if !rt::truthy(&v_match) {
        v_bare = rt::method(&rt::g(n::G_A_NAME_AFTER_A_PRONOUN), "search", &[v_low.clone()], &[])?;
        if !rt::truthy(&v_bare) {
            return Ok(V::None);
        }
        v_word = rt::method(&rt::method(&v_bare, "group", &[rt::k(K + 34 /* name */).clone()], &[])?, "strip", &[rt::k(K + 112 /* '’ */).clone()], &[])?;
        if (rt::contains(&rt::getattr(&rt::g(n::G_extract), "COMMON_WORDS")?, &v_word)? || rt::contains(&rt::getattr(&rt::g(n::G_extract), "JOB_WORDS")?, &v_word)? || rt::contains(&rt::getattr(&rt::g(n::G_extract), "KIN")?, &v_word)? || rt::truthy(&rt::method(&rt::g(n::G_extract), "_not_a_name", &[v_word.clone()], &[("strict_ly", V::Bool(false))])?)) {
            return Ok(V::None);
        }
        v_match = v_bare.clone();
    }
    v_said = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 34 /* name */).clone()], &[])?, "strip", &[rt::k(K + 112 /* '’ */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&rt::g(n::G_NAME_NOT_A_NAME), &v_said)? || rt::truthy(&rt::method(&rt::g(n::G_extract), "_not_a_name", &[v_said.clone()], &[("strict_ly", V::Bool(false))])?)) {
        return Ok(V::None);
    }
    v_name = rt::method(&rt::g(n::G_extract), "_tidy", &[{ let o461 = rt::method(&rt::g(n::G_extract), "_finish", &[v_said.clone()], &[])?; if rt::truthy(&o461) { o461 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    v_about = rt::b(B::re_sub, &[rt::k(K + 113 /* \\bhis\\b(\\s+name) */).clone(), rt::k(K + 114 /* he\\1 */).clone(), v_low.clone()], &[])?;
    v_about = rt::b(B::re_sub, &[rt::k(K + 115 /* \\bher\\b(\\s+name) */).clone(), rt::k(K + 116 /* she\\1 */).clone(), v_about.clone()], &[])?;
    v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_about.clone(), v_memory.clone()], &[])?;
    if (!rt::truthy(&v_who) && rt::truthy(&v_bare)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_who) {
        v_named = V::list({ let mut l462: Vec<V> = Vec::new();
        for x463 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        let v_entry = x463;
        if !rt::truthy(&rt::get(&v_entry, rt::k(K + 34 /* name */))?) { continue; }
        l462.push(v_entry.clone());
        }
l462 });
        if !rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
            return Ok(V::None);
        }
        v_who = rt::str(&{ let o464 = rt::get(&rt::index(&v_named, &V::Int(0))?, rt::k(K + 8 /* who */))?; if rt::truthy(&o464) { o464 } else { rt::k(K + 0 /*  */).clone() } });
    }
    'l466: for x465 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x465;
        if (rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) && rt::truthy(&rt::get(&v_known, rt::k(K + 34 /* name */))?)) {
            v_before = rt::str(&{ let o467 = rt::get(&v_known, rt::k(K + 34 /* name */))?; if rt::truthy(&o467) { o467 } else { rt::k(K + 0 /*  */).clone() } });
            if (rt::truthy(&v_bare) && rt::eq(&rt::lower(&v_before)?, &rt::lower(&rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?)?)) {
                return Ok(V::None);
            }
            let w468 = rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?;
            rt::set_index(&v_known, rt::k(K + 34 /* name */), w468)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
            let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d469 = rt::Dict::default();
rt::dict_put(&mut d469, rt::k(K + 37 /* key */).clone(), rt::k(K + 105 /* other */).clone())?;
rt::dict_put(&mut d469, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_known.clone()], &[])?)?;
rt::dict_put(&mut d469, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o470 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o470) { o470 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d469, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d469) }], &[])?;
            return Ok({ let mut d471 = rt::Dict::default();
rt::dict_put(&mut d471, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d471, rt::k(K + 34 /* name */).clone(), rt::str(&rt::index(&v_known, rt::k(K + 34 /* name */))?))?;
rt::dict_put(&mut d471, rt::k(K + 57 /* from */).clone(), v_before.clone())?;
V::dict(d471) });
        }
    }
    return Ok(V::None);
}
static SIG__fix_a_persons_name: rt::Sig = rt::Sig { name: "_fix_a_persons_name", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Put a name given with a pronoun on the person the store already holds.
///
/// "my son is called jack" then "hes called jake" left the store saying Jack while the reply said
/// "He's called jake, good to know": the person is told it landed and it did not, so the next
/// "what is my son called" answers with the name they have just given. Who it is about comes from
/// the pronoun.
///
/// A name the store already holds is replaced. A person it holds and never named gets the name as
/// their first one - "im taking my daughter to london" then "her name is maggie" - because the
/// reply already promises to remember it, and only when exactly one unnamed person fits the
/// pronoun.
///
/// A bare name after the word that opens a correction ("no, jake") is not this reader's: that is
/// a correction of a name said wrong, and `_correct_a_persons_name` owns it.
pub fn _the_name_they_gave_to_the_person_they_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_name = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_unnamed = V::Undef;
    let mut v_kept = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o472 = v_text.clone(); if rt::truthy(&o472) { o472 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_NAME_GIVEN_WORDS))? || rt::contains(&v_low, rt::k(K + 20 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_NAME_GIVEN), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_raw = rt::str(&{ let o474 = rt::method(&v_match, "group", &[rt::k(K + 34 /* name */).clone()], &[])?; if rt::truthy(&o474) { o474 } else { { let o473 = rt::method(&v_match, "group", &[rt::k(K + 117 /* name2 */).clone()], &[])?; if rt::truthy(&o473) { o473 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_name = rt::method(&v_raw, "strip", &[rt::k(K + 118 /*  .,! */).clone()], &[])?;
    if (!rt::truthy(&v_name) || !rt::truthy(&rt::method(&rt::g(n::G_extract), "_may_be_a_name", &[v_name.clone()], &[])?) || rt::contains(&rt::g(n::G_NOT_A_NAME_AFTER_CALLED), &rt::lower(&v_name)?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::slice(&v_low, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 19 /*  .,!;: */).clone()], &[])?) {
        return Ok(V::None);
    }
    v_who = rt::call(&rt::g(n::G__person_from_pronoun), &[v_low.clone(), v_memory.clone()], &[])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    'l476: for x475 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x475;
        if (!rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) || !rt::truthy(&rt::get(&v_known, rt::k(K + 34 /* name */))?)) {
            continue 'l476;
        }
        if rt::eq(&rt::lower(&rt::str(&rt::get(&v_known, rt::k(K + 34 /* name */))?))?, &v_name) {
            return Ok(V::None);
        }
        let w477 = rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?;
        rt::set_index(&v_known, rt::k(K + 34 /* name */), w477)?;
        let _ = rt::method(&v_known, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
        let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d478 = rt::Dict::default();
rt::dict_put(&mut d478, rt::k(K + 37 /* key */).clone(), rt::k(K + 105 /* other */).clone())?;
rt::dict_put(&mut d478, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_known.clone()], &[])?)?;
rt::dict_put(&mut d478, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o479 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o479) { o479 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d478, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d478) }], &[])?;
        return Ok(v_known.clone());
    }
    if rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_extract), "PETS")?, "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 119 /* \\b(?:she|her)\\b */).clone(), v_low.clone()], &[])?) {
        v_fits = rt::getattr(&rt::g(n::G_extract), "SHE")?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 120 /* \\b(?:he|his)\\b */).clone(), v_low.clone()], &[])?) {
            v_fits = rt::getattr(&rt::g(n::G_extract), "HE")?;
        } else {
            v_fits = V::None;
        }
    }
    v_unnamed = V::list({ let mut l480: Vec<V> = Vec::new();
    for x481 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
    let v_one = x481;
    if !(rt::truthy(&rt::get(&v_one, rt::k(K + 8 /* who */))?) && !rt::truthy(&rt::get(&v_one, rt::k(K + 34 /* name */))?)) { continue; }
    l480.push(rt::str(&rt::get(&v_one, rt::k(K + 8 /* who */))?));
    }
l480 });
    v_kept = V::set({ let mut t482 = rt::Set::default();
    for x483 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
    let v_one = x483;
    let y482 = rt::str(&{ let o484 = rt::get(&v_one, rt::k(K + 8 /* who */))?; if rt::truthy(&o484) { o484 } else { rt::k(K + 0 /*  */).clone() } });
    rt::set_put(&mut t482, y482)?;
    }
t482 });
    let z485 = V::list({ let mut l486: Vec<V> = Vec::new();
    for x487 in rt::iter(&{ let o488 = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 49 /* people */))?; if rt::truthy(&o488) { o488 } else { rt::k(K + 23).clone() } })? {
    let v_word = x487;
    if !(rt::isa(&v_word, &[B::str]) && !rt::contains(&v_kept, &rt::lower(&rt::str(&v_word))?)?) { continue; }
    l486.push(rt::lower(&rt::str(&v_word))?);
    }
l486 });
    rt::iadd(&mut v_unnamed, &z485)?;
    v_unnamed = V::list({ let mut l489: Vec<V> = Vec::new();
    for x490 in rt::iter(&rt::b(B::dict_fromkeys, &[v_unnamed.clone()], &[])?)? {
    let v_word = x490;
    if !(!rt::truthy(&v_fits) || rt::truthy(&crate::memory::relations::_pronoun_fits(&[v_word.clone(), v_fits.clone()])?)) { continue; }
    l489.push(v_word.clone());
    }
l489 });
    if !rt::eq(&V::int(rt::len(&v_unnamed)?), &V::Int(1)) {
        return Ok(V::None);
    }
    'l492: for x491 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_known = x491;
        if (rt::eq(&rt::str(&{ let o493 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o493) { o493 } else { rt::k(K + 0 /*  */).clone() } }), &rt::index(&v_unnamed, &V::Int(0))?) && !rt::truthy(&rt::get(&v_known, rt::k(K + 34 /* name */))?)) {
            let w494 = rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?;
            rt::set_index(&v_known, rt::k(K + 34 /* name */), w494)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 53 /* turns */).clone(), V::None], &[])?;
            let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d495 = rt::Dict::default();
rt::dict_put(&mut d495, rt::k(K + 37 /* key */).clone(), rt::k(K + 105 /* other */).clone())?;
rt::dict_put(&mut d495, rt::k(K + 39 /* value */).clone(), rt::b(B::dict, &[v_known.clone()], &[])?)?;
rt::dict_put(&mut d495, rt::k(K + 91 /* turn */).clone(), V::int(rt::len(&{ let o496 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o496) { o496 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d495, rt::k(K + 30 /* text */).clone(), v_text.clone())?;
V::dict(d495) }], &[])?;
            return Ok(v_known.clone());
        }
    }
    let _ = rt::call(&rt::g(n::G_remember_other), &[v_memory.clone(), { let mut d497 = rt::Dict::default();
rt::dict_put(&mut d497, rt::k(K + 8 /* who */).clone(), rt::index(&v_unnamed, &V::Int(0))?)?;
rt::dict_put(&mut d497, rt::k(K + 34 /* name */).clone(), rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?)?;
V::dict(d497) }, v_text.clone()], &[])?;
    return Ok({ let mut d498 = rt::Dict::default();
rt::dict_put(&mut d498, rt::k(K + 8 /* who */).clone(), rt::index(&v_unnamed, &V::Int(0))?)?;
rt::dict_put(&mut d498, rt::k(K + 34 /* name */).clone(), rt::method(&rt::g(n::G_extract), "_tidy", &[v_name.clone()], &[])?)?;
V::dict(d498) });
}
static SIG__the_name_they_gave_to_the_person_they_mean: rt::Sig = rt::Sig { name: "_the_name_they_gave_to_the_person_they_mean", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the corrected value names a person ("sorry, i meant my wife").
///
/// A person put right is answered better by the sentence that says whose the fact was, so the
/// short echo stays out of the way and the turn is left to it.
pub fn _a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t499 = rt::Set::default();
    for x500 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 61 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o501 = v_value.clone(); if rt::truthy(&o501) { o501 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x500;
    let y499 = rt::method(&v_word, "rstrip", &[rt::k(K + 75 /* s */).clone()], &[])?;
    rt::set_put(&mut t499, y499)?;
    }
t499 });
    return Ok(V::Bool({ let mut r502 = false;
    'g502: for x503 in rt::iter(&rt::getattr(&rt::g(n::G_extract), "RELATIONS")?)? {
    let v_relation = x503;
    if rt::contains(&v_words, &rt::method(&v_relation, "rstrip", &[rt::k(K + 75 /* s */).clone()], &[])?)? { r502 = true; break 'g502; }
    }
r502 }));
}
static SIG__a_person: rt::Sig = rt::Sig { name: "_a_person", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The {to, from} of a pair correction said with no "no"/"sorry" in front, or None.
///
/// Only a value the store already holds can be taken back this way, so the line has to name an
/// older fact in the half it corrects: "its Preeya not Priya" after "my name is Priya" is a
/// rename, and "its raining not sunny" is a sentence about the weather that leaves the store
/// alone.
pub fn _a_correction_without_a_marker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_right = V::Undef;
    let mut v_wrong = V::Undef;
    v_said = rt::str(&{ let o504 = v_text.clone(); if rt::truthy(&o504) { o504 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))? {
        return Ok(V::None);
    }
    'l506: for x505 in rt::iter(&rt::g(n::G_PAIR_WITHOUT_A_MARKER))? {
        v_shape = x505;
        v_found = rt::method(&v_shape, "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l506;
        }
        let p507_0 = rt::method(&rt::g(n::G_extract), "_tidy", &[rt::method(&v_found, "group", &[rt::k(K + 121 /* to */).clone()], &[])?], &[])?;
        let p507_1 = rt::method(&rt::g(n::G_extract), "_tidy", &[rt::method(&v_found, "group", &[rt::k(K + 110 /* wrong */).clone()], &[])?], &[])?;
        v_right = p507_0;
        v_wrong = p507_1;
        if (!rt::truthy(&v_right) || !rt::truthy(&v_wrong) || rt::eq(&rt::lower(&v_right)?, &rt::lower(&v_wrong)?)) {
            continue 'l506;
        }
        if (rt::contains(&rt::g(n::G_NOT_A_NEW_VALUE), &rt::lower(&v_right)?)? || rt::contains(&rt::g(n::G_NOT_A_NEW_VALUE), &rt::lower(&v_wrong)?)?) {
            continue 'l506;
        }
        if (!rt::truthy(&crate::memory::corrected::_fact_naming(&[v_memory.clone(), v_wrong.clone()])?) && !rt::truthy(&self::_a_person_called(&[v_memory.clone(), v_wrong.clone()])?)) {
            continue 'l506;
        }
        return Ok({ let mut d508 = rt::Dict::default();
rt::dict_put(&mut d508, rt::k(K + 121 /* to */).clone(), v_right.clone())?;
rt::dict_put(&mut d508, rt::k(K + 57 /* from */).clone(), v_wrong.clone())?;
V::dict(d508) });
    }
    return Ok(V::None);
}
static SIG__a_correction_without_a_marker: rt::Sig = rt::Sig { name: "_a_correction_without_a_marker", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the store holds a person under that name.
///
/// "my sister is called anna" then "its hannah not anna" names both values with no "no" in
/// front, and the name it takes back is one the store keeps for a person rather than in a fact
/// of the user's own - so the pair reader has to look in both places before it says the line
/// corrects nothing.
pub fn _a_person_called(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_entry = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o509 = v_name.clone(); if rt::truthy(&o509) { o509 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    'l511: for x510 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        v_entry = x510;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l511;
        }
        if rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o512 = rt::get(&v_entry, rt::k(K + 34 /* name */))?; if rt::truthy(&o512) { o512 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &v_low) {
            return Ok(V::Bool(true));
        }
        if { let mut r513 = false;
        'g513: for x514 in rt::iter(&{ let o515 = rt::get(&v_entry, rt::k(K + 92 /* was */))?; if rt::truthy(&o515) { o515 } else { V::list(vec![]) } })? {
        let v_old = x514;
        if rt::eq(&rt::lower(&rt::strip(&rt::str(&v_old))?)?, &v_low) { r513 = true; break 'g513; }
        }
r513 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_person_called: rt::Sig = rt::Sig { name: "_a_person_called", params: &["memory", "name"], positional: 2, vararg: false, kwarg: false };

/// The value of `key` the line before this one stated, or None.
///
/// A correction replaces what was just said, so the old value is the one on that line: "im
/// allergic to peanuts" then "make that tree nuts" takes back peanuts, and not a food named
/// three turns earlier.
pub fn _stated_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_entries = V::Undef;
    let mut v_entry = V::Undef;
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o516 = rt::call(&rt::g(n::G_last_user), &[v_memory.clone()], &[])?; if rt::truthy(&o516) { o516 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_entries = rt::get(&v_memory, rt::k(K + 122 /* facts_log */))?;
    if (!rt::truthy(&v_said) || !rt::isa(&v_entries, &[B::list])) {
        return Ok(V::None);
    }
    'l518: for x517 in rt::iter(&rt::b(B::reversed, &[v_entries.clone()], &[])?)? {
        v_entry = x517;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l518;
        }
        if !rt::eq(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o519 = rt::get(&v_entry, rt::k(K + 30 /* text */))?; if rt::truthy(&o519) { o519 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_said) {
            return Ok(V::None);
        }
        if rt::eq(&rt::get(&v_entry, rt::k(K + 37 /* key */))?, &v_key) {
            return Ok(rt::get(&v_entry, rt::k(K + 39 /* value */))?);
        }
    }
    return Ok(V::None);
}
static SIG__stated_value: rt::Sig = rt::Sig { name: "_stated_value", params: &["memory", "key"], positional: 2, vararg: false, kwarg: false };

/// The limit the line before gave, carried onto the person this line names.
///
/// Only the limit is carried, and only when the line before stated one: "my son is too" after a
/// line about the weather carries nothing, and the person is filed with the words the store
/// already uses for an allergy and for a diet.
pub fn _a_second_persons_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_giving = V::Undef;
    let mut v_allergies = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_diet = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o520 = v_text.clone(); if rt::truthy(&o520) { o520 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_TOO_AS_WELL), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_who = rt::call(&rt::g(n::G__canon_relation), &[rt::method(&rt::g(n::G_extract), "a_person_word", &[rt::method(&v_match, "group", &[rt::k(K + 8 /* who */).clone()], &[])?], &[])?], &[])?;
    if !rt::contains(&rt::getattr(&rt::g(n::G_extract), "_A_WORD_FOR_A_PERSON")?, &v_who)? {
        return Ok(V::None);
    }
    v_theirs = crate::memory::store_replies::_the_limit_the_last_line_gave(&[v_memory.clone()])?;
    if !rt::truthy(&v_theirs) {
        return Ok(V::None);
    }
    v_giving = { let mut d521 = rt::Dict::default();
rt::dict_put(&mut d521, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
V::dict(d521) };
    v_allergies = rt::get(&v_theirs, rt::k(K + 48 /* allergies */))?;
    if rt::isa(&v_allergies, &[B::list, B::tuple]) {
        v_foods = V::list({ let mut l522: Vec<V> = Vec::new();
        for x523 in rt::iter(&v_allergies)? {
        let v_one = x523;
        if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
        l522.push(rt::str(&v_one));
        }
l522 });
        if rt::truthy(&v_foods) {
            let w524 = v_foods.clone();
            rt::set_index(&v_giving, rt::k(K + 48 /* allergies */), w524)?;
        }
    }
    v_diet = rt::get(&v_theirs, rt::k(K + 63 /* diet */))?;
    if (rt::isa(&v_diet, &[B::str]) && rt::truthy(&rt::strip(&v_diet)?)) {
        let w525 = v_diet.clone();
        rt::set_index(&v_giving, rt::k(K + 63 /* diet */), w525)?;
    }
    if rt::lt(&V::int(rt::len(&v_giving)?), &V::Int(2))? {
        return Ok(V::None);
    }
    return Ok(v_giving.clone());
}
static SIG__a_second_persons_limit: rt::Sig = rt::Sig { name: "_a_second_persons_limit", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// 'Sorry, not peanuts' takes that one back: it comes off the list of things they named.
///
/// The list is the fact the line before it stated, and only a value on it can go, so a "not"
/// about anything else ("no, not today") leaves memory alone. Nothing is put in its place, so
/// the note of the turn says the value went instead of a new one arriving.
pub fn _drop_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_low = V::Undef;
    let mut v_key = V::Undef;
    let mut v_held = V::Undef;
    let mut v_left = V::Undef;
    v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o526 = v_value.clone(); if rt::truthy(&o526) { o526 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    'l528: for x527 in rt::iter(&rt::g(n::G_DROP_LISTS))? {
        v_key = x527;
        v_held = rt::get(&v_known, &v_key)?;
        if !rt::isa(&v_held, &[B::list]) {
            continue 'l528;
        }
        v_left = V::list({ let mut l529: Vec<V> = Vec::new();
        for x530 in rt::iter(&v_held)? {
        let v_v = x530;
        if !(rt::isa(&v_v, &[B::str]) && !rt::truthy(&self::_names_this(&[v_v.clone(), v_low.clone()])?)) { continue; }
        l529.push(v_v.clone());
        }
l529 });
        if rt::eq(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_held)?)) {
            continue 'l528;
        }
        let w531 = v_left.clone();
        rt::set_index(&v_known, &v_key, w531)?;
        let w534 = { let mut d532 = rt::Dict::default();
rt::dict_put(&mut d532, rt::k(K + 37 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d532, rt::k(K + 39 /* value */).clone(), rt::str(&v_value))?;
rt::dict_put(&mut d532, rt::k(K + 123 /* dropped */).clone(), V::Bool(true))?;
rt::dict_put(&mut d532, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o533 = v_text.clone(); if rt::truthy(&o533) { o533 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d532) };
        rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w534)?;
        return Ok(rt::index(&v_memory, rt::k(K + 35 /* correction */))?);
    }
    return Ok(self::_drop_from_plan(&[v_memory.clone(), v_value.clone(), v_text.clone()])?);
}
static SIG__drop_value: rt::Sig = rt::Sig { name: "_drop_value", params: &["memory", "value", "text"], positional: 3, vararg: false, kwarg: false };

/// Does the plan say this value? A plan is kept as the sentence it arrived in, so the thing
/// taken back is a word inside it ("Lisbon" in "Lisbon in may") and not an item on a list.
pub fn _plan_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 124 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o535 = v_plan.clone(); if rt::truthy(&o535) { o535 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    'l537: for x536 in rt::iter(&v_words)? {
        v_word = x536;
        if (rt::eq(&v_word, &v_low) || (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 75 /* s */).clone()], &[])?) && rt::eq(&v_word, &rt::slice(&v_low, &V::None, &V::Int(-1), &V::None)?)) || (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 75 /* s */).clone()], &[])?) && rt::eq(&v_low, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__plan_names: rt::Sig = rt::Sig { name: "_plan_names", params: &["plan", "low"], positional: 2, vararg: false, kwarg: false };

/// 'Sorry, not Lisbon' after 'im going to Lisbon in May' takes the trip back with the place.
///
/// A value taken back can be a word inside a plan rather than an item on a list, and a plan has
/// no key of its own: it is the sentence the person said. Only a plan that names the value goes,
/// so "sorry, not tuesday" leaves the trip to Lisbon alone, and the place goes with it - a store
/// that still answers "you're going to lisbon in may" is telling them the thing they just took
/// back. A city they also stated on its own ("i live in lisbon") stays: it is a fact about where
/// they live, not the plan they dropped.
pub fn _drop_from_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_low = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_held = V::Undef;
    let mut v_current = V::Undef;
    let mut v_left = V::Undef;
    let mut v_city = V::Undef;
    let mut v_home = V::Undef;
    let mut v_places = V::Undef;
    let mut v_left_places = V::Undef;
    v_known = rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o538 = v_value.clone(); if rt::truthy(&o538) { o538 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::getattr(&rt::g(n::G_extract), "DAYS")?, &v_low)?) {
        return Ok(V::None);
    }
    v_plans = rt::get(&v_known, rt::k(K + 1 /* plans */))?;
    v_held = V::list({ let mut l539: Vec<V> = Vec::new();
    for x540 in rt::iter(&if rt::isa(&v_plans, &[B::list]) { v_plans.clone() } else { V::list(vec![]) })? {
    let v_plan = x540;
    if !rt::isa(&v_plan, &[B::str]) { continue; }
    l539.push(v_plan.clone());
    }
l539 });
    v_current = rt::get(&v_known, rt::k(K + 2 /* plan */))?;
    if (rt::isa(&v_current, &[B::str]) && !rt::contains(&v_held, &v_current)?) {
        let _ = rt::method(&v_held, "append", &[v_current.clone()], &[])?;
    }
    v_left = V::list({ let mut l541: Vec<V> = Vec::new();
    for x542 in rt::iter(&v_held)? {
    let v_plan = x542;
    if !!rt::truthy(&self::_plan_names(&[v_plan.clone(), v_low.clone()])?) { continue; }
    l541.push(v_plan.clone());
    }
l541 });
    if rt::eq(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_held)?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_left) {
        let w543 = rt::slice(&v_left, &V::Int(-6), &V::None, &V::None)?;
        rt::set_index(&v_known, rt::k(K + 1 /* plans */), w543)?;
        let w544 = rt::index(&v_left, &V::Int(-1))?;
        rt::set_index(&v_known, rt::k(K + 2 /* plan */), w544)?;
    } else {
        let _ = rt::method(&v_known, "pop", &[rt::k(K + 1 /* plans */).clone(), V::None], &[])?;
        let _ = rt::method(&v_known, "pop", &[rt::k(K + 2 /* plan */).clone(), V::None], &[])?;
    }
    v_city = rt::get(&v_known, rt::k(K + 10 /* city */))?;
    v_home = { let o545 = V::Bool(rt::isa(&v_city, &[B::str])); if !rt::truthy(&o545) { o545 } else { self::_plan_names(&[v_city.clone(), v_low.clone()])? } };
    v_places = rt::get(&v_known, rt::k(K + 9 /* places */))?;
    if (rt::isa(&v_places, &[B::list]) && !rt::truthy(&v_home)) {
        v_left_places = V::list({ let mut l546: Vec<V> = Vec::new();
        for x547 in rt::iter(&v_places)? {
        let v_place = x547;
        if !!(rt::isa(&v_place, &[B::str]) && rt::truthy(&self::_plan_names(&[v_place.clone(), v_low.clone()])?)) { continue; }
        l546.push(v_place.clone());
        }
l546 });
        if !rt::eq(&V::int(rt::len(&v_left_places)?), &V::int(rt::len(&v_places)?)) {
            if rt::truthy(&v_left_places) {
                let w548 = v_left_places.clone();
                rt::set_index(&v_known, rt::k(K + 9 /* places */), w548)?;
            } else {
                let _ = rt::method(&v_known, "pop", &[rt::k(K + 9 /* places */).clone(), V::None], &[])?;
            }
        }
    }
    let w549 = v_low.clone();
    rt::set_index(&v_known, rt::k(K + 83 /* plan_dropped */), w549)?;
    let w552 = { let mut d550 = rt::Dict::default();
rt::dict_put(&mut d550, rt::k(K + 37 /* key */).clone(), rt::k(K + 2 /* plan */).clone())?;
rt::dict_put(&mut d550, rt::k(K + 39 /* value */).clone(), rt::str(&v_value))?;
rt::dict_put(&mut d550, rt::k(K + 123 /* dropped */).clone(), V::Bool(true))?;
rt::dict_put(&mut d550, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o551 = v_text.clone(); if rt::truthy(&o551) { o551 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d550) };
    rt::set_index(&v_memory, rt::k(K + 35 /* correction */), w552)?;
    return Ok(rt::index(&v_memory, rt::k(K + 35 /* correction */))?);
}
static SIG__drop_from_plan: rt::Sig = rt::Sig { name: "_drop_from_plan", params: &["memory", "value", "text"], positional: 3, vararg: false, kwarg: false };

/// Does the value the person named name the thing on the list? Only the word itself and its
/// singular or plural: "peanut" is "peanuts", and "nuts" is not something else that went.
pub fn _names_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_held = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    v_held = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_held))?)?], &[])?;
    if rt::eq(&v_held, &v_low) {
        return Ok(V::Bool(true));
    }
    'l554: for x553 in rt::iter(&V::tuple(vec![V::tuple(vec![v_held.clone(), v_low.clone()]), V::tuple(vec![v_low.clone(), v_held.clone()])]))? {
        let w555 = x553;
        let u555 = rt::unpack(&w555, 2)?;
        v_a = u555[0].clone();
        v_b = u555[1].clone();
        if (rt::truthy(&rt::method(&v_b, "endswith", &[rt::k(K + 75 /* s */).clone()], &[])?) && rt::eq(&v_a, &rt::slice(&v_b, &V::None, &V::Int(-1), &V::None)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_this: rt::Sig = rt::Sig { name: "_names_this", params: &["held", "low"], positional: 2, vararg: false, kwarg: false };

/// The currency sign before the same amount in the line they typed, or "".
pub fn _budget_sign(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_budget = a[1].clone();
    let mut v_number = V::Undef;
    let mut v_match = V::Undef;
    v_number = rt::b(B::re_sub, &[rt::k(K + 125 /* [^\\d.,] */).clone(), rt::k(K + 0 /*  */).clone(), rt::str(&{ let o556 = v_budget.clone(); if rt::truthy(&o556) { o556 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_number) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l559: for x557 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 126 /* ([\\u00a3$\\u20ac])\\s?([\\d][\\d,.]*) */).clone(), rt::str(&{ let o558 = v_text.clone(); if rt::truthy(&o558) { o558 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_match = x557;
        if rt::eq(&rt::b(B::re_sub, &[rt::k(K + 125 /* [^\\d.,] */).clone(), rt::k(K + 0 /*  */).clone(), rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?, &v_number) {
            return Ok(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__budget_sign: rt::Sig = rt::Sig { name: "_budget_sign", params: &["text", "budget"], positional: 2, vararg: false, kwarg: false };

/// This line is a feeling about the thing they just said, and the store answers it.
///
/// A bare "im scared" is read by the small-talk topics as small talk, so a candidate from there
/// would take the turn; this says the store read the line whole and names what it is about. It is
/// one of the lines the arbiter's single hook asks about, not a hook of its own: a second
/// `TAKES_AS_IT_COMES` in this module would shadow the first one and take the store's recall and
/// `when` asks out of service.
pub fn _a_feeling_about_their_own_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r560: Result<(), rt::Exc> = 't560: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t560, crate::memory::store_replies::_a_feeling_about_what_they_said(&[v_memory.clone(), rt::tr!('t560, crate::memory::store_replies::_bare(&[rt::tr!('t560, rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[]))]))])))));
        Ok(())
    };
    if let Err(e560) = r560 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_feeling_about_their_own_news: rt::Sig = rt::Sig { name: "_a_feeling_about_their_own_news", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is an ask for the bot's own last answer, so the store answers it.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(crate::memory::store_replies::_repeat_ask(&[v_text.clone(), rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?, v_memory.clone()])?);
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line asks how the thing they told us about went, and only they can say.
///
/// "i had an interview today" / "how did it go" is a question about the person's own day: the
/// knowledge base read the word "interview" and answered how to prepare for one, one line after
/// they said it was over, and the specialist rule handed it the turn. The ask names no subject
/// of its own on a line that does not, so the store says it read this line whole
/// (bot/memory/thread.went).
pub fn _the_ask_about_how_it_went(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r561: Result<(), rt::Exc> = 't561: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t561, rt::method(&rt::g(n::G_thread), "went", &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e561) = r561 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_ask_about_how_it_went: rt::Sig = rt::Sig { name: "_the_ask_about_how_it_went", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the ask is a count from a date already on file: "how many weeks till that".
///
/// The date is in a line they said, so the answer is arithmetic on it and this store's line; a
/// knowledge entry for the thing named in the ask ("the driving test") answers what that thing
/// is, which is a different question.
pub fn _a_count_from_the_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r562: Result<(), rt::Exc> = 't562: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t562, rt::call(&rt::g(n::G_until_answer), &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e562) = r562 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_count_from_the_date: rt::Sig = rt::Sig { name: "_a_count_from_the_date", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The unit families this line asks a figure in, or None when it names a thing of its own.
pub fn _the_unit_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_units = V::Undef;
    let mut v_word = V::Undef;
    let mut v_family = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_per_week = V::Undef;
    v_found = rt::method(&rt::g(n::G_FIGURE_ASK), "match", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o563 = v_line.clone(); if rt::truthy(&o563) { o563 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_units = V::list(vec![]);
    'l565: for x564 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 61 /* [a-z']+ */).clone(), rt::method(&v_found, "group", &[rt::k(K + 127 /* rest */).clone()], &[])?], &[])?)? {
        v_word = x564;
        if rt::contains(&rt::g(n::G_FIGURE_FILLER), &v_word)? {
            continue 'l565;
        }
        v_family = V::None;
        'l567: for x566 in rt::iter(&rt::method(&rt::g(n::G_FIGURE_UNITS), "items", &[], &[])?)? {
            let w568 = x566;
            let u568 = rt::unpack(&w568, 2)?;
            v_name = u568[0].clone();
            v_words = u568[1].clone();
            if rt::contains(&v_words, &v_word)? {
                v_family = v_name.clone();
                break 'l567;
            }
        }
        if rt::is_none(&v_family) {
            return Ok(V::None);
        }
        if !rt::contains(&v_units, &v_family)? {
            let _ = rt::method(&v_units, "append", &[v_family.clone()], &[])?;
        }
    }
    v_per_week = rt::b(B::re_match, &[rt::rem(rt::k(K + 128 /* ^\\W*(?:a|an|per|each)\\s+(?:%s)\\b */), &rt::join(rt::k(K + 129 /* | */), { let mut l569: Vec<V> = Vec::new();
    for x570 in rt::iter(&rt::b(B::sorted, &[V::set({ let mut t571 = rt::Set::default();
    for x572 in rt::iter(&rt::g(n::G_FIGURE_TIME))? {
    let v_family = x572;
    for x573 in rt::iter(&rt::index(&rt::g(n::G_FIGURE_UNITS), &v_family)?)? {
    let v_word = x573;
    let y571 = v_word.clone();
    rt::set_put(&mut t571, y571)?;
    }
    }
t571 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x570;
    l569.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l569 })?)?, { let o574 = rt::method(&v_found, "group", &[rt::k(K + 127 /* rest */).clone()], &[])?; if rt::truthy(&o574) { o574 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?;
    if (rt::truthy(&v_per_week) && rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 131 /* asked */).clone()], &[])?)?, "much") && rt::le(&rt::b(B::set, &[v_units.clone()], &[])?, &rt::b(B::set, &[rt::g(n::G_FIGURE_TIME)], &[])?)?) {
        return Ok(rt::g(n::G_FIGURE_MONEY));
    }
    if (!rt::truthy(&v_units) && rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 131 /* asked */).clone()], &[])?)?, "much")) {
        return Ok(rt::g(n::G_FIGURE_MONEY));
    }
    if (!rt::truthy(&v_units) && rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 131 /* asked */).clone()], &[])?)?, "many")) {
        return Ok(V::None);
    }
    return Ok({ let o575 = rt::b(B::tuple, &[v_units.clone()], &[])?; if rt::truthy(&o575) { o575 } else { rt::g(n::G_FIGURE_TIME) } });
}
static SIG__the_unit_asked: rt::Sig = rt::Sig { name: "_the_unit_asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The clause of `said` a figure sits in, between the punctuation either side of it.
pub fn _the_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_left = V::Undef;
    let mut v_rights = V::Undef;
    v_left = rt::b(B::max, &[rt::generator({ let mut l576: Vec<V> = Vec::new();
    for x577 in rt::iter(rt::k(K + 133 /* .;: */))? {
    let v_mark = x577;
    l576.push(rt::method(&v_said, "rfind", &[v_mark.clone(), V::Int(0), v_start.clone()], &[])?);
    }
l576 })], &[])?;
    v_rights = V::list({ let mut l578: Vec<V> = Vec::new();
    for x579 in { let mut l580: Vec<V> = Vec::new();
    for x581 in rt::iter(rt::k(K + 133 /* .;: */))? {
    let v_mark = x581;
    l580.push(rt::method(&v_said, "find", &[v_mark.clone(), v_end.clone()], &[])?);
    }
l580 }.into_iter() {
    let v_at = x579;
    if !rt::ge(&v_at, &V::Int(0))? { continue; }
    l578.push(v_at.clone());
    }
l578 });
    return Ok(rt::slice(&v_said, &rt::add(&v_left, &V::Int(1))?, &if rt::truthy(&v_rights) { rt::b(B::min, &[v_rights.clone()], &[])? } else { V::int(rt::len(&v_said)?) }, &V::None)?);
}
static SIG__the_clause: rt::Sig = rt::Sig { name: "_the_clause", params: &["said", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// Every amount of money the answer states, in order, as (words, definite).
pub fn _the_money_figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_found = V::Undef;
    v_out = V::list(vec![]);
    'l583: for x582 in rt::iter(&rt::method(&rt::g(n::G_A_MONEY_FIGURE), "finditer", &[v_said.clone()], &[])?)? {
        v_found = x582;
        if rt::truthy(&rt::method(&rt::g(n::G_ACTION_AMOUNT), "search", &[self::_the_clause(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "end", &[], &[])?])?], &[])?) {
            continue 'l583;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![rt::method(&rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "rstrip", &[rt::k(K + 134 /* ,;: */).clone()], &[])?, V::Bool(true)])], &[])?;
    }
    if rt::truthy(&v_out) {
        return Ok(v_out.clone());
    }
    'l585: for x584 in rt::iter(&rt::method(&rt::g(n::G_A_PERCENT_FIGURE), "finditer", &[v_said.clone()], &[])?)? {
        v_found = x584;
        if rt::truthy(&rt::method(&rt::g(n::G_ACTION_AMOUNT), "search", &[self::_the_clause(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "end", &[], &[])?])?], &[])?) {
            continue 'l585;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![rt::method(&rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "rstrip", &[rt::k(K + 134 /* ,;: */).clone()], &[])?, V::Bool(true)])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_money_figures: rt::Sig = rt::Sig { name: "_the_money_figures", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Every figure of these units the answer states, in order, as (words, definite).
pub fn _the_figures_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_units = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_out = V::Undef;
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    let mut v_next_word = V::Undef;
    let mut v_unit_word = V::Undef;
    let mut v_one = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_said_figure = V::Undef;
    let mut v_definite = V::Undef;
    if rt::contains(&v_units, rt::k(K + 135 /* money */))? {
        return Ok(self::_the_money_figures(&[v_said.clone()])?);
    }
    v_words = rt::b(B::sorted, &[V::set({ let mut t586 = rt::Set::default();
    for x587 in rt::iter(&v_units)? {
    let v_unit = x587;
    for x588 in rt::iter(&rt::index(&rt::g(n::G_FIGURE_UNITS), &v_unit)?)? {
    let v_word = x588;
    let y586 = v_word.clone();
    rt::set_put(&mut t586, y586)?;
    }
    }
t586 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?;
    v_unit = rt::rem(rt::k(K + 136 /* (?-i:%s) */), &rt::join(rt::k(K + 129 /* | */), { let mut l589: Vec<V> = Vec::new();
    for x590 in rt::iter(&v_words)? {
    let v_word = x590;
    l589.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l589 })?)?;
    v_pattern = rt::b(B::re_compile, &[rt::rem(rt::k(K + 137), &V::tuple(vec![rt::g(n::G_FIGURE_QUALIFIER), rt::g(n::G_FIGURE_NUMBER), rt::g(n::G_FIGURE_NUMBER), v_unit.clone()]))?, V::Int(2)], &[])?;
    v_out = V::list(vec![]);
    'l592: for x591 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
        v_found = x591;
        v_after = rt::lower(&rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 138 /* after */).clone()], &[])?)?)?;
        v_next_word = rt::index(&{ let o593 = rt::b(B::re_findall, &[rt::k(K + 61 /* [a-z']+ */).clone(), v_after.clone()], &[])?; if rt::truthy(&o593) { o593 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?;
        v_unit_word = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 94 /* unit */).clone()], &[])?)?;
        v_one = V::Bool((!rt::truthy(&rt::method(&v_unit_word, "endswith", &[rt::k(K + 75 /* s */).clone()], &[])?) && !rt::contains(rt::k(K + 139), &v_unit_word)?));
        if (rt::truthy(&v_one) && rt::truthy(&v_next_word) && !rt::contains(&rt::g(n::G_FIGURE_AFTER), &v_next_word)? && !rt::contains(&V::set({ let mut t594 = rt::Set::default();
        for x595 in rt::iter(&v_units)? {
        let v_family = x595;
        for x596 in rt::iter(&rt::index(&rt::g(n::G_FIGURE_UNITS), &v_family)?)? {
        let v_word = x596;
        let y594 = v_word.clone();
        rt::set_put(&mut t594, y594)?;
        }
        }
t594 }), &v_next_word)?) {
            continue 'l592;
        }
        v_pieces = V::list(vec![{ let o597 = rt::method(&v_found, "group", &[rt::k(K + 140 /* qual */).clone()], &[])?; if rt::truthy(&o597) { o597 } else { rt::k(K + 0 /*  */).clone() } }, rt::method(&v_found, "group", &[rt::k(K + 141 /* num */).clone()], &[])?, if rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 142 /* more */).clone()], &[])?) { rt::add(rt::k(K + 143 /* to  */), &rt::method(&v_found, "group", &[rt::k(K + 142 /* more */).clone()], &[])?)? } else { rt::k(K + 0 /*  */).clone() }, rt::method(&v_found, "group", &[rt::k(K + 94 /* unit */).clone()], &[])?, { let o598 = rt::method(&v_found, "group", &[rt::k(K + 144 /* extra */).clone()], &[])?; if rt::truthy(&o598) { o598 } else { rt::k(K + 0 /*  */).clone() } }]);
        v_said_figure = rt::join(rt::k(K + 5 /*   */), { let mut l599: Vec<V> = Vec::new();
        for x600 in rt::iter(&v_pieces)? {
        let v_piece = x600;
        if !rt::truthy(&rt::strip(&v_piece)?) { continue; }
        l599.push(rt::strip(&v_piece)?);
        }
l599 })?;
        if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 145 /* (?:a|an|per)\\s+ */).clone(), v_after.clone()], &[])?) || rt::eq_str(&v_next_word, "per")) {
            continue 'l592;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ACTION_DURATION), "search", &[self::_the_clause(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "end", &[], &[])?])?], &[])?) {
            continue 'l592;
        }
        v_definite = V::Bool(!rt::contains(rt::k(K + 147), &rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 141 /* num */).clone()], &[])?)?)?);
        if !rt::truthy(&v_definite) {
            continue 'l592;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_said_figure.clone(), v_definite.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_figures_in: rt::Sig = rt::Sig { name: "_the_figures_in", params: &["said", "units"], positional: 2, vararg: false, kwarg: false };

/// The figure the answer on the screen named, on a line that asks only for a figure, else None.
///
/// "how many weeks" after "Each week add a minute to the jog ... in about eight weeks you will run
/// 20 minutes" names no thing, so no entry is reached and the entry the topic does reach answers
/// the *unit* instead: the warm-up card, "Five to ten minutes." Nobody asked that. The figure is
/// in the answer already on the screen, and `bot/memory/repeat.py` has read the line all along -
/// but its reply was only ever asked for under the composer's last-resort module, and an entry
/// that answers the wrong card wins the turn first.
///
/// The store is where the answer already said belongs, so the reading is claimed here. It is the
/// figure said back and not the sentence it is in, because the sentence is one the person has
/// just read.
///
/// Narrow on purpose: the line asks for one kind of figure and names nothing else, the answer is
/// a knowledge answer from a turn or two back, the figure is definite and of the kind asked for,
/// the unit is the noun of it, a rate ("three runs a week") is not a figure, and a length the
/// answer gives for doing something ("for the first two days", "20 minutes at a time") is a
/// duration of the action, not the length of the thing the person asked about.
pub fn _the_figure_the_answer_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_units = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_rate_ask = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_figure = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_text, &[B::str])) {
        return Ok(V::None);
    }
    v_units = self::_the_unit_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_units) {
        return Ok(V::None);
    }
    v_theirs = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_theirs) {
        return Ok(v_theirs.clone());
    }
    v_rate_ask = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_RATE_ASK), "match", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?], &[])?));
    v_turns = V::list({ let mut l601: Vec<V> = Vec::new();
    for x602 in rt::iter(&{ let o603 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o603) { o603 } else { V::list(vec![]) } })? {
    let v_turn = x602;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l601.push(v_turn.clone());
    }
l601 });
    'l605: for x604 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&rt::g(n::G_LOOK_BACK_FIGURE))?, &V::None, &V::None)?], &[])?, V::Int(1)], &[])?)? {
        let w606 = x604;
        let u606 = rt::unpack(&w606, 2)?;
        v_back = u606[0].clone();
        v_turn = u606[1].clone();
        if !rt::contains(&rt::g(n::G_ANSWER_MODULES), &rt::get(&v_turn, rt::k(K + 148 /* module */))?)? {
            continue 'l605;
        }
        v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o607 = rt::get(&v_turn, rt::k(K + 102 /* bot */))?; if rt::truthy(&o607) { o607 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_said) || rt::lt(&V::int(rt::len(&v_said)?), &rt::g(n::G_FIGURE_ANSWER_LEN))? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?)) {
            continue 'l605;
        }
        if (rt::truthy(&v_rate_ask) && rt::truthy(&rt::method(&rt::g(n::G_A_RATE_STATED), "search", &[v_said.clone()], &[])?)) {
            continue 'l605;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_LISTED_FIGURE), "search", &[v_said.clone()], &[])?) {
            continue 'l605;
        }
        v_found = self::_the_figures_in(&[v_said.clone(), v_units.clone()])?;
        if !rt::truthy(&v_found) {
            if rt::truthy(&self::_a_figure_of_those_units(&[v_said.clone(), v_units.clone()])?) {
                return Ok(V::None);
            }
            continue 'l605;
        }
        v_stated = V::set({ let mut t608 = rt::Set::default();
        for x609 in rt::iter(&v_found)? {
        let u610 = rt::unpack(&x609, 2)?;
        let v_figure = u610[0].clone();
        let v__ = u610[1].clone();
        let y608 = rt::lower(&v_figure)?;
        rt::set_put(&mut t608, y608)?;
        }
t608 });
        if rt::gt(&V::int(rt::len(&v_stated)?), &V::Int(1))? {
            return Ok(V::None);
        }
        v_figure = rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(0))?;
        return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_figure, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_figure, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 149 /* . */))?);
    }
    return Ok(V::None);
}
static SIG__the_figure_the_answer_names: rt::Sig = rt::Sig { name: "_the_figure_the_answer_names", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer states a number with a unit of one of these families after it.
///
/// The loose reading, used only to tell "this answer says a length and I cannot read which"
/// from "this answer says no length at all": the second may hand the line to an older answer,
/// the first may not.
pub fn _a_figure_of_those_units(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_units = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_pattern = V::Undef;
    if rt::contains(&v_units, rt::k(K + 135 /* money */))? {
        return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_FIGURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PERCENT_FIGURE), "search", &[v_said.clone()], &[])?))));
    }
    v_words = rt::b(B::sorted, &[V::set({ let mut t611 = rt::Set::default();
    for x612 in rt::iter(&v_units)? {
    let v_unit = x612;
    for x613 in rt::iter(&rt::index(&rt::g(n::G_FIGURE_UNITS), &v_unit)?)? {
    let v_word = x613;
    let y611 = v_word.clone();
    rt::set_put(&mut t611, y611)?;
    }
    }
t611 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_unit = rt::rem(rt::k(K + 136 /* (?-i:%s) */), &rt::join(rt::k(K + 129 /* | */), { let mut l614: Vec<V> = Vec::new();
    for x615 in rt::iter(&v_words)? {
    let v_word = x615;
    l614.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l614 })?)?;
    v_pattern = rt::b(B::re_compile, &[rt::rem(rt::k(K + 150 /* (?<![\\d,])(?:%s|%s)\\s*(?:-|to|or)?\\s*%s\\b */), &V::tuple(vec![rt::g(n::G_FIGURE_NUMBER), rt::k(K + 151 /* \\d[\\d,.]* */).clone(), v_unit.clone()]))?, V::Int(2)], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?)));
}
static SIG__a_figure_of_those_units: rt::Sig = rt::Sig { name: "_a_figure_of_those_units", params: &["said", "units"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that does nothing but move a routine time, or None.
///
/// "i get up at 6" then "i meant seven" is one word put right, and the store has always kept it
/// (`times.keep`). But the reply to that line came from the composer's shrug ("I'm
/// listening - say more if it helps.") or, after "make it 7", from the search hedge: the bot had
/// just moved the time and said nothing about it. So the time is said back in the words the store
/// holds it in, and the one it replaced is named, because a correction is what the line is:
/// "Got it - you're up at 7, not 6."
pub fn _the_time_they_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_fixed = V::Undef;
    let mut v_at = V::Undef;
    let mut v_what = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_was = V::Undef;
    v_fixed = rt::get(&v_memory, rt::k(K + 152 /* fixed_time */))?;
    if !rt::isa(&v_fixed, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::b(B::int, &[{ let o617 = rt::get(&v_fixed, rt::k(K + 91 /* turn */))?; if rt::truthy(&o617) { o617 } else { V::Int(-1) } }], &[])?, &V::int(rt::len(&{ let o616 = rt::get(&v_memory, rt::k(K + 53 /* turns */))?; if rt::truthy(&o616) { o616 } else { V::list(vec![]) } })?)) {
        return Ok(V::None);
    }
    v_at = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o618 = rt::get(&v_fixed, rt::k(K + 153 /* at */))?; if rt::truthy(&o618) { o618 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_at) {
        return Ok(V::None);
    }
    v_what = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o619 = rt::get(&v_fixed, rt::k(K + 154 /* what */))?; if rt::truthy(&o619) { o619 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_said_back = rt::method(&{ let o620 = rt::get(&rt::g(n::G_ROUTINE_SAY_BACK), &v_what)?; if rt::truthy(&o620) { o620 } else { rt::k(K + 155 /* You {what} at {at}. */).clone() } }, "format", &[], &[("at", v_at.clone()), ("what", v_what.clone())])?;
    v_said_back = rt::method(&v_said_back, "rstrip", &[rt::k(K + 156 /*  . */).clone()], &[])?;
    v_was = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o621 = rt::get(&v_fixed, rt::k(K + 57 /* from */))?; if rt::truthy(&o621) { o621 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_was) && !rt::eq(&v_was, &v_at)) {
        let z622 = rt::add(rt::k(K + 157 /* , not  */), &v_was)?;
        rt::iadd(&mut v_said_back, &z622)?;
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 158 /* Got it -  */), &rt::lower(&rt::index(&v_said_back, &V::Int(0))?)?)?, &rt::slice(&v_said_back, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 149 /* . */))?);
}
static SIG__the_time_they_put_right: rt::Sig = rt::Sig { name: "_the_time_they_put_right", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The store's reply, with the names in it written as the store holds them.
///
/// A plan is quoted back in the words they typed, so a name in it came back in their spelling:
/// "we r going 2 spain in may" -> "You r going 2 spain in may.". Every route out of the store
/// ends here, so the names are written once, at the end.
///
/// Then the floor under it: never the same words twice in a row. The store answers each line on
/// its own terms, so two different lines can be answered by the same words - "is she vegan" and
/// then "what does my mum eat" both reached the one line the store writes about a diet nobody
/// gave, and the person read the same sentence twice. Whatever route the reply came by,
/// `bot/memory/again.instead` frames it as the repeat it is - after the names are written, so
/// the words it compares are the words on the screen.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_put_right = V::Undef;
    let mut v_pointed_at_nothing = V::Undef;
    let mut v_recall_frame = V::Undef;
    let mut v_ask_about_nothing = V::Undef;
    let mut v_going = V::Undef;
    let mut v_recall_about_nothing = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_direct = V::Undef;
    let mut v_attribute = V::Undef;
    let mut v_possessive = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_ages_of_the_children = V::Undef;
    let mut v_ruled_out = V::Undef;
    let mut v_told_about_the_trip = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_along = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_framed = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "again")?;
    let _ = rt::import_from(crate::memory::ID, "not_this")?;
    let _ = rt::import_from(crate::memory::ID, "trips")?;
    v_text = self::_without_the_shrug_at_the_end(&[v_text.clone()])?;
    v_put_right = self::_the_time_they_put_right(&[v_memory.clone()])?;
    if rt::truthy(&v_put_right) {
        return Ok(v_put_right.clone());
    }
    v_pointed_at_nothing = self::_points_back_at_nothing(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointed_at_nothing) {
        return Ok(v_pointed_at_nothing.clone());
    }
    v_recall_frame = self::_a_recall_frame_about_nothing(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_recall_frame) {
        return Ok(v_recall_frame.clone());
    }
    v_ask_about_nothing = self::_an_ask_about_nothing(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_ask_about_nothing) {
        return Ok(v_ask_about_nothing.clone());
    }
    let _ = rt::import_from(crate::memory::ID, "goals")?;
    v_going = crate::memory::goals::a_progress_asked(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_going) {
        return Ok(v_going.clone());
    }
    v_recall_about_nothing = self::_a_recall_about_nothing(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_recall_about_nothing) {
        return Ok(v_recall_about_nothing.clone());
    }
    v_behind = self::_the_ask_behind_the_recall(&[v_text.clone()])?;
    if rt::truthy(&v_behind) {
        let w623 = v_behind.clone();
        let u623 = rt::unpack(&w623, 3)?;
        v_direct = u623[0].clone();
        v_attribute = u623[1].clone();
        v_possessive = u623[2].clone();
        v_answer = self::respond(&[v_direct.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
        if rt::truthy(&self::_a_word_for_the_slot(&[v_memory.clone(), v_attribute.clone()])?) {
            v_behind = V::None;
        } else {
            v_theirs = if rt::contains(rt::k(K + 159), &v_possessive)? { rt::k(K + 160 /* your */).clone() } else { v_possessive.clone() };
            return Ok(rt::call(&rt::g(n::G_pick), &[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 161 /* You haven't told me  */), &v_theirs)?, rt::k(K + 5 /*   */))?, &v_attribute)?, rt::k(K + 149 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 162 /* I don't have  */), &v_theirs)?, rt::k(K + 5 /*   */))?, &v_attribute)?, rt::k(K + 163 /*  from you yet. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 164 /* You haven't mentioned  */), &v_theirs)?, rt::k(K + 5 /*   */))?, &v_attribute)?, rt::k(K + 165 /*  to me. */))?]), v_memory.clone()], &[])?);
        }
    }
    v_ages_of_the_children = self::_the_ages_of_the_children(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_ages_of_the_children) {
        return Ok(v_ages_of_the_children.clone());
    }
    v_ruled_out = crate::memory::not_this::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_ruled_out) {
        return Ok(v_ruled_out.clone());
    }
    v_told_about_the_trip = crate::memory::trips::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if rt::truthy(&v_told_about_the_trip) {
        return Ok(v_told_about_the_trip.clone());
    }
    if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_A_BARE_DURATION_ASK), "search", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o624 = v_text.clone(); if rt::truthy(&o624) { o624 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?) {
        v_theirs = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_theirs) {
            return Ok(v_theirs.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_A_PAY_WORD), "search", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o625 = v_text.clone(); if rt::truthy(&o625) { o625 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?) {
        v_theirs = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_theirs) {
            return Ok(v_theirs.clone());
        }
    }
    if rt::truthy(&crate::memory::repeat::how_long_its_been(&[v_text.clone()])?) {
        v_theirs = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_theirs) {
            return Ok(v_theirs.clone());
        }
    }
    v_figure = self::_the_figure_the_answer_names(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_figure) {
        return Ok(v_figure.clone());
    }
    v_along = crate::memory::store_replies::_how_far_along(&[v_memory.clone(), crate::memory::store_replies::_bare(&[rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?])?])?;
    if rt::truthy(&v_along) {
        return Ok(v_along.clone());
    }
    v_theirs = crate::memory::repeat::asked_back(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_theirs) {
        return Ok(v_theirs.clone());
    }
    v_reply = crate::memory::store_replies::_the_store_reply(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(v_reply.clone());
    }
    v_reply = self::_the_places_are_written_as_names(&[v_reply.clone(), v_memory.clone()])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_WHOLE_ASK), "match", &[rt::lower(&rt::strip(&rt::str(&{ let o626 = v_text.clone(); if rt::truthy(&o626) { o626 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?) && !rt::truthy(&self::_asks_to_hear_it_again(&[v_text.clone(), v_memory.clone()])?)) {
        v_framed = crate::memory::again::instead(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_framed) {
            return Ok(v_framed.clone());
        }
    }
    return Ok(v_reply.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for the one turn where the same words are the answer: "what did you say earlier".
///
/// STYLE.md's rule is about answering twice, not about being asked twice: a person who asks to
/// hear the last answer again is handed it, and framing that as "Same answer, and it covers
/// this:" says the words were volunteered again rather than asked for.
pub fn _asks_to_hear_it_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r627: Result<(), rt::Exc> = 't627: {
        return Ok(rt::tr!('t627, crate::memory::store_replies::_repeat_ask(&[v_text.clone(), rt::tr!('t627, rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])), V::None])));
        Ok(())
    };
    if let Err(e627) = r627 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_to_hear_it_again: rt::Sig = rt::Sig { name: "_asks_to_hear_it_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a yes/no question about a person ("is he allergic to peanuts").
///
/// The question mark is not asked for. Most people type an ask about their son on a phone
/// without one, and "is he allergic to peanuts" filed peanuts on the son while the same line
/// with a "?" did not - the fault this guard exists for, in the one shape where a wrong stored
/// fact matters most. What makes the line an ask is the auxiliary at the front and a person
/// after it: "is my son", "does he", "can they" never open a statement. A word that is not a
/// person ("is it expensive", "is the boiler new") keeps the question mark it needs, because
/// those openings are also how a statement about the weather goes.
pub fn _asks_about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o628 = v_text.clone(); if rt::truthy(&o628) { o628 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_YES_NO_ASK), "match", &[v_line.clone()], &[])?)));
}
static SIG__asks_about_someone_else: rt::Sig = rt::Sig { name: "_asks_about_someone_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Remember that this turn put a fact about someone right, so the reply can say which one.
///
/// "my son is 7" then "sorry, i meant my son is 8" is a correction, and the store took it - it
/// had 7 and now has 8 - but nobody said so: the line was answered with "Thanks for telling me -
/// I'm here if you want to dig into any of that", which is the reply for news and tells the
/// person the correction did not land. Worse, "sorry, i meant my son is 8" carries the word
/// "sorry" and a relation, so it reached the row on how to word an apology and got advice about
/// apologising to him. A correction is answered with the fact, so this one is.
pub fn _note_a_corrected_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_entry = a[2].clone();
    let mut v_was = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_value = V::Undef;
    let mut v_before = V::Undef;
    if (!rt::isa(&v_was, &[B::dict]) || !rt::isa(&v_entry, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o629 = v_text.clone(); if rt::truthy(&o629) { o629 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_SAID_AGAIN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SORRY_OPENS_A_CORRECTION), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l631: for x630 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
        let w632 = x630;
        let u632 = rt::unpack(&w632, 2)?;
        v_kind = u632[0].clone();
        v_value = u632[1].clone();
        if (rt::contains(rt::k(K + 166), &v_kind)? || rt::contains(rt::k(K + 167), &v_value)?) {
            continue 'l631;
        }
        v_before = rt::get(&v_was, &v_kind)?;
        if (rt::contains(rt::k(K + 167), &v_before)? || rt::eq(&v_before, &v_value)) {
            continue 'l631;
        }
        let w636 = { let mut d633 = rt::Dict::default();
rt::dict_put(&mut d633, rt::k(K + 8 /* who */).clone(), rt::str(&{ let o634 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o634) { o634 } else { rt::k(K + 0 /*  */).clone() } }))?;
rt::dict_put(&mut d633, rt::k(K + 42 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d633, rt::k(K + 39 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d633, rt::k(K + 92 /* was */).clone(), v_before.clone())?;
rt::dict_put(&mut d633, rt::k(K + 36 /* said */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o635 = v_text.clone(); if rt::truthy(&o635) { o635 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d633) };
        rt::set_index(&v_memory, rt::k(K + 168 /* fact_fixed */), w636)?;
        return Ok(V::None);
    }
    Ok(V::None)
}
static SIG__note_a_corrected_fact: rt::Sig = rt::Sig { name: "_note_a_corrected_fact", params: &["memory", "text", "entry", "was"], positional: 4, vararg: false, kwarg: false };

/// Remember a correction that moves a fact from one person to another.
///
/// "my son is 9", then "sorry i meant my daughter is 9": the store filed the age on the
/// daughter, but the son kept his, so the chat ended up with two nine year olds and no word
/// said about it. The line also carries the word "sorry" and a relation, so it reached the row
/// on how to word an apology and the person who had just put a fact right was told to name what
/// they had done wrong. A correction that names another person takes the fact off the first one,
/// and the reply says which person it now belongs to.
///
/// Only the shape a correction is said in ("i meant", "sorry") counts, and only when a
/// different person already holds the same value: "my daughter is 9 too" is news about a second
/// child, not a correction, and it files both.
pub fn _note_a_fact_moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_entry = a[2].clone();
    let mut v_was = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_value = V::Undef;
    let mut v_hold = V::Undef;
    let mut v_other = V::Undef;
    if !rt::isa(&v_entry, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o637 = v_text.clone(); if rt::truthy(&o637) { o637 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_SAID_AGAIN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SORRY_OPENS_A_CORRECTION), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_who = rt::strip(&rt::str(&{ let o638 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o638) { o638 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 80 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 80 /* \\b */))?, v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    'l640: for x639 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
        let w641 = x639;
        let u641 = rt::unpack(&w641, 2)?;
        v_kind = u641[0].clone();
        v_value = u641[1].clone();
        if (rt::contains(rt::k(K + 166), &v_kind)? || rt::contains(rt::k(K + 167), &v_value)?) {
            continue 'l640;
        }
        if rt::isa(&v_value, &[B::list, B::dict]) {
            continue 'l640;
        }
        if (rt::isa(&v_was, &[B::dict]) && !rt::contains(rt::k(K + 167), &rt::get(&v_was, &v_kind)?)? && !rt::eq(&rt::get(&v_was, &v_kind)?, &v_value)) {
            continue 'l640;
        }
        v_hold = V::list({ let mut l642: Vec<V> = Vec::new();
        for x643 in rt::iter(&rt::call(&rt::g(n::G_others), &[v_memory.clone()], &[])?)? {
        let v_one = x643;
        if !(rt::isa(&v_one, &[B::dict]) && rt::truthy(&rt::get(&v_one, rt::k(K + 8 /* who */))?) && !rt::eq(&rt::get(&v_one, rt::k(K + 8 /* who */))?, &v_who) && rt::eq(&rt::get(&v_one, &v_kind)?, &v_value)) { continue; }
        l642.push(v_one.clone());
        }
l642 });
        if !rt::truthy(&v_hold) {
            continue 'l640;
        }
        v_other = rt::index(&v_hold, &V::Int(0))?;
        let w645 = { let mut d644 = rt::Dict::default();
rt::dict_put(&mut d644, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d644, rt::k(K + 169 /* was_who */).clone(), rt::str(&rt::get(&v_other, rt::k(K + 8 /* who */))?))?;
rt::dict_put(&mut d644, rt::k(K + 42 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d644, rt::k(K + 39 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d644, rt::k(K + 36 /* said */).clone(), v_said.clone())?;
V::dict(d644) };
        rt::set_index(&v_memory, rt::k(K + 170 /* fact_moved */), w645)?;
        let w646 = v_said.clone();
        rt::set_index(&v_memory, rt::k(K + 171 /* moved_to_who */), w646)?;
        let _ = rt::method(&v_other, "pop", &[v_kind.clone(), V::None], &[])?;
        return Ok(V::None);
    }
    Ok(V::None)
}
static SIG__note_a_fact_moved: rt::Sig = rt::Sig { name: "_note_a_fact_moved", params: &["memory", "text", "entry", "was"], positional: 4, vararg: false, kwarg: false };

/// Whether a line of theirs in this chat holds a word for this slot.
pub fn _a_word_for_the_slot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_attribute = a[1].clone();
    let mut v_pattern = V::Undef;
    v_pattern = rt::get(&rt::g(n::G_SLOT_WORDS), &rt::lower(&rt::str(&{ let o647 = v_attribute.clone(); if rt::truthy(&o647) { o647 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_pattern) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r648 = false;
    'g648: for x649 in rt::iter(&rt::call(&rt::g(n::G_recent), &[v_memory.clone(), V::Int(8)], &[])?)? {
    let v_turn = x649;
    if rt::truthy(&rt::method(&v_pattern, "search", &[rt::str(&{ let o650 = rt::get(&v_turn, rt::k(K + 40 /* user */))?; if rt::truthy(&o650) { o650 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) { r648 = true; break 'g648; }
    }
r648 }));
}
static SIG__a_word_for_the_slot: rt::Sig = rt::Sig { name: "_a_word_for_the_slot", params: &["memory", "attribute"], positional: 2, vararg: false, kwarg: false };

/// The direct ask and the slot a recall ask is about, or None.
///
/// Only a slot the person could have given in words is read this way, and only with a possessive
/// in front of it ("his name", "my budget"): "what did i say about the cake" and "what did i say
/// was wrong with it" are not asks about a slot, and they keep their own readers.
pub fn _the_ask_behind_the_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_wrapped = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_word = V::Undef;
    let mut v_attribute = V::Undef;
    let mut v_possessive = V::Undef;
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_slot_word = V::Undef;
    let mut v_only_slot = V::Undef;
    if !rt::isa(&v_low, &[B::str]) {
        return Ok(V::None);
    }
    v_wrapped = rt::method(&rt::g(n::G_RECALL_WRAPPER), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_wrapped) {
        return Ok(V::None);
    }
    v_rest = rt::b(B::re_sub, &[rt::k(K + 172 /* \\s+(?:was|is|were|are)\\s*$ */).clone(), rt::k(K + 0 /*  */).clone(), rt::strip(&rt::method(&v_wrapped, "group", &[rt::k(K + 127 /* rest */).clone()], &[])?)?], &[])?;
    v_said = rt::method(&rt::lower(&rt::method(&v_wrapped, "group", &[rt::k(K + 173 /* word */).clone()], &[])?)?, "replace", &[rt::k(K + 174 /*    */).clone(), rt::k(K + 5 /*   */).clone()], &[])?;
    v_slot = 'n651: {     for x652 in rt::iter(&rt::g(n::G_RECALL_SLOTS))? {
    let u653 = rt::unpack(&x652, 3)?;
    let v_pattern = u653[0].clone();
    let v_word = u653[1].clone();
    let v_name = u653[2].clone();
    if !rt::truthy(&rt::method(&v_pattern, "search", &[v_rest.clone()], &[])?) { continue; }
    break 'n651 V::tuple(vec![v_word.clone(), v_name.clone()]);
    }
V::None };
    if !rt::truthy(&v_slot) {
        return Ok(V::None);
    }
    let w654 = v_slot.clone();
    let u654 = rt::unpack(&w654, 2)?;
    v_word = u654[0].clone();
    v_attribute = u654[1].clone();
    v_possessive = rt::method(&rt::g(n::G_RECALL_POSSESSIVE), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 103 /* how old */).clone()], &[])?) {
        v_person = rt::lower(&rt::strip(&v_rest)?)?;
        if !rt::contains(&rt::g(n::G_SHE_OR_HE), &v_person)? {
            return Ok(V::None);
        }
        let w655 = rt::index(&rt::g(n::G_SHE_OR_HE), &v_person)?;
        let u655 = rt::unpack(&w655, 2)?;
        v_who = u655[0].clone();
        v_verb = u655[1].clone();
        return Ok(V::tuple(vec![rt::add(&rt::add(rt::k(K + 175 /* how old  */), &v_verb)?, &if rt::eq_str(&v_who, "i") { rt::k(K + 177 /*  i */).clone() } else { rt::add(rt::k(K + 5 /*   */), &v_who)? })?, rt::k(K + 52 /* age */).clone(), v_person.clone()]));
    }
    if !rt::truthy(&v_possessive) {
        return Ok(V::None);
    }
    v_person = rt::lower(&rt::method(&v_possessive, "group", &[rt::k(K + 178 /* poss */).clone()], &[])?)?;
    v_plain = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 179 /* \\b(?:was|is|were|are)\\b */).clone(), rt::k(K + 5 /*   */).clone(), v_rest.clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_plain) {
        return Ok(V::None);
    }
    v_word = if rt::eq_str(&v_attribute, "birthday") { rt::k(K + 181 /* when is  */).clone() } else { rt::k(K + 182 /* what is  */).clone() };
    v_slot_word = rt::method(&rt::g(n::G_RECALL_SLOTS_BY_POSSESSIVE), "match", &[v_plain.clone()], &[])?;
    v_only_slot = if rt::truthy(&v_slot_word) { rt::method(&v_slot_word, "group", &[rt::k(K + 183 /* attribute */).clone()], &[])? } else { V::None };
    return Ok(V::tuple(vec![rt::add(&v_word, &v_plain)?, { let o657 = v_only_slot.clone(); if rt::truthy(&o657) { o657 } else { { let o656 = v_attribute.clone(); if rt::truthy(&o656) { o656 } else { rt::k(K + 184 /* answer */).clone() } } } }, v_person.clone()]));
}
static SIG__the_ask_behind_the_recall: rt::Sig = rt::Sig { name: "_the_ask_behind_the_recall", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// Claim every line the store can answer - the bare "what do i do" included.
///
/// The arbiter reads one `TAKES_AS_IT_COMES` per module and the last `def` in the file is the one
/// it reads, so a hook written above this one is not read at all: its line goes unclaimed, and the
/// specialist rule hands it to whatever entry the topic fits. That is what happened to the store's
/// own readings for a while ("my son is 5" then "is my son 5", "he isnt allergic to nuts", a plan
/// asked about by "when"), which is why every reading now has a private name and is asked from
/// here, at the end of the file, rather than from a hook of its own.
///
/// The job ask is the last reading: the bare "what do i do" said right after the person gave their
/// job is the fact, whatever else read. The line names nothing, so the understanding engine hands
/// it the topic of the turn before, and a knowledge entry for that trade answers it: an answer
/// about the entryways into nursing, given to someone who already is one and only asked what they
/// do. The store's reading is the one that answers what they asked, and it wins the turn on this
/// line alone. False everywhere else - a turn later the same words ask about whatever the chat has
/// moved on to.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&rt::get(&v_memory, rt::k(K + 171 /* moved_to_who */))?, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_store_readings(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_told_about), "A_CALLBACK", &[v_text.clone(), v_memory.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_ask_about_how_it_went(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_callback_that_names_its_thing(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_reminded), "about_a_thing_they_said", &[v_text.clone(), v_memory.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_BARE_WHAT_I_DO), "match", &[crate::memory::store_replies::_bare(&[{ let o658 = rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])?; if rt::truthy(&o658) { o658 } else { v_text.clone() } }])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o659 = V::Bool(rt::truthy(&rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 15 /* job */))?)); if !rt::truthy(&o659) { o659 } else { crate::memory::store_replies::_the_job_was_just_said(&[v_memory.clone()])? } });
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The plan a when or what-time ask is about: the one that says its verb, and its name too.
///
/// Two plans can say the same verb - "meeting sam at 6 tomorrow" and "meeting jo at 8 on friday"
/// both say "meeting" - and the verb on its own answers "what time am I meeting sam" with jo's
/// hour, which is an answer about somebody the person did not ask about. The words the ask puts
/// after the verb are what tell the two plans apart, so a plan that names one of them wins.
/// When no plan names them the verb-only reading still stands: "when do I start" names nobody,
/// and "what time do I start work" keeps its answer even though the plan says "job".
pub fn _about_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plans = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_found = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_plan = V::Undef;
    v_named = rt::call(&rt::g(n::G_content), &[rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    if rt::truthy(&v_named) {
        'l661: for x660 in rt::iter(&rt::b(B::reversed, &[v_plans.clone()], &[])?)? {
            v_plan = x660;
            if (rt::truthy(&crate::memory::store_replies::_says_the_verb(&[v_plan.clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?])?) && { let mut r662 = false;
            'g662: for x663 in rt::iter(&v_named)? {
            let v_word = x663;
            if rt::truthy(&crate::memory::store_replies::_names_the_thing(&[v_plan.clone(), v_word.clone(), V::None])?) { r662 = true; break 'g662; }
            }
r662 }) {
                return Ok(v_plan.clone());
            }
        }
    }
    'l665: for x664 in rt::iter(&rt::b(B::reversed, &[v_plans.clone()], &[])?)? {
        v_plan = x664;
        if rt::truthy(&crate::memory::store_replies::_says_the_verb(&[v_plan.clone(), rt::method(&v_found, "group", &[V::Int(1)], &[])?])?) {
            return Ok(v_plan.clone());
        }
    }
    return Ok(V::None);
}
static SIG__about_the_verb: rt::Sig = rt::Sig { name: "_about_the_verb", params: &["plans", "low", "found"], positional: 3, vararg: false, kwarg: false };

/// Keep a food someone else will not eat against that person: "she hates mushrooms".
pub fn _remember_dislikes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named_here = a[2].clone();
    let mut v_food = V::Undef;
    let mut v_at = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    'l667: for x666 in rt::iter(&rt::method(&rt::g(n::G_guest), "found", &[v_text.clone()], &[])?)? {
        let w668 = x666;
        let u668 = rt::unpack(&w668, 2)?;
        v_food = u668[0].clone();
        v_at = u668[1].clone();
        let w669 = rt::method(&rt::g(n::G_extract), "subject", &[v_text.clone(), v_at.clone()], &[])?;
        let u669 = rt::unpack(&w669, 2)?;
        v_kind = u669[0].clone();
        v_who = u669[1].clone();
        if rt::eq_str(&v_kind, "user") {
            v_food = rt::method(&rt::g(n::G_guest), "plain", &[v_food.clone()], &[])?;
            if rt::truthy(&v_food) {
                let _ = rt::call(&rt::g(n::G_remember), &[v_memory.clone(), rt::k(K + 77 /* dislikes */).clone(), V::list(vec![v_food.clone()]), v_text.clone()], &[])?;
            }
            continue 'l667;
        }
        if !rt::eq_str(&v_kind, "other") {
            continue 'l667;
        }
        v_who = { let o670 = v_who.clone(); if rt::truthy(&o670) { o670 } else { rt::call(&rt::g(n::G__person_from_pronoun), &[v_text.clone(), v_memory.clone(), v_named_here.clone()], &[])? } };
        let _ = rt::call(&rt::g(n::G_remember_other), &[v_memory.clone(), { let mut d671 = rt::Dict::default();
rt::dict_put(&mut d671, rt::k(K + 8 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d671, rt::k(K + 77 /* dislikes */).clone(), V::list(vec![v_food.clone()]))?;
V::dict(d671) }, v_text.clone()], &[])?;
    }
    Ok(V::None)
}
static SIG__remember_dislikes: rt::Sig = rt::Sig { name: "_remember_dislikes", params: &["text", "memory", "named_here"], positional: 3, vararg: false, kwarg: false };

/// How they eat, said back when they ask: "You told me you're vegetarian."
///
/// The diet is kept on every line they say it in, so the answer is the fact and nothing else.
/// A diet stored as a negation comes back with its verb ("you don't eat meat"), because "you're
/// no meat" says nothing. What they cannot eat is not one key, though: "im coeliac" is a
/// condition and "im allergic to nuts" is an allergy, and a question about the fact is about
/// all of it - so the read says back whichever the store holds, and only when the line asks
/// about the fact (a line asking for a meal keeps its meal).
pub fn _diet_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_was = V::Undef;
    let mut v_diet = V::Undef;
    let mut v_left_out = V::Undef;
    let mut v_said_so = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_who = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_changed_from = V::Undef;
    let mut v_take_back = V::Undef;
    let mut v_gone = V::Undef;
    v_said = crate::memory::change::reported(&[v_low.clone(), rt::k(K + 63 /* diet */).clone()])?;
    if rt::truthy(&v_said) {
        v_was = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 63 /* diet */))?;
        if (rt::eq_str(&v_said, "changed") && rt::truthy(&v_was)) {
            let _ = rt::call(&rt::g(n::G_forget), &[v_memory.clone(), rt::k(K + 63 /* diet */).clone(), V::list(vec![v_was.clone()])], &[])?;
            let w672 = v_was.clone();
            rt::set_index(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 186 /* diet_changed */), w672)?;
        }
        return Ok(crate::memory::change::reply(&[v_said.clone(), rt::k(K + 63 /* diet */).clone(), v_was.clone()])?);
    }
    v_diet = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 63 /* diet */))?;
    if !rt::truthy(&v_diet) {
        if (rt::truthy(&rt::str(&{ let o673 = v_low.clone(); if rt::truthy(&o673) { o673 } else { rt::k(K + 0 /*  */).clone() } })) && !rt::truthy(&rt::method(&rt::unbound("DIET_FACT_ASK")?, "search", &[rt::str(&{ let o674 = v_low.clone(); if rt::truthy(&o674) { o674 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && rt::truthy(&rt::call(&rt::unbound("_food_facts")?, &[v_memory.clone()], &[])?)) {
            let w675 = rt::call(&rt::unbound("_what_a_dinner_has_to_leave_out")?, &[v_memory.clone()], &[])?;
            let u675 = rt::unpack(&w675, 2)?;
            v_left_out = u675[0].clone();
            v_said_so = u675[1].clone();
            if rt::truthy(&v_left_out) {
                return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 187 /* Nothing with  */), &rt::call(&rt::unbound("_say_a_list")?, &[v_left_out.clone()], &[])?)?, rt::k(K + 188 /*  in it —  */))?, &rt::method(rt::k(K + 26 /*  and  */), "join", &[v_said_so.clone()], &[])?)?, rt::k(K + 189))?);
            }
        }
        v_kept = rt::call(&rt::unbound("_food_facts")?, &[v_memory.clone()], &[])?;
        if rt::truthy(&v_kept) {
            return Ok(rt::add(&rt::add(rt::k(K + 190 /* You told me you're  */), &rt::call(&rt::unbound("_say_a_list")?, &[v_kept.clone()], &[])?)?, rt::k(K + 149 /* . */))?);
        }
        if rt::truthy(&rt::method(&rt::unbound("DIET_FACT_ASK")?, "search", &[rt::str(&{ let o676 = v_low.clone(); if rt::truthy(&o676) { o676 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
            v_kept = rt::call(&rt::unbound("_food_facts")?, &[v_memory.clone()], &[])?;
            if rt::truthy(&v_kept) {
                return Ok(rt::add(&rt::add(rt::k(K + 190 /* You told me you're  */), &rt::call(&rt::unbound("_say_a_list")?, &[v_kept.clone()], &[])?)?, rt::k(K + 149 /* . */))?);
            }
        }
        let w677 = rt::call(&rt::unbound("_other_fact")?, &[v_memory.clone(), rt::k(K + 63 /* diet */).clone()], &[])?;
        let u677 = rt::unpack(&w677, 2)?;
        v_who = u677[0].clone();
        v_theirs = u677[1].clone();
        if (rt::truthy(&v_theirs) && rt::truthy(&v_who)) {
            return Ok(rt::add(&rt::add(rt::k(K + 191), &v_who)?, rt::k(K + 192 /* 's. */))?);
        }
        v_changed_from = rt::get(&rt::call(&rt::g(n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 186 /* diet_changed */))?;
        if (rt::truthy(&v_changed_from) && rt::truthy(&rt::method(&rt::unbound("DIET_FACT_ASK")?, "search", &[rt::str(&{ let o678 = v_low.clone(); if rt::truthy(&o678) { o678 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
            v_was = rt::strip(&rt::str(&v_changed_from))?;
            v_was = if rt::truthy(&rt::method(&rt::lower(&v_was)?, "startswith", &[rt::k(K + 74 /* no  */).clone()], &[])?) { rt::add(rt::k(K + 193 /* not eating  */), &rt::slice(&v_was, &V::Int(3), &V::None, &V::None)?)? } else { rt::add(rt::k(K + 194 /* being  */), &rt::call(&rt::unbound("_diet_words")?, &[v_was.clone()], &[])?)? };
            return Ok(rt::add(&rt::add(rt::k(K + 195 /* You told me your diet had changed from  */), &v_was)?, rt::k(K + 196 /* . What is it now? */))?);
        }
        let w679 = rt::call(&rt::unbound("_the_take_back")?, &[v_memory.clone(), rt::k(K + 63 /* diet */).clone()], &[])?;
        let u679 = rt::unpack(&w679, 2)?;
        v_take_back = u679[0].clone();
        v_gone = u679[1].clone();
        if rt::truthy(&v_gone) {
            return Ok(rt::call(&rt::unbound("_a_take_back_said_back")?, &[v_take_back.clone(), v_gone.clone()], &[])?);
        }
        if (rt::truthy(&rt::method(&rt::unbound("MEAL_WANTED")?, "search", &[rt::str(&{ let o680 = v_low.clone(); if rt::truthy(&o680) { o680 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && !rt::truthy(&rt::method(&rt::unbound("DIET_FACT_ASK")?, "search", &[rt::str(&{ let o681 = v_low.clone(); if rt::truthy(&o681) { o681 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
            return Ok(V::None);
        }
        return Ok(rt::call(&rt::unbound("_deny")?, &[v_memory.clone(), rt::k(K + 63 /* diet */).clone(), rt::k(K + 197 /* You haven't told me about your diet. */).clone()], &[("own", rt::unbound("_their_own_diet")?)])?);
    }
    v_diet = rt::str(&v_diet);
    if (rt::truthy(&rt::method(&rt::unbound("MEAL_WANTED")?, "search", &[rt::str(&{ let o682 = v_low.clone(); if rt::truthy(&o682) { o682 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && !rt::truthy(&rt::method(&rt::unbound("DIET_FACT_ASK")?, "search", &[rt::str(&{ let o683 = v_low.clone(); if rt::truthy(&o683) { o683 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        let w684 = rt::call(&rt::unbound("_what_a_dinner_has_to_leave_out")?, &[v_memory.clone()], &[])?;
        let u684 = rt::unpack(&w684, 2)?;
        v_left_out = u684[0].clone();
        v_said_so = u684[1].clone();
        if rt::truthy(&v_left_out) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 187 /* Nothing with  */), &rt::call(&rt::unbound("_say_a_list")?, &[v_left_out.clone()], &[])?)?, rt::k(K + 188 /*  in it —  */))?, &rt::method(rt::k(K + 26 /*  and  */), "join", &[v_said_so.clone()], &[])?)?, rt::k(K + 189))?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_diet, "startswith", &[rt::k(K + 74 /* no  */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 198 /* You told me you don't  */), &rt::call(&rt::unbound("_diet_how")?, &[v_diet.clone()], &[])?)?, rt::k(K + 5 /*   */))?, &rt::slice(&v_diet, &V::Int(3), &V::None, &V::None)?)?, rt::k(K + 149 /* . */))?);
    }
    if rt::contains(&rt::unbound("WAY_OF_EATING")?, &v_diet)? {
        return Ok(rt::add(&rt::add(rt::k(K + 190 /* You told me you're  */), &rt::call(&rt::unbound("_diet_words")?, &[v_diet.clone()], &[])?)?, rt::k(K + 149 /* . */))?);
    }
    if rt::contains(&rt::unbound("PLAN_DIETS")?, &v_diet)? {
        return Ok(rt::add(&rt::add(rt::k(K + 199 /* You told me you're doing  */), &rt::call(&rt::unbound("_diet_words")?, &[v_diet.clone()], &[])?)?, rt::k(K + 149 /* . */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 190 /* You told me you're  */), &v_diet)?, rt::k(K + 149 /* . */))?);
}
static SIG__diet_reply: rt::Sig = rt::Sig { name: "_diet_reply", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// True when the thing a callback names is one of the facts the store keeps.
pub fn _a_fact_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_after = V::Undef;
    let mut v_words = V::Undef;
    v_after = rt::b(B::re_search, &[rt::k(K + 200 /* \\babout\\b\\s+(.+)$ */).clone(), { let o685 = v_low.clone(); if rt::truthy(&o685) { o685 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 201 /* [a-z]+ */).clone(), rt::lower(&if rt::truthy(&v_after) { rt::method(&v_after, "group", &[V::Int(1)], &[])? } else { rt::k(K + 0 /*  */).clone() })?], &[])?], &[])?;
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G_FACT_WORDS))?));
}
static SIG__a_fact_word: rt::Sig = rt::Sig { name: "_a_fact_word", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about the conversation and names the thing it asks about.
///
/// "what have i been saying about the boiler" is a recap by name (`_about_this_chat`, the reading
/// the store answers with) and the name is what makes it about that thing rather than the chat as
/// a whole (`_names_its_thing`). Both, because either on its own is too wide for a claim: a line
/// that names nothing is the chat's own topic, and a line that names a boiler is not a recap
/// unless the store read it as one.
pub fn _a_callback_that_names_its_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    let r686: Result<(), rt::Exc> = 't686: {
        v_low = rt::tr!('t686, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t686, rt::split(&rt::tr!('t686, rt::lower(&v_text))))], &[]));
        return Ok(V::Bool((rt::truthy(&rt::tr!('t686, crate::memory::store_replies::_names_its_thing(&[v_low.clone()]))) && rt::truthy(&rt::tr!('t686, crate::memory::store_replies::_about_this_chat(&[v_text.clone(), v_memory.clone()]))))));
        Ok(())
    };
    if let Err(e686) = r686 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_callback_that_names_its_thing: rt::Sig = rt::Sig { name: "_a_callback_that_names_its_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The store's answer to a pointer with nothing behind it, or None when it is not that line.
///
/// "same as before" as the first thing in a chat is not a request the store can answer from what
/// it holds, and it is not small talk either: it is the person picking up a conversation that is
/// not there. Saying that plainly is the answer, and it is the same answer NOTHING_STARTED gives
/// to "what have we talked about" - so a chat that opens this way gets a line that names the
/// missing thing and asks for it, not a welcome and not a receipt.
pub fn _points_back_at_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_thread), "points_back", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_thread), "nothing_said", &[v_memory.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::memory::store_replies::_vary(&[rt::g(n::G_POINTS_BACK_NOTHING), v_memory.clone()])?);
}
static SIG__points_back_at_nothing: rt::Sig = rt::Sig { name: "_points_back_at_nothing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The store's answer to "what was it i was worried about" with nothing said, or None.
///
/// The line names no slot and no fact: it asks the chat to give back something that was never
/// put in it. The readers below all want a thing to look for, so none of them reads it, and it
/// fell through to the chatter band as a line about a worry.
pub fn _a_recall_about_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_thread), "asks_what_i_said", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_thread), "nothing_said", &[v_memory.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::memory::store_replies::_vary(&[rt::g(n::G_WHAT_I_SAID_NOTHING), v_memory.clone()])?);
}
static SIG__a_recall_about_nothing: rt::Sig = rt::Sig { name: "_a_recall_about_nothing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when what follows a recall ask names no thing of its own.
pub fn _names_nothing_in_a_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 201 /* [a-z]+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o687 = v_rest.clone(); if rt::truthy(&o687) { o687 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 202 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l688: Vec<V> = Vec::new();
    for x689 in rt::iter(&v_words)? {
    let v_word = x689;
    if !!rt::contains(&rt::g(n::G_RECALL_NAMES_NOTHING), &v_word)? { continue; }
    l688.push(v_word.clone());
    }
l688 }))));
}
static SIG__names_nothing_in_a_recall: rt::Sig = rt::Sig { name: "_names_nothing_in_a_recall", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The store's answer to "what did i say about it" with nothing said, or None.
///
/// The recall frame - "what did i say", "what did i say about that", "what did i say i lost" -
/// is the ask for their own words, and it is that whatever the frame is filled with. The "it"
/// or the "that" inside it is not a thing the chat could name: the person is asking what they
/// themselves said, so there is nothing to give them, and saying that is the answer.
///
/// Read before the pointer asks, because the pointer reader looked at the same "it" and answered
/// a request for the chat's own words as if the person had asked a question about a subject
/// ("Nothing said yet for that to be: tell me the thing itself..."). A rule-out, not a new pool:
/// it hands back the same WHAT_I_SAID_NOTHING line the feelings recall gets.
pub fn _a_recall_frame_about_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_wrapped_low = V::Undef;
    let mut v_another = V::Undef;
    let mut v_wrapped = V::Undef;
    let mut v_rest = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_thread), "nothing_said", &[v_memory.clone()], &[])?) {
        return Ok(V::None);
    }
    v_low = rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o690 = v_text.clone(); if rt::truthy(&o690) { o690 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 202 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 203 /*  .!?, */).clone()], &[])?;
    v_wrapped_low = rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o691 = v_text.clone(); if rt::truthy(&o691) { o691 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 203 /*  .!?, */).clone()], &[])?;
    v_another = rt::method(&rt::g(n::G_A_RECALL_IN_ANOTHER_SHAPE), "match", &[v_wrapped_low.clone()], &[])?;
    if (rt::truthy(&v_another) && rt::truthy(&self::_names_nothing_in_a_recall(&[rt::slice(&v_wrapped_low, &rt::method(&v_another, "end", &[], &[])?, &V::None, &V::None)?])?)) {
        return Ok(crate::memory::store_replies::_vary(&[rt::g(n::G_WHAT_I_SAID_NOTHING), v_memory.clone()])?);
    }
    v_wrapped = rt::method(&rt::g(n::G_RECALL_WRAPPER), "match", &[v_wrapped_low.clone()], &[])?;
    if !rt::truthy(&v_wrapped) {
        return Ok(V::None);
    }
    v_rest = rt::method(&v_wrapped, "group", &[rt::k(K + 127 /* rest */).clone()], &[])?;
    if (!rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_thread), "POINTING_WORD")?, "search", &[v_rest.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 201 /* [a-z]+ */).clone(), v_rest.clone()], &[])?)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    return Ok(crate::memory::store_replies::_vary(&[rt::g(n::G_WHAT_I_SAID_NOTHING), v_memory.clone()])?);
}
static SIG__a_recall_frame_about_nothing: rt::Sig = rt::Sig { name: "_a_recall_frame_about_nothing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The store's answer to an ask about nothing at all, or None when it is not that line.
///
/// "how do i do it" as the first line of a chat names one thing - the "it" - and the chat holds
/// nothing it can be. Nothing below reads the line: no fact is asked for, no plan is stated, so
/// the turn went to a search hedge over a question the person could be helped with in one line.
/// The same goes for "do that again" and "is it worth it". The answer says the thing is missing
/// and asks for it, which is what a friend does with a question whose subject they never heard.
pub fn _an_ask_about_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_thread), "points_at_a_word_alone", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_thread), "nothing_said", &[v_memory.clone()], &[])?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback::_points_at_nothing(&[v_text.clone(), v_memory.clone(), rt::default(crate::compose::fallback::n::G__points_at_nothing, 2)])?) {
        return Ok(V::None);
    }
    return Ok(crate::memory::store_replies::_vary(&[rt::g(n::G_POINTING_WORD_NOTHING), v_memory.clone()])?);
}
static SIG__an_ask_about_nothing: rt::Sig = rt::Sig { name: "_an_ask_about_nothing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The last thing they asked about the bot, as a sentence, when that is all they have said.
///
/// A chat that opens "are you a real person" and then asks what we have talked about has nothing
/// of theirs to go back over - but "nothing yet" is not true either, because they asked something.
/// The question is said back in their own words ("whether I am a real person") as the one thing
/// the chat has covered, which is what a friend would say.
pub fn _the_last_ask_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_asked = V::Undef;
    'l693: for x692 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[rt::method(&rt::g(n::G_thread), "user_lines", &[v_memory.clone()], &[])?], &[])?], &[])?)? {
        let w694 = x692;
        let u694 = rt::unpack(&w694, 2)?;
        v_text = u694[0].clone();
        v_reading = u694[1].clone();
        if !(rt::isa(&v_reading, &[B::dict]) && rt::truthy(&rt::get(&v_reading, rt::k(K + 204 /* about_bot */))?)) {
            return Ok(V::None);
        }
        v_asked = rt::method(&rt::g(n::G_thread), "restate", &[v_text.clone()], &[])?;
        if rt::truthy(&v_asked) {
            return Ok(v_asked.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_last_ask_about_the_bot: rt::Sig = rt::Sig { name: "_the_last_ask_about_the_bot", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The move of an answer whose own length is the largest one that still fits `room`.
///
/// The largest that fits, not the shortest: somebody with 20 minutes wants the twenty-minute way
/// of doing it, not the two-minute half of a paragraph that is about something else.
pub fn _fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_room = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_best_seconds = V::Undef;
    let mut v_names = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_part = V::Undef;
    let mut v_took = V::Undef;
    let p695_0 = V::None;
    let p695_1 = V::Int(-1);
    v_best = p695_0;
    v_best_seconds = p695_1;
    v_names = crate::memory::store_replies::_names_minutes(&[v_answer.clone()])?;
    'l697: for x696 in rt::iter(&crate::memory::store_replies::_sentences(&[v_answer.clone()])?)? {
        v_sentence = x696;
        'l699: for x698 in rt::iter(&crate::memory::store_replies::_halves(&[v_sentence.clone()])?)? {
            v_part = x698;
            v_took = crate::memory::store_replies::_longest(&[v_part.clone(), v_names.clone()])?;
            if (rt::is_none(&v_took) || rt::gt(&v_took, &v_room)? || !rt::truthy(&crate::memory::store_replies::_says_something(&[v_part.clone()])?)) {
                continue 'l699;
            }
            if rt::gt(&v_took, &v_best_seconds)? {
                let p700_0 = v_part.clone();
                let p700_1 = v_took.clone();
                v_best = p700_0;
                v_best_seconds = p700_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__fits: rt::Sig = rt::Sig { name: "_fits", params: &["answer", "room"], positional: 2, vararg: false, kwarg: false };

/// True when the whole line asks whether the last thing they said was taken in.
pub fn _asks_whether_we_followed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = crate::memory::store_replies::_plain_line(&[if rt::isa(&v_memory, &[B::dict]) { rt::call(&rt::g(n::G__folded), &[v_text.clone(), v_memory.clone()], &[])? } else { v_text.clone() }])?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) {
        v_low = rt::strip(&rt::slice(&v_low, &V::None, &V::Int(-1), &V::None)?)?;
    }
    if rt::truthy(&crate::memory::store_replies::_reads_as_the_invitation(&[v_low.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CHECK_FOLLOWED), "match", &[v_low.clone()], &[])?)));
}
static SIG__asks_whether_we_followed: rt::Sig = rt::Sig { name: "_asks_whether_we_followed", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this is a question about how many the person's own group is, and the number is kept.
///
/// The ask has to be about the group itself - "how many of us", "how many people are there",
/// "how big is my family" - and never about how many are going somewhere ("how many of us are
/// going to the park"), which `counts.GROUP_ASK` already tells apart. Nothing is claimed unless
/// the store actually holds a size, so a "how many people" with nothing said before it keeps
/// whatever answer the line has of its own.
pub fn _the_group_size_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o701 = v_text.clone(); if rt::truthy(&o701) { o701 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !(rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_how_many), "GROUP_ASK")?, "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_how_many), "BARE_COUNT_ASK")?, "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_how_many), "answer", &[v_text.clone(), v_memory.clone()], &[])?)));
}
static SIG__the_group_size_ask: rt::Sig = rt::Sig { name: "_the_group_size_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_with_a_tail, rt::import_from(crate::compose::recall::ID, "with_a_tail")?);
    rt::gset(n::G_content, rt::import_from(crate::memory::ID, "content")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::ID, "current")?);
    rt::gset(n::G_forget, rt::import_from(crate::memory::ID, "forget")?);
    rt::gset(n::G_forms, rt::import_from(crate::memory::ID, "forms")?);
    rt::gset(n::G_is_follow_up, rt::import_from(crate::memory::ID, "is_follow_up")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::ID, "keywords")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_last_module, rt::import_from(crate::memory::ID, "last_module")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_log, rt::import_from(crate::memory::ID, "log")?);
    rt::gset(n::G_name, rt::import_from(crate::memory::ID, "name")?);
    rt::gset(n::G_note, rt::import_from(crate::memory::ID, "note")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::ID, "others")?);
    rt::gset(n::G_plan_line, rt::import_from(crate::memory::ID, "plan_line")?);
    rt::gset(n::G_plan_sentence, rt::import_from(crate::memory::ID, "plan_sentence")?);
    rt::gset(n::G_recent, rt::import_from(crate::memory::ID, "recent")?);
    rt::gset(n::G_remember, rt::import_from(crate::memory::ID, "remember")?);
    rt::gset(n::G_remember_answer, rt::import_from(crate::memory::ID, "remember_answer")?);
    rt::gset(n::G_remember_other, rt::import_from(crate::memory::ID, "remember_other")?);
    rt::gset(n::G_resumed, rt::import_from(crate::memory::ID, "resumed")?);
    rt::gset(n::G_return_target, rt::import_from(crate::memory::ID, "return_target")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::ID, "stem")?);
    rt::gset(n::G_thread, rt::import_from(crate::memory::ID, "thread")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_you, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_A_QUESTION_ASKED, rt::import_from(crate::memory::places::ID, "A_QUESTION_ASKED")?);
    rt::gset(n::G_NOT_A_PLACE_VALUE, rt::import_from(crate::memory::places::ID, "NOT_A_PLACE_VALUE")?);
    rt::gset(n::G_OTHER_PLACE, rt::import_from(crate::memory::places::ID, "OTHER_PLACE")?);
    rt::gset(n::G_OTHER_PLACE_PRONOUN, rt::import_from(crate::memory::places::ID, "OTHER_PLACE_PRONOUN")?);
    rt::gset(n::G_PLACE_ENDS, rt::import_from(crate::memory::places::ID, "PLACE_ENDS")?);
    rt::gset(n::G__a_place, rt::import_from(crate::memory::places::ID, "_a_place")?);
    rt::gset(n::G__a_town_moved, rt::import_from(crate::memory::places::ID, "_a_town_moved")?);
    rt::gset(n::G__asked_person, rt::import_from(crate::memory::places::ID, "_asked_person")?);
    rt::gset(n::G__other_place, rt::import_from(crate::memory::places::ID, "_other_place")?);
    rt::gset(n::G__said_places, rt::import_from(crate::memory::places::ID, "_said_places")?);
    rt::gset(n::G__the_place_alone, rt::import_from(crate::memory::places::ID, "_the_place_alone")?);
    rt::gset(n::G_a_change, rt::import_from(crate::memory::ID, "change")?);
    rt::gset(n::G_a_reason, rt::import_from(crate::memory::ID, "cause")?);
    rt::gset(n::G__spoken_as_numbers, rt::import_from(crate::memory::spoken::ID, "_spoken_as_numbers")?);
    rt::gset(n::G_pending, rt::import_from(crate::memory::ID, "pending")?);
    rt::gset(n::G_second_half, rt::import_from(crate::memory::ID, "another")?);
    rt::gset(n::G_choose, rt::import_from(crate::memory::ID, "choice")?);
    rt::gset(n::G_condition, rt::import_from(crate::memory::ID, "condition")?);
    rt::gset(n::G_decided, rt::import_from(crate::memory::ID, "decided")?);
    rt::gset(n::G_company, rt::import_from(crate::memory::ID, "company")?);
    rt::gset(n::G_spent, rt::import_from(crate::memory::ID, "spent")?);
    rt::gset(n::G_family_name, rt::import_from(crate::memory::ID, "surname")?);
    rt::gset(n::G_without_filler, rt::import_from(crate::memory::filler::ID, "without_filler")?);
    rt::gset(n::G_without_the_end_shrug, rt::import_from(crate::memory::filler::ID, "without_the_end_shrug")?);
    rt::gset(n::G_guest, rt::import_from(crate::memory::ID, "guest")?);
    rt::gset(n::G_plans, rt::import_from(crate::memory::ID, "plans")?);
    rt::gset(n::G_carries_a_name, rt::import_from(crate::memory::named::ID, "carries_a_name")?);
    rt::gset(n::G_ASKS_ABOUT_A_TASTE, rt::import_from(crate::memory::taste::ID, "ASKS_ABOUT_A_TASTE")?);
    rt::gset(n::G_ASKS_FOR_TASTES, rt::import_from(crate::memory::taste::ID, "ASKS_FOR_TASTES")?);
    rt::gset(n::G_TASTE_ASKED_ABOUT, rt::import_from(crate::memory::taste::ID, "TASTE_ASKED_ABOUT")?);
    rt::gset(n::G_read_tastes, rt::import_from(crate::memory::taste::ID, "read_all")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_cooking, rt::import_from(crate::knowledge::ID, "cooking")?);
    rt::gset(n::G_units, rt::import_from(crate::knowledge::ID, "units")?);
    rt::gset(n::G_solve, rt::import_from(crate::knowledge::maths::ID, "solve")?);
    rt::gset(n::G_how_many, rt::import_from(crate::memory::ID, "counts")?);
    rt::gset(n::G_rates_reader, rt::import_from(crate::memory::ID, "rates")?);
    rt::gset(n::G__keep_the_times, rt::import_from(crate::memory::times::ID, "keep")?);
    rt::gset(n::G__the_time_they_said, rt::import_from(crate::memory::times::ID, "answer")?);
    rt::gset(n::G__a_plain_time_ask, rt::import_from(crate::memory::times::ID, "is_a_time_ask")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_narrow, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_hours_after, rt::import_from(crate::memory::ID, "hours")?);
    rt::gset(n::G_named_thing, rt::import_from(crate::memory::ID, "named")?);
    rt::gset(n::G_recall, rt::import_from(crate::memory::ID, "recall")?);
    rt::gset(n::G_reminded, rt::import_from(crate::memory::ID, "reminded")?);
    rt::gset(n::G_about_the_choice, rt::import_from(crate::memory::ID, "carry")?);
    rt::gset(n::G_resize, rt::import_from(crate::memory::ID, "resize")?);
    rt::gset(n::G_turned_down, rt::import_from(crate::memory::ID, "reject")?);
    rt::gset(n::G_a_repair, rt::import_from(crate::memory::ID, "repair")?);
    rt::gset(n::G_told_about, rt::import_from(crate::memory::ID, "told")?);
    rt::gset(n::G_a_hurting_part, rt::import_from(crate::memory::ID, "whathurts")?);
    rt::gset(n::G_already_answer, rt::import_from(crate::memory::when::ID, "already_answer")?);
    rt::gset(n::G_asks_what_today_is, rt::import_from(crate::memory::when::ID, "asks_what_today_is")?);
    rt::gset(n::G_the_part_asked, rt::import_from(crate::memory::when::ID, "the_part_asked")?);
    rt::gset(n::G_until_answer, rt::import_from(crate::memory::when::ID, "until_answer")?);
    rt::gset(n::G_when_answer, rt::import_from(crate::memory::when::ID, "when_answer")?);
    rt::gset(n::G_ACKS, rt::import_from(crate::memory::topics::ID, "ACKS")?);
    rt::gset(n::G_GREET, rt::import_from(crate::memory::topics::ID, "GREET")?);
    rt::gset(n::G_STOPWORDS, rt::import_from(crate::memory::topics::ID, "STOPWORDS")?);
    rt::gset(n::G__topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G__HEDGE, rt::import_from(crate::memory::repeat::ID, "HEDGE")?);
    rt::gset(n::G_repeat_the_line, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_topic_subject, rt::import_from(crate::memory::topics::ID, "subject")?);
    rt::gset(n::G__about_the_chat, rt::import_from(crate::memory::thread::ID, "about")?);
    rt::gset(n::G_breeds, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_fix_typo, rt::import_from(crate::understanding::normalize::ID, "fix_typo")?);
    rt::gset(n::G_normalise, rt::import_from(crate::understanding::normalize::ID, "normalise")?);
    rt::gset(n::G_the_manners_question, rt::import_from(crate::understanding::kinds::ID, "the_manners_question")?);
    rt::gset(n::G_PLACES, rt::import_from(crate::understanding::topics::ID, "PLACES")?);
    rt::gset(n::G_PRIORITY, rt::import_from(crate::memory::store_lines::ID, "PRIORITY")?);
    rt::gset(n::G_ANSWERS, rt::import_from(crate::memory::store_lines::ID, "ANSWERS")?);
    rt::gset(n::G_RECALL_HINTS, rt::import_from(crate::memory::store_lines::ID, "RECALL_HINTS")?);
    rt::gset(n::G_SELF, rt::import_from(crate::memory::store_lines::ID, "SELF")?);
    rt::gset(n::G_NOT_THE_PLAN, rt::import_from(crate::memory::store_lines::ID, "NOT_THE_PLAN")?);
    rt::gset(n::G_NOT_ON_A_MEDIUM, rt::import_from(crate::memory::store_lines::ID, "NOT_ON_A_MEDIUM")?);
    rt::gset(n::G_REPEAT_ADVERB, rt::import_from(crate::memory::store_lines::ID, "REPEAT_ADVERB")?);
    rt::gset(n::G_LIMITS, rt::import_from(crate::memory::store_lines::ID, "LIMITS")?);
    rt::gset(n::G_DENIAL_SAY, rt::import_from(crate::memory::store_lines::ID, "DENIAL_SAY")?);
    rt::gset(n::G_CORRECTED_SAY, rt::import_from(crate::memory::store_lines::ID, "CORRECTED_SAY")?);
    rt::gset(n::G_RETRACT_SAY, rt::import_from(crate::memory::store_lines::ID, "RETRACT_SAY")?);
    rt::gset(n::G_NOT_RETRACTED, rt::import_from(crate::memory::store_lines::ID, "NOT_RETRACTED")?);
    rt::gset(n::G__FACT_SLOT, rt::import_from(crate::memory::store_lines::ID, "_FACT_SLOT")?);
    rt::gset(n::G_PET_AGE_FIX_WORDS, rt::import_from(crate::memory::store_lines::ID, "PET_AGE_FIX_WORDS")?);
    rt::gset(n::G_OTHER_SAID, rt::import_from(crate::memory::store_lines::ID, "OTHER_SAID")?);
    rt::gset(n::G_OTHER_KIND_SAY, rt::import_from(crate::memory::store_lines::ID, "OTHER_KIND_SAY")?);
    rt::gset(n::G_AGE_FIX_WORDS, rt::import_from(crate::memory::store_lines::ID, "AGE_FIX_WORDS")?);
    rt::gset(n::G_NAME_FIX_WORDS, rt::import_from(crate::memory::store_lines::ID, "NAME_FIX_WORDS")?);
    rt::gset(n::G_NAME_GIVEN_WORDS, rt::import_from(crate::memory::store_lines::ID, "NAME_GIVEN_WORDS")?);
    rt::gset(n::G_UNIT_FAMILY, rt::import_from(crate::memory::store_lines::ID, "UNIT_FAMILY")?);
    rt::gset(n::G_FACT_FAMILY, rt::import_from(crate::memory::store_lines::ID, "FACT_FAMILY")?);
    rt::gset(n::G_NOT_A_UNIT, rt::import_from(crate::memory::store_lines::ID, "NOT_A_UNIT")?);
    rt::gset(n::G_AMOUNT_WORD, rt::import_from(crate::memory::store_lines::ID, "AMOUNT_WORD")?);
    rt::gset(n::G_SPELLING_APART, rt::import_from(crate::memory::store_lines::ID, "SPELLING_APART")?);
    rt::gset(n::G_CORRECTION_SAY_DROP, rt::import_from(crate::memory::store_lines::ID, "CORRECTION_SAY_DROP")?);
    rt::gset(n::G_DROP_LISTS, rt::import_from(crate::memory::store_lines::ID, "DROP_LISTS")?);
    rt::gset(n::G_CORRECTION_SAY, rt::import_from(crate::memory::store_lines::ID, "CORRECTION_SAY")?);
    rt::gset(n::G_CORRECTION_SAY_PAIR, rt::import_from(crate::memory::store_lines::ID, "CORRECTION_SAY_PAIR")?);
    rt::gset(n::G_PET_RENAMED_SAY, rt::import_from(crate::memory::store_lines::ID, "PET_RENAMED_SAY")?);
    rt::gset(n::G_BARE_ECHO_ONLY, rt::import_from(crate::memory::store_lines::ID, "BARE_ECHO_ONLY")?);
    rt::gset(n::G_CORRECTION_BACK, rt::import_from(crate::memory::store_lines::ID, "CORRECTION_BACK")?);
    rt::gset(n::G_AT_TIME_VALUE, rt::import_from(crate::memory::store_lines::ID, "AT_TIME_VALUE")?);
    rt::gset(n::G_KIN_ASK, rt::import_from(crate::memory::store_lines::ID, "KIN_ASK")?);
    rt::gset(n::G_IN_LAW_AFTER_TEXT, rt::import_from(crate::memory::store_lines::ID, "IN_LAW_AFTER_TEXT")?);
    rt::gset(n::G_PRONOUN_FITS, rt::import_from(crate::memory::store_lines::ID, "PRONOUN_FITS")?);
    rt::gset(n::G_CHILD_RELATIONS, rt::import_from(crate::memory::store_lines::ID, "CHILD_RELATIONS")?);
    rt::gset(n::G__ABOUT_WHO, rt::import_from(crate::memory::store_lines::ID, "_ABOUT_WHO")?);
    rt::gset(n::G_CHILD, rt::import_from(crate::memory::store_lines::ID, "CHILD")?);
    rt::gset(n::G_CHILD_OF, rt::import_from(crate::memory::store_lines::ID, "CHILD_OF")?);
    rt::gset(n::G_FAMILY_GROUP, rt::import_from(crate::memory::store_lines::ID, "FAMILY_GROUP")?);
    rt::gset(n::G_FOOD_PHRASES, rt::import_from(crate::memory::store_lines::ID, "FOOD_PHRASES")?);
    rt::gset(n::G_ADVICE_MODULES, rt::import_from(crate::memory::store_lines::ID, "ADVICE_MODULES")?);
    rt::gset(n::G_SLOT_KEY, rt::import_from(crate::memory::store_lines::ID, "SLOT_KEY")?);
    rt::gset(n::G_BARE_SLOTS, rt::import_from(crate::memory::store_lines::ID, "BARE_SLOTS")?);
    rt::gset(n::G_WHERE_ASK, rt::import_from(crate::memory::store_lines::ID, "WHERE_ASK")?);
    rt::gset(n::G_KIN, rt::import_from(crate::memory::store_lines::ID, "KIN")?);
    rt::gset(n::G_BAD_NEWS, rt::import_from(crate::memory::store_lines::ID, "BAD_NEWS")?);
    rt::gset(n::G__UNIT_SAID, rt::import_from(crate::memory::store_lines::ID, "_UNIT_SAID")?);
    rt::gset(n::G__AMOUNTS, rt::import_from(crate::memory::store_lines::ID, "_AMOUNTS")?);
    rt::gset(n::G__AMOUNT_WORDS, rt::import_from(crate::memory::store_lines::ID, "_AMOUNT_WORDS")?);
    rt::gset(n::G__COUNT_WORD, rt::import_from(crate::memory::store_lines::ID, "_COUNT_WORD")?);
    rt::gset(n::G__CONVERT, rt::import_from(crate::memory::store_lines::ID, "_CONVERT")?);
    rt::gset(n::G__WEEKLY, rt::import_from(crate::memory::store_lines::ID, "_WEEKLY")?);
    rt::gset(n::G_FIGURE_UNITS, rt::import_from(crate::memory::store_lines::ID, "FIGURE_UNITS")?);
    rt::gset(n::G_FIGURE_TIME, rt::import_from(crate::memory::store_lines::ID, "FIGURE_TIME")?);
    rt::gset(n::G_FIGURE_NUMBER, rt::import_from(crate::memory::store_lines::ID, "FIGURE_NUMBER")?);
    rt::gset(n::G_FIGURE_QUALIFIER, rt::import_from(crate::memory::store_lines::ID, "FIGURE_QUALIFIER")?);
    rt::gset(n::G_LOOK_BACK_FIGURE, rt::import_from(crate::memory::store_lines::ID, "LOOK_BACK_FIGURE")?);
    rt::gset(n::G_FIGURE_ANSWER_LEN, rt::import_from(crate::memory::store_lines::ID, "FIGURE_ANSWER_LEN")?);
    rt::gset(n::G_COUNT_WORD, rt::import_from(crate::memory::store_lines::ID, "COUNT_WORD")?);
    rt::gset(n::G_PLACE_NOT, rt::import_from(crate::memory::store_lines::ID, "PLACE_NOT")?);
    rt::gset(n::G_TURNED, rt::import_from(crate::memory::store_lines::ID, "TURNED")?);
    rt::gset(n::G_PART_HELD, rt::import_from(crate::memory::store_lines::ID, "PART_HELD")?);
    rt::gset(n::G_PART_KEYS, rt::import_from(crate::memory::store_lines::ID, "PART_KEYS")?);
    rt::gset(n::G_KEPT_THINGS, rt::import_from(crate::memory::store_lines::ID, "KEPT_THINGS")?);
    rt::gset(n::G_NAMED_BY, rt::import_from(crate::memory::store_lines::ID, "NAMED_BY")?);
    rt::gset(n::G_RESTATED_KEYS, rt::import_from(crate::memory::store_lines::ID, "RESTATED_KEYS")?);
    rt::gset(n::G_SWAPPABLE, rt::import_from(crate::memory::store_lines::ID, "SWAPPABLE")?);
    rt::gset(n::G__TENS_WORDS, rt::import_from(crate::memory::store_lines::ID, "_TENS_WORDS")?);
    rt::gset(n::G_CORRECTED_AGAIN, rt::import_from(crate::memory::store_lines::ID, "CORRECTED_AGAIN")?);
    rt::gset(n::G_CORRECTED_AGAIN_WHO, rt::import_from(crate::memory::store_lines::ID, "CORRECTED_AGAIN_WHO")?);
    rt::gset(n::G_CORRECTED_WHICH_PERSON, rt::import_from(crate::memory::store_lines::ID, "CORRECTED_WHICH_PERSON")?);
    rt::gset(n::G_CAT_NAMES, rt::import_from(crate::memory::store_lines::ID, "CAT_NAMES")?);
    rt::gset(n::G_DOG_NAMES, rt::import_from(crate::memory::store_lines::ID, "DOG_NAMES")?);
    rt::gset(n::G_SMALL_NAMES, rt::import_from(crate::memory::store_lines::ID, "SMALL_NAMES")?);
    rt::gset(n::G_NAME_ADVICE, rt::import_from(crate::memory::store_lines::ID, "NAME_ADVICE")?);
    rt::gset(n::G_RESUME, rt::import_from(crate::memory::store_lines::ID, "RESUME")?);
    rt::gset(n::G_NO_PLANS_REPLY, rt::import_from(crate::memory::store_lines::ID, "NO_PLANS_REPLY")?);
    rt::gset(n::G_WEEK, rt::import_from(crate::memory::store_lines::ID, "WEEK")?);
    rt::gset(n::G_TAIL_WINDOW, rt::import_from(crate::memory::store_lines::ID, "TAIL_WINDOW")?);
    rt::gset(n::G_PLURAL_PEOPLE, rt::import_from(crate::memory::store_lines::ID, "PLURAL_PEOPLE")?);
    rt::gset(n::G_DIET_RULES_OUT, rt::import_from(crate::memory::store_lines::ID, "DIET_RULES_OUT")?);
    rt::gset(n::G_DENIAL_WORDS, rt::import_from(crate::memory::store_lines::ID, "DENIAL_WORDS")?);
    rt::gset(n::G_DENIAL_STEMS, rt::import_from(crate::memory::store_lines::ID, "DENIAL_STEMS")?);
    rt::gset(n::G_CHILD_RELATIONS, rt::import_from(crate::memory::store_lines::ID, "CHILD_RELATIONS")?);
    rt::gset(n::G_GROUP_OF, rt::import_from(crate::memory::store_lines::ID, "GROUP_OF")?);
    rt::gset(n::G_RELATION_ALIKE, rt::import_from(crate::memory::store_lines::ID, "RELATION_ALIKE")?);
    rt::gset(n::G_MONTH_ORDER, rt::import_from(crate::memory::store_lines::ID, "MONTH_ORDER")?);
    rt::gset(n::G_HAVE_ANY_WORDS, rt::import_from(crate::memory::store_lines::ID, "HAVE_ANY_WORDS")?);
    rt::gset(n::G_HER_WORD, rt::import_from(crate::memory::store_lines::ID, "HER_WORD")?);
    rt::gset(n::G_DIET_FOOD, rt::import_from(crate::memory::store_lines::ID, "DIET_FOOD")?);
    rt::gset(n::G_PERSON_GROUP, rt::import_from(crate::memory::store_lines::ID, "PERSON_GROUP")?);
    rt::gset(n::G_PLURAL_PEOPLE, rt::import_from(crate::memory::store_lines::ID, "PLURAL_PEOPLE")?);
    rt::gset(n::G_OWNED_BY_THE_VERB, rt::import_from(crate::memory::store_lines::ID, "OWNED_BY_THE_VERB")?);
    rt::gset(n::G_PREGNANT_OWN_SAY, rt::import_from(crate::memory::store_lines::ID, "PREGNANT_OWN_SAY")?);
    rt::gset(n::G_PREGNANT_SAY, rt::import_from(crate::memory::store_lines::ID, "PREGNANT_SAY")?);
    rt::gset(n::G_PREGNANT_WEEKS_SAY, rt::import_from(crate::memory::store_lines::ID, "PREGNANT_WEEKS_SAY")?);
    rt::gset(n::G_LIMIT_SAY, rt::import_from(crate::memory::store_lines::ID, "LIMIT_SAY")?);
    rt::gset(n::G_FEEDING_SAY, rt::import_from(crate::memory::store_lines::ID, "FEEDING_SAY")?);
    rt::gset(n::G_STATE_WAS_SAY, rt::import_from(crate::memory::store_lines::ID, "STATE_WAS_SAY")?);
    rt::gset(n::G_PET_WORDS, rt::import_from(crate::memory::store_lines::ID, "PET_WORDS")?);
    rt::gset(n::G_PRONOUN_PEOPLE, rt::import_from(crate::memory::store_lines::ID, "PRONOUN_PEOPLE")?);
    rt::gset(n::G_SAME_FACT_THEIR_OWN, rt::import_from(crate::memory::store_lines::ID, "SAME_FACT_THEIR_OWN")?);
    rt::gset(n::G_CONDITION_RULES_OUT, rt::import_from(crate::memory::store_lines::ID, "CONDITION_RULES_OUT")?);
    rt::gset(n::G_CONDITION_KEEPS_DOWN, rt::import_from(crate::memory::store_lines::ID, "CONDITION_KEEPS_DOWN")?);
    rt::gset(n::G_CAR_CAPS, rt::import_from(crate::memory::store_lines::ID, "CAR_CAPS")?);
    rt::gset(n::G_NUMBER_WORDS, rt::import_from(crate::memory::store_lines::ID, "NUMBER_WORDS")?);
    rt::gset(n::G__SUBJECT_KEYS, rt::import_from(crate::memory::store_lines::ID, "_SUBJECT_KEYS")?);
    rt::gset(n::G_PLURAL_PETS, rt::import_from(crate::memory::store_lines::ID, "PLURAL_PETS")?);
    rt::gset(n::G_COUNT_WORDS, rt::import_from(crate::memory::store_lines::ID, "COUNT_WORDS")?);
    rt::gset(n::G_A_SHORT_ANSWER, rt::import_from(crate::memory::store_lines::ID, "A_SHORT_ANSWER")?);
    rt::gset(n::G_KEY_SLOT, rt::import_from(crate::memory::store_lines::ID, "KEY_SLOT")?);
    rt::gset(n::G_CONCEPTS, rt::import_from(crate::memory::store_lines::ID, "CONCEPTS")?);
    rt::gset(n::G_POSSESSIVE, rt::import_from(crate::memory::store_lines::ID, "POSSESSIVE")?);
    rt::gset(n::G_QUOTE_LEADS, rt::import_from(crate::memory::store_lines::ID, "QUOTE_LEADS")?);
    rt::gset(n::G_ASKED_LEADS, rt::import_from(crate::memory::store_lines::ID, "ASKED_LEADS")?);
    rt::gset(n::G_NOTHING_STARTED, rt::import_from(crate::memory::store_lines::ID, "NOTHING_STARTED")?);
    rt::gset(n::G_POINTS_BACK_NOTHING, rt::import_from(crate::memory::store_lines::ID, "POINTS_BACK_NOTHING")?);
    rt::gset(n::G_POINTING_WORD_NOTHING, rt::import_from(crate::memory::store_lines::ID, "POINTING_WORD_NOTHING")?);
    rt::gset(n::G_WHAT_I_SAID_NOTHING, rt::import_from(crate::memory::store_lines::ID, "WHAT_I_SAID_NOTHING")?);
    rt::gset(n::G_RESTRICT_OPENS, rt::import_from(crate::memory::store_lines::ID, "RESTRICT_OPENS")?);
    rt::gset(n::G_CALL_LEADS, rt::import_from(crate::memory::store_lines::ID, "CALL_LEADS")?);
    rt::gset(n::G_LENGTH, rt::import_from(crate::memory::store_lines::ID, "LENGTH")?);
    rt::gset(n::G_WORD_NUMBERS, rt::import_from(crate::memory::store_lines::ID, "WORD_NUMBERS")?);
    rt::gset(n::G_UNIT_SECONDS, rt::import_from(crate::memory::store_lines::ID, "UNIT_SECONDS")?);
    rt::gset(n::G_BUDGET_FITS, rt::import_from(crate::memory::store_lines::ID, "BUDGET_FITS")?);
    rt::gset(n::G_BUDGET_MORE, rt::import_from(crate::memory::store_lines::ID, "BUDGET_MORE")?);
    rt::gset(n::G_BUDGET_TIGHT, rt::import_from(crate::memory::store_lines::ID, "BUDGET_TIGHT")?);
    rt::gset(n::G_ANY_FIGURE, rt::import_from(crate::memory::store_lines::ID, "ANY_FIGURE")?);
    rt::gset(n::G_HELD_THREAD, rt::import_from(crate::memory::store_lines::ID, "HELD_THREAD")?);
    rt::gset(n::G_GRIEF_WORDS, rt::import_from(crate::memory::store_lines::ID, "GRIEF_WORDS")?);
    rt::gset(n::G_CLOSE_PLAIN, rt::import_from(crate::memory::store_lines::ID, "CLOSE_PLAIN")?);
    rt::gset(n::G_CLOSE_HEAVY, rt::import_from(crate::memory::store_lines::ID, "CLOSE_HEAVY")?);
    rt::gset(n::G_CHANGE_PLAIN, rt::import_from(crate::memory::store_lines::ID, "CHANGE_PLAIN")?);
    rt::gset(n::G_CHANGE_HEAVY, rt::import_from(crate::memory::store_lines::ID, "CHANGE_HEAVY")?);
    rt::gset(n::G_CHECK_NOTHING_SAID, rt::import_from(crate::memory::store_lines::ID, "CHECK_NOTHING_SAID")?);
    rt::gset(n::G_CHECK_A_FEELING, rt::import_from(crate::memory::store_lines::ID, "CHECK_A_FEELING")?);
    rt::gset(n::G_CHECK_A_QUESTION, rt::import_from(crate::memory::store_lines::ID, "CHECK_A_QUESTION")?);
    rt::gset(n::G_CHECK_PLAIN, rt::import_from(crate::memory::store_lines::ID, "CHECK_PLAIN")?);
    rt::gset(n::G_CLOCK_SAID, rt::import_from(crate::memory::store_lines::ID, "CLOCK_SAID")?);
    rt::gset(n::G_ROUTINE_SUBJECT, rt::import_from(crate::memory::store_lines::ID, "ROUTINE_SUBJECT")?);
    rt::gset(n::G_ROUTINE_SAY_BACK, rt::import_from(crate::memory::store_lines::ID, "ROUTINE_SAY_BACK")?);
    rt::gset(n::G_enough_reply, rt::import_from(crate::memory::enough::ID, "enough_reply")?);
    rt::gset(n::G__amounts, rt::import_from(crate::memory::enough::ID, "_amounts")?);
    rt::gset(n::G__near_bare_range, rt::import_from(crate::memory::enough::ID, "_near_bare_range")?);
    rt::gset(n::G__target, rt::import_from(crate::memory::enough::ID, "_target")?);
    rt::gset(n::G__enough_reply, rt::g_checked(n::G_enough_reply, "enough_reply")?);
    rt::gset(n::G_ABOUT_PERSON_ASK, rt::import_from(crate::memory::relations::ID, "ABOUT_PERSON_ASK")?);
    rt::gset(n::G_AGE_ADVERB, rt::import_from(crate::memory::relations::ID, "AGE_ADVERB")?);
    rt::gset(n::G_AGE_AGAIN, rt::import_from(crate::memory::relations::ID, "AGE_AGAIN")?);
    rt::gset(n::G_AGE_ASK, rt::import_from(crate::memory::relations::ID, "AGE_ASK")?);
    rt::gset(n::G_AGE_AS_A_CAUSE, rt::import_from(crate::memory::relations::ID, "AGE_AS_A_CAUSE")?);
    rt::gset(n::G_AGE_COPULA, rt::import_from(crate::memory::relations::ID, "AGE_COPULA")?);
    rt::gset(n::G_AGE_DETERMINER, rt::import_from(crate::memory::relations::ID, "AGE_DETERMINER")?);
    rt::gset(n::G_AGE_PERSON_WORD, rt::import_from(crate::memory::relations::ID, "AGE_PERSON_WORD")?);
    rt::gset(n::G_AGE_RULE_WORD, rt::import_from(crate::memory::relations::ID, "AGE_RULE_WORD")?);
    rt::gset(n::G_AGE_SAID, rt::import_from(crate::memory::relations::ID, "AGE_SAID")?);
    rt::gset(n::G_AGE_WORD, rt::import_from(crate::memory::relations::ID, "AGE_WORD")?);
    rt::gset(n::G_AGE_YOU_SAY, rt::import_from(crate::memory::relations::ID, "AGE_YOU_SAY")?);
    rt::gset(n::G_ANOTHER_PERSON, rt::import_from(crate::memory::relations::ID, "ANOTHER_PERSON")?);
    rt::gset(n::G_BREED_ASK, rt::import_from(crate::memory::relations::ID, "BREED_ASK")?);
    rt::gset(n::G_CHAT_TAIL, rt::import_from(crate::memory::relations::ID, "CHAT_TAIL")?);
    rt::gset(n::G_CHILD_WORD, rt::import_from(crate::memory::relations::ID, "CHILD_WORD")?);
    rt::gset(n::G_GROUP_ASK, rt::import_from(crate::memory::relations::ID, "GROUP_ASK")?);
    rt::gset(n::G_GROUP_NAMES_TYPED, rt::import_from(crate::memory::relations::ID, "GROUP_NAMES_TYPED")?);
    rt::gset(n::G_GROUP_NAME_ASK, rt::import_from(crate::memory::relations::ID, "GROUP_NAME_ASK")?);
    rt::gset(n::G_GROUP_WORDS, rt::import_from(crate::memory::relations::ID, "GROUP_WORDS")?);
    rt::gset(n::G_HAVE_ANY, rt::import_from(crate::memory::relations::ID, "HAVE_ANY")?);
    rt::gset(n::G_NAME_AGAIN, rt::import_from(crate::memory::relations::ID, "NAME_AGAIN")?);
    rt::gset(n::G_PERSON_AFTER, rt::import_from(crate::memory::relations::ID, "PERSON_AFTER")?);
    rt::gset(n::G_PET_ASK, rt::import_from(crate::memory::relations::ID, "PET_ASK")?);
    rt::gset(n::G_PLURAL_ANIMAL, rt::import_from(crate::memory::relations::ID, "PLURAL_ANIMAL")?);
    rt::gset(n::G_THEIR_AGE, rt::import_from(crate::memory::relations::ID, "THEIR_AGE")?);
    rt::gset(n::G_THEIR_JOB, rt::import_from(crate::memory::relations::ID, "THEIR_JOB")?);
    rt::gset(n::G_THEIR_NAME, rt::import_from(crate::memory::relations::ID, "THEIR_NAME")?);
    rt::gset(n::G_THEIR_TASTE_A_YES_NO, rt::import_from(crate::memory::relations::ID, "THEIR_TASTE_A_YES_NO")?);
    rt::gset(n::G_THEIR_TASTE_INTO, rt::import_from(crate::memory::relations::ID, "THEIR_TASTE_INTO")?);
    rt::gset(n::G_THEIR_TASTE_WHAT, rt::import_from(crate::memory::relations::ID, "THEIR_TASTE_WHAT")?);
    rt::gset(n::G_THEY_ARE_NAMED, rt::import_from(crate::memory::relations::ID, "THEY_ARE_NAMED")?);
    rt::gset(n::G_THE_KIDS, rt::import_from(crate::memory::relations::ID, "THE_KIDS")?);
    rt::gset(n::G__PET_WORD, rt::import_from(crate::memory::relations::ID, "_PET_WORD")?);
    rt::gset(n::G__PLURAL, rt::import_from(crate::memory::relations::ID, "_PLURAL")?);
    rt::gset(n::G__a, rt::import_from(crate::memory::relations::ID, "_a")?);
    rt::gset(n::G__a_kept_person, rt::import_from(crate::memory::relations::ID, "_a_kept_person")?);
    rt::gset(n::G__a_list_of_names, rt::import_from(crate::memory::relations::ID, "_a_list_of_names")?);
    rt::gset(n::G__a_list_of_words, rt::import_from(crate::memory::relations::ID, "_a_list_of_words")?);
    rt::gset(n::G__a_or_any, rt::import_from(crate::memory::relations::ID, "_a_or_any")?);
    rt::gset(n::G__a_person_in_the_store, rt::import_from(crate::memory::relations::ID, "_a_person_in_the_store")?);
    rt::gset(n::G__a_pet_age, rt::import_from(crate::memory::relations::ID, "_a_pet_age")?);
    rt::gset(n::G__a_plural_list, rt::import_from(crate::memory::relations::ID, "_a_plural_list")?);
    rt::gset(n::G__a_word_the_store_knows, rt::import_from(crate::memory::relations::ID, "_a_word_the_store_knows")?);
    rt::gset(n::G__age_is_about_a_person, rt::import_from(crate::memory::relations::ID, "_age_is_about_a_person")?);
    rt::gset(n::G__ages_reply, rt::import_from(crate::memory::relations::ID, "_ages_reply")?);
    rt::gset(n::G__ages_sentence, rt::import_from(crate::memory::relations::ID, "_ages_sentence")?);
    rt::gset(n::G__animal_family, rt::import_from(crate::memory::relations::ID, "_animal_family")?);
    rt::gset(n::G__ask_gender, rt::import_from(crate::memory::relations::ID, "_ask_gender")?);
    rt::gset(n::G__called, rt::import_from(crate::memory::relations::ID, "_called")?);
    rt::gset(n::G__canon_relation, rt::import_from(crate::memory::relations::ID, "_canon_relation")?);
    rt::gset(n::G__continues_an_about_ask, rt::import_from(crate::memory::relations::ID, "_continues_an_about_ask")?);
    rt::gset(n::G__did_you_mean, rt::import_from(crate::memory::relations::ID, "_did_you_mean")?);
    rt::gset(n::G__every_line, rt::import_from(crate::memory::relations::ID, "_every_line")?);
    rt::gset(n::G__folded, rt::import_from(crate::memory::relations::ID, "_folded")?);
    rt::gset(n::G__gender_of, rt::import_from(crate::memory::relations::ID, "_gender_of")?);
    rt::gset(n::G__in_the_group, rt::import_from(crate::memory::relations::ID, "_in_the_group")?);
    rt::gset(n::G__just_gave_an_age, rt::import_from(crate::memory::relations::ID, "_just_gave_an_age")?);
    rt::gset(n::G__kin_forms, rt::import_from(crate::memory::relations::ID, "_kin_forms")?);
    rt::gset(n::G__mentioned_the_group, rt::import_from(crate::memory::relations::ID, "_mentioned_the_group")?);
    rt::gset(n::G__more_than_one, rt::import_from(crate::memory::relations::ID, "_more_than_one")?);
    rt::gset(n::G__more_than_one_word, rt::import_from(crate::memory::relations::ID, "_more_than_one_word")?);
    rt::gset(n::G__named_person, rt::import_from(crate::memory::relations::ID, "_named_person")?);
    rt::gset(n::G__newest_first, rt::import_from(crate::memory::relations::ID, "_newest_first")?);
    rt::gset(n::G__one_age, rt::import_from(crate::memory::relations::ID, "_one_age")?);
    rt::gset(n::G__person_from_pronoun, rt::import_from(crate::memory::relations::ID, "_person_from_pronoun")?);
    rt::gset(n::G__pet_age_reply, rt::import_from(crate::memory::relations::ID, "_pet_age_reply")?);
    rt::gset(n::G__pet_ages, rt::import_from(crate::memory::relations::ID, "_pet_ages")?);
    rt::gset(n::G__pet_ages_sentence, rt::import_from(crate::memory::relations::ID, "_pet_ages_sentence")?);
    rt::gset(n::G__pet_named, rt::import_from(crate::memory::relations::ID, "_pet_named")?);
    rt::gset(n::G__plural_person, rt::import_from(crate::memory::relations::ID, "_plural_person")?);
    rt::gset(n::G__pronoun_fits, rt::import_from(crate::memory::relations::ID, "_pronoun_fits")?);
    rt::gset(n::G__pronoun_for, rt::import_from(crate::memory::relations::ID, "_pronoun_for")?);
    rt::gset(n::G__relation_reply, rt::import_from(crate::memory::relations::ID, "_relation_reply")?);
    rt::gset(n::G__relations_of, rt::import_from(crate::memory::relations::ID, "_relations_of")?);
    rt::gset(n::G__same_as_last, rt::import_from(crate::memory::relations::ID, "_same_as_last")?);
    rt::gset(n::G__same_name, rt::import_from(crate::memory::relations::ID, "_same_name")?);
    rt::gset(n::G__same_name_however_they_wrote_it, rt::import_from(crate::memory::relations::ID, "_same_name_however_they_wrote_it")?);
    rt::gset(n::G__same_thing, rt::import_from(crate::memory::relations::ID, "_same_thing")?);
    rt::gset(n::G__the_group_names_typed, rt::import_from(crate::memory::relations::ID, "_the_group_names_typed")?);
    rt::gset(n::G__the_group_was_said, rt::import_from(crate::memory::relations::ID, "_the_group_was_said")?);
    rt::gset(n::G__the_group_word, rt::import_from(crate::memory::relations::ID, "_the_group_word")?);
    rt::gset(n::G__the_names_a_pronoun_gave, rt::import_from(crate::memory::relations::ID, "_the_names_a_pronoun_gave")?);
    rt::gset(n::G__the_names_of_the_group, rt::import_from(crate::memory::relations::ID, "_the_names_of_the_group")?);
    rt::gset(n::G__the_names_they_typed, rt::import_from(crate::memory::relations::ID, "_the_names_they_typed")?);
    rt::gset(n::G__their_job, rt::import_from(crate::memory::relations::ID, "_their_job")?);
    rt::gset(n::G__their_taste, rt::import_from(crate::memory::relations::ID, "_their_taste")?);
    rt::gset(n::G__they_like_sentence, rt::import_from(crate::memory::relations::ID, "_they_like_sentence")?);
    rt::gset(n::G__tidy_name, rt::import_from(crate::memory::relations::ID, "_tidy_name")?);
    rt::gset(n::G__whether_they_have, rt::import_from(crate::memory::relations::ID, "_whether_they_have")?);
    rt::gset(n::G__with_article, rt::import_from(crate::memory::relations::ID, "_with_article")?);
    rt::gset(n::G_ASK_WITHOUT_MY, rt::import_from(crate::modules::memory_tables::ID, "ASK_WITHOUT_MY")?);
    rt::gset(n::G_CALENDAR_SAID, rt::import_from(crate::modules::memory_tables::ID, "CALENDAR_SAID")?);
    rt::gset(n::G_COUNT_ANIMAL, rt::import_from(crate::modules::memory_tables::ID, "COUNT_ANIMAL")?);
    rt::gset(n::G_COUNT_BARE, rt::import_from(crate::modules::memory_tables::ID, "COUNT_BARE")?);
    rt::gset(n::G_DAY_ASKS, rt::import_from(crate::modules::memory_tables::ID, "DAY_ASKS")?);
    rt::gset(n::G_DAY_IT, rt::import_from(crate::modules::memory_tables::ID, "DAY_IT")?);
    rt::gset(n::G_DAY_OF_MONTH, rt::import_from(crate::modules::memory_tables::ID, "DAY_OF_MONTH")?);
    rt::gset(n::G_DAY_THING, rt::import_from(crate::modules::memory_tables::ID, "DAY_THING")?);
    rt::gset(n::G_ELIDED_AGAIN, rt::import_from(crate::modules::memory_tables::ID, "ELIDED_AGAIN")?);
    rt::gset(n::G_ELIDED_ASK, rt::import_from(crate::modules::memory_tables::ID, "ELIDED_ASK")?);
    rt::gset(n::G_ELIDED_NAMES, rt::import_from(crate::modules::memory_tables::ID, "ELIDED_NAMES")?);
    rt::gset(n::G_ELIDED_NOT_SURE, rt::import_from(crate::modules::memory_tables::ID, "ELIDED_NOT_SURE")?);
    rt::gset(n::G_ELIDED_WORDS, rt::import_from(crate::modules::memory_tables::ID, "ELIDED_WORDS")?);
    rt::gset(n::G_HOW_MANY_OF_MINE, rt::import_from(crate::modules::memory_tables::ID, "HOW_MANY_OF_MINE")?);
    rt::gset(n::G_MEMORY_POINTER, rt::import_from(crate::modules::memory_tables::ID, "MEMORY_POINTER")?);
    rt::gset(n::G_MISSED_CATCH_UP, rt::import_from(crate::modules::memory_tables::ID, "MISSED_CATCH_UP")?);
    rt::gset(n::G_PLAN_ASKS, rt::import_from(crate::modules::memory_tables::ID, "PLAN_ASKS")?);
    rt::gset(n::G_PLAN_MINE, rt::import_from(crate::modules::memory_tables::ID, "PLAN_MINE")?);
    rt::gset(n::G_POINTS_BACK, rt::import_from(crate::modules::memory_tables::ID, "POINTS_BACK")?);
    rt::gset(n::G_SAID_ASK, rt::import_from(crate::modules::memory_tables::ID, "SAID_ASK")?);
    rt::gset(n::G_SAID_AS_A_SENTENCE, rt::import_from(crate::modules::memory_tables::ID, "SAID_AS_A_SENTENCE")?);
    rt::gset(n::G_THAT_DATE, rt::import_from(crate::modules::memory_tables::ID, "THAT_DATE")?);
    rt::gset(n::G_TIME_ASKS, rt::import_from(crate::modules::memory_tables::ID, "TIME_ASKS")?);
    rt::gset(n::G_TIME_IT, rt::import_from(crate::modules::memory_tables::ID, "TIME_IT")?);
    rt::gset(n::G_TIME_THING, rt::import_from(crate::modules::memory_tables::ID, "TIME_THING")?);
    rt::gset(n::G_TOPIC_ASK, rt::import_from(crate::modules::memory_tables::ID, "TOPIC_ASK")?);
    rt::gset(n::G_WEEKDAY_WORD, rt::import_from(crate::modules::memory_tables::ID, "WEEKDAY_WORD")?);
    rt::gset(n::G_WHAT_I_SAID, rt::import_from(crate::modules::memory_tables::ID, "WHAT_I_SAID")?);
    rt::gset(n::G_WHEN_ASKS, rt::import_from(crate::modules::memory_tables::ID, "WHEN_ASKS")?);
    rt::gset(n::G_WHEN_END_ASK, rt::import_from(crate::modules::memory_tables::ID, "WHEN_END_ASK")?);
    rt::gset(n::G_WHEN_END_WORD, rt::import_from(crate::modules::memory_tables::ID, "WHEN_END_WORD")?);
    rt::gset(n::G_WHEN_INVERTED, rt::import_from(crate::modules::memory_tables::ID, "WHEN_INVERTED")?);
    rt::gset(n::G_WHEN_INVERTED_SUBJECT, rt::import_from(crate::modules::memory_tables::ID, "WHEN_INVERTED_SUBJECT")?);
    rt::gset(n::G_WHEN_PLAN, rt::import_from(crate::modules::memory_tables::ID, "WHEN_PLAN")?);
    rt::gset(n::G_WHEN_QUALITY, rt::import_from(crate::modules::memory_tables::ID, "WHEN_QUALITY")?);
    rt::gset(n::G_WHEN_START_ASK, rt::import_from(crate::modules::memory_tables::ID, "WHEN_START_ASK")?);
    rt::gset(n::G_WHEN_THING, rt::import_from(crate::modules::memory_tables::ID, "WHEN_THING")?);
    rt::gset(n::G_WHEN_THING_VERB, rt::import_from(crate::modules::memory_tables::ID, "WHEN_THING_VERB")?);
    rt::gset(n::G_WHEN_VAGUE, rt::import_from(crate::modules::memory_tables::ID, "WHEN_VAGUE")?);
    rt::gset(n::G_WHEN_VERB, rt::import_from(crate::modules::memory_tables::ID, "WHEN_VERB")?);
    rt::gset(n::G_WHERE_PLAN, rt::import_from(crate::modules::memory_tables::ID, "WHERE_PLAN")?);
    rt::gset(n::G_REMIND_QUESTION, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G_NOT_A_FACT, rt::pattern(rt::k(K + 206), &V::Int(2))?);
    rt::gset(n::G__a_kept_fact_read, rt::def(&SIG__a_kept_fact_read, vec![], self::_a_kept_fact_read));
    rt::gset(n::G__their_own_line_ask, rt::def(&SIG__their_own_line_ask, vec![], self::_their_own_line_ask));
    rt::gset(n::G_NOT_FROM_THE_REPAIR, rt::b(B::frozenset, &[rt::split(rt::k(K + 207 /* plan plans drop retract correction */))?], &[])?);
    rt::gset(n::G__with_repaired, rt::def(&SIG__with_repaired, vec![], self::_with_repaired));
    rt::gset(n::G_NOT_A_NAME_BEFORE, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G_THE_PLACE_IS_NAMED, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G__the_places_are_written_as_names, rt::def(&SIG__the_places_are_written_as_names, vec![], self::_the_places_are_written_as_names));
    rt::gset(n::G_note_the_hours, rt::def(&SIG_note_the_hours, vec![], self::note_the_hours));
    rt::gset(n::G__a_detail_does_not_replace_the_job, rt::def(&SIG__a_detail_does_not_replace_the_job, vec![], self::_a_detail_does_not_replace_the_job));
    rt::gset(n::G_ASK_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 210))?], &[])?);
    rt::gset(n::G__without_the_shrug_at_the_end, rt::def(&SIG__without_the_shrug_at_the_end, vec![], self::_without_the_shrug_at_the_end));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_after, rt::def(&SIG_after, vec![], self::after));
    rt::gset(n::G_AGES_IN_WORDS, { let mut d702 = rt::Dict::default();
    for x703 in rt::iter(&rt::method(&rt::getattr(&rt::g_checked(n::G_extract, "extract")?, "FIGURE_WORDS")?, "items", &[], &[])?)? {
    let u704 = rt::unpack(&x703, 2)?;
    let v_word = u704[0].clone();
    let v_number = u704[1].clone();
    let (a702, b702) = (rt::b(B::int, &[v_number.clone()], &[])?, v_word.clone());
    rt::dict_put(&mut d702, a702, b702)?;
    }
V::dict(d702) });
    rt::gset(n::G__the_ages_of_the_children, rt::def(&SIG__the_ages_of_the_children, vec![], self::_the_ages_of_the_children));
    rt::gset(n::G__the_count_was_the_line_before, rt::def(&SIG__the_count_was_the_line_before, vec![], self::_the_count_was_the_line_before));
    rt::gset(n::G__the_pets_on_record, rt::def(&SIG__the_pets_on_record, vec![], self::_the_pets_on_record));
    rt::gset(n::G__note_a_pet_that_is_new, rt::def(&SIG__note_a_pet_that_is_new, vec![], self::_note_a_pet_that_is_new));
    rt::gset(n::G__observe, rt::def(&SIG__observe, vec![], self::_observe));
    rt::gset(n::G__a_trip_booked_named, rt::def(&SIG__a_trip_booked_named, vec![], self::_a_trip_booked_named));
    rt::gset(n::G__this_line_put_something_right, rt::def(&SIG__this_line_put_something_right, vec![], self::_this_line_put_something_right));
    rt::gset(n::G__on_record_before, rt::def(&SIG__on_record_before, vec![], self::_on_record_before));
    rt::gset(n::G__forget_denied, rt::def(&SIG__forget_denied, vec![], self::_forget_denied));
    rt::gset(n::G__the_back_on_the_plate, rt::def(&SIG__the_back_on_the_plate, vec![], self::_the_back_on_the_plate));
    rt::gset(n::G__the_one_they_are_back_on, rt::def(&SIG__the_one_they_are_back_on, vec![], self::_the_one_they_are_back_on));
    rt::gset(n::G__off_their_list, rt::def(&SIG__off_their_list, vec![], self::_off_their_list));
    rt::gset(n::G__the_diet_they_are_back_on, rt::def(&SIG__the_diet_they_are_back_on, vec![], self::_the_diet_they_are_back_on));
    rt::gset(n::G__the_last_line, rt::def(&SIG__the_last_line, vec![], self::_the_last_line));
    rt::gset(n::G__losses_taking, rt::def(&SIG__losses_taking, vec![V::Undef, V::Undef, V::None], self::_losses_taking));
    rt::gset(n::G__last_stated, rt::def(&SIG__last_stated, vec![], self::_last_stated));
    rt::gset(n::G__retract_last, rt::def(&SIG__retract_last, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_retract_last));
    rt::gset(n::G__reads_the_store, rt::def(&SIG__reads_the_store, vec![V::Undef, V::None], self::_reads_the_store));
    rt::gset(n::G_NAMED_FACT_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 211 /* \\bwhat(?:'s|s| is| are| was| were)?\\s+my\\s+ */), &rt::g_checked(n::G__FACT_SLOT, "_FACT_SLOT")?)?, rt::k(K + 212 /* \\b|\\bwhat\\s+(?:is|are|was|were)\\s+my\\s+ */))?, &rt::g_checked(n::G__FACT_SLOT, "_FACT_SLOT")?)?, rt::k(K + 213))?, &V::Int(2))?);
    rt::gset(n::G__the_plan_they_took_back, rt::def(&SIG__the_plan_they_took_back, vec![], self::_the_plan_they_took_back));
    rt::gset(n::G__the_clock_in_their_line, rt::def(&SIG__the_clock_in_their_line, vec![], self::_the_clock_in_their_line));
    rt::gset(n::G_ASK_ABOUT_THEM, rt::pattern(rt::k(K + 214), &V::Int(2))?);
    rt::gset(n::G__an_ask_about_someone_else, rt::def(&SIG__an_ask_about_someone_else, vec![], self::_an_ask_about_someone_else));
    rt::gset(n::G__the_take_back_about_someone, rt::def(&SIG__the_take_back_about_someone, vec![], self::_the_take_back_about_someone));
    rt::gset(n::G__the_part_that_hurts_asked, rt::def(&SIG__the_part_that_hurts_asked, vec![], self::_the_part_that_hurts_asked));
    rt::gset(n::G__the_store_readings, rt::def(&SIG__the_store_readings, vec![V::Undef, V::None], self::_the_store_readings));
    rt::gset(n::G_PERSON_ADVICE_ASK, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G__their_fact_ask, rt::def(&SIG__their_fact_ask, vec![V::Undef, V::None], self::_their_fact_ask));
    rt::gset(n::G__name_the_last_pet, rt::def(&SIG__name_the_last_pet, vec![], self::_name_the_last_pet));
    rt::gset(n::G__the_animals_named, rt::def(&SIG__the_animals_named, vec![], self::_the_animals_named));
    rt::gset(n::G__the_name_it_had, rt::def(&SIG__the_name_it_had, vec![], self::_the_name_it_had));
    rt::gset(n::G__names_a_pet_here, rt::def(&SIG__names_a_pet_here, vec![], self::_names_a_pet_here));
    rt::gset(n::G_CORRECTS_A_NAME, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G_CORRECTS_A_NAME_POSSESSIVE, rt::pattern(rt::k(K + 217 /* ^\\W*(?:his|her|its|their)\\s+names?\\s+(?:actually|really)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_AGE_IN_WORDS, rt::method(rt::k(K + 129 /* | */), "join", &[rt::b(B::sorted, &[rt::getattr(&rt::g_checked(n::G_extract, "extract")?, "FIGURE_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__the_figure_said, rt::def(&SIG__the_figure_said, vec![], self::_the_figure_said));
    rt::gset(n::G_PET_NAME_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 218), &rt::g_checked(n::G_AGE_IN_WORDS, "AGE_IN_WORDS")?)?, rt::k(K + 219))?, &V::Int(2))?);
    rt::gset(n::G_PET_LEAD_IN, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G__without_a_lead_in, rt::def(&SIG__without_a_lead_in, vec![], self::_without_a_lead_in));
    rt::gset(n::G__put_a_pets_age, rt::def(&SIG__put_a_pets_age, vec![], self::_put_a_pets_age));
    rt::gset(n::G__age_the_named_pet, rt::def(&SIG__age_the_named_pet, vec![], self::_age_the_named_pet));
    rt::gset(n::G__fix_a_pets_age, rt::def(&SIG__fix_a_pets_age, vec![], self::_fix_a_pets_age));
    rt::gset(n::G_PET_AGE_ANSWER, rt::pattern(&rt::add(&rt::add(rt::k(K + 221), &rt::g_checked(n::G_AGE_IN_WORDS, "AGE_IN_WORDS")?)?, rt::k(K + 222 /* )\\s*(?P<unit>years?|months?|weeks?)?\\s*(?:old)?\\W*$ */))?, &V::Int(2))?);
    rt::gset(n::G__age_said_of_the_only_animal, rt::def(&SIG__age_said_of_the_only_animal, vec![], self::_age_said_of_the_only_animal));
    rt::gset(n::G__age_they_answered, rt::def(&SIG__age_they_answered, vec![], self::_age_they_answered));
    rt::gset(n::G__their_name_answered, rt::def(&SIG__their_name_answered, vec![], self::_their_name_answered));
    rt::gset(n::G_AMOUNT, rt::import_from(crate::memory::corrected::ID, "AMOUNT")?);
    rt::gset(n::G_ANY_NUMBER, rt::import_from(crate::memory::corrected::ID, "ANY_NUMBER")?);
    rt::gset(n::G_ASK_START, rt::import_from(crate::memory::corrected::ID, "ASK_START")?);
    rt::gset(n::G_AT_TIME, rt::import_from(crate::memory::corrected::ID, "AT_TIME")?);
    rt::gset(n::G_A_DAY_BEFORE_A_MONTH, rt::import_from(crate::memory::corrected::ID, "A_DAY_BEFORE_A_MONTH")?);
    rt::gset(n::G_A_DAY_SAID_LONG, rt::import_from(crate::memory::corrected::ID, "A_DAY_SAID_LONG")?);
    rt::gset(n::G_A_UNIT_SAID, rt::import_from(crate::memory::corrected::ID, "A_UNIT_SAID")?);
    rt::gset(n::G_BARE_HOUR, rt::import_from(crate::memory::corrected::ID, "BARE_HOUR")?);
    rt::gset(n::G_BARE_NEW_COUNT, rt::import_from(crate::memory::corrected::ID, "BARE_NEW_COUNT")?);
    rt::gset(n::G_CORRECTABLE, rt::import_from(crate::memory::corrected::ID, "CORRECTABLE")?);
    rt::gset(n::G_COUNT_SAID, rt::import_from(crate::memory::corrected::ID, "COUNT_SAID")?);
    rt::gset(n::G_CURRENCY, rt::import_from(crate::memory::corrected::ID, "CURRENCY")?);
    rt::gset(n::G_DATE_DAY, rt::import_from(crate::memory::corrected::ID, "DATE_DAY")?);
    rt::gset(n::G_DATE_PHRASE, rt::import_from(crate::memory::corrected::ID, "DATE_PHRASE")?);
    rt::gset(n::G_DAY_WORD, rt::import_from(crate::memory::corrected::ID, "DAY_WORD")?);
    rt::gset(n::G_MADE_OF_A_VALUE, rt::import_from(crate::memory::corrected::ID, "MADE_OF_A_VALUE")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::corrected::ID, "MONTHS")?);
    rt::gset(n::G_MONTH_ALT, rt::import_from(crate::memory::corrected::ID, "MONTH_ALT")?);
    rt::gset(n::G_MONTH_WORD, rt::import_from(crate::memory::corrected::ID, "MONTH_WORD")?);
    rt::gset(n::G_MONTH_WORDS, rt::import_from(crate::memory::corrected::ID, "MONTH_WORDS")?);
    rt::gset(n::G_NAMING_VERB, rt::import_from(crate::memory::corrected::ID, "NAMING_VERB")?);
    rt::gset(n::G_NOT_A_FACT_OF_THEIRS, rt::import_from(crate::memory::corrected::ID, "NOT_A_FACT_OF_THEIRS")?);
    rt::gset(n::G_NO_SUBJECT_OF_ITS_OWN, rt::import_from(crate::memory::corrected::ID, "NO_SUBJECT_OF_ITS_OWN")?);
    rt::gset(n::G_NUMBER_DIGITS, rt::import_from(crate::memory::corrected::ID, "NUMBER_DIGITS")?);
    rt::gset(n::G_NUMBER_VALUE, rt::import_from(crate::memory::corrected::ID, "NUMBER_VALUE")?);
    rt::gset(n::G_NUMBER_WORD, rt::import_from(crate::memory::corrected::ID, "NUMBER_WORD")?);
    rt::gset(n::G_OTHER_BARE_NUMBER, rt::import_from(crate::memory::corrected::ID, "OTHER_BARE_NUMBER")?);
    rt::gset(n::G_RELATIVE_MONTH, rt::import_from(crate::memory::corrected::ID, "RELATIVE_MONTH")?);
    rt::gset(n::G_STILL_THE_SAME_PERSON, rt::import_from(crate::memory::corrected::ID, "STILL_THE_SAME_PERSON")?);
    rt::gset(n::G__a_bare_hour, rt::import_from(crate::memory::corrected::ID, "_a_bare_hour")?);
    rt::gset(n::G__a_birthday_for_somebody, rt::import_from(crate::memory::corrected::ID, "_a_birthday_for_somebody")?);
    rt::gset(n::G__a_birthday_on_the_last_line, rt::import_from(crate::memory::corrected::ID, "_a_birthday_on_the_last_line")?);
    rt::gset(n::G__a_count, rt::import_from(crate::memory::corrected::ID, "_a_count")?);
    rt::gset(n::G__a_day_in_the_kind, rt::import_from(crate::memory::corrected::ID, "_a_day_in_the_kind")?);
    rt::gset(n::G__a_day_written_the_way_the_store_writes_it, rt::import_from(crate::memory::corrected::ID, "_a_day_written_the_way_the_store_writes_it")?);
    rt::gset(n::G__a_name_for_a_person, rt::import_from(crate::memory::corrected::ID, "_a_name_for_a_person")?);
    rt::gset(n::G__a_name_the_store_keeps, rt::import_from(crate::memory::corrected::ID, "_a_name_the_store_keeps")?);
    rt::gset(n::G__a_new_name_was_said, rt::import_from(crate::memory::corrected::ID, "_a_new_name_was_said")?);
    rt::gset(n::G__a_relative_line, rt::import_from(crate::memory::corrected::ID, "_a_relative_line")?);
    rt::gset(n::G__a_relative_month, rt::import_from(crate::memory::corrected::ID, "_a_relative_month")?);
    rt::gset(n::G__a_spelling_of, rt::import_from(crate::memory::corrected::ID, "_a_spelling_of")?);
    rt::gset(n::G__a_word_of_a_name, rt::import_from(crate::memory::corrected::ID, "_a_word_of_a_name")?);
    rt::gset(n::G__an_amount_on_the_measure, rt::import_from(crate::memory::corrected::ID, "_an_amount_on_the_measure")?);
    rt::gset(n::G__apply_correction, rt::import_from(crate::memory::corrected::ID, "_apply_correction")?);
    rt::gset(n::G__asks, rt::import_from(crate::memory::corrected::ID, "_asks")?);
    rt::gset(n::G__birthday_words, rt::import_from(crate::memory::corrected::ID, "_birthday_words")?);
    rt::gset(n::G__carries, rt::import_from(crate::memory::corrected::ID, "_carries")?);
    rt::gset(n::G__clock_key, rt::import_from(crate::memory::corrected::ID, "_clock_key")?);
    rt::gset(n::G__correct_a_persons_name, rt::import_from(crate::memory::corrected::ID, "_correct_a_persons_name")?);
    rt::gset(n::G__correct_birthday, rt::import_from(crate::memory::corrected::ID, "_correct_birthday")?);
    rt::gset(n::G__correct_clock, rt::import_from(crate::memory::corrected::ID, "_correct_clock")?);
    rt::gset(n::G__correct_count, rt::import_from(crate::memory::corrected::ID, "_correct_count")?);
    rt::gset(n::G__correct_date, rt::import_from(crate::memory::corrected::ID, "_correct_date")?);
    rt::gset(n::G__correct_fact, rt::import_from(crate::memory::corrected::ID, "_correct_fact")?);
    rt::gset(n::G__correct_number, rt::import_from(crate::memory::corrected::ID, "_correct_number")?);
    rt::gset(n::G__correct_other, rt::import_from(crate::memory::corrected::ID, "_correct_other")?);
    rt::gset(n::G__correct_plan, rt::import_from(crate::memory::corrected::ID, "_correct_plan")?);
    rt::gset(n::G__correct_the_count_on_the_table, rt::import_from(crate::memory::corrected::ID, "_correct_the_count_on_the_table")?);
    rt::gset(n::G__correct_their_birthday, rt::import_from(crate::memory::corrected::ID, "_correct_their_birthday")?);
    rt::gset(n::G__correct_when, rt::import_from(crate::memory::corrected::ID, "_correct_when")?);
    rt::gset(n::G__count_said, rt::import_from(crate::memory::corrected::ID, "_count_said")?);
    rt::gset(n::G__date_in_plan, rt::import_from(crate::memory::corrected::ID, "_date_in_plan")?);
    rt::gset(n::G__date_said, rt::import_from(crate::memory::corrected::ID, "_date_said")?);
    rt::gset(n::G__date_word, rt::import_from(crate::memory::corrected::ID, "_date_word")?);
    rt::gset(n::G__date_word_case, rt::import_from(crate::memory::corrected::ID, "_date_word_case")?);
    rt::gset(n::G__denies_and_names, rt::import_from(crate::memory::corrected::ID, "_denies_and_names")?);
    rt::gset(n::G__drop_wrong, rt::import_from(crate::memory::corrected::ID, "_drop_wrong")?);
    rt::gset(n::G__fact_naming, rt::import_from(crate::memory::corrected::ID, "_fact_naming")?);
    rt::gset(n::G__keep_unit, rt::import_from(crate::memory::corrected::ID, "_keep_unit")?);
    rt::gset(n::G__kind_of_value, rt::import_from(crate::memory::corrected::ID, "_kind_of_value")?);
    rt::gset(n::G__letters_apart, rt::import_from(crate::memory::corrected::ID, "_letters_apart")?);
    rt::gset(n::G__make_corrects, rt::import_from(crate::memory::corrected::ID, "_make_corrects")?);
    rt::gset(n::G__many, rt::import_from(crate::memory::corrected::ID, "_many")?);
    rt::gset(n::G__measured_the_same, rt::import_from(crate::memory::corrected::ID, "_measured_the_same")?);
    rt::gset(n::G__names_a_half_of_the_day, rt::import_from(crate::memory::corrected::ID, "_names_a_half_of_the_day")?);
    rt::gset(n::G__number_belongs_to_that_age, rt::import_from(crate::memory::corrected::ID, "_number_belongs_to_that_age")?);
    rt::gset(n::G__number_in, rt::import_from(crate::memory::corrected::ID, "_number_in")?);
    rt::gset(n::G__plan_saying, rt::import_from(crate::memory::corrected::ID, "_plan_saying")?);
    rt::gset(n::G__plan_the_line_named, rt::import_from(crate::memory::corrected::ID, "_plan_the_line_named")?);
    rt::gset(n::G__plan_told_line, rt::import_from(crate::memory::corrected::ID, "_plan_told_line")?);
    rt::gset(n::G__stated_families, rt::import_from(crate::memory::corrected::ID, "_stated_families")?);
    rt::gset(n::G__stated_last, rt::import_from(crate::memory::corrected::ID, "_stated_last")?);
    rt::gset(n::G__stated_plan, rt::import_from(crate::memory::corrected::ID, "_stated_plan")?);
    rt::gset(n::G__swap_in, rt::import_from(crate::memory::corrected::ID, "_swap_in")?);
    rt::gset(n::G__the_line_is_about_that_birthday, rt::import_from(crate::memory::corrected::ID, "_the_line_is_about_that_birthday")?);
    rt::gset(n::G__the_person_the_plan_is_about, rt::import_from(crate::memory::corrected::ID, "_the_person_the_plan_is_about")?);
    rt::gset(n::G__the_plan_before, rt::import_from(crate::memory::corrected::ID, "_the_plan_before")?);
    rt::gset(n::G__the_plan_on_the_table, rt::import_from(crate::memory::corrected::ID, "_the_plan_on_the_table")?);
    rt::gset(n::G__the_topic_with_the_new_clock, rt::import_from(crate::memory::corrected::ID, "_the_topic_with_the_new_clock")?);
    rt::gset(n::G__the_unit, rt::import_from(crate::memory::corrected::ID, "_the_unit")?);
    rt::gset(n::G__what_took_its_place, rt::import_from(crate::memory::corrected::ID, "_what_took_its_place")?);
    rt::gset(n::G__without_the_naming_verb, rt::import_from(crate::memory::corrected::ID, "_without_the_naming_verb")?);
    rt::gset(n::G_A_HAVE_QUESTION, rt::import_from(crate::memory::store_replies::ID, "A_HAVE_QUESTION")?);
    rt::gset(n::G__a_bare_limit_ask, rt::import_from(crate::memory::store_replies::ID, "_a_bare_limit_ask")?);
    rt::gset(n::G_ACTIVITY_ASK, rt::import_from(crate::memory::store_replies::ID, "ACTIVITY_ASK")?);
    rt::gset(n::G_ANSWER_MODULES, rt::import_from(crate::memory::store_replies::ID, "ANSWER_MODULES")?);
    rt::gset(n::G_ASK_WITHOUT_MY, rt::import_from(crate::memory::store_replies::ID, "ASK_WITHOUT_MY")?);
    rt::gset(n::G_BARE_WHAT_I_DO, rt::import_from(crate::memory::store_replies::ID, "BARE_WHAT_I_DO")?);
    rt::gset(n::G_CANT_HAVE, rt::import_from(crate::memory::store_replies::ID, "CANT_HAVE")?);
    rt::gset(n::G_CAN_HAVE, rt::import_from(crate::memory::store_replies::ID, "CAN_HAVE")?);
    rt::gset(n::G_CAN_THEY_HAVE, rt::import_from(crate::memory::store_replies::ID, "CAN_THEY_HAVE")?);
    rt::gset(n::G_CAN_THEY_HAVE_A_FOOD, rt::import_from(crate::memory::store_replies::ID, "CAN_THEY_HAVE_A_FOOD")?);
    rt::gset(n::G_CHECK_FOLLOWED, rt::import_from(crate::memory::store_replies::ID, "CHECK_FOLLOWED")?);
    rt::gset(n::G_DAY_IT, rt::import_from(crate::memory::store_replies::ID, "DAY_IT")?);
    rt::gset(n::G_DAY_THING, rt::import_from(crate::memory::store_replies::ID, "DAY_THING")?);
    rt::gset(n::G_EAT_ASK, rt::import_from(crate::memory::store_replies::ID, "EAT_ASK")?);
    rt::gset(n::G_FIRST_ASK, rt::import_from(crate::memory::store_replies::ID, "FIRST_ASK")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::store_replies::ID, "MONTHS")?);
    rt::gset(n::G_NO_RECORD, rt::import_from(crate::memory::store_replies::ID, "NO_RECORD")?);
    rt::gset(n::G_OTHER_FACT, rt::import_from(crate::memory::store_replies::ID, "OTHER_FACT")?);
    rt::gset(n::G_PLAN_MINE, rt::import_from(crate::memory::store_replies::ID, "PLAN_MINE")?);
    rt::gset(n::G_POINTS_BACK_AT_IT, rt::import_from(crate::memory::store_replies::ID, "POINTS_BACK_AT_IT")?);
    rt::gset(n::G_THEM, rt::import_from(crate::memory::store_replies::ID, "THEM")?);
    rt::gset(n::G_TIME_ASKS, rt::import_from(crate::memory::store_replies::ID, "TIME_ASKS")?);
    rt::gset(n::G_TIME_IT, rt::import_from(crate::memory::store_replies::ID, "TIME_IT")?);
    rt::gset(n::G_TIME_THING, rt::import_from(crate::memory::store_replies::ID, "TIME_THING")?);
    rt::gset(n::G_TOPIC_ASK, rt::import_from(crate::memory::store_replies::ID, "TOPIC_ASK")?);
    rt::gset(n::G_WHERE_PLAN, rt::import_from(crate::memory::store_replies::ID, "WHERE_PLAN")?);
    rt::gset(n::G_WHOLE_ASK, rt::import_from(crate::memory::store_replies::ID, "WHOLE_ASK")?);
    rt::gset(n::G_YES_NO_ASK, rt::import_from(crate::memory::store_replies::ID, "YES_NO_ASK")?);
    rt::gset(n::G__RELATION, rt::import_from(crate::memory::store_replies::ID, "_RELATION")?);
    rt::gset(n::G__a_feeling_about_what_they_said, rt::import_from(crate::memory::store_replies::ID, "_a_feeling_about_what_they_said")?);
    rt::gset(n::G__a_limit_kept_for_them, rt::import_from(crate::memory::store_replies::ID, "_a_limit_kept_for_them")?);
    rt::gset(n::G__a_number, rt::import_from(crate::memory::store_replies::ID, "_a_number")?);
    rt::gset(n::G__a_state_that_was, rt::import_from(crate::memory::store_replies::ID, "_a_state_that_was")?);
    rt::gset(n::G__a_thing, rt::import_from(crate::memory::store_replies::ID, "_a_thing")?);
    rt::gset(n::G__a_whole_answer_to_hand_back, rt::import_from(crate::memory::store_replies::ID, "_a_whole_answer_to_hand_back")?);
    rt::gset(n::G__about_the_bot_here, rt::import_from(crate::memory::store_replies::ID, "_about_the_bot_here")?);
    rt::gset(n::G__about_this_chat, rt::import_from(crate::memory::store_replies::ID, "_about_this_chat")?);
    rt::gset(n::G__activity_line, rt::import_from(crate::memory::store_replies::ID, "_activity_line")?);
    rt::gset(n::G__after_the_yes_no_frame, rt::import_from(crate::memory::store_replies::ID, "_after_the_yes_no_frame")?);
    rt::gset(n::G__age_compare, rt::import_from(crate::memory::store_replies::ID, "_age_compare")?);
    rt::gset(n::G__animal_family, rt::import_from(crate::memory::store_replies::ID, "_animal_family")?);
    rt::gset(n::G__asks, rt::import_from(crate::memory::store_replies::ID, "_asks")?);
    rt::gset(n::G__asks_about_someone, rt::import_from(crate::memory::store_replies::ID, "_asks_about_someone")?);
    rt::gset(n::G__at_the_clock, rt::import_from(crate::memory::store_replies::ID, "_at_the_clock")?);
    rt::gset(n::G__bare, rt::import_from(crate::memory::store_replies::ID, "_bare")?);
    rt::gset(n::G__behind_a_remembering_frame, rt::import_from(crate::memory::store_replies::ID, "_behind_a_remembering_frame")?);
    rt::gset(n::G__can_close, rt::import_from(crate::memory::store_replies::ID, "_can_close")?);
    rt::gset(n::G__canon_relation, rt::import_from(crate::memory::store_replies::ID, "_canon_relation")?);
    rt::gset(n::G__corrects, rt::import_from(crate::memory::store_replies::ID, "_corrects")?);
    rt::gset(n::G__count_of_a_kind, rt::import_from(crate::memory::store_replies::ID, "_count_of_a_kind")?);
    rt::gset(n::G__diet_reply, rt::import_from(crate::memory::store_replies::ID, "_diet_reply")?);
    rt::gset(n::G__folded, rt::import_from(crate::memory::store_replies::ID, "_folded")?);
    rt::gset(n::G__halves, rt::import_from(crate::memory::store_replies::ID, "_halves")?);
    rt::gset(n::G__how_far_along, rt::import_from(crate::memory::store_replies::ID, "_how_far_along")?);
    rt::gset(n::G__is_or_are, rt::import_from(crate::memory::store_replies::ID, "_is_or_are")?);
    rt::gset(n::G__kind, rt::import_from(crate::memory::store_replies::ID, "_kind")?);
    rt::gset(n::G__longest, rt::import_from(crate::memory::store_replies::ID, "_longest")?);
    rt::gset(n::G__name_they_answered, rt::import_from(crate::memory::store_replies::ID, "_name_they_answered")?);
    rt::gset(n::G__named_person, rt::import_from(crate::memory::store_replies::ID, "_named_person")?);
    rt::gset(n::G__names_its_thing, rt::import_from(crate::memory::store_replies::ID, "_names_its_thing")?);
    rt::gset(n::G__names_minutes, rt::import_from(crate::memory::store_replies::ID, "_names_minutes")?);
    rt::gset(n::G__names_the_thing, rt::import_from(crate::memory::store_replies::ID, "_names_the_thing")?);
    rt::gset(n::G__other_person_reply, rt::import_from(crate::memory::store_replies::ID, "_other_person_reply")?);
    rt::gset(n::G__person_from_pronoun, rt::import_from(crate::memory::store_replies::ID, "_person_from_pronoun")?);
    rt::gset(n::G__plain_line, rt::import_from(crate::memory::store_replies::ID, "_plain_line")?);
    rt::gset(n::G__plans_reply, rt::import_from(crate::memory::store_replies::ID, "_plans_reply")?);
    rt::gset(n::G__reads_as_the_invitation, rt::import_from(crate::memory::store_replies::ID, "_reads_as_the_invitation")?);
    rt::gset(n::G__remembers_fact, rt::import_from(crate::memory::store_replies::ID, "_remembers_fact")?);
    rt::gset(n::G__repeat_ask, rt::import_from(crate::memory::store_replies::ID, "_repeat_ask")?);
    rt::gset(n::G__restated, rt::import_from(crate::memory::store_replies::ID, "_restated")?);
    rt::gset(n::G__says_something, rt::import_from(crate::memory::store_replies::ID, "_says_something")?);
    rt::gset(n::G__says_the_verb, rt::import_from(crate::memory::store_replies::ID, "_says_the_verb")?);
    rt::gset(n::G__seconds, rt::import_from(crate::memory::store_replies::ID, "_seconds")?);
    rt::gset(n::G__sentences, rt::import_from(crate::memory::store_replies::ID, "_sentences")?);
    rt::gset(n::G__someone_else_named, rt::import_from(crate::memory::store_replies::ID, "_someone_else_named")?);
    rt::gset(n::G__statement, rt::import_from(crate::memory::store_replies::ID, "_statement")?);
    rt::gset(n::G__summary_reply, rt::import_from(crate::memory::store_replies::ID, "_summary_reply")?);
    rt::gset(n::G__swapped_lines, rt::import_from(crate::memory::store_replies::ID, "_swapped_lines")?);
    rt::gset(n::G__the_animal_of_the_pick, rt::import_from(crate::memory::store_replies::ID, "_the_animal_of_the_pick")?);
    rt::gset(n::G__the_back_this_turn, rt::import_from(crate::memory::store_replies::ID, "_the_back_this_turn")?);
    rt::gset(n::G__the_bot_name, rt::import_from(crate::memory::store_replies::ID, "_the_bot_name")?);
    rt::gset(n::G__the_budget_on_the_answer, rt::import_from(crate::memory::store_replies::ID, "_the_budget_on_the_answer")?);
    rt::gset(n::G__the_call_from_the_advice, rt::import_from(crate::memory::store_replies::ID, "_the_call_from_the_advice")?);
    rt::gset(n::G__the_condition, rt::import_from(crate::memory::store_replies::ID, "_the_condition")?);
    rt::gset(n::G__the_job_was_just_said, rt::import_from(crate::memory::store_replies::ID, "_the_job_was_just_said")?);
    rt::gset(n::G__the_limit_the_last_line_gave, rt::import_from(crate::memory::store_replies::ID, "_the_limit_the_last_line_gave")?);
    rt::gset(n::G__the_limit_they_share, rt::import_from(crate::memory::store_replies::ID, "_the_limit_they_share")?);
    rt::gset(n::G__the_person_still_in_hand, rt::import_from(crate::memory::store_replies::ID, "_the_person_still_in_hand")?);
    rt::gset(n::G__the_plans_in_date_order, rt::import_from(crate::memory::store_replies::ID, "_the_plans_in_date_order")?);
    rt::gset(n::G__the_prep_day, rt::import_from(crate::memory::store_replies::ID, "_the_prep_day")?);
    rt::gset(n::G_STATES_A_LIMIT, rt::import_from(crate::memory::store_replies::ID, "STATES_A_LIMIT")?);
    rt::gset(n::G__the_same_fact_about_someone, rt::import_from(crate::memory::store_replies::ID, "_the_same_fact_about_someone")?);
    rt::gset(n::G__the_store_reply, rt::import_from(crate::memory::store_replies::ID, "_the_store_reply")?);
    rt::gset(n::G__the_things, rt::import_from(crate::memory::store_replies::ID, "_the_things")?);
    rt::gset(n::G__told_phrase, rt::import_from(crate::memory::store_replies::ID, "_told_phrase")?);
    rt::gset(n::G__vary, rt::import_from(crate::memory::store_replies::ID, "_vary")?);
    rt::gset(n::G__which_comes_first, rt::import_from(crate::memory::store_replies::ID, "_which_comes_first")?);
    rt::gset(n::G__who_is_the_name_reply, rt::import_from(crate::memory::store_replies::ID, "_who_is_the_name_reply")?);
    rt::gset(n::G__yours, rt::import_from(crate::memory::store_replies::ID, "_yours")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::store_replies::ID, "ack")?);
    rt::gset(n::G_company, rt::import_from(crate::memory::store_replies::ID, "company")?);
    rt::gset(n::G_content, rt::import_from(crate::memory::store_replies::ID, "content")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::store_replies::ID, "current")?);
    rt::gset(n::G_decided, rt::import_from(crate::memory::store_replies::ID, "decided")?);
    rt::gset(n::G_enough_reply, rt::import_from(crate::memory::store_replies::ID, "enough_reply")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::store_replies::ID, "extract")?);
    rt::gset(n::G_family_name, rt::import_from(crate::memory::store_replies::ID, "family_name")?);
    rt::gset(n::G_forget, rt::import_from(crate::memory::store_replies::ID, "forget")?);
    rt::gset(n::G_guest, rt::import_from(crate::memory::store_replies::ID, "guest")?);
    rt::gset(n::G_how_many, rt::import_from(crate::memory::store_replies::ID, "how_many")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::store_replies::ID, "last_user")?);
    rt::gset(n::G_name, rt::import_from(crate::memory::store_replies::ID, "name")?);
    rt::gset(n::G_note, rt::import_from(crate::memory::store_replies::ID, "note")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::store_replies::ID, "others")?);
    rt::gset(n::G_pick, rt::import_from(crate::memory::store_replies::ID, "pick")?);
    rt::gset(n::G_plans, rt::import_from(crate::memory::store_replies::ID, "plans")?);
    rt::gset(n::G_rates_reader, rt::import_from(crate::memory::store_replies::ID, "rates_reader")?);
    rt::gset(n::G_recall, rt::import_from(crate::memory::store_replies::ID, "recall")?);
    rt::gset(n::G_recent, rt::import_from(crate::memory::store_replies::ID, "recent")?);
    rt::gset(n::G_remember, rt::import_from(crate::memory::store_replies::ID, "remember")?);
    rt::gset(n::G_remember_other, rt::import_from(crate::memory::store_replies::ID, "remember_other")?);
    rt::gset(n::G_reminded, rt::import_from(crate::memory::store_replies::ID, "reminded")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::store_replies::ID, "stem")?);
    rt::gset(n::G_thread, rt::import_from(crate::memory::store_replies::ID, "thread")?);
    rt::gset(n::G_told_about, rt::import_from(crate::memory::store_replies::ID, "told_about")?);
    rt::gset(n::G_units, rt::import_from(crate::memory::store_replies::ID, "units")?);
    rt::gset(n::G_until_answer, rt::import_from(crate::memory::store_replies::ID, "until_answer")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::store_replies::ID, "user")?);
    rt::gset(n::G_when_answer, rt::import_from(crate::memory::store_replies::ID, "when_answer")?);
    rt::gset(n::G_REPEAT_WORDS, rt::import_from(crate::memory::store_replies::ID, "REPEAT_WORDS")?);
    rt::gset(n::G_asks_again, rt::import_from(crate::memory::store_replies::ID, "asks_again")?);
    rt::gset(n::G_AGE_FIX, rt::pattern(&rt::add(&rt::add(rt::k(K + 223), &rt::g_checked(n::G_AGE_IN_WORDS, "AGE_IN_WORDS")?)?, rt::k(K + 224 /* )\\b(?!\\s+of\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTING, rt::pattern(rt::k(K + 225), &V::Int(2))?);
    rt::gset(n::G__fix_a_persons_age, rt::def(&SIG__fix_a_persons_age, vec![], self::_fix_a_persons_age));
    rt::gset(n::G_WEEKS_FIX, rt::pattern(rt::k(K + 226 /* \\b(?P<weeks>\\d{1,2})\\s*(?:weeks?|wks?)\\b */), &V::Int(2))?);
    rt::gset(n::G__fix_the_weeks_of_a_pregnancy, rt::def(&SIG__fix_the_weeks_of_a_pregnancy, vec![], self::_fix_the_weeks_of_a_pregnancy));
    rt::gset(n::G_PREGNANCY_SAID_AGAIN, rt::pattern(rt::k(K + 227 /* \\b(?:pregnant|expecting)\\b */), &V::Int(2))?);
    rt::gset(n::G_NAME_FIX, rt::pattern(rt::k(K + 228), &V::Int(2))?);
    rt::gset(n::G_NAME_NOT_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 229 /* not called named now really also still a an the */))?], &[])?);
    rt::gset(n::G_A_NAME_AFTER_A_PRONOUN, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G_A_NAME_WITH_ITS_VERB, rt::pattern(rt::k(K + 231 /* \\b(?:called|named)\\s+(?P<name>[A-Za-z][A-Za-z'-]{1,19})\\b */), &V::Int(2))?);
    rt::gset(n::G__fix_a_pets_name, rt::def(&SIG__fix_a_pets_name, vec![], self::_fix_a_pets_name));
    rt::gset(n::G_ANOTHER_ANIMAL, rt::pattern(rt::k(K + 232 /* \\b(?:other|second|another|also|third)\\b */), &V::Int(2))?);
    rt::gset(n::G__pets_of, rt::def(&SIG__pets_of, vec![], self::_pets_of));
    rt::gset(n::G__a_pet_new_this_line, rt::def(&SIG__a_pet_new_this_line, vec![], self::_a_pet_new_this_line));
    rt::gset(n::G__another_animal_is_named, rt::def(&SIG__another_animal_is_named, vec![], self::_another_animal_is_named));
    rt::gset(n::G__two_of_the_animal_are_kept, rt::def(&SIG__two_of_the_animal_are_kept, vec![], self::_two_of_the_animal_are_kept));
    rt::gset(n::G__the_turn_before_said, rt::def(&SIG__the_turn_before_said, vec![], self::_the_turn_before_said));
    rt::gset(n::G_CORRECTS_A_MAKE, rt::pattern(rt::k(K + 233), &V::Int(2))?);
    rt::gset(n::G__fix_the_make_of_a_thing, rt::def(&SIG__fix_the_make_of_a_thing, vec![], self::_fix_the_make_of_a_thing));
    rt::gset(n::G__fix_a_persons_name, rt::def(&SIG__fix_a_persons_name, vec![], self::_fix_a_persons_name));
    rt::gset(n::G_NAME_GIVEN, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G_NOT_A_NAME_AFTER_CALLED, rt::b(B::frozenset, &[rt::split(rt::k(K + 235))?], &[])?);
    rt::gset(n::G__the_name_they_gave_to_the_person_they_mean, rt::def(&SIG__the_name_they_gave_to_the_person_they_mean, vec![], self::_the_name_they_gave_to_the_person_they_mean));
    rt::gset(n::G_NUMBER, rt::pattern(rt::k(K + 236), &V::Int(0))?);
    rt::gset(n::G__a_person, rt::def(&SIG__a_person, vec![], self::_a_person));
    rt::gset(n::G_PAIR_WITHOUT_A_MARKER, V::tuple(vec![rt::pattern(rt::k(K + 237), &V::Int(2))?, rt::pattern(rt::k(K + 238), &V::Int(2))?, rt::pattern(rt::k(K + 239), &V::Int(2))?]));
    rt::gset(n::G_NOT_A_NEW_VALUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 240))?], &[])?);
    rt::gset(n::G__a_correction_without_a_marker, rt::def(&SIG__a_correction_without_a_marker, vec![], self::_a_correction_without_a_marker));
    rt::gset(n::G__a_person_called, rt::def(&SIG__a_person_called, vec![], self::_a_person_called));
    rt::gset(n::G__stated_value, rt::def(&SIG__stated_value, vec![], self::_stated_value));
    rt::gset(n::G_TOO_AS_WELL, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G__a_second_persons_limit, rt::def(&SIG__a_second_persons_limit, vec![], self::_a_second_persons_limit));
    rt::gset(n::G__drop_value, rt::def(&SIG__drop_value, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_drop_value));
    rt::gset(n::G__plan_names, rt::def(&SIG__plan_names, vec![], self::_plan_names));
    rt::gset(n::G__drop_from_plan, rt::def(&SIG__drop_from_plan, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_drop_from_plan));
    rt::gset(n::G__names_this, rt::def(&SIG__names_this, vec![], self::_names_this));
    rt::gset(n::G__budget_sign, rt::def(&SIG__budget_sign, vec![], self::_budget_sign));
    rt::gset(n::G_OTHER_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 242))?], &[])?);
    rt::gset(n::G__a_feeling_about_their_own_news, rt::def(&SIG__a_feeling_about_their_own_news, vec![], self::_a_feeling_about_their_own_news));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![V::Undef, V::None], self::takes_as_it_comes));
    rt::gset(n::G__the_ask_about_how_it_went, rt::def(&SIG__the_ask_about_how_it_went, vec![], self::_the_ask_about_how_it_went));
    rt::gset(n::G__a_count_from_the_date, rt::def(&SIG__a_count_from_the_date, vec![], self::_a_count_from_the_date));
    rt::gset(n::G_FIGURE_MONEY, rt::k(K + 243).clone());
    rt::gset(n::G_FIGURE_ASK, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G_FIGURE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 245))?], &[])?);
    rt::gset(n::G_FIGURE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 246))?], &[])?);
    rt::gset(n::G__the_unit_asked, rt::def(&SIG__the_unit_asked, vec![], self::_the_unit_asked));
    rt::gset(n::G_ACTION_DURATION, rt::pattern(rt::k(K + 247), &V::Int(2))?);
    rt::gset(n::G_ACTION_AMOUNT, rt::pattern(rt::k(K + 248), &V::Int(2))?);
    rt::gset(n::G__the_clause, rt::def(&SIG__the_clause, vec![], self::_the_clause));
    rt::gset(n::G_A_MONEY_FIGURE, rt::pattern(rt::k(K + 249), &V::Int(2))?);
    rt::gset(n::G_A_PERCENT_FIGURE, rt::pattern(rt::k(K + 250), &V::Int(2))?);
    rt::gset(n::G__the_money_figures, rt::def(&SIG__the_money_figures, vec![], self::_the_money_figures));
    rt::gset(n::G__the_figures_in, rt::def(&SIG__the_figures_in, vec![], self::_the_figures_in));
    rt::gset(n::G__the_figure_the_answer_names, rt::def(&SIG__the_figure_the_answer_names, vec![], self::_the_figure_the_answer_names));
    rt::gset(n::G__a_figure_of_those_units, rt::def(&SIG__a_figure_of_those_units, vec![], self::_a_figure_of_those_units));
    rt::gset(n::G_LISTED_FIGURE, rt::pattern(rt::k(K + 251 /* (?:,|;)\\s*\\d+(?:\\s*(?:to|-|or)\\s*\\d+)?\\s+for\\b */), &V::Int(2))?);
    rt::gset(n::G_A_RATE_ASK, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G_A_RATE_STATED, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G__the_time_they_put_right, rt::def(&SIG__the_time_they_put_right, vec![], self::_the_time_they_put_right));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__asks_to_hear_it_again, rt::def(&SIG__asks_to_hear_it_again, vec![], self::_asks_to_hear_it_again));
    rt::gset(n::G__asks_about_someone_else, rt::def(&SIG__asks_about_someone_else, vec![], self::_asks_about_someone_else));
    rt::gset(n::G_SAID_AGAIN, rt::pattern(rt::k(K + 254 /* \\bi\\s+(?:mean|meant)(?:\\s+to\\s+say)?\\b */), &V::Int(2))?);
    rt::gset(n::G_SORRY_OPENS_A_CORRECTION, rt::pattern(rt::k(K + 255 /* \\b(?:sorry|soz)\\b */), &V::Int(2))?);
    rt::gset(n::G__note_a_corrected_fact, rt::def(&SIG__note_a_corrected_fact, vec![], self::_note_a_corrected_fact));
    rt::gset(n::G__note_a_fact_moved, rt::def(&SIG__note_a_fact_moved, vec![], self::_note_a_fact_moved));
    rt::gset(n::G_RECALL_WRAPPER, rt::pattern(rt::k(K + 256), &V::Int(2))?);
    rt::gset(n::G_RECALL_SLOTS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 257 /* \\b(?:names?|called)\\b */), &V::Int(2))?, rt::k(K + 154 /* what */).clone(), rt::k(K + 34 /* name */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 258 /* \\b(?:birthday|bday|dob|date\\s+of\\s+birth)\\b */), &V::Int(2))?, rt::k(K + 87 /* when */).clone(), rt::k(K + 180 /* birthday */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 259 /* \\b(?:ages?)\\b */), &V::Int(2))?, rt::k(K + 103 /* how old */).clone(), rt::k(K + 52 /* age */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 260 /* \\b(?:budget|salary|wage|rent|target|savings?)\\b */), &V::Int(2))?, rt::k(K + 154 /* what */).clone(), V::None]), V::tuple(vec![rt::pattern(rt::k(K + 261 /* \\b(?:address|postcode|number|time|date)\\b */), &V::Int(2))?, rt::k(K + 154 /* what */).clone(), V::None])]));
    rt::gset(n::G_RECALL_POSSESSIVE, rt::pattern(rt::k(K + 262 /* ^\\s*(?P<poss>my|our|his|her|their)\\b */), &V::Int(2))?);
    rt::gset(n::G_RECALL_SLOTS_BY_POSSESSIVE, rt::pattern(rt::k(K + 263), &V::Int(2))?);
    rt::gset(n::G_SHE_OR_HE, rt::k(K + 264).clone());
    rt::gset(n::G_SLOT_WORDS, { let mut d705 = rt::Dict::default();
rt::dict_put(&mut d705, rt::k(K + 52 /* age */).clone(), rt::pattern(rt::k(K + 265 /* \\b\\d|\\b(?:age|aged|old)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d705, rt::k(K + 34 /* name */).clone(), rt::pattern(rt::k(K + 266 /* \\b(?:name|called|named|calls)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d705, rt::k(K + 180 /* birthday */).clone(), rt::pattern(rt::k(K + 267), &V::Int(2))?)?;
V::dict(d705) });
    rt::gset(n::G__a_word_for_the_slot, rt::def(&SIG__a_word_for_the_slot, vec![], self::_a_word_for_the_slot));
    rt::gset(n::G__the_ask_behind_the_recall, rt::def(&SIG__the_ask_behind_the_recall, vec![], self::_the_ask_behind_the_recall));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_WORK_ON_IT, rt::pattern(rt::k(K + 268 /* \\b[a-z]{3,}\\s+it\\b */), &V::Int(2))?);
    rt::gset(n::G__about_the_verb, rt::def(&SIG__about_the_verb, vec![], self::_about_the_verb));
    rt::gset(n::G__remember_dislikes, rt::def(&SIG__remember_dislikes, vec![V::Undef, V::Undef, rt::k(K + 23).clone()], self::_remember_dislikes));
    rt::gset(n::G__diet_reply, rt::def(&SIG__diet_reply, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_diet_reply));
    rt::gset(n::G_FACT_WORDS, rt::b(B::frozenset, &[rt::k(K + 269).clone()], &[])?);
    rt::gset(n::G__a_fact_word, rt::def(&SIG__a_fact_word, vec![], self::_a_fact_word));
    rt::gset(n::G__a_callback_that_names_its_thing, rt::def(&SIG__a_callback_that_names_its_thing, vec![], self::_a_callback_that_names_its_thing));
    'l707: for x706 in rt::iter(rt::k(K + 270))? {
        let w708 = x706;
        let u708 = rt::unpack(&w708, 2)?;
        rt::gset(n::G__concept, u708[0].clone());
        rt::gset(n::G__words, u708[1].clone());
        'l710: for x709 in rt::iter(&rt::split(&rt::g_checked(n::G__words, "_words")?)?)? {
            rt::gset(n::G__word, x709);
            let w711 = rt::g_checked(n::G__concept, "_concept")?;
            rt::set_index(&rt::g_checked(n::G_CONCEPTS, "CONCEPTS")?, &rt::g_checked(n::G__word, "_word")?, w711)?;
        }
    }
    'l713: for x712 in rt::iter(&rt::getattr(&rt::g_checked(n::G_extract, "extract")?, "COUNTRIES")?)? {
        rt::gset(n::G__country, x712);
        let _ = rt::method(&rt::g_checked(n::G_CONCEPTS, "CONCEPTS")?, "setdefault", &[rt::lower(&rt::g_checked(n::G__country, "_country")?)?, rt::k(K + 271 /* holiday */).clone()], &[])?;
    }
    rt::gset(n::G__points_back_at_nothing, rt::def(&SIG__points_back_at_nothing, vec![], self::_points_back_at_nothing));
    rt::gset(n::G__a_recall_about_nothing, rt::def(&SIG__a_recall_about_nothing, vec![], self::_a_recall_about_nothing));
    rt::gset(n::G_A_RECALL_IN_ANOTHER_SHAPE, rt::pattern(rt::k(K + 272), &V::Int(2))?);
    rt::gset(n::G_RECALL_NAMES_NOTHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 273))?], &[])?);
    rt::gset(n::G__names_nothing_in_a_recall, rt::def(&SIG__names_nothing_in_a_recall, vec![], self::_names_nothing_in_a_recall));
    rt::gset(n::G__a_recall_frame_about_nothing, rt::def(&SIG__a_recall_frame_about_nothing, vec![], self::_a_recall_frame_about_nothing));
    rt::gset(n::G__an_ask_about_nothing, rt::def(&SIG__an_ask_about_nothing, vec![], self::_an_ask_about_nothing));
    rt::gset(n::G__the_last_ask_about_the_bot, rt::def(&SIG__the_last_ask_about_the_bot, vec![], self::_the_last_ask_about_the_bot));
    rt::gset(n::G__fits, rt::def(&SIG__fits, vec![], self::_fits));
    rt::gset(n::G__asks_whether_we_followed, rt::def(&SIG__asks_whether_we_followed, vec![], self::_asks_whether_we_followed));
    rt::gset(n::G__the_group_size_ask, rt::def(&SIG__the_group_size_ask, vec![], self::_the_group_size_ask));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
