//! Generated from `bot/compose/verdict.py` by tools/py2rs.py.
//!
//! A bare yes/no question about the thing the bot just explained, answered from that answer.
//!
//! "I think my knee clicks going up the stairs" gets the harmless-or-not answer. Then "is that
//! bad" arrives, and the bot says "Alright then — good luck with it.": the person asked whether
//! what it just told them matters, and the reply hands them the door. "is that normal" is worse
//! still, because it gets "I'm not sure about that one — a search", which disowns the very thing
//! the bot explained two seconds ago.
//!
//! The answer is already in the bot's own last line, so this reads it. Three shapes come out of
//! that reading, and each has its own pool:
//!
//! - the reply called the thing ordinary ("usually harmless", "that is normal") -> say no, and say
//!   what would change the answer;
//! - the reply said to get someone in, with no condition on it -> say yes;
//! - the reply gave a job to do and a "if it carries on, get someone in" after it -> say it is a
//!   job rather than a danger, and point at the condition.
//!
//! Nothing is invented about the subject: every line says what the previous answer already said,
//! and what would change it. It stands aside for anything that is not bare ("is my knee normal"
//! names its own subject and belongs to the knowledge base), for a previous turn that was not a
//! knowledge answer (a safety line's referral is not a verdict to re-read, and "should i be
//! worried" after one must not be told "no"), for a previous turn with no verdict in it, and for
//! its own answers, so a person asking twice does not get the same sentence twice.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 116;
const K: u32 = 9015;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10023;
    pub const G_again_reply: u32 = 10024;
    pub const G_normalise: u32 = 10025;
    pub const G_A_STEP_ASK: u32 = 10026;
    pub const G_pick: u32 = 10027;
    pub const G_why: u32 = 10028;
    pub const G_healing: u32 = 10029;
    pub const G__reads_as_good_news: u32 = 10030;
    pub const G__a_thing_stopped: u32 = 10031;
    pub const G_BARE: u32 = 10032;
    pub const G_HOW_MANY_PEOPLE: u32 = 10033;
    pub const G_DENIES: u32 = 10034;
    pub const G_HARMLESS: u32 = 10035;
    pub const G_SAYS_NORMAL: u32 = 10036;
    pub const G_REASSURE: u32 = 10037;
    pub const G_CARE: u32 = 10038;
    pub const G_CONDITIONAL: u32 = 10039;
    pub const G_CONDITIONAL_AFTER: u32 = 10040;
    pub const G_HARD_NEWS_LINES: u32 = 10041;
    pub const G_HARD_NEWS: u32 = 10042;
    pub const G_SYMPATHY: u32 = 10043;
    pub const G_COMPARATIVE: u32 = 10044;
    pub const G_URGENT_TIME: u32 = 10045;
    pub const G_A_SYMPTOM_WORD: u32 = 10046;
    pub const G_A_PERSON_THEY_KNOW: u32 = 10047;
    pub const G_A_RELATION_TROUBLE: u32 = 10048;
    pub const G_PERSON_ORDINARY: u32 = 10049;
    pub const G_PERSON_CALL: u32 = 10050;
    pub const G_NO_LINES: u32 = 10051;
    pub const G_BOTH_LINES: u32 = 10052;
    pub const G_DO_LINES: u32 = 10053;
    pub const G_FIX_ASKED_LINES: u32 = 10054;
    pub const G_FIX_ASKED_NOW_LINES: u32 = 10055;
    pub const G_A_WAIT_IN_THE_STEP: u32 = 10056;
    pub const G__ASKS_ABOUT_A_STEP: u32 = 10057;
    pub const G__ASKS_FOR_THE_STEP: u32 = 10058;
    pub const G__A_FIX_WORD: u32 = 10059;
    pub const G_NOT_A_STEP_TO_WATCH: u32 = 10060;
    pub const G_NOT_A_STEP_TO_WATCH_WORDS: u32 = 10061;
    pub const G__a_job_somewhere: u32 = 10062;
    pub const G_the_fix_asked: u32 = 10063;
    pub const G_CONDITION_LINES: u32 = 10064;
    pub const G_GRIEF_FLOOR_LINES: u32 = 10065;
    pub const G_MET_CONDITION_LINES: u32 = 10066;
    pub const G_WHEN_ASK: u32 = 10067;
    pub const G_WORRYING_ASK: u32 = 10068;
    pub const G_WHEN_LINES: u32 = 10069;
    pub const G_WHEN_CALL_LINES: u32 = 10070;
    pub const G_NEEDS_A_CALL: u32 = 10071;
    pub const G__LIST_JOIN: u32 = 10072;
    pub const G__the_list_before_the_call: u32 = 10073;
    pub const G_CALLS_FOR: u32 = 10074;
    pub const G_IS_A_NUMBER: u32 = 10075;
    pub const G__the_call_and_its_reason: u32 = 10076;
    pub const G__NOT_A_SIGN_WORD: u32 = 10077;
    pub const G__the_sign_words: u32 = 10078;
    pub const G__they_named_the_sign_themselves: u32 = 10079;
    pub const G__the_person_for: u32 = 10080;
    pub const G_A_PLAN: u32 = 10081;
    pub const G_A_HOW_TO_ASK: u32 = 10082;
    pub const G_A_DECISION_ASK: u32 = 10083;
    pub const G_SAID_YES: u32 = 10084;
    pub const G_METHOD_DOUBT: u32 = 10085;
    pub const G_A_CHECK_ASK: u32 = 10086;
    pub const G_A_THINKING_ABOUT: u32 = 10087;
    pub const G_METHOD_OK_LINES: u32 = 10088;
    pub const G_CHECK_WORKS_LINES: u32 = 10089;
    pub const G_CHECK_ONCE_LINES: u32 = 10090;
    pub const G_A_LENGTH_IN_THE_ANSWER: u32 = 10091;
    pub const G_CHECK_WATCH_LINES: u32 = 10092;
    pub const G__BODY_PARTS: u32 = 10093;
    pub const G__SYMPTOM_WORDS: u32 = 10094;
    pub const G__A_BODY_WORD: u32 = 10095;
    pub const G__about_a_body: u32 = 10096;
    pub const G_CHECK_JOB_LINES: u32 = 10097;
    pub const G_ASKS_FINE: u32 = 10098;
    pub const G_ASKS_WRONG: u32 = 10099;
    pub const G_CHOICE_OK_LINES: u32 = 10100;
    pub const G_NOTHING_WARNED_LINES: u32 = 10101;
    pub const G_MONEY_TROUBLE_LINES: u32 = 10102;
    pub const G_MONEY_NOUN_WORDS: u32 = 10103;
    pub const G_MONEY_NOT_MET: u32 = 10104;
    pub const G_NOT_MONEY_PAY: u32 = 10105;
    pub const G_A_BODY_IN_THE_LINE: u32 = 10106;
    pub const G__A_NUMBER: u32 = 10107;
    pub const G__a_doubt_about_money: u32 = 10108;
    pub const G_MET_LINES: u32 = 10109;
    pub const G_FIGURE_LINES: u32 = 10110;
    pub const G_A_FIGURE_ASK: u32 = 10111;
    pub const G_MONEY_LINES: u32 = 10112;
    pub const G_MONEY_WORD: u32 = 10113;
    pub const G_A_FIGURE: u32 = 10114;
    pub const G_A_COMPARISON: u32 = 10115;
    pub const G__is_a_comparison: u32 = 10116;
    pub const G_JUST_AGE: u32 = 10117;
    pub const G_AGE_LINES: u32 = 10118;
    pub const G__a_figure_owed: u32 = 10119;
    pub const G_BODY_WORD: u32 = 10120;
    pub const G_SOMEONE_ELSE: u32 = 10121;
    pub const G_FEELING_FAMILY: u32 = 10122;
    pub const G_FEELING_DOUBT_LINES: u32 = 10123;
    pub const G_ASKS_NORMAL: u32 = 10124;
    pub const G_ASKS_OK: u32 = 10125;
    pub const G_OK_LINES: u32 = 10126;
    pub const G_ORDINARY_NORMAL: u32 = 10127;
    pub const G_CARE_NORMAL: u32 = 10128;
    pub const G_CARE_NORMAL_UNKNOWABLE: u32 = 10129;
    pub const G_CARE_NOW: u32 = 10130;
    pub const G_CARE_NOW_NORMAL: u32 = 10131;
    pub const G_DO_NORMAL: u32 = 10132;
    pub const G_CONDITION_NORMAL: u32 = 10133;
    pub const G_NOTHING_WARNED_NORMAL: u32 = 10134;
    pub const G_YES_LINES: u32 = 10135;
    pub const G_A_THING_THEY_OWN: u32 = 10136;
    pub const G_A_BODY_WORD: u32 = 10137;
    pub const G_THING_ORDINARY: u32 = 10138;
    pub const G_THING_CALL: u32 = 10139;
    pub const G_BACKSTOP_LINES: u32 = 10140;
    pub const G_PEOPLE_CARE: u32 = 10141;
    pub const G_FLOOR_LINES: u32 = 10142;
    pub const G_NEUTRAL_ASK_LINES: u32 = 10143;
    pub const G_A_PLAN_DOUBT_LINES: u32 = 10144;
    pub const G_SOON_LINES: u32 = 10145;
    pub const G_HELPED_LINES: u32 = 10146;
    pub const G_WORRIED_ASK: u32 = 10147;
    pub const G_HELPED: u32 = 10148;
    pub const G_YES_SAID_LINES: u32 = 10149;
    pub const G_THROW_AWAY: u32 = 10150;
    pub const G_NOT_TOLD_TO: u32 = 10151;
    pub const G_ONE_OPTION: u32 = 10152;
    pub const G_TESTING: u32 = 10153;
    pub const G_THROW_AWAY_LINES: u32 = 10154;
    pub const G_TEST_LINES: u32 = 10155;
    pub const G_STATED_NO: u32 = 10156;
    pub const G_NO_STATED_LINES: u32 = 10157;
    pub const G_ENOUGH_ASK: u32 = 10158;
    pub const G_STATED_ENOUGH: u32 = 10159;
    pub const G_ENOUGH_STATED_LINES: u32 = 10160;
    pub const G_STOP_DOING: u32 = 10161;
    pub const G_DANGER: u32 = 10162;
    pub const G_NEGATED: u32 = 10163;
    pub const G_AGAIN: u32 = 10164;
    pub const G__FILLER: u32 = 10165;
    pub const G__LEAD_FILLER: u32 = 10166;
    pub const G__FILL: u32 = 10167;
    pub const G_STEP: u32 = 10168;
    pub const G_SPEAK_VERBS: u32 = 10169;
    pub const G_SPEAK_UP: u32 = 10170;
    pub const G_EMERGENCY_CALL: u32 = 10171;
    pub const G_SEE: u32 = 10172;
    pub const G_HOW_TO: u32 = 10173;
    pub const G_DOING_WITH_NO_OBJECT: u32 = 10174;
    pub const G_KNOWING_DOING: u32 = 10175;
    pub const G_TIPS_AGAIN: u32 = 10176;
    pub const G_ONE_THING_ADVERB: u32 = 10177;
    pub const G__ONE_THING_ADVERB: u32 = 10178;
    pub const G_A_HOW_ASK: u32 = 10179;
    pub const G_ONE_THING: u32 = 10180;
    pub const G_AFTER: u32 = 10181;
    pub const G_SPLIT: u32 = 10182;
    pub const G_THEN_OPEN: u32 = 10183;
    pub const G_REFER: u32 = 10184;
    pub const G_NAMES_A_CLINICIAN: u32 = 10185;
    pub const G_DECLARATIVE_REFERRAL: u32 = 10186;
    pub const G_WHEN: u32 = 10187;
    pub const G_HANGING: u32 = 10188;
    pub const G_IMPERATIVES: u32 = 10189;
    pub const G_LIST_STEP_LINES: u32 = 10190;
    pub const G_STEP_LINES: u32 = 10191;
    pub const G_STEP_DETAIL_LINES: u32 = 10192;
    pub const G_FIRST_ITSELF: u32 = 10193;
    pub const G_STEP_ALREADY_FIRST_LINES: u32 = 10194;
    pub const G_SUBJECT_OPEN: u32 = 10195;
    pub const G_EXPLANATION_WORDS: u32 = 10196;
    pub const G__is_an_explanation: u32 = 10197;
    pub const G_STEP_ONE_LINES: u32 = 10198;
    pub const G_STEP_KEPT_LINES: u32 = 10199;
    pub const G_ALSO_LINES: u32 = 10200;
    pub const G_ASKS_THEM: u32 = 10201;
    pub const G_ONE_TURN_LINES: u32 = 10202;
    pub const G_ONE_TURN_PLAIN_LINES: u32 = 10203;
    pub const G_ALL_OF_IT_LINES: u32 = 10204;
    pub const G_QUESTION_BACK_LINES: u32 = 10205;
    pub const G_ASKED_FIRST_LINES: u32 = 10206;
    pub const G_OFFER_TAKEN_LINES: u32 = 10207;
    pub const G_SEE_NOW_LINES: u32 = 10208;
    pub const G_SEE_ANYWAY_LINES: u32 = 10209;
    pub const G_SEE_STATED_LINES: u32 = 10210;
    pub const G_NOTHING_LINES: u32 = 10211;
    pub const G_SEE_NONE_LINES: u32 = 10212;
    pub const G_POOLS: u32 = 10213;
    pub const G_OWN_LINES: u32 = 10214;
    pub const G__own_pattern: u32 = 10215;
    pub const G_OWN_PATTERN: u32 = 10216;
    pub const G__ACK_PATTERN: u32 = 10217;
    pub const G_ECHO_WORDS: u32 = 10218;
    pub const G_takes_a_fact_back: u32 = 10219;
    pub const G__say: u32 = 10220;
    pub const G__a_report_line: u32 = 10221;
    pub const G__flat: u32 = 10222;
    pub const G_READABLE: u32 = 10223;
    pub const G_UNREADABLE: u32 = 10224;
    pub const G_COMPOSED: u32 = 10225;
    pub const G_RULED_BY_THE_COMPOSER: u32 = 10226;
    pub const G_rules_on_the_doubt: u32 = 10227;
    pub const G_RUN: u32 = 10228;
    pub const G__WORD: u32 = 10229;
    pub const G__AFTER_A_NOUN: u32 = 10230;
    pub const G_opens_on_a_job: u32 = 10231;
    pub const G_carries_the_answer: u32 = 10232;
    pub const G_PUNT_START: u32 = 10233;
    pub const G_PUNT_OFFER: u32 = 10234;
    pub const G_PUNT_CHAT: u32 = 10235;
    pub const G__a_punt: u32 = 10236;
    pub const G__skip_the_derived: u32 = 10237;
    pub const G_answers_the_ask: u32 = 10238;
    pub const G__the_news_just_before: u32 = 10239;
    pub const G__last_reply: u32 = 10240;
    pub const G_ECHO_FILLER: u32 = 10241;
    pub const G__words: u32 = 10242;
    pub const G__is_an_echo: u32 = 10243;
    pub const G_RECAP_FILLER: u32 = 10244;
    pub const G__is_a_recap: u32 = 10245;
    pub const G__last_line_that_named_a_call: u32 = 10246;
    pub const G_URGENT_CALL: u32 = 10247;
    pub const G__a_call_for_now: u32 = 10248;
    pub const G_EMERGENCY_ORDER: u32 = 10249;
    pub const G_EMERGENCY_CALL_OPEN: u32 = 10250;
    pub const G__the_call_sentence: u32 = 10251;
    pub const G__last_person_line: u32 = 10252;
    pub const G__the_worst_thing_they_said: u32 = 10253;
    pub const G__as_written: u32 = 10254;
    pub const G__a_thing_they_own: u32 = 10255;
    pub const G__a_person_they_know: u32 = 10256;
    pub const G__the_line_behind: u32 = 10257;
    pub const G__the_plan_they_brought: u32 = 10258;
    pub const G_A_CHECK_ON_A_PLAN_LINES: u32 = 10259;
    pub const G_A_CHECK_ON_A_PLAN: u32 = 10260;
    pub const G_CONSIDERING: u32 = 10261;
    pub const G__considering: u32 = 10262;
    pub const G__the_last_line_was_mine: u32 = 10263;
    pub const G__last_module: u32 = 10264;
    pub const G_OWN_DOING: u32 = 10265;
    pub const G_CAN_HURT: u32 = 10266;
    pub const G_NAMES_A_TRADE: u32 = 10267;
    pub const G_A_KEEP_OR_STOP: u32 = 10268;
    pub const G_THE_PLAN_CAN_HURT_LINES: u32 = 10269;
    pub const G__the_plan_can_hurt: u32 = 10270;
    pub const G__the_answer_already_warned: u32 = 10271;
    pub const G__a_plan_doubt: u32 = 10272;
    pub const G__about_the_person: u32 = 10273;
    pub const G__own_doing: u32 = 10274;
    pub const G__a_plan_or_a_choice: u32 = 10275;
    pub const G__good_news: u32 = 10276;
    pub const G_OVER_VERB: u32 = 10277;
    pub const G_STILL_GOING: u32 = 10278;
    pub const G__an_event_that_is_over: u32 = 10279;
    pub const G__nothing_to_be_long_about: u32 = 10280;
    pub const G__first: u32 = 10281;
    pub const G__a_throw_away: u32 = 10282;
    pub const G_SIGN: u32 = 10283;
    pub const G_ASKING_HOW_TO_TELL: u32 = 10284;
    pub const G__the_person_line: u32 = 10285;
    pub const G__said_no: u32 = 10286;
    pub const G__said_enough: u32 = 10287;
    pub const G__the_person_gave_the_sign: u32 = 10288;
    pub const G_LATER_CONDITION: u32 = 10289;
    pub const G_TRADE: u32 = 10290;
    pub const G__care_for_now: u32 = 10291;
    pub const G__sentence_at: u32 = 10292;
    pub const G__behind_a_description: u32 = 10293;
    pub const G__not_fenced: u32 = 10294;
    pub const G_NEGATED_BEFORE: u32 = 10295;
    pub const G__said_without_a_not: u32 = 10296;
    pub const G__first_positive: u32 = 10297;
    pub const G__unconditional_care: u32 = 10298;
    pub const G__the_fence_is_met: u32 = 10299;
    pub const G_A_FREQUENCY_SAID: u32 = 10300;
    pub const G_A_FREQUENCY_ASKED: u32 = 10301;
    pub const G__a_frequency_already_said: u32 = 10302;
    pub const G__condition_after_care: u32 = 10303;
    pub const G_TIME_NOW: u32 = 10304;
    pub const G_CONDITION_CLAUSE: u32 = 10305;
    pub const G__cut_condition: u32 = 10306;
    pub const G__first_sentence_end: u32 = 10307;
    pub const G__told_to_act: u32 = 10308;
    pub const G__referral: u32 = 10309;
    pub const G_GO_FROM: u32 = 10310;
    pub const G__a_plain_go: u32 = 10311;
    pub const G__opening: u32 = 10312;
    pub const G_FENCED_IN_SENTENCE: u32 = 10313;
    pub const G_THING_WORDS: u32 = 10314;
    pub const G__the_thing: u32 = 10315;
    pub const G__referral_about_the_thing: u32 = 10316;
    pub const G__echoes_the_person: u32 = 10317;
    pub const G__kept_step: u32 = 10318;
    pub const G__only_a_verdict: u32 = 10319;
    pub const G__the_line_just_given: u32 = 10320;
    pub const G__the_answer_before_that: u32 = 10321;
    pub const G__word_runs: u32 = 10322;
    pub const G__says_it_again: u32 = 10323;
    pub const G__already_asked_for_a_step: u32 = 10324;
    pub const G__the_referral_sentence: u32 = 10325;
    pub const G__the_line_is_the_threshold: u32 = 10326;
    pub const G__most_of_the_line: u32 = 10327;
    pub const G__step: u32 = 10328;
    pub const G_A_STATEMENT: u32 = 10329;
    pub const G_TARGET_SHAPE: u32 = 10330;
    pub const G__listed: u32 = 10331;
    pub const G_TRIM: u32 = 10332;
    pub const G_TRIM_INSTRUMENT: u32 = 10333;
    pub const G_CONTRAST: u32 = 10334;
    pub const G_STEP_WORDS: u32 = 10335;
    pub const G_LONG_STEP_WORDS: u32 = 10336;
    pub const G_STEP_LONG: u32 = 10337;
    pub const G_COPULA: u32 = 10338;
    pub const G_DETAIL_STATEMENT: u32 = 10339;
    pub const G_CONDITIONAL_OPEN: u32 = 10340;
    pub const G_ABOUT_THE_TALK: u32 = 10341;
    pub const G__cut_on: u32 = 10342;
    pub const G_NEGATIVE_OPEN: u32 = 10343;
    pub const G_HELPS: u32 = 10344;
    pub const G_HEAD_REFUSES: u32 = 10345;
    pub const G_DESCRIBES: u32 = 10346;
    pub const G__shorten: u32 = 10347;
    pub const G_CONTINUES: u32 = 10348;
    pub const G_ORDER_CONTINUES: u32 = 10349;
    pub const G_FRAME_AND: u32 = 10350;
    pub const G__cut_at_a_join: u32 = 10351;
    pub const G__first_clause: u32 = 10352;
    pub const G_QUESTION_FRAME: u32 = 10353;
    pub const G_OFFER_QUESTION: u32 = 10354;
    pub const G__an_offer_is_waiting: u32 = 10355;
    pub const G__INVITATION: u32 = 10356;
    pub const G_THE_PLEA: u32 = 10357;
    pub const G_AN_OFFER: u32 = 10358;
    pub const G__after_a_comfort_line: u32 = 10359;
    pub const G__A_DASH: u32 = 10360;
    pub const G__AN_OPENER: u32 = 10361;
    pub const G__the_question_asked: u32 = 10362;
    pub const G__ends_on_a_question: u32 = 10363;
    pub const G__is_a_question: u32 = 10364;
    pub const G__steps: u32 = 10365;
    pub const G__doing_word: u32 = 10366;
    pub const G__action_count: u32 = 10367;
    pub const G__no_hanging_end: u32 = 10368;
    pub const G_CONDITION_VERBS: u32 = 10369;
    pub const G_CONDITION_HANGING: u32 = 10370;
    pub const G_REFER_VERB: u32 = 10371;
    pub const G_RESTATED: u32 = 10372;
    pub const G_RELATIVE: u32 = 10373;
    pub const G__described_clause: u32 = 10374;
    pub const G__in_a_described_clause: u32 = 10375;
    pub const G__a_described_condition: u32 = 10376;
    pub const G__an_if_that_is_a_condition: u32 = 10377;
    pub const G_LOOK_AND_SEE: u32 = 10378;
    pub const G__a_judgement_fence: u32 = 10379;
    pub const G__after_the_if: u32 = 10380;
    pub const G__when: u32 = 10381;
    pub const G_JUDGED_REFERRAL: u32 = 10382;
    pub const G_STATES_A_REFERRAL: u32 = 10383;
    pub const G_NAMES_NOTHING: u32 = 10384;
    pub const G_STATED_LONGEST: u32 = 10385;
    pub const G__stated_before_the_judgement: u32 = 10386;
    pub const G__stated_referral: u32 = 10387;
    pub const G_DOING: u32 = 10388;
    pub const G__danger: u32 = 10389;
    pub const G__a_how_to: u32 = 10390;
    pub const G__round_robin: u32 = 10391;
    pub const G__says_what_it_is: u32 = 10392;
    pub const G_LONG_SPAN: u32 = 10393;
    pub const G_HEDGE_SPAN: u32 = 10394;
    pub const G__the_line_it_answered: u32 = 10395;
    pub const G__past_the_timescale: u32 = 10396;
    pub const G__subject_words: u32 = 10397;
    pub const G__the_span_further_up: u32 = 10398;
    pub const G_FENCE_FILLER: u32 = 10399;
    pub const G__stems: u32 = 10400;
    pub const G__the_fence_is_their_own_line: u32 = 10401;
    pub const G_LOSS_WORDS: u32 = 10402;
    pub const G_MOOD: u32 = 10403;
    pub const G__a_mood: u32 = 10404;
    pub const G__about_a_death: u32 = 10405;
    pub const G__the_last_person_lines: u32 = 10406;
    pub const G_ADVICE_OK_LINES: u32 = 10407;
    pub const G_ASKED_FOR_A_CALL: u32 = 10408;
    pub const G__a_job_to_do: u32 = 10409;
    pub const G__the_advice_itself: u32 = 10410;
    pub const G_A_REFUSAL: u32 = 10411;
    pub const G__an_ask_for_a_call: u32 = 10412;
    pub const G__a_fix_with_no_warning: u32 = 10413;
    pub const G_DIRECTED_LINES: u32 = 10414;
    pub const G_OWED_LINES: u32 = 10415;
    pub const G_OWED: u32 = 10416;
    pub const G__somebody_owes_them: u32 = 10417;
    pub const G__a_reading_of_the_feeling: u32 = 10418;
    pub const G__care_pool: u32 = 10419;
    pub const G__the_knowledge_has_this: u32 = 10420;
    pub const G_a_check_on_the_reply: u32 = 10421;
    pub const G__an_amount_asked: u32 = 10422;
    pub const G__the_last_thing_said_is_a_nod: u32 = 10423;
    pub const G__a_check_on_the_method: u32 = 10424;
    pub const G_A_DOUBT_ABOUT_THE_THING: u32 = 10425;
    pub const G_reply_for: u32 = 10426;
    pub const G_HANDED_BACK_LINES: u32 = 10427;
    pub const G__A_RANGE_OF_ITS_OWN: u32 = 10428;
    pub const G__A_REFERRAL_OUT: u32 = 10429;
    pub const G__A_STOP: u32 = 10430;
    pub const G__the_referral_it_closed_on: u32 = 10431;
    pub const G__the_range_it_gave: u32 = 10432;
    pub const G__STEP_OPENERS: u32 = 10433;
    pub const G__an_instruction_and_nothing_else: u32 = 10434;
    pub const G_ASKED_THEM_LINES: u32 = 10435;
    pub const G_A_WORRY_IN_THE_LINE: u32 = 10436;
    pub const G__AN_OFFER: u32 = 10437;
    pub const G__the_floor_asked_them_something: u32 = 10438;
    pub const G__a_feeling_of_their_own: u32 = 10439;
    pub const G_HAND_OVER_WORDS: u32 = 10440;
    pub const G__the_other_thing_in_the_answer: u32 = 10441;
    pub const G__step_sentence: u32 = 10442;
    pub const G__up_to_a_break: u32 = 10443;
    pub const G__an_instruction_sentence: u32 = 10444;
    pub const G__the_answer_under_a_frame: u32 = 10445;
    pub const G_FRONT_LEAD: u32 = 10446;
    pub const G_FRONT_THIS: u32 = 10447;
    pub const G_FRONT_WHEN: u32 = 10448;
    pub const G_FRONT_SUBJECT_WORDS: u32 = 10449;
    pub const G__the_front_names_what_is_in_hand: u32 = 10450;
    pub const G_next_step: u32 = 10451;
}


/// True when any clause of a reply is an instruction, not only the first one.
///
/// `opens_on_a_job` reads the opening because a bare "what do i do" wants the reply that starts
/// with the job. The step a follow-up points at is not always the opening one: the boiler answer
/// that ends "..." / "ok and what about the radiators, they're cold at the top" answers with
/// "Radiators that are hot at the bottom and cold at the top have air in them: open the bleed
/// valve at the top with a radiator key ...", which opens on a fact and carries its job after
/// the colon. "and does that fix the pressure too" after it still means the bleeding, so the
/// job has to be read wherever it is in the line.
pub fn _a_job_somewhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    v_flat = self::_flat(&[v_reply.clone()])?;
    if !rt::truthy(&v_flat) {
        return Ok(V::Bool(false));
    }
    'l2: for x1 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* [:;.!?]|,?\\s+and\\s+ */).clone(), v_flat.clone()], &[])?)? {
        v_clause = x1;
        v_words = rt::method(&rt::g(n::G__WORD), "findall", &[rt::method(&v_clause, "strip", &[rt::k(K + 1 /*  ,- */).clone()], &[])?], &[])?;
        if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_IMPERATIVES), &rt::index(&v_words, &V::Int(0))?)?) {
            continue 'l2;
        }
        if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 2), &rt::index(&v_words, &V::Int(1))?)?) {
            continue 'l2;
        }
        if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G__AFTER_A_NOUN), &rt::index(&v_words, &V::Int(1))?)?) {
            continue 'l2;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_job_somewhere: rt::Sig = rt::Sig { name: "_a_job_somewhere", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A line for "and does that fix the pressure too", or "" when the line is not that ask.
///
/// Read by the chat module: the step was given a turn ago and the question is whether doing it
/// is the fix. Two things have to hold, and each of them is a way of leaving the turn alone:
///
/// * the last thing the bot said opens on a job (`opens_on_a_job`) - there is a step for "that"
///   to point at, and the person has already read it;
/// * the line is short and asks about fixing - a long line brings its own subject, and a line
///   that asks what to do next, how long it takes or why it happens is another question that
///   the answers entry or the verdict line answers better.
pub fn the_fix_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    v_flat = self::_flat(&[v_clean.clone()])?;
    if !rt::truthy(&v_flat) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_words = rt::split(&v_flat)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(10))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__ASKS_ABOUT_A_STEP), "search", &[v_flat.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__A_FIX_WORD), "search", &[v_flat.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_THE_STEP), "match", &[v_flat.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = self::_last_reply(&[v_memory.clone(), V::Bool(false), V::Bool(false)])?;
    if (!rt::truthy(&v_last) || !(rt::truthy(&self::opens_on_a_job(&[v_last.clone()])?) || rt::truthy(&self::_a_job_somewhere(&[v_last.clone()])?))) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_NOT_A_STEP_TO_WATCH), &rt::lower(&rt::str(&{ let o3 = rt::get(&{ let o5 = rt::get(&v_memory, rt::k(K + 4 /* last_answer */))?; if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* domain */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } }))?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STEP_TO_WATCH_WORDS), "search", &[v_last.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WAIT_IN_THE_STEP), "search", &[v_last.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_FIX_ASKED_LINES), v_memory.clone(), v_flat.clone()], &[])?);
    }
    return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_FIX_ASKED_NOW_LINES), v_memory.clone(), v_flat.clone()], &[])?);
}
static SIG_the_fix_asked: rt::Sig = rt::Sig { name: "the_fix_asked", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// "A leg he won't put weight on, a swelling, or ..." - the answer's own list of signs.
pub fn _the_list_before_the_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_m = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    v_best = rt::k(K + 3 /*  */).clone();
    'l8: for x6 in rt::iter(&rt::method(&rt::g(n::G_NEEDS_A_CALL), "finditer", &[rt::str(&{ let o7 = v_said.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_m = x6;
        v_part = rt::method(&rt::g(n::G__LIST_JOIN), "sub", &[rt::k(K + 3 /*  */).clone(), rt::method(&rt::method(&v_m, "group", &[rt::k(K + 6 /* list */).clone()], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?], &[])?;
        v_part = rt::method(&v_part, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
        v_words = rt::split(&v_part)?;
        if ({ let c9_0 = V::Int(3); let c9_1 = V::int(rt::len(&v_words)?); rt::le(&c9_0, &c9_1)? && { let c9_2 = V::Int(24); rt::le(&c9_1, &c9_2)? } } && rt::gt(&V::int(rt::len(&v_part)?), &V::int(rt::len(&v_best)?))?) {
            v_best = v_part.clone();
        }
    }
    if (rt::truthy(&v_best) && rt::contains(rt::k(K + 8), &rt::index(&rt::split(&v_best)?, &V::Int(0))?)?) {
        v_best = rt::add(&rt::lower(&rt::index(&v_best, &V::Int(0))?)?, &rt::slice(&v_best, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_best.clone());
}
static SIG__the_list_before_the_call: rt::Sig = rt::Sig { name: "_the_list_before_the_call", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's own "see a GP for X" and "X is 111 today", said as one clause, or "".
///
/// Only for the "when should i worry" ask, which wants the answer's condition and never a
/// verdict on the thing. Two at most: a card listing more than two calls has written a
/// paragraph, and half of a paragraph read back is worse than the pool.
pub fn _the_call_and_its_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_m = V::Undef;
    let mut v_sign = V::Undef;
    let mut v_said_signs = V::Undef;
    let mut v__ = V::Undef;
    let mut v_who = V::Undef;
    let mut v_clause = V::Undef;
    v_found = V::list(vec![]);
    'l12: for x10 in rt::iter(&rt::method(&rt::g(n::G_CALLS_FOR), "finditer", &[rt::str(&{ let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_m = x10;
        v_sign = self::_no_hanging_end(&[rt::method(&rt::method(&v_m, "group", &[rt::k(K + 6 /* list */).clone()], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?])?;
        if !{ let c13_0 = V::Int(2); let c13_1 = V::int(rt::len(&rt::split(&v_sign)?)?); rt::le(&c13_0, &c13_1)? && { let c13_2 = V::Int(20); rt::le(&c13_1, &c13_2)? } } {
            continue 'l12;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_m, "start", &[], &[])?, v_sign.clone(), self::_the_person_for(&[rt::method(&v_m, "group", &[rt::k(K + 9 /* who */).clone()], &[])?, rt::method(&v_m, "group", &[rt::k(K + 10 /* quick */).clone()], &[])?])?])], &[])?;
    }
    'l16: for x14 in rt::iter(&rt::method(&rt::g(n::G_IS_A_NUMBER), "finditer", &[rt::str(&{ let o15 = v_said.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_m = x14;
        v_sign = self::_no_hanging_end(&[rt::method(&rt::method(&v_m, "group", &[rt::k(K + 11 /* when */).clone()], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?])?;
        if !{ let c17_0 = V::Int(2); let c17_1 = V::int(rt::len(&rt::split(&v_sign)?)?); rt::le(&c17_0, &c17_1)? && { let c17_2 = V::Int(20); rt::le(&c17_1, &c17_2)? } } {
            continue 'l16;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_m, "start", &[], &[])?, v_sign.clone(), self::_the_person_for(&[rt::method(&v_m, "group", &[rt::k(K + 9 /* who */).clone()], &[])?, rt::method(&v_m, "group", &[rt::k(K + 10 /* quick */).clone()], &[])?])?])], &[])?;
    }
    v_said_signs = V::list(vec![]);
    'l19: for x18 in rt::iter(&rt::b(B::sorted, &[v_found.clone()], &[])?)? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 3)?;
        v__ = u20[0].clone();
        v_sign = u20[1].clone();
        v_who = u20[2].clone();
        if { let mut r21 = false;
        'g21: for x22 in rt::iter(&v_said_signs)? {
        let v_other = x22;
        if rt::contains(&v_other, &v_sign)? { r21 = true; break 'g21; }
        }
r21 } {
            continue 'l19;
        }
        v_said_signs = V::list({ let mut l23: Vec<V> = Vec::new();
        for x24 in rt::iter(&v_said_signs)? {
        let v_s = x24;
        if !!rt::contains(&v_sign, &v_s)? { continue; }
        l23.push(v_s.clone());
        }
l23 });
        let _ = rt::method(&v_said_signs, "append", &[if rt::truthy(&v_who) { rt::rem(rt::k(K + 12 /* %s (%s) */), &V::tuple(vec![v_sign.clone(), v_who.clone()]))? } else { v_sign.clone() }], &[])?;
        if rt::eq(&V::int(rt::len(&v_said_signs)?), &V::Int(2)) {
            break 'l19;
        }
    }
    if !rt::truthy(&v_said_signs) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_clause = rt::method(rt::k(K + 13 /* ;  */), "join", &[v_said_signs.clone()], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::lower(&rt::index(&v_clause, &V::Int(0))?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)? } else { v_clause.clone() });
}
static SIG__the_call_and_its_reason: rt::Sig = rt::Sig { name: "_the_call_and_its_reason", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The content words of the signs in the quoted call, without the calls themselves.
pub fn _the_sign_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_call = a[0].clone();
    let mut v_signs = V::Undef;
    v_signs = rt::b(B::re_sub, &[rt::k(K + 14 /* \\([^)]*\\) */).clone(), rt::k(K + 15 /*   */).clone(), rt::str(&{ let o25 = v_call.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(V::set({ let mut t26 = rt::Set::default();
    for x27 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&v_signs)?], &[])?)? {
    let v_w = x27;
    if !(rt::ge(&V::int(rt::len(&v_w)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__NOT_A_SIGN_WORD), &v_w)?) { continue; }
    let y26 = v_w.clone();
    rt::set_put(&mut t26, y26)?;
    }
t26 }));
}
static SIG__the_sign_words: rt::Sig = rt::Sig { name: "_the_sign_words", params: &["call"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own line already says the sign the call is for.
pub fn _they_named_the_sign_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_call = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = self::_the_sign_words(&[v_call.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_said = self::_flat(&[{ let o28 = self::_the_line_behind(&[v_memory.clone()])?; if rt::truthy(&o28) { o28 } else { rt::k(K + 3 /*  */).clone() } }])?;
    return Ok(V::Bool(rt::meets(&v_words, &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?)?));
}
static SIG__they_named_the_sign_themselves: rt::Sig = rt::Sig { name: "_they_named_the_sign_themselves", params: &["call", "memory"], positional: 2, vararg: false, kwarg: false };

/// "See a GP the same day" -> "a GP the same day"; "111 today" keeps its number.
pub fn _the_person_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_quick = a[1].clone();
    let mut v_trade = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_hurry = V::Undef;
    v_trade = rt::lower(&rt::strip(&{ let o29 = v_who.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 3 /*  */).clone() } })?)?;
    if !rt::truthy(&v_trade) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_trade = rt::method(&{ let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, rt::k(K + 17 /* gp */).clone(), rt::k(K + 18 /* GP */).clone())?;
rt::dict_put(&mut d30, rt::k(K + 19 /* a&e */).clone(), rt::k(K + 20 /* A&E */).clone())?;
rt::dict_put(&mut d30, rt::k(K + 21 /* nhs */).clone(), rt::k(K + 22 /* NHS */).clone())?;
V::dict(d30) }, "get", &[v_trade.clone(), v_trade.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::index(&v_trade, &V::Int(0))?, "isdigit", &[], &[])?) || rt::contains(rt::k(K + 23), &v_trade)?) {
        v_piece = v_trade.clone();
    } else {
        if rt::contains(rt::k(K + 24), &v_trade)? {
            v_piece = rt::add(rt::k(K + 25 /* your  */), &v_trade)?;
        } else {
            v_piece = rt::add(rt::k(K + 26 /* a  */), &v_trade)?;
        }
    }
    v_hurry = rt::method(&rt::b(B::re_sub, &[rt::k(K + 27 /* \\s+ */).clone(), rt::k(K + 15 /*   */).clone(), rt::str(&{ let o31 = v_quick.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 3 /*  */).clone() } })], &[])?, "strip", &[rt::k(K + 28 /*  , */).clone()], &[])?;
    return Ok(if rt::truthy(&v_hurry) { rt::strip(&rt::add(&rt::add(&v_piece, rt::k(K + 15 /*   */))?, &v_hurry)?)? } else { v_piece.clone() });
}
static SIG__the_person_for: rt::Sig = rt::Sig { name: "_the_person_for", params: &["who", "quick"], positional: 2, vararg: false, kwarg: false };

/// True when one of these lines names a body part or a symptom.
///
/// Callers pass the line the person typed, not the answer: an answer says "back the files up",
/// and read as a body that made the laptop answer a remedy ("give it a week or two" over "leave
/// it two days"). The line the person typed is what the check is about.
pub fn _about_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_texts = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    'l33: for x32 in rt::iter(&v_texts)? {
        v_text = x32;
        v_words = rt::b(B::re_findall, &[rt::k(K + 29 /* [a-z'-]+ */).clone(), rt::lower(&rt::str(&{ let o34 = v_text.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
        if { let mut r35 = false;
        'g35: for x36 in rt::iter(&v_words)? {
        let v_word = x36;
        if rt::contains(&rt::g(n::G__A_BODY_WORD), &v_word)? { r35 = true; break 'g35; }
        }
r35 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_a_body: rt::Sig = rt::Sig { name: "_about_a_body", params: &[], positional: 0, vararg: true, kwarg: false };

/// True when the doubt this turn is about money, or "".
///
/// Read off the person's own line one turn back, not off the answer: the answer over a money
/// line is a knowledge card about rent or a card or a bill, and its own "what would matter is it
/// getting worse" is the thing this replaces.
pub fn _a_doubt_about_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = self::_flat(&[{ let o37 = self::_last_person_line(&[v_memory.clone()])?; if rt::truthy(&o37) { o37 } else { rt::k(K + 3 /*  */).clone() } }])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(16))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_words = rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G_MONEY_NOUN_WORDS))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_MONEY_NOT_MET), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BODY_IN_THE_LINE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_MONEY_PAY), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__a_doubt_about_money: rt::Sig = rt::Sig { name: "_a_doubt_about_money", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer above quotes a usual figure for the person's own to be read against.
pub fn _is_a_comparison(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[{ let o38 = v_said.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_A_COMPARISON)])?)));
}
static SIG__is_a_comparison: rt::Sig = rt::Sig { name: "_is_a_comparison", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the person's line is an amount of money rather than a condition of a body.
pub fn _a_figure_owed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 30 /* [A-Za-z\\u00a3$\\u20ac']+ */).clone(), v_line.clone()], &[])?)? {
    let v_w = x40;
    l39.push(rt::lower(&rt::method(&v_w, "replace", &[rt::k(K + 31 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?)?);
    }
l39 });
    if { let mut r41 = false;
    'g41: for x42 in rt::iter(&v_words)? {
    let v_word = x42;
    if rt::contains(&rt::g(n::G_BODY_WORD), &v_word)? { r41 = true; break 'g41; }
    }
r41 } {
        return Ok(V::Bool(false));
    }
    if { let mut r43 = false;
    'g43: for x44 in rt::iter(&v_words)? {
    let v_word = x44;
    if rt::contains(&rt::g(n::G_MONEY_WORD), &v_word)? { r43 = true; break 'g43; }
    }
r43 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_figure_owed: rt::Sig = rt::Sig { name: "_a_figure_owed", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for a sentence that says how something is, and so holds no step of its own.
pub fn _is_an_explanation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_head = V::Undef;
    v_text = rt::strip(&v_sentence)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SUBJECT_OPEN), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_head = rt::index(&rt::b(B::re_split, &[rt::k(K + 32 /* :|,|;| - | \\u2014  */).clone(), v_text.clone(), V::Int(1)], &[])?, &V::Int(0))?;
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G_EXPLANATION_WORDS))?));
}
static SIG__is_an_explanation: rt::Sig = rt::Sig { name: "_is_an_explanation", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// A line of this composer as a pattern, with the step or the cause in it left open.
///
/// They are templates, so "Keep it plain, and take it from there." does not contain "{Step}",
/// and matching the template as it is written never finds the sentence the composer said. A
/// second follow-up would then read the composer's own line back as if it were the answer
/// behind it, and answer the answer.
pub fn _own_pattern(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 33 /* \\{[A-Za-z]+\\} */).clone(), v_line.clone()], &[])?;
    return Ok(rt::join(rt::k(K + 34 /* .+? */), { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&v_parts)? {
    let v_part = x46;
    l45.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l45 })?);
}
static SIG__own_pattern: rt::Sig = rt::Sig { name: "_own_pattern", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line only says the bot heard, so the answer behind it is still the answer.
///
/// "my son is 4 and wont sleep" / "he shares with his sister" / "any tips" was answered "Sure.
/// What have you tried so far?", a plea thrown back at somebody the bot had just told what to do,
/// because the acknowledgement sat between the ask and the answer it is about.
pub fn takes_a_fact_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_frames = V::Undef;
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    if rt::is_none(&rt::g(n::G__ACK_PATTERN)) {
        let _ = rt::import_from(crate::memory::ID, "ack")?;
        v_frames = rt::add(&rt::add(&rt::add(&rt::g(crate::memory::ack::n::G_FRAMES), &rt::g(crate::memory::ack::n::G_HABIT_TAIL))?, &rt::g(crate::memory::ack::n::G_GOING_TAIL))?, &rt::g(crate::memory::ack::n::G_EXPLAIN_TAIL))?;
        rt::gset(n::G__ACK_PATTERN, rt::b(B::re_compile, &[rt::join(rt::k(K + 35 /* | */), { let mut l47: Vec<V> = Vec::new();
        for x48 in rt::iter(&v_frames)? {
        let v_line = x48;
        l47.push(self::_own_pattern(&[v_line.clone()])?);
        }
l47 })?, V::Int(2)], &[])?);
    }
    v_text = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o49 = v_said.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G__ACK_PATTERN), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?;
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_ECHO_WORDS))? && !{ let mut r52 = false;
    'g52: for x53 in rt::iter(&v_words)? {
    let v_word = x53;
    if rt::contains(&rt::g(n::G_IMPERATIVES), &v_word)? { r52 = true; break 'g52; }
    }
r52 })));
}
static SIG_takes_a_fact_back: rt::Sig = rt::Sig { name: "takes_a_fact_back", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// One line from a pool of templates, chosen after its gaps are filled in.
///
/// pick() drops the reply just given, but the pool holds "{Step}, and take it from there." and
/// the reply just given was "Keep it plain, and take it from there.", so the two are never equal
/// and a person asking twice got the same sentence twice running. Filling the gaps first is what
/// lets the never-repeat rule see them.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = a[2].clone();
    let mut v_gaps = a[3].clone();
    let mut v_rendered = V::Undef;
    let mut v_name = V::Undef;
    let mut v_value = V::Undef;
    let mut v_template = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_filled = V::Undef;
    v_rendered = rt::b(B::list, &[v_pool.clone()], &[])?;
    'l55: for x54 in rt::iter(&rt::method(&v_gaps, "items", &[], &[])?)? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 2)?;
        v_name = u56[0].clone();
        v_value = u56[1].clone();
        'l58: for x57 in rt::iter(&V::tuple(vec![V::tuple(vec![v_name.clone(), rt::rem(rt::k(K + 36 /* {%s} */), &v_name)?]), V::tuple(vec![rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?, rt::rem(rt::k(K + 36 /* {%s} */), &rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?)?])]))? {
            let w59 = x57;
            let u59 = rt::unpack(&w59, 2)?;
            v_template = u59[0].clone();
            v_gap = u59[1].clone();
            v_filled = if rt::eq(&v_gap, &rt::rem(rt::k(K + 36 /* {%s} */), &v_name)?) { v_value.clone() } else { rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)? };
            v_rendered = V::list({ let mut l60: Vec<V> = Vec::new();
            for x61 in rt::iter(&v_rendered)? {
            let v_line = x61;
            l60.push(rt::method(&v_line, "replace", &[v_gap.clone(), v_filled.clone()], &[])?);
            }
l60 });
        }
    }
    return Ok(crate::compose::pick(&[v_rendered.clone(), v_memory.clone(), v_flat.clone()])?);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["pool", "memory", "flat"], positional: 3, vararg: false, kwarg: true };

