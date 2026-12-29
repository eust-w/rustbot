//! Generated from `bot/compose/fit.py` by tools/py2rs.py.
//!
//! What kind of answer a line wants, and whether a reply gives it.
//!
//! The understanding engine says what a line is about and which question words it carries
//! (`memory["understood"]["asks"]`). It does not say what shape of answer the person is owed: a
//! `how_long` line wants a time, a `where` line a place, a `which` line a pick, a bare `yesno` a
//! verdict. This module reads that shape from the whole line, and checks a reply for it.
//!
//! The reading runs once per turn in `bot/modules/intent.py`, which writes
//! `memory["understood"]["wants"]` before any other observer runs. The check is for the composer and
//! for `tools/intent.py`: a reply on the right topic that does not answer the question - the story of
//! what rice is for, for "how long does rice take" - is a miss even though it reads well.
//!
//! The labels are the lane's fixed list, and a module may return None rather than guess:
//!
//!     time      a duration or a clock time ........ "about 12 minutes", "by Friday", "1 to 1.5 bar"
//!     amount    a quantity, price or sum .......... "about 2 kilos", "£3.50", "21 ÷ 3 = 7"
//!     place     somewhere to go ................... "the post office", "Antarctica"
//!     person    who to ask ........................ "the vet", "your GP", "Napoleon"
//!     meaning   what the thing is ................. "An APR is the yearly cost..."
//!     yesno     a yes or a no ..................... "Yes", "Straight in is fine", "No need"
//!     pick      which of two or more .............. "Replace it", "Oat milk for coffee"
//!     steps     what to do, in order .............. "First..., then..."
//!     options   a few ideas ....................... "one, or two, or three" (not one idea)
//!     reason    why it happens .................... "because...", "that's why..."
//!     opinion   what the bot makes of it .......... not checkable by words
//!     advice    what the person might do .......... not checkable by words
//!     comfort   an answer to something hard ....... not checkable by words
//!     answer    anything else ..................... not checkable by words
//!
//! `wants` reads the shape. `gives` says True when a reply's opening sentence gives that shape,
//! False when it can say what the reply gives instead (a shrug, or an unmistakable other shape), and
//! None where words cannot tell - the soft labels above, and an opening the cue list has nothing
//! for. It is a finder, not a mark: "eight to ten years" is a time without a digit and "straight in
//! is fine" is a yes without the word yes, so every check is written to be right more often than it
//! is wrong and to say nothing where it cannot be sure.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 32;
const K: u32 = 3784;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5666;
    pub const G_TIME: u32 = 5667;
    pub const G_AMOUNT: u32 = 5668;
    pub const G_PLACE: u32 = 5669;
    pub const G_PERSON: u32 = 5670;
    pub const G_MEANING: u32 = 5671;
    pub const G_YESNO: u32 = 5672;
    pub const G_PICK: u32 = 5673;
    pub const G_COMPARE: u32 = 5674;
    pub const G_STEPS: u32 = 5675;
    pub const G_OPTIONS: u32 = 5676;
    pub const G_REASON: u32 = 5677;
    pub const G_OPINION: u32 = 5678;
    pub const G_ADVICE: u32 = 5679;
    pub const G_COMFORT: u32 = 5680;
    pub const G_ANSWER: u32 = 5681;
    pub const G_WANTS: u32 = 5682;
    pub const G_SOFT: u32 = 5683;
    pub const G_ASKED_FOR: u32 = 5684;
    pub const G_A_RULE_THAT_SETTLES_IT: u32 = 5685;
    pub const G_AN_OFFER_NOT_A_TEST: u32 = 5686;
    pub const G_A_STANDING_AFTER_THE_TEST: u32 = 5687;
    pub const G__the_rule_settles_it: u32 = 5688;
    pub const G_A_FEW_THINGS: u32 = 5689;
    pub const G__said: u32 = 5690;
    pub const G__a_who_a_person_owns: u32 = 5691;
    pub const G_PICK_SIDES: u32 = 5692;
    pub const G_DIFFERENCE: u32 = 5693;
    pub const G_SPECIFIC_ASKS: u32 = 5694;
    pub const G_KINDS_OF: u32 = 5695;
    pub const G_NOT_KINDS_OF: u32 = 5696;
    pub const G_STEPS_ASK: u32 = 5697;
    pub const G_COUNTED_STEPS: u32 = 5698;
    pub const G_MEMBERS_ASK: u32 = 5699;
    pub const G_COMPARISON: u32 = 5700;
    pub const G_COMPARED: u32 = 5701;
    pub const G_NOT_A_COMPARISON: u32 = 5702;
    pub const G__SIDE: u32 = 5703;
    pub const G__THE: u32 = 5704;
    pub const G_SIDE_PAIRS: u32 = 5705;
    pub const G_EXPLICIT_COMPARE: u32 = 5706;
    pub const G__names_a_pair: u32 = 5707;
    pub const G__asks_about_them: u32 = 5708;
    pub const G_OPEN_WHO_HELP: u32 = 5709;
    pub const G_HELP_ME: u32 = 5710;
    pub const G_FIX_ASK: u32 = 5711;
    pub const G_HELP_ASK_ANY: u32 = 5712;
    pub const G_HELP_ASK_NO_TASK: u32 = 5713;
    pub const G_HELP_WORD: u32 = 5714;
    pub const G__a_help_ask_that_names_nothing: u32 = 5715;
    pub const G_HOW_I: u32 = 5716;
    pub const G_COMPARE_MYSELF: u32 = 5717;
    pub const G_HOW_SOON: u32 = 5718;
    pub const G_METHOD_OPENS: u32 = 5719;
    pub const G_HOW_MEASURE: u32 = 5720;
    pub const G_HOW_MEASURE_HEAD: u32 = 5721;
    pub const G_WHAT_DOES_MEASURE: u32 = 5722;
    pub const G_PRICE_IDIOM: u32 = 5723;
    pub const G_COSTS_NOTHING: u32 = 5724;
    pub const G_CONVERSION: u32 = 5725;
    pub const G_CONVERTED_FIGURE: u32 = 5726;
    pub const G_LEADING_JOIN: u32 = 5727;
    pub const G_WHEN_ASKS: u32 = 5728;
    pub const G_ASKS_WHEN: u32 = 5729;
    pub const G_WHICH_DAY_IS_BEST: u32 = 5730;
    pub const G_GOOD_THING: u32 = 5731;
    pub const G_GOOD_WAY: u32 = 5732;
    pub const G_GOOD_FIGURE_WORD: u32 = 5733;
    pub const G_WHAT_ARE_TIMES: u32 = 5734;
    pub const G_VERDICT_FRAME: u32 = 5735;
    pub const G_GOOD_FIGURE: u32 = 5736;
    pub const G_JUDGED_MEASURE: u32 = 5737;
    pub const G_ON_THE_CLOCK: u32 = 5738;
    pub const G_ASKS_YES_OR_NO: u32 = 5739;
    pub const G_A_GOOD_TIME: u32 = 5740;
    pub const G_LONG_TIME: u32 = 5741;
    pub const G_HOW_IT_WORKS: u32 = 5742;
    pub const G_WRITTEN_THING: u32 = 5743;
    pub const G_THING_THAT_EXTENDS: u32 = 5744;
    pub const G_HOW_TO_DO: u32 = 5745;
    pub const G_HOW_ARE_YOU: u32 = 5746;
    pub const G_HOW_IT_WENT: u32 = 5747;
    pub const G_HOW_IT_HAPPENED: u32 = 5748;
    pub const G_ASKS_OUT_LOUD: u32 = 5749;
    pub const G_COST_ASK: u32 = 5750;
    pub const G_WHAT_IS_PER: u32 = 5751;
    pub const G_COST_STANDS_IN: u32 = 5752;
    pub const G_A_FIGURE_OF_A_MONEY_VERB: u32 = 5753;
    pub const G_MONEY_VERB_NOT_A_PRICE: u32 = 5754;
    pub const G_SUM_OUT_LOUD: u32 = 5755;
    pub const G_SUM_ASKS: u32 = 5756;
    pub const G_NOT_A_FIGURE: u32 = 5757;
    pub const G_WHAT_ELSE_WITH: u32 = 5758;
    pub const G_WHAT_ELSE_STEPS: u32 = 5759;
    pub const G_PICK_ONE: u32 = 5760;
    pub const G_PAIRING_ASK: u32 = 5761;
    pub const G_PICK_ONE_OF_A_KIND: u32 = 5762;
    pub const G_PRICE_ADJECTIVE: u32 = 5763;
    pub const G_PRICE_ADJECTIVE_KEEPS: u32 = 5764;
    pub const G_PRICE_ADJECTIVE_THE_ASK_IS_LATER: u32 = 5765;
    pub const G_PRICE_ADJECTIVE_WHY: u32 = 5766;
    pub const G_WHAT_TO_DO: u32 = 5767;
    pub const G_WHAT_YOU_DO: u32 = 5768;
    pub const G_WHAT_YOU_TAKE: u32 = 5769;
    pub const G_WHAT_I_NEED: u32 = 5770;
    pub const G_NEED_TO_DO: u32 = 5771;
    pub const G_WHAT_FIGURE: u32 = 5772;
    pub const G_WHAT_AGE: u32 = 5773;
    pub const G_WHAT_THING_FRAGMENT: u32 = 5774;
    pub const G_WHAT_HELPS: u32 = 5775;
    pub const G_WHAT_TO_BAKE: u32 = 5776;
    pub const G_WHAT_TO_OPENS: u32 = 5777;
    pub const G_WHAT_TO_PICK: u32 = 5778;
    pub const G_WHAT_TO_STEPS: u32 = 5779;
    pub const G_WHAT_I_WRITE: u32 = 5780;
    pub const G_WHAT_I_GROW: u32 = 5781;
    pub const G_REPORTED: u32 = 5782;
    pub const G_SUBSTITUTE: u32 = 5783;
    pub const G_A_RECALL_ASK: u32 = 5784;
    pub const G_HAVE_RECALL: u32 = 5785;
    pub const G_NOT_STEPS: u32 = 5786;
    pub const G_OTHER_QUESTION: u32 = 5787;
    pub const G_NEED_TO: u32 = 5788;
    pub const G_NEED_TO_ASKED: u32 = 5789;
    pub const G_MEASURE_LABELS: u32 = 5790;
    pub const G_QUESTION_IN_THE_LINE: u32 = 5791;
    pub const G_WHERE_START: u32 = 5792;
    pub const G_ORIGIN_ASK: u32 = 5793;
    pub const G_MADE_OF: u32 = 5794;
    pub const G_ORIGIN_PERSON: u32 = 5795;
    pub const G_ASKS_ITS_OWN_YES_NO: u32 = 5796;
    pub const G_WHERE_POINT: u32 = 5797;
    pub const G_WHERE_RECALL: u32 = 5798;
    pub const G_WHERE_ALONE: u32 = 5799;
    pub const G__whole: u32 = 5800;
    pub const G_HOW_TO_ANSWER: u32 = 5801;
    pub const G_WHO_AND_MEASURE: u32 = 5802;
    pub const G_WHO_OF_A_PRONOUN: u32 = 5803;
    pub const G_WHO_OF_A_NOUN: u32 = 5804;
    pub const G_WHO_OPENS: u32 = 5805;
    pub const G_BEST_WAY: u32 = 5806;
    pub const G_GOOD_MEASURE: u32 = 5807;
    pub const G_GOOD_ONE: u32 = 5808;
    pub const G_GIVE_ME_ONE: u32 = 5809;
    pub const G_GIVE_ME_A_FEW: u32 = 5810;
    pub const G_GIVE_ME_NOT_A_THING: u32 = 5811;
    pub const G_GIVE_ME_AN_IDIOM: u32 = 5812;
    pub const G_GIVE_ME_MADE_UP: u32 = 5813;
    pub const G_GIVE_ME_LEAD_IN: u32 = 5814;
    pub const G__the_give_is_to_the_bot: u32 = 5815;
    pub const G_A_THING_TO_GIVE: u32 = 5816;
    pub const G_A_PERSON_TO_GIVE: u32 = 5817;
    pub const G_GIVING_FRAME: u32 = 5818;
    pub const G_NOT_A_GIVING_THING: u32 = 5819;
    pub const G_HOW_COME: u32 = 5820;
    pub const G_BEST_OF_MANY: u32 = 5821;
    pub const G_A_PRICE_ASK: u32 = 5822;
    pub const G_NOT_A_PRICE_ASK: u32 = 5823;
    pub const G_WHAT_ARE_MINE: u32 = 5824;
    pub const G_MY_THING_CALLED: u32 = 5825;
    pub const G_RECALL_OF_MINE: u32 = 5826;
    pub const G_ASKS_FOR_MEANING: u32 = 5827;
    pub const G_STEPS_ARE_COUNTED: u32 = 5828;
    pub const G_STEPS_AS_A_DISTANCE: u32 = 5829;
    pub const G_HOW_ASK_FORM: u32 = 5830;
    pub const G_HOW_MANY_TIME: u32 = 5831;
    pub const G_A_SIZE_LONG: u32 = 5832;
    pub const G_A_DURATION_WORD: u32 = 5833;
    pub const G_REASON_ASK: u32 = 5834;
    pub const G_DOING_WRONG: u32 = 5835;
    pub const G_WRONG_ASKED_ABOUT: u32 = 5836;
    pub const G_WRONG_RECALL: u32 = 5837;
    pub const G_POINT_ASK: u32 = 5838;
    pub const G_POINT_NOT_A_THING: u32 = 5839;
    pub const G_FOLLOWUP: u32 = 5840;
    pub const G_NEW_ASK: u32 = 5841;
    pub const G_RECALL_SAID: u32 = 5842;
    pub const G_RECALL_NOT: u32 = 5843;
    pub const G_RECALL_TIME: u32 = 5844;
    pub const G_RECALL_AMOUNT: u32 = 5845;
    pub const G_RECALL_PLACE: u32 = 5846;
    pub const G_RECALL_PERSON: u32 = 5847;
    pub const G_RECALL_KIND_NOUN: u32 = 5848;
    pub const G_RECALL_PRONOUN: u32 = 5849;
    pub const G_RECALL_KIND_NOUN_ASK: u32 = 5850;
    pub const G__recall_wants: u32 = 5851;
    pub const G__recall_kind_in_front: u32 = 5852;
    pub const G__recall_kind_named: u32 = 5853;
    pub const G_RECALL_SHAPE_BEFORE: u32 = 5854;
    pub const G_RECALL_SHAPE_BEFORE_KIND: u32 = 5855;
    pub const G__recall_kind_behind: u32 = 5856;
    pub const G_asks_a_follow_up: u32 = 5857;
    pub const G__ASK_CLAUSE_SPLIT: u32 = 5858;
    pub const G__TRAILING_MEASURE: u32 = 5859;
    pub const G__MEASURE_THEN_VERB: u32 = 5860;
    pub const G__TALKING_ABOUT_A_LENGTH: u32 = 5861;
    pub const G__a_fragment_asks_for_a_time: u32 = 5862;
    pub const G__ASK_CLAUSE_OPENS: u32 = 5863;
    pub const G__the_ask_clause: u32 = 5864;
    pub const G_wants: u32 = 5865;
    pub const G_CONFIRM_CAUSE: u32 = 5866;
    pub const G_IF_IT_HAPPENS: u32 = 5867;
    pub const G_ASK_TO_ASK: u32 = 5868;
    pub const G_A_FIGURE_NAMED: u32 = 5869;
    pub const G_WHAT_TIME_NAMED: u32 = 5870;
    pub const G__the_shape_named_outside_the_reading: u32 = 5871;
    pub const G_wanted: u32 = 5872;
    pub const G__wants_alone: u32 = 5873;
    pub const G_TAIL_VERDICT_ASK: u32 = 5874;
    pub const G_NOT_A_VERB_HEAD: u32 = 5875;
    pub const G_I_OFFER: u32 = 5876;
    pub const G_ASKS_THE_BOT: u32 = 5877;
    pub const G_A_UNIT: u32 = 5878;
    pub const G__an_amount_with_a_unit: u32 = 5879;
    pub const G_POINTS_BACK: u32 = 5880;
    pub const G_NOT_A_THING: u32 = 5881;
    pub const G__about_the_thing_the_line_named: u32 = 5882;
    pub const G_METHOD_VERBS: u32 = 5883;
    pub const G__an_instruction: u32 = 5884;
    pub const G_OPTIONS_ASK: u32 = 5885;
    pub const G_WHAT_CAN_I_DO: u32 = 5886;
    pub const G_WHAT_CAN_I_DO_WITH: u32 = 5887;
    pub const G_WHAT_SHOULD_I_DO_WITH: u32 = 5888;
    pub const G_ANY_DO_WITH: u32 = 5889;
    pub const G_DO_WITH_A_PERSON: u32 = 5890;
    pub const G__do_with_ask: u32 = 5891;
    pub const G_CHOICE: u32 = 5892;
    pub const G_WORDS_ASK: u32 = 5893;
    pub const G_TELLS_A_TEST: u32 = 5894;
    pub const G_NOT_WORDS_ANYWAY: u32 = 5895;
    pub const G_WRITES_A_FORM: u32 = 5896;
    pub const G_WRITES_IN_A_DOCUMENT: u32 = 5897;
    pub const G_WRITES_TO_A_MESSAGE: u32 = 5898;
    pub const G_A_COVER_LETTER: u32 = 5899;
    pub const G_BARE_WRITE: u32 = 5900;
    pub const G_NOT_WORDS_ASK: u32 = 5901;
    pub const G_NAMED_WORDS: u32 = 5902;
    pub const G_asks_for_words: u32 = 5903;
    pub const G_gives: u32 = 5904;
    pub const G__the_shape_a_reply_gives: u32 = 5905;
    pub const G_TELL_ASK: u32 = 5906;
    pub const G_IS_IT_DONE: u32 = 5907;
    pub const G_THE_SIGN: u32 = 5908;
    pub const G__a_sign_answers: u32 = 5909;
    pub const G__gives_as_read: u32 = 5910;
    pub const G_missing: u32 = 5911;
    pub const G_second_sentence: u32 = 5912;
    pub const G_BARE_WHAT_AS_IS: u32 = 5913;
    pub const G_BARE_WHAT_IS_PLAIN: u32 = 5914;
    pub const G_BARE_NOT_A_THING_AT_THE_START: u32 = 5915;
    pub const G_BARE_VALUE_NOUN: u32 = 5916;
    pub const G_BARE_NOT_A_THING_ANYWHERE: u32 = 5917;
    pub const G_BARE_A_SECOND_QUESTION: u32 = 5918;
    pub const G_BARE_A_RECALL: u32 = 5919;
    pub const G_BARE_NOTHING_ASKED: u32 = 5920;
    pub const G__a_thing_to_define: u32 = 5921;
    pub const G__a_bare_definition: u32 = 5922;
    pub const G_ABBREVIATION_END: u32 = 5923;
    pub const G_SENTENCE_END: u32 = 5924;
    pub const G_TIME_LEAD_IN: u32 = 5925;
    pub const G__a_time_a_sentence_on: u32 = 5926;
    pub const G_first_sentence: u32 = 5927;
    pub const G__opening_two: u32 = 5928;
    pub const G_NAME_STOP: u32 = 5929;
    pub const G_STEPS_INSIDE_A_LIST: u32 = 5930;
    pub const G__three_names: u32 = 5931;
    pub const G__WORD_NUMBER: u32 = 5932;
    pub const G__DURATION_QUALIFIER: u32 = 5933;
    pub const G_DURATION: u32 = 5934;
    pub const G_LENGTH_ASKED: u32 = 5935;
    pub const G_EXTENT: u32 = 5936;
    pub const G_CLOCK_SURE: u32 = 5937;
    pub const G_SEASON: u32 = 5938;
    pub const G_CLOCK: u32 = 5939;
    pub const G_NOT_A_YEAR: u32 = 5940;
    pub const G_DATE: u32 = 5941;
    pub const G_HOUR_WORD: u32 = 5942;
    pub const G_CLOCK_ANYWHERE: u32 = 5943;
    pub const G__HOUR_24: u32 = 5944;
    pub const G_NAMED_CLOCK: u32 = 5945;
    pub const G_FIGURE: u32 = 5946;
    pub const G_MONEY: u32 = 5947;
    pub const G__a_figure: u32 = 5948;
    pub const G_BARE_RANGE: u32 = 5949;
    pub const G_STAGE: u32 = 5950;
    pub const G_NEVER: u32 = 5951;
    pub const G_RATE_PHRASE: u32 = 5952;
    pub const G_STAGE_WHEN: u32 = 5953;
    pub const G_EDGED_PART_OF_DAY: u32 = 5954;
    pub const G_SEASON_WHEN: u32 = 5955;
    pub const G_NAMED_TIME: u32 = 5956;
    pub const G_DAY_NAME: u32 = 5957;
    pub const G_RATE_OF_A_COUNT: u32 = 5958;
    pub const G_MINUTES_AS_A_LENGTH: u32 = 5959;
    pub const G_NO_FIXED_TIME: u32 = 5960;
    pub const G__a_time: u32 = 5961;
    pub const G__a_clear_time: u32 = 5962;
    pub const G_RATE: u32 = 5963;
    pub const G_ASKS_AN_AGE: u32 = 5964;
    pub const G__AN_AGE_YEARS: u32 = 5965;
    pub const G__AN_AGE_MONTHS: u32 = 5966;
    pub const G__AN_AGE_BIRTHDAY: u32 = 5967;
    pub const G__AN_AGE_NAMED: u32 = 5968;
    pub const G__AN_AGE_BARE: u32 = 5969;
    pub const G__AN_AGE_SPELLED_OPENS: u32 = 5970;
    pub const G__an_age_is_given: u32 = 5971;
    pub const G__an_amount: u32 = 5972;
    pub const G_PRICE_ASKED: u32 = 5973;
    pub const G_PRICE_GIVEN: u32 = 5974;
    pub const G__a_price_asked: u32 = 5975;
    pub const G_MEASURED: u32 = 5976;
    pub const G_A_BARE_NUMBER: u32 = 5977;
    pub const G__a_figure_that_counts: u32 = 5978;
    pub const G__an_amount_to_read: u32 = 5979;
    pub const G__FIGURE_HEAD: u32 = 5980;
    pub const G__figure_at_the_head: u32 = 5981;
    pub const G__a_clear_time_at_the_head: u32 = 5982;
    pub const G__MEASURE_AFTER: u32 = 5983;
    pub const G__an_amount_at_the_head: u32 = 5984;
    pub const G_PLACE_WORD: u32 = 5985;
    pub const G_PLACE_AS_EVIDENCE: u32 = 5986;
    pub const G_WHERE_MONEY_GOES: u32 = 5987;
    pub const G_WHERE_RELATIVE: u32 = 5988;
    pub const G_ASKS_TO_BE_TOLD_WHERE: u32 = 5989;
    pub const G_PLACE_NAME: u32 = 5990;
    pub const G_PLACE_KIND: u32 = 5991;
    pub const G_PLACE_AT_HOME: u32 = 5992;
    pub const G_PLACE_NAME_ANY: u32 = 5993;
    pub const G_CALENDAR_WORD: u32 = 5994;
    pub const G_PERSON_WORD: u32 = 5995;
    pub const G_PERSON_NAME: u32 = 5996;
    pub const G_PERSON_RELATION: u32 = 5997;
    pub const G__ROLE_ENDS: u32 = 5998;
    pub const G__ROLE_OFFICES: u32 = 5999;
    pub const G__NOT_A_ROLE: u32 = 6000;
    pub const G__PARTY: u32 = 6001;
    pub const G__a_party: u32 = 6002;
    pub const G_PERSON_NAMED: u32 = 6003;
    pub const G_PERSON_FULL_NAME: u32 = 6004;
    pub const G_MEANS: u32 = 6005;
    pub const G_MEANS_ARTICLE: u32 = 6006;
    pub const G_MEANS_INFINITIVE: u32 = 6007;
    pub const G_SETTLED_ON: u32 = 6008;
    pub const G_SPOT_ON_THE_THING: u32 = 6009;
    pub const G_SPOT_PART: u32 = 6010;
    pub const G_SPOT_OF_THE_THING: u32 = 6011;
    pub const G__the_spot_a_thing_has: u32 = 6012;
    pub const G__names_a_spot: u32 = 6013;
    pub const G__a_place: u32 = 6014;
    pub const G__a_person: u32 = 6015;
    pub const G_A_JUDGEMENT: u32 = 6016;
    pub const G_DEFINES: u32 = 6017;
    pub const G_MEANS_BY_DOING: u32 = 6018;
    pub const G_MECHANISM: u32 = 6019;
    pub const G_SOURCE_MAKES: u32 = 6020;
    pub const G_SOURCE_COLON: u32 = 6021;
    pub const G_SOURCE_MADE: u32 = 6022;
    pub const G_SOURCE_DOES: u32 = 6023;
    pub const G_SOURCE_LIST: u32 = 6024;
    pub const G__an_origin: u32 = 6025;
    pub const G__OPINION_OF_THE_THING: u32 = 6026;
    pub const G_PAST_DEFINES: u32 = 6027;
    pub const G_NOT_A_SUBJECT: u32 = 6028;
    pub const G__a_past_definition: u32 = 6029;
    pub const G__a_meaning: u32 = 6030;
    pub const G_VERDICT_OPEN: u32 = 6031;
    pub const G_FIRST_PERSON_VERDICT: u32 = 6032;
    pub const G_ECHO_VERDICT: u32 = 6033;
    pub const G_VERDICT_BAND: u32 = 6034;
    pub const G_VERDICT_INSIDE: u32 = 6035;
    pub const G_A_HARM_IS_WHAT_IT_IS: u32 = 6036;
    pub const G_QUALITY_IS: u32 = 6037;
    pub const G_IT_HELPS: u32 = 6038;
    pub const G__WORKING: u32 = 6039;
    pub const G__PRONOUN_SUBJECT: u32 = 6040;
    pub const G__the_quality_is_about_the_thing: u32 = 6041;
    pub const G__the_tail_says_what_it_is_about: u32 = 6042;
    pub const G_ASKS_ABOUT_A_QUALITY: u32 = 6043;
    pub const G__QUALITIES: u32 = 6044;
    pub const G__QUALITY_SAID: u32 = 6045;
    pub const G__THE_VERDICT_IS_EARLY: u32 = 6046;
    pub const G__the_quality_it_was_asked_about: u32 = 6047;
    pub const G__QUALITY_OF_A_THING: u32 = 6048;
    pub const G__COPULA: u32 = 6049;
    pub const G__the_quality_is_said_of_the_thing: u32 = 6050;
    pub const G_VERDICT_INSIDE_QUALITY: u32 = 6051;
    pub const G__the_verdict_is_inside: u32 = 6052;
    pub const G__the_quality_answers: u32 = 6053;
    pub const G_PUNT: u32 = 6054;
    pub const G_HANDOFF: u32 = 6055;
    pub const G_REFERS_BACK: u32 = 6056;
    pub const G_is_a_punt: u32 = 6057;
    pub const G_SOURCE: u32 = 6058;
    pub const G_DIRECTED: u32 = 6059;
    pub const G_A_HOLDER: u32 = 6060;
    pub const G_is_directed: u32 = 6061;
    pub const G__A_QUOTE: u32 = 6062;
    pub const G__NOT_A_WORD: u32 = 6063;
    pub const G__WORD: u32 = 6064;
    pub const G__the_first_sentence: u32 = 6065;
    pub const G__NO_WAY_TO_KNOW: u32 = 6066;
    pub const G__the_echo_question: u32 = 6067;
    pub const G_is_a_question_back: u32 = 6068;
    pub const G_HYPOTHETICAL: u32 = 6069;
    pub const G_OUTCOME_ASK: u32 = 6070;
    pub const G__an_outcome_of_their_own_doing: u32 = 6071;
    pub const G_NEGATES: u32 = 6072;
    pub const G_SAYS_NO: u32 = 6073;
    pub const G_NO_JOB: u32 = 6074;
    pub const G__names_the_lines_thing: u32 = 6075;
    pub const G__says_no_about_the_asked_thing: u32 = 6076;
    pub const G_TRAILING_VERDICT: u32 = 6077;
    pub const G_SEEKS_HELP: u32 = 6078;
    pub const G_ASKS_IF_SERIOUS: u32 = 6079;
    pub const G_TEST_IS_THE_VERDICT: u32 = 6080;
    pub const G_PERMISSION_RULE: u32 = 6081;
    pub const G_THEIR_OWN: u32 = 6082;
    pub const G_A_TRADE: u32 = 6083;
    pub const G_MUST_BE_A_TRADE: u32 = 6084;
    pub const G__the_job_is_split: u32 = 6085;
    pub const G_RULE_CONDITION: u32 = 6086;
    pub const G_RULE_KEEP_IT: u32 = 6087;
    pub const G_RULE_DROP_IT: u32 = 6088;
    pub const G_RULE_GO_NEW: u32 = 6089;
    pub const G_VERDICT_ECHO: u32 = 6090;
    pub const G_VERDICT_RULE: u32 = 6091;
    pub const G_VERDICT_AFTER_A_CASE: u32 = 6092;
    pub const G_THE_WINNER_NAMED: u32 = 6093;
    pub const G_VERDICT_ABOUT_IT: u32 = 6094;
    pub const G__NAMING_WORD: u32 = 6095;
    pub const G_NAMING_STOP: u32 = 6096;
    pub const G__the_same_word: u32 = 6097;
    pub const G__names_what_the_line_named: u32 = 6098;
    pub const G__the_rule_names_both_sides: u32 = 6099;
    pub const G_REPEAT_LEAD: u32 = 6100;
    pub const G_SIGN_OFF_LEAD: u32 = 6101;
    pub const G__A_SOCIAL_OPEN: u32 = 6102;
    pub const G__a_sign_off: u32 = 6103;
    pub const G_VERDICT_ON_A_SCALE: u32 = 6104;
    pub const G__a_yesno: u32 = 6105;
    pub const G_A_LIMIT_ON_ITS_USE: u32 = 6106;
    pub const G_A_BOUND_THAT_IS_THE_ANSWER: u32 = 6107;
    pub const G__a_rule_of_its_use: u32 = 6108;
    pub const G_NEGATED_AUX: u32 = 6109;
    pub const G_USUALLY_IS: u32 = 6110;
    pub const G__the_thing_is_named_as_what_it_usually_is: u32 = 6111;
    pub const G__an_echoed_no: u32 = 6112;
    pub const G__the_job_answers: u32 = 6113;
    pub const G_PREFERS: u32 = 6114;
    pub const G_BALD: u32 = 6115;
    pub const G_BALD_VERB: u32 = 6116;
    pub const G_REASON_OPENS: u32 = 6117;
    pub const G_A_VERB_THEN_THE_THING: u32 = 6118;
    pub const G__undecorated: u32 = 6119;
    pub const G_NAMED_HEAD: u32 = 6120;
    pub const G_ASKS_HEAD: u32 = 6121;
    pub const G_LABEL_HEAD: u32 = 6122;
    pub const G_SET_LABEL: u32 = 6123;
    pub const G_ECHO_HEAD: u32 = 6124;
    pub const G_BACK_HEAD: u32 = 6125;
    pub const G_STATES_HEAD: u32 = 6126;
    pub const G_FRAME_HEAD: u32 = 6127;
    pub const G_PICKS_BY_COMPARISON: u32 = 6128;
    pub const G_PICK_BY_CASE: u32 = 6129;
    pub const G_QUOTED_NAME: u32 = 6130;
    pub const G_WOULD: u32 = 6131;
    pub const G_LABEL: u32 = 6132;
    pub const G_NOT_A_LABEL: u32 = 6133;
    pub const G__listed_after: u32 = 6134;
    pub const G__marked_things: u32 = 6135;
    pub const G_NAMES_IN_EMPHASIS: u32 = 6136;
    pub const G__a_pick: u32 = 6137;
    pub const G_DOES: u32 = 6138;
    pub const G_INSTRUCTS: u32 = 6139;
    pub const G_A_CALCULATION: u32 = 6140;
    pub const G_DOES_NOT: u32 = 6141;
    pub const G_JOB: u32 = 6142;
    pub const G_SAYS_WHAT_IT_DOES: u32 = 6143;
    pub const G_MEANS_NAMED: u32 = 6144;
    pub const G_MEANS_OF: u32 = 6145;
    pub const G_WANTS_INFO: u32 = 6146;
    pub const G__asks_the_person: u32 = 6147;
    pub const G_NOT_A_VERB: u32 = 6148;
    pub const G_IMPERATIVE: u32 = 6149;
    pub const G_THINGS_VERB: u32 = 6150;
    pub const G__imperative: u32 = 6151;
    pub const G__opens_on_a_job: u32 = 6152;
    pub const G__NOT_THE_SUBJECT: u32 = 6153;
    pub const G__stem: u32 = 6154;
    pub const G__subject_words: u32 = 6155;
    pub const G__the_same_subject: u32 = 6156;
    pub const G__steps: u32 = 6157;
    pub const G_INSTRUCTS_CLAUSE: u32 = 6158;
    pub const G__instruction_after_a_clause: u32 = 6159;
    pub const G__steps_in: u32 = 6160;
    pub const G_NEXT_IDEA: u32 = 6161;
    pub const G_LIST_AFTER_COLON: u32 = 6162;
    pub const G_FOR_A_LIST: u32 = 6163;
    pub const G_FOR_A_TIME: u32 = 6164;
    pub const G_SEQUENCES: u32 = 6165;
    pub const G_CONTRAST: u32 = 6166;
    pub const G__a_comparison: u32 = 6167;
    pub const G_COUNTED_LIST: u32 = 6168;
    pub const G_A_TIME_COUNT: u32 = 6169;
    pub const G__LIST_OF_THINGS: u32 = 6170;
    pub const G__a_list_of_things: u32 = 6171;
    pub const G__options: u32 = 6172;
    pub const G_PLAN_VERB: u32 = 6173;
    pub const G__two_things_to_do: u32 = 6174;
    pub const G__three_things_after_the_colon: u32 = 6175;
    pub const G_CAUSE: u32 = 6176;
    pub const G_CAUSE_IS: u32 = 6177;
    pub const G_CAUSE_WHEN: u32 = 6178;
    pub const G_WANTS_THE_CAUSE: u32 = 6179;
    pub const G_WANTS_OF_THE_PERSON: u32 = 6180;
    pub const G_A_COUNT_OF_THINGS: u32 = 6181;
    pub const G_PURPOSE: u32 = 6182;
    pub const G_PURPOSE_TO: u32 = 6183;
    pub const G_MERIT: u32 = 6184;
    pub const G__a_reason: u32 = 6185;
    pub const G_UNSETTLED: u32 = 6186;
    pub const G_EVIDENCE_SAYS: u32 = 6187;
    pub const G_EXPLAINS: u32 = 6188;
    pub const G_SENDS_THEM_ON: u32 = 6189;
    pub const G__head_explains: u32 = 6190;
    pub const G__PREFERS_STATED: u32 = 6191;
    pub const G_FIGURE_HEAD: u32 = 6192;
    pub const G__CLEAR: u32 = 6193;
    pub const G__FIGURES: u32 = 6194;
    pub const G__a_meaning_or_a_statement: u32 = 6195;
    pub const G__a_statement_answers_it: u32 = 6196;
    pub const G_NOTHING_TO_GO_ON: u32 = 6197;
    pub const G_SAYS_NOTHING_ABOUT_IT: u32 = 6198;
    pub const G_COPULA: u32 = 6199;
    pub const G_A_JOB_LANDS: u32 = 6200;
    pub const G_AN_ORDINAL_OPENING: u32 = 6201;
    pub const G__an_opening_job: u32 = 6202;
    pub const G__CHECKS: u32 = 6203;
    pub const G_fits: u32 = 6204;
    pub const G__EMPTY: u32 = 6205;
    pub const G_PERMISSION: u32 = 6206;
    pub const G_JOB_ANY: u32 = 6207;
    pub const G_SIDES: u32 = 6208;
    pub const G_COMPARATIVE_THAN: u32 = 6209;
    pub const G_SIDES_VS: u32 = 6210;
    pub const G_SIDE_FILLER: u32 = 6211;
    pub const G_A_SIDE_WINS: u32 = 6212;
    pub const G_LINE_TEXT_FIELDS: u32 = 6213;
    pub const G__line_text: u32 = 6214;
    pub const G__words: u32 = 6215;
    pub const G_THE_THING_ASKED: u32 = 6216;
    pub const G__ENDS_THE_THING: u32 = 6217;
    pub const G__ARTICLE: u32 = 6218;
    pub const G__NOT_A_THING: u32 = 6219;
    pub const G__the_thing_asked: u32 = 6220;
    pub const G__JUDGES_THE_THING: u32 = 6221;
    pub const G__ADVISES_THE_THING: u32 = 6222;
    pub const G__SAYS_WHAT_IT_IS: u32 = 6223;
    pub const G__A_DOING: u32 = 6224;
    pub const G__PUTS_THE_THING_TO_USE: u32 = 6225;
    pub const G__uses_the_thing: u32 = 6226;
    pub const G__defines_the_thing: u32 = 6227;
    pub const G__name_words: u32 = 6228;
    pub const G__long_enough_a_name: u32 = 6229;
    pub const G__names: u32 = 6230;
    pub const G__names_the_subject: u32 = 6231;
    pub const G__opens_on_the_lines_verb: u32 = 6232;
    pub const G__trimmed: u32 = 6233;
    pub const G__the_pair_up: u32 = 6234;
    pub const G__a_side_said_in_the_reply: u32 = 6235;
    pub const G__the_side_wins: u32 = 6236;
    pub const G__names_a_side: u32 = 6237;
    pub const G__SIDE_EMPTY: u32 = 6238;
    pub const G__a_side_word_is_named: u32 = 6239;
    pub const G__initials_named: u32 = 6240;
    pub const G__names_both_sides: u32 = 6241;
    pub const G__the_job_named: u32 = 6242;
    pub const G_PATH_THEN_VERB: u32 = 6243;
    pub const G_GARDEN: u32 = 6244;
    pub const G_DOES_NOT_ANYWHERE: u32 = 6245;
    pub const G_NOT_A_STEP_BUT_REASSURANCE: u32 = 6246;
    pub const G__a_step_told_as_what_not_to_do: u32 = 6247;
    pub const G__STEPS_IN: u32 = 6248;
    pub const G_SAID_WORDS: u32 = 6249;
    pub const G__words_handed_over: u32 = 6250;
    pub const G__MONEY: u32 = 6251;
    pub const G_MONEY_RATE: u32 = 6252;
    pub const G__a_money_rate: u32 = 6253;
    pub const G__without_a_money_rate: u32 = 6254;
    pub const G_A_QUANTITY_ASK: u32 = 6255;
    pub const G__A_QUANTITY_NUMBER: u32 = 6256;
    pub const G__A_QUANTITY_UNIT: u32 = 6257;
    pub const G__A_QUANTITY_RELATION: u32 = 6258;
    pub const G__A_FIGURE_AGAINST_THE_STANDARD: u32 = 6259;
    pub const G__the_figure_against_the_standard: u32 = 6260;
    pub const G_VERDICT_AFTER_A_FIGURE: u32 = 6261;
    pub const G__a_figure_then_the_verdict: u32 = 6262;
    pub const G_AN_INSTRUCTION: u32 = 6263;
    pub const G_CONTRACTION_OPENER: u32 = 6264;
    pub const G_A_WELL_WISHING: u32 = 6265;
    pub const G_A_SUBORDINATE_FRAGMENT: u32 = 6266;
    pub const G_NOT_AN_OPENER: u32 = 6267;
    pub const G_HALF_A_UNIT: u32 = 6268;
    pub const G__opens_on_a_job_to_do: u32 = 6269;
    pub const G__steps_by_the_verb_list: u32 = 6270;
}


