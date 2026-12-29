//! Generated from `bot/memory/repeat.py` by tools/py2rs.py.
//!
//! They ask for what to do next, and the bot has just said it.
//!
//! The commonest follow-up there is: the bot answers "my washing machine is leaking" with the steps
//! to take, and the next line is "what do I do?" or "and now?" - or the bot answers "i've got about
//! 400 pounds for a used bike" with what to check, and the next line is "what should I look for?".
//! Both got a search hedge ("I'm not sure about that one, sorry - I'd rather not guess"), which
//! reads as if the answer had never been given.
//!
//! This finds that turn: a question with no thing of its own (every word in it is an ask word), the
//! answer the bot gave a turn or two ago, and nothing said in between that moved the subject on.
//! Then the reply is that answer again in short form, not a hedge.
//!
//! The rule is narrow on purpose:
//! * the line must name nothing, so "what should i cook tonight" and "how long will it take" never
//!   come here - they have an answer of their own;
//! * the bot's own hedges are skipped, never handed back ("I'm not sure about that one" is not an
//!   answer to repeat);
//! * only the turns just before this one count, and the answer has to be about the thing the chat
//!   is still on;
//! * the answer comes back in its short form, so the long version is never read out twice.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 368;
const K: u32 = 61108;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28127;
    pub const G_pick: u32 = 28128;
    pub const G_a_whole_cut: u32 = 28129;
    pub const G_understand: u32 = 28130;
    pub const G_counts: u32 = 28131;
    pub const G_facts: u32 = 28132;
    pub const G_history: u32 = 28133;
    pub const G_limits: u32 = 28134;
    pub const G_narrow: u32 = 28135;
    pub const G_recall: u32 = 28136;
    pub const G_topics: u32 = 28137;
    pub const G_ASK: u32 = 28138;
    pub const G_ASK_VERB: u32 = 28139;
    pub const G_DOINGS: u32 = 28140;
    pub const G_WHOLE_OF_IT: u32 = 28141;
    pub const G__doings: u32 = 28142;
    pub const G_asks_for_the_same_work: u32 = 28143;
    pub const G_FILLER: u32 = 28144;
    pub const G_TIME: u32 = 28145;
    pub const G_SELF: u32 = 28146;
    pub const G_QUESTION: u32 = 28147;
    pub const G_RESET_LEAD: u32 = 28148;
    pub const G_without_a_reset: u32 = 28149;
    pub const G_LOSS_WORDS: u32 = 28150;
    pub const G_AT_A_LOSS: u32 = 28151;
    pub const G_ANSWER_MODULES: u32 = 28152;
    pub const G_A_STORE_ANSWER: u32 = 28153;
    pub const G_HEDGE: u32 = 28154;
    pub const G_LEADS: u32 = 28155;
    pub const G_BARE_ASK: u32 = 28156;
    pub const G_BARE_ASK_NEEDS_A_QUESTION: u32 = 28157;
    pub const G_SAY_AGAIN_LEADS: u32 = 28158;
    pub const G_TRIED_LEADS: u32 = 28159;
    pub const G_NEXT_STEP_EMERGENCY: u32 = 28160;
    pub const G_NEXT_STEP: u32 = 28161;
    pub const G_MOVE_ASK: u32 = 28162;
    pub const G_PUT_RIGHT: u32 = 28163;
    pub const G_PUT_RIGHT_ASK: u32 = 28164;
    pub const G_PUT_RIGHT_WORDS: u32 = 28165;
    pub const G_AND_NOW: u32 = 28166;
    pub const G_PUT_RIGHT_LEADS: u32 = 28167;
    pub const G_USE_WITH: u32 = 28168;
    pub const G_NEXT_ASK: u32 = 28169;
    pub const G_NEXT_LEADS: u32 = 28170;
    pub const G_ALSO_LEADS: u32 = 28171;
    pub const G_MOVE_LEADS: u32 = 28172;
    pub const G_STEP_SAYS_FIRST: u32 = 28173;
    pub const G_LEAD_SAYS_FIRST: u32 = 28174;
    pub const G_NOW_LEADS: u32 = 28175;
    pub const G_LOST_LEADS: u32 = 28176;
    pub const G_BE_FORM: u32 = 28177;
    pub const G_POINTING_AT: u32 = 28178;
    pub const G_AGREEING: u32 = 28179;
    pub const G_AGREEMENT_TAIL: u32 = 28180;
    pub const G_AGREES_ON_ITS_OWN: u32 = 28181;
    pub const G_AGREES_IN_A_PHRASE: u32 = 28182;
    pub const G_CHANGE_ASK: u32 = 28183;
    pub const G_CHANGE_LEADS: u32 = 28184;
    pub const G_MORE_LEADS: u32 = 28185;
    pub const G_MOVE_VERBS: u32 = 28186;
    pub const G_STEP_WORDS: u32 = 28187;
    pub const G_STEP_WITH_ITS_METHOD: u32 = 28188;
    pub const G_CUT_WORDS: u32 = 28189;
    pub const G_SHORT_STEP: u32 = 28190;
    pub const G_NEEDS_COMPLEMENT: u32 = 28191;
    pub const G_QUALIFIER: u32 = 28192;
    pub const G_LEADING_PHRASE: u32 = 28193;
    pub const G_AN_ARTICLE: u32 = 28194;
    pub const G_LEADING_PHRASE_MAX: u32 = 28195;
    pub const G__the_first_instruction_in_a_long_piece: u32 = 28196;
    pub const G__a_verb_after_a_leading_phrase: u32 = 28197;
    pub const G_OPENERS: u32 = 28198;
    pub const G_DANGLING: u32 = 28199;
    pub const G_PIECE_END: u32 = 28200;
    pub const G_NOT_A_STEP: u32 = 28201;
    pub const G_A_MENU: u32 = 28202;
    pub const G_SENTENCE: u32 = 28203;
    pub const G_LEAD_SPLIT: u32 = 28204;
    pub const G_QUOTE_PAIRS: u32 = 28205;
    pub const G_MOST: u32 = 28206;
    pub const G_LEAD_IN: u32 = 28207;
    pub const G_LOOK_BACK: u32 = 28208;
    pub const G_LOOK_BACK_FOR_LESS: u32 = 28209;
    pub const G_ASKS: u32 = 28210;
    pub const G_ASKING_THEM: u32 = 28211;
    pub const G_REFER_BACK: u32 = 28212;
    pub const G_ABOUT_THE_BOT: u32 = 28213;
    pub const G_WORDS_WANTED: u32 = 28214;
    pub const G_ECHO_FRAME: u32 = 28215;
    pub const G_STALL: u32 = 28216;
    pub const G_only_said_it_back: u32 = 28217;
    pub const G__an_echo: u32 = 28218;
    pub const G__names_no_topic: u32 = 28219;
    pub const G__only_echoes_between: u32 = 28220;
    pub const G_JUST_A_NOD: u32 = 28221;
    pub const G_HELP_SHAPE: u32 = 28222;
    pub const G_HELP_ASK_QUESTION_FIRST: u32 = 28223;
    pub const G_NAMED_AFTER_IT: u32 = 28224;
    pub const G__a_help_ask: u32 = 28225;
    pub const G_asks_for_the_move: u32 = 28226;
    pub const G_names_nothing: u32 = 28227;
    pub const G_NOT_A_THING: u32 = 28228;
    pub const G__names_a_thing_of_its_own: u32 = 28229;
    pub const G_CONDITION_CLAUSE: u32 = 28230;
    pub const G_NOT_A_MOVE: u32 = 28231;
    pub const G_STEP_VERBS: u32 = 28232;
    pub const G_ORDER: u32 = 28233;
    pub const G_asks_to_put_it_right: u32 = 28234;
    pub const G_a_step_of_the_same_answer: u32 = 28235;
    pub const G__recent_answers: u32 = 28236;
    pub const G__the_answer_about_what_we_are_on: u32 = 28237;
    pub const G__nothing_but_acknowledgements: u32 = 28238;
    pub const G__about_the_same_thing: u32 = 28239;
    pub const G__the_chat_is_still_on: u32 = 28240;
    pub const G__short: u32 = 28241;
    pub const G_FIRST_THING: u32 = 28242;
    pub const G__WEIGHS_ONE_AGAINST: u32 = 28243;
    pub const G__AFTER_A_NOUN: u32 = 28244;
    pub const G__SUBJECT_OPEN: u32 = 28245;
    pub const G__EXPLANATION_WORDS: u32 = 28246;
    pub const G__explains: u32 = 28247;
    pub const G__a_step_comes_after: u32 = 28248;
    pub const G__opens_an_instruction: u32 = 28249;
    pub const G__HANGS: u32 = 28250;
    pub const G__NEGATES: u32 = 28251;
    pub const G__SO_COMES_THE_STEP: u32 = 28252;
    pub const G__SO_THE_STEP_FOLLOWS: u32 = 28253;
    pub const G__SO_DOES_NOT_ASK_SOMETHING_OF_THEM: u32 = 28254;
    pub const G__opening_move: u32 = 28255;
    pub const G__a_question: u32 = 28256;
    pub const G__a_move: u32 = 28257;
    pub const G__a_move_in: u32 = 28258;
    pub const G__A_JUDGEMENT: u32 = 28259;
    pub const G__a_conditional_move: u32 = 28260;
    pub const G_asks_for_more: u32 = 28261;
    pub const G_a_hand_back: u32 = 28262;
    pub const G__handed_back_last: u32 = 28263;
    pub const G__another_part: u32 = 28264;
    pub const G__said_in_a_turn: u32 = 28265;
    pub const G__says_what_to_do: u32 = 28266;
    pub const G_CLAIMS_IT_WAS_SAID: u32 = 28267;
    pub const G__said_in_the_chat: u32 = 28268;
    pub const G__claims_what_it_never_said: u32 = 28269;
    pub const G__handed_back: u32 = 28270;
    pub const G__FRAME_HEADS: u32 = 28271;
    pub const G__frame_heads: u32 = 28272;
    pub const G_framed: u32 = 28273;
    pub const G_handed_back: u32 = 28274;
    pub const G__already_repeated: u32 = 28275;
    pub const G__handed_back_already: u32 = 28276;
    pub const G_LESS: u32 = 28277;
    pub const G_LESS_WORDS: u32 = 28278;
    pub const G_LESS_LEADS: u32 = 28279;
    pub const G_OWN_LEAD: u32 = 28280;
    pub const G_OWN_LEAD_WORDS: u32 = 28281;
    pub const G__a_lead_of_its_own: u32 = 28282;
    pub const G_KEEP_CLAUSE: u32 = 28283;
    pub const G_FIGURES: u32 = 28284;
    pub const G_DIGIT: u32 = 28285;
    pub const G__kept_clause: u32 = 28286;
    pub const G_HOW_TO: u32 = 28287;
    pub const G_BREVITY_WORDS: u32 = 28288;
    pub const G_asks_for_less: u32 = 28289;
    pub const G_KEEPING: u32 = 28290;
    pub const G_ALREADY_SHORT: u32 = 28291;
    pub const G_NO_SHORTER_STILL: u32 = 28292;
    pub const G_NOTHING_TO_CUT: u32 = 28293;
    pub const G_JUST_THIS: u32 = 28294;
    pub const G_WELCOMES: u32 = 28295;
    pub const G__recent_lines: u32 = 28296;
    pub const G_SENTENCE_END: u32 = 28297;
    pub const G__sentences: u32 = 28298;
    pub const G__most_condensed: u32 = 28299;
    pub const G_SHORT_ENOUGH: u32 = 28300;
    pub const G_CLAUSE_SPLIT: u32 = 28301;
    pub const G_CUT_MID_SENTENCE: u32 = 28302;
    pub const G__short_enough: u32 = 28303;
    pub const G__ended: u32 = 28304;
    pub const G__unbalanced: u32 = 28305;
    pub const G__the_quotation: u32 = 28306;
    pub const G__closing_the_quote: u32 = 28307;
    pub const G__read_up_to_the_colon: u32 = 28308;
    pub const G__keeps: u32 = 28309;
    pub const G_shorter_for: u32 = 28310;
    pub const G_A_LENGTH_ASK: u32 = 28311;
    pub const G_A_BARE_TIME: u32 = 28312;
    pub const G__a_bare_time: u32 = 28313;
    pub const G_LENGTH_BACK: u32 = 28314;
    pub const G_A_PRICE_ASK: u32 = 28315;
    pub const G_POINTING_BACK: u32 = 28316;
    pub const G_PRICE_WORDS: u32 = 28317;
    pub const G__names_no_thing_of_its_own: u32 = 28318;
    pub const G__the_price_the_answer_gave: u32 = 28319;
    pub const G_asks_what_that_costs: u32 = 28320;
    pub const G__the_price_in_hand: u32 = 28321;
    pub const G__the_time_an_earlier_answer_gave: u32 = 28322;
    pub const G__a_length_already_handed: u32 = 28323;
    pub const G__a_what_to_do_answer: u32 = 28324;
    pub const G__a_city_guide_is_the_answer_in_front: u32 = 28325;
    pub const G_answer_for: u32 = 28326;
    pub const G__AN_ENTRY_IS_LOOKING: u32 = 28327;
    pub const G__an_entry_answers_it: u32 = 28328;
    pub const G__words: u32 = 28329;
    pub const G__a_bare_ask: u32 = 28330;
    pub const G__a_lead_and_a_step: u32 = 28331;
    pub const G_A_COUNT_OF_MORE_THAN_ONE: u32 = 28332;
    pub const G__the_lead_for: u32 = 28333;
    pub const G__content: u32 = 28334;
    pub const G__trouble: u32 = 28335;
    pub const G_TROUBLE: u32 = 28336;
    pub const G_OWNED: u32 = 28337;
    pub const G_SOMEONE_ELSES_LIMIT: u32 = 28338;
    pub const G__a_thing_of_its_own: u32 = 28339;
    pub const G_ACK_OPENS: u32 = 28340;
    pub const G_ACK_AND_REST: u32 = 28341;
    pub const G_after_an_ack: u32 = 28342;
    pub const G_CLOSES_THE_TURN: u32 = 28343;
    pub const G_BROODING: u32 = 28344;
    pub const G__a_feeling: u32 = 28345;
    pub const G__the_doing: u32 = 28346;
    pub const G__the_advice: u32 = 28347;
    pub const G_the_next_move: u32 = 28348;
    pub const G__next_step: u32 = 28349;
    pub const G__later_part: u32 = 28350;
    pub const G__opens_a_doing: u32 = 28351;
    pub const G__the_untried: u32 = 28352;
    pub const G_TRIED: u32 = 28353;
    pub const G_NOT_TRIED: u32 = 28354;
    pub const G_QUESTION_MORE: u32 = 28355;
    pub const G__tried: u32 = 28356;
    pub const G__says_they_agree: u32 = 28357;
    pub const G__the_thing_they_named: u32 = 28358;
    pub const G_agreement_with_the_answer: u32 = 28359;
    pub const G__agreed: u32 = 28360;
    pub const G_DONE: u32 = 28361;
    pub const G_IRREGULAR_PAST: u32 = 28362;
    pub const G_NO_LONGER_TO_DO: u32 = 28363;
    pub const G__the_stems: u32 = 28364;
    pub const G__the_act: u32 = 28365;
    pub const G_STANDS_IN: u32 = 28366;
    pub const G_OBJECT_END: u32 = 28367;
    pub const G__the_object: u32 = 28368;
    pub const G__the_steps_done: u32 = 28369;
    pub const G__the_answer_gives: u32 = 28370;
    pub const G__a_step_done: u32 = 28371;
    pub const G__the_step_just_given: u32 = 28372;
    pub const G_REJOINDER: u32 = 28373;
    pub const G_carried_on: u32 = 28374;
    pub const G_recent_answers: u32 = 28375;
    pub const G_same_subject: u32 = 28376;
    pub const G_said_recently: u32 = 28377;
    pub const G__A_STALL: u32 = 28378;
    pub const G_ASKING_TO_START: u32 = 28379;
    pub const G_START_ASK: u32 = 28380;
    pub const G_STARTING_WHAT: u32 = 28381;
    pub const G_STARTING_BACK: u32 = 28382;
    pub const G_STARTING_AT: u32 = 28383;
    pub const G_STARTING_OUT: u32 = 28384;
    pub const G_STARTING_INTO: u32 = 28385;
    pub const G__starting_out_names_a_thing: u32 = 28386;
    pub const G_says_where_to_start: u32 = 28387;
    pub const G_MORE_ASK: u32 = 28388;
    pub const G_IDEAS_ASK: u32 = 28389;
    pub const G_IDEAS_ONLY: u32 = 28390;
    pub const G_a_more_ask: u32 = 28391;
    pub const G_WORDING: u32 = 28392;
    pub const G_HOW_IT: u32 = 28393;
    pub const G__places_to_cut: u32 = 28394;
    pub const G__inside_a_bracket: u32 = 28395;
    pub const G_LIST_LEAD: u32 = 28396;
    pub const G_NOT_A_TAIL: u32 = 28397;
    pub const G_NOT_A_DOING: u32 = 28398;
    pub const G__a_list_item: u32 = 28399;
    pub const G__pieces: u32 = 28400;
    pub const G_A_QUESTION: u32 = 28401;
    pub const G__the_tail_asks_a_question: u32 = 28402;
    pub const G__the_colon_tail_kept: u32 = 28403;
    pub const G__opens_on_a_verb: u32 = 28404;
    pub const G_DECLARATIVE: u32 = 28405;
    pub const G_QUESTIONS_THAT_ARE_NOT_STEPS: u32 = 28406;
    pub const G__the_steps: u32 = 28407;
    pub const G__the_next_step: u32 = 28408;
    pub const G__the_first_step: u32 = 28409;
    pub const G_WHAT_IT_IS: u32 = 28410;
    pub const G__a_new_work: u32 = 28411;
    pub const G_asks_which_part: u32 = 28412;
    pub const G__leads_for: u32 = 28413;
    pub const G__a_lead_for: u32 = 28414;
    pub const G_the_move: u32 = 28415;
    pub const G__they_say_they_tried: u32 = 28416;
    pub const G_ATTEMPT: u32 = 28417;
    pub const G_FIGURE_ASKS: u32 = 28418;
    pub const G_FIGURE_WORDS: u32 = 28419;
    pub const G_FIGURE_SAYING: u32 = 28420;
    pub const G_the_figure_asked: u32 = 28421;
    pub const G_STILL_SAFE: u32 = 28422;
    pub const G_SAID_SAFE: u32 = 28423;
    pub const G_DO_I_NEED_TO: u32 = 28424;
    pub const G_A_MOVE: u32 = 28425;
    pub const G_WHERE_TO_START: u32 = 28426;
    pub const G_PART_ASKS: u32 = 28427;
    pub const G_PART_STAND_INS: u32 = 28428;
    pub const G__the_keys_of: u32 = 28429;
    pub const G_NOT_ALONE: u32 = 28430;
    pub const G_PART_OPENS: u32 = 28431;
    pub const G_answers_nothing: u32 = 28432;
    pub const G_the_advice_was_to_get_seen: u32 = 28433;
    pub const G_the_part_asked: u32 = 28434;
    pub const G_WHERE_TO_LOOK: u32 = 28435;
    pub const G_WHERE_TO_LOOK_DEFAULT: u32 = 28436;
    pub const G_WHERE_TO_LOOK_WORDS: u32 = 28437;
    pub const G_A_MOVE_WORDS: u32 = 28438;
    pub const G_WHETHER_ASKS: u32 = 28439;
    pub const G_METHOD_ASKS: u32 = 28440;
    pub const G_NOT_A_METHOD: u32 = 28441;
    pub const G_A_QUALITY: u32 = 28442;
    pub const G_STILL_ASKS: u32 = 28443;
    pub const G__whether_to: u32 = 28444;
    pub const G__a_stem: u32 = 28445;
    pub const G_NOT_A_SUBJECT: u32 = 28446;
    pub const G__where_the_rest_is: u32 = 28447;
    pub const G_what_it_knows: u32 = 28448;
    pub const G_GAVE_ASKS: u32 = 28449;
    pub const G_ASK_FRAME: u32 = 28450;
    pub const G_A_FIGURE: u32 = 28451;
    pub const G_GAVE_LOOK_BACK: u32 = 28452;
    pub const G_PAY_FAMILY: u32 = 28453;
    pub const G_A_PAY_WORD: u32 = 28454;
    pub const G_A_PAY_VERB_AT_THE_END: u32 = 28455;
    pub const G_A_TAKE_HOME: u32 = 28456;
    pub const G_A_IM_ON_A_FIGURE: u32 = 28457;
    pub const G_A_PAY_JUDGEMENT: u32 = 28458;
    pub const G_PAY_WHEN_WORDS: u32 = 28459;
    pub const G_A_MEASURE_WORD: u32 = 28460;
    pub const G_A_DOING_WORD: u32 = 28461;
    pub const G_FIGURE_NOUNS: u32 = 28462;
    pub const G_GOAL_NOUNS: u32 = 28463;
    pub const G_A_GOAL_LINE: u32 = 28464;
    pub const G_A_RATE_LINE: u32 = 28465;
    pub const G_A_WERE_ASKS: u32 = 28466;
    pub const G_the_plain_line: u32 = 28467;
    pub const G_A_RATE_OF_TIME: u32 = 28468;
    pub const G_A_SCHEDULED_AFTER: u32 = 28469;
    pub const G_A_HAS_THE_LENGTH: u32 = 28470;
    pub const G_NOT_A_FIGURE_ASK: u32 = 28471;
    pub const G_A_PLAN_ASK: u32 = 28472;
    pub const G_A_THE_PLAN_ASK: u32 = 28473;
    pub const G_A_THING_NAMED_AFTER_THE_CUE: u32 = 28474;
    pub const G_A_BARE_AMOUNT_ASK: u32 = 28475;
    pub const G_A_BARE_DURATION_ASK: u32 = 28476;
    pub const G_A_HOW_LONG_ITS_BEEN: u32 = 28477;
    pub const G__OWNS_THE_THING: u32 = 28478;
    pub const G_how_long_its_been: u32 = 28479;
    pub const G_A_LINE_THAT_ASKS: u32 = 28480;
    pub const G_A_CORRECTION: u32 = 28481;
    pub const G_A_MARKER_AT_THE_END: u32 = 28482;
    pub const G__a_line_that_corrects: u32 = 28483;
    pub const G_A_NUMBER_WORD: u32 = 28484;
    pub const G_JOINERS: u32 = 28485;
    pub const G_FIGURE_TAIL: u32 = 28486;
    pub const G_A_ONE_MORE: u32 = 28487;
    pub const G_A_GAIN: u32 = 28488;
    pub const G_A_GROUP_WORD: u32 = 28489;
    pub const G_A_LOSS: u32 = 28490;
    pub const G__A_AGE: u32 = 28491;
    pub const G_A_LIST_OF_AGES: u32 = 28492;
    pub const G__a_list_of_ages: u32 = 28493;
    pub const G__something_gone: u32 = 28494;
    pub const G_COUNT_ASK: u32 = 28495;
    pub const G_PERIOD_WORD: u32 = 28496;
    pub const G_A_RATE_IN_THE_FIGURE: u32 = 28497;
    pub const G_THE_SAME_NUMBER: u32 = 28498;
    pub const G_A_PLURAL_ONLY_NOUN: u32 = 28499;
    pub const G__the_ask_gave_that_figure: u32 = 28500;
    pub const G__a_count_of_one_with_a_plural: u32 = 28501;
    pub const G__the_thing_counted: u32 = 28502;
    pub const G__figures_in: u32 = 28503;
    pub const G__MONEY_PAID_FOR: u32 = 28504;
    pub const G__AN_AMOUNT_WANTED: u32 = 28505;
    pub const G__money_paid_for_a_thing: u32 = 28506;
    pub const G__one_figure: u32 = 28507;
    pub const G__a_bare_count: u32 = 28508;
    pub const G__the_same_word: u32 = 28509;
    pub const G__the_corrected: u32 = 28510;
    pub const G_A_TOLD_BACK: u32 = 28511;
    pub const G_NOT_A_THING_ASKED: u32 = 28512;
    pub const G__the_length_they_mean: u32 = 28513;
    pub const G__the_figure_of_a_goal: u32 = 28514;
    pub const G__the_figure_counts_the_thing: u32 = 28515;
    pub const G_A_NARROWING_ONLY: u32 = 28516;
    pub const G_A_NARROWING_WORDS: u32 = 28517;
    pub const G_a_narrowing_and_its_line: u32 = 28518;
    pub const G__the_turn_that_names_it: u32 = 28519;
    pub const G_the_figure_they_gave: u32 = 28520;
    pub const G_A_FIGURE_WORD: u32 = 28521;
    pub const G__the_store_keeps_this_figure: u32 = 28522;
    pub const G_A_RECALL_CUE: u32 = 28523;
    pub const G_A_POINTS_BACK_HARD: u32 = 28524;
    pub const G__the_figure_beside_the_thing: u32 = 28525;
    pub const G__every_figure_the_ask_names: u32 = 28526;
    pub const G_asked_back: u32 = 28527;
    pub const G_carries_the_figure: u32 = 28528;
    pub const G_CHANGED_IT: u32 = 28529;
    pub const G__the_same_words: u32 = 28530;
    pub const G__shortened: u32 = 28531;
    pub const G__the_answer_again: u32 = 28532;
    pub const G_the_same_question_again: u32 = 28533;
}


/// The verb families a line asks its work with.
pub fn _doings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[crate::memory::topics::words(&[{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?;
    return Ok(V::set({ let mut t2 = rt::Set::default();
    for x3 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G_DOINGS)], &[])?)? {
    let u4 = rt::unpack(&x3, 2)?;
    let v_i = u4[0].clone();
    let v_family = u4[1].clone();
    if !rt::meets(&v_words, &rt::b(B::set, &[v_family.clone()], &[])?)? { continue; }
    let y2 = v_i.clone();
    rt::set_put(&mut t2, y2)?;
    }
t2 }));
}
static SIG__doings: rt::Sig = rt::Sig { name: "_doings", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line that names nothing asks for the answer the question before it got.
///
/// This is the test a knowledge answer gives way to: a line like this has no thing of its own,
/// so the entry it reaches is a neighbour of the subject rather than the question asked - but
/// only when the work is the same work. A new verb is a new question and keeps its own answer.
pub fn asks_for_the_same_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_back = V::Undef;
    let mut v_question = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&self::names_nothing(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::memory::history::about_the_chat(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_asked = self::_doings(&[v_text.clone()])?;
    if (!rt::truthy(&v_asked) && !rt::meets(&rt::b(B::set, &[crate::memory::topics::words(&[{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?, &rt::g(n::G_WHOLE_OF_IT))?) {
        return Ok(V::Bool(false));
    }
    v_whole = V::Bool(rt::meets(&rt::b(B::set, &[crate::memory::topics::words(&[{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?, &rt::g(n::G_WHOLE_OF_IT))?);
    'l8: for x7 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 3)?;
        v_back = u9[0].clone();
        v_question = u9[1].clone();
        v_said = u9[2].clone();
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[v_question.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l8;
        }
        return Ok({ let o10 = v_whole.clone(); if rt::truthy(&o10) { o10 } else { V::Bool(rt::meets(&v_asked, &self::_doings(&[v_question.clone()])?)?) } });
    }
    return Ok(V::Bool(false));
}
static SIG_asks_for_the_same_work: rt::Sig = rt::Sig { name: "asks_for_the_same_work", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line with a "forget that" lead taken off, so the new ask is read as the whole turn.
pub fn without_a_reset(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_RESET_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } })?], &[("count", V::Int(1))])?);
}
static SIG_without_a_reset: rt::Sig = rt::Sig { name: "without_a_reset", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first instruction out of a piece too long to hand over whole, else None.
///
/// The answer stops telling the person to do something at the comma where it moves on to what
/// will happen ("...and in about eight weeks you will run 20 minutes without stopping"), so the
/// words above that comma are the step. Only when they read as an instruction of their own: a
/// long piece is still passed over whole when what is above the first comma is not one.
pub fn _the_first_instruction_in_a_long_piece(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_verbs = a[1].clone();
    let mut v_piece = V::Undef;
    let mut v_words = V::Undef;
    v_piece = rt::method(&rt::index(&rt::method(&rt::str(&{ let o12 = v_head.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 1 /* , */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?;
    v_words = rt::split(&v_piece)?;
    if rt::lt(&V::int(rt::len(&v_words)?), &rt::g(n::G_SHORT_STEP))? {
        return Ok(V::None);
    }
    if (rt::contains(&v_verbs, &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::truthy(&self::_a_verb_after_a_leading_phrase(&[v_piece.clone(), v_verbs.clone()])?)) {
        return Ok(v_piece.clone());
    }
    return Ok(V::None);
}
static SIG__the_first_instruction_in_a_long_piece: rt::Sig = rt::Sig { name: "_the_first_instruction_in_a_long_piece", params: &["head", "verbs"], positional: 2, vararg: false, kwarg: false };

/// True when the instruction's verb sits just after a phrase like "each week" or "half".
pub fn _a_verb_after_a_leading_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_verbs = a[1].clone();
    let mut v_tokens = V::Undef;
    let mut v_at = V::Undef;
    let mut v_phrase = V::Undef;
    v_tokens = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::split(&rt::str(&{ let o15 = v_head.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x14;
    l13.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 3 /*  ,- */).clone()], &[])?)?);
    }
l13 });
    'l17: for x16 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::b(B::min, &[rt::add(&rt::g(n::G_LEADING_PHRASE_MAX), &V::Int(1))?, V::int(rt::len(&v_tokens)?)], &[])?], &[])?)? {
        v_at = x16;
        if !rt::contains(&v_verbs, &rt::index(&v_tokens, &v_at)?)? {
            continue 'l17;
        }
        v_phrase = rt::slice(&v_tokens, &V::None, &v_at, &V::None)?;
        if rt::contains(&rt::g(n::G_AN_ARTICLE), &rt::index(&v_phrase, &V::Int(0))?)? {
            continue 'l17;
        }
        if { let mut r18 = true;
        'g18: for x19 in rt::iter(&v_phrase)? {
        let v_word = x19;
        if !(rt::contains(&rt::g(n::G_LEADING_PHRASE), &v_word)? || rt::contains(&rt::g(n::G_AN_ARTICLE), &v_word)?) { r18 = false; break 'g18; }
        }
r18 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_verb_after_a_leading_phrase: rt::Sig = rt::Sig { name: "_a_verb_after_a_leading_phrase", params: &["head", "verbs"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply only says the person's own line back, so nothing has been answered.
///
/// The words of the line that name something, less the ones a frame is built from, are nearly
/// all in the reply: that is the line said back with a frame around it, which files a statement
/// and answers nobody. It is here rather than in `_an_echo` because two readers need it and they
/// must agree: the repeat guard below reads it a turn at a time, and the composer's want reader
/// (`bot/compose/remark.py`, `a_want_said_back`) uses it to tell a receipt from an answer -
/// "Got it — your son wants a tattoo." and "Your son is 16 and wants a motorbike. That explains
/// it — no wonder it sits on you." are the same shape, and the shape is what decides it, not the
/// frame either one happens to use.
pub fn only_said_it_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_kept = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o20 = v_said.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&v_said)?;
    v_spoken = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&crate::memory::topics::words(&[rt::str(&{ let o23 = v_line.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
    let v_w = x22;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? && !rt::contains(&rt::g(n::G_ECHO_FRAME), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(1))?) { continue; }
    l21.push(v_w.clone());
    }
l21 });
    if !rt::truthy(&v_spoken) {
        return Ok(V::Bool(false));
    }
    v_kept = rt::b(B::sum, &[rt::generator({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&v_spoken)? {
    let v_w = x25;
    if !rt::contains(&v_low, &v_w)? { continue; }
    l24.push(V::Int(1));
    }
l24 })], &[])?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_spoken)?), &V::Int(2))? && rt::ge(&v_kept, &rt::b(B::max, &[V::Int(2), rt::floor_div(&rt::mul(&V::int(rt::len(&v_spoken)?), &V::Int(3))?, &V::Int(4))?], &[])?)?)));
}
static SIG_only_said_it_back: rt::Sig = rt::Sig { name: "only_said_it_back", params: &["line", "said"], positional: 2, vararg: false, kwarg: false };

/// The bot only said the person's own line back, or stalled, so nothing has been answered.
pub fn _an_echo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turn = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o26 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&self::only_said_it_back(&[{ let o27 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } }, v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_STALL), "search", &[rt::lower(&v_said)?], &[])?))));
}
static SIG__an_echo: rt::Sig = rt::Sig { name: "_an_echo", params: &["turn"], positional: 1, vararg: false, kwarg: false };

/// The line was a detail, not a subject of its own: "we only have a small patio" is about the
/// garden we are already on, while "my mother in law is coming on sunday" is a new thing.
pub fn _names_no_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turn = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o28 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_line)?) {
        return Ok(V::Bool(false));
    }
    let r29: Result<(), rt::Exc> = 't29: {
        return Ok(V::Bool(!(rt::truthy(&rt::tr!('t29, rt::get(&rt::tr!('t29, crate::understanding::understand(&[v_line.clone(), V::None])), rt::k(K + 6 /* topics */)))) || rt::truthy(&V::list(vec![])))));
        Ok(())
    };
    if let Err(e29) = r29 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__names_no_topic: rt::Sig = rt::Sig { name: "_names_no_topic", params: &["turn"], positional: 1, vararg: false, kwarg: false };

/// Whether every turn after an answer `back` turns ago was a detail said back, and no more.
///
/// Both halves matter: the bot has to have only echoed the line or stalled, and the line has to
/// have named no subject of its own. "we only have a small patio" after the veg answer is the
/// same question again, but "my mother in law is coming on sunday" is a new thing, and the roast
/// timing is not the answer to it.
pub fn _only_echoes_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_between = V::Undef;
    v_turns = V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&{ let o32 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } })? {
    let v_t = x31;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l30.push(v_t.clone());
    }
l30 });
    v_between = if rt::gt(&v_back, &V::Int(1))? { rt::slice(&v_turns, &rt::add(&rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?, &V::Int(1))?, &V::None, &V::None)? } else { V::list(vec![]) };
    return Ok(V::Bool((rt::truthy(&v_between) && { let mut r35 = true;
    'g35: for x36 in rt::iter(&v_between)? {
    let v_turn = x36;
    if !(rt::truthy(&self::_an_echo(&[v_turn.clone()])?) && rt::truthy(&self::_names_no_topic(&[v_turn.clone()])?)) { r35 = false; break 'g35; }
    }
r35 })));
}
static SIG__only_echoes_between: rt::Sig = rt::Sig { name: "_only_echoes_between", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// True when the whole line asks for a way to help and names nothing of its own.
///
/// Three asks that read as one: "is there anything i can do", "any way of making it easier",
/// "anything that helps". None of them opens on a question word, so `QUESTION` below never
/// matched them and the line went on to be answered as a new question - "any way of making it
/// easier" straight after the answer about a toddler who will not settle got "That's most of what
/// I know on it", and "is there anything i can do" after the answer about waking at four got the
/// same shrug. The person asked for the part of the answer to do, which is what `START_ASK`
/// already reads when the line is written "where do i start".
///
/// The reading is the understanding engine's, so its fences hold here too: a negation ("there
/// isnt anything i can do"), a thing named after it ("...about the mole on my back") and a line
/// that states rather than asks ("anything i can do is never enough") are other turns.
pub fn _a_help_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o37 = v_text.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_HELP_SHAPE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_QUESTION_FIRST), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NAMED_AFTER_IT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::a_more_ask(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::get(&crate::understanding::understand(&[v_line.clone(), V::None])?, rt::k(K + 8 /* help_ask */))?)));
}
static SIG__a_help_ask: rt::Sig = rt::Sig { name: "_a_help_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which part of the answer in hand to do.
///
/// A start ask ("where do i start", "what should i do first"), a help ask ("is there anything i
/// can do") and a how ask with a pronoun in it ("how do i clean it off") are the same turn, so
/// every reader that answers one of them answers all three.
pub fn asks_for_the_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o38 = v_text.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&self::says_where_to_start(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_IT), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_a_help_ask(&[v_line.clone()])?))));
}
static SIG_asks_for_the_move: rt::Sig = rt::Sig { name: "asks_for_the_move", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for something without naming anything of its own.
pub fn names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lost = V::Undef;
    let mut v_help_ask = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_JUST_A_NOD), "match", &[{ let o39 = v_text.clone(); if rt::truthy(&o39) { o39 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    v_lost = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AT_A_LOSS), "search", &[{ let o40 = v_text.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } }], &[])?));
    v_help_ask = self::_a_help_ask(&[v_text.clone()])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[rt::strip(&{ let o41 = v_text.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?) || rt::truthy(&v_lost) || rt::truthy(&v_help_ask)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "search", &[{ let o42 = v_text.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORDS_WANTED), "search", &[{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::memory::topics::pairing(&[{ let o44 = v_text.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } }])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_help_ask) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&crate::memory::topics::words(&[v_text.clone()])?) && !rt::truthy(&self::_names_a_thing_of_its_own(&[v_text.clone()])?))));
}
static SIG_names_nothing: rt::Sig = rt::Sig { name: "names_nothing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The content words of the line that name something, in the ask's own frame left out.
///
/// This is the reading behind `names_nothing`, kept separate because the start asks need the
/// same test without the fences around it: "my laptop keeps dropping the wifi in the back room,
/// what should i try first" names a laptop, a wifi and a back room, so it is a question about
/// those and not a question about the answer just given.
pub fn _names_a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lost = V::Undef;
    let mut v_said = V::Undef;
    v_lost = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AT_A_LOSS), "search", &[{ let o45 = v_text.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } }], &[])?));
    v_said = rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g(n::G_ASK), &rt::g(n::G_ASK_VERB))?, &rt::g(n::G_TIME))?, &rt::g(n::G_FILLER))?, &rt::g(n::G_NOT_A_THING))?;
    if rt::truthy(&v_lost) {
        v_said = rt::bit_or(&v_said, &rt::g(n::G_LOSS_WORDS))?;
    }
    return Ok(V::list({ let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&crate::memory::topics::words(&[{ let o48 = v_text.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }])?)? {
    let v_word = x47;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&v_said, &v_word)? && !rt::contains(&rt::g(n::G_SELF), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) { continue; }
    l46.push(v_word.clone());
    }
l46 }));
}
static SIG__names_a_thing_of_its_own: rt::Sig = rt::Sig { name: "_names_a_thing_of_its_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether the thing on the table can still be put right.
///
/// "can i save it", "is it ruined", "can it be fixed": the thing is the one the answer just
/// gave, so nothing about the line is new - it is a question about that answer, and the answer's
/// own first move is what it wants. A line that names a subject or a goal of its own ("can i save
/// money on my heating", "can i fix my bike") is a question of its own and keeps it.
pub fn asks_to_put_it_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o49 = v_text.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_PUT_RIGHT), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_PUT_RIGHT_ASK), "match", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::memory::topics::pairing(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(&crate::memory::topics::words(&[v_line.clone()])?)? {
    let v_w = x51;
    if !(!rt::contains(&rt::g(n::G_ASK), &v_w)? && !rt::contains(&rt::g(n::G_FILLER), &v_w)? && !rt::truthy(&rt::method(&v_w, "isdigit", &[], &[])?) && !rt::contains(&rt::g(n::G_SELF), &v_w)? && !rt::contains(&rt::g(n::G_PUT_RIGHT_WORDS), &v_w)? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    l50.push(v_w.clone());
    }
l50 });
    return Ok(V::Bool(!rt::truthy(&v_words)));
}
static SIG_asks_to_put_it_right: rt::Sig = rt::Sig { name: "asks_to_put_it_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which of the answer's own steps to do first.
///
/// "what should i delete first" after the Mac storage answer carries one content word, and that
/// word ("delete") acts on the answer rather than naming a subject of its own, so the answer on
/// the screen still answers it. A line that names a thing ("how do i delete a file") is a
/// question of its own and keeps it.
pub fn a_step_of_the_same_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ORDER), "search", &[{ let o52 = v_text.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_MOVE_ASK), "search", &[{ let o53 = v_text.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::memory::topics::pairing(&[{ let o54 = v_text.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }])?) || rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "search", &[{ let o55 = v_text.clone(); if rt::truthy(&o55) { o55 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l56: Vec<V> = Vec::new();
    for x57 in rt::iter(&crate::memory::topics::words(&[v_text.clone()])?)? {
    let v_w = x57;
    if !(!rt::contains(&rt::g(n::G_ASK), &v_w)? && !rt::contains(&rt::g(n::G_FILLER), &v_w)? && !rt::truthy(&rt::method(&v_w, "isdigit", &[], &[])?) && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    l56.push(v_w.clone());
    }
l56 });
    return Ok(V::Bool((rt::truthy(&v_words) && rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_STEP_VERBS))?)));
}
static SIG_a_step_of_the_same_answer: rt::Sig = rt::Sig { name: "a_step_of_the_same_answer", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's own answers in the recent past, newest first, each with the line it answered and
/// how many turns ago it was (1 is the turn just before this one).
pub fn _recent_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_seen_a_card = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    v_seen_a_card = V::Bool(false);
    'l60: for x58 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&{ let o59 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o59) { o59 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?, V::Int(1)], &[])?)? {
        let w61 = x58;
        let u61 = rt::unpack(&w61, 2)?;
        v_back = u61[0].clone();
        v_turn = u61[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l60;
        }
        if !rt::contains(&rt::g(n::G_ANSWER_MODULES), &rt::get(&v_turn, rt::k(K + 9 /* module */))?)? {
            continue 'l60;
        }
        v_said = rt::strip(&rt::str(&{ let o62 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::lt(&V::int(rt::len(&v_said)?), &V::Int(50))?) {
            continue 'l60;
        }
        if (rt::lt(&V::int(rt::len(&v_said)?), &rt::g(n::G_A_STORE_ANSWER))? && !rt::eq_str(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, "answers")) {
            continue 'l60;
        }
        if (rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_said.clone()], &[])?)) {
            continue 'l60;
        }
        if rt::truthy(&crate::memory::topics::about_a_place_they_left_behind(&[v_said.clone(), v_memory.clone()])?) {
            continue 'l60;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_back.clone(), rt::str(&{ let o63 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } }), v_said.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__recent_answers: rt::Sig = rt::Sig { name: "_recent_answers", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The recent answers that can be handed back, newest first, with the topic in hand first.
///
/// The newest answer is the answer to a follow-up that names nothing of its own, which is right
/// while the chat is still on it. Going back to an earlier topic is the case where it is not:
/// the conversation is on the boiler again, and the newest answer is about the school places the
/// line between them brought up. The store has already made the returned topic current, so an
/// answer about some *other* subject is not the answer in hand, and the answer to the topic we
/// are on is the one to draw on:
///
///     my boiler keeps losing pressure
///     my daughter is 6 and starts school in september
///     anyway back to the boiler      -> "Back to the boiler, then. What did you want to know
///                                       about it?"
///     what should i do first         -> "The thing to do first: Apply through your council by
///                                       15 January ..."   (the school places)
///
/// Only answers about the topic in hand are offered when the newest one is about something else;
/// when the newest answer *is* about the topic in hand the list is left exactly as it was, so
/// every other chat reads as before. The order of the answers about the topic in hand is kept,
/// so the newest of those is still tried first, and the guards in `answer_for` still decide
/// whether it may be handed back at all.
pub fn _the_answer_about_what_we_are_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_recent = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_about_it = V::Undef;
    v_here = crate::memory::topics::current(&[v_memory.clone()])?;
    v_mine = V::set({ let mut t64 = rt::Set::default();
    for x65 in rt::iter(&crate::memory::topics::keywords(&[rt::str(&{ let o66 = rt::get(&{ let o68 = v_here.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* text */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
    let v_word = x65;
    let y64 = v_word.clone();
    rt::set_put(&mut t64, y64)?;
    }
t64 });
    let z69 = V::set({ let mut t70 = rt::Set::default();
    for x71 in rt::iter(&{ let o72 = rt::get(&{ let o74 = v_here.clone(); if rt::truthy(&o74) { o74 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* words */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 13).clone() } })? {
    let v_word = x71;
    let y70 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t70, y70)?;
    }
t70 });
    rt::ior(&mut v_mine, &z69)?;
    if (!rt::truthy(&v_recent) || !rt::truthy(&v_mine)) {
        return Ok(v_recent.clone());
    }
    if (rt::meets(&v_mine, &rt::b(B::set, &[crate::memory::topics::keywords(&[rt::index(&rt::index(&v_recent, &V::Int(0))?, &V::Int(1))?])?], &[])?)? || rt::meets(&v_mine, &rt::b(B::set, &[crate::memory::topics::keywords(&[rt::index(&rt::index(&v_recent, &V::Int(0))?, &V::Int(2))?])?], &[])?)?) {
        return Ok(v_recent.clone());
    }
    v_about_it = V::list({ let mut l75: Vec<V> = Vec::new();
    for x76 in rt::iter(&v_recent)? {
    let v_item = x76;
    if !rt::meets(&v_mine, &rt::b(B::set, &[crate::memory::topics::keywords(&[rt::index(&v_item, &V::Int(1))?])?], &[])?)? { continue; }
    l75.push(v_item.clone());
    }
l75 });
    return Ok({ let o77 = v_about_it.clone(); if rt::truthy(&o77) { o77 } else { v_recent.clone() } });
}
static SIG__the_answer_about_what_we_are_on: rt::Sig = rt::Sig { name: "_the_answer_about_what_we_are_on", params: &["memory", "recent"], positional: 2, vararg: false, kwarg: false };

/// Nothing has answered since that answer: only acknowledgements of the person's own line.
///
/// "my back hurts" -> the answer, "ive tried stretching" -> "Got it - you've tried stretching",
/// "what else can i do": the answer is still the last thing said about it, so a follow-up that
/// names nothing of its own is about that answer. A real answer in between (cooking, money)
/// means the chat has moved and the older paragraph is not what the line leans on.
pub fn _nothing_but_acknowledgements(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_back = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = V::list({ let mut l78: Vec<V> = Vec::new();
    for x79 in rt::iter(&{ let o80 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o80) { o80 } else { V::list(vec![]) } })? {
    let v_t = x79;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l78.push(v_t.clone());
    }
l78 });
    if (rt::le(&v_back, &V::Int(1))? || rt::gt(&v_back, &V::int(rt::len(&v_turns)?))?) {
        return Ok(V::Bool(true));
    }
    'l82: for x81 in rt::iter(&rt::slice(&v_turns, &rt::add(&rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?, &V::Int(1))?, &V::None, &V::None)?)? {
        v_turn = x81;
        if rt::eq_str(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, "answers") {
            return Ok(V::Bool(false));
        }
        v_line = rt::str(&{ let o83 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(6))? && !rt::truthy(&rt::method(&rt::g(n::G_ATTEMPT), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__nothing_but_acknowledgements: rt::Sig = rt::Sig { name: "_nothing_but_acknowledgements", params: &["back", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer belongs to what the chat is still on, not to a subject that has moved.
pub fn _about_the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_broken = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = V::list({ let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&{ let o86 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o86) { o86 } else { V::list(vec![]) } })? {
    let v_t = x85;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l84.push(v_t.clone());
    }
l84 });
    if (rt::truthy(&v_turns) && rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[rt::str(&{ let o87 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_subject = V::list({ let mut l88: Vec<V> = Vec::new();
    for x89 in rt::iter(&crate::memory::topics::words(&[{ let o90 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o90) { o90 } else { rt::k(K + 0 /*  */).clone() } }])?)? {
    let v_w = x89;
    if !!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? { continue; }
    l88.push(v_w.clone());
    }
l88 });
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    v_theirs = V::set({ let mut t91 = rt::Set::default();
    for x92 in rt::iter(&crate::memory::topics::words(&[v_asked.clone()])?)? {
    let v_w = x92;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    let y91 = v_w.clone();
    rt::set_put(&mut t91, y91)?;
    }
t91 });
    v_mine = V::set({ let mut t93 = rt::Set::default();
    for x94 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
    let v_w = x94;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    let y93 = v_w.clone();
    rt::set_put(&mut t93, y93)?;
    }
t93 });
    v_mine = rt::bit_or(&v_mine, &V::set({ let mut t95 = rt::Set::default();
    for x96 in rt::iter(&self::_the_keys_of(&[v_said.clone(), v_memory.clone()])?)? {
    let v_w = x96;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
    let y95 = v_w.clone();
    rt::set_put(&mut t95, y95)?;
    }
t95 }))?;
    if (rt::truthy(&v_theirs) && !rt::meets(&v_mine, &v_theirs)?) {
        return Ok(V::Bool(false));
    }
    v_broken = rt::bit_or(&rt::b(B::set, &[crate::memory::topics::words(&[v_asked.clone()])?], &[])?, &rt::b(B::set, &[crate::memory::topics::words(&[v_said.clone()])?], &[])?)?;
    if rt::meets(&v_broken, &rt::b(B::set, &[v_subject.clone()], &[])?)? {
        return Ok(V::Bool(true));
    }
    v_mine = V::set({ let mut t97 = rt::Set::default();
    for x98 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
    let v_w = x98;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    let y97 = v_w.clone();
    rt::set_put(&mut t97, y97)?;
    }
t97 });
    'l101: for x99 in rt::iter(&rt::slice(&{ let o100 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o100) { o100 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x99;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l101;
        }
        v_line = rt::str(&{ let o102 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o102) { o102 } else { rt::k(K + 0 /*  */).clone() } });
        if !rt::truthy(&rt::method(&rt::g(n::G_ATTEMPT), "search", &[v_line.clone()], &[])?) {
            continue 'l101;
        }
        if rt::ge(&V::int(rt::len(&rt::bit_and(&v_mine, &V::set({ let mut t103 = rt::Set::default();
        for x104 in rt::iter(&crate::memory::topics::words(&[v_line.clone()])?)? {
        let v_w = x104;
        if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
        let y103 = v_w.clone();
        rt::set_put(&mut t103, y103)?;
        }
t103 }))?)?), &V::Int(2))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_the_same_thing: rt::Sig = rt::Sig { name: "_about_the_same_thing", params: &["asked", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the thing the chat is on now is still the thing this older answer was about.
///
/// `_about_the_same_thing` asks an older answer whether it is about the line it answered, and a
/// knowledge answer is about its own question by construction, so that reading cannot see a
/// subject that came in between. "ive started running three times a week" / "i want to lose a
/// stone" / "how long will it take" was answered "20 to 30 minutes" - the length of the runs,
/// from the answer two turns back - because the only thing the reader compared was the running
/// question with the running answer. The line the chat is on says which thing the person is
/// asking about now, so a figure said about something else is not handed back.
pub fn _the_chat_is_still_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_before = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_topic = V::Undef;
    let mut v_now = V::Undef;
    let mut v_then = V::Undef;
    v_topic = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* topic */))? } else { V::None };
    v_now = V::set({ let mut t105 = rt::Set::default();
    for x106 in rt::iter(&crate::memory::topics::words(&[rt::str(&{ let o107 = rt::get(&{ let o109 = v_topic.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* text */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
    let v_w = x106;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    let y105 = v_w.clone();
    rt::set_put(&mut t105, y105)?;
    }
t105 });
    if !rt::truthy(&v_now) {
        return Ok(V::Bool(true));
    }
    v_then = V::set({ let mut t110 = rt::Set::default();
    for x111 in rt::iter(&crate::memory::topics::words(&[v_said_before.clone()])?)? {
    let v_w = x111;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    let y110 = v_w.clone();
    rt::set_put(&mut t110, y110)?;
    }
t110 });
    return Ok(V::Bool(rt::meets(&v_then, &v_now)?));
}
static SIG__the_chat_is_still_on: rt::Sig = rt::Sig { name: "_the_chat_is_still_on", params: &["said_before", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer the way a friend repeats it: its first sentence, or two when the first is only
/// a lead-in, and never more than MOST characters.
pub fn _short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_short = V::Undef;
    v_parts = V::list({ let mut l112: Vec<V> = Vec::new();
    for x113 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&v_said)?], &[])?)? {
    let v_p = x113;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l112.push(rt::strip(&v_p)?);
    }
l112 });
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_short = rt::index(&v_parts, &V::Int(0))?;
    if (rt::lt(&V::int(rt::len(&v_short)?), &rt::g(n::G_LEAD_IN))? && rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))?) {
        v_short = rt::add(&rt::add(&v_short, rt::k(K + 16 /*   */))?, &rt::index(&v_parts, &V::Int(1))?)?;
    }
    if rt::gt(&V::int(rt::len(&v_short)?), &rt::g(n::G_MOST))? {
        v_short = rt::add(&rt::method(&rt::index(&rt::method(&rt::slice(&v_short, &V::None, &rt::g(n::G_MOST), &V::None)?, "rsplit", &[rt::k(K + 16 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 17 /* ,;: */).clone()], &[])?, rt::k(K + 18 /* ... */))?;
    }
    return Ok(v_short.clone());
}
static SIG__short: rt::Sig = rt::Sig { name: "_short", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True for a sentence that says how something is, so holds no step of its own.
pub fn _explains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_head = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o114 = v_sentence.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__SUBJECT_OPEN), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_head = rt::index(&rt::b(B::re_split, &[rt::k(K + 19 /* :|,|;| - | \\u2014  */).clone(), v_text.clone(), V::Int(1)], &[])?, &V::Int(0))?;
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G__EXPLANATION_WORDS))?));
}
static SIG__explains: rt::Sig = rt::Sig { name: "_explains", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// Whether the sentence that explains a fault ends on the step ("..., so clear the vents").
///
/// `_explains` caps a description at its first clause and treats the rest of the sentence as more
/// description. A sentence that closes on "so <verb>" is different: everything after the "so" is
/// what to do, and skipping it lost the step of answers like "It is cooling itself because it is
/// hot, so clear the vents with a can of air".
pub fn _a_step_comes_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::str(&{ let o115 = v_part.clone(); if rt::truthy(&o115) { o115 } else { rt::k(K + 0 /*  */).clone() } });
    'l117: for x116 in rt::iter(&rt::method(&rt::g(n::G__SO_THE_STEP_FOLLOWS), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x116;
        if rt::truthy(&self::_opens_an_instruction(&[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_step_comes_after: rt::Sig = rt::Sig { name: "_a_step_comes_after", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Whether a piece of an answer opens on a verb an instruction can open on.
pub fn _opens_an_instruction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_words = rt::split(&rt::method(&v_text, "strip", &[rt::k(K + 20 /*  ,.:; */).clone()], &[])?)?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?)?)));
}
static SIG__opens_an_instruction: rt::Sig = rt::Sig { name: "_opens_an_instruction", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The instruction a sentence opens with, in the answer's own words, or None.
///
/// Only the start of the sentence counts: an instruction opens on its verb, and a word further
/// in is the thing it is about: "Stop the cycle, unplug it and turn the water off" opens on the
/// instruction, and "Water at the front is usually the door seal" is about water, though `water`
/// is also a verb in the list. A sentence that opens on a fact and then says what to do ("A
/// dripping tap is nearly always a worn washer: turn the water off at the valve") hands back what
/// follows its colon, and the whole of it, because the steps are the answer.
///
/// A sentence that leads with the plan ("Start with run-walk: one minute of easy jogging") hands
/// back what follows its colon too: the lead is the verb, and reading the lead as the move would
/// hand back "start with run-walk" and say start twice.
pub fn _opening_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_found = V::Undef;
    let mut v_leads_with_the_plan = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_explaining = V::Undef;
    let mut v_index = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_shorter = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_lead = rt::index(&rt::b(B::re_split, &[rt::k(K + 22 /* \\s+[-\\u2014]\\s+ */).clone(), rt::strip(&rt::str(&v_part))?], &[])?, &V::Int(0))?;
    if (rt::truthy(&rt::strip(&v_lead)?) && !rt::eq(&rt::strip(&v_lead)?, &rt::strip(&rt::str(&v_part))?) && rt::le(&V::int(rt::len(&rt::split(&v_lead)?)?), &V::Int(12))?) {
        v_found = self::_opening_move(&[v_lead.clone()])?;
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
    }
    v_leads_with_the_plan = V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 23 /* (?:start|begin) with\\b */).clone(), rt::strip(&v_part)?, V::Int(2)], &[])?));
    v_pieces = rt::add(&V::list(vec![v_part.clone()]), &rt::method(&v_part, "split", &[rt::k(K + 24 /* : */).clone()], &[])?)?;
    v_explaining = self::_explains(&[v_part.clone()])?;
    'l119: for x118 in rt::iter(&rt::b(B::enumerate, &[v_pieces.clone()], &[])?)? {
        let w120 = x118;
        let u120 = rt::unpack(&w120, 2)?;
        v_index = u120[0].clone();
        v_piece = u120[1].clone();
        if (rt::truthy(&v_index) && rt::truthy(&v_explaining)) {
            continue 'l119;
        }
        v_head = rt::method(&rt::g(n::G__SO_COMES_THE_STEP), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&v_piece, "strip", &[rt::k(K + 20 /*  ,.:; */).clone()], &[])?], &[])?;
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_head.clone()], &[])?) {
            continue 'l119;
        }
        v_words = rt::split(&v_head)?;
        if !{ let c121_0 = V::Int(3); let c121_1 = V::int(rt::len(&v_words)?); rt::le(&c121_0, &c121_1)? && { let c121_2 = V::Int(40); rt::le(&c121_1, &c121_2)? } } {
            continue 'l119;
        }
        v_first = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        if (!rt::eq(&v_first, &rt::lower(&rt::index(&v_words, &V::Int(0))?)?) && !rt::truthy(&self::_opens_an_instruction(&[rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?])?) && !rt::truthy(&rt::method(&rt::g(n::G__NEGATES), "match", &[rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?], &[])?)) {
            continue 'l119;
        }
        if !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_first)? {
            if !(rt::truthy(&v_leads_with_the_plan) && rt::gt(&v_index, &V::Int(1))?) {
                continue 'l119;
            }
        } else {
            if rt::contains(&rt::g(n::G__AFTER_A_NOUN), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(1))?)?, "strip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?)? {
                continue 'l119;
            } else {
                if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 23 /* (?:start|begin) with\\b */).clone(), v_head.clone(), V::Int(2)], &[])?) && rt::contains(&v_part, rt::k(K + 24 /* : */))?) {
                    continue 'l119;
                } else {
                    if (rt::truthy(&rt::method(&rt::g(n::G__WEIGHS_ONE_AGAINST), "search", &[v_head.clone()], &[])?) && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_pieces)?))? && rt::truthy(&self::_opens_an_instruction(&[rt::index(&v_pieces, &rt::add(&v_index, &V::Int(1))?)?])?)) {
                        continue 'l119;
                    }
                }
            }
        }
        v_head = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 25 /* \\s+rather than\\b */).clone(), v_head.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 26 /*  ,;:- */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_head.clone()], &[])?)) {
            continue 'l119;
        }
        if (!rt::contains(&v_head, rt::k(K + 24 /* : */))? && rt::contains(&v_head, rt::k(K + 27 /* , then  */))?) {
            v_shorter = rt::method(&rt::index(&rt::method(&v_head, "split", &[rt::k(K + 27 /* , then  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 26 /*  ,;:- */).clone()], &[])?;
            if ({ let c122_0 = V::Int(3); let c122_1 = V::int(rt::len(&rt::split(&v_shorter)?)?); rt::le(&c122_0, &c122_1)? && { let c122_2 = V::Int(8); rt::le(&c122_1, &c122_2)? } } && rt::truthy(&self::_opens_an_instruction(&[v_shorter.clone()])?) && !rt::contains(&rt::g(n::G__HANGS), &rt::lower(&rt::index(&rt::split(&v_shorter)?, &V::Int(-1))?)?)?) {
                v_head = v_shorter.clone();
            }
        }
        return Ok(rt::add(&rt::lower(&rt::index(&v_head, &V::Int(0))?)?, &rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(V::None);
}
static SIG__opening_move: rt::Sig = rt::Sig { name: "_opening_move", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Whether the sentence asks rather than tells.
///
/// The bot's own question is not a step: a wish to write a book is answered with "tell me what
/// you last enjoyed and I'll narrow it down", and handing that back as "Start with this: Tell me
/// what you last enjoyed" is the bot asking the person its own question as if it were advice.
/// A step never opens on an interrogative, and "do the theory test early" starts on a verb, so
/// verbs are not in the list.
pub fn _a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o123 = v_said.clone(); if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_QUESTIONS_THAT_ARE_NOT_STEPS), "match", &[v_text.clone()], &[])?)));
}
static SIG__a_question: rt::Sig = rt::Sig { name: "_a_question", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The move in the answer, when it is a move and not the answer with a lead on it.
///
/// A move is one thing to do: "Stop the cycle and turn the water off". `_a_move_in` reads the
/// answer for the sentence that says what to do, and on an answer whose opening sentence says
/// what to do and how, all season and at what pace, it hands back thirty-five words of it. Said
/// under a lead ("That's the one: start where you can already run 5km comfortably and build up
/// over about sixteen weeks: three runs a week (one long, two short and easy)...") that is the
/// answer again with two words in front of it, and the ask that gets it is the one the answer
/// already answered. Past a step's length there is no one thing to do, so this reader stands
/// down and the answer comes back as the repeat it is.
pub fn _a_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_questions_are_steps = a[1].clone();
    let mut v_move = V::Undef;
    v_move = self::_a_move_in(&[v_said.clone(), v_questions_are_steps.clone()])?;
    if (rt::truthy(&v_move) && rt::gt(&V::int(rt::len(&rt::split(&v_move)?)?), &rt::g(n::G_STEP_WITH_ITS_METHOD))?) {
        return Ok(V::None);
    }
    return Ok(v_move.clone());
}
static SIG__a_move: rt::Sig = rt::Sig { name: "_a_move", params: &["said", "questions_are_steps"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the answer that tells them what to do, or None.
///
/// `questions_are_steps` is for the reader that hands back what still stands of an answer the
/// person has just ruled part of out (`bot/memory/obstacle.py`): the bot's own question is part
/// of what stands ("Then skip black pepper - the rest of it stands: tell me what is in the fridge
/// and I will pick properly"), where as the first thing to do it is the bot asking itself.
///
/// A knowledge answer either opens with what to do ("Stop the cycle, unplug it and turn the
/// water off") or opens with what is true and ends with what to do ("Most bad posture is the
/// chair and the sitting still: set the screen so the top of it is at eye level"). The opening
/// sentence wins when it is an instruction: it is the first step, and the step is what was asked
/// for. Only when the answer opens on a fact is the last instruction the move.
pub fn _a_move_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_questions_are_steps = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_part = V::Undef;
    let mut v_named = V::Undef;
    let mut v_move = V::Undef;
    let mut v_head = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_conditional = V::Undef;
    let mut v_in_a_bracket = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_opened_inside = V::Undef;
    let mut v_a_conclusion = V::Undef;
    let mut v_words = V::Undef;
    v_parts = V::list({ let mut l124: Vec<V> = Vec::new();
    for x125 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x125;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l124.push(rt::strip(&v_p)?);
    }
l124 });
    if rt::truthy(&v_parts) {
        v_opening = self::_opening_move(&[rt::index(&v_parts, &V::Int(0))?])?;
        if (rt::truthy(&v_opening) && (rt::truthy(&v_questions_are_steps) || !rt::truthy(&self::_a_question(&[v_opening.clone()])?))) {
            return Ok(v_opening.clone());
        }
    }
    'l127: for x126 in rt::iter(&rt::b(B::reversed, &[v_parts.clone()], &[])?)? {
        v_part = x126;
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
            continue 'l127;
        }
        v_named = rt::method(&rt::g(n::G_FIRST_THING), "match", &[v_part.clone()], &[])?;
        if rt::truthy(&v_named) {
            v_move = rt::method(&rt::method(&v_named, "group", &[rt::k(K + 28 /* move */).clone()], &[])?, "strip", &[rt::k(K + 29 /*  ,;: */).clone()], &[])?;
            if ({ let c128_0 = V::Int(2); let c128_1 = V::int(rt::len(&rt::split(&v_move)?)?); rt::le(&c128_0, &c128_1)? && { let c128_2 = V::Int(20); rt::le(&c128_1, &c128_2)? } } && !rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_move.clone()], &[])?) && (rt::truthy(&v_questions_are_steps) || !rt::truthy(&self::_a_question(&[v_move.clone()])?))) {
                return Ok(rt::add(&rt::lower(&rt::index(&v_move, &V::Int(0))?)?, &rt::slice(&v_move, &V::Int(1), &V::None, &V::None)?)?);
            }
        }
        v_head = self::_opening_move(&[v_part.clone()])?;
        if (rt::truthy(&v_head) && !rt::truthy(&rt::method(&rt::g(n::G_CONDITION_CLAUSE), "match", &[v_head.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MOVE), "match", &[v_head.clone()], &[])?) && (rt::truthy(&v_questions_are_steps) || !rt::truthy(&self::_a_question(&[v_head.clone()])?))) {
            return Ok(v_head.clone());
        }
        if (rt::truthy(&self::_explains(&[v_part.clone()])?) && !rt::truthy(&self::_a_step_comes_after(&[v_part.clone()])?)) {
            continue 'l127;
        }
        'l130: for x129 in rt::iter(&rt::add(&V::list(vec![v_part.clone()]), &rt::method(&v_part, "split", &[rt::k(K + 24 /* : */).clone()], &[])?)?)? {
            v_piece = x129;
            let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
            v_clauses = rt::b(B::re_split, &[rt::k(K + 30 /* (?<!\\d),(?!\\d)| - |;| \\u2014 |\\.  */).clone(), v_piece.clone()], &[])?;
            v_conditional = V::Bool(false);
            v_in_a_bracket = V::Int(0);
            let mut else132 = true;
            'l132: for x131 in rt::iter(&v_clauses)? {
                v_clause = x131;
                v_head = rt::method(&v_clause, "strip", &[rt::k(K + 31 /*  .:; */).clone()], &[])?;
                if !rt::truthy(&v_head) {
                    continue 'l132;
                }
                v_opened_inside = V::Bool(rt::gt(&v_in_a_bracket, &V::Int(0))?);
                v_in_a_bracket = rt::b(B::max, &[V::Int(0), rt::sub(&rt::add(&v_in_a_bracket, &rt::method(&v_head, "count", &[rt::k(K + 32 /* ( */).clone()], &[])?)?, &rt::method(&v_head, "count", &[rt::k(K + 33 /* ) */).clone()], &[])?)?], &[])?;
                if rt::truthy(&v_opened_inside) {
                    continue 'l132;
                }
                v_a_conclusion = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SO_COMES_THE_STEP), "match", &[v_head.clone()], &[])?));
                v_head = rt::method(&rt::g(n::G__SO_COMES_THE_STEP), "sub", &[rt::k(K + 0 /*  */).clone(), v_head.clone()], &[])?;
                if !rt::truthy(&v_head) {
                    continue 'l132;
                }
                if !rt::eq(&rt::method(&v_head, "count", &[rt::k(K + 32 /* ( */).clone()], &[])?, &rt::method(&v_head, "count", &[rt::k(K + 33 /* ) */).clone()], &[])?) {
                    continue 'l132;
                }
                if (rt::truthy(&v_a_conclusion) && rt::truthy(&rt::method(&rt::g(n::G__SO_DOES_NOT_ASK_SOMETHING_OF_THEM), "match", &[v_head.clone()], &[])?)) {
                    continue 'l132;
                }
                if rt::truthy(&rt::method(&rt::g(n::G_CONDITION_CLAUSE), "match", &[v_head.clone()], &[])?) {
                    v_conditional = V::Bool(true);
                    continue 'l132;
                }
                if rt::truthy(&v_conditional) {
                    continue 'l132;
                }
                if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_head.clone()], &[])?) {
                    continue 'l132;
                }
                if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MOVE), "match", &[v_head.clone()], &[])?) {
                    continue 'l132;
                }
                v_words = rt::split(&v_head)?;
                if !{ let c133_0 = V::Int(2); let c133_1 = V::int(rt::len(&v_words)?); rt::le(&c133_0, &c133_1)? && { let c133_2 = if rt::truthy(&v_a_conclusion) { rt::g(n::G_STEP_WITH_ITS_METHOD) } else { V::Int(14) }; rt::le(&c133_1, &c133_2)? } } {
                    continue 'l132;
                }
                if !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
                    continue 'l132;
                }
                if (!rt::truthy(&v_questions_are_steps) && rt::truthy(&self::_a_question(&[v_head.clone()])?)) {
                    continue 'l132;
                }
                else132 = false;
                break 'l132;
            }
            if else132 {
                continue 'l130;
            }
            if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 23 /* (?:start|begin) with\\b */).clone(), v_head.clone(), V::Int(2)], &[])?) && rt::contains(&v_part, rt::k(K + 24 /* : */))?) {
                continue 'l130;
            }
            return Ok(rt::add(&rt::lower(&rt::index(&v_head, &V::Int(0))?)?, &rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__a_move_in: rt::Sig = rt::Sig { name: "_a_move_in", params: &["said", "questions_are_steps"], positional: 2, vararg: false, kwarg: false };

/// The answer's step that comes wrapped in its own condition, kept whole, or None.
///
/// An answer often puts the step behind the moment to do it: "When you're ready, ask for one
/// line of feedback", "Once it has cooled, press it flat". `_a_move` reads that condition and
/// stops, because a step for later is not the step to do first - which is right for "what
/// should i do first" and wrong for the person who says they do not know what to do at all:
/// there, the conditional step is the one thing the answer has to give them, and repeating the
/// answer's opening sentence ("That's disappointing, especially after an interview") says
/// nothing they can do. The condition is kept, so the step is not handed over as if it were
/// for now.
pub fn _a_conditional_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    let mut v_match = V::Undef;
    let mut v_step = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    v_parts = V::list({ let mut l134: Vec<V> = Vec::new();
    for x135 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x135;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l134.push(rt::strip(&v_p)?);
    }
l134 });
    'l137: for x136 in rt::iter(&v_parts)? {
        v_part = x136;
        if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MOVE), "match", &[v_part.clone()], &[])?)) {
            continue 'l137;
        }
        v_match = rt::method(&rt::g(n::G_CONDITION_CLAUSE), "match", &[v_part.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l137;
        }
        v_step = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 34 /* \\s+[-\\u2014]\\s+|\\s+\\( */).clone(), rt::strip(&v_part)?], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        v_after = rt::method(&v_step, "split", &[rt::k(K + 1 /* , */).clone(), V::Int(1)], &[])?;
        v_rest = rt::method(&if rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? { rt::index(&v_after, &V::Int(1))? } else { rt::slice(&v_step, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)? }, "strip", &[rt::k(K + 35 /*  , */).clone()], &[])?;
        if !{ let c138_0 = V::Int(3); let c138_1 = V::int(rt::len(&rt::split(&v_rest)?)?); rt::le(&c138_0, &c138_1)? && { let c138_2 = V::Int(14); rt::le(&c138_1, &c138_2)? } } {
            continue 'l137;
        }
        if !rt::truthy(&self::_opens_an_instruction(&[v_rest.clone()])?) {
            continue 'l137;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_JUDGEMENT), "match", &[v_step.clone()], &[])?) {
            continue 'l137;
        }
        if !{ let c139_0 = V::Int(4); let c139_1 = V::int(rt::len(&rt::split(&v_step)?)?); rt::le(&c139_0, &c139_1)? && { let c139_2 = V::Int(24); rt::le(&c139_1, &c139_2)? } } {
            continue 'l137;
        }
        if rt::truthy(&self::_explains(&[v_step.clone()])?) {
            continue 'l137;
        }
        return Ok(rt::add(&rt::lower(&rt::index(&v_step, &V::Int(0))?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(V::None);
}
static SIG__a_conditional_move: rt::Sig = rt::Sig { name: "_a_conditional_move", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for the next part of the answer in hand, and says nothing else.
///
/// "what else", "anything else", "and after that" - four words at most, because a line that says
/// what it is about ("what else can i do about my nails") has a subject of its own for the
/// entries to match. `names_nothing` reads "anything else" as naming something, so this ask needs
/// a reading of its own.
pub fn asks_for_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::gt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o140 = v_text.clone(); if rt::truthy(&o140) { o140 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NEXT_ASK), "search", &[rt::str(&{ let o141 = v_text.clone(); if rt::truthy(&o141) { o141 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_for_more: rt::Sig = rt::Sig { name: "asks_for_more", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this bot line was handed back out of an earlier answer rather than being one.
///
/// A step is a clause of the answer it came from, so a turn that holds one is not the answer: what
/// to do with "what else" after it is the answer behind it, which `_handed_back` kept. Read off
/// what was handed back rather than off a list of lead-ins, so a frame added later is one of these
/// too.
pub fn a_hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    v_wanted = rt::slice(&rt::lower(&rt::strip(&rt::str(&{ let o142 = v_said.clone(); if rt::truthy(&o142) { o142 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &V::None, &V::Int(60), &V::None)?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r143 = false;
    'g143: for x144 in rt::iter(&{ let o145 = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?; if rt::truthy(&o145) { o145 } else { V::list(vec![]) } })? {
    let v_line = x144;
    if rt::contains(&rt::lower(&rt::str(&{ let o146 = v_line.clone(); if rt::truthy(&o146) { o146 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_wanted)? { r143 = true; break 'g143; }
    }
r143 }));
}
static SIG_a_hand_back: rt::Sig = rt::Sig { name: "a_hand_back", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's last turn was a short form handed back out of an earlier answer.
pub fn _handed_back_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l147: Vec<V> = Vec::new();
    for x148 in rt::iter(&{ let o149 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o149) { o149 } else { V::list(vec![]) } })? {
    let v_t = x148;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l147.push(v_t.clone());
    }
l147 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(self::a_hand_back(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?, v_memory.clone()])?);
}
static SIG__handed_back_last: rt::Sig = rt::Sig { name: "_handed_back_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The next part of the answer in hand and whether it says what to do, else ("", False).
///
/// The answer is walked in order, so "what else" after a step gets the part after the step rather
/// than the step again or the whole paragraph. A red flag is not a next step ("Get it looked at
/// if it gives way" is what to do in an emergency, not the next thing to try) and neither is a
/// sentence that asks the person for something, so both are skipped. A sentence that tells them
/// to do something wins over one that only explains, because "what else" asks for the next move -
/// but an answer of nothing but explanation still has more in it, so the first part is the
/// fallback and the caller says which of the two it got.
pub fn _another_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_spare = V::Undef;
    let mut v_part = V::Undef;
    let mut v_head = V::Undef;
    let mut v_under = V::Undef;
    let mut v_clause = V::Undef;
    v_spare = rt::k(K + 0 /*  */).clone();
    'l153: for x150 in { let mut l151: Vec<V> = Vec::new();
    for x152 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x152;
    l151.push(rt::strip(&v_p)?);
    }
l151 }.into_iter() {
        v_part = x150;
        v_part = rt::method(&v_part, "rstrip", &[rt::k(K + 38 /*  . */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(4))? || rt::gt(&V::int(rt::len(&v_part)?), &rt::g(n::G_MOST))?) {
            continue 'l153;
        }
        if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
            continue 'l153;
        }
        if rt::truthy(&self::_already_repeated(&[v_part.clone(), v_memory.clone()])?) {
            continue 'l153;
        }
        v_part = rt::b(B::re_sub, &[rt::k(K + 39 /* ^(?:and\\s+|but\\s+|so\\s+|then\\s+|after\\s+that,?\\s+|next,?\\s+) */).clone(), rt::k(K + 0 /*  */).clone(), v_part.clone()], &[("flags", V::Int(2))])?;
        v_part = rt::b(B::re_sub, &[rt::k(K + 40 /* ^then\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_part.clone()], &[("flags", V::Int(2))])?;
        if rt::gt(&V::int(rt::len(&v_part)?), &V::Int(110))? {
            v_head = rt::method(&rt::index(&rt::method(&v_part, "split", &[rt::k(K + 41 /* :  */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 42 /*  ,; */).clone()], &[])?;
            if rt::ge(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(4))? {
                v_under = V::list({ let mut l154: Vec<V> = Vec::new();
                for x155 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 43 /* ,\\s+ */).clone(), rt::index(&rt::method(&v_part, "split", &[rt::k(K + 41 /* :  */).clone(), V::Int(1)], &[])?, &V::Int(1))?], &[])?)? {
                let v_one = x155;
                l154.push(rt::method(&v_one, "strip", &[rt::k(K + 29 /*  ,;: */).clone()], &[])?);
                }
l154 });
                v_under = V::list({ let mut l156: Vec<V> = Vec::new();
                for x157 in rt::iter(&v_under)? {
                let v_one = x157;
                if !rt::truthy(&v_one) { continue; }
                l156.push(v_one.clone());
                }
l156 });
                if (rt::truthy(&v_under) && rt::truthy(&self::_already_repeated(&[rt::index(&v_under, &V::Int(0))?, v_memory.clone()])?)) {
                    'l159: for x158 in rt::iter(&rt::slice(&v_under, &V::Int(1), &V::None, &V::None)?)? {
                        v_clause = x158;
                        if (rt::truthy(&self::_says_what_to_do(&[v_clause.clone()])?) && !rt::truthy(&self::_already_repeated(&[v_clause.clone(), v_memory.clone()])?)) {
                            return Ok(V::tuple(vec![v_clause.clone(), V::Bool(true)]));
                        }
                    }
                    continue 'l153;
                }
                v_part = v_head.clone();
                if rt::truthy(&self::_already_repeated(&[v_part.clone(), v_memory.clone()])?) {
                    continue 'l153;
                }
            }
        }
        if rt::truthy(&self::_says_what_to_do(&[v_part.clone()])?) {
            return Ok(V::tuple(vec![v_part.clone(), V::Bool(true)]));
        }
        if !rt::truthy(&v_spare) {
            v_spare = v_part.clone();
        }
    }
    if (rt::truthy(&v_spare) && !rt::truthy(&self::_said_in_a_turn(&[v_spare.clone(), v_memory.clone()])?)) {
        return Ok(V::tuple(vec![v_spare.clone(), V::Bool(false)]));
    }
    return Ok(rt::k(K + 44).clone());
}
static SIG__another_part: rt::Sig = rt::Sig { name: "_another_part", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether these words are already in a reply the bot gave, whichever turn it was.
pub fn _said_in_a_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = rt::lower(&rt::slice(&rt::strip(&rt::str(&{ let o160 = v_short.clone(); if rt::truthy(&o160) { o160 } else { rt::k(K + 0 /*  */).clone() } }))?, &V::None, &V::Int(60), &V::None)?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l163: for x161 in rt::iter(&{ let o162 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o162) { o162 } else { V::list(vec![]) } })? {
        v_turn = x161;
        if (rt::isa(&v_turn, &[B::dict]) && rt::contains(&rt::lower(&rt::str(&{ let o164 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o164) { o164 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_in_a_turn: rt::Sig = rt::Sig { name: "_said_in_a_turn", params: &["short", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the sentence tells them to do something rather than saying how things are.
pub fn _says_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_orders = V::Undef;
    let mut v_at = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_words = V::list({ let mut l165: Vec<V> = Vec::new();
    for x166 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_part))?)?)? {
    let v_w = x166;
    l165.push(rt::method(&v_w, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?);
    }
l165 });
    v_orders = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* \\bdo not\\b|\\bdon'?t\\b */).clone(), rt::str(&v_part), V::Int(2)], &[])?));
    v_at = 'n167: {     for x168 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u169 = rt::unpack(&x168, 2)?;
    let v_index = u169[0].clone();
    let v_word = u169[1].clone();
    if !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_word)? { continue; }
    break 'n167 v_index.clone();
    }
V::None };
    if rt::is_none(&v_at) {
        return Ok(v_orders.clone());
    }
    if { let mut r170 = false;
    'g170: for x171 in rt::iter(&rt::slice(&v_words, &V::None, &v_at, &V::None)?)? {
    let v_word = x171;
    if rt::contains(rt::k(K + 46), &v_word)? { r170 = true; break 'g170; }
    }
r170 } {
        return Ok(v_orders.clone());
    }
    return Ok(V::Bool(true));
}
static SIG__says_what_to_do: rt::Sig = rt::Sig { name: "_says_what_to_do", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True when the chat has already read this wording.
///
/// Checked the way a friend would: the opening of the line, whitespace flattened, against the
/// bot's own turns. A short form is a cut of an answer rather than a copy of one, so the opening
/// is what has to be found, not the whole line.
pub fn _said_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_opening = V::Undef;
    let mut v_turn = V::Undef;
    v_opening = rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&rt::split(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o172 = v_said.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 18 /* ... */).clone(), rt::k(K + 16 /*   */).clone()], &[])?)?], &[])?)?, &V::None, &V::Int(10), &V::None)?], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    'l175: for x173 in rt::iter(&{ let o174 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o174) { o174 } else { V::list(vec![]) } })? {
        v_turn = x173;
        if (rt::isa(&v_turn, &[B::dict]) && rt::contains(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o176 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o176) { o176 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_opening)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_in_the_chat: rt::Sig = rt::Sig { name: "_said_in_the_chat", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line, with its claim to have said this before taken off when the claim does not hold.
pub fn _claims_what_it_never_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_head = V::Undef;
    let mut v_rest = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o177 = v_reply.clone(); if rt::truthy(&o177) { o177 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_low = rt::lower(&v_line)?;
    'l179: for x178 in rt::iter(&rt::g(n::G_CLAIMS_IT_WAS_SAID))? {
        v_head = x178;
        if !rt::truthy(&rt::method(&v_low, "startswith", &[v_head.clone()], &[])?) {
            continue 'l179;
        }
        v_rest = rt::strip(&rt::method(&rt::slice(&v_line, &V::int(rt::len(&v_head)?), &V::None, &V::None)?, "lstrip", &[rt::k(K + 47 /*  :-,— */).clone()], &[])?)?;
        if (rt::truthy(&v_rest) && !rt::truthy(&self::_said_in_the_chat(&[v_rest.clone(), v_memory.clone()])?)) {
            return Ok(rt::add(&rt::method(&rt::slice(&v_rest, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)?);
        }
        return Ok(v_line.clone());
    }
    return Ok(v_line.clone());
}
static SIG__claims_what_it_never_said: rt::Sig = rt::Sig { name: "_claims_what_it_never_said", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep the line handed back, so the next bare ask sees it as already said.
///
/// A short form of an answer is not a copy of it (a move is one clause of it), so counting the
/// earlier answers alone would let the same clause come back a third time: the turn that handed
/// it back has to count as having said it.
pub fn _handed_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_kept = V::Undef;
    v_reply = self::_claims_what_it_never_said(&[v_reply.clone(), v_memory.clone()])?;
    v_kept = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?;
    if !rt::isa(&v_kept, &[B::list]) {
        let q180 = V::list(vec![]);
        v_kept = q180.clone();
        let w181 = q180.clone();
        rt::set_index(&v_memory, rt::k(K + 37 /* repeated */), w181)?;
    }
    let _ = rt::method(&v_kept, "append", &[v_reply.clone()], &[])?;
    rt::set_slice(&v_kept, &V::None, &V::Int(-8), &V::tuple(vec![]))?;
    return Ok(v_reply.clone());
}
static SIG__handed_back: rt::Sig = rt::Sig { name: "_handed_back", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// Every lead-in this module can put in front of a line, as the text it opens on.
///
/// Read off the templates rather than listed again, so a pool added later - here or below this
/// point in the file - is framed like the rest, and a frame can never be stacked on a frame the
/// test does not know about. Found on first use, when the whole module has been read.
pub fn _frame_heads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_heads = V::Undef;
    let mut v_value = V::Undef;
    let mut v_item = V::Undef;
    let mut v_head = V::Undef;
    if rt::truthy(&rt::g(n::G__FRAME_HEADS)) {
        return Ok(rt::index(&rt::g(n::G__FRAME_HEADS), &V::Int(0))?);
    }
    v_heads = rt::b(B::set, &[], &[])?;
    'l183: for x182 in rt::iter(&rt::b(B::list, &[rt::method(&rt::namespace(ID)?, "values", &[], &[])?], &[])?)? {
        v_value = x182;
        if !rt::isa(&v_value, &[B::tuple, B::list]) {
            continue 'l183;
        }
        'l185: for x184 in rt::iter(&v_value)? {
            v_item = x184;
            if !rt::isa(&v_item, &[B::str]) {
                continue 'l185;
            }
            v_head = rt::strip(&rt::index(&rt::method(&v_item, "split", &[rt::k(K + 48 /* { */).clone(), V::Int(1)], &[])?, &V::Int(0))?)?;
            if (rt::contains(&v_item, rt::k(K + 48 /* { */))? && rt::truthy(&v_head)) {
                let _ = rt::method(&v_heads, "add", &[rt::lower(&v_head)?], &[])?;
            }
        }
    }
    let _ = rt::method(&rt::g(n::G__FRAME_HEADS), "append", &[rt::b(B::tuple, &[rt::b(B::sorted, &[v_heads.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?], &[])?;
    return Ok(rt::index(&rt::g(n::G__FRAME_HEADS), &V::Int(0))?);
}
static SIG__frame_heads: rt::Sig = rt::Sig { name: "_frame_heads", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when this line already has one of this module's hand-back frames on it.
///
/// "i dont follow" after a line that repeat had framed came back as "I said: It's what I said a
/// moment ago: ..." - a frame stacked on a frame - because the module that answers "what did you
/// mean" only knew its own leads. A line that has already been handed back under a lead is the
/// answer's second telling, and framing it again says the same thing a third time.
pub fn framed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::strip(&{ let o186 = v_said.clone(); if rt::truthy(&o186) { o186 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    return Ok({ let o187 = V::Bool(rt::truthy(&v_line)); if !rt::truthy(&o187) { o187 } else { rt::method(&v_line, "startswith", &[self::_frame_heads(&[])?], &[])? } });
}
static SIG_framed: rt::Sig = rt::Sig { name: "framed", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The public form of `_handed_back`: a line the bot gave with a lead on it is kept.
///
/// Every module that hands a line over under a frame records it here, so nothing frames it again:
/// a frame on a frame is the bot saying the same thing a third time.
pub fn handed_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    return Ok(self::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
}
static SIG_handed_back: rt::Sig = rt::Sig { name: "handed_back", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// Saying the same paragraph a third time reads worse than moving on: once the answer has
/// come back once, another "what now" wants the next step, not the same line again.
pub fn _already_repeated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&rt::slice(&rt::strip(&v_short)?, &V::None, &V::Int(60), &V::None)?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_seen = V::Int(0);
    'l190: for x188 in rt::iter(&{ let o189 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o189) { o189 } else { V::list(vec![]) } })? {
        v_turn = x188;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l190;
        }
        if rt::contains(&rt::lower(&rt::str(&{ let o191 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o191) { o191 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said)? {
            let z192 = V::Int(1);
            rt::iadd(&mut v_seen, &z192)?;
        }
    }
    'l195: for x193 in rt::iter(&{ let o194 = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?; if rt::truthy(&o194) { o194 } else { V::list(vec![]) } })? {
        v_line = x193;
        if rt::contains(&rt::lower(&rt::str(&{ let o196 = v_line.clone(); if rt::truthy(&o196) { o196 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said)? {
            let z197 = V::Int(1);
            rt::iadd(&mut v_seen, &z197)?;
        }
    }
    return Ok(V::Bool(rt::ge(&v_seen, &V::Int(2))?));
}
static SIG__already_repeated: rt::Sig = rt::Sig { name: "_already_repeated", params: &["short", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this very step has already been handed back as the reply, not merely said.
///
/// `_already_repeated` asks whether the words are on the screen, and a step is one clause of the
/// answer it comes from, so the answer itself counts as one telling. That is right for a step
/// handed back a turn ago; it is wrong for the ask that comes after a paragraph, where the words
/// are there and the step never was: "i keep burning the bottom of my pans" / "what am i doing
/// wrong" (the answer again, framed) / "how do i clean it off" was answered with a search hedge,
/// because the first clause of the pan answer had now been "said" twice and the step once never.
pub fn _handed_back_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&rt::slice(&rt::strip(&v_step)?, &V::None, &V::Int(60), &V::None)?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l200: for x198 in rt::iter(&{ let o199 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o199) { o199 } else { V::list(vec![]) } })? {
        v_turn = x198;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l200;
        }
        v_reply = rt::lower(&rt::strip(&rt::str(&{ let o201 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o201) { o201 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_reply) || !rt::contains(&v_reply, &v_said)?) {
            continue 'l200;
        }
        if rt::ge(&rt::mul(&V::int(rt::len(&v_said)?), &V::Int(3))?, &V::int(rt::len(&v_reply)?))? {
            return Ok(V::Bool(true));
        }
    }
    'l204: for x202 in rt::iter(&{ let o203 = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?; if rt::truthy(&o203) { o203 } else { V::list(vec![]) } })? {
        v_line = x202;
        if rt::contains(&rt::lower(&rt::str(&{ let o205 = v_line.clone(); if rt::truthy(&o205) { o205 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__handed_back_already: rt::Sig = rt::Sig { name: "_handed_back_already", params: &["step", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the short form already opens with a label of its own ("Quick: ...").
pub fn _a_lead_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_OWN_LEAD), "match", &[rt::str(&{ let o206 = v_short.clone(); if rt::truthy(&o206) { o206 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    return Ok(V::Bool((rt::truthy(&v_match) && rt::le(&V::int(rt::len(&rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?), &rt::g(n::G_OWN_LEAD_WORDS))?)));
}
static SIG__a_lead_of_its_own: rt::Sig = rt::Sig { name: "_a_lead_of_its_own", params: &["short"], positional: 1, vararg: false, kwarg: false };

/// The words a shorter version has to keep, or "" when the line names none.
pub fn _kept_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_KEEP_CLAUSE), "search", &[rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o207 = v_text.clone(); if rt::truthy(&o207) { o207 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::method(&rt::method(&v_match, "group", &[rt::k(K + 49 /* what */).clone()], &[])?, "strip", &[rt::k(K + 50 /*  .!?, */).clone()], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__kept_clause: rt::Sig = rt::Sig { name: "_kept_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line, bar what it says to keep, is a request for a shorter answer.
pub fn asks_for_less(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_left = V::Undef;
    let mut v_settled = V::Undef;
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o208 = v_text.clone(); if rt::truthy(&o208) { o208 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_asked = if rt::truthy(&rt::method(&rt::g(n::G_KEEP_CLAUSE), "search", &[v_clean.clone()], &[])?) { rt::method(&rt::g(n::G_KEEP_CLAUSE), "sub", &[rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])? } else { v_clean.clone() };
    v_said = crate::memory::topics::words(&[v_asked.clone()])?;
    v_left = V::list({ let mut l209: Vec<V> = Vec::new();
    for x210 in rt::iter(&v_said)? {
    let v_w = x210;
    if !(!rt::contains(&rt::g(n::G_LESS_WORDS), &v_w)? && !rt::contains(&rt::g(n::G_FILLER), &v_w)? && !rt::contains(&rt::g(n::G_ASK), &v_w)? && !rt::contains(&rt::g(n::G_ASK_VERB), &v_w)? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    l209.push(v_w.clone());
    }
l209 });
    if rt::truthy(&v_left) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_LESS), "search", &[v_clean.clone()], &[])?) || { let mut r211 = false;
    'g211: for x212 in rt::iter(&v_said)? {
    let v_w = x212;
    if rt::contains(&rt::g(n::G_BREVITY_WORDS), &v_w)? { r211 = true; break 'g211; }
    }
r211 }) {
        return Ok(V::Bool(false));
    }
    v_settled = V::list({ let mut l213: Vec<V> = Vec::new();
    for x214 in rt::iter(&{ let o215 = v_said.clone(); if rt::truthy(&o215) { o215 } else { crate::memory::topics::words(&[v_clean.clone()])? } })? {
    let v_w = x214;
    if !(!rt::contains(&rt::g(n::G_FILLER), &v_w)? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    l213.push(v_w.clone());
    }
l213 });
    return Ok({ let o216 = V::Bool(rt::truthy(&v_settled)); if !rt::truthy(&o216) { o216 } else { V::Bool((rt::contains(&rt::g(n::G_LESS_WORDS), &rt::index(&v_settled, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_BREVITY_WORDS), &rt::index(&v_settled, &V::Int(-1))?)?)) } });
}
static SIG_asks_for_less: rt::Sig = rt::Sig { name: "asks_for_less", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's own recent lines that said something, newest first, with how many turns ago.
///
/// Wider than `_recent_answers`: a request for less is about whatever the bot just said, and the
/// line can be the small-talk answer as easily as a knowledge one ("i feel a bit low" / "make it
/// short"). A greeting, a hedge, a question back and a line too short to have any detail in it
/// are all still left out. The count is of lines that said something, not of turns: after two
/// hand-backs the answer they came from is still the line in hand, and counting the hand-backs
/// would put it out of reach of a third request for less.
pub fn _recent_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    'l219: for x217 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o218 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o218) { o218 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOK_BACK_FOR_LESS))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x217;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l219;
        }
        v_said = rt::strip(&rt::str(&{ let o220 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?)) {
            continue 'l219;
        }
        if (rt::eq(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, &rt::g(n::G_WELCOMES)) && !rt::truthy(&self::_the_quotation(&[v_said.clone()])?)) {
            continue 'l219;
        }
        if rt::contains(&{ let o221 = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?; if rt::truthy(&o221) { o221 } else { V::list(vec![]) } }, &v_said)? {
            continue 'l219;
        }
        if (rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
            continue 'l219;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![rt::add(&V::int(rt::len(&v_out)?), &V::Int(1))?, v_said.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__recent_lines: rt::Sig = rt::Sig { name: "_recent_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentences of a line, split only where the line is not inside a quotation.
///
/// A quotation is one unit: an answer that shows the person what to write has a question mark in
/// it, and splitting there cut the message in half - "Shorter: Ask early, name the dates and say
/// who covers: "Could I take 12-16 May off?" is a short answer that stops inside the sentence it
/// is quoting, and the next request cut the other way, starting mid-quote with the closing mark
/// left on it. So a boundary only counts once the quotes before it pair up.
pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_out = V::Undef;
    let mut v_last = V::Undef;
    let mut v_end = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_tail = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o222 = v_said.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 0 /*  */).clone() } }))?;
    let p223_0 = V::list(vec![]);
    let p223_1 = V::Int(0);
    v_out = p223_0;
    v_last = p223_1;
    'l225: for x224 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_END), "finditer", &[v_text.clone()], &[])?)? {
        v_end = x224;
        v_piece = rt::method(&rt::slice(&v_text, &v_last, &rt::method(&v_end, "end", &[], &[])?, &V::None)?, "rstrip", &[], &[])?;
        if rt::truthy(&self::_unbalanced(&[v_piece.clone()])?) {
            continue 'l225;
        }
        if rt::truthy(&rt::strip(&v_piece)?) {
            let _ = rt::method(&v_out, "append", &[rt::strip(&v_piece)?], &[])?;
        }
        v_last = rt::method(&v_end, "end", &[], &[])?;
    }
    v_tail = rt::strip(&rt::slice(&v_text, &v_last, &V::None, &V::None)?)?;
    if rt::truthy(&v_tail) {
        let _ = rt::method(&v_out, "append", &[v_tail.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The one sentence of the answer that carries the most, for a second request for less.
///
/// A sentence already handed back is left out: after "Shorter: <the lead>", the sentence that
/// carries the rest of the answer is the one thing they have not read twice, and handing back
/// the lead again under a second lead-in is the one thing that makes a short answer longer.
pub fn _most_condensed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_long_parts = V::Undef;
    v_parts = V::list({ let mut l226: Vec<V> = Vec::new();
    for x227 in rt::iter(&self::_sentences(&[rt::strip(&rt::str(&v_said))?])?)? {
    let v_p = x227;
    l226.push(rt::method(&rt::strip(&v_p)?, "strip", &[rt::k(K + 17 /* ,;: */).clone()], &[])?);
    }
l226 });
    v_parts = V::list({ let mut l228: Vec<V> = Vec::new();
    for x229 in rt::iter(&v_parts)? {
    let v_p = x229;
    if !({ let c230_0 = V::Int(4); let c230_1 = V::int(rt::len(&rt::split(&v_p)?)?); rt::le(&c230_0, &c230_1)? && { let c230_2 = V::Int(30); rt::le(&c230_1, &c230_2)? } } && !rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_p.clone()], &[])?)) { continue; }
    l228.push(v_p.clone());
    }
l228 });
    v_parts = V::list({ let mut l231: Vec<V> = Vec::new();
    for x232 in rt::iter(&v_parts)? {
    let v_p = x232;
    if !!rt::truthy(&self::_already_repeated(&[v_p.clone(), { let o234 = v_memory.clone(); if rt::truthy(&o234) { o234 } else { V::dict(rt::Dict::default()) } }])?) { continue; }
    l231.push(v_p.clone());
    }
l231 });
    if !rt::truthy(&v_parts) {
        v_long_parts = V::list({ let mut l235: Vec<V> = Vec::new();
        for x236 in rt::iter(&self::_sentences(&[rt::strip(&rt::str(&v_said))?])?)? {
        let v_p = x236;
        l235.push(rt::method(&rt::strip(&v_p)?, "strip", &[rt::k(K + 17 /* ,;: */).clone()], &[])?);
        }
l235 });
        v_long_parts = V::list({ let mut l237: Vec<V> = Vec::new();
        for x238 in rt::iter(&v_long_parts)? {
        let v_p = x238;
        if !({ let c239_0 = V::Int(4); let c239_1 = V::int(rt::len(&rt::split(&v_p)?)?); rt::le(&c239_0, &c239_1)? && { let c239_2 = V::Int(45); rt::le(&c239_1, &c239_2)? } } && !rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_p.clone()], &[])?)) { continue; }
        l237.push(v_p.clone());
        }
l237 });
        v_long_parts = V::list({ let mut l240: Vec<V> = Vec::new();
        for x241 in rt::iter(&v_long_parts)? {
        let v_p = x241;
        if !!rt::truthy(&self::_already_repeated(&[v_p.clone(), { let o243 = v_memory.clone(); if rt::truthy(&o243) { o243 } else { V::dict(rt::Dict::default()) } }])?) { continue; }
        l240.push(v_p.clone());
        }
l240 });
        if rt::truthy(&v_long_parts) {
            return Ok(rt::b(B::min, &[v_long_parts.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["p"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_p = a[0].clone();
            Ok(V::int(rt::len(&rt::split(&v_p)?)?))
}) })])?);
        }
    }
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::b(B::min, &[v_parts.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["p"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_p = a[0].clone();
    Ok(V::int(rt::len(&rt::split(&v_p)?)?))
}) })])?);
}
static SIG__most_condensed: rt::Sig = rt::Sig { name: "_most_condensed", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer's shorter read, trimmed to something a person would call short.
///
/// A short lead is handed back as it is. A long one is cut at its own colon first - the place an
/// answer often offers its own summary ("... and staying active is what helps most: keep walking
/// ...") - and then at the last clause boundary inside the cap, never ending on a word that
/// leaves the sentence hanging.
pub fn _short_enough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cut = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    let mut v_together = V::Undef;
    let mut v_words = V::Undef;
    v_cut = rt::strip(&rt::str(&{ let o244 = v_cut.clone(); if rt::truthy(&o244) { o244 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::le(&V::int(rt::len(&rt::split(&v_cut)?)?), &rt::g(n::G_SHORT_ENOUGH))? {
        return Ok(self::_ended(&[v_cut.clone()])?);
    }
    v_head = self::_read_up_to_the_colon(&[v_cut.clone()])?;
    if rt::le(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G_SHORT_ENOUGH))? {
        return Ok(self::_ended(&[v_head.clone()])?);
    }
    v_parts = V::list({ let mut l245: Vec<V> = Vec::new();
    for x246 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_SPLIT), "split", &[v_head.clone()], &[])?)? {
    let v_p = x246;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l245.push(rt::strip(&v_p)?);
    }
l245 });
    v_out = rt::k(K + 0 /*  */).clone();
    'l248: for x247 in rt::iter(&v_parts)? {
        v_part = x247;
        v_together = rt::strip(&rt::add(&rt::add(&v_out, rt::k(K + 16 /*   */))?, &v_part)?)?;
        if (rt::truthy(&v_out) && rt::gt(&V::int(rt::len(&rt::split(&v_together)?)?), &rt::g(n::G_SHORT_ENOUGH))?) {
            break 'l248;
        }
        v_out = v_together.clone();
    }
    v_words = rt::split(&rt::method(&v_out, "rstrip", &[rt::k(K + 51 /* ,; */).clone()], &[])?)?;
    'l249: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_CUT_MID_SENTENCE), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 51 /* ,; */).clone()], &[])?)?) { break 'l249; }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
    }
    v_out = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[v_words.clone()], &[])?, "rstrip", &[rt::k(K + 51 /* ,; */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_out)?)?), &V::Int(6))? {
        return Ok(self::_ended(&[v_head.clone()])?);
    }
    return Ok(self::_ended(&[v_out.clone()])?);
}
static SIG__short_enough: rt::Sig = rt::Sig { name: "_short_enough", params: &["cut"], positional: 1, vararg: false, kwarg: false };

/// A short answer cut out of a sentence still ends like a sentence.
///
/// A cut that ends on a quotation needs no full stop of its own when the quoted sentence already
/// has one: `... nothing is due that week."" is finished, and a stop after the closing mark says it
/// twice.
pub fn _ended(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cut = a[0].clone();
    v_cut = rt::method(&rt::strip(&rt::str(&{ let o250 = v_cut.clone(); if rt::truthy(&o250) { o250 } else { rt::k(K + 0 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 17 /* ,;: */).clone()], &[])?;
    if rt::contains(rt::k(K + 52 /* .!? */), &rt::slice(&v_cut, &V::Int(-1), &V::None, &V::None)?)? {
        return Ok(v_cut.clone());
    }
    if (rt::contains(rt::k(K + 53 /* \"” */), &rt::slice(&v_cut, &V::Int(-1), &V::None, &V::None)?)? && rt::contains(rt::k(K + 52 /* .!? */), &rt::slice(&v_cut, &V::Int(-2), &V::Int(-1), &V::None)?)?) {
        return Ok(v_cut.clone());
    }
    return Ok(rt::add(&v_cut, rt::k(K + 54 /* . */))?);
}
static SIG__ended: rt::Sig = rt::Sig { name: "_ended", params: &["cut"], positional: 1, vararg: false, kwarg: false };

/// True when a piece opens a quotation it does not close, so it is the middle of one.
///
/// A straight quote is its own mark, so an odd number of them is a quotation left open; the curly
/// pair is counted against itself.
pub fn _unbalanced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_opens = V::Undef;
    let mut v_closes = V::Undef;
    v_said = rt::str(&{ let o251 = v_piece.clone(); if rt::truthy(&o251) { o251 } else { rt::k(K + 0 /*  */).clone() } });
    'l253: for x252 in rt::iter(&rt::g(n::G_QUOTE_PAIRS))? {
        let w254 = x252;
        let u254 = rt::unpack(&w254, 2)?;
        v_opens = u254[0].clone();
        v_closes = u254[1].clone();
        if rt::eq(&v_opens, &v_closes) {
            if rt::truthy(&rt::rem(&rt::method(&v_said, "count", &[v_opens.clone()], &[])?, &V::Int(2))?) {
                return Ok(V::Bool(true));
            }
        } else {
            if !rt::eq(&rt::method(&v_said, "count", &[v_opens.clone()], &[])?, &rt::method(&v_said, "count", &[v_closes.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__unbalanced: rt::Sig = rt::Sig { name: "_unbalanced", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// The draft the answer handed over inside its own quotation marks, or "".
///
/// "Here's something you could send: "Hi, basically I want Friday off. Thanks."" is a draft with
/// a lead in front of it, and asking for less of a message asks for the message: cutting the
/// lead leaves the whole draft with a shorter introduction, which is not a short version of it.
pub fn _the_quotation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_opens = V::Undef;
    let mut v_closes = V::Undef;
    let mut v_at = V::Undef;
    let mut v_end = V::Undef;
    let mut v_quote = V::Undef;
    v_said = rt::str(&{ let o255 = v_said.clone(); if rt::truthy(&o255) { o255 } else { rt::k(K + 0 /*  */).clone() } });
    'l257: for x256 in rt::iter(&rt::g(n::G_QUOTE_PAIRS))? {
        let w258 = x256;
        let u258 = rt::unpack(&w258, 2)?;
        v_opens = u258[0].clone();
        v_closes = u258[1].clone();
        v_at = rt::method(&v_said, "find", &[v_opens.clone()], &[])?;
        'l259: loop {
            if !!rt::eq(&v_at, &V::Int(-1)) { break 'l259; }
            v_end = rt::method(&v_said, "find", &[v_closes.clone(), rt::add(&v_at, &V::int(rt::len(&v_opens)?))?], &[])?;
            if !rt::eq(&v_end, &V::Int(-1)) {
                v_quote = rt::strip(&rt::slice(&v_said, &rt::add(&v_at, &V::int(rt::len(&v_opens)?))?, &v_end, &V::None)?)?;
                if (rt::ge(&V::int(rt::len(&rt::split(&v_quote)?)?), &V::Int(4))? && rt::ge(&rt::mul(&V::int(rt::len(&rt::split(&v_quote)?)?), &V::Int(2))?, &V::int(rt::len(&rt::split(&v_said)?)?))?) {
                    return Ok(v_quote.clone());
                }
            }
            v_at = rt::method(&v_said, "find", &[v_opens.clone(), rt::add(&v_at, &V::int(rt::len(&v_opens)?))?], &[])?;
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_quotation: rt::Sig = rt::Sig { name: "_the_quotation", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The cut, carried on to the end of the quotation it stops inside.
///
/// A short answer may stop inside a quotation as long as it stops after it: "... say who covers:
/// "Could I take 12-16 May off? I've arranged cover with Priya."" reads as a whole. When the
/// answer has no end for the quotation the cut is left as it is - that is the module below
/// saying nothing it can shorten, not a line to invent the rest of.
pub fn _closing_the_quote(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cut = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_end = V::Undef;
    let mut v_longer = V::Undef;
    v_cut = rt::strip(&rt::str(&{ let o260 = v_cut.clone(); if rt::truthy(&o260) { o260 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_whole = rt::strip(&rt::str(&{ let o261 = v_said.clone(); if rt::truthy(&o261) { o261 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_cut) || !rt::truthy(&self::_unbalanced(&[v_cut.clone()])?) || !rt::contains(&v_whole, &v_cut)?) {
        return Ok(v_cut.clone());
    }
    v_rest = rt::slice(&v_whole, &rt::add(&rt::method(&v_whole, "index", &[v_cut.clone()], &[])?, &V::int(rt::len(&v_cut)?))?, &V::None, &V::None)?;
    'l263: for x262 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 55 /* [.!?][\\\"\\u201d]? */).clone(), v_rest.clone()], &[])?)? {
        v_end = x262;
        v_longer = rt::strip(&rt::add(&v_cut, &rt::slice(&v_rest, &V::None, &rt::method(&v_end, "end", &[], &[])?, &V::None)?)?)?;
        if !rt::truthy(&self::_unbalanced(&[v_longer.clone()])?) {
            return Ok(v_longer.clone());
        }
    }
    return Ok(v_cut.clone());
}
static SIG__closing_the_quote: rt::Sig = rt::Sig { name: "_closing_the_quote", params: &["cut", "said"], positional: 2, vararg: false, kwarg: false };

/// The sentence, or the part of it before its own colon when that is a shorter read of it.
pub fn _read_up_to_the_colon(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::index(&rt::method(&rt::str(&v_said), "partition", &[rt::k(K + 24 /* : */).clone()], &[])?, &V::Int(0))?;
    if (!rt::eq(&v_head, &rt::str(&v_said)) && { let c264_0 = V::Int(8); let c264_1 = V::int(rt::len(&rt::split(&v_head)?)?); rt::le(&c264_0, &c264_1)? && { let c264_2 = V::int(rt::len(&rt::split(&rt::str(&v_said))?)?); rt::lt(&c264_1, &c264_2)? } }) {
        return Ok(rt::strip(&v_head)?);
    }
    return Ok(rt::str(&v_said));
}
static SIG__read_up_to_the_colon: rt::Sig = rt::Sig { name: "_read_up_to_the_colon", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer that carries what the person said the short version has to keep.
///
/// A word of the requirement first ("the water ratio" is the sentence with the mugs of water in
/// it), then the figures when the requirement is about numbers ("keep the timings" is in the
/// minutes, and no sentence of the answer has the word "timings" in it). Empty when the answer
/// has neither, and then the lead is the short version as before.
pub fn _keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_counted = V::Undef;
    v_parts = V::list({ let mut l265: Vec<V> = Vec::new();
    for x266 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x266;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l265.push(rt::strip(&v_p)?);
    }
l265 });
    v_words = rt::sub(&rt::sub(&rt::b(B::set, &[crate::memory::topics::words(&[v_what.clone()])?], &[])?, &rt::b(B::set, &[rt::g(crate::memory::topics::n::G_STOPWORDS)], &[])?)?, &rt::const_set(rt::k(K + 56), true))?;
    v_named = V::list({ let mut l267: Vec<V> = Vec::new();
    for x268 in rt::iter(&v_parts)? {
    let v_p = x268;
    if !rt::meets(&v_words, &rt::b(B::set, &[crate::memory::topics::words(&[v_p.clone()])?], &[])?)? { continue; }
    l267.push(v_p.clone());
    }
l267 });
    if rt::truthy(&v_named) {
        return Ok(rt::b(B::max, &[v_named.clone()], &[("key", V::Builtin(B::len))])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIGURES), "search", &[v_what.clone()], &[])?) {
        v_counted = V::list({ let mut l269: Vec<V> = Vec::new();
        for x270 in rt::iter(&v_parts)? {
        let v_p = x270;
        if !rt::truthy(&rt::method(&rt::g(n::G_DIGIT), "search", &[v_p.clone()], &[])?) { continue; }
        l269.push(v_p.clone());
        }
l269 });
        if rt::truthy(&v_counted) {
            return Ok(rt::index(&v_counted, &V::Int(0))?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__keeps: rt::Sig = rt::Sig { name: "_keeps", params: &["said", "what"], positional: 2, vararg: false, kwarg: false };

/// The last answer's own lead, or None when this is not a request for less.
///
/// Three shapes, one per ask, because the second request cannot be answered with the sentence
/// the first one just gave: the lead of the answer, then the single sentence of it that carries
/// the most, and then the honest "that is the short version". A request for less never changes
/// the subject and never looks anything up.
pub fn shorter_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said_any = V::Undef;
    let mut v_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_carry = V::Undef;
    let mut v_quote = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_line = V::Undef;
    let mut v_one = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&self::asks_for_less(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_said_any = rt::k(K + 0 /*  */).clone();
    'l272: for x271 in rt::iter(&self::_recent_lines(&[v_memory.clone()])?)? {
        let w273 = x271;
        let u273 = rt::unpack(&w273, 2)?;
        v_back = u273[0].clone();
        v_said = u273[1].clone();
        if rt::gt(&v_back, &V::Int(2))? {
            break 'l272;
        }
        v_parts = V::list({ let mut l274: Vec<V> = Vec::new();
        for x275 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
        let v_p = x275;
        l274.push(rt::method(&rt::strip(&v_p)?, "strip", &[rt::k(K + 57 /* ; */).clone()], &[])?);
        }
l274 });
        v_said_any = { let o276 = v_said_any.clone(); if rt::truthy(&o276) { o276 } else { v_said.clone() } };
        v_lead = if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::index(&v_parts, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::truthy(&v_lead) && rt::lt(&V::int(rt::len(&rt::split(&v_lead)?)?), &V::Int(8))? && rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))?) {
            v_lead = rt::index(&v_parts, &V::Int(1))?;
        }
        if !rt::truthy(&v_lead) {
            v_lead = rt::strip(&self::_read_up_to_the_colon(&[rt::str(&v_said)])?)?;
        }
        v_kept = self::_kept_clause(&[v_text.clone()])?;
        if rt::truthy(&v_kept) {
            v_carry = self::_keeps(&[v_said.clone(), v_kept.clone()])?;
            if rt::truthy(&v_carry) {
                return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_KEEPING), v_memory.clone(), v_text.clone()])?, "format", &[], &[("keep", v_kept.clone()), ("short", v_carry.clone())])?])?);
            }
        }
        v_quote = self::_the_quotation(&[v_said.clone()])?;
        if (rt::truthy(&v_quote) && !rt::eq(&rt::strip(&v_quote)?, &rt::strip(&rt::str(&v_said))?) && !rt::truthy(&self::_already_repeated(&[v_quote.clone(), v_memory.clone()])?)) {
            return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_JUST_THIS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("short", v_quote.clone())])?])?);
        }
        'l278: for x277 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_LESS_LEADS), v_lead.clone()]), V::tuple(vec![rt::g(n::G_JUST_THIS), self::_most_condensed(&[v_said.clone(), v_memory.clone()])?])]))? {
            let w279 = x277;
            let u279 = rt::unpack(&w279, 2)?;
            v_pool = u279[0].clone();
            v_cut = u279[1].clone();
            v_cut = self::_closing_the_quote(&[self::_short_enough(&[v_cut.clone()])?, v_said.clone()])?;
            if (!rt::truthy(&v_cut) || rt::truthy(&self::_unbalanced(&[v_cut.clone()])?)) {
                continue 'l278;
            }
            if rt::eq(&rt::lower(&rt::strip(&v_cut)?)?, &rt::lower(&rt::strip(&v_said)?)?) {
                continue 'l278;
            }
            if rt::truthy(&self::_already_repeated(&[v_cut.clone(), v_memory.clone()])?) {
                continue 'l278;
            }
            v_line = crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_text.clone()])?;
            if (!rt::eq_str(&v_line, "{short}") && rt::truthy(&self::_a_lead_of_its_own(&[v_cut.clone()])?)) {
                v_line = rt::k(K + 58 /* {short} */).clone();
            }
            return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&v_line, "format", &[], &[("short", v_cut.clone())])?])?);
        }
    }
    if !rt::truthy(&v_said_any) {
        return Ok(self::_handed_back(&[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_NOTHING_TO_CUT), v_memory.clone(), v_text.clone()])?])?);
    }
    if rt::truthy(&v_said_any) {
        v_one = self::_most_condensed(&[v_said_any.clone(), v_memory.clone()])?;
        if rt::truthy(&v_one) {
            return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_ALREADY_SHORT), v_memory.clone(), v_text.clone()])?, "format", &[], &[("short", self::_ended(&[v_one.clone()])?)])?])?);
        }
        return Ok(self::_handed_back(&[v_memory.clone(), crate::compose::pick(&[rt::g(n::G_NO_SHORTER_STILL), v_memory.clone(), v_text.clone()])?])?);
    }
    return Ok(V::None);
}
static SIG_shorter_for: rt::Sig = rt::Sig { name: "shorter_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The part of an answer when it is nothing but the length asked for, else None.
pub fn _a_bare_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    if !rt::isa(&v_part, &[B::str]) {
        return Ok(V::None);
    }
    v_part = rt::strip(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&v_part)?], &[])?)?;
    if (!rt::truthy(&v_part) || rt::gt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(6))? || !rt::truthy(&rt::method(&rt::g(n::G_A_BARE_TIME), "match", &[v_part.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::method(&rt::index(&v_part, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__a_bare_time: rt::Sig = rt::Sig { name: "_a_bare_time", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks about a price without naming what the price is for.
pub fn _names_no_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = crate::memory::topics::words(&[{ let o280 = v_text.clone(); if rt::truthy(&o280) { o280 } else { rt::k(K + 0 /*  */).clone() } }])?;
    if (!rt::truthy(&v_words) || !{ let mut r281 = false;
    'g281: for x282 in rt::iter(&v_words)? {
    let v_word = x282;
    if rt::contains(&rt::g(n::G_POINTING_BACK), &v_word)? { r281 = true; break 'g281; }
    }
r281 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r283 = true;
    'g283: for x284 in rt::iter(&v_words)? {
    let v_word = x284;
    if !(rt::contains(&rt::g(n::G_POINTING_BACK), &v_word)? || rt::contains(&rt::g(n::G_PRICE_WORDS), &v_word)? || rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) { r283 = false; break 'g283; }
    }
r283 }));
}
static SIG__names_no_thing_of_its_own: rt::Sig = rt::Sig { name: "_names_no_thing_of_its_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The price the answer in hand stated, when the line asks what that costs, else None.
///
/// "the boiler is old" / "should i get it serviced" ("Once a year, yes: a gas boiler service is
/// usually 60 to 120 pounds ...") / "how much is that usually" was answered with the price of a
/// new boiler, because the module that knows about boilers took the question and the answer on
/// the screen already said the figure. An ask that points at the last answer rather than naming
/// its own thing is a question about that answer, and an answer that states one price has
/// nothing to choose between: that price is what it says it costs.
///
/// Two prices are two different things ("a patch is 150 to 400, a whole roof 3,000") and the one
/// the person means is not known, so an answer with two is left alone.
pub fn _the_price_the_answer_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_part = V::Undef;
    v_part = self::_the_price_in_hand(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_length_already_handed(&[v_part.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_handed_back(&[v_memory.clone(), v_part.clone()])?);
}
static SIG__the_price_the_answer_gave: rt::Sig = rt::Sig { name: "_the_price_the_answer_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks the price of the thing the answer in hand has just priced.
///
/// The turn is this reading's in the same way a check of a fact is: the line names nothing of
/// its own, so every entry about the word in it ("how much is that usually" after a boiler
/// service) answers the ask by pricing its own subject instead of the figure on the screen.
pub fn asks_what_that_costs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_the_price_in_hand(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_asks_what_that_costs: rt::Sig = rt::Sig { name: "asks_what_that_costs", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bare price the answer in hand gave, when the line asks what that costs, else None.
pub fn _the_price_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    v_line = rt::str(&{ let o285 = v_text.clone(); if rt::truthy(&o285) { o285 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_ASK), "search", &[v_line.clone()], &[])?) || !rt::eq_str(&crate::memory::narrow::kind_of(&[v_line.clone()])?, "money")) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_names_no_thing_of_its_own(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l286: Vec<V> = Vec::new();
    for x287 in rt::iter(&{ let o288 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o288) { o288 } else { V::list(vec![]) } })? {
    let v_t = x287;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l286.push(v_t.clone());
    }
l286 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::str(&{ let o289 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o289) { o289 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    v_found = V::set({ let mut t290 = rt::Set::default();
    for x291 in rt::iter(&rt::method(&rt::index(&rt::g(crate::memory::narrow::n::G_SPANS), rt::k(K + 59 /* money */))?, "finditer", &[v_last.clone()], &[])?)? {
    let v_hit = x291;
    let y290 = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_hit, "group", &[V::Int(0)], &[])?)?)?], &[])?;
    rt::set_put(&mut t290, y290)?;
    }
t290 });
    if !rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_part = crate::memory::narrow::narrow(&[v_last.clone(), v_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
    if (!rt::truthy(&v_part) || !rt::truthy(&rt::method(&rt::index(&rt::g(crate::memory::narrow::n::G_SPANS), rt::k(K + 59 /* money */))?, "search", &[v_part.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_part = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&v_part)?], &[])?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(8))? {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&v_part, "endswith", &[rt::k(K + 60).clone()], &[])?) {
        let z292 = rt::k(K + 54 /* . */).clone();
        rt::iadd(&mut v_part, &z292)?;
    }
    return Ok(rt::add(&rt::method(&rt::index(&v_part, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__the_price_in_hand: rt::Sig = rt::Sig { name: "_the_price_in_hand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The length an answer further back gave, when the line asks for one and the last one does
/// not hold it.
///
/// "i want to run a 5k" ("Three runs a week gets most people to 5k in about eight weeks") /
/// "im 45 and havent run since school" ("Come back at about half of what you used to do ...") /
/// "how long to train" was met with "That's beyond what I know well, sorry", a search hedge,
/// while "eight weeks" sat in the chat two turns back. The answer in hand is the wrong place to
/// look: it is about how hard to come back, not how long, and narrowing it gives no length.
pub fn _the_time_an_earlier_answer_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    v_said_line = rt::str(&{ let o293 = v_text.clone(); if rt::truthy(&o293) { o293 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_ASK), "search", &[v_said_line.clone()], &[])?) || !rt::eq_str(&crate::memory::narrow::kind_of(&[v_said_line.clone()])?, "time")) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l294: Vec<V> = Vec::new();
    for x295 in rt::iter(&{ let o296 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o296) { o296 } else { V::list(vec![]) } })? {
    let v_t = x295;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l294.push(v_t.clone());
    }
l294 });
    if rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_last = rt::str(&{ let o297 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o297) { o297 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&v_last) && rt::truthy(&self::_a_bare_time(&[crate::memory::narrow::narrow(&[v_last.clone(), v_said_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?])?)) {
        return Ok(V::None);
    }
    'l299: for x298 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w300 = x298;
        let u300 = rt::unpack(&w300, 3)?;
        v_back = u300[0].clone();
        v_asked = u300[1].clone();
        v_said = u300[2].clone();
        if (rt::lt(&v_back, &V::Int(2))? || rt::gt(&v_back, &rt::g(n::G_LENGTH_BACK))? || !rt::truthy(&rt::method(&rt::index(&rt::g(crate::memory::narrow::n::G_SPANS), rt::k(K + 61 /* time */))?, "search", &[v_said.clone()], &[])?)) {
            continue 'l299;
        }
        if !rt::truthy(&self::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?) {
            continue 'l299;
        }
        if !rt::truthy(&rt::call(&rt::g(n::G__the_chat_is_still_on), &[rt::add(&rt::add(&v_asked, rt::k(K + 16 /*   */))?, &v_said)?, v_memory.clone()], &[])?) {
            continue 'l299;
        }
        v_part = self::_a_bare_time(&[crate::memory::narrow::narrow(&[v_said.clone(), v_said_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?])?;
        if (rt::truthy(&v_part) && !rt::truthy(&self::_a_length_already_handed(&[v_part.clone(), v_memory.clone()])?)) {
            return Ok(self::_handed_back(&[v_memory.clone(), v_part.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_time_an_earlier_answer_gave: rt::Sig = rt::Sig { name: "_the_time_an_earlier_answer_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this length has been handed back already in this chat.
///
/// Once "Eight weeks." has answered "how long to train", the next length ask in the same chat is
/// about a different length: "and how long to recover" was given the same "Eight weeks." - the
/// time to reach 5k, handed over as the time to recover from a run, which is a confident wrong
/// number where a hedge is honest. A length is spent once it has been handed over.
pub fn _a_length_already_handed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_flat = V::Undef;
    v_kept = rt::get(&v_memory, rt::k(K + 37 /* repeated */))?;
    if !rt::isa(&v_kept, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_flat = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_part))?)?], &[])?, "strip", &[rt::k(K + 38 /*  . */).clone()], &[])?;
    return Ok(V::Bool({ let mut r301 = false;
    'g301: for x302 in rt::iter(&v_kept)? {
    let v_said = x302;
    if rt::eq(&v_flat, &rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?, "strip", &[rt::k(K + 38 /*  . */).clone()], &[])?) { r301 = true; break 'g301; }
    }
r301 }));
}
static SIG__a_length_already_handed: rt::Sig = rt::Sig { name: "_a_length_already_handed", params: &["part", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer in hand is itself the answer to "what should i do": a plan, or the
/// free time to fill.
///
/// "What can i do with that" is a use ask - a dish, or a purpose for the thing the last answer
/// was about - and repeating that answer under a lead is wrong for it. But the pronoun can point
/// at the free time that was just planned: "got the day off" / "no plans yet though" / "what
/// should i do with it" asks the same thing as "what should i do now", and it reached a search
/// hedge. Only the answer in hand's own keys decide it: a recipe's keys name its ingredients and
/// a plan's name the event or the free block, in the plans domain's own words.
pub fn _a_what_to_do_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = V::Undef;
    let mut v_blocks = V::Undef;
    let mut v_one = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::knowledge::plans::ID, "FREE_TIME")?;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_answer = rt::get(&v_memory, rt::k(K + 62 /* entry_answer */))?;
    if !rt::isa(&v_answer, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_blocks = rt::const_set(rt::k(K + 63), true);
    'l304: for x303 in rt::iter(&rt::g(crate::knowledge::plans::n::G_FREE_TIME))? {
        v_one = x303;
        v_words = V::list({ let mut l305: Vec<V> = Vec::new();
        for x306 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_one))?)?)? {
        let v_word = x306;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
        l305.push(v_word.clone());
        }
l305 });
        if (rt::truthy(&v_words) && { let mut r307 = true;
        'g307: for x308 in rt::iter(&v_words)? {
        let v_word = x308;
        if !rt::contains(&v_blocks, &v_word)? { r307 = false; break 'g307; }
        }
r307 }) {
            let _ = rt::method(&v_blocks, "update", &[v_words.clone()], &[])?;
        }
    }
    return Ok(V::Bool(rt::meets(&V::set({ let mut t309 = rt::Set::default();
    for x310 in rt::iter(&{ let o311 = rt::get(&v_answer, rt::k(K + 64 /* keys */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 13).clone() } })? {
    let v_key = x310;
    let y309 = rt::lower(&rt::str(&v_key))?;
    rt::set_put(&mut t309, y309)?;
    }
t309 }), &v_blocks)?));
}
static SIG__a_what_to_do_answer: rt::Sig = rt::Sig { name: "_a_what_to_do_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the reply on the screen is a city's list of places to go.
///
/// A city card is a list of places, not a list of steps, so "what should we do first" after it
/// asks which of those places comes first - and the city row answers that itself. Read as a step
/// of the card it came back "The thing to do first: Eat lunch at 2pm like locals", which is a
/// habit, not the first place. The travel cards are imported here rather than at the top because
/// they are the only thing in this module that reads them, and `answers` asks the same question
/// of the same helpers (see `_a_city_card_asks_which_first`).
pub fn _a_city_guide_is_the_answer_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "travel")?;
    v_turns = V::list({ let mut l312: Vec<V> = Vec::new();
    for x313 in rt::iter(&{ let o314 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o314) { o314 } else { V::list(vec![]) } })? {
    let v_t = x313;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l312.push(v_t.clone());
    }
l312 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(crate::knowledge::travel::a_city_card_is_in_front(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?])?);
}
static SIG__a_city_guide_is_the_answer_in_front: rt::Sig = rt::Sig { name: "_a_city_guide_is_the_answer_in_front", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer they just asked for again, or None when this is not that turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_more = V::Undef;
    let mut v_time_said = V::Undef;
    let mut v_price_said = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_which_part = V::Undef;
    let mut v_tried = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_nothing_more = V::Undef;
    let mut v_part = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_later = V::Undef;
    let mut v_short = V::Undef;
    let mut v_step = V::Undef;
    let mut v__wording = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "limit")?;
    if (rt::truthy(&self::asks_for_the_move(&[v_text.clone()])?) && rt::isa(&v_memory, &[B::dict]) && rt::truthy(&self::_a_city_guide_is_the_answer_in_front(&[v_memory.clone()])?)) {
        let _ = rt::import_from(crate::knowledge::ID, "travel")?;
        if rt::truthy(&crate::knowledge::travel::asks_which_one_first(&[v_text.clone()])?) {
            return Ok(V::None);
        }
    }
    v_more = { let o315 = self::asks_for_more(&[v_text.clone()])?; if !rt::truthy(&o315) { o315 } else { self::_handed_back_last(&[v_memory.clone()])? } };
    if (rt::truthy(&rt::method(&rt::g(n::G_USE_WITH), "search", &[rt::str(&{ let o316 = v_text.clone(); if rt::truthy(&o316) { o316 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && !rt::truthy(&self::_a_what_to_do_answer(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORDING), "search", &[rt::str(&{ let o317 = v_text.clone(); if rt::truthy(&o317) { o317 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_time_said = self::_the_time_an_earlier_answer_gave(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_time_said) {
        return Ok(v_time_said.clone());
    }
    v_price_said = self::_the_price_the_answer_gave(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_price_said) {
        return Ok(v_price_said.clone());
    }
    v_put_right = self::asks_to_put_it_right(&[v_text.clone()])?;
    if (!(rt::truthy(&self::names_nothing(&[v_text.clone()])?) || rt::truthy(&self::a_step_of_the_same_answer(&[v_text.clone()])?)) && !(rt::truthy(&v_more) || rt::truthy(&self::says_where_to_start(&[v_text.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_IT), "search", &[rt::str(&{ let o318 = v_text.clone(); if rt::truthy(&o318) { o318 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) || rt::truthy(&self::a_more_ask(&[v_text.clone()])?) || rt::truthy(&v_put_right))) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_IDEAS_ONLY), "match", &[rt::str(&{ let o319 = v_text.clone(); if rt::truthy(&o319) { o319 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && rt::truthy(&self::_an_entry_answers_it(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l320: Vec<V> = Vec::new();
    for x321 in rt::iter(&{ let o322 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o322) { o322 } else { V::list(vec![]) } })? {
    let v_t = x321;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l320.push(v_t.clone());
    }
l320 });
    v_which_part = self::asks_for_the_move(&[v_text.clone()])?;
    if (rt::truthy(&v_turns) && !rt::truthy(&v_which_part) && rt::truthy(&rt::method(&rt::g(n::G_REFER_BACK), "search", &[rt::str(&{ let o323 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o323) { o323 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_turns) && rt::truthy(&crate::compose::limit::restates_the_answer(&[rt::str(&{ let o324 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o324) { o324 } else { rt::k(K + 0 /*  */).clone() } })])?)) {
        return Ok(V::None);
    }
    v_tried = if rt::truthy(&v_turns) { rt::str(&{ let o325 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* user */))?; if rt::truthy(&o325) { o325 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    v_wanted = crate::memory::narrow::kind_of(&[v_text.clone()])?;
    'l327: for x326 in rt::iter(&self::_the_answer_about_what_we_are_on(&[v_memory.clone(), self::_recent_answers(&[v_memory.clone()])?])?)? {
        let w328 = x326;
        let u328 = rt::unpack(&w328, 3)?;
        v_back = u328[0].clone();
        v_asked = u328[1].clone();
        v_said = u328[2].clone();
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?) && !rt::truthy(&self::_only_echoes_between(&[v_memory.clone(), v_back.clone()])?) && !rt::truthy(&self::_nothing_but_acknowledgements(&[v_back.clone(), v_memory.clone()])?)) {
            continue 'l327;
        }
        if rt::truthy(&self::_a_new_work(&[v_text.clone(), v_asked.clone()])?) {
            return Ok(V::None);
        }
        if (!rt::is_none(&v_wanted) && !rt::truthy(&crate::memory::narrow::carries(&[v_said.clone(), v_wanted.clone()])?)) {
            continue 'l327;
        }
        v_nothing_more = V::Bool(false);
        if rt::truthy(&v_more) {
            let w329 = self::_another_part(&[v_said.clone(), v_memory.clone()])?;
            let u329 = rt::unpack(&w329, 2)?;
            v_part = u329[0].clone();
            v_doing = u329[1].clone();
            if rt::truthy(&v_part) {
                v_leads = if rt::truthy(&v_doing) { rt::g(n::G_NEXT_LEADS) } else { rt::g(n::G_ALSO_LEADS) };
                return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_text.clone()])?, "format", &[], &[("step", rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?)])?])?);
            }
        }
        if (rt::truthy(&v_tried) && !rt::truthy(&rt::method(&rt::g(n::G_QUESTION_MORE), "search", &[v_tried.clone()], &[])?) && (rt::truthy(&self::_tried(&[v_tried.clone()])?) || rt::truthy(&self::_a_step_done(&[v_tried.clone(), v_said.clone()])?))) {
            v_later = self::_later_part(&[v_tried.clone(), v_said.clone()])?;
            if rt::truthy(&v_later) {
                v_short = self::_short(&[v_later.clone()])?;
                return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[self::_the_lead_for(&[v_text.clone(), v_short.clone()])?, v_short.clone(), v_memory.clone(), v_text.clone()])?, v_short.clone()])?])?);
            }
            if !rt::truthy(&self::a_more_ask(&[v_text.clone()])?) {
                continue 'l327;
            }
        }
        if rt::truthy(&self::a_more_ask(&[v_text.clone()])?) {
            v_step = self::_the_next_step(&[v_said.clone(), v_memory.clone()])?;
            if rt::truthy(&v_step) {
                v__wording = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
                return Ok(self::_handed_back(&[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_MORE_LEADS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("step", v__wording.clone())])?])?);
            }
            v_nothing_more = V::Bool(true);
        }
        if rt::truthy(&self::asks_for_the_move(&[v_text.clone()])?) {
            v_step = self::_the_first_step(&[v_said.clone()])?;
            if (rt::truthy(&v_step) && !rt::truthy(&self::_handed_back_already(&[v_step.clone(), v_memory.clone()])?) && !rt::truthy(&self::_they_say_they_tried(&[v_step.clone(), v_memory.clone()])?)) {
                v__wording = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
                return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[self::_leads_for(&[v_text.clone()])?, v__wording.clone(), v_memory.clone(), v_text.clone()])?, v__wording.clone()])?])?);
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_MOVE_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&v_put_right) || rt::truthy(&rt::method(&rt::g(n::G_AND_NOW), "match", &[{ let o330 = v_text.clone(); if rt::truthy(&o330) { o330 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
            v_step = self::_a_move(&[v_said.clone(), V::Bool(false)])?;
            if (rt::is_none(&v_step) && rt::truthy(&rt::method(&rt::g(n::G_AT_A_LOSS), "search", &[{ let o331 = v_text.clone(); if rt::truthy(&o331) { o331 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
                v_step = self::_a_conditional_move(&[v_said.clone()])?;
            }
            if (rt::truthy(&v_step) && !rt::truthy(&self::_already_repeated(&[v_step.clone(), v_memory.clone()])?) && !rt::truthy(&self::_they_say_they_tried(&[v_step.clone(), v_memory.clone()])?)) {
                v_said = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
                if rt::truthy(&v_put_right) {
                    v_leads = rt::g(n::G_PUT_RIGHT_LEADS);
                } else {
                    v_leads = if rt::truthy(&rt::method(&rt::g(n::G_AT_A_LOSS), "search", &[{ let o332 = v_text.clone(); if rt::truthy(&o332) { o332 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) { rt::g(n::G_LOST_LEADS) } else { self::_leads_for(&[v_text.clone()])? };
                }
                return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[v_leads.clone(), v_said.clone(), v_memory.clone(), v_text.clone()])?, v_said.clone()])?])?);
            }
            if rt::truthy(&v_step) {
                v__wording = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
                return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[self::_the_lead_for(&[v_text.clone(), v_step.clone()])?, v__wording.clone(), v_memory.clone(), v_text.clone()])?, v__wording.clone()])?])?);
            }
        }
        if (rt::truthy(&v_more) && !rt::truthy(&self::a_more_ask(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&v_nothing_more) {
            return Ok(V::None);
        }
        v_short = self::_short(&[v_said.clone()])?;
        if (rt::truthy(&v_short) && !rt::truthy(&self::_already_repeated(&[v_short.clone(), v_memory.clone()])?)) {
            v_leads = if rt::truthy(&self::_a_bare_ask(&[v_text.clone()])?) { rt::g(n::G_SAY_AGAIN_LEADS) } else { self::_the_lead_for(&[v_text.clone(), v_short.clone()])? };
            return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[v_leads.clone(), v_short.clone(), v_memory.clone(), v_text.clone()])?, v_short.clone()])?])?);
        }
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the knowledge base has an idea of its own for this ask, rather than the answer again.
///
/// The entries are asked the way the turn asks them - their own `respond`, on a copy of the
/// memory so a probe claims nothing - and a reply that restates the answer in hand (`Same answer,
/// and it covers this: ...`, `Nothing separate for suggest - it is the same advice: ...`) is not
/// an idea, so it leaves the line to this reader. A reply with something new in it is the better
/// answer by a long way, and this reader steps aside for it.
///
/// The lookup is guarded against coming back into itself: `respond` asks this module whether the
/// line is a repeat of the answer, and without the guard that question would return here.
pub fn _an_entry_answers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_opening = V::Undef;
    if rt::truthy(&rt::index(&rt::g(n::G__AN_ENTRY_IS_LOOKING), &V::Int(0))?) {
        return Ok(V::Bool(false));
    }
    let w333 = V::Bool(true);
    rt::set_index(&rt::g(n::G__AN_ENTRY_IS_LOOKING), &V::Int(0), w333)?;
    let f334: Result<Option<V>, rt::Exc> = 't334: {
        let r335: Result<(), rt::Exc> = 't335: {
            let _ = rt::tr!('t335, rt::import_from(crate::modules::ID, "answers"));
            v_reply = rt::tr!('t335, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[rt::str(&{ let o336 = v_text.clone(); if rt::truthy(&o336) { o336 } else { rt::k(K + 0 /*  */).clone() } }), rt::tr!('t335, rt::b(B::dict, &[{ let o338 = v_memory.clone(); if rt::truthy(&o338) { o338 } else { V::dict(rt::Dict::default()) } }], &[]))], &[]));
            Ok(())
        };
        if let Err(e335) = r335 {
            {
                break 't334 Ok(Some(V::Bool(false)));
            }
        }
        Ok(None)
    };
    let w339 = V::Bool(false);
    rt::set_index(&rt::g(n::G__AN_ENTRY_IS_LOOKING), &V::Int(0), w339)?;
    match f334 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    v_said = self::_words(&[v_reply.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { V::list({ let mut l340: Vec<V> = Vec::new();
    for x341 in rt::iter(&{ let o342 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o342) { o342 } else { V::list(vec![]) } })? {
    let v_t = x341;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l340.push(v_t.clone());
    }
l340 }) } else { V::list(vec![]) };
    v_opening = rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&self::_words(&[if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))? } else { rt::k(K + 0 /*  */).clone() }])?, &V::None, &V::Int(8), &V::None)?], &[])?;
    if (rt::truthy(&v_opening) && rt::contains(&rt::method(rt::k(K + 16 /*   */), "join", &[v_said.clone()], &[])?, &v_opening)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__an_entry_answers_it: rt::Sig = rt::Sig { name: "_an_entry_answers_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of a line, lowercased, in order: enough to see one line inside another.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o343 = v_text.clone(); if rt::truthy(&o343) { o343 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is one word asking to hear the last answer again.
pub fn _a_bare_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_BARE_ASK), "match", &[rt::strip(&rt::str(&{ let o344 = v_text.clone(); if rt::truthy(&o344) { o344 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_BARE_ASK_NEEDS_A_QUESTION), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 65 /* word */).clone()], &[])?)?)? && !rt::contains(&rt::str(&{ let o345 = v_text.clone(); if rt::truthy(&o345) { o345 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 11 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_bare_ask: rt::Sig = rt::Sig { name: "_a_bare_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A lead with the step in it, and one full stop at the end.
///
/// Every lead ends the step with its own "." ("One thing to do first: {step}."), and a step that
/// already ended a sentence carries one too: "One thing to do first: Quick: tuna pasta in 15 ...
/// for 30 minutes.." is the same sentence closed twice.
pub fn _a_lead_and_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::str(&{ let o346 = v_step.clone(); if rt::truthy(&o346) { o346 } else { rt::k(K + 0 /*  */).clone() } }), "rstrip", &[], &[])?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 66 /* \\.{2,}$ */).clone(), rt::k(K + 54 /* . */).clone(), rt::b(B::re_sub, &[rt::k(K + 67 /* \\.\\.\\s+ */).clone(), rt::k(K + 68 /* .  */).clone(), rt::method(&v_lead, "format", &[], &[("step", v_said.clone()), ("said", v_said.clone())])?], &[])?], &[])?);
}
static SIG__a_lead_and_a_step: rt::Sig = rt::Sig { name: "_a_lead_and_a_step", params: &["lead", "step"], positional: 2, vararg: false, kwarg: false };

/// Which set of leads this line gets.
///
/// "That's the one:" and "You've got it:" say the person agreed to something. A line that says
/// they do not know what to do has agreed to nothing, so it takes the leads written for it, the
/// ones that just start them off. Without this, "i am thinking of leaving my husband" then "i
/// dont know what to do" was handed "That's the one: Before you decide anything...", which
/// answers a question nobody asked.
pub fn _the_lead_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_leads = V::Undef;
    v_leads = if rt::truthy(&rt::method(&rt::g(n::G_AT_A_LOSS), "search", &[rt::str(&{ let o347 = v_text.clone(); if rt::truthy(&o347) { o347 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) { rt::g(n::G_LOST_LEADS) } else { rt::g(n::G_LEADS) };
    if rt::truthy(&rt::method(&rt::g(n::G_A_COUNT_OF_MORE_THAN_ONE), "match", &[rt::str(&{ let o348 = v_step.clone(); if rt::truthy(&o348) { o348 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        v_leads = { let o349 = V::tuple({ let mut l350: Vec<V> = Vec::new();
        for x351 in rt::iter(&v_leads)? {
        let v_lead = x351;
        if !!rt::contains(&rt::lower(&v_lead)?, rt::k(K + 69 /* one thing */))? { continue; }
        l350.push(v_lead.clone());
        }
l350 }); if rt::truthy(&o349) { o349 } else { v_leads.clone() } };
    }
    return Ok(v_leads.clone());
}
static SIG__the_lead_for: rt::Sig = rt::Sig { name: "_the_lead_for", params: &["text", "step"], positional: 2, vararg: false, kwarg: false };

/// The words of a line that name something, in the spelling the two sides can be compared in.
pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t352 = rt::Set::default();
    for x353 in rt::iter(&crate::memory::topics::words(&[{ let o354 = v_text.clone(); if rt::truthy(&o354) { o354 } else { rt::k(K + 0 /*  */).clone() } }])?)? {
    let v_w = x353;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))?) { continue; }
    let y352 = v_w.clone();
    rt::set_put(&mut t352, y352)?;
    }
t352 }));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a complaint about the thing still in play, not a fact about it.
///
/// "i cant get my kids to eat veg" is followed by "theyre 4 and 7", and "my dog ate half a bar of
/// dark chocolate" by "he's a labrador, about 30 kilos": both are the person handing over what
/// the bot asked for, and "Got it - they're 4 and 7" is exactly right. The advice handed back
/// instead answers a complaint they did not make. So the line has to say something is still
/// going wrong ("cant", "keeps", "still", "worse") before the answer's advice comes back.
pub fn _trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TROUBLE), "search", &[{ let o355 = v_text.clone(); if rt::truthy(&o355) { o355 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__trouble: rt::Sig = rt::Sig { name: "_trouble", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a thing as its own that the answer does not mention.
pub fn _a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    let mut v_stems = V::Undef;
    v_named = rt::b(B::set, &[rt::method(&rt::g(n::G_OWNED), "findall", &[rt::lower(&rt::str(&{ let o356 = v_line.clone(); if rt::truthy(&o356) { o356 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o357 = v_said.clone(); if rt::truthy(&o357) { o357 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_stems = V::set({ let mut t358 = rt::Set::default();
    for x359 in rt::iter(&v_words)? {
    let v_w = x359;
    let y358 = rt::method(&v_w, "rstrip", &[rt::k(K + 70 /* s */).clone()], &[])?;
    rt::set_put(&mut t358, y358)?;
    }
t358 });
    return Ok(V::Bool(!{ let mut r360 = false;
    'g360: for x361 in rt::iter(&v_named)? {
    let v_word = x361;
    if (rt::contains(&v_words, &v_word)? || rt::contains(&v_stems, &rt::method(&v_word, "rstrip", &[rt::k(K + 70 /* s */).clone()], &[])?)?) { r360 = true; break 'g360; }
    }
r360 }));
}
static SIG__a_thing_of_its_own: rt::Sig = rt::Sig { name: "_a_thing_of_its_own", params: &["line", "said"], positional: 2, vararg: false, kwarg: false };

/// The rest of a line that opens with a thank-you, or "" when it opens with anything else.
///
/// "cheers. also im skint till friday and theres nothing in the fridge" is a thank-you and then
/// a line about money; "thanks, that helps" is the thank-you and nothing else. The callers use
/// this to read what comes after the courtesy: the knowledge base answers it, and a line that
/// only closes the turn has nothing there to answer.
pub fn after_an_ack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_named = V::Undef;
    v_match = rt::method(&rt::g(n::G_ACK_AND_REST), "match", &[rt::strip(&rt::str(&{ let o362 = v_text.clone(); if rt::truthy(&o362) { o362 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 71 /* rest */).clone()], &[])?, "strip", &[rt::k(K + 72 /*  ,.!?;:-— */).clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 73).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 74 /* for\\b */).clone(), v_rest.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_named = V::list({ let mut l363: Vec<V> = Vec::new();
    for x364 in rt::iter(&crate::memory::topics::words(&[v_rest.clone()])?)? {
    let v_word = x364;
    if !!rt::contains(&rt::g(n::G_CLOSES_THE_TURN), &v_word)? { continue; }
    l363.push(v_word.clone());
    }
l363 });
    return Ok(if rt::ge(&V::int(rt::len(&v_named)?), &V::Int(2))? { v_rest.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG_after_an_ack: rt::Sig = rt::Sig { name: "after_an_ack", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about how they are, not about the thing the answer was about.
///
/// "i lost my job last week" is answered with what to check in the offer, and the next line,
/// "i cant stop crying", is not a question about the offer: handing back "ask for it in writing
/// and don't sign it on the day" reads as if nobody had heard the crying. The feeling words are
/// the ones the fallback already reads a bad week by, so the two cannot drift apart. A line about
/// the trouble following them about (BROODING) is how they are too, even with no feeling word in
/// it: "i keep going over it in my head at 2am" is the part of the evening the answer never
/// spoke to.
pub fn _a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let _ = rt::import_from(crate::compose::fallback::ID, "NEGATIVE_CUES")?;
    if rt::truthy(&rt::method(&rt::g(n::G_BROODING), "search", &[{ let o365 = v_text.clone(); if rt::truthy(&o365) { o365 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[crate::memory::topics::words(&[{ let o366 = v_text.clone(); if rt::truthy(&o366) { o366 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?, &rt::g(crate::compose::fallback::n::G_NEGATIVE_CUES))?));
}
static SIG__a_feeling: rt::Sig = rt::Sig { name: "_a_feeling", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The doing part of a sentence: what follows a short label, and cut to a length that is a
/// reply rather than a paragraph.
///
/// "The fix is what you do in those minutes: do not check the clock, keep the light off, and if
/// you are properly awake after about twenty minutes get up and sit somewhere dim ..." is advice
/// with a label in front of it; on its own the label says nothing about the sleeping, so the part
/// after the colon is what the person gets, with its first letter raised because it now opens
/// the reply.
pub fn _the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_last = V::Undef;
    let w367 = rt::method(&rt::strip(&rt::str(&v_sentence))?, "partition", &[rt::k(K + 24 /* : */).clone()], &[])?;
    let u367 = rt::unpack(&w367, 3)?;
    v_head = u367[0].clone();
    v_sep = u367[1].clone();
    v_rest = u367[2].clone();
    if (rt::truthy(&v_sep) && !rt::truthy(&self::_opens_a_doing(&[v_head.clone()])?) && rt::le(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(12))? && rt::ge(&V::int(rt::len(&rt::strip(&v_rest)?)?), &V::Int(20))?) {
        v_whole = rt::strip(&v_rest)?;
        v_whole = rt::add(&rt::method(&rt::index(&v_whole, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_whole, &V::Int(1), &V::None, &V::None)?)?;
    } else {
        v_whole = rt::strip(&rt::str(&v_sentence))?;
    }
    v_whole = crate::compose::whole::a_whole_cut(&[v_whole.clone(), rt::g(n::G_MOST)])?;
    v_last = rt::method(&v_whole, "rstrip", &[rt::k(K + 75 /* '\"’” */).clone()], &[])?;
    return Ok(if (rt::truthy(&v_whole) && !rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 60).clone()], &[])?)) { rt::add(&v_whole, rt::k(K + 54 /* . */))? } else { v_whole.clone() });
}
static SIG__the_doing: rt::Sig = rt::Sig { name: "_the_doing", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The sentence of an answer that tells them what to do, or None when it tells them nothing.
///
/// "The fix is what you do in those minutes: do not check the clock, keep the light off, and if
/// you are properly awake after about twenty minutes get up ..." is the most of an instruction in
/// that answer, and it is the part a person who says "i cant get back off" can use. A sentence of
/// explanation ("Waking in the night is normal") has nothing to do in it, so it is never picked.
pub fn _the_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_most = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    let mut v_count = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    let p368_0 = rt::k(K + 0 /*  */).clone();
    let p368_1 = V::Int(1);
    v_best = p368_0;
    v_most = p368_1;
    'l372: for x369 in rt::iter(&V::list({ let mut l370: Vec<V> = Vec::new();
    for x371 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x371;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l370.push(rt::strip(&v_p)?);
    }
l370 }))? {
        v_part = x369;
        if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
            continue 'l372;
        }
        v_words = V::list({ let mut l373: Vec<V> = Vec::new();
        for x374 in rt::iter(&rt::split(&rt::lower(&v_part)?)?)? {
        let v_w = x374;
        l373.push(rt::method(&v_w, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?);
        }
l373 });
        v_count = rt::b(B::sum, &[rt::generator({ let mut l375: Vec<V> = Vec::new();
        for x376 in rt::iter(&v_words)? {
        let v_w = x376;
        if !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_w)? { continue; }
        l375.push(V::Int(1));
        }
l375 })], &[])?;
        let z377 = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* \\bdo not\\b|\\bdon'?t\\b */).clone(), v_part.clone(), V::Int(2)], &[])?) { V::Int(1) } else { V::Int(0) };
        rt::iadd(&mut v_count, &z377)?;
        if rt::gt(&v_count, &v_most)? {
            let p378_0 = v_part.clone();
            let p378_1 = v_count.clone();
            v_best = p378_0;
            v_most = p378_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_advice: rt::Sig = rt::Sig { name: "_the_advice", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The step after advice the person says did not work, in the answer's own words, or "".
///
/// A report on the advice is answered by the composer, and its pools say "change one thing
/// instead" - advice to change, which the person in front of it has already done. When the answer
/// itself ends on who to go to if the advice is not enough ("ask a GP", "call a Gas Safe
/// engineer"), that sentence is the next move and it is the one thing left to say. Nothing is
/// invented here: it is the answer's own closing sentence, said once (a step already repeated
/// gets "" and the composer's own line stands).
pub fn the_next_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    'l380: for x379 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w381 = x379;
        let u381 = rt::unpack(&w381, 3)?;
        v_back = u381[0].clone();
        v_asked = u381[1].clone();
        v_said = u381[2].clone();
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l380;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NEXT_STEP_EMERGENCY), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_step = self::_next_step(&[v_said.clone()])?;
        if (rt::truthy(&v_step) && !rt::truthy(&self::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
            v_step = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_TRIED_LEADS), v_memory.clone(), { let o382 = v_text.clone(); if rt::truthy(&o382) { o382 } else { rt::k(K + 0 /*  */).clone() } }])?, "format", &[], &[("step", v_step.clone())])?);
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_next_move: rt::Sig = rt::Sig { name: "the_next_move", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The sentence an answer ends on about who to go to, when the advice alone is not enough.
pub fn _next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentences = V::Undef;
    let mut v_sentence = V::Undef;
    v_sentences = V::list({ let mut l383: Vec<V> = Vec::new();
    for x384 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o385 = v_said.clone(); if rt::truthy(&o385) { o385 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_s = x384;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l383.push(rt::strip(&v_s)?);
    }
l383 });
    'l387: for x386 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_sentences, &V::Int(1), &V::None, &V::None)?], &[])?)? {
        v_sentence = x386;
        if rt::truthy(&rt::method(&rt::g(n::G_NEXT_STEP), "search", &[v_sentence.clone()], &[])?) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__next_step: rt::Sig = rt::Sig { name: "_next_step", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The part of one answer that comes after the step the line says it has tried.
pub fn _later_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tried = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_shared = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_tried_words = V::Undef;
    let mut v_best_i = V::Undef;
    let mut v_most = V::Undef;
    let mut v_i = V::Undef;
    let mut v_part = V::Undef;
    let mut v_count = V::Undef;
    let mut v_later = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_best = V::Undef;
    v_shared = { static SIG: rt::Sig = rt::Sig { name: "shared", params: &["part", "words"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(rt::b(B::sum, &[rt::generator({ let mut l388: Vec<V> = Vec::new();
    for x389 in rt::iter(&self::_content(&[v_part.clone()])?)? {
    let v_w = x389;
    if !{ let mut r390 = false;
    'g390: for x391 in rt::iter(&v_words)? {
    let v_v = x391;
    if (rt::eq(&v_w, &v_v) || (rt::ge(&V::int(rt::len(&v_w)?), &V::Int(5))? && rt::ge(&V::int(rt::len(&v_v)?), &V::Int(5))? && rt::eq(&rt::slice(&v_w, &V::None, &V::Int(5), &V::None)?, &rt::slice(&v_v, &V::None, &V::Int(5), &V::None)?))) { r390 = true; break 'g390; }
    }
r390 } { continue; }
    l388.push(V::Int(1));
    }
l388 })], &[])?);
}) };
    v_parts = V::list({ let mut l392: Vec<V> = Vec::new();
    for x393 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x393;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l392.push(rt::strip(&v_p)?);
    }
l392 });
    v_tried_words = self::_content(&[v_tried.clone()])?;
    let p394_0 = V::Int(-1);
    let p394_1 = V::Int(0);
    v_best_i = p394_0;
    v_most = p394_1;
    'l396: for x395 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w397 = x395;
        let u397 = rt::unpack(&w397, 2)?;
        v_i = u397[0].clone();
        v_part = u397[1].clone();
        v_count = rt::call(&v_shared.clone(), &[v_part.clone(), v_tried_words.clone()], &[])?;
        if rt::gt(&v_count, &v_most)? {
            let p398_0 = v_i.clone();
            let p398_1 = v_count.clone();
            v_best_i = p398_0;
            v_most = p398_1;
        }
    }
    if rt::ge(&v_best_i, &V::Int(0))? {
        v_later = V::list(vec![]);
        'l400: for x399 in rt::iter(&rt::slice(&v_parts, &rt::add(&v_best_i, &V::Int(1))?, &V::None, &V::None)?)? {
            v_part = x399;
            if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
                continue 'l400;
            }
            if rt::ge(&rt::call(&v_shared.clone(), &[v_part.clone(), v_tried_words.clone()], &[])?, &v_most)? {
                continue 'l400;
            }
            v_doing = self::_the_doing(&[v_part.clone()])?;
            if rt::ge(&V::int(rt::len(&v_doing)?), &V::Int(25))? {
                let _ = rt::method(&v_later, "append", &[v_doing.clone()], &[])?;
            }
        }
        'l402: for x401 in rt::iter(&v_later)? {
            v_doing = x401;
            if rt::truthy(&self::_opens_a_doing(&[v_doing.clone()])?) {
                return Ok(v_doing.clone());
            }
        }
        return Ok(if rt::truthy(&v_later) { rt::index(&v_later, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() });
    }
    v_best = rt::k(K + 0 /*  */).clone();
    'l404: for x403 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
        v_part = x403;
        if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
            continue 'l404;
        }
        v_doing = self::_the_doing(&[v_part.clone()])?;
        if rt::ge(&V::int(rt::len(&v_doing)?), &V::Int(25))? {
            v_best = v_doing.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__later_part: rt::Sig = rt::Sig { name: "_later_part", params: &["tried", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether a sentence opens on a doing rather than on its subject.
///
/// "Leaving the door and drawer open between washes is what stops the smell coming back" opens
/// on the habit to keep, and "The wash itself is about two hours" opens on the wash: the first
/// is something to do, the second is how long the thing they just did takes. The test is the
/// first word - an instruction's verb, or the "-ing" form of one, which is how an answer says a
/// step that is a habit rather than a one-off.
pub fn _opens_a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_bare = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_words = rt::split(&rt::method(&rt::str(&v_sentence), "strip", &[rt::k(K + 76 /*  .,:; */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_first = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 77 /* .,;: */).clone()], &[])?;
    if (rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_first)? || rt::contains(&rt::g(n::G_MOVE_VERBS), &v_first)?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 78 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_first)?), &V::Int(4))?) {
        v_stem = rt::slice(&v_first, &V::None, &V::Int(-3), &V::None)?;
        v_bare = V::list(vec![v_stem.clone(), rt::add(&v_stem, rt::k(K + 79 /* e */))?]);
        if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?)) {
            let _ = rt::method(&v_bare, "append", &[rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
        return Ok(V::Bool({ let mut r405 = false;
        'g405: for x406 in rt::iter(&v_bare)? {
        let v_candidate = x406;
        if rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_candidate)? { r405 = true; break 'g405; }
        }
r405 }));
    }
    return Ok(V::Bool(false));
}
static SIG__opens_a_doing: rt::Sig = rt::Sig { name: "_opens_a_doing", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The later part of the last answer that is not the step they have just tried.
///
/// "my sourdough is flat" / "i tried the starter and it still flopped" used to stand down to a
/// filler, but the answer's last sentence is the next diagnosis, not the step they tried. The
/// same is true of "ive tried the filter and the drawer": the answer's later sentence - leave the
/// door open - is what is left to do. Only a later sentence qualifies: a one-sentence answer has
/// no next step to hand back.
pub fn _the_untried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tried = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_back = V::Undef;
    let mut v__question = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    'l408: for x407 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w409 = x407;
        let u409 = rt::unpack(&w409, 3)?;
        v_back = u409[0].clone();
        v__question = u409[1].clone();
        v_said = u409[2].clone();
        if !rt::eq(&v_back, &V::Int(1)) {
            return Ok(V::None);
        }
        v_best = self::_later_part(&[v_tried.clone(), v_said.clone()])?;
        if (rt::truthy(&v_best) && !rt::truthy(&self::_already_repeated(&[v_best.clone(), v_memory.clone()])?)) {
            return Ok(self::_handed_back(&[v_memory.clone(), v_best.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_untried: rt::Sig = rt::Sig { name: "_the_untried", params: &["tried", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the advice has already been carried out, not that it failed.
pub fn _tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_TRIED), "search", &[{ let o411 = v_text.clone(); if rt::truthy(&o411) { o411 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_TRIED), "search", &[{ let o412 = v_text.clone(); if rt::truthy(&o412) { o412 } else { rt::k(K + 0 /*  */).clone() } }], &[])?))));
}
static SIG__tried: rt::Sig = rt::Sig { name: "_tried", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line carries a word that agrees: "ok so low heat then", "low heat, got it".
///
/// A line that happens to sit inside one sentence of the answer word for word is not always an
/// agreement: "the washer is old" after the dripping tap answer is the person telling the bot
/// something, and saying it back ("Yes - the washer is old.") is the bot parroting them. What
/// makes a line an agreement is the word in it that agrees - ok, so, then, got it, right - so
/// that is what is asked for.
pub fn _says_they_agree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l413: Vec<V> = Vec::new();
    for x414 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x414;
    l413.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 80 /* .,!;:\"' */).clone()], &[])?)?);
    }
l413 });
    if { let mut r415 = false;
    'g415: for x416 in rt::iter(&v_words)? {
    let v_word = x416;
    if rt::contains(&rt::g(n::G_AGREES_ON_ITS_OWN), &v_word)? { r415 = true; break 'g415; }
    }
r415 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AGREES_IN_A_PHRASE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words)?), &V::Int(8))? && rt::truthy(&v_words) && rt::contains(&rt::g(n::G_AGREEMENT_TAIL), &rt::index(&v_words, &V::Int(-1))?)?)));
}
static SIG__says_they_agree: rt::Sig = rt::Sig { name: "_says_they_agree", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words of the line that are the answer's own, in the person's order: "low heat".
///
/// "ok so low heat then" is the answer's sentence with an agreement round it, and the thing the
/// person said is the part of it they named. The agreement words come out, so the reply names the
/// thing rather than repeating the agreement back at them. Every other word stays as they said
/// it, including one with no stem of its own ("same time every day"), because the line has
/// already been matched against the answer and those are the words they chose.
pub fn _the_thing_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    v_kept = V::list(vec![]);
    'l418: for x417 in rt::iter(&rt::split(&v_clean)?)? {
        v_word = x417;
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 80 /* .,!;:\"' */).clone()], &[])?)?;
        if (!rt::truthy(&v_bare) || rt::contains(&rt::g(n::G_AGREEING), &v_bare)?) {
            continue 'l418;
        }
        let _ = rt::method(&v_kept, "append", &[rt::method(&v_word, "strip", &[rt::k(K + 80 /* .,!;:\"' */).clone()], &[])?], &[])?;
    }
    'l419: loop {
        if !(rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? && rt::contains(&rt::bit_or(&rt::g(n::G_BE_FORM), &rt::g(n::G_POINTING_AT))?, &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)?) { break 'l419; }
        v_kept = rt::slice(&v_kept, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_kept) || rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(4))? || rt::contains(&rt::bit_or(&rt::g(n::G_BE_FORM), &rt::g(n::G_POINTING_AT))?, &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_OPENERS), &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 16 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__the_thing_they_named: rt::Sig = rt::Sig { name: "_the_thing_they_named", params: &["clean", "part"], positional: 2, vararg: false, kwarg: false };

/// The confirmation of a thing the person has just said back, or "" for every other line.
///
/// "ok so low heat then" is answered by `carried_on`, but a second agreement - "low heat, got
/// it", a turn later - is answered before that: the answer it agrees with is now two turns back,
/// the lookup reads the named thing as the thing to answer about, and the whole paragraph comes
/// out again, which is the answer the person has just agreed with. The answer modules call this
/// first, the way they call `asks_for_the_same_work`, so the confirmation is what they get.
pub fn agreement_with_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_back = V::Undef;
    let mut v_question = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_part = V::Undef;
    let mut v_count = V::Undef;
    let mut v_named_thing = V::Undef;
    v_clean = rt::strip(&{ let o420 = v_text.clone(); if rt::truthy(&o420) { o420 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_clean.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(20))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORDS_WANTED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_asked = self::_content(&[v_clean.clone()])?;
    if rt::lt(&V::int(rt::len(&v_asked)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l422: for x421 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w423 = x421;
        let u423 = rt::unpack(&w423, 3)?;
        v_back = u423[0].clone();
        v_question = u423[1].clone();
        v_said = u423[2].clone();
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[v_question.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l422;
        }
        let p424_0 = rt::k(K + 0 /*  */).clone();
        let p424_1 = V::Int(0);
        v_best = p424_0;
        v_shared = p424_1;
        'l428: for x425 in rt::iter(&V::list({ let mut l426: Vec<V> = Vec::new();
        for x427 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_said.clone()], &[])?)? {
        let v_p = x427;
        if !rt::truthy(&rt::strip(&v_p)?) { continue; }
        l426.push(rt::strip(&v_p)?);
        }
l426 }))? {
            v_part = x425;
            if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
                continue 'l428;
            }
            v_count = V::int(rt::len(&rt::bit_and(&v_asked, &self::_content(&[v_part.clone()])?)?)?);
            if rt::gt(&v_count, &v_shared)? {
                let p429_0 = v_part.clone();
                let p429_1 = v_count.clone();
                v_best = p429_0;
                v_shared = p429_1;
            }
        }
        if (rt::lt(&v_shared, &V::int(rt::len(&v_asked)?))? || !rt::truthy(&self::_says_they_agree(&[v_clean.clone()])?)) {
            continue 'l422;
        }
        v_named_thing = self::_the_thing_they_named(&[v_clean.clone(), v_best.clone()])?;
        if rt::truthy(&v_named_thing) {
            return Ok(self::_agreed(&[v_named_thing.clone(), v_memory.clone()])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_agreement_with_the_answer: rt::Sig = rt::Sig { name: "agreement_with_the_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The confirmation of a thing the person said back: "Low heat, yes."
///
/// Every line names the thing, so the pool cannot be read out to anybody else, and the answer
/// just given is never one of them.
pub fn _agreed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_up = V::Undef;
    v_low = rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?;
    v_up = rt::add(&rt::method(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&v_up, rt::k(K + 81 /* , yes. */))?, rt::add(&rt::add(rt::k(K + 82 /* Yes —  */), &v_low)?, rt::k(K + 54 /* . */))?, rt::add(&v_up, rt::k(K + 83 /*  it is. */))?, rt::add(&rt::add(rt::k(K + 84 /* That's it:  */), &v_low)?, rt::k(K + 54 /* . */))?, rt::add(&v_up, rt::k(K + 85 /* , that's the main thing. */))?]), v_memory.clone(), v_named.clone()])?);
}
static SIG__agreed: rt::Sig = rt::Sig { name: "_agreed", params: &["named", "memory"], positional: 2, vararg: false, kwarg: false };

/// The base verbs an -ed form could have come from ("topped" -> top, "dried" -> dry).
pub fn _the_stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_base = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o430 = v_word.clone(); if rt::truthy(&o430) { o430 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_out = rt::b(B::set, &[], &[])?;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 86 /* ied */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        let _ = rt::method(&v_out, "add", &[rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 87 /* y */))?], &[])?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 88 /* ed */).clone()], &[])?) {
        v_base = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
        let _ = rt::method(&v_out, "add", &[v_base.clone()], &[])?;
        let _ = rt::method(&v_out, "add", &[rt::add(&v_base, rt::k(K + 79 /* e */))?], &[])?;
        if (rt::gt(&V::int(rt::len(&v_base)?), &V::Int(2))? && rt::eq(&rt::index(&v_base, &V::Int(-1))?, &rt::index(&v_base, &V::Int(-2))?)) {
            let _ = rt::method(&v_out, "add", &[rt::slice(&v_base, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
    } else {
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 89 /* d */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
            let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_stems: rt::Sig = rt::Sig { name: "_the_stems", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The step a word names in the past tense, if it is one an instruction can open on.
pub fn _the_act(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_base = V::Undef;
    let mut v_stem = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_base = rt::get(&rt::g(n::G_IRREGULAR_PAST), &v_word)?;
    if (rt::truthy(&v_base) && (rt::eq_str(&v_base, "do") || rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_base)?)) {
        return Ok(v_base.clone());
    }
    'l432: for x431 in rt::iter(&self::_the_stems(&[v_word.clone()])?)? {
        v_stem = x431;
        if rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &v_stem)? {
            return Ok(v_stem.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_act: rt::Sig = rt::Sig { name: "_the_act", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The thing a past tense was done to, as words to find in the answer; None if it says none.
///
/// "i topped up my phone" is the phone and not the boiler, "i bled my knee" is the knee and not
/// the radiators, so what follows the verb has to be read or the act alone hands back the next
/// step of a job the person never did. A pronoun is not a new thing ("i topped it up"), so it
/// says nothing and the act is left to decide.
pub fn _the_object(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_tail = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_said = V::Undef;
    v_tail = V::list(vec![]);
    'l435: for x433 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::slice(&rt::str(&{ let o434 = v_clean.clone(); if rt::truthy(&o434) { o434 } else { rt::k(K + 0 /*  */).clone() } }), &v_at, &V::None, &V::None)?)?, "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 16 /*   */).clone()], &[])?)?)? {
        v_word = x433;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 91 /*  .;:!?()[]\" */).clone()], &[])?;
        if (!rt::truthy(&v_bare) || rt::contains(&rt::g(n::G_OBJECT_END), &v_bare)?) {
            break 'l435;
        }
        if rt::contains(&rt::g(n::G_STANDS_IN), &v_bare)? {
            return Ok(V::None);
        }
        let _ = rt::method(&v_tail, "append", &[v_bare.clone()], &[])?;
    }
    v_said = rt::freeze({ let mut t436 = rt::Set::default();
    for x437 in rt::iter(&v_tail)? {
    let v_word = x437;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) { continue; }
    let y436 = v_word.clone();
    rt::set_put(&mut t436, y436)?;
    }
t436 });
    return Ok({ let o438 = v_said.clone(); if rt::truthy(&o438) { o438 } else { V::None } });
}
static SIG__the_object: rt::Sig = rt::Sig { name: "_the_object", params: &["clean", "at"], positional: 2, vararg: false, kwarg: false };

/// The steps a line reports having done: the act, and the thing it was done to if it names one.
pub fn _the_steps_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_acts = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_act = V::Undef;
    v_acts = rt::b(B::set, &[], &[])?;
    v_clean = rt::str(&{ let o439 = v_text.clone(); if rt::truthy(&o439) { o439 } else { rt::k(K + 0 /*  */).clone() } });
    'l441: for x440 in rt::iter(&rt::method(&rt::g(n::G_DONE), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x440;
        v_before = rt::slice(&rt::split(&rt::lower(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)?, &V::Int(-3), &V::None, &V::None)?;
        if { let mut r442 = false;
        'g442: for x443 in rt::iter(&v_before)? {
        let v_w = x443;
        if rt::contains(&rt::g(n::G_NO_LONGER_TO_DO), &rt::method(&v_w, "strip", &[rt::k(K + 92 /*  ,.;:!?' */).clone()], &[])?)? { r442 = true; break 'g442; }
        }
r442 } {
            continue 'l441;
        }
        v_act = self::_the_act(&[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 93 /* verb */).clone()], &[])?)?])?;
        if rt::truthy(&v_act) {
            let _ = rt::method(&v_acts, "add", &[V::tuple(vec![v_act.clone(), self::_the_object(&[v_clean.clone(), rt::method(&v_match, "end", &[], &[])?])?])], &[])?;
        }
    }
    return Ok(v_acts.clone());
}
static SIG__the_steps_done: rt::Sig = rt::Sig { name: "_the_steps_done", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer just given is the one that named the step.
pub fn _the_answer_gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_act = a[1].clone();
    let mut v_word = V::Undef;
    'l446: for x444 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&{ let o445 = v_said.clone(); if rt::truthy(&o445) { o445 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 94 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)?)? {
        v_word = x444;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 95 /*  ,.;:!?()[]\" */).clone()], &[])?;
        if (rt::eq(&v_word, &v_act) || rt::contains(&self::_the_stems(&[v_word.clone()])?, &v_act)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_gives: rt::Sig = rt::Sig { name: "_the_answer_gives", params: &["said", "act"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports doing a step of the answer just given.
///
/// The step is the answer's, not the word list's: "i changed the washer already" is a step when
/// the answer said "take the old part to a hardware shop" and not when the chat is about
/// something else. A step named by its object rather than its verb ("i did the hot wash") counts
/// too, and only for the empty verb - "do" is not a step any answer says, so the word that has to
/// be in the answer is the thing done.
pub fn _a_step_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_acts = V::Undef;
    let mut v_given = V::Undef;
    let mut v_act = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_by_object = V::Undef;
    v_acts = self::_the_steps_done(&[v_text.clone()])?;
    if (!rt::truthy(&v_acts) || !rt::truthy(&v_said)) {
        return Ok(V::Bool(false));
    }
    v_given = self::_content(&[v_said.clone()])?;
    'l448: for x447 in rt::iter(&v_acts)? {
        let w449 = x447;
        let u449 = rt::unpack(&w449, 2)?;
        v_act = u449[0].clone();
        v_thing = u449[1].clone();
        v_by_object = V::Bool(rt::eq_str(&v_act, "do"));
        if (!rt::truthy(&v_by_object) && !rt::truthy(&self::_the_answer_gives(&[v_said.clone(), v_act.clone()])?)) {
            continue 'l448;
        }
        if rt::is_none(&v_thing) {
            if !rt::truthy(&v_by_object) {
                return Ok(V::Bool(true));
            }
            continue 'l448;
        }
        if rt::meets(&v_thing, &v_given)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_step_done: rt::Sig = rt::Sig { name: "_a_step_done", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports doing a step of the answer one turn back.
pub fn _the_step_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_back = V::Undef;
    let mut v__question = V::Undef;
    let mut v_said = V::Undef;
    'l451: for x450 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w452 = x450;
        let u452 = rt::unpack(&w452, 3)?;
        v_back = u452[0].clone();
        v__question = u452[1].clone();
        v_said = u452[2].clone();
        return Ok({ let o453 = V::Bool(rt::eq(&v_back, &V::Int(1))); if !rt::truthy(&o453) { o453 } else { self::_a_step_done(&[v_text.clone(), v_said.clone()])? } });
    }
    return Ok(V::Bool(false));
}
static SIG__the_step_just_given: rt::Sig = rt::Sig { name: "_the_step_just_given", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that picks up a detail of the answer just given, or None.
///
/// "ive been waking up at 4 every night" is answered with the advice - the clock, the light, get
/// up after twenty minutes. The next line, "and i honestly cant get back off", names the detail
/// they mean and says nothing the answer does not already cover, so the honest reply is the part
/// of that answer that speaks to it. What it got was "Thanks for telling me - I'm here if you
/// want to dig into any of that", which would fit any message anybody ever sent.
///
/// The rule is narrow on purpose:
/// * the line has to name at least two things of its own, and they have to be in one sentence of
///   the answer, so a line about something else never comes here;
/// * it is a statement, not a question - a question has the modules of its own;
/// * only the answer just given counts, or, a turn older, one the chat is still on;
/// * a part already handed back once is not handed back again.
pub fn carried_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_asked_after = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_which_part = V::Undef;
    let mut v_back = V::Undef;
    let mut v_question = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_part = V::Undef;
    let mut v_count = V::Undef;
    let mut v_named = V::Undef;
    let mut v_doing = V::Undef;
    v_clean = rt::strip(&{ let o454 = v_text.clone(); if rt::truthy(&o454) { o454 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_asked_after = self::without_a_reset(&[v_clean.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_asked_after.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_asked_after.clone()], &[])?)) {
        v_clean = v_asked_after.clone();
    }
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_clean.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(20))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORDS_WANTED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKING_TO_START), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACK_OPENS), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::limits::names_a_limit(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_QUESTION_MORE), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&self::_tried(&[v_clean.clone()])?) || rt::truthy(&self::_the_step_just_given(&[v_clean.clone(), v_memory.clone()])?))) {
        return Ok(self::_the_untried(&[v_clean.clone(), v_memory.clone()])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&{ let o456 = rt::get(&v_memory, rt::k(K + 96 /* understood */))?; if rt::truthy(&o456) { o456 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 97 /* routine */))?) && !rt::truthy(&rt::method(&rt::g(n::G_REJOINDER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_asked = self::_content(&[v_clean.clone()])?;
    if rt::lt(&V::int(rt::len(&v_asked)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l457: Vec<V> = Vec::new();
    for x458 in rt::iter(&{ let o459 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o459) { o459 } else { V::list(vec![]) } })? {
    let v_t = x458;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l457.push(v_t.clone());
    }
l457 });
    v_which_part = self::asks_for_the_move(&[v_text.clone()])?;
    if (rt::truthy(&v_turns) && !rt::truthy(&v_which_part) && rt::truthy(&rt::method(&rt::g(n::G_REFER_BACK), "search", &[rt::str(&{ let o460 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* bot */))?; if rt::truthy(&o460) { o460 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        return Ok(V::None);
    }
    'l462: for x461 in rt::iter(&self::_recent_answers(&[v_memory.clone()])?)? {
        let w463 = x461;
        let u463 = rt::unpack(&w463, 3)?;
        v_back = u463[0].clone();
        v_question = u463[1].clone();
        v_said = u463[2].clone();
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[v_question.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l462;
        }
        let p464_0 = rt::k(K + 0 /*  */).clone();
        let p464_1 = V::Int(0);
        v_best = p464_0;
        v_shared = p464_1;
        'l468: for x465 in rt::iter(&V::list({ let mut l466: Vec<V> = Vec::new();
        for x467 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_said.clone()], &[])?)? {
        let v_p = x467;
        if !rt::truthy(&rt::strip(&v_p)?) { continue; }
        l466.push(rt::strip(&v_p)?);
        }
l466 }))? {
            v_part = x465;
            if (rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_THEM), "search", &[v_part.clone()], &[])?)) {
                continue 'l468;
            }
            v_count = V::int(rt::len(&rt::bit_and(&v_asked, &self::_content(&[v_part.clone()])?)?)?);
            if rt::gt(&v_count, &v_shared)? {
                let p469_0 = v_part.clone();
                let p469_1 = v_count.clone();
                v_best = p469_0;
                v_shared = p469_1;
            }
        }
        if rt::lt(&v_shared, &V::Int(2))? {
            v_best = if (rt::eq(&v_back, &V::Int(1)) && rt::truthy(&self::_trouble(&[v_clean.clone()])?) && !rt::truthy(&self::_a_feeling(&[v_clean.clone()])?) && !rt::truthy(&self::_a_thing_of_its_own(&[v_clean.clone(), v_said.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSES_LIMIT), "search", &[v_clean.clone()], &[])?)) { self::_the_advice(&[v_said.clone()])? } else { rt::k(K + 0 /*  */).clone() };
            if !rt::truthy(&v_best) {
                continue 'l462;
            }
        } else {
            if (rt::ge(&v_shared, &V::int(rt::len(&v_asked)?))? && rt::truthy(&self::_says_they_agree(&[v_clean.clone()])?)) {
                v_named = self::_the_thing_they_named(&[v_clean.clone(), v_best.clone()])?;
                if rt::truthy(&v_named) {
                    return Ok(self::_agreed(&[v_named.clone(), v_memory.clone()])?);
                }
            }
        }
        v_doing = self::_the_doing(&[v_best.clone()])?;
        if (rt::lt(&V::int(rt::len(&v_doing)?), &V::Int(25))? || rt::truthy(&self::_already_repeated(&[v_doing.clone(), v_memory.clone()])?)) {
            continue 'l462;
        }
        return Ok(self::_handed_back(&[v_memory.clone(), v_doing.clone()])?);
    }
    return Ok(V::None);
}
static SIG_carried_on: rt::Sig = rt::Sig { name: "carried_on", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when what is started out *into* is in the line: "start out in gardening".
pub fn _starting_out_names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_found = rt::method(&rt::g(n::G_STARTING_OUT), "search", &[v_line.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    let p470_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p470_1 = { let o471 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o471) { o471 } else { rt::k(K + 0 /*  */).clone() } };
    v_first = p470_0;
    v_second = p470_1;
    if (rt::contains(&rt::g(n::G_STARTING_INTO), &v_first)? || rt::contains(&rt::g(n::G_STARTING_AT), &v_first)?) {
        return Ok(V::Bool((rt::truthy(&v_second) && !rt::contains(&rt::g(n::G_STARTING_BACK), &v_second)?)));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_STARTING_BACK), &v_first)?));
}
static SIG__starting_out_names_a_thing: rt::Sig = rt::Sig { name: "_starting_out_names_a_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// START_ASK for a line that asks which part of the answer to do first, and names no starting.
///
/// "Where do i start", "how do i begin with it" and "what should i do first" lean on the answer
/// in hand. "How do i start running", "how do i start saving", "how do i start learning guitar"
/// and "how do i start out in gardening" name a thing of their own and are answered by the entry
/// for it.
pub fn says_where_to_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_line = rt::str(&{ let o472 = v_text.clone(); if rt::truthy(&o472) { o472 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_START_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_starting_out_names_a_thing(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_STARTING_WHAT), "search", &[v_line.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(rt::lt(&V::int(rt::len(&self::_names_a_thing_of_its_own(&[v_line.clone()])?)?), &V::Int(2))?));
    }
    let p473_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p473_1 = { let o474 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o474) { o474 } else { rt::k(K + 0 /*  */).clone() } };
    v_first = p473_0;
    v_second = p473_1;
    if rt::contains(&rt::g(n::G_STARTING_AT), &v_first)? {
        return Ok(V::Bool((!rt::truthy(&v_second) || rt::contains(&rt::g(n::G_STARTING_BACK), &v_second)?)));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_STARTING_BACK), &v_first)?));
}
static SIG_says_where_to_start: rt::Sig = rt::Sig { name: "says_where_to_start", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for the next part of the answer in hand, said either way.
pub fn a_more_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o475 = v_text.clone(); if rt::truthy(&o475) { o475 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MORE_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IDEAS_ONLY), "match", &[v_said.clone()], &[])?))));
}
static SIG_a_more_ask: rt::Sig = rt::Sig { name: "a_more_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Where a long instruction could end: at a qualifier, or at a bracket that explains it.
///
/// A qualifier that is the last word leaves nothing to cut, and one that is followed by a
/// preposition ("put a bowl under it and turn the water off at the stopcock") is the second half
/// of the phrase rather than its end, so both are passed over.
pub fn _places_to_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_spots = V::Undef;
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    let mut v_index = V::Undef;
    let mut v_char = V::Undef;
    v_spots = V::list(vec![]);
    'l477: for x476 in rt::iter(&rt::method(&rt::g(n::G_QUALIFIER), "finditer", &[v_head.clone()], &[])?)? {
        v_found = x476;
        v_after = rt::split(&rt::strip(&rt::slice(&v_head, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
        if !rt::truthy(&v_after) {
            continue 'l477;
        }
        if rt::contains(&rt::g(n::G_OPENERS), &rt::lower(&rt::index(&v_after, &V::Int(0))?)?)? {
            continue 'l477;
        }
        let _ = rt::method(&v_spots, "append", &[rt::method(&v_found, "start", &[], &[])?], &[])?;
    }
    'l479: for x478 in rt::iter(&rt::b(B::enumerate, &[v_head.clone()], &[])?)? {
        let w480 = x478;
        let u480 = rt::unpack(&w480, 2)?;
        v_index = u480[0].clone();
        v_char = u480[1].clone();
        if (rt::eq_str(&v_char, "(") && rt::contains(&rt::slice(&v_head, &v_index, &V::None, &V::None)?, rt::k(K + 33 /* ) */))?) {
            let _ = rt::method(&v_spots, "append", &[v_index.clone()], &[])?;
        }
    }
    return Ok(rt::b(B::sorted, &[rt::b(B::set, &[v_spots.clone()], &[])?], &[])?);
}
static SIG__places_to_cut: rt::Sig = rt::Sig { name: "_places_to_cut", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// Whether the character at `at` sits inside a bracket that has not closed by then.
pub fn _inside_a_bracket(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    return Ok(V::Bool(rt::gt(&rt::method(&v_text, "count", &[rt::k(K + 32 /* ( */).clone(), V::Int(0), v_at.clone()], &[])?, &rt::method(&v_text, "count", &[rt::k(K + 33 /* ) */).clone(), V::Int(0), v_at.clone()], &[])?)?));
}
static SIG__inside_a_bracket: rt::Sig = rt::Sig { name: "_inside_a_bracket", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// The first item of a list the answer gives after a colon, when no item opens on a verb.
///
/// "The things that work: same wake-up time every day, no caffeine after early afternoon, a cool
/// dark room" is three things to do and not one of them opens on a verb, so a reader that wants
/// the verb first found nothing in it and went on to the next sentence - "ask a GP", which is the
/// last resort at the end of the answer, not the first thing to do.
pub fn _a_list_item(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_items = V::Undef;
    let mut v_first = V::Undef;
    let mut v_words = V::Undef;
    let mut v_verbs = V::Undef;
    if !rt::contains(&v_part, rt::k(K + 24 /* : */))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_lead = rt::index(&rt::method(&v_part, "split", &[rt::k(K + 24 /* : */).clone()], &[])?, &V::Int(0))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_LIST_LEAD), "search", &[v_lead.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_items = rt::slice(&V::list({ let mut l481: Vec<V> = Vec::new();
    for x482 in rt::iter(&self::_pieces(&[v_part.clone()])?)? {
    let v_p = x482;
    l481.push(rt::method(&v_p, "strip", &[rt::k(K + 31 /*  .:; */).clone()], &[])?);
    }
l481 }), &V::Int(1), &V::None, &V::None)?;
    v_items = V::list({ let mut l483: Vec<V> = Vec::new();
    for x484 in rt::iter(&v_items)? {
    let v_p = x484;
    if !rt::truthy(&v_p) { continue; }
    l483.push(v_p.clone());
    }
l483 });
    if rt::lt(&V::int(rt::len(&v_items)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_first = rt::index(&v_items, &V::Int(0))?;
    v_words = rt::split(&v_first)?;
    if !{ let c485_0 = V::Int(3); let c485_1 = V::int(rt::len(&v_words)?); rt::le(&c485_0, &c485_1)? && { let c485_2 = V::Int(8); rt::le(&c485_1, &c485_2)? } } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DOING), "search", &[v_first.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_first.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STEP), "match", &[v_first.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_verbs = rt::bit_or(&rt::b(B::set, &[rt::g(crate::compose::verdict::n::G_IMPERATIVES)], &[])?, &rt::b(B::set, &[rt::g(n::G_MOVE_VERBS)], &[])?)?;
    if { let mut r486 = false;
    'g486: for x487 in rt::iter(&v_words)? {
    let v_word = x487;
    if rt::contains(&v_verbs, &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 98 /* .,!?;:'\" */).clone()], &[])?)?)? { r486 = true; break 'g486; }
    }
r486 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_first.clone());
}
static SIG__a_list_item: rt::Sig = rt::Sig { name: "_a_list_item", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The instructions of one sentence, split at its colons and commas.
///
/// Nothing is split inside a bracket: "turn the boiler off at the wall switch (not at the fuse
/// board, you want the pump to run on for a minute first)" is one instruction with its reason in
/// brackets, and splitting at that comma handed over half of it, bracket still open.
pub fn _pieces(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_marks = V::Undef;
    let mut v_out = V::Undef;
    let mut v_start = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_index = V::Undef;
    let mut v_found = V::Undef;
    let mut v_end = V::Undef;
    let mut v_after = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_at = V::Undef;
    v_marks = V::list({ let mut l488: Vec<V> = Vec::new();
    for x489 in rt::iter(&rt::method(&rt::g(n::G_PIECE_END), "finditer", &[v_part.clone()], &[])?)? {
    let v_f = x489;
    if !!rt::truthy(&self::_inside_a_bracket(&[v_part.clone(), rt::method(&v_f, "start", &[], &[])?])?) { continue; }
    l488.push(v_f.clone());
    }
l488 });
    let p490_0 = V::list(vec![]);
    let p490_1 = V::Int(0);
    let p490_2 = V::Bool(false);
    v_out = p490_0;
    v_start = p490_1;
    v_listed = p490_2;
    'l492: for x491 in rt::iter(&rt::b(B::enumerate, &[v_marks.clone()], &[])?)? {
        let w493 = x491;
        let u493 = rt::unpack(&w493, 2)?;
        v_index = u493[0].clone();
        v_found = u493[1].clone();
        if (rt::eq_str(&rt::strip(&rt::method(&v_found, "group", &[], &[])?)?, ",") && !rt::truthy(&v_listed)) {
            v_end = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_marks)?))? { rt::method(&rt::index(&v_marks, &rt::add(&v_index, &V::Int(1))?)?, "start", &[], &[])? } else { V::int(rt::len(&v_part)?) };
            v_after = rt::method(&rt::slice(&v_part, &rt::method(&v_found, "end", &[], &[])?, &v_end, &V::None)?, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?;
            v_after = rt::b(B::re_sub, &[rt::k(K + 99 /* ^(?:and|then|but|also|so|next|plus)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_after.clone()], &[("flags", V::Int(2))])?;
            if !rt::truthy(&self::_opens_on_a_verb(&[v_after.clone()])?) {
                continue 'l492;
            }
        }
        if (rt::eq_str(&rt::strip(&rt::method(&v_found, "group", &[], &[])?)?, ":") && !rt::truthy(&v_listed)) {
            let w494 = self::_the_colon_tail_kept(&[v_part.clone(), v_marks.clone(), v_index.clone(), v_start.clone(), v_found.clone()])?;
            let u494 = rt::unpack(&w494, 2)?;
            v_keeps = u494[0].clone();
            v_at = u494[1].clone();
            if rt::is_none(&v_keeps) {
                let p495_0 = V::int(rt::len(&v_part)?);
                let p495_1 = V::Bool(true);
                v_start = p495_0;
                v_listed = p495_1;
                continue 'l492;
            }
            if rt::truthy(&v_keeps) {
                if rt::is_none(&v_at) {
                    continue 'l492;
                }
                let _ = rt::method(&v_out, "append", &[v_keeps.clone()], &[])?;
                v_start = v_at.clone();
                v_listed = V::Bool(true);
                continue 'l492;
            }
        }
        let _ = rt::method(&v_out, "append", &[rt::slice(&v_part, &v_start, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?;
        v_start = rt::method(&v_found, "end", &[], &[])?;
        v_listed = { let o496 = v_listed.clone(); if rt::truthy(&o496) { o496 } else { V::Bool(rt::eq_str(&rt::strip(&rt::method(&v_found, "group", &[], &[])?)?, ":")) } };
    }
    let _ = rt::method(&v_out, "append", &[rt::slice(&v_part, &v_start, &V::None, &V::None)?], &[])?;
    return Ok(v_out.clone());
}
static SIG__pieces: rt::Sig = rt::Sig { name: "_pieces", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the colon is the questions to put, not a list of things to try.
pub fn _the_tail_asks_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_marks = a[1].clone();
    let mut v_index = a[2].clone();
    let mut v_found = a[3].clone();
    let mut v_end = V::Undef;
    v_end = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_marks)?))? { rt::method(&rt::index(&v_marks, &rt::add(&v_index, &V::Int(1))?)?, "start", &[], &[])? } else { V::int(rt::len(&v_part)?) };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[rt::method(&rt::slice(&v_part, &rt::method(&v_found, "end", &[], &[])?, &v_end, &V::None)?, "strip", &[rt::k(K + 100 /*  ,;. */).clone()], &[])?], &[])?)));
}
static SIG__the_tail_asks_a_question: rt::Sig = rt::Sig { name: "_the_tail_asks_a_question", params: &["part", "marks", "index", "found"], positional: 4, vararg: false, kwarg: false };

/// The instruction with its colon tail, when the tail belongs to it rather than to a list.
///
/// "Open a lifetime ISA and put a monthly standing order into it: that adds 25%", "start with
/// run-walk: one minute of easy jogging, two minutes of walking", "pick one wake-up time for two
/// weeks, weekends included: the morning light is what sets the clock" - the words before the
/// colon are the whole of the instruction and the colon gives its method or its reason, so
/// cutting there handed over a headline with the part that makes it work gone ("Split your time
/// in three.").
///
/// A colon after a noun phrase still opens a list, and a list is read item by item: "the things
/// that work: same wake-up time every day, no caffeine" has no verb in front of its colon, so
/// this leaves it alone. Returns (the piece to hand over, where the next piece starts) - the
/// piece is "" when the colon splits as before, None when the head only announces a list of
/// things, and the offset is None when the whole of the sentence after it belongs to this
/// instruction.
pub fn _the_colon_tail_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_marks = a[1].clone();
    let mut v_index = a[2].clone();
    let mut v_start = a[3].clone();
    let mut v_found = a[4].clone();
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_later = V::Undef;
    let mut v_first = V::Undef;
    let mut v_piece = V::Undef;
    v_head = rt::method(&rt::slice(&v_part, &v_start, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 42 /*  ,; */).clone()], &[])?;
    if !rt::truthy(&self::_opens_on_a_verb(&[v_head.clone()])?) {
        return Ok(rt::k(K + 101).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TAIL), "search", &[v_head.clone()], &[])?) && !rt::truthy(&self::_the_tail_asks_a_question(&[v_part.clone(), v_marks.clone(), v_index.clone(), v_found.clone()])?)) {
        return Ok(rt::k(K + 102).clone());
    }
    v_tail = rt::slice(&v_part, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::le(&V::int(rt::len(&rt::split(&rt::add(&rt::add(&v_head, rt::k(K + 41 /* :  */))?, &v_tail)?)?)?), &rt::g(n::G_STEP_WITH_ITS_METHOD))? {
        return Ok(V::tuple(vec![rt::add(&rt::add(&v_head, rt::k(K + 41 /* :  */))?, &rt::method(&v_tail, "rstrip", &[rt::k(K + 42 /*  ,; */).clone()], &[])?)?, V::None]));
    }
    'l498: for x497 in rt::iter(&rt::slice(&v_marks, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
        v_later = x497;
        if !rt::contains(rt::k(K + 103), &rt::strip(&rt::method(&v_later, "group", &[], &[])?)?)? {
            continue 'l498;
        }
        v_first = rt::method(&rt::slice(&v_part, &rt::method(&v_found, "end", &[], &[])?, &rt::method(&v_later, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 42 /*  ,; */).clone()], &[])?;
        if !rt::truthy(&v_first) {
            continue 'l498;
        }
        v_piece = rt::add(&rt::add(&v_head, rt::k(K + 41 /* :  */))?, &v_first)?;
        if rt::le(&V::int(rt::len(&rt::split(&v_piece)?)?), &rt::g(n::G_STEP_WITH_ITS_METHOD))? {
            return Ok(V::tuple(vec![v_piece.clone(), rt::method(&v_later, "end", &[], &[])?]));
        }
        return Ok(rt::k(K + 101).clone());
    }
    return Ok(rt::k(K + 101).clone());
}
static SIG__the_colon_tail_kept: rt::Sig = rt::Sig { name: "_the_colon_tail_kept", params: &["part", "marks", "index", "start", "found"], positional: 5, vararg: false, kwarg: false };

/// Whether this clause starts on a verb, which is what makes it an instruction of its own.
pub fn _opens_on_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_words = rt::split(&rt::method(&v_text, "strip", &[rt::k(K + 76 /*  .,:; */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::contains(&rt::g(n::G_MOVE_VERBS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?)));
}
static SIG__opens_on_a_verb: rt::Sig = rt::Sig { name: "_opens_on_a_verb", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every instruction in the answer, in the order the answer gives them.
///
/// `_the_first_step` wants the first one; a "what else can i do" wants the first one that is not
/// the thing the person has just said did not work, so both read the answer through this.
pub fn _the_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_verbs = V::Undef;
    let mut v_part = V::Undef;
    let mut v_found = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_cut_words = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_at = V::Undef;
    let mut v_left = V::Undef;
    let mut v_first_half = V::Undef;
    let mut v_trimmed = V::Undef;
    let mut v_step = V::Undef;
    let mut v_item = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    v_verbs = rt::bit_or(&rt::b(B::frozenset, &[rt::g(crate::compose::verdict::n::G_IMPERATIVES)], &[])?, &rt::b(B::frozenset, &[rt::g(n::G_MOVE_VERBS)], &[])?)?;
    'l502: for x499 in rt::iter(&V::list({ let mut l500: Vec<V> = Vec::new();
    for x501 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x501;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l500.push(rt::strip(&v_p)?);
    }
l500 }))? {
        v_part = x499;
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
            continue 'l502;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CONDITION_CLAUSE), "match", &[v_part.clone()], &[])?) {
            continue 'l502;
        }
        v_found = V::list(vec![]);
        'l504: for x503 in rt::iter(&self::_pieces(&[v_part.clone()])?)? {
            v_piece = x503;
            v_head = rt::method(&v_piece, "strip", &[rt::k(K + 31 /*  .:; */).clone()], &[])?;
            v_head = rt::b(B::re_sub, &[rt::k(K + 99 /* ^(?:and|then|but|also|so|next|plus)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_head.clone()], &[("flags", V::Int(2))])?;
            if (!rt::truthy(&v_head) || rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_head.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STEP), "match", &[v_head.clone()], &[])?)) {
                continue 'l504;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_MENU), "search", &[v_head.clone()], &[])?) {
                continue 'l504;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_DECLARATIVE), "match", &[v_head.clone()], &[])?) {
                continue 'l504;
            }
            if (rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTIONS_THAT_ARE_NOT_STEPS), "match", &[v_head.clone()], &[])?)) {
                continue 'l504;
            }
            v_words = rt::split(&v_head)?;
            if rt::contains(&v_head, rt::k(K + 24 /* : */))? {
                let p505_0 = rt::g(n::G_STEP_WITH_ITS_METHOD);
                let p505_1 = rt::g(n::G_STEP_WITH_ITS_METHOD);
                v_limit = p505_0;
                v_cut_words = p505_1;
            } else {
                let p506_0 = rt::g(n::G_STEP_WORDS);
                let p506_1 = rt::g(n::G_CUT_WORDS);
                v_limit = p506_0;
                v_cut_words = p506_1;
            }
            if (rt::gt(&V::int(rt::len(&v_words)?), &v_cut_words)? && !rt::contains(&rt::g(n::G_NEEDS_COMPLEMENT), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
                v_cut = V::None;
                'l508: for x507 in rt::iter(&self::_places_to_cut(&[v_head.clone()])?)? {
                    v_at = x507;
                    if rt::truthy(&self::_inside_a_bracket(&[v_head.clone(), v_at.clone()])?) {
                        continue 'l508;
                    }
                    v_left = rt::split(&rt::method(&rt::slice(&v_head, &V::None, &v_at, &V::None)?, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?)?;
                    if rt::lt(&V::int(rt::len(&v_left)?), &rt::g(n::G_SHORT_STEP))? {
                        continue 'l508;
                    }
                    if rt::contains(&rt::g(n::G_DANGLING), &rt::lower(&rt::index(&v_left, &V::Int(-1))?)?)? {
                        continue 'l508;
                    }
                    v_cut = v_at.clone();
                    break 'l508;
                }
                if rt::truthy(&v_cut) {
                    v_head = rt::method(&rt::slice(&v_head, &V::None, &v_cut, &V::None)?, "strip", &[rt::k(K + 2 /*  ,;:. */).clone()], &[])?;
                    v_words = rt::split(&v_head)?;
                }
            }
            if !{ let c509_0 = V::Int(3); let c509_1 = V::int(rt::len(&v_words)?); rt::le(&c509_0, &c509_1)? && { let c509_2 = v_limit.clone(); rt::le(&c509_1, &c509_2)? } } {
                v_first_half = self::_the_first_instruction_in_a_long_piece(&[v_head.clone(), v_verbs.clone()])?;
                if rt::is_none(&v_first_half) {
                    continue 'l504;
                }
                let p510_0 = v_first_half.clone();
                let p510_1 = rt::split(&v_first_half)?;
                v_head = p510_0;
                v_words = p510_1;
            }
            if (!rt::contains(&v_verbs, &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? && !rt::truthy(&self::_a_verb_after_a_leading_phrase(&[v_head.clone(), v_verbs.clone()])?)) {
                continue 'l504;
            }
            v_trimmed = rt::b(B::re_sub, &[rt::k(K + 104 /* \\s+(?:first|next)$ */).clone(), rt::k(K + 0 /*  */).clone(), v_head.clone()], &[("flags", V::Int(2))])?;
            if (rt::truthy(&rt::split(&v_trimmed)?) && !rt::contains(&rt::g(n::G_DANGLING), &rt::lower(&rt::index(&rt::split(&v_trimmed)?, &V::Int(-1))?)?)?) {
                v_head = v_trimmed.clone();
            }
            let _ = rt::method(&v_found, "append", &[rt::add(&rt::lower(&rt::index(&v_head, &V::Int(0))?)?, &rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        }
        'l512: for x511 in rt::iter(&v_found)? {
            v_step = x511;
            yielded.push(v_step.clone());
        }
        if !rt::truthy(&v_found) {
            v_item = self::_a_list_item(&[v_part.clone()])?;
            if rt::truthy(&v_item) {
                yielded.push(rt::add(&rt::lower(&rt::index(&v_item, &V::Int(0))?)?, &rt::slice(&v_item, &V::Int(1), &V::None, &V::None)?)?);
            }
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__the_steps: rt::Sig = rt::Sig { name: "_the_steps", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// One thing out of the answer past the first, which they have not already had or tried.
///
/// "ive tried stretching" then "what else can i do" is a person two things into a list, and the
/// next item is the whole reply: handing back the stretch they just told us did nothing, or the
/// paragraph they are working through, is not.
///
/// The first instruction is skipped: the whole answer was handed over a turn ago, so "what else"
/// asks for what comes after it, and giving the opening sentence back with "there is this one
/// too" in front of it is the same thing said again with a new label.
pub fn _the_next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_steps = V::Undef;
    let mut v_step = V::Undef;
    v_steps = rt::b(B::list, &[self::_the_steps(&[v_said.clone()])?], &[])?;
    'l514: for x513 in rt::iter(&rt::slice(&v_steps, &V::Int(1), &V::None, &V::None)?)? {
        v_step = x513;
        if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_step.clone()], &[])?) {
            continue 'l514;
        }
        if (rt::truthy(&self::_already_repeated(&[v_step.clone(), v_memory.clone()])?) || rt::truthy(&self::_they_say_they_tried(&[v_step.clone(), v_memory.clone()])?)) {
            continue 'l514;
        }
        return Ok(v_step.clone());
    }
    return Ok(V::None);
}
static SIG__the_next_step: rt::Sig = rt::Sig { name: "_the_next_step", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first thing to do in the answer, read more generously than `_a_move`.
///
/// The move reader above is tuned for a line that asks back at the answer generally, so it only
/// takes a verb phrase it recognises and only when the phrase is short. A "where do i start" is
/// a narrower ask, and the entries answer it with verbs that list does not have ("track two
/// weeks of what leaves the account", "run a hot service wash"), so this one takes those verbs
/// and cuts a long instruction at its qualifier: the verb phrase is the step, the rest is detail.
pub fn _the_first_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_step = V::Undef;
    'l516: for x515 in rt::iter(&self::_the_steps(&[v_said.clone()])?)? {
        v_step = x515;
        return Ok(v_step.clone());
    }
    return Ok(V::None);
}
static SIG__the_first_step: rt::Sig = rt::Sig { name: "_the_first_step", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when a how-to question follows a definition of the same thing.
///
/// "what is an apprenticeship" then "how do i get one": the definition answered what the thing
/// is, and the person now asks how to get one, which its own entry answers ("apply to them like
/// jobs, because that is what they are"). Handed the definition back they got its first fact as
/// if it were a step: "Start with this: Pay is at least the apprentice minimum wage"
/// (@blue-hedgehog, @sky-tuna, #6152). A line that only asks back at the answer ("how do i use
/// it", "how do i do that", "where do i start") names no doing of its own, and "can i save it"
/// is answered from the answer by its own reader, so neither comes here.
pub fn _a_new_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o517 = v_text.clone(); if rt::truthy(&o517) { o517 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&self::asks_to_put_it_right(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_IT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_WHAT_IT_IS), "match", &[rt::str(&{ let o518 = v_asked.clone(); if rt::truthy(&o518) { o518 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_doings(&[v_line.clone()])?)));
}
static SIG__a_new_work: rt::Sig = rt::Sig { name: "_a_new_work", params: &["text", "asked"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks which part of the answer to do first, and names no doing of its own.
///
/// "Where do i start", "what should i do first", "where should i begin with this": the whole of
/// the line is the ask, so it is answered from the answer in hand and never by a fresh lookup.
/// "How do i clean it" is not this: it names a doing ("clean") that may be a question of its own
/// and a neighbouring entry answers it well, so the lookup keeps that line and this reader stays
/// out of it.
pub fn asks_which_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o519 = v_text.clone(); if rt::truthy(&o519) { o519 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || rt::truthy(&rt::method(&rt::g(n::G_WORDING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&self::asks_for_the_move(&[v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOW_IT), "search", &[v_line.clone()], &[])?))));
}
static SIG_asks_which_part: rt::Sig = rt::Sig { name: "asks_which_part", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The lead-ins that answer this ask: the thing to do, or the thing to change.
pub fn _leads_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_CHANGE_ASK), "search", &[{ let o520 = v_text.clone(); if rt::truthy(&o520) { o520 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) { rt::g(n::G_CHANGE_LEADS) } else { rt::g(n::G_MOVE_LEADS) });
}
static SIG__leads_for: rt::Sig = rt::Sig { name: "_leads_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One lead out of `leads`, and never one that says what the step's first word says.
///
/// Every lead in these pools marks the step as the first thing, which is the whole point of it -
/// except when the step opens on its own "Start with": then the reply says start twice, and to
/// somebody who asked where to start that reads like a machine that did not hear the question.
/// Only the lead can give way, because the step is the answer's own wording and trimming it is
/// how a step stops being the answer's. A placeholder is not a word of the lead, so it comes out
/// before the lead is read.
pub fn _a_lead_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_leads = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_STEP_SAYS_FIRST), "search", &[rt::strip(&rt::str(&{ let o521 = v_step.clone(); if rt::truthy(&o521) { o521 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
        v_leads = V::tuple({ let mut l522: Vec<V> = Vec::new();
        for x523 in rt::iter(&v_leads)? {
        let v_lead = x523;
        if !!rt::truthy(&rt::method(&rt::g(n::G_LEAD_SAYS_FIRST), "search", &[rt::b(B::re_sub, &[rt::k(K + 105 /* \\{[a-z_]+\\} */).clone(), rt::k(K + 16 /*   */).clone(), v_lead.clone()], &[])?], &[])?) { continue; }
        l522.push(v_lead.clone());
        }
l522 });
        v_leads = { let o524 = v_leads.clone(); if rt::truthy(&o524) { o524 } else { rt::g(n::G_NOW_LEADS) } };
    }
    return Ok(crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_text.clone()])?);
}
static SIG__a_lead_for: rt::Sig = rt::Sig { name: "_a_lead_for", params: &["leads", "step", "memory", "text"], positional: 4, vararg: false, kwarg: false };

/// The first step of the answer just given, when the line is asking which part to do.
///
/// "Where do i start" a turn after the answer has already been on the screen is not a request
/// for the paragraph again: the knowledge base reaches the same entry and frames it "Same as
/// before: <the whole of it>", which tells a person who has just read it nothing. The step is
/// already in the answer, so it is handed over in the answer's own words.
pub fn the_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_step = V::Undef;
    let mut v__wording = V::Undef;
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::asks_for_the_move(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORDING), "search", &[rt::str(&{ let o525 = v_text.clone(); if rt::truthy(&o525) { o525 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 106 /* \\bhow (?:long|much|many|often|far|hot|soon)\\b */).clone(), rt::str(&{ let o526 = v_text.clone(); if rt::truthy(&o526) { o526 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    v_step = self::_the_first_step(&[v_said.clone()])?;
    if (!rt::truthy(&v_step) || rt::truthy(&self::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_they_say_they_tried(&[v_step.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v__wording = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(self::_handed_back(&[v_memory.clone(), self::_a_lead_and_a_step(&[self::_a_lead_for(&[self::_leads_for(&[v_text.clone()])?, v__wording.clone(), v_memory.clone(), v_text.clone()])?, v__wording.clone()])?])?);
}
static SIG_the_move: rt::Sig = rt::Sig { name: "the_move", params: &["text", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when a line just before this one reports having done this very thing.
///
/// The report does not have to be the bare "i tried that" the tried pools read: "ive tried a hot
/// wash already" names the thing it tried, and that is exactly the one the move must not hand
/// back.
pub fn _they_say_they_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shared = V::Undef;
    v_mine = V::set({ let mut t527 = rt::Set::default();
    for x528 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_step)?], &[])?)? {
    let v_word = x528;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    let y527 = v_word.clone();
    rt::set_put(&mut t527, y527)?;
    }
t527 });
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l531: for x529 in rt::iter(&rt::slice(&{ let o530 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o530) { o530 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x529;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l531;
        }
        v_line = rt::lower(&rt::str(&{ let o532 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o532) { o532 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&rt::method(&rt::g(n::G_ATTEMPT), "search", &[v_line.clone()], &[])?) {
            continue 'l531;
        }
        v_said = V::set({ let mut t533 = rt::Set::default();
        for x534 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), v_line.clone()], &[])?)? {
        let v_word = x534;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
        let y533 = v_word.clone();
        rt::set_put(&mut t533, y533)?;
        }
t533 });
        v_shared = rt::bit_and(&v_mine, &v_said)?;
        if (rt::ge(&V::int(rt::len(&v_shared)?), &V::Int(2))? || { let mut r535 = false;
        'g535: for x536 in rt::iter(&v_shared)? {
        let v_word = x536;
        if rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? { r535 = true; break 'g535; }
        }
r535 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__they_say_they_tried: rt::Sig = rt::Sig { name: "_they_say_they_tried", params: &["step", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the last answer that carries the figure this line asks for, or None.
///
/// "how long should i leave it", a turn after the bot said "Wipe it, shake out the port, and
/// leave it in a warm dry place for 24 hours", got the search hedge: the answers machinery goes
/// looking for an entry keyed on this line, and the line names no thing, so nothing is found -
/// while the figure asked for is in the answer already on the screen. The figure is handed back
/// in the answer's own sentence, so the person gets "leave it in a warm dry place for 24 hours"
/// rather than a shrug.
///
/// Narrow on purpose: the line must ask for one kind of figure and name nothing else, the answer
/// must be a knowledge answer from a turn or two ago, and the sentence handed back must carry a
/// figure of the kind asked for.
pub fn the_figure_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_asked = V::Undef;
    let mut v__name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_seen_a_card = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o537 = v_text.clone(); if rt::truthy(&o537) { o537 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_asked = V::None;
    'l539: for x538 in rt::iter(&rt::g(n::G_FIGURE_ASKS))? {
        let w540 = x538;
        let u540 = rt::unpack(&w540, 3)?;
        v__name = u540[0].clone();
        v_ask = u540[1].clone();
        v_figure = u540[2].clone();
        if rt::truthy(&rt::method(&v_ask, "search", &[v_clean.clone()], &[])?) {
            v_asked = V::tuple(vec![v_ask.clone(), v_figure.clone()]);
            break 'l539;
        }
    }
    if rt::is_none(&v_asked) {
        return Ok(V::None);
    }
    let w541 = v_asked.clone();
    let u541 = rt::unpack(&w541, 2)?;
    v_ask = u541[0].clone();
    v_figure = u541[1].clone();
    v_rest = V::list({ let mut l542: Vec<V> = Vec::new();
    for x543 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::method(&v_ask, "sub", &[rt::k(K + 16 /*   */).clone(), v_clean.clone()], &[])?], &[])?)? {
    let v_word = x543;
    if !(!rt::contains(&rt::g(n::G_FIGURE_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_FIGURE_SAYING), &v_word)?) { continue; }
    l542.push(v_word.clone());
    }
l542 });
    if rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_seen_a_card = V::Bool(false);
    'l546: for x544 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&{ let o545 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o545) { o545 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?, V::Int(1)], &[])?)? {
        let w547 = x544;
        let u547 = rt::unpack(&w547, 2)?;
        v_back = u547[0].clone();
        v_turn = u547[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l546;
        }
        if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, "answers") {
            continue 'l546;
        }
        v_said = rt::strip(&rt::str(&{ let o548 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o548) { o548 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
            continue 'l546;
        }
        if (rt::lt(&V::int(rt::len(&v_said)?), &V::Int(50))? && !rt::truthy(&rt::method(&v_figure, "search", &[v_said.clone()], &[])?)) {
            continue 'l546;
        }
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&self::_about_the_same_thing(&[rt::str(&{ let o549 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o549) { o549 } else { rt::k(K + 0 /*  */).clone() } }), v_said.clone(), v_memory.clone()])?)) {
            continue 'l546;
        }
        'l551: for x550 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
            v_part = x550;
            v_part = rt::method(&rt::strip(&v_part)?, "rstrip", &[rt::k(K + 107 /*  ; */).clone()], &[])?;
            if (rt::truthy(&v_part) && rt::truthy(&rt::method(&v_figure, "search", &[v_part.clone()], &[])?) && !rt::truthy(&self::_already_repeated(&[v_part.clone(), v_memory.clone()])?)) {
                return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?, &if rt::contains(rt::k(K + 52 /* .!? */), &rt::slice(&v_part, &V::Int(-1), &V::None, &V::None)?)? { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 54 /* . */).clone() })?);
            }
        }
    }
    return Ok(V::None);
}
static SIG_the_figure_asked: rt::Sig = rt::Sig { name: "the_figure_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words the entry behind an answer was keyed on, or an empty set.
///
/// `memory["entry_answers"]` keeps the keys of every card this chat was given, and a follow-up
/// can be about the card without using a word of the card's own sentences: "where do i start"
/// after a card on sorting out money says nothing about money, and the card's keys do.
pub fn _the_keys_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    v_head = rt::slice(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o552 = v_said.clone(); if rt::truthy(&o552) { o552 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, &V::None, &V::Int(60), &V::None)?;
    'l557: for x553 in rt::iter(&{ let o554 = rt::get(&{ let o556 = v_memory.clone(); if rt::truthy(&o556) { o556 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 108 /* entry_answers */))?; if rt::truthy(&o554) { o554 } else { rt::k(K + 13).clone() } })? {
        v_record = x553;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l557;
        }
        v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o558 = rt::get(&v_record, rt::k(K + 12 /* text */))?; if rt::truthy(&o558) { o558 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_text) && rt::eq(&rt::slice(&v_text, &V::None, &V::Int(60), &V::None)?, &v_head)) {
            return Ok(V::set({ let mut t559 = rt::Set::default();
            for x560 in rt::iter(&{ let o561 = rt::get(&v_record, rt::k(K + 64 /* keys */))?; if rt::truthy(&o561) { o561 } else { rt::k(K + 13).clone() } })? {
            let v_key = x560;
            let y559 = rt::lower(&rt::str(&v_key))?;
            rt::set_put(&mut t559, y559)?;
            }
t559 }));
        }
    }
    return Ok(rt::b(B::set, &[], &[])?);
}
static SIG__the_keys_of: rt::Sig = rt::Sig { name: "_the_keys_of", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reply is one of the bot's own ways of not answering this turn.
///
/// The composer has a handful of lines for a question it cannot take on: the search hedge, the
/// note that there is nothing to stand behind, "two goes at the same thing is enough", "that is
/// in the answer above", "tell me what you've got so far". All of them are the right reply when
/// there is nothing else to say, and all of them are the wrong reply when the card on the screen
/// already says part of the answer, which is what `the_part_asked` and `what_it_knows` are for.
pub fn answers_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::ID, "verdict")?;
    if (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_SAME_AGAIN), rt::g(crate::compose::fallback::n::G_HELP_ALREADY), rt::g(crate::compose::fallback::n::G_TIPS_LINES), rt::g(crate::compose::fallback::n::G_TIPS_THING), rt::g(crate::compose::fallback::n::G_TRIED_NO_CHANGE_ELSEWHERE), rt::g(crate::compose::verdict::n::G_ALL_OF_IT_LINES)])])?);
}
static SIG_answers_nothing: rt::Sig = rt::Sig { name: "answers_nothing", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the bot has already told them to be seen today - 111, A&E, a GP, a vet.
///
/// A follow-up after that is about everything else, and the card's own sentence put in front of
/// the advice again reads as the bot talking over what it just said.
pub fn the_advice_was_to_get_seen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "stuck")?;
    return Ok(crate::memory::stuck::the_advice_was_to_get_seen(&[v_memory.clone()])?);
}
static SIG_the_advice_was_to_get_seen: rt::Sig = rt::Sig { name: "the_advice_was_to_get_seen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence of a card in hand that answers this follow-up, or None.
///
/// "is the food still ok", two turns after the bot's answer about a freezer door, got "A quick
/// search online will get you a solid answer": the answers machinery looks for an entry keyed on
/// this line, finds none, and the card that would answer it is already on the screen. So the
/// sentence of that card which says what is safe, or which step has to be done, or the step it
/// says to take first, is handed back in the card's own words.
///
/// Narrow on purpose. The ask has to be one of the three kinds above, the answer has to be a
/// knowledge card from the last few turns, and the card has to be about the thing the line names
/// or about the thing the chat is still on. Nothing is invented: the sentence is the bot's own.
pub fn the_part_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_asked_words = V::Undef;
    let mut v__name2 = V::Undef;
    let mut v_ask2 = V::Undef;
    let mut v__mark2 = V::Undef;
    let mut v_found = V::Undef;
    let mut v__step = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_still = V::Undef;
    let mut v_doing_words = V::Undef;
    let mut v_seen_a_card = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_on_the_card = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o562 = v_text.clone(); if rt::truthy(&o562) { o562 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_kind = V::None;
    'l564: for x563 in rt::iter(&rt::g(n::G_PART_ASKS))? {
        let w565 = x563;
        let u565 = rt::unpack(&w565, 3)?;
        v_name = u565[0].clone();
        v_ask = u565[1].clone();
        v_mark = u565[2].clone();
        if rt::truthy(&rt::method(&v_ask, "search", &[v_clean.clone()], &[])?) {
            v_kind = V::tuple(vec![v_name.clone(), v_mark.clone()]);
            break 'l564;
        }
    }
    if rt::is_none(&v_kind) {
        return Ok(V::None);
    }
    let w566 = v_kind.clone();
    let u566 = rt::unpack(&w566, 2)?;
    v_name = u566[0].clone();
    v_mark = u566[1].clone();
    if (rt::eq_str(&v_name, "move") && !rt::truthy(&self::_whether_to(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_asked_words = crate::memory::topics::words(&[v_clean.clone()])?;
    if rt::eq_str(&v_name, "move") {
        'l568: for x567 in rt::iter(&rt::g(n::G_PART_ASKS))? {
            let w569 = x567;
            let u569 = rt::unpack(&w569, 3)?;
            v__name2 = u569[0].clone();
            v_ask2 = u569[1].clone();
            v__mark2 = u569[2].clone();
            if rt::is_none(&v__mark2) {
                continue 'l568;
            }
            v_found = rt::method(&v_ask2, "search", &[v_clean.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l568;
            }
            v_asked_words = V::list({ let mut l570: Vec<V> = Vec::new();
            for x571 in rt::iter(&v_asked_words)? {
            let v_word = x571;
            if !!rt::contains(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?, &v_word)? { continue; }
            l570.push(v_word.clone());
            }
l570 });
            break 'l568;
        }
    }
    if rt::eq_str(&v_name, "move") {
        v__step = self::_whether_to(&[v_clean.clone()])?;
        if !rt::truthy(&rt::slice(&V::list({ let mut l572: Vec<V> = Vec::new();
        for x573 in rt::iter(&rt::slice(&rt::split(&v__step)?, &V::Int(2), &V::None, &V::None)?)? {
        let v_word = x573;
        if !!rt::contains(&rt::g(n::G_PART_STAND_INS), &v_word)? { continue; }
        l572.push(v_word.clone());
        }
l572 }), &V::Int(1), &V::None, &V::None)?) {
            return Ok(V::None);
        }
    }
    v_asked = V::list({ let mut l574: Vec<V> = Vec::new();
    for x575 in rt::iter(&v_asked_words)? {
    let v_word = x575;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_ASK), &v_word)? && !rt::contains(&rt::g(n::G_ASK_VERB), &v_word)? && !rt::contains(&rt::g(n::G_TIME), &v_word)? && !rt::contains(&rt::g(n::G_FILLER), &v_word)? && !rt::contains(&rt::g(n::G_SELF), &v_word)? && !rt::contains(&rt::g(n::G_PART_STAND_INS), &v_word)?) { continue; }
    l574.push(v_word.clone());
    }
l574 });
    v_doing = rt::k(K + 0 /*  */).clone();
    v_still = rt::method(&rt::g(n::G_STILL_ASKS), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_still) {
        v_doing_words = rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::method(&v_still, "group", &[rt::k(K + 71 /* rest */).clone()], &[])?], &[])?;
        if rt::truthy(&v_doing_words) {
            v_doing = self::_a_stem(&[rt::index(&v_doing_words, &V::Int(0))?])?;
        }
    }
    v_seen_a_card = V::Bool(false);
    'l578: for x576 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&{ let o577 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o577) { o577 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?, V::Int(1)], &[])?)? {
        let w579 = x576;
        let u579 = rt::unpack(&w579, 2)?;
        v_back = u579[0].clone();
        v_turn = u579[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l578;
        }
        if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, "answers") {
            continue 'l578;
        }
        v_said = rt::strip(&rt::str(&{ let o580 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o580) { o580 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
            continue 'l578;
        }
        if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(50))? {
            continue 'l578;
        }
        v_keys = self::_the_keys_of(&[v_said.clone(), v_memory.clone()])?;
        v_on_the_card = V::Bool((rt::truthy(&v_asked) && rt::meets(&rt::b(B::set, &[v_asked.clone()], &[])?, &v_keys)?));
        if (!rt::truthy(&v_asked) && rt::truthy(&v_seen_a_card)) {
            continue 'l578;
        }
        v_seen_a_card = V::Bool(true);
        if (rt::truthy(&v_asked) && rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&v_on_the_card) && !rt::truthy(&self::_about_the_same_thing(&[rt::str(&{ let o581 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o581) { o581 } else { rt::k(K + 0 /*  */).clone() } }), v_said.clone(), v_memory.clone()])?)) {
            continue 'l578;
        }
        if (!rt::truthy(&v_asked) && rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&rt::call(&rt::g(n::G__the_chat_is_still_on), &[v_said.clone(), v_memory.clone()], &[])?)) {
            continue 'l578;
        }
        'l583: for x582 in rt::iter(&rt::b(B::enumerate, &[self::_sentences(&[v_said.clone()])?], &[])?)? {
            let w584 = x582;
            let u584 = rt::unpack(&w584, 2)?;
            v_index = u584[0].clone();
            v_part = u584[1].clone();
            v_part = rt::method(&rt::strip(&v_part)?, "rstrip", &[rt::k(K + 107 /*  ; */).clone()], &[])?;
            if rt::lt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(4))? {
                continue 'l583;
            }
            if rt::truthy(&rt::method(&rt::lower(&v_part)?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) {
                continue 'l583;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_NOT_ALONE), "match", &[v_part.clone()], &[])?) {
                continue 'l583;
            }
            if rt::eq_str(&v_name, "start") {
                if rt::gt(&v_index, &V::Int(0))? {
                    break 'l583;
                }
            } else {
                if !rt::truthy(&rt::method(&v_mark, "search", &[v_part.clone()], &[])?) {
                    continue 'l583;
                }
                if (rt::truthy(&rt::method(&rt::g(n::G_CONDITION_CLAUSE), "match", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MOVE), "match", &[v_part.clone()], &[])?)) {
                    continue 'l583;
                }
            }
            if (rt::truthy(&v_asked) && !rt::truthy(&v_on_the_card) && !{ let mut r585 = false;
            'g585: for x586 in rt::iter(&v_asked)? {
            let v_word = x586;
            if rt::contains(&rt::lower(&v_part)?, &v_word)? { r585 = true; break 'g585; }
            }
r585 }) {
                continue 'l583;
            }
            if (rt::truthy(&v_doing) && !rt::contains(&V::set({ let mut t587 = rt::Set::default();
            for x588 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_part)?], &[])?)? {
            let v_word = x588;
            let y587 = self::_a_stem(&[v_word.clone()])?;
            rt::set_put(&mut t587, y587)?;
            }
t587 }), &v_doing)?) {
                continue 'l583;
            }
            if rt::truthy(&self::_already_repeated(&[v_part.clone(), v_memory.clone()])?) {
                continue 'l583;
            }
            return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?, &if rt::contains(rt::k(K + 52 /* .!? */), &rt::slice(&v_part, &V::Int(-1), &V::None, &V::None)?)? { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 54 /* . */).clone() })?);
        }
    }
    return Ok(V::None);
}
static SIG_the_part_asked: rt::Sig = rt::Sig { name: "the_part_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The step the line asks about, as "whether to <it>", or "".
///
/// The step has to start with a verb of doing a thing to something, and be short: "should i take
/// her tonight" and "what should i bring" are not asks about a step in hand, and "whether to
/// bring" is not a sentence. Only ever a yes/no about a move on the thing the answer was about.
pub fn _whether_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words_of_it = V::Undef;
    'l590: for x589 in rt::iter(&rt::g(n::G_WHETHER_ASKS))? {
        v_shape = x589;
        v_found = rt::method(&v_shape, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l590;
        }
        v_rest = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 71 /* rest */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 110 /*  ., */).clone()], &[])?;
        v_words_of_it = rt::split(&v_rest)?;
        if (!rt::truthy(&v_words_of_it) || rt::gt(&V::int(rt::len(&v_words_of_it)?), &V::Int(5))?) {
            continue 'l590;
        }
        if !rt::contains(&rt::g(n::G_A_MOVE_WORDS), &rt::index(&v_words_of_it, &V::Int(0))?)? {
            continue 'l590;
        }
        return Ok(rt::add(rt::k(K + 111 /* whether to  */), &v_rest)?);
    }
    'l592: for x591 in rt::iter(&rt::g(n::G_METHOD_ASKS))? {
        v_shape = x591;
        v_found = rt::method(&v_shape, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l592;
        }
        v_rest = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 71 /* rest */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 110 /*  ., */).clone()], &[])?;
        v_words_of_it = rt::split(&v_rest)?;
        if (!rt::truthy(&v_words_of_it) || rt::gt(&V::int(rt::len(&v_words_of_it)?), &V::Int(5))?) {
            continue 'l592;
        }
        if rt::contains(&rt::g(n::G_NOT_A_METHOD), &rt::index(&v_words_of_it, &V::Int(0))?)? {
            continue 'l592;
        }
        return Ok(rt::add(rt::k(K + 112 /* whether to use  */), &v_rest)?);
    }
    v_found = rt::method(&rt::g(n::G_STILL_ASKS), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 113 /* whether  */), &rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 114 /* who */).clone()], &[])?)?)?, rt::k(K + 16 /*   */))?, &rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 115 /* aux */).clone()], &[])?)?)?, rt::k(K + 116 /*  still  */))?, &rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 71 /* rest */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 110 /*  ., */).clone()], &[])?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__whether_to: rt::Sig = rt::Sig { name: "_whether_to", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "preheat" and "preheating" are one word said in two forms.
///
/// The gap this reads is a step the card never covered, and a card that says "about five minutes
/// preheating" has covered "and how long should i preheat it". Comparing the words as typed said
/// it had not, and the reply then told the person the packet knows - about the number the card in
/// front of them had just given.
pub fn _a_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o593 = v_word.clone(); if rt::truthy(&o593) { o593 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l595: for x594 in rt::iter(rt::k(K + 117))? {
        v_suffix = x594;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_suffix)?))?, &V::Int(4))?) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?;
            break 'l595;
        }
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 79 /* e */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__a_stem: rt::Sig = rt::Sig { name: "_a_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the card is the one the chat is still on, not just one it passed through.
///
/// Two things make a card the one in hand. Its words (and the words it is keyed on, because a
/// card written for the person's own line never says them back - "slugs" becomes "them") touch
/// the line just given, or they touch the reply just given, which is how a card stays in hand
/// when the bot has been handing parts of it back. A card four turns back that shares a word with
/// one of the lines in between is a different thing: the child-sleep card came back for a
/// question about putting a shift change in writing, because "my kid is 6" was still in the last
/// three lines. The reply just given there was "Say the one thing that matters first", which is
/// about nothing in that card, and the line just given was about writing it down.
pub fn _the_chat_is_still_on_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_side = V::Undef;
    let mut v_here = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o596 = v_said.clone(); if rt::truthy(&o596) { o596 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    let z597 = V::set({ let mut t598 = rt::Set::default();
    for x599 in rt::iter(&self::_the_keys_of(&[v_said.clone(), v_memory.clone()])?)? {
    let v_word = x599;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    let y598 = v_word.clone();
    rt::set_put(&mut t598, y598)?;
    }
t598 });
    rt::ior(&mut v_words, &z597)?;
    v_words = V::set({ let mut t600 = rt::Set::default();
    for x601 in rt::iter(&v_words)? {
    let v_word = x601;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_word)?) { continue; }
    let y600 = v_word.clone();
    rt::set_put(&mut t600, y600)?;
    }
t600 });
    v_turns = V::list({ let mut l602: Vec<V> = Vec::new();
    for x603 in rt::iter(&{ let o604 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o604) { o604 } else { V::list(vec![]) } })? {
    let v_t = x603;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l602.push(v_t.clone());
    }
l602 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    'l606: for x605 in rt::iter(rt::k(K + 118))? {
        v_side = x605;
        v_here = V::set({ let mut t607 = rt::Set::default();
        for x608 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o609 = rt::get(&v_last, &v_side)?; if rt::truthy(&o609) { o609 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        let v_word = x608;
        if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_word)?) { continue; }
        let y607 = v_word.clone();
        rt::set_put(&mut t607, y607)?;
        }
t607 });
        if rt::meets(&v_words, &v_here)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_is_still_on_2: rt::Sig = rt::Sig { name: "_the_chat_is_still_on", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The one place that settles what an answer in hand does not cover, read off the answer.
///
/// Where the rest of it lives is read off the card's own line, not the ask: "should i keep
/// driving" carries no subject, and the subject of the chat is what the answer was about. The
/// card's own words, and the entries it came from, go in too: a timings card for a roast says
/// "20 minutes per 500g ... a 2kg bird" and names no oven at all, while the entry behind it is
/// keyed on one. Without them the place came from the topic of the turn that asked for the
/// figure - "how long does it take anyway" reads as maths, and the reply offered "a calculator"
/// for whether to cover a chicken with foil.
pub fn _where_the_rest_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turn = a[2].clone();
    let mut v_ask = a[3].clone();
    let mut v_card_words = V::Undef;
    let mut v_needles = V::Undef;
    let mut v_place = V::Undef;
    let mut v_card_read = V::Undef;
    let mut v_card_topic = V::Undef;
    let mut v_ask_topic = V::Undef;
    v_card_words = rt::method(rt::k(K + 16 /*   */), "join", &[rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o610 = v_said.clone(); if rt::truthy(&o610) { o610 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_card_words = rt::strip(&rt::add(&rt::add(&v_card_words, rt::k(K + 16 /*   */))?, &rt::method(rt::k(K + 16 /*   */), "join", &[rt::b(B::sorted, &[self::_the_keys_of(&[v_said.clone(), v_memory.clone()])?], &[])?], &[])?)?)?;
    'l612: for x611 in rt::iter(&rt::g(n::G_WHERE_TO_LOOK_WORDS))? {
        let w613 = x611;
        let u613 = rt::unpack(&w613, 2)?;
        v_needles = u613[0].clone();
        v_place = u613[1].clone();
        if { let mut r614 = false;
        'g614: for x615 in rt::iter(&v_needles)? {
        let v_word = x615;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 119 /* \\b */), &v_word)?, rt::k(K + 119 /* \\b */))?, v_card_words.clone()], &[])?) { r614 = true; break 'g614; }
        }
r614 } {
            return Ok(v_place.clone());
        }
    }
    let r616: Result<(), rt::Exc> = 't616: {
        v_card_read = { let o618 = rt::tr!('t616, crate::understanding::understand(&[rt::str(&{ let o619 = rt::tr!('t616, rt::get(&{ let o621 = v_turn.clone(); if rt::truthy(&o621) { o621 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))); if rt::truthy(&o619) { o619 } else { rt::k(K + 0 /*  */).clone() } }), V::None])); if rt::truthy(&o618) { o618 } else { V::dict(rt::Dict::default()) } };
        v_card_topic = rt::str(&{ let o622 = rt::tr!('t616, rt::get(&v_card_read, rt::k(K + 15 /* topic */))); if rt::truthy(&o622) { o622 } else { rt::k(K + 0 /*  */).clone() } });
        Ok(())
    };
    if let Err(e616) = r616 {
        {
            v_card_topic = rt::k(K + 0 /*  */).clone();
        }
    }
    if rt::truthy(&v_ask) {
        let r623: Result<(), rt::Exc> = 't623: {
            v_ask_topic = rt::str(&{ let o624 = rt::tr!('t623, rt::get(&{ let o626 = rt::tr!('t623, crate::understanding::understand(&[v_ask.clone(), V::None])); if rt::truthy(&o626) { o626 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* topic */))); if rt::truthy(&o624) { o624 } else { rt::k(K + 0 /*  */).clone() } });
            Ok(())
        };
        if let Err(e623) = r623 {
            {
                v_ask_topic = rt::k(K + 0 /*  */).clone();
            }
        }
        if (rt::truthy(&v_card_topic) && rt::truthy(&v_ask_topic) && !rt::eq(&v_card_topic, &v_ask_topic)) {
            return Ok(rt::g(n::G_WHERE_TO_LOOK_DEFAULT));
        }
    }
    return Ok(rt::method(&rt::g(n::G_WHERE_TO_LOOK), "get", &[v_card_topic.clone(), rt::g(n::G_WHERE_TO_LOOK_DEFAULT)], &[])?);
}
static SIG__where_the_rest_is: rt::Sig = rt::Sig { name: "_where_the_rest_is", params: &["said", "memory", "turn", "ask"], positional: 4, vararg: false, kwarg: false };

/// What the answer in hand does know, when the follow-up asks something it never covered.
///
/// "how do i soft boil an egg" is answered with the timings, and the follow-up "do i need to
/// prick them" met "That's beyond what I know well, sorry. Searching for it will turn up better
/// sources" - as if the chat had not already answered half of it. The card is still on the
/// screen and the part of it that matters here is still true, so it comes back in the card's own
/// words, and the bit the card does not cover is named as a gap with the one place that knows it.
/// A search on its own is not a reply; this gives what the bot can, and only then points on.
///
/// Narrow on purpose. The card has to be a knowledge card from the last few turns, the ask has
/// to be a yes/no about a step, and the step has to be one the card never mentions - where the
/// card does name it, the answer is already there and `the_part_asked` hands it back instead.
pub fn what_it_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_whether = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_seen_a_card = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_on_the_card = V::Undef;
    let mut v_named = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    let mut v_first_card = V::Undef;
    let mut v_move_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_look = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o627 = v_text.clone(); if rt::truthy(&o627) { o627 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 120 /*  ?!. */).clone()], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_whether = self::_whether_to(&[v_clean.clone()])?;
    if !rt::truthy(&v_whether) {
        return Ok(V::None);
    }
    v_asked = V::list({ let mut l628: Vec<V> = Vec::new();
    for x629 in rt::iter(&crate::memory::topics::words(&[rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&rt::split(&v_whether)?, &V::Int(2), &V::None, &V::None)?], &[])?])?)? {
    let v_word = x629;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_ASK), &v_word)? && !rt::contains(&rt::g(n::G_ASK_VERB), &v_word)? && !rt::contains(&rt::g(n::G_TIME), &v_word)? && !rt::contains(&rt::g(n::G_FILLER), &v_word)? && !rt::contains(&rt::g(n::G_SELF), &v_word)? && !rt::contains(&rt::g(n::G_PART_STAND_INS), &v_word)?) { continue; }
    l628.push(v_word.clone());
    }
l628 });
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_seen_a_card = V::Bool(false);
    v_gap = rt::k(K + 0 /*  */).clone();
    'l632: for x630 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&{ let o631 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o631) { o631 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?, V::Int(1)], &[])?)? {
        let w633 = x630;
        let u633 = rt::unpack(&w633, 2)?;
        v_back = u633[0].clone();
        v_turn = u633[1].clone();
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::eq_str(&rt::get(&v_turn, rt::k(K + 9 /* module */))?, "answers")) {
            continue 'l632;
        }
        v_said = rt::strip(&rt::str(&{ let o634 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o634) { o634 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
            continue 'l632;
        }
        if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(50))? {
            continue 'l632;
        }
        if rt::meets(&rt::b(B::set, &[v_asked.clone()], &[])?, &self::_the_keys_of(&[v_said.clone(), v_memory.clone()])?)? {
            continue 'l632;
        }
        v_on_the_card = V::set({ let mut t635 = rt::Set::default();
        for x636 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?)? {
        let v_word = x636;
        let y635 = self::_a_stem(&[v_word.clone()])?;
        rt::set_put(&mut t635, y635)?;
        }
t635 });
        v_named = V::list({ let mut l637: Vec<V> = Vec::new();
        for x638 in rt::iter(&v_asked)? {
        let v_word = x638;
        if !rt::contains(&v_on_the_card, &self::_a_stem(&[v_word.clone()])?)? { continue; }
        l637.push(v_word.clone());
        }
l637 });
        v_missing = V::list({ let mut l639: Vec<V> = Vec::new();
        for x640 in rt::iter(&v_asked)? {
        let v_word = x640;
        if !(!rt::contains(&v_on_the_card, &self::_a_stem(&[v_word.clone()])?)? && !rt::contains(&rt::g(n::G_A_QUALITY), &v_word)?) { continue; }
        l639.push(v_word.clone());
        }
l639 });
        if (rt::truthy(&v_named) && !rt::truthy(&v_missing)) {
            'l642: for x641 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
                v_sentence = x641;
                v_sentence = rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 107 /*  ; */).clone()], &[])?;
                if (rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(4))? || rt::truthy(&rt::method(&rt::lower(&v_sentence)?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
                    continue 'l642;
                }
                if rt::meets(&V::set({ let mut t643 = rt::Set::default();
                for x644 in rt::iter(&v_asked)? {
                let v_word = x644;
                let y643 = self::_a_stem(&[v_word.clone()])?;
                rt::set_put(&mut t643, y643)?;
                }
t643 }), &V::set({ let mut t645 = rt::Set::default();
                for x646 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_sentence)?], &[])?)? {
                let v_word = x646;
                let y645 = self::_a_stem(&[v_word.clone()])?;
                rt::set_put(&mut t645, y645)?;
                }
t645 }))? {
                    v_head = if rt::contains(&v_sentence, rt::k(K + 24 /* : */))? { rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 24 /* : */).clone()], &[])?, &V::Int(0))? } else { v_sentence.clone() };
                    if rt::lt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(4))? {
                        v_head = v_sentence.clone();
                    }
                    return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?)?, &if rt::contains(rt::k(K + 121 /* .!?\" */), &rt::slice(&v_head, &V::Int(-1), &V::None, &V::None)?)? { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 54 /* . */).clone() })?);
                }
            }
            continue 'l632;
        }
        v_seen_a_card = V::Bool(true);
        v_first_card = V::Bool((rt::le(&v_back, &V::Int(1))? || !{ let mut r650 = false;
        'g650: for x651 in rt::iter(&rt::slice(&{ let o652 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o652) { o652 } else { V::list(vec![]) } }, &rt::add(&rt::neg(&v_back)?, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_t = x651;
        if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 9 /* module */))?, "answers")) { r650 = true; break 'g650; }
        }
r650 }));
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&rt::call(&rt::g(n::G__the_chat_is_still_on), &[v_said.clone(), v_memory.clone()], &[])?)) {
            continue 'l632;
        }
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&v_first_card) && !rt::truthy(&self::_about_the_same_thing(&[rt::str(&{ let o653 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o653) { o653 } else { rt::k(K + 0 /*  */).clone() } }), v_said.clone(), v_memory.clone()])?)) {
            continue 'l632;
        }
        v_move_words = V::list({ let mut l654: Vec<V> = Vec::new();
        for x655 in rt::iter(&rt::slice(&rt::split(&v_whether)?, &V::Int(2), &V::None, &V::None)?)? {
        let v_w = x655;
        if !!rt::contains(&rt::g(n::G_PART_STAND_INS), &v_w)? { continue; }
        l654.push(v_w.clone());
        }
l654 });
        v_on_the_card = V::set({ let mut t656 = rt::Set::default();
        for x657 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?)? {
        let v_word = x657;
        let y656 = self::_a_stem(&[v_word.clone()])?;
        rt::set_put(&mut t656, y656)?;
        }
t656 });
        if !rt::truthy(&rt::slice(&v_move_words, &V::Int(1), &V::None, &V::None)?) {
            continue 'l632;
        }
        v_part = rt::k(K + 0 /*  */).clone();
        v_lead = rt::k(K + 0 /*  */).clone();
        'l659: for x658 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
            v_sentence = x658;
            v_sentence = rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 107 /*  ; */).clone()], &[])?;
            if (rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(4))? || rt::truthy(&rt::method(&rt::lower(&v_sentence)?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
                if (!rt::truthy(&v_lead) && rt::truthy(&v_sentence) && !rt::truthy(&rt::method(&rt::lower(&v_sentence)?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?) && rt::ge(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(2))? && !rt::truthy(&rt::method(&rt::g(n::G_NOT_ALONE), "match", &[v_sentence.clone()], &[])?)) {
                    v_lead = v_sentence.clone();
                }
                continue 'l659;
            }
            if rt::truthy(&self::_already_repeated(&[v_sentence.clone(), v_memory.clone()])?) {
                continue 'l659;
            }
            if rt::meets(&V::set({ let mut t660 = rt::Set::default();
            for x661 in rt::iter(&v_asked)? {
            let v_word = x661;
            let y660 = self::_a_stem(&[v_word.clone()])?;
            rt::set_put(&mut t660, y660)?;
            }
t660 }), &V::set({ let mut t662 = rt::Set::default();
            for x663 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 36 /* [a-z']+ */).clone(), rt::lower(&v_sentence)?], &[])?)? {
            let v_word = x663;
            let y662 = self::_a_stem(&[v_word.clone()])?;
            rt::set_put(&mut t662, y662)?;
            }
t662 }))? {
                return Ok(V::None);
            }
            v_part = v_sentence.clone();
            break 'l659;
        }
        v_look = self::_where_the_rest_is(&[v_said.clone(), v_memory.clone(), v_turn.clone(), v_clean.clone()])?;
        if !rt::truthy(&v_look) {
            return Ok(V::None);
        }
        if !rt::truthy(&v_part) {
            v_gap = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 122 /* On  */), &v_whether)?, rt::k(K + 123 /* ,  */))?, &v_look)?, rt::k(K + 124 /*  will know more than I can - nothing I have covers it. */))?;
            continue 'l632;
        }
        v_head = rt::add(&rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?, &if rt::contains(rt::k(K + 121 /* .!?\" */), &rt::slice(&v_part, &V::Int(-1), &V::None, &V::None)?)? { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 54 /* . */).clone() })?;
        if rt::truthy(&v_lead) {
            v_head = rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 16 /*   */))?, &v_head)?;
        }
        if rt::truthy(&rt::rem(&V::int(rt::len(&v_clean)?), &V::Int(2))?) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_head, rt::k(K + 125 /*  On  */))?, &v_whether)?, rt::k(K + 123 /* ,  */))?, &v_look)?, rt::k(K + 126 /*  will know more than I can. */))?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_head, rt::k(K + 127 /*  That is what I can tell you; on  */))?, &v_whether)?, rt::k(K + 123 /* ,  */))?, &v_look)?, rt::k(K + 128 /*  will say. */))?);
    }
    return Ok({ let o664 = v_gap.clone(); if rt::truthy(&o664) { o664 } else { V::None } });
}
static SIG_what_it_knows: rt::Sig = rt::Sig { name: "what_it_knows", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line with "were" read as "we are" where that is what it says, and otherwise as it is.
pub fn the_plain_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o665 = v_line.clone(); if rt::truthy(&o665) { o665 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WERE_ASKS), "match", &[v_text.clone()], &[])?) || !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 129 /* \\A\\s*were\\s+\\w */).clone(), v_text.clone(), V::Int(2)], &[])?)) {
        return Ok(v_text.clone());
    }
    return Ok(rt::b(B::re_sub, &[rt::k(K + 130 /* \\A(\\s*)were\\b */).clone(), rt::k(K + 131 /* \\1we are */).clone(), v_text.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?);
}
static SIG_the_plain_line: rt::Sig = rt::Sig { name: "the_plain_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how long the person's own thing has been like this.
pub fn how_long_its_been(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_HOW_LONG_ITS_BEEN), "search", &[rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o666 = v_text.clone(); if rt::truthy(&o666) { o666 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::g(n::G__OWNS_THE_THING), "search", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?))));
}
static SIG_how_long_its_been: rt::Sig = rt::Sig { name: "how_long_its_been", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a line takes a figure back, whether it opens with the word or ends with it.
pub fn _a_line_that_corrects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::str(&{ let o667 = v_line.clone(); if rt::truthy(&o667) { o667 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G_A_MARKER_AT_THE_END), "search", &[v_said.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    v_head = rt::strip(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
    if (!rt::truthy(&v_head) || rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&crate::memory::facts::extract(&[v_head.clone(), V::Bool(false)])?)));
}
static SIG__a_line_that_corrects: rt::Sig = rt::Sig { name: "_a_line_that_corrects", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line lists ages, which names the members of a group rather than its size.
pub fn _a_list_of_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LIST_OF_AGES), "search", &[rt::str(&{ let o668 = v_line.clone(); if rt::truthy(&o668) { o668 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_list_of_ages: rt::Sig = rt::Sig { name: "_a_list_of_ages", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether a later line says one of the counted things is gone, so the count is out of date.
pub fn _something_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_later = V::Undef;
    let mut v_said = V::Undef;
    'l670: for x669 in rt::iter(&rt::slice(&v_lines, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
        v_later = x669;
        if !rt::truthy(&v_later) {
            continue 'l670;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_GAIN), "search", &[v_later.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_GROUP_WORD), "search", &[v_later.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_LOSS), "search", &[v_later.clone()], &[])?) {
            continue 'l670;
        }
        v_said = crate::memory::topics::keywords(&[v_later.clone()])?;
        if { let mut r671 = false;
        'g671: for x672 in rt::iter(&v_words)? {
        let v_word = x672;
        for x673 in rt::iter(&v_said)? {
        let v_other = x673;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r671 = true; break 'g671; }
        }
        }
r671 } {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::lower(&rt::method(&rt::method(&rt::g(n::G_A_LOSS), "search", &[v_later.clone()], &[])?, "group", &[V::Int(0)], &[])?)?, rt::k(K + 132 /* one */))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__something_gone: rt::Sig = rt::Sig { name: "_something_gone", params: &["lines", "at", "words"], positional: 3, vararg: false, kwarg: false };

/// Whether the ask itself names the figure the reading found.
///
/// A number in the ask - "for 8", "how many for 10 people" - is the ask's own quantity, so it is
/// not a figure the person gave earlier and saying it back claims a recall that did not happen.
pub fn _the_ask_gave_that_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_looked = V::Undef;
    let mut v_other = V::Undef;
    v_number = rt::lower(&rt::strip(&rt::str(&{ let o674 = v_number.clone(); if rt::truthy(&o674) { o674 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_number) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&rt::split(&v_number)?, &V::Int(0))?;
    v_looked = rt::set(vec![v_first.clone(), rt::method(&rt::g(n::G_THE_SAME_NUMBER), "get", &[v_first.clone(), v_first.clone()], &[])?])?;
    'l676: for x675 in rt::iter(&rt::method(&rt::g(n::G_A_NUMBER_WORD), "findall", &[v_clean.clone()], &[])?)? {
        v_other = x675;
        if (rt::eq(&v_other, &v_first) || rt::contains(&v_looked, &rt::method(&rt::g(n::G_THE_SAME_NUMBER), "get", &[v_other.clone(), v_other.clone()], &[])?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_other, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) && rt::truthy(&rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) && rt::truthy(&self::_the_same_word(&[v_first.clone(), v_other.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_ask_gave_that_figure: rt::Sig = rt::Sig { name: "_the_ask_gave_that_figure", params: &["number", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether a count of one is about to be said with a noun in the plural: "one people".
pub fn _a_count_of_one_with_a_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_noun = a[1].clone();
    let mut v_word = V::Undef;
    if !rt::contains(rt::k(K + 133), &rt::lower(&rt::strip(&rt::str(&v_number))?)?)? {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::index(&{ let o677 = rt::split(&v_noun)?; if rt::truthy(&o677) { o677 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(-1))?)?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o678 = V::Bool(rt::contains(&rt::g(n::G_A_PLURAL_ONLY_NOUN), &v_word)?); if rt::truthy(&o678) { o678 } else { rt::method(&v_word, "endswith", &[rt::k(K + 70 /* s */).clone()], &[])? } });
}
static SIG__a_count_of_one_with_a_plural: rt::Sig = rt::Sig { name: "_a_count_of_one_with_a_plural", params: &["number", "noun"], positional: 2, vararg: false, kwarg: false };

/// The ask's word for the thing counted, with the figure's own modifier when it has one.
pub fn _the_thing_counted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_COUNT_ASK), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_phrase = rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_words = V::list({ let mut l679: Vec<V> = Vec::new();
    for x680 in rt::iter(&v_phrase)? {
    let v_word = x680;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? && !rt::contains(&rt::g(n::G_FIGURE_NOUNS), &v_word)?) { continue; }
    l679.push(v_word.clone());
    }
l679 });
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_tail = rt::lower(&rt::index(&rt::split(&v_said)?, &V::Int(-1))?)?;
    'l682: for x681 in rt::iter(&rt::b(B::zip, &[v_phrase.clone(), rt::slice(&v_phrase, &V::Int(1), &V::None, &V::None)?], &[])?)? {
        let w683 = x681;
        let u683 = rt::unpack(&w683, 2)?;
        v_one = u683[0].clone();
        v_other = u683[1].clone();
        if (rt::contains(&v_words, &v_other)? && rt::truthy(&self::_the_same_word(&[v_one.clone(), v_tail.clone()])?)) {
            return Ok(rt::add(&rt::add(&v_one, rt::k(K + 16 /*   */))?, &v_other)?);
        }
    }
    'l685: for x684 in rt::iter(&v_words)? {
        v_word = x684;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_tail.clone()])?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::index(&v_words, &V::Int(-1))?);
}
static SIG__the_thing_counted: rt::Sig = rt::Sig { name: "_the_thing_counted", params: &["clean", "said"], positional: 2, vararg: false, kwarg: false };

/// The figures a line gives, as (kind, the words used, the number, whether it counted).
///
/// A figure that belongs to somebody else is not one they gave: "my mum has three brothers" is
/// the mother's count, and "how many brothers do i have" must not be answered with it. The
/// subject of the clause is read by the store's own reader (`facts.subject`), so a relation, a
/// pronoun or a name is somebody else everywhere at once.
pub fn _figures_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_out = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_whose = V::Undef;
    let mut v__who = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_number = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::str(&{ let o686 = v_line.clone(); if rt::truthy(&o686) { o686 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 11 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_out = V::list(vec![]);
    'l688: for x687 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x687;
        if (rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 61 /* time */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_RATE_OF_TIME), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l688;
        }
        if (rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 61 /* time */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_SCHEDULED_AFTER), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_HAS_THE_LENGTH), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l688;
        }
        v_said = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?, "rstrip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l688;
        }
        if (rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 134 /* count */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_ONE_MORE), "match", &[rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&rt::split(&v_said)?, &V::Int(1), &V::None, &V::None)?], &[])?], &[])?)) {
            continue 'l688;
        }
        let r689: Result<(), rt::Exc> = 't689: {
            let w690 = rt::tr!('t689, crate::memory::facts::subject(&[v_text.clone(), rt::tr!('t689, rt::method(&v_match, "start", &[], &[]))]));
            let u690 = rt::tr!('t689, rt::unpack(&w690, 2));
            v_whose = u690[0].clone();
            v__who = u690[1].clone();
            Ok(())
        };
        if let Err(e689) = r689 {
            {
                v_whose = rt::k(K + 0 /*  */).clone();
            }
        }
        if rt::eq_str(&v_whose, "other") {
            continue 'l688;
        }
        v_counted = V::Bool(!rt::is_none(&rt::method(&v_match, "group", &[rt::k(K + 134 /* count */).clone()], &[])?));
        v_kind = if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 61 /* time */).clone()], &[])?) { rt::k(K + 61 /* time */).clone() } else { rt::k(K + 136 /* amount */).clone() };
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 137 /* share */).clone()], &[])?) {
            v_digits = rt::b(B::re_match, &[rt::k(K + 138 /* \\s*([\\d][\\d,]*(?:\\.\\d+)?) */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?;
            v_number = if rt::truthy(&v_digits) { rt::method(&v_digits, "group", &[V::Int(1)], &[])? } else { v_said.clone() };
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_kind.clone(), rt::add(&v_number, rt::k(K + 139 /*  per cent */))?, v_number.clone(), V::Bool(false)])], &[])?;
            continue 'l688;
        }
        if (rt::truthy(&v_counted) && rt::truthy(&rt::method(&rt::lower(&v_said)?, "endswith", &[rt::k(K + 140 /*  per */).clone()], &[])?)) {
            v_said = rt::method(&rt::slice(&v_said, &V::None, &V::Int(-4), &V::None)?, "rstrip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        }
        v_words = rt::split(&v_said)?;
        'l691: loop {
            if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_FIGURE_TAIL), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) { break 'l691; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
        v_said = rt::index(&rt::b(B::re_split, &[rt::k(K + 141 /* (?<!\\d),|,(?!\\d) */).clone(), rt::method(rt::k(K + 16 /*   */), "join", &[v_words.clone()], &[])?], &[])?, &V::Int(0))?;
        v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        v_number = rt::method(&if rt::truthy(&v_counted) { rt::index(&rt::split(&v_said)?, &V::Int(0))? } else { v_said.clone() }, "rstrip", &[rt::k(K + 21 /*  ,.;: */).clone()], &[])?;
        if !rt::truthy(&v_number) {
            continue 'l688;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_kind.clone(), v_said.clone(), v_number.clone(), v_counted.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__figures_in: rt::Sig = rt::Sig { name: "_figures_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line's figure is money spent on a thing, and the ask wants the thing itself.
pub fn _money_paid_for_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__AN_AMOUNT_WANTED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MONEY_PAID_FOR), "search", &[v_line.clone()], &[])?)));
}
static SIG__money_paid_for_a_thing: rt::Sig = rt::Sig { name: "_money_paid_for_a_thing", params: &["clean", "line"], positional: 2, vararg: false, kwarg: false };

/// The figure of the kind asked for, or () when the line holds none or holds two kinds.
pub fn _one_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_kind = a[1].clone();
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 13).clone());
    }
    if rt::truthy(&v_kind) {
        v_found = V::list({ let mut l692: Vec<V> = Vec::new();
        for x693 in rt::iter(&v_found)? {
        let v_one = x693;
        if !rt::eq(&rt::index(&v_one, &V::Int(0))?, &v_kind) { continue; }
        l692.push(v_one.clone());
        }
l692 });
    } else {
        if rt::gt(&V::int(rt::len(&V::set({ let mut t694 = rt::Set::default();
        for x695 in rt::iter(&v_found)? {
        let v_one = x695;
        let y694 = rt::index(&v_one, &V::Int(0))?;
        rt::set_put(&mut t694, y694)?;
        }
t694 }))?), &V::Int(1))? {
            return Ok(rt::k(K + 13).clone());
        }
    }
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(0))? } else { rt::k(K + 13).clone() });
}
static SIG__one_figure: rt::Sig = rt::Sig { name: "_one_figure", params: &["found", "kind"], positional: 2, vararg: false, kwarg: false };

/// Whether a figure is the number on its own, with nothing saying what it counts.
///
/// The span line is written for a figure a person gave in their own words with its unit -
/// "£250 a month - that's what you told me" - and with no unit in it the line reads as a
/// template cut short. A count said back is just the count: "You said 5."
pub fn _a_bare_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o696 = v_figure.clone(); if rt::truthy(&o696) { o696 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER_WORD), "fullmatch", &[rt::index(&v_words, &V::Int(0))?], &[])?))));
}
static SIG__a_bare_count: rt::Sig = rt::Sig { name: "_a_bare_count", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// Whether two words are the same thing said twice: "move" and "moving", "bed" and "bedrooms".
pub fn _the_same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_longer = V::Undef;
    let p697_0 = crate::memory::topics::stem(&[v_one.clone()])?;
    let p697_1 = crate::memory::topics::stem(&[v_other.clone()])?;
    v_first = p697_0;
    v_second = p697_1;
    if rt::eq(&v_first, &v_second) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&crate::memory::topics::forms(&[v_first.clone()])?, &crate::memory::topics::forms(&[v_second.clone()])?)? {
        return Ok(V::Bool(true));
    }
    'l699: for x698 in rt::iter(&V::tuple(vec![V::tuple(vec![v_first.clone(), v_second.clone()]), V::tuple(vec![v_second.clone(), v_first.clone()])]))? {
        let w700 = x698;
        let u700 = rt::unpack(&w700, 2)?;
        v_shorter = u700[0].clone();
        v_longer = u700[1].clone();
        if (rt::truthy(&rt::method(&v_longer, "endswith", &[rt::k(K + 142 /* room */).clone()], &[])?) && rt::eq(&rt::slice(&v_longer, &V::None, &V::Int(-4), &V::None)?, &v_shorter)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::contains(&rt::g(n::G_PAY_FAMILY), &v_first)? && rt::contains(&rt::g(n::G_PAY_FAMILY), &v_second)?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o703 = V::Bool(rt::ge(&V::int(rt::len(&v_first)?), &V::Int(4))?); if !rt::truthy(&o703) { o703 } else { { let o702 = V::Bool(rt::ge(&V::int(rt::len(&v_second)?), &V::Int(4))?); if !rt::truthy(&o702) { o702 } else { { let o701 = rt::method(&v_first, "startswith", &[v_second.clone()], &[])?; if rt::truthy(&o701) { o701 } else { rt::method(&v_second, "startswith", &[v_first.clone()], &[])? } } } } } });
}
static SIG__the_same_word: rt::Sig = rt::Sig { name: "_the_same_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The figure a later line takes back to, or the one it was given, or () when it is unsure.
///
/// "my budget is 500" / "make it 900" / "what is my budget": the last figure they said for the
/// thing is the one they mean. A correction with no figure in it ("no pork remember") takes
/// nothing back, so the figure stands.
pub fn _the_corrected(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_kind = a[2].clone();
    let mut v_found = a[3].clone();
    let mut v_later = V::Undef;
    let mut v_got = V::Undef;
    'l705: for x704 in rt::iter(&rt::slice(&v_lines, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
        v_later = x704;
        if (!rt::truthy(&v_later) || !rt::truthy(&self::_a_line_that_corrects(&[v_later.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_later.clone()], &[])?)) {
            continue 'l705;
        }
        v_got = self::_one_figure(&[self::_figures_in(&[v_later.clone()])?, v_kind.clone()])?;
        if rt::truthy(&v_got) {
            v_found = v_got.clone();
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER_WORD), "search", &[v_later.clone()], &[])?) && !rt::eq_str(&v_kind, "time")) {
                return Ok(rt::k(K + 13).clone());
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_corrected: rt::Sig = rt::Sig { name: "_the_corrected", params: &["lines", "at", "kind", "found"], positional: 4, vararg: false, kwarg: false };

/// The length a recall ask points at, in the person's own words, or "".
///
/// Two lengths in a chat is normally a question of which, so the thing the ask names decides:
/// "how long did i tell you the headaches been going on" picks the line about the headache even
/// when the person also said a root canal was a month ago. With nothing named to go on, the one
/// length they gave anywhere is the answer, and a corrected one is read as corrected. Anything
/// still unclear is left to the module that knows the thing, so this says "" rather than guess.
///
/// `spoken` is what the bot itself said in the same window. A word of the ask that no line of
/// theirs carries is not always a new thing: "sorry, how long did i tell you it has been sore"
/// after "i hurt my shoulder about a week ago" was left unanswered because the person's line says
/// "hurt" and the ask says "sore", a word only the replies had used. When every word the ask adds
/// to the cue is a word the chat has already used, the ask is naming nothing new and the one length
/// in the chat is the one they mean - while "how long did i say the shop was open" still names a
/// thing the chat has never mentioned, and is still left alone.
pub fn _the_length_they_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_spoken = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_heard = V::Undef;
    let mut v_new = V::Undef;
    let mut v_named = V::Undef;
    let mut v_anywhere = V::Undef;
    let mut v_back = V::Undef;
    let mut v_line = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_distinct = V::Undef;
    let mut v_later = V::Undef;
    v_wanted = V::list({ let mut l706: Vec<V> = Vec::new();
    for x707 in rt::iter(&crate::memory::topics::keywords(&[v_clean.clone()])?)? {
    let v_word = x707;
    if !(!rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_THING_ASKED), &v_word)?) { continue; }
    l706.push(v_word.clone());
    }
l706 });
    if (rt::truthy(&v_wanted) && rt::truthy(&v_spoken)) {
        v_theirs = V::list({ let mut l708: Vec<V> = Vec::new();
        for x709 in rt::iter(&v_lines)? {
        let v_line = x709;
        for x710 in rt::iter(&crate::memory::topics::keywords(&[v_line.clone()])?)? {
        let v_other = x710;
        l708.push(v_other.clone());
        }
        }
l708 });
        v_heard = V::list({ let mut l711: Vec<V> = Vec::new();
        for x712 in rt::iter(&v_spoken)? {
        let v_line = x712;
        for x713 in rt::iter(&crate::memory::topics::keywords(&[v_line.clone()])?)? {
        let v_other = x713;
        l711.push(v_other.clone());
        }
        }
l711 });
        v_new = V::list({ let mut l714: Vec<V> = Vec::new();
        for x715 in rt::iter(&v_wanted)? {
        let v_word = x715;
        if !!{ let mut r716 = false;
        'g716: for x717 in rt::iter(&v_theirs)? {
        let v_other = x717;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r716 = true; break 'g716; }
        }
r716 } { continue; }
        l714.push(v_word.clone());
        }
l714 });
        if (rt::truthy(&v_new) && { let mut r718 = true;
        'g718: for x719 in rt::iter(&v_new)? {
        let v_word = x719;
        if !{ let mut r720 = false;
        'g720: for x721 in rt::iter(&v_heard)? {
        let v_other = x721;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r720 = true; break 'g720; }
        }
r720 } { r718 = false; break 'g718; }
        }
r718 }) {
            v_wanted = V::list(vec![]);
        }
    }
    let p722_0 = V::list(vec![]);
    let p722_1 = V::list(vec![]);
    v_named = p722_0;
    v_anywhere = p722_1;
    'l724: for x723 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
        let w725 = x723;
        let u725 = rt::unpack(&w725, 2)?;
        v_back = u725[0].clone();
        v_line = u725[1].clone();
        if rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_line.clone()], &[])?) {
            continue 'l724;
        }
        v_figures = V::list({ let mut l726: Vec<V> = Vec::new();
        for x727 in rt::iter(&self::_figures_in(&[v_line.clone()])?)? {
        let v_one = x727;
        if !rt::eq_str(&rt::index(&v_one, &V::Int(0))?, "time") { continue; }
        l726.push(v_one.clone());
        }
l726 });
        if !rt::truthy(&v_figures) {
            continue 'l724;
        }
        let _ = rt::method(&v_anywhere, "append", &[V::tuple(vec![v_back.clone(), v_figures.clone()])], &[])?;
        v_words = crate::memory::topics::keywords(&[v_line.clone()])?;
        if { let mut r728 = false;
        'g728: for x729 in rt::iter(&v_wanted)? {
        let v_word = x729;
        for x730 in rt::iter(&v_words)? {
        let v_other = x730;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r728 = true; break 'g728; }
        }
        }
r728 } {
            let _ = rt::method(&v_named, "append", &[V::tuple(vec![v_back.clone(), v_figures.clone()])], &[])?;
        }
    }
    'l732: for x731 in rt::iter(&if rt::truthy(&v_wanted) { V::tuple(vec![v_named.clone()]) } else { V::tuple(vec![v_named.clone(), v_anywhere.clone()]) })? {
        v_pool = x731;
        if !rt::truthy(&v_pool) {
            continue 'l732;
        }
        v_distinct = V::set({ let mut t733 = rt::Set::default();
        for x734 in rt::iter(&v_pool)? {
        let u735 = rt::unpack(&x734, 2)?;
        let v__back = u735[0].clone();
        let v_figures = u735[1].clone();
        for x736 in rt::iter(&v_figures)? {
        let v_one = x736;
        let y733 = rt::lower(&rt::index(&v_one, &V::Int(1))?)?;
        rt::set_put(&mut t733, y733)?;
        }
        }
t733 });
        if rt::eq(&V::int(rt::len(&v_distinct)?), &V::Int(1)) {
            let w737 = rt::index(&v_pool, &V::Int(-1))?;
            let u737 = rt::unpack(&w737, 2)?;
            v_back = u737[0].clone();
            v_figures = u737[1].clone();
            v_later = self::_the_corrected(&[v_lines.clone(), v_back.clone(), rt::k(K + 61 /* time */).clone(), rt::index(&v_figures, &V::Int(-1))?])?;
            return Ok(rt::index(&{ let o738 = v_later.clone(); if rt::truthy(&o738) { o738 } else { rt::index(&v_figures, &V::Int(-1))? } }, &V::Int(1))?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[rt::index(&v_lines, &rt::index(&rt::index(&v_pool, &V::Int(-1))?, &V::Int(0))?)?], &[])?) {
            return Ok(rt::index(&rt::index(&rt::index(&rt::index(&v_pool, &V::Int(-1))?, &V::Int(1))?, &V::Int(-1))?, &V::Int(1))?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_length_they_mean: rt::Sig = rt::Sig { name: "_the_length_they_mean", params: &["clean", "lines", "spoken"], positional: 3, vararg: false, kwarg: false };

/// The figure on the line where the person set a goal, or () when there is none.
///
/// A goal is the amount they are trying to reach, so a rate they put by is skipped even though
/// it is a figure of the same kind. Where the line states both an amount and a length ("save
/// 8000 over two years") and the ask names neither ("what was my target again"), the amount is
/// the target and the length is how long it takes. A word the ask adds besides the goal noun
/// ("the van", "savings") narrows which goal it is, so the line has to carry it too.
pub fn _the_figure_of_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_wanted = a[2].clone();
    let mut v_at = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_narrowing = V::Undef;
    let mut v_found = V::Undef;
    'l740: for x739 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
        let w741 = x739;
        let u741 = rt::unpack(&w741, 2)?;
        v_at = u741[0].clone();
        v_line = u741[1].clone();
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_GOAL_LINE), "search", &[v_line.clone()], &[])?)) {
            continue 'l740;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_RATE_LINE), "search", &[v_line.clone()], &[])?) {
            continue 'l740;
        }
        v_words = crate::memory::topics::keywords(&[v_line.clone()])?;
        v_narrowing = V::list({ let mut l742: Vec<V> = Vec::new();
        for x743 in rt::iter(&v_wanted)? {
        let v_word = x743;
        if !!rt::contains(&rt::g(n::G_GOAL_NOUNS), &v_word)? { continue; }
        l742.push(v_word.clone());
        }
l742 });
        if !{ let mut r744 = true;
        'g744: for x745 in rt::iter(&v_narrowing)? {
        let v_word = x745;
        if !{ let mut r746 = false;
        'g746: for x747 in rt::iter(&v_words)? {
        let v_other = x747;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r746 = true; break 'g746; }
        }
r746 } { r744 = false; break 'g744; }
        }
r744 } {
            continue 'l740;
        }
        v_found = self::_one_figure(&[self::_figures_in(&[v_line.clone()])?, v_kind.clone()])?;
        if (!rt::truthy(&v_found) && rt::is_none(&v_kind)) {
            v_found = self::_one_figure(&[self::_figures_in(&[v_line.clone()])?, rt::k(K + 136 /* amount */).clone()])?;
        }
        if rt::truthy(&v_found) {
            return Ok(self::_the_corrected(&[v_lines.clone(), v_at.clone(), v_kind.clone(), v_found.clone()])?);
        }
    }
    return Ok(rt::k(K + 13).clone());
}
static SIG__the_figure_of_a_goal: rt::Sig = rt::Sig { name: "_the_figure_of_a_goal", params: &["lines", "kind", "wanted"], positional: 3, vararg: false, kwarg: false };

/// True when a figure is an answer to an ask that names a thing, or the ask names nothing.
///
/// A number answers a number's question, and an ask that names the thing it wants back is not
/// one: "what did i say about lisbon", asked after "im saving 3000 for a trip to lisbon" and
/// "the flights are about 120 each", was answered "You said 3000." - a figure given two lines
/// after the thing the ask named, with nothing on it to say what the figure is of. The same
/// shape answered "what did i say about the tap" with "About a week", a length from a line about
/// something else.
///
/// So the figure comes back only when it carries the thing asked about ("what did i say about
/// the cats" after "i have two cats" is "two cats"). When it does not, the answer is the line
/// that names the thing, chosen by the one check in bot/memory/history.py and quoted below.
pub fn _the_figure_counts_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_figure = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_named = V::Undef;
    v_thing = crate::memory::history::the_thing_they_named(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(true));
    }
    v_named = rt::b(B::set, &[crate::memory::topics::content(&[v_thing.clone()])?], &[])?;
    return Ok(V::Bool(rt::meets(&v_named, &rt::b(B::set, &[crate::memory::topics::content(&[rt::str(&{ let o748 = v_figure.clone(); if rt::truthy(&o748) { o748 } else { rt::k(K + 0 /*  */).clone() } })])?], &[])?)?));
}
static SIG__the_figure_counts_the_thing: rt::Sig = rt::Sig { name: "_the_figure_counts_the_thing", params: &["text", "figure"], positional: 2, vararg: false, kwarg: false };

/// The line `line` narrows, with `line` after it, or None.
///
/// A recall finds the line that carries the word asked about, and the last one can be a narrowing
/// of the line above it: "any chemist in the area" / "the ones that are open on sunday", then
/// "what did i say about sunday". The only line with "sunday" in it is the narrowing, so the
/// answer was `You said: "the ones that are open on sunday"` - their own fragment, which says
/// nothing about them and nothing about the chemist either. What they are asking about is the
/// line the fragment narrows, so it is said with the narrowing after it.
///
/// The narrowing must be the line *right after* the one it narrows: a short line three turns
/// later is about whatever that turn was about. It must be a narrowing on its own terms (see
/// `A_NARROWING_ONLY`), so "i bought new tyres" is never read as one, and the line it narrows
/// must state a thing - a question narrowed is the chat still looking for the thing.
pub fn a_narrowing_and_its_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_places = V::Undef;
    let mut v_before = V::Undef;
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o749 = v_line.clone(); if rt::truthy(&o749) { o749 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 11 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_A_NARROWING_WORDS))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_NARROWING_ONLY), "match", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 7 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_lines = V::list({ let mut l750: Vec<V> = Vec::new();
    for x751 in rt::iter(&v_turns)? {
    let v_turn = x751;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l750.push(rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o752 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o752) { o752 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
    }
l750 });
    v_places = V::list({ let mut l753: Vec<V> = Vec::new();
    for x754 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
    let u755 = rt::unpack(&x754, 2)?;
    let v_at = u755[0].clone();
    let v_text = u755[1].clone();
    if !rt::eq(&v_text, &v_said) { continue; }
    l753.push(v_at.clone());
    }
l753 });
    if (!rt::truthy(&v_places) || !rt::truthy(&rt::index(&v_places, &V::Int(-1))?)) {
        return Ok(V::None);
    }
    v_before = rt::index(&v_lines, &rt::sub(&rt::index(&v_places, &V::Int(-1))?, &V::Int(1))?)?;
    if (!rt::truthy(&v_before) || rt::contains(&v_before, rt::k(K + 11 /* ? */))? || rt::lt(&V::int(rt::len(&rt::split(&v_before)?)?), &V::Int(2))? || !rt::truthy(&crate::memory::topics::content(&[v_before.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NARROWING_ONLY), "match", &[v_before.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_before.clone(), v_said.clone()]));
}
static SIG_a_narrowing_and_its_line: rt::Sig = rt::Sig { name: "a_narrowing_and_its_line", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line they said about the thing the ask names, quoted back, or None.
pub fn _the_turn_that_names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_line = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_row = crate::memory::history::the_earlier_turn(&[v_memory.clone(), v_text.clone(), rt::default(crate::memory::history::n::G_the_earlier_turn, 2)])?;
    v_line = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o756 = rt::get(&{ let o758 = v_row.clone(); if rt::truthy(&o758) { o758 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))?; if rt::truthy(&o756) { o756 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "rstrip", &[rt::k(K + 143 /*  .!? */).clone()], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_pair = self::a_narrowing_and_its_line(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pair) {
        let w759 = v_pair.clone();
        let u759 = rt::unpack(&w759, 2)?;
        v_before = u759[0].clone();
        v_after = u759[1].clone();
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 144 /* You said: \" */), &v_before)?, rt::k(K + 145 /* \" — then \" */))?, &v_after)?, rt::k(K + 146 /* \". */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 147 /* Your own words were: \" */), &v_before)?, rt::k(K + 148 /* \", then \" */))?, &v_after)?, rt::k(K + 146 /* \". */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 149 /* That was: \" */), &v_before)?, rt::k(K + 145 /* \" — then \" */))?, &v_after)?, rt::k(K + 146 /* \". */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 144 /* You said: \" */), &v_line)?, rt::k(K + 150 /* \" */))?, rt::add(&rt::add(rt::k(K + 147 /* Your own words were: \" */), &v_line)?, rt::k(K + 150 /* \" */))?, rt::add(&rt::add(rt::k(K + 149 /* That was: \" */), &v_line)?, rt::k(K + 150 /* \" */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__the_turn_that_names_it: rt::Sig = rt::Sig { name: "_the_turn_that_names_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure a person gave earlier and asks for again, or None.
///
/// Only a line that asks for the figure back, names the thing it is for, and has that thing and
/// the figure in the chat within the last few turns is answered. Everything else is left to the
/// module that knows about the thing asked.
pub fn the_figure_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_counting = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_goal_named = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_name = V::Undef;
    let mut v_one_name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v__figure = V::Undef;
    let mut v_all_lines = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_named = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_distinct = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_best = V::Undef;
    let mut v_back = V::Undef;
    let mut v_line = V::Undef;
    let mut v_core = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_beside = V::Undef;
    let mut v_many = V::Undef;
    let mut v_last = V::Undef;
    let mut v_score = V::Undef;
    let mut v__score = V::Undef;
    let mut v_kind_of = V::Undef;
    let mut v_number = V::Undef;
    let mut v_noun = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o760 = v_text.clone(); if rt::truthy(&o760) { o760 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(16))? || !rt::truthy(&rt::method(&rt::g(n::G_GAVE_ASKS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FIGURE_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_counting = rt::method(&rt::g(n::G_COUNT_ASK), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_counting) {
        v_counted = crate::memory::counts::answer(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_counted) {
            return Ok(v_counted.clone());
        }
        if { let mut r761 = false;
        'g761: for x762 in rt::iter(&rt::split(&rt::method(&v_counting, "group", &[V::Int(1)], &[])?)?)? {
        let v_word = x762;
        if rt::contains(&rt::g(crate::memory::counts::n::G_THEIRS), &v_word)? { r761 = true; break 'g761; }
        }
r761 } {
            return Ok(V::None);
        }
    }
    v_wanted = V::list({ let mut l763: Vec<V> = Vec::new();
    for x764 in rt::iter(&crate::memory::topics::keywords(&[v_clean.clone()])?)? {
    let v_word = x764;
    if !!rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? { continue; }
    l763.push(v_word.clone());
    }
l763 });
    if rt::truthy(&rt::method(&rt::g(n::G_A_PAY_WORD), "search", &[v_clean.clone()], &[])?) {
        v_wanted = V::list({ let mut l765: Vec<V> = Vec::new();
        for x766 in rt::iter(&v_wanted)? {
        let v_word = x766;
        if !!rt::contains(&rt::g(n::G_PAY_WHEN_WORDS), &v_word)? { continue; }
        l765.push(v_word.clone());
        }
l765 });
    }
    if (!rt::truthy(&v_wanted) && rt::truthy(&rt::method(&rt::g(n::G_A_PAY_WORD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_PAY_VERB_AT_THE_END), "search", &[v_clean.clone()], &[])?)) {
        v_wanted = V::list(vec![rt::k(K + 151 /* pay */).clone()]);
    }
    if rt::gt(&V::int(rt::len(&v_wanted)?), &V::Int(4))? {
        return Ok(V::None);
    }
    v_goal_named = V::Bool({ let mut r767 = false;
    'g767: for x768 in rt::iter(&v_wanted)? {
    let v_word = x768;
    if rt::contains(&rt::g(n::G_GOAL_NOUNS), &v_word)? { r767 = true; break 'g767; }
    }
r767 });
    v_kind = V::None;
    'l770: for x769 in rt::iter(rt::k(K + 152))? {
        v_name = x769;
        'l772: for x771 in rt::iter(&rt::g(n::G_FIGURE_ASKS))? {
            let w773 = x771;
            let u773 = rt::unpack(&w773, 3)?;
            v_one_name = u773[0].clone();
            v_ask = u773[1].clone();
            v__figure = u773[2].clone();
            if (rt::eq(&v_one_name, &v_name) && rt::truthy(&rt::method(&v_ask, "search", &[v_clean.clone()], &[])?)) {
                v_kind = v_name.clone();
                break 'l772;
            }
        }
        if rt::truthy(&v_kind) {
            break 'l770;
        }
    }
    if (rt::contains(rt::k(K + 153), &v_kind)? && (rt::truthy(&rt::method(&rt::g(n::G_A_PLAN_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_THE_PLAN_ASK), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_all_lines = V::list({ let mut l774: Vec<V> = Vec::new();
    for x775 in rt::iter(&{ let o776 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o776) { o776 } else { V::list(vec![]) } })? {
    let v_turn = x775;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l774.push(self::the_plain_line(&[rt::str(&{ let o777 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o777) { o777 } else { rt::k(K + 0 /*  */).clone() } })])?);
    }
l774 });
    v_lines = rt::slice(&v_all_lines, &rt::neg(&rt::g(n::G_GAVE_LOOK_BACK))?, &V::None, &V::None)?;
    v_spoken = rt::slice(&V::list({ let mut l778: Vec<V> = Vec::new();
    for x779 in rt::iter(&{ let o780 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o780) { o780 } else { V::list(vec![]) } })? {
    let v_turn = x779;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l778.push(rt::str(&{ let o781 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o781) { o781 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l778 }), &rt::neg(&rt::g(n::G_GAVE_LOOK_BACK))?, &V::None, &V::None)?;
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&rt::method(&rt::g(n::G_A_TOLD_BACK), "search", &[v_clean.clone()], &[])?)) {
        v_said = self::_the_length_they_mean(&[v_clean.clone(), v_lines.clone(), v_spoken.clone()])?;
        if rt::truthy(&v_said) {
            if !rt::truthy(&self::_the_figure_counts_the_thing(&[v_clean.clone(), v_said.clone()])?) {
                return Ok(self::_the_turn_that_names_it(&[v_text.clone(), v_memory.clone()])?);
            }
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_said)?, rt::k(K + 54 /* . */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 155 /*  — that's what you told me. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    }
    if rt::truthy(&v_goal_named) {
        v_found = self::_the_figure_of_a_goal(&[v_all_lines.clone(), v_kind.clone(), v_wanted.clone()])?;
        if rt::truthy(&v_found) {
            v_figure = rt::index(&v_found, &V::Int(1))?;
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_figure)?, rt::k(K + 54 /* . */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_figure, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_figure, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 155 /*  — that's what you told me. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    }
    if rt::truthy(&v_wanted) {
        v_said = V::list({ let mut l782: Vec<V> = Vec::new();
        for x783 in rt::iter(&v_lines)? {
        let v_line = x783;
        for x784 in rt::iter(&crate::memory::topics::keywords(&[v_line.clone()])?)? {
        let v_other = x784;
        l782.push(v_other.clone());
        }
        }
l782 });
        let z785 = V::list({ let mut l786: Vec<V> = Vec::new();
        for x787 in rt::iter(&v_lines)? {
        let v_line = x787;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_TAKE_HOME), "search", &[v_line.clone()], &[])?) { continue; }
        l786.push(rt::k(K + 156 /* takehome */).clone());
        }
l786 });
        rt::iadd(&mut v_said, &z785)?;
        let z788 = V::list({ let mut l789: Vec<V> = Vec::new();
        for x790 in rt::iter(&v_lines)? {
        let v_line = x790;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_IM_ON_A_FIGURE), "search", &[v_line.clone()], &[])?) { continue; }
        l789.push(rt::k(K + 151 /* pay */).clone());
        }
l789 });
        rt::iadd(&mut v_said, &z788)?;
        v_kept = V::list({ let mut l791: Vec<V> = Vec::new();
        for x792 in rt::iter(&v_wanted)? {
        let v_word = x792;
        if !{ let mut r793 = false;
        'g793: for x794 in rt::iter(&v_said)? {
        let v_other = x794;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r793 = true; break 'g793; }
        }
r793 } { continue; }
        l791.push(v_word.clone());
        }
l791 });
        v_named = V::list({ let mut l795: Vec<V> = Vec::new();
        for x796 in rt::iter(&v_wanted)? {
        let v_word = x796;
        if !(!rt::contains(&rt::g(n::G_A_MEASURE_WORD), &v_word)? && !rt::contains(&rt::g(n::G_A_DOING_WORD), &v_word)?) { continue; }
        l795.push(v_word.clone());
        }
l795 });
        if (rt::truthy(&v_named) && !{ let mut r797 = false;
        'g797: for x798 in rt::iter(&v_named)? {
        let v_word = x798;
        if rt::contains(&v_kept, &v_word)? { r797 = true; break 'g797; }
        }
r797 }) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_PAY_WORD), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_PAY_JUDGEMENT), "search", &[v_clean.clone()], &[])?) || rt::lt(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_wanted)?))?)) {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_THING_NAMED_AFTER_THE_CUE), "search", &[v_clean.clone()], &[])?) {
            v_wanted = v_kept.clone();
        }
    }
    if rt::truthy(&self::_the_store_keeps_this_figure(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_wanted) {
        v_bare = if rt::eq_str(&v_kind, "amount") { rt::method(&rt::g(n::G_A_BARE_AMOUNT_ASK), "search", &[v_clean.clone()], &[])? } else { if rt::eq_str(&v_kind, "time") { rt::method(&rt::g(n::G_A_BARE_DURATION_ASK), "search", &[v_clean.clone()], &[])? } else { V::None } };
        if !rt::truthy(&v_bare) {
            return Ok(V::None);
        }
        v_found = V::list({ let mut l799: Vec<V> = Vec::new();
        for x800 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
        let u801 = rt::unpack(&x800, 2)?;
        let v_back = u801[0].clone();
        let v_line = u801[1].clone();
        if !!rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_line.clone()], &[])?) { continue; }
        for x802 in rt::iter(&self::_figures_in(&[v_line.clone()])?)? {
        let v_one = x802;
        if !rt::eq(&rt::index(&v_one, &V::Int(0))?, &v_kind) { continue; }
        l799.push(V::tuple(vec![v_back.clone(), rt::index(&v_one, &V::Int(1))?]));
        }
        }
l799 });
        v_distinct = V::set({ let mut t803 = rt::Set::default();
        for x804 in rt::iter(&v_found)? {
        let u805 = rt::unpack(&x804, 2)?;
        let v__back = u805[0].clone();
        let v_one = u805[1].clone();
        let y803 = rt::lower(&v_one)?;
        rt::set_put(&mut t803, y803)?;
        }
t803 });
        if !rt::eq(&V::int(rt::len(&v_distinct)?), &V::Int(1)) {
            v_corrected = V::list({ let mut l806: Vec<V> = Vec::new();
            for x807 in rt::iter(&v_found)? {
            let u808 = rt::unpack(&x807, 2)?;
            let v_back = u808[0].clone();
            let v_one = u808[1].clone();
            if !rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[rt::index(&v_lines, &v_back)?], &[])?) { continue; }
            l806.push(v_one.clone());
            }
l806 });
            if (!rt::truthy(&v_corrected) || !rt::eq(&rt::index(&rt::index(&v_found, &V::Int(-1))?, &V::Int(1))?, &rt::index(&v_corrected, &V::Int(-1))?)) {
                return Ok(V::None);
            }
            v_figure = rt::index(&v_corrected, &V::Int(-1))?;
        } else {
            v_figure = rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?;
        }
        if !rt::truthy(&self::_the_figure_counts_the_thing(&[v_clean.clone(), v_figure.clone()])?) {
            return Ok(self::_the_turn_that_names_it(&[v_text.clone(), v_memory.clone()])?);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_figure)?, rt::k(K + 54 /* . */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_figure, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_figure, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 155 /*  — that's what you told me. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_best = V::None;
    'l810: for x809 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_lines)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_back = x809;
        v_line = rt::index(&v_lines, &v_back)?;
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_line.clone()], &[])?)) {
            continue 'l810;
        }
        v_said = crate::memory::topics::keywords(&[v_line.clone()])?;
        if rt::truthy(&rt::method(&rt::g(n::G_A_TAKE_HOME), "search", &[v_line.clone()], &[])?) {
            v_said = rt::add(&v_said, &V::list(vec![rt::k(K + 156 /* takehome */).clone()]))?;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_IM_ON_A_FIGURE), "search", &[v_line.clone()], &[])?) {
            v_said = rt::add(&v_said, &V::list(vec![rt::k(K + 151 /* pay */).clone()]))?;
        }
        v_core = { let o811 = V::list({ let mut l812: Vec<V> = Vec::new();
        for x813 in rt::iter(&v_wanted)? {
        let v_word = x813;
        if !!rt::contains(&rt::g(n::G_FIGURE_NOUNS), &v_word)? { continue; }
        l812.push(v_word.clone());
        }
l812 }); if rt::truthy(&o811) { o811 } else { v_wanted.clone() } };
        if !{ let mut r814 = true;
        'g814: for x815 in rt::iter(&v_core)? {
        let v_word = x815;
        if !{ let mut r816 = false;
        'g816: for x817 in rt::iter(&v_said)? {
        let v_other = x817;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r816 = true; break 'g816; }
        }
r816 } { r814 = false; break 'g814; }
        }
r814 } {
            continue 'l810;
        }
        v_shared = V::list({ let mut l818: Vec<V> = Vec::new();
        for x819 in rt::iter(&v_wanted)? {
        let v_word = x819;
        if !{ let mut r820 = false;
        'g820: for x821 in rt::iter(&v_said)? {
        let v_other = x821;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r820 = true; break 'g820; }
        }
r820 } { continue; }
        l818.push(v_word.clone());
        }
l818 });
        v_figures = self::_figures_in(&[v_line.clone()])?;
        v_found = self::_one_figure(&[v_figures.clone(), v_kind.clone()])?;
        if !rt::truthy(&v_found) {
            continue 'l810;
        }
        v_beside = self::_the_figure_beside_the_thing(&[v_figures.clone(), v_core.clone()])?;
        if rt::truthy(&v_beside) {
            v_found = v_beside.clone();
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_COUNT_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_a_list_of_ages(&[v_line.clone()])?)) {
            continue 'l810;
        }
        if rt::truthy(&self::_money_paid_for_a_thing(&[v_clean.clone(), v_line.clone()])?) {
            continue 'l810;
        }
        v_found = self::_the_corrected(&[v_lines.clone(), v_back.clone(), v_kind.clone(), v_found.clone()])?;
        if !rt::truthy(&v_found) {
            continue 'l810;
        }
        v_many = self::_every_figure_the_ask_names(&[v_wanted.clone(), v_line.clone(), v_kind.clone()])?;
        v_last = rt::index(&{ let o822 = rt::split(&rt::index(&v_found, &V::Int(1))?)?; if rt::truthy(&o822) { o822 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(-1))?;
        if rt::truthy(&self::_something_gone(&[v_lines.clone(), v_back.clone(), rt::add(&V::list({ let mut l823: Vec<V> = Vec::new();
        for x824 in rt::iter(&v_said)? {
        let v_word = x824;
        if !rt::contains(&v_shared, &v_word)? { continue; }
        l823.push(v_word.clone());
        }
l823 }), &V::list(vec![v_last.clone()]))?])?) {
            continue 'l810;
        }
        v_score = V::tuple(vec![V::int(rt::len(&v_shared)?), v_back.clone()]);
        if (rt::is_none(&v_best) || rt::gt(&v_score, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_score.clone(), v_found.clone(), v_shared.clone(), v_many.clone()]);
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    let w825 = v_best.clone();
    let u825 = rt::unpack(&w825, 4)?;
    v__score = u825[0].clone();
    let w826 = u825[1].clone();
    let u826 = rt::unpack(&w826, 4)?;
    v_kind_of = u826[0].clone();
    v_said = u826[1].clone();
    v_number = u826[2].clone();
    v_counted = u826[3].clone();
    v_shared = u825[2].clone();
    v_many = u825[3].clone();
    if rt::truthy(&v_many) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_many)?, rt::k(K + 54 /* . */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_many, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_many, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 155 /*  — that's what you told me. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_noun = if rt::truthy(&v_counted) { self::_the_thing_counted(&[v_clean.clone(), v_said.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_counted) && rt::truthy(&v_noun) && rt::contains(&rt::g(n::G_PERIOD_WORD), &rt::lower(&rt::index(&rt::split(&v_noun)?, &V::Int(-1))?)?)? && rt::truthy(&rt::method(&rt::g(n::G_A_RATE_IN_THE_FIGURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_noun) && rt::contains(rt::k(K + 157), &rt::lower(&v_number)?)? && rt::truthy(&rt::method(&v_noun, "endswith", &[rt::k(K + 70 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_noun, "endswith", &[rt::k(K + 158 /* ss */).clone()], &[])?)) {
        v_noun = rt::slice(&v_noun, &V::None, &V::Int(-1), &V::None)?;
    }
    v_figure = if rt::truthy(&v_noun) { rt::strip(&rt::add(&rt::add(&v_number, rt::k(K + 16 /*   */))?, &v_noun)?)? } else { v_said.clone() };
    if rt::truthy(&self::_the_ask_gave_that_figure(&[v_number.clone(), v_clean.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_noun) && rt::truthy(&self::_a_count_of_one_with_a_plural(&[v_number.clone(), v_noun.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_figure_counts_the_thing(&[v_clean.clone(), v_figure.clone()])?) {
        return Ok(self::_the_turn_that_names_it(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&self::_a_bare_count(&[v_figure.clone()])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_figure)?, rt::k(K + 54 /* . */))?, rt::add(&v_figure, rt::k(K + 159 /* , as you said. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 154 /* You said  */), &v_figure)?, rt::k(K + 54 /* . */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_figure, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_figure, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 155 /*  — that's what you told me. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG_the_figure_they_gave: rt::Sig = rt::Sig { name: "the_figure_they_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the store keeps a figure under the thing this ask names.
///
/// The figure reader is for the figures the store does not keep: it scans the lines the person
/// said and works out which one the ask is about. A figure the store holds under a key is a
/// different thing - the store's own recall says it, in its own words, and it is the record the
/// chat settled on. "my budget is 500" then "change that to 650" leaves 650 under "budget", and
/// the scan could only find the line that says the word, which is the one before the correction.
/// So where the ask names a key the store holds a figure under, this reading steps out of the way
/// and the store answers it.
pub fn _the_store_keeps_this_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    let mut v_key_words = V::Undef;
    let mut v_said_on = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::b(B::set, &[crate::memory::topics::keywords(&[v_clean.clone()])?], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    'l829: for x827 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o828 = rt::get(&v_memory, rt::k(K + 160 /* facts_log */))?; if rt::truthy(&o828) { o828 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_entry = x827;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l829;
        }
        v_value = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o830 = rt::get(&v_entry, rt::k(K + 161 /* value */))?; if rt::truthy(&o830) { o830 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_value) || !rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_WORD), "search", &[v_value.clone()], &[])?)) {
            continue 'l829;
        }
        v_key_words = crate::memory::topics::keywords(&[rt::method(&rt::str(&{ let o831 = rt::get(&v_entry, rt::k(K + 162 /* key */))?; if rt::truthy(&o831) { o831 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 163 /* _ */).clone(), rt::k(K + 16 /*   */).clone()], &[])?])?;
        if !rt::truthy(&v_key_words) {
            continue 'l829;
        }
        if !{ let mut r832 = false;
        'g832: for x833 in rt::iter(&v_key_words)? {
        let v_word = x833;
        for x834 in rt::iter(&v_asked)? {
        let v_other = x834;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r832 = true; break 'g832; }
        }
        }
r832 } {
            continue 'l829;
        }
        v_said_on = rt::str(&{ let o835 = rt::get(&v_entry, rt::k(K + 12 /* text */))?; if rt::truthy(&o835) { o835 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&v_said_on) && rt::truthy(&rt::method(&rt::g(n::G_A_LINE_THAT_ASKS), "search", &[v_said_on.clone()], &[])?)) {
            continue 'l829;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_store_keeps_this_figure: rt::Sig = rt::Sig { name: "_the_store_keeps_this_figure", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure the line says next to the thing the ask names, or None.
///
/// A line can give a figure for each of two things - "i have two brothers and one sister" - and
/// the first figure on the line is the wrong one to say back when the ask names the second:
/// "how many sisters do i have" was answered "You said two sisters." A figure belongs to the
/// words it is said with, so the phrase the store kept beside the number is where the thing the
/// ask names is looked for.
pub fn _the_figure_beside_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figures = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_figure = V::Undef;
    let mut v_beside = V::Undef;
    'l837: for x836 in rt::iter(&v_figures)? {
        v_figure = x836;
        v_beside = crate::memory::topics::keywords(&[rt::index(&v_figure, &V::Int(1))?])?;
        if { let mut r838 = false;
        'g838: for x839 in rt::iter(&v_words)? {
        let v_word = x839;
        for x840 in rt::iter(&v_beside)? {
        let v_other = x840;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r838 = true; break 'g838; }
        }
        }
r838 } {
            return Ok(v_figure.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_figure_beside_the_thing: rt::Sig = rt::Sig { name: "_the_figure_beside_the_thing", params: &["figures", "words"], positional: 2, vararg: false, kwarg: false };

/// Every figure the line gives for the things the ask names, said as one phrase, or "".
///
/// "how many brothers and sisters do i have" names two kinds of thing, and the line that holds
/// the answer - "i have two brothers and one sister" - gives a figure for each of them. Saying
/// the first one back ("You said two brothers.") drops the sister, which is half the answer and
/// wrong about the other half (deck row `how-many-02`). While the ask names more than one of
/// them and the line gives a figure for each, they are all said back, joined the way the person
/// joined them.
pub fn _every_figure_the_ask_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_kind = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_word = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_parts = V::Undef;
    v_named = V::list({ let mut l841: Vec<V> = Vec::new();
    for x842 in rt::iter(&v_wanted)? {
    let v_word = x842;
    if !(!rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? && !rt::contains(&rt::g(n::G_FIGURE_NOUNS), &v_word)?) { continue; }
    l841.push(v_word.clone());
    }
l841 });
    if rt::lt(&V::int(rt::len(&v_named)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_figures = V::list({ let mut l843: Vec<V> = Vec::new();
    for x844 in rt::iter(&self::_figures_in(&[v_line.clone()])?)? {
    let v_one = x844;
    if !(!rt::truthy(&v_kind) || rt::eq(&rt::index(&v_one, &V::Int(0))?, &v_kind)) { continue; }
    l843.push(v_one.clone());
    }
l843 });
    if rt::lt(&V::int(rt::len(&v_figures)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_taken = V::list(vec![]);
    'l846: for x845 in rt::iter(&v_named)? {
        v_word = x845;
        'l848: for x847 in rt::iter(&v_figures)? {
            v_figure = x847;
            if rt::contains(&v_taken, &v_figure)? {
                continue 'l848;
            }
            if { let mut r849 = false;
            'g849: for x850 in rt::iter(&crate::memory::topics::keywords(&[rt::index(&v_figure, &V::Int(1))?])?)? {
            let v_other = x850;
            if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_other.clone()])?) { r849 = true; break 'g849; }
            }
r849 } {
                let _ = rt::method(&v_taken, "append", &[v_figure.clone()], &[])?;
                break 'l848;
            }
        }
    }
    if rt::lt(&V::int(rt::len(&v_taken)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_parts = V::list({ let mut l851: Vec<V> = Vec::new();
    for x852 in rt::iter(&v_taken)? {
    let v_figure = x852;
    l851.push(rt::index(&v_figure, &V::Int(1))?);
    }
l851 });
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 123 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 164 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)?);
}
static SIG__every_figure_the_ask_names: rt::Sig = rt::Sig { name: "_every_figure_the_ask_names", params: &["wanted", "line", "kind"], positional: 3, vararg: false, kwarg: false };

/// The figure a recall ask wants back, or None when the line is not one.
///
/// `the_figure_they_gave` is only reached where the composer has nothing, so a recall ask the
/// composer thinks it has answered was lost: "how much was i putting away" was met with "I can't
/// look up live prices, sorry" and "what was my excess again" with "That is everything I have on
/// that one, so I would only repeat myself" - while the 400 and the 100 were in the person's own
/// lines. The cue keeps a question about the world out: "how much should i save each month" is
/// not asking me what they said, and their 200 is not the answer to it.
pub fn asked_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_figure = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::memory::recall::looks_back(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_POINTS_BACK_HARD), "search", &[v_text.clone()], &[])?) && rt::is_none(&crate::memory::recall::the_earlier_turn(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_figure = self::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_figure) {
        return Ok(v_figure.clone());
    }
    let r853: Result<(), rt::Exc> = 't853: {
        let _ = rt::tr!('t853, rt::import_from(crate::memory::ID, "counts"));
        v_said = rt::tr!('t853, crate::memory::counts::answer(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e853) = r853 {
        {
            return Ok(V::None);
        }
    }
    return Ok({ let o854 = v_said.clone(); if rt::truthy(&o854) { o854 } else { V::None } });
}
static SIG_asked_back: rt::Sig = rt::Sig { name: "asked_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a reply already says the figure the person asked back.
///
/// A reply that names it answered the ask, whatever else it says; one that does not is the
/// composer making conversation about a question it did not answer, and the figure is the answer.
pub fn carries_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_number = V::Undef;
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::str(&{ let o855 = v_reply.clone(); if rt::truthy(&o855) { o855 } else { rt::k(K + 0 /*  */).clone() } });
    v_numbers = rt::b(B::re_findall, &[rt::k(K + 165 /* \\d[\\d,]* */).clone(), rt::str(&{ let o856 = v_figure.clone(); if rt::truthy(&o856) { o856 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if rt::truthy(&v_numbers) {
        'l858: for x857 in rt::iter(&v_numbers)? {
            v_number = x857;
            if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 166 /* (?<![\\d,.]) */), &rt::b(B::re_escape, &[v_number.clone()], &[])?)?, rt::k(K + 167 /* (?!\\d) */))?, v_said.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        }
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l859: Vec<V> = Vec::new();
    for x860 in rt::iter(&crate::memory::topics::keywords(&[v_figure.clone()])?)? {
    let v_word = x860;
    if !!rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { continue; }
    l859.push(v_word.clone());
    }
l859 });
    v_low = rt::lower(&v_said)?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r863 = true;
    'g863: for x864 in rt::iter(&v_words)? {
    let v_word = x864;
    if !rt::contains(&v_low, &v_word)? { r863 = false; break 'g863; }
    }
r863 })));
}
static SIG_carries_the_figure: rt::Sig = rt::Sig { name: "carries_the_figure", params: &["figure", "reply"], positional: 2, vararg: false, kwarg: false };

/// Whether two lines are the same question in the same words.
pub fn _the_same_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_bare = V::Undef;
    v_bare = { static SIG: rt::Sig = rt::Sig { name: "bare", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 168 /* [^a-z0-9]+ */).clone(), rt::k(K + 16 /*   */).clone(), rt::lower(&rt::str(&{ let o865 = v_line.clone(); if rt::truthy(&o865) { o865 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?], &[])?);
}) };
    return Ok(V::Bool((rt::eq(&rt::call(&v_bare.clone(), &[v_one.clone()], &[])?, &rt::call(&v_bare.clone(), &[v_other.clone()], &[])?) && rt::ge(&V::int(rt::len(&rt::split(&rt::call(&v_bare.clone(), &[v_one.clone()], &[])?)?)?), &V::Int(4))?)));
}
static SIG__the_same_words: rt::Sig = rt::Sig { name: "_the_same_words", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The answer, kept whole up to a paragraph, so a repeat is not a wall of text again.
pub fn _shortened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_part = V::Undef;
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o866 = v_said.clone(); if rt::truthy(&o866) { o866 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if rt::le(&V::int(rt::len(&v_said)?), &V::Int(320))? {
        return Ok(v_said.clone());
    }
    v_kept = rt::k(K + 0 /*  */).clone();
    'l868: for x867 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
        v_part = x867;
        if (rt::truthy(&v_kept) && rt::gt(&rt::add(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_part)?))?, &V::Int(320))?) {
            break 'l868;
        }
        v_kept = rt::strip(&rt::add(&rt::add(&v_kept, rt::k(K + 16 /*   */))?, &v_part)?)?;
    }
    return Ok({ let o869 = v_kept.clone(); if rt::truthy(&o869) { o869 } else { v_said.clone() } });
}
static SIG__shortened: rt::Sig = rt::Sig { name: "_shortened", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The earlier answer, framed as the repeat it is, in the frames the chat already knows.
///
/// The wording is not this module's to invent: `topics.said_again` says an answer again in the
/// same words is what a machine does, frames it, and moves the lead-in on with each repeat - and
/// every frame in the codebase is listed in `again.FRAMES`, so a lead-in written here would make
/// the answer read as new words to every caller that asks whether the chat has said this already.
/// So the repeat is handed to that, and when the answer is further back than it looks the first
/// of the same three frames is used.
pub fn _the_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_framed = V::Undef;
    v_framed = crate::memory::topics::said_again(&[v_said.clone(), v_memory.clone(), V::None])?;
    if rt::truthy(&v_framed) {
        return Ok(v_framed.clone());
    }
    return Ok(rt::method(&rt::index(&rt::g(crate::memory::topics::n::G_REPEAT), &V::Int(0))?, "format", &[], &[("reply", self::_shortened(&[v_said.clone()])?)])?);
}
static SIG__the_answer_again: rt::Sig = rt::Sig { name: "_the_answer_again", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer this same question got earlier in the chat, or None.
///
/// See the note above: only the line's own words, only an answer that was an answer, only with a
/// turn in between, and never once the chat has changed the thing that answer was about.
pub fn the_same_question_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_index = V::Undef;
    let mut v_between = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    v_clean = rt::strip(&rt::str(&{ let o870 = v_text.clone(); if rt::truthy(&o870) { o870 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(4))? {
        return Ok(V::None);
    }
    'l872: for x871 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&v_turns, &V::None, &V::Int(-2), &V::None)?], &[])?], &[])?)? {
        let w873 = x871;
        let u873 = rt::unpack(&w873, 2)?;
        v_back = u873[0].clone();
        v_turn = u873[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l872;
        }
        if !rt::truthy(&self::_the_same_words(&[v_clean.clone(), rt::get(&v_turn, rt::k(K + 5 /* user */))?])?) {
            continue 'l872;
        }
        v_said = rt::strip(&rt::str(&{ let o874 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o874) { o874 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || rt::lt(&V::int(rt::len(&v_said)?), &V::Int(40))?) {
            continue 'l872;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)) {
            continue 'l872;
        }
        v_index = rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(2))?, &v_back)?;
        v_between = V::list({ let mut l875: Vec<V> = Vec::new();
        for x876 in rt::iter(&rt::slice(&v_turns, &rt::add(&v_index, &V::Int(1))?, &V::Int(-1), &V::None)?)? {
        let v_t = x876;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l875.push(rt::str(&{ let o877 = rt::get(&{ let o879 = v_t.clone(); if rt::truthy(&o879) { o879 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))?; if rt::truthy(&o877) { o877 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l875 });
        if { let mut r880 = false;
        'g880: for x881 in rt::iter(&v_between)? {
        let v_line = x881;
        if rt::truthy(&rt::method(&rt::g(n::G_CHANGED_IT), "search", &[v_line.clone()], &[])?) { r880 = true; break 'g880; }
        }
r880 } {
            return Ok(V::None);
        }
        return Ok(self::_the_answer_again(&[v_said.clone(), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG_the_same_question_again: rt::Sig = rt::Sig { name: "the_same_question_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_a_whole_cut, rt::import_from(crate::compose::whole::ID, "a_whole_cut")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_counts, rt::import_from(crate::memory::ID, "counts")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_limits, rt::import_from(crate::memory::ID, "limits")?);
    rt::gset(n::G_narrow, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_recall, rt::import_from(crate::memory::ID, "recall")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 169))?], &[])?);
    rt::gset(n::G_ASK_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 170))?], &[])?);
    rt::gset(n::G_DOINGS, rt::k(K + 171).clone());
    rt::gset(n::G_WHOLE_OF_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 172))?], &[])?);
    rt::gset(n::G__doings, rt::def(&SIG__doings, vec![], self::_doings));
    rt::gset(n::G_asks_for_the_same_work, rt::def(&SIG_asks_for_the_same_work, vec![], self::asks_for_the_same_work));
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 173))?], &[])?);
    rt::gset(n::G_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 174))?], &[])?);
    rt::gset(n::G_SELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 175))?], &[])?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 176), &V::Int(2))?);
    rt::gset(n::G_RESET_LEAD, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G_without_a_reset, rt::def(&SIG_without_a_reset, vec![], self::without_a_reset));
    rt::gset(n::G_LOSS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 178))?], &[])?);
    rt::gset(n::G_AT_A_LOSS, rt::pattern(rt::k(K + 179), &V::Int(2))?);
    rt::gset(n::G_ANSWER_MODULES, rt::k(K + 180).clone());
    rt::gset(n::G_A_STORE_ANSWER, V::Int(120));
    rt::gset(n::G_HEDGE, rt::pattern(rt::k(K + 181), &V::Int(2))?);
    rt::gset(n::G_LEADS, rt::k(K + 182).clone());
    rt::gset(n::G_BARE_ASK, rt::pattern(rt::k(K + 183), &V::Int(2))?);
    rt::gset(n::G_BARE_ASK_NEEDS_A_QUESTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 184 /* what sorry pardon */))?], &[])?);
    rt::gset(n::G_SAY_AGAIN_LEADS, rt::k(K + 185).clone());
    rt::gset(n::G_TRIED_LEADS, rt::k(K + 186).clone());
    rt::gset(n::G_NEXT_STEP_EMERGENCY, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G_NEXT_STEP, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_MOVE_ASK, rt::pattern(rt::k(K + 189), &V::Int(2))?);
    rt::gset(n::G_PUT_RIGHT, rt::pattern(rt::k(K + 190), &V::Int(2))?);
    rt::gset(n::G_PUT_RIGHT_ASK, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G_PUT_RIGHT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 192))?], &[])?);
    rt::gset(n::G_AND_NOW, rt::pattern(rt::k(K + 193), &V::Int(2))?);
    rt::gset(n::G_PUT_RIGHT_LEADS, rt::k(K + 194).clone());
    rt::gset(n::G_USE_WITH, rt::pattern(rt::k(K + 195), &V::Int(2))?);
    rt::gset(n::G_NEXT_ASK, rt::pattern(rt::k(K + 196), &V::Int(2))?);
    rt::gset(n::G_NEXT_LEADS, rt::k(K + 197).clone());
    rt::gset(n::G_ALSO_LEADS, rt::k(K + 198).clone());
    rt::gset(n::G_MOVE_LEADS, rt::k(K + 199).clone());
    rt::gset(n::G_STEP_SAYS_FIRST, rt::pattern(rt::k(K + 200 /* ^(?:start|begin|first)\\b */), &V::Int(2))?);
    rt::gset(n::G_LEAD_SAYS_FIRST, rt::pattern(rt::k(K + 201 /* \\b(?:start|begin|first)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOW_LEADS, rt::k(K + 202).clone());
    rt::gset(n::G_LOST_LEADS, rt::k(K + 203).clone());
    rt::gset(n::G_BE_FORM, rt::b(B::frozenset, &[rt::split(rt::k(K + 204 /* be been being is are was were am its it's thats that's */))?], &[])?);
    rt::gset(n::G_POINTING_AT, rt::b(B::frozenset, &[rt::split(rt::k(K + 205 /* it that this */))?], &[])?);
    rt::gset(n::G_AGREEING, rt::b(B::frozenset, &[rt::split(rt::k(K + 206))?], &[])?);
    rt::gset(n::G_AGREEMENT_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 207 /* \nthen too well right ok okay yes yeah yep yup both is\n */))?], &[])?);
    rt::gset(n::G_AGREES_ON_ITS_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 208))?], &[])?);
    rt::gset(n::G_AGREES_IN_A_PHRASE, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G_CHANGE_ASK, rt::pattern(rt::k(K + 210 /* \\b(?:change|changed|fix|tackle|improve)\\b */), &V::Int(2))?);
    rt::gset(n::G_CHANGE_LEADS, rt::k(K + 211).clone());
    rt::gset(n::G_MORE_LEADS, rt::k(K + 212).clone());
    rt::gset(n::G_MOVE_VERBS, rt::k(K + 213).clone());
    rt::gset(n::G_STEP_WORDS, V::Int(20));
    rt::gset(n::G_STEP_WITH_ITS_METHOD, V::Int(30));
    rt::gset(n::G_CUT_WORDS, V::Int(12));
    rt::gset(n::G_SHORT_STEP, V::Int(6));
    rt::gset(n::G_NEEDS_COMPLEMENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 214))?], &[])?);
    rt::gset(n::G_QUALIFIER, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G_LEADING_PHRASE, rt::b(B::frozenset, &[rt::split(rt::k(K + 216))?], &[])?);
    rt::gset(n::G_AN_ARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 217 /* a an the */))?], &[])?);
    rt::gset(n::G_LEADING_PHRASE_MAX, V::Int(3));
    rt::gset(n::G__the_first_instruction_in_a_long_piece, rt::def(&SIG__the_first_instruction_in_a_long_piece, vec![], self::_the_first_instruction_in_a_long_piece));
    rt::gset(n::G__a_verb_after_a_leading_phrase, rt::def(&SIG__a_verb_after_a_leading_phrase, vec![], self::_a_verb_after_a_leading_phrase));
    rt::gset(n::G_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 218))?], &[])?);
    rt::gset(n::G_DANGLING, rt::b(B::frozenset, &[rt::split(rt::k(K + 219))?], &[])?);
    rt::gset(n::G_PIECE_END, rt::pattern(rt::k(K + 220 /* :\\s|:|(?<!\\d),(?!\\d)| - |;| \\u2014  */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_STEP, rt::pattern(rt::k(K + 221 /* ^(?:tell|let|send|give|show|ask|name)\\s+(?:me|us)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_MENU, rt::pattern(rt::k(K + 222 /* \\b(?:whichever|whatever|whenever|either|any of them)\\b */), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 223 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_LEAD_SPLIT, rt::pattern(rt::k(K + 224 /* (?<=[.!?;])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_QUOTE_PAIRS, rt::k(K + 225).clone());
    rt::gset(n::G_MOST, V::Int(240));
    rt::gset(n::G_LEAD_IN, V::Int(45));
    rt::gset(n::G_LOOK_BACK, V::Int(3));
    rt::gset(n::G_LOOK_BACK_FOR_LESS, V::Int(6));
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 226), &V::Int(2))?);
    rt::gset(n::G_ASKING_THEM, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G_REFER_BACK, rt::pattern(rt::k(K + 228), &V::Int(2))?);
    rt::gset(n::G_ABOUT_THE_BOT, rt::pattern(rt::k(K + 229 /* \\b(?:you|your|you'?re|u|ur)\\b */), &V::Int(2))?);
    rt::gset(n::G_WORDS_WANTED, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G_ECHO_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 231))?], &[])?);
    rt::gset(n::G_STALL, rt::pattern(rt::k(K + 232), &V::Int(2))?);
    rt::gset(n::G_only_said_it_back, rt::def(&SIG_only_said_it_back, vec![], self::only_said_it_back));
    rt::gset(n::G__an_echo, rt::def(&SIG__an_echo, vec![], self::_an_echo));
    rt::gset(n::G__names_no_topic, rt::def(&SIG__names_no_topic, vec![], self::_names_no_topic));
    rt::gset(n::G__only_echoes_between, rt::def(&SIG__only_echoes_between, vec![], self::_only_echoes_between));
    rt::gset(n::G_JUST_A_NOD, rt::pattern(rt::k(K + 233), &V::Int(2))?);
    rt::gset(n::G_HELP_SHAPE, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G_HELP_ASK_QUESTION_FIRST, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G_NAMED_AFTER_IT, rt::pattern(rt::k(K + 236 /* \\b(?:my|our|his|her|their|your|the|a|an)\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G__a_help_ask, rt::def(&SIG__a_help_ask, vec![], self::_a_help_ask));
    rt::gset(n::G_asks_for_the_move, rt::def(&SIG_asks_for_the_move, vec![], self::asks_for_the_move));
    rt::gset(n::G_names_nothing, rt::def(&SIG_names_nothing, vec![], self::names_nothing));
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 237).clone()], &[])?);
    rt::gset(n::G__names_a_thing_of_its_own, rt::def(&SIG__names_a_thing_of_its_own, vec![], self::_names_a_thing_of_its_own));
    rt::gset(n::G_CONDITION_CLAUSE, rt::pattern(rt::k(K + 238), &V::Int(2))?);
    rt::gset(n::G_NOT_A_MOVE, rt::pattern(rt::k(K + 239), &V::Int(2))?);
    rt::gset(n::G_STEP_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 240 /* delete remove clear keep pick choose check replace */))?], &[])?);
    rt::gset(n::G_ORDER, rt::pattern(rt::k(K + 241 /* \\b(?:first|next|then|before|after that)\\b */), &V::Int(2))?);
    rt::gset(n::G_asks_to_put_it_right, rt::def(&SIG_asks_to_put_it_right, vec![], self::asks_to_put_it_right));
    rt::gset(n::G_a_step_of_the_same_answer, rt::def(&SIG_a_step_of_the_same_answer, vec![], self::a_step_of_the_same_answer));
    rt::gset(n::G__recent_answers, rt::def(&SIG__recent_answers, vec![], self::_recent_answers));
    rt::gset(n::G__the_answer_about_what_we_are_on, rt::def(&SIG__the_answer_about_what_we_are_on, vec![], self::_the_answer_about_what_we_are_on));
    rt::gset(n::G__nothing_but_acknowledgements, rt::def(&SIG__nothing_but_acknowledgements, vec![], self::_nothing_but_acknowledgements));
    rt::gset(n::G__about_the_same_thing, rt::def(&SIG__about_the_same_thing, vec![], self::_about_the_same_thing));
    rt::gset(n::G__the_chat_is_still_on, rt::def(&SIG__the_chat_is_still_on, vec![], self::_the_chat_is_still_on));
    rt::gset(n::G__short, rt::def(&SIG__short, vec![], self::_short));
    rt::gset(n::G_FIRST_THING, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G__WEIGHS_ONE_AGAINST, rt::pattern(rt::k(K + 243 /* \\s(?:rather than|instead of)\\s */), &V::Int(2))?);
    rt::gset(n::G__AFTER_A_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 244))?], &[])?);
    rt::gset(n::G__SUBJECT_OPEN, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G__EXPLANATION_WORDS, V::Int(5));
    rt::gset(n::G__explains, rt::def(&SIG__explains, vec![], self::_explains));
    rt::gset(n::G__a_step_comes_after, rt::def(&SIG__a_step_comes_after, vec![], self::_a_step_comes_after));
    rt::gset(n::G__opens_an_instruction, rt::def(&SIG__opens_an_instruction, vec![], self::_opens_an_instruction));
    rt::gset(n::G__HANGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 246))?], &[])?);
    rt::gset(n::G__NEGATES, rt::pattern(rt::k(K + 247 /* ^(?:do not|don't|dont|never|avoid)\\b */), &V::Int(2))?);
    rt::gset(n::G__SO_COMES_THE_STEP, rt::pattern(rt::k(K + 248 /* ^(?:and\\s+|but\\s+)?so\\b[,\\s]+ */), &V::Int(2))?);
    rt::gset(n::G__SO_THE_STEP_FOLLOWS, rt::pattern(rt::k(K + 249 /* [,;]\\s*(?:and\\s+)?so\\b[,\\s]+ */), &V::Int(2))?);
    rt::gset(n::G__SO_DOES_NOT_ASK_SOMETHING_OF_THEM, rt::pattern(rt::k(K + 250), &V::Int(2))?);
    rt::gset(n::G__opening_move, rt::def(&SIG__opening_move, vec![], self::_opening_move));
    rt::gset(n::G__a_question, rt::def(&SIG__a_question, vec![], self::_a_question));
    rt::gset(n::G__a_move, rt::def(&SIG__a_move, vec![V::Undef, V::Bool(false)], self::_a_move));
    rt::gset(n::G__a_move_in, rt::def(&SIG__a_move_in, vec![V::Undef, V::Bool(false)], self::_a_move_in));
    rt::gset(n::G__A_JUDGEMENT, rt::pattern(rt::k(K + 251), &V::Int(2))?);
    rt::gset(n::G__a_conditional_move, rt::def(&SIG__a_conditional_move, vec![], self::_a_conditional_move));
    rt::gset(n::G_asks_for_more, rt::def(&SIG_asks_for_more, vec![], self::asks_for_more));
    rt::gset(n::G_a_hand_back, rt::def(&SIG_a_hand_back, vec![], self::a_hand_back));
    rt::gset(n::G__handed_back_last, rt::def(&SIG__handed_back_last, vec![], self::_handed_back_last));
    rt::gset(n::G__another_part, rt::def(&SIG__another_part, vec![], self::_another_part));
    rt::gset(n::G__said_in_a_turn, rt::def(&SIG__said_in_a_turn, vec![], self::_said_in_a_turn));
    rt::gset(n::G__says_what_to_do, rt::def(&SIG__says_what_to_do, vec![], self::_says_what_to_do));
    rt::gset(n::G_CLAIMS_IT_WAS_SAID, rt::k(K + 252).clone());
    rt::gset(n::G__said_in_the_chat, rt::def(&SIG__said_in_the_chat, vec![], self::_said_in_the_chat));
    rt::gset(n::G__claims_what_it_never_said, rt::def(&SIG__claims_what_it_never_said, vec![], self::_claims_what_it_never_said));
    rt::gset(n::G__handed_back, rt::def(&SIG__handed_back, vec![], self::_handed_back));
    rt::gset(n::G__FRAME_HEADS, V::list(vec![]));
    rt::gset(n::G__frame_heads, rt::def(&SIG__frame_heads, vec![], self::_frame_heads));
    rt::gset(n::G_framed, rt::def(&SIG_framed, vec![], self::framed));
    rt::gset(n::G_handed_back, rt::def(&SIG_handed_back, vec![], self::handed_back));
    rt::gset(n::G__already_repeated, rt::def(&SIG__already_repeated, vec![], self::_already_repeated));
    rt::gset(n::G__handed_back_already, rt::def(&SIG__handed_back_already, vec![], self::_handed_back_already));
    rt::gset(n::G_LESS, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G_LESS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 254))?], &[])?);
    rt::gset(n::G_LESS_LEADS, rt::k(K + 255).clone());
    rt::gset(n::G_OWN_LEAD, rt::pattern(rt::k(K + 256 /* ^[^:!?.\\n]{1,45}:\\s */), &V::Int(0))?);
    rt::gset(n::G_OWN_LEAD_WORDS, V::Int(5));
    rt::gset(n::G__a_lead_of_its_own, rt::def(&SIG__a_lead_of_its_own, vec![], self::_a_lead_of_its_own));
    rt::gset(n::G_KEEP_CLAUSE, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G_FIGURES, rt::pattern(rt::k(K + 258), &V::Int(2))?);
    rt::gset(n::G_DIGIT, rt::pattern(rt::k(K + 259 /* [0-9] */), &V::Int(0))?);
    rt::gset(n::G__kept_clause, rt::def(&SIG__kept_clause, vec![], self::_kept_clause));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 260), &V::Int(2))?);
    rt::gset(n::G_BREVITY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 261))?], &[])?);
    rt::gset(n::G_asks_for_less, rt::def(&SIG_asks_for_less, vec![], self::asks_for_less));
    rt::gset(n::G_KEEPING, rt::k(K + 262).clone());
    rt::gset(n::G_ALREADY_SHORT, rt::k(K + 263).clone());
    rt::gset(n::G_NO_SHORTER_STILL, rt::k(K + 264).clone());
    rt::gset(n::G_NOTHING_TO_CUT, rt::k(K + 265).clone());
    rt::gset(n::G_JUST_THIS, rt::k(K + 266).clone());
    rt::gset(n::G_WELCOMES, rt::k(K + 267 /* greeting */).clone());
    rt::gset(n::G__recent_lines, rt::def(&SIG__recent_lines, vec![], self::_recent_lines));
    rt::gset(n::G_SENTENCE_END, rt::pattern(rt::k(K + 268 /* ([.!?;][\\\"\\u201d]?)\\s+ */), &V::Int(0))?);
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__most_condensed, rt::def(&SIG__most_condensed, vec![V::Undef, V::None], self::_most_condensed));
    rt::gset(n::G_SHORT_ENOUGH, V::Int(26));
    rt::gset(n::G_CLAUSE_SPLIT, rt::pattern(rt::k(K + 269 /* (?<=[,;])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_CUT_MID_SENTENCE, rt::b(B::frozenset, &[rt::split(rt::k(K + 270))?], &[])?);
    rt::gset(n::G__short_enough, rt::def(&SIG__short_enough, vec![], self::_short_enough));
    rt::gset(n::G__ended, rt::def(&SIG__ended, vec![], self::_ended));
    rt::gset(n::G__unbalanced, rt::def(&SIG__unbalanced, vec![], self::_unbalanced));
    rt::gset(n::G__the_quotation, rt::def(&SIG__the_quotation, vec![], self::_the_quotation));
    rt::gset(n::G__closing_the_quote, rt::def(&SIG__closing_the_quote, vec![], self::_closing_the_quote));
    rt::gset(n::G__read_up_to_the_colon, rt::def(&SIG__read_up_to_the_colon, vec![], self::_read_up_to_the_colon));
    rt::gset(n::G__keeps, rt::def(&SIG__keeps, vec![], self::_keeps));
    rt::gset(n::G_shorter_for, rt::def(&SIG_shorter_for, vec![], self::shorter_for));
    rt::gset(n::G_A_LENGTH_ASK, rt::pattern(rt::k(K + 271), &V::Int(2))?);
    rt::gset(n::G_A_BARE_TIME, rt::pattern(rt::k(K + 272), &V::Int(2))?);
    rt::gset(n::G__a_bare_time, rt::def(&SIG__a_bare_time, vec![], self::_a_bare_time));
    rt::gset(n::G_LENGTH_BACK, V::Int(3));
    rt::gset(n::G_A_PRICE_ASK, rt::pattern(rt::k(K + 273), &V::Int(2))?);
    rt::gset(n::G_POINTING_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 274 /* that this it those these they them ones one */))?], &[])?);
    rt::gset(n::G_PRICE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 275))?], &[])?);
    rt::gset(n::G__names_no_thing_of_its_own, rt::def(&SIG__names_no_thing_of_its_own, vec![], self::_names_no_thing_of_its_own));
    rt::gset(n::G__the_price_the_answer_gave, rt::def(&SIG__the_price_the_answer_gave, vec![], self::_the_price_the_answer_gave));
    rt::gset(n::G_asks_what_that_costs, rt::def(&SIG_asks_what_that_costs, vec![], self::asks_what_that_costs));
    rt::gset(n::G__the_price_in_hand, rt::def(&SIG__the_price_in_hand, vec![], self::_the_price_in_hand));
    rt::gset(n::G__the_time_an_earlier_answer_gave, rt::def(&SIG__the_time_an_earlier_answer_gave, vec![], self::_the_time_an_earlier_answer_gave));
    rt::gset(n::G__a_length_already_handed, rt::def(&SIG__a_length_already_handed, vec![], self::_a_length_already_handed));
    rt::gset(n::G__a_what_to_do_answer, rt::def(&SIG__a_what_to_do_answer, vec![], self::_a_what_to_do_answer));
    rt::gset(n::G__a_city_guide_is_the_answer_in_front, rt::def(&SIG__a_city_guide_is_the_answer_in_front, vec![], self::_a_city_guide_is_the_answer_in_front));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G__AN_ENTRY_IS_LOOKING, rt::k(K + 276).clone());
    rt::gset(n::G__an_entry_answers_it, rt::def(&SIG__an_entry_answers_it, vec![], self::_an_entry_answers_it));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__a_bare_ask, rt::def(&SIG__a_bare_ask, vec![], self::_a_bare_ask));
    rt::gset(n::G__a_lead_and_a_step, rt::def(&SIG__a_lead_and_a_step, vec![], self::_a_lead_and_a_step));
    rt::gset(n::G_A_COUNT_OF_MORE_THAN_ONE, rt::pattern(rt::k(K + 277), &V::Int(2))?);
    rt::gset(n::G__the_lead_for, rt::def(&SIG__the_lead_for, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_lead_for));
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__trouble, rt::def(&SIG__trouble, vec![], self::_trouble));
    rt::gset(n::G_TROUBLE, rt::pattern(rt::k(K + 278), &V::Int(2))?);
    rt::gset(n::G_OWNED, rt::pattern(rt::k(K + 279 /* \\b(?:my|our|his|her|their)\\s+([a-z]{2,}) */), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_ELSES_LIMIT, rt::pattern(rt::k(K + 280), &V::Int(2))?);
    rt::gset(n::G__a_thing_of_its_own, rt::def(&SIG__a_thing_of_its_own, vec![], self::_a_thing_of_its_own));
    rt::gset(n::G_ACK_OPENS, rt::pattern(rt::k(K + 281), &V::Int(2))?);
    rt::gset(n::G_ACK_AND_REST, rt::pattern(rt::k(K + 282), &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G_after_an_ack, rt::def(&SIG_after_an_ack, vec![], self::after_an_ack));
    rt::gset(n::G_CLOSES_THE_TURN, rt::b(B::frozenset, &[rt::split(rt::k(K + 283))?], &[])?);
    rt::gset(n::G_BROODING, rt::pattern(rt::k(K + 284), &V::Int(2))?);
    rt::gset(n::G__a_feeling, rt::def(&SIG__a_feeling, vec![], self::_a_feeling));
    rt::gset(n::G__the_doing, rt::def(&SIG__the_doing, vec![], self::_the_doing));
    rt::gset(n::G__the_advice, rt::def(&SIG__the_advice, vec![], self::_the_advice));
    rt::gset(n::G_the_next_move, rt::def(&SIG_the_next_move, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::the_next_move));
    rt::gset(n::G__next_step, rt::def(&SIG__next_step, vec![], self::_next_step));
    rt::gset(n::G__later_part, rt::def(&SIG__later_part, vec![], self::_later_part));
    rt::gset(n::G__opens_a_doing, rt::def(&SIG__opens_a_doing, vec![], self::_opens_a_doing));
    rt::gset(n::G__the_untried, rt::def(&SIG__the_untried, vec![], self::_the_untried));
    rt::gset(n::G_TRIED, rt::pattern(rt::k(K + 285), &V::Int(2))?);
    rt::gset(n::G_NOT_TRIED, rt::pattern(rt::k(K + 286), &V::Int(2))?);
    rt::gset(n::G_QUESTION_MORE, rt::pattern(rt::k(K + 287 /* \\b(?:how|what|when|why|which|should)\\b */), &V::Int(2))?);
    rt::gset(n::G__tried, rt::def(&SIG__tried, vec![], self::_tried));
    rt::gset(n::G__says_they_agree, rt::def(&SIG__says_they_agree, vec![], self::_says_they_agree));
    rt::gset(n::G__the_thing_they_named, rt::def(&SIG__the_thing_they_named, vec![], self::_the_thing_they_named));
    rt::gset(n::G_agreement_with_the_answer, rt::def(&SIG_agreement_with_the_answer, vec![], self::agreement_with_the_answer));
    rt::gset(n::G__agreed, rt::def(&SIG__agreed, vec![], self::_agreed));
    rt::gset(n::G_DONE, rt::pattern(rt::k(K + 288), &V::Int(2))?);
    rt::gset(n::G_IRREGULAR_PAST, rt::k(K + 289).clone());
    rt::gset(n::G_NO_LONGER_TO_DO, rt::b(B::frozenset, &[rt::split(rt::k(K + 290))?], &[])?);
    rt::gset(n::G__the_stems, rt::def(&SIG__the_stems, vec![], self::_the_stems));
    rt::gset(n::G__the_act, rt::def(&SIG__the_act, vec![], self::_the_act));
    rt::gset(n::G_STANDS_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 291 /* it them that this one ones those these there */))?], &[])?);
    rt::gset(n::G_OBJECT_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 292))?], &[])?);
    rt::gset(n::G__the_object, rt::def(&SIG__the_object, vec![], self::_the_object));
    rt::gset(n::G__the_steps_done, rt::def(&SIG__the_steps_done, vec![], self::_the_steps_done));
    rt::gset(n::G__the_answer_gives, rt::def(&SIG__the_answer_gives, vec![], self::_the_answer_gives));
    rt::gset(n::G__a_step_done, rt::def(&SIG__a_step_done, vec![], self::_a_step_done));
    rt::gset(n::G__the_step_just_given, rt::def(&SIG__the_step_just_given, vec![], self::_the_step_just_given));
    rt::gset(n::G_REJOINDER, rt::pattern(rt::k(K + 293), &V::Int(2))?);
    rt::gset(n::G_carried_on, rt::def(&SIG_carried_on, vec![], self::carried_on));
    rt::gset(n::G_recent_answers, rt::g(n::G__recent_answers));
    rt::gset(n::G_same_subject, rt::g(n::G__about_the_same_thing));
    rt::gset(n::G_said_recently, rt::g(n::G__already_repeated));
    rt::gset(n::G_handed_back, rt::g(n::G__handed_back));
    rt::gset(n::G__A_STALL, rt::k(K + 294).clone());
    rt::gset(n::G_ASKING_TO_START, rt::pattern(&rt::add(&rt::add(rt::k(K + 295), &rt::g_checked(n::G__A_STALL, "_A_STALL")?)?, rt::k(K + 119 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_START_ASK, rt::pattern(rt::k(K + 296), &V::Int(2))?);
    rt::gset(n::G_STARTING_WHAT, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G_STARTING_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 298))?], &[])?);
    rt::gset(n::G_STARTING_AT, rt::b(B::frozenset, &[rt::k(K + 299).clone()], &[])?);
    rt::gset(n::G_STARTING_OUT, rt::pattern(rt::k(K + 300), &V::Int(2))?);
    rt::gset(n::G_STARTING_INTO, rt::b(B::frozenset, &[rt::k(K + 301).clone()], &[])?);
    rt::gset(n::G__starting_out_names_a_thing, rt::def(&SIG__starting_out_names_a_thing, vec![], self::_starting_out_names_a_thing));
    rt::gset(n::G_says_where_to_start, rt::def(&SIG_says_where_to_start, vec![], self::says_where_to_start));
    rt::gset(n::G_MORE_ASK, rt::pattern(rt::k(K + 302), &V::Int(2))?);
    rt::gset(n::G_IDEAS_ASK, rt::k(K + 303).clone());
    rt::gset(n::G_IDEAS_ONLY, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 304), &rt::g_checked(n::G_IDEAS_ASK, "IDEAS_ASK")?)?, rt::k(K + 33 /* ) */))?, rt::k(K + 305 /* \\W*(?:[\\s,]+(?:then|please|now|tho|though|thanks|ta))?\\W*$ */))?, &V::Int(2))?);
    rt::gset(n::G_a_more_ask, rt::def(&SIG_a_more_ask, vec![], self::a_more_ask));
    rt::gset(n::G_WORDING, rt::pattern(rt::k(K + 306), &V::Int(2))?);
    rt::gset(n::G_HOW_IT, rt::pattern(rt::k(K + 307), &V::Int(2))?);
    rt::gset(n::G__places_to_cut, rt::def(&SIG__places_to_cut, vec![], self::_places_to_cut));
    rt::gset(n::G__inside_a_bracket, rt::def(&SIG__inside_a_bracket, vec![], self::_inside_a_bracket));
    rt::gset(n::G_LIST_LEAD, rt::pattern(rt::k(K + 308), &V::Int(2))?);
    rt::gset(n::G_NOT_A_TAIL, rt::pattern(rt::k(K + 309), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DOING, rt::pattern(rt::k(K + 310), &V::Int(2))?);
    rt::gset(n::G__a_list_item, rt::def(&SIG__a_list_item, vec![], self::_a_list_item));
    rt::gset(n::G__pieces, rt::def(&SIG__pieces, vec![], self::_pieces));
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 311 /* ^\\s*(?:who|what|which|when|where|why|how|whether)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_tail_asks_a_question, rt::def(&SIG__the_tail_asks_a_question, vec![], self::_the_tail_asks_a_question));
    rt::gset(n::G__the_colon_tail_kept, rt::def(&SIG__the_colon_tail_kept, vec![], self::_the_colon_tail_kept));
    rt::gset(n::G__opens_on_a_verb, rt::def(&SIG__opens_on_a_verb, vec![], self::_opens_on_a_verb));
    rt::gset(n::G_DECLARATIVE, rt::pattern(rt::k(K + 312), &V::Int(2))?);
    rt::gset(n::G_QUESTIONS_THAT_ARE_NOT_STEPS, rt::pattern(rt::k(K + 313 /* ^(?:what|which|how|when|where|who|why|tell me|let me know)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_steps, rt::def(&SIG__the_steps, vec![], self::_the_steps));
    rt::gset(n::G__the_next_step, rt::def(&SIG__the_next_step, vec![], self::_the_next_step));
    rt::gset(n::G__the_first_step, rt::def(&SIG__the_first_step, vec![], self::_the_first_step));
    rt::gset(n::G_WHAT_IT_IS, rt::pattern(rt::k(K + 314), &V::Int(2))?);
    rt::gset(n::G__a_new_work, rt::def(&SIG__a_new_work, vec![], self::_a_new_work));
    rt::gset(n::G_asks_which_part, rt::def(&SIG_asks_which_part, vec![], self::asks_which_part));
    rt::gset(n::G__leads_for, rt::def(&SIG__leads_for, vec![], self::_leads_for));
    rt::gset(n::G__a_lead_for, rt::def(&SIG__a_lead_for, vec![], self::_a_lead_for));
    rt::gset(n::G_the_move, rt::def(&SIG_the_move, vec![], self::the_move));
    rt::gset(n::G__they_say_they_tried, rt::def(&SIG__they_say_they_tried, vec![], self::_they_say_they_tried));
    rt::gset(n::G_ATTEMPT, rt::pattern(rt::k(K + 315 /* \\b(?:tried|trying|already|gave it|had a go|no luck|used)\\b */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 61 /* time */).clone(), rt::pattern(rt::k(K + 316), &V::Int(2))?, rt::pattern(rt::k(K + 317), &V::Int(2))?]), V::tuple(vec![rt::k(K + 318 /* heat */).clone(), rt::pattern(rt::k(K + 319), &V::Int(2))?, rt::pattern(rt::k(K + 320), &V::Int(2))?]), V::tuple(vec![rt::k(K + 136 /* amount */).clone(), rt::pattern(rt::k(K + 321 /* \\bhow\\s+(?:much|many)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 322), &V::Int(2))?]), V::tuple(vec![rt::k(K + 323 /* often */).clone(), rt::pattern(rt::k(K + 324 /* \\bhow\\s+often\\b|\\bhow\\s+many\\s+times\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 325), &V::Int(2))?])]));
    rt::gset(n::G_FIGURE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 326))?], &[])?);
    rt::gset(n::G_FIGURE_SAYING, rt::b(B::frozenset, &[rt::split(rt::k(K + 327))?], &[])?);
    rt::gset(n::G_the_figure_asked, rt::def(&SIG_the_figure_asked, vec![], self::the_figure_asked));
    rt::gset(n::G_STILL_SAFE, rt::pattern(rt::k(K + 328), &V::Int(2))?);
    rt::gset(n::G_SAID_SAFE, rt::pattern(rt::k(K + 329), &V::Int(2))?);
    rt::gset(n::G_DO_I_NEED_TO, rt::pattern(rt::k(K + 330), &V::Int(2))?);
    rt::gset(n::G_A_MOVE, rt::pattern(rt::k(K + 331), &V::Int(2))?);
    rt::gset(n::G_WHERE_TO_START, rt::pattern(rt::k(K + 332), &V::Int(2))?);
    rt::gset(n::G_PART_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 61 /* time */).clone(), rt::pattern(rt::k(K + 333), &V::Int(2))?, rt::index(&rt::index(&rt::g_checked(n::G_FIGURE_ASKS, "FIGURE_ASKS")?, &V::Int(0))?, &V::Int(2))?]), V::tuple(vec![rt::k(K + 109 /* start */).clone(), rt::g_checked(n::G_WHERE_TO_START, "WHERE_TO_START")?, V::None]), V::tuple(vec![rt::k(K + 334 /* safe */).clone(), rt::g_checked(n::G_STILL_SAFE, "STILL_SAFE")?, rt::g_checked(n::G_SAID_SAFE, "SAID_SAFE")?]), V::tuple(vec![rt::k(K + 28 /* move */).clone(), rt::g_checked(n::G_DO_I_NEED_TO, "DO_I_NEED_TO")?, rt::g_checked(n::G_A_MOVE, "A_MOVE")?])]));
    rt::gset(n::G_PART_STAND_INS, rt::b(B::frozenset, &[rt::split(rt::k(K + 335))?], &[])?);
    rt::gset(n::G__the_keys_of, rt::def(&SIG__the_keys_of, vec![], self::_the_keys_of));
    rt::gset(n::G_NOT_ALONE, rt::pattern(rt::k(K + 336), &V::Int(2))?);
    rt::gset(n::G_PART_OPENS, rt::b(B::frozenset, &[rt::split(rt::k(K + 337))?], &[])?);
    rt::gset(n::G_answers_nothing, rt::def(&SIG_answers_nothing, vec![], self::answers_nothing));
    rt::gset(n::G_the_advice_was_to_get_seen, rt::def(&SIG_the_advice_was_to_get_seen, vec![], self::the_advice_was_to_get_seen));
    rt::gset(n::G_the_part_asked, rt::def(&SIG_the_part_asked, vec![], self::the_part_asked));
    rt::gset(n::G_WHERE_TO_LOOK, rt::k(K + 338).clone());
    rt::gset(n::G_WHERE_TO_LOOK_DEFAULT, rt::k(K + 339 /* a search */).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_WHERE_TO_LOOK_WORDS, rt::k(K + 340).clone());
    rt::gset(n::G_A_MOVE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 341))?], &[])?);
    rt::gset(n::G_WHETHER_ASKS, V::tuple(vec![rt::pattern(rt::k(K + 342), &V::Int(2))?, rt::pattern(rt::k(K + 343 /* \\bshould\\s+i\\s+(?:be\\s+|just\\s+|still\\s+)?(?P<rest>[^?!]+) */), &V::Int(2))?, rt::pattern(rt::k(K + 344 /* \\bam\\s+i\\s+(?:meant|supposed)\\s+(?:to\\s+)?(?P<rest>[^?!]+) */), &V::Int(2))?, rt::pattern(rt::k(K + 345 /* \\bcan\\s+i\\s+(?:just|still|safely|even)?\\s*(?P<rest>[^?!]+) */), &V::Int(2))?, rt::pattern(rt::k(K + 346), &V::Int(2))?]));
    rt::gset(n::G_METHOD_ASKS, V::tuple(vec![rt::pattern(rt::k(K + 347), &V::Int(2))?]));
    rt::gset(n::G_NOT_A_METHOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 348))?], &[])?);
    rt::gset(n::G_A_QUALITY, rt::b(B::frozenset, &[rt::split(rt::k(K + 349))?], &[])?);
    rt::gset(n::G_STILL_ASKS, rt::pattern(rt::k(K + 350), &V::Int(2))?);
    rt::gset(n::G__whether_to, rt::def(&SIG__whether_to, vec![], self::_whether_to));
    rt::gset(n::G__a_stem, rt::def(&SIG__a_stem, vec![], self::_a_stem));
    rt::gset(n::G_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 351))?], &[])?);
    rt::gset(n::G__the_chat_is_still_on, rt::def(&SIG__the_chat_is_still_on_2, vec![], self::_the_chat_is_still_on_2));
    rt::gset(n::G__where_the_rest_is, rt::def(&SIG__where_the_rest_is, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_where_the_rest_is));
    rt::gset(n::G_what_it_knows, rt::def(&SIG_what_it_knows, vec![], self::what_it_knows));
    rt::gset(n::G_GAVE_ASKS, rt::pattern(rt::k(K + 352), &V::Int(2))?);
    rt::gset(n::G_ASK_FRAME, rt::bit_or(&rt::g_checked(n::G_FIGURE_WORDS, "FIGURE_WORDS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 353))?], &[])?)?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 354), &V::Int(2))?);
    rt::gset(n::G_GAVE_LOOK_BACK, V::Int(8));
    rt::gset(n::G_PAY_FAMILY, rt::b(B::frozenset, &[rt::split(rt::k(K + 355))?], &[])?);
    rt::gset(n::G_A_PAY_WORD, rt::pattern(rt::k(K + 356), &V::Int(2))?);
    rt::gset(n::G_A_PAY_VERB_AT_THE_END, rt::pattern(rt::k(K + 357 /* \\b(?:make|makes|earn|earns|paid|pay)\\s*[.?!]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_A_TAKE_HOME, rt::pattern(rt::k(K + 358 /* \\btak(?:e|es|en|ing)\\s+home\\b */), &V::Int(2))?);
    rt::gset(n::G_A_IM_ON_A_FIGURE, rt::pattern(rt::k(K + 359), &V::Int(2))?);
    rt::gset(n::G_A_PAY_JUDGEMENT, rt::pattern(rt::k(K + 360), &V::Int(2))?);
    rt::gset(n::G_PAY_WHEN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 361))?], &[])?);
    rt::gset(n::G_A_MEASURE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 362))?], &[])?);
    rt::gset(n::G_A_DOING_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 363))?], &[])?);
    rt::gset(n::G_FIGURE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 364))?], &[])?);
    rt::gset(n::G_GOAL_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* target goal aim objective ambition */))?], &[])?);
    rt::gset(n::G_A_GOAL_LINE, rt::pattern(rt::k(K + 366), &V::Int(2))?);
    rt::gset(n::G_A_RATE_LINE, rt::pattern(rt::k(K + 367), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 368), &V::Int(2))?);
    rt::gset(n::G_A_WERE_ASKS, rt::pattern(rt::k(K + 369), &V::Int(2))?);
    rt::gset(n::G_the_plain_line, rt::def(&SIG_the_plain_line, vec![], self::the_plain_line));
    rt::gset(n::G_A_RATE_OF_TIME, rt::pattern(rt::k(K + 370), &V::Int(2))?);
    rt::gset(n::G_A_SCHEDULED_AFTER, rt::pattern(rt::k(K + 371 /* \\s*(?:before|after|past|prior\\s+to)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_HAS_THE_LENGTH, rt::pattern(rt::k(K + 372 /* \\b(?:have|has|had|got|there's|there\\s+are|there\\s+is)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_FIGURE_ASK, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G_A_PLAN_ASK, rt::pattern(rt::k(K + 374 /* \\b(?:should|can|could|shall)\\s+(?:i|we)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_THE_PLAN_ASK, rt::pattern(rt::k(K + 375), &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED_AFTER_THE_CUE, rt::pattern(rt::k(K + 376), &V::Int(2))?);
    rt::gset(n::G_A_BARE_AMOUNT_ASK, rt::pattern(rt::k(K + 377), &V::Int(2))?);
    rt::gset(n::G_A_BARE_DURATION_ASK, rt::pattern(rt::k(K + 378), &V::Int(2))?);
    rt::gset(n::G_A_HOW_LONG_ITS_BEEN, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G__OWNS_THE_THING, rt::pattern(rt::k(K + 380 /* \\b(?:my|our|his|her|their|the)\\b */), &V::Int(2))?);
    rt::gset(n::G_how_long_its_been, rt::def(&SIG_how_long_its_been, vec![], self::how_long_its_been));
    rt::gset(n::G_A_LINE_THAT_ASKS, rt::pattern(&rt::add(rt::k(K + 381), &rt::getattr(&rt::g_checked(n::G_A_QUESTION, "A_QUESTION")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G_A_CORRECTION, rt::pattern(rt::k(K + 382), &V::Int(2))?);
    rt::gset(n::G_A_MARKER_AT_THE_END, rt::pattern(rt::k(K + 383 /* \\s+(?:actually|really|honestly)\\s*[.!?]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__a_line_that_corrects, rt::def(&SIG__a_line_that_corrects, vec![], self::_a_line_that_corrects));
    rt::gset(n::G_A_NUMBER_WORD, rt::pattern(rt::k(K + 384), &V::Int(2))?);
    rt::gset(n::G_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 385))?], &[])?);
    rt::gset(n::G_FIGURE_TAIL, rt::bit_or(&rt::g_checked(n::G_JOINERS, "JOINERS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 386 /* because cos coz cuz cause since */))?], &[])?)?);
    rt::gset(n::G_A_ONE_MORE, rt::pattern(rt::k(K + 387 /* \\b(?:more|extra|other|others|fewer|less)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_GAIN, rt::pattern(rt::k(K + 388), &V::Int(2))?);
    rt::gset(n::G_A_GROUP_WORD, rt::pattern(rt::k(K + 389 /* \\b(?:us|we|them|they|people|guests?|party)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_LOSS, rt::pattern(rt::k(K + 390), &V::Int(2))?);
    rt::gset(n::G__A_AGE, rt::k(K + 391).clone());
    rt::gset(n::G_A_LIST_OF_AGES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 392 /* \\b(?:aged?|ages)\\s* */), &rt::g_checked(n::G__A_AGE, "_A_AGE")?)?, rt::k(K + 393 /* \\b\\s*(?:and|&|,)\\s* */))?, &rt::g_checked(n::G__A_AGE, "_A_AGE")?)?, rt::k(K + 394 /* \\b|\\b */))?, &rt::g_checked(n::G__A_AGE, "_A_AGE")?)?, rt::k(K + 393 /* \\b\\s*(?:and|&|,)\\s* */))?, &rt::g_checked(n::G__A_AGE, "_A_AGE")?)?, rt::k(K + 395 /* \\b\\s*(?:years?|yrs?)(?:\\s+old)?\\b */))?, &V::Int(2))?);
    rt::gset(n::G__a_list_of_ages, rt::def(&SIG__a_list_of_ages, vec![], self::_a_list_of_ages));
    rt::gset(n::G__something_gone, rt::def(&SIG__something_gone, vec![], self::_something_gone));
    rt::gset(n::G_COUNT_ASK, rt::pattern(rt::k(K + 396 /* \\bhow\\s+many\\s+([a-z'&-]+(?:\\s+[a-z'&-]+){0,3}) */), &V::Int(2))?);
    rt::gset(n::G_PERIOD_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 397))?], &[])?);
    rt::gset(n::G_A_RATE_IN_THE_FIGURE, rt::pattern(rt::k(K + 398), &V::Int(2))?);
    rt::gset(n::G_THE_SAME_NUMBER, rt::k(K + 399).clone());
    rt::gset(n::G_A_PLURAL_ONLY_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 400 /* people children men women feet teeth */))?], &[])?);
    rt::gset(n::G__the_ask_gave_that_figure, rt::def(&SIG__the_ask_gave_that_figure, vec![], self::_the_ask_gave_that_figure));
    rt::gset(n::G__a_count_of_one_with_a_plural, rt::def(&SIG__a_count_of_one_with_a_plural, vec![], self::_a_count_of_one_with_a_plural));
    rt::gset(n::G__the_thing_counted, rt::def(&SIG__the_thing_counted, vec![], self::_the_thing_counted));
    rt::gset(n::G__figures_in, rt::def(&SIG__figures_in, vec![], self::_figures_in));
    rt::gset(n::G__MONEY_PAID_FOR, rt::pattern(rt::k(K + 401), &V::Int(2))?);
    rt::gset(n::G__AN_AMOUNT_WANTED, rt::pattern(rt::k(K + 402), &V::Int(2))?);
    rt::gset(n::G__money_paid_for_a_thing, rt::def(&SIG__money_paid_for_a_thing, vec![], self::_money_paid_for_a_thing));
    rt::gset(n::G__one_figure, rt::def(&SIG__one_figure, vec![], self::_one_figure));
    rt::gset(n::G__a_bare_count, rt::def(&SIG__a_bare_count, vec![], self::_a_bare_count));
    rt::gset(n::G__the_same_word, rt::def(&SIG__the_same_word, vec![], self::_the_same_word));
    rt::gset(n::G__the_corrected, rt::def(&SIG__the_corrected, vec![], self::_the_corrected));
    rt::gset(n::G_A_TOLD_BACK, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING_ASKED, rt::b(B::frozenset, &[rt::k(K + 404).clone()], &[])?);
    rt::gset(n::G__the_length_they_mean, rt::def(&SIG__the_length_they_mean, vec![V::Undef, V::Undef, rt::k(K + 13).clone()], self::_the_length_they_mean));
    rt::gset(n::G__the_figure_of_a_goal, rt::def(&SIG__the_figure_of_a_goal, vec![V::Undef, V::Undef, rt::k(K + 13).clone()], self::_the_figure_of_a_goal));
    rt::gset(n::G__the_figure_counts_the_thing, rt::def(&SIG__the_figure_counts_the_thing, vec![], self::_the_figure_counts_the_thing));
    rt::gset(n::G_A_NARROWING_ONLY, rt::pattern(rt::k(K + 405), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_A_NARROWING_WORDS, V::Int(7));
    rt::gset(n::G_a_narrowing_and_its_line, rt::def(&SIG_a_narrowing_and_its_line, vec![], self::a_narrowing_and_its_line));
    rt::gset(n::G__the_turn_that_names_it, rt::def(&SIG__the_turn_that_names_it, vec![], self::_the_turn_that_names_it));
    rt::gset(n::G_the_figure_they_gave, rt::def(&SIG_the_figure_they_gave, vec![], self::the_figure_they_gave));
    rt::gset(n::G_A_FIGURE_WORD, rt::pattern(rt::k(K + 406), &V::Int(2))?);
    rt::gset(n::G__the_store_keeps_this_figure, rt::def(&SIG__the_store_keeps_this_figure, vec![], self::_the_store_keeps_this_figure));
    rt::gset(n::G_A_RECALL_CUE, rt::g_checked(crate::memory::recall::n::G_LOOKS_BACK, "LOOKS_BACK")?);
    rt::gset(n::G_A_POINTS_BACK_HARD, rt::pattern(rt::k(K + 407), &V::Int(2))?);
    rt::gset(n::G__the_figure_beside_the_thing, rt::def(&SIG__the_figure_beside_the_thing, vec![], self::_the_figure_beside_the_thing));
    rt::gset(n::G__every_figure_the_ask_names, rt::def(&SIG__every_figure_the_ask_names, vec![], self::_every_figure_the_ask_names));
    rt::gset(n::G_asked_back, rt::def(&SIG_asked_back, vec![], self::asked_back));
    rt::gset(n::G_carries_the_figure, rt::def(&SIG_carries_the_figure, vec![], self::carries_the_figure));
    rt::gset(n::G_CHANGED_IT, rt::pattern(rt::k(K + 408), &V::Int(2))?);
    rt::gset(n::G__the_same_words, rt::def(&SIG__the_same_words, vec![], self::_the_same_words));
    rt::gset(n::G__shortened, rt::def(&SIG__shortened, vec![], self::_shortened));
    rt::gset(n::G__the_answer_again, rt::def(&SIG__the_answer_again, vec![], self::_the_answer_again));
    rt::gset(n::G_the_same_question_again, rt::def(&SIG_the_same_question_again, vec![], self::the_same_question_again));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