/// Whether the bot's own last line was the composer's report on the advice it had given.
///
/// The report lines are spoken under whichever module proposes them (`greeting` under the floor),
/// so the module name says nothing and the composer's own list of them does. A doubt two turns
/// after the answer - "im 34 and i still bite my nails" / "ive tried everything" / "is that bad" -
/// is about the nails, and the report in between is not the answer it is about.
pub fn _a_report_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let r62: Result<(), rt::Exc> = 't62: {
        let _ = rt::tr!('t62, rt::import_from(crate::compose::fallback::ID, "is_a_report_reply"));
        Ok(())
    };
    if let Err(e62) = r62 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(rt::truthy(&crate::compose::fallback::is_a_report_reply(&[v_said.clone()])?)));
}
static SIG__a_report_line: rt::Sig = rt::Sig { name: "_a_report_line", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o63 = v_text.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 3 /*  */).clone() } }))?, "replace", &[rt::k(K + 37 /* ’ */).clone(), rt::k(K + 31 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is one of the composer's lines that rules on a doubt, for the arbiter.
///
/// The pools carry no slots in the part that tells them apart - a {when} or {topic} comes later
/// in the sentence - so the first 40 characters are compared, the way `fallback.is_a_hedge` reads
/// its pools, and a pool that reflows its wording keeps working.
pub fn rules_on_the_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_head = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o64 = v_said.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_head = rt::lower(&rt::slice(&v_said, &V::None, &V::Int(40), &V::None)?)?;
    return Ok(V::Bool({ let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G_RULED_BY_THE_COMPOSER))? {
    let v_pool = x66;
    for x67 in rt::iter(&v_pool)? {
    let v_line = x67;
    if rt::eq(&v_head, &rt::lower(&rt::slice(&v_line, &V::None, &V::Int(40), &V::None)?)?) { r65 = true; break 'g65; }
    }
    }
r65 }));
}
static SIG_rules_on_the_doubt: rt::Sig = rt::Sig { name: "rules_on_the_doubt", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when a reply opens on an instruction ("Ring or log in and ask why it went up").
///
/// Read by the arbiter beside `carries_the_answer`, on the turn where a bare follow-up asks what
/// to do next: an entry that opens on a job is already answering that question, so it keeps the
/// turn over the step from the answer a turn ago. An entry that opens on a fact ("Five a day is
/// 400g", "The things that work: same wake-up time every day") is telling the person something
/// else about the subject, and the step they asked for is in the answer they already have.
pub fn opens_on_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    v_flat = self::_flat(&[v_reply.clone()])?;
    if !rt::truthy(&v_flat) {
        return Ok(V::Bool(false));
    }
    v_head = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 38 /* [:;.!?] */).clone(), v_flat.clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 1 /*  ,- */).clone()], &[])?;
    v_words = rt::method(&rt::g(n::G__WORD), "findall", &[v_head.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_IMPERATIVES), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 2), &rt::index(&v_words, &V::Int(1))?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) || !rt::contains(&rt::g(n::G__AFTER_A_NOUN), &rt::index(&v_words, &V::Int(1))?)?)));
}
static SIG_opens_on_a_job: rt::Sig = rt::Sig { name: "opens_on_a_job", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when `reply` comes back to the answer the bot gave a turn ago.
///
/// Read by the arbiter (bot/modules/arbiter.py) on a turn that asks what to do next: the
/// composer's step line keeps the answer's own opening ("Keep it plain, and take it from
/// there." after "Keep it plain and separate: ..."), and a hand-back keeps its first sentence,
/// so both share a run of four words with it. An entry that only shares the topic shares none:
/// "Five a day is 400g, and a portion is a handful" after an answer about a child refusing veg.
/// Wording only, and nothing about the subject, so no entry can be read as a repeat it is not.
pub fn carries_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_runs = V::Undef;
    if rt::truthy(&self::_kept_step(&[v_reply.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_said = rt::method(&rt::g(n::G__WORD), "findall", &[self::_flat(&[self::_last_reply(&[v_memory.clone(), V::Bool(false), V::Bool(false)])?])?], &[])?;
    v_words = rt::method(&rt::g(n::G__WORD), "findall", &[self::_flat(&[v_reply.clone()])?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_said)?), &rt::g(n::G_RUN))? || rt::lt(&V::int(rt::len(&v_words)?), &rt::g(n::G_RUN))?) {
        return Ok(V::Bool(false));
    }
    v_runs = V::set({ let mut t68 = rt::Set::default();
    for x69 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_said)?), &rt::g(n::G_RUN))?, &V::Int(1))?], &[])?)? {
    let v_i = x69;
    let y68 = rt::method(rt::k(K + 15 /*   */), "join", &[rt::slice(&v_said, &v_i, &rt::add(&v_i, &rt::g(n::G_RUN))?, &V::None)?], &[])?;
    rt::set_put(&mut t68, y68)?;
    }
t68 });
    return Ok(V::Bool({ let mut r70 = false;
    'g70: for x71 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &rt::g(n::G_RUN))?, &V::Int(1))?], &[])?)? {
    let v_i = x71;
    if rt::contains(&v_runs, &rt::method(rt::k(K + 15 /*   */), "join", &[rt::slice(&v_words, &v_i, &rt::add(&v_i, &rt::g(n::G_RUN))?, &V::None)?], &[])?)? { r70 = true; break 'g70; }
    }
r70 }));
}
static SIG_carries_the_answer: rt::Sig = rt::Sig { name: "carries_the_answer", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a bot turn that said nothing about the thing being discussed.
pub fn _a_punt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_module = V::Undef;
    let mut v_said = V::Undef;
    v_module = rt::get(&v_last, rt::k(K + 39 /* module */))?;
    if !rt::contains(rt::k(K + 40), &v_module)? {
        return Ok(V::Bool(false));
    }
    v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_PUNT_START), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&v_module, "chat") && !rt::truthy(&rt::method(&rt::g(n::G_PUNT_CHAT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PUNT_OFFER), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&v_said, rt::k(K + 43 /* ? */))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?));
}
static SIG__a_punt: rt::Sig = rt::Sig { name: "_a_punt", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// The turns to read when the last one was read off the answer behind it.
///
/// A frequency line ("Every night, then. That is enough to get it looked at") and a healing line
/// ("Most back pain is muscular and settles in two to six weeks", said of the card above it) are
/// both taken from the answer before them rather than from anything of their own, so the card is
/// what a doubt this turn is about. Both are skipped, and no other turn is.
pub fn _skip_the_derived(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::isa(&v_memory, &[B::dict]) || rt::le(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(v_turns.clone());
    }
    if (rt::truthy(&rt::get(&v_memory, rt::k(K + 44 /* frequency_reply */))?) || rt::truthy(&crate::memory::healing::derived(&[v_memory.clone()])?)) {
        return Ok(rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_turns.clone());
}
static SIG__skip_the_derived: rt::Sig = rt::Sig { name: "_skip_the_derived", params: &["turns", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when there is a knowledge answer behind the ask for this composer to read.
///
/// A bare "is that bad" has no content of its own: the answer to it is in the bot's last line,
/// and that line is worth standing aside for only when it is an answer about a thing. After a
/// condolence ("my dad died last week") or a mood ("i feel low") the last line is neither, this
/// composer can only shrug, and a search hedge handed to someone who has just said their dad
/// died is worse than the line the chat pool would have given. The gate is the same test
/// reply_for makes for itself, asked from outside: the last readable turn was a knowledge answer
/// and this composer has a verdict to give about it. "how do i descale the kettle" / "is that bad"
/// is advice the person asked for, not a fault, and reply_for stands aside for it - so the chat
/// pool keeps that turn rather than leaving a search hedge where it had a warm line.
pub fn answers_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(true)])?, "answers") {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::reply_for(&[v_clean.clone(), v_memory.clone()])?)));
}
static SIG_answers_the_ask: rt::Sig = rt::Sig { name: "answers_the_ask", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the turn before this ask was hard news, not a feeling to sit with.
///
/// A comfort line that ends in a question is an offer about how the person is doing when the line
/// before it was about them ("im feeling really low"): there is nothing more concrete to say than
/// the first step of a bad day, so the question comes back. When the line before it was news that
/// names a thing ("bailiffs turned up", "i got a letter about a court date"), the ask that follows
/// is about the thing, and whoever read the news answers it.
pub fn _the_news_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let r72: Result<(), rt::Exc> = 't72: {
        let _ = rt::tr!('t72, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news"));
        Ok(())
    };
    if let Err(e72) = r72 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_turns = { let o73 = rt::get(&v_memory, rt::k(K + 46 /* turns */))?; if rt::truthy(&o73) { o73 } else { V::list(vec![]) } };
    v_turn = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o75 = rt::get(&v_turn, rt::k(K + 47 /* user */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    return Ok({ let o76 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o76) { o76 } else { crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])? } });
}
static SIG__the_news_just_before: rt::Sig = rt::Sig { name: "_the_news_just_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last answer of the bot's this turn is a follow-up to, or "" if there is not one.
///
/// It is the bot's own last line whichever module wrote it, because the step a person asks for
/// is in that line and nowhere else: "im getting headaches every afternoon" is answered by the
/// composer's warm line, and "what should i do" after it used to get "a quick search online".
/// A safety or urgent answer is not read back (it has already said what to do now), and
/// neither is a condolence.
///
/// My own verdict line is not a change of subject: "the boiler pressure is low" / "is that bad"
/// / "is that going to get worse" is still the boiler, so the question is read from the answer
/// behind the verdict rather than dropped.
///
/// A cause handed back by another composer is the same case: "the boiler keeps making a banging
/// noise" / "why is that" / "is it dangerous" is still the boiler, so the reason line is read
/// past to the answer it came out of. Both are composer lines, spoken as the fallback module,
/// which is why the text decides it rather than the module name.
pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_past_the_nod = a[1].clone();
    let mut v_past_the_verdict = a[2].clone();
    let mut v_punt_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_last = V::Undef;
    let mut v_before = V::Undef;
    let mut v_module = V::Undef;
    let mut v_said = V::Undef;
    v_punt_line = rt::k(K + 3 /*  */).clone();
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = self::_skip_the_derived(&[v_turns.clone(), v_memory.clone()])?;
    'l78: for x77 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x77;
        v_last = rt::index(&v_turns, &v_index)?;
        v_before = if rt::truthy(&v_index) { rt::index(&v_turns, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(v_punt_line.clone());
        }
        v_module = rt::get(&v_last, rt::k(K + 39 /* module */))?;
        v_said = rt::str(&{ let o79 = rt::get(&v_last, rt::k(K + 41 /* bot */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 3 /*  */).clone() } });
        if rt::contains(&rt::g(n::G_UNREADABLE), &v_module)? {
            return Ok(v_punt_line.clone());
        }
        if (rt::eq_str(&v_module, "chat") && rt::truthy(&rt::method(&rt::g(n::G_OWN_PATTERN), "search", &[self::_flat(&[v_said.clone()])?], &[])?)) {
            continue 'l78;
        }
        if rt::truthy(&self::_a_report_line(&[v_said.clone()])?) {
            continue 'l78;
        }
        if (rt::contains(&rt::g(n::G_COMPOSED), &v_module)? && rt::truthy(&crate::compose::why::is_a_reason_line(&[v_said.clone()])?)) {
            continue 'l78;
        }
        if (rt::contains(&rt::g(n::G_READABLE), &v_module)? && rt::truthy(&self::takes_a_fact_back(&[v_said.clone()])?)) {
            continue 'l78;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK), "match", &[self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?], &[])?) && !rt::eq_str(&rt::get(&v_last, rt::k(K + 39 /* module */))?, "answers")) {
            continue 'l78;
        }
        if rt::truthy(&self::_a_punt(&[v_last.clone()])?) {
            if (!rt::truthy(&v_past_the_nod) || rt::truthy(&v_punt_line)) {
                return Ok(if !rt::truthy(&v_past_the_nod) { v_said.clone() } else { v_punt_line.clone() });
            }
            v_punt_line = v_said.clone();
            continue 'l78;
        }
        if (rt::truthy(&v_past_the_verdict) && rt::truthy(&self::_only_a_verdict(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?)) {
            continue 'l78;
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l78;
        }
        if (!rt::is_none(&v_before) && rt::truthy(&self::_is_a_recap(&[v_last.clone(), v_before.clone()])?)) {
            continue 'l78;
        }
        if rt::contains(&rt::g(n::G_READABLE), &v_module)? {
            if (rt::truthy(&v_punt_line) && !rt::eq_str(&v_module, "answers")) {
                return Ok(v_punt_line.clone());
            }
            return Ok(v_said.clone());
        }
        return Ok(v_punt_line.clone());
    }
    return Ok(v_punt_line.clone());
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory", "past_the_nod", "past_the_verdict"], positional: 3, vararg: false, kwarg: false };

/// The words of a line, lowercased and bare, for the echo test below.
///
/// The apostrophe goes, so "he's two" and the person's "hes 2" are the same two words.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 48 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o82 = v_text.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)? {
    let v_word = x81;
    l80.push(rt::method(&v_word, "replace", &[rt::k(K + 31 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?);
    }
l80 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's line only says the person's own words back.
///
/// Short on purpose: a long line has said something of its own even if it repeats a lot of the
/// person's words (a paraphrase of what they described is an answer), so only a line of a dozen
/// words or fewer that adds nothing is skipped.
pub fn _is_an_echo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turn = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_theirs = V::Undef;
    v_said = self::_words(&[rt::get(&v_turn, rt::k(K + 41 /* bot */))?])?;
    v_theirs = rt::b(B::set, &[self::_words(&[rt::get(&v_turn, rt::k(K + 47 /* user */))?])?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_theirs) || rt::gt(&V::int(rt::len(&v_said)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r83 = true;
    'g83: for x84 in rt::iter(&v_said)? {
    let v_word = x84;
    if !(rt::contains(&rt::g(n::G_ECHO_FILLER), &v_word)? || rt::contains(&v_theirs, &v_word)?) { r83 = false; break 'g83; }
    }
r83 }));
}
static SIG__is_an_echo: rt::Sig = rt::Sig { name: "_is_an_echo", params: &["turn"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's line is the answer above, said shorter: a step quoted out of it.
///
/// The quote is shorter than the card it came from and holds no word the card does not, apart
/// from the lead-in ("The thing to do first:") and the words for saying it again. A line that
/// brings a word of its own is an answer of its own, however much it repeats.
pub fn _is_a_recap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turn = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_had = V::Undef;
    v_said = self::_words(&[rt::get(&v_turn, rt::k(K + 41 /* bot */))?])?;
    v_had = rt::b(B::set, &[self::_words(&[rt::get(&v_before, rt::k(K + 41 /* bot */))?])?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_had) || rt::ge(&V::int(rt::len(&v_said)?), &V::int(rt::len(&v_had)?))?) {
        return Ok(V::Bool(false));
    }
    if !rt::eq_str(&rt::get(&v_before, rt::k(K + 39 /* module */))?, "answers") {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r85 = true;
    'g85: for x86 in rt::iter(&v_said)? {
    let v_word = x86;
    if !(rt::contains(&v_had, &v_word)? || rt::contains(&rt::g(n::G_RECAP_FILLER), &v_word)? || rt::contains(&rt::g(n::G_ECHO_FILLER), &v_word)?) { r85 = false; break 'g85; }
    }
r85 }));
}
static SIG__is_a_recap: rt::Sig = rt::Sig { name: "_is_a_recap", params: &["turn", "before"], positional: 2, vararg: false, kwarg: false };

/// The last line when the answer the person is asking about named somebody to ring, or "".
///
/// A safety answer is the first case - "my cat is having trouble breathing" / "is that serious"
/// came back as the search hedge, because the verdict reading only reads a knowledge answer and
/// a safety line is not one. Another module hands a line on with a call in it too: "my baby has
/// a rash on her cheeks" is answered "Your health visitor or the 111 line will talk it through
/// with you today", and the verdict question after it has the same answer. A knowledge answer
/// never comes here - its own reading above is better than a yes - and a line that named nobody
/// has no call to point back at.
pub fn _last_line_that_named_a_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::eq_str(&rt::get(&v_last, rt::k(K + 39 /* module */))?, "answers") {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?;
    if (!rt::truthy(&v_said) || (rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_CARE)])?) && rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?))) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__last_line_that_named_a_call: rt::Sig = rt::Sig { name: "_last_line_that_named_a_call", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this line names somebody to ring or care for now, with no "if" on it.
///
/// "Sorry to hear it — go easy on yourself today, and see someone if it's not shifting in a few
/// days" is a greeting's own line, and the referral in it is fenced: "i feel dizzy" / "is that
/// bad" was told "ringing is not an overreaction here, it is the whole point of it" for a
/// dizziness that is ordinary. A cue with a condition after it in its own sentence is not a call
/// for now, and the verdict path carries on without it.
pub fn _a_call_for_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_found = V::Undef;
    let mut v_trade = V::Undef;
    if rt::truthy(&self::_care_for_now(&[v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l89: for x87 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o88 = v_said.clone(); if rt::truthy(&o88) { o88 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x87;
        v_found = rt::method(&rt::g(n::G_REFER), "search", &[v_sentence.clone()], &[])?;
        if !rt::truthy(&v_found) {
            v_trade = rt::method(&rt::g(n::G_TRADE), "search", &[v_sentence.clone()], &[])?;
            if rt::is_none(&v_trade) {
                continue 'l89;
            }
            if !rt::is_none(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &V::None, &rt::method(&v_trade, "start", &[], &[])?, &V::None)?], &[])?) {
                continue 'l89;
            }
            if !rt::is_none(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[v_sentence.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
            continue 'l89;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[rt::slice(&v_sentence, &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_call_for_now: rt::Sig = rt::Sig { name: "_a_call_for_now", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence that carries the call this answer makes, or the answer itself.
///
/// A long answer puts its fence and its call in one breath: "a bent limb, bone through the skin or
/// numb fingers is 999, otherwise get it checked at A&E or a minor injuries unit today" is a call
/// for today, and reading the whole answer for the emergency word made it a 999. The call is the
/// first sentence whose referral is not fenced, so that sentence is what "how urgent" is read
/// from.
///
/// A sentence that opens by naming the whole answer as an emergency has already given the order
/// and needs no time word to say when: "That's an emergency: ring 999 or 911 and stay on the line"
/// is a call for now, and so is "Treat this as an emergency and ring 999". Without that, the
/// safety lines that do not say "straight away" were read as a call for today instead, and a
/// doubt about one was answered "Not an emergency by the sound of it" over an answer that had
/// just said to ring 999.
pub fn _the_call_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_trade = V::Undef;
    'l92: for x90 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o91 = v_said.clone(); if rt::truthy(&o91) { o91 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x90;
        if !rt::is_none(&rt::method(&rt::g(n::G_EMERGENCY_ORDER), "match", &[v_sentence.clone()], &[])?) {
            return Ok(v_sentence.clone());
        }
        v_opening = rt::method(&rt::g(n::G_EMERGENCY_CALL_OPEN), "match", &[v_sentence.clone()], &[])?;
        if (!rt::is_none(&v_opening) && rt::is_none(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &rt::method(&v_opening, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            return Ok(v_sentence.clone());
        }
        if rt::is_none(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[v_sentence.clone()], &[])?) {
            continue 'l92;
        }
        v_found = rt::method(&rt::g(n::G_REFER), "search", &[v_sentence.clone()], &[])?;
        if !rt::is_none(&v_found) {
            v_tail = rt::slice(&v_sentence, &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?;
            if (rt::is_none(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[v_tail.clone()], &[])?) || !rt::is_none(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[v_tail.clone()], &[])?)) {
                return Ok(v_sentence.clone());
            }
            continue 'l92;
        }
        v_trade = rt::method(&rt::g(n::G_TRADE), "search", &[v_sentence.clone()], &[])?;
        if rt::is_none(&v_trade) {
            continue 'l92;
        }
        if !rt::is_none(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &V::None, &rt::method(&v_trade, "start", &[], &[])?, &V::None)?], &[])?) {
            continue 'l92;
        }
        return Ok(v_sentence.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_call_sentence: rt::Sig = rt::Sig { name: "_the_call_sentence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The person's own last line, skipping the echoes a doubt ask follows.
pub fn _last_person_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l94: for x93 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x93;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        if !rt::truthy(&v_said) {
            continue 'l94;
        }
        return Ok(v_said.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__last_person_line: rt::Sig = rt::Sig { name: "_last_person_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing this turn is a doubt about is a loss or a diagnosis, not a fault.
///
/// The person's own last line decides it: "my dad has cancer" is the thing they brought, and
/// "is that bad" on top of it is about that. A body in the line is still a body, so the doubt
/// path's own readings come first wherever there is something to read.
pub fn _the_worst_thing_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l96: for x95 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x95;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        if rt::truthy(&v_said) {
            return Ok(if rt::truthy(&rt::method(&rt::g(n::G_HARD_NEWS), "search", &[v_said.clone()], &[])?) { v_said.clone() } else { rt::k(K + 3 /*  */).clone() });
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_worst_thing_they_said: rt::Sig = rt::Sig { name: "_the_worst_thing_they_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line as it was meant, for the ask patterns that read it: (spelled right, said out).
///
/// "wat shud i cook 2nite" is "what should i cook tonight", and a misspelling is the person's
/// ordinary way of writing rather than a rare slip: the understanding engine repairs every line
/// and the composer was reading the raw text, so the same sentence spelled differently took two
/// different routes through this file. The first return is that repair with the words in the
/// order they were typed and the punctuation kept (`plain`); the second is the fuller reading
/// (`norm_text`), which also expands "gonna" and "im". A line with nothing to repair comes back
/// as it went in, and a reading that fails leaves the arms exactly as they were.
pub fn _as_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_read = V::Undef;
    v_text = self::_flat(&[v_line.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 50).clone());
    }
    let r97: Result<(), rt::Exc> = 't97: {
        v_read = rt::tr!('t97, crate::understanding::normalize::normalise(&[v_text.clone()]));
        Ok(())
    };
    if let Err(e97) = r97 {
        {
            return Ok(rt::k(K + 50).clone());
        }
    }
    return Ok(V::tuple(vec![self::_flat(&[{ let o98 = rt::get(&v_read, rt::k(K + 51 /* plain */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 3 /*  */).clone() } }])?, self::_flat(&[{ let o99 = rt::get(&v_read, rt::k(K + 52 /* norm_text */))?; if rt::truthy(&o99) { o99 } else { rt::k(K + 3 /*  */).clone() } }])?]));
}
static SIG__as_written: rt::Sig = rt::Sig { name: "_as_written", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The noun for the thing whose answer this doubt is about, or "" for a body or a person.
///
/// Read off the line the answer replied to, so it is the subject the person brought and not a
/// word in the doubt, and only when that line names no body: "my boiler is making a knocking
/// noise" is a machine, "my knee clicks" is not.
pub fn _a_thing_they_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    v_line = self::_the_line_behind(&[v_memory.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_low = self::_flat(&[v_line.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_BODY_WORD), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_A_THING_THEY_OWN), "search", &[v_low.clone()], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__a_thing_they_own: rt::Sig = rt::Sig { name: "_a_thing_they_own", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person whose situation this doubt is about, or "" when it is their body or nobody.
///
/// Read off the line the answer replied to, and only when that line is about contact, company or
/// quiet rather than a symptom: "my mum is 79 and lives on her own" is a week, "my baby is not
/// feeding" is not. A fenced care in the answer ("if they seem low for weeks, help them see a GP")
/// is the answer's own later step, not a referral now, so the verdict points at both halves.
pub fn _a_person_they_know(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    v_line = self::_the_line_behind(&[v_memory.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_low = self::_flat(&[v_line.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_SYMPTOM_WORD), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_THEY_KNOW), "search", &[v_low.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_RELATION_TROUBLE), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::k(K + 53 /* person */).clone());
}
static SIG__a_person_they_know: rt::Sig = rt::Sig { name: "_a_person_they_know", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// The person's own line that the answer this turn is a follow-up to replies to, or "".
///
/// Read with the same walk `_last_reply` does, so the two agree about which answer is being
/// followed up: a chat line of this composer's own is stepped past, and a safety answer ends it.
pub fn _the_line_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = self::_skip_the_derived(&[v_turns.clone(), v_memory.clone()])?;
    'l101: for x100 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x100;
        v_last = rt::index(&v_turns, &v_index)?;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        v_module = rt::get(&v_last, rt::k(K + 39 /* module */))?;
        if rt::contains(&rt::g(n::G_UNREADABLE), &v_module)? {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        if (rt::eq_str(&v_module, "chat") && rt::truthy(&rt::method(&rt::g(n::G_OWN_PATTERN), "search", &[self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?], &[])?)) {
            continue 'l101;
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l101;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK), "match", &[{ let o102 = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?; if rt::truthy(&o102) { o102 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) && !rt::eq_str(&v_module, "answers")) {
            continue 'l101;
        }
        if (rt::truthy(&v_index) && rt::truthy(&self::_is_a_recap(&[v_last.clone(), rt::index(&v_turns, &rt::sub(&v_index, &V::Int(1))?)?])?)) {
            continue 'l101;
        }
        if rt::contains(&rt::g(n::G_READABLE), &v_module)? {
            return Ok(self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?);
        }
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_line_behind: rt::Sig = rt::Sig { name: "_the_line_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's own plan or choice among their last few lines, or "".
///
/// A plan is rarely the line immediately before the check. "im thinking of getting a dog" /
/// "but i work all day" / "is that fair" is one thought in three lines, and the line behind the
/// check is the *detail*, which no plan reader matches - so the arms below stood aside and the
/// acknowledgement pool ended the conversation ("Sounds good."). Two lines is the reach: the plan
/// and one line said about it. Further back and the check belongs to whatever was said last.
pub fn _the_plan_they_brought(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_seen = V::Int(0);
    'l104: for x103 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x103;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l104;
        }
        v_said = self::_flat(&[rt::get(&v_turn, rt::k(K + 47 /* user */))?])?;
        if !rt::truthy(&v_said) {
            continue 'l104;
        }
        let z105 = V::Int(1);
        rt::iadd(&mut v_seen, &z105)?;
        if rt::gt(&v_seen, &v_back)? {
            break 'l104;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONSIDERING), "search", &[v_said.clone()], &[])?)) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_plan_they_brought: rt::Sig = rt::Sig { name: "_the_plan_they_brought", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one is about a thing the person is considering getting.
pub fn _considering(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l107: for x106 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x106;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l107;
        }
        v_said = self::_flat(&[rt::get(&v_turn, rt::k(K + 47 /* user */))?])?;
        if rt::truthy(&v_said) {
            return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CONSIDERING), "search", &[v_said.clone()], &[])?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__considering: rt::Sig = rt::Sig { name: "_considering", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line is a line of this composer's, whichever module filed it.
///
/// The pools that answer a question a second time ("Same answer as a moment ago: nothing in what
/// I said was a warning sign") are only true when the bot itself said the answer the first time.
/// Reading the words alone is not enough, because these lines are templates: `{Step} first.` fits
/// any sentence that ends in that word, and a knowledge card that says "the last resort, not the
/// first" is not a verdict of mine.
pub fn _the_last_line_was_mine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l109: for x108 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x108;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        v_module = rt::get(&v_last, rt::k(K + 39 /* module */))?;
        if !rt::truthy(&v_module) {
            continue 'l109;
        }
        return Ok(V::Bool((rt::eq_str(&v_module, "chat") || rt::contains(&rt::g(n::G_COMPOSED), &v_module)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__the_last_line_was_mine: rt::Sig = rt::Sig { name: "_the_last_line_was_mine", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The module that wrote the answer `_last_reply` reads, or "" if there is not one.
pub fn _last_module(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_past_the_nod = a[1].clone();
    let mut v_punt_module = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    v_punt_module = rt::k(K + 3 /*  */).clone();
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = self::_skip_the_derived(&[v_turns.clone(), v_memory.clone()])?;
    'l111: for x110 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x110;
        v_last = rt::index(&v_turns, &v_index)?;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(v_punt_module.clone());
        }
        v_module = rt::get(&v_last, rt::k(K + 39 /* module */))?;
        if rt::contains(&rt::g(n::G_UNREADABLE), &v_module)? {
            return Ok(v_punt_module.clone());
        }
        if (rt::eq_str(&v_module, "chat") && rt::truthy(&rt::method(&rt::g(n::G_OWN_PATTERN), "search", &[self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?], &[])?)) {
            continue 'l111;
        }
        if rt::truthy(&self::_a_report_line(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?) {
            continue 'l111;
        }
        if (rt::contains(&rt::g(n::G_COMPOSED), &v_module)? && rt::truthy(&crate::compose::why::is_a_reason_line(&[self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?])?)) {
            continue 'l111;
        }
        if (rt::contains(&rt::g(n::G_READABLE), &v_module)? && rt::truthy(&self::takes_a_fact_back(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?)) {
            continue 'l111;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK), "match", &[self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?], &[])?) && !rt::eq_str(&v_module, "answers")) {
            continue 'l111;
        }
        if rt::truthy(&self::_a_punt(&[v_last.clone()])?) {
            if (!rt::truthy(&v_past_the_nod) || rt::truthy(&v_punt_module)) {
                return Ok(if !rt::truthy(&v_past_the_nod) { v_module.clone() } else { v_punt_module.clone() });
            }
            v_punt_module = v_module.clone();
            continue 'l111;
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l111;
        }
        if (rt::truthy(&v_index) && rt::truthy(&self::_is_a_recap(&[v_last.clone(), rt::index(&v_turns, &rt::sub(&v_index, &V::Int(1))?)?])?)) {
            continue 'l111;
        }
        if rt::contains(&rt::g(n::G_READABLE), &v_module)? {
            if (rt::truthy(&v_punt_module) && !rt::eq_str(&v_module, "answers")) {
                return Ok(v_punt_module.clone());
            }
            return Ok(v_module.clone());
        }
        return Ok(v_punt_module.clone());
    }
    return Ok(v_punt_module.clone());
}
static SIG__last_module: rt::Sig = rt::Sig { name: "_last_module", params: &["memory", "past_the_nod"], positional: 2, vararg: false, kwarg: false };

/// The family of harm the plan behind the check is in, or None.
///
/// An ordinary plan is untouched: this only answers a doubt when the line states one of the five
/// things that injure people, and each family needs both halves - the act and the thing that
/// makes it dangerous. "stop taking my antidepressants" is the medicine; "stop taking the bins
/// out on tuesday" is nothing.
pub fn _the_plan_can_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_family = V::Undef;
    let mut v_act = V::Undef;
    let mut v_guard = V::Undef;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_TRADE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l113: for x112 in rt::iter(&rt::g(n::G_CAN_HURT))? {
        let w114 = x112;
        let u114 = rt::unpack(&w114, 3)?;
        v_family = u114[0].clone();
        v_act = u114[1].clone();
        v_guard = u114[2].clone();
        if rt::is_none(&rt::method(&v_act, "search", &[v_said.clone()], &[])?) {
            continue 'l113;
        }
        if (!rt::is_none(&v_guard) && rt::is_none(&rt::method(&v_guard, "search", &[v_said.clone()], &[])?)) {
            continue 'l113;
        }
        return Ok(v_family.clone());
    }
    return Ok(V::None);
}
static SIG__the_plan_can_hurt: rt::Sig = rt::Sig { name: "_the_plan_can_hurt", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The warning the answer above already gave, when it gave one, else "".
///
/// "stop taking my antidepressants" / "is that ok" follows an answer that says "Keep taking it
/// until a pharmacist, nurse or GP tells you to stop". The best reply is that sentence, not a
/// new one, so a warning the answer already carries is handed back rather than rewritten.
pub fn _the_answer_already_warned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l116: for x115 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 54 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
        v_sentence = x115;
        v_sentence = rt::strip(&v_sentence)?;
        if !{ let c117_0 = V::Int(6); let c117_1 = V::int(rt::len(&rt::split(&v_sentence)?)?); rt::le(&c117_0, &c117_1)? && { let c117_2 = V::Int(40); rt::le(&c117_1, &c117_2)? } } {
            continue 'l116;
        }
        if rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_sentence.clone()], &[])?) {
            continue 'l116;
        }
        if rt::is_none(&rt::method(&rt::g(n::G_A_KEEP_OR_STOP), "search", &[v_sentence.clone()], &[])?) {
            continue 'l116;
        }
        return Ok(rt::add(&rt::method(&v_sentence, "rstrip", &[rt::k(K + 55 /*  . */).clone()], &[])?, rt::k(K + 56 /* . */))?);
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_answer_already_warned: rt::Sig = rt::Sig { name: "_the_answer_already_warned", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line for a bare doubt that follows the person's own plan, or None.
///
/// A plan is theirs, so this composer has no verdict to give and stands aside - which used to
/// mean returning nothing, and the turn then landed on the acknowledgement pool: "im going to
/// rome" / "is that ok", "i want to book a holiday" / "is that ok" and "we're thinking of getting
/// a rescue greyhound" / "is that ok" were all answered "Alright then - good luck with it". A
/// sign-off says the conversation is over, and what the person is checking is that wanting it is
/// allowed. Nothing is ruled on about the plan; the ask is for the part being weighed.
pub fn _a_plan_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_flat(&[self::_the_line_behind(&[v_memory.clone()])?])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_said.clone()], &[])?)) {
        v_said = self::_the_plan_they_brought(&[v_memory.clone(), V::Int(2)])?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_A_PLAN_DOUBT_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
}
static SIG__a_plan_doubt: rt::Sig = rt::Sig { name: "_a_plan_doubt", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line the ask follows, when it opens on the person: "i have a lump", "ive a cough".
///
/// A dying hedge or a hiring market is somebody else's business, and a verdict question about
/// one is not the person's own ("is that bad" after "my hedge is dying" is a question about the
/// hedge). What somebody has or noticed is theirs, and it may be a lump - which is why this is a
/// looser test than `_own_doing` and only ever feeds the pool that claims nothing.
pub fn _about_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::Bool(false));
    }
    'l119: for x118 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x118;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l119;
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        if (!rt::truthy(&v_said) || rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(3))?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::is_none(&rt::b(B::re_match, &[rt::k(K + 57 /* (?:i\\s|ive\\s|i've\\s|i\\u2019ve\\s) */).clone(), v_said.clone(), V::Int(2)], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__about_the_person: rt::Sig = rt::Sig { name: "_about_the_person", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line the verdict ask follows, when it is about something the person does themselves.
pub fn _own_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::Bool(false));
    }
    'l121: for x120 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x120;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l121;
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        return Ok(V::Bool((rt::truthy(&v_said) && rt::ge(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(3))? && !rt::is_none(&rt::method(&rt::g(n::G_OWN_DOING), "match", &[v_said.clone()], &[])?))));
    }
    return Ok(V::Bool(false));
}
static SIG__own_doing: rt::Sig = rt::Sig { name: "_own_doing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line the doubt follows, when it is the person's own plan, choice or wish.
///
/// "is that ok" after a plan is not a symptom check and there is no answer to read it out of, so
/// without this the doubt path stands aside and the ack pool reads "ok" as a nod. Anything with a
/// body in it is somebody else's reading ("should i get my mole checked" has an answer in the
/// knowledge base and a verdict in it), so it is left alone here, as is a line about another
/// person.
pub fn _a_plan_or_a_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = self::_flat(&[self::_the_line_behind(&[v_memory.clone()])?])?;
    if (!rt::truthy(&v_said) || !(rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_said.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    v_words = self::_words(&[v_said.clone()])?;
    return Ok(V::Bool((!{ let mut r124 = false;
    'g124: for x125 in rt::iter(&v_words)? {
    let v_word = x125;
    if rt::contains(&rt::g(n::G_BODY_WORD), &v_word)? { r124 = true; break 'g124; }
    }
r124 } && !{ let mut r126 = false;
    'g126: for x127 in rt::iter(&v_words)? {
    let v_word = x127;
    if rt::contains(&rt::g(n::G_SOMEONE_ELSE), &v_word)? { r126 = true; break 'g126; }
    }
r126 })));
}
static SIG__a_plan_or_a_choice: rt::Sig = rt::Sig { name: "_a_plan_or_a_choice", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line the verdict ask follows, when it is news that something went well.
///
/// "i got the job" / "is that bad" was met with "How long has it been going on, and what would
/// you like to do about it?", which reads as if the job were an illness. A floor that asks how
/// long it has been going on only belongs over a condition; news of a thing that went well is
/// not one, and it keeps whatever the composer had for it.
pub fn _good_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if rt::is_none(&rt::g(n::G__reads_as_good_news)) {
        return Ok(V::Bool(false));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l129: for x128 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x128;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l129;
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        return Ok({ let o130 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o130) { o130 } else { rt::call(&rt::g(n::G__reads_as_good_news), &[v_said.clone()], &[])? } });
    }
    return Ok(V::Bool(false));
}
static SIG__good_news: rt::Sig = rt::Sig { name: "_good_news", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line the verdict ask follows, when it is about something that happened and finished.
///
/// "i finished my essay" / "is that bad" was met with "What would you like to do about it, and
/// how long has it been like that?", which asks a person how long their essay has been going on.
/// A floor that asks how long is for a state, so a finished event keeps whatever the composer
/// had for it.
pub fn _an_event_that_is_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l132: for x131 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x131;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_is_an_echo(&[v_last.clone()])?) {
            continue 'l132;
        }
        v_said = self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_STILL_GOING), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_OVER_VERB), "search", &[v_said.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__an_event_that_is_over: rt::Sig = rt::Sig { name: "_an_event_that_is_over", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the floor's "how long has it been going on" would be asked of no such thing.
///
/// Two shapes: news that went well ("i got the job", read by the shared good-news reading) and
/// an event that has finished ("i finished my essay"). Neither is a condition, and both keep
/// what the composer had for them instead of being asked how long they have lasted.
pub fn _nothing_to_be_long_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok({ let o133 = self::_good_news(&[v_memory.clone()])?; if rt::truthy(&o133) { o133 } else { self::_an_event_that_is_over(&[v_memory.clone()])? } });
}
static SIG__nothing_to_be_long_about: rt::Sig = rt::Sig { name: "_nothing_to_be_long_about", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Where the first of these words sits in the text, read case-blind.
///
/// A knowledge answer is written as sentences and starts them with a capital: "See a GP if the
/// arm is weak or numb" carried the referral that answers "is that bad", and a cue written
/// "see a gp" never saw it, so the arm got "Alright then - good luck with it".
pub fn _first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o134 = v_text.clone(); if rt::truthy(&o134) { o134 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_best = V::None;
    'l136: for x135 in rt::iter(&v_words)? {
        v_word = x135;
        v_at = rt::method(&v_text, "find", &[v_word.clone()], &[])?;
        if (rt::ge(&v_at, &V::Int(0))? && (rt::is_none(&v_best) || rt::lt(&v_at, &v_best)?)) {
            v_best = v_at.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__first: rt::Sig = rt::Sig { name: "_first", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The thing the answer told the person to get rid of, and whether it was written as a test.
///
/// "If milk smells sour, bin it" is not that: the answer is a rule for testing the milk, and a
/// bare "is that bad" on top of it is a question about the rule, not a report that the milk is
/// off, so the same fence `_unconditional_care` uses stands this reading down.
pub fn _a_throw_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_action = V::Undef;
    v_said = rt::str(&{ let o137 = v_said.clone(); if rt::truthy(&o137) { o137 } else { rt::k(K + 3 /*  */).clone() } });
    'l139: for x138 in rt::iter(&rt::method(&rt::g(n::G_THROW_AWAY), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x138;
        v_before = rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_TOLD_TO), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ONE_OPTION), "search", &[v_before.clone()], &[])?)) {
            continue 'l139;
        }
        v_sentence = rt::index(&rt::method(&v_before, "split", &[rt::k(K + 56 /* . */).clone()], &[])?, &V::Int(-1))?;
        v_action = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
        v_action = rt::add(&rt::method(&rt::index(&v_action, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_action, &V::Int(1), &V::None, &V::None)?)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_TESTING), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 58 /* , */).clone()], &[])?, &V::Int(-1))?], &[])?)) {
            return Ok(V::tuple(vec![v_action.clone(), V::Bool(true)]));
        }
        return Ok(V::tuple(vec![v_action.clone(), V::Bool(false)]));
    }
    return Ok(rt::k(K + 59).clone());
}
static SIG__a_throw_away: rt::Sig = rt::Sig { name: "_a_throw_away", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The person's own last line, the one this doubt is a doubt about.
pub fn _the_person_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o140 = v_said.clone(); if rt::truthy(&o140) { o140 } else { rt::k(K + 3 /*  */).clone() } }))?;
    'l145: for x141 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o142 = rt::get(&{ let o144 = v_memory.clone(); if rt::truthy(&o144) { o144 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 46 /* turns */))?; if rt::truthy(&o142) { o142 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x141;
        v_line = rt::strip(&rt::str(&{ let o146 = rt::get(&v_turn, rt::k(K + 47 /* user */))?; if rt::truthy(&o146) { o146 } else { rt::k(K + 3 /*  */).clone() } }))?;
        if (rt::truthy(&v_line) && !rt::eq(&v_line, &v_said)) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_person_line: rt::Sig = rt::Sig { name: "_the_person_line", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// The answer's own sentence saying the thing is not safe, or None.
///
/// Read sentence by sentence, because the no is often not the opening: "There is no safe number
/// of drinks before driving. The England and Wales limit is 35 micrograms ..." puts the verdict in
/// its first sentence and the numbers after it. The sentence is handed back as it was written, so
/// the reply repeats the answer rather than making a new claim about how serious the thing is.
pub fn _said_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    'l149: for x147 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 54 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o148 = v_said.clone(); if rt::truthy(&o148) { o148 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x147;
        if !rt::is_none(&rt::method(&rt::g(n::G_STATED_NO), "search", &[v_sentence.clone()], &[])?) {
            v_sentence = rt::strip(&rt::method(&rt::strip(&v_sentence)?, "strip", &[rt::k(K + 60 /* \"'“” */).clone()], &[])?)?;
            if rt::truthy(&v_sentence) {
                return Ok(rt::add(&rt::method(&v_sentence, "rstrip", &[rt::k(K + 56 /* . */).clone()], &[])?, rt::k(K + 56 /* . */))?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__said_no: rt::Sig = rt::Sig { name: "_said_no", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's own words saying the amount is enough, or None.
///
/// Cut at the first comma when the sentence runs long: "Three half-hour sessions a week is enough
/// to feel different in a month, and you need no equipment: a walk or a jog for ten minutes to
/// warm up" is one sentence, and handing the whole of it back repeats the answer the person is
/// looking at. The clause that says the amount is the half that answers them.
pub fn _said_enough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    'l152: for x150 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 54 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o151 = v_said.clone(); if rt::truthy(&o151) { o151 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x150;
        if rt::is_none(&rt::method(&rt::g(n::G_STATED_ENOUGH), "search", &[v_sentence.clone()], &[])?) {
            continue 'l152;
        }
        v_sentence = rt::method(&rt::strip(&rt::method(&rt::strip(&v_sentence)?, "strip", &[rt::k(K + 60 /* \"'“” */).clone()], &[])?)?, "rstrip", &[rt::k(K + 56 /* . */).clone()], &[])?;
        if (rt::gt(&V::int(rt::len(&v_sentence)?), &V::Int(90))? && rt::contains(&v_sentence, rt::k(K + 58 /* , */))?) {
            v_head = rt::strip(&rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 58 /* , */).clone()], &[])?, &V::Int(0))?)?;
            if (rt::gt(&V::int(rt::len(&v_head)?), &V::Int(20))? && !rt::is_none(&rt::method(&rt::g(n::G_STATED_ENOUGH), "search", &[v_head.clone()], &[])?)) {
                v_sentence = v_head.clone();
            }
        }
        if rt::truthy(&v_sentence) {
            return Ok(rt::add(&v_sentence, rt::k(K + 56 /* . */))?);
        }
    }
    return Ok(V::None);
}
static SIG__said_enough: rt::Sig = rt::Sig { name: "_said_enough", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the person's own last line already said the sign the answer tests for.
pub fn _the_person_gave_the_sign(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_the_person_line(&[v_memory.clone(), v_said.clone()])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_HOW_TO_TELL), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SIGN), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_person_gave_the_sign: rt::Sig = rt::Sig { name: "_the_person_gave_the_sign", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the answer names care that is not fenced by a condition before it or after it.
pub fn _care_for_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_found = V::Undef;
    let mut v_cue = V::Undef;
    'l155: for x153 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o154 = v_said.clone(); if rt::truthy(&o154) { o154 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x153;
        v_found = self::_first(&[v_sentence.clone(), rt::g(n::G_CARE)])?;
        if rt::is_none(&v_found) {
            continue 'l155;
        }
        v_cue = rt::b(B::min, &[rt::generator({ let mut l156: Vec<V> = Vec::new();
        for x157 in rt::iter(&rt::g(n::G_CARE))? {
        let v_word = x157;
        if !rt::contains(&rt::lower(&v_sentence)?, &v_word)? { continue; }
        l156.push(rt::method(&rt::lower(&v_sentence)?, "find", &[v_word.clone()], &[])?);
        }
l156 })], &[("default", V::Int(-1))])?;
        if (rt::ge(&v_cue, &V::Int(0))? && !rt::truthy(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &v_cue, &V::None, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LATER_CONDITION), "search", &[rt::slice(&v_sentence, &V::None, &v_cue, &V::None)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__care_for_now: rt::Sig = rt::Sig { name: "_care_for_now", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence of `text` that the offset `at` sits in.
pub fn _sentence_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_begin = V::Undef;
    let mut v_found = V::Undef;
    v_begin = V::Int(0);
    'l159: for x158 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_text.clone()], &[])?)? {
        v_found = x158;
        if rt::ge(&rt::method(&v_found, "start", &[], &[])?, &v_at)? {
            return Ok(rt::slice(&v_text, &v_begin, &rt::method(&v_found, "start", &[], &[])?, &V::None)?);
        }
        v_begin = rt::method(&v_found, "end", &[], &[])?;
    }
    return Ok(rt::slice(&v_text, &v_begin, &V::None, &V::None)?);
}
static SIG__sentence_at: rt::Sig = rt::Sig { name: "_sentence_at", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the care cue at `at` is the referral a described condition hangs on.
///
/// "Shaking that has crept on over months ... is worth a GP appointment" is the same advice for
/// later that an "if" makes it, written as a relative clause instead: the care word comes after
/// the condition rather than in front of it, so reading only backwards called it a verdict now.
pub fn _behind_a_description(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_described = V::Undef;
    let mut v_marker = V::Undef;
    let mut v_found = V::Undef;
    let mut v_cue = V::Undef;
    v_sentence = self::_sentence_at(&[v_said.clone(), v_at.clone()])?;
    if (rt::le(&V::int(rt::len(&v_sentence)?), &rt::sub(&rt::sub(&V::int(rt::len(&v_said)?), &v_at)?, &V::Int(1))?)? && !rt::truthy(&rt::method(&v_sentence, "endswith", &[rt::k(K + 61).clone()], &[])?)) {
        v_sentence = rt::add(&v_sentence, rt::k(K + 56 /* . */))?;
    }
    v_described = self::_a_described_condition(&[v_sentence.clone()])?;
    if !rt::truthy(&v_described) {
        return Ok(V::Bool(false));
    }
    v_marker = V::None;
    'l161: for x160 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 62 /* \\b(?:that|which|who)\\s+ */).clone(), v_sentence.clone(), V::Int(2)], &[])?)? {
        v_found = x160;
        v_marker = v_found.clone();
    }
    if (rt::is_none(&v_marker) || !rt::truthy(&rt::strip(&rt::slice(&v_sentence, &V::None, &rt::method(&v_marker, "start", &[], &[])?, &V::None)?)?)) {
        return Ok(V::Bool(false));
    }
    v_cue = if rt::lt(&v_at, &V::int(rt::len(&v_said)?))? { rt::method(&rt::lower(&v_sentence)?, "find", &[rt::lower(&rt::slice(&v_said, &v_at, &rt::add(&v_at, &V::Int(12))?, &V::None)?)?], &[])? } else { V::Int(-1) };
    return Ok(V::Bool(rt::gt(&v_cue, &rt::method(&v_marker, "start", &[], &[])?)?));
}
static SIG__behind_a_description: rt::Sig = rt::Sig { name: "_behind_a_description", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// True when no "if ..." sits either side of this cue inside its own sentence.
///
/// A condition can come after the cue as well as before it: "it is worth getting it checked if
/// it hurts or gives way" and "see a GP if the arm is weak or numb" are both advice for a
/// condition, and reading only the words in front of the cue made them a verdict now.
pub fn _not_fenced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_rider = V::Undef;
    v_before = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(90))?], &[])?, &v_start, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[rt::index(&rt::method(&v_before, "split", &[rt::k(K + 56 /* . */).clone()], &[])?, &V::Int(-1))?], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&v_end) {
        v_after = rt::index(&rt::method(&rt::slice(&v_said, &v_end, &rt::add(&v_end, &V::Int(90))?, &V::None)?, "split", &[rt::k(K + 56 /* . */).clone()], &[])?, &V::Int(0))?;
        v_fence = rt::method(&rt::g(n::G_CONDITIONAL_AFTER), "search", &[v_after.clone()], &[])?;
        if (rt::truthy(&v_fence) && !rt::truthy(&rt::method(&rt::g(n::G_URGENT_TIME), "search", &[rt::slice(&v_said, &v_start, &rt::add(&v_end, &V::Int(40))?, &V::None)?], &[])?)) {
            v_rider = rt::slice(&v_after, &V::None, &rt::method(&v_fence, "start", &[], &[])?, &V::None)?;
            if !rt::truthy(&rt::method(&rt::g(n::G_COMPARATIVE), "search", &[v_rider.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_fenced: rt::Sig = rt::Sig { name: "_not_fenced", params: &["said", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// True when the word at `at` is said plainly, not under a "not", "less" or "un-".
pub fn _said_without_a_not(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_length = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    if rt::eq_str(&rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(2))?], &[])?, &v_at, &V::None)?, "un") {
        return Ok(V::Bool(false));
    }
    v_before = if rt::truthy(&v_at) { rt::index(&v_text, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 15 /*   */).clone() };
    v_after = rt::slice(&v_text, &rt::add(&v_at, &v_length)?, &rt::add(&rt::add(&v_at, &v_length)?, &V::Int(1))?, &V::None)?;
    if (rt::truthy(&rt::method(&v_before, "isalnum", &[], &[])?) || rt::truthy(&rt::method(&v_after, "isalnum", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G_NEGATED_BEFORE), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(26))?], &[])?, &v_at, &V::None)?], &[])?)));
}
static SIG__said_without_a_not: rt::Sig = rt::Sig { name: "_said_without_a_not", params: &["text", "at", "length"], positional: 3, vararg: false, kwarg: false };