/// True when the reply gives the test the person's case turns on, and asks them nothing.
///
/// The condition has to be in the opening, where a verdict lives. Read over the whole reply it
/// credited advice that answers another question: "my mum might come too, is that too much food"
/// was told how to set a boundary with a parent, and the `if` in the fifth line of that made it
/// an answer to a question about catering.
pub fn _the_rule_settles_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { v_opening.clone() } }))?], &[])?;
    if rt::contains(&v_text, rt::k(K + 1 /* ? */))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_OFFER_NOT_A_TEST), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_A_RULE_THAT_SETTLES_IT), "search", &[v_opening.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(rt::k(K + 2), &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* [:;] */).clone(), rt::slice(&v_opening, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::strip(&rt::slice(&v_opening, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?) && rt::contains(rt::k(K + 4), &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_A_STANDING_AFTER_THE_TEST), "search", &[rt::slice(&v_opening, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)));
}
static SIG__the_rule_settles_it: rt::Sig = rt::Sig { name: "_the_rule_settles_it", params: &["opening", "line", "reply"], positional: 3, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    v_parts = V::list(vec![]);
    'l3: for x2 in rt::iter(rt::k(K + 5))? {
        v_key = x2;
        v_value = rt::get(&v_understood, &v_key)?;
        if rt::isa(&v_value, &[B::list, B::tuple]) {
            v_value = rt::join(rt::k(K + 0 /*   */), { let mut l4: Vec<V> = Vec::new();
            for x5 in rt::iter(&v_value)? {
            let v_word = x5;
            l4.push(rt::str(&v_word));
            }
l4 })?;
        }
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
            let _ = rt::method(&v_parts, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_parts.clone()], &[])?)?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the who in the line belongs to the person the line is already about.
///
/// "something for my sister who just had a baby", "how do i deal with a boss who shouts":
/// understanding has read the sister and the boss as a person of the line, and the who standing
/// right after them is the relative pronoun - the ask is a present or for advice, not a name.
/// Read as a who-question, 33 of the deck's 349 person wants owed a name no gift or advice reply
/// could give, and each of those replies was counted a miss. A who the line opens on, a who that
/// asks after a new person ("my daughter wants to know who mozart was") and a who with no
/// person before it ("i got whiplash in a crash who pays") still owe the name.
pub fn _a_who_a_person_owns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 8 /* words */))?;
    v_entities = rt::get(&v_understood, rt::k(K + 9 /* entities */))?;
    if (!rt::isa(&v_words, &[B::list, B::tuple]) || !rt::isa(&v_entities, &[B::list, B::tuple])) {
        return Ok(V::Bool(false));
    }
    'l7: for x6 in rt::iter(&v_entities)? {
        v_entity = x6;
        if (!rt::isa(&v_entity, &[B::dict]) || !rt::eq_str(&rt::get(&v_entity, rt::k(K + 11 /* type */))?, "person")) {
            continue 'l7;
        }
        v_at = rt::get(&v_entity, rt::k(K + 12 /* at */))?;
        if (!rt::isa(&v_at, &[B::int]) || rt::lt(&v_at, &V::Int(0))?) {
            continue 'l7;
        }
        v_after = rt::add(&v_at, &V::int(rt::len(&rt::split(&rt::str(&{ let o8 = rt::get(&v_entity, rt::k(K + 14 /* text */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 13 /*  */).clone() } }))?)?))?;
        v_word = if { let c9_0 = V::Int(0); let c9_1 = v_after.clone(); rt::lt(&c9_0, &c9_1)? && { let c9_2 = V::int(rt::len(&v_words)?); rt::lt(&c9_1, &c9_2)? } } { rt::method(&rt::lower(&rt::str(&rt::index(&v_words, &v_after)?))?, "strip", &[rt::k(K + 15 /* '’ */).clone()], &[])? } else { rt::k(K + 13 /*  */).clone() };
        if (rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 16 /* who */).clone()], &[])?) || rt::eq_str(&v_word, "that")) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_who_a_person_owns: rt::Sig = rt::Sig { name: "_a_who_a_person_owns", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself names the two things it is about, as a comparison has to.
pub fn _names_a_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G_SIDE_PAIRS))? {
    let v_pattern = x11;
    if rt::truthy(&rt::method(&v_pattern, "search", &[{ let o12 = v_said.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__names_a_pair: rt::Sig = rt::Sig { name: "_names_a_pair", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line is asking about the pair rather than telling the bot something about it.
///
/// "Hows that different" carries the words of comparing but no pair, and it is a question about
/// the bot's own last answer, so it falls through to the follow-up rule and keeps the shape it
/// followed. "I think im being underpaid compared to the new guy" names a pair and is still news.
pub fn _asks_about_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = a[1].clone();
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 19 /* intent */))?, "news") {
        return Ok(V::Bool(false));
    }
    return Ok({ let o13 = rt::method(&rt::g(n::G_EXPLICIT_COMPARE), "search", &[{ let o14 = v_said.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 13 /*  */).clone() } }], &[])?; if rt::truthy(&o13) { o13 } else { V::Bool(rt::eq_str(&rt::get(&v_understood, rt::k(K + 21 /* kind */))?, "question")) } });
}
static SIG__asks_about_them: rt::Sig = rt::Sig { name: "_asks_about_them", params: &["understood", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for help and names no task to be helped with.
///
/// "i need help", "i need help with something", "i need help but i dont know what with" ask for
/// help and say nothing about what with, so the reply that asks what is going on is the right one
/// and there is no method to give. "anything i can do about it" carries no help word at all and
/// keeps its steps.
pub fn _a_help_ask_that_names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = { let o16 = rt::method(&rt::g(n::G_HELP_ASK_ANY), "search", &[{ let o17 = v_said.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 13 /*  */).clone() } }], &[])?; if rt::truthy(&o16) { o16 } else { rt::method(&rt::g(n::G_HELP_WORD), "search", &[{ let o15 = v_said.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 13 /*  */).clone() } }], &[])? } };
    v_rest = if rt::truthy(&v_match) { rt::slice(&{ let o18 = v_said.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 13 /*  */).clone() } }, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)? } else { { let o19 = v_said.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 13 /*  */).clone() } } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_NO_TASK), "search", &[v_rest.clone()], &[])?)));
}
static SIG__a_help_ask_that_names_nothing: rt::Sig = rt::Sig { name: "_a_help_ask_that_names_nothing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line as the person typed it, for the few readings that need the whole of its shape.
pub fn _whole(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    'l21: for x20 in rt::iter(rt::k(K + 22))? {
        v_key = x20;
        v_value = rt::get(&v_understood, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_value)?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 13 /*  */).clone());
}
static SIG__whole: rt::Sig = rt::Sig { name: "_whole", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the give at `at` is the person asking, and not somebody giving something to them.
pub fn _the_give_is_to_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::split(&rt::slice(&v_said, &V::None, &v_at, &V::None)?)?;
    return Ok(V::Bool((!rt::truthy(&v_before) || rt::contains(&rt::g(n::G_GIVE_ME_LEAD_IN), &rt::index(&v_before, &V::Int(-1))?)?)));
}
static SIG__the_give_is_to_the_bot: rt::Sig = rt::Sig { name: "_the_give_is_to_the_bot", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// The kind of thing a line asks back for ("what did i say my budget was" is an amount), or None.
///
/// The shape is read from the words on either side of the recall verb: "how long did i say i had"
/// puts it in front, "did i say when we were going" behind, and "what did i say my budget was"
/// names it as the noun of the thing recalled. A shape word further back is not about the recall:
/// "what did i say she does when she revises" asks what she does, so only the words right behind
/// the verb are read.
pub fn _recall_wants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_kind = V::Undef;
    v_whole = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&{ let o22 = v_line.clone(); if rt::truthy(&o22) { o22 } else { v_said.clone() } })?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_whole) || !rt::truthy(&rt::method(&rt::g(n::G_RECALL_SAID), "search", &[v_whole.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RECALL_NOT), "search", &[v_whole.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l24: for x23 in rt::iter(&rt::method(&rt::g(n::G_RECALL_SAID), "finditer", &[v_whole.clone()], &[])?)? {
        v_match = x23;
        v_after = rt::method(&rt::g(n::G_RECALL_PRONOUN), "sub", &[rt::k(K + 13 /*  */).clone(), rt::strip(&rt::slice(&v_whole, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?;
        v_kind = { let o26 = self::_recall_kind_in_front(&[v_after.clone()])?; if rt::truthy(&o26) { o26 } else { { let o25 = self::_recall_kind_named(&[v_after.clone()])?; if rt::truthy(&o25) { o25 } else { self::_recall_kind_behind(&[rt::slice(&v_whole, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])? } } } };
        if rt::truthy(&v_kind) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG__recall_wants: rt::Sig = rt::Sig { name: "_recall_wants", params: &["said", "line"], positional: 2, vararg: false, kwarg: false };

/// The kind of thing asked back for, named at the front of the words behind the verb.
pub fn _recall_kind_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    'l28: for x27 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_RECALL_TIME), rt::g(n::G_TIME)]), V::tuple(vec![rt::g(n::G_RECALL_AMOUNT), rt::g(n::G_AMOUNT)]), V::tuple(vec![rt::g(n::G_RECALL_PLACE), rt::g(n::G_PLACE)]), V::tuple(vec![rt::g(n::G_RECALL_PERSON), rt::g(n::G_PERSON)])]))? {
        let w29 = x27;
        let u29 = rt::unpack(&w29, 2)?;
        v_pattern = u29[0].clone();
        v_kind = u29[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "match", &[v_after.clone()], &[])?) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG__recall_kind_in_front: rt::Sig = rt::Sig { name: "_recall_kind_in_front", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The kind named as the thing recalled: "my budget", "her name".
pub fn _recall_kind_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_noun = V::Undef;
    v_noun = rt::method(&rt::g(n::G_RECALL_KIND_NOUN_ASK), "match", &[v_after.clone()], &[])?;
    return Ok(if rt::truthy(&v_noun) { rt::index(&rt::g(n::G_RECALL_KIND_NOUN), &rt::lower(&rt::method(&v_noun, "group", &[V::Int(1)], &[])?)?)? } else { V::None });
}
static SIG__recall_kind_named: rt::Sig = rt::Sig { name: "_recall_kind_named", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The kind asked in front of the verb: "how long did i say", "where did i say".
pub fn _recall_kind_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_RECALL_SHAPE_BEFORE), "search", &[v_before.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_named = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?], &[])?;
    'l31: for x30 in rt::iter(&rt::g(n::G_RECALL_SHAPE_BEFORE_KIND))? {
        let w32 = x30;
        let u32 = rt::unpack(&w32, 2)?;
        v_words = u32[0].clone();
        v_kind = u32[1].clone();
        'l34: for x33 in rt::iter(&v_words)? {
            v_word = x33;
            if (rt::eq(&v_named, &v_word) || rt::truthy(&rt::method(&v_named, "startswith", &[rt::add(&v_word, rt::k(K + 0 /*   */))?], &[])?)) {
                return Ok(v_kind.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__recall_kind_behind: rt::Sig = rt::Sig { name: "_recall_kind_behind", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a bare follow-up: it opens on "and"/"what about" and asks nothing new.
pub fn asks_a_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || rt::truthy(&rt::get(&v_understood, rt::k(K + 23 /* asks_a_verdict */))?)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_said(&[v_understood.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_FOLLOWUP), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::sub(&rt::b(B::set, &[{ let o35 = rt::get(&v_understood, rt::k(K + 25 /* asks */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 24).clone() } }], &[])?, &rt::const_set(rt::k(K + 26), false))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEW_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_kind = rt::get(&v_understood, rt::k(K + 21 /* kind */))?;
    if (rt::eq_str(&v_kind, "question") || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_line = rt::str(&{ let o37 = rt::get(&v_understood, rt::k(K + 27 /* plain */))?; if rt::truthy(&o37) { o37 } else { { let o36 = rt::get(&v_understood, rt::k(K + 14 /* text */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 13 /*  */).clone() } } } });
    return Ok(V::Bool((rt::eq_str(&v_kind, "statement") && rt::truthy(&rt::get(&v_understood, rt::k(K + 29 /* followup */))?) && rt::le(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(6))?)));
}
static SIG_asks_a_follow_up: rt::Sig = rt::Sig { name: "asks_a_follow_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a measure word in the line is the ask, even with no question grammar.
pub fn _a_fragment_asks_for_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__TALKING_ABOUT_A_LENGTH), "search", &[{ let o38 = v_said.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__TRAILING_MEASURE), "search", &[{ let o39 = v_said.clone(); if rt::truthy(&o39) { o39 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MEASURE_THEN_VERB), "search", &[{ let o40 = v_said.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 13 /*  */).clone() } }], &[])?))));
}
static SIG__a_fragment_asks_for_a_time: rt::Sig = rt::Sig { name: "_a_fragment_asks_for_a_time", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last clause of a line that opens on a question word, or "" when none does.
///
/// A two-clause line - the scene, then the question - is answered from the question, so the words
/// that say what it asks are read there rather than at the opening of the setting.
pub fn _the_ask_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_last = V::Undef;
    v_parts = V::list({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&rt::method(&rt::g(n::G__ASK_CLAUSE_SPLIT), "split", &[{ let o43 = v_said.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 13 /*  */).clone() } }], &[])?)? {
    let v_part = x42;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l41.push(rt::strip(&v_part)?);
    }
l41 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    v_last = rt::index(&v_parts, &V::Int(-1))?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__ASK_CLAUSE_OPENS), "match", &[v_last.clone()], &[])?) { v_last.clone() } else { rt::k(K + 13 /*  */).clone() });
}
static SIG__the_ask_clause: rt::Sig = rt::Sig { name: "_the_ask_clause", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The shape of answer the line asks for, or None when the line does not ask for one.
///
/// Read from the whole line's reading, not one keyword. `asks_a_verdict` ("is that bad", "should
/// i worry") is a yes/no about the bot's own last answer and comes before every `asks` label;
/// `help_ask` ("anything i can do about it") is a bare ask for steps. A question about the bot
/// itself ("who are you") wants the bot's own answer and no shape from this list, so it is left
/// alone rather than read as a who-question that owes a person's name.
pub fn wants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_own = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_RECALL_ASK), "search", &[{ let o44 = self::_said(&[v_understood.clone()])?; if rt::truthy(&o44) { o44 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_own = self::_wants_alone(&[v_understood.clone()])?;
    v_own = self::_the_shape_named_outside_the_reading(&[v_understood.clone(), v_own.clone()])?;
    if rt::truthy(&v_own) {
        return Ok(v_own.clone());
    }
    if rt::truthy(&self::_a_bare_definition(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G_MEANING));
    }
    if (rt::truthy(&v_before) && rt::truthy(&self::asks_a_follow_up(&[v_understood.clone()])?)) {
        return Ok(v_before.clone());
    }
    return Ok(V::None);
}
static SIG_wants: rt::Sig = rt::Sig { name: "wants", params: &["understood", "before"], positional: 2, vararg: false, kwarg: false };

/// The shape a line names outright, when the reading found none or found a cause instead.
///
/// A reading of the question words is what most lines need. These two are the words that name the
/// answer themselves and that no cue list carries: a cause the person has just been given, and a
/// figure whose unit is money or a count. Neither is a keyword family - both are read off the
/// whole line - and both are kept out of `_wants_alone` because they correct its answer rather
/// than add to it, so they run on the shape it returns.
pub fn _the_shape_named_outside_the_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let o45 = self::_said(&[v_understood.clone()])?; if rt::truthy(&o45) { o45 } else { rt::k(K + 13 /*  */).clone() } };
    if !rt::truthy(&v_said) {
        return Ok(v_own.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_IF_IT_HAPPENS), "match", &[v_said.clone()], &[])?) {
        return Ok(v_own.clone());
    }
    if (rt::eq(&v_own, &rt::g(n::G_REASON)) && rt::truthy(&rt::method(&rt::g(n::G_CONFIRM_CAUSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_YESNO));
    }
    if (rt::contains(&V::tuple(vec![V::None, rt::g(n::G_REASON), rt::g(n::G_MEANING)]), &v_own)? && rt::truthy(&rt::method(&rt::g(n::G_ASK_TO_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_YESNO));
    }
    if (rt::is_none(&v_own) && rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_NAMED), "search", &[v_said.clone()], &[])?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TIME_NAMED), "search", &[v_said.clone()], &[])?) { rt::g(n::G_TIME) } else { rt::g(n::G_AMOUNT) });
    }
    return Ok(v_own.clone());
}
static SIG__the_shape_named_outside_the_reading: rt::Sig = rt::Sig { name: "_the_shape_named_outside_the_reading", params: &["understood", "own"], positional: 2, vararg: false, kwarg: false };

/// The shape of answer this turn asked for, read from the store rather than from a reading.
///
/// `wants` above is the finder: it reads one reading of the line. A module that holds a reading
/// of its own is not the turn, though - `answers._ask_a_rewritten_line` swaps `understood` for a
/// reading of words the person never typed, and the module underneath then looked at a line that
/// asked for nothing. The shape is a fact about the turn, so a module that wants to know which
/// answer it owes asks the store: `bot/modules/intent.py` keeps it under `understood["wants"]`,
/// and `intent_wants` holds the bare shape for the same turn.
pub fn wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_want = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_read = rt::get(&v_memory, rt::k(K + 30 /* understood */))?;
    if rt::isa(&v_read, &[B::dict]) {
        v_want = rt::get(&v_read, rt::k(K + 31 /* wants */))?;
        if rt::contains(&rt::g(n::G_WANTS), &v_want)? {
            return Ok(v_want.clone());
        }
    }
    v_want = rt::get(&v_memory, rt::k(K + 32 /* intent_wants */))?;
    return Ok(if rt::contains(&rt::g(n::G_WANTS), &v_want)? { v_want.clone() } else { V::None });
}
static SIG_wanted: rt::Sig = rt::Sig { name: "wanted", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The shape this line asks for on its own words, ignoring the line before it.
pub fn _wants_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_asked_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_focus = V::Undef;
    let mut v_focus_said = V::Undef;
    let mut v_ask_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_labels = V::Undef;
    v_asked_back = self::_recall_wants(&[self::_said(&[v_understood.clone()])?, self::_whole(&[v_understood.clone()])?])?;
    if rt::truthy(&v_asked_back) {
        return Ok(v_asked_back.clone());
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 33 /* about_bot */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 23 /* asks_a_verdict */))?) {
        return Ok(rt::g(n::G_YESNO));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OPEN_WHO_HELP), "search", &[self::_said(&[v_understood.clone()])?], &[])?) {
        return Ok(rt::g(n::G_PERSON));
    }
    v_said = self::_said(&[v_understood.clone()])?;
    v_typed = { let o46 = self::_whole(&[v_understood.clone()])?; if rt::truthy(&o46) { o46 } else { v_said.clone() } };
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 34 /* help_ask */))?) {
        return Ok(if rt::truthy(&self::_a_help_ask_that_names_nothing(&[v_typed.clone()])?) { V::None } else { rt::g(n::G_STEPS) });
    }
    v_asks = rt::get(&v_understood, rt::k(K + 25 /* asks */))?;
    v_asks = if rt::isa(&v_asks, &[B::list, B::tuple, B::set]) { rt::b(B::set, &[v_asks.clone()], &[])? } else { rt::b(B::set, &[], &[])? };
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 19 /* intent */))?, "news") {
        v_dropped = rt::const_set(rt::k(K + 35), false);
        if !(rt::truthy(&rt::method(&rt::g(n::G_SUM_OUT_LOUD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SUM_ASKS), "search", &[v_said.clone()], &[])?)) {
            let _ = rt::method(&v_dropped, "add", &[rt::k(K + 36 /* maths */).clone()], &[])?;
        }
        let z47 = rt::b(B::frozenset, &[v_dropped.clone()], &[])?;
        rt::isub(&mut v_asks, &z47)?;
    }
    v_asking = { let o50 = V::Bool(rt::eq_str(&rt::get(&v_understood, rt::k(K + 21 /* kind */))?, "question")); if rt::truthy(&o50) { o50 } else { { let o49 = V::Bool(rt::contains(rt::k(K + 37), &rt::get(&v_understood, rt::k(K + 19 /* intent */))?)?); if rt::truthy(&o49) { o49 } else { { let o48 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HOW_ASK_FORM), "search", &[v_said.clone()], &[])?)); if rt::truthy(&o48) { o48 } else { V::Bool((rt::truthy(&rt::method(&rt::g(n::G_QUESTION_IN_THE_LINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?))) } } } } } };
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_ARE_YOU), "match", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_IT_WENT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_IT_HAPPENED), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_REASON));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HELP_ME), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_STEPS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_ANY), "search", &[v_typed.clone()], &[])?) {
        return Ok(if rt::truthy(&self::_a_help_ask_that_names_nothing(&[v_typed.clone()])?) { V::None } else { rt::g(n::G_STEPS) });
    }
    if (rt::truthy(&v_asking) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_DOING_WRONG), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WRONG_ASKED_ABOUT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WRONG_RECALL), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_REASON));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FIX_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 38 /* \\s*(?:is|are|can|could|will|would|do|does)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHERE_START), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BEST_WAY), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NEED_TO), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NEED_TO_ASKED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::sub(&v_asks, &rt::const_set(rt::k(K + 39), true))?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHERE_POINT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHERE_RECALL), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHERE_ALONE), "search", &[self::_whole(&[v_understood.clone()])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_ANSWER), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_IDIOM), "search", &[v_said.clone()], &[])?) && rt::truthy(&v_asking) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 40 /* \\b(?:what|how much)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_COME), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_REASON));
    }
    if (rt::contains(&v_asks, rt::k(K + 41 /* steps */))? && rt::truthy(&rt::method(&rt::g(n::G_HOW_I), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COMPARE_MYSELF), "search", &[v_said.clone()], &[])?) && !((rt::contains(&v_asks, rt::k(K + 36 /* maths */))? || rt::contains(&v_asks, rt::k(K + 42 /* how_much */))?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* [0-9] */).clone(), v_said.clone()], &[])?))) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_STEPS_ASK), "search", &[v_said.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_COUNTED_STEPS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 44 /* \\bhow (?:do|can|should) i\\b */).clone(), v_said.clone()], &[])?))) {
        return Ok(rt::g(n::G_STEPS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MEMBERS_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_KINDS_OF), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_KINDS_OF), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_COMPARISON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COMPARED), "search", &[v_said.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_COMPARISON), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::_names_a_pair(&[v_said.clone()])?) && rt::truthy(&self::_asks_about_them(&[v_understood.clone(), v_said.clone()])?)) {
        return Ok(rt::g(n::G_COMPARE));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_ORIGIN_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ORIGIN_PERSON), "search", &[v_said.clone()], &[])?)) || rt::truthy(&rt::method(&rt::g(n::G_MADE_OF), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_MEANING));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BEST_OF_MANY), "search", &[v_said.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_COST_ASK), "search", &[v_said.clone()], &[])?) && rt::le(&v_asks, &rt::g(n::G_COST_STANDS_IN))?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::contains(&v_asks, rt::k(K + 45 /* definition */))? && rt::truthy(&rt::method(&rt::g(n::G_WHAT_ARE_MINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 46 /* \\b(?:called|mean|means|meaning|stand for|stands for)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MY_THING_CALLED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_asks, rt::k(K + 45 /* definition */))? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 47 /* \\bwhat does\\b */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_MEANING), "search", &[v_said.clone()], &[])?)) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 45 /* definition */).clone()], &[])?;
    }
    if (rt::contains(&v_asks, rt::k(K + 45 /* definition */))? && !rt::truthy(&v_asking) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_MEANING), "search", &[v_said.clone()], &[])?)) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 45 /* definition */).clone()], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GOOD_MEASURE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOOD_THING), "search", &[v_said.clone()], &[])?) && rt::contains(&v_asks, rt::k(K + 45 /* definition */))? && !rt::truthy(&rt::method(&rt::g(n::G_GOOD_FIGURE_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_GOOD_WAY), "search", &[v_said.clone()], &[])?) { rt::g(n::G_STEPS) } else { rt::g(n::G_OPTIONS) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_IT_WORKS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48 /* \\bhow do i\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::g(n::G_MEANING));
    }
    if (rt::contains(&v_asks, rt::k(K + 16 /* who */))? && !rt::truthy(&rt::method(&rt::g(n::G_WHO_OPENS), "match", &[v_said.clone()], &[])?) && rt::truthy(&self::_a_who_a_person_owns(&[v_understood.clone()])?)) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 16 /* who */).clone()], &[])?;
    }
    if (rt::contains(&v_asks, rt::k(K + 16 /* who */))? && (rt::truthy(&rt::method(&rt::g(n::G_WHO_AND_MEASURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHO_OF_A_PRONOUN), "search", &[v_said.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_WHO_OF_A_NOUN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WHO_OPENS), "match", &[v_said.clone()], &[])?)))) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 16 /* who */).clone()], &[])?;
    }
    if (rt::contains(&v_asks, rt::k(K + 49 /* where */))? && rt::truthy(&rt::method(&rt::g(n::G_WHERE_MONEY_GOES), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::contains(&v_asks, rt::k(K + 49 /* where */))? && rt::meets(&v_asks, &rt::b(B::frozenset, &[rt::k(K + 50).clone()], &[])?)? && rt::truthy(&rt::method(&rt::g(n::G_WHERE_RELATIVE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_TO_BE_TOLD_WHERE), "search", &[v_said.clone()], &[])?)) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 49 /* where */).clone()], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LONG_TIME), "search", &[v_said.clone()], &[])?) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 51 /* how_long */).clone()], &[])?;
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 52 /* how_often */).clone()], &[])?;
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CONVERSION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONVERTED_FIGURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FIGURE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::meets(&v_asks, &rt::g(n::G_MEASURE_LABELS))? && rt::truthy(&v_asking)) {
        if (rt::contains(&v_asks, rt::k(K + 51 /* how_long */))? && rt::truthy(&rt::method(&rt::g(n::G_WRITTEN_THING), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::g(n::G_AMOUNT));
        }
        if (rt::contains(&v_asks, rt::k(K + 51 /* how_long */))? && rt::truthy(&rt::method(&rt::g(n::G_THING_THAT_EXTENDS), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::g(n::G_AMOUNT));
        }
        if (rt::contains(&v_asks, rt::k(K + 51 /* how_long */))? && rt::contains(&v_asks, rt::k(K + 41 /* steps */))? && rt::truthy(&rt::method(&rt::g(n::G_METHOD_OPENS), "match", &[rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), v_said.clone()], &[])?], &[])?)) {
            return Ok(rt::g(n::G_STEPS));
        }
        if (rt::contains(&v_asks, rt::k(K + 51 /* how_long */))? && rt::truthy(&rt::method(&rt::g(n::G_A_SIZE_LONG), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_DURATION_WORD), "search", &[v_said.clone()], &[])?)) {
            if (rt::contains(&v_asks, rt::k(K + 42 /* how_much */))? || rt::contains(&v_asks, rt::k(K + 53 /* how_many */))? || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\bhow (?:much|many)\\b */).clone(), v_said.clone()], &[])?)) {
                let _ = rt::method(&v_asks, "discard", &[rt::k(K + 51 /* how_long */).clone()], &[])?;
                return Ok(rt::g(n::G_AMOUNT));
            }
            return Ok(V::None);
        }
        return Ok(if (rt::contains(&v_asks, rt::k(K + 51 /* how_long */))? || rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_TIME), "search", &[v_said.clone()], &[])?)) { rt::g(n::G_TIME) } else { rt::g(n::G_AMOUNT) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_DOES_MEASURE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_MEANING), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COSTS_NOTHING), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_IS_PER), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::contains(&v_asks, rt::k(K + 55 /* how */))? {
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_SOON), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_TIME));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_MEASURE), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_AMOUNT));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_MEASURE_HEAD), "match", &[rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), v_said.clone()], &[])?], &[])?) {
            return Ok(rt::g(n::G_AMOUNT));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_DO), "search", &[v_said.clone()], &[])?) {
            let _ = rt::method(&v_asks, "discard", &[rt::k(K + 45 /* definition */).clone()], &[])?;
        }
    }
    if rt::truthy(&self::_a_fragment_asks_for_a_time(&[v_said.clone()])?) {
        return Ok(rt::g(n::G_TIME));
    }
    v_asked = rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), v_said.clone()], &[])?;
    v_focus = { let o51 = rt::get(&v_understood, rt::k(K + 57 /* asking */))?; if rt::truthy(&o51) { o51 } else { rt::get(&v_understood, rt::k(K + 56 /* focus */))? } };
    v_focus_said = if rt::isa(&v_focus, &[B::list, B::tuple]) { rt::join(rt::k(K + 0 /*   */), { let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&v_focus)? {
    let v_w = x53;
    l52.push(rt::str(&v_w));
    }
l52 })? } else { if rt::isa(&v_focus, &[B::str]) { v_focus.clone() } else { rt::k(K + 13 /*  */).clone() } };
    if ((rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASKS), "match", &[v_asked.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASKS), "match", &[rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), rt::strip(&v_focus_said)?], &[])?], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_WHICH_DAY_IS_BEST), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_TIME));
    }
    v_ask_clause = if rt::truthy(&v_asking) { self::_the_ask_clause(&[v_said.clone()])? } else { rt::k(K + 13 /*  */).clone() };
    if (rt::truthy(&v_ask_clause) && rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASKS), "match", &[rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), v_ask_clause.clone()], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WHICH_DAY_IS_BEST), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_TIME));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_ARE_TIMES), "match", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 58 /* \\b(?:called|mean|means|meaning|stand for)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_TIME));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_TIME), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_YESNO));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOOD_FIGURE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_VERDICT_FRAME), "match", &[v_said.clone()], &[])?)) {
        return Ok(if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 59 /* \\b(?:time|timeframe)\\b */).clone(), v_said.clone()], &[])?) { rt::g(n::G_TIME) } else { rt::g(n::G_AMOUNT) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_JUDGED_MEASURE), "search", &[v_said.clone()], &[])?) && rt::truthy(&v_asking) && !rt::truthy(&rt::method(&rt::g(n::G_ON_THE_CLOCK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_YES_OR_NO), "match", &[rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), v_said.clone()], &[])?], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GOOD_ONE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::truthy(&v_asking) && !rt::truthy(&rt::method(&rt::g(n::G_GIVE_ME_NOT_A_THING), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GIVE_ME_MADE_UP), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GIVE_ME_AN_IDIOM), "search", &[v_said.clone()], &[])?) && !rt::contains(&v_asks, rt::k(K + 60 /* list */))?) {
        v_found = rt::method(&rt::g(n::G_GIVE_ME_A_FEW), "search", &[v_said.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::truthy(&self::_the_give_is_to_the_bot(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?])?)) {
            return Ok(rt::g(n::G_OPTIONS));
        }
        v_found = rt::method(&rt::g(n::G_GIVE_ME_ONE), "search", &[v_said.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::truthy(&self::_the_give_is_to_the_bot(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?])?)) {
            return Ok(rt::g(n::G_PICK));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_THING_TO_GIVE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_GIVING_FRAME), "search", &[v_said.clone()], &[])?) && !rt::contains(&v_asks, rt::k(K + 61 /* yesno */))? && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_GIVING_THING), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_FIGURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_AGE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEED_TO_DO), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_HELPS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_YOU_TAKE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_I_NEED), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_YOU_DO), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OTHER_QUESTION), "match", &[v_said.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_WHAT_I_WRITE), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_STEPS));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_WHAT_I_GROW), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_OPTIONS));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_BAKE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_THING_FRAGMENT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SUBSTITUTE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_PICK));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DO_WITH_A_PERSON), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_asking) && (rt::truthy(&rt::method(&rt::g(n::G_WHAT_CAN_I_DO_WITH), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_SHOULD_I_DO_WITH), "search", &[v_said.clone()], &[])?))) {
        if rt::meets(&v_asks, &rt::g(n::G_PICK_SIDES))? {
            return Ok(rt::g(n::G_PICK));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_WHAT_SHOULD_I_DO_WITH), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_STEPS));
        }
        return Ok(rt::g(n::G_OPTIONS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_ELSE_WITH), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_ELSE_STEPS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PICK_ONE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PICK_ONE_OF_A_KIND), "search", &[v_said.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_OPENS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_PICK), "search", &[v_said.clone()], &[])?))) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_HAVE_RECALL), "match", &[v_said.clone()], &[])?) { V::None } else { rt::g(n::G_PICK) });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SUBSTITUTE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PAIRING_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_DO), "search", &[v_said.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_OPENS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_STEPS), "search", &[v_said.clone()], &[])?))) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_STEPS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OTHER_QUESTION), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_STEPS));
    }
    if (rt::truthy(&v_asking) && !rt::truthy(&rt::method(&rt::g(n::G_REPORTED), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_REASON_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_REASON));
    }
    v_found = rt::method(&rt::g(n::G_POINT_ASK), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_found) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_ITS_OWN_YES_NO), "search", &[v_said.clone()], &[])?)) {
        v_thing = rt::split(&{ let o55 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o55) { o55 } else { { let o54 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o54) { o54 } else { rt::k(K + 13 /*  */).clone() } } } })?;
        if (rt::truthy(&v_thing) && !rt::contains(&rt::g(n::G_POINT_NOT_A_THING), &rt::index(&v_thing, &V::Int(0))?)?) {
            return Ok(rt::g(n::G_REASON));
        }
    }
    if (rt::le(&v_asks, &rt::bit_or(&rt::const_set(rt::k(K + 62), false), &rt::g(n::G_MEASURE_LABELS))?)? && !rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_OUT_LOUD), "match", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TAIL_VERDICT_ASK), "search", &[self::_whole(&[v_understood.clone()])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DIFFERENCE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_MEANING));
    }
    if rt::meets(&v_asks, &rt::g(n::G_PICK_SIDES))? {
        return Ok(rt::g(n::G_PICK));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_STEPS_ARE_COUNTED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STEPS_AS_A_DISTANCE), "search", &[v_said.clone()], &[])?)) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 41 /* steps */).clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_STEPS_AS_A_DISTANCE), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_AMOUNT));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_ADJECTIVE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PRICE_ADJECTIVE_KEEPS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PRICE_ADJECTIVE_THE_ASK_IS_LATER), "search", &[self::_line_text(&[rt::get(&v_understood, rt::k(K + 14 /* text */))?])?], &[])?) && !rt::meets(&v_asks, &rt::g(n::G_PRICE_ADJECTIVE_WHY))?) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_ADJECTIVE), "search", &[v_said.clone()], &[])?) && rt::meets(&v_asks, &rt::g(n::G_PRICE_ADJECTIVE_WHY))?) {
        return Ok(rt::g(n::G_REASON));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PRICE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RECALL_OF_MINE), "search", &[v_said.clone()], &[])?) {
        let _ = rt::method(&v_asks, "discard", &[rt::k(K + 61 /* yesno */).clone()], &[])?;
    }
    if (rt::contains(&v_asks, rt::k(K + 61 /* yesno */))? && !rt::meets(&v_asks, &rt::g(n::G_SPECIFIC_ASKS))?) {
        return Ok(rt::g(n::G_YESNO));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COST_ASK), "search", &[v_said.clone()], &[])?) && rt::le(&v_asks, &rt::g(n::G_COST_STANDS_IN))?) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_OF_A_MONEY_VERB), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_MONEY_VERB_NOT_A_PRICE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_CAN_I_DO), "search", &[v_said.clone()], &[])?) && !rt::meets(&v_asks, &rt::g(n::G_PICK_SIDES))?) {
        return Ok(rt::g(n::G_STEPS));
    }
    'l57: for x56 in rt::iter(&rt::g(n::G_ASKED_FOR))? {
        let w58 = x56;
        let u58 = rt::unpack(&w58, 2)?;
        v_shape = u58[0].clone();
        v_labels = u58[1].clone();
        if rt::meets(&rt::sub(&v_asks, &if rt::truthy(&v_asking) { rt::b(B::frozenset, &[], &[])? } else { rt::g(n::G_MEASURE_LABELS) })?, &v_labels)? {
            if (rt::eq(&v_shape, &rt::g(n::G_PICK)) && rt::contains(&v_labels, rt::k(K + 63 /* recommend */))? && rt::truthy(&rt::method(&rt::g(n::G_A_FEW_THINGS), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_OPTIONS));
            }
            if (rt::eq(&v_shape, &rt::g(n::G_AMOUNT)) && rt::contains(&v_asks, rt::k(K + 36 /* maths */))? && !rt::contains(&v_asks, rt::k(K + 42 /* how_much */))? && !rt::eq_str(&rt::get(&v_understood, rt::k(K + 21 /* kind */))?, "question") && !(rt::truthy(&rt::method(&rt::g(n::G_SUM_OUT_LOUD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SUM_ASKS), "search", &[v_said.clone()], &[])?))) {
                continue 'l57;
            }
            return Ok(v_shape.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TAIL_VERDICT_ASK), "search", &[self::_whole(&[v_understood.clone()])?], &[])?) {
        return Ok(rt::g(n::G_YESNO));
    }
    return Ok(V::None);
}
static SIG__wants_alone: rt::Sig = rt::Sig { name: "_wants_alone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _an_amount_with_a_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&self::_an_amount(&[v_opening.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_A_UNIT), "search", &[v_opening.clone()], &[])?))));
}
static SIG__an_amount_with_a_unit: rt::Sig = rt::Sig { name: "_an_amount_with_a_unit", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is about something the line named: provenance, not subject.
///
/// A wide reading of a yes or a no - why, what the thing is, the figure the yes rested on, what
/// to do about it - is worth nothing when the reply is about something else, and read without
/// the line it says yes to nearly any fact-shaped reply: in a paired test "Two to three hours."
/// was credited as the verdict for every yes/no line there is, and "Sort by colour, not by kind
/// of garment" answered "should i run a hot wash with vinegar".
///
/// The thing has to be named where the reply states its subject - the first five words - unless
/// the reply points back with a pronoun ("It varies with the drink, ... 60 to 80mg") or tells the
/// person what to do, where the object comes later ("Slice it first, then bag it: bread keeps
/// three months" answers "can i freeze bread"). The figure the line asked about counts as well:
/// "is 60mg enough" / "60 to 80mg is a mug of instant coffee".
pub fn _about_the_thing_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_wide = V::Undef;
    let mut v_head = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    v_words = self::_words(&[v_opening.clone()])?;
    v_wide = { let o59 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "match", &[v_opening.clone()], &[])?)); if rt::truthy(&o59) { o59 } else { rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])? } };
    v_head = if rt::truthy(&v_wide) { rt::b(B::set, &[v_words.clone()], &[])? } else { rt::b(B::set, &[rt::slice(&v_words, &V::None, &V::Int(5), &V::None)?], &[])? };
    'l61: for x60 in rt::iter(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
        v_word = x60;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G__EMPTY), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
            continue 'l61;
        }
        if rt::contains(&v_head, &v_word)? {
            return Ok(V::Bool(true));
        }
        'l63: for x62 in rt::iter(&V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?]))? {
            v_stem = x62;
            if (rt::lt(&V::int(rt::len(&v_stem)?), &V::Int(3))? || rt::contains(&rt::g(n::G__EMPTY), &v_stem)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_stem)?) {
                continue 'l63;
            }
            if rt::contains(&v_head, &v_stem)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 64 /* \\d+ */).clone(), v_opening.clone()], &[])?], &[])?, &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 64 /* \\d+ */).clone(), v_said.clone()], &[])?], &[])?)?));
}
static SIG__about_the_thing_the_line_named: rt::Sig = rt::Sig { name: "_about_the_thing_the_line_named", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the reply tells the person to do something, which is not a verdict on its own.
pub fn _an_instruction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_second = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JOB), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_METHOD_VERBS), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEANS_OF), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_words = self::_words(&[v_opening.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_VERB_HEAD), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_second = rt::index(&v_words, &V::Int(1))?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&v_second, "endswith", &[rt::k(K + 65 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_second, "endswith", &[rt::k(K + 66 /* ss */).clone()], &[])?))));
}
static SIG__an_instruction: rt::Sig = rt::Sig { name: "_an_instruction", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to do with something, however it spells the ask.
pub fn _do_with_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ANY_DO_WITH), "search", &[v_said.clone()], &[])?)));
}
static SIG__do_with_ask: rt::Sig = rt::Sig { name: "_do_with_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to say, rather than what to do about the thing in it.
///
/// The shape of answer is the words themselves, so a card that answers the thing named - how to
/// wash up for "how do i tell my flatmate to do the dishes", what bad breath is for "how do i
/// tell my friend her breath smells" - is on the right topic and answers a question nobody
/// asked. Read from the whole line, and only from an ask: "she said i was rude and i dont know
/// what to say" is the same ask, and "how do i tell if the steak is done" is not one at all.
pub fn asks_for_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = { let o64 = rt::lower(&rt::strip(&rt::str(&{ let o65 = rt::get(&v_understood, rt::k(K + 27 /* plain */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 13 /*  */).clone() } }))?)?; if rt::truthy(&o64) { o64 } else { self::_said(&[v_understood.clone()])? } };
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_WORDS_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NAMED_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_TELLS_A_TEST), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_WORDS_ANYWAY), "search", &[v_said.clone()], &[])?))));
    }
    if (!rt::truthy(&rt::get(&v_understood, rt::k(K + 67 /* subject */))?) && rt::truthy(&rt::get(&v_understood, rt::k(K + 29 /* followup */))?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WRITES_IN_A_DOCUMENT), "search", &[v_said.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_WRITES_TO_A_MESSAGE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_COVER_LETTER), "search", &[v_said.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_WORDS_ASK), "search", &[v_said.clone()], &[])?)));
}
static SIG_asks_for_words: rt::Sig = rt::Sig { name: "asks_for_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when `reply` gives an answer of kind `want`, False when the check can name what is
/// wrong with it, None when words cannot tell.
///
/// A question put back to the person is never an answer, whatever shape the check read out of it:
/// see `is_a_question_back`. That test is applied to the credit and not to the whole reply, so it
/// can only take a credit away. A reply the cues cannot read stays the "words cannot tell" it was,
/// because the check only calls a reply a miss when it can name what the reply is instead, and a
/// reply it cannot read is not named.
pub fn gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_answer = V::Undef;
    v_answer = self::_the_shape_a_reply_gives(&[v_reply.clone(), v_want.clone(), v_line.clone()])?;
    if (rt::is(&v_answer, &V::Bool(true)) && rt::truthy(&self::is_a_question_back(&[v_reply.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(v_answer.clone());
}
static SIG_gives: rt::Sig = rt::Sig { name: "gives", params: &["reply", "want", "line"], positional: 3, vararg: false, kwarg: false };

/// The check itself: the shapes a reply's opening carries, and what it is instead.
///
/// Everything the docstring of `gives` says about a true, a false and a "words cannot tell" is
/// about this function.
///
/// Only the opening sentence is read, because STYLE.md asks for the answer in the first sentence
/// and a figure buried in the third paragraph of a paragraph about something else is not the
/// reply the person got. A method is the one shape read a sentence further, because its opening
/// is often the reason: "Sticking is nearly always a wet dough meeting a dry surface. Chill the
/// pastry 20 to 30 minutes before rolling." A want this module does not know, or one of the soft
/// shapes, is None.
///
/// False is a claim about the reply, so the check only makes it when it can say what the reply
/// is instead: a shrug, or an unmistakable other shape - a duration, a figure, a method, a
/// named kind of place, a role, what the thing is, a verdict or a named side. A reply in words
/// the cue list has nothing for is None, not a miss: "Vinegar does not go off" is the answer to
/// "does vinegar go off", and "Granita is fruit juice or coffee" is the answer to "what is
/// granita", and neither carries a cue this module knows.
pub fn _the_shape_a_reply_gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_opening = V::Undef;
    let mut v_repeat = V::Undef;
    let mut v_repeated = V::Undef;
    let mut v_head = V::Undef;
    let mut v_check = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_said = V::Undef;
    let mut v_both = V::Undef;
    let mut v_other = V::Undef;
    let mut v_strong = V::Undef;
    if (!rt::contains(&rt::g(n::G_WANTS), &v_want)? || rt::contains(&rt::g(n::G_SOFT), &v_want)?) {
        return Ok(V::None);
    }
    if rt::isa(&v_line, &[B::dict]) {
        v_line = { let o68 = rt::get(&v_line, rt::k(K + 14 /* text */))?; if rt::truthy(&o68) { o68 } else { { let o67 = rt::get(&v_line, rt::k(K + 68 /* clean */))?; if rt::truthy(&o67) { o67 } else { { let o66 = rt::get(&v_line, rt::k(K + 27 /* plain */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 13 /*  */).clone() } } } } } };
    }
    v_opening = self::first_sentence(&[v_reply.clone()])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::None);
    }
    v_repeat = if rt::eq(&v_want, &rt::g(n::G_YESNO)) { rt::method(&rt::g(n::G_REPEAT_LEAD), "match", &[v_opening.clone()], &[])? } else { V::None };
    if (rt::truthy(&v_repeat) && rt::truthy(&rt::strip(&rt::slice(&v_opening, &rt::method(&v_repeat, "end", &[], &[])?, &V::None, &V::None)?)?)) {
        v_opening = rt::strip(&rt::slice(&v_opening, &rt::method(&v_repeat, "end", &[], &[])?, &V::None, &V::None)?)?;
        v_repeated = V::Bool(true);
    } else {
        v_repeated = V::Bool(false);
    }
    if rt::truthy(&self::is_a_punt(&[v_opening.clone()])?) {
        v_head = { let o69 = rt::slice(&v_reply, &V::None, &V::Int(400), &V::None)?; if rt::truthy(&o69) { o69 } else { rt::k(K + 13 /*  */).clone() } };
        return Ok(if (rt::truthy(&rt::method(&rt::g(n::G_DIRECTED), "search", &[v_head.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOLDER), "search", &[v_head.clone()], &[])?)) { V::None } else { V::Bool(false) });
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&self::_a_sign_off(&[v_opening.clone()])?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G__A_SOCIAL_OPEN), "match", &[{ let o70 = self::_line_text(&[v_line.clone()])?; if rt::truthy(&o70) { o70 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) { V::None } else { V::Bool(false) });
    }
    v_check = rt::get(&rt::g(n::G__CHECKS), &v_want)?;
    if (rt::eq(&v_want, &rt::g(n::G_TIME)) && rt::truthy(&self::_a_money_rate(&[v_opening.clone()])?)) {
        v_stripped = self::_without_a_money_rate(&[v_opening.clone()])?;
        if !rt::eq(&v_stripped, &v_opening) {
            return Ok(V::Bool(rt::truthy(&self::_a_time(&[v_stripped.clone()])?)));
        }
    }
    if rt::eq(&v_want, &rt::g(n::G_STEPS)) {
        if rt::truthy(&rt::call(&rt::g(n::G__steps_in), &[v_reply.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_imperative(&[v_opening.clone()])?) {
            return Ok(V::Bool(true));
        }
    } else {
        if (rt::eq(&v_want, &rt::g(n::G_TIME)) && rt::truthy(&v_line) && (rt::truthy(&rt::method(&rt::g(n::G_STAGE_WHEN), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SEASON_WHEN), "search", &[v_opening.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHEN), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)) {
            return Ok(V::Bool(true));
        } else {
            if rt::eq(&v_want, &rt::g(n::G_REASON)) {
                if rt::truthy(&self::_a_reason(&[v_opening.clone(), v_line.clone()])?) {
                    return Ok(V::Bool(true));
                }
                if (rt::truthy(&v_line) && rt::truthy(&self::_names(&[self::_opening_two(&[v_reply.clone()])?, self::_line_text(&[v_line.clone()])?])?) && rt::truthy(&self::_a_reason(&[self::_opening_two(&[v_reply.clone()])?, v_line.clone()])?)) {
                    return Ok(V::Bool(true));
                }
            } else {
                if rt::eq(&v_want, &rt::g(n::G_YESNO)) {
                    if rt::truthy(&self::_the_rule_settles_it(&[v_opening.clone(), v_line.clone(), v_reply.clone()])?) {
                        return Ok(V::Bool(true));
                    }
                    if rt::truthy(&self::_a_yesno(&[v_opening.clone(), v_line.clone()])?) {
                        return Ok(V::Bool(true));
                    }
                } else {
                    if (rt::eq(&v_want, &rt::g(n::G_AMOUNT)) && rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_AN_AGE), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)) {
                        if rt::truthy(&self::_an_age_is_given(&[v_opening.clone()])?) {
                            return Ok(V::Bool(true));
                        }
                    } else {
                        if (rt::truthy(&v_check) && rt::truthy(&rt::call(&v_check.clone(), &[v_opening.clone()], &[])?)) {
                            if (rt::eq(&v_want, &rt::g(n::G_AMOUNT)) && rt::truthy(&v_line) && rt::truthy(&self::_a_price_asked(&[v_line.clone()])?) && rt::truthy(&self::_a_time(&[v_opening.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_PRICE_GIVEN), "search", &[v_opening.clone()], &[])?)) {
                                return Ok(V::Bool(false));
                            }
                            return Ok(V::Bool(true));
                        } else {
                            if (rt::eq(&v_want, &rt::g(n::G_TIME)) && rt::truthy(&self::_a_time_a_sentence_on(&[v_reply.clone()])?)) {
                                return Ok(V::Bool(true));
                            }
                        }
                    }
                }
            }
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_BOT), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_I_OFFER), "search", &[v_opening.clone()], &[])?) && rt::truthy(&self::_about_the_thing_the_line_named(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && !rt::truthy(&self::_an_outcome_of_their_own_doing(&[self::_line_text(&[v_line.clone()])?])?) && rt::truthy(&self::_about_the_thing_the_line_named(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        if (rt::truthy(&self::_a_meaning(&[v_opening.clone()])?) || rt::truthy(&self::_a_reason(&[v_opening.clone(), V::None])?) || rt::truthy(&self::_a_time(&[v_opening.clone()])?) || rt::truthy(&self::_an_amount_with_a_unit(&[v_opening.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&self::_the_quality_it_was_asked_about(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && !rt::truthy(&v_repeated) && rt::truthy(&self::_the_job_answers(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && !rt::truthy(&v_repeated) && rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_IF_SERIOUS), "search", &[self::_line_text(&[v_line.clone()])?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SEEKS_HELP), "search", &[v_reply.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&self::_the_thing_is_named_as_what_it_usually_is(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_VERDICT_ABOUT_IT), "search", &[v_opening.clone()], &[])?) && rt::truthy(&self::_names_what_the_line_named(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&rt::method(&rt::g(n::G_VERDICT_RULE), "search", &[v_reply.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&self::_says_no_about_the_asked_thing(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&self::_the_side_wins(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&self::_an_echoed_no(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&v_line) && rt::truthy(&self::_the_figure_against_the_standard(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&self::_a_figure_then_the_verdict(&[v_opening.clone(), v_reply.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_TIME)) && rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_EXTENT), "search", &[v_opening.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_LENGTH_ASKED), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_PICK)) && rt::truthy(&v_line) && rt::truthy(&self::_names_a_side(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_PICK)) && rt::truthy(&v_line) && rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])?) && rt::truthy(&self::_names(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_OPTIONS)) && rt::truthy(&v_line)) {
        v_said = self::_line_text(&[v_line.clone()])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_OPTIONS_ASK), "search", &[v_said.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JOB), "match", &[v_opening.clone()], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    v_both = if (rt::eq(&v_want, &rt::g(n::G_COMPARE)) && rt::truthy(&v_line)) { self::_names_both_sides(&[v_reply.clone(), self::_line_text(&[v_line.clone()])?])? } else { V::None };
    if rt::truthy(&v_both) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_COMPARE)) && rt::is_none(&v_both)) {
        return Ok(V::None);
    }
    if (rt::eq(&v_want, &rt::g(n::G_REASON)) && rt::truthy(&self::_head_explains(&[v_opening.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_MEANING)) && rt::truthy(&v_line) && rt::truthy(&self::_defines_the_thing(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_MEANING)) && rt::truthy(&v_line) && rt::truthy(&self::_a_past_definition(&[v_opening.clone()])?) && rt::truthy(&self::_names_what_the_line_named(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_MEANING)) && rt::truthy(&v_line) && (rt::truthy(&rt::method(&rt::g(n::G_ORIGIN_ASK), "search", &[self::_line_text(&[v_line.clone()])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MADE_OF), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)) && rt::truthy(&self::_an_origin(&[v_opening.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_OPTIONS)) && !rt::truthy(&self::_imperative(&[v_opening.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_VERDICT_OPEN), "match", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LIST_AFTER_COLON), "search", &[v_opening.clone()], &[])?) && (rt::truthy(&self::_a_pick(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CHOICE), "search", &[v_opening.clone()], &[])?) || rt::ge(&self::_marked_things(&[v_opening.clone()])?, &V::Int(2))?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_OPTIONS)) && rt::truthy(&rt::method(&rt::g(n::G_COUNTED_LIST), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_TIME_COUNT), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])?) && rt::truthy(&self::_a_list_of_things(&[v_opening.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_STEPS)) && rt::truthy(&v_line)) {
        v_said = self::_line_text(&[v_line.clone()])?;
        if (rt::truthy(&self::_options(&[v_opening.clone()])?) && rt::truthy(&self::_names_what_the_line_named(&[v_opening.clone(), v_said.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_OPTIONS), rt::g(n::G_STEPS)]), &v_want)? && rt::truthy(&v_line) && rt::truthy(&self::_do_with_ask(&[self::_line_text(&[v_line.clone()])?])?)) {
        if (rt::truthy(&self::_options(&[v_opening.clone()])?) || rt::truthy(&rt::call(&rt::g(n::G__steps_in), &[v_reply.clone()], &[])?) || rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_YESNO), rt::g(n::G_PICK)]), &v_want)? && rt::truthy(&self::_the_rule_names_both_sides(&[v_reply.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_OPTIONS)) && !rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_VERDICT_OPEN), "match", &[v_opening.clone()], &[])?) && rt::truthy(&self::_three_names(&[self::_opening_two(&[v_reply.clone()])?])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&self::_the_same_subject(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::None);
    }
    'l72: for x71 in rt::iter(&rt::g(n::G__CLEAR))? {
        let w73 = x71;
        let u73 = rt::unpack(&w73, 2)?;
        v_other = u73[0].clone();
        v_strong = u73[1].clone();
        if (rt::eq(&v_other, &v_want) || (rt::eq(&v_want, &rt::g(n::G_STEPS)) && rt::contains(&rt::g(n::G__FIGURES), &v_other)?)) {
            continue 'l72;
        }
        if (rt::eq(&v_other, &rt::g(n::G_MEANING)) && rt::contains(&V::tuple(vec![rt::g(n::G_PICK), rt::g(n::G_OPTIONS)]), &v_want)?) {
            continue 'l72;
        }
        if (rt::eq(&v_other, &rt::g(n::G_MEANING)) && rt::truthy(&rt::method(&rt::g(n::G_FIGURE_HEAD), "match", &[v_opening.clone()], &[])?)) {
            continue 'l72;
        }
        if (rt::eq(&v_other, &rt::g(n::G_AMOUNT)) && rt::eq(&v_want, &rt::g(n::G_YESNO))) {
            continue 'l72;
        }
        if (rt::eq(&v_other, &rt::g(n::G_REASON)) && rt::contains(&V::tuple(vec![rt::g(n::G_STEPS), rt::g(n::G_YESNO)]), &v_want)?) {
            continue 'l72;
        }
        if rt::truthy(&rt::call(&v_strong.clone(), &[v_opening.clone()], &[])?) {
            if rt::truthy(&self::is_directed(&[v_opening.clone()])?) {
                return Ok(V::None);
            }
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::None);
}
static SIG__the_shape_a_reply_gives: rt::Sig = rt::Sig { name: "_the_shape_a_reply_gives", params: &["reply", "want", "line"], positional: 3, vararg: false, kwarg: false };

/// True when an ask about how to tell, or whether a thing is done, is answered by the sign.
pub fn _a_sign_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_want = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    v_said = rt::str(&{ let o74 = v_line.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 13 /*  */).clone() } });
    if rt::eq(&v_want, &rt::g(n::G_STEPS)) {
        if !rt::truthy(&rt::method(&rt::g(n::G_TELL_ASK), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    } else {
        if rt::eq(&v_want, &rt::g(n::G_YESNO)) {
            if !rt::truthy(&rt::method(&rt::g(n::G_IS_IT_DONE), "search", &[v_said.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        } else {
            return Ok(V::Bool(false));
        }
    }
    v_opening = self::first_sentence(&[v_reply.clone()])?;
    if (!rt::truthy(&v_opening) || rt::truthy(&self::is_a_punt(&[v_opening.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THE_SIGN), "search", &[v_opening.clone()], &[])?)));
}
static SIG__a_sign_answers: rt::Sig = rt::Sig { name: "_a_sign_answers", params: &["want", "line", "reply"], positional: 3, vararg: false, kwarg: false };

/// `gives`, plus the sign that settles a how-do-I-know or is-it-done ask.
pub fn gives_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_wants_ = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_read = V::Undef;
    v_read = rt::call(&rt::g(n::G__gives_as_read), &[v_reply.clone(), v_wants_.clone(), v_line.clone()], &[])?;
    if (rt::is(&v_read, &V::Bool(false)) && rt::truthy(&self::_a_sign_answers(&[v_wants_.clone(), v_line.clone(), v_reply.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(v_read.clone());
}
static SIG_gives_2: rt::Sig = rt::Sig { name: "gives", params: &["reply", "wants_", "line"], positional: 3, vararg: false, kwarg: false };

/// The wants in `wants_` (one label or a list) that `reply` clearly does not give.
pub fn missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_wants_ = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_gone = V::Undef;
    let mut v_want = V::Undef;
    if rt::isa(&v_wants_, &[B::str]) {
        v_wants_ = V::list(vec![v_wants_.clone()]);
    }
    v_gone = V::list(vec![]);
    'l77: for x75 in rt::iter(&{ let o76 = v_wants_.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 24).clone() } })? {
        v_want = x75;
        if rt::is(&rt::call(&rt::g(n::G_gives), &[v_reply.clone(), v_want.clone(), v_line.clone()], &[])?, &V::Bool(false)) {
            let _ = rt::method(&v_gone, "append", &[v_want.clone()], &[])?;
        }
    }
    return Ok(v_gone.clone());
}
static SIG_missing: rt::Sig = rt::Sig { name: "missing", params: &["reply", "wants_", "line"], positional: 3, vararg: false, kwarg: false };

/// The sentence after the opening one, tidied, or "" when the reply has only one.
pub fn second_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o78 = v_reply.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    v_parts = rt::b(B::re_split, &[rt::k(K + 69 /* (?<=[.!?])\\s+ */).clone(), v_text.clone()], &[("maxsplit", V::Int(2))])?;
    return Ok(if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::strip(&rt::index(&v_parts, &V::Int(1))?)? } else { rt::k(K + 13 /*  */).clone() });
}
static SIG_second_sentence: rt::Sig = rt::Sig { name: "second_sentence", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Is this "what is X" asking what X is, rather than one of the other things the words open?
pub fn _a_thing_to_define(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_whole = a[1].clone();
    if (!rt::truthy(&v_phrase) || !rt::truthy(&rt::strip(&v_phrase)?)) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_BARE_NOTHING_ASKED), &rt::lower(&rt::strip(&v_phrase)?)?)? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_NOT_A_THING_AT_THE_START), "match", &[v_phrase.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BARE_VALUE_NOUN), "match", &[v_phrase.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 70 /* \\b(?:mean|means|work|works)\\b */).clone(), v_phrase.clone(), V::Int(2)], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_NOT_A_THING_ANYWHERE), "search", &[v_whole.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_A_SECOND_QUESTION), "search", &[v_phrase.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_A_RECALL), "search", &[v_phrase.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_phrase, "rstrip", &[], &[])?)?, "endswith", &[rt::k(K + 71 /*  for */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_thing_to_define: rt::Sig = rt::Sig { name: "_a_thing_to_define", params: &["phrase", "whole"], positional: 2, vararg: false, kwarg: false };

/// `what is nectar` asks what the thing is: a bare noun carries the ask the label missed.
pub fn _a_bare_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_plain = V::Undef;
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 33 /* about_bot */))?) {
        return Ok(V::Bool(false));
    }
    v_whole = rt::method(&rt::g(n::G_BARE_WHAT_AS_IS), "sub", &[rt::k(K + 72 /* what is */).clone(), rt::method(&rt::g(n::G_LEADING_JOIN), "sub", &[rt::k(K + 13 /*  */).clone(), self::_whole(&[v_understood.clone()])?], &[])?], &[])?;
    v_plain = rt::method(&rt::g(n::G_BARE_WHAT_IS_PLAIN), "match", &[v_whole.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_plain) && rt::truthy(&self::_a_thing_to_define(&[rt::method(&v_plain, "group", &[rt::k(K + 73 /* thing */).clone()], &[])?, v_whole.clone()])?))));
}
static SIG__a_bare_definition: rt::Sig = rt::Sig { name: "_a_bare_definition", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence after the reply's opening gives a time as its answer.
pub fn _a_time_a_sentence_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_following = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_lead_in = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o79 = v_reply.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    v_opening = self::first_sentence(&[v_text.clone()])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::slice(&v_text, &V::int(rt::len(&v_opening)?), &V::None, &V::None)?, "lstrip", &[rt::k(K + 74 /*  .!? */).clone()], &[])?;
    v_following = if rt::truthy(&v_rest) { self::first_sentence(&[v_rest.clone()])? } else { rt::k(K + 13 /*  */).clone() };
    if !rt::truthy(&v_following) {
        return Ok(V::Bool(false));
    }
    'l81: for x80 in rt::iter(&V::tuple(vec![rt::g(n::G_DURATION), rt::g(n::G_CLOCK), rt::g(n::G_STAGE), rt::g(n::G_NAMED_CLOCK)]))? {
        v_pattern = x80;
        'l83: for x82 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_following.clone()], &[])?)? {
            v_found = x82;
            v_lead_in = rt::slice(&rt::split(&rt::slice(&v_following, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?, &V::Int(-4), &V::None, &V::None)?;
            if { let mut r84 = false;
            'g84: for x85 in rt::iter(&v_lead_in)? {
            let v_word = x85;
            if rt::contains(&rt::g(n::G_TIME_LEAD_IN), &rt::b(B::re_sub, &[rt::k(K + 75 /* [^a-z] */).clone(), rt::k(K + 13 /*  */).clone(), rt::lower(&v_word)?], &[])?)? { r84 = true; break 'g84; }
            }
r84 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_time_a_sentence_on: rt::Sig = rt::Sig { name: "_a_time_a_sentence_on", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The reply's opening sentence, tidied, or "" for an empty reply.
///
/// A full stop inside a figure ("1.5 bar") has no space after it, so it does not end a sentence;
/// the split needs the space a real sentence ends with. A full stop after an abbreviation has one,
/// so the split skips it and reads on to the sentence the reply really opens with.
pub fn first_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_end = V::Undef;
    let mut v_before = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o86 = v_reply.clone(); if rt::truthy(&o86) { o86 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    'l88: for x87 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_END), "finditer", &[v_text.clone()], &[])?)? {
        v_end = x87;
        v_before = rt::slice(&v_text, &V::None, &rt::method(&v_end, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G_ABBREVIATION_END), "search", &[v_before.clone()], &[])?) {
            continue 'l88;
        }
        return Ok(rt::strip(&v_before)?);
    }
    return Ok(v_text.clone());
}
static SIG_first_sentence: rt::Sig = rt::Sig { name: "first_sentence", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The reply's first two sentences, tidied, or "" for an empty reply.
///
/// A short verdict or a figure often opens the reply and the list the person asked for follows in
/// the next sentence: "About 0.5kg of raw joint for 2, which is 250g a person. Then potatoes,
/// carrots, parsnips or swede". Two sentences and not the whole reply, so a list that has nothing
/// to do with the answer cannot make the reply pass.
pub fn _opening_two(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_end = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o89 = v_reply.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    v_seen = V::Int(0);
    'l91: for x90 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_END), "finditer", &[v_text.clone()], &[])?)? {
        v_end = x90;
        if rt::truthy(&rt::method(&rt::g(n::G_ABBREVIATION_END), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_end, "start", &[], &[])?, &V::None)?], &[])?) {
            continue 'l91;
        }
        let z92 = V::Int(1);
        rt::iadd(&mut v_seen, &z92)?;
        if rt::eq(&v_seen, &V::Int(2)) {
            return Ok(rt::strip(&rt::slice(&v_text, &V::None, &rt::method(&v_end, "start", &[], &[])?, &V::None)?)?);
        }
    }
    return Ok(v_text.clone());
}
static SIG__opening_two: rt::Sig = rt::Sig { name: "_opening_two", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when three or more things are named in one run, not prose that has commas in it.
///
/// A list of things is names and joining words and nothing else: "Litter tray and litter, two
/// bowls, a scratching post, a carrier". A sentence that carries on about something has a verb or
/// a pronoun in it - "you put in 5% and your employer at least 3%, and the tax relief comes on
/// top" - and that is prose with commas, not a list. So each run between the verbs and the
/// pronouns is read, and three or more short items inside one of those runs is the list. Long
/// items are left out: a clause with more than four words in it is a sentence, not a thing.
pub fn _three_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_run = V::Undef;
    let mut v_items = V::Undef;
    let mut v_short = V::Undef;
    let mut v_trailing = V::Undef;
    v_plain = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o93 = v_text.clone(); if rt::truthy(&o93) { o93 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_plain) {
        return Ok(V::Bool(false));
    }
    'l95: for x94 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 76 /* (?<=[.!?;:])\\s+ */).clone(), v_plain.clone()], &[])?)? {
        v_clause = x94;
        if rt::lt(&rt::method(&v_clause, "count", &[rt::k(K + 77 /* , */).clone()], &[])?, &V::Int(2))? {
            continue 'l95;
        }
        v_opened = rt::b(B::re_sub, &[rt::k(K + 78 /* ^[\\W]*(?:then|next|after that|afterwards|finally|lastly)\\b */).clone(), rt::k(K + 13 /*  */).clone(), v_clause.clone()], &[("flags", V::Int(2))])?;
        if rt::truthy(&rt::method(&rt::g(n::G_STEPS_INSIDE_A_LIST), "search", &[v_opened.clone()], &[])?) {
            continue 'l95;
        }
        'l97: for x96 in rt::iter(&rt::method(&rt::g(n::G_NAME_STOP), "split", &[v_opened.clone()], &[])?)? {
            v_run = x96;
            v_items = V::list({ let mut l98: Vec<V> = Vec::new();
            for x99 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 79 /* \\s*,\\s*|\\s+(?:and|or|plus)\\s+ */).clone(), v_run.clone()], &[])?)? {
            let v_item = x99;
            l98.push(rt::strip(&v_item)?);
            }