/// `_first`, but a word with a "not", "less" or "un-" in front of it is not that reading.
///
/// "it is common at four and still common at nine, but past ten it is **less usual**" says the
/// opposite of "usual" for the age in question, and "not serious in most cases" is not the same
/// answer as "nothing serious". Every worry cue is read this way, so the reassuring words cannot
/// be borrowed from a sentence that took them back.
pub fn _first_positive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o162 = v_text.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_best = V::None;
    'l164: for x163 in rt::iter(&v_words)? {
        v_word = x163;
        v_start = V::Int(0);
        'l165: loop {
            v_at = rt::method(&v_text, "find", &[v_word.clone(), v_start.clone()], &[])?;
            if rt::lt(&v_at, &V::Int(0))? {
                break 'l165;
            }
            if rt::truthy(&self::_said_without_a_not(&[v_text.clone(), v_at.clone(), V::int(rt::len(&v_word)?)])?) {
                if (rt::is_none(&v_best) || rt::lt(&v_at, &v_best)?) {
                    v_best = v_at.clone();
                }
                break 'l165;
            }
            v_start = rt::add(&v_at, &V::Int(1))?;
        }
    }
    return Ok(v_best.clone());
}
static SIG__first_positive: rt::Sig = rt::Sig { name: "_first_positive", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The first care cue that is not fenced off by an "if ..." or a description in front of it.
///
/// The words a referral is made in are not all in CARE: an answer offers "get looked at" and
/// "Ring your GP or a physio", and a physio, a dentist and a vet are the same kind of referral
/// as a doctor. REFER is read here too, so the referral counts however it is worded.
pub fn _unconditional_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o166 = v_said.clone(); if rt::truthy(&o166) { o166 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_best = V::None;
    'l168: for x167 in rt::iter(&rt::g(n::G_CARE))? {
        v_word = x167;
        v_start = rt::method(&v_said, "find", &[v_word.clone()], &[])?;
        'l169: loop {
            if !rt::ge(&v_start, &V::Int(0))? { break 'l169; }
            if (rt::truthy(&self::_not_fenced(&[v_said.clone(), v_start.clone(), rt::add(&v_start, &V::int(rt::len(&v_word)?))?])?) && !rt::truthy(&self::_behind_a_description(&[v_said.clone(), v_start.clone()])?)) {
                if (rt::is_none(&v_best) || rt::lt(&v_start, &v_best)?) {
                    v_best = v_start.clone();
                }
                break 'l169;
            }
            v_start = rt::method(&v_said, "find", &[v_word.clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
        }
    }
    'l171: for x170 in rt::iter(&rt::method(&rt::g(n::G_REFER), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x170;
        if !rt::truthy(&self::_not_fenced(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l171;
        }
        if (rt::is_none(&v_best) || rt::lt(&rt::method(&v_match, "start", &[], &[])?, &v_best)?) {
            v_best = rt::method(&v_match, "start", &[], &[])?;
        }
        break 'l171;
    }
    return Ok(v_best.clone());
}
static SIG__unconditional_care: rt::Sig = rt::Sig { name: "_unconditional_care", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the person's own line already says the words the answer's fence is written in.
pub fn _the_fence_is_met(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fence = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_line = rt::lower(&{ let o172 = self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o172) { o172 } else { rt::k(K + 3 /*  */).clone() } })?;
    if !rt::truthy(&v_line) {
        v_turns = { let o173 = rt::get(&v_memory, rt::k(K + 46 /* turns */))?; if rt::truthy(&o173) { o173 } else { V::list(vec![]) } };
        v_line = if rt::truthy(&v_turns) { rt::lower(&rt::str(&{ let o174 = rt::get(&{ let o176 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o176) { o176 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 47 /* user */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 3 /*  */).clone() } }))? } else { rt::k(K + 3 /*  */).clone() };
    }
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    v_said = V::set({ let mut t177 = rt::Set::default();
    for x178 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), v_line.clone()], &[])?)? {
    let v_word = x178;
    let y177 = rt::method(&v_word, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?;
    rt::set_put(&mut t177, y177)?;
    }
t177 });
    'l181: for x179 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), rt::lower(&rt::str(&{ let o180 = v_fence.clone(); if rt::truthy(&o180) { o180 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)? {
        v_word = x179;
        if rt::contains(&v_said, &rt::method(&v_word, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_fence_is_met: rt::Sig = rt::Sig { name: "_the_fence_is_met", params: &["fence", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the person has already said how often it happens, so the answer's condition is met.
///
/// `im getting headaches every afternoon` / `what should i do first` / `is that bad` is the person
/// the headache card fences: "if you get them most days" is their "every afternoon" in the card's
/// words. The doubt's own line says only "is that bad", so no words of the fence are in front of
/// it and reading the fence as the answer's condition told them the headache was ordinary on its
/// own, over their own line that it happens every afternoon. Found in review by @loyal-brush.
///
/// Both halves are needed: the fence has to be about how often, and the person has to have said
/// how often, so a chat whose answer fences on something else is untouched by a stray "every day"
/// about the bins.
pub fn _a_frequency_already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fence = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_answered = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::method(&rt::g(n::G_A_FREQUENCY_ASKED), "search", &[rt::str(&{ let o182 = v_fence.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_answered = self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?;
    v_subject = V::set({ let mut t183 = rt::Set::default();
    for x184 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), v_answered.clone()], &[])?)? {
    let v_word = x184;
    let y183 = rt::method(&v_word, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?;
    rt::set_put(&mut t183, y183)?;
    }
t183 });
    'l187: for x185 in rt::iter(&{ let o186 = rt::get(&v_memory, rt::k(K + 46 /* turns */))?; if rt::truthy(&o186) { o186 } else { V::list(vec![]) } })? {
        v_turn = x185;
        v_line = rt::lower(&rt::str(&{ let o188 = rt::get(&{ let o190 = v_turn.clone(); if rt::truthy(&o190) { o190 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 47 /* user */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 3 /*  */).clone() } }))?;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_FREQUENCY_SAID), "search", &[v_line.clone()], &[])?) {
            continue 'l187;
        }
        if !rt::truthy(&v_subject) {
            return Ok(V::Bool(true));
        }
        v_words = V::set({ let mut t191 = rt::Set::default();
        for x192 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), v_line.clone()], &[])?)? {
        let v_word = x192;
        let y191 = rt::method(&v_word, "rstrip", &[rt::k(K + 65 /* s */).clone()], &[])?;
        rt::set_put(&mut t191, y191)?;
        }
t191 });
        if rt::meets(&v_words, &v_subject)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_frequency_already_said: rt::Sig = rt::Sig { name: "_a_frequency_already_said", params: &["fence", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// The answer's own condition, when it sits after the referral in that same sentence.
///
/// "Get up in two stages, drink enough water, and see a doctor if you actually faint or it
/// happens most times you stand" has a referral in it, so the bare "is that bad" after it was
/// answered "Yes, that one wants a proper look rather than watching it" - a claim the answer
/// itself had just contradicted, since the standing up is ordinary and the faint is the thing
/// to watch. A referral with the answer's own "if" after it is not a verdict now: it is the
/// condition the answer named, and that condition is the answer to the bare ask.
pub fn _condition_after_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_care_at = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_sentence = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_later = V::Undef;
    if (rt::is_none(&v_care_at) || rt::lt(&v_care_at, &V::Int(0))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_sentence = rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::slice(&rt::str(&{ let o193 = v_said.clone(); if rt::truthy(&o193) { o193 } else { rt::k(K + 3 /*  */).clone() } }), &v_care_at, &V::None, &V::None)?], &[])?, &V::Int(0))?;
    v_fence = rt::b(B::re_search, &[rt::k(K + 66 /* \\b(?:if|unless|once|when) \\w */).clone(), v_sentence.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_fence) {
        if rt::truthy(&self::_the_call_sentence(&[v_said.clone()])?) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        if (!rt::is_none(&v_memory) && rt::truthy(&self::_past_the_timescale(&[v_said.clone(), v_memory.clone()])?)) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        v_later = self::_when(&[v_said.clone()])?;
        if (rt::truthy(&v_later) && rt::truthy(&self::_a_frequency_already_said(&[v_later.clone(), v_said.clone(), v_memory.clone()])?)) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        if (rt::truthy(&v_later) && rt::truthy(&self::_the_fence_is_met(&[v_later.clone(), v_said.clone(), v_memory.clone()])?)) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        return Ok(if rt::truthy(&v_later) { self::_cut_condition(&[v_later.clone(), V::Int(22)])? } else { rt::k(K + 3 /*  */).clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[v_sentence.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COMPARATIVE), "search", &[rt::slice(&v_sentence, &V::None, &rt::method(&v_fence, "start", &[], &[])?, &V::None)?], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(self::_cut_condition(&[self::_when(&[v_said.clone()])?, V::Int(22)])?);
}
static SIG__condition_after_care: rt::Sig = rt::Sig { name: "_condition_after_care", params: &["said", "care_at", "memory"], positional: 3, vararg: false, kwarg: false };

pub fn _cut_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_most = a[1].clone();
    v_when = rt::method(&rt::str(&{ let o194 = v_when.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 3 /*  */).clone() } }), "strip", &[rt::k(K + 67 /*  ,. */).clone()], &[])?;
    if rt::le(&V::int(rt::len(&rt::split(&v_when)?)?), &v_most)? {
        return Ok(v_when.clone());
    }
    v_when = rt::method(&rt::index(&rt::method(&rt::g(n::G_CONDITION_CLAUSE), "split", &[v_when.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 67 /*  ,. */).clone()], &[])?;
    return Ok(v_when.clone());
}
static SIG__cut_condition: rt::Sig = rt::Sig { name: "_cut_condition", params: &["when", "most"], positional: 2, vararg: false, kwarg: false };

/// Where the answer's first sentence ends, so a later one can be told apart from it.
pub fn _first_sentence_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 68 /* [.!?](?:\\s|$) */).clone(), rt::str(&{ let o195 = v_said.clone(); if rt::truthy(&o195) { o195 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(&v_found, "end", &[], &[])? } else { V::int(rt::len(&rt::str(&{ let o196 = v_said.clone(); if rt::truthy(&o196) { o196 } else { rt::k(K + 3 /*  */).clone() } }))?) });
}
static SIG__first_sentence_end: rt::Sig = rt::Sig { name: "_first_sentence_end", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the referral at `at` is the answer telling the person to do something.
///
/// The words a referral is made in come in two shapes. One is an instruction: "ring the vet",
/// "get it looked at", and the cue itself is the verb. The other only names the appointment:
/// "worth a GP visit", "a job for the vet". The second shape is how an answer writes its list
/// of warning signs - "Pins and needles in the fingers that wake you is worth a GP visit" - and
/// that is a pointer to a different symptom, not advice about the wrist that is "usually an
/// overused tendon". So it is the declarative shape that has to be in the answer's opening to
/// count, and a later one is a warning rather than a referral.
pub fn _told_to_act(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    v_said = rt::str(&{ let o197 = v_said.clone(); if rt::truthy(&o197) { o197 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_DECLARATIVE_REFERRAL), "match", &[v_said.clone(), v_at.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&v_at, &self::_first_sentence_end(&[v_said.clone()])?)?));
}
static SIG__told_to_act: rt::Sig = rt::Sig { name: "_told_to_act", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// The answer's own referral, from its first sentence or from a later one that tells them to act.
///
/// The knee answer's referral is its last sentence, and reading only the opening answered the
/// knee with "that one is the ordinary kind, so no". A later sentence that only states some
/// OTHER symptom is worth a visit is a warning about that symptom, not advice about this one,
/// so a referral out of the first sentence has to be an instruction.
pub fn _referral(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_care = V::Undef;
    let mut v_stated = V::Undef;
    v_care = self::_unconditional_care(&[v_said.clone()])?;
    if rt::is_none(&v_care) {
        v_stated = rt::method(&rt::g(n::G_DECLARATIVE_REFERRAL), "search", &[rt::str(&{ let o198 = v_said.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
        if (!rt::is_none(&v_stated) && rt::truthy(&self::_not_fenced(&[v_said.clone(), rt::method(&v_stated, "start", &[], &[])?, rt::method(&v_stated, "end", &[], &[])?])?)) {
            return Ok(rt::method(&v_stated, "start", &[], &[])?);
        }
        return Ok(V::None);
    }
    if rt::le(&v_care, &self::_first_sentence_end(&[v_said.clone()])?)? {
        return Ok(v_care.clone());
    }
    return Ok(if rt::truthy(&self::_told_to_act(&[v_said.clone(), v_care.clone()])?) { v_care.clone() } else { V::None });
}
static SIG__referral: rt::Sig = rt::Sig { name: "_referral", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the care cue at `at` is a recommendation, not a warning behind a condition.
///
/// The answer that says both halves - "It is common at four and still common at nine, but past
/// ten it is less usual ... so it is worth a GP visit whatever the age" - was read as the
/// ordinary kind because "common" comes first, and a twelve-year-old still wetting the bed was
/// told "Nothing in that sounded like a warning sign". A "worth a GP visit" is a thing to do
/// whatever the age, so it answers the ask rather than the words in front of it.
pub fn _a_plain_go(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_at = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_window = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o199 = v_said.clone(); if rt::truthy(&o199) { o199 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_window = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(24))?], &[])?, &rt::add(&v_at, &V::Int(24))?, &V::None)?;
    return Ok(V::Bool({ let mut r200 = false;
    'g200: for x201 in rt::iter(&rt::g(n::G_GO_FROM))? {
    let v_word = x201;
    if rt::contains(&v_window, &v_word)? { r200 = true; break 'g200; }
    }
r200 }));
}
static SIG__a_plain_go: rt::Sig = rt::Sig { name: "_a_plain_go", params: &["at", "said"], positional: 2, vararg: false, kwarg: false };

/// The answer's first sentence or two, where its verdict and its first instruction live.
///
/// A word searched for anywhere finds the wrong sentence as often as the right one: the gas
/// bill answer carries a "usually" about tariffs three sentences in, and reading that as the
/// verdict turned "is that bad" after it into "that one is the ordinary kind, so no".
pub fn _opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o202 = v_said.clone(); if rt::truthy(&o202) { o202 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(rt::method(rt::k(K + 15 /*   */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?], &[])?);
}
static SIG__opening: rt::Sig = rt::Sig { name: "_opening", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The words in the person's own line that name what they are asking about.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::set({ let mut t203 = rt::Set::default();
    for x204 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), self::_flat(&[v_line.clone()])?], &[])?)? {
    let v_word = x204;
    if !!rt::contains(&rt::g(n::G_THING_WORDS), &v_word)? { continue; }
    let y203 = v_word.clone();
    rt::set_put(&mut t203, y203)?;
    }
t203 }));
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a sentence names a clinician, plainly, about the thing the person asked about.
pub fn _referral_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_sentence = V::Undef;
    v_thing = self::_the_thing(&[v_line.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    'l207: for x205 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o206 = v_said.clone(); if rt::truthy(&o206) { o206 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x205;
        if !rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_sentence.clone()], &[])?) {
            continue 'l207;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FENCED_IN_SENTENCE), "search", &[v_sentence.clone()], &[])?) {
            continue 'l207;
        }
        if rt::meets(&v_thing, &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 64 /* [a-z']{4,} */).clone(), rt::lower(&v_sentence)?], &[])?], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__referral_about_the_thing: rt::Sig = rt::Sig { name: "_referral_about_the_thing", params: &["said", "line"], positional: 2, vararg: false, kwarg: false };