l98 });
            v_items = V::list({ let mut l100: Vec<V> = Vec::new();
            for x101 in rt::iter(&v_items)? {
            let v_item = x101;
            if !rt::truthy(&v_item) { continue; }
            l100.push(rt::b(B::re_sub, &[rt::k(K + 80 /* ^(?:and|or|plus)\\s+ */).clone(), rt::k(K + 13 /*  */).clone(), v_item.clone()], &[])?);
            }
l100 });
            v_items = V::list({ let mut l102: Vec<V> = Vec::new();
            for x103 in rt::iter(&v_items)? {
            let v_item = x103;
            if !rt::truthy(&v_item) { continue; }
            l102.push(v_item.clone());
            }
l102 });
            if rt::contains(&v_run, rt::k(K + 81 /* ( */))? {
                continue 'l97;
            }
            v_short = V::list({ let mut l104: Vec<V> = Vec::new();
            for x105 in rt::iter(&v_items)? {
            let v_item = x105;
            if !rt::le(&V::int(rt::len(&rt::split(&v_item)?)?), &V::Int(4))? { continue; }
            l104.push(v_item.clone());
            }
l104 });
            v_trailing = V::Bool((rt::eq(&rt::sub(&V::int(rt::len(&v_items)?), &V::int(rt::len(&v_short)?))?, &V::Int(1)) && rt::gt(&V::int(rt::len(&rt::split(&rt::index(&v_items, &V::Int(-1))?)?)?), &V::Int(4))?));
            if (rt::ge(&V::int(rt::len(&v_short)?), &V::Int(3))? && (rt::eq(&V::int(rt::len(&v_short)?), &V::int(rt::len(&v_items)?)) || rt::truthy(&v_trailing))) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__three_names: rt::Sig = rt::Sig { name: "_three_names", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[v_opening.clone()], &[])?)));
}
static SIG__a_figure: rt::Sig = rt::Sig { name: "_a_figure", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_first_clause = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_NAMED_CLOCK), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EDGED_PART_OF_DAY), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_said = if rt::truthy(&rt::method(&rt::g(n::G_RATE_PHRASE), "match", &[v_opening.clone()], &[])?) { rt::method(&rt::g(n::G_RATE_PHRASE), "sub", &[rt::k(K + 13 /*  */).clone(), v_opening.clone()], &[("count", V::Int(1))])? } else { v_opening.clone() };
    v_said = if rt::truthy(&rt::method(&rt::g(n::G_RATE_OF_A_COUNT), "search", &[v_said.clone()], &[])?) { rt::method(&rt::g(n::G_RATE_OF_A_COUNT), "sub", &[rt::k(K + 0 /*   */).clone(), v_said.clone()], &[])? } else { v_said.clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_NO_FIXED_TIME), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CLOCK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_RANGE), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STAGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEVER), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NO_FIXED_TIME), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MINUTES_AS_A_LENGTH), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_first_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 82 /* [,;:] */).clone(), v_said.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NAMED_TIME), "search", &[v_first_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DAY_NAME), "search", &[v_first_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DATE), "search", &[v_first_clause.clone()], &[])?))));
}
static SIG__a_time: rt::Sig = rt::Sig { name: "_a_time", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The time readings strong enough to fail a reply to a different question.
///
/// A figure with a unit, an hour on the clock, a weekday, a date, the part of a day named as
/// "next morning" are all what a reply is *about*. A bare season is not, and neither is a word
/// list; see `_CLEAR`.
pub fn _a_clear_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CLOCK_SURE), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_RANGE), "match", &[v_opening.clone()], &[])?))));
}
static SIG__a_clear_time: rt::Sig = rt::Sig { name: "_a_clear_time", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _an_age_is_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_YEARS), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_MONTHS), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_BIRTHDAY), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_NAMED), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_BARE), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_SPELLED_OPENS), "match", &[v_opening.clone()], &[])?))));
}
static SIG__an_age_is_given: rt::Sig = rt::Sig { name: "_an_age_is_given", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _an_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_opening.clone()], &[])?))));
}
static SIG__an_amount: rt::Sig = rt::Sig { name: "_an_amount", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what something costs, in a money word of its own.
pub fn _a_price_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PRICE_ASKED), "search", &[self::_line_text(&[v_line.clone()])?], &[])?)));
}
static SIG__a_price_asked: rt::Sig = rt::Sig { name: "_a_price_asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A figure that makes an opening a figure: a digit, a price, a rate, a measured amount, or a
/// count that is the whole reply.
pub fn _a_figure_that_counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&self::_an_amount_to_read(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BARE_NUMBER), "match", &[rt::strip(&v_opening)?], &[])?))));
}
static SIG__a_figure_that_counts: rt::Sig = rt::Sig { name: "_a_figure_that_counts", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The amount only as evidence: a digit, a price or a rate, or a number counting a measure.
pub fn _an_amount_to_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 83 /* \\d */).clone(), v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MEASURED), "search", &[v_opening.clone()], &[])?)));
}
static SIG__an_amount_to_read: rt::Sig = rt::Sig { name: "_an_amount_to_read", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// Whether `pattern` matches within the first `_FIGURE_HEAD` words of `opening`.
pub fn _figure_at_the_head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&v_pattern, "search", &[v_opening.clone()], &[])?;
    return Ok(V::Bool((!rt::is_none(&v_match) && rt::lt(&V::int(rt::len(&rt::split(&rt::slice(&v_opening, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)?), &rt::g(n::G__FIGURE_HEAD))?)));
}
static SIG__figure_at_the_head: rt::Sig = rt::Sig { name: "_figure_at_the_head", params: &["opening", "pattern"], positional: 2, vararg: false, kwarg: false };

/// `_a_clear_time` as evidence: the time has to be where the reply starts.
pub fn _a_clear_time_at_the_head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok({ let o107 = self::_figure_at_the_head(&[v_opening.clone(), rt::g(n::G_DURATION)])?; if rt::truthy(&o107) { o107 } else { { let o106 = self::_figure_at_the_head(&[v_opening.clone(), rt::g(n::G_CLOCK_SURE)])?; if rt::truthy(&o106) { o106 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BARE_RANGE), "match", &[v_opening.clone()], &[])?)) } } } });
}
static SIG__a_clear_time_at_the_head: rt::Sig = rt::Sig { name: "_a_clear_time_at_the_head", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// `_an_amount` as evidence: the figure has to be where the reply starts, and a number
/// written out has to be counting a measure rather than sitting in front of a noun.
pub fn _an_amount_at_the_head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_match = V::Undef;
    if (rt::truthy(&self::_figure_at_the_head(&[v_opening.clone(), rt::g(n::G_MONEY)])?) || rt::truthy(&self::_figure_at_the_head(&[v_opening.clone(), rt::g(n::G_RATE)])?)) {
        return Ok(V::Bool(true));
    }
    v_match = rt::method(&rt::g(n::G_FIGURE), "search", &[v_opening.clone()], &[])?;
    if (rt::is_none(&v_match) || rt::ge(&V::int(rt::len(&rt::split(&rt::slice(&v_opening, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)?), &rt::g(n::G__FIGURE_HEAD))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::index(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, &V::Int(0))?, "isdigit", &[], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MEASURE_AFTER), "match", &[v_opening.clone(), rt::method(&v_match, "end", &[], &[])?], &[])?)));
}
static SIG__an_amount_at_the_head: rt::Sig = rt::Sig { name: "_an_amount_at_the_head", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the opening names the party as a role or an office, not as a thing.
pub fn _a_party(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_found = V::Undef;
    'l109: for x108 in rt::iter(&rt::method(&rt::g(n::G__PARTY), "finditer", &[v_opening.clone()], &[])?)? {
        v_found = x108;
        if !rt::contains(&rt::g(n::G__NOT_A_ROLE), &rt::lower(&rt::index(&rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, &V::Int(-1))?)?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_party: rt::Sig = rt::Sig { name: "_a_party", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The part named after the preposition, or None.
pub fn _the_spot_a_thing_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 84 /* '- */).clone()], &[])?);
}
static SIG__the_spot_a_thing_has: rt::Sig = rt::Sig { name: "_the_spot_a_thing_has", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// True when the reply says where on the thing it is: "on a plate", "under the case".
pub fn _names_a_spot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_found = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_SPOT_OF_THE_THING), "search", &[{ let o110 = v_opening.clone(); if rt::truthy(&o110) { o110 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(true));
    }
    'l113: for x111 in rt::iter(&rt::method(&rt::g(n::G_SPOT_ON_THE_THING), "finditer", &[{ let o112 = v_opening.clone(); if rt::truthy(&o112) { o112 } else { rt::k(K + 13 /*  */).clone() } }], &[])?)? {
        v_found = x111;
        if rt::contains(&rt::g(n::G_SPOT_PART), &self::_the_spot_a_thing_has(&[v_found.clone()])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_spot: rt::Sig = rt::Sig { name: "_names_a_spot", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    v_opening = rt::method(&rt::g(n::G_CALENDAR_WORD), "sub", &[rt::k(K + 0 /*   */).clone(), v_opening.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PLACE_WORD), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACE_NAME), "search", &[v_opening.clone()], &[])?) || rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G_PLACE_NAME_ANY), "findall", &[v_opening.clone()], &[])?)?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(n::G_SETTLED_ON), "search", &[v_opening.clone()], &[])?) || rt::truthy(&self::_names_a_spot(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACE_KIND), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACE_AT_HOME), "search", &[v_opening.clone()], &[])?))));
}
static SIG__a_place: rt::Sig = rt::Sig { name: "_a_place", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    v_opening = rt::method(&rt::g(n::G_CALENDAR_WORD), "sub", &[rt::k(K + 0 /*   */).clone(), v_opening.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PERSON_RELATION), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_a_party(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PERSON_NAMED), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERSON_FULL_NAME), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PERSON_WORD), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERSON_NAME), "search", &[v_opening.clone()], &[])?))));
}
static SIG__a_person: rt::Sig = rt::Sig { name: "_a_person", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _an_origin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SOURCE_MAKES), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOURCE_COLON), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOURCE_MADE), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOURCE_DOES), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOURCE_LIST), "match", &[v_opening.clone()], &[])?))));
}
static SIG__an_origin: rt::Sig = rt::Sig { name: "_an_origin", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the reply opens by defining a thing in the past tense. A pronoun or a dummy
/// subject is never the thing being defined, so the words before the copula are read first.
pub fn _a_past_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    v_found = rt::method(&rt::g(n::G_PAST_DEFINES), "search", &[v_opening.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 85 /* [.;:!?,()\\u2014] */).clone(), rt::slice(&v_opening, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_SUBJECT), "search", &[v_subject.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_match, &[rt::k(K + 86 /* (?:my|your|his|her|its|our|their|mine|yours|theirs)\\b */).clone(), v_subject.clone(), V::Int(2)], &[])?)));
}
static SIG__a_past_definition: rt::Sig = rt::Sig { name: "_a_past_definition", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_meaning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_hit = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__OPINION_OF_THE_THING), "match", &[rt::strip(&rt::str(&{ let o114 = v_opening.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MECHANISM), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MEANS_BY_DOING), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEANS_INFINITIVE), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DEFINES), "match", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_hit = rt::method(&rt::g(n::G_MEANS), "search", &[v_opening.clone()], &[])?;
    if rt::is_none(&v_hit) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MEANS_ARTICLE), "match", &[rt::method(&v_hit, "group", &[V::Int(0)], &[])?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_meaning: rt::Sig = rt::Sig { name: "_a_meaning", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the subject of "is great/free/cheap" is the thing the line asks about.
///
/// A quality word is a verdict about whatever noun is nearest, and the nearest noun is often the
/// wrong one: "is it worth appealing the ticket" / "The form is free to download, but the appeal
/// usually loses" answers with a quality of the form. So the subject of the quality has to be the
/// thing the line named, or the pronoun standing in for it ("so it is fine" after "is it ok").
pub fn _the_quality_is_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_found = rt::method(&rt::g(n::G_QUALITY_IS), "search", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::strip(&rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    v_words = self::_words(&[v_subject.clone()])?;
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G__PRONOUN_SUBJECT), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(V::Bool(true));
    }
    v_said = self::_line_text(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    v_named = V::set({ let mut t115 = rt::Set::default();
    for x116 in rt::iter(&v_words)? {
    let v_w = x116;
    if !(rt::ge(&V::int(rt::len(&v_w)?), &V::Int(4))? && !rt::contains(&rt::g(n::G__EMPTY), &v_w)?) { continue; }
    let y115 = v_w.clone();
    rt::set_put(&mut t115, y115)?;
    }
t115 });
    return Ok(V::Bool((!rt::truthy(&v_named) || { let mut r119 = false;
    'g119: for x120 in rt::iter(&v_named)? {
    let v_w = x120;
    if rt::contains(&v_said, &v_w)? { r119 = true; break 'g119; }
    }
r119 })));
}
static SIG__the_quality_is_about_the_thing: rt::Sig = rt::Sig { name: "_the_quality_is_about_the_thing", params: &["clause", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the verdict in the setup's tail is said about the thing the line asked about.
///
/// A tail verdict counts when the clause says what it judges: "is my mince gone off" / "Red meat
/// is more forgiving than chicken: a grey-brown colour on the outside of a chop is just air and it
/// is fine". "should i pop it" / "A smooth lump on the back of the wrist is usually a ganglion
/// cyst: harmless, often smaller after a few weeks" says a quality of nothing - the thing is
/// harmless, but the reply never says the blister is - and that is a wrong reply, not a verdict
/// (young-latch's find).
///
/// A named subject is not enough on its own, because the tail is often a detail rather than the
/// verdict: "can i put my glasses in the washing machine" / "... load it so a hand fits flat on
/// top of the pile - a packed drum does not rinse" matched the negation in "a packed drum does
/// not rinse", "is it worth buying a diesel now" / "There is no fixed figure: the forecourt sign
/// is the only price that matters" matched "only", and "is that normal" / "... quotes ... tell
/// you whether a figure is normal" matched "is normal" while naming a test rather than giving
/// one. So the subject has to be the pronoun standing in for the line's thing, or a word the line
/// named, the same reading the quality arms use.
pub fn _the_tail_says_what_it_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_found = rt::method(&rt::g(n::G_VERDICT_INSIDE), "search", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::strip(&rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    v_words = self::_words(&[v_subject.clone()])?;
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G__PRONOUN_SUBJECT), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(V::Bool(true));
    }
    v_said = self::_line_text(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    v_named = V::set({ let mut t121 = rt::Set::default();
    for x122 in rt::iter(&v_words)? {
    let v_w = x122;
    if !(rt::ge(&V::int(rt::len(&v_w)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__EMPTY), &v_w)?) { continue; }
    let y121 = v_w.clone();
    rt::set_put(&mut t121, y121)?;
    }
t121 });
    return Ok(V::Bool((rt::truthy(&v_named) && { let mut r125 = false;
    'g125: for x126 in rt::iter(&v_named)? {
    let v_w = x126;
    if rt::truthy(&self::_the_same_word(&[v_w.clone(), v_said.clone()])?) { r125 = true; break 'g125; }
    }
r125 })));
}
static SIG__the_tail_says_what_it_is_about: rt::Sig = rt::Sig { name: "_the_tail_says_what_it_is_about", params: &["clause", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the line asked "is it <quality>" and the opening says <quality> of it.
///
/// The word has to be near the head of the reply, where the verdict lives: "worth fixing, and
/// cheap" is the answer to "is it worth fixing", while a "worth" in a closing aside is not.
pub fn _the_quality_it_was_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_head = V::Undef;
    let mut v_quality = V::Undef;
    let mut v_found = V::Undef;
    v_named = V::set({ let mut t127 = rt::Set::default();
    for x128 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_w = x128;
    if !(rt::ge(&V::int(rt::len(&v_w)?), &V::Int(4))? && !rt::contains(&rt::g(n::G__EMPTY), &v_w)? && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_w)? && !rt::contains(&V::set({ let mut t129 = rt::Set::default();
    for x130 in rt::iter(&rt::g(n::G__QUALITIES))? {
    let v_q = x130;
    for x131 in rt::iter(&rt::split(&v_q)?)? {
    let v_x = x131;
    let y129 = v_x.clone();
    rt::set_put(&mut t129, y129)?;
    }
    }
t129 }), &v_w)?) { continue; }
    let y127 = v_w.clone();
    rt::set_put(&mut t127, y127)?;
    }
t127 });
    if (!rt::truthy(&v_named) && rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_A_QUALITY), "search", &[v_said.clone()], &[])?)) {
        v_asked = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&self::_words(&[v_opening.clone()])?, &V::None, &rt::g(n::G__THE_VERDICT_IS_EARLY), &V::None)?], &[])?;
        return Ok(V::Bool({ let mut r132 = false;
        'g132: for x133 in rt::iter(&rt::g(n::G__QUALITIES))? {
        let v_q = x133;
        if rt::truthy(&rt::method(&rt::index(&rt::g(n::G__QUALITY_SAID), &v_q)?, "search", &[v_asked.clone()], &[])?) { r132 = true; break 'g132; }
        }
r132 }));
    }
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_A_QUALITY), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_head = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&self::_words(&[v_opening.clone()])?, &V::None, &rt::g(n::G__THE_VERDICT_IS_EARLY), &V::None)?], &[])?;
    'l135: for x134 in rt::iter(&rt::g(n::G__QUALITIES))? {
        v_quality = x134;
        v_found = rt::method(&rt::index(&rt::g(n::G__QUALITY_SAID), &v_quality)?, "search", &[v_head.clone()], &[])?;
        if !(rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::index(&rt::g(n::G__QUALITY_SAID), &v_quality)?, "search", &[v_said.clone()], &[])?)) {
            continue 'l135;
        }
        if (rt::contains(&rt::g(n::G__QUALITY_OF_A_THING), &v_quality)? && !rt::truthy(&self::_the_quality_is_said_of_the_thing(&[v_head.clone(), rt::method(&v_found, "start", &[], &[])?, v_said.clone()])?)) {
            continue 'l135;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_quality_it_was_asked_about: rt::Sig = rt::Sig { name: "_the_quality_it_was_asked_about", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the quality at `found` is said of the line's own thing.
///
/// A quality word is a verdict about whatever the nearest noun is, and the nearest noun is
/// sometimes another thing altogether: "my cat is flat out all day, is that normal" / "Dogs need
/// a walk every day, so a lively dog is normal" is a quality of a dog, and the check read it as
/// the verdict for a question about a cat. The same words with a pronoun for the subject - "so
/// they are normal" - say the quality of whatever "they" is, so the reply also has to name
/// something the line named before that counts.
///
/// A quality with no copula in front of it is the verdict itself and is left alone: "Late but
/// still inside normal, and worth a light touch rather than a push" answers "is it normal that a
/// 5 year old cant write his name" and names no subject at all.
pub fn _the_quality_is_said_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    v_words = rt::split(&rt::slice(&v_head, &V::None, &v_at, &V::None)?)?;
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G__COPULA), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(V::Bool(true));
    }
    v_subject = V::list({ let mut l136: Vec<V> = Vec::new();
    for x137 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
    let v_w = x137;
    if !rt::truthy(&rt::method(&v_w, "isalpha", &[], &[])?) { continue; }
    l136.push(v_w.clone());
    }
l136 });
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G__PRONOUN_SUBJECT), &rt::index(&v_subject, &V::Int(-1))?)? {
        return Ok({ let o138 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o138) { o138 } else { self::_about_the_thing_the_line_named(&[v_head.clone(), v_said.clone()])? } });
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r139 = false;
    'g139: for x140 in rt::iter(&rt::slice(&v_subject, &V::Int(-2), &V::None, &V::None)?)? {
    let v_w = x140;
    if rt::contains(&v_said, &v_w)? { r139 = true; break 'g139; }
    }
r139 }));
}
static SIG__the_quality_is_said_of_the_thing: rt::Sig = rt::Sig { name: "_the_quality_is_said_of_the_thing", params: &["head", "at", "said"], positional: 3, vararg: false, kwarg: false };

/// `VERDICT_INSIDE`, with a bare quality read against the thing the line names.
pub fn _the_verdict_is_inside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    v_found = rt::method(&rt::g(n::G_VERDICT_INSIDE_QUALITY), "search", &[v_clause.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_VERDICT_INSIDE), "search", &[v_clause.clone()], &[])?)));
    }
    v_at = rt::method(&v_clause, "index", &[rt::method(&v_found, "group", &[rt::k(K + 87 /* q */).clone()], &[])?, rt::method(&v_found, "start", &[], &[])?], &[])?;
    if rt::truthy(&self::_the_quality_is_said_of_the_thing(&[v_clause.clone(), v_at.clone(), { let o141 = v_line.clone(); if rt::truthy(&o141) { o141 } else { rt::k(K + 13 /*  */).clone() } }])?) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_clause, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_VERDICT_INSIDE), "search", &[v_rest.clone()], &[])?)));
}
static SIG__the_verdict_is_inside: rt::Sig = rt::Sig { name: "_the_verdict_is_inside", params: &["clause", "line"], positional: 2, vararg: false, kwarg: false };

/// The two quality arms, read against the line: see `QUALITY_IS` and `IT_HELPS`.
pub fn _the_quality_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::truthy(&self::_the_quality_is_about_the_thing(&[v_clause.clone(), v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_IT_HELPS), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__WORKING), "search", &[self::_line_text(&[v_line.clone()])?], &[])?))));
}
static SIG__the_quality_answers: rt::Sig = rt::Sig { name: "_the_quality_answers", params: &["clause", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's opening says the bot has nothing to give, in whatever clothes.
///
/// Every shape check asks this first, so a hand-off is never a figure, a place, a method or a
/// verdict, whatever words follow it.
pub fn is_a_punt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PUNT), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HANDOFF), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REFERS_BACK), "match", &[v_opening.clone()], &[])?))));
}
static SIG_is_a_punt: rt::Sig = rt::Sig { name: "is_a_punt", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the opening sends the person to a source that holds the answer and names it.
pub fn is_directed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DIRECTED), "search", &[v_opening.clone()], &[])?)));
}
static SIG_is_directed: rt::Sig = rt::Sig { name: "is_directed", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The opening sentence, with a question mark inside a quotation left where it is.
pub fn _the_first_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_quoted = V::Undef;
    let mut v_index = V::Undef;
    let mut v_char = V::Undef;
    let mut v_after = V::Undef;
    v_quoted = V::Bool(false);
    'l143: for x142 in rt::iter(&rt::b(B::enumerate, &[v_reply.clone()], &[])?)? {
        let w144 = x142;
        let u144 = rt::unpack(&w144, 2)?;
        v_index = u144[0].clone();
        v_char = u144[1].clone();
        if rt::contains(&rt::g(n::G__A_QUOTE), &v_char)? {
            v_quoted = V::Bool(!rt::truthy(&v_quoted));
        } else {
            if (!rt::truthy(&v_quoted) && rt::contains(rt::k(K + 88 /* .!? */), &v_char)?) {
                v_after = rt::slice(&v_reply, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?;
                if (!rt::truthy(&v_after) || rt::truthy(&rt::method(&v_after, "isspace", &[], &[])?)) {
                    return Ok(rt::slice(&v_reply, &V::None, &rt::add(&v_index, &V::Int(1))?, &V::None)?);
                }
            }
        }
    }
    return Ok(v_reply.clone());
}
static SIG__the_first_sentence: rt::Sig = rt::Sig { name: "_the_first_sentence", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the question only hands the person's own words back before answering.
pub fn _the_echo_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    v_said = rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&{ let o145 = v_line.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 13 /*  */).clone() } })?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_mine = V::list({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&v_opening)?], &[])?)? {
    let v_word = x147;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__NOT_A_WORD), &v_word)?) { continue; }
    l146.push(v_word.clone());
    }
l146 });
    return Ok(V::Bool((rt::truthy(&v_mine) && { let mut r150 = true;
    'g150: for x151 in rt::iter(&v_mine)? {
    let v_word = x151;
    if !rt::contains(&v_said, &v_word)? { r150 = false; break 'g150; }
    }
r150 })));
}
static SIG__the_echo_question: rt::Sig = rt::Sig { name: "_the_echo_question", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's first sentence asks the person something instead of answering.
pub fn is_a_question_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::strip(&{ let o152 = v_reply.clone(); if rt::truthy(&o152) { o152 } else { rt::k(K + 13 /*  */).clone() } })?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_opening = self::_the_first_sentence(&[v_text.clone()])?;
    if !rt::truthy(&rt::method(&rt::method(&v_opening, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_the_echo_question(&[v_opening.clone(), v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::strip(&rt::slice(&rt::strip(&v_text)?, &V::int(rt::len(&v_opening)?), &V::None, &V::None)?)?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&self::is_a_punt(&[self::first_sentence(&[v_rest.clone()])?])?) || rt::truthy(&rt::method(&rt::g(n::G__NO_WAY_TO_KNOW), "search", &[v_rest.clone()], &[])?))));
}
static SIG_is_a_question_back: rt::Sig = rt::Sig { name: "is_a_question_back", params: &["reply", "line"], positional: 2, vararg: false, kwarg: false };

/// True for "will it break if i leave it", False for "can i send it back if i change my mind".
pub fn _an_outcome_of_their_own_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o153 = v_line.clone(); if rt::truthy(&o153) { o153 } else { rt::k(K + 13 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_HYPOTHETICAL), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OUTCOME_ASK), "search", &[v_said.clone()], &[])?))));
}
static SIG__an_outcome_of_their_own_doing: rt::Sig = rt::Sig { name: "_an_outcome_of_their_own_doing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the reply's opening names a thing the line named, by stem and from three letters.
///
/// `_names` wants four letters, which is right for the sides of a pick ("a fiesta or a focus")
/// and too long for the everyday nouns a verdict is said about: tea, egg, sun, ice, cat.
pub fn _names_the_lines_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    v_reply = rt::b(B::set, &[self::_words(&[v_opening.clone()])?], &[])?;
    'l155: for x154 in rt::iter(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
        v_word = x154;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G__EMPTY), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
            continue 'l155;
        }
        if (rt::contains(&v_reply, &v_word)? || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::contains(&v_reply, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_lines_thing: rt::Sig = rt::Sig { name: "_names_the_lines_thing", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the reply negates the very thing the line asked about.
///
/// "does tea go stale" / "Tea does not go off, it goes stale" is the answer, said as a fact about
/// the tea rather than as a verdict word. The subject in front of the no has to name the line's
/// own thing, so "not the ticket seller" in a delay-repay answer is not read as a verdict about
/// the train. An order about the line's own verb counts too: "so don't eat it" answers "is it ok
/// to eat raw chicken past its date".
pub fn _says_no_about_the_asked_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_verb = V::Undef;
    v_said = self::_line_text(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::method(&v_opening, "rstrip", &[rt::k(K + 89 /* \"”  */).clone()], &[])?, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l157: for x156 in rt::iter(&rt::method(&rt::g(n::G_SAYS_NO), "finditer", &[v_opening.clone()], &[])?)? {
        v_match = x156;
        if rt::truthy(&self::_names_the_lines_thing(&[rt::method(&v_match, "group", &[rt::k(K + 67 /* subject */).clone()], &[])?, v_said.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    v_asked = rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?;
    'l159: for x158 in rt::iter(&rt::method(&rt::g(n::G_NO_JOB), "finditer", &[v_opening.clone()], &[])?)? {
        v_match = x158;
        v_verb = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if (rt::contains(&v_asked, &v_verb)? || (rt::gt(&V::int(rt::len(&v_verb)?), &V::Int(4))? && rt::contains(&v_asked, &rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_no_about_the_asked_thing: rt::Sig = rt::Sig { name: "_says_no_about_the_asked_thing", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply divides the job between the person and a trade they would need.
pub fn _the_job_is_split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_MUST_BE_A_TRADE), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN), "search", &[v_opening.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "search", &[v_opening.clone()], &[])?))));
}
static SIG__the_job_is_split: rt::Sig = rt::Sig { name: "_the_job_is_split", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _the_same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_text = a[1].clone();
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 90 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 91 /* (?:s|es)?\\b */))?, v_text.clone()], &[])?)));
}
static SIG__the_same_word: rt::Sig = rt::Sig { name: "_the_same_word", params: &["word", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's first clause uses a word of its own that the line also used.
///
/// The words a line and a reply share because both are English say nothing, so they are dropped
/// before the comparison; what is left is the name of the thing that was asked about. The name has
/// to sit in the clause that carries the verdict, because that is what the verdict is said about:
/// "is a peace lily safe for cats" / "Lilies are the worst plant for cats" names its subject,
/// while a word met further along the sentence ("... a year of rent tax free" answering a council
/// tax question) is a coincidence of subject matter, not an answer about it.
pub fn _names_what_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_first_clause = V::Undef;
    v_words = rt::sub(&rt::b(B::set, &[rt::method(&rt::g(n::G__NAMING_WORD), "findall", &[rt::lower(&v_said)?], &[])?], &[])?, &rt::g(n::G_NAMING_STOP))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_first_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 82 /* [,;:] */).clone(), v_opening.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    return Ok(V::Bool({ let mut r160 = false;
    'g160: for x161 in rt::iter(&v_words)? {
    let v_w = x161;
    if rt::truthy(&self::_the_same_word(&[v_w.clone(), rt::lower(&v_first_clause)?])?) { r160 = true; break 'g160; }
    }
r160 }));
}
static SIG__names_what_the_line_named: rt::Sig = rt::Sig { name: "_names_what_the_line_named", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the reply settles the decision for each side of a condition.
///
/// "Fix it if it is a part and a few pounds; bin it if the repair is half the price of new" is
/// the answer to "is it worth fixing": the person's own case falls one way or the other, and the
/// reply has said what to do in both. Read over the whole reply, because the second side is often
/// the second sentence ("Rule of thumb: fix it while the part is a few pounds and you can fit it
/// yourself. Replace it once the repair costs more than about half of a new one").
pub fn _the_rule_names_both_sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_drop = V::Undef;
    if (!rt::truthy(&v_reply) || !rt::truthy(&rt::method(&rt::g(n::G_RULE_CONDITION), "search", &[v_reply.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_drop = { let o162 = rt::method(&rt::g(n::G_RULE_DROP_IT), "search", &[v_reply.clone()], &[])?; if rt::truthy(&o162) { o162 } else { rt::method(&rt::g(n::G_RULE_GO_NEW), "search", &[v_reply.clone()], &[])? } };
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_RULE_KEEP_IT), "search", &[v_reply.clone()], &[])?) && rt::truthy(&v_drop))));
}
static SIG__the_rule_names_both_sides: rt::Sig = rt::Sig { name: "_the_rule_names_both_sides", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the opening closes the chat instead of answering it.
///
/// Only the part after the sign-off phrase is read for a verdict, so "No worries, it's fine." and
/// "Of course you can freeze it" stay the yes they are, while "No rush." and "Fair enough." say
/// nothing about the thing.
pub fn _a_sign_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_SIGN_OFF_LEAD), "match", &[v_opening.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::slice(&v_opening, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 92 /*  \t.,;:!?-— */).clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 93 /* ^(?:but|and|so|though|however|yet|although|still)\\b[\\s,]* */).clone(), rt::k(K + 13 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&self::_a_yesno(&[v_rest.clone(), V::None])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_INSIDE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_ECHO), "match", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_RULE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TEST_IS_THE_VERDICT), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRAILING_VERDICT), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_RULE), "search", &[v_rest.clone()], &[])?))));
}
static SIG__a_sign_off: rt::Sig = rt::Sig { name: "_a_sign_off", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_yesno(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_first_clause = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_found = V::Undef;
    if rt::truthy(&self::is_a_punt(&[v_opening.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON_VERDICT), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_OPEN), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ECHO_VERDICT), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_AFTER_A_CASE), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_RULE), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_job_is_split(&[v_opening.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_VERDICT_ECHO), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_RULE), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_first_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 82 /* [,;:] */).clone(), v_opening.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    if (rt::truthy(&self::_the_verdict_is_inside(&[v_first_clause.clone(), v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_TEST_IS_THE_VERDICT), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRAILING_VERDICT), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_WINNER_NAMED), "search", &[v_first_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HARM_IS_WHAT_IT_IS), "search", &[v_first_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_ON_A_SCALE), "search", &[v_first_clause.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_quality_answers(&[v_first_clause.clone(), v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_rule_of_its_use(&[v_opening.clone(), v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_tail = rt::k(K + 13 /*  */).clone();
    if rt::contains(&v_opening, rt::k(K + 94 /* : */))? {
        v_tail = rt::index(&rt::method(&v_opening, "split", &[rt::k(K + 94 /* : */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
    } else {
        v_found = rt::b(B::re_search, &[rt::k(K + 95 /* ,?\\s+so\\b */).clone(), v_opening.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_tail = rt::slice(&v_opening, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
        }
    }
    v_tail = if rt::truthy(&v_tail) { rt::index(&rt::b(B::re_split, &[rt::k(K + 96 /* [,;] */).clone(), v_tail.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))? } else { rt::k(K + 13 /*  */).clone() };
    return Ok(V::Bool((rt::truthy(&v_tail) && (rt::truthy(&self::_the_tail_says_what_it_is_about(&[v_tail.clone(), v_line.clone()])?) || rt::truthy(&self::_the_quality_answers(&[v_tail.clone(), v_line.clone()])?)))));
}
static SIG__a_yesno: rt::Sig = rt::Sig { name: "_a_yesno", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply answers "is it ok/safe" by giving the rule of use itself.
///
/// A bound that is the answer on its own - a keeping time, a "use it within", a "no more than" -
/// settles the question without naming the thing, because the cards name the class ("a cooked
/// dish") and the person named one of it ("leftover curry").
///
/// The rest of the bounds have to be on the thing the line asked about, so the reply names a word
/// the line named: "keep the cat out of the room" answers the spray line, and "keep the receipt in
/// the tin" as the answer to a washing machine line names nothing of it and is not this.
pub fn _a_rule_of_its_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_BOUND_THAT_IS_THE_ANSWER), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G_A_LIMIT_ON_ITS_USE), "search", &[v_opening.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_said = self::_line_text(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_names(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?, v_said.clone()])?) || rt::truthy(&self::_names(&[v_opening.clone(), v_said.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l163: Vec<V> = Vec::new();
    for x164 in rt::iter(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
    let v_w = x164;
    if !(rt::truthy(&self::_long_enough_a_name(&[v_w.clone(), V::Int(4)])?) && !rt::contains(&rt::g(n::G__EMPTY), &v_w)?) { continue; }
    l163.push(v_w.clone());
    }
l163 }))));
}
static SIG__a_rule_of_its_use: rt::Sig = rt::Sig { name: "_a_rule_of_its_use", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says what the line's own thing usually is: "is that conjunctivitis".
///
/// "A red, watery, gunky eye is usually conjunctivitis or an allergy", "Banging or rumbling when
/// the heating starts is usually air or a pump set too fast" answer the line by naming the thing
/// it asked about as what the case usually is. The subject is described rather than named, so the
/// verdict-word tests find nothing in it, and the reply is a real answer rather than a method.
///
/// The line's own word has to appear after the "is usually", or the sentence is about something
/// else: "A cat is usually asleep by then" is not an answer to "is that a good sign".
pub fn _the_thing_is_named_as_what_it_usually_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    v_said = self::_line_text(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_USUALLY_IS), "search", &[v_opening.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_opening, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    'l166: for x165 in rt::iter(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 97 /* [a-z][a-z']* */).clone(), v_said.clone()], &[])?], &[])?)? {
        v_word = x165;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G__EMPTY), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
            continue 'l166;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 98 /* \\b%s */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_rest.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_thing_is_named_as_what_it_usually_is: rt::Sig = rt::Sig { name: "_the_thing_is_named_as_what_it_usually_is", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the first sentence denies the line's own words: "Vinegar does not go off".
///
/// The reply has to do both things - carry a denial, and name something the line named - or it
/// is not an answer to this line. "It isn't cooked until the skewer comes out clean" denies
/// nothing of "are my scones done", so the test-reading is what settles that one.
pub fn _an_echoed_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    v_said = self::_line_text(&[v_line.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_NEGATED_AUX), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 97 /* [a-z][a-z']* */).clone(), v_said.clone()], &[])?], &[])?;
    v_named = V::set({ let mut t167 = rt::Set::default();
    for x168 in rt::iter(&v_words)? {
    let v_w = x168;
    if !(rt::ge(&V::int(rt::len(&v_w)?), &V::Int(4))? && !rt::contains(&rt::g(n::G__EMPTY), &v_w)?) { continue; }
    let y167 = v_w.clone();
    rt::set_put(&mut t167, y167)?;
    }
t167 });
    return Ok(V::Bool({ let mut r169 = false;
    'g169: for x170 in rt::iter(&v_named)? {
    let v_w = x170;
    if rt::contains(&v_opening, &v_w)? { r169 = true; break 'g169; }
    }
r169 }));
}
static SIG__an_echoed_no: rt::Sig = rt::Sig { name: "_an_echoed_no", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply does the thing the person asked whether to do.
///
/// A yes/no about doing something is often answered by doing it: "Slice it first, then bag it"
/// is the yes to "can i freeze bread", "Strap them in every time" the yes to "do i need to
/// strap my toddler in". This is a yes and never a miss: the reply is only counted when it
/// opens on a job and the line is asking whether, so a reply this cannot read stays the
/// "words cannot tell" it was before.
///
/// Not when the line asks what happens if it does something itself: then the outcome is the
/// answer, and "Wipe it off with a mould spray" is no answer to "will it come back if i just
/// wipe it". That one is a miss the clear-shape test below makes, on the method it names.
///
/// The price of reading any verb and not a list of them: an instruction about something else
/// passes too. "is my butter out of date" / "Rub washing-up liquid into the grease mark", and
/// "did you see the match last night" / "Dip your headlights as soon as another car is in sight"
/// are misses this calls a fit (rugged-tuna's find in review). Both narrowings I measured cost
/// more good replies than they save: requiring the reply to name a word from the line turns 7
/// fits into faults ("should he dye it" / "Colour the new growth every four to six weeks"), and
/// requiring `PERMISSION` in the line turns 5 ("is it rude to leave a group chat" / "Mute it
/// first", "am i getting enough water each day" / "Fill a bottle in the morning"). At 612 shaped
/// turns the wide reading takes misses from 150 to 134 and the narrow ones to 137 and 139, so it
/// is kept, and the error left is the one that hides a miss rather than the one that invents one.
pub fn _the_job_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    if (!rt::truthy(&v_line) || rt::truthy(&self::_an_outcome_of_their_own_doing(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JOB), "match", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_imperative(&[v_opening.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_the_job_named(&[v_opening.clone(), self::_line_text(&[v_line.clone()])?])?);
}
static SIG__the_job_answers: rt::Sig = rt::Sig { name: "_the_job_answers", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// A head without the asterisks or quotes that set it off: "*Note*" and "Note" are one label.
pub fn _undecorated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    return Ok(rt::strip(&rt::method(&rt::strip(&v_head)?, "strip", &[rt::k(K + 99 /* *_\"“”' */).clone()], &[])?)?);
}
static SIG__undecorated: rt::Sig = rt::Sig { name: "_undecorated", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// True when the words after a lead's colon are a list of things to pick from.
pub fn _listed_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_label_lead = a[0].clone();
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 100 /* \\bor\\b */).clone(), v_label_lead.clone(), V::Int(2)], &[])?) || rt::contains(&v_label_lead, rt::k(K + 101 /* ; */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 102 /* ,\\s+\\S */).clone(), v_label_lead.clone()], &[])?)?), &V::Int(2))?));
}
static SIG__listed_after: rt::Sig = rt::Sig { name: "_listed_after", params: &["label_lead"], positional: 1, vararg: false, kwarg: false };