/// Whether the "step" is only the person's own words said back to them.
///
/// "i want to be more organised" was met with "Be more organised - fair enough. What's stopped
/// it happening so far?", and the first clause of that is the wish itself: answering "what
/// should i do first" with "Be more organised, and take it from there" tells nobody anything.
/// A short step whose every content word is in the line the person just wrote is that echo.
pub fn _echoes_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_want = V::Undef;
    let mut v_have = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_said = rt::k(K + 3 /*  */).clone();
    'l209: for x208 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x208;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 47 /* user */))?)) {
            v_said = rt::str(&rt::index(&v_turn, rt::k(K + 47 /* user */))?);
            break 'l209;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::memory::topics::ID, "content")?;
    let p210_0 = rt::b(B::set, &[crate::memory::topics::content(&[v_step.clone()])?], &[])?;
    let p210_1 = rt::b(B::set, &[crate::memory::topics::content(&[v_said.clone()])?], &[])?;
    v_want = p210_0;
    v_have = p210_1;
    if (!rt::truthy(&v_want) || rt::gt(&V::int(rt::len(&v_want)?), &V::Int(3))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::sub(&v_want, &v_have)?)));
}
static SIG__echoes_the_person: rt::Sig = rt::Sig { name: "_echoes_the_person", params: &["step", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `reply` is one of the lines that says the step has not changed, else False.
pub fn _kept_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = rt::strip(&self::_flat(&[v_reply.clone()])?)?;
    return Ok(V::Bool({ let mut r211 = false;
    'g211: for x212 in rt::iter(&rt::g(n::G_STEP_KEPT_LINES))? {
    let v_line = x212;
    if rt::truthy(&rt::b(B::re_fullmatch, &[self::_own_pattern(&[v_line.clone()])?, v_plain.clone(), V::Int(2)], &[])?) { r211 = true; break 'g211; }
    }
r211 }));
}
static SIG__kept_step: rt::Sig = rt::Sig { name: "_kept_step", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether a line the person sent was nothing but their verdict on the news above it.
pub fn _only_a_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&self::_flat(&[{ let o213 = v_line.clone(); if rt::truthy(&o213) { o213 } else { rt::k(K + 3 /*  */).clone() } }])?)?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    let r214: Result<(), rt::Exc> = 't214: {
        let _ = rt::tr!('t214, rt::import_from(crate::compose::fallback::ID, "reads_as_a_verdict"));
        Ok(())
    };
    if let Err(e214) = r214 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r215: Result<(), rt::Exc> = 't215: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t215, crate::compose::fallback::reads_as_a_verdict(&[v_text.clone(), V::None])))));
        Ok(())
    };
    if let Err(e215) = r215 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__only_a_verdict: rt::Sig = rt::Sig { name: "_only_a_verdict", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The bot's own last line, the one the person has just read. "" when there is not one.
pub fn _the_line_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l217: for x216 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x216;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 41 /* bot */))?)) {
            return Ok(rt::str(&rt::index(&v_turn, rt::k(K + 41 /* bot */))?));
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_line_just_given: rt::Sig = rt::Sig { name: "_the_line_just_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bot's line before its last one, when the last one was only a question.
///
/// A question the bot asked is not an answer: there is no step in it to hand over, and the answer
/// the person is asking about is the one before it. "" when there is not one.
pub fn _the_answer_before_that(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_seen = V::Int(0);
    'l219: for x218 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x218;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 41 /* bot */))?)) {
            let z220 = V::Int(1);
            rt::iadd(&mut v_seen, &z220)?;
            if rt::eq(&v_seen, &V::Int(2)) {
                return Ok(rt::str(&rt::index(&v_turn, rt::k(K + 41 /* bot */))?));
            }
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_answer_before_that: rt::Sig = rt::Sig { name: "_the_answer_before_that", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _word_runs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_size = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&self::_flat(&[v_text.clone()])?)?;
    return Ok(V::set({ let mut t221 = rt::Set::default();
    for x222 in rt::iter(&rt::b(B::range, &[rt::b(B::max, &[V::Int(0), rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?], &[])?)? {
    let v_at = x222;
    let y221 = rt::b(B::tuple, &[rt::slice(&v_words, &v_at, &rt::add(&v_at, &v_size)?, &V::None)?], &[])?;
    rt::set_put(&mut t221, y221)?;
    }
t221 }));
}
static SIG__word_runs: rt::Sig = rt::Sig { name: "_word_runs", params: &["text", "size"], positional: 2, vararg: false, kwarg: false };

/// Whether saying `line` now would hand the person a sentence they have just read.
///
/// A five-word run in common is the whole sentence in the cases that matter ("Keep it plain and
/// separate: one new food next to one they already eat"), and it cannot be a coincidence: the
/// composer builds its steps out of the answer's own words, so a run that long is the answer's
/// words coming back. Anything shorter is shared phrasing and is allowed.
pub fn _says_it_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = a[1].clone();
    return Ok(V::Bool(rt::meets(&self::_word_runs(&[v_line.clone(), V::Int(5)])?, &self::_word_runs(&[v_said.clone(), V::Int(5)])?)?));
}
static SIG__says_it_again: rt::Sig = rt::Sig { name: "_says_it_again", params: &["line", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether the person's own last line was a bare step ask too.
pub fn _already_asked_for_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l224: for x223 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x223;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 47 /* user */))?)) {
            return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STEP), "match", &[self::_flat(&[rt::index(&v_turn, rt::k(K + 47 /* user */))?])?], &[])?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_asked_for_a_step: rt::Sig = rt::Sig { name: "_already_asked_for_a_step", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The one sentence of the answer that holds its judgement, whole.
pub fn _the_referral_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_at = V::Undef;
    let mut v_start = V::Undef;
    v_text = rt::str(&{ let o225 = v_said.clone(); if rt::truthy(&o225) { o225 } else { rt::k(K + 3 /*  */).clone() } });
    v_at = self::_first(&[rt::lower(&v_text)?, rt::g(n::G_CARE)])?;
    if rt::is_none(&v_at) {
        v_at = V::Int(0);
    }
    v_start = rt::b(B::max, &[rt::method(&v_text, "rfind", &[rt::k(K + 69 /* .  */).clone(), V::Int(0), v_at.clone()], &[])?, rt::method(&v_text, "rfind", &[rt::k(K + 70 /* ?  */).clone(), V::Int(0), v_at.clone()], &[])?, rt::method(&v_text, "rfind", &[rt::k(K + 71 /* !  */).clone(), V::Int(0), v_at.clone()], &[])?], &[])?;
    return Ok(rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::strip(&rt::slice(&v_text, &rt::add(&v_start, &V::Int(1))?, &V::None, &V::None)?)?], &[])?, &V::Int(0))?);
}
static SIG__the_referral_sentence: rt::Sig = rt::Sig { name: "_the_referral_sentence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the person's own line names the thing the answer set as its threshold.
///
/// "A dog that will not eat for a day is worth a call to the vet" over "my dog wont eat" is the
/// answer's own yes: the threshold is what they are asking about, so handing it back as "Not yet.
/// The point where it wants a person: a dog that will not eat for a day" argues with the answer.
/// Two content words in common is the test, because the two are written by different people
/// ("wont eat" against "will not eat") and the overlap is what a reader sees.
pub fn _the_line_is_the_threshold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stated = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_have = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "content")?;
    let p226_0 = rt::b(B::set, &[crate::memory::topics::content(&[v_stated.clone()])?], &[])?;
    let p226_1 = rt::b(B::set, &[crate::memory::topics::content(&[v_line.clone()])?], &[])?;
    v_want = p226_0;
    v_have = p226_1;
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::bit_and(&v_want, &v_have)?)?), &V::Int(2))?));
}
static SIG__the_line_is_the_threshold: rt::Sig = rt::Sig { name: "_the_line_is_the_threshold", params: &["stated", "line"], positional: 2, vararg: false, kwarg: false };

/// Whether the step is most of what the bot said last turn, so quoting it repeats it.
///
/// "Long one? Give yourself half an hour doing nothing before the next thing." is a whole
/// answer that is one instruction, and handing it back as the step said the person's last two
/// lines over again. A clause out of a longer answer is not that: the rest of the answer was
/// there, so the step adds to what they read rather than replacing it.
pub fn _most_of_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_heard = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_have = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "content")?;
    let p227_0 = rt::b(B::set, &[crate::memory::topics::content(&[v_step.clone()])?], &[])?;
    let p227_1 = rt::b(B::set, &[crate::memory::topics::content(&[v_heard.clone()])?], &[])?;
    v_want = p227_0;
    v_have = p227_1;
    if (!rt::truthy(&v_want) || !rt::truthy(&v_have)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&rt::div(&V::int(rt::len(&rt::bit_and(&v_want, &v_have)?)?), &V::int(rt::len(&v_have)?))?, &V::Float(0.8))?));
}
static SIG__most_of_the_line: rt::Sig = rt::Sig { name: "_most_of_the_line", params: &["step", "heard"], positional: 2, vararg: false, kwarg: false };

/// The first thing the answer told them to do, in the answer's own words.
pub fn _step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    v_found = V::list({ let mut l228: Vec<V> = Vec::new();
    for x229 in rt::iter(&self::_steps(&[v_said.clone()])?)? {
    let v_one = x229;
    if !!rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_OPEN), "match", &[v_one.clone()], &[])?) { continue; }
    l228.push(v_one.clone());
    }
l228 });
    v_found = V::list({ let mut l230: Vec<V> = Vec::new();
    for x231 in rt::iter(&v_found)? {
    let v_one = x231;
    if !!rt::truthy(&rt::method(&rt::g(n::G_A_STATEMENT), "match", &[v_one.clone()], &[])?) { continue; }
    l230.push(v_one.clone());
    }
l230 });
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG__step: rt::Sig = rt::Sig { name: "_step", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first thing on a list the answer wrote after a colon, in the answer's own words.
///
/// "The things that work: same wake-up time every day, no caffeine after early afternoon" has
/// given a move without writing one as an instruction, and a person who asks for tips wants
/// that first one, not a request to say what they have tried. Only a colon list, and only its
/// first item, so nothing here reads a sentence that was not written as a list.
pub fn _listed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_item = V::Undef;
    let mut v_words = V::Undef;
    'l234: for x232 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o233 = v_said.clone(); if rt::truthy(&o233) { o233 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x232;
        if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_OPEN), "match", &[rt::strip(&v_sentence)?], &[])?) {
            continue 'l234;
        }
        let w235 = rt::method(&v_sentence, "partition", &[rt::k(K + 72 /* :  */).clone()], &[])?;
        let u235 = rt::unpack(&w235, 3)?;
        v_head = u235[0].clone();
        v_colon = u235[1].clone();
        v_tail = u235[2].clone();
        if (!rt::truthy(&v_colon) || rt::lt(&rt::method(&v_tail, "count", &[rt::k(K + 58 /* , */).clone()], &[])?, &V::Int(2))?) {
            continue 'l234;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_HEAD_REFUSES), "search", &[v_head.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_HELPS), "search", &[v_head.clone()], &[])?)) {
            continue 'l234;
        }
        'l237: for x236 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 73 /* ,| and  */).clone(), v_tail.clone()], &[])?)? {
            v_item = x236;
            v_item = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::method(&v_item, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?)?], &[])?;
            v_words = rt::split(&v_item)?;
            if !{ let c238_0 = V::Int(3); let c238_1 = V::int(rt::len(&v_words)?); rt::le(&c238_0, &c238_1)? && { let c238_2 = rt::g(n::G_STEP_WORDS); rt::le(&c238_1, &c238_2)? } } {
                continue 'l237;
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_OPEN), "match", &[v_item.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_OPEN), "match", &[v_item.clone()], &[])?)) {
                continue 'l237;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_DESCRIBES), "search", &[v_item.clone()], &[])?) {
                continue 'l237;
            }
            return Ok(v_item.clone());
        }
    }
    return Ok(V::None);
}
static SIG__listed: rt::Sig = rt::Sig { name: "_listed", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The longest cut of `head` before one of these joins that is still a step, or "".
pub fn _cut_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_joins = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_join = V::Undef;
    let mut v_at = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_cut_words = V::Undef;
    v_best = rt::k(K + 3 /*  */).clone();
    'l240: for x239 in rt::iter(&v_joins)? {
        v_join = x239;
        v_at = rt::method(&v_head, "find", &[v_join.clone()], &[])?;
        'l241: loop {
            if !rt::gt(&v_at, &V::Int(0))? { break 'l241; }
            v_cut = rt::method(&rt::slice(&v_head, &V::None, &v_at, &V::None)?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
            v_cut_words = rt::split(&v_cut)?;
            if ({ let c242_0 = V::Int(4); let c242_1 = V::int(rt::len(&v_cut_words)?); rt::le(&c242_0, &c242_1)? && { let c242_2 = rt::g(n::G_STEP_WORDS); rt::le(&c242_1, &c242_2)? } } && !rt::contains(&rt::g(n::G_HANGING), &rt::lower(&rt::index(&v_cut_words, &V::Int(-1))?)?)? && rt::gt(&V::int(rt::len(&v_cut)?), &V::int(rt::len(&v_best)?))?) {
                v_best = v_cut.clone();
            }
            v_at = rt::method(&v_head, "find", &[v_join.clone(), rt::add(&v_at, &V::Int(1))?], &[])?;
        }
    }
    return Ok(v_best.clone());
}
static SIG__cut_on: rt::Sig = rt::Sig { name: "_cut_on", params: &["head", "joins"], positional: 2, vararg: false, kwarg: false };

/// A step of more than STEP_WORDS words, cut on a joining word, or "" if it cannot be cut.
pub fn _shorten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_best = V::Undef;
    if rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_STEP_WORDS))? {
        return Ok(v_head.clone());
    }
    v_best = self::_cut_on(&[v_head.clone(), rt::g(n::G_TRIM)])?;
    if rt::truthy(&v_best) {
        return Ok(v_best.clone());
    }
    if (rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_LONG_STEP_WORDS))? && !rt::contains(&rt::g(n::G_HANGING), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) {
        return Ok(v_head.clone());
    }
    return Ok(self::_cut_on(&[v_head.clone(), rt::g(n::G_TRIM_INSTRUMENT)])?);
}
static SIG__shorten: rt::Sig = rt::Sig { name: "_shorten", params: &["head", "words"], positional: 2, vararg: false, kwarg: false };

/// The part up to the first " and " or " then " that is not inside a between/both frame.
pub fn _cut_at_a_join(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_keep_until = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_at = V::Undef;
    v_keep_until = V::Int(0);
    'l244: for x243 in rt::iter(&rt::method(&rt::g(n::G_FRAME_AND), "finditer", &[v_part.clone()], &[])?)? {
        v_frame = x243;
        if rt::gt(&rt::method(&v_frame, "end", &[], &[])?, &v_keep_until)? {
            v_keep_until = rt::method(&v_frame, "end", &[], &[])?;
        }
    }
    'l246: for x245 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 75 /*  and | then  */).clone(), v_part.clone()], &[])?)? {
        v_at = x245;
        if rt::lt(&rt::method(&v_at, "start", &[], &[])?, &v_keep_until)? {
            continue 'l246;
        }
        return Ok(rt::slice(&v_part, &V::None, &rt::method(&v_at, "start", &[], &[])?, &V::None)?);
    }
    return Ok(v_part.clone());
}
static SIG__cut_at_a_join: rt::Sig = rt::Sig { name: "_cut_at_a_join", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The part of an instruction up to where it stops being one instruction.
///
/// The break is the first comma that is followed by a new instruction ("Put the child's name and
/// class in the subject, say what you have noticed"), not the first " and ": cutting at " and "
/// quoted "Put the child's name", a noun phrase, and the step templates then mangled it into
/// "Put the child's name, before anything else on that list." A comma that hands the same
/// instruction on ("stop driving and get them changed, or you will score the discs too") is not
/// a break, and with none of either the whole part is the clause.
pub fn _first_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_and_break = a[1].clone();
    let mut v_at = V::Undef;
    'l251: for x247 in { let mut l248: Vec<V> = Vec::new();
    for x249 in rt::iter(&rt::b(B::enumerate, &[v_part.clone()], &[])?)? {
    let u250 = rt::unpack(&x249, 2)?;
    let v_index = u250[0].clone();
    let v_char = u250[1].clone();
    if !rt::eq_str(&v_char, ",") { continue; }
    l248.push(v_index.clone());
    }
l248 }.into_iter() {
        v_at = x247;
        if (!rt::truthy(&v_and_break) && rt::truthy(&rt::method(&rt::g(n::G_ORDER_CONTINUES), "match", &[rt::slice(&v_part, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?], &[])?)) {
            continue 'l251;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_CONTINUES), "match", &[rt::slice(&v_part, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?], &[])?) {
            return Ok(rt::slice(&v_part, &V::None, &v_at, &V::None)?);
        }
    }
    if !rt::truthy(&v_and_break) {
        return Ok(v_part.clone());
    }
    return Ok(self::_cut_at_a_join(&[v_part.clone()])?);
}
static SIG__first_clause: rt::Sig = rt::Sig { name: "_first_clause", params: &["part", "and_break"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's own last question was an offer the person may be taking up.
pub fn _an_offer_is_waiting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_last = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o252 = v_said.clone(); if rt::truthy(&o252) { o252 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 43 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_text.clone()], &[])?, &V::Int(-1))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OFFER_QUESTION), "search", &[v_last.clone()], &[])?)));
}
static SIG__an_offer_is_waiting: rt::Sig = rt::Sig { name: "_an_offer_is_waiting", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's own last line was one of its comfort lines.
///
/// A step asked for after a comfort line already has an owner: `step_when_low`, in the module
/// that said it, answers with the first step of a bad day ("something to eat, a shower, ten
/// minutes outside"). The subject of that thread is how they feel, so naming the bot's own
/// question back at them ("is there one thing you can check?") is the colder reply and would
/// take the turn off the module that knows what to say. The sets live with the modules that
/// speak them, so they are read here rather than imported at the top of this file.
pub fn _after_a_comfort_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o253 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 41 /* bot */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    let r254: Result<(), rt::Exc> = 't254: {
        let _ = rt::tr!('t254, rt::import_from(crate::compose::fallback::ID, "COMFORT_SAID"));
        let _ = rt::tr!('t254, rt::import_from(crate::modules::ID, "chat"));
        v_lines = rt::tr!('t254, rt::add(&rt::tr!('t254, rt::b(B::tuple, &[rt::g(crate::compose::fallback::n::G_COMFORT_SAID)], &[])), &rt::tr!('t254, rt::b(B::tuple, &[rt::tr!('t254, rt::b(B::getattr_, &[V::Module(crate::modules::chat::ID), rt::k(K + 76 /* FEELING_SAID */).clone(), rt::k(K + 77).clone()], &[]))], &[]))));
        Ok(())
    };
    if let Err(e254) = r254 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool({ let mut r255 = false;
    'g255: for x256 in rt::iter(&v_lines)? {
    let v_line = x256;
    if (rt::truthy(&v_line) && rt::contains(&v_said, &rt::lower(&v_line)?)?) { r255 = true; break 'g255; }
    }
r255 }));
}
static SIG__after_a_comfort_line: rt::Sig = rt::Sig { name: "_after_a_comfort_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bot's own last question, as the thing the person can answer, or "" if it is too long.
pub fn _the_question_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_split = V::Undef;
    let mut v_front = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o257 = v_said.clone(); if rt::truthy(&o257) { o257 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 43 /* ? */).clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_text.clone()], &[])?, &V::Int(-1))?)?;
    if !rt::truthy(&self::_is_a_question(&[v_last.clone()])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_asked = rt::method(&rt::slice(&v_last, &V::None, &V::Int(-1), &V::None)?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
    v_split = rt::method(&rt::g(n::G__A_DASH), "match", &[v_asked.clone()], &[])?;
    if rt::truthy(&v_split) {
        v_front = rt::method(&rt::method(&v_split, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
        v_rest = rt::method(&rt::method(&v_split, "group", &[V::Int(2)], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
        if (rt::truthy(&rt::method(&rt::g(n::G__AN_OPENER), "match", &[v_front.clone()], &[])?) && rt::truthy(&self::_is_a_question(&[rt::add(&v_rest, rt::k(K + 43 /* ? */))?])?)) {
            v_front = v_rest.clone();
        }
        v_asked = v_front.clone();
    }
    if rt::truthy(&rt::method(&rt::g(n::G__INVITATION), "match", &[v_asked.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (!rt::truthy(&v_asked) || rt::gt(&V::int(rt::len(&rt::split(&v_asked)?)?), &V::Int(14))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_words = rt::split(&v_asked)?;
    if !rt::contains(rt::k(K + 78), &rt::index(&v_words, &V::Int(0))?)? {
        let w258 = rt::add(&rt::lower(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?;
        rt::set_index(&v_words, &V::Int(0), w258)?;
    }
    return Ok(rt::method(rt::k(K + 15 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_question_asked: rt::Sig = rt::Sig { name: "_the_question_asked", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's own last line finished on a question put to the person.
pub fn _ends_on_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_last = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o259 = v_said.clone(); if rt::truthy(&o259) { o259 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 43 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_text.clone()], &[])?, &V::Int(-1))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_QUESTION_FRAME), "match", &[v_last.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION_FRAME), "match", &[rt::index(&rt::method(&v_last, "rsplit", &[rt::k(K + 79 /* ,  */).clone(), V::Int(1)], &[])?, &V::Int(-1))?], &[])?))));
}
static SIG__ends_on_a_question: rt::Sig = rt::Sig { name: "_ends_on_a_question", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether this sentence of a bot line is a question put to the person.
pub fn _is_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o260 = v_sentence.clone(); if rt::truthy(&o260) { o260 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 43 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_QUESTION_FRAME), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_QUESTION_FRAME), "match", &[rt::index(&rt::method(&v_text, "rsplit", &[rt::k(K + 79 /* ,  */).clone(), V::Int(1)], &[])?, &V::Int(-1))?], &[])?)));
}
static SIG__is_a_question: rt::Sig = rt::Sig { name: "_is_a_question", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// Every step the answer gave, in the answer's own words, in the order it gave them.
pub fn _steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_at_sentence = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_at = V::Undef;
    let mut v_chunk = V::Undef;
    let mut v_part = V::Undef;
    let mut v_spread = V::Undef;
    let mut v_words = V::Undef;
    let mut v_protected = V::Undef;
    let mut v_opening = V::Undef;
    let mut v__ = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_head = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_trimmed = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "RED_FLAG")?;
    v_found = V::list(vec![]);
    v_parts = V::list(vec![]);
    'l263: for x261 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o262 = v_said.clone(); if rt::truthy(&o262) { o262 } else { rt::k(K + 3 /*  */).clone() } })], &[])?], &[])?)? {
        let w264 = x261;
        let u264 = rt::unpack(&w264, 2)?;
        v_at_sentence = u264[0].clone();
        v_sentence = u264[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_OPEN), "match", &[rt::strip(&v_sentence)?], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[rt::strip(&v_sentence)?], &[])?) || rt::truthy(&self::_is_a_question(&[v_sentence.clone()])?) || rt::truthy(&self::_is_an_explanation(&[v_sentence.clone()])?)) {
            continue 'l263;
        }
        v_opened = if !rt::truthy(&v_at_sentence) { rt::method(&rt::g(n::G_THEN_OPEN), "sub", &[rt::k(K + 3 /*  */).clone(), rt::strip(&v_sentence)?], &[])? } else { v_sentence.clone() };
        if !rt::is(&v_opened, &v_sentence) {
            v_sentence = rt::add(&rt::method(&rt::slice(&v_opened, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_opened, &V::Int(1), &V::None, &V::None)?)?;
            if !rt::truthy(&v_sentence) {
                continue 'l263;
            }
        }
        v_raw = rt::method(&rt::g(n::G_SPLIT), "split", &[v_sentence.clone()], &[])?;
        v_kept = V::list(vec![]);
        'l266: for x265 in rt::iter(&rt::b(B::enumerate, &[v_raw.clone()], &[])?)? {
            let w267 = x265;
            let u267 = rt::unpack(&w267, 2)?;
            v_at = u267[0].clone();
            v_chunk = u267[1].clone();
            if (rt::truthy(&rt::rem(&v_at, &V::Int(2))?) || !rt::truthy(&rt::strip(&v_chunk)?)) {
                continue 'l266;
            }
            let _ = rt::method(&v_kept, "append", &[V::tuple(vec![rt::strip(&v_chunk)?, if rt::truthy(&v_kept) { rt::index(&v_raw, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 3 /*  */).clone() }])], &[])?;
        }
        if (rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? && rt::truthy(&rt::method(&rt::g(n::G_CONTRAST), "search", &[rt::index(&rt::index(&v_kept, &V::Int(0))?, &V::Int(0))?], &[])?) && rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[rt::split(&rt::index(&rt::index(&v_kept, &V::Int(1))?, &V::Int(0))?)?])?)?) {
            v_kept = rt::slice(&v_kept, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? && !rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[rt::split(&rt::index(&rt::index(&v_kept, &V::Int(0))?, &V::Int(0))?)?])?)?) {
            v_kept = rt::slice(&v_kept, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? && { let mut r268 = true;
        'g268: for x269 in rt::iter(&rt::slice(&v_kept, &V::Int(1), &V::None, &V::None)?)? {
        let u270 = rt::unpack(&x269, 2)?;
        let v__ = u270[0].clone();
        let v_sep = u270[1].clone();
        if !rt::eq_str(&v_sep, ": ") { r268 = false; break 'g268; }
        }
r268 }) {
            let _ = rt::method(&v_parts, "append", &[V::tuple(vec![rt::join(rt::k(K + 72 /* :  */), { let mut l271: Vec<V> = Vec::new();
            for x272 in rt::iter(&v_kept)? {
            let u273 = rt::unpack(&x272, 2)?;
            let v_text = u273[0].clone();
            let v__ = u273[1].clone();
            l271.push(v_text.clone());
            }
l271 })?, V::Bool(true)])], &[])?;
        }
        let _ = rt::method(&v_parts, "extend", &[rt::generator({ let mut l274: Vec<V> = Vec::new();
        for x275 in rt::iter(&v_kept)? {
        let u276 = rt::unpack(&x275, 2)?;
        let v_text = u276[0].clone();
        let v__ = u276[1].clone();
        l274.push(V::tuple(vec![v_text.clone(), V::Bool(false)]));
        }
l274 })], &[])?;
    }
    'l278: for x277 in rt::iter(&v_parts)? {
        let w279 = x277;
        let u279 = rt::unpack(&w279, 2)?;
        v_part = u279[0].clone();
        v_spread = u279[1].clone();
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
            continue 'l278;
        }
        v_part = rt::b(B::re_sub, &[rt::k(K + 80 /* \\([^)]*\\)|\\S*\\.(?:com|co\\.uk|org|net|gov)\\S* */).clone(), rt::k(K + 15 /*   */).clone(), v_part.clone()], &[])?;
        v_part = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::method(&v_part, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?)?], &[])?;
        if !rt::truthy(&v_part) {
            continue 'l278;
        }
        v_words = rt::split(&v_part)?;
        if (!rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[v_words.clone()])?)? || rt::truthy(&rt::method(&rt::g(n::G_COPULA), "match", &[v_part.clone()], &[])?)) {
            continue 'l278;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TARGET_SHAPE), "match", &[v_part.clone()], &[])?) {
            continue 'l278;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_TALK), "search", &[v_part.clone()], &[])?) {
            continue 'l278;
        }
        v_protected = rt::b(B::re_sub, &[rt::k(K + 81 /* (?<=\\d) and (?=[\\d.]) */).clone(), rt::k(K + 82 /*  \u{0}  */).clone(), v_part.clone()], &[])?;
        if rt::truthy(&v_spread) {
            let w280 = rt::method(&v_protected, "partition", &[rt::k(K + 72 /* :  */).clone()], &[])?;
            let u280 = rt::unpack(&w280, 3)?;
            v_opening = u280[0].clone();
            v__ = u280[1].clone();
            v_detail = u280[2].clone();
            v_opening = rt::method(&self::_first_clause(&[v_opening.clone(), V::Bool(false)])?, "replace", &[rt::k(K + 83 /* \u{0} */).clone(), rt::k(K + 84 /* and */).clone()], &[])?;
            v_opening = rt::method(&v_opening, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?;
            v_detail = rt::method(&rt::method(&v_detail, "replace", &[rt::k(K + 83 /* \u{0} */).clone(), rt::k(K + 84 /* and */).clone()], &[])?, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?;
            if rt::truthy(&rt::method(&rt::g(n::G_DETAIL_STATEMENT), "search", &[v_detail.clone()], &[])?) {
                v_detail = rt::k(K + 3 /*  */).clone();
            } else {
                v_detail = rt::method(&self::_first_clause(&[v_detail.clone(), V::Bool(true)])?, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?;
            }
            v_head = if rt::truthy(&v_detail) { rt::rem(rt::k(K + 85 /* %s: %s */), &V::tuple(vec![v_opening.clone(), v_detail.clone()]))? } else { v_opening.clone() };
            if (rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G_STEP_WORDS))? && rt::contains(&v_detail, rt::k(K + 58 /* , */))?) {
                v_detail = rt::method(&rt::index(&rt::method(&v_detail, "split", &[rt::k(K + 58 /* , */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?;
                v_head = if rt::truthy(&v_detail) { rt::rem(rt::k(K + 85 /* %s: %s */), &V::tuple(vec![v_opening.clone(), v_detail.clone()]))? } else { v_opening.clone() };
            }
            if rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G_STEP_WORDS))? {
                v_head = { let o281 = self::_shorten(&[v_opening.clone(), rt::split(&v_opening)?])?; if rt::truthy(&o281) { o281 } else { v_opening.clone() } };
            }
        } else {
            v_clause = rt::method(&rt::method(&self::_first_clause(&[v_protected.clone(), V::Bool(true)])?, "replace", &[rt::k(K + 83 /* \u{0} */).clone(), rt::k(K + 84 /* and */).clone()], &[])?, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?;
            v_head = if rt::ge(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? { self::_shorten(&[v_clause.clone(), rt::split(&v_clause)?])? } else { rt::k(K + 3 /*  */).clone() };
            if !rt::truthy(&v_head) {
                v_trimmed = rt::index(&rt::b(B::re_split, &[rt::k(K + 86 /* ,? then  */).clone(), v_part.clone()], &[])?, &V::Int(0))?;
                v_head = if rt::ge(&V::int(rt::len(&rt::split(&v_trimmed)?)?), &V::Int(2))? { self::_shorten(&[v_trimmed.clone(), rt::split(&v_trimmed)?])? } else { rt::k(K + 3 /*  */).clone() };
            }
            if !rt::truthy(&v_head) {
                v_head = self::_shorten(&[v_part.clone(), v_words.clone()])?;
            }
        }
        if !rt::truthy(&v_head) {
            return Ok(v_found.clone());
        }
        v_words = rt::split(&v_head)?;
        if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_HANGING), &rt::index(&v_words, &V::Int(-1))?)? || rt::contains(&v_found, &v_head)?) {
            continue 'l278;
        }
        if !rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[v_words.clone()])?)? {
            continue 'l278;
        }
        let _ = rt::method(&v_found, "append", &[v_head.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__steps: rt::Sig = rt::Sig { name: "_steps", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first word that is not one of the when words in front of a step.
pub fn _doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    if (rt::truthy(&v_words) && rt::contains(rt::k(K + 87), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 88 /* *_`(\"'[] */).clone()], &[])?)?)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l283: for x282 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(5), &V::None)?], &[])?)? {
        let w284 = x282;
        let u284 = rt::unpack(&w284, 2)?;
        v_index = u284[0].clone();
        v_word = u284[1].clone();
        v_core = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 89 /* ,;:-—– */).clone()], &[])?)?;
        if rt::contains(&rt::g(n::G_WHEN), &v_core)? {
            continue 'l283;
        }
        return Ok(v_core.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__doing_word: rt::Sig = rt::Sig { name: "_doing_word", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// How many things the answer told them to do, so a "list" is only promised when there is
/// one. A clause counts when it opens with a verb, which is how the answers write a step
/// ("put a bowl under it", "ease off hills", "take paracetamol").
pub fn _action_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_total = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::join(rt::k(K + 15 /*   */), { let mut l285: Vec<V> = Vec::new();
    for x286 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o287 = v_said.clone(); if rt::truthy(&o287) { o287 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
    let v_s = x286;
    if !!rt::truthy(&self::_is_a_question(&[v_s.clone()])?) { continue; }
    l285.push(v_s.clone());
    }
l285 })?;
    v_total = V::Int(0);
    'l289: for x288 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 90 /* ,| and | then |\\. |; |: | - | — | –  */).clone(), v_said.clone()], &[])?)? {
        v_part = x288;
        v_words = rt::split(&rt::method(&v_part, "strip", &[rt::k(K + 91 /*  .:;,-() */).clone()], &[])?)?;
        if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[v_words.clone()])?)?) {
            let z290 = V::Int(1);
            rt::iadd(&mut v_total, &z290)?;
        }
    }
    return Ok(v_total.clone());
}
static SIG__action_count: rt::Sig = rt::Sig { name: "_action_count", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The condition with any trailing join, comma or half-list taken off its end.
pub fn _no_hanging_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_shorter = V::Undef;
    v_text = rt::method(&rt::str(&{ let o291 = v_when.clone(); if rt::truthy(&o291) { o291 } else { rt::k(K + 3 /*  */).clone() } }), "strip", &[rt::k(K + 92 /*  ,;: */).clone()], &[])?;
    'l292: loop {
        v_shorter = rt::method(&rt::b(B::re_sub, &[rt::k(K + 93 /* (?:^|[ ,]+)(?:and|or|but|then|so|also|plus)$ */).clone(), rt::k(K + 3 /*  */).clone(), v_text.clone()], &[])?, "strip", &[rt::k(K + 92 /*  ,;: */).clone()], &[])?;
        if (rt::eq(&v_shorter, &v_text) || !rt::truthy(&v_shorter)) {
            break 'l292;
        }
        v_text = v_shorter.clone();
    }
    return Ok(v_text.clone());
}
static SIG__no_hanging_end: rt::Sig = rt::Sig { name: "_no_hanging_end", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The condition a sentence writes as a description: (from, to, its words), or None.
///
/// "Shaking that has crept on over months, is much worse on one side ... is worth a GP
/// appointment" hangs its referral on the clause that follows "that", and so does "one that is
/// also dull or sick needs to be seen today". Where the clause sits is what tells a referral
/// inside it from one beside it: the dog answer has "worth a call to the vet" flat, and a
/// condition next to it, and only the second is a warning for later.
pub fn _described_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_referral = V::Undef;
    let mut v_head = V::Undef;
    let mut v_marker = V::Undef;
    let mut v_found = V::Undef;
    let mut v_start = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_referral = rt::method(&rt::g(n::G_REFER), "search", &[v_sentence.clone()], &[])?;
    if rt::is_none(&v_referral) {
        return Ok(V::None);
    }
    v_head = rt::slice(&v_sentence, &V::None, &rt::method(&v_referral, "start", &[], &[])?, &V::None)?;
    v_marker = V::None;
    'l294: for x293 in rt::iter(&rt::method(&rt::g(n::G_RELATIVE), "finditer", &[v_head.clone()], &[])?)? {
        v_found = x293;
        v_marker = v_found.clone();
    }
    if (rt::is_none(&v_marker) || !rt::truthy(&rt::strip(&rt::slice(&v_head, &V::None, &rt::method(&v_marker, "start", &[], &[])?, &V::None)?)?)) {
        return Ok(V::None);
    }
    v_start = rt::method(&v_marker, "end", &[], &[])?;
    v_clause = rt::slice(&v_head, &v_start, &V::None, &V::None)?;
    v_cut = V::None;
    'l296: for x295 in rt::iter(&rt::method(&rt::g(n::G_REFER_VERB), "finditer", &[v_clause.clone()], &[])?)? {
        v_found = x295;
        v_rest = rt::method(&rt::slice(&v_clause, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 28 /*  , */).clone()], &[])?;
        if (rt::le(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(4))? && !rt::contains(&v_rest, rt::k(K + 58 /* , */))?) {
            v_cut = rt::method(&v_found, "start", &[], &[])?;
        }
    }
    if rt::is_none(&v_cut) {
        return Ok(V::None);
    }
    v_words = rt::split(&rt::method(&rt::slice(&v_clause, &V::None, &v_cut, &V::None)?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?)?;
    if !{ let c297_0 = V::Int(2); let c297_1 = V::int(rt::len(&v_words)?); rt::le(&c297_0, &c297_1)? && { let c297_2 = V::Int(26); rt::le(&c297_1, &c297_2)? } } {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_CONDITION_HANGING), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 94 /* ,;: */).clone()], &[])?)?)? {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_CONDITION_VERBS), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 94 /* ,;: */).clone()], &[])?)?)? {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_start.clone(), rt::method(&v_referral, "start", &[], &[])?, rt::method(rt::k(K + 15 /*   */), "join", &[v_words.clone()], &[])?]));
}
static SIG__described_clause: rt::Sig = rt::Sig { name: "_described_clause", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when position `at` in the sentence is inside the condition it describes.
pub fn _in_a_described_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_found = V::Undef;
    v_found = self::_described_clause(&[v_sentence.clone()])?;
    return Ok(V::Bool((!rt::is_none(&v_found) && { let c299_0 = rt::index(&v_found, &V::Int(0))?; let c299_1 = v_at.clone(); rt::le(&c299_0, &c299_1)? && { let c299_2 = rt::index(&v_found, &V::Int(1))?; rt::lt(&c299_1, &c299_2)? } })));
}
static SIG__in_a_described_clause: rt::Sig = rt::Sig { name: "_in_a_described_clause", params: &["sentence", "at"], positional: 2, vararg: false, kwarg: false };

/// The relative clause a sentence hangs its referral on, or "" when it hangs on an "if".
pub fn _a_described_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_found = V::Undef;
    v_found = self::_described_clause(&[v_sentence.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 95 /* it  */), &rt::index(&v_found, &V::Int(2))?)?);
}
static SIG__a_described_condition: rt::Sig = rt::Sig { name: "_a_described_condition", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// Where the sentence's " if " puts a condition on the referral, or -1.
///
/// "do not wait to see if it passes" is a test the person runs, not a condition for care, and
/// reading it as one took the verdict off the pale-gums answer: "Ring the vet now and go in
/// today ... do not wait to see if it passes" came back as "Ordinary on its own, yes. It stops
/// being ordinary if it passes" - an all-clear over an answer that opens "Pale, white or blue
/// gums are an emergency" (main answers it with the yes pool, and this keeps that). The word in
/// front of the "if" is what tells the two apart.
pub fn _an_if_that_is_a_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    v_start = V::Int(0);
    'l300: loop {
        v_at = rt::method(&v_sentence, "find", &[rt::k(K + 96 /*  if  */).clone(), v_start.clone()], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            return Ok(V::Int(-1));
        }
        v_before = rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&v_sentence, &V::None, &v_at, &V::None)?)?], &[])?;
        if (!rt::truthy(&v_before) || !rt::contains(&rt::g(n::G_LOOK_AND_SEE), &rt::index(&v_before, &V::Int(-1))?)?) {
            return Ok(v_at.clone());
        }
        v_start = rt::add(&v_at, &V::Int(4))?;
    }
}
static SIG__an_if_that_is_a_condition: rt::Sig = rt::Sig { name: "_an_if_that_is_a_condition", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The condition a closing, declarative referral puts on itself, or "".
///
/// Only the last sentence is read, and only when it names a clinician and carries a list in
/// front of the referral ("Anything hard, painless, fixed in place, or still there after three
/// weeks needs a GP"). Narrow on purpose: `REFER` and `_when` are left exactly as they are, so
/// no step or how-to answer changes.
pub fn _a_judgement_fence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentences = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    v_sentences = V::list({ let mut l301: Vec<V> = Vec::new();
    for x302 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::strip(&v_said)?], &[])?)? {
    let v_s = x302;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l301.push(v_s.clone());
    }
l301 });
    if !rt::truthy(&v_sentences) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = rt::index(&v_sentences, &V::Int(-1))?;
    if rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_last.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 97).clone(), v_last.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_clause = rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
    if (!rt::contains(&v_clause, rt::k(K + 58 /* , */))? && !rt::contains(&v_clause, rt::k(K + 98 /*  or  */))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_words = rt::split(&v_clause)?;
    if !{ let c303_0 = V::Int(2); let c303_1 = V::int(rt::len(&v_words)?); rt::le(&c303_0, &c303_1)? && { let c303_2 = V::Int(26); rt::le(&c303_1, &c303_2)? } } {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_clause.clone());
}
static SIG__a_judgement_fence: rt::Sig = rt::Sig { name: "_a_judgement_fence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The condition a sentence writes after its "if", cut where the answer asks something.
pub fn _after_the_if(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_opens = V::Undef;
    let mut v_when = V::Undef;
    let mut v_at = V::Undef;
    v_opens = rt::b(B::re_match, &[rt::k(K + 99 /* (?:so )?if  */).clone(), v_sentence.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_opens) {
        v_when = rt::slice(&v_sentence, &rt::method(&v_opens, "end", &[], &[])?, &V::None, &V::None)?;
        v_when = rt::index(&rt::b(B::re_split, &[rt::k(K + 100).clone(), v_when.clone()], &[])?, &V::Int(0))?;
    } else {
        v_at = rt::method(&v_sentence, "find", &[rt::k(K + 96 /*  if  */).clone()], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        v_when = rt::method(&rt::slice(&v_sentence, &rt::add(&v_at, &V::Int(4))?, &V::None, &V::None)?, "rstrip", &[rt::k(K + 55 /*  . */).clone()], &[])?;
        v_when = rt::index(&rt::b(B::re_split, &[rt::k(K + 101).clone(), v_when.clone()], &[])?, &V::Int(0))?;
    }
    v_when = rt::index(&rt::method(&rt::g(n::G_RESTATED), "split", &[v_when.clone()], &[])?, &V::Int(0))?;
    v_when = self::_no_hanging_end(&[rt::method(&v_when, "strip", &[rt::k(K + 67 /*  ,. */).clone()], &[])?])?;
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_when)?)?), &V::Int(2))? { v_when.clone() } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__after_the_if: rt::Sig = rt::Sig { name: "_after_the_if", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The condition the answer itself put on getting someone in.
pub fn _when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_opens = V::Undef;
    let mut v_when = V::Undef;
    'l305: for x304 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_said.clone()], &[])?)? {
        v_sentence = x304;
        if !rt::truthy(&rt::method(&rt::g(n::G_REFER), "search", &[v_sentence.clone()], &[])?) {
            continue 'l305;
        }
        v_opens = rt::b(B::re_match, &[rt::k(K + 99 /* (?:so )?if  */).clone(), v_sentence.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_opens) || rt::ge(&self::_an_if_that_is_a_condition(&[v_sentence.clone()])?, &V::Int(0))?) {
            v_when = self::_after_the_if(&[v_sentence.clone()])?;
            if rt::truthy(&v_when) {
                return Ok(v_when.clone());
            }
            continue 'l305;
        }
        v_when = self::_a_described_condition(&[v_sentence.clone()])?;
        if rt::truthy(&v_when) {
            return Ok(v_when.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__when: rt::Sig = rt::Sig { name: "_when", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The thing a sentence puts in front of its judgement ("blood in it is worth a GP's time").
pub fn _stated_before_the_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_frame = V::Undef;
    let mut v_when = V::Undef;
    let mut v_head = V::Undef;
    v_frame = rt::method(&rt::g(n::G_STATES_A_REFERRAL), "match", &[v_sentence.clone()], &[])?;
    if rt::is_none(&v_frame) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_when = self::_no_hanging_end(&[rt::method(&rt::method(&v_frame, "group", &[rt::k(K + 11 /* when */).clone()], &[])?, "strip", &[rt::k(K + 92 /*  ,;: */).clone()], &[])?])?;
    if !{ let c306_0 = V::Int(2); let c306_1 = V::int(rt::len(&rt::split(&v_when)?)?); rt::le(&c306_0, &c306_1)? && { let c306_2 = rt::g(n::G_STATED_LONGEST); rt::le(&c306_1, &c306_2)? } } {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_NAMES_NOTHING), &rt::lower(&rt::method(&v_when, "strip", &[rt::k(K + 102 /*  ., */).clone()], &[])?)?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_when.clone()], &[])?) || rt::contains(rt::k(K + 103), &rt::lower(&rt::index(&rt::split(&v_when)?, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_head = rt::index(&rt::split(&v_when)?, &V::Int(0))?;
    if (rt::truthy(&rt::method(&rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && (rt::truthy(&rt::method(&rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?, "islower", &[], &[])?) || rt::eq(&V::int(rt::len(&v_head)?), &V::Int(1))) && !rt::contains(rt::k(K + 104), &rt::lower(&v_head)?)?) {
        v_when = rt::add(&rt::lower(&rt::index(&v_when, &V::Int(0))?)?, &rt::slice(&v_when, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_when.clone());
}
static SIG__stated_before_the_judgement: rt::Sig = rt::Sig { name: "_stated_before_the_judgement", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The threshold the answer stated as its own judgement, and how it is written.
///
/// The kind matters because the two cannot be phrased alike: a clause reads after an "if"
/// ("...if it is one-sided and bad") and a thing does not ("if three weeks of it" is clipped),
/// so a noun is named as the thing that changes the answer instead.
pub fn _stated_referral(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_opens = V::Undef;
    let mut v_when = V::Undef;
    'l308: for x307 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_said.clone()], &[])?)? {
        v_sentence = x307;
        if !(rt::truthy(&rt::method(&rt::g(n::G_JUDGED_REFERRAL), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DECLARATIVE_REFERRAL), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REFER), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l308;
        }
        v_opens = rt::b(B::re_match, &[rt::k(K + 99 /* (?:so )?if  */).clone(), v_sentence.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_opens) || rt::contains(&v_sentence, rt::k(K + 96 /*  if  */))?) {
            v_when = self::_after_the_if(&[v_sentence.clone()])?;
            if rt::truthy(&v_when) {
                v_when = rt::b(B::re_sub, &[rt::k(K + 105 /* \\b(or|and) if\\b */).clone(), rt::k(K + 106 /* \\1 */).clone(), v_when.clone()], &[])?;
                v_when = self::_no_hanging_end(&[rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 107 /* \\s+-\\s+|\\s+--\\s+ */).clone(), v_when.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 108 /*  ,.;: */).clone()], &[])?])?;
                v_when = rt::method(&rt::index(&rt::method(&v_when, "split", &[rt::k(K + 109 /* , ask  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 108 /*  ,.;: */).clone()], &[])?;
                if rt::ge(&V::int(rt::len(&rt::split(&v_when)?)?), &V::Int(2))? {
                    return Ok(V::tuple(vec![v_when.clone(), rt::k(K + 110 /* clause */).clone()]));
                }
            }
            continue 'l308;
        }
        v_when = self::_stated_before_the_judgement(&[v_sentence.clone()])?;
        if rt::truthy(&v_when) {
            return Ok(V::tuple(vec![v_when.clone(), rt::k(K + 111 /* noun */).clone()]));
        }
    }
    return Ok(rt::k(K + 50).clone());
}
static SIG__stated_referral: rt::Sig = rt::Sig { name: "_stated_referral", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first harm the answer names that is not itself denied ("not dangerous").
///
/// A harm named inside an "if" is the answer's warning for later, not its verdict now: "My arm
/// aches" ends "treat a heavy left arm with tightness in the chest, sweating or breathlessness
/// as an emergency", and that answer is not an answer that says the ache is an emergency.
pub fn _danger(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_before = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_condition = V::Undef;
    v_best = V::None;
    'l310: for x309 in rt::iter(&rt::g(n::G_DANGER))? {
        v_word = x309;
        v_start = rt::method(&v_said, "find", &[v_word.clone()], &[])?;
        'l311: loop {
            if !rt::ge(&v_start, &V::Int(0))? { break 'l311; }
            v_before = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(14))?], &[])?, &v_start, &V::None)?;
            v_sentence = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::method(&v_said, "rfind", &[rt::k(K + 69 /* .  */).clone(), V::Int(0), v_start.clone()], &[])?], &[])?, &v_start, &V::None)?;
            v_condition = rt::b(B::re_search, &[rt::k(K + 112 /* \\b(?:if|unless|when|once)\\b */).clone(), v_sentence.clone()], &[])?;
            if (!rt::truthy(&rt::method(&rt::g(n::G_NEGATED), "search", &[v_before.clone()], &[])?) && !rt::truthy(&v_condition)) {
                if (rt::is_none(&v_best) || rt::lt(&v_start, &v_best)?) {
                    v_best = v_start.clone();
                }
                break 'l311;
            }
            v_start = rt::method(&v_said, "find", &[v_word.clone(), rt::add(&v_start, &V::int(rt::len(&v_word)?))?], &[])?;
        }
    }
    return Ok(v_best.clone());
}
static SIG__danger: rt::Sig = rt::Sig { name: "_danger", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the point of the answer is a job to do, in any of its sentences.
pub fn _a_how_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    'l313: for x312 in rt::iter(&rt::add(&rt::slice(&rt::method(&rt::g(n::G_AFTER), "split", &[v_said.clone()], &[])?, &V::Int(1), &V::None, &V::None)?, &rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_said.clone()], &[])?)?)? {
        v_part = x312;
        'l315: for x314 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 113 /* ,|;| and | then | so | but  */).clone(), rt::strip(&v_part)?], &[])?)? {
            v_clause = x314;
            v_words = rt::split(&rt::method(&v_clause, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?)?;
            if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_DOING), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_how_to: rt::Sig = rt::Sig { name: "_a_how_to", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The same pool, rotated by a positional hash of the answer.
///
/// `pick` seeds on the sum of the characters, and two long answers collide on that easily: the
/// damp, the rice and the radiator are all ordinary healthy sentences, and the sum landed on
/// the same line for all three, so three rows of the deck got one sentence word for word. A
/// rotation weighted by where the letters sit in the answer spreads them; `pick` still decides
/// which of the rotated pool is said, so the no-repeat rules keep working.
pub fn _round_robin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_start = V::Undef;
    if (!rt::truthy(&v_pool) || !rt::truthy(&v_said)) {
        return Ok(v_pool.clone());
    }
    v_start = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l316: Vec<V> = Vec::new();
    for x317 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
    let u318 = rt::unpack(&x317, 2)?;
    let v_i = u318[0].clone();
    let v_c = u318[1].clone();
    l316.push(rt::mul(&rt::add(&v_i, &V::Int(1))?, &rt::b(B::ord, &[v_c.clone()], &[])?)?);
    }
l316 })], &[])?, &V::int(rt::len(&v_pool)?))?;
    return Ok(rt::add(&rt::b(B::tuple, &[rt::slice(&v_pool, &v_start, &V::None, &V::None)?], &[])?, &rt::b(B::tuple, &[rt::slice(&v_pool, &V::None, &v_start, &V::None)?], &[])?)?);
}
static SIG__round_robin: rt::Sig = rt::Sig { name: "_round_robin", params: &["pool", "said"], positional: 2, vararg: false, kwarg: false };

/// True when some clause of the answer tells the person something rather than telling them
/// to do something.
///
/// "Half fill the kettle with equal parts water and white vinegar, boil it and leave it half an
/// hour" is a recipe and nothing else: it answers how to clean a kettle, not whether limescale
/// matters, so "is that bad" after it is still the person's own question and the composer has
/// nothing to say about it. An answer that explains the thing first - "she is bringing food to
/// the household rather than being naughty, so take the bird away" - has said something, and
/// that reading is the verdict.
pub fn _says_what_it_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_leads = V::Undef;
    'l320: for x319 in rt::iter(&rt::add(&rt::slice(&rt::method(&rt::g(n::G_AFTER), "split", &[v_said.clone()], &[])?, &V::Int(1), &V::None, &V::None)?, &rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), v_said.clone()], &[])?)?)? {
        v_part = x319;
        'l322: for x321 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 114 /* ,|;| and | then | so | but |: */).clone(), rt::strip(&v_part)?], &[])?)? {
            v_clause = x321;
            v_words = rt::split(&rt::method(&v_clause, "strip", &[rt::k(K + 74 /*  .:;,- */).clone()], &[])?)?;
            v_leads = V::list({ let mut l323: Vec<V> = Vec::new();
            for x324 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?)? {
            let v_word = x324;
            l323.push(rt::lower(&v_word)?);
            }
l323 });
            if (rt::ge(&V::int(rt::len(&v_words)?), &V::Int(4))? && !{ let mut r325 = false;
            'g325: for x326 in rt::iter(&v_leads)? {
            let v_word = x326;
            if rt::contains(&rt::g(n::G_DOING), &v_word)? { r325 = true; break 'g325; }
            }
r325 }) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_what_it_is: rt::Sig = rt::Sig { name: "_says_what_it_is", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The person's own line that the answer in `said` was answering.
///
/// Not the last line they typed: the line that prompted a bare "is that bad" is the one before
/// it, and that is the line whose span says how long the thing has been going on.
pub fn _the_line_it_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_said)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l328: for x327 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x327;
        if !rt::isa(&v_last, &[B::dict]) {
            continue 'l328;
        }
        if rt::eq(&self::_flat(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?, &self::_flat(&[v_said.clone()])?) {
            return Ok(self::_flat(&[rt::get(&v_last, rt::k(K + 47 /* user */))?])?);
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_line_it_answered: rt::Sig = rt::Sig { name: "_the_line_it_answered", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer set a timescale on watching it and the person is already past it.
///
/// Read only where the answer hedged on time and the person's own line says the thing has been
/// going on longer: "i wake up soaked in sweat every night for months" is not answered by
/// "Not the thing itself, no - what would change it is you wake drenched for weeks", because
/// the answer's own threshold is already met. A line with no span ("i wake up soaked") keeps
/// the ordinary reading: there the answer is telling them the timescale to watch.
pub fn _past_the_timescale(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_ours = V::Undef;
    if (!rt::truthy(&v_said) || rt::is_none(&rt::method(&rt::g(n::G_HEDGE_SPAN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_line = { let o329 = self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o329) { o329 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::is_none(&rt::method(&rt::g(n::G_LONG_SPAN), "search", &[v_line.clone()], &[])?) {
        v_line = { let o330 = self::_the_span_further_up(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o330) { o330 } else { v_line.clone() } };
    }
    v_ours = rt::method(&rt::g(n::G_LONG_SPAN), "search", &[v_line.clone()], &[])?;
    if (!rt::is_none(&v_ours) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 115 /* \\b(?:days?|weeks?)\\s+ago\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
        v_ours = V::None;
    }
    return Ok(V::Bool(!rt::is_none(&v_ours)));
}
static SIG__past_the_timescale: rt::Sig = rt::Sig { name: "_past_the_timescale", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The long words of a line, cut to five letters: "coughs" and "cough" are the same subject.
pub fn _subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t331 = rt::Set::default();
    for x332 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_word = x332;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && !rt::contains(&rt::g(n::G_FENCE_FILLER), &v_word)?) { continue; }
    let y331 = rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?;
    rt::set_put(&mut t331, y331)?;
    }
t331 }));
}
static SIG__subject_words: rt::Sig = rt::Sig { name: "_subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A span further up the chat, on the same subject as the answer in front of the doubt.
///
/// The span and the doubt are rarely in the same line: "i have had a cough for months" / "what
/// should i do first" / "is that bad" is one chat, and the answer that hedged on three weeks
/// answered the middle line, which says nothing about how long. Read on its own, that line has no
/// span, so the fence said "not yet - three weeks of it is the point where it wants a person" to
/// somebody who is already at months.
///
/// The subject is what keeps it honest: an earlier line counts only when the answer that answered
/// it and the answer in front of us are about the same thing, so a "for months" about the rent
/// cannot decide a cough. Getting this wrong errs one way - no span means the ordinary reading,
/// which is what the chat had before - so where the span comes from is read generously.
pub fn _the_span_further_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_here = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(2))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_here = self::_subject_words(&[v_said.clone()])?;
    if !rt::truthy(&v_here) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l334: for x333 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        v_turn = x333;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l334;
        }
        v_line = self::_flat(&[rt::get(&v_turn, rt::k(K + 47 /* user */))?])?;
        if rt::is_none(&rt::method(&rt::g(n::G_LONG_SPAN), "search", &[v_line.clone()], &[])?) {
            continue 'l334;
        }
        if rt::meets(&self::_subject_words(&[rt::get(&v_turn, rt::k(K + 41 /* bot */))?])?, &v_here)? {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_span_further_up: rt::Sig = rt::Sig { name: "_the_span_further_up", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The content words of a line, stemmed, so "feeding" and "feeds" are the same word.
pub fn _stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_suffix = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l336: for x335 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&self::_flat(&[v_text.clone()])?)?], &[])?)? {
        v_word = x335;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 31 /* ' */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_FENCE_FILLER), &v_word)?) {
            continue 'l336;
        }
        'l338: for x337 in rt::iter(rt::k(K + 116))? {
            v_suffix = x337;
            if (rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_suffix)?))?, &V::Int(4))?) {
                v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?;
                break 'l338;
            }
        }
        let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__stems: rt::Sig = rt::Sig { name: "_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the answer's condition is the very thing the person just told us.
///
/// Read from the answer's own words against the person's own words, not from the topic: when
/// half the condition's content words are theirs, the condition describes what they said, and
/// quoting it back to them decides nothing. "i sweat a lot at night" / "is that bad" got "It
/// stops being ordinary if you sweat buckets from one place or at night": the answer's own "if"
/// is already true of the line in front of it, so the reassurance in front of it is wrong.
pub fn _the_fence_is_their_own_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_shared = V::Undef;
    v_when = self::_when(&[v_said.clone()])?;
    if !rt::truthy(&v_when) {
        return Ok(V::Bool(false));
    }
    v_fence = self::_stems(&[v_when.clone()])?;
    v_theirs = self::_stems(&[self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?])?;
    if (!rt::truthy(&v_fence) || !rt::truthy(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    v_shared = rt::bit_and(&v_fence, &v_theirs)?;
    return Ok(V::Bool((rt::truthy(&v_shared) && rt::ge(&rt::mul(&V::int(rt::len(&v_shared)?), &V::Int(2))?, &V::int(rt::len(&v_fence)?))?)));
}
static SIG__the_fence_is_their_own_line: rt::Sig = rt::Sig { name: "_the_fence_is_their_own_line", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line the ask follows is about how the person feels rather than a body.
pub fn _a_mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool({ let mut r339 = false;
    'g339: for x340 in rt::iter(&self::_the_last_person_lines(&[v_memory.clone(), V::Int(2)])?)? {
    let v_line = x340;
    if rt::truthy(&rt::method(&rt::g(n::G_MOOD), "search", &[v_line.clone()], &[])?) { r339 = true; break 'g339; }
    }
r339 }));
}
static SIG__a_mood: rt::Sig = rt::Sig { name: "_a_mood", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when one of the last few lines is a death or a miscarriage.
///
/// The death word alone is not enough: a laptop, a battery and a boiler "die" too, and "dead"
/// is as often the intensifier ("dead comfy", "dead quiet", "dead tired"). Read that way a
/// fault got the condolence: "my laptop battery dies fast" / "is it safe" was answered "That is
/// not a thing to call bad, and not a thing to carry on your own", which is the coldest line in
/// this file over a flat battery. The thing the word is about decides, and `compose/loss.py` is
/// where that reading lives - it is already the reader that tells a phone that stopped from a
/// father who died.
pub fn _about_a_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    'l342: for x341 in rt::iter(&self::_the_last_person_lines(&[v_memory.clone(), V::Int(3)])?)? {
        v_line = x341;
        if !rt::truthy(&rt::method(&rt::g(n::G_LOSS_WORDS), "search", &[v_line.clone()], &[])?) {
            continue 'l342;
        }
        if (!rt::is_none(&rt::g(n::G__a_thing_stopped)) && rt::truthy(&rt::call(&rt::g(n::G__a_thing_stopped), &[v_line.clone()], &[])?)) {
            continue 'l342;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__about_a_death: rt::Sig = rt::Sig { name: "_about_a_death", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last few things the person said, oldest first, skipping the echoes doubt asks make.
pub fn _the_last_person_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 77).clone());
    }
    v_lines = V::list({ let mut l343: Vec<V> = Vec::new();
    for x344 in rt::iter(&v_turns)? {
    let v_turn = x344;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l343.push(self::_flat(&[rt::get(&v_turn, rt::k(K + 47 /* user */))?])?);
    }
l343 });
    return Ok(rt::slice(&V::list({ let mut l345: Vec<V> = Vec::new();
    for x346 in rt::iter(&v_lines)? {
    let v_line = x346;
    if !rt::truthy(&v_line) { continue; }
    l345.push(v_line.clone());
    }
l345 }), &rt::neg(&v_count)?, &V::None, &V::None)?);
}
static SIG__the_last_person_lines: rt::Sig = rt::Sig { name: "_the_last_person_lines", params: &["memory", "count"], positional: 2, vararg: false, kwarg: false };