/// How many things the opening marks out as things: a title in asterisks or in quotes. The
/// reply is pointing at named things rather than describing a method.
pub fn _marked_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(rt::add(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 103 /* \\*[^*\\n]{2,60}\\* */).clone(), v_opening.clone()], &[])?)?), &V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 104 /* \\u201c[^\\u201d\\n]{2,60}\\u201d|\\B\\\"[^\\\"\\n]{2,60}\\\" */).clone(), v_opening.clone()], &[])?)?))?);
}
static SIG__marked_things: rt::Sig = rt::Sig { name: "_marked_things", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_head = V::Undef;
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_PREFERS), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PICKS_BY_COMPARISON), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WOULD), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_lead = rt::method(&rt::g(n::G_LABEL), "match", &[v_opening.clone()], &[])?;
    if (rt::truthy(&v_lead) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_LABEL), "search", &[rt::method(&v_lead, "group", &[V::Int(1)], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SET_LABEL), "match", &[rt::strip(&rt::method(&v_lead, "group", &[V::Int(1)], &[])?)?], &[])?) && rt::truthy(&self::_listed_after(&[rt::method(&v_lead, "group", &[V::Int(2)], &[])?])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 105).clone(), v_opening.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NAMES_IN_EMPHASIS), "match", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G_QUOTED_NAME), "findall", &[v_opening.clone()], &[])?)?), &V::Int(2))? && rt::truthy(&rt::method(&rt::g(n::G_PICK_BY_CASE), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::is_a_punt(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_OPEN), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_head = rt::method(&rt::g(n::G_NAMED_HEAD), "match", &[v_opening.clone()], &[])?;
    if rt::truthy(&v_head) {
        v_named = self::_undecorated(&[rt::strip(&rt::method(&v_head, "group", &[V::Int(1)], &[])?)?])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_ECHO_HEAD), "match", &[v_named.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BACK_HEAD), "match", &[v_named.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STATES_HEAD), "search", &[v_named.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FRAME_HEAD), "match", &[v_named.clone()], &[])?) || (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 83 /* \\d */).clone(), v_named.clone()], &[])?) && (rt::truthy(&self::_a_time(&[v_named.clone()])?) || rt::truthy(&self::_an_amount(&[v_named.clone()])?)))) {
            return Ok(V::Bool(false));
        }
    }
    if (rt::truthy(&v_head) && !rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[self::_undecorated(&[rt::method(&v_head, "group", &[V::Int(1)], &[])?])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_HEAD), "match", &[self::_undecorated(&[rt::method(&v_head, "group", &[V::Int(1)], &[])?])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SET_LABEL), "match", &[rt::strip(&self::_undecorated(&[rt::method(&v_head, "group", &[V::Int(1)], &[])?])?)?], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_words = rt::split(&rt::method(&v_opening, "rstrip", &[rt::k(K + 106 /* .! */).clone()], &[])?)?;
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words)?), &V::Int(6))? && rt::truthy(&rt::method(&rt::g(n::G_BALD), "match", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BALD_VERB), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REASON_OPENS), "match", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_VERB_THEN_THE_THING), "match", &[v_opening.clone()], &[])?) && !rt::truthy(&self::_a_clear_time(&[v_opening.clone()])?) && !rt::truthy(&self::_a_figure_that_counts(&[v_opening.clone()])?))));
}
static SIG__a_pick: rt::Sig = rt::Sig { name: "_a_pick", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when this text asks the person something rather than telling them a step.
///
/// The nod words are read at its head. A question mark counts only in the sentence the text opens
/// on, because a method often ends on a question about the person and that does not take the
/// method back: "Pick one thing you can finish inside it. Are you on your own?" told them how, and
/// "Give it ten minutes. How does it look then?" is a step with a check after it.
///
/// A bare `?` used to be the first alternative of `WANTS_INFO`, and that pattern is only ever
/// read with `re.match`, which looks at the start of the text and nowhere else: the alternative
/// could only fire on a text beginning with "?", so every reply that ended "...how long is the
/// run?" was read as an instruction because the "?" was never looked for. Searching the whole
/// text fixes that and goes too far the other way - "Who's in charge?" then cancelled the method
/// in front of it - so the mark is read inside the sentence the clause opens on.
pub fn _asks_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o171 = v_said.clone(); if rt::truthy(&o171) { o171 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WANTS_INFO), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::index(&rt::b(B::re_split, &[rt::k(K + 107 /* (?<=[.?!])\\s */).clone(), v_said.clone(), V::Int(1)], &[])?, &V::Int(0))?, rt::k(K + 1 /* ? */))?));
}
static SIG__asks_the_person: rt::Sig = rt::Sig { name: "_asks_the_person", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence tells the person to do something that is not fetching things.
pub fn _an_instruction_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    return Ok(V::Bool((rt::truthy(&self::_imperative(&[v_sentence.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_THINGS_VERB), "match", &[{ let o173 = v_sentence.clone(); if rt::truthy(&o173) { o173 } else { rt::k(K + 13 /*  */).clone() } }], &[])?))));
}
static SIG__an_instruction_2: rt::Sig = rt::Sig { name: "_an_instruction", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when `sentence` is shaped like an instruction: a verb and the thing it acts on.
pub fn _imperative(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_m = V::Undef;
    let mut v_word = V::Undef;
    v_m = rt::method(&rt::g(n::G_IMPERATIVE), "match", &[{ let o174 = v_sentence.clone(); if rt::truthy(&o174) { o174 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_m) {
        return Ok(V::Bool(false));
    }
    v_word = rt::method(&rt::lower(&rt::method(&v_m, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 7 /* ' */).clone()], &[])?;
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_NOT_A_VERB), &v_word)? && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 108 /* ing */).clone()], &[])?))));
}
static SIG__imperative: rt::Sig = rt::Sig { name: "_imperative", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when `sentence` is an instruction and not a statement that opens on a verb.
///
/// "Look, it happens" is an aside however the verb list reads it, so an opening that is only the
/// verb and then punctuation is not one, and a finite verb within the first few words is the
/// sentence's own subject rather than something to act on.
pub fn _opens_on_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_m = V::Undef;
    let mut v_first = V::Undef;
    let mut v_words = V::Undef;
    v_m = rt::method(&rt::g(n::G_JOB), "match", &[{ let o175 = v_sentence.clone(); if rt::truthy(&o175) { o175 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_m) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 82 /* [,;:] */).clone(), rt::slice(&{ let o176 = v_sentence.clone(); if rt::truthy(&o176) { o176 } else { rt::k(K + 13 /*  */).clone() } }, &rt::method(&v_m, "end", &[], &[])?, &V::None, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?;
    v_words = rt::slice(&rt::b(B::re_findall, &[rt::k(K + 109 /* [A-Za-z']+ */).clone(), v_first.clone()], &[])?, &V::None, &V::Int(3), &V::None)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r177 = false;
    'g177: for x178 in rt::iter(&v_words)? {
    let v_word = x178;
    if rt::contains(&rt::g(n::G_SAYS_WHAT_IT_DOES), &rt::lower(&v_word)?)? { r177 = true; break 'g177; }
    }
r177 }));
}
static SIG__opens_on_a_job: rt::Sig = rt::Sig { name: "_opens_on_a_job", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The word without the ending that would keep it from matching its other form.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_end = V::Undef;
    'l180: for x179 in rt::iter(rt::k(K + 110))? {
        v_end = x179;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_end.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_end)?))?, &V::Int(4))?) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_end)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words in `text` that name a thing, as stems, with a title left out.
///
/// "Frozen" in "Idina Menzel is the voice of Elsa in Frozen" is the film, not the frozen food
/// the line asked about, so a capital in the middle of a reply is a name rather than a subject.
pub fn _subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::str(&{ let o181 = v_text.clone(); if rt::truthy(&o181) { o181 } else { rt::k(K + 13 /*  */).clone() } });
    v_words = rt::b(B::set, &[], &[])?;
    'l183: for x182 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 109 /* [A-Za-z']+ */).clone(), v_said.clone()], &[])?)? {
        v_match = x182;
        v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
        v_low = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 7 /* ' */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(4))? || rt::contains(&rt::g(n::G__NOT_THE_SUBJECT), &v_low)?) {
            continue 'l183;
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&rt::method(&v_match, "start", &[], &[])?) && !rt::contains(rt::k(K + 88 /* .!? */), &rt::index(&v_said, &rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(1))?)?)?) {
            continue 'l183;
        }
        let _ = rt::method(&v_words, "add", &[self::_stem(&[v_low.clone()])?], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__subject_words: rt::Sig = rt::Sig { name: "_subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply speaks about the thing the line named.
///
/// Not a claim that the reply answers the line: it is the reason the shape of the reply cannot
/// be read against the shape the line asked for, because a yes or a no in words is a statement
/// about the thing, and the statement is the one shape that has no cue list.
pub fn _the_same_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&self::_subject_words(&[v_line.clone()])?, &self::_subject_words(&[v_opening.clone()])?)?));
}
static SIG__the_same_subject: rt::Sig = rt::Sig { name: "_the_same_subject", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

pub fn _steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_part = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_DOES_NOT), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEANS_OF), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEANS_NAMED), "match", &[v_opening.clone()], &[])?) || rt::truthy(&self::_opens_on_a_job(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CALCULATION), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    'l185: for x184 in rt::iter(&rt::slice(&rt::b(B::re_split, &[rt::k(K + 3 /* [:;] */).clone(), v_opening.clone()], &[])?, &V::Int(1), &V::None, &V::None)?)? {
        v_part = x184;
        v_part = rt::strip(&v_part)?;
        if (rt::truthy(&v_part) && (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES), "search", &[v_part.clone()], &[])?) || rt::truthy(&self::_imperative(&[v_part.clone()])?))) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::truthy(&v_after) && !rt::truthy(&self::_asks_the_person(&[v_after.clone()])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_after.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES), "search", &[v_after.clone()], &[])?) || rt::truthy(&self::_imperative(&[v_after.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__steps: rt::Sig = rt::Sig { name: "_steps", params: &["opening", "after"], positional: 2, vararg: false, kwarg: false };

/// True when some clause of `text` after the first starts on a method's verb.
///
/// A clause that asks the person for the information is not one of them: "Tell me what's going
/// on", "Say which one you are on" is the person's next move, not a step of the answer.
pub fn _instruction_after_a_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_m = V::Undef;
    'l187: for x186 in rt::iter(&rt::method(&rt::g(n::G_INSTRUCTS_CLAUSE), "finditer", &[v_text.clone()], &[])?)? {
        v_m = x186;
        if rt::truthy(&self::_asks_the_person(&[rt::slice(&v_text, &rt::method(&v_m, "start", &[rt::k(K + 111 /* verb */).clone()], &[])?, &V::None, &V::None)?])?) {
            continue 'l187;
        }
        if (rt::eq(&rt::method(&v_m, "start", &[], &[])?, &V::Int(0)) && !rt::truthy(&self::_opens_on_a_job(&[v_text.clone()])?)) {
            continue 'l187;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__instruction_after_a_clause: rt::Sig = rt::Sig { name: "_instruction_after_a_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply gives a method, read over the whole reply and not only its opening.
///
/// Every other shape is the first sentence, because STYLE.md asks for the answer there and a
/// figure three paragraphs down is not the reply the person got. A method is the exception: the
/// answer to a how question *is* the sequence, so "A dripping tap is nearly always a worn washer:
/// turn the water off at the isolating valve" and "Most veg keeps about a week: keep it in the
/// fridge drawer" are a method told over two sentences, and the instruction often starts a later
/// clause ("Lower eggs into already boiling water: 6 minutes for a runny yolk"). Reading only the
/// opening called 114 of 294 good step replies a miss on the deck. A list of dishes with their
/// times ("Quick: tuna pasta in 15, a frittata in 20") is a few ideas, not a method, and is left
/// to `_options`.
pub fn _steps_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o188 = v_reply.clone(); if rt::truthy(&o188) { o188 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::call(&rt::g(n::G__steps), &[self::first_sentence(&[v_text.clone()])?, self::second_sentence(&[v_text.clone()])?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_instruction_after_a_clause(&[v_text.clone()])?);
}
static SIG__steps_in: rt::Sig = rt::Sig { name: "_steps_in", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// One side of a pair set against the other, in the reply's own words.
pub fn _a_comparison(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CONTRAST), "search", &[v_opening.clone()], &[])?)));
}
static SIG__a_comparison: rt::Sig = rt::Sig { name: "_a_comparison", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when a colon in the sentence opens a list of two or more things.
pub fn _a_list_of_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    v_found = rt::method(&rt::g(n::G__LIST_OF_THINGS), "search", &[{ let o189 = v_opening.clone(); if rt::truthy(&o189) { o189 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_after = rt::index(&rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "split", &[rt::k(K + 94 /* : */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
    return Ok({ let o191 = V::Bool(rt::ge(&rt::method(&v_after, "count", &[rt::k(K + 77 /* , */).clone()], &[])?, &V::Int(2))?); if rt::truthy(&o191) { o191 } else { { let o190 = V::Bool(rt::ge(&rt::method(&v_after, "count", &[rt::k(K + 77 /* , */).clone()], &[])?, &V::Int(1))?); if !rt::truthy(&o190) { o190 } else { rt::b(B::re_search, &[rt::k(K + 112 /* \\band\\b */).clone(), v_after.clone(), V::Int(2)], &[])? } } } });
}
static SIG__a_list_of_things: rt::Sig = rt::Sig { name: "_a_list_of_things", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _options(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 113 /* \\b(?:1\\.|1\\)|first option|option one|one idea)\\b */).clone(), v_opening.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 100 /* \\bor\\b */).clone(), v_opening.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&v_opening, rt::k(K + 101 /* ; */))? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEXT_IDEA), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FOR_A_LIST), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FOR_A_TIME), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SEQUENCES), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIST_AFTER_COLON), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SEQUENCES), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIST_AFTER_COLON), "search", &[v_opening.clone()], &[])?) && rt::truthy(&self::_three_things_after_the_colon(&[v_opening.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_two_things_to_do(&[v_opening.clone()])?);
}
static SIG__options: rt::Sig = rt::Sig { name: "_options", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _two_things_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    v_head = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 114 /* \\.\\s */).clone(), v_opening.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?, "rstrip", &[rt::k(K + 115 /* . */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_SEQUENCES), "search", &[v_head.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = V::Int(0);
    'l193: for x192 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 116 /* ,?\\s+and\\s+ */).clone(), v_head.clone()], &[])?)? {
        v_part = x192;
        v_part = rt::strip(&v_part)?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(2))? || !(rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLAN_VERB), "match", &[v_part.clone()], &[])?))) {
            break 'l193;
        }
        let z194 = V::Int(1);
        rt::iadd(&mut v_found, &z194)?;
    }
    return Ok(V::Bool(rt::ge(&v_found, &V::Int(2))?));
}
static SIG__two_things_to_do: rt::Sig = rt::Sig { name: "_two_things_to_do", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the first colon is three or more things, not one plan's steps.
///
/// The "first" that a wake-up-time list opens with is the reply picking out the one thing that
/// matters, and it is before the colon, so a sequence word after the colon is the only one that
/// makes what follows a plan: "One evening: a film, a walk and a call, then tea" is one evening.
pub fn _three_things_after_the_colon(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_after = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 94 /* : */).clone(), v_opening.clone()], &[("maxsplit", V::Int(1))])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_after = rt::strip(&rt::index(&v_parts, &V::Int(1))?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_after.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SEQUENCES), "search", &[rt::index(&v_parts, &V::Int(1))?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 102 /* ,\\s+\\S */).clone(), rt::index(&v_parts, &V::Int(1))?], &[])?)?), &V::Int(2))?));
}
static SIG__three_things_after_the_colon: rt::Sig = rt::Sig { name: "_three_things_after_the_colon", params: &["opening"], positional: 1, vararg: false, kwarg: false };

pub fn _a_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PURPOSE), "search", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PURPOSE_TO), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MERIT), "search", &[v_opening.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_UNSETTLED), "search", &[v_opening.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_EVIDENCE_SAYS), "search", &[v_opening.clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_INSTRUCTS), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES_NOT), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SENDS_THEM_ON), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CAUSE_WHEN), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (!rt::is_none(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_WANTS_THE_CAUSE), "search", &[v_opening.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WANTS_OF_THE_PERSON), "match", &[v_opening.clone()], &[])?) && rt::truthy(&self::_names(&[v_opening.clone(), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_COUNT_OF_THINGS), "search", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o196 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CAUSE_IS), "search", &[v_opening.clone()], &[])?)); if !rt::truthy(&o196) { o196 } else { { let o195 = V::Bool(rt::is_none(&v_line)); if rt::truthy(&o195) { o195 } else { self::_names_the_subject(&[v_opening.clone(), v_line.clone()])? } } } });
}
static SIG__a_reason: rt::Sig = rt::Sig { name: "_a_reason", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// True when what comes before the colon states the cause, so a method after it is the fix.
pub fn _head_explains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::method(&v_opening, "split", &[rt::k(K + 94 /* : */).clone(), V::Int(1)], &[])?;
    if rt::lt(&V::int(rt::len(&v_head)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SENDS_THEM_ON), "search", &[rt::index(&v_head, &V::Int(0))?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_EXPLAINS), "search", &[rt::index(&v_head, &V::Int(0))?], &[])?) && !rt::truthy(&self::_imperative(&[rt::index(&v_head, &V::Int(0))?])?))));
}
static SIG__head_explains: rt::Sig = rt::Sig { name: "_head_explains", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// `_a_meaning`, and a meaning said in a verb no list has: see `_a_statement_answers_it`.
pub fn _a_meaning_or_a_statement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_NOTHING_ABOUT_IT), "match", &[{ let o197 = v_opening.clone(); if rt::truthy(&o197) { o197 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_meaning(&[v_opening.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_statement_answers_it(&[v_opening.clone()])?);
}
static SIG__a_meaning_or_a_statement: rt::Sig = rt::Sig { name: "_a_meaning_or_a_statement", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when a meaning ask is answered by a plain statement about something.
///
/// The three other things a first sentence can be are taken out: a job for the person ("Start with
/// the router your provider gave you", "Learn to change a tyre"), a question put back ("?"), and a
/// shrug ("Nothing from me so far", "That's beyond what I know"). What is left is a sentence saying
/// something, and a sentence too short to say anything ("Fine.", "Yes, about right") is left alone.
///
/// A figure on its own is how much, not what a thing is: "how does it work" / "It takes about 50
/// to 100ml per kilo a day" is a dose and it is the whole sentence. What joins a thing to a figure
/// and makes a statement about the thing is the copula - "A normal resting heart rate for an adult
/// is 60 to 100 beats a minute" - or the rest of a sentence around the figure: "The Inca empire ran
/// along the Andes from about 1438 to 1533". So a short sentence whose only content is a figure
/// needs the copula to count.
pub fn _a_statement_answers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_opening) || rt::truthy(&rt::method(&rt::method(&v_opening, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::is_a_punt(&[v_opening.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_NOTHING_TO_GO_ON), "match", &[v_opening.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAYS_NOTHING_ABOUT_IT), "match", &[v_opening.clone()], &[])?) || rt::truthy(&self::_an_opening_job(&[v_opening.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_an_origin(&[v_opening.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 117 /* [A-Za-z0-9'\\u2019-]+ */).clone(), v_opening.clone()], &[])?;
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(10))? && rt::truthy(&self::_a_figure(&[v_opening.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_COPULA), "search", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&v_words)?), &V::Int(5))?));
}
static SIG__a_statement_answers_it: rt::Sig = rt::Sig { name: "_a_statement_answers_it", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence opens on a job for the person to do.
pub fn _an_opening_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::method(&rt::g(n::G_AN_ORDINAL_OPENING), "sub", &[rt::k(K + 13 /*  */).clone(), { let o198 = v_opening.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if (!rt::eq(&v_rest, &{ let o199 = v_opening.clone(); if rt::truthy(&o199) { o199 } else { rt::k(K + 13 /*  */).clone() } }) && rt::truthy(&rt::call(&rt::g(n::G__an_instruction), &[v_rest.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_match = rt::method(&rt::g(n::G_A_JOB_LANDS), "match", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_word = rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 7 /* ' */).clone()], &[])?;
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_NOT_A_VERB), &v_word)? && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 108 /* ing */).clone()], &[])?))));
}
static SIG__an_opening_job: rt::Sig = rt::Sig { name: "_an_opening_job", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// `gives` under the name the lane plan used, for callers that read it that way.
pub fn fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_line = a[2].clone();
    return Ok(rt::call(&rt::g(n::G_gives), &[v_reply.clone(), v_want.clone(), v_line.clone()], &[])?);
}
static SIG_fits: rt::Sig = rt::Sig { name: "fits", params: &["reply", "want", "line"], positional: 3, vararg: false, kwarg: false };

/// The line as plain text: lower case, one space, curly apostrophes straightened.
///
/// Takes the words or the `understood` dict, so a caller may pass either. A dict read with
/// `str()` is every field name and its value, and the words of that read - "short", "lines",
/// "false" - are what a `_names_what_the_line_named` gate would match: the line's own words are
/// all a reply should be measured against.
///
/// The field is the line as the person typed it, in the plain reading: the field `plain` keeps
/// the figures and drops the punctuation, and `norm_text` does the opposite, turning "i got a 5
/// in my maths mock" into "a five ... | ...", so a reply that says "A 5 is a strong pass" shares
/// no word with its own line and the "names what the line named" gate reads the answer as a
/// miss. The words a reply is measured against are the words on the screen.
pub fn _line_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_field = V::Undef;
    let mut v_value = V::Undef;
    if rt::isa(&v_line, &[B::dict]) {
        let mut else201 = true;
        'l201: for x200 in rt::iter(&rt::g(n::G_LINE_TEXT_FIELDS))? {
            v_field = x200;
            v_value = rt::get(&v_line, &v_field)?;
            if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
                v_line = v_value.clone();
                else201 = false;
                break 'l201;
            }
        }
        if else201 {
            v_line = rt::k(K + 13 /*  */).clone();
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o202 = v_line.clone(); if rt::truthy(&o202) { o202 } else { rt::k(K + 13 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__line_text: rt::Sig = rt::Sig { name: "_line_text", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 118 /* [a-z']+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o203 = v_text.clone(); if rt::truthy(&o203) { o203 } else { rt::k(K + 13 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a definition ask is about, as the words the reply would open on: "student loan"
/// for "what is a student loan and do i pay it back".
pub fn _the_thing_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_THE_THING_ASKED), "match", &[{ let o204 = v_said.clone(); if rt::truthy(&o204) { o204 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    v_words = V::list(vec![]);
    'l206: for x205 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 119 /* [a-z0-9']+ */).clone(), rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?], &[])?)? {
        v_word = x205;
        if (rt::contains(&rt::g(n::G__ENDS_THE_THING), &v_word)? || rt::contains(&rt::g(n::G__EMPTY), &v_word)?) {
            break 'l206;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(3)) {
            break 'l206;
        }
    }
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G__NOT_A_THING), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    if rt::lt(&rt::b(B::max, &[rt::generator({ let mut l207: Vec<V> = Vec::new();
    for x208 in rt::iter(&v_words)? {
    let v_w = x208;
    l207.push(V::int(rt::len(&v_w)?));
    }
l207 })], &[])?, &V::Int(2))? {
        return Ok(rt::k(K + 13 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_thing_asked: rt::Sig = rt::Sig { name: "_the_thing_asked", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the reply opens on the verb for using the thing asked about and gives its job.
pub fn _uses_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_at = V::Undef;
    if (!rt::truthy(&v_thing) || !rt::truthy(&rt::method(&rt::g(n::G__PUTS_THE_THING_TO_USE), "match", &[v_opening.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&v_opening)?;
    v_at = rt::method(&v_low, "find", &[v_thing.clone()], &[])?;
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 120 /* \\b(?:to|for|so)\\b */).clone(), rt::slice(&v_low, &v_at, &V::None, &V::None)?], &[])?)));
}
static SIG__uses_the_thing: rt::Sig = rt::Sig { name: "_uses_the_thing", params: &["opening", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the reply opens on the thing the line asked about and then says what it is or
/// does: "what is a student loan" / "A student loan pays the tuition fee and the maintenance
/// money while you study". The verb is the reply's own - `MEANS_BY_DOING` knows `give` and
/// `provide`, and this reads the rest - so what matters is that the subject comes first and
/// something is said about it, not the words it is said with.
pub fn _defines_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_head = V::Undef;
    let mut v_rest = V::Undef;
    v_thing = self::_the_thing_asked(&[v_said.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_uses_the_thing(&[v_opening.clone(), v_thing.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_head = rt::lower(&rt::method(&rt::g(n::G__ARTICLE), "sub", &[rt::k(K + 13 /*  */).clone(), rt::strip(&v_opening)?], &[])?)?;
    if (!rt::truthy(&rt::method(&v_head, "startswith", &[rt::add(&v_thing, rt::k(K + 0 /*   */))?], &[])?) && !rt::truthy(&rt::method(&v_head, "startswith", &[rt::add(&v_thing, rt::k(K + 7 /* ' */))?], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::strip(&rt::slice(&v_head, &V::int(rt::len(&v_thing)?), &V::None, &V::None)?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G__JUDGES_THE_THING), "match", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ADVISES_THE_THING), "match", &[v_rest.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&v_thing, rt::k(K + 0 /*   */))? && !(rt::truthy(&rt::method(&rt::g(n::G__SAYS_WHAT_IT_IS), "match", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_DOING), "match", &[v_rest.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(3))?));
}
static SIG__defines_the_thing: rt::Sig = rt::Sig { name: "_defines_the_thing", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// The words of a line or a reply as names, digits and all: `_words` drops "15", "4g" and "b12"
/// with every other figure, and a figure can be one of the two things a line offers.
pub fn _name_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 119 /* [a-z0-9']+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o209 = v_text.clone(); if rt::truthy(&o209) { o209 } else { rt::k(K + 13 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?], &[])?);
}
static SIG__name_words: rt::Sig = rt::Sig { name: "_name_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A token with a digit is a name however short: "4g", "5g", "15", "dmp" and "b12" all name
/// something, where a short word of letters alone is more likely "it", "or" or "my".
pub fn _long_enough_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_least = a[1].clone();
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_word)?), &v_least)? || { let mut r212 = false;
    'g212: for x213 in rt::iter(&v_word)? {
    let v_ch = x213;
    if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r212 = true; break 'g212; }
    }
r212 })));
}
static SIG__long_enough_a_name: rt::Sig = rt::Sig { name: "_long_enough_a_name", params: &["word", "least"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's opening names a thing the line named, by stem: bread / breads,
/// freeze / freezing. A word from the line that is not in `_EMPTY` and is long enough to mean
/// something.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    v_reply = rt::b(B::set, &[self::_words(&[v_opening.clone()])?], &[])?;
    'l215: for x214 in rt::iter(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
        v_word = x214;
        if (!rt::truthy(&self::_long_enough_a_name(&[v_word.clone(), V::Int(4)])?) || rt::contains(&rt::g(n::G__EMPTY), &v_word)?) {
            continue 'l215;
        }
        if (rt::contains(&v_reply, &v_word)? || rt::contains(&v_reply, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)? || rt::contains(&v_reply, &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's cause-is-the-thing sentence is about something the line named.
///
/// The same job as `_names` beside it, read a little wider, because a why-answer names its
/// subject in the reply's own form of the word: "why is my cabbage bitter" is answered "The
/// *bitterness* is the sulphur compounds in the leaves", and "why should i neuter my cat" by "a
/// spayed *cat* is out of the annual litters". `_names` wants a word of four letters or more and
/// matches it by stem, which drops "bitter" against "bitterness" and every three-letter subject
/// - cat, dog, car, gas, job - and the two most ordinary why-answers on the deck read as
/// sentences about nothing.
///
/// A three-letter word has to be the whole word in the reply, not the start of one, so "car"
/// is not read into "care" and "gas" not into "gasket".
pub fn _names_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said_word = V::Undef;
    v_reply = rt::b(B::set, &[self::_words(&[v_opening.clone()])?], &[])?;
    'l217: for x216 in rt::iter(&rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
        v_word = x216;
        if (!rt::truthy(&self::_long_enough_a_name(&[v_word.clone(), V::Int(3)])?) || rt::contains(&rt::g(n::G__EMPTY), &v_word)?) {
            continue 'l217;
        }
        if rt::eq(&V::int(rt::len(&v_word)?), &V::Int(3)) {
            if rt::contains(&v_reply, &v_word)? {
                return Ok(V::Bool(true));
            }
            continue 'l217;
        }
        if (rt::contains(&v_reply, &v_word)? || rt::contains(&v_reply, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)? || rt::contains(&v_reply, &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
        'l219: for x218 in rt::iter(&v_reply)? {
            v_said_word = x218;
            if rt::truthy(&rt::method(&v_said_word, "startswith", &[v_word.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_subject: rt::Sig = rt::Sig { name: "_names_the_subject", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True for a short opening that is the verb a decision in the line named, and nothing else:
/// "should i bin it" / "Bin it." or "does that mean i should bin it" / "Bin it, I'm afraid.".
pub fn _opens_on_the_lines_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    v_words = rt::split(&v_opening)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(V::Bool(false));
    }
    v_first = self::_words(&[v_opening.clone()])?;
    if (!rt::truthy(&v_first) || rt::lt(&V::int(rt::len(&rt::index(&v_first, &V::Int(0))?)?), &V::Int(3))?) {
        return Ok(V::Bool(false));
    }
    v_stem = rt::index(&v_first, &V::Int(0))?;
    'l221: for x220 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 121 /* \\b(?:should|must|need to|have to)\\b\\s+(?:i\\s+)?([a-z]{3,}) */).clone(), v_said.clone(), V::Int(2)], &[])?)? {
        v_match = x220;
        v_verb = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        if (rt::eq(&v_verb, &v_stem) || (rt::truthy(&rt::method(&v_verb, "startswith", &[rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?], &[])?) && rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(3))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__opens_on_the_lines_verb: rt::Sig = rt::Sig { name: "_opens_on_the_lines_verb", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// The words of a side without the filler at either end.
pub fn _trimmed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let p222_0 = V::Int(0);
    let p222_1 = V::int(rt::len(&v_words)?);
    v_start = p222_0;
    v_end = p222_1;
    'l223: loop {
        if !(rt::lt(&v_start, &v_end)? && rt::contains(&rt::g(n::G_SIDE_FILLER), &rt::index(&v_words, &v_start)?)?) { break 'l223; }
        let z224 = V::Int(1);
        rt::iadd(&mut v_start, &z224)?;
    }
    'l225: loop {
        if !(rt::gt(&v_end, &v_start)? && rt::contains(&rt::g(n::G_SIDE_FILLER), &rt::index(&v_words, &rt::sub(&v_end, &V::Int(1))?)?)?) { break 'l225; }
        let z226 = V::Int(1);
        rt::isub(&mut v_end, &z226)?;
    }
    return Ok(rt::slice(&v_words, &v_start, &v_end, &V::None)?);
}
static SIG__trimmed: rt::Sig = rt::Sig { name: "_trimmed", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The two things a line puts up to weigh against each other, or None.
///
/// Three ways people ask it: "is wholemeal better than white" and "does a deep bath use more
/// water than a shower" (a comparative and "than"), "dried beans or tinned, which is the better
/// value" and "which is better, the train or the coach" (an "or"), "dried beans vs tinned".
pub fn _the_pair_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_spent = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o227 = v_text.clone(); if rt::truthy(&o227) { o227 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G_COMPARATIVE_THAN), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_left = self::_trimmed(&[self::_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?])?;
        v_right = self::_trimmed(&[self::_words(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?])?])?;
        v_spent = rt::b(B::set, &[self::_words(&[rt::method(&v_found, "group", &[V::Int(2)], &[])?])?], &[])?;
        'l228: loop {
            if !(rt::truthy(&v_left) && rt::contains(&v_spent, &rt::index(&v_left, &V::Int(-1))?)?) { break 'l228; }
            v_left = rt::slice(&v_left, &V::None, &V::Int(-1), &V::None)?;
        }
        if (!rt::truthy(&v_left) || !rt::truthy(&v_right)) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![rt::slice(&v_left, &V::Int(-2), &V::None, &V::None)?, rt::slice(&v_right, &V::None, &V::Int(2), &V::None)?]));
    }
    v_found = { let o229 = rt::method(&rt::g(n::G_SIDES), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o229) { o229 } else { rt::method(&rt::g(n::G_SIDES_VS), "search", &[v_clean.clone()], &[])? } };
    if rt::truthy(&v_found) {
        return Ok(V::tuple(vec![self::_words(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?, self::_words(&[rt::method(&v_found, "group", &[V::Int(2)], &[])?])?]));
    }
    return Ok(V::None);
}
static SIG__the_pair_up: rt::Sig = rt::Sig { name: "_the_pair_up", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply says one of the side's own words, in any of the forms people say it in.
///
/// A different question from the one below, which asks about one word of a side: this asks about
/// a whole side, and it answers it through that one-word matcher rather than a reading of its own,
/// so "Showering" is the shower here as it is in the comparison arms, "cats" is the cat in "a cat"
/// and "hay fever" is the hayfever the line named. The floor is three letters, because a
/// three-letter name is a name - "is a cat better than a dog" has to be read on "cat" - and every
/// word in `_EMPTY` is still skipped.
pub fn _a_side_said_in_the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_side = a[0].clone();
    let mut v_ordered = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_word = V::Undef;
    'l231: for x230 in rt::iter(&v_side)? {
        v_word = x230;
        if (!rt::truthy(&self::_long_enough_a_name(&[v_word.clone(), V::Int(3)])?) || rt::contains(&rt::g(n::G__EMPTY), &v_word)?) {
            continue 'l231;
        }
        if rt::truthy(&self::_a_side_word_is_named(&[v_word.clone(), v_ordered.clone(), v_words.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_side_said_in_the_reply: rt::Sig = rt::Sig { name: "_a_side_said_in_the_reply", params: &["side", "ordered", "words"], positional: 3, vararg: false, kwarg: false };

/// True when the line weighed two things up and the reply opened on one of them.
///
/// "is a bath better than a shower" / "Showering wins on time and water" is a yes with a reason,
/// and so is "is a plank better than a sit up" / "Both, and they do different jobs". The reply
/// has to name one of the two sides and say one of the things a choice says, so a reply that
/// describes the pair without choosing stays the "words cannot tell" it was.
pub fn _the_side_wins(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_pair = V::Undef;
    let mut v_sides = V::Undef;
    let mut v_ordered = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    v_pair = self::_the_pair_up(&[self::_line_text(&[v_line.clone()])?])?;
    if !rt::truthy(&v_pair) {
        return Ok(V::Bool(false));
    }
    v_sides = V::list({ let mut l232: Vec<V> = Vec::new();
    for x233 in rt::iter(&v_pair)? {
    let v_side = x233;
    if !rt::truthy(&v_side) { continue; }
    l232.push(v_side.clone());
    }
l232 });
    if !rt::truthy(&v_sides) {
        return Ok(V::Bool(false));
    }
    v_ordered = self::_words(&[v_opening.clone()])?;
    v_words = rt::b(B::set, &[v_ordered.clone()], &[])?;
    v_named = V::Bool({ let mut r234 = false;
    'g234: for x235 in rt::iter(&v_sides)? {
    let v_side = x235;
    if rt::truthy(&self::_a_side_said_in_the_reply(&[v_side.clone(), v_ordered.clone(), v_words.clone()])?) { r234 = true; break 'g234; }
    }
r234 });
    if !(rt::truthy(&v_named) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 122 /* ^both\\b */).clone(), v_opening.clone(), V::Int(2)], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SIDE_WINS), "search", &[v_opening.clone()], &[])?)));
}
static SIG__the_side_wins: rt::Sig = rt::Sig { name: "_the_side_wins", params: &["opening", "line"], positional: 2, vararg: false, kwarg: false };

/// A pick of one of two named sides, without the words a pick normally uses: the line says
/// "a fiesta or a focus" and the reply opens on the fiesta. Only the words either side of the
/// "or" are the sides, so the rest of the line is not mistaken for one.
pub fn _names_a_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_sides = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_side_words = V::Undef;
    v_sides = rt::method(&rt::g(n::G_SIDES), "search", &[{ let o236 = v_said.clone(); if rt::truthy(&o236) { o236 } else { rt::k(K + 13 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_sides) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::slice(&self::_name_words(&[v_opening.clone()])?, &V::None, &V::Int(3), &V::None)?;
    v_side_words = V::list({ let mut l237: Vec<V> = Vec::new();
    for x238 in rt::iter(&rt::method(&v_sides, "groups", &[], &[])?)? {
    let v_side = x238;
    if !rt::truthy(&v_side) { continue; }
    for x239 in rt::iter(&self::_name_words(&[v_side.clone()])?)? {
    let v_word = x239;
    l237.push(v_word.clone());
    }
    }
l237 });
    return Ok(self::_a_side_said_in_the_reply(&[v_side_words.clone(), v_reply.clone(), rt::b(B::set, &[v_reply.clone()], &[])?])?);
}
static SIG__names_a_side: rt::Sig = rt::Sig { name: "_names_a_side", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when this one word of a side is said in the reply.
///
/// The same thing is said in the line and in the reply in different shapes, so the match allows
/// for the plural (seat/seats), for a verb the reply gives as its stem ("simmering" in the line,
/// "a simmer" in the reply, and the other way about), and for a compound the reply spaces out
/// ("hayfever" in the line, "hay fever" in the reply). A short name the reply never says, such as
/// "dmp", is matched by its initials instead.
pub fn _a_side_word_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ordered = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_reply_word = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_index = V::Undef;
    'l241: for x240 in rt::iter(&v_words)? {
        v_reply_word = x240;
        if rt::eq(&v_reply_word, &v_word) {
            return Ok(V::Bool(true));
        }
        let w242 = rt::b(B::sorted, &[V::tuple(vec![v_reply_word.clone(), v_word.clone()])], &[("key", V::Builtin(B::len))])?;
        let u242 = rt::unpack(&w242, 2)?;
        v_shorter = u242[0].clone();
        v_longer = u242[1].clone();
        if (rt::gt(&V::int(rt::len(&v_longer)?), &V::Int(4))? && rt::truthy(&rt::method(&v_longer, "startswith", &[v_shorter.clone()], &[])?) && !rt::contains(rt::k(K + 123), &rt::slice(&v_shorter, &V::Int(-1), &V::None, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::ge(&V::int(rt::len(&v_shorter)?), &V::Int(3))? && rt::eq(&rt::method(&v_shorter, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?, &rt::method(&v_longer, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    'l244: for x243 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_ordered)?), &V::Int(1))?], &[])?)? {
        v_index = x243;
        if rt::eq(&rt::add(&rt::index(&v_ordered, &v_index)?, &rt::index(&v_ordered, &rt::add(&v_index, &V::Int(1))?)?)?, &v_word) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(self::_initials_named(&[v_word.clone(), v_ordered.clone()])?);
}
static SIG__a_side_word_is_named: rt::Sig = rt::Sig { name: "_a_side_word_is_named", params: &["word", "ordered", "words"], positional: 3, vararg: false, kwarg: false };

/// A short name spelled out by the reply: "dmp" as "debt management plan", "iva" as "individual
/// voluntary arrangement". An acronym is a name the reply may only ever say in full.
pub fn _initials_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_reply_words = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_spoken = V::Undef;
    if (!{ let c245_0 = V::Int(2); let c245_1 = V::int(rt::len(&v_word)?); rt::le(&c245_0, &c245_1)? && { let c245_2 = V::Int(4); rt::le(&c245_1, &c245_2)? } } || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l247: for x246 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_reply_words)?)], &[])?)? {
        v_start = x246;
        v_pos = V::Int(0);
        'l249: for x248 in rt::iter(&rt::slice(&v_reply_words, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_word)?))?, &V::None)?)? {
            v_spoken = x248;
            if (rt::lt(&v_pos, &V::int(rt::len(&v_word)?))? && rt::eq(&rt::slice(&v_spoken, &V::None, &V::Int(1), &V::None)?, &rt::index(&v_word, &v_pos)?)) {
                let z250 = V::Int(1);
                rt::iadd(&mut v_pos, &z250)?;
            }
        }
        if rt::eq(&v_pos, &V::int(rt::len(&v_word)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__initials_named: rt::Sig = rt::Sig { name: "_initials_named", params: &["word", "reply_words"], positional: 2, vararg: false, kwarg: false };

/// True when both of the two things the line put together are in the reply, False when one of
/// them is missing, None when the missing one is too short to look for.
///
/// The pair is read the way the line words it - "the difference between X and Y", "X vs Y",
/// "compare X and Y", "X apart from Y", "X cheaper than Y" - and a side counts when any of its own
/// words of three letters or more is in the reply, allowing for the plural (ssd/ssds,
/// seater/seats) or for a short name the reply spells out (dmp/debt management plan). The whole
/// reply is read rather than the opening, because a comparison is two-part by nature: "An SSD has
/// no moving parts ... a hard drive is a spinning disc" is both sides, one in each clause.
///
/// A reply that names one of the two and never the other has answered half the question, but a
/// three-letter name is not evidence of anything: "hdd" may be "a hard drive" in the reply, so
/// nothing is claimed against the reply on a short name alone.
pub fn _names_both_sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_sides = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_ordered = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_side = V::Undef;
    let mut v_side_words = V::Undef;
    v_said = rt::method(&rt::lower(&{ let o251 = v_said.clone(); if rt::truthy(&o251) { o251 } else { rt::k(K + 13 /*  */).clone() } })?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?;
    v_sides = V::None;
    'l253: for x252 in rt::iter(&rt::g(n::G_SIDE_PAIRS))? {
        v_pattern = x252;
        v_sides = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_sides) {
            break 'l253;
        }
    }
    v_pairs = if rt::truthy(&v_sides) { V::list(vec![rt::slice(&rt::method(&v_sides, "groups", &[], &[])?, &V::None, &V::Int(2), &V::None)?]) } else { V::list(vec![]) };
    if !rt::truthy(&v_pairs) {
        v_pair = self::_the_pair_up(&[v_said.clone()])?;
        if (rt::truthy(&v_pair) && rt::truthy(&rt::b(B::all, &[v_pair.clone()], &[])?)) {
            v_pairs = V::list(vec![V::list({ let mut l254: Vec<V> = Vec::new();
            for x255 in rt::iter(&v_pair)? {
            let v_side = x255;
            l254.push(rt::method(rt::k(K + 0 /*   */), "join", &[v_side.clone()], &[])?);
            }
l254 })]);
        }
    }
    if !rt::truthy(&v_pairs) {
        return Ok(V::None);
    }
    v_ordered = self::_words(&[v_reply.clone()])?;
    v_words = rt::b(B::set, &[v_ordered.clone()], &[])?;
    let p256_0 = V::Int(0);
    let p256_1 = V::list(vec![]);
    v_named = p256_0;
    v_missing = p256_1;
    'l258: for x257 in rt::iter(&rt::index(&v_pairs, &V::Int(0))?)? {
        v_side = x257;
        v_side_words = V::set({ let mut t259 = rt::Set::default();
        for x260 in rt::iter(&self::_words(&[v_side.clone()])?)? {
        let v_word = x260;
        if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__SIDE_EMPTY), &v_word)?) { continue; }
        let y259 = v_word.clone();
        rt::set_put(&mut t259, y259)?;
        }
t259 });
        if !rt::truthy(&v_side_words) {
            continue 'l258;
        }
        if { let mut r261 = false;
        'g261: for x262 in rt::iter(&v_side_words)? {
        let v_word = x262;
        if rt::truthy(&self::_a_side_word_is_named(&[v_word.clone(), v_ordered.clone(), v_words.clone()])?) { r261 = true; break 'g261; }
        }
r261 } {
            let z263 = V::Int(1);
            rt::iadd(&mut v_named, &z263)?;
        } else {
            let _ = rt::method(&v_missing, "append", &[rt::b(B::min, &[v_side_words.clone()], &[("key", V::Builtin(B::len))])?], &[])?;
        }
    }
    if rt::lt(&rt::add(&v_named, &V::int(rt::len(&v_missing)?))?, &V::Int(2))? {
        return Ok(V::None);
    }
    if rt::ge(&v_named, &V::Int(2))? {
        return Ok(V::Bool(true));
    }
    if { let mut r264 = false;
    'g264: for x265 in rt::iter(&v_missing)? {
    let v_word = x265;
    if rt::le(&V::int(rt::len(&v_word)?), &V::Int(3))? { r264 = true; break 'g264; }
    }
r264 } {
        return Ok(V::None);
    }
    return Ok(V::Bool(false));
}
static SIG__names_both_sides: rt::Sig = rt::Sig { name: "_names_both_sides", params: &["reply", "said"], positional: 2, vararg: false, kwarg: false };

/// The job the line asked leave for, in a reply whose first word is not one of the verbs the
/// cue list knows. Every part is needed: the line asks leave, the reply opens on a job, and the
/// reply names the thing the line named. The verb alone answers a question about something else,
/// and the name alone is a paragraph that happens to mention it.
pub fn _the_job_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_PERMISSION), "search", &[{ let o266 = v_said.clone(); if rt::truthy(&o266) { o266 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_names(&[v_opening.clone(), v_said.clone()])?) {
        return Ok(self::_opens_on_the_lines_verb(&[v_opening.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::call(&rt::g(n::G__steps), &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JOB_ANY), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_opening)?, &V::None, &V::Int(12), &V::None)?], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_opening)?)?), &V::Int(9))? {
        return Ok(V::Bool(false));
    }
    v_first = self::_words(&[v_opening.clone()])?;
    if (!rt::truthy(&v_first) || rt::lt(&V::int(rt::len(&rt::index(&v_first, &V::Int(0))?)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    v_stem = rt::index(&v_first, &V::Int(0))?;
    'l268: for x267 in rt::iter(&self::_words(&[v_said.clone()])?)? {
        v_word = x267;
        if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && (rt::eq(&v_word, &v_stem) || rt::truthy(&rt::method(&v_word, "startswith", &[v_stem.clone()], &[])?) || rt::truthy(&rt::method(&v_stem, "startswith", &[v_word.clone()], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_job_named: rt::Sig = rt::Sig { name: "_the_job_named", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// True when a clause of the reply tells a step in the negative form.
///
/// Read over the whole reply, like the other step shapes: "Mushrooms keep about a week in the
/// fridge in a paper bag, never a plastic one ... Don't wash them until you cook them".
pub fn _a_step_told_as_what_not_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_m = V::Undef;
    let mut v_after = V::Undef;
    'l271: for x269 in rt::iter(&rt::method(&rt::g(n::G_DOES_NOT_ANYWHERE), "finditer", &[{ let o270 = v_text.clone(); if rt::truthy(&o270) { o270 } else { rt::k(K + 13 /*  */).clone() } }], &[])?)? {
        v_m = x269;
        v_after = rt::strip(&rt::method(&v_m, "group", &[rt::k(K + 124 /* after */).clone()], &[])?)?;
        if !rt::truthy(&v_after) {
            continue 'l271;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STEP_BUT_REASSURANCE), "match", &[v_after.clone()], &[])?) {
            continue 'l271;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_step_told_as_what_not_to_do: rt::Sig = rt::Sig { name: "_a_step_told_as_what_not_to_do", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `_steps_in`, and the two methods a verb list cannot see.
///
/// "Sow peas from March to early June, 5cm deep in a wide flat trench" and "Prune the roses in
/// late winter, just as the buds start to swell" have no article after the verb, so `INSTRUCTS`
/// does not know them; "Windows: Settings > Apps > Installed apps, find it in the list and choose
/// Uninstall" opens on a path. All three are methods, and each was a clear miss on a real turn.
pub fn _steps_in_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_sentence = V::Undef;
    if rt::truthy(&rt::call(&rt::g(n::G__STEPS_IN), &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o272 = v_reply.clone(); if rt::truthy(&o272) { o272 } else { rt::k(K + 13 /*  */).clone() } }))?], &[])?;
    if rt::truthy(&self::_a_step_told_as_what_not_to_do(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l274: for x273 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 69 /* (?<=[.!?])\\s+ */).clone(), v_text.clone()], &[])?)? {
        v_sentence = x273;
        if (rt::truthy(&rt::method(&rt::g(n::G_GARDEN), "match", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PATH_THEN_VERB), "search", &[v_sentence.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(self::_words_handed_over(&[v_text.clone()])?);
}
static SIG__steps_in_2: rt::Sig = rt::Sig { name: "_steps_in", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the reply opens by handing the person the words to say, in quotes.
pub fn _words_handed_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SAID_WORDS), "match", &[{ let o275 = v_text.clone(); if rt::truthy(&o275) { o275 } else { rt::k(K + 13 /*  */).clone() } }], &[])?)));
}
static SIG__words_handed_over: rt::Sig = rt::Sig { name: "_words_handed_over", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply says a price for a stretch of time, not a length of time.
pub fn _a_money_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MONEY_RATE), "search", &[v_opening.clone()], &[])?)));
}
static SIG__a_money_rate: rt::Sig = rt::Sig { name: "_a_money_rate", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The reply with its price-per-time phrases taken out, so the time check can be asked again.
pub fn _without_a_money_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_MONEY_RATE), "sub", &[rt::k(K + 0 /*   */).clone(), v_opening.clone()], &[])?);
}
static SIG__without_a_money_rate: rt::Sig = rt::Sig { name: "_without_a_money_rate", params: &["opening"], positional: 1, vararg: false, kwarg: false };

/// The verdict a yes/no about a quantity wants, when the reply sets the figure against it.
pub fn _the_figure_against_the_standard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_said = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_QUANTITY_ASK), "search", &[{ let o276 = v_said.clone(); if rt::truthy(&o276) { o276 } else { rt::k(K + 13 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_AGAINST_THE_STANDARD), "match", &[{ let o277 = v_opening.clone(); if rt::truthy(&o277) { o277 } else { rt::k(K + 13 /*  */).clone() } }], &[])?)));
}
static SIG__the_figure_against_the_standard: rt::Sig = rt::Sig { name: "_the_figure_against_the_standard", params: &["opening", "said"], positional: 2, vararg: false, kwarg: false };