/// True when a run of words holds an instruction the person could go and do.
///
/// Read clause by clause, because an answer often puts the job after the reason for it: "The wait
/// is worse than the call nearly every time, and you can keep it short once you are through - say
/// the one thing you actually want to say" is advice with its step in the second half, and
/// reading only the opening of the sentence would call it a verdict. `_STEP_OPENERS` is the
/// vocabulary `_an_instruction_and_nothing_else` already trusts for "this answer tells them what
/// to do", so the two readings cannot drift apart.
pub fn _a_job_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_piece = V::Undef;
    let mut v_words = V::Undef;
    'l348: for x347 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 117 /* [.!?;:]\\s+| \\u2014 | \\u2013 | -  */).clone(), self::_flat(&[v_text.clone()])?], &[])?)? {
        v_piece = x347;
        v_words = rt::method(&rt::g(n::G__WORD), "findall", &[rt::method(&v_piece, "strip", &[rt::k(K + 1 /*  ,- */).clone()], &[])?], &[])?;
        if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G__STEP_OPENERS), &rt::index(&v_words, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_job_to_do: rt::Sig = rt::Sig { name: "_a_job_to_do", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer's first real sentence, when the answer holds a job to go and do.
///
/// "Go, and give yourself an exit:" is the opening of a recommendation whose rest is a list, and
/// handed back with its colon it reads as a sentence that stops dead. The words are the answer's
/// own either way.
///
/// It also has to hold a job: an answer can open on a verdict or on a shrug rather than on
/// something to do, and "Yes - go with that. Not unreasonable at all." (over "should i worry") or
/// "Yes - go with that. Not mine to decide, sorry." (over "should i ring in sick") tells the
/// person to go and do nothing. `_a_job_to_do` is the reading for that, and where no clause of
/// the answer opens on a job the arm stands aside and the line it replaced keeps the turn.
/// Found by @snappy-net on #7845.
pub fn _the_advice_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_clean = V::Undef;
    'l351: for x349 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o350 = v_said.clone(); if rt::truthy(&o350) { o350 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?], &[])?)? {
        v_sentence = x349;
        v_clean = rt::strip(&v_sentence)?;
        if rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 118 /* : */).clone()], &[])?) {
            v_clean = rt::strip(&rt::slice(&v_clean, &V::None, &V::Int(-1), &V::None)?)?;
        }
        if rt::ge(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(4))? {
            if !rt::truthy(&self::_a_job_to_do(&[v_clean.clone()])?) {
                return Ok(rt::k(K + 3 /*  */).clone());
            }
            return Ok(if rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 61).clone()], &[])?) { v_clean.clone() } else { rt::add(&v_clean, rt::k(K + 56 /* . */))? });
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_advice_itself: rt::Sig = rt::Sig { name: "_the_advice_itself", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own last line asked for a recommendation.
pub fn _an_ask_for_a_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&self::_flat(&[self::_last_person_line(&[v_memory.clone()])?])?)?;
    return Ok(V::Bool((rt::truthy(&v_said) && !rt::is_none(&rt::method(&rt::g(n::G_ASKED_FOR_A_CALL), "match", &[v_said.clone()], &[])?))));
}
static SIG__an_ask_for_a_call: rt::Sig = rt::Sig { name: "_an_ask_for_a_call", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True for an answer that gives a job to do and says nothing about danger either way.
pub fn _a_fix_with_no_warning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if (!rt::truthy(&v_said) || rt::lt(&V::int(rt::len(&v_said)?), &V::Int(80))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_says_what_it_is(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_CARE)])?) || !rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_REASSURE)])?) || !rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_STOP_DOING)])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_how_to(&[v_said.clone()])?);
}
static SIG__a_fix_with_no_warning: rt::Sig = rt::Sig { name: "_a_fix_with_no_warning", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when one of the last few lines named somebody who owes the person a duty.
pub fn _somebody_owes_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l353: for x352 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_back)?, &V::None, &V::None)?)? {
        v_last = x352;
        if !rt::isa(&v_last, &[B::dict]) {
            continue 'l353;
        }
        v_line = { let o356 = rt::get(&v_last, rt::k(K + 47 /* user */))?; if rt::truthy(&o356) { o356 } else { { let o355 = rt::get(&v_last, rt::k(K + 120 /* clean */))?; if rt::truthy(&o355) { o355 } else { { let o354 = rt::get(&v_last, rt::k(K + 119 /* text */))?; if rt::truthy(&o354) { o354 } else { rt::k(K + 3 /*  */).clone() } } } } } };
        if (rt::isa(&v_line, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_OWED), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__somebody_owes_them: rt::Sig = rt::Sig { name: "_somebody_owes_them", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// The sentence for a doubt about a state the person named themselves, or None.
///
/// Shared by both passes over the doubt: a chat line that named a feeling is answered with the
/// reading for that family rather than with a question floor, and the pass after the answer
/// finds the same family. The rotation is taken as it comes rather than handed to `pick`: `pick`
/// seeds on the sum of the characters, and three of these pairs ("i feel low" / "is that bad",
/// "i feel anxious all day" / "am i ok", "ive been feeling flat all week" / "is that weird")
/// collided on one sentence. The count of turns is in the seed so the same ask twice in a row
/// does not get the same sentence back.
pub fn _a_reading_of_the_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_flat = a[1].clone();
    let mut v_behind = V::Undef;
    let mut v_family = V::Undef;
    let mut v_seed = V::Undef;
    v_behind = self::_the_line_behind(&[v_memory.clone()])?;
    v_family = self::_a_feeling_of_their_own(&[v_behind.clone()])?;
    if !rt::truthy(&v_family) {
        return Ok(V::None);
    }
    v_seed = rt::add(&rt::add(&rt::add(&rt::add(&v_behind, rt::k(K + 15 /*   */))?, &v_flat)?, rt::k(K + 15 /*   */))?, &rt::str(&V::int(rt::len(&{ let o357 = rt::get(&v_memory, rt::k(K + 46 /* turns */))?; if rt::truthy(&o357) { o357 } else { V::list(vec![]) } })?)))?;
    return Ok(rt::index(&self::_round_robin(&[rt::index(&rt::g(n::G_FEELING_DOUBT_LINES), &v_family)?, v_seed.clone()])?, &V::Int(0))?);
}
static SIG__a_reading_of_the_feeling: rt::Sig = rt::Sig { name: "_a_reading_of_the_feeling", params: &["memory", "flat"], positional: 2, vararg: false, kwarg: false };

/// Which care pool a normality ask gets, by what the answer already said.
///
/// Three readings of one answer, in the order they can be true: a card that put a time on its
/// referral has already answered the doubt ("ring the vet today" is not a thing to wonder about),
/// so the reply says to do it. A card that said how many people it happens to has answered
/// "is it normal" itself, so the reply must not say it cannot tell. Only a card silent on both
/// gets the honest "I could not call that usual or not from here".
pub fn _care_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = self::_flat(&[v_said.clone()])?;
    if !rt::is_none(&rt::method(&rt::g(n::G_CARE_NOW), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::g(n::G_CARE_NOW_NORMAL));
    }
    if !rt::is_none(&self::_first_positive(&[v_flat.clone(), rt::g(n::G_SAYS_NORMAL)])?) {
        return Ok(rt::g(n::G_ORDINARY_NORMAL));
    }
    if !rt::is_none(&self::_first_positive(&[v_flat.clone(), rt::g(n::G_HOW_MANY_PEOPLE)])?) {
        return Ok(rt::slice(&rt::g(n::G_CARE_NORMAL), &V::None, &V::Int(1), &V::None)?);
    }
    if !rt::is_none(&self::_first_positive(&[v_flat.clone(), rt::g(n::G_REASSURE)])?) {
        return Ok(rt::g(n::G_CARE_NORMAL));
    }
    return Ok(rt::add(&rt::g(n::G_CARE_NORMAL), &rt::g(n::G_CARE_NORMAL_UNKNOWABLE))?);
}
static SIG__care_pool: rt::Sig = rt::Sig { name: "_care_pool", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's own new answer to this line, or None.
///
/// Read the way `safetyask` reads it: on a copy of the memory, so asking changes nothing about
/// this turn. A card that cannot be read is no card.
///
/// A card that only says the answer above again is not a new answer either, and asking the
/// knowledge base does not tell the two apart: for "will that help" after the back-pain card it
/// hands back that card, sometimes with the nod ("Same as before: ...") and sometimes without.
/// So the test is the words - the answer above's own opening, said again - and not the nod in
/// front of them. The person asking whether the method works has read that paragraph.
pub fn _the_knowledge_has_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_above = a[2].clone();
    let mut v_card = V::Undef;
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    let r358: Result<(), rt::Exc> = 't358: {
        let _ = rt::tr!('t358, rt::import_from(crate::compose::safetyask::ID, "_the_answers_have_this"));
        Ok(())
    };
    if let Err(e358) = r358 {
        {
            return Ok(V::None);
        }
    }
    v_card = crate::compose::safetyask::_the_answers_have_this(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_card) {
        return Ok(V::None);
    }
    v_said = self::_flat(&[v_card.clone()])?;
    v_opening = rt::slice(&self::_flat(&[v_above.clone()])?, &V::None, &V::Int(60), &V::None)?;
    if (rt::truthy(&v_opening) && rt::contains(&v_said, &v_opening)?) {
        return Ok(V::None);
    }
    return Ok(v_card.clone());
}
static SIG__the_knowledge_has_this: rt::Sig = rt::Sig { name: "_the_knowledge_has_this", params: &["clean", "memory", "above"], positional: 3, vararg: false, kwarg: false };

/// True when a reply is this composer's answer to a check on the answer above, else False.
///
/// Read by the arbiter: a check on the method just given is not answered by saying that method
/// again, so the recall band - which repeats the paragraph - gives way to this line. The pools
/// are the whole reading, because the same check is asked in many wordings.
pub fn a_check_on_the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    v_text = rt::strip(&v_reply)?;
    return Ok(V::Bool({ let mut r359 = false;
    'g359: for x360 in rt::iter(&V::tuple(vec![rt::g(n::G_CHECK_WORKS_LINES), rt::g(n::G_CHECK_ONCE_LINES), rt::g(n::G_CHECK_WATCH_LINES), rt::g(n::G_CHECK_JOB_LINES)]))? {
    let v_pool = x360;
    if rt::contains(&V::set({ let mut t361 = rt::Set::default();
    for x362 in rt::iter(&v_pool)? {
    let v_line = x362;
    let y361 = rt::strip(&v_line)?;
    rt::set_put(&mut t361, y361)?;
    }
t361 }), &v_text)? { r359 = true; break 'g359; }
    }
r359 }));
}
static SIG_a_check_on_the_reply: rt::Sig = rt::Sig { name: "a_check_on_the_reply", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether the check is about how much of a thing, which is the one kind a card can answer.
pub fn _an_amount_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ENOUGH_ASK), "match", &[v_flat.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 121 /* \\bhow (?:much|many)\\b|\\bamount\\b|\\benough\\b */).clone(), { let o363 = v_flat.clone(); if rt::truthy(&o363) { o363 } else { rt::k(K + 3 /*  */).clone() } }], &[])?))));
}
static SIG__an_amount_asked: rt::Sig = rt::Sig { name: "_an_amount_asked", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's last turn only said the person was heard.
pub fn _the_last_thing_said_is_a_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    return Ok({ let o364 = V::Bool(rt::isa(&v_last, &[B::dict])); if !rt::truthy(&o364) { o364 } else { self::_a_punt(&[v_last.clone()])? } });
}
static SIG__the_last_thing_said_is_a_nod: rt::Sig = rt::Sig { name: "_the_last_thing_said_is_a_nod", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "Will that work" / "will that help" / "is that enough" about the answer above, or None.
///
/// Only an answer that is a method is what the check is about: the person is asking whether the
/// thing the bot just told them to do does anything. A check on a choice the bot has no view on
/// ("we are thinking about a second baby" / "will that work") keeps the line it has today - the
/// answer above asked the person a question back, and no pool here can say the question works.
pub fn _a_check_on_the_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_warns = V::Undef;
    v_said = self::_last_reply(&[v_memory.clone(), V::Bool(true), V::Bool(false)])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::_a_how_to(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    v_behind = self::_flat(&[{ let o365 = self::_last_person_line(&[v_memory.clone()])?; if rt::truthy(&o365) { o365 } else { rt::k(K + 3 /*  */).clone() } }])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_THINKING_ABOUT), "search", &[v_behind.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_behind.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_behind.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?, "answers") {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_last_thing_said_is_a_nod(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_an_amount_asked(&[v_flat.clone()])?) && rt::truthy(&self::_the_knowledge_has_this(&[v_flat.clone(), v_memory.clone(), v_said.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_about_a_body(&[V::tuple(vec![v_behind.clone()])])?) {
        v_pool = rt::g(n::G_CHECK_JOB_LINES);
    } else {
        v_warns = V::Bool((!rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?) || !rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_said.clone()], &[])?) || !rt::is_none(&self::_first(&[rt::split(&v_said)?, rt::g(n::G_STOP_DOING)])?)));
        if rt::truthy(&v_warns) {
            v_pool = rt::g(n::G_CHECK_WATCH_LINES);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_IN_THE_ANSWER), "search", &[self::_flat(&[v_said.clone()])?], &[])?) {
                v_pool = rt::g(n::G_CHECK_WORKS_LINES);
            } else {
                v_pool = rt::g(n::G_CHECK_ONCE_LINES);
            }
        }
    }
    return Ok(crate::compose::pick(&[self::_round_robin(&[v_pool.clone(), rt::add(&rt::add(&v_flat, rt::k(K + 15 /*   */))?, &v_said)?])?, v_memory.clone(), v_said.clone()])?);
}
static SIG__a_check_on_the_method: rt::Sig = rt::Sig { name: "_a_check_on_the_method", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer to a bare "is that bad / what should i do / should i see someone".
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_line = V::Undef;
    let mut v_written = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_checked = V::Undef;
    let mut v_figure_line = V::Undef;
    let mut v_figure_said = V::Undef;
    let mut v_enough_ask = V::Undef;
    let mut v_normal_ask = V::Undef;
    let mut v_ok_ask = V::Undef;
    let mut v_said = V::Undef;
    let mut v_family = V::Undef;
    let mut v_warned = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_worst = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_money = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_named = V::Undef;
    let mut v_call = V::Undef;
    let mut v_when = V::Undef;
    let mut v_step = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_yes_pool = V::Undef;
    let mut v_action = V::Undef;
    let mut v_tested = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_no_stated = V::Undef;
    let mut v_care = V::Undef;
    let mut v_ordinary = V::Undef;
    let mut v_anywhere = V::Undef;
    let mut v_warns = V::Undef;
    let mut v_first_said = V::Undef;
    let mut v_fenced = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_care_at = V::Undef;
    let mut v_denies = V::Undef;
    let mut v_fence = V::Undef;
    let mut v_referral = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_said_back = V::Undef;
    v_flat = rt::method(&self::_flat(&[v_clean.clone()])?, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?;
    let _ = rt::import_from(crate::compose::ID, "safetyask")?;
    if (rt::truthy(&crate::compose::safetyask::the_bot_already_ruled(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_A_DOUBT_ABOUT_THE_THING), "search", &[v_flat.clone()], &[])?) && !{ let mut r366 = false;
    'g366: for x367 in rt::iter(&rt::g(crate::compose::safetyask::n::G_A_RULING_ALREADY))? {
    let v_word = x367;
    if rt::contains(&v_flat, &v_word)? { r366 = true; break 'g366; }
    }
r366 }) {
        return Ok(crate::compose::pick(&[rt::g(crate::compose::safetyask::n::G_A_SAFETY_ALREADY_RULED), v_memory.clone(), v_flat.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHECK_ON_A_PLAN), "match", &[v_flat.clone()], &[])?) {
        v_plan = self::_the_plan_they_brought(&[v_memory.clone(), V::Int(2)])?;
        if rt::truthy(&v_plan) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_A_CHECK_ON_A_PLAN_LINES), v_plan.clone()])?, v_memory.clone(), v_plan.clone()])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_METHOD_DOUBT), "match", &[v_flat.clone()], &[])?) {
        v_behind = self::_last_reply(&[v_memory.clone(), V::Bool(true), V::Bool(false)])?;
        v_line = self::_the_line_behind(&[v_memory.clone()])?;
        let w368 = self::_as_written(&[v_line.clone()])?;
        let u368 = rt::unpack(&w368, 2)?;
        v_written = u368[0].clone();
        v_spoken = u368[1].clone();
        if (!rt::truthy(&v_behind) || !rt::truthy(&self::_a_how_to(&[v_behind.clone()])?) || !(rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_written.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_spoken.clone()], &[])?))) {
            return Ok(self::_a_check_on_the_method(&[v_flat.clone(), v_memory.clone()])?);
        }
        if !rt::is_none(&self::_danger(&[v_behind.clone()])?) {
            return Ok(V::None);
        }
        if (!rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_behind.clone()], &[])?) || !rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_behind.clone()], &[])?)) {
            return Ok(self::_a_check_on_the_method(&[v_flat.clone(), v_memory.clone()])?);
        }
        v_checked = self::_a_check_on_the_method(&[v_flat.clone(), v_memory.clone()])?;
        if rt::truthy(&v_checked) {
            return Ok(v_checked.clone());
        }
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_METHOD_OK_LINES), v_behind.clone()])?, v_memory.clone(), v_behind.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_ASK), "match", &[v_flat.clone()], &[])?) {
        v_figure_line = self::_the_line_behind(&[v_memory.clone()])?;
        v_figure_said = self::_last_reply(&[v_memory.clone(), V::Bool(true), V::Bool(false)])?;
        if (rt::truthy(&v_figure_line) && rt::truthy(&self::_a_figure_owed(&[v_figure_line.clone()])?) && rt::truthy(&v_figure_said)) {
            if !rt::is_none(&self::_first(&[v_figure_said.clone(), rt::g(n::G_A_COMPARISON)])?) {
                return Ok(crate::compose::pick(&[rt::g(n::G_MONEY_LINES), v_memory.clone(), v_figure_said.clone()])?);
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_figure_said.clone()], &[])?) {
                return Ok(crate::compose::pick(&[rt::g(n::G_FIGURE_LINES), v_memory.clone(), v_figure_said.clone()])?);
            }
        }
        return Ok(V::None);
    }
    v_enough_ask = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ENOUGH_ASK), "match", &[v_flat.clone()], &[])?));
    if (!rt::truthy(&rt::method(&rt::g(n::G_BARE), "match", &[v_flat.clone()], &[])?) && !rt::truthy(&v_enough_ask)) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_CHECK_ASK), "search", &[v_flat.clone()], &[])?) {
            return Ok(self::_a_check_on_the_method(&[v_flat.clone(), v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    v_normal_ask = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_NORMAL), "search", &[v_flat.clone()], &[])?));
    v_ok_ask = V::Bool((!rt::truthy(&v_normal_ask) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_OK), "search", &[v_flat.clone()], &[])?)));
    v_said = self::_last_reply(&[v_memory.clone(), V::Bool(true), V::Bool(false)])?;
    v_plan = self::_the_line_behind(&[v_memory.clone()])?;
    v_family = self::_the_plan_can_hurt(&[self::_flat(&[v_plan.clone()])?])?;
    if rt::truthy(&v_family) {
        v_warned = self::_the_answer_already_warned(&[self::_flat(&[v_said.clone()])?])?;
        if rt::truthy(&v_warned) {
            return Ok(rt::add(rt::k(K + 123 /* Go with the answer above rather than around it:  */), &v_warned)?);
        }
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::index(&rt::g(n::G_THE_PLAN_CAN_HURT_LINES), &v_family)?, self::_flat(&[v_plan.clone()])?])?, v_memory.clone(), self::_flat(&[v_plan.clone()])?])?);
    }
    if (rt::truthy(&self::_about_a_death(&[v_memory.clone()])?) && rt::truthy(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?)) {
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_GRIEF_FLOOR_LINES), { let o369 = self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o369) { o369 } else { v_flat.clone() } }])?, v_memory.clone(), v_flat.clone()])?);
    }
    if rt::truthy(&v_enough_ask) {
        v_stated = self::_said_enough(&[v_said.clone()])?;
        if rt::is_none(&v_stated) {
            if rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?, "answers") {
                v_checked = self::_a_check_on_the_method(&[v_flat.clone(), v_memory.clone()])?;
                if rt::truthy(&v_checked) {
                    return Ok(v_checked.clone());
                }
            }
            return Ok(V::None);
        }
        return Ok(rt::method(&crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_ENOUGH_STATED_LINES), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, v_memory.clone(), v_said.clone()])?, "replace", &[rt::k(K + 124 /* {yes} */).clone(), v_stated.clone()], &[])?);
    }
    if (rt::truthy(&self::_considering(&[v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[self::_flat(&[self::_the_line_behind(&[v_memory.clone()])?])?], &[])?)) {
        return Ok(self::_a_plan_doubt(&[v_memory.clone()])?);
    }
    v_worst = self::_the_worst_thing_they_said(&[v_memory.clone()])?;
    if (rt::truthy(&v_worst) && rt::truthy(&rt::method(&rt::g(n::G_SYMPATHY), "search", &[self::_flat(&[v_said.clone()])?], &[])?)) {
        v_seed = rt::add(&rt::add(&rt::add(&rt::add(&v_worst, rt::k(K + 15 /*   */))?, &v_flat)?, rt::k(K + 15 /*   */))?, &rt::str(&V::int(rt::len(&{ let o370 = rt::get(&v_memory, rt::k(K + 46 /* turns */))?; if rt::truthy(&o370) { o370 } else { V::list(vec![]) } })?)))?;
        return Ok(rt::index(&self::_round_robin(&[rt::g(n::G_HARD_NEWS_LINES), v_seed.clone()])?, &V::Int(0))?);
    }
    v_money = self::_a_doubt_about_money(&[v_memory.clone()])?;
    if (rt::truthy(&v_money) && rt::contains(rt::k(K + 125), &self::_last_module(&[v_memory.clone(), V::Bool(true)])?)?) {
        if (!rt::truthy(&self::_about_a_death(&[v_memory.clone()])?) && !rt::truthy(&self::_the_worst_thing_they_said(&[v_memory.clone()])?) && !(rt::truthy(&rt::method(&rt::g(n::G__A_NUMBER), "search", &[v_money.clone()], &[])?) && rt::truthy(&self::_is_a_comparison(&[v_said.clone()])?))) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_MONEY_TROUBLE_LINES), { let o371 = v_said.clone(); if rt::truthy(&o371) { o371 } else { v_money.clone() } }])?, v_memory.clone(), { let o372 = v_said.clone(); if rt::truthy(&o372) { o372 } else { v_money.clone() } }])?);
        }
    }
    if (!rt::truthy(&v_said) || !rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(true)])?, "answers")) {
        v_reading = self::_a_reading_of_the_feeling(&[v_memory.clone(), v_flat.clone()])?;
        if rt::truthy(&v_reading) {
            return Ok(v_reading.clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HELPED), "search", &[self::_flat(&[self::_last_person_line(&[v_memory.clone()])?])?], &[])?) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_HELPED_LINES), self::_flat(&[self::_last_person_line(&[v_memory.clone()])?])?])?, v_memory.clone(), self::_flat(&[self::_last_person_line(&[v_memory.clone()])?])?])?);
        }
        v_named = self::_last_line_that_named_a_call(&[v_memory.clone()])?;
        if rt::truthy(&v_named) {
            if rt::truthy(&self::_a_call_for_now(&[v_named.clone()])?) {
                v_call = self::_the_call_sentence(&[v_named.clone()])?;
                v_seed = rt::add(&rt::add(&v_flat, rt::k(K + 15 /*   */))?, &v_call)?;
                if (rt::truthy(&v_call) && rt::truthy(&rt::method(&rt::g(n::G_URGENT_CALL), "search", &[v_call.clone()], &[])?)) {
                    return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_YES_SAID_LINES), v_call.clone()])?, v_memory.clone(), v_seed.clone()])?);
                }
                if rt::is_none(&rt::method(&rt::g(n::G_TRADE), "search", &[v_named.clone()], &[])?) {
                    return Ok(crate::compose::pick(&[rt::slice(&rt::g(n::G_YES_LINES), &V::None, &V::Int(2), &V::None)?, v_memory.clone(), v_flat.clone()])?);
                }
                return Ok(crate::compose::pick(&[rt::g(n::G_SOON_LINES), v_memory.clone(), v_flat.clone()])?);
            }
            v_when = self::_when(&[v_named.clone()])?;
            if rt::truthy(&v_when) {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CONDITION_LINES), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_when.clone()], &[])?);
            }
        }
        if rt::truthy(&rt::method(&rt::g(n::G_WORRIED_ASK), "match", &[v_flat.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::contains(rt::k(K + 127), &self::_last_module(&[v_memory.clone(), V::Bool(false)])?)? {
            v_reading = self::_a_reading_of_the_feeling(&[v_memory.clone(), v_flat.clone()])?;
            if rt::truthy(&v_reading) {
                return Ok(v_reading.clone());
            }
            if (rt::truthy(&self::_own_doing(&[v_memory.clone()])?) && rt::truthy(&self::_a_mood(&[v_memory.clone()])?)) {
                return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_BACKSTOP_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
            }
            v_step = self::_the_advice_itself(&[v_said.clone()])?;
            if (rt::truthy(&v_step) && rt::truthy(&self::_an_ask_for_a_call(&[v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_REFUSAL), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::method(&crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_ADVICE_OK_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?, "replace", &[rt::k(K + 128 /* {step} */).clone(), v_step.clone()], &[])?);
            }
            if (rt::truthy(&self::_own_doing(&[v_memory.clone()])?) && rt::truthy(&self::_a_fix_with_no_warning(&[v_said.clone()])?)) {
                return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_NOTHING_WARNED_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
            }
            if (rt::truthy(&self::_own_doing(&[v_memory.clone()])?) && !rt::truthy(&self::_nothing_to_be_long_about(&[v_memory.clone()])?)) {
                return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_FLOOR_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
            }
            if (rt::truthy(&self::_about_the_person(&[v_memory.clone()])?) && !rt::truthy(&self::_nothing_to_be_long_about(&[v_memory.clone()])?)) {
                return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_NEUTRAL_ASK_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
            }
            if rt::truthy(&self::_the_floor_asked_them_something(&[v_memory.clone()])?) {
                return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_ASKED_THEM_LINES), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, v_memory.clone(), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?);
            }
        }
        return Ok(self::_a_plan_doubt(&[v_memory.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "match", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORRYING_ASK), "match", &[v_flat.clone()], &[])?)) {
        v_when = { let o374 = self::_when(&[v_said.clone()])?; if rt::truthy(&o374) { o374 } else { { let o373 = self::_the_list_before_the_call(&[v_said.clone()])?; if rt::truthy(&o373) { o373 } else { rt::index(&self::_stated_referral(&[v_said.clone()])?, &V::Int(0))? } } } };
        if rt::truthy(&v_when) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WHEN_LINES), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_when.clone()], &[])?);
        }
        v_call = self::_the_call_and_its_reason(&[v_said.clone()])?;
        if (rt::truthy(&v_call) && rt::truthy(&self::_they_named_the_sign_themselves(&[v_call.clone(), v_memory.clone()])?)) {
            v_call = rt::k(K + 3 /*  */).clone();
        }
        if rt::truthy(&v_call) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WHEN_CALL_LINES), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_call.clone()], &[])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_WORRYING_ASK), "match", &[v_flat.clone()], &[])?) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&self::_the_last_line_was_mine(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_OWN_PATTERN), "search", &[self::_flat(&[v_said.clone()])?], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AGAIN), v_memory.clone(), v_flat.clone()])?);
    }
    if { let mut r375 = false;
    'g375: for x376 in rt::iter(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_NO_LINES), &rt::g(n::G_DO_LINES))?, &rt::g(n::G_YES_LINES))?, &rt::g(n::G_ORDINARY_NORMAL))?, &rt::g(n::G_CARE_NORMAL))?, &rt::g(n::G_CARE_NORMAL_UNKNOWABLE))?, &rt::g(n::G_CARE_NOW_NORMAL))?, &rt::g(n::G_DO_NORMAL))?)? {
    let v_line = x376;
    if rt::contains(&self::_flat(&[v_said.clone()])?, &rt::lower(&v_line)?)? { r375 = true; break 'g375; }
    }
r375 } {
        return Ok(crate::compose::pick(&[rt::g(n::G_AGAIN), v_memory.clone(), v_flat.clone()])?);
    }
    if !rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_AGAIN)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_person_they_know(&[v_memory.clone(), v_said.clone()])?) {
        if (rt::truthy(&self::_when(&[v_said.clone()])?) || !rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_PERSON_CALL), v_memory.clone(), rt::add(&rt::add(&v_flat, rt::k(K + 15 /*   */))?, &self::_the_line_behind(&[v_memory.clone()])?)?])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_PERSON_ORDINARY), v_memory.clone(), rt::add(&rt::add(&v_flat, rt::k(K + 15 /*   */))?, &self::_the_line_behind(&[v_memory.clone()])?)?])?);
    }
    v_opening = self::_opening(&[v_said.clone()])?;
    v_thing = self::_a_thing_they_own(&[v_memory.clone()])?;
    v_yes_pool = if rt::truthy(&v_thing) { rt::g(n::G_THING_CALL) } else { rt::g(n::G_YES_LINES) };
    let w377 = self::_a_throw_away(&[v_opening.clone()])?;
    let u377 = rt::unpack(&w377, 2)?;
    v_action = u377[0].clone();
    v_tested = u377[1].clone();
    if !rt::is_none(&v_action) {
        v_pool = if (rt::truthy(&v_tested) && !rt::truthy(&self::_the_person_gave_the_sign(&[v_memory.clone(), v_clean.clone()])?)) { rt::g(n::G_TEST_LINES) } else { rt::g(n::G_THROW_AWAY_LINES) };
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::add(&rt::add(&v_opening, rt::k(K + 15 /*   */))?, &self::_the_person_line(&[v_memory.clone(), v_clean.clone()])?)?])?, "replace", &[rt::k(K + 129 /* {Action} */).clone(), v_action.clone()], &[])?);
    }
    v_no_stated = self::_said_no(&[v_said.clone()])?;
    if !rt::is_none(&v_no_stated) {
        return Ok(rt::method(&crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_NO_STATED_LINES), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, v_memory.clone(), v_said.clone()])?, "replace", &[rt::k(K + 130 /* {no} */).clone(), v_no_stated.clone()], &[])?);
    }
    v_care = self::_referral(&[v_said.clone()])?;
    v_ordinary = self::_first_positive(&[v_opening.clone(), rt::g(n::G_REASSURE)])?;
    v_anywhere = v_care.clone();
    if !rt::is_none(&self::_first(&[v_opening.clone(), rt::g(n::G_STOP_DOING)])?) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { self::_care_pool(&[v_said.clone()])? } else { if rt::truthy(&v_thing) { rt::g(n::G_THING_CALL) } else { rt::slice(&rt::g(n::G_YES_LINES), &V::None, &V::Int(2), &V::None)? } }, v_memory.clone(), v_flat.clone()])?);
    }
    v_when = self::_when(&[v_said.clone()])?;
    if (rt::eq_str(&v_when, "") && !rt::is_none(&self::_danger(&[v_said.clone()])?)) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { self::_care_pool(&[v_said.clone()])? } else { if rt::truthy(&v_thing) { rt::g(n::G_THING_CALL) } else { rt::slice(&rt::g(n::G_YES_LINES), &V::None, &V::Int(2), &V::None)? } }, v_memory.clone(), v_flat.clone()])?);
    }
    v_line = self::_the_line_behind(&[v_memory.clone()])?;
    let w378 = self::_as_written(&[v_line.clone()])?;
    let u378 = rt::unpack(&w378, 2)?;
    v_written = u378[0].clone();
    v_spoken = u378[1].clone();
    v_warns = V::Bool((!rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?) || !rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_said.clone()], &[])?) || !rt::is_none(&self::_first(&[v_opening.clone(), rt::g(n::G_STOP_DOING)])?)));
    if (rt::truthy(&rt::method(&rt::g(n::G_SAID_YES), "search", &[self::_flat(&[v_said.clone()])?], &[])?) && rt::truthy(&self::_a_how_to(&[v_said.clone()])?) && !rt::truthy(&v_warns)) {
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_METHOD_OK_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_written.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_spoken.clone()], &[])?)) && rt::truthy(&self::_a_how_to(&[v_said.clone()])?) && !rt::truthy(&v_warns)) {
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_METHOD_OK_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_written.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[v_spoken.clone()], &[])?)) {
        return Ok(self::_a_plan_doubt(&[v_memory.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_written.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_spoken.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_FINE), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_WRONG), "search", &[v_flat.clone()], &[])?)) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_CHOICE_OK_LINES), rt::add(&rt::add(&v_line, rt::k(K + 15 /*   */))?, &v_said)?])?, v_memory.clone(), rt::add(&rt::add(&v_line, rt::k(K + 15 /*   */))?, &v_said)?])?);
        }
        v_opening = self::_opening(&[v_said.clone()])?;
        v_first_said = rt::index(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::strip(&rt::str(&{ let o379 = v_said.clone(); if rt::truthy(&o379) { o379 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?, &V::Int(0))?;
        if (!rt::truthy(&v_warns) || (rt::is_none(&self::_referral(&[v_first_said.clone()])?) && rt::is_none(&rt::method(&rt::g(n::G_NAMES_A_CLINICIAN), "search", &[v_first_said.clone()], &[])?) && rt::is_none(&rt::method(&rt::g(n::G_REFER), "search", &[v_first_said.clone()], &[])?))) {
            v_fenced = self::_condition_after_care(&[v_said.clone(), self::_first(&[rt::lower(&rt::str(&{ let o380 = v_said.clone(); if rt::truthy(&o380) { o380 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::g(n::G_CARE)])?, V::None])?;
            if rt::truthy(&v_fenced) {
                return Ok(rt::method(&crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_CONDITION_NORMAL) } else { rt::g(n::G_CONDITION_LINES) }, v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_fenced.clone()], &[])?);
            }
            let w381 = self::_stated_referral(&[v_said.clone()])?;
            let u381 = rt::unpack(&w381, 2)?;
            v_stated = u381[0].clone();
            v_kind = u381[1].clone();
            v_sentence = self::_the_referral_sentence(&[v_said.clone()])?;
            if (rt::truthy(&v_stated) && rt::eq_str(&v_kind, "noun") && !rt::truthy(&rt::method(&rt::g(n::G_TIME_NOW), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COMPARATIVE), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&self::_the_line_is_the_threshold(&[v_stated.clone(), self::_the_line_it_answered(&[v_said.clone(), v_memory.clone()])?])?)) {
                if rt::truthy(&self::_past_the_timescale(&[v_said.clone(), v_memory.clone()])?) {
                    return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_MET_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
                }
                return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_SEE_STATED_LINES), v_memory.clone(), v_flat.clone()], &[("when", v_stated.clone())])?);
            }
            return Ok(V::None);
        }
        if rt::truthy(&self::_care_for_now(&[v_first_said.clone()])?) {
            return Ok(crate::compose::pick(&[if rt::truthy(&rt::method(&rt::g(n::G_URGENT_CALL), "search", &[v_first_said.clone()], &[])?) { rt::g(n::G_YES_SAID_LINES) } else { rt::g(n::G_SOON_LINES) }, v_memory.clone(), v_flat.clone()])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JUST_AGE), "search", &[v_flat.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AGE_LINES), v_memory.clone(), v_said.clone()])?);
    }
    if (rt::truthy(&self::_a_figure_owed(&[v_line.clone()])?) && rt::truthy(&self::_is_a_comparison(&[v_said.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_MONEY_LINES), v_memory.clone(), v_said.clone()])?);
    }
    v_care_at = self::_first(&[rt::lower(&rt::str(&{ let o382 = v_said.clone(); if rt::truthy(&o382) { o382 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::g(n::G_CARE)])?;
    if (!rt::is_none(&v_care) && (rt::is_none(&v_care_at) || rt::lt(&v_care, &v_care_at)?)) {
        v_care_at = v_care.clone();
    }
    if rt::truthy(&self::_past_the_timescale(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_MET_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
    }
    if !rt::is_none(&v_care_at) {
        v_fenced = self::_condition_after_care(&[v_said.clone(), v_care_at.clone(), v_memory.clone()])?;
        if rt::truthy(&v_fenced) {
            return Ok(rt::method(&crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_CONDITION_NORMAL) } else { rt::g(n::G_CONDITION_LINES) }, v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_fenced.clone()], &[])?);
        }
    }
    v_denies = self::_first(&[v_opening.clone(), rt::g(n::G_DENIES)])?;
    if (!rt::is_none(&v_care) && (rt::is_none(&v_ordinary) || rt::lt(&v_care, &v_ordinary)? || rt::truthy(&self::_a_plain_go(&[v_care.clone(), v_said.clone()])?))) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { self::_care_pool(&[v_said.clone()])? } else { v_yes_pool.clone() }, v_memory.clone(), v_flat.clone()])?);
    }
    if (!rt::is_none(&v_care) && (rt::is_none(&v_ordinary) || rt::lt(&v_care, &v_ordinary)?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_YES_LINES), v_memory.clone(), v_flat.clone()])?);
    }
    if (rt::is_none(&v_denies) && !rt::is_none(&v_anywhere) && !rt::is_none(&v_ordinary)) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { self::_care_pool(&[v_said.clone()])? } else { v_yes_pool.clone() }, v_memory.clone(), v_flat.clone()])?);
    }
    if !rt::is_none(&v_ordinary) {
        if (rt::truthy(&v_when) && rt::truthy(&v_normal_ask)) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CONDITION_NORMAL), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_when.clone()], &[])?);
        }
        if (rt::truthy(&v_normal_ask) && rt::is_none(&self::_first_positive(&[v_opening.clone(), rt::g(n::G_SAYS_NORMAL)])?) && rt::truthy(&self::_a_how_to(&[v_said.clone()])?)) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_NOTHING_WARNED_NORMAL), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
        }
        if rt::truthy(&self::_care_for_now(&[v_said.clone()])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_BOTH_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        v_fence = self::_a_judgement_fence(&[v_said.clone()])?;
        if rt::truthy(&v_fence) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CONDITION_LINES), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_fence.clone()], &[])?);
        }
        if (rt::truthy(&v_warns) && !rt::truthy(&self::_when(&[v_said.clone()])?) && rt::truthy(&self::_referral_about_the_thing(&[v_said.clone(), self::_the_line_behind(&[v_memory.clone()])?])?)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_SEE_ANYWAY_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        if (rt::truthy(&v_thing) && !rt::truthy(&v_normal_ask)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_THING_ORDINARY), v_memory.clone(), rt::add(&rt::add(&v_flat, rt::k(K + 15 /*   */))?, &v_thing)?])?);
        }
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_ORDINARY_NORMAL) } else { if rt::truthy(&v_ok_ask) { rt::g(n::G_OK_LINES) } else { rt::g(n::G_NO_LINES) } }, v_memory.clone(), v_flat.clone()])?);
    }
    v_when = self::_when(&[v_said.clone()])?;
    if rt::truthy(&v_when) {
        if rt::truthy(&self::_the_fence_is_their_own_line(&[v_said.clone(), v_memory.clone()])?) {
            if rt::truthy(&self::_a_call_for_now(&[v_said.clone()])?) {
                return Ok(crate::compose::pick(&[rt::g(n::G_YES_LINES), v_memory.clone(), v_flat.clone()])?);
            }
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_MET_CONDITION_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
        }
        return Ok(rt::method(&crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_CONDITION_NORMAL) } else { rt::g(n::G_CONDITION_LINES) }, v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_when.clone()], &[])?);
    }
    if (!rt::is_none(&v_care) || !rt::is_none(&v_anywhere)) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_DO_NORMAL) } else { rt::g(n::G_DO_LINES) }, v_memory.clone(), v_flat.clone()])?);
    }
    if !rt::is_none(&self::_first(&[v_opening.clone(), rt::g(n::G_CARE)])?) {
        if !rt::is_none(&self::_first(&[v_opening.clone(), rt::g(n::G_PEOPLE_CARE)])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_YES_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        return Ok(crate::compose::pick(&[if rt::truthy(&v_normal_ask) { rt::g(n::G_DO_NORMAL) } else { rt::g(n::G_DO_LINES) }, v_memory.clone(), v_flat.clone()])?);
    }
    if rt::truthy(&self::_a_fix_with_no_warning(&[v_said.clone()])?) {
        if rt::truthy(&self::_somebody_owes_them(&[v_memory.clone(), V::Int(3)])?) {
            return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_OWED_LINES), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
        }
        v_pool = if rt::truthy(&v_normal_ask) { rt::g(n::G_NOTHING_WARNED_NORMAL) } else { rt::g(n::G_NOTHING_WARNED_LINES) };
        return Ok(crate::compose::pick(&[self::_round_robin(&[v_pool.clone(), v_said.clone()])?, v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&self::_an_instruction_and_nothing_else(&[v_said.clone(), v_memory.clone()])?) {
        v_referral = self::_the_referral_it_closed_on(&[v_said.clone()])?;
        if rt::truthy(&v_referral) {
            v_kept = self::_the_range_it_gave(&[v_said.clone()])?;
            v_said_back = rt::add(&v_referral, &if rt::truthy(&v_kept) { { let mut s383 = String::new(); s383.push_str(" "); rt::push_str(&mut s383, &v_kept); V::from(s383) } } else { rt::k(K + 3 /*  */).clone() })?;
            return Ok(rt::method(&crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_HANDED_BACK_LINES), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, v_memory.clone(), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, "replace", &[rt::k(K + 131 /* {referral} */).clone(), v_said_back.clone()], &[])?);
        }
        return Ok(crate::compose::pick(&[self::_round_robin(&[rt::g(n::G_DIRECTED_LINES), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?, v_memory.clone(), rt::add(&rt::add(&v_said, rt::k(K + 15 /*   */))?, &v_flat)?])?);
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer's closing sentence, when that sentence says who to get or what to stop.
///
/// Only the closing sentence: an answer that names a professional in passing ("if it is a gas
/// leak, a Gas Safe engineer needs to look at it") and then ends on a step is a how-to, and the
/// pools above have it. What is left is an answer whose last word is the act.
pub fn _the_referral_it_closed_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentences = V::Undef;
    let mut v_last = V::Undef;
    let mut v_unfenced = V::Undef;
    let mut v_act = V::Undef;
    v_sentences = V::list({ let mut l384: Vec<V> = Vec::new();
    for x385 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 132 /* (?<=[.!?]) + */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
    let v_s = x385;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l384.push(rt::strip(&v_s)?);
    }
l384 });
    if !rt::truthy(&v_sentences) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = rt::index(&v_sentences, &V::Int(-1))?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_last)?)?), &V::Int(5))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_REFER), "search", &[v_last.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_REFERRAL_OUT), "search", &[v_last.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_STOP), "search", &[v_last.clone()], &[])?) || !rt::is_none(&self::_first(&[v_last.clone(), rt::g(n::G_STOP_DOING)])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_unfenced = rt::b(B::re_sub, &[rt::k(K + 133 /* ^(?:but )?(?:if|once|when|whenever) [^,]{0,70},  */).clone(), rt::k(K + 3 /*  */).clone(), v_last.clone()], &[("flags", V::Int(2))])?;
    v_act = rt::b(B::re_sub, &[rt::k(K + 134 /* ^(?:stop|don't|dont|do not) [^,]{0,40}?,? (?:and|but)  */).clone(), rt::k(K + 3 /*  */).clone(), v_unfenced.clone()], &[("flags", V::Int(2))])?;
    if rt::ge(&V::int(rt::len(&rt::split(&v_act)?)?), &V::Int(4))? {
        return Ok(v_act.clone());
    }
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_unfenced)?)?), &V::Int(4))? { v_unfenced.clone() } else { v_last.clone() });
}
static SIG__the_referral_it_closed_on: rt::Sig = rt::Sig { name: "_the_referral_it_closed_on", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The range the answer told the person to hold, said as a line to keep, or "".
///
/// A referral on its own tells somebody to ring someone; the figure is what they do while they
/// wait, and it is the half of the answer they act on. "between 1 and 1.5 bar" comes back as
/// "Keep it between 1 and 1.5 bar in the meantime."
pub fn _the_range_it_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_unit = V::Undef;
    v_found = rt::method(&rt::g(n::G__A_RANGE_OF_ITS_OWN), "search", &[self::_flat(&[v_said.clone()])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    let p386_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p386_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
    let p386_2 = rt::method(&v_found, "group", &[V::Int(3)], &[])?;
    v_low = p386_0;
    v_high = p386_1;
    v_unit = p386_2;
    if rt::contains(rt::k(K + 135), &rt::lower(&v_unit)?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok({ let mut s387 = String::new(); s387.push_str("Keep it between "); rt::push_str(&mut s387, &v_low); s387.push_str(" and "); rt::push_str(&mut s387, &v_high); s387.push_str(" "); rt::push_str(&mut s387, &v_unit); s387.push_str(" in the meantime."); V::from(s387) });
}
static SIG__the_range_it_gave: rt::Sig = rt::Sig { name: "_the_range_it_gave", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the answer only told the person what to do, on a line that stated a situation.
///
/// A how-to the person asked for ("how do i clean the kettle") is not this: its answer is a
/// method, and the pools above have it. What is left is somebody describing their week - a mate
/// who keeps cancelling, a parking ticket, a rent rise - answered with the one thing to do about
/// it, and a bare doubt that no pool above could rule on.
pub fn _an_instruction_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    v_flat = self::_flat(&[v_said.clone()])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(12))? {
        return Ok(V::Bool(false));
    }
    v_head = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 38 /* [:;.!?] */).clone(), v_flat.clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 1 /*  ,- */).clone()], &[])?;
    v_words = rt::method(&rt::g(n::G__WORD), "findall", &[v_head.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G__STEP_OPENERS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(V::Bool(false));
    }
    v_line = self::_flat(&[self::_last_person_line(&[v_memory.clone()])?])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__an_instruction_and_nothing_else: rt::Sig = rt::Sig { name: "_an_instruction_and_nothing_else", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last line was a question rather than an answer to rule on.
pub fn _the_floor_asked_them_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o388 = rt::get(&v_last, rt::k(K + 41 /* bot */))?; if rt::truthy(&o388) { o388 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if !(rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 43 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_OFFER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_line = self::_flat(&[self::_the_line_behind(&[v_memory.clone()])?])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_A_WORRY_IN_THE_LINE), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_floor_asked_them_something: rt::Sig = rt::Sig { name: "_the_floor_asked_them_something", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The family of state the person's own line named, or "" when it named none or a body.
pub fn _a_feeling_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 136 /* [A-Za-z']+ */).clone(), { let o391 = v_line.clone(); if rt::truthy(&o391) { o391 } else { rt::k(K + 3 /*  */).clone() } }], &[])?)? {
    let v_w = x390;
    l389.push(rt::lower(&rt::method(&v_w, "replace", &[rt::k(K + 31 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?)?);
    }
l389 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !rt::contains(rt::k(K + 137), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if ({ let mut r392 = false;
    'g392: for x393 in rt::iter(&v_words)? {
    let v_word = x393;
    if rt::contains(&rt::g(n::G_BODY_WORD), &v_word)? { r392 = true; break 'g392; }
    }
r392 } || { let mut r394 = false;
    'g394: for x395 in rt::iter(&v_words)? {
    let v_word = x395;
    if rt::contains(&rt::g(n::G_SOMEONE_ELSE), &v_word)? { r394 = true; break 'g394; }
    }
r394 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l397: for x396 in rt::iter(&v_words)? {
        v_word = x396;
        if rt::contains(&rt::g(n::G_FEELING_FAMILY), &v_word)? {
            return Ok(rt::index(&rt::g(n::G_FEELING_FAMILY), &v_word)?);
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__a_feeling_of_their_own: rt::Sig = rt::Sig { name: "_a_feeling_of_their_own", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A sentence of the answer above that is not the step and not already on the screen, or "".
///
/// The answer handed over a turn ago is not all one instruction: the card on vegetables opens
/// with what to do and then says what makes it work ("Roasting carrots or broccoli in a little
/// oil makes them sweeter, and a dip to dunk turns it into a game"). Asked for tips, a friend
/// picks that second sentence out, because it is the part the person has not acted on yet. Only
/// a sentence that stands on its own is picked: not the step's own sentence, not a question, not
/// the warning that ends a health answer, and not something the bot has said in an earlier turn.
pub fn _the_other_thing_in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_needle = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_starts = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "RED_FLAG")?;
    v_needle = rt::method(&rt::lower(&rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o398 = v_step.clone(); if rt::truthy(&o398) { o398 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)?, "strip", &[rt::k(K + 138 /*  .!?, */).clone()], &[])?;
    v_mine = self::_flat(&[v_said.clone()])?;
    v_seen = V::list({ let mut l399: Vec<V> = Vec::new();
    for x400 in rt::iter(&{ let o401 = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None }; if rt::truthy(&o401) { o401 } else { V::list(vec![]) } })? {
    let v_turn = x400;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l399.push(self::_flat(&[{ let o402 = rt::get(&v_turn, rt::k(K + 41 /* bot */))?; if rt::truthy(&o402) { o402 } else { rt::k(K + 3 /*  */).clone() } }])?);
    }
l399 });
    v_earlier = V::list({ let mut l403: Vec<V> = Vec::new();
    for x404 in rt::iter(&rt::slice(&v_seen, &V::None, &V::Int(-1), &V::None)?)? {
    let v_heard = x404;
    if !(rt::truthy(&v_heard) && !rt::eq(&v_heard, &v_mine)) { continue; }
    l403.push(v_heard.clone());
    }
l403 });
    v_sentences = V::list({ let mut l405: Vec<V> = Vec::new();
    for x406 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o407 = v_said.clone(); if rt::truthy(&o407) { o407 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
    let v_one = x406;
    l405.push(v_one.clone());
    }
l405 });
    v_starts = V::list({ let mut l408: Vec<V> = Vec::new();
    for x409 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
    let u410 = rt::unpack(&x409, 2)?;
    let v_i = u410[0].clone();
    let v_one = u410[1].clone();
    if !(rt::truthy(&v_needle) && rt::contains(&rt::method(&rt::lower(&v_one)?, "strip", &[rt::k(K + 138 /*  .!?, */).clone()], &[])?, &v_needle)?) { continue; }
    l408.push(v_i.clone());
    }
l408 });
    'l412: for x411 in rt::iter(&rt::slice(&v_sentences, &if rt::truthy(&v_starts) { rt::add(&rt::index(&v_starts, &V::Int(0))?, &V::Int(1))? } else { V::Int(1) }, &V::None, &V::None)?)? {
        v_sentence = x411;
        v_text = rt::strip(&rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&v_sentence)?], &[])?)?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(6))? || rt::truthy(&self::_is_a_question(&[v_text.clone()])?)) {
            continue 'l412;
        }
        if (rt::truthy(&v_needle) && rt::contains(&rt::lower(&v_text)?, &v_needle)?) {
            continue 'l412;
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_text.clone()], &[])?) {
            continue 'l412;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THEM), "match", &[v_text.clone()], &[])?) {
            continue 'l412;
        }
        if { let mut r413 = false;
        'g413: for x414 in rt::iter(&v_earlier)? {
        let v_heard = x414;
        if rt::contains(&v_heard, &rt::lower(&v_text)?)? { r413 = true; break 'g413; }
        }
r413 } {
            continue 'l412;
        }
        return Ok(v_text.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_other_thing_in_the_answer: rt::Sig = rt::Sig { name: "_the_other_thing_in_the_answer", params: &["said", "step", "memory"], positional: 3, vararg: false, kwarg: false };

/// The whole sentence the answer wrote the step in, or "" when it cannot be found again.
///
/// The step itself is the first clause of that sentence ("Give them sun"), which is the right
/// unit for the pools that add an order to it. A person who asks for the one thing is owed the
/// instruction, not a fragment of it: "where do i start" after the tomato answer was handed back
/// "Just the one, then: Give them sun." and lost the pot, the watering and the reason, none of
/// which the person has read twice. So the whole sentence is quoted, and only the pools written
/// for a sentence of its own hand it over.
pub fn _step_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_needle = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_text = V::Undef;
    v_needle = rt::method(&rt::lower(&rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o415 = v_step.clone(); if rt::truthy(&o415) { o415 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)?, "strip", &[rt::k(K + 138 /*  .!?, */).clone()], &[])?;
    if !rt::truthy(&v_needle) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l418: for x416 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o417 = v_said.clone(); if rt::truthy(&o417) { o417 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x416;
        v_text = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&v_sentence)?], &[])?;
        if (rt::truthy(&v_needle) && rt::contains(&rt::lower(&v_text)?, &v_needle)?) {
            return Ok(rt::method(&v_text, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__step_sentence: rt::Sig = rt::Sig { name: "_step_sentence", params: &["said", "step"], positional: 2, vararg: false, kwarg: false };

/// The longest run of the sentence that ends on one of the sentence's own breaks.
///
/// A person who asks for the one thing is owed the instruction, and one instruction can be a
/// sentence with a colon and a dash in it: "Fill a freezer bag with white vinegar - half vinegar,
/// half water if the chrome worries you - tie it over the shower head so the nozzles soak for an
/// hour" is one move from start to finish, and the moves after it ("then rub them with a sponge
/// and poke any blocked holes with a pin") are the next thing to do, not this one. So where the
/// sentence runs past what one instruction is worth (`within`), the longest piece of it that ends
/// where the answer itself breaks is handed over, and the tail is left for "what else".
pub fn _up_to_a_break(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_within = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_start = V::Undef;
    let mut v_best = V::Undef;
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    v_words = rt::split(&rt::str(&{ let o419 = v_said.clone(); if rt::truthy(&o419) { o419 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if rt::le(&V::int(rt::len(&v_words)?), &v_within)? {
        return Ok(v_said.clone());
    }
    v_opening = rt::method(&rt::lower(&rt::method(rt::k(K + 15 /*   */), "join", &[v_words.clone()], &[])?)?, "find", &[rt::lower(&rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&rt::str(&{ let o420 = v_step.clone(); if rt::truthy(&o420) { o420 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)?], &[])?;
    v_start = if rt::gt(&v_opening, &V::Int(0))? { V::int(rt::len(&rt::split(&rt::slice(&rt::method(rt::k(K + 15 /*   */), "join", &[v_words.clone()], &[])?, &V::None, &v_opening, &V::None)?)?)?) } else { V::Int(0) };
    if (rt::truthy(&v_start) && rt::lt(&v_start, &rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?)?) {
        v_said = rt::method(rt::k(K + 15 /*   */), "join", &[rt::slice(&v_words, &v_start, &V::None, &V::None)?], &[])?;
        v_words = rt::split(&v_said)?;
        if rt::le(&V::int(rt::len(&v_words)?), &v_within)? {
            return Ok(v_said.clone());
        }
    }
    v_best = rt::k(K + 3 /*  */).clone();
    'l423: for x421 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 139 /* [,;:]|\\s[-\\u2013\\u2014]\\s */).clone(), rt::str(&{ let o422 = v_said.clone(); if rt::truthy(&o422) { o422 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_found = x421;
        v_head = rt::method(&rt::slice(&rt::str(&{ let o424 = v_said.clone(); if rt::truthy(&o424) { o424 } else { rt::k(K + 3 /*  */).clone() } }), &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 140 /*  ,;:-–— */).clone()], &[])?;
        if (rt::le(&V::int(rt::len(&rt::split(&v_head)?)?), &v_within)? && rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::int(rt::len(&rt::split(&v_best)?)?))?) {
            v_best = v_head.clone();
        }
    }
    return Ok({ let o425 = v_best.clone(); if rt::truthy(&o425) { o425 } else { rt::method(rt::k(K + 15 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_within, &V::None)?], &[])? } });
}
static SIG__up_to_a_break: rt::Sig = rt::Sig { name: "_up_to_a_break", params: &["said", "step", "within"], positional: 3, vararg: false, kwarg: false };

/// The answer's own first instruction, for an answer `_step` could not read one out of.
///
/// Some answers write the move as a thing rather than a verb - "A dentist or a hygienist scale
/// and polish first, because most yellowing is staining on the outside" - or label it before a
/// colon ("The thing to do first: write down what is actually due this week"). `_step` finds
/// neither, and the one-thing ask was answered "none of it is one job to start with" about an
/// answer that plainly had one. Only a sentence with something imperative in it counts, so an
/// answer that really is all explanation still gets the line that says so.
pub fn _an_instruction_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_text = V::Undef;
    let mut v_head = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_tail = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "RED_FLAG")?;
    'l428: for x426 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 49 /* (?<=[.!?])  */).clone(), rt::str(&{ let o427 = v_said.clone(); if rt::truthy(&o427) { o427 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x426;
        v_text = rt::method(rt::k(K + 15 /*   */), "join", &[rt::split(&v_sentence)?], &[])?;
        if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_OPEN), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_text.clone()], &[])?) || rt::truthy(&self::_is_a_question(&[v_text.clone()])?)) {
            continue 'l428;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_STATEMENT), "match", &[v_text.clone()], &[])?) {
            continue 'l428;
        }
        if rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[rt::slice(&rt::b(B::re_findall, &[rt::k(K + 141 /* [A-Za-z'’-]+ */).clone(), v_text.clone()], &[])?, &V::None, &V::Int(5), &V::None)?])?)? {
            return Ok(rt::method(&v_text, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?);
        }
        let w429 = rt::method(&v_text, "partition", &[rt::k(K + 72 /* :  */).clone()], &[])?;
        let u429 = rt::unpack(&w429, 3)?;
        v_head = u429[0].clone();
        v_colon = u429[1].clone();
        v_tail = u429[2].clone();
        if (rt::truthy(&v_colon) && rt::truthy(&v_tail) && rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[rt::slice(&rt::b(B::re_findall, &[rt::k(K + 141 /* [A-Za-z'’-]+ */).clone(), v_tail.clone()], &[])?, &V::None, &V::Int(5), &V::None)?])?)?) {
            return Ok(rt::method(&v_text, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_FIRST_ITSELF), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COPULA), "match", &[v_text.clone()], &[])?) && rt::ge(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(5))?) {
            return Ok(rt::method(&v_text, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__an_instruction_sentence: rt::Sig = rt::Sig { name: "_an_instruction_sentence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer under the last repeat frame in the chat, or "" if there is not one.
///
/// A repeat said by the store ("Nothing separate for friday - it is the same advice: Rehearse the
/// first sixty seconds out loud ...") is not a module the composer reads, so nothing was read at
/// all and the step ask after it got a search hedge. The frame is the store saying this is the
/// answer already on the screen, so the answer under it is the one to read - and only that: a
/// turn that is not framed is left for the store to answer, exactly as before.
pub fn _the_answer_under_a_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::contains(&rt::g(n::G_UNREADABLE), &rt::get(&v_last, rt::k(K + 39 /* module */))?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok({ let o430 = crate::memory::again::unframed(&[rt::get(&v_last, rt::k(K + 41 /* bot */))?])?; if rt::truthy(&o430) { o430 } else { rt::k(K + 3 /*  */).clone() } });
}
static SIG__the_answer_under_a_frame: rt::Sig = rt::Sig { name: "_the_answer_under_a_frame", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the subject of the clause in front of a colon is the thing this chat is about.
///
/// The words of the chat are the line itself and what the person and the bot have already said,
/// because a follow-up that names the job says "how do i fix it" and not the thing: the dripping
/// tap is in the first turn, not in the ask.
pub fn _the_front_names_what_is_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_in_hand = V::Undef;
    let mut v_part = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 141 /* [A-Za-z'’-]+ */).clone(), rt::lower(&rt::str(&{ let o431 = v_head.clone(); if rt::truthy(&o431) { o431 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if { let mut r432 = false;
    'g432: for x433 in rt::iter(&v_words)? {
    let v_word = x433;
    if rt::contains(&rt::g(n::G_FRONT_WHEN), &v_word)? { r432 = true; break 'g432; }
    }
r432 } {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_FRONT_THIS), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(true));
    }
    v_subject = rt::slice(&V::list({ let mut l434: Vec<V> = Vec::new();
    for x435 in rt::iter(&v_words)? {
    let v_word = x435;
    if !!rt::contains(&rt::g(n::G_FRONT_LEAD), &v_word)? { continue; }
    l434.push(v_word.clone());
    }
l434 }), &V::None, &rt::g(n::G_FRONT_SUBJECT_WORDS), &V::None)?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    v_in_hand = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 142 /* [a-z'’-]+ */).clone(), rt::lower(&rt::str(&{ let o436 = v_line.clone(); if rt::truthy(&o436) { o436 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?], &[])?;
    'l440: for x437 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { V::tuple(vec![{ let o439 = v_memory.clone(); if rt::truthy(&o439) { o439 } else { V::dict(rt::Dict::default()) } }]) } else { rt::k(K + 77).clone() })? {
        v_part = x437;
        'l443: for x441 in rt::iter(&rt::add(&V::list(vec![rt::get(&v_part, rt::k(K + 143 /* topic */))?]), &rt::b(B::list, &[{ let o442 = rt::get(&v_part, rt::k(K + 144 /* topics */))?; if rt::truthy(&o442) { o442 } else { V::list(vec![]) } }], &[])?)?)? {
            v_topic = x441;
            if rt::isa(&v_topic, &[B::dict]) {
                let _ = rt::method(&v_in_hand, "update", &[rt::generator({ let mut l444: Vec<V> = Vec::new();
                for x445 in rt::iter(&{ let o446 = rt::get(&v_topic, rt::k(K + 145 /* words */))?; if rt::truthy(&o446) { o446 } else { rt::k(K + 77).clone() } })? {
                let v_word = x445;
                l444.push(rt::str(&v_word));
                }
l444 })], &[])?;
            }
        }
        'l449: for x447 in rt::iter(&{ let o448 = rt::get(&v_part, rt::k(K + 46 /* turns */))?; if rt::truthy(&o448) { o448 } else { V::list(vec![]) } })? {
            v_turn = x447;
            if rt::isa(&v_turn, &[B::dict]) {
                let _ = rt::method(&v_in_hand, "update", &[rt::b(B::re_findall, &[rt::k(K + 142 /* [a-z'’-]+ */).clone(), rt::lower(&rt::str(&{ let o450 = rt::get(&v_turn, rt::k(K + 47 /* user */))?; if rt::truthy(&o450) { o450 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?], &[])?;
            }
        }
    }
    'l452: for x451 in rt::iter(&v_subject)? {
        v_word = x451;
        if rt::contains(&v_in_hand, &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_front_names_what_is_in_hand: rt::Sig = rt::Sig { name: "_the_front_names_what_is_in_hand", params: &["head", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// A bare "what should i do" or "should i see someone", answered from the advice given.
pub fn next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_someone_new = V::Undef;
    let mut v_asks_step = V::Undef;
    let mut v_asks_who = V::Undef;
    let mut v_plea = V::Undef;
    let mut v_tips = V::Undef;
    let mut v_how_to = V::Undef;
    let mut v_how_to_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_when = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_step = V::Undef;
    let mut v_other = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_move = V::Undef;
    let mut v_head = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_tail = V::Undef;
    v_flat = rt::method(&self::_flat(&[v_clean.clone()])?, "strip", &[rt::k(K + 122 /*  .!? */).clone()], &[])?;
    v_bare = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STEP), "match", &[v_flat.clone()], &[])?));
    v_someone_new = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o454 = rt::get(&v_memory, rt::k(K + 146 /* understood */))?; if rt::truthy(&o454) { o454 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 147 /* someone_new */))? } else { V::None };
    v_asks_step = { let o455 = v_bare.clone(); if rt::truthy(&o455) { o455 } else { V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SPEAK_UP), "match", &[v_flat.clone()], &[])?) && !rt::truthy(&v_someone_new))) } };
    v_asks_who = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SEE), "match", &[v_flat.clone()], &[])?));
    v_plea = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_TIPS_AGAIN), "match", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ONE_THING), "match", &[v_flat.clone()], &[])?)));
    v_tips = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TIPS_AGAIN), "match", &[v_flat.clone()], &[])?));
    v_how_to = rt::method(&rt::g(n::G_HOW_TO), "match", &[v_flat.clone()], &[])?;
    v_how_to_asked = { let o458 = V::Bool(rt::truthy(&v_how_to)); if !rt::truthy(&o458) { o458 } else { { let o457 = V::Bool(rt::contains(&rt::g(n::G_DOING_WITH_NO_OBJECT), &rt::method(&v_how_to, "group", &[rt::k(K + 148 /* doing */).clone()], &[])?)?); if rt::truthy(&o457) { o457 } else { { let o456 = rt::method(&v_how_to, "group", &[rt::k(K + 149 /* obj */).clone()], &[])?; if !rt::truthy(&o456) { o456 } else { V::Bool(!rt::contains(&rt::g(n::G_KNOWING_DOING), &rt::method(&v_how_to, "group", &[rt::k(K + 148 /* doing */).clone()], &[])?)?) } } } } } };
    if rt::truthy(&v_how_to_asked) {
        v_asks_step = V::Bool(true);
    }
    if (rt::truthy(&v_plea) && rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?, "answers")) {
        v_asks_step = V::Bool(true);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_HOW_ASK), "match", &[v_flat.clone()], &[])?) && rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?, "answers")) {
        v_asks_step = V::Bool(true);
    }
    if !(rt::truthy(&v_asks_step) || rt::truthy(&v_asks_who)) {
        return Ok(V::None);
    }
    v_said = { let o459 = self::_last_reply(&[v_memory.clone(), V::Bool(false), V::Bool(true)])?; if rt::truthy(&o459) { o459 } else { self::_the_answer_under_a_frame(&[v_memory.clone()])? } };
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if !rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_AGAIN)])?) {
        v_said = crate::memory::again::unframed(&[v_said.clone()])?;
        if !rt::truthy(&v_said) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EMERGENCY_CALL), "match", &[rt::strip(&v_said)?], &[])?) {
        return Ok(V::None);
    }
    v_when = self::_when(&[v_said.clone()])?;
    if rt::truthy(&v_asks_who) {
        if rt::truthy(&v_when) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_SEE_NOW_LINES), v_memory.clone(), v_flat.clone()], &[("when", v_when.clone())])?);
        }
        let w460 = self::_stated_referral(&[v_said.clone()])?;
        let u460 = rt::unpack(&w460, 2)?;
        v_stated = u460[0].clone();
        v_kind = u460[1].clone();
        if rt::truthy(&v_stated) {
            v_pool = if rt::eq_str(&v_kind, "clause") { rt::g(n::G_SEE_NOW_LINES) } else { rt::g(n::G_SEE_STATED_LINES) };
            return Ok(rt::call(&rt::g(n::G__say), &[v_pool.clone(), v_memory.clone(), v_flat.clone()], &[("when", v_stated.clone())])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_REFER), "search", &[v_said.clone()], &[])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_SEE_ANYWAY_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        if !rt::is_none(&self::_first(&[v_said.clone(), rt::g(n::G_CARE)])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_SEE_NONE_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        return Ok(V::None);
    }
    v_step = self::_step(&[v_said.clone()])?;
    if (!rt::truthy(&v_step) && rt::truthy(&self::_ends_on_a_question(&[v_said.clone()])?)) {
        v_step = self::_step(&[self::_the_answer_before_that(&[v_memory.clone()])?])?;
    }
    if (rt::truthy(&v_step) && rt::truthy(&self::_echoes_the_person(&[v_step.clone(), v_memory.clone()])?)) {
        v_step = V::None;
    }
    if rt::truthy(&v_tips) {
        v_other = self::_the_other_thing_in_the_answer(&[v_said.clone(), v_step.clone(), v_memory.clone()])?;
        if rt::truthy(&v_other) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_ALSO_LINES), v_memory.clone(), v_flat.clone()], &[("other", v_other.clone())])?);
        }
        if !rt::truthy(&v_step) {
            return Ok(crate::compose::pick(&[rt::g(n::G_STEP_KEPT_LINES), v_memory.clone(), v_flat.clone()])?);
        }
    }
    if (rt::truthy(&v_step) && (rt::truthy(&self::_already_asked_for_a_step(&[v_memory.clone()])?) || rt::truthy(&self::_most_of_the_line(&[v_step.clone(), self::_the_line_just_given(&[v_memory.clone()])?])?) || rt::truthy(&v_tips))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_STEP_KEPT_LINES), v_memory.clone(), v_flat.clone()])?);
    }
    if !rt::truthy(&v_step) {
        if rt::truthy(&self::_an_offer_is_waiting(&[v_said.clone()])?) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_bare) && rt::truthy(&self::_ends_on_a_question(&[v_said.clone()])?)) {
            if rt::truthy(&self::_the_news_just_before(&[v_memory.clone()])?) {
                return Ok(V::None);
            }
            v_asked = self::_the_question_asked(&[v_said.clone()])?;
            if (rt::truthy(&v_asked) && rt::truthy(&rt::method(&rt::g(n::G_THE_PLEA), "match", &[v_flat.clone()], &[])?)) {
                return Ok(crate::compose::pick(&[rt::g(n::G_QUESTION_BACK_LINES), v_memory.clone(), v_flat.clone()])?);
            }
            if (rt::truthy(&v_asked) && rt::truthy(&self::_after_a_comfort_line(&[v_memory.clone()])?)) {
                return Ok(crate::compose::pick(&[rt::g(n::G_QUESTION_BACK_LINES), v_memory.clone(), v_flat.clone()])?);
            }
            if (rt::truthy(&v_asked) && rt::truthy(&rt::method(&rt::g(n::G_AN_OFFER), "search", &[v_asked.clone()], &[])?)) {
                return Ok(crate::compose::pick(&[rt::g(n::G_OFFER_TAKEN_LINES), v_memory.clone(), v_flat.clone()])?);
            }
            if rt::truthy(&v_asked) {
                return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_ASKED_FIRST_LINES), v_memory.clone(), v_flat.clone()], &[("q", v_asked.clone())])?);
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_QUESTION_BACK_LINES), v_memory.clone(), v_flat.clone()])?);
        }
        v_listed = self::_listed(&[v_said.clone()])?;
        if rt::truthy(&v_listed) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_LIST_STEP_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_listed.clone())])?);
        }
        if (rt::truthy(&v_when) && !rt::truthy(&v_plea) && rt::lt(&self::_action_count(&[v_said.clone()])?, &V::Int(2))?) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_NOTHING_LINES), v_memory.clone(), v_flat.clone()])?, "replace", &[rt::k(K + 126 /* {when} */).clone(), v_when.clone()], &[])?);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_ONE_THING), "match", &[v_flat.clone()], &[])?) && rt::eq_str(&self::_last_module(&[v_memory.clone(), V::Bool(false)])?, "answers")) {
            v_move = self::_an_instruction_sentence(&[v_said.clone()])?;
            if rt::truthy(&v_move) {
                v_head = rt::method(&rt::index(&rt::method(&v_move, "partition", &[rt::k(K + 72 /* :  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 150 /*  .;:,- */).clone()], &[])?;
                if (rt::contains(&v_move, rt::k(K + 72 /* :  */))? && rt::ge(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(8))?) {
                    v_move = v_head.clone();
                } else {
                    if rt::gt(&V::int(rt::len(&rt::split(&v_move)?)?), &rt::g(n::G_HAND_OVER_WORDS))? {
                        v_move = { let o461 = rt::method(&self::_first_clause(&[v_move.clone(), V::Bool(true)])?, "strip", &[rt::k(K + 150 /*  .;:,- */).clone()], &[])?; if rt::truthy(&o461) { o461 } else { v_move.clone() } };
                    }
                }
                return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_ONE_TURN_PLAIN_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_move.clone())])?);
            }
            return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_ALL_OF_IT_LINES), v_memory.clone(), v_flat.clone()], &[])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::lower(&v_step)?, "endswith", &[rt::k(K + 151 /*  first */).clone()], &[])?) {
        v_step = rt::method(&rt::slice(&v_step, &V::None, &rt::neg(&V::int(rt::len(rt::k(K + 151 /*  first */))?))?, &V::None)?, "rstrip", &[], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ONE_THING), "match", &[v_flat.clone()], &[])?) {
        v_whole = self::_step_sentence(&[v_said.clone(), v_step.clone()])?;
        v_piece = if rt::truthy(&v_whole) { self::_up_to_a_break(&[v_whole.clone(), v_step.clone(), rt::g(n::G_HAND_OVER_WORDS)])? } else { rt::k(K + 3 /*  */).clone() };
        if rt::gt(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::int(rt::len(&rt::split(&v_step)?)?))? {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_ONE_TURN_PLAIN_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_piece.clone())])?);
        }
        v_pool = if (rt::contains(&v_step, rt::k(K + 72 /* :  */))? || rt::truthy(&rt::method(&rt::g(n::G_FIRST_ITSELF), "search", &[v_step.clone()], &[])?)) { rt::g(n::G_ONE_TURN_PLAIN_LINES) } else { rt::g(n::G_ONE_TURN_LINES) };
        return Ok(rt::call(&rt::g(n::G__say), &[v_pool.clone(), v_memory.clone(), v_flat.clone()], &[("step", v_step.clone())])?);
    }
    if rt::truthy(&v_how_to_asked) {
        v_whole = self::_step_sentence(&[v_said.clone(), v_step.clone()])?;
        if (rt::truthy(&v_whole) && rt::gt(&V::int(rt::len(&rt::split(&v_whole)?)?), &V::int(rt::len(&rt::split(&v_step)?)?))?) {
            v_step = v_whole.clone();
        }
        let w462 = rt::method(&v_step, "partition", &[rt::k(K + 72 /* :  */).clone()], &[])?;
        let u462 = rt::unpack(&w462, 3)?;
        v_head = u462[0].clone();
        v_colon = u462[1].clone();
        v_tail = u462[2].clone();
        if (rt::truthy(&v_colon) && rt::truthy(&v_tail) && !rt::contains(&rt::g(n::G_IMPERATIVES), &self::_doing_word(&[rt::b(B::re_findall, &[rt::k(K + 141 /* [A-Za-z'’-]+ */).clone(), v_head.clone()], &[])?])?)? && rt::truthy(&self::_the_front_names_what_is_in_hand(&[v_head.clone(), v_flat.clone(), v_memory.clone()])?)) {
            v_step = rt::strip(&v_tail)?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_ITSELF), "search", &[v_step.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_STEP_ALREADY_FIRST_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_step.clone())])?);
    }
    if (rt::contains(&v_step, rt::k(K + 72 /* :  */))? || rt::ge(&V::int(rt::len(&rt::split(&v_step)?)?), &rt::g(n::G_STEP_LONG))?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_STEP_DETAIL_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_step.clone())])?);
    }
    if rt::gt(&self::_action_count(&[v_said.clone()])?, &V::Int(1))? {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_FIRST_ITSELF), "search", &[v_step.clone()], &[])?) { rt::g(n::G_STEP_ALREADY_FIRST_LINES) } else { rt::g(n::G_STEP_LINES) };
        if rt::truthy(&v_how_to_asked) {
            v_pool = rt::g(n::G_STEP_DETAIL_LINES);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[v_pool.clone(), v_memory.clone(), v_flat.clone()], &[("step", v_step.clone())])?);
    }
    return Ok(rt::call(&rt::g(n::G__say), &[rt::g(n::G_STEP_ONE_LINES), v_memory.clone(), v_flat.clone()], &[("step", v_step.clone())])?);
}
static SIG_next_step: rt::Sig = rt::Sig { name: "next_step", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_again_reply, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_normalise, rt::import_from(crate::understanding::normalize::ID, "normalise")?);
    rt::gset(n::G_A_STEP_ASK, rt::import_from(crate::compose::ID, "A_STEP_ASK")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_why, rt::import_from(crate::compose::ID, "why")?);
    rt::gset(n::G_healing, rt::import_from(crate::memory::ID, "healing")?);
    let r463: Result<(), rt::Exc> = 't463: {
        rt::gset(n::G__reads_as_good_news, rt::tr!('t463, rt::import_from(crate::compose::goodnews::ID, "reads_as_good_news")));
        Ok(())
    };
    if let Err(e463) = r463 {
        {
            rt::gset(n::G__reads_as_good_news, V::None);
        }
    }
    let r464: Result<(), rt::Exc> = 't464: {
        rt::gset(n::G__a_thing_stopped, rt::tr!('t464, rt::import_from(crate::compose::loss::ID, "a_thing_stopped")));
        Ok(())
    };
    if let Err(e464) = r464 {
        {
            rt::gset(n::G__a_thing_stopped, V::None);
        }
    }
    rt::gset(n::G_BARE, rt::pattern(rt::k(K + 152), &V::Int(0))?);
    rt::gset(n::G_HOW_MANY_PEOPLE, rt::k(K + 153).clone());
    rt::gset(n::G_DENIES, rt::k(K + 154).clone());
    rt::gset(n::G_HARMLESS, rt::k(K + 155).clone());
    rt::gset(n::G_SAYS_NORMAL, rt::k(K + 156).clone());
    rt::gset(n::G_REASSURE, rt::k(K + 157).clone());
    rt::gset(n::G_CARE, rt::k(K + 158).clone());
    rt::gset(n::G_CONDITIONAL, rt::pattern(rt::k(K + 159 /* \\b(?:if|unless|once|when) \\w+[^.]{0,80}$ */), &V::Int(0))?);
    rt::gset(n::G_CONDITIONAL_AFTER, rt::pattern(rt::k(K + 160 /* \\b(?:if|unless|once|when|whenever)\\b */), &V::Int(0))?);
    rt::gset(n::G_HARD_NEWS_LINES, rt::k(K + 161).clone());
    rt::gset(n::G_HARD_NEWS, rt::pattern(rt::k(K + 162), &V::Int(2))?);
    rt::gset(n::G_SYMPATHY, rt::pattern(rt::k(K + 163), &V::Int(2))?);
    rt::gset(n::G_COMPARATIVE, rt::pattern(rt::k(K + 164), &V::Int(2))?);
    rt::gset(n::G_URGENT_TIME, rt::pattern(rt::k(K + 165), &V::Int(0))?);
    rt::gset(n::G_A_SYMPTOM_WORD, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_THEY_KNOW, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G_A_RELATION_TROUBLE, rt::pattern(rt::k(K + 168), &V::Int(2))?);
    rt::gset(n::G_PERSON_ORDINARY, rt::k(K + 169).clone());
    rt::gset(n::G_PERSON_CALL, rt::k(K + 170).clone());
    rt::gset(n::G_NO_LINES, rt::k(K + 171).clone());
    rt::gset(n::G_BOTH_LINES, rt::k(K + 172).clone());
    rt::gset(n::G_DO_LINES, rt::k(K + 173).clone());
    rt::gset(n::G_FIX_ASKED_LINES, rt::k(K + 174).clone());
    rt::gset(n::G_FIX_ASKED_NOW_LINES, rt::k(K + 175).clone());
    rt::gset(n::G_A_WAIT_IN_THE_STEP, rt::pattern(rt::k(K + 176), &V::Int(2))?);
    rt::gset(n::G__ASKS_ABOUT_A_STEP, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G__ASKS_FOR_THE_STEP, rt::pattern(rt::k(K + 178 /* ^\\s*(?:how|what|where|when|which|who|why)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_FIX_WORD, rt::pattern(rt::k(K + 179), &V::Int(2))?);
    rt::gset(n::G_NOT_A_STEP_TO_WATCH, rt::b(B::frozenset, &[rt::k(K + 180).clone()], &[])?);
    rt::gset(n::G_NOT_A_STEP_TO_WATCH_WORDS, rt::pattern(rt::k(K + 181), &V::Int(2))?);
    rt::gset(n::G__a_job_somewhere, rt::def(&SIG__a_job_somewhere, vec![], self::_a_job_somewhere));
    rt::gset(n::G_the_fix_asked, rt::def(&SIG_the_fix_asked, vec![], self::the_fix_asked));
    rt::gset(n::G_CONDITION_LINES, rt::k(K + 182).clone());
    rt::gset(n::G_GRIEF_FLOOR_LINES, rt::k(K + 183).clone());
    rt::gset(n::G_MET_CONDITION_LINES, rt::k(K + 184).clone());
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 185), &V::Int(0))?);
    rt::gset(n::G_WORRYING_ASK, rt::pattern(rt::k(K + 186), &V::Int(0))?);
    rt::gset(n::G_WHEN_LINES, rt::k(K + 187).clone());
    rt::gset(n::G_WHEN_CALL_LINES, rt::k(K + 188).clone());
    rt::gset(n::G_NEEDS_A_CALL, rt::pattern(rt::k(K + 189), &V::Int(2))?);
    rt::gset(n::G__LIST_JOIN, rt::pattern(rt::k(K + 190 /* \\b(?:are|is|was|were)\\s+not\\s*,?\\s*(?:and)?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__the_list_before_the_call, rt::def(&SIG__the_list_before_the_call, vec![], self::_the_list_before_the_call));
    rt::gset(n::G_CALLS_FOR, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G_IS_A_NUMBER, rt::pattern(rt::k(K + 192), &V::Int(2))?);
    rt::gset(n::G__the_call_and_its_reason, rt::def(&SIG__the_call_and_its_reason, vec![], self::_the_call_and_its_reason));
    rt::gset(n::G__NOT_A_SIGN_WORD, rt::b(B::frozenset, &[rt::k(K + 193).clone()], &[])?);
    rt::gset(n::G__the_sign_words, rt::def(&SIG__the_sign_words, vec![], self::_the_sign_words));
    rt::gset(n::G__they_named_the_sign_themselves, rt::def(&SIG__they_named_the_sign_themselves, vec![], self::_they_named_the_sign_themselves));
    rt::gset(n::G__the_person_for, rt::def(&SIG__the_person_for, vec![], self::_the_person_for));
    rt::gset(n::G_A_PLAN, rt::pattern(rt::k(K + 194), &V::Int(0))?);
    rt::gset(n::G_A_HOW_TO_ASK, rt::pattern(rt::k(K + 195), &V::Int(0))?);
    rt::gset(n::G_A_DECISION_ASK, rt::pattern(rt::k(K + 196), &V::Int(0))?);
    rt::gset(n::G_SAID_YES, rt::pattern(rt::k(K + 197), &V::Int(2))?);
    rt::gset(n::G_METHOD_DOUBT, rt::pattern(rt::k(K + 198), &V::Int(0))?);
    rt::gset(n::G_METHOD_DOUBT, rt::pattern(rt::k(K + 198), &V::Int(0))?);
    rt::gset(n::G_A_CHECK_ASK, rt::pattern(rt::k(K + 199), &V::Int(0))?);
    rt::gset(n::G_A_THINKING_ABOUT, rt::pattern(rt::k(K + 200), &V::Int(0))?);
    rt::gset(n::G_METHOD_OK_LINES, rt::k(K + 201).clone());
    rt::gset(n::G_CHECK_WORKS_LINES, rt::k(K + 202).clone());
    rt::gset(n::G_CHECK_ONCE_LINES, rt::k(K + 203).clone());
    rt::gset(n::G_A_LENGTH_IN_THE_ANSWER, rt::pattern(rt::k(K + 204), &V::Int(0))?);
    rt::gset(n::G_CHECK_WATCH_LINES, rt::k(K + 205).clone());
    let r465: Result<(), rt::Exc> = 't465: {
        rt::gset(n::G__BODY_PARTS, rt::tr!('t465, rt::import_from(crate::compose::fallback_data::ID, "BODY_PARTS")));
        rt::gset(n::G__SYMPTOM_WORDS, rt::tr!('t465, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM_WORDS")));
        Ok(())
    };
    if let Err(e465) = r465 {
        {
            let q466 = rt::b(B::frozenset, &[], &[])?;
            rt::gset(n::G__BODY_PARTS, q466.clone());
            rt::gset(n::G__SYMPTOM_WORDS, q466.clone());
        }
    }
    rt::gset(n::G__A_BODY_WORD, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G__BODY_PARTS, "_BODY_PARTS")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G__SYMPTOM_WORDS, "_SYMPTOM_WORDS")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 206).clone()], &[])?)?);
    rt::gset(n::G__about_a_body, rt::def(&SIG__about_a_body, vec![], self::_about_a_body));
    rt::gset(n::G_CHECK_JOB_LINES, rt::k(K + 207).clone());
    rt::gset(n::G_ASKS_FINE, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G_ASKS_WRONG, rt::pattern(rt::k(K + 209 /* \\b(?:bad|wrong|worrying|worry|a problem|dangerous|stupid)\\b */), &V::Int(2))?);
    rt::gset(n::G_CHOICE_OK_LINES, rt::k(K + 210).clone());
    rt::gset(n::G_NOTHING_WARNED_LINES, rt::k(K + 211).clone());
    rt::gset(n::G_MONEY_TROUBLE_LINES, rt::k(K + 212).clone());
    rt::gset(n::G_MONEY_NOUN_WORDS, rt::b(B::frozenset, &[rt::k(K + 213).clone()], &[])?);
    rt::gset(n::G_MONEY_NOT_MET, rt::pattern(rt::k(K + 214), &V::Int(0))?);
    rt::gset(n::G_NOT_MONEY_PAY, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G_A_BODY_IN_THE_LINE, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G__A_NUMBER, rt::pattern(rt::k(K + 217 /* \\d */), &V::Int(0))?);
    rt::gset(n::G__a_doubt_about_money, rt::def(&SIG__a_doubt_about_money, vec![], self::_a_doubt_about_money));
    rt::gset(n::G_MET_LINES, rt::k(K + 218).clone());
    rt::gset(n::G_FIGURE_LINES, rt::k(K + 219).clone());
    rt::gset(n::G_A_FIGURE_ASK, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G_MONEY_LINES, rt::k(K + 221).clone());
    rt::gset(n::G_MONEY_WORD, rt::b(B::frozenset, &[rt::k(K + 222).clone()], &[])?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G_A_COMPARISON, rt::k(K + 224).clone());
    rt::gset(n::G__is_a_comparison, rt::def(&SIG__is_a_comparison, vec![], self::_is_a_comparison));
    rt::gset(n::G_JUST_AGE, rt::pattern(rt::k(K + 225), &V::Int(2))?);
    rt::gset(n::G_AGE_LINES, rt::k(K + 226).clone());
    rt::gset(n::G__a_figure_owed, rt::def(&SIG__a_figure_owed, vec![], self::_a_figure_owed));
    rt::gset(n::G_BODY_WORD, rt::b(B::frozenset, &[rt::k(K + 227).clone()], &[])?);
    rt::gset(n::G_SOMEONE_ELSE, rt::b(B::frozenset, &[rt::k(K + 228).clone()], &[])?);
    rt::gset(n::G_FEELING_FAMILY, rt::k(K + 229).clone());
    rt::gset(n::G_FEELING_DOUBT_LINES, rt::k(K + 230).clone());
    rt::gset(n::G_ASKS_NORMAL, rt::pattern(rt::k(K + 231), &V::Int(2))?);
    rt::gset(n::G_ASKS_OK, rt::pattern(rt::k(K + 232 /* \\b(?:ok|okay|alright|all\\s+right|acceptable|fine|safe)\\b */), &V::Int(2))?);
    rt::gset(n::G_OK_LINES, rt::k(K + 233).clone());
    rt::gset(n::G_ORDINARY_NORMAL, rt::k(K + 234).clone());
    rt::gset(n::G_CARE_NORMAL, rt::k(K + 235).clone());
    rt::gset(n::G_CARE_NORMAL_UNKNOWABLE, rt::k(K + 236).clone());
    rt::gset(n::G_CARE_NOW, rt::pattern(rt::k(K + 237), &V::Int(2))?);
    rt::gset(n::G_CARE_NOW_NORMAL, rt::k(K + 238).clone());
    rt::gset(n::G_DO_NORMAL, rt::k(K + 239).clone());
    rt::gset(n::G_CONDITION_NORMAL, rt::k(K + 240).clone());
    rt::gset(n::G_NOTHING_WARNED_NORMAL, rt::k(K + 241).clone());
    rt::gset(n::G_YES_LINES, rt::k(K + 242).clone());
    rt::gset(n::G_A_THING_THEY_OWN, rt::pattern(rt::k(K + 243), &V::Int(2))?);
    rt::gset(n::G_A_BODY_WORD, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G_THING_ORDINARY, rt::k(K + 245).clone());
    rt::gset(n::G_THING_CALL, rt::k(K + 246).clone());
    rt::gset(n::G_BACKSTOP_LINES, rt::k(K + 247).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_PEOPLE_CARE, rt::k(K + 248).clone());
    rt::gset(n::G_FLOOR_LINES, rt::k(K + 249).clone());
    rt::gset(n::G_NEUTRAL_ASK_LINES, rt::k(K + 250).clone());
    rt::gset(n::G_A_PLAN_DOUBT_LINES, rt::k(K + 251).clone());
    rt::gset(n::G_SOON_LINES, rt::k(K + 252).clone());
    rt::gset(n::G_HELPED_LINES, rt::k(K + 253).clone());
    rt::gset(n::G_WORRIED_ASK, rt::pattern(rt::k(K + 254), &V::Int(0))?);
    rt::gset(n::G_HELPED, rt::pattern(rt::k(K + 255), &V::Int(0))?);
    rt::gset(n::G_YES_SAID_LINES, rt::k(K + 256).clone());
    rt::gset(n::G_THROW_AWAY, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G_NOT_TOLD_TO, rt::pattern(rt::k(K + 258), &V::Int(2))?);
    rt::gset(n::G_ONE_OPTION, rt::pattern(rt::k(K + 259 /* \\b(?:or|and|rather than|instead of)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_TESTING, rt::pattern(rt::k(K + 260), &V::Int(2))?);
    rt::gset(n::G_THROW_AWAY_LINES, rt::k(K + 261).clone());
    rt::gset(n::G_TEST_LINES, rt::k(K + 262).clone());
    rt::gset(n::G_STATED_NO, rt::pattern(rt::k(K + 263), &V::Int(2))?);
    rt::gset(n::G_NO_STATED_LINES, rt::k(K + 264).clone());
    rt::gset(n::G_ENOUGH_ASK, rt::pattern(rt::k(K + 265), &V::Int(2))?);
    rt::gset(n::G_STATED_ENOUGH, rt::pattern(rt::k(K + 266), &V::Int(2))?);
    rt::gset(n::G_ENOUGH_STATED_LINES, rt::k(K + 267).clone());
    rt::gset(n::G_STOP_DOING, rt::k(K + 268).clone());
    rt::gset(n::G_DANGER, rt::k(K + 269).clone());
    rt::gset(n::G_NEGATED, rt::pattern(rt::k(K + 270 /* (?:\\bnot|\\bno|n't|\\bnever|\\bnon)[ -]\\w*[ -]?$ */), &V::Int(0))?);
    rt::gset(n::G_AGAIN, rt::k(K + 271).clone());
    rt::gset(n::G__FILLER, rt::k(K + 272).clone());
    rt::gset(n::G__LEAD_FILLER, rt::add(&rt::g_checked(n::G__FILLER, "_FILLER")?, rt::k(K + 273 /* * */))?);
    rt::gset(n::G__FILL, rt::add(&rt::g_checked(n::G__FILLER, "_FILLER")?, rt::k(K + 43 /* ? */))?);
    rt::gset(n::G_STEP, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 274 /* ^(?: */), &rt::g_checked(n::G__LEAD_FILLER, "_LEAD_FILLER")?)?, rt::k(K + 275 /* )(?:(?:what|which)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 276 /* (?:should|do|can)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 277 /* i  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 278 /* do(?: now| next| first| about it)?(?: then)?$|what  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 279 /* now$|what  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 280 /* (?:do|should)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 277 /* i  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 281 /* (?:try|do)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 282 /* (?:first|next)$|how  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 283 /* do  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 277 /* i  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 284 /* (?:fix|sort|deal with)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 285 /* (?:it|that|this)$|what  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 286 /* (?:should|do|can|could)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 277 /* i  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 287 /* (?:put|use|apply|try)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 288 /* (?:on|to|for)  */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 289 /* (?:it|that|this)(?: then)?$) */))?, &V::Int(0))?);
    rt::gset(n::G_SPEAK_VERBS, rt::k(K + 290).clone());
    rt::gset(n::G_SPEAK_UP, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 291), &rt::g_checked(n::G_SPEAK_VERBS, "SPEAK_VERBS")?)?, rt::k(K + 292))?, &rt::g_checked(n::G_SPEAK_VERBS, "SPEAK_VERBS")?)?, rt::k(K + 293 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_EMERGENCY_CALL, rt::pattern(rt::k(K + 294), &V::Int(2))?);
    rt::gset(n::G_SEE, rt::pattern(rt::k(K + 295), &V::Int(0))?);
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 296), &V::Int(0))?);
    rt::gset(n::G_DOING_WITH_NO_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 297))?], &[])?);
    rt::gset(n::G_KNOWING_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 298 /* know tell check spot find see say guess recognise recognize */))?], &[])?);
    rt::gset(n::G_TIPS_AGAIN, rt::pattern(rt::k(K + 299), &V::Int(0))?);
    rt::gset(n::G_ONE_THING_ADVERB, rt::k(K + 300).clone());
    rt::gset(n::G__ONE_THING_ADVERB, rt::rem(rt::k(K + 301 /* (?:(?:%s) )? */), &rt::method(rt::k(K + 35 /* | */), "join", &[rt::g_checked(n::G_ONE_THING_ADVERB, "ONE_THING_ADVERB")?], &[])?)?);
    rt::gset(n::G_A_HOW_ASK, rt::pattern(rt::k(K + 302), &V::Int(0))?);
    rt::gset(n::G_ONE_THING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 303), &rt::g_checked(n::G__ONE_THING_ADVERB, "_ONE_THING_ADVERB")?)?, rt::k(K + 304))?, &rt::g_checked(n::G__ONE_THING_ADVERB, "_ONE_THING_ADVERB")?)?, rt::k(K + 305))?, &V::Int(0))?);
    rt::gset(n::G_AFTER, rt::pattern(rt::k(K + 306 /* [:;] | - | — | –  */), &V::Int(0))?);
    rt::gset(n::G_SPLIT, rt::pattern(rt::k(K + 307 /* ([:;] | - | — | – ) */), &V::Int(0))?);
    rt::gset(n::G_THEN_OPEN, rt::pattern(rt::k(K + 308 /* ^(?:and\\s+)?then[,]?\\s+ */), &V::Int(2))?);
    rt::gset(n::G_REFER, rt::pattern(rt::k(K + 309), &V::Int(2))?);
    rt::gset(n::G_NAMES_A_CLINICIAN, rt::pattern(rt::k(K + 310), &V::Int(2))?);
    rt::gset(n::G_DECLARATIVE_REFERRAL, rt::pattern(rt::k(K + 311), &V::Int(2))?);
    rt::gset(n::G_WHEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 312))?], &[])?);
    rt::gset(n::G_HANGING, rt::b(B::frozenset, &[rt::k(K + 313).clone()], &[])?);
    rt::gset(n::G_IMPERATIVES, rt::b(B::frozenset, &[rt::k(K + 314).clone()], &[])?);
    rt::gset(n::G_LIST_STEP_LINES, rt::k(K + 315).clone());
    rt::gset(n::G_STEP_LINES, rt::k(K + 316).clone());
    rt::gset(n::G_STEP_DETAIL_LINES, rt::k(K + 317).clone());
    rt::gset(n::G_FIRST_ITSELF, rt::pattern(rt::k(K + 318 /* \\b(?:start|begin|first)\\b */), &V::Int(2))?);
    rt::gset(n::G_STEP_ALREADY_FIRST_LINES, rt::k(K + 319).clone());
    rt::gset(n::G_SUBJECT_OPEN, rt::pattern(rt::k(K + 320), &V::Int(2))?);
    rt::gset(n::G_EXPLANATION_WORDS, V::Int(5));
    rt::gset(n::G__is_an_explanation, rt::def(&SIG__is_an_explanation, vec![], self::_is_an_explanation));
    rt::gset(n::G_STEP_ONE_LINES, rt::k(K + 321).clone());
    rt::gset(n::G_STEP_KEPT_LINES, rt::k(K + 322).clone());
    rt::gset(n::G_ALSO_LINES, rt::k(K + 323).clone());
    rt::gset(n::G_ASKS_THEM, rt::pattern(rt::k(K + 324), &V::Int(2))?);
    rt::gset(n::G_ONE_TURN_LINES, rt::k(K + 325).clone());
    rt::gset(n::G_ONE_TURN_PLAIN_LINES, rt::k(K + 326).clone());
    rt::gset(n::G_ALL_OF_IT_LINES, rt::k(K + 327).clone());
    rt::gset(n::G_QUESTION_BACK_LINES, rt::k(K + 328).clone());
    rt::gset(n::G_ASKED_FIRST_LINES, rt::k(K + 329).clone());
    rt::gset(n::G_OFFER_TAKEN_LINES, rt::k(K + 330).clone());
    rt::gset(n::G_SEE_NOW_LINES, rt::k(K + 331).clone());
    rt::gset(n::G_SEE_ANYWAY_LINES, rt::k(K + 332).clone());
    rt::gset(n::G_SEE_STATED_LINES, rt::k(K + 333).clone());
    rt::gset(n::G_NOTHING_LINES, rt::k(K + 334).clone());
    rt::gset(n::G_SEE_NONE_LINES, rt::k(K + 335).clone());
    rt::gset(n::G_POOLS, V::tuple(vec![rt::g_checked(n::G_NO_LINES, "NO_LINES")?, rt::g_checked(n::G_DO_LINES, "DO_LINES")?, rt::g_checked(n::G_YES_LINES, "YES_LINES")?]));
    rt::gset(n::G_OWN_LINES, V::tuple({ let mut l467: Vec<V> = Vec::new();
    for x468 in rt::iter(&V::tuple(vec![rt::g_checked(n::G_NO_LINES, "NO_LINES")?, rt::g_checked(n::G_DO_LINES, "DO_LINES")?, rt::g_checked(n::G_YES_LINES, "YES_LINES")?, rt::g_checked(n::G_STEP_LINES, "STEP_LINES")?, rt::g_checked(n::G_STEP_DETAIL_LINES, "STEP_DETAIL_LINES")?, rt::g_checked(n::G_STEP_ONE_LINES, "STEP_ONE_LINES")?, rt::g_checked(n::G_STEP_ALREADY_FIRST_LINES, "STEP_ALREADY_FIRST_LINES")?, rt::g_checked(n::G_STEP_KEPT_LINES, "STEP_KEPT_LINES")?, rt::g_checked(n::G_SEE_NOW_LINES, "SEE_NOW_LINES")?, rt::g_checked(n::G_SEE_ANYWAY_LINES, "SEE_ANYWAY_LINES")?, rt::g_checked(n::G_SEE_STATED_LINES, "SEE_STATED_LINES")?, rt::g_checked(n::G_SEE_NONE_LINES, "SEE_NONE_LINES")?, rt::g_checked(n::G_NOTHING_LINES, "NOTHING_LINES")?, rt::g_checked(n::G_CONDITION_LINES, "CONDITION_LINES")?, rt::g_checked(n::G_NOTHING_WARNED_LINES, "NOTHING_WARNED_LINES")?, rt::g_checked(n::G_ORDINARY_NORMAL, "ORDINARY_NORMAL")?, rt::g_checked(n::G_CARE_NORMAL, "CARE_NORMAL")?, rt::g_checked(n::G_CARE_NORMAL_UNKNOWABLE, "CARE_NORMAL_UNKNOWABLE")?, rt::g_checked(n::G_CARE_NOW_NORMAL, "CARE_NOW_NORMAL")?, rt::g_checked(n::G_DO_NORMAL, "DO_NORMAL")?, rt::g_checked(n::G_NOTHING_WARNED_NORMAL, "NOTHING_WARNED_NORMAL")?]))? {
    let v_pool = x468;
    for x469 in rt::iter(&v_pool)? {
    let v_line = x469;
    l467.push(v_line.clone());
    }
    }
l467 }));
    rt::gset(n::G__own_pattern, rt::def(&SIG__own_pattern, vec![], self::_own_pattern));
    rt::gset(n::G_OWN_PATTERN, rt::pattern(&rt::join(rt::k(K + 35 /* | */), { let mut l470: Vec<V> = Vec::new();
    for x471 in rt::iter(&rt::g_checked(n::G_OWN_LINES, "OWN_LINES")?)? {
    let v_line = x471;
    l470.push(self::_own_pattern(&[v_line.clone()])?);
    }
l470 })?, &V::Int(2))?);
    rt::gset(n::G__ACK_PATTERN, V::None);
    rt::gset(n::G_ECHO_WORDS, V::Int(14));
    rt::gset(n::G_takes_a_fact_back, rt::def(&SIG_takes_a_fact_back, vec![], self::takes_a_fact_back));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![], self::_say));
    rt::gset(n::G__a_report_line, rt::def(&SIG__a_report_line, vec![], self::_a_report_line));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_READABLE, rt::b(B::frozenset, &[rt::k(K + 336).clone()], &[])?);
    rt::gset(n::G_UNREADABLE, rt::b(B::frozenset, &[rt::k(K + 337).clone()], &[])?);
    rt::gset(n::G_COMPOSED, rt::b(B::frozenset, &[rt::k(K + 338).clone()], &[])?);
    rt::gset(n::G_RULED_BY_THE_COMPOSER, V::tuple(vec![rt::g_checked(n::G_ORDINARY_NORMAL, "ORDINARY_NORMAL")?, rt::g_checked(n::G_CARE_NORMAL, "CARE_NORMAL")?, rt::g_checked(n::G_CARE_NORMAL_UNKNOWABLE, "CARE_NORMAL_UNKNOWABLE")?, rt::g_checked(n::G_CARE_NOW_NORMAL, "CARE_NOW_NORMAL")?, rt::g_checked(n::G_DO_NORMAL, "DO_NORMAL")?, rt::g_checked(n::G_CONDITION_NORMAL, "CONDITION_NORMAL")?, rt::g_checked(n::G_NOTHING_WARNED_NORMAL, "NOTHING_WARNED_NORMAL")?, rt::g_checked(n::G_NO_LINES, "NO_LINES")?, rt::g_checked(n::G_BOTH_LINES, "BOTH_LINES")?, rt::g_checked(n::G_DO_LINES, "DO_LINES")?, rt::g_checked(n::G_CONDITION_LINES, "CONDITION_LINES")?, rt::g_checked(n::G_MET_LINES, "MET_LINES")?, rt::g_checked(n::G_MET_CONDITION_LINES, "MET_CONDITION_LINES")?, rt::g_checked(n::G_METHOD_OK_LINES, "METHOD_OK_LINES")?, rt::g_checked(n::G_YES_LINES, "YES_LINES")?, rt::g_checked(n::G_BACKSTOP_LINES, "BACKSTOP_LINES")?, rt::g_checked(n::G_SOON_LINES, "SOON_LINES")?, rt::g_checked(n::G_HELPED_LINES, "HELPED_LINES")?, rt::g_checked(n::G_MONEY_TROUBLE_LINES, "MONEY_TROUBLE_LINES")?]));
    rt::gset(n::G_rules_on_the_doubt, rt::def(&SIG_rules_on_the_doubt, vec![], self::rules_on_the_doubt));
    rt::gset(n::G_RUN, V::Int(4));
    rt::gset(n::G__WORD, rt::pattern(rt::k(K + 48 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G__AFTER_A_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 339))?], &[])?);
    rt::gset(n::G_opens_on_a_job, rt::def(&SIG_opens_on_a_job, vec![], self::opens_on_a_job));
    rt::gset(n::G_carries_the_answer, rt::def(&SIG_carries_the_answer, vec![], self::carries_the_answer));
    rt::gset(n::G_PUNT_START, rt::pattern(rt::k(K + 340), &V::Int(2))?);
    rt::gset(n::G_PUNT_OFFER, rt::pattern(rt::k(K + 341), &V::Int(2))?);
    rt::gset(n::G_PUNT_CHAT, rt::pattern(rt::k(K + 342), &V::Int(2))?);
    rt::gset(n::G__a_punt, rt::def(&SIG__a_punt, vec![], self::_a_punt));
    rt::gset(n::G__skip_the_derived, rt::def(&SIG__skip_the_derived, vec![], self::_skip_the_derived));
    rt::gset(n::G_answers_the_ask, rt::def(&SIG_answers_the_ask, vec![], self::answers_the_ask));
    rt::gset(n::G__the_news_just_before, rt::def(&SIG__the_news_just_before, vec![], self::_the_news_just_before));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![V::Undef, V::Bool(false), V::Bool(false)], self::_last_reply));
    rt::gset(n::G_ECHO_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 343))?], &[])?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__is_an_echo, rt::def(&SIG__is_an_echo, vec![], self::_is_an_echo));
    rt::gset(n::G_RECAP_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 344))?], &[])?);
    rt::gset(n::G__is_a_recap, rt::def(&SIG__is_a_recap, vec![], self::_is_a_recap));
    rt::gset(n::G__last_line_that_named_a_call, rt::def(&SIG__last_line_that_named_a_call, vec![], self::_last_line_that_named_a_call));
    rt::gset(n::G_URGENT_CALL, rt::pattern(rt::k(K + 345), &V::Int(2))?);
    rt::gset(n::G__a_call_for_now, rt::def(&SIG__a_call_for_now, vec![], self::_a_call_for_now));
    rt::gset(n::G_EMERGENCY_ORDER, rt::pattern(rt::k(K + 346), &V::Int(2))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_EMERGENCY_CALL_OPEN, rt::pattern(rt::k(K + 347), &V::Int(2))?);
    rt::gset(n::G__the_call_sentence, rt::def(&SIG__the_call_sentence, vec![], self::_the_call_sentence));
    rt::gset(n::G__last_person_line, rt::def(&SIG__last_person_line, vec![], self::_last_person_line));
    rt::gset(n::G__the_worst_thing_they_said, rt::def(&SIG__the_worst_thing_they_said, vec![], self::_the_worst_thing_they_said));
    rt::gset(n::G__as_written, rt::def(&SIG__as_written, vec![], self::_as_written));
    rt::gset(n::G__a_thing_they_own, rt::def(&SIG__a_thing_they_own, vec![], self::_a_thing_they_own));
    rt::gset(n::G__a_person_they_know, rt::def(&SIG__a_person_they_know, vec![], self::_a_person_they_know));
    rt::gset(n::G__the_line_behind, rt::def(&SIG__the_line_behind, vec![], self::_the_line_behind));
    rt::gset(n::G__the_plan_they_brought, rt::def(&SIG__the_plan_they_brought, vec![V::Undef, V::Int(2)], self::_the_plan_they_brought));
    rt::gset(n::G_A_CHECK_ON_A_PLAN_LINES, rt::k(K + 348).clone());
    rt::gset(n::G_A_CHECK_ON_A_PLAN, rt::pattern(rt::k(K + 349), &V::Int(0))?);
    rt::gset(n::G_CONSIDERING, rt::pattern(rt::k(K + 350), &V::Int(2))?);
    rt::gset(n::G__considering, rt::def(&SIG__considering, vec![], self::_considering));
    rt::gset(n::G__the_last_line_was_mine, rt::def(&SIG__the_last_line_was_mine, vec![], self::_the_last_line_was_mine));
    rt::gset(n::G__last_module, rt::def(&SIG__last_module, vec![V::Undef, V::Bool(false)], self::_last_module));
    rt::gset(n::G_OWN_DOING, rt::pattern(rt::k(K + 351), &V::Int(2))?);
    rt::gset(n::G_CAN_HURT, V::tuple(vec![V::tuple(vec![rt::k(K + 352 /* carbon monoxide */).clone(), rt::pattern(rt::k(K + 353), &V::Int(2))?, rt::pattern(rt::k(K + 354 /* \\b(?:garage|shed|indoors?|inside|tent|room)\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 355 /* a medicine */).clone(), rt::pattern(rt::k(K + 356), &V::Int(2))?, V::None]), V::tuple(vec![rt::k(K + 357 /* the mains */).clone(), rt::pattern(rt::k(K + 358), &V::Int(2))?, V::None]), V::tuple(vec![rt::k(K + 359 /* that blade */).clone(), rt::pattern(rt::k(K + 360), &V::Int(2))?, rt::pattern(rt::k(K + 361), &V::Int(2))?]), V::tuple(vec![rt::k(K + 362 /* a job like that */).clone(), rt::pattern(rt::k(K + 363), &V::Int(2))?, V::None])]));
    rt::gset(n::G_NAMES_A_TRADE, rt::pattern(rt::k(K + 364), &V::Int(2))?);
    rt::gset(n::G_A_KEEP_OR_STOP, rt::pattern(rt::k(K + 365), &V::Int(2))?);
    rt::gset(n::G_THE_PLAN_CAN_HURT_LINES, rt::k(K + 366).clone());
    rt::gset(n::G__the_plan_can_hurt, rt::def(&SIG__the_plan_can_hurt, vec![], self::_the_plan_can_hurt));
    rt::gset(n::G__the_answer_already_warned, rt::def(&SIG__the_answer_already_warned, vec![], self::_the_answer_already_warned));
    rt::gset(n::G__a_plan_doubt, rt::def(&SIG__a_plan_doubt, vec![], self::_a_plan_doubt));
    rt::gset(n::G__about_the_person, rt::def(&SIG__about_the_person, vec![], self::_about_the_person));
    rt::gset(n::G__own_doing, rt::def(&SIG__own_doing, vec![], self::_own_doing));
    rt::gset(n::G__a_plan_or_a_choice, rt::def(&SIG__a_plan_or_a_choice, vec![], self::_a_plan_or_a_choice));
    rt::gset(n::G__good_news, rt::def(&SIG__good_news, vec![], self::_good_news));
    rt::gset(n::G_OVER_VERB, rt::pattern(rt::k(K + 367), &V::Int(0))?);
    rt::gset(n::G_STILL_GOING, rt::pattern(rt::k(K + 368), &V::Int(0))?);
    rt::gset(n::G__an_event_that_is_over, rt::def(&SIG__an_event_that_is_over, vec![], self::_an_event_that_is_over));
    rt::gset(n::G__nothing_to_be_long_about, rt::def(&SIG__nothing_to_be_long_about, vec![], self::_nothing_to_be_long_about));
    rt::gset(n::G__first, rt::def(&SIG__first, vec![], self::_first));
    rt::gset(n::G__a_throw_away, rt::def(&SIG__a_throw_away, vec![], self::_a_throw_away));
    rt::gset(n::G_SIGN, rt::pattern(rt::k(K + 369), &V::Int(2))?);
    rt::gset(n::G_ASKING_HOW_TO_TELL, rt::pattern(rt::k(K + 370), &V::Int(2))?);
    rt::gset(n::G__the_person_line, rt::def(&SIG__the_person_line, vec![], self::_the_person_line));
    rt::gset(n::G__said_no, rt::def(&SIG__said_no, vec![], self::_said_no));
    rt::gset(n::G__said_enough, rt::def(&SIG__said_enough, vec![], self::_said_enough));
    rt::gset(n::G__the_person_gave_the_sign, rt::def(&SIG__the_person_gave_the_sign, vec![], self::_the_person_gave_the_sign));
    rt::gset(n::G_LATER_CONDITION, rt::pattern(rt::k(K + 371 /* \\b(?:if|unless|when|once|whenever|as soon as)\\b */), &V::Int(2))?);
    rt::gset(n::G_TRADE, rt::pattern(rt::k(K + 372), &V::Int(2))?);
    rt::gset(n::G__care_for_now, rt::def(&SIG__care_for_now, vec![], self::_care_for_now));
    rt::gset(n::G__sentence_at, rt::def(&SIG__sentence_at, vec![], self::_sentence_at));
    rt::gset(n::G__behind_a_description, rt::def(&SIG__behind_a_description, vec![], self::_behind_a_description));
    rt::gset(n::G__not_fenced, rt::def(&SIG__not_fenced, vec![V::Undef, V::Undef, V::None], self::_not_fenced));
    rt::gset(n::G_NEGATED_BEFORE, rt::pattern(rt::k(K + 373), &V::Int(0))?);
    rt::gset(n::G__said_without_a_not, rt::def(&SIG__said_without_a_not, vec![], self::_said_without_a_not));
    rt::gset(n::G__first_positive, rt::def(&SIG__first_positive, vec![], self::_first_positive));
    rt::gset(n::G__unconditional_care, rt::def(&SIG__unconditional_care, vec![], self::_unconditional_care));
    rt::gset(n::G__the_fence_is_met, rt::def(&SIG__the_fence_is_met, vec![], self::_the_fence_is_met));
    rt::gset(n::G_A_FREQUENCY_SAID, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G_A_FREQUENCY_ASKED, rt::pattern(rt::k(K + 375), &V::Int(2))?);
    rt::gset(n::G__a_frequency_already_said, rt::def(&SIG__a_frequency_already_said, vec![], self::_a_frequency_already_said));
    rt::gset(n::G__condition_after_care, rt::def(&SIG__condition_after_care, vec![V::Undef, V::Undef, V::None], self::_condition_after_care));
    rt::gset(n::G_TIME_NOW, rt::pattern(rt::k(K + 376), &V::Int(2))?);
    rt::gset(n::G_CONDITION_CLAUSE, rt::pattern(rt::k(K + 377 /* , (?:and |or |then |so )?| and | or  */), &V::Int(0))?);
    rt::gset(n::G__cut_condition, rt::def(&SIG__cut_condition, vec![V::Undef, V::Int(22)], self::_cut_condition));
    rt::gset(n::G__first_sentence_end, rt::def(&SIG__first_sentence_end, vec![], self::_first_sentence_end));
    rt::gset(n::G__told_to_act, rt::def(&SIG__told_to_act, vec![], self::_told_to_act));
    rt::gset(n::G__referral, rt::def(&SIG__referral, vec![], self::_referral));
    rt::gset(n::G_GO_FROM, rt::k(K + 378).clone());
    rt::gset(n::G__a_plain_go, rt::def(&SIG__a_plain_go, vec![], self::_a_plain_go));
    rt::gset(n::G__opening, rt::def(&SIG__opening, vec![], self::_opening));
    rt::gset(n::G_FENCED_IN_SENTENCE, rt::pattern(rt::k(K + 379 /* \\b(?:if|unless|once|when|whenever|in case|most days)\\b */), &V::Int(2))?);
    rt::gset(n::G_THING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 380))?], &[])?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__referral_about_the_thing, rt::def(&SIG__referral_about_the_thing, vec![], self::_referral_about_the_thing));
    rt::gset(n::G__echoes_the_person, rt::def(&SIG__echoes_the_person, vec![], self::_echoes_the_person));
    rt::gset(n::G__kept_step, rt::def(&SIG__kept_step, vec![], self::_kept_step));
    rt::gset(n::G__only_a_verdict, rt::def(&SIG__only_a_verdict, vec![], self::_only_a_verdict));
    rt::gset(n::G__the_line_just_given, rt::def(&SIG__the_line_just_given, vec![], self::_the_line_just_given));
    rt::gset(n::G__the_answer_before_that, rt::def(&SIG__the_answer_before_that, vec![], self::_the_answer_before_that));
    rt::gset(n::G__word_runs, rt::def(&SIG__word_runs, vec![V::Undef, V::Int(5)], self::_word_runs));
    rt::gset(n::G__says_it_again, rt::def(&SIG__says_it_again, vec![], self::_says_it_again));
    rt::gset(n::G__already_asked_for_a_step, rt::def(&SIG__already_asked_for_a_step, vec![], self::_already_asked_for_a_step));
    rt::gset(n::G__the_referral_sentence, rt::def(&SIG__the_referral_sentence, vec![], self::_the_referral_sentence));
    rt::gset(n::G__the_line_is_the_threshold, rt::def(&SIG__the_line_is_the_threshold, vec![], self::_the_line_is_the_threshold));
    rt::gset(n::G__most_of_the_line, rt::def(&SIG__most_of_the_line, vec![], self::_most_of_the_line));
    rt::gset(n::G__step, rt::def(&SIG__step, vec![], self::_step));
    rt::gset(n::G_A_STATEMENT, rt::pattern(rt::k(K + 381), &V::Int(2))?);
    rt::gset(n::G_TARGET_SHAPE, rt::pattern(rt::k(K + 382), &V::Int(2))?);
    rt::gset(n::G__listed, rt::def(&SIG__listed, vec![], self::_listed));
    rt::gset(n::G_TRIM, rt::k(K + 383).clone());
    rt::gset(n::G_TRIM_INSTRUMENT, rt::k(K + 384).clone());
    rt::gset(n::G_CONTRAST, rt::pattern(rt::k(K + 385 /* \\b(?:rather than|instead of)\\b */), &V::Int(2))?);
    rt::gset(n::G_STEP_WORDS, V::Int(16));
    rt::gset(n::G_LONG_STEP_WORDS, V::Int(24));
    rt::gset(n::G_STEP_LONG, V::Int(10));
    rt::gset(n::G_COPULA, rt::pattern(rt::k(K + 386 /* ^(?:[\\w,'-]+\\s+){0,5}(?:is|are|was|were)\\b */), &V::Int(0))?);
    rt::gset(n::G_DETAIL_STATEMENT, rt::pattern(rt::k(K + 387 /* \\b(?:is|are|was|were)\\b */), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL_OPEN, rt::pattern(rt::k(K + 388 /* ^(?:if|unless|once|when|whenever|should|in case)\\b */), &V::Int(2))?);
    rt::gset(n::G_ABOUT_THE_TALK, rt::pattern(rt::k(K + 389), &V::Int(2))?);
    rt::gset(n::G__cut_on, rt::def(&SIG__cut_on, vec![], self::_cut_on));
    rt::gset(n::G_NEGATIVE_OPEN, rt::pattern(rt::k(K + 390 /* ^(?:do not|don't|dont|never)\\b */), &V::Int(2))?);
    rt::gset(n::G_HELPS, rt::pattern(rt::k(K + 391), &V::Int(2))?);
    rt::gset(n::G_HEAD_REFUSES, rt::pattern(rt::k(K + 392 /* \\b(?:not|n't|depends|depend|differ|if|whether|unless)\\b */), &V::Int(2))?);
    rt::gset(n::G_DESCRIBES, rt::pattern(rt::k(K + 393 /* \\b(?:who|whom|whose|which|that)\\b */), &V::Int(2))?);
    rt::gset(n::G__shorten, rt::def(&SIG__shorten, vec![], self::_shorten));
    rt::gset(n::G_CONTINUES, rt::pattern(rt::k(K + 394 /* ^\\s*(?:or|but|so|yet|nor|otherwise)\\b */), &V::Int(2))?);
    rt::gset(n::G_ORDER_CONTINUES, rt::pattern(rt::k(K + 395 /* ^\\s*(?:then|after\\s+that|next)\\b */), &V::Int(2))?);
    rt::gset(n::G_FRAME_AND, rt::pattern(rt::k(K + 396 /* \\b(?:between|both)\\b[^,;:.!?]*\\band\\b */), &V::Int(2))?);
    rt::gset(n::G__cut_at_a_join, rt::def(&SIG__cut_at_a_join, vec![], self::_cut_at_a_join));
    rt::gset(n::G__first_clause, rt::def(&SIG__first_clause, vec![V::Undef, V::Bool(true)], self::_first_clause));
    rt::gset(n::G_QUESTION_FRAME, rt::pattern(rt::k(K + 397), &V::Int(2))?);
    rt::gset(n::G_OFFER_QUESTION, rt::pattern(rt::k(K + 398), &V::Int(2))?);
    rt::gset(n::G__an_offer_is_waiting, rt::def(&SIG__an_offer_is_waiting, vec![], self::_an_offer_is_waiting));
    rt::gset(n::G__INVITATION, rt::pattern(rt::k(K + 399), &V::Int(2))?);
    rt::gset(n::G_THE_PLEA, rt::pattern(rt::k(K + 400 /* ^(?:and |so )?what now$ */), &V::Int(2))?);
    rt::gset(n::G_AN_OFFER, rt::pattern(rt::k(K + 401), &V::Int(2))?);
    rt::gset(n::G__after_a_comfort_line, rt::def(&SIG__after_a_comfort_line, vec![], self::_after_a_comfort_line));
    rt::gset(n::G__A_DASH, rt::pattern(rt::k(K + 402 /* ^(.*?)\\s+[\\u2014\\u2013-]\\s+(.*)$ */), &V::Int(0))?);
    rt::gset(n::G__AN_OPENER, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G__the_question_asked, rt::def(&SIG__the_question_asked, vec![], self::_the_question_asked));
    rt::gset(n::G__ends_on_a_question, rt::def(&SIG__ends_on_a_question, vec![], self::_ends_on_a_question));
    rt::gset(n::G__is_a_question, rt::def(&SIG__is_a_question, vec![], self::_is_a_question));
    rt::gset(n::G__steps, rt::def(&SIG__steps, vec![], self::_steps));
    rt::gset(n::G__doing_word, rt::def(&SIG__doing_word, vec![], self::_doing_word));
    rt::gset(n::G__action_count, rt::def(&SIG__action_count, vec![], self::_action_count));
    rt::gset(n::G__no_hanging_end, rt::def(&SIG__no_hanging_end, vec![], self::_no_hanging_end));
    rt::gset(n::G_CONDITION_VERBS, rt::b(B::frozenset, &[rt::k(K + 404).clone()], &[])?);
    rt::gset(n::G_CONDITION_HANGING, rt::b(B::frozenset, &[rt::split(rt::k(K + 405))?], &[])?);
    rt::gset(n::G_REFER_VERB, rt::pattern(rt::k(K + 406), &V::Int(2))?);
    rt::gset(n::G_RESTATED, rt::pattern(rt::k(K + 407), &V::Int(2))?);
    rt::gset(n::G_RELATIVE, rt::pattern(rt::k(K + 62 /* \\b(?:that|which|who)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__described_clause, rt::def(&SIG__described_clause, vec![], self::_described_clause));
    rt::gset(n::G__in_a_described_clause, rt::def(&SIG__in_a_described_clause, vec![], self::_in_a_described_clause));
    rt::gset(n::G__a_described_condition, rt::def(&SIG__a_described_condition, vec![], self::_a_described_condition));
    rt::gset(n::G__an_if_that_is_a_condition, rt::def(&SIG__an_if_that_is_a_condition, vec![], self::_an_if_that_is_a_condition));
    rt::gset(n::G_LOOK_AND_SEE, rt::b(B::frozenset, &[rt::k(K + 408).clone()], &[])?);
    rt::gset(n::G__a_judgement_fence, rt::def(&SIG__a_judgement_fence, vec![], self::_a_judgement_fence));
    rt::gset(n::G__after_the_if, rt::def(&SIG__after_the_if, vec![], self::_after_the_if));
    rt::gset(n::G__when, rt::def(&SIG__when, vec![], self::_when));
    rt::gset(n::G_JUDGED_REFERRAL, rt::pattern(rt::k(K + 409), &V::Int(2))?);
    rt::gset(n::G_STATES_A_REFERRAL, rt::pattern(rt::k(K + 410), &V::Int(2))?);
    rt::gset(n::G_NAMES_NOTHING, rt::b(B::frozenset, &[rt::k(K + 411).clone()], &[])?);
    rt::gset(n::G_STATED_LONGEST, V::Int(16));
    rt::gset(n::G__stated_before_the_judgement, rt::def(&SIG__stated_before_the_judgement, vec![], self::_stated_before_the_judgement));
    rt::gset(n::G__stated_referral, rt::def(&SIG__stated_referral, vec![], self::_stated_referral));
    rt::gset(n::G_DOING, rt::bit_or(&rt::g_checked(n::G_IMPERATIVES, "IMPERATIVES")?, &rt::b(B::frozenset, &[rt::k(K + 412).clone()], &[])?)?);
    rt::gset(n::G__danger, rt::def(&SIG__danger, vec![], self::_danger));
    rt::gset(n::G__a_how_to, rt::def(&SIG__a_how_to, vec![], self::_a_how_to));
    rt::gset(n::G__round_robin, rt::def(&SIG__round_robin, vec![], self::_round_robin));
    rt::gset(n::G__says_what_it_is, rt::def(&SIG__says_what_it_is, vec![], self::_says_what_it_is));
    rt::gset(n::G_LONG_SPAN, rt::pattern(rt::k(K + 413), &V::Int(2))?);
    rt::gset(n::G_HEDGE_SPAN, rt::pattern(rt::k(K + 414), &V::Int(2))?);
    rt::gset(n::G__the_line_it_answered, rt::def(&SIG__the_line_it_answered, vec![], self::_the_line_it_answered));
    rt::gset(n::G__past_the_timescale, rt::def(&SIG__past_the_timescale, vec![], self::_past_the_timescale));
    rt::gset(n::G__subject_words, rt::def(&SIG__subject_words, vec![], self::_subject_words));
    rt::gset(n::G__the_span_further_up, rt::def(&SIG__the_span_further_up, vec![], self::_the_span_further_up));
    rt::gset(n::G_FENCE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 415))?], &[])?);
    rt::gset(n::G__stems, rt::def(&SIG__stems, vec![], self::_stems));
    rt::gset(n::G__the_fence_is_their_own_line, rt::def(&SIG__the_fence_is_their_own_line, vec![], self::_the_fence_is_their_own_line));
    rt::gset(n::G_LOSS_WORDS, rt::pattern(rt::k(K + 416), &V::Int(2))?);
    rt::gset(n::G_MOOD, rt::pattern(rt::k(K + 417), &V::Int(2))?);
    rt::gset(n::G__a_mood, rt::def(&SIG__a_mood, vec![], self::_a_mood));
    rt::gset(n::G__about_a_death, rt::def(&SIG__about_a_death, vec![], self::_about_a_death));
    rt::gset(n::G__the_last_person_lines, rt::def(&SIG__the_last_person_lines, vec![], self::_the_last_person_lines));
    rt::gset(n::G_ADVICE_OK_LINES, rt::k(K + 418).clone());
    rt::gset(n::G_ASKED_FOR_A_CALL, rt::pattern(rt::k(K + 419), &V::Int(0))?);
    rt::gset(n::G__a_job_to_do, rt::def(&SIG__a_job_to_do, vec![], self::_a_job_to_do));
    rt::gset(n::G__the_advice_itself, rt::def(&SIG__the_advice_itself, vec![], self::_the_advice_itself));
    rt::gset(n::G_A_REFUSAL, rt::pattern(rt::k(K + 420), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__an_ask_for_a_call, rt::def(&SIG__an_ask_for_a_call, vec![], self::_an_ask_for_a_call));
    rt::gset(n::G__a_fix_with_no_warning, rt::def(&SIG__a_fix_with_no_warning, vec![], self::_a_fix_with_no_warning));
    rt::gset(n::G_DIRECTED_LINES, rt::k(K + 421).clone());
    rt::gset(n::G_OWED_LINES, rt::k(K + 422).clone());
    rt::gset(n::G_OWED, rt::pattern(rt::k(K + 423), &V::Int(2))?);
    rt::gset(n::G__somebody_owes_them, rt::def(&SIG__somebody_owes_them, vec![V::Undef, V::Int(3)], self::_somebody_owes_them));
    rt::gset(n::G__a_reading_of_the_feeling, rt::def(&SIG__a_reading_of_the_feeling, vec![], self::_a_reading_of_the_feeling));
    rt::gset(n::G__care_pool, rt::def(&SIG__care_pool, vec![], self::_care_pool));
    rt::gset(n::G__the_knowledge_has_this, rt::def(&SIG__the_knowledge_has_this, vec![], self::_the_knowledge_has_this));
    rt::gset(n::G_a_check_on_the_reply, rt::def(&SIG_a_check_on_the_reply, vec![], self::a_check_on_the_reply));
    rt::gset(n::G__an_amount_asked, rt::def(&SIG__an_amount_asked, vec![], self::_an_amount_asked));
    rt::gset(n::G__the_last_thing_said_is_a_nod, rt::def(&SIG__the_last_thing_said_is_a_nod, vec![], self::_the_last_thing_said_is_a_nod));
    rt::gset(n::G__a_check_on_the_method, rt::def(&SIG__a_check_on_the_method, vec![], self::_a_check_on_the_method));
    rt::gset(n::G_A_DOUBT_ABOUT_THE_THING, rt::pattern(rt::k(K + 424), &V::Int(0))?);
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_HANDED_BACK_LINES, rt::k(K + 425).clone());
    rt::gset(n::G__A_RANGE_OF_ITS_OWN, rt::pattern(rt::k(K + 426), &V::Int(2))?);
    rt::gset(n::G__A_REFERRAL_OUT, rt::pattern(rt::k(K + 427), &V::Int(2))?);
    rt::gset(n::G__A_STOP, rt::pattern(rt::k(K + 428), &V::Int(2))?);
    rt::gset(n::G__the_referral_it_closed_on, rt::def(&SIG__the_referral_it_closed_on, vec![], self::_the_referral_it_closed_on));
    rt::gset(n::G__the_range_it_gave, rt::def(&SIG__the_range_it_gave, vec![], self::_the_range_it_gave));
    rt::gset(n::G__STEP_OPENERS, rt::bit_or(&rt::g_checked(n::G_DOING, "DOING")?, &rt::b(B::frozenset, &[rt::k(K + 429).clone()], &[])?)?);
    rt::gset(n::G__an_instruction_and_nothing_else, rt::def(&SIG__an_instruction_and_nothing_else, vec![], self::_an_instruction_and_nothing_else));
    rt::gset(n::G_ASKED_THEM_LINES, rt::k(K + 430).clone());
    rt::gset(n::G_A_WORRY_IN_THE_LINE, rt::pattern(rt::k(K + 431), &V::Int(2))?);
    rt::gset(n::G__AN_OFFER, rt::pattern(rt::k(K + 432), &V::Int(2))?);
    rt::gset(n::G__the_floor_asked_them_something, rt::def(&SIG__the_floor_asked_them_something, vec![], self::_the_floor_asked_them_something));
    rt::gset(n::G__a_feeling_of_their_own, rt::def(&SIG__a_feeling_of_their_own, vec![], self::_a_feeling_of_their_own));
    rt::gset(n::G_HAND_OVER_WORDS, V::Int(42));
    rt::gset(n::G__the_other_thing_in_the_answer, rt::def(&SIG__the_other_thing_in_the_answer, vec![], self::_the_other_thing_in_the_answer));
    rt::gset(n::G__step_sentence, rt::def(&SIG__step_sentence, vec![], self::_step_sentence));
    rt::gset(n::G__up_to_a_break, rt::def(&SIG__up_to_a_break, vec![], self::_up_to_a_break));
    rt::gset(n::G__an_instruction_sentence, rt::def(&SIG__an_instruction_sentence, vec![], self::_an_instruction_sentence));
    rt::gset(n::G__the_answer_under_a_frame, rt::def(&SIG__the_answer_under_a_frame, vec![], self::_the_answer_under_a_frame));
    rt::gset(n::G_FRONT_LEAD, rt::b(B::frozenset, &[rt::k(K + 433).clone()], &[])?);
    rt::gset(n::G_FRONT_THIS, rt::b(B::frozenset, &[rt::k(K + 434).clone()], &[])?);
    rt::gset(n::G_FRONT_WHEN, rt::b(B::frozenset, &[rt::k(K + 435).clone()], &[])?);
    rt::gset(n::G_FRONT_SUBJECT_WORDS, V::Int(2));
    rt::gset(n::G__the_front_names_what_is_in_hand, rt::def(&SIG__the_front_names_what_is_in_hand, vec![], self::_the_front_names_what_is_in_hand));
    rt::gset(n::G_next_step, rt::def(&SIG_next_step, vec![], self::next_step));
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