/// The verdict in the sentence after the figure it rests on: see `VERDICT_AFTER_A_FIGURE`.
///
/// The reply answers "is that too far" by doing the sum and then judging it - "About 5 minutes in
/// the car and 20 minutes on a bike, each way. That is a short trip - easy to do every day" - and
/// the figure is the evidence rather than the answer. Only the sentence straight after the
/// opening is read, and only when the opening gave a figure or a measure, so a reply that only
/// measures stays the miss it was.
pub fn _a_figure_then_the_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_two = V::Undef;
    let mut v_second = V::Undef;
    if (!rt::truthy(&v_opening) || !(rt::truthy(&self::_a_time(&[v_opening.clone()])?) || rt::truthy(&self::_an_amount_with_a_unit(&[v_opening.clone()])?))) {
        return Ok(V::Bool(false));
    }
    v_two = self::_opening_two(&[v_reply.clone()])?;
    if !rt::truthy(&rt::method(&v_two, "startswith", &[v_opening.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_second = rt::strip(&rt::slice(&v_two, &V::int(rt::len(&v_opening)?), &V::None, &V::None)?)?;
    return Ok(V::Bool((rt::truthy(&v_second) && (rt::truthy(&rt::method(&rt::g(n::G_VERDICT_AFTER_A_FIGURE), "search", &[v_second.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_VERDICT_BAND), "search", &[v_second.clone()], &[])?)))));
}
static SIG__a_figure_then_the_verdict: rt::Sig = rt::Sig { name: "_a_figure_then_the_verdict", params: &["opening", "reply"], positional: 2, vararg: false, kwarg: false };

/// True when the sentence is shaped like an instruction, whatever verb it uses.
///
/// `_opens_on_a_job` reads the verb against `JOB`, a list, so a method that opens on a verb
/// nobody thought of ("clear", "unplug", "reinstall") was read as a reply about something else.
/// The shape - a verb, then the thing it acts on - is what an instruction is, and `AN_INSTRUCTION`
/// reads it without a list. `WANTS_INFO` keeps out a reply that asks the person for the
/// information ("Tell me what's going on"), and a word that is no verb, or an -ing, is not one.
pub fn _opens_on_a_job_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::str(&{ let o278 = v_sentence.clone(); if rt::truthy(&o278) { o278 } else { rt::k(K + 13 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_AN_INSTRUCTION), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WANTS_INFO), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CONTRACTION_OPENER), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_WELL_WISHING), "match", &[rt::strip(&v_text)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SUBORDINATE_FRAGMENT), "match", &[v_text.clone()], &[])?) && !rt::contains(&v_text, rt::k(K + 77 /* , */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HALF_A_UNIT), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_word = rt::method(&rt::lower(&rt::method(&rt::b(B::re_match, &[rt::k(K + 109 /* [A-Za-z']+ */).clone(), v_text.clone()], &[])?, "group", &[V::Int(0)], &[])?)?, "strip", &[rt::k(K + 7 /* ' */).clone()], &[])?;
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_NOT_A_VERB), &v_word)? && !rt::contains(&rt::g(n::G_NOT_AN_OPENER), &v_word)? && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 108 /* ing */).clone()], &[])?))));
}
static SIG__opens_on_a_job_to_do: rt::Sig = rt::Sig { name: "_opens_on_a_job_to_do", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// `_steps` by its verb list, and then by its shape: see `_opens_on_a_job_to_do`.
pub fn _steps_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_after = a[1].clone();
    return Ok({ let o279 = rt::call(&rt::g(n::G__steps_by_the_verb_list), &[v_opening.clone(), v_after.clone()], &[])?; if rt::truthy(&o279) { o279 } else { self::_opens_on_a_job_to_do(&[v_opening.clone()])? } });
}
static SIG__steps_2: rt::Sig = rt::Sig { name: "_steps", params: &["opening", "after"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TIME, rt::k(K + 125 /* time */).clone());
    rt::gset(n::G_AMOUNT, rt::k(K + 126 /* amount */).clone());
    rt::gset(n::G_PLACE, rt::k(K + 127 /* place */).clone());
    rt::gset(n::G_PERSON, rt::k(K + 10 /* person */).clone());
    rt::gset(n::G_MEANING, rt::k(K + 128 /* meaning */).clone());
    rt::gset(n::G_YESNO, rt::k(K + 61 /* yesno */).clone());
    rt::gset(n::G_PICK, rt::k(K + 129 /* pick */).clone());
    rt::gset(n::G_COMPARE, rt::k(K + 130 /* compare */).clone());
    rt::gset(n::G_STEPS, rt::k(K + 41 /* steps */).clone());
    rt::gset(n::G_OPTIONS, rt::k(K + 131 /* options */).clone());
    rt::gset(n::G_REASON, rt::k(K + 132 /* reason */).clone());
    rt::gset(n::G_OPINION, rt::k(K + 133 /* opinion */).clone());
    rt::gset(n::G_ADVICE, rt::k(K + 134 /* advice */).clone());
    rt::gset(n::G_COMFORT, rt::k(K + 135 /* comfort */).clone());
    rt::gset(n::G_ANSWER, rt::k(K + 136 /* answer */).clone());
    rt::gset(n::G_WANTS, V::tuple(vec![rt::g_checked(n::G_TIME, "TIME")?, rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::g_checked(n::G_PLACE, "PLACE")?, rt::g_checked(n::G_PERSON, "PERSON")?, rt::g_checked(n::G_MEANING, "MEANING")?, rt::g_checked(n::G_YESNO, "YESNO")?, rt::g_checked(n::G_PICK, "PICK")?, rt::g_checked(n::G_COMPARE, "COMPARE")?, rt::g_checked(n::G_STEPS, "STEPS")?, rt::g_checked(n::G_OPTIONS, "OPTIONS")?, rt::g_checked(n::G_REASON, "REASON")?, rt::g_checked(n::G_OPINION, "OPINION")?, rt::g_checked(n::G_ADVICE, "ADVICE")?, rt::g_checked(n::G_COMFORT, "COMFORT")?, rt::g_checked(n::G_ANSWER, "ANSWER")?]));
    rt::gset(n::G_SOFT, rt::b(B::frozenset, &[V::tuple(vec![rt::g_checked(n::G_OPINION, "OPINION")?, rt::g_checked(n::G_ADVICE, "ADVICE")?, rt::g_checked(n::G_COMFORT, "COMFORT")?, rt::g_checked(n::G_ANSWER, "ANSWER")?])], &[])?);
    rt::gset(n::G_ASKED_FOR, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_PICK, "PICK")?, rt::b(B::frozenset, &[rt::k(K + 137).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_MEANING, "MEANING")?, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_PLACE, "PLACE")?, rt::b(B::frozenset, &[rt::k(K + 139).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_PERSON, "PERSON")?, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_REASON, "REASON")?, rt::b(B::frozenset, &[rt::k(K + 141).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_TIME, "TIME")?, rt::b(B::frozenset, &[rt::k(K + 142).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_OPTIONS, "OPTIONS")?, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_STEPS, "STEPS")?, rt::b(B::frozenset, &[rt::k(K + 146).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_PICK, "PICK")?, rt::b(B::frozenset, &[rt::k(K + 62).clone()], &[])?]), V::tuple(vec![rt::g_checked(n::G_YESNO, "YESNO")?, rt::b(B::frozenset, &[rt::k(K + 147).clone()], &[])?])]));
    rt::gset(n::G_A_RULE_THAT_SETTLES_IT, rt::pattern(rt::k(K + 148), &V::Int(2))?);
    rt::gset(n::G_AN_OFFER_NOT_A_TEST, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G_A_STANDING_AFTER_THE_TEST, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G__the_rule_settles_it, rt::def(&SIG__the_rule_settles_it, vec![V::Undef, V::Undef, V::None], self::_the_rule_settles_it));
    rt::gset(n::G_A_FEW_THINGS, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__a_who_a_person_owns, rt::def(&SIG__a_who_a_person_owns, vec![], self::_a_who_a_person_owns));
    rt::gset(n::G_PICK_SIDES, rt::b(B::frozenset, &[rt::k(K + 137).clone()], &[])?);
    rt::gset(n::G_DIFFERENCE, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G_SPECIFIC_ASKS, rt::b(B::frozenset, &[rt::k(K + 153).clone()], &[])?);
    rt::gset(n::G_KINDS_OF, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_NOT_KINDS_OF, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_STEPS_ASK, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_COUNTED_STEPS, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G_MEMBERS_ASK, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_COMPARISON, rt::pattern(rt::k(K + 159), &V::Int(2))?);
    rt::gset(n::G_COMPARED, rt::pattern(rt::k(K + 160), &V::Int(2))?);
    rt::gset(n::G_NOT_A_COMPARISON, rt::pattern(rt::k(K + 161), &V::Int(2))?);
    rt::gset(n::G__SIDE, rt::k(K + 162 /* ([\\w'-]+(?: (?!and\\b|from\\b|than\\b|vs\\b|versus\\b)[\\w'-]+)?) */).clone());
    rt::gset(n::G__THE, rt::k(K + 163 /* (?:a |an |the )? */).clone());
    rt::gset(n::G_SIDE_PAIRS, V::tuple(vec![rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 164 /* \\bbetween  */), &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, rt::k(K + 165 /*  and  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 166 /* \\bcompare[sd]?  */), &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, rt::k(K + 167 /*  (?:and|with|to)  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 168 /*  apart from  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 169 /*  (?:vs\\.?|versus)  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 170 /*  compar(?:e|ed) (?:with|to)  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 171 /*  (?:is |are |was |were )?(?:comparable to)  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 172 /*  (?:is |are |was |were )?(?:different|differs?) (?:from|to)  */))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIDE, "_SIDE")?, rt::k(K + 173))?, &rt::g_checked(n::G__THE, "_THE")?)?, &rt::g_checked(n::G__SIDE, "_SIDE")?)?, &V::Int(2))?]));
    rt::gset(n::G_EXPLICIT_COMPARE, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G__names_a_pair, rt::def(&SIG__names_a_pair, vec![], self::_names_a_pair));
    rt::gset(n::G__asks_about_them, rt::def(&SIG__asks_about_them, vec![], self::_asks_about_them));
    rt::gset(n::G_OPEN_WHO_HELP, rt::pattern(rt::k(K + 175 /* ^\\W*who\\b[^.!?]{0,40}\\bhelp\\b */), &V::Int(2))?);
    rt::gset(n::G_HELP_ME, rt::pattern(rt::k(K + 176), &V::Int(2))?);
    rt::gset(n::G_FIX_ASK, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G_HELP_ASK_ANY, rt::pattern(rt::k(K + 178), &V::Int(2))?);
    rt::gset(n::G_HELP_ASK_NO_TASK, rt::pattern(rt::k(K + 179), &V::Int(2))?);
    rt::gset(n::G_HELP_WORD, rt::pattern(rt::k(K + 180), &V::Int(2))?);
    rt::gset(n::G__a_help_ask_that_names_nothing, rt::def(&SIG__a_help_ask_that_names_nothing, vec![], self::_a_help_ask_that_names_nothing));
    rt::gset(n::G_HOW_I, rt::pattern(rt::k(K + 181 /* \\bhow (?:do|can|could|should|would) i\\b */), &V::Int(2))?);
    rt::gset(n::G_COMPARE_MYSELF, rt::pattern(rt::k(K + 182), &V::Int(2))?);
    rt::gset(n::G_HOW_SOON, rt::pattern(rt::k(K + 183 /* \\bhow (?:soon|early|quickly|long)\\b */), &V::Int(2))?);
    rt::gset(n::G_METHOD_OPENS, rt::pattern(rt::k(K + 184 /* ^how (?:do|does|did) (?:i|we|you)\\b */), &V::Int(2))?);
    rt::gset(n::G_HOW_MEASURE, rt::pattern(rt::k(K + 185), &V::Int(2))?);
    rt::gset(n::G_HOW_MEASURE_HEAD, rt::pattern(rt::k(K + 186), &V::Int(2))?);
    rt::gset(n::G_WHAT_DOES_MEASURE, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G_PRICE_IDIOM, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_COSTS_NOTHING, rt::pattern(rt::k(K + 189), &V::Int(2))?);
    rt::gset(n::G_CONVERSION, rt::pattern(rt::k(K + 190), &V::Int(2))?);
    rt::gset(n::G_CONVERTED_FIGURE, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G_LEADING_JOIN, rt::pattern(rt::k(K + 192 /* ^(?:(?:and|so|but|then|also|ok|okay|right|now|well)\\b[ ,]*)+ */), &V::Int(2))?);
    rt::gset(n::G_WHEN_ASKS, rt::pattern(rt::k(K + 193), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHEN, rt::pattern(rt::k(K + 194), &V::Int(2))?);
    rt::gset(n::G_WHICH_DAY_IS_BEST, rt::pattern(rt::k(K + 195 /* \\b(?:best|better|rather|prefer|do you think|recommend)\\b */), &V::Int(2))?);
    rt::gset(n::G_GOOD_THING, rt::pattern(rt::k(K + 196), &V::Int(2))?);
    rt::gset(n::G_GOOD_WAY, rt::pattern(rt::k(K + 197 /* \\b(?:way|method|approach|routine)\\b */), &V::Int(2))?);
    rt::gset(n::G_GOOD_FIGURE_WORD, rt::pattern(rt::k(K + 198), &V::Int(2))?);
    rt::gset(n::G_WHAT_ARE_TIMES, rt::pattern(rt::k(K + 199), &V::Int(2))?);
    rt::gset(n::G_VERDICT_FRAME, rt::pattern(rt::k(K + 200), &V::Int(2))?);
    rt::gset(n::G_GOOD_FIGURE, rt::pattern(rt::k(K + 201), &V::Int(2))?);
    rt::gset(n::G_JUDGED_MEASURE, rt::pattern(rt::k(K + 202), &V::Int(2))?);
    rt::gset(n::G_ON_THE_CLOCK, rt::pattern(rt::k(K + 203 /* \\b(?:time|times|hour|hours|minute|minutes)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_YES_OR_NO, rt::pattern(rt::k(K + 204), &V::Int(2))?);
    rt::gset(n::G_A_GOOD_TIME, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G_LONG_TIME, rt::pattern(rt::k(K + 206 /* \\blong time (?:no (?:see|speak|hear|talk)\\b|since\\b) */), &V::Int(2))?);
    rt::gset(n::G_HOW_IT_WORKS, rt::pattern(rt::k(K + 207), &V::Int(2))?);
    rt::gset(n::G_WRITTEN_THING, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G_THING_THAT_EXTENDS, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G_HOW_TO_DO, rt::pattern(rt::k(K + 210), &V::Int(2))?);
    rt::gset(n::G_HOW_ARE_YOU, rt::pattern(rt::k(K + 211), &V::Int(2))?);
    rt::gset(n::G_HOW_IT_WENT, rt::pattern(rt::k(K + 212), &V::Int(2))?);
    rt::gset(n::G_HOW_IT_HAPPENED, rt::pattern(rt::k(K + 213), &V::Int(2))?);
    rt::gset(n::G_ASKS_OUT_LOUD, rt::pattern(rt::k(K + 214), &V::Int(2))?);
    rt::gset(n::G_COST_ASK, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G_WHAT_IS_PER, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G_COST_STANDS_IN, rt::b(B::frozenset, &[rt::k(K + 217).clone()], &[])?);
    rt::gset(n::G_A_FIGURE_OF_A_MONEY_VERB, rt::pattern(rt::k(K + 218), &V::Int(2))?);
    rt::gset(n::G_MONEY_VERB_NOT_A_PRICE, rt::pattern(rt::k(K + 219), &V::Int(2))?);
    rt::gset(n::G_SUM_OUT_LOUD, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G_SUM_ASKS, rt::pattern(rt::k(K + 221), &V::Int(2))?);
    rt::gset(n::G_NOT_A_FIGURE, rt::pattern(rt::k(K + 222), &V::Int(2))?);
    rt::gset(n::G_WHAT_ELSE_WITH, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G_WHAT_ELSE_STEPS, rt::pattern(rt::k(K + 224), &V::Int(2))?);
    rt::gset(n::G_PICK_ONE, rt::pattern(rt::k(K + 225), &V::Int(2))?);
    rt::gset(n::G_PAIRING_ASK, rt::pattern(rt::k(K + 226), &V::Int(2))?);
    rt::gset(n::G_PICK_ONE_OF_A_KIND, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G_PRICE_ADJECTIVE, rt::pattern(rt::k(K + 228), &V::Int(2))?);
    rt::gset(n::G_PRICE_ADJECTIVE_KEEPS, rt::pattern(rt::k(K + 229 /* \\b(?:than|or|instead|versus|vs|worth|whether|rather)\\b */), &V::Int(2))?);
    rt::gset(n::G_PRICE_ADJECTIVE_THE_ASK_IS_LATER, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G_PRICE_ADJECTIVE_WHY, rt::b(B::frozenset, &[rt::k(K + 141).clone()], &[])?);
    rt::gset(n::G_WHAT_TO_DO, rt::pattern(rt::k(K + 231), &V::Int(2))?);
    rt::gset(n::G_WHAT_YOU_DO, rt::pattern(rt::k(K + 232), &V::Int(2))?);
    rt::gset(n::G_WHAT_YOU_TAKE, rt::pattern(rt::k(K + 233), &V::Int(2))?);
    rt::gset(n::G_WHAT_I_NEED, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G_NEED_TO_DO, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_WHAT_FIGURE, rt::pattern(rt::k(K + 236), &V::Int(2))?);
    rt::gset(n::G_WHAT_AGE, rt::pattern(rt::k(K + 237 /* \\bwhat age\\b */), &V::Int(2))?);
    rt::gset(n::G_WHAT_THING_FRAGMENT, rt::pattern(rt::k(K + 238), &V::Int(2))?);
    rt::gset(n::G_WHAT_HELPS, rt::pattern(rt::k(K + 239), &V::Int(2))?);
    rt::gset(n::G_WHAT_TO_BAKE, rt::pattern(rt::k(K + 240), &V::Int(2))?);
    rt::gset(n::G_WHAT_TO_OPENS, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G_WHAT_TO_PICK, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G_WHAT_TO_STEPS, rt::pattern(rt::k(K + 243), &V::Int(2))?);
    rt::gset(n::G_WHAT_I_WRITE, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G_WHAT_I_GROW, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G_REPORTED, rt::pattern(rt::k(K + 246), &V::Int(2))?);
    rt::gset(n::G_SUBSTITUTE, rt::pattern(rt::k(K + 247), &V::Int(2))?);
    rt::gset(n::G_A_RECALL_ASK, rt::pattern(rt::k(K + 248), &V::Int(2))?);
    rt::gset(n::G_HAVE_RECALL, rt::pattern(rt::k(K + 249), &V::Int(2))?);
    rt::gset(n::G_NOT_STEPS, rt::pattern(rt::k(K + 250), &V::Int(2))?);
    rt::gset(n::G_OTHER_QUESTION, rt::pattern(rt::k(K + 251), &V::Int(2))?);
    rt::gset(n::G_NEED_TO, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G_NEED_TO_ASKED, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G_MEASURE_LABELS, rt::b(B::frozenset, &[rt::k(K + 254).clone()], &[])?);
    rt::gset(n::G_QUESTION_IN_THE_LINE, rt::pattern(rt::k(K + 255), &V::Int(2))?);
    rt::gset(n::G_WHERE_START, rt::pattern(rt::k(K + 256), &V::Int(2))?);
    rt::gset(n::G_ORIGIN_ASK, rt::pattern(rt::k(K + 257 /* \\bwhere (?:does|do|did) (?:\\w+ ){0,3}(?:come from|grow)\\b */), &V::Int(2))?);
    rt::gset(n::G_MADE_OF, rt::pattern(rt::k(K + 258 /* \\bwhat (?:is|are) (?:\\w+ ){0,3}made (?:of|from|out of)\\b */), &V::Int(2))?);
    rt::gset(n::G_ORIGIN_PERSON, rt::pattern(rt::k(K + 259 /* \\bwhere (?:does|do|did) (?:you|they|we|i|he|she|u)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_ITS_OWN_YES_NO, rt::pattern(rt::k(K + 260), &V::Int(2))?);
    rt::gset(n::G_WHERE_POINT, rt::pattern(rt::k(K + 261 /* \\bwhere(?:'s|s| is| was)\\b[^?]{0,20}\\b(?:the|any) point\\b */), &V::Int(2))?);
    rt::gset(n::G_WHERE_RECALL, rt::pattern(rt::k(K + 262), &V::Int(2))?);
    rt::gset(n::G_WHERE_ALONE, rt::pattern(rt::k(K + 263), &V::Int(2))?);
    rt::gset(n::G__whole, rt::def(&SIG__whole, vec![], self::_whole));
    rt::gset(n::G_HOW_TO_ANSWER, rt::pattern(rt::k(K + 264), &V::Int(2))?);
    rt::gset(n::G_WHO_AND_MEASURE, rt::pattern(rt::k(K + 265 /* \\bwho\\b[^?]{0,40}\\b(?:what|how much|how many)\\b */), &V::Int(2))?);
    rt::gset(n::G_WHO_OF_A_PRONOUN, rt::pattern(rt::k(K + 266 /* \\bwho (?:i|you|we|they|he|she|it) (?:am|are|is|was|were)\\b */), &V::Int(2))?);
    rt::gset(n::G_WHO_OF_A_NOUN, rt::pattern(rt::k(K + 267), &V::Int(2))?);
    rt::gset(n::G_WHO_OPENS, rt::pattern(rt::k(K + 268), &V::Int(2))?);
    rt::gset(n::G_BEST_WAY, rt::pattern(rt::k(K + 269), &V::Int(2))?);
    rt::gset(n::G_GOOD_MEASURE, rt::pattern(rt::k(K + 270), &V::Int(2))?);
    rt::gset(n::G_GOOD_ONE, rt::pattern(rt::k(K + 271 /* \\bwhat(?:'s|s| is) (?:a |an )?good\\b */), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_ONE, rt::pattern(rt::k(K + 272), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_A_FEW, rt::pattern(rt::k(K + 273), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_NOT_A_THING, rt::pattern(rt::k(K + 274), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_AN_IDIOM, rt::pattern(rt::k(K + 275), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_MADE_UP, rt::pattern(rt::k(K + 276), &V::Int(2))?);
    rt::gset(n::G_GIVE_ME_LEAD_IN, rt::b(B::frozenset, &[rt::k(K + 277).clone()], &[])?);
    rt::gset(n::G__the_give_is_to_the_bot, rt::def(&SIG__the_give_is_to_the_bot, vec![], self::_the_give_is_to_the_bot));
    rt::gset(n::G_A_THING_TO_GIVE, rt::pattern(rt::k(K + 278), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_TO_GIVE, rt::k(K + 279).clone());
    rt::gset(n::G_GIVING_FRAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 280 /* \\b(?:for|to)\\s+(?:a|an|the)?\\s* */), &rt::g_checked(n::G_A_PERSON_TO_GIVE, "A_PERSON_TO_GIVE")?)?, rt::k(K + 281))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_GIVING_THING, rt::pattern(rt::k(K + 282), &V::Int(2))?);
    rt::gset(n::G_HOW_COME, rt::pattern(rt::k(K + 283 /* \\bhow come\\b|\\bhow is it that\\b */), &V::Int(2))?);
    rt::gset(n::G_BEST_OF_MANY, rt::pattern(rt::k(K + 284), &V::Int(2))?);
    rt::gset(n::G_A_PRICE_ASK, rt::pattern(rt::k(K + 285), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PRICE_ASK, rt::pattern(rt::k(K + 286 /* \\bworth\\b|\\bcheaper than\\b|\\bmore expensive than\\b|\\bafford */), &V::Int(2))?);
    rt::gset(n::G_WHAT_ARE_MINE, rt::pattern(rt::k(K + 287), &V::Int(2))?);
    rt::gset(n::G_MY_THING_CALLED, rt::pattern(rt::k(K + 288), &V::Int(2))?);
    rt::gset(n::G_RECALL_OF_MINE, rt::pattern(rt::k(K + 289), &V::Int(2))?);
    rt::gset(n::G_ASKS_FOR_MEANING, rt::pattern(rt::k(K + 290), &V::Int(2))?);
    rt::gset(n::G_STEPS_ARE_COUNTED, rt::pattern(rt::k(K + 291), &V::Int(2))?);
    rt::gset(n::G_STEPS_AS_A_DISTANCE, rt::pattern(rt::k(K + 292), &V::Int(2))?);
    rt::gset(n::G_HOW_ASK_FORM, rt::pattern(rt::k(K + 293), &V::Int(2))?);
    rt::gset(n::G_HOW_MANY_TIME, rt::pattern(rt::k(K + 294), &V::Int(2))?);
    rt::gset(n::G_A_SIZE_LONG, rt::pattern(rt::k(K + 295), &V::Int(2))?);
    rt::gset(n::G_A_DURATION_WORD, rt::pattern(rt::k(K + 296), &V::Int(2))?);
    rt::gset(n::G_REASON_ASK, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G_DOING_WRONG, rt::pattern(rt::k(K + 298), &V::Int(2))?);
    rt::gset(n::G_WRONG_ASKED_ABOUT, rt::pattern(rt::k(K + 299 /* \\b(?:mean|means|meaning|meant|called|spell|spelled|word)\\b */), &V::Int(2))?);
    rt::gset(n::G_WRONG_RECALL, rt::pattern(rt::k(K + 300), &V::Int(2))?);
    rt::gset(n::G_POINT_ASK, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G_POINT_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 302))?], &[])?);
    rt::gset(n::G_FOLLOWUP, rt::pattern(rt::k(K + 303), &V::Int(2))?);
    rt::gset(n::G_NEW_ASK, rt::pattern(rt::k(K + 304), &V::Int(2))?);
    rt::gset(n::G_RECALL_SAID, rt::pattern(rt::k(K + 305), &V::Int(2))?);
    rt::gset(n::G_RECALL_NOT, rt::pattern(rt::k(K + 306), &V::Int(2))?);
    rt::gset(n::G_RECALL_TIME, rt::pattern(rt::k(K + 307), &V::Int(2))?);
    rt::gset(n::G_RECALL_AMOUNT, rt::pattern(rt::k(K + 308), &V::Int(2))?);
    rt::gset(n::G_RECALL_PLACE, rt::pattern(rt::k(K + 309 /* ^where\\b */), &V::Int(2))?);
    rt::gset(n::G_RECALL_PERSON, rt::pattern(rt::k(K + 310 /* ^(?:who|what\\s+name|(?:her|his|their|my|our)\\s+name)\\b */), &V::Int(2))?);
    rt::gset(n::G_RECALL_KIND_NOUN, { let mut d280 = rt::Dict::default();
rt::dict_put(&mut d280, rt::k(K + 311 /* budget */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 312 /* rent */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 313 /* hours */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 314 /* shift */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 315 /* salary */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 316 /* wage */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 317 /* target */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 318 /* apr */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 319 /* age */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 320 /* size */).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?)?;
rt::dict_put(&mut d280, rt::k(K + 321 /* name */).clone(), rt::g_checked(n::G_PERSON, "PERSON")?)?;
rt::dict_put(&mut d280, rt::k(K + 322 /* day */).clone(), rt::g_checked(n::G_TIME, "TIME")?)?;
rt::dict_put(&mut d280, rt::k(K + 323 /* date */).clone(), rt::g_checked(n::G_TIME, "TIME")?)?;
rt::dict_put(&mut d280, rt::k(K + 125 /* time */).clone(), rt::g_checked(n::G_TIME, "TIME")?)?;
V::dict(d280) });
    rt::gset(n::G_RECALL_PRONOUN, rt::pattern(rt::k(K + 324 /* ^(?:you|me|us|it|that|then)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_RECALL_KIND_NOUN_ASK, rt::pattern(rt::k(K + 325), &V::Int(2))?);
    rt::gset(n::G__recall_wants, rt::def(&SIG__recall_wants, vec![V::Undef, rt::k(K + 13 /*  */).clone()], self::_recall_wants));
    rt::gset(n::G__recall_kind_in_front, rt::def(&SIG__recall_kind_in_front, vec![], self::_recall_kind_in_front));
    rt::gset(n::G__recall_kind_named, rt::def(&SIG__recall_kind_named, vec![], self::_recall_kind_named));
    rt::gset(n::G_RECALL_SHAPE_BEFORE, rt::pattern(rt::k(K + 326), &V::Int(2))?);
    rt::gset(n::G_RECALL_SHAPE_BEFORE_KIND, V::tuple(vec![V::tuple(vec![rt::k(K + 327).clone(), rt::g_checked(n::G_TIME, "TIME")?]), V::tuple(vec![rt::k(K + 328).clone(), rt::g_checked(n::G_TIME, "TIME")?]), V::tuple(vec![rt::k(K + 329).clone(), rt::g_checked(n::G_AMOUNT, "AMOUNT")?]), V::tuple(vec![rt::k(K + 139).clone(), rt::g_checked(n::G_PLACE, "PLACE")?]), V::tuple(vec![rt::k(K + 330).clone(), rt::g_checked(n::G_PERSON, "PERSON")?])]));
    rt::gset(n::G__recall_kind_behind, rt::def(&SIG__recall_kind_behind, vec![], self::_recall_kind_behind));
    rt::gset(n::G_asks_a_follow_up, rt::def(&SIG_asks_a_follow_up, vec![], self::asks_a_follow_up));
    rt::gset(n::G__ASK_CLAUSE_SPLIT, rt::pattern(rt::k(K + 331 /* \\s*(?:[,;:]|\\band\\b|\\bbut\\b|\\bso\\b|\\bthen\\b)\\s* */), &V::Int(2))?);
    rt::gset(n::G__TRAILING_MEASURE, rt::pattern(rt::k(K + 332 /* \\b(?:how long|how soon|what time)\\s*[.?!]*$ */), &V::Int(2))?);
    rt::gset(n::G__MEASURE_THEN_VERB, rt::pattern(rt::k(K + 333), &V::Int(2))?);
    rt::gset(n::G__TALKING_ABOUT_A_LENGTH, rt::pattern(rt::k(K + 334), &V::Int(2))?);
    rt::gset(n::G__a_fragment_asks_for_a_time, rt::def(&SIG__a_fragment_asks_for_a_time, vec![], self::_a_fragment_asks_for_a_time));
    rt::gset(n::G__ASK_CLAUSE_OPENS, rt::pattern(rt::k(K + 335), &V::Int(2))?);
    rt::gset(n::G__the_ask_clause, rt::def(&SIG__the_ask_clause, vec![], self::_the_ask_clause));
    rt::gset(n::G_wants, rt::def(&SIG_wants, vec![V::Undef, V::None], self::wants));
    rt::gset(n::G_CONFIRM_CAUSE, rt::pattern(rt::k(K + 336), &V::Int(2))?);
    rt::gset(n::G_IF_IT_HAPPENS, rt::pattern(rt::k(K + 337 /* ^\\W*(?:and\\s+|so\\s+|but\\s+|then\\s+)?if\\b */), &V::Int(2))?);
    rt::gset(n::G_ASK_TO_ASK, rt::pattern(rt::k(K + 338), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE_NAMED, rt::pattern(rt::k(K + 339), &V::Int(2))?);
    rt::gset(n::G_WHAT_TIME_NAMED, rt::pattern(rt::k(K + 340 /* \\bwhat time\\b */), &V::Int(2))?);
    rt::gset(n::G__the_shape_named_outside_the_reading, rt::def(&SIG__the_shape_named_outside_the_reading, vec![], self::_the_shape_named_outside_the_reading));
    rt::gset(n::G_wanted, rt::def(&SIG_wanted, vec![], self::wanted));
    rt::gset(n::G__wants_alone, rt::def(&SIG__wants_alone, vec![], self::_wants_alone));
    rt::gset(n::G_TAIL_VERDICT_ASK, rt::pattern(rt::k(K + 341), &V::Int(2))?);
    rt::gset(n::G_NOT_A_VERB_HEAD, rt::pattern(rt::k(K + 342), &V::Int(2))?);
    rt::gset(n::G_I_OFFER, rt::pattern(rt::k(K + 343), &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_BOT, rt::pattern(rt::k(K + 344), &V::Int(2))?);
    rt::gset(n::G_A_UNIT, rt::pattern(rt::k(K + 345), &V::Int(2))?);
    rt::gset(n::G__an_amount_with_a_unit, rt::def(&SIG__an_amount_with_a_unit, vec![], self::_an_amount_with_a_unit));
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 346 /* ^(?:it|it's|this|that|these|those|they|them|there|its)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 347).clone()], &[])?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__about_the_thing_the_line_named, rt::def(&SIG__about_the_thing_the_line_named, vec![], self::_about_the_thing_the_line_named));
    rt::gset(n::G_METHOD_VERBS, rt::pattern(rt::k(K + 348), &V::Int(2))?);
    rt::gset(n::G__an_instruction, rt::def(&SIG__an_instruction, vec![], self::_an_instruction));
    rt::gset(n::G_OPTIONS_ASK, rt::pattern(rt::k(K + 349), &V::Int(2))?);
    rt::gset(n::G_WHAT_CAN_I_DO, rt::pattern(rt::k(K + 350 /* \\bwhat (?:can|could) (?:i|we) do\\b */), &V::Int(2))?);
    rt::gset(n::G_WHAT_CAN_I_DO_WITH, rt::pattern(rt::k(K + 351 /* \\bwhat (?:(?:can|could) (?:i|we)|to) do with\\b */), &V::Int(2))?);
    rt::gset(n::G_WHAT_SHOULD_I_DO_WITH, rt::pattern(rt::k(K + 352), &V::Int(2))?);
    rt::gset(n::G_ANY_DO_WITH, rt::pattern(rt::k(K + 353), &V::Int(2))?);
    rt::gset(n::G_DO_WITH_A_PERSON, rt::pattern(rt::k(K + 354), &V::Int(2))?);
    rt::gset(n::G__do_with_ask, rt::def(&SIG__do_with_ask, vec![], self::_do_with_ask));
    rt::gset(n::G_CHOICE, rt::pattern(rt::k(K + 100 /* \\bor\\b */), &V::Int(2))?);
    rt::gset(n::G_WORDS_ASK, rt::pattern(rt::k(K + 355), &V::Int(2))?);
    rt::gset(n::G_TELLS_A_TEST, rt::pattern(rt::k(K + 356), &V::Int(2))?);
    rt::gset(n::G_NOT_WORDS_ANYWAY, rt::pattern(rt::k(K + 357), &V::Int(2))?);
    rt::gset(n::G_WRITES_A_FORM, rt::pattern(rt::k(K + 358), &V::Int(2))?);
    rt::gset(n::G_WRITES_IN_A_DOCUMENT, rt::pattern(rt::k(K + 359), &V::Int(2))?);
    rt::gset(n::G_WRITES_TO_A_MESSAGE, rt::pattern(rt::k(K + 360), &V::Int(2))?);
    rt::gset(n::G_A_COVER_LETTER, rt::pattern(rt::k(K + 361 /* \\bcover(?:ing)? letter\\b */), &V::Int(2))?);
    rt::gset(n::G_BARE_WRITE, rt::pattern(rt::k(K + 362), &V::Int(2))?);
    rt::gset(n::G_NOT_WORDS_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_TELLS_A_TEST, "TELLS_A_TEST")?, "pattern")?, rt::k(K + 363 /* | */))?, &rt::getattr(&rt::g_checked(n::G_NOT_WORDS_ANYWAY, "NOT_WORDS_ANYWAY")?, "pattern")?)?, rt::k(K + 363 /* | */))?, &rt::getattr(&rt::g_checked(n::G_WRITES_A_FORM, "WRITES_A_FORM")?, "pattern")?)?, rt::k(K + 363 /* | */))?, &rt::getattr(&rt::g_checked(n::G_BARE_WRITE, "BARE_WRITE")?, "pattern")?)?, rt::k(K + 363 /* | */))?, rt::k(K + 364 /* \\b(?:tell|talk to|speak to|say to) (?:\\w+ ){1,3}about\\b */))?, &V::Int(2))?);
    rt::gset(n::G_NAMED_WORDS, rt::pattern(rt::k(K + 365), &V::Int(2))?);
    rt::gset(n::G_asks_for_words, rt::def(&SIG_asks_for_words, vec![], self::asks_for_words));
    rt::gset(n::G_gives, rt::def(&SIG_gives, vec![V::Undef, V::Undef, V::None], self::gives));
    rt::gset(n::G__the_shape_a_reply_gives, rt::def(&SIG__the_shape_a_reply_gives, vec![V::Undef, V::Undef, V::None], self::_the_shape_a_reply_gives));
    rt::gset(n::G_TELL_ASK, rt::pattern(rt::k(K + 366), &V::Int(2))?);
    rt::gset(n::G_IS_IT_DONE, rt::pattern(rt::k(K + 367), &V::Int(2))?);
    rt::gset(n::G_THE_SIGN, rt::pattern(rt::k(K + 368), &V::Int(2))?);
    rt::gset(n::G__a_sign_answers, rt::def(&SIG__a_sign_answers, vec![], self::_a_sign_answers));
    rt::gset(n::G__gives_as_read, rt::g_checked(n::G_gives, "gives")?);
    rt::gset(n::G_gives, rt::def(&SIG_gives_2, vec![V::Undef, V::Undef, V::None], self::gives_2));
    rt::gset(n::G_missing, rt::def(&SIG_missing, vec![V::Undef, V::Undef, V::None], self::missing));
    rt::gset(n::G_second_sentence, rt::def(&SIG_second_sentence, vec![], self::second_sentence));
    rt::gset(n::G_BARE_WHAT_AS_IS, rt::pattern(rt::k(K + 369 /* ^what(?:'s|s)\\b */), &V::Int(2))?);
    rt::gset(n::G_BARE_WHAT_IS_PLAIN, rt::pattern(rt::k(K + 370 /* ^what\\s+(?:is|are|was)\\s+(?P<thing>[^\\s,;:]+.*)$ */), &V::Int(2))?);
    rt::gset(n::G_BARE_NOT_A_THING_AT_THE_START, rt::pattern(rt::k(K + 371), &V::Int(2))?);
    rt::gset(n::G_BARE_VALUE_NOUN, rt::pattern(rt::k(K + 372), &V::Int(2))?);
    rt::gset(n::G_BARE_NOT_A_THING_ANYWHERE, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G_BARE_A_SECOND_QUESTION, rt::pattern(rt::k(K + 374 /* \\b(?:why|how|where|when|who|which)\\b */), &V::Int(2))?);
    rt::gset(n::G_BARE_A_RECALL, rt::pattern(rt::k(K + 375), &V::Int(2))?);
    rt::gset(n::G_BARE_NOTHING_ASKED, rt::b(B::frozenset, &[rt::k(K + 376).clone()], &[])?);
    rt::gset(n::G__a_thing_to_define, rt::def(&SIG__a_thing_to_define, vec![], self::_a_thing_to_define));
    rt::gset(n::G__a_bare_definition, rt::def(&SIG__a_bare_definition, vec![], self::_a_bare_definition));
    rt::gset(n::G_ABBREVIATION_END, rt::pattern(rt::k(K + 377), &V::Int(2))?);
    rt::gset(n::G_SENTENCE_END, rt::pattern(rt::k(K + 69 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_TIME_LEAD_IN, rt::b(B::frozenset, &[rt::k(K + 378).clone()], &[])?);
    rt::gset(n::G__a_time_a_sentence_on, rt::def(&SIG__a_time_a_sentence_on, vec![], self::_a_time_a_sentence_on));
    rt::gset(n::G_first_sentence, rt::def(&SIG_first_sentence, vec![], self::first_sentence));
    rt::gset(n::G__opening_two, rt::def(&SIG__opening_two, vec![], self::_opening_two));
    rt::gset(n::G_NAME_STOP, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G_STEPS_INSIDE_A_LIST, rt::pattern(rt::k(K + 380 /* ,\\s*(?:then|next|after that|afterwards|finally|lastly)\\b */), &V::Int(2))?);
    rt::gset(n::G__three_names, rt::def(&SIG__three_names, vec![], self::_three_names));
    rt::gset(n::G__WORD_NUMBER, rt::k(K + 381).clone());
    rt::gset(n::G__DURATION_QUALIFIER, rt::k(K + 382).clone());
    rt::gset(n::G_DURATION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 383 /* (?: */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 384 /* |\\ba\\b|\\ban\\b)[\\s-]*(?: */))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 385 /* [\\s-]*)? */))?, &rt::g_checked(n::G__DURATION_QUALIFIER, "_DURATION_QUALIFIER")?)?, rt::k(K + 386))?, &V::Int(2))?);
    rt::gset(n::G_LENGTH_ASKED, rt::pattern(rt::k(K + 387), &V::Int(2))?);
    rt::gset(n::G_EXTENT, rt::pattern(&rt::add(&rt::add(rt::k(K + 383 /* (?: */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 388))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_SURE, rt::pattern(rt::k(K + 389), &V::Int(2))?);
    rt::gset(n::G_SEASON, rt::pattern(rt::k(K + 390 /* \\b(?:spring|summer|autumn|winter)\\b */), &V::Int(2))?);
    rt::gset(n::G_CLOCK, rt::pattern(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_CLOCK_SURE, "CLOCK_SURE")?, "pattern")?, rt::k(K + 363 /* | */))?, &rt::getattr(&rt::g_checked(n::G_SEASON, "SEASON")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_YEAR, rt::k(K + 391).clone());
    rt::gset(n::G_DATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 392), &rt::g_checked(n::G_NOT_A_YEAR, "NOT_A_YEAR")?)?, rt::k(K + 393))?, &V::Int(2))?);
    rt::gset(n::G_HOUR_WORD, rt::k(K + 394).clone());
    rt::gset(n::G_CLOCK_ANYWHERE, rt::add(&rt::add(rt::k(K + 395), &rt::g_checked(n::G_HOUR_WORD, "HOUR_WORD")?)?, rt::k(K + 396 /* ) */))?);
    rt::gset(n::G__HOUR_24, rt::k(K + 397).clone());
    rt::gset(n::G_NAMED_CLOCK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 398), &rt::g_checked(n::G_CLOCK_ANYWHERE, "CLOCK_ANYWHERE")?)?, rt::k(K + 399 /* |\\b(?:at|by|from|until|till|before|after)\\s+(?: */))?, &rt::g_checked(n::G_HOUR_WORD, "HOUR_WORD")?)?, rt::k(K + 400 /* (?!\\s+of\\b)| */))?, &rt::g_checked(n::G__HOUR_24, "_HOUR_24")?)?, rt::k(K + 401))?, &rt::g_checked(n::G_HOUR_WORD, "HOUR_WORD")?)?, rt::k(K + 396 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_FIGURE, rt::pattern(&rt::add(&rt::add(rt::k(K + 402 /* \\d|\\b(?!one of\\b) */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 90 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G__a_figure, rt::def(&SIG__a_figure, vec![], self::_a_figure));
    rt::gset(n::G_BARE_RANGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 404 /* ^[^\\w]{0,3}(?:about |around |roughly )?(?:\\d{1,3}| */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 405 /* )\\s*(?:-|to|or|\\u2013)\\s*(?:\\d{1,3}| */))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 406 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_STAGE, rt::pattern(rt::k(K + 407), &V::Int(2))?);
    rt::gset(n::G_NEVER, rt::pattern(rt::k(K + 408), &V::Int(2))?);
    rt::gset(n::G_RATE_PHRASE, rt::pattern(rt::k(K + 409), &V::Int(2))?);
    rt::gset(n::G_STAGE_WHEN, rt::pattern(rt::k(K + 410), &V::Int(2))?);
    rt::gset(n::G_EDGED_PART_OF_DAY, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G_SEASON_WHEN, rt::pattern(rt::k(K + 412), &V::Int(2))?);
    rt::gset(n::G_NAMED_TIME, rt::pattern(rt::k(K + 413), &V::Int(2))?);
    rt::gset(n::G_DAY_NAME, rt::pattern(rt::k(K + 414), &V::Int(2))?);
    rt::gset(n::G_RATE_OF_A_COUNT, rt::pattern(rt::k(K + 415), &V::Int(2))?);
    rt::gset(n::G_MINUTES_AS_A_LENGTH, rt::pattern(rt::k(K + 416), &V::Int(2))?);
    rt::gset(n::G_NO_FIXED_TIME, rt::pattern(rt::k(K + 417), &V::Int(2))?);
    rt::gset(n::G__a_time, rt::def(&SIG__a_time, vec![], self::_a_time));
    rt::gset(n::G__a_clear_time, rt::def(&SIG__a_clear_time, vec![], self::_a_clear_time));
    rt::gset(n::G_RATE, rt::pattern(rt::k(K + 418), &V::Int(2))?);
    rt::gset(n::G_ASKS_AN_AGE, rt::pattern(rt::k(K + 419 /* \\bwhat age\\b|\\bhow old\\b */), &V::Int(2))?);
    rt::gset(n::G__AN_AGE_YEARS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 420 /* (?:\\d+| */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 421))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 422 /* )\\s*years?\\b|^(?:\\d+| */))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 423 /* )\\s*years?\\b */))?, &V::Int(2))?);
    rt::gset(n::G__AN_AGE_MONTHS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 420 /* (?:\\d+| */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 424))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 425 /* )\\s*(?:months?|weeks?)\\b|^(?:\\d+| */))?, &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 426 /* )\\s*(?:months?|weeks?)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__AN_AGE_BIRTHDAY, rt::pattern(rt::k(K + 427 /* \\b(?:\\d+(?:st|nd|rd|th)|[a-z]+(?:st|nd|rd|th))\\s+birthday\\b */), &V::Int(2))?);
    rt::gset(n::G__AN_AGE_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 428 /* \\b(?:age|aged)\\s+(?:\\d+| */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 406 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__AN_AGE_BARE, rt::pattern(rt::k(K + 429), &V::Int(2))?);
    rt::gset(n::G__AN_AGE_SPELLED_OPENS, rt::pattern(&rt::add(&rt::add(rt::k(K + 430 /* ^(?: */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 431 /* )\\b(?=\\s*(?:,|to\\b|is\\b|or\\b|and\\b|-|\\u2013)) */))?, &V::Int(2))?);
    rt::gset(n::G__an_age_is_given, rt::def(&SIG__an_age_is_given, vec![], self::_an_age_is_given));
    rt::gset(n::G__an_amount, rt::def(&SIG__an_amount, vec![], self::_an_amount));
    rt::gset(n::G_PRICE_ASKED, rt::pattern(rt::k(K + 432), &V::Int(2))?);
    rt::gset(n::G_PRICE_GIVEN, rt::pattern(rt::k(K + 433), &V::Int(2))?);
    rt::gset(n::G__a_price_asked, rt::def(&SIG__a_price_asked, vec![], self::_a_price_asked));
    rt::gset(n::G_MEASURED, rt::pattern(&rt::add(&rt::add(rt::k(K + 434 /* (?:\\d|\\b */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 435))?, &V::Int(2))?);
    rt::gset(n::G_A_BARE_NUMBER, rt::pattern(&rt::add(&rt::add(rt::k(K + 436 /* ^(?:\\d+| */), &rt::g_checked(n::G__WORD_NUMBER, "_WORD_NUMBER")?)?, rt::k(K + 437 /* )\\.?$ */))?, &V::Int(2))?);
    rt::gset(n::G__a_figure_that_counts, rt::def(&SIG__a_figure_that_counts, vec![], self::_a_figure_that_counts));
    rt::gset(n::G__an_amount_to_read, rt::def(&SIG__an_amount_to_read, vec![], self::_an_amount_to_read));
    rt::gset(n::G__FIGURE_HEAD, V::Int(5));
    rt::gset(n::G__figure_at_the_head, rt::def(&SIG__figure_at_the_head, vec![], self::_figure_at_the_head));
    rt::gset(n::G__a_clear_time_at_the_head, rt::def(&SIG__a_clear_time_at_the_head, vec![], self::_a_clear_time_at_the_head));
    rt::gset(n::G__MEASURE_AFTER, rt::pattern(rt::k(K + 438), &V::Int(2))?);
    rt::gset(n::G__an_amount_at_the_head, rt::def(&SIG__an_amount_at_the_head, vec![], self::_an_amount_at_the_head));
    rt::gset(n::G_PLACE_WORD, rt::pattern(rt::k(K + 439), &V::Int(2))?);
    rt::gset(n::G_PLACE_AS_EVIDENCE, rt::pattern(rt::k(K + 440), &V::Int(2))?);
    rt::gset(n::G_WHERE_MONEY_GOES, rt::pattern(rt::k(K + 441), &V::Int(2))?);
    rt::gset(n::G_WHERE_RELATIVE, rt::pattern(rt::k(K + 442), &V::Int(2))?);
    rt::gset(n::G_ASKS_TO_BE_TOLD_WHERE, rt::pattern(rt::k(K + 443), &V::Int(2))?);
    rt::gset(n::G_PLACE_NAME, rt::pattern(rt::k(K + 444), &V::Int(0))?);
    rt::gset(n::G_PLACE_KIND, rt::pattern(rt::k(K + 445), &V::Int(2))?);
    rt::gset(n::G_PLACE_AT_HOME, rt::pattern(rt::k(K + 446), &V::Int(2))?);
    rt::gset(n::G_PLACE_NAME_ANY, rt::pattern(rt::k(K + 447 /* (?:(?<=[:;,]\\s)|(?<=\\bor\\s)|(?<=\\band\\s))[A-Z][a-z]{2,} */), &V::Int(0))?);
    rt::gset(n::G_CALENDAR_WORD, rt::pattern(rt::k(K + 448), &V::Int(2))?);
    rt::gset(n::G_PERSON_WORD, rt::pattern(rt::k(K + 449), &V::Int(2))?);
    rt::gset(n::G_PERSON_NAME, rt::pattern(rt::k(K + 450 /* (?<=[a-z,;(]\\s)[A-Z][a-z]{2,} */), &V::Int(0))?);
    rt::gset(n::G_PERSON_RELATION, rt::pattern(rt::k(K + 451), &V::Int(2))?);
    rt::gset(n::G__ROLE_ENDS, rt::k(K + 452 /* [a-z]{3,}(?:er|or|ist|ian|ant|smith|minder|wright) */).clone());
    rt::gset(n::G__ROLE_OFFICES, rt::k(K + 453).clone());
    rt::gset(n::G__NOT_A_ROLE, rt::b(B::frozenset, &[rt::k(K + 454).clone()], &[])?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__PARTY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 455), &rt::g_checked(n::G__ROLE_ENDS, "_ROLE_ENDS")?)?, rt::k(K + 456))?, &rt::g_checked(n::G__ROLE_OFFICES, "_ROLE_OFFICES")?)?, rt::k(K + 90 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__a_party, rt::def(&SIG__a_party, vec![], self::_a_party));
    rt::gset(n::G_PERSON_NAMED, rt::pattern(rt::k(K + 457), &V::Int(2))?);
    rt::gset(n::G_PERSON_FULL_NAME, rt::pattern(rt::k(K + 458 /* ^[A-Z][a-z]{2,}\\s+(?:[A-Z][a-z]{2,}|[IVXLC]{2,})\\b */), &V::Int(0))?);
    rt::gset(n::G_MEANS, rt::pattern(rt::k(K + 459), &V::Int(2))?);
    rt::gset(n::G_MEANS_ARTICLE, rt::pattern(rt::k(K + 460 /* ^(?:is|are) (?:a|an|the)\\s+\\w+ */), &V::Int(2))?);
    rt::gset(n::G_MEANS_INFINITIVE, rt::pattern(rt::k(K + 461 /* ^to\\s+\\w+\\s+(?:is|means)\\s+to\\s+\\w+ */), &V::Int(2))?);
    rt::gset(n::G_SETTLED_ON, rt::pattern(rt::k(K + 462), &V::Int(2))?);
    rt::gset(n::G_SPOT_ON_THE_THING, rt::pattern(rt::k(K + 463), &V::Int(2))?);
    rt::gset(n::G_SPOT_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 464))?], &[])?);
    rt::gset(n::G_SPOT_OF_THE_THING, rt::pattern(rt::k(K + 465), &V::Int(2))?);
    rt::gset(n::G__the_spot_a_thing_has, rt::def(&SIG__the_spot_a_thing_has, vec![], self::_the_spot_a_thing_has));
    rt::gset(n::G__names_a_spot, rt::def(&SIG__names_a_spot, vec![], self::_names_a_spot));
    rt::gset(n::G__a_place, rt::def(&SIG__a_place, vec![], self::_a_place));
    rt::gset(n::G__a_person, rt::def(&SIG__a_person, vec![], self::_a_person));
    rt::gset(n::G_A_JUDGEMENT, rt::pattern(rt::k(K + 466), &V::Int(2))?);
    rt::gset(n::G_DEFINES, rt::pattern(rt::k(K + 467), &V::Int(2))?);
    rt::gset(n::G_MEANS_BY_DOING, rt::pattern(rt::k(K + 468), &V::Int(2))?);
    rt::gset(n::G_MECHANISM, rt::pattern(rt::k(K + 469), &V::Int(2))?);
    rt::gset(n::G_SOURCE_MAKES, rt::pattern(rt::k(K + 470), &V::Int(2))?);
    rt::gset(n::G_SOURCE_COLON, rt::pattern(rt::k(K + 471), &V::Int(2))?);
    rt::gset(n::G_SOURCE_MADE, rt::pattern(rt::k(K + 472), &V::Int(2))?);
    rt::gset(n::G_SOURCE_DOES, rt::pattern(rt::k(K + 473), &V::Int(2))?);
    rt::gset(n::G_SOURCE_LIST, rt::pattern(rt::k(K + 474), &V::Int(2))?);
    rt::gset(n::G__an_origin, rt::def(&SIG__an_origin, vec![], self::_an_origin));
    rt::gset(n::G__OPINION_OF_THE_THING, rt::pattern(rt::k(K + 475), &V::Int(2))?);
    rt::gset(n::G_PAST_DEFINES, rt::pattern(rt::k(K + 476 /* \\b(?:was|were)\\s+(?:a|an|the)\\s+[a-z][\\w'\\u2019-]* */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_SUBJECT, rt::pattern(rt::k(K + 477), &V::Int(2))?);
    rt::gset(n::G__a_past_definition, rt::def(&SIG__a_past_definition, vec![], self::_a_past_definition));
    rt::gset(n::G__a_meaning, rt::def(&SIG__a_meaning, vec![], self::_a_meaning));
    rt::gset(n::G_VERDICT_OPEN, rt::pattern(rt::k(K + 478), &V::Int(2))?);
    rt::gset(n::G_FIRST_PERSON_VERDICT, rt::pattern(rt::k(K + 479), &V::Int(2))?);
    rt::gset(n::G_ECHO_VERDICT, rt::pattern(rt::k(K + 480), &V::Int(2))?);
    rt::gset(n::G_VERDICT_BAND, rt::pattern(rt::k(K + 481), &V::Int(2))?);
    rt::gset(n::G_VERDICT_INSIDE, rt::pattern(&rt::add(&rt::add(rt::k(K + 482), &rt::getattr(&rt::g_checked(n::G_VERDICT_BAND, "VERDICT_BAND")?, "pattern")?)?, rt::k(K + 13 /*  */))?, &V::Int(2))?);
    rt::gset(n::G_A_HARM_IS_WHAT_IT_IS, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G_QUALITY_IS, rt::pattern(rt::k(K + 484), &V::Int(2))?);
    rt::gset(n::G_IT_HELPS, rt::pattern(rt::k(K + 485), &V::Int(2))?);
    rt::gset(n::G__WORKING, rt::pattern(rt::k(K + 486), &V::Int(2))?);
    rt::gset(n::G__PRONOUN_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 487).clone()], &[])?);
    rt::gset(n::G__the_quality_is_about_the_thing, rt::def(&SIG__the_quality_is_about_the_thing, vec![], self::_the_quality_is_about_the_thing));
    rt::gset(n::G__the_tail_says_what_it_is_about, rt::def(&SIG__the_tail_says_what_it_is_about, vec![], self::_the_tail_says_what_it_is_about));
    rt::gset(n::G_ASKS_ABOUT_A_QUALITY, rt::pattern(rt::k(K + 488 /* \\b(?:is|are|was|were|isn'?t|aren'?t)\\b */), &V::Int(2))?);
    rt::gset(n::G__QUALITIES, rt::k(K + 489).clone());
    rt::gset(n::G__QUALITY_SAID, { let mut d281 = rt::Dict::default();
    for x282 in rt::iter(&rt::g_checked(n::G__QUALITIES, "_QUALITIES")?)? {
    let v_q = x282;
    let (a281, b281) = (v_q.clone(), rt::pattern(&rt::rem(rt::k(K + 490 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_q.clone()], &[])?)?, &V::Int(2))?);
    rt::dict_put(&mut d281, a281, b281)?;
    }
V::dict(d281) });
    rt::gset(n::G__THE_VERDICT_IS_EARLY, V::Int(12));
    rt::gset(n::G__the_quality_it_was_asked_about, rt::def(&SIG__the_quality_it_was_asked_about, vec![], self::_the_quality_it_was_asked_about));
    rt::gset(n::G__QUALITY_OF_A_THING, rt::freeze({ let mut t283 = rt::Set::default();
    for x284 in rt::iter(&rt::g_checked(n::G__QUALITIES, "_QUALITIES")?)? {
    let v_q = x284;
    if !!rt::contains(rt::k(K + 491), &v_q)? { continue; }
    let y283 = v_q.clone();
    rt::set_put(&mut t283, y283)?;
    }
t283 }));
    rt::gset(n::G__COPULA, rt::b(B::frozenset, &[rt::k(K + 492).clone()], &[])?);
    rt::gset(n::G__the_quality_is_said_of_the_thing, rt::def(&SIG__the_quality_is_said_of_the_thing, vec![], self::_the_quality_is_said_of_the_thing));
    rt::gset(n::G_VERDICT_INSIDE_QUALITY, rt::pattern(rt::k(K + 493), &V::Int(2))?);
    rt::gset(n::G__the_verdict_is_inside, rt::def(&SIG__the_verdict_is_inside, vec![], self::_the_verdict_is_inside));
    rt::gset(n::G__the_quality_answers, rt::def(&SIG__the_quality_answers, vec![], self::_the_quality_answers));
    rt::gset(n::G_PUNT, rt::pattern(rt::k(K + 494), &V::Int(2))?);
    rt::gset(n::G_HANDOFF, rt::pattern(rt::k(K + 495), &V::Int(2))?);
    rt::gset(n::G_REFERS_BACK, rt::pattern(rt::k(K + 496), &V::Int(2))?);
    rt::gset(n::G_is_a_punt, rt::def(&SIG_is_a_punt, vec![], self::is_a_punt));
    rt::gset(n::G_SOURCE, rt::k(K + 497).clone());
    rt::gset(n::G_DIRECTED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 498 /* \\b(?:your|their|its|the)\\b[^.!?]{0,40}\\b */), &rt::g_checked(n::G_SOURCE, "SOURCE")?)?, rt::k(K + 499))?, &rt::g_checked(n::G_SOURCE, "SOURCE")?)?, rt::k(K + 500))?, &V::Int(2))?);
    rt::gset(n::G_A_HOLDER, rt::pattern(rt::k(K + 501), &V::Int(2))?);
    rt::gset(n::G_is_directed, rt::def(&SIG_is_directed, vec![], self::is_directed));
    rt::gset(n::G__A_QUOTE, rt::k(K + 502 /* \"“” */).clone());
    rt::gset(n::G__NOT_A_WORD, rt::b(B::frozenset, &[rt::k(K + 503).clone()], &[])?);
    rt::gset(n::G__WORD, rt::pattern(rt::k(K + 119 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G__the_first_sentence, rt::def(&SIG__the_first_sentence, vec![], self::_the_first_sentence));
    rt::gset(n::G__NO_WAY_TO_KNOW, rt::pattern(rt::k(K + 504), &V::Int(2))?);
    rt::gset(n::G__the_echo_question, rt::def(&SIG__the_echo_question, vec![], self::_the_echo_question));
    rt::gset(n::G_is_a_question_back, rt::def(&SIG_is_a_question_back, vec![V::Undef, V::None], self::is_a_question_back));
    rt::gset(n::G_HYPOTHETICAL, rt::pattern(rt::k(K + 505 /* \\bif (?:i|we|you)\\b */), &V::Int(2))?);
    rt::gset(n::G_OUTCOME_ASK, rt::pattern(rt::k(K + 506 /* ^(?:and )?(?:will|would|does|do|did)\\b|^if\\b */), &V::Int(2))?);
    rt::gset(n::G__an_outcome_of_their_own_doing, rt::def(&SIG__an_outcome_of_their_own_doing, vec![], self::_an_outcome_of_their_own_doing));
    rt::gset(n::G_NEGATES, rt::pattern(rt::k(K + 507 /* \\b(?:not|n't|never|no longer|nothing|none|nowhere)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAYS_NO, rt::pattern(rt::k(K + 508), &V::Int(2))?);
    rt::gset(n::G_NO_JOB, rt::pattern(rt::k(K + 509), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 510).clone()], &[])?);
    rt::gset(n::G__names_the_lines_thing, rt::def(&SIG__names_the_lines_thing, vec![], self::_names_the_lines_thing));
    rt::gset(n::G__says_no_about_the_asked_thing, rt::def(&SIG__says_no_about_the_asked_thing, vec![], self::_says_no_about_the_asked_thing));
    rt::gset(n::G_TRAILING_VERDICT, rt::pattern(rt::k(K + 511), &V::Int(2))?);
    rt::gset(n::G_SEEKS_HELP, rt::pattern(rt::k(K + 512), &V::Int(2))?);
    rt::gset(n::G_ASKS_IF_SERIOUS, rt::pattern(rt::k(K + 513), &V::Int(2))?);
    rt::gset(n::G_TEST_IS_THE_VERDICT, rt::pattern(rt::k(K + 514), &V::Int(2))?);
    rt::gset(n::G_PERMISSION_RULE, rt::pattern(rt::k(K + 515), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN, rt::pattern(rt::k(K + 516), &V::Int(2))?);
    rt::gset(n::G_A_TRADE, rt::pattern(rt::k(K + 517), &V::Int(2))?);
    rt::gset(n::G_MUST_BE_A_TRADE, rt::pattern(rt::k(K + 518), &V::Int(2))?);
    rt::gset(n::G__the_job_is_split, rt::def(&SIG__the_job_is_split, vec![], self::_the_job_is_split));
    rt::gset(n::G_RULE_CONDITION, rt::pattern(rt::k(K + 519), &V::Int(2))?);
    rt::gset(n::G_RULE_KEEP_IT, rt::pattern(rt::k(K + 520 /* \\b(?:fix|repair|keep|mend|service)\\s+it\\b */), &V::Int(2))?);
    rt::gset(n::G_RULE_DROP_IT, rt::pattern(rt::k(K + 521 /* \\b(?:bin|replace|scrap|chuck|throw)\\s+it\\b */), &V::Int(2))?);
    rt::gset(n::G_RULE_GO_NEW, rt::pattern(rt::k(K + 522), &V::Int(2))?);
    rt::gset(n::G_VERDICT_ECHO, rt::pattern(rt::k(K + 523), &V::Int(2))?);
    rt::gset(n::G_VERDICT_RULE, rt::pattern(rt::k(K + 524), &V::Int(2))?);
    rt::gset(n::G_VERDICT_AFTER_A_CASE, rt::pattern(rt::k(K + 525), &V::Int(2))?);
    rt::gset(n::G_THE_WINNER_NAMED, rt::pattern(rt::k(K + 526), &V::Int(2))?);
    rt::gset(n::G_VERDICT_ABOUT_IT, rt::pattern(rt::k(K + 527), &V::Int(2))?);
    rt::gset(n::G__NAMING_WORD, rt::pattern(rt::k(K + 528 /* [a-z]{4,} */), &V::Int(0))?);
    rt::gset(n::G_NAMING_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 529))?], &[])?);
    rt::gset(n::G__the_same_word, rt::def(&SIG__the_same_word, vec![], self::_the_same_word));
    rt::gset(n::G__names_what_the_line_named, rt::def(&SIG__names_what_the_line_named, vec![], self::_names_what_the_line_named));
    rt::gset(n::G__the_rule_names_both_sides, rt::def(&SIG__the_rule_names_both_sides, vec![], self::_the_rule_names_both_sides));
    rt::gset(n::G_REPEAT_LEAD, rt::pattern(rt::k(K + 530), &V::Int(2))?);
    rt::gset(n::G_SIGN_OFF_LEAD, rt::pattern(rt::k(K + 531), &V::Int(2))?);
    rt::gset(n::G__A_SOCIAL_OPEN, rt::pattern(rt::k(K + 532), &V::Int(2))?);
    rt::gset(n::G__a_sign_off, rt::def(&SIG__a_sign_off, vec![], self::_a_sign_off));
    rt::gset(n::G_VERDICT_ON_A_SCALE, rt::pattern(rt::k(K + 533), &V::Int(2))?);
    rt::gset(n::G__a_yesno, rt::def(&SIG__a_yesno, vec![V::Undef, V::None], self::_a_yesno));
    rt::gset(n::G_A_LIMIT_ON_ITS_USE, rt::pattern(rt::k(K + 534), &V::Int(2))?);
    rt::gset(n::G_A_BOUND_THAT_IS_THE_ANSWER, rt::pattern(rt::k(K + 535), &V::Int(2))?);
    rt::gset(n::G__a_rule_of_its_use, rt::def(&SIG__a_rule_of_its_use, vec![], self::_a_rule_of_its_use));
    rt::gset(n::G_NEGATED_AUX, rt::pattern(rt::k(K + 536), &V::Int(2))?);
    rt::gset(n::G_USUALLY_IS, rt::pattern(rt::k(K + 537), &V::Int(2))?);
    rt::gset(n::G__the_thing_is_named_as_what_it_usually_is, rt::def(&SIG__the_thing_is_named_as_what_it_usually_is, vec![], self::_the_thing_is_named_as_what_it_usually_is));
    rt::gset(n::G__an_echoed_no, rt::def(&SIG__an_echoed_no, vec![], self::_an_echoed_no));
    rt::gset(n::G__the_job_answers, rt::def(&SIG__the_job_answers, vec![], self::_the_job_answers));
    rt::gset(n::G_PREFERS, rt::pattern(rt::k(K + 538), &V::Int(2))?);
    rt::gset(n::G_BALD, rt::pattern(rt::k(K + 539 /* ^(?:the|a|an|this|that|[A-Z][a-z]+)\\b */), &V::Int(0))?);
    rt::gset(n::G_BALD_VERB, rt::pattern(rt::k(K + 540), &V::Int(2))?);
    rt::gset(n::G_REASON_OPENS, rt::pattern(rt::k(K + 541), &V::Int(2))?);
    rt::gset(n::G_A_VERB_THEN_THE_THING, rt::pattern(rt::k(K + 542), &V::Int(2))?);
    rt::gset(n::G__undecorated, rt::def(&SIG__undecorated, vec![], self::_undecorated));
    rt::gset(n::G_NAMED_HEAD, rt::pattern(rt::k(K + 543 /* ^(.{2,70}?):\\s */), &V::Int(16))?);
    rt::gset(n::G_ASKS_HEAD, rt::pattern(rt::k(K + 544), &V::Int(2))?);
    rt::gset(n::G_LABEL_HEAD, rt::pattern(rt::k(K + 545), &V::Int(2))?);
    rt::gset(n::G_SET_LABEL, rt::pattern(rt::k(K + 546), &V::Int(2))?);
    rt::gset(n::G_ECHO_HEAD, rt::pattern(rt::k(K + 547), &V::Int(2))?);
    rt::gset(n::G_BACK_HEAD, rt::pattern(rt::k(K + 548), &V::Int(2))?);
    rt::gset(n::G_STATES_HEAD, rt::pattern(rt::k(K + 549), &V::Int(2))?);
    rt::gset(n::G_FRAME_HEAD, rt::pattern(rt::k(K + 550), &V::Int(2))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_PICKS_BY_COMPARISON, rt::pattern(rt::k(K + 551), &V::Int(2))?);
    rt::gset(n::G_PICK_BY_CASE, rt::pattern(rt::k(K + 552), &V::Int(2))?);
    rt::gset(n::G_QUOTED_NAME, rt::pattern(rt::k(K + 553 /* '[^'\\n]{2,40}'|\\u2018[^\\u2019\\n]{2,40}\\u2019 */), &V::Int(0))?);
    rt::gset(n::G_WOULD, rt::pattern(rt::k(K + 554), &V::Int(2))?);
    rt::gset(n::G_LABEL, rt::pattern(rt::k(K + 555 /* ^([^:]{1,90}):\\s+(\\S.+)$ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_LABEL, rt::pattern(rt::k(K + 556), &V::Int(2))?);
    rt::gset(n::G__listed_after, rt::def(&SIG__listed_after, vec![], self::_listed_after));
    rt::gset(n::G__marked_things, rt::def(&SIG__marked_things, vec![], self::_marked_things));
    rt::gset(n::G_NAMES_IN_EMPHASIS, rt::pattern(rt::k(K + 557), &V::Int(0))?);
    rt::gset(n::G__a_pick, rt::def(&SIG__a_pick, vec![], self::_a_pick));
    rt::gset(n::G_DOES, rt::pattern(rt::k(K + 558), &V::Int(2))?);
    rt::gset(n::G_INSTRUCTS, rt::pattern(rt::k(K + 559), &V::Int(2))?);
    rt::gset(n::G_A_CALCULATION, rt::pattern(rt::k(K + 560), &V::Int(2))?);
    rt::gset(n::G_DOES_NOT, rt::pattern(rt::k(K + 561 /* ^(?:don'?t|do not|never|avoid|skip|stop|no need to)\\b */), &V::Int(2))?);
    rt::gset(n::G_JOB, rt::pattern(&rt::method(&rt::getattr(&rt::g_checked(n::G_INSTRUCTS, "INSTRUCTS")?, "pattern")?, "replace", &[rt::k(K + 406 /* )\\b */).clone(), rt::k(K + 562).clone()], &[])?, &V::Int(2))?);
    rt::gset(n::G_SAYS_WHAT_IT_DOES, rt::b(B::frozenset, &[rt::k(K + 563).clone()], &[])?);
    rt::gset(n::G_MEANS_NAMED, rt::pattern(rt::k(K + 564), &V::Int(2))?);
    rt::gset(n::G_MEANS_OF, rt::pattern(rt::k(K + 565), &V::Int(2))?);
    rt::gset(n::G_WANTS_INFO, rt::pattern(rt::k(K + 566 /* ^(?:tell me|say which|let me know|say more)\\b */), &V::Int(2))?);
    rt::gset(n::G__asks_the_person, rt::def(&SIG__asks_the_person, vec![], self::_asks_the_person));
    rt::gset(n::G_NOT_A_VERB, rt::b(B::frozenset, &[rt::k(K + 567).clone()], &[])?);
    rt::gset(n::G_IMPERATIVE, rt::pattern(rt::k(K + 568), &V::Int(2))?);
    rt::gset(n::G_THINGS_VERB, rt::pattern(rt::k(K + 569 /* ^[^\\w]*(?:take|bring|pack|get|buy|grab|carry|put in)\\b */), &V::Int(2))?);
    rt::gset(n::G__an_instruction, rt::def(&SIG__an_instruction_2, vec![], self::_an_instruction_2));
    rt::gset(n::G__imperative, rt::def(&SIG__imperative, vec![], self::_imperative));
    rt::gset(n::G__opens_on_a_job, rt::def(&SIG__opens_on_a_job, vec![], self::_opens_on_a_job));
    rt::gset(n::G__NOT_THE_SUBJECT, rt::bit_or(&rt::g_checked(n::G_NOT_A_VERB, "NOT_A_VERB")?, &rt::b(B::frozenset, &[rt::k(K + 570).clone()], &[])?)?);
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__subject_words, rt::def(&SIG__subject_words, vec![], self::_subject_words));
    rt::gset(n::G__the_same_subject, rt::def(&SIG__the_same_subject, vec![], self::_the_same_subject));
    rt::gset(n::G__steps, rt::def(&SIG__steps, vec![V::Undef, rt::k(K + 13 /*  */).clone()], self::_steps));
    rt::gset(n::G_INSTRUCTS_CLAUSE, rt::pattern(&rt::add(rt::k(K + 571), &rt::index(&rt::method(&rt::getattr(&rt::g_checked(n::G_INSTRUCTS, "INSTRUCTS")?, "pattern")?, "split", &[rt::k(K + 383 /* (?: */).clone(), V::Int(1)], &[])?, &V::Int(1))?)?, &V::Int(2))?);
    rt::gset(n::G__instruction_after_a_clause, rt::def(&SIG__instruction_after_a_clause, vec![], self::_instruction_after_a_clause));
    rt::gset(n::G__steps_in, rt::def(&SIG__steps_in, vec![], self::_steps_in));
    rt::gset(n::G_NEXT_IDEA, rt::pattern(rt::k(K + 572), &V::Int(2))?);
    rt::gset(n::G_LIST_AFTER_COLON, rt::pattern(rt::k(K + 573 /* :\\s*\\w[^:]*,\\s*\\w */), &V::Int(0))?);
    rt::gset(n::G_FOR_A_LIST, rt::pattern(rt::k(K + 574 /* \\bfor\\b[^,.;:]{2,70},\\s*[^,.;:]{0,70}\\bfor\\b */), &V::Int(2))?);
    rt::gset(n::G_FOR_A_TIME, rt::pattern(rt::k(K + 575), &V::Int(2))?);
    rt::gset(n::G_SEQUENCES, rt::pattern(rt::k(K + 576 /* \\b(?:then|after that|afterwards|next|finally|once|first)\\b */), &V::Int(2))?);
    rt::gset(n::G_CONTRAST, rt::pattern(rt::k(K + 577), &V::Int(2))?);
    rt::gset(n::G__a_comparison, rt::def(&SIG__a_comparison, vec![], self::_a_comparison));
    rt::gset(n::G_COUNTED_LIST, rt::pattern(rt::k(K + 578), &V::Int(2))?);
    rt::gset(n::G_A_TIME_COUNT, rt::pattern(rt::k(K + 579), &V::Int(2))?);
    rt::gset(n::G__LIST_OF_THINGS, rt::pattern(rt::k(K + 580 /* [^:]{0,200}:\\s*[^.]{0,300} */), &V::Int(2))?);
    rt::gset(n::G__a_list_of_things, rt::def(&SIG__a_list_of_things, vec![], self::_a_list_of_things));
    rt::gset(n::G__options, rt::def(&SIG__options, vec![], self::_options));
    rt::gset(n::G_PLAN_VERB, rt::pattern(rt::k(K + 581 /* ^(?:plan|block|book|aim) */), &V::Int(2))?);
    rt::gset(n::G__two_things_to_do, rt::def(&SIG__two_things_to_do, vec![], self::_two_things_to_do));
    rt::gset(n::G__three_things_after_the_colon, rt::def(&SIG__three_things_after_the_colon, vec![], self::_three_things_after_the_colon));
    rt::gset(n::G_CAUSE, rt::pattern(rt::k(K + 582), &V::Int(2))?);
    rt::gset(n::G_CAUSE_IS, rt::pattern(rt::k(K + 583), &V::Int(2))?);
    rt::gset(n::G_CAUSE_WHEN, rt::pattern(rt::k(K + 584), &V::Int(2))?);
    rt::gset(n::G_WANTS_THE_CAUSE, rt::pattern(rt::k(K + 585), &V::Int(2))?);
    rt::gset(n::G_WANTS_OF_THE_PERSON, rt::pattern(rt::k(K + 586), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_OF_THINGS, rt::pattern(rt::k(K + 587), &V::Int(2))?);
    rt::gset(n::G_PURPOSE, rt::pattern(rt::k(K + 588), &V::Int(2))?);
    rt::gset(n::G_PURPOSE_TO, rt::pattern(rt::k(K + 589 /* ^(?:it is |its |the )?(?:to|for) [a-z]+ */), &V::Int(2))?);
    rt::gset(n::G_MERIT, rt::pattern(rt::k(K + 590), &V::Int(2))?);
    rt::gset(n::G__a_reason, rt::def(&SIG__a_reason, vec![V::Undef, V::None], self::_a_reason));
    rt::gset(n::G_UNSETTLED, rt::pattern(rt::k(K + 591), &V::Int(2))?);
    rt::gset(n::G_EVIDENCE_SAYS, rt::pattern(rt::k(K + 592), &V::Int(2))?);
    rt::gset(n::G_EXPLAINS, rt::pattern(rt::k(K + 593), &V::Int(2))?);
    rt::gset(n::G_SENDS_THEM_ON, rt::pattern(rt::k(K + 594), &V::Int(2))?);
    rt::gset(n::G__head_explains, rt::def(&SIG__head_explains, vec![], self::_head_explains));
    rt::gset(n::G__PREFERS_STATED, rt::pattern(&rt::method(&rt::getattr(&rt::g_checked(n::G_PREFERS, "PREFERS")?, "pattern")?, "replace", &[rt::k(K + 595 /* |rather| */).clone(), rt::k(K + 363 /* | */).clone(), V::Int(1)], &[])?, &V::Int(2))?);
    rt::gset(n::G_FIGURE_HEAD, rt::pattern(rt::k(K + 596), &V::Int(2))?);
    rt::gset(n::G__CLEAR, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_TIME, "TIME")?, rt::g(n::G__a_clear_time_at_the_head)]), V::tuple(vec![rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::g(n::G__an_amount_at_the_head)]), V::tuple(vec![rt::g_checked(n::G_STEPS, "STEPS")?, rt::g_checked(n::G__steps, "_steps")?]), V::tuple(vec![rt::g_checked(n::G_PLACE, "PLACE")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PLACE_AS_EVIDENCE), "search", &[v_opening.clone()], &[])?)))
}) }]), V::tuple(vec![rt::g_checked(n::G_PERSON, "PERSON")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PERSON_WORD), "search", &[v_opening.clone()], &[])?)))
}) }]), V::tuple(vec![rt::g_checked(n::G_MEANING, "MEANING")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MEANS), "search", &[v_opening.clone()], &[])?)))
}) }]), V::tuple(vec![rt::g_checked(n::G_YESNO, "YESNO")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_VERDICT_OPEN), "match", &[v_opening.clone()], &[])?)))
}) }]), V::tuple(vec![rt::g_checked(n::G_PICK, "PICK")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PREFERS_STATED), "search", &[v_opening.clone()], &[])?)))
}) }]), V::tuple(vec![rt::g_checked(n::G_REASON, "REASON")?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opening"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REASON_OPENS), "match", &[v_opening.clone()], &[])?)))
}) }])]));
    rt::gset(n::G__FIGURES, rt::b(B::frozenset, &[V::tuple(vec![rt::g_checked(n::G_TIME, "TIME")?, rt::g_checked(n::G_AMOUNT, "AMOUNT")?])], &[])?);
    rt::gset(n::G__a_meaning_or_a_statement, rt::def(&SIG__a_meaning_or_a_statement, vec![], self::_a_meaning_or_a_statement));
    rt::gset(n::G__a_statement_answers_it, rt::def(&SIG__a_statement_answers_it, vec![], self::_a_statement_answers_it));
    rt::gset(n::G_NOTHING_TO_GO_ON, rt::pattern(rt::k(K + 597), &V::Int(2))?);
    rt::gset(n::G_SAYS_NOTHING_ABOUT_IT, rt::pattern(rt::k(K + 598), &V::Int(2))?);
    rt::gset(n::G_COPULA, rt::pattern(rt::k(K + 599 /* \\b(?:is|are|was|were|means|equals|measures|amounts to)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_JOB_LANDS, rt::pattern(rt::k(K + 600), &V::Int(2))?);
    rt::gset(n::G_AN_ORDINAL_OPENING, rt::pattern(rt::k(K + 601), &V::Int(2))?);
    rt::gset(n::G__an_opening_job, rt::def(&SIG__an_opening_job, vec![], self::_an_opening_job));
    rt::gset(n::G__CHECKS, { let mut d285 = rt::Dict::default();
rt::dict_put(&mut d285, rt::g_checked(n::G_TIME, "TIME")?, rt::g(n::G__a_time))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_COMPARE, "COMPARE")?, rt::g(n::G__a_comparison))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::g(n::G__an_amount))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_PLACE, "PLACE")?, rt::g(n::G__a_place))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_PERSON, "PERSON")?, rt::g(n::G__a_person))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_MEANING, "MEANING")?, rt::g(n::G__a_meaning_or_a_statement))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_YESNO, "YESNO")?, rt::g(n::G__a_yesno))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_PICK, "PICK")?, rt::g(n::G__a_pick))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_STEPS, "STEPS")?, rt::g_checked(n::G__steps, "_steps")?)?;
rt::dict_put(&mut d285, rt::g_checked(n::G_OPTIONS, "OPTIONS")?, rt::g(n::G__options))?;
rt::dict_put(&mut d285, rt::g_checked(n::G_REASON, "REASON")?, rt::g(n::G__a_reason))?;
V::dict(d285) });
    rt::gset(n::G_fits, rt::def(&SIG_fits, vec![V::Undef, V::Undef, V::None], self::fits));
    rt::gset(n::G__EMPTY, rt::b(B::frozenset, &[rt::k(K + 602).clone()], &[])?);
    rt::gset(n::G_PERMISSION, rt::pattern(rt::k(K + 603), &V::Int(2))?);
    rt::gset(n::G_JOB_ANY, rt::pattern(&rt::method(&rt::method(&rt::getattr(&rt::g_checked(n::G_INSTRUCTS, "INSTRUCTS")?, "pattern")?, "replace", &[rt::k(K + 430 /* ^(?: */).clone(), rt::k(K + 383 /* (?: */).clone(), V::Int(1)], &[])?, "replace", &[rt::k(K + 406 /* )\\b */).clone(), rt::k(K + 604 /* |double|halve|split|scale|reheat|refreeze)\\b */).clone()], &[])?, &V::Int(2))?);
    rt::gset(n::G_SIDES, rt::pattern(rt::k(K + 605 /* ([a-z0-9']+(?: [a-z0-9']+)?) or ([a-z0-9']+(?: [a-z0-9']+)?) */), &V::Int(2))?);
    rt::gset(n::G_COMPARATIVE_THAN, rt::pattern(rt::k(K + 606), &V::Int(2))?);
    rt::gset(n::G_SIDES_VS, rt::pattern(rt::k(K + 607 /* ([a-z']+(?: [a-z']+)?)\\s+vs\\.?\\s+([a-z']+(?: [a-z']+)?) */), &V::Int(2))?);
    rt::gset(n::G_SIDE_FILLER, rt::b(B::frozenset, &[rt::k(K + 608).clone()], &[])?);
    rt::gset(n::G_A_SIDE_WINS, rt::pattern(rt::k(K + 609), &V::Int(2))?);
    rt::gset(n::G_LINE_TEXT_FIELDS, rt::k(K + 610).clone());
    rt::gset(n::G__line_text, rt::def(&SIG__line_text, vec![], self::_line_text));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_THE_THING_ASKED, rt::pattern(rt::k(K + 611), &V::Int(2))?);
    rt::gset(n::G__ENDS_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 612))?], &[])?);
    rt::gset(n::G__ARTICLE, rt::pattern(rt::k(K + 613), &V::Int(2))?);
    rt::gset(n::G__NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 614))?], &[])?);
    rt::gset(n::G__the_thing_asked, rt::def(&SIG__the_thing_asked, vec![], self::_the_thing_asked));
    rt::gset(n::G__JUDGES_THE_THING, rt::pattern(rt::k(K + 615), &V::Int(2))?);
    rt::gset(n::G__ADVISES_THE_THING, rt::pattern(rt::k(K + 616), &V::Int(2))?);
    rt::gset(n::G__SAYS_WHAT_IT_IS, rt::pattern(rt::k(K + 617), &V::Int(2))?);
    rt::gset(n::G__A_DOING, rt::pattern(rt::k(K + 618), &V::Int(2))?);
    rt::gset(n::G__PUTS_THE_THING_TO_USE, rt::pattern(rt::k(K + 619), &V::Int(2))?);
    rt::gset(n::G__uses_the_thing, rt::def(&SIG__uses_the_thing, vec![], self::_uses_the_thing));
    rt::gset(n::G__defines_the_thing, rt::def(&SIG__defines_the_thing, vec![], self::_defines_the_thing));
    rt::gset(n::G__name_words, rt::def(&SIG__name_words, vec![], self::_name_words));
    rt::gset(n::G__long_enough_a_name, rt::def(&SIG__long_enough_a_name, vec![V::Undef, V::Int(3)], self::_long_enough_a_name));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__names_the_subject, rt::def(&SIG__names_the_subject, vec![], self::_names_the_subject));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G__opens_on_the_lines_verb, rt::def(&SIG__opens_on_the_lines_verb, vec![], self::_opens_on_the_lines_verb));
    rt::gset(n::G__trimmed, rt::def(&SIG__trimmed, vec![], self::_trimmed));
    rt::gset(n::G__the_pair_up, rt::def(&SIG__the_pair_up, vec![], self::_the_pair_up));
    rt::gset(n::G__a_side_said_in_the_reply, rt::def(&SIG__a_side_said_in_the_reply, vec![], self::_a_side_said_in_the_reply));
    rt::gset(n::G__the_side_wins, rt::def(&SIG__the_side_wins, vec![], self::_the_side_wins));
    rt::gset(n::G__names_a_side, rt::def(&SIG__names_a_side, vec![], self::_names_a_side));
    rt::gset(n::G__SIDE_EMPTY, rt::b(B::frozenset, &[rt::k(K + 620).clone()], &[])?);
    rt::gset(n::G__a_side_word_is_named, rt::def(&SIG__a_side_word_is_named, vec![], self::_a_side_word_is_named));
    rt::gset(n::G__initials_named, rt::def(&SIG__initials_named, vec![], self::_initials_named));
    rt::gset(n::G__names_both_sides, rt::def(&SIG__names_both_sides, vec![], self::_names_both_sides));
    rt::gset(n::G__the_job_named, rt::def(&SIG__the_job_named, vec![], self::_the_job_named));
    rt::gset(n::G_PATH_THEN_VERB, rt::pattern(rt::k(K + 621), &V::Int(2))?);
    rt::gset(n::G_GARDEN, rt::pattern(rt::k(K + 622), &V::Int(2))?);
    rt::gset(n::G_DOES_NOT_ANYWHERE, rt::pattern(rt::k(K + 623), &V::Int(2))?);
    rt::gset(n::G_NOT_A_STEP_BUT_REASSURANCE, rt::pattern(rt::k(K + 624), &V::Int(2))?);
    rt::gset(n::G__a_step_told_as_what_not_to_do, rt::def(&SIG__a_step_told_as_what_not_to_do, vec![], self::_a_step_told_as_what_not_to_do));
    rt::gset(n::G__STEPS_IN, rt::g_checked(n::G__steps_in, "_steps_in")?);
    rt::gset(n::G__steps_in, rt::def(&SIG__steps_in_2, vec![], self::_steps_in_2));
    rt::gset(n::G_SAID_WORDS, rt::pattern(rt::k(K + 625), &V::Int(2))?);
    rt::gset(n::G__words_handed_over, rt::def(&SIG__words_handed_over, vec![], self::_words_handed_over));
    rt::gset(n::G__MONEY, rt::k(K + 626).clone());
    rt::gset(n::G_MONEY_RATE, rt::pattern(&rt::add(&rt::g_checked(n::G__MONEY, "_MONEY")?, rt::k(K + 627))?, &V::Int(2))?);
    rt::gset(n::G__a_money_rate, rt::def(&SIG__a_money_rate, vec![], self::_a_money_rate));
    rt::gset(n::G__without_a_money_rate, rt::def(&SIG__without_a_money_rate, vec![], self::_without_a_money_rate));
    rt::gset(n::G_A_QUANTITY_ASK, rt::pattern(rt::k(K + 628), &V::Int(2))?);
    rt::gset(n::G__A_QUANTITY_NUMBER, rt::k(K + 629).clone());
    rt::gset(n::G__A_QUANTITY_UNIT, rt::k(K + 630).clone());
    rt::gset(n::G__A_QUANTITY_RELATION, rt::k(K + 631).clone());
    rt::gset(n::G__A_FIGURE_AGAINST_THE_STANDARD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 632), &rt::g_checked(n::G__A_QUANTITY_NUMBER, "_A_QUANTITY_NUMBER")?)?, rt::k(K + 633 /* [\\s-]*(?: */))?, &rt::g_checked(n::G__A_QUANTITY_NUMBER, "_A_QUANTITY_NUMBER")?)?, rt::k(K + 634 /* [\\s-]*)?-?\\s* */))?, &rt::g_checked(n::G__A_QUANTITY_UNIT, "_A_QUANTITY_UNIT")?)?, rt::k(K + 635))?, &rt::g_checked(n::G__A_QUANTITY_RELATION, "_A_QUANTITY_RELATION")?)?, rt::k(K + 90 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_figure_against_the_standard, rt::def(&SIG__the_figure_against_the_standard, vec![], self::_the_figure_against_the_standard));
    rt::gset(n::G_VERDICT_AFTER_A_FIGURE, rt::pattern(rt::k(K + 636), &V::Int(2))?);
    rt::gset(n::G__a_figure_then_the_verdict, rt::def(&SIG__a_figure_then_the_verdict, vec![], self::_a_figure_then_the_verdict));
    rt::gset(n::G_AN_INSTRUCTION, rt::pattern(rt::k(K + 637), &V::Int(2))?);
    rt::gset(n::G_CONTRACTION_OPENER, rt::pattern(rt::k(K + 638 /* ^[A-Za-z]+['\\u2019](?:s|re|ll|ve|d|m)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_WELL_WISHING, rt::pattern(rt::k(K + 639), &V::Int(2))?);
    rt::gset(n::G_A_SUBORDINATE_FRAGMENT, rt::pattern(rt::k(K + 640), &V::Int(2))?);
    rt::gset(n::G_NOT_AN_OPENER, rt::b(B::frozenset, &[rt::k(K + 641).clone()], &[])?);
    rt::gset(n::G_HALF_A_UNIT, rt::pattern(rt::k(K + 642), &V::Int(2))?);
    rt::gset(n::G__opens_on_a_job_to_do, rt::def(&SIG__opens_on_a_job_to_do, vec![], self::_opens_on_a_job_to_do));
    rt::gset(n::G__steps_by_the_verb_list, rt::g_checked(n::G__steps, "_steps")?);
    rt::gset(n::G__steps, rt::def(&SIG__steps_2, vec![V::Undef, rt::k(K + 13 /*  */).clone()], self::_steps_2));
    let w286 = rt::g_checked(n::G__steps, "_steps")?;
    rt::set_index(&rt::g_checked(n::G__CHECKS, "_CHECKS")?, &rt::g_checked(n::G_STEPS, "STEPS")?, w286)?;
    rt::gset(n::G__CLEAR, V::tuple({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&rt::g_checked(n::G__CLEAR, "_CLEAR")?)? {
    let u289 = rt::unpack(&x288, 2)?;
    let v_want = u289[0].clone();
    let v_check = u289[1].clone();
    l287.push(if rt::eq(&v_want, &rt::g_checked(n::G_STEPS, "STEPS")?) { V::tuple(vec![v_want.clone(), rt::g_checked(n::G__steps, "_steps")?]) } else { V::tuple(vec![v_want.clone(), v_check.clone()]) });
    }
l287 }));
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
