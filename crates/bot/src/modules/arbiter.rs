//! Generated from `bot/modules/arbiter.py` by tools/py2rs.py.
//!
//! Chooses each turn's reply among the modules' candidates. The routing lane owns this file.
//!
//! The seed rule stays the floor: candidates arrive highest PRIORITY first, and a fallback
//! (PRIORITY below 0) answers only when nothing else does. Two general rules on top of it
//! (README.md, "Routing"; STYLE.md):
//!
//! * the specialist beats the generalist: a module that declares `ANSWERS` (the topics it is
//!   good at, e.g. `ANSWERS = ("cooking", "food")`) is preferred when this line was read as
//!   being about one of them, and the candidate in front of it is not about them. A reply about
//!   the topic asked beats a fluent one about something else. Two specialists go to the one that
//!   matches the line better (more of its topics, a topic id before a single word), and only
//!   then to PRIORITY. The understanding engine's topic ids (memory["understood"]["topics"] and
//!   ["topic"]) are the strong signal; the line's own words are the weaker one, so a module still
//!   works while a topic reader is missing. A follow-up ("and how long?") has no topic of its
//!   own, so the line the conversation is on (memory["topic"]) is read with the same reader and
//!   stands in for it.
//! * a line about the conversation is the recall band's: a line that names no topic of its own
//!   ("what am i doing this week" after "im writing up my thesis") was read as a topic only by
//!   inheritance, and the memory store's answer to it ("You're writing up your thesis.") is the
//!   answer to what was asked, while a topic entry that fits only by inheritance answers a question
//!   nobody asked. So the specialist rule does not lift a module over a PRIORITY 7000 candidate on
//!   a line whose own reading names no topic; the line's own phrase or word can still lift it (see
//!   `_fit`).
//! * never say the same thing twice in a row: a candidate whose reply only repeats the bot's
//!   last turn is passed over while another candidate says something different. Nor a whole answer
//!   said to this person earlier in the conversation: a reply that is word for word something the
//!   bot already said, several turns back, is passed over while another real candidate has something
//!   new. The same question asked twice in a row is the case for the repeat, and there every real
//!   candidate is that answer again, so nothing is dropped.
//! * an emergency stays an emergency: for a line that is still inside a safety thread, the
//!   composer's careful continuation beats a light module that would answer it as ordinary talk.
//! * a sudden loss is answered as a loss: a pregnancy that has ended or someone who took their own
//!   life gets the composer's own line for it, even when a module below has a general "sorry to
//!   hear it" for bad news ("we lost the baby" was answered "give it a day, then look at what you
//!   can control", which is advice for a setback).
//! * a bare "where do i start" gets the step out of the answer in hand: a line that names nothing and
//!   asks for the next move is answered by the shortest candidate built from the answer's own words,
//!   even when a topic entry answers the same line by reading the whole answer out again in its other
//!   wording (see `_the_move_in_hand`).
//! * a module can say that one of its proposals is to be answered as it comes, without raising its
//!   PRIORITY: it declares `TAKES_AS_IT_COMES(text, memory)` and the arbiter asks it on the line
//!   the proposal is for (see `_as_it_comes`). A band says "everything this module proposes"; a
//!   hook says "this line, because I read it whole", which is what a module needs when only part
//!   of what it proposes deserves the turn.
//! * a reply does not offer the food the line refused: "im trying to eat better but i hate veg" was
//!   answered by the balanced-meal card ("Half the plate vegetables..."), the one thing the person
//!   had just ruled out. The kitchen already reads the refusal, so a candidate whose first sentence
//!   offers that food is passed over while one that respects it is on the table. The safety band is
//!   never passed over, and neither is a reply that names the food to leave it out ("No onion then:
//!   ...", "nut-free"), which is still the answer to the refusal.
//!
//! * a rule-out keeps the turn when the answer beside it offers back what was ruled out: "what
//!   should i cook tonight" / "not curry, something else" was answered "Quick: chickpea curry in 25,
//!   or a sweet potato curry" - the thing refused, twice - while the rule-out's own line ("That one
//!   never mentions curry at all, so nothing changes. ...") was in the list under the floor. A reply
//!   that hands back what the person has just ruled out has not read the line, so it is not an answer
//!   a claim gives way to, by PRIORITY or to a declaring specialist (see `_every_real_answer_offers`).
//!
//! A candidate at PRIORITY >= 9000 (the safety band) is never passed over this way: a real
//! emergency is answered by the module that recognised it. Anything unexpected falls back to the
//! seed rule, so a turn is never lost and the arbiter never crashes a reply.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 432;
const K: u32 = 66922;

/// Where this module keeps its names.
pub mod n {
    pub const G_importlib: u32 = 33179;
    pub const G_re: u32 = 33180;
    pub const G_aboutness: u32 = 33181;
    pub const G_badnews: u32 = 33182;
    pub const G_facts: u32 = 33183;
    pub const G_fallback: u32 = 33184;
    pub const G_fit: u32 = 33185;
    pub const G_leaving: u32 = 33186;
    pub const G_onscreen: u32 = 33187;
    pub const G__outlook: u32 = 33188;
    pub const G__limit: u32 = 33189;
    pub const G__narrow: u32 = 33190;
    pub const G_reads_as_a_detail_of_the_news: u32 = 33191;
    pub const G_reads_as_the_detail_line: u32 = 33192;
    pub const G__ack: u32 = 33193;
    pub const G__recall: u32 = 33194;
    pub const G__repeat: u32 = 33195;
    pub const G__loss: u32 = 33196;
    pub const G__dream: u32 = 33197;
    pub const G__already: u32 = 33198;
    pub const G__harm: u32 = 33199;
    pub const G__there_is_a_chat: u32 = 33200;
    pub const G__lineback: u32 = 33201;
    pub const G__naming: u32 = 33202;
    pub const G_CARE_THREAD: u32 = 33203;
    pub const G_PAUSE: u32 = 33204;
    pub const G_THREAD: u32 = 33205;
    pub const G__STEP_WHEN_LOW: u32 = 33206;
    pub const G__cooking: u32 = 33207;
    pub const G__ruledout: u32 = 33208;
    pub const G__history: u32 = 33209;
    pub const G__reading: u32 = 33210;
    pub const G_DECLARED_TOPICS: u32 = 33211;
    pub const G_CHOICE: u32 = 33212;
    pub const G_DECLARED_INSTEAD: u32 = 33213;
    pub const G_DECLARED_DEFERS: u32 = 33214;
    pub const G_DECLARED_AS_IT_COMES: u32 = 33215;
    pub const G_DECLARED_CLAIMS_INSTEAD: u32 = 33216;
    pub const G_DECLARED_ABOUT_THE_CHAT: u32 = 33217;
    pub const G_OWN_ABOUT_THE_CHAT: u32 = 33218;
    pub const G_SAFETY: u32 = 33219;
    pub const G_CHATTER: u32 = 33220;
    pub const G_RECALL: u32 = 33221;
    pub const G_MOVE_WORDS: u32 = 33222;
    pub const G_MOVE_SHARE: u32 = 33223;
    pub const G_MOVE_WHOLE: u32 = 33224;
    pub const G_MOVE_ANSWER_WORDS: u32 = 33225;
    pub const G_WHOLE_LINE_BAND: u32 = 33226;
    pub const G_WORD: u32 = 33227;
    pub const G_LABEL_KEYS: u32 = 33228;
    pub const G_READ: u32 = 33229;
    pub const G_choose: u32 = 33230;
    pub const G__a_past_that_is_not_there: u32 = 33231;
    pub const G__SAID_BEFORE_WORDS: u32 = 33232;
    pub const G__an_answer_it_already_gave: u32 = 33233;
    pub const G_MEMORY_MODULES: u32 = 33234;
    pub const G__a_recall_from_an_earlier_turn: u32 = 33235;
    pub const G__the_kind_line_they_gave: u32 = 33236;
    pub const G__seed: u32 = 33237;
    pub const G__priority: u32 = 33238;
    pub const G__REFUSAL_UNDONE: u32 = 33239;
    pub const G__ALLERGY_LIFTED: u32 = 33240;
    pub const G__the_food_the_line_refused: u32 = 33241;
    pub const G__offers_the_food: u32 = 33242;
    pub const G__offers_what_the_line_ruled_out: u32 = 33243;
    pub const G__the_thing_the_line_ruled_out: u32 = 33244;
    pub const G__every_real_answer_offers: u32 = 33245;
    pub const G_A_CEILING: u32 = 33246;
    pub const G_GENERIC: u32 = 33247;
    pub const G__the_cut_the_line_asked_for: u32 = 33248;
    pub const G_A_FIGURE: u32 = 33249;
    pub const G_A_WORKED_OUT: u32 = 33250;
    pub const G_A_SUM_TO_WORK_OUT: u32 = 33251;
    pub const G__the_figures_they_gave: u32 = 33252;
    pub const G__says_back_one_of: u32 = 33253;
    pub const G__the_candidates_with_a_figure: u32 = 33254;
    pub const G__AN_AMENDMENT: u32 = 33255;
    pub const G__MONTHS: u32 = 33256;
    pub const G__amends_a_detail: u32 = 33257;
    pub const G__the_candidates_that_hand_the_detail_back: u32 = 33258;
    pub const G__asks_it_back: u32 = 33259;
    pub const G__the_candidates_that_give_the_shape: u32 = 33260;
    pub const G_DOING_WANTS: u32 = 33261;
    pub const G__the_line_asks_for_a_doing: u32 = 33262;
    pub const G_SAID_BACK: u32 = 33263;
    pub const G__says_what_they_already_said: u32 = 33264;
    pub const G__the_same_word: u32 = 33265;
    pub const G__NUMBER_WORDS: u32 = 33266;
    pub const G__FIGURES: u32 = 33267;
    pub const G__the_numbers_in: u32 = 33268;
    pub const G__names_the_answers_figure: u32 = 33269;
    pub const G__explains_the_method: u32 = 33270;
    pub const G__the_figure_they_asked_back: u32 = 33271;
    pub const G_A_MY_OWN_REPORT: u32 = 33272;
    pub const G_A_REPORT_ASKS: u32 = 33273;
    pub const G_A_DEFINITION: u32 = 33274;
    pub const G_A_REPORT_NOD: u32 = 33275;
    pub const G_A_CONTENT_WORD: u32 = 33276;
    pub const G_REPORT_STOP: u32 = 33277;
    pub const G__the_words_the_report_names: u32 = 33278;
    pub const G__a_report_and_no_ask: u32 = 33279;
    pub const G__is_advice_about: u32 = 33280;
    pub const G__how_much_it_names: u32 = 33281;
    pub const G__the_advice_over_a_definition: u32 = 33282;
    pub const G__choose: u32 = 33283;
    pub const G_LONG_ENOUGH: u32 = 33284;
    pub const G__a_bare_doubt_reply: u32 = 33285;
    pub const G__places_the_figure: u32 = 33286;
    pub const G__the_card_that_places_the_figure: u32 = 33287;
    pub const G_LETTERS: u32 = 33288;
    pub const G__says_only_the_line: u32 = 33289;
    pub const G__about_the_line: u32 = 33290;
    pub const G__names_the_subject: u32 = 33291;
    pub const G_FIRST_VERB: u32 = 33292;
    pub const G_CARRIES_NO_SUBJECT: u32 = 33293;
    pub const G__names_the_thing: u32 = 33294;
    pub const G__the_same_plain_word: u32 = 33295;
    pub const G_INFLECTED_ENDS: u32 = 33296;
    pub const G_DOUBT_WORDS: u32 = 33297;
    pub const G__reads_the_doubt: u32 = 33298;
    pub const G__a_bare_yes_no: u32 = 33299;
    pub const G__carried_words: u32 = 33300;
    pub const G__fit: u32 = 33301;
    pub const G__line_topics: u32 = 33302;
    pub const G_POINTS_BACK: u32 = 33303;
    pub const G_REPEAT_FRAME: u32 = 33304;
    pub const G__FRAME: u32 = 33305;
    pub const G_THE_ANSWER_BANDS: u32 = 33306;
    pub const G__an_answer_behind_the_ask: u32 = 33307;
    pub const G__asks_for_the_answer_again: u32 = 33308;
    pub const G__the_repeat_frame: u32 = 33309;
    pub const G__the_store_reads_a_repeat: u32 = 33310;
    pub const G__the_store_reads_an_explain_again_ask: u32 = 33311;
    pub const G__a_repeat_to_hold: u32 = 33312;
    pub const G__a_choice_the_answer_did_not_make: u32 = 33313;
    pub const G__a_shorter_said_again: u32 = 33314;
    pub const G__said_it_already: u32 = 33315;
    pub const G_ACK_POOL: u32 = 33316;
    pub const G__ack_lines: u32 = 33317;
    pub const G__asks_a_question: u32 = 33318;
    pub const G__asks_for_a_judgement: u32 = 33319;
    pub const G__hands_the_decision_back: u32 = 33320;
    pub const G__the_reply_is_the_report: u32 = 33321;
    pub const G__real_answers_besides: u32 = 33322;
    pub const G_POOL_MODULES: u32 = 33323;
    pub const G_THE_ASK_OPENS: u32 = 33324;
    pub const G_ECHO_STOP: u32 = 33325;
    pub const G_THEIR_VOICE: u32 = 33326;
    pub const G__the_ask_after_the_facts: u32 = 33327;
    pub const G__only_says_the_line_back: u32 = 33328;
    pub const G__the_candidates_that_answer_the_ask: u32 = 33329;
    pub const G__a_card_besides: u32 = 33330;
    pub const G__a_real_answer_besides: u32 = 33331;
    pub const G__only_a_hand_back_besides: u32 = 33332;
    pub const G_A_SUBJECT_WORD: u32 = 33333;
    pub const G_A_SUBJECT_PHRASE: u32 = 33334;
    pub const G__names_what_they_said: u32 = 33335;
    pub const G_WORD_ENDINGS: u32 = 33336;
    pub const G__one_word: u32 = 33337;
    pub const G_A_MEASURE_ASKED: u32 = 33338;
    pub const G__the_answer_handed_back: u32 = 33339;
    pub const G__names_a_figure: u32 = 33340;
    pub const G__as_it_comes: u32 = 33341;
    pub const G_NOT_A_SUBJECT: u32 = 33342;
    pub const G__a_question_about_the_bot: u32 = 33343;
    pub const G__a_declaring_specialist_besides: u32 = 33344;
    pub const G__a_fresh_answer_besides: u32 = 33345;
    pub const G__claims_instead: u32 = 33346;
    pub const G__declares_claims_instead: u32 = 33347;
    pub const G__declares_as_it_comes: u32 = 33348;
    pub const G__asks_about_the_chat: u32 = 33349;
    pub const G__the_move_in_hand: u32 = 33350;
    pub const G_WHOLE_MOVE_WORDS: u32 = 33351;
    pub const G_CUT_MARKS: u32 = 33352;
    pub const G_TOKEN: u32 = 33353;
    pub const G__the_whole_move: u32 = 33354;
    pub const G__made_of_the_answer: u32 = 33355;
    pub const G__the_line_is_news: u32 = 33356;
    pub const G__announces_a_repeat: u32 = 33357;
    pub const G__repeat_leads: u32 = 33358;
    pub const G__carries_on: u32 = 33359;
    pub const G__run_in_the_answer: u32 = 33360;
    pub const G_THE_CAUSE: u32 = 33361;
    pub const G__PEOPLE: u32 = 33362;
    pub const G__CONDOLENCE: u32 = 33363;
    pub const G__THE_NAMELESS: u32 = 33364;
    pub const G__a_condolence: u32 = 33365;
    pub const G__says_the_subject: u32 = 33366;
    pub const G__the_cause_asked_for: u32 = 33367;
    pub const G__the_date_fact: u32 = 33368;
    pub const G__the_next_part: u32 = 33369;
    pub const G__a_lead_line: u32 = 33370;
    pub const G__only_acknowledges: u32 = 33371;
    pub const G__a_presence_check: u32 = 33372;
    pub const G__about_the_bot: u32 = 33373;
    pub const G__the_venue_hours_turn: u32 = 33374;
    pub const G__the_bots_own_taste: u32 = 33375;
    pub const G__my_workings: u32 = 33376;
    pub const G__declares_topics: u32 = 33377;
    pub const G__reads_as_a_verdict: u32 = 33378;
    pub const G__verdict_lines: u32 = 33379;
    pub const G__the_verdict_turn: u32 = 33380;
    pub const G__in_a_careful_thread: u32 = 33381;
    pub const G_KEEPS_ITS_OWN_ANSWER: u32 = 33382;
    pub const G_ANSWERS_THE_NEWS: u32 = 33383;
    pub const G_A_VERDICT_BACK: u32 = 33384;
    pub const G_NOT_A_SUBJECT_WORD: u32 = 33385;
    pub const G__subject_words: u32 = 33386;
    pub const G__about_the_news: u32 = 33387;
    pub const G__says_the_same_thing_again: u32 = 33388;
    pub const G__the_subject_was_answered: u32 = 33389;
    pub const G__the_verdict_back: u32 = 33390;
    pub const G__verdict_reply: u32 = 33391;
    pub const G__instead: u32 = 33392;
    pub const G_ASK_CLAUSE_SPLIT: u32 = 33393;
    pub const G_ASKS_FOR_A_THING: u32 = 33394;
    pub const G__the_ask_clause: u32 = 33395;
    pub const G__the_entry_that_answers_the_ask: u32 = 33396;
    pub const G__defers: u32 = 33397;
    pub const G__defers_to: u32 = 33398;
    pub const G__declares_instead: u32 = 33399;
    pub const G__pause_reply: u32 = 33400;
    pub const G__leaving_reply: u32 = 33401;
    pub const G__asks: u32 = 33402;
    pub const G__a_sign_off: u32 = 33403;
    pub const G__declared: u32 = 33404;
    pub const G__the_store_revises_the_answer: u32 = 33405;
    pub const G__a_clause_was_cut_in_half: u32 = 33406;
    pub const G__store_correcting: u32 = 33407;
    pub const G__draft_index: u32 = 33408;
    pub const G__a_leaving_said_plain: u32 = 33409;
    pub const G__sudden_loss_reply: u32 = 33410;
    pub const G__the_words_for_the_child: u32 = 33411;
    pub const G__a_whole_line_module_spoke: u32 = 33412;
    pub const G__the_words_for_a_child_pool: u32 = 33413;
    pub const G__the_ask_about_a_child: u32 = 33414;
    pub const G__A_HOW_TO: u32 = 33415;
    pub const G__THE_ONE_NAMED: u32 = 33416;
    pub const G__A_PERSON_NAMED: u32 = 33417;
    pub const G__ABOUT_SOMEONE_ELSE: u32 = 33418;
    pub const G__the_name_they_gave: u32 = 33419;
    pub const G__about_the_person_the_line_names: u32 = 33420;
    pub const G__a_knowledge_entry_has_it: u32 = 33421;
    pub const G__hurting_reply: u32 = 33422;
    pub const G__story_goes_on_reply: u32 = 33423;
    pub const G__a_story_opened: u32 = 33424;
    pub const G_REFUSAL: u32 = 33425;
    pub const G__a_refusal: u32 = 33426;
    pub const G__is_loss_reply_in: u32 = 33427;
    pub const G__composer_reading: u32 = 33428;
    pub const G__carries_the_answer: u32 = 33429;
    pub const G__a_check_on_the_answer: u32 = 33430;
    pub const G__opens_on_a_job: u32 = 33431;
    pub const G__is_a_generic_step: u32 = 33432;
    pub const G__named_topics: u32 = 33433;
    pub const G_CHITCHAT: u32 = 33434;
    pub const G__thread_index: u32 = 33435;
    pub const G__answers_this_line: u32 = 33436;
    pub const G__content: u32 = 33437;
    pub const G__echoes: u32 = 33438;
    pub const G_AGAIN_FIRST_WORDS: u32 = 33439;
    pub const G_AGAIN_TAIL_WORDS: u32 = 33440;
    pub const G__the_answer_again_with_a_tail: u32 = 33441;
    pub const G__the_quoted_repeat: u32 = 33442;
    pub const G_A_POINTS_BACK: u32 = 33443;
    pub const G__points_back: u32 = 33444;
    pub const G__a_run_of: u32 = 33445;
    pub const G__the_answer_written_out: u32 = 33446;
    pub const G__last_reply: u32 = 33447;
    pub const G__said_before: u32 = 33448;
    pub const G__about: u32 = 33449;
    pub const G__strings: u32 = 33450;
    pub const G__label: u32 = 33451;
    pub const G__labels: u32 = 33452;
    pub const G__stored: u32 = 33453;
    pub const G__read_topic: u32 = 33454;
    pub const G__answered: u32 = 33455;
    pub const G__match: u32 = 33456;
    pub const G__the_subject_words: u32 = 33457;
    pub const G__the_lines_own_words: u32 = 33458;
    pub const G__the_forms_of: u32 = 33459;
    pub const G__names_a_word_of: u32 = 33460;
    pub const G__a_card_names_the_line: u32 = 33461;
    pub const G__a_detail_added_to_the_news: u32 = 33462;
    pub const G__shares_a_stem: u32 = 33463;
    pub const G_NOT_A_NEW_WORD: u32 = 33464;
    pub const G__the_word_the_line_added: u32 = 33465;
    pub const G__says_nothing_new: u32 = 33466;
    pub const G__names_the_word: u32 = 33467;
    pub const G__the_answer_that_names_what_the_line_added: u32 = 33468;
    pub const G__a_card_that_names_the_line: u32 = 33469;
    pub const G_A_PLAINER_ASK: u32 = 33470;
    pub const G_PLAIN_ASK_FILLER: u32 = 33471;
    pub const G__a_line_asking_for_plainer_words: u32 = 33472;
    pub const G__says_the_answer_again: u32 = 33473;
    pub const G__a_plainer_reading_of_the_same_answer: u32 = 33474;
}


/// Return the index of the chosen candidate.
///
/// candidates: [{"module": name, "priority": PRIORITY, "reply": text}], highest PRIORITY
/// first. memory["turns"] holds the earlier turns of the conversation.
pub fn choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_index = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_index = rt::tr!('t1, self::_choose(&[v_text.clone(), v_memory.clone(), v_candidates.clone()]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            v_index = self::_seed(&[v_candidates.clone()])?;
        }
    }
    v_index = self::_a_past_that_is_not_there(&[v_index.clone(), v_candidates.clone(), v_text.clone(), v_memory.clone()])?;
    return Ok(self::_an_answer_it_already_gave(&[v_index.clone(), v_candidates.clone(), v_text.clone(), v_memory.clone()])?);
}
static SIG_choose: rt::Sig = rt::Sig { name: "choose", params: &["text", "memory", "candidates"], positional: 3, vararg: false, kwarg: false };

/// The chosen candidate, unless it answers a chat that has not started.
///
/// A reply that speaks about the conversation - "welcome back, where were we", "you mentioned",
/// "same as before", "good to hear, what was the best bit?", "nice one, how did the rest of it
/// go?" - is about turns behind this one, and on the opening line there are none. Every pool in
/// the bot is written for a chat in progress, so the same fault turns up in a dozen places; the
/// fault is not in the pools but in giving a reply about a life the person has not described,
/// which is one question about the conversation and not one question per module. It is asked
/// here, once, after every rule has had its say, and the question itself lives in one place:
/// `bot/memory/history.py::an_earlier_turn`, read by
/// `bot/memory/history.py::a_past_that_is_not_there`, which the composer, the store's warmth and
/// this guard all call.
///
/// The reading takes the person's line as well as the reply. A frame like "nice one" or "good to
/// hear" is right on a first line that brings something of its own ("weve booked a week in
/// cornwall" is well met by "Nice one. Is it soon?"), and only wrong when the line brings
/// nothing - "carry on", "as i was saying", "sorry, i got cut off". So the frame counts when the
/// line points back too, which is the same reading in `bot/memory/history.py`.
///
/// The replacement is the best of what the modules offered after the leak is taken out: a take
/// from a real module, never the greeting band underneath them (a greeting is not an answer to
/// anything), and never out of the safety band, which does not talk about earlier turns and whose
/// candidate is the turn whatever else is on the table. Where every candidate answers something
/// unsaid the turn is left as it came: the composer's own answer to that is its first-line pool
/// (`bot/compose/fallback_data.py::NOTHING_SAID_YET`), offered on a first line for the same
/// reason, and no reply is invented here. The guard cannot raise - a guard that raises is worse
/// than no guard, because the exception would take the turn with it - so everything in it is
/// inside one `try`.
pub fn _a_past_that_is_not_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_index = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_speaks_of_a_past = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_other = V::Undef;
    let mut v_candidate = V::Undef;
    if (rt::is_none(&rt::g(n::G__history)) || !rt::truthy(&v_candidates)) {
        return Ok(v_index.clone());
    }
    let r2: Result<(), rt::Exc> = 't2: {
        v_speaks_of_a_past = { static SIG: rt::Sig = rt::Sig { name: "speaks_of_a_past", params: &["reply"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reply = a[0].clone();
        return Ok(rt::method(&rt::g(n::G__history), "a_past_that_is_not_there", &[v_reply.clone(), v_memory.clone(), v_text.clone()], &[])?);
}) };
        v_reply = if { let c3_0 = V::Int(0); let c3_1 = v_index.clone(); rt::tr!('t2, rt::le(&c3_0, &c3_1)) && { let c3_2 = V::int(rt::tr!('t2, rt::len(&v_candidates))); rt::tr!('t2, rt::lt(&c3_1, &c3_2)) } } { rt::tr!('t2, rt::get(&rt::tr!('t2, rt::index(&v_candidates, &v_index)), rt::k(K + 0 /* reply */))) } else { rt::k(K + 1 /*  */).clone() };
        if !rt::truthy(&rt::tr!('t2, rt::call(&v_speaks_of_a_past.clone(), &[v_reply.clone()], &[]))) {
            return Ok(v_index.clone());
        }
        if rt::tr!('t2, rt::ge(&rt::tr!('t2, self::_priority(&[rt::tr!('t2, rt::index(&v_candidates, &v_index))])), &rt::g(n::G_SAFETY))) {
            return Ok(v_index.clone());
        }
        'l5: for x4 in rt::tr!('t2, rt::iter(&rt::tr!('t2, rt::b(B::enumerate, &[v_candidates.clone()], &[])))) {
            let w6 = x4;
            let u6 = rt::tr!('t2, rt::unpack(&w6, 2));
            v_other = u6[0].clone();
            v_candidate = u6[1].clone();
            if rt::tr!('t2, rt::lt(&rt::tr!('t2, self::_priority(&[v_candidate.clone()])), &V::Int(0))) {
                continue 'l5;
            }
            if !rt::truthy(&rt::tr!('t2, rt::call(&v_speaks_of_a_past.clone(), &[rt::tr!('t2, rt::get(&v_candidate, rt::k(K + 0 /* reply */)))], &[]))) {
                return Ok(v_other.clone());
            }
        }
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(v_index.clone());
        }
    }
    return Ok(v_index.clone());
}
static SIG__a_past_that_is_not_there: rt::Sig = rt::Sig { name: "_a_past_that_is_not_there", params: &["index", "candidates", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// The chosen candidate, unless it is a whole answer this chat has already been given.
///
/// The never-repeat rule lives inside `_choose`, on the path where every real module claims the
/// line. A follow-up that takes one of the arbiter's other paths - the shape a line asks for, a
/// verdict on the news, a claim, the knowledge base reading the line as the same question - came
/// back with a paragraph the person had read three to nine turns earlier, and it was the same
/// reply word for word:
///
///     my mum fell over / ... / what do i say to her  -> the falls paragraph, five turns back
///     my phone screen is cracked / ... / what should it cost to fix  -> the case paragraph
///     ok back to edinburgh, whats the food like    -> the Edinburgh card, six turns back
///
/// So the reading is asked once, after every rule has had its say (the same place and the same
/// promise as `_a_past_that_is_not_there`): a reply whose words are the words of an answer this
/// chat has already had, to a different question, is passed over when another real candidate is
/// not one. It is passed over, never dropped - where every candidate on the table repeats, the
/// repeat stands, because the answer twice is still better than a shrug (STYLE.md), and the same
/// question asked again keeps its answer (`bot/memory/again.py` frames it, and `_said_before`
/// leaves that turn out of the set). The safety band is never moved: an emergency answer is the
/// turn whatever else is on the table.
///
/// What takes the turn instead has to say something of its own. A nod, a receipt ("Got it - she's
/// ok, just bruised"), a hedge, a pointer back ("what I said above") or another answer the chat
/// has already had is not one, and neither is a line shorter than the length a whole answer
/// starts at: those are the lines that would fit any message (STYLE.md), and the paragraph again
/// is better than one of them. Where a band the arbiter normally stands aside for - the greeting
/// band, which is where a good many of these second sentences live - offers a line that says
/// something of its own, it takes the turn: "Two or three lines is plenty: what happened, what
/// you want, and by when" is a better answer to "what do i say to her" than the falls paragraph
/// the person read five turns ago.
pub fn _an_answer_it_already_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_index = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_heard = V::Undef;
    let mut v_last = V::Undef;
    let mut v_other = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&v_candidates) {
        return Ok(v_index.clone());
    }
    let r7: Result<(), rt::Exc> = 't7: {
        if rt::tr!('t7, rt::ge(&rt::tr!('t7, self::_priority(&[rt::tr!('t7, rt::index(&v_candidates, &v_index))])), &rt::g(n::G_SAFETY))) {
            return Ok(v_index.clone());
        }
        v_heard = rt::tr!('t7, self::_said_before(&[v_memory.clone(), v_text.clone()]));
        if (!rt::truthy(&v_heard) || !rt::tr!('t7, rt::contains(&v_heard, &rt::tr!('t7, self::_content(&[rt::tr!('t7, rt::get(&rt::tr!('t7, rt::index(&v_candidates, &v_index)), rt::k(K + 0 /* reply */)))]))))) {
            return Ok(v_index.clone());
        }
        v_last = rt::tr!('t7, self::_last_reply(&[v_memory.clone()]));
        'l9: for x8 in rt::tr!('t7, rt::iter(&rt::tr!('t7, rt::b(B::enumerate, &[v_candidates.clone()], &[])))) {
            let w10 = x8;
            let u10 = rt::tr!('t7, rt::unpack(&w10, 2));
            v_other = u10[0].clone();
            v_candidate = u10[1].clone();
            if rt::eq(&v_other, &v_index) {
                continue 'l9;
            }
            if rt::tr!('t7, rt::ge(&rt::tr!('t7, self::_priority(&[v_candidate.clone()])), &rt::g(n::G_SAFETY))) {
                continue 'l9;
            }
            v_reply = rt::tr!('t7, rt::get(&v_candidate, rt::k(K + 0 /* reply */)));
            if (rt::tr!('t7, rt::contains(&v_heard, &rt::tr!('t7, self::_content(&[v_reply.clone()])))) || rt::truthy(&rt::tr!('t7, self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(false)])))) {
                continue 'l9;
            }
            if (rt::truthy(&rt::tr!('t7, rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[]))) || rt::truthy(&rt::tr!('t7, self::_points_back(&[v_reply.clone()])))) {
                continue 'l9;
            }
            if rt::tr!('t7, rt::lt(&V::int(rt::tr!('t7, rt::len(&rt::tr!('t7, rt::split(&rt::tr!('t7, self::_content(&[v_reply.clone()]))))))), &rt::g(n::G__SAID_BEFORE_WORDS))) {
                continue 'l9;
            }
            return Ok(v_other.clone());
        }
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            return Ok(v_index.clone());
        }
    }
    return Ok(v_index.clone());
}
static SIG__an_answer_it_already_gave: rt::Sig = rt::Sig { name: "_an_answer_it_already_gave", params: &["index", "candidates", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// Whether this line asks for something said earlier, and there is an earlier turn to hold it.
///
/// `recall.ask` reads the fact-shaped asks ("what is my name", "do you remember my budget"),
/// `repeat.asked_back` reads the asks for a figure the person gave ("what was my target again"),
/// and `lineback.an_earlier_turn` reads every other ask for something said earlier, including the
/// ones that name the kind of detail and no past act ("and what make is the boiler" against their
/// "its a worcester bosch"). All three are the memory lane's readings; this only asks whether any
/// of them has an answer.
pub fn _a_recall_from_an_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&rt::call(&rt::g(n::G__there_is_a_chat), &[v_memory.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    let r11: Result<(), rt::Exc> = 't11: {
        if (!rt::is_none(&rt::g(n::G__recall)) && rt::truthy(&rt::tr!('t11, rt::method(&rt::g(n::G__recall), "ask", &[v_text.clone()], &[])))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e11) = r11 {
        {
        }
    }
    let r12: Result<(), rt::Exc> = 't12: {
        if (!rt::is_none(&rt::g(n::G__repeat)) && rt::truthy(&rt::tr!('t12, rt::method(&rt::g(n::G__repeat), "asked_back", &[v_text.clone(), v_memory.clone()], &[])))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e12) = r12 {
        {
        }
    }
    let r13: Result<(), rt::Exc> = 't13: {
        return Ok(V::Bool((!rt::is_none(&rt::g(n::G__lineback)) && rt::truthy(&rt::tr!('t13, rt::method(&rt::g(n::G__lineback), "an_earlier_turn", &[v_text.clone(), v_memory.clone()], &[]))))));
        Ok(())
    };
    if let Err(e13) = r13 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_recall_from_an_earlier_turn: rt::Sig = rt::Sig { name: "_a_recall_from_an_earlier_turn", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The earlier line of theirs that gives the kind of detail this line asks for, or None.
///
/// Read by the memory lane (`bot/memory/kinds.py`, through `bot/memory/lineback.py`), so the
/// arbiter keeps no vocabulary of its own.
pub fn _the_kind_line_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (rt::is_none(&rt::g(n::G__lineback)) || !rt::truthy(&rt::call(&rt::g(n::G__there_is_a_chat), &[v_memory.clone()], &[])?)) {
        return Ok(V::None);
    }
    let r14: Result<(), rt::Exc> = 't14: {
        return Ok(rt::tr!('t14, rt::method(&rt::g(n::G__lineback), "the_kind_they_gave", &[v_text.clone(), v_memory.clone()], &[])));
        Ok(())
    };
    if let Err(e14) = r14 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_kind_line_they_gave: rt::Sig = rt::Sig { name: "_the_kind_line_they_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The seed rule: the first real candidate, or the first fallback.
pub fn _seed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    'l16: for x15 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w17 = x15;
        let u17 = rt::unpack(&w17, 2)?;
        v_index = u17[0].clone();
        v_candidate = u17[1].clone();
        if rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__seed: rt::Sig = rt::Sig { name: "_seed", params: &["candidates"], positional: 1, vararg: false, kwarg: false };

pub fn _priority(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_priority = V::Undef;
    v_priority = rt::method(&v_candidate, "get", &[rt::k(K + 2 /* priority */).clone(), V::Int(0)], &[])?;
    if (rt::isa(&v_priority, &[B::bool]) || !rt::isa(&v_priority, &[B::int, B::float])) {
        return Ok(V::Int(0));
    }
    return Ok(v_priority.clone());
}
static SIG__priority: rt::Sig = rt::Sig { name: "_priority", params: &["candidate"], positional: 1, vararg: false, kwarg: false };

/// The foods the line says somebody at the table will not eat, read by the kitchen.
///
/// The kitchen's list also names what the cupboard has run out of, and reads "not allergic" as
/// an allergy, so those two shapes are left out here: neither is a reason to pass over an answer.
pub fn _the_food_the_line_refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_said = V::Undef;
    if rt::is_none(&rt::g(n::G__cooking)) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&v_understood)) {
        v_understood = { let mut d18 = rt::Dict::default();
rt::dict_put(&mut d18, rt::k(K + 4 /* clean */).clone(), v_text.clone())?;
V::dict(d18) };
    }
    v_said = rt::lower(&rt::str(&{ let o21 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o20) { o20 } else { { let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } } } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__ALLERGY_LIFTED), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    if { let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::b(B::getattr_, &[rt::g(n::G__cooking), rt::k(K + 6 /* SHORTAGE_WORDS */).clone(), rt::k(K + 7).clone()], &[])?)? {
    let v_phrase = x23;
    if rt::contains(&v_said, &v_phrase)? { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    let r24: Result<(), rt::Exc> = 't24: {
        return Ok(rt::tr!('t24, rt::b(B::frozenset, &[rt::tr!('t24, rt::method(&rt::g(n::G__cooking), "refused_foods", &[v_understood.clone()], &[]))], &[])));
        Ok(())
    };
    if let Err(e24) = r24 {
        {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        }
    }
    unreachable!();
}
static SIG__the_food_the_line_refused: rt::Sig = rt::Sig { name: "_the_food_the_line_refused", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the first sentence of the reply offers a food the line refused.
///
/// Only the first mention of each food is read, and only the words just around it: a reply that
/// opens on the refusal ("No mushrooms then: leave them out", "Egg free: ...", "nut-free") has
/// answered it, while "Half the plate vegetables..." has not. The first sentence is what the
/// person reads before deciding whether the answer heard them.
pub fn _offers_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_refused = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_words = V::Undef;
    let mut v_food = V::Undef;
    let mut v_names = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_near = V::Undef;
    v_first = rt::lower(&rt::index(&rt::b(B::re_split, &[rt::k(K + 8 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o25 = v_reply.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } }))?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?)?;
    v_words = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 9 /* [a-z']+ */).clone(), v_first.clone()], &[])?)? {
    let v_word = x27;
    l26.push(rt::method(&v_word, "replace", &[rt::k(K + 10 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?);
    }
l26 });
    'l29: for x28 in rt::iter(&v_refused)? {
        v_food = x28;
        v_names = rt::set(vec![v_food.clone(), rt::add(&v_food, rt::k(K + 11 /* s */))?])?;
        if rt::truthy(&rt::method(&v_food, "endswith", &[rt::k(K + 12 /* y */).clone()], &[])?) {
            let _ = rt::method(&v_names, "add", &[rt::add(&rt::slice(&v_food, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ies */))?], &[])?;
        }
        if rt::truthy(&rt::method(&v_food, "endswith", &[rt::k(K + 14 /* f */).clone()], &[])?) {
            let _ = rt::method(&v_names, "add", &[rt::add(&rt::slice(&v_food, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 15 /* ves */))?], &[])?;
        }
        'l31: for x30 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
            let w32 = x30;
            let u32 = rt::unpack(&w32, 2)?;
            v_place = u32[0].clone();
            v_word = u32[1].clone();
            if !rt::contains(&v_names, &v_word)? {
                continue 'l31;
            }
            v_near = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &V::Int(5))?], &[])?, &rt::add(&v_place, &V::Int(5))?, &V::None)?;
            if !{ let mut r33 = false;
            'g33: for x34 in rt::iter(&v_near)? {
            let v_undone = x34;
            if rt::contains(&rt::g(n::G__REFUSAL_UNDONE), &v_undone)? { r33 = true; break 'g33; }
            }
r33 } {
                return Ok(V::Bool(true));
            }
            break 'l31;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__offers_the_food: rt::Sig = rt::Sig { name: "_offers_the_food", params: &["reply", "refused"], positional: 2, vararg: false, kwarg: false };

/// True when a candidate hands back the very thing the person has just ruled out.
///
/// "what should i cook tonight" / "not curry, something else" was answered "Quick: chickpea curry
/// in 25, or a sweet potato curry if you have 30 minutes" - the thing the line refused, twice -
/// because the kitchen's answer outranks the composer's claim on PRIORITY, and the rule that
/// passes over a reply offering a refused *food* only runs after the claims. The rule-out reading
/// already knows the thing, so it is read here once and the claim is not given up to a candidate
/// that offers it. A reply that names the thing in order to leave it out ("none of that was a
/// curry") is answering the refusal, and keeps the turn.
pub fn _offers_what_the_line_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_thing = V::Undef;
    let mut v__kept = V::Undef;
    let mut v__opening = V::Undef;
    if rt::is_none(&rt::g(n::G__ruledout)) {
        return Ok(V::Bool(false));
    }
    let r35: Result<(), rt::Exc> = 't35: {
        let w36 = rt::tr!('t35, rt::method(&rt::g(n::G__ruledout), "_rules_out_what_i_never_said", &[v_text.clone(), v_memory.clone()], &[]));
        let u36 = rt::tr!('t35, rt::unpack(&w36, 3));
        v_thing = u36[0].clone();
        v__kept = u36[1].clone();
        v__opening = u36[2].clone();
        Ok(())
    };
    if let Err(e35) = r35 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_offers_the_food(&[{ let o37 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 1 /*  */).clone() } }, rt::b(B::frozenset, &[V::tuple(vec![v_thing.clone()])], &[])?])?);
}
static SIG__offers_what_the_line_ruled_out: rt::Sig = rt::Sig { name: "_offers_what_the_line_ruled_out", params: &["candidate", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The thing the line rules out of the answer above it, in the person's own words, or "".
pub fn _the_thing_the_line_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v__kept = V::Undef;
    let mut v__opening = V::Undef;
    if rt::is_none(&rt::g(n::G__ruledout)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let r38: Result<(), rt::Exc> = 't38: {
        let w39 = rt::tr!('t38, rt::method(&rt::g(n::G__ruledout), "_rules_out_what_i_never_said", &[v_text.clone(), v_memory.clone()], &[]));
        let u39 = rt::tr!('t38, rt::unpack(&w39, 3));
        v_thing = u39[0].clone();
        v__kept = u39[1].clone();
        v__opening = u39[2].clone();
        Ok(())
    };
    if let Err(e38) = r38 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    return Ok({ let o40 = v_thing.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } });
}
static SIG__the_thing_the_line_ruled_out: rt::Sig = rt::Sig { name: "_the_thing_the_line_ruled_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when every answer above the floor hands back the thing the line just ruled out.
pub fn _every_real_answer_offers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_index = a[2].clone();
    let mut v_others = V::Undef;
    v_others = V::list({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&v_candidates)? {
    let v_candidate = x42;
    if !(!rt::is(&v_candidate, &rt::index(&v_candidates, &v_index)?) && rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? && rt::lt(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_SAFETY))? && rt::truthy(&rt::strip(&rt::str(&{ let o43 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } }))?)) { continue; }
    l41.push(v_candidate.clone());
    }
l41 });
    if !rt::truthy(&v_others) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r44 = true;
    'g44: for x45 in rt::iter(&v_others)? {
    let v_candidate = x45;
    if !rt::truthy(&self::_offers_the_food(&[{ let o46 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }, rt::b(B::frozenset, &[V::tuple(vec![v_thing.clone()])], &[])?])?) { r44 = false; break 'g44; }
    }
r44 }));
}
static SIG__every_real_answer_offers: rt::Sig = rt::Sig { name: "_every_real_answer_offers", params: &["thing", "candidates", "index"], positional: 3, vararg: false, kwarg: false };

/// The answer above with the thing the line ruled out taken out of it, when a module offered it.
///
/// The composer writes that cut (`bot/compose/limit.py`), and it is the answer the line asked for.
/// It reads as a repeat only because most of it is the answer already on the screen, which is what
/// a limit on an answer leaves.
pub fn _the_cut_the_line_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::get(&v_understood, rt::k(K + 16 /* constraint */))?)) {
        return Ok(V::None);
    }
    let r47: Result<(), rt::Exc> = 't47: {
        v_wanted = rt::tr!('t47, crate::compose::limit::reply_for(&[v_understood.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e47) = r47 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_wanted = rt::strip(&rt::str(&v_wanted))?;
    'l49: for x48 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w50 = x48;
        let u50 = rt::unpack(&w50, 2)?;
        v_index = u50[0].clone();
        v_candidate = u50[1].clone();
        if rt::eq(&rt::strip(&rt::str(&{ let o51 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_wanted) {
            return Ok(v_index.clone());
        }
    }
    Ok(V::None)
}
static SIG__the_cut_the_line_asked_for: rt::Sig = rt::Sig { name: "_the_cut_the_line_asked_for", params: &["memory", "candidates"], positional: 2, vararg: false, kwarg: false };

/// The numbers in the person's own recent lines, which a reply may say back without a unit.
pub fn _the_figures_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_one = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_said = V::list(vec![]);
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    'l53: for x52 in rt::iter(&rt::slice(&if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) }, &V::Int(-8), &V::None, &V::None)?)? {
        v_one = x52;
        v_text = if rt::isa(&v_one, &[B::dict]) { rt::get(&v_one, rt::k(K + 18 /* user */))? } else { V::None };
        if rt::isa(&v_text, &[B::str]) {
            let _ = rt::method(&v_said, "extend", &[rt::method(&rt::g(n::G_A_FIGURE), "findall", &[v_text.clone()], &[])?], &[])?;
        }
    }
    return Ok(rt::b(B::frozenset, &[v_said.clone()], &[])?);
}
static SIG__the_figures_they_gave: rt::Sig = rt::Sig { name: "_the_figures_they_gave", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the reply names one of the figures the person gave, in any unit or none.
pub fn _says_back_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_figures = a[1].clone();
    if !rt::truthy(&v_figures) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r54 = false;
    'g54: for x55 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "findall", &[rt::str(&{ let o56 = v_reply.clone(); if rt::truthy(&o56) { o56 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_one = x55;
    if rt::contains(&v_figures, &v_one)? { r54 = true; break 'g54; }
    }
r54 }));
}
static SIG__says_back_one_of: rt::Sig = rt::Sig { name: "_says_back_one_of", params: &["reply", "figures"], positional: 2, vararg: false, kwarg: false };

/// The candidates whose reply carries the figure a how-much line asks for, or the pool.
///
/// "my car needs a service" / "how much" was answered "12 months." by the memory store, which
/// had the same card's duration and not its £150 to £250, while the answers candidate had the
/// price. A how-much line that asks for an amount wants a figure in a unit or a currency, so a
/// candidate without one stands down when another has it. A ceiling ask is left alone, because
/// "no amount is safe" is the answer and has no figure. Nothing changes when every candidate
/// lacks a figure, or every one has it: the first candidate still takes the turn.
pub fn _the_candidates_with_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_pool = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_line = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_money = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_to_work_out = V::Undef;
    let mut v_with_figure = V::Undef;
    let mut v_says_it_back = V::Undef;
    let mut v_bare_echo = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_has_figure = V::Undef;
    let mut v_quotes = V::Undef;
    let mut v_new_figures = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 20 /* wants */))?, "amount")) {
        return Ok(v_pool.clone());
    }
    v_line = rt::str(&{ let o57 = v_text.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21 /* \\bhow much\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(v_pool.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CEILING), "search", &[v_line.clone()], &[])?) {
        v_plain = V::list({ let mut l58: Vec<V> = Vec::new();
        for x59 in rt::iter(&v_pool)? {
        let v_index = x59;
        if !!rt::truthy(&rt::method(&rt::g(crate::compose::limit::n::G_FRAME), "match", &[rt::strip(&rt::str(&{ let o60 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) { continue; }
        l58.push(v_index.clone());
        }
l58 });
        return Ok({ let o61 = v_plain.clone(); if rt::truthy(&o61) { o61 } else { v_pool.clone() } });
    }
    v_money = rt::get(&rt::g(crate::memory::narrow::n::G_SIGNALS), rt::k(K + 22 /* money */))?;
    v_figure = V::tuple(vec![v_money.clone(), rt::get(&rt::g(crate::memory::narrow::n::G_SIGNALS), rt::k(K + 19 /* amount */))?]);
    v_theirs = self::_the_figures_they_gave(&[v_memory.clone()])?;
    v_subject = V::set({ let mut t62 = rt::Set::default();
    for x63 in rt::iter(&rt::bit_or(&rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_line)?], &[])?], &[])?, &self::_carried_words(&[v_memory.clone()])?)?)? {
    let v_word = x63;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && !rt::contains(&rt::g(n::G_GENERIC), &v_word)?) { continue; }
    let y62 = v_word.clone();
    rt::set_put(&mut t62, y62)?;
    }
t62 });
    v_to_work_out = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SUM_TO_WORK_OUT), "search", &[v_line.clone()], &[])?));
    let p64_0 = V::list(vec![]);
    let p64_1 = V::list(vec![]);
    let p64_2 = V::list(vec![]);
    v_with_figure = p64_0;
    v_says_it_back = p64_1;
    v_bare_echo = p64_2;
    'l66: for x65 in rt::iter(&v_pool)? {
        v_index = x65;
        v_reply = rt::str(&{ let o67 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 1 /*  */).clone() } });
        v_has_figure = V::Bool({ let mut r68 = false;
        'g68: for x69 in rt::iter(&v_figure)? {
        let v_signal = x69;
        if (rt::truthy(&v_signal) && rt::truthy(&rt::method(&v_signal, "search", &[v_reply.clone()], &[])?)) { r68 = true; break 'g68; }
        }
r68 });
        v_quotes = self::_says_back_one_of(&[v_reply.clone(), v_theirs.clone()])?;
        if !(rt::truthy(&v_has_figure) || rt::truthy(&v_quotes)) {
            continue 'l66;
        }
        if rt::truthy(&v_quotes) {
            v_new_figures = rt::sub(&V::set({ let mut t70 = rt::Set::default();
            for x71 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "findall", &[v_reply.clone()], &[])?)? {
            let v_one = x71;
            let y70 = v_one.clone();
            rt::set_put(&mut t70, y70)?;
            }
t70 }), &v_theirs)?;
            if (rt::truthy(&v_new_figures) && (rt::truthy(&rt::method(&v_money, "search", &[v_reply.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_WORKED_OUT), "search", &[v_reply.clone()], &[])?))) {
                let _ = rt::method(&v_says_it_back, "append", &[v_index.clone()], &[])?;
            } else {
                if (!rt::truthy(&v_new_figures) && !rt::truthy(&v_to_work_out)) {
                    let _ = rt::method(&v_bare_echo, "append", &[v_index.clone()], &[])?;
                }
            }
            continue 'l66;
        }
        if rt::truthy(&v_subject) {
            v_said = V::set({ let mut t72 = rt::Set::default();
            for x73 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_reply)?], &[])?)? {
            let v_word = x73;
            if !rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? { continue; }
            let y72 = v_word.clone();
            rt::set_put(&mut t72, y72)?;
            }
t72 });
            if !{ let mut r74 = false;
            'g74: for x75 in rt::iter(&v_subject)? {
            let v_word = x75;
            for x76 in rt::iter(&v_said)? {
            let v_one = x76;
            if rt::truthy(&rt::call(&rt::g(n::G__the_same_word), &[v_word.clone(), v_one.clone()], &[])?) { r74 = true; break 'g74; }
            }
            }
r74 } {
                continue 'l66;
            }
        }
        let _ = rt::method(&v_with_figure, "append", &[v_index.clone()], &[])?;
    }
    'l78: for x77 in rt::iter(&V::tuple(vec![v_bare_echo.clone(), v_says_it_back.clone(), v_with_figure.clone()]))? {
        v_best = x77;
        if (rt::truthy(&v_best) && rt::lt(&V::int(rt::len(&v_best)?), &V::int(rt::len(&v_pool)?))?) {
            return Ok(v_best.clone());
        }
    }
    return Ok(v_pool.clone());
}
static SIG__the_candidates_with_a_figure: rt::Sig = rt::Sig { name: "_the_candidates_with_a_figure", params: &["text", "memory", "candidates", "pool"], positional: 4, vararg: false, kwarg: false };

/// The months a line amends, or an empty set when the line is not an amendment.
///
/// "actually we fly in september" four turns into a Spain chat: the answers module matched the
/// word "fly" to the fruit-fly entry - the insect - and that card took the turn off the composer's
/// line, which had the month they had just corrected. A knowledge entry that matched a word inside
/// an amendment is about something else.
pub fn _amends_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_months = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o79 = v_text.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G__AN_AMENDMENT), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_months = V::set({ let mut t80 = rt::Set::default();
    for x81 in rt::iter(&rt::method(&rt::g(n::G__MONTHS), "findall", &[v_said.clone()], &[])?)? {
    let v_month = x81;
    let y80 = rt::lower(&v_month)?;
    rt::set_put(&mut t80, y80)?;
    }
t80 });
    return Ok(if (rt::eq(&V::int(rt::len(&v_months)?), &V::Int(1)) && rt::truthy(&rt::get(&v_memory, rt::k(K + 17 /* turns */))?)) { v_months.clone() } else { rt::b(B::set, &[], &[])? });
}
static SIG__amends_a_detail: rt::Sig = rt::Sig { name: "_amends_a_detail", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The candidates whose reply says the month the line just amended, best first, or the pool.
///
/// Where more than one reply names it, the words cannot say which one is the answer, so the order
/// is left alone. Where none does, the amendment was not about the month and the reading was
/// wrong - the fruit-fly card on "actually we fly in september" is a knowledge entry that matched
/// the word "fly" inside the amendment, and the reply that says September is the one that heard it.
pub fn _the_candidates_that_hand_the_detail_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_months = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_pool = a[2].clone();
    let mut v_holding = V::Undef;
    v_holding = V::list({ let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(&v_pool)? {
    let v_index = x83;
    if !rt::meets(&v_months, &V::set({ let mut t84 = rt::Set::default();
    for x85 in rt::iter(&rt::method(&rt::g(n::G__MONTHS), "findall", &[rt::str(&{ let o86 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_month = x85;
    let y84 = rt::lower(&v_month)?;
    rt::set_put(&mut t84, y84)?;
    }
t84 }))? { continue; }
    l82.push(v_index.clone());
    }
l82 });
    if !rt::eq(&V::int(rt::len(&v_holding)?), &V::Int(1)) {
        return Ok(v_pool.clone());
    }
    return Ok(rt::add(&v_holding, &V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&v_pool)? {
    let v_index = x88;
    if !!rt::eq(&v_index, &rt::index(&v_holding, &V::Int(0))?) { continue; }
    l87.push(v_index.clone());
    }
l87 }))?);
}
static SIG__the_candidates_that_hand_the_detail_back: rt::Sig = rt::Sig { name: "_the_candidates_that_hand_the_detail_back", params: &["months", "candidates", "pool"], positional: 3, vararg: false, kwarg: false };

/// True when a reply ends by asking the person something, so it picks the turn up again.
///
/// "Nothing in that says how serious it is. ... Where is the worry?" has the shape of a yes or a
/// no and says nothing about the boiler: the question at the end asks the person to say the
/// doubt again. "Yes, that is how it is normally handled. What would matter is a change in it."
/// answers, and keeps its turn.
pub fn _asks_it_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_cut = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o89 = v_reply.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_last = rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 23 /* \n */).clone(), rt::k(K + 24 /*   */).clone()], &[])?, "rstrip", &[], &[])?;
    v_cut = rt::b(B::max, &[rt::method(&v_last, "rfind", &[rt::k(K + 25 /* .  */).clone()], &[])?, rt::method(&v_last, "rfind", &[rt::k(K + 26 /* !  */).clone()], &[])?, rt::method(&v_last, "rfind", &[rt::k(K + 27 /* ?  */).clone()], &[])?], &[])?;
    return Ok(V::Bool(rt::contains(&if rt::ge(&v_cut, &V::Int(0))? { rt::slice(&v_last, &rt::add(&v_cut, &V::Int(2))?, &V::None, &V::None)? } else { v_last.clone() }, rt::k(K + 28 /* ? */))?));
}
static SIG__asks_it_back: rt::Sig = rt::Sig { name: "_asks_it_back", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The candidates whose reply gives the shape of answer the line asked for, or the pool.
///
/// The figure rule below was the first of these and the only one: a how-much line was owed a
/// figure, and a candidate without one stood down when another had it. The same is true of every
/// shape the understanding lane's reading can name - a time, a place, a person, a pick, a yes or
/// a no, the steps, the reason, the meaning - and the shape is not the composer's business, so it
/// is read once, in `bot/compose/fit.py`, and honoured here for all of them. "my boiler keeps
/// losing pressure" / "is that normal" was answered by the memory store reading the last answer
/// back under a repeat frame while the composer's verdict line was in the candidates.
///
/// Only a candidate that *definitely* misses the shape stands down, and only for one that
/// definitely gives it: where the words cannot tell, the order is left alone. `amount` keeps its
/// own reading, because a figure has to be in a unit or a currency and has to be about the thing
/// the line named, and that care is worth keeping.
pub fn _the_candidates_that_give_the_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_pool = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_want = V::Undef;
    let mut v_words = V::Undef;
    let mut v_subject_known = V::Undef;
    let mut v_giving = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_pool.clone());
    }
    v_want = rt::get(&v_understood, rt::k(K + 20 /* wants */))?;
    if !rt::truthy(&v_want) {
        return Ok(v_pool.clone());
    }
    if rt::eq_str(&v_want, "amount") {
        return Ok(self::_the_candidates_with_a_figure(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), v_pool.clone()])?);
    }
    if rt::contains(&rt::g(crate::compose::fit::n::G_SOFT), &v_want)? {
        return Ok(v_pool.clone());
    }
    if (rt::eq_str(&v_want, "yesno") && rt::truthy(&self::_names_the_answers_figure(&[rt::str(&{ let o90 = rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } }), v_memory.clone()])?)) {
        return Ok(v_pool.clone());
    }
    if rt::truthy(&self::_a_check_on_the_answer(&[rt::str(&{ let o91 = rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 1 /*  */).clone() } })])?) {
        return Ok(v_pool.clone());
    }
    if (!rt::truthy(&v_pool) || !rt::is(&rt::call(&rt::g(crate::compose::fit::n::G_gives), &[rt::str(&{ let o92 = rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }), v_want.clone(), v_text.clone()], &[])?, &V::Bool(false))) {
        return Ok(v_pool.clone());
    }
    v_words = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o93 = v_text.clone(); if rt::truthy(&o93) { o93 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    v_subject_known = if rt::truthy(&v_pool) { self::_names_the_subject(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, v_memory.clone(), v_words.clone()])? } else { V::Bool(true) };
    v_giving = V::list({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
    let v_index = x95;
    if !(rt::is(&rt::call(&rt::g(crate::compose::fit::n::G_gives), &[rt::str(&{ let o96 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } }), v_want.clone(), v_text.clone()], &[])?, &V::Bool(true)) && (!rt::truthy(&v_subject_known) || rt::truthy(&self::_names_the_subject(&[rt::index(&v_candidates, &v_index)?, v_memory.clone(), v_words.clone()])?) || !rt::truthy(&self::_asks_it_back(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?))) { continue; }
    l94.push(v_index.clone());
    }
l94 });
    if !rt::truthy(&v_giving) {
        return Ok(v_pool.clone());
    }
    return Ok(rt::add(&v_giving, &V::list({ let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(&v_pool)? {
    let v_index = x98;
    if !!rt::contains(&v_giving, &v_index)? { continue; }
    l97.push(v_index.clone());
    }
l97 }))?);
}
static SIG__the_candidates_that_give_the_shape: rt::Sig = rt::Sig { name: "_the_candidates_that_give_the_shape", params: &["text", "memory", "candidates", "pool"], positional: 4, vararg: false, kwarg: false };

pub fn _the_line_asks_for_a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_want = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o100 = v_memory.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* understood */))? } else { V::None };
    v_want = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 20 /* wants */))? } else { V::None };
    return Ok(V::Bool(rt::contains(&rt::g(n::G_DOING_WANTS), &v_want)?));
}
static SIG__the_line_asks_for_a_doing: rt::Sig = rt::Sig { name: "_the_line_asks_for_a_doing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _says_what_they_already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SAID_BACK), "match", &[rt::strip(&rt::str(&{ let o101 = v_reply.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG__says_what_they_already_said: rt::Sig = rt::Sig { name: "_says_what_they_already_said", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True for the same word, or a plural or a short ending of it ("service"/"services").
pub fn _the_same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    if rt::eq(&v_one, &v_other) {
        return Ok(V::Bool(true));
    }
    let w102 = rt::b(B::sorted, &[V::tuple(vec![v_one.clone(), v_other.clone()])], &[("key", V::Builtin(B::len))])?;
    let u102 = rt::unpack(&w102, 2)?;
    v_short = u102[0].clone();
    v_long = u102[1].clone();
    return Ok({ let o104 = V::Bool(rt::ge(&V::int(rt::len(&v_short)?), &V::Int(5))?); if !rt::truthy(&o104) { o104 } else { { let o103 = rt::method(&v_long, "startswith", &[v_short.clone()], &[])?; if !rt::truthy(&o103) { o103 } else { V::Bool(rt::le(&rt::sub(&V::int(rt::len(&v_long)?), &V::int(rt::len(&v_short)?))?, &V::Int(2))?) } } } });
}
static SIG__the_same_word: rt::Sig = rt::Sig { name: "_the_same_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The numbers a line names, digits and words counting the same.
pub fn _the_numbers_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::b(B::set, &[], &[])?;
    'l107: for x105 in rt::iter(&rt::method(&rt::g(n::G__FIGURES), "findall", &[rt::lower(&rt::str(&{ let o106 = v_line.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x105;
        if rt::contains(&rt::g(n::G__NUMBER_WORDS), &v_word)? {
            let _ = rt::method(&v_said, "add", &[rt::b(B::float, &[rt::index(&rt::g(n::G__NUMBER_WORDS), &v_word)?], &[])?], &[])?;
            continue 'l107;
        }
        let r108: Result<(), rt::Exc> = 't108: {
            let _ = rt::tr!('t108, rt::method(&v_said, "add", &[rt::tr!('t108, rt::b(B::float, &[rt::tr!('t108, rt::method(&v_word, "replace", &[rt::k(K + 30 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[]))], &[]))], &[]));
            Ok(())
        };
        if let Err(e108) = r108 {
            if e108.is(&[rt::Kind::ValueError]) {
                continue 'l107;
            } else
            {
            return Err(e108);
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_numbers_in: rt::Sig = rt::Sig { name: "_the_numbers_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a reply takes up a number the answer above named.
///
/// "i walk 10 minutes a day" got an answer that named twenty minutes, and "will that work" was
/// answered "10 minutes is short of the 20 minutes that answer named." That is the yes or the no
/// the person asked for - it is the comparison against the method - but the reader that looks for
/// a yes or a no word cannot see one in it, so the turn went to a reply that only sounds like one.
/// A reply that puts the answer's own figure back to the person is answering the check.
pub fn _names_the_answers_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    v_mine = self::_the_numbers_in(&[v_reply.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_mine) && rt::meets(&v_mine, &self::_the_numbers_in(&[self::_last_reply(&[v_memory.clone()])?])?)?)));
}
static SIG__names_the_answers_figure: rt::Sig = rt::Sig { name: "_names_the_answers_figure", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a reply says why a thing works, which is the better answer to a check on it.
///
/// "im trying to stop biting my nails" / "i chew gum instead" / "does that actually work" was
/// answered "A bitter-tasting polish from the pharmacy works because it makes you aware of the
/// bite", and that is the method explained rather than the method agreed with - a person asking
/// whether a thing works is served by the reason as well as by the yes. Only that shape stands
/// aside; a card that sells something else ("Get a 3kW one for speed") does not.
pub fn _explains_the_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = rt::lower(&rt::str(&{ let o109 = v_reply.clone(); if rt::truthy(&o109) { o109 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::contains(&v_flat, rt::k(K + 32 /*  because  */))? && rt::contains(&v_flat, rt::k(K + 31 /* work */))?)));
}
static SIG__explains_the_method: rt::Sig = rt::Sig { name: "_explains_the_method", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The candidate that gives back the figure the line asked for, or None.
///
/// "Is there an earlier turn?" is answered once per turn, before any module runs
/// (`memory["understood"]["looks_back"]`, read by bot/memory/recall.py), and this is that answer
/// used as one rule instead of a check inside each module: a line pointing back at a figure of
/// the person's own gets the reply that carries the figure. Without it a module that never looks
/// back answers with a figure of its own: "the flight is 4 hours" then "how many hours was the
/// flight" was "Two hours.", and the same shape took "how many nights is that" after "im going
/// for 5 nights" to a date card.
///
/// Only a figure is enforced here, and only when the store holds one: a look-back whose thing has
/// no figure to carry ("back to the boiler") is left to the modules, and a candidate that already
/// says the figure keeps its place in the order.
pub fn _the_figure_they_asked_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_index = V::Undef;
    if (rt::is_none(&rt::g(n::G__repeat)) || rt::is_none(&rt::g(n::G__recall))) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::get(&v_understood, rt::k(K + 33 /* looks_back */))?)) {
        return Ok(V::None);
    }
    let r110: Result<(), rt::Exc> = 't110: {
        v_figure = rt::tr!('t110, rt::method(&rt::g(n::G__repeat), "the_figure_they_gave", &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e110) = r110 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_figure) {
        return Ok(V::None);
    }
    'l112: for x111 in rt::iter(&v_real)? {
        v_index = x111;
        if rt::truthy(&rt::method(&rt::g(n::G__repeat), "carries_the_figure", &[v_figure.clone(), { let o113 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o113) { o113 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_figure_they_asked_back: rt::Sig = rt::Sig { name: "_the_figure_they_asked_back", params: &["candidates", "real", "memory", "text"], positional: 4, vararg: false, kwarg: false };

/// The content words of a report line - the thing the person says they have.
pub fn _the_words_the_report_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o114 = v_text.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::tuple({ let mut l115: Vec<V> = Vec::new();
    for x116 in rt::iter(&rt::method(&rt::g(n::G_A_CONTENT_WORD), "findall", &[v_said.clone()], &[])?)? {
    let v_word = x116;
    if !!rt::contains(&rt::g(n::G_REPORT_STOP), &v_word)? { continue; }
    l115.push(v_word.clone());
    }
l115 }));
}
static SIG__the_words_the_report_names: rt::Sig = rt::Sig { name: "_the_words_the_report_names", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line only reports that the person has something.
pub fn _a_report_and_no_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o117 = v_text.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_MY_OWN_REPORT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_REPORT_ASKS), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_report_and_no_ask: rt::Sig = rt::Sig { name: "_a_report_and_no_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply answers the report: about its thing, and not a definition or a nod.
pub fn _is_advice_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::str(&{ let o118 = v_reply.clone(); if rt::truthy(&o118) { o118 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_A_REPORT_NOD), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DEFINITION), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(10))? {
        return Ok(V::Bool(false));
    }
    v_low = rt::add(&rt::add(rt::k(K + 24 /*   */), &rt::b(B::re_sub, &[rt::k(K + 34 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 24 /*   */).clone(), rt::lower(&v_said)?], &[])?)?, rt::k(K + 24 /*   */))?;
    return Ok(V::Bool({ let mut r119 = false;
    'g119: for x120 in rt::iter(&rt::b(B::set, &[v_words.clone()], &[])?)? {
    let v_word = x120;
    if rt::contains(&v_low, &rt::add(rt::k(K + 24 /*   */), &v_word)?)? { r119 = true; break 'g119; }
    }
r119 }));
}
static SIG__is_advice_about: rt::Sig = rt::Sig { name: "_is_advice_about", params: &["reply", "words"], positional: 2, vararg: false, kwarg: false };

/// How many of the report's words the reply names - how close it is to what was said.
pub fn _how_much_it_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 24 /*   */), &rt::b(B::re_sub, &[rt::k(K + 34 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 24 /*   */).clone(), rt::lower(&rt::str(&{ let o121 = v_reply.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?, rt::k(K + 24 /*   */))?;
    return Ok(rt::b(B::sum, &[rt::generator({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&rt::b(B::set, &[v_words.clone()], &[])?)? {
    let v_word = x123;
    if !rt::contains(&v_low, &rt::add(rt::k(K + 24 /*   */), &v_word)?)? { continue; }
    l122.push(V::Int(1));
    }
l122 })], &[])?);
}
static SIG__how_much_it_names: rt::Sig = rt::Sig { name: "_how_much_it_names", params: &["reply", "words"], positional: 2, vararg: false, kwarg: false };

/// The candidate that advises about the thing the line reports, when the turn went to a fact.
///
/// Reads only the pool of real answers, only when the reply that won is the definition of the
/// thing the line reports, and only when another candidate answers that same thing. Returns None
/// for every other line, so nothing else changes.
pub fn _the_advice_over_a_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_chosen = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_won = V::Undef;
    let mut v_low = V::Undef;
    let mut v_best_index = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_best_chat = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_score = V::Undef;
    let mut v_is_chat = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_pool)?), &V::Int(2))? || !rt::truthy(&self::_a_report_and_no_ask(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_words = self::_the_words_the_report_names(&[v_text.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_won = { let o124 = rt::get(&rt::index(&v_candidates, &v_chosen)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o124) { o124 } else { rt::k(K + 1 /*  */).clone() } };
    v_low = rt::add(&rt::add(rt::k(K + 24 /*   */), &rt::b(B::re_sub, &[rt::k(K + 34 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 24 /*   */).clone(), rt::lower(&rt::str(&v_won))?], &[])?)?, rt::k(K + 24 /*   */))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_DEFINITION), "match", &[v_won.clone()], &[])?) || !{ let mut r125 = false;
    'g125: for x126 in rt::iter(&v_words)? {
    let v_word = x126;
    if rt::contains(&v_low, &rt::add(rt::k(K + 24 /*   */), &v_word)?)? { r125 = true; break 'g125; }
    }
r125 }) {
        return Ok(V::None);
    }
    let p127_0 = V::None;
    let p127_1 = V::Int(0);
    let p127_2 = V::Bool(true);
    v_best_index = p127_0;
    v_best_score = p127_1;
    v_best_chat = p127_2;
    'l129: for x128 in rt::iter(&v_pool)? {
        v_index = x128;
        if rt::eq(&v_index, &v_chosen) {
            continue 'l129;
        }
        v_reply = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
        if !rt::truthy(&self::_is_advice_about(&[v_reply.clone(), v_words.clone()])?) {
            continue 'l129;
        }
        v_score = self::_how_much_it_names(&[v_reply.clone(), v_words.clone()])?;
        v_is_chat = V::Bool(rt::eq_str(&rt::str(&{ let o130 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } }), "chat"));
        if (rt::gt(&v_score, &v_best_score)? || (rt::eq(&v_score, &v_best_score) && (rt::is_none(&v_best_index) || (rt::truthy(&v_best_chat) && !rt::truthy(&v_is_chat))))) {
            let p131_0 = v_index.clone();
            let p131_1 = v_score.clone();
            let p131_2 = v_is_chat.clone();
            v_best_index = p131_0;
            v_best_score = p131_1;
            v_best_chat = p131_2;
        }
    }
    return Ok(v_best_index.clone());
}
static SIG__the_advice_over_a_definition: rt::Sig = rt::Sig { name: "_the_advice_over_a_definition", params: &["candidates", "pool", "text", "chosen"], positional: 4, vararg: false, kwarg: false };

pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_real = V::Undef;
    let mut v_last = V::Undef;
    let mut v__hears_the_news = V::Undef;
    let mut v_hearing_it = V::Undef;
    let mut v_best = V::Undef;
    let mut v_amended = V::Undef;
    let mut v_every = V::Undef;
    let mut v_handed = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_explained = V::Undef;
    let mut v_back = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_plainer = V::Undef;
    let mut v_handed_back = V::Undef;
    let mut v_front = V::Undef;
    let mut v_index = V::Undef;
    let mut v_held = V::Undef;
    let mut v_with_figure = V::Undef;
    let mut v_instead = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_answering = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_respecting = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_heard = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_was = V::Undef;
    let mut v_shortest = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_said = V::Undef;
    let mut v_choice = V::Undef;
    let mut v_unheard = V::Undef;
    let mut v_says = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_named = V::Undef;
    let mut v_added = V::Undef;
    let mut v_own = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_child_words = V::Undef;
    let mut v_polite = V::Undef;
    let mut v_here = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_gave = V::Undef;
    let mut v_drafted = V::Undef;
    let mut v_about_them = V::Undef;
    let mut v_bye = V::Undef;
    let mut v_left = V::Undef;
    let mut v_sudden = V::Undef;
    let mut v_bot_answer = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_own_taste = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_revised = V::Undef;
    let mut v_step = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_more = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_hurt = V::Undef;
    let mut v_story = V::Undef;
    let mut v_paused = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_target = V::Undef;
    let mut v_keeping = V::Undef;
    let mut v_fit_own = V::Undef;
    let mut v_fit_carried = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_recall_from_earlier = V::Undef;
    let mut v_score = V::Undef;
    let mut v_already_read = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_advice = V::Undef;
    v_real = V::list({ let mut l132: Vec<V> = Vec::new();
    for x133 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
    let u134 = rt::unpack(&x133, 2)?;
    let v_index = u134[0].clone();
    let v_candidate = u134[1].clone();
    if !rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? { continue; }
    l132.push(v_index.clone());
    }
l132 });
    if !rt::truthy(&v_real) {
        return Ok(V::Int(0));
    }
    v_last = self::_last_reply(&[v_memory.clone()])?;
    if (rt::truthy(&v_last) && rt::truthy(&self::_the_line_is_news(&[v_text.clone()])?)) {
        v__hears_the_news = { static SIG: rt::Sig = rt::Sig { name: "_hears_the_news", params: &["index"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_candidates = v_candidates.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_index = a[0].clone();
        return Ok(V::Bool(!rt::truthy(&self::_announces_a_repeat(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)));
}) };
        v_hearing_it = V::list({ let mut l135: Vec<V> = Vec::new();
        for x136 in rt::iter(&v_real)? {
        let v_index = x136;
        if !rt::truthy(&rt::call(&v__hears_the_news.clone(), &[v_index.clone()], &[])?) { continue; }
        l135.push(v_index.clone());
        }
l135 });
        if !rt::truthy(&v_hearing_it) {
            v_hearing_it = V::list({ let mut l137: Vec<V> = Vec::new();
            for x138 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?)? {
            let v_index = x138;
            if !rt::truthy(&rt::call(&v__hears_the_news.clone(), &[v_index.clone()], &[])?) { continue; }
            l137.push(v_index.clone());
            }
l137 });
        }
        if (rt::truthy(&v_hearing_it) && rt::lt(&V::int(rt::len(&v_hearing_it)?), &V::int(rt::len(&v_candidates)?))?) {
            v_real = v_hearing_it.clone();
        }
    }
    v_best = rt::index(&v_real, &V::Int(0))?;
    if rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_best)?])?, &rt::g(n::G_SAFETY))? {
        return Ok(v_best.clone());
    }
    v_amended = self::_amends_a_detail(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_amended) {
        v_every = rt::b(B::list, &[rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?], &[])?;
        v_handed = self::_the_candidates_that_hand_the_detail_back(&[v_amended.clone(), v_candidates.clone(), v_every.clone()])?;
        if !rt::eq(&rt::index(&v_handed, &V::Int(0))?, &v_best) {
            v_real = rt::add(&V::list(vec![rt::index(&v_handed, &V::Int(0))?]), &V::list({ let mut l139: Vec<V> = Vec::new();
            for x140 in rt::iter(&v_real)? {
            let v_index = x140;
            if !!rt::eq(&v_index, &rt::index(&v_handed, &V::Int(0))?) { continue; }
            l139.push(v_index.clone());
            }
l139 }))?;
            v_best = rt::index(&v_handed, &V::Int(0))?;
        }
    }
    if !rt::truthy(&crate::compose::onscreen::earlier_turn(&[v_memory.clone()])?) {
        v_fresh = V::list({ let mut l141: Vec<V> = Vec::new();
        for x142 in rt::iter(&v_real)? {
        let v_index = x142;
        if !!rt::truthy(&crate::compose::onscreen::talks_about_the_conversation(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?) { continue; }
        l141.push(v_index.clone());
        }
l141 });
        if rt::truthy(&v_fresh) {
            v_real = v_fresh.clone();
            v_best = rt::index(&v_fresh, &V::Int(0))?;
        }
    }
    if rt::truthy(&self::_a_check_on_the_answer(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?])?) {
        v_explained = V::list({ let mut l143: Vec<V> = Vec::new();
        for x144 in rt::iter(&v_real)? {
        let v_index = x144;
        if !(!rt::eq(&v_index, &v_best) && rt::truthy(&self::_explains_the_method(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)) { continue; }
        l143.push(v_index.clone());
        }
l143 });
        if !rt::truthy(&v_explained) {
            return Ok(v_best.clone());
        }
        v_best = rt::index(&v_explained, &V::Int(0))?;
    }
    v_back = self::_the_figure_they_asked_back(&[v_candidates.clone(), v_real.clone(), v_memory.clone(), v_text.clone()])?;
    if !rt::is_none(&v_back) {
        return Ok(v_back.clone());
    }
    v_cause = self::_the_cause_asked_for(&[v_candidates.clone(), v_real.clone(), v_text.clone(), v_best.clone()])?;
    if !rt::is_none(&v_cause) {
        return Ok(v_cause.clone());
    }
    v_verdict = self::_verdict_reply(&[v_candidates.clone(), v_text.clone(), v_memory.clone(), v_last.clone(), v_text.clone(), v_best.clone()])?;
    if !rt::is_none(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    v_plainer = self::_a_plainer_reading_of_the_same_answer(&[v_candidates.clone(), v_best.clone(), v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_plainer) {
        return Ok(v_plainer.clone());
    }
    v_handed_back = self::_the_answer_handed_back(&[v_candidates.clone(), v_text.clone(), v_memory.clone(), v_last.clone()])?;
    if !rt::is_none(&v_handed_back) {
        return Ok(v_handed_back.clone());
    }
    if rt::truthy(&self::_the_kind_line_they_gave(&[v_text.clone(), v_memory.clone()])?) {
        v_front = rt::get(&rt::index(&v_candidates, &rt::index(&v_real, &V::Int(0))?)?, rt::k(K + 36 /* module */))?;
        'l146: for x145 in rt::iter(&v_real)? {
            v_index = x145;
            if rt::eq_str(&rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?, "said_back") {
                if (rt::contains(rt::k(K + 38), &v_front)? || rt::eq(&v_index, &rt::index(&v_real, &V::Int(0))?)) {
                    return Ok(v_index.clone());
                }
            }
        }
    }
    v_held = self::_as_it_comes(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), v_last.clone()])?;
    if !rt::is_none(&v_held) {
        v_with_figure = self::_the_candidates_that_give_the_shape(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), rt::add(&V::list(vec![v_held.clone()]), &V::list({ let mut l147: Vec<V> = Vec::new();
        for x148 in rt::iter(&v_real)? {
        let v_index = x148;
        if !!rt::eq(&v_index, &v_held) { continue; }
        l147.push(v_index.clone());
        }
l147 }))?])?;
        if !rt::contains(&v_with_figure, &v_held)? {
            v_held = rt::index(&v_with_figure, &V::Int(0))?;
        } else {
            if (!rt::eq(&rt::index(&v_with_figure, &V::Int(0))?, &v_held) && rt::truthy(&self::_the_line_asks_for_a_doing(&[v_memory.clone()])?) && rt::truthy(&self::_says_what_they_already_said(&[rt::get(&rt::index(&v_candidates, &v_held)?, rt::k(K + 0 /* reply */))?])?)) {
                v_held = rt::index(&v_with_figure, &V::Int(0))?;
            }
        }
        v_instead = self::_claims_instead(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), v_last.clone(), self::_priority(&[rt::index(&v_candidates, &v_held)?])?])?;
        if (!rt::is_none(&v_instead) && rt::truthy(&self::_offers_what_the_line_ruled_out(&[rt::index(&v_candidates, &v_instead)?, v_text.clone(), v_memory.clone()])?)) {
            v_instead = V::None;
        }
        return Ok(if rt::is_none(&v_instead) { v_held.clone() } else { v_instead.clone() });
    }
    v_pool = self::_the_candidates_that_give_the_shape(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), v_real.clone()])?;
    v_real = v_pool.clone();
    v_answering = self::_the_candidates_that_answer_the_ask(&[v_text.clone(), v_candidates.clone(), v_pool.clone()])?;
    if !rt::is_none(&v_answering) {
        v_pool = v_answering.clone();
        v_real = v_answering.clone();
    }
    v_refused = self::_the_food_the_line_refused(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_refused) {
        v_respecting = V::list({ let mut l149: Vec<V> = Vec::new();
        for x150 in rt::iter(&v_pool)? {
        let v_index = x150;
        if !!rt::truthy(&self::_offers_the_food(&[{ let o151 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o151) { o151 } else { rt::k(K + 1 /*  */).clone() } }, v_refused.clone()])?) { continue; }
        l149.push(v_index.clone());
        }
l149 });
        if (rt::truthy(&v_respecting) && rt::lt(&V::int(rt::len(&v_respecting)?), &V::int(rt::len(&v_pool)?))?) {
            v_pool = v_respecting.clone();
            v_real = v_respecting.clone();
        }
    }
    v_cut = self::_the_cut_the_line_asked_for(&[v_memory.clone(), v_candidates.clone()])?;
    if !rt::is_none(&v_cut) {
        return Ok(v_cut.clone());
    }
    if rt::truthy(&v_last) {
        v_heard = self::_said_before(&[v_memory.clone(), v_text.clone()])?;
        v_cut = V::dict(rt::Dict::default());
        'l154: for x153 in rt::iter(&v_pool)? {
            v_index = x153;
            v_words = rt::split(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)?;
            if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(8))? {
                continue 'l154;
            }
            'l156: for x155 in rt::iter(&v_heard)? {
                v_line = x155;
                v_was = rt::split(&v_line)?;
                if (rt::lt(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_was)?))? && rt::truthy(&self::_a_run_of(&[v_was.clone(), v_words.clone()])?)) {
                    let w157 = v_was.clone();
                    rt::set_index(&v_cut, &v_index, w157)?;
                    break 'l156;
                }
            }
        }
        v_fresh = V::list({ let mut l158: Vec<V> = Vec::new();
        for x159 in rt::iter(&v_pool)? {
        let v_index = x159;
        if !(!rt::eq(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?, &v_last) && !rt::truthy(&self::_echoes(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_last.clone(), V::Bool(false)])?) && !rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?], &[])?) && !rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)) { continue; }
        l158.push(v_index.clone());
        }
l158 });
        if rt::truthy(&v_cut) {
            v_held = V::list({ let mut l160: Vec<V> = Vec::new();
            for x161 in rt::iter(&v_fresh)? {
            let v_index = x161;
            if !!rt::contains(&v_cut, &v_index)? { continue; }
            l160.push(v_index.clone());
            }
l160 });
            if (rt::truthy(&v_held) && { let mut r162 = false;
            'g162: for x163 in rt::iter(&v_held)? {
            let v_take = x163;
            for x164 in rt::iter(&v_cut)? {
            let v_gone = x164;
            if rt::truthy(&self::_a_run_of(&[rt::index(&v_cut, &v_gone)?, rt::split(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_take)?, rt::k(K + 0 /* reply */))?])?)?])?) { r162 = true; break 'g162; }
            }
            }
r162 }) {
                v_fresh = v_held.clone();
            }
        }
        if (rt::truthy(&v_fresh) && !rt::contains(&v_heard, &self::_content(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?])?)?) {
            v_fresh = { let o165 = V::list({ let mut l166: Vec<V> = Vec::new();
            for x167 in rt::iter(&v_fresh)? {
            let v_index = x167;
            if !!rt::contains(&v_heard, &self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)? { continue; }
            l166.push(v_index.clone());
            }
l166 }); if rt::truthy(&o165) { o165 } else { v_fresh.clone() } };
        }
        if (rt::truthy(&v_fresh) && rt::truthy(&self::_a_repeat_to_hold(&[v_memory.clone(), v_text.clone()])?) && rt::truthy(&self::_echoes(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?, v_last.clone(), V::Bool(false)])?)) {
            v_fresh = V::list(vec![]);
        }
        if rt::truthy(&v_fresh) {
            v_pool = v_fresh.clone();
        } else {
            if rt::gt(&V::int(rt::len(&v_pool)?), &V::Int(1))? {
                v_shortest = rt::b(B::min, &[v_pool.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["i"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_candidates = v_candidates.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_i = a[0].clone();
                Ok(V::int(rt::len(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_i)?, rt::k(K + 0 /* reply */))?])?)?))
}) })])?;
                v_longest = rt::b(B::max, &[rt::generator({ let mut l168: Vec<V> = Vec::new();
                for x169 in rt::iter(&v_pool)? {
                let v_i = x169;
                l168.push(V::int(rt::len(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_i)?, rt::k(K + 0 /* reply */))?])?)?));
                }
l168 })], &[])?;
                if (rt::truthy(&self::_echoes(&[rt::get(&rt::index(&v_candidates, &v_shortest)?, rt::k(K + 0 /* reply */))?, v_last.clone(), V::Bool(false)])?) && rt::le(&rt::mul(&V::int(rt::len(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_shortest)?, rt::k(K + 0 /* reply */))?])?)?), &V::Int(3))?, &rt::mul(&v_longest, &V::Int(2))?)?) {
                    return Ok(v_shortest.clone());
                }
            }
            v_shorter = self::_a_shorter_said_again(&[v_candidates.clone(), v_last.clone()])?;
            if !rt::is_none(&v_shorter) {
                return Ok(v_shorter.clone());
            }
            v_said = self::_said_it_already(&[v_candidates.clone(), v_text.clone(), v_memory.clone(), v_last.clone()])?;
            if !rt::is_none(&v_said) {
                v_pool = V::list(vec![v_said.clone()]);
            } else {
                v_choice = self::_a_choice_the_answer_did_not_make(&[v_candidates.clone(), v_text.clone(), v_memory.clone(), v_last.clone()])?;
                if !rt::is_none(&v_choice) {
                    v_pool = V::list(vec![v_choice.clone()]);
                } else {
                    if !rt::truthy(&V::list({ let mut l170: Vec<V> = Vec::new();
                    for x171 in rt::iter(&v_pool)? {
                    let v_index = x171;
                    if !rt::eq(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?, &v_last) { continue; }
                    l170.push(v_index.clone());
                    }
l170 })) {
                        v_unheard = V::list({ let mut l172: Vec<V> = Vec::new();
                        for x173 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
                        let u174 = rt::unpack(&x173, 2)?;
                        let v_index = u174[0].clone();
                        let v_candidate = u174[1].clone();
                        if !(!rt::truthy(&self::_echoes(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_last.clone(), V::Bool(false)])?) && rt::truthy(&self::_answers_this_line(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?)) { continue; }
                        l172.push(v_index.clone());
                        }
l172 });
                        if rt::truthy(&v_unheard) {
                            v_pool = v_unheard.clone();
                        }
                        if { let mut r175 = true;
                        'g175: for x176 in rt::iter(&v_pool)? {
                        let v_index = x176;
                        if !rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?) { r175 = false; break 'g175; }
                        }
r175 } {
                            v_says = V::list({ let mut l177: Vec<V> = Vec::new();
                            for x178 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?)? {
                            let v_index = x178;
                            if !(!rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?) && !rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?], &[])?) && rt::truthy(&self::_carries_the_answer(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_memory.clone()])?)) { continue; }
                            l177.push(v_index.clone());
                            }
l177 });
                            if rt::truthy(&v_says) {
                                v_pool = v_says.clone();
                            }
                        }
                    }
                }
            }
        }
    }
    v_detail = self::_a_detail_added_to_the_news(&[v_candidates.clone(), v_pool.clone(), v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_detail) {
        return Ok(v_detail.clone());
    }
    v_named = self::_a_card_that_names_the_line(&[v_candidates.clone(), v_pool.clone(), v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_named) {
        return Ok(v_named.clone());
    }
    v_added = self::_the_answer_that_names_what_the_line_added(&[v_candidates.clone(), v_pool.clone(), v_text.clone(), v_last.clone()])?;
    if !rt::is_none(&v_added) {
        return Ok(v_added.clone());
    }
    v_best = rt::index(&v_pool, &V::Int(0))?;
    let w179 = self::_about(&[v_text.clone(), v_memory.clone()])?;
    let u179 = rt::unpack(&w179, 4)?;
    v_own = u179[0].clone();
    v_carried = u179[1].clone();
    v_words = u179[2].clone();
    v_clean = u179[3].clone();
    v_child_words = self::_the_words_for_the_child(&[v_candidates.clone(), v_clean.clone(), v_memory.clone(), v_last.clone()])?;
    if (!rt::is_none(&v_child_words) && !rt::truthy(&self::_a_whole_line_module_spoke(&[v_candidates.clone()])?)) {
        return Ok(v_child_words.clone());
    }
    v_polite = self::_only_acknowledges(&[v_memory.clone()])?;
    v_here = self::_a_presence_check(&[v_memory.clone()])?;
    v_ask = self::_the_ask_about_a_child(&[v_candidates.clone(), v_clean.clone(), v_last.clone()])?;
    if !rt::is_none(&v_ask) {
        return Ok(v_ask.clone());
    }
    v_gave = self::_the_name_they_gave(&[v_candidates.clone(), v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_gave) {
        return Ok(v_gave.clone());
    }
    v_drafted = self::_draft_index(&[v_candidates.clone(), v_last.clone(), v_clean.clone()])?;
    if !rt::is_none(&v_drafted) {
        return Ok(v_drafted.clone());
    }
    v_about_them = self::_about_the_person_the_line_names(&[v_candidates.clone(), v_pool.clone(), v_clean.clone(), v_last.clone()])?;
    if !rt::is_none(&v_about_them) {
        return Ok(v_about_them.clone());
    }
    v_instead = self::_instead(&[v_text.clone(), v_candidates.clone(), v_last.clone(), v_own.clone(), v_clean.clone()])?;
    if !rt::is_none(&v_instead) {
        return Ok(v_instead.clone());
    }
    v_bye = self::_leaving_reply(&[v_candidates.clone(), v_own.clone(), v_carried.clone(), v_words.clone(), v_clean.clone(), v_text.clone(), v_memory.clone(), v_last.clone()])?;
    if !rt::is_none(&v_bye) {
        return Ok(v_bye.clone());
    }
    v_left = self::_a_leaving_said_plain(&[v_candidates.clone(), v_pool.clone(), v_clean.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_left) {
        return Ok(v_left.clone());
    }
    v_sudden = self::_sudden_loss_reply(&[v_candidates.clone(), v_pool.clone(), v_clean.clone()])?;
    if !rt::is_none(&v_sudden) {
        return Ok(v_sudden.clone());
    }
    v_bot_answer = self::_about_the_bot(&[v_candidates.clone(), v_clean.clone(), v_last.clone()])?;
    if !rt::is_none(&v_bot_answer) {
        return Ok(v_bot_answer.clone());
    }
    v_hours = self::_the_venue_hours_turn(&[v_candidates.clone(), v_clean.clone(), v_last.clone(), v_text.clone()])?;
    if !rt::is_none(&v_hours) {
        return Ok(v_hours.clone());
    }
    v_own_taste = self::_the_bots_own_taste(&[v_candidates.clone(), v_clean.clone(), v_memory.clone(), v_last.clone()])?;
    if !rt::is_none(&v_own_taste) {
        return Ok(v_own_taste.clone());
    }
    v_corrected = self::_store_correcting(&[v_candidates.clone(), v_pool.clone(), v_memory.clone(), v_text.clone(), v_last.clone()])?;
    if !rt::is_none(&v_corrected) {
        return Ok(v_corrected.clone());
    }
    v_revised = self::_the_store_revises_the_answer(&[v_candidates.clone(), v_pool.clone(), v_memory.clone(), v_text.clone(), v_last.clone()])?;
    if !rt::is_none(&v_revised) {
        return Ok(v_revised.clone());
    }
    v_step = self::_the_move_in_hand(&[v_candidates.clone(), v_real.clone(), v_text.clone(), v_last.clone()])?;
    if (!rt::is_none(&v_step) && !rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_step)?, rt::k(K + 0 /* reply */))?])?)) {
        return Ok(v_step.clone());
    }
    v_whole = self::_the_whole_move(&[v_candidates.clone(), v_real.clone(), v_text.clone(), v_last.clone(), self::_the_answer_written_out(&[v_memory.clone()])?])?;
    if (!rt::is_none(&v_whole) && !rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_whole)?, rt::k(K + 0 /* reply */))?])?)) {
        return Ok(v_whole.clone());
    }
    v_more = self::_the_next_part(&[v_candidates.clone(), v_text.clone(), v_last.clone()])?;
    if (!rt::is_none(&v_more) && !rt::truthy(&self::_points_back(&[rt::get(&rt::index(&v_candidates, &v_more)?, rt::k(K + 0 /* reply */))?])?)) {
        return Ok(v_more.clone());
    }
    v_dated = self::_the_date_fact(&[v_candidates.clone(), v_real.clone(), v_text.clone()])?;
    if !rt::is_none(&v_dated) {
        return Ok(v_dated.clone());
    }
    v_hurt = self::_hurting_reply(&[v_candidates.clone(), v_pool.clone(), v_clean.clone()])?;
    if !rt::is_none(&v_hurt) {
        return Ok(v_hurt.clone());
    }
    v_story = self::_story_goes_on_reply(&[v_text.clone(), v_memory.clone(), v_candidates.clone(), v_last.clone()])?;
    if !rt::is_none(&v_story) {
        return Ok(v_story.clone());
    }
    v_paused = self::_pause_reply(&[v_candidates.clone(), v_pool.clone(), v_text.clone(), v_memory.clone(), v_last.clone()])?;
    if !rt::is_none(&v_paused) {
        return Ok(v_paused.clone());
    }
    let w180 = self::_composer_reading(&[v_text.clone(), v_memory.clone()])?;
    let u180 = rt::unpack(&w180, 2)?;
    v_kind = u180[0].clone();
    v_target = u180[1].clone();
    if (!rt::truthy(&v_own) && !rt::truthy(&v_carried) && !rt::truthy(&v_words) && !rt::contains(&V::tuple(vec![rt::g(n::G_THREAD), rt::g(n::G_CARE_THREAD)]), &v_kind)?) {
        return Ok(v_best.clone());
    }
    if rt::contains(&V::tuple(vec![rt::g(n::G_THREAD), rt::g(n::G_CARE_THREAD)]), &v_kind)? {
        v_keeping = self::_thread_index(&[v_candidates.clone(), v_real.clone(), self::_named_topics(&[v_memory.clone()])?, v_target.clone(), v_last.clone(), if rt::eq(&v_kind, &rt::g(n::G_CARE_THREAD)) { v_clean.clone() } else { rt::k(K + 1 /*  */).clone() }, v_memory.clone(), v_text.clone()])?;
        if !rt::is_none(&v_keeping) {
            return Ok(v_keeping.clone());
        }
    }
    if (rt::truthy(&v_polite) || rt::truthy(&v_here)) {
        return Ok(rt::index(&v_pool, &V::Int(0))?);
    }
    let w183 = self::_fit(&[v_own.clone(), v_carried.clone(), v_memory.clone(), self::_priority(&[rt::index(&v_candidates, &v_best)?])?, { let o181 = rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o181) { o181 } else { rt::k(K + 1 /*  */).clone() } }, { let o182 = rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 36 /* module */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 1 /*  */).clone() } }, v_text.clone()])?;
    let u183 = rt::unpack(&w183, 2)?;
    v_fit_own = u183[0].clone();
    v_fit_carried = u183[1].clone();
    v_best_score = self::_match(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 36 /* module */))?, v_fit_own.clone(), v_fit_carried.clone(), v_words.clone(), v_clean.clone()])?;
    v_kept = self::_carries_the_answer(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_memory.clone()])?;
    v_named = self::_named_topics(&[v_memory.clone()])?;
    if rt::truthy(&self::_is_a_generic_step(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?])?) {
        'l185: for x184 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
            v_index = x184;
            v_entry = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
            if (rt::truthy(&v_entry) && !rt::truthy(&self::_is_a_generic_step(&[v_entry.clone()])?) && rt::truthy(&self::_opens_on_a_job(&[v_entry.clone()])?)) {
                return Ok(v_index.clone());
            }
        }
    }
    v_recall_from_earlier = self::_a_recall_from_an_earlier_turn(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&self::_reads_the_doubt(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?])?) {
        'l187: for x186 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
            v_index = x186;
            if rt::truthy(&self::_carries_the_answer(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_memory.clone()])?) {
                return Ok(v_index.clone());
            }
        }
    }
    'l189: for x188 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
        v_index = x188;
        if (rt::truthy(&v_recall_from_earlier) && rt::contains(&rt::g(n::G_MEMORY_MODULES), &rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 36 /* module */))?)?) {
            continue 'l189;
        }
        if (!rt::truthy(&self::_names_the_subject(&[rt::index(&v_candidates, &v_index)?, v_memory.clone(), v_words.clone()])?) && rt::truthy(&self::_reads_the_doubt(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?])?)) {
            continue 'l189;
        }
        v_score = self::_match(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?, v_fit_own.clone(), v_fit_carried.clone(), v_words.clone(), v_clean.clone()])?;
        if rt::le(&v_score, &v_best_score)? {
            continue 'l189;
        }
        if (rt::truthy(&self::_about_the_line(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_words.clone(), v_clean.clone()])?) && !rt::truthy(&self::_says_only_the_line(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_words.clone()])?) && !rt::truthy(&self::_about_the_line(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_words.clone(), v_clean.clone()])?)) {
            continue 'l189;
        }
        if (!rt::is_none(&rt::g(n::G__already)) && rt::truthy(&rt::method(&rt::g(n::G__already), "tells_them_the_step_again", &[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_text.clone(), v_memory.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__already), "tells_them_the_step_again", &[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_text.clone(), v_memory.clone()], &[])?)) {
            continue 'l189;
        }
        if (rt::truthy(&v_kept) && rt::le(&self::_match(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?, v_named.clone(), v_carried.clone(), v_words.clone(), v_clean.clone()])?, &V::Int(0))?) {
            v_entry = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
            if !(rt::truthy(&self::_carries_the_answer(&[v_entry.clone(), v_memory.clone()])?) || rt::truthy(&self::_opens_on_a_job(&[v_entry.clone()])?)) {
                continue 'l189;
            }
        }
        let p190_0 = v_index.clone();
        let p190_1 = v_score.clone();
        v_best = p190_0;
        v_best_score = p190_1;
    }
    v_front = rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?;
    if ((rt::truthy(&self::_hands_the_decision_back(&[v_front.clone()])?) || (rt::eq_str(&rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 36 /* module */))?, "chat") && rt::contains(&self::_ack_lines(&[])?, &self::_content(&[v_front.clone()])?)?)) && (rt::truthy(&self::_asks_a_question(&[v_memory.clone()])?) || rt::truthy(&self::_asks_for_a_judgement(&[v_text.clone(), v_memory.clone()])?))) {
        v_already_read = self::_said_before(&[v_memory.clone(), v_text.clone()])?;
        'l192: for x191 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?)? {
            v_index = x191;
            if (rt::eq(&v_index, &v_best) || rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &rt::g(n::G_SAFETY))?) {
                continue 'l192;
            }
            v_reply = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
            if (rt::contains(&v_already_read, &self::_content(&[v_reply.clone()])?)? || (rt::truthy(&v_last) && rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(false)])?))) {
                continue 'l192;
            }
            if rt::truthy(&self::_names_what_they_said(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?) {
                return Ok(v_index.clone());
            }
        }
    }
    v_advice = self::_the_advice_over_a_definition(&[v_candidates.clone(), v_pool.clone(), v_text.clone(), v_best.clone()])?;
    if !rt::is_none(&v_advice) {
        return Ok(v_advice.clone());
    }
    return Ok(self::_the_card_that_places_the_figure(&[v_candidates.clone(), v_best.clone(), v_text.clone(), v_memory.clone()])?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["text", "memory", "candidates"], positional: 3, vararg: false, kwarg: false };

/// Is this candidate the composer's own reply to a doubt with no range behind it?
///
/// "my electricity is 90 a month" / "is that a lot" is a doubt about a figure, and the composer's
/// answer to a doubt with nothing to judge against asks for a second figure ("90 a month is only
/// high or low next to another figure for the same thing: what you were paying before... What was
/// it before?"). That is the honest reply when nothing in the chat can place the figure - and it is
/// not the answer when a card can: the electricity card says "No, that is normal for electricity
/// for a typical home. £90 a month is £1,080 a year, and electricity... is usually £60 to £120 a
/// month". The pool sits at `chat`'s priority 300 and the card at 0, so the hand-back won.
///
/// The reading is the composer's own call, the same one the module makes (`reply_to_a_bare_doubt`),
/// so the arbiter compares two replies rather than keeping a second copy of a wording.
pub fn _a_bare_doubt_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reply = V::Undef;
    let mut v_own = V::Undef;
    v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
    if (!rt::truthy(&v_reply) || rt::is_none(&rt::g(n::G__reading))) {
        return Ok(V::Bool(false));
    }
    let r193: Result<(), rt::Exc> = 't193: {
        v_own = rt::tr!('t193, self::_content(&[rt::tr!('t193, rt::method(&rt::g(n::G__reading), "reply_to_a_bare_doubt", &[v_text.clone(), v_memory.clone()], &[]))]));
        Ok(())
    };
    if let Err(e193) = r193 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::truthy(&v_own) && rt::eq(&v_own, &v_reply))));
}
static SIG__a_bare_doubt_reply: rt::Sig = rt::Sig { name: "_a_bare_doubt_reply", params: &["candidate", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the reply puts a number on the thing: a range, a price, a total.
///
/// A card that answers a doubt about a figure names a figure of its own ("usually £60 to £120 a
/// month", "the going rate is 30 to 45 pounds"). One that names the thing and no number has not
/// placed the figure either, so it does not take the turn off the hand-back.
pub fn _places_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o194 = v_reply.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 39 /* \\d */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 40 /* [£$\\u20ac]|\\b(?:a|an|per|pounds?|quid|dollars?|euros?)\\b */).clone(), v_said.clone()], &[])?)));
}
static SIG__places_the_figure: rt::Sig = rt::Sig { name: "_places_the_figure", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A card that puts the figure against a range beats the composer's ask for a second figure.
///
/// The operator's rule: the reply that fits the line most closely wins, and a broad "
/// what are you comparing it with" is beaten by the one that says what the figure is like. The
/// hand-back is still the answer when no card has a range - that is the whole point of it - so
/// this only moves the turn when a candidate both names what the line is about and carries a
/// figure (`_places_the_figure`).
pub fn _the_card_that_places_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_best = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&self::_a_bare_doubt_reply(&[rt::index(&v_candidates, &v_best)?, v_text.clone(), v_memory.clone()])?) {
        return Ok(v_best.clone());
    }
    'l196: for x195 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?)? {
        v_index = x195;
        if (rt::eq(&v_index, &v_best) || rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &rt::g(n::G_SAFETY))?) {
            continue 'l196;
        }
        v_reply = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
        if (rt::truthy(&self::_places_the_figure(&[v_reply.clone()])?) && rt::truthy(&self::_names_what_they_said(&[v_reply.clone(), v_text.clone(), v_memory.clone()])?)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_card_that_places_the_figure: rt::Sig = rt::Sig { name: "_the_card_that_places_the_figure", params: &["candidates", "best", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// Whether a reply is the line handed back, in its own words or nearly.
///
/// The guard above asks whether the candidate in front names the subject, and an echo names it
/// by construction: it is built out of the person's own words. So "she wont eat fish what can i
/// cook" gave the echo "They don't eat fish." the protection and held back the dish that
/// follows it, because a recipe names potatoes and eggs and never names the fish the person
/// turned down. What the guard is for is an answer about something else that shares a topic
/// label - the sleep card answering a school meeting - so a reply that says nothing beyond the
/// line itself is not the answer the guard is there to keep.
///
/// The test is the share of the reply's own words that the line already has: an echo is all of
/// them, and an answer that carries anything new is not.
pub fn _says_only_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_had = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&rt::method(&rt::g(n::G_LETTERS), "findall", &[rt::lower(&rt::str(&{ let o199 = v_reply.clone(); if rt::truthy(&o199) { o199 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x198;
    if !rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G_LONG_ENOUGH))? { continue; }
    l197.push(v_word.clone());
    }
l197 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_had = V::set({ let mut t200 = rt::Set::default();
    for x201 in rt::iter(&{ let o202 = v_words.clone(); if rt::truthy(&o202) { o202 } else { rt::k(K + 7).clone() } })? {
    let v_word = x201;
    if !rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G_LONG_ENOUGH))? { continue; }
    let y200 = v_word.clone();
    rt::set_put(&mut t200, y200)?;
    }
t200 });
    if !rt::truthy(&v_had) {
        return Ok(V::Bool(false));
    }
    v_fresh = V::list({ let mut l203: Vec<V> = Vec::new();
    for x204 in rt::iter(&v_said)? {
    let v_word = x204;
    if !!{ let mut r205 = false;
    'g205: for x206 in rt::iter(&v_had)? {
    let v_one = x206;
    if (rt::truthy(&rt::method(&v_word, "startswith", &[v_one.clone()], &[])?) || rt::truthy(&rt::method(&v_one, "startswith", &[v_word.clone()], &[])?)) { r205 = true; break 'g205; }
    }
r205 } { continue; }
    l203.push(v_word.clone());
    }
l203 });
    if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(8))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&rt::mul(&V::int(rt::len(&v_fresh)?), &V::Int(2))?, &V::int(rt::len(&v_said)?))?));
}
static SIG__says_only_the_line: rt::Sig = rt::Sig { name: "_says_only_the_line", params: &["reply", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether a reply names something of the subject the line is on.
///
/// A topic label is not the subject: "i told the school and nothing happened" is read as a
/// family-and-parenting line and a school-and-study line, and the entry that answered it was
/// the sleep card ("Get up after 20 minutes of lying there awake ..."), which names nothing the
/// person said. The candidate in front named the school and the meeting.
///
/// So a lift by topic alone is checked against the words: a reply that shares one of the line's
/// own subject words is about it, and a shared word is not enough on the other side of the test
/// either - the candidate in front has to name what was said before a lift is held back at all.
///
/// The words are compared as subjects, not as strings of letters. A card about eggs is about a
/// line that says eggs, and `LONG_ENOUGH` dropped every word of three letters, so "one egg
/// becomes 60g of yoghurt" named nothing of "my son wont eat eggs": the store's echo, which
/// repeats the line, was `_about_the_line` and the card was not, so the lift was held back and
/// the person got "Your son doesn't eat eggs." with no help in it. "my son wont eat egg" got the
/// card, because there the two said the same letters. So the same crude stem `_subject_words`
/// uses is what counts here ("egg"/"eggs", "bin"/"bins", "tap"/"taps" - three-letter subjects
/// are ordinary), a filler word is not a subject at all, and only words of four letters or more
/// are matched loosely, on a shared opening.
pub fn _about_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stems = V::Undef;
    let mut v_one = V::Undef;
    let mut v_stem = V::Undef;
    v_said = self::_subject_words(&[v_reply.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l209: for x207 in rt::iter(&{ let o208 = v_words.clone(); if rt::truthy(&o208) { o208 } else { rt::k(K + 7).clone() } })? {
        v_word = x207;
        v_stems = self::_subject_words(&[v_word.clone()])?;
        if !rt::truthy(&v_stems) {
            if rt::lt(&V::int(rt::len(&v_word)?), &rt::g(n::G_LONG_ENOUGH))? {
                continue 'l209;
            }
            'l212: for x210 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o211 = v_reply.clone(); if rt::truthy(&o211) { o211 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
                v_one = x210;
                if (rt::truthy(&rt::method(&v_one, "startswith", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[v_one.clone()], &[])?)) {
                    return Ok(V::Bool(true));
                }
            }
            continue 'l209;
        }
        'l214: for x213 in rt::iter(&v_stems)? {
            v_stem = x213;
            'l216: for x215 in rt::iter(&v_said)? {
                v_one = x215;
                if rt::eq(&v_one, &v_stem) {
                    return Ok(V::Bool(true));
                }
                if (rt::ge(&V::int(rt::len(&v_stem)?), &rt::g(n::G_LONG_ENOUGH))? && rt::ge(&V::int(rt::len(&v_one)?), &rt::g(n::G_LONG_ENOUGH))? && (rt::truthy(&rt::method(&v_one, "startswith", &[v_stem.clone()], &[])?) || rt::truthy(&rt::method(&v_stem, "startswith", &[v_one.clone()], &[])?))) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_the_line: rt::Sig = rt::Sig { name: "_about_the_line", params: &["reply", "words", "clean"], positional: 3, vararg: false, kwarg: false };

/// Whether an entry may take a bare yes-or-no doubt that names no subject of its own.
///
/// "is that bad" after "blood in my pee", "is that normal" after "my cat sleeps a lot": the
/// question carries nothing but the doubt, so the subject is the line before it, and an entry
/// that fits by inheriting the conversation's topic can be about something else entirely. The
/// sleep entry answered a cat with "Most adults do best on seven to nine hours", the
/// carbohydrate entry answered "can i freeze rice" with "Carbohydrate is not fattening in
/// itself", and the repeat line answered a humming fridge with "Everything about normal is in
/// what I said above". The composer's line for the doubt itself ("Yes, that is the usual thing
/// - what to keep an eye on is change rather than the thing itself") was in front of every one
/// of those and lost.
///
/// So on a bare doubt the entry has to name the subject too: a word of the line the conversation
/// is on, in the reply. A card that shares it (the kettling entry answering "my boiler is making
/// a kettling noise", the chicken entry answering "can i freeze the leftovers") keeps its turn.
/// A card that shares nothing is answering a different question and stands down.
///
/// Only a bare doubt is held to this: a line with words of its own ("is that bad for the
/// freezer", "is that normal for a 14 year old cat") names its subject itself and is read by
/// the ordinary specialist rule.
pub fn _names_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_subject = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&self::_a_bare_yes_no(&[v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_carries_the_answer(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_subject = rt::sub(&rt::sub(&self::_carried_words(&[v_memory.clone()])?, &rt::b(B::set, &[v_words.clone()], &[])?)?, &rt::g(n::G_DOUBT_WORDS))?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    v_reply = { let o217 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o217) { o217 } else { rt::k(K + 1 /*  */).clone() } };
    'l219: for x218 in rt::iter(&v_subject)? {
        v_word = x218;
        if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? {
            continue 'l219;
        }
        if rt::truthy(&self::_names_the_thing(&[v_word.clone(), v_reply.clone(), rt::bit_or(&self::_carried_words(&[v_memory.clone()])?, &rt::b(B::set, &[v_words.clone()], &[])?)?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_subject: rt::Sig = rt::Sig { name: "_names_the_subject", params: &["candidate", "memory", "words"], positional: 3, vararg: false, kwarg: false };

/// Whether the reply is about the thing `word` names, not just holding the word.
///
/// A shared word is not a shared subject. "there is blood in my pee" then "is that bad" was
/// answered by the card for a blood test - "A blood test is a small sting and a vial or two" -
/// because the card and the line share "blood", and the question was about blood in the person's
/// water, not about having blood taken. The card opened on the word and went on to name something
/// the line never did, so it was answering a question nobody asked (#general, the steer on a
/// shared word; deck row `csp-01`).
///
/// So a word of the thread that the reply opens on has to be the thing the opening is about: no
/// fuller name may follow it inside the opening phrase ("blood test", "blood pressure", "car
/// seat" for a line about blood or a car) unless that name is one the line has too ("blood in your
/// pee" is the same blood). A reply the word appears later in is left alone: by then it is
/// describing the thing, not naming a different one, so "A machine that bangs or walks across the
/// floor is almost always an uneven load" still answers a line about the spin cycle.
///
/// Whole words only, either way round with a plural: a shared pair of letters is not a shared
/// word ("care" is not "car", "catch" is not "cat").
pub fn _names_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_line_words = a[2].clone();
    let mut v_tokens = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_token = V::Undef;
    let mut v_index = V::Undef;
    let mut v_after = V::Undef;
    v_tokens = rt::split(&self::_content(&[v_reply.clone()])?)?;
    v_opening = V::list(vec![]);
    'l221: for x220 in rt::iter(&v_tokens)? {
        v_token = x220;
        if rt::contains(&rt::g(n::G_FIRST_VERB), &v_token)? {
            break 'l221;
        }
        let _ = rt::method(&v_opening, "append", &[v_token.clone()], &[])?;
    }
    'l223: for x222 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w224 = x222;
        let u224 = rt::unpack(&w224, 2)?;
        v_index = u224[0].clone();
        v_token = u224[1].clone();
        if !rt::truthy(&self::_the_same_plain_word(&[v_word.clone(), v_token.clone()])?) {
            continue 'l223;
        }
        if (rt::ge(&v_index, &V::int(rt::len(&v_opening)?))? || !rt::eq(&v_token, &v_word)) {
            return Ok(V::Bool(true));
        }
        let mut else226 = true;
        'l226: for x225 in rt::iter(&rt::slice(&v_opening, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
            v_after = x225;
            if (rt::ge(&V::int(rt::len(&v_after)?), &V::Int(3))? && !rt::contains(&rt::g(n::G_CARRIES_NO_SUBJECT), &v_after)? && !rt::contains(&v_line_words, &v_after)?) {
                else226 = false;
                break 'l226;
            }
        }
        if else226 {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_thing: rt::Sig = rt::Sig { name: "_names_the_thing", params: &["word", "reply", "line_words"], positional: 3, vararg: false, kwarg: false };

/// One word said the same way twice: the same letters, or the same word inflected.
///
/// A shared pair of letters is not a shared word - "care" is not "car", "spinach" is not
/// "spin", "bloody" is not "blood" - but the same word in another form still names the same
/// thing, and a reply that says "toothache" for a line about a tooth is about that tooth
/// (@deft-apricot in review: the toothache card stopped counting for "my tooth hurts when i
/// drink tea").
///
/// So the ending may carry an inflection - the plural spelled either way (`s`, `es`, `ies`),
/// the possessive (`'s`, `s'`) - or `ache`, which is how English makes a hurt into a compound
/// and the only such ending a card here is written with ("toothache"). Anything else is a
/// different word: a suffix that makes a new name (`er`, `y`, `ch`, `ach`) is never read as
/// the same thing.
///
/// Named apart from `_the_same_word` further down this file, which is the older reader of a
/// word's forms (`_the_forms_of`) and is the one bound at import time. Two `def`s of one name
/// leave only the later bound, so the earlier one silently never runs.
pub fn _the_same_plain_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_token = V::Undef;
    if rt::eq(&v_one, &v_other) {
        return Ok(V::Bool(true));
    }
    'l228: for x227 in rt::iter(&V::tuple(vec![V::tuple(vec![v_one.clone(), v_other.clone()]), V::tuple(vec![v_other.clone(), v_one.clone()])]))? {
        let w229 = x227;
        let u229 = rt::unpack(&w229, 2)?;
        v_word = u229[0].clone();
        v_token = u229[1].clone();
        if (!rt::truthy(&v_word) || !rt::truthy(&v_token)) {
            continue 'l228;
        }
        if (rt::truthy(&rt::method(&v_token, "startswith", &[v_word.clone()], &[])?) && rt::contains(&rt::g(n::G_INFLECTED_ENDS), &rt::slice(&v_token, &V::int(rt::len(&v_word)?), &V::None, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 12 /* y */).clone()], &[])?) && rt::eq(&v_token, &rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ies */))?)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 41).clone()], &[])?) && rt::eq(&v_token, &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 42 /* ss */).clone()], &[])?) && rt::eq(&v_token, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_same_plain_word: rt::Sig = rt::Sig { name: "_the_same_plain_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// True when the reply in front of the entry is the composer's own ruling on the doubt.
///
/// A bare doubt ("is that bad", "is that normal") is answered by the composer's line for it, so
/// an entry that only inherits the conversation's topic stands down (`_names_the_subject`). That
/// trade is only worth making when the line in front actually rules on the doubt: "is that
/// normal" after "my cat sleeps a lot" gets "Yes, that is the usual thing - what to keep an eye
/// on is change rather than the thing itself", which reads the doubt, where the entry it
/// displaced was the human sleep card.
///
/// Three reviewers measured what happens when the front is something else, and every one of them
/// named the same fix:
///
/// - a nod or a farewell. "Alright then - good luck with it." after "im allergic to shellfish /
///   is that bad" (@grand-gopher), and "Sounds good." after "i owe about 4000 on my credit card /
///   im paying 60 a month / is that enough".
/// - a hand-back or a search hedge. "I cannot call that one for you" after "im thinking of
///   getting a rescue dog / is that a good idea" displaced the entry that answered (@smooth-lark).
/// - a note about the answer. "Nothing in that answer needs anyone yet" after "my calf hurts / is
///   that bad" took the turn off the aching-joint card (@smooth-lark).
/// - a floor, which asks how long and rules on nothing. "How long has it been going on?" after "i
///   take ibuprofen most days / is that ok" took the turn off the dose card (@grand-gopher,
///   @neat-moth).
/// - a card about something else. "why does my cat scratch its ears / should i clean her ears"
///   stood the earwax card down for a cat-scratch-wound card, which is a vocabulary gap rather
///   than a reading (@smooth-lark's warning).
///
/// So the test is positive rather than a list of shapes to exclude: the pools in
/// bot/compose/verdict.py that rule on a doubt are named there (`RULED_BY_THE_COMPOSER`,
/// `rules_on_the_doubt`), and anything else leaves the entry its turn. One rule here instead of
/// five negative ones, and a pool that gains a ruling line needs no change in the arbiter.
pub fn _reads_the_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_said = V::Undef;
    let r230: Result<(), rt::Exc> = 't230: {
        let _ = rt::tr!('t230, rt::import_from(crate::compose::ID, "fallback"));
        let _ = rt::tr!('t230, rt::import_from(crate::compose::ID, "verdict"));
        v_said = rt::tr!('t230, rt::get(&v_candidate, rt::k(K + 0 /* reply */)));
        return Ok({ let o231 = rt::tr!('t230, crate::compose::verdict::rules_on_the_doubt(&[v_said.clone()])); if rt::truthy(&o231) { o231 } else { rt::tr!('t230, crate::compose::fallback::is_said_it_already(&[v_said.clone()])) } });
        Ok(())
    };
    if let Err(e230) = r230 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__reads_the_doubt: rt::Sig = rt::Sig { name: "_reads_the_doubt", params: &["candidate"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks yes or no and names no topic of its own ("is that normal").
pub fn _a_bare_yes_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_line_topics(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&self::_labels(&[rt::get(&v_understood, rt::k(K + 43 /* asks */))?])?, rt::k(K + 29 /* yesno */))?));
}
static SIG__a_bare_yes_no: rt::Sig = rt::Sig { name: "_a_bare_yes_no", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words of the line the conversation is on, which a bare follow-up inherits.
pub fn _carried_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic = V::Undef;
    let mut v_labels = V::Undef;
    let mut v_text = V::Undef;
    v_topic = rt::get(&v_memory, rt::k(K + 44 /* topic */))?;
    if rt::isa(&v_topic, &[B::dict]) {
        v_labels = self::_labels(&[rt::get(&v_topic, rt::k(K + 45 /* words */))?])?;
        if rt::truthy(&v_labels) {
            return Ok(v_labels.clone());
        }
        v_text = rt::get(&v_topic, rt::k(K + 5 /* text */))?;
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::strip(&v_text)?)) {
            return Ok(rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::strip(&rt::lower(&v_text)?)?], &[])?], &[])?);
        }
    }
    return Ok(rt::b(B::set, &[], &[])?);
}
static SIG__carried_words: rt::Sig = rt::Sig { name: "_carried_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The topics the specialist rule may count, and the ones it may only count weakly.
///
/// The reading gives a turn two topic sets: the line's own (`understood["topics"]`) and the one
/// the conversation is on (`understood["topic"]`, which on a follow-up is put back in). Both
/// count 2 in `_match`, because on a follow-up the second is the only topic there is.
///
/// A line that names no topic of its own is not about the topic of the conversation, though: it
/// is about the conversation. "what am i doing this week" after "im writing up my thesis" was
/// read as a language-and-writing line by inheritance alone, and the essay-thesis entry took
/// the turn from the memory store's own answer ("You're writing up your thesis."), which is the
/// answer to what was asked. So when the candidate in front sits in the recall band (README,
/// "Routing": the memory store reads a line about what was said), only a specialist the line
/// itself supports - its own topics, a phrase or a word it contains - may take the turn from
/// it. The recall band is the only band this applies to: the safety band is answered before
/// this function is reached, and the loss and grief bands already answer in place of the
/// entries (`_instead`).
///
/// The same holds for a line that asks for the answer again. Its measure word is read as a topic
/// of its own - "how long did you say" is a maths-and-numbers line - but it is not a subject the
/// line is about, so the conversation's topic is not counted for it either: the entry that wrote
/// the answer reads the pointer as the same question and hands the whole answer back, while the
/// memory store has the part the person asked for. See `_asks_for_the_answer_again`.
///
/// And it holds for a line that asks about the conversation in some other way: a recap of the chat
/// is not the topic its words name, so the module in front publishes that reading
/// (the store's `_about_this_chat`) and nothing is counted against the recall band on it. See
/// `_asks_about_the_chat`.
pub fn _fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own = a[0].clone();
    let mut v_carried = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_best_priority = a[3].clone();
    let mut v_reply = a[4].clone();
    let mut v_claimant = a[5].clone();
    let mut v_text = a[6].clone();
    let mut v_repeat = V::Undef;
    if rt::ge(&v_best_priority, &rt::g(n::G_RECALL))? {
        v_repeat = self::_asks_for_the_answer_again(&[v_memory.clone(), rt::default(n::G__asks_for_the_answer_again, 1)])?;
        if (rt::truthy(&v_repeat) && !rt::truthy(&self::_echoes(&[v_reply.clone(), self::_last_reply(&[v_memory.clone()])?, V::Bool(false)])?)) {
            return Ok(V::tuple(vec![rt::b(B::set, &[], &[])?, rt::b(B::set, &[], &[])?]));
        }
        if (!rt::truthy(&v_repeat) && rt::truthy(&v_claimant) && rt::truthy(&self::_asks_about_the_chat(&[v_claimant.clone(), v_text.clone(), v_memory.clone()])?)) {
            return Ok(V::tuple(vec![rt::b(B::set, &[], &[])?, rt::b(B::set, &[], &[])?]));
        }
        if !rt::truthy(&self::_line_topics(&[v_memory.clone()])?) {
            return Ok(V::tuple(vec![rt::b(B::set, &[], &[])?, v_carried.clone()]));
        }
    }
    return Ok(V::tuple(vec![v_own.clone(), v_carried.clone()]));
}
static SIG__fit: rt::Sig = rt::Sig { name: "_fit", params: &["own", "carried", "memory", "best_priority", "reply", "claimant", "text"], positional: 7, vararg: false, kwarg: false };

/// The topic labels the understanding engine read from this line by itself, never inherited.
pub fn _line_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(self::_labels(&[rt::get(&v_understood, rt::k(K + 46 /* topics */))?])?);
}
static SIG__line_topics: rt::Sig = rt::Sig { name: "_line_topics", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the last thing the bot said is an answer, so a repeat ask has one to hand back.
///
/// A repeat ask is the answer again, and this file holds the turn for it. Where the bot's last
/// line was a nod - "that thing you said about the boiler", "sorry i lost it", "can you say it
/// again" - there is no answer to say again: the store hands back "Ugh, that's a lot to carry."
/// and the arbiter, told the line is a repeat, passes over the card that did read it. Saying a
/// nod twice answers nothing, so a nod is not an answer behind the ask.
pub fn _an_answer_behind_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l232: Vec<V> = Vec::new();
    for x233 in rt::iter(&{ let o234 = rt::get(&v_memory, rt::k(K + 17 /* turns */))?; if rt::truthy(&o234) { o234 } else { V::list(vec![]) } })? {
    let v_one = x233;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l232.push(v_one.clone());
    }
l232 });
    v_said = V::list({ let mut l235: Vec<V> = Vec::new();
    for x236 in rt::iter(&v_turns)? {
    let v_one = x236;
    if !rt::truthy(&rt::strip(&rt::str(&{ let o237 = rt::get(&v_one, rt::k(K + 47 /* bot */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 1 /*  */).clone() } }))?) { continue; }
    l235.push(v_one.clone());
    }
l235 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_THE_ANSWER_BANDS), &rt::get(&rt::index(&v_said, &V::Int(-1))?, rt::k(K + 36 /* module */))?)?));
}
static SIG__an_answer_behind_the_ask: rt::Sig = rt::Sig { name: "_an_answer_behind_the_ask", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the whole line is a pointer back at what the bot said, with no subject of its own.
///
/// The measure words are read as a topic of their own: "how long did you say" and "when did you
/// say" after a sprained ankle came back as maths-and-numbers lines, so the specialist rule let
/// the ankle card repeat its whole answer while the memory store's length line - the answer to
/// what was actually asked - sat behind it. A line made only of the pointer and the measure names
/// no topic of its own: it is about the conversation, and the recall band answers it.
pub fn _asks_for_the_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_frame = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::lower(&rt::str(&{ let o240 = v_text.clone(); if rt::truthy(&o240) { o240 } else { { let o239 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o239) { o239 } else { { let o238 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 1 /*  */).clone() } } } } } }))?;
    if (!rt::is_none(&rt::g(n::G__repeat)) && rt::truthy(&rt::method(&rt::g(n::G__repeat), "asks_for_less", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_store_reads_a_repeat(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_store_reads_an_explain_again_ask(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_frame = self::_the_repeat_frame(&[])?;
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l241: Vec<V> = Vec::new();
    for x242 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 9 /* [a-z']+ */).clone(), v_text.clone()], &[])?)? {
    let v_word = x242;
    if !!rt::contains(&v_frame, &v_word)? { continue; }
    l241.push(v_word.clone());
    }
l241 }))));
}
static SIG__asks_for_the_answer_again: rt::Sig = rt::Sig { name: "_asks_for_the_answer_again", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The words a repeat ask is made of: this file's, and every word the store reads one with.
///
/// The frame here was a second copy of the store's repeat words, and it drifted the way a second
/// copy does: "pardon" and "come" were repeat words in the store and not in this frame, so the
/// line was left with a subject of its own and "pardon" over the boiler answer was read as a new
/// line rather than the ask to hear that answer again. One source for the words and one for the
/// reading (see `_the_store_reads_a_repeat`) is the general form: a word the store accepts in an
/// ask is a word this file does not count as a subject.
pub fn _the_repeat_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = V::Undef;
    if rt::is_none(&rt::g(n::G__FRAME)) {
        v_frame = rt::b(B::set, &[rt::g(n::G_REPEAT_FRAME)], &[])?;
        let r243: Result<(), rt::Exc> = 't243: {
            let _ = rt::tr!('t243, rt::import_from(crate::modules::ID, "memory_store"));
            Ok(())
        };
        if let Err(e243) = r243 {
            {
            }
        }
        let z244 = rt::b(B::set, &[{ let o245 = rt::b(B::getattr_, &[V::Module(crate::modules::memory_store::ID), rt::k(K + 48 /* REPEAT_WORDS */).clone(), rt::k(K + 7).clone()], &[])?; if rt::truthy(&o245) { o245 } else { rt::k(K + 7).clone() } }], &[])?;
        rt::ior(&mut v_frame, &z244)?;
        rt::gset(n::G__FRAME, v_frame.clone());
    }
    return Ok(rt::g(n::G__FRAME));
}
static SIG__the_repeat_frame: rt::Sig = rt::Sig { name: "_the_repeat_frame", params: &[], positional: 0, vararg: false, kwarg: false };

/// Whether the store read the whole line as an ask for its last reply again.
///
/// The store owns this reading: it is what decides whether its own reply is the hand-back, and it
/// knows every way people write the ask. The frame in this file is the second copy of it, and a
/// second copy drifts: "pardon" and "come again" are read as the hand-back's ask by the store -
/// both are in its repeat words - and were not matched here, so over the boiler answer "pardon"
/// was passed over as an echo and the podcast card from two turns back took the turn. Asking the
/// store rather than reading the line twice is the general form of the fix: any ask the store
/// answers with its hand-back is a repeat here too.
pub fn _the_store_reads_a_repeat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reader = V::Undef;
    let r246: Result<(), rt::Exc> = 't246: {
        let _ = rt::tr!('t246, rt::import_from(crate::modules::ID, "memory_store"));
        Ok(())
    };
    if let Err(e246) = r246 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_reader = rt::b(B::getattr_, &[V::Module(crate::modules::memory_store::ID), rt::k(K + 49 /* asks_again */).clone(), V::None], &[])?;
    if rt::is_none(&v_reader) {
        return Ok(V::Bool(false));
    }
    let r247: Result<(), rt::Exc> = 't247: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t247, rt::call(&v_reader.clone(), &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e247) = r247 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_store_reads_a_repeat: rt::Sig = rt::Sig { name: "_the_store_reads_a_repeat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the store read the line as "I did not understand that, say it again".
///
/// `bot/memory/meant.py` is the one reading of the ask to have the last turn put another way: it
/// answers "i dont understand", "im confused" and "i dont follow" with the answer again under a
/// lead-in, and it does not read "i understand" as one, which a word list would. The arbiter's
/// repeat frame is the pointer words ("again", "pardon", "come again") and none of these lines is
/// made of them, so a card that shares a word with "understand" took the turn off the hand-back:
/// over the boiled-egg answer, "i dont understand" got the warm-flannel card and over the boiler
/// answer it got the forgetting entry.
pub fn _the_store_reads_an_explain_again_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_reader = V::Undef;
    let r248: Result<(), rt::Exc> = 't248: {
        let _ = rt::tr!('t248, rt::import_from(crate::memory::ID, "meant"));
        Ok(())
    };
    if let Err(e248) = r248 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_line = rt::lower(&rt::strip(&rt::str(&{ let o249 = v_text.clone(); if rt::truthy(&o249) { o249 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    'l251: for x250 in rt::iter(rt::k(K + 50))? {
        v_name = x250;
        v_reader = rt::b(B::getattr_, &[V::Module(crate::memory::meant::ID), v_name.clone(), V::None], &[])?;
        let r252: Result<(), rt::Exc> = 't252: {
            if (!rt::is_none(&v_reader) && rt::truthy(&rt::tr!('t252, rt::method(&v_reader, "match", &[v_line.clone()], &[])))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e252) = r252 {
            {
                continue 'l251;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_store_reads_an_explain_again_ask: rt::Sig = rt::Sig { name: "_the_store_reads_an_explain_again_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is an ask to hear the last answer again, with that answer to give back.
///
/// The three halves the routing rules share, so no rule can drift from another: the line is made
/// of nothing but the pointer (see `_asks_for_the_answer_again`), the last thing the bot said is
/// an answer rather than a nod (`_an_answer_behind_the_ask`), and the ask names no measure of its
/// own (`_names_a_figure`). A measure is a part of the answer - "how long did you say", "what time
/// did you say" - and the store answers those with the part itself ("Sure - 18 to 20 minutes");
/// the card that holds the number keeps the turn then, which is what
/// `tests.test_a_repeat_ask_keeps_the_recall` pins.
pub fn _a_repeat_to_hold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok({ let o254 = self::_asks_for_the_answer_again(&[v_memory.clone(), v_text.clone()])?; if !rt::truthy(&o254) { o254 } else { { let o253 = self::_an_answer_behind_the_ask(&[v_memory.clone()])?; if !rt::truthy(&o253) { o253 } else { V::Bool(!rt::truthy(&self::_names_a_figure(&[v_text.clone()])?)) } } } });
}
static SIG__a_repeat_to_hold: rt::Sig = rt::Sig { name: "_a_repeat_to_hold", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The fallback to take the turn when a choice was answered with the rest of the last reply.
///
/// Asked only when every real candidate says the last answer again (see `_choose`). A stock line
/// is no reason to drop an answer, but the rest of an answer is not an answer to a choice: "is it
/// worth fixing or shall i just get a new one" after the bang on the spin got the sentence about
/// the transport bolts (a slice of the answer the person had already read past), while the
/// composer's own repair-or-replace pool had the line they needed. So on a line whose reading
/// asks to choose between options (`understood["asks"]` holds `choice`), a fallback with words
/// of its own takes the turn from a repeat.
///
/// Only a choice ask, and only words the last reply does not already hold: the same question
/// asked twice is answered by the same answer, and there the repeat is the reply.
///
/// A shrug is not the choice made, so the two shapes of it are passed over: the hedge that says
/// the bot cannot call it, and the line that only points back at the answer above. "my fridge is
/// on its last legs" then "should i get it repaired or a new one" had the repair-or-replace card
/// ("Repair it while a fix is well under half the price of a new one") in the candidates and was
/// handed the composer's "Can't call that one for you, sorry. Say what you'd lose either way and
/// I'll lay it out with you" instead, because it was the only reply in the fallback band whose
/// words the answer above did not already hold. The card answers the choice; the shrug asks for
/// the information again. `_choose`'s own filter drops hedges for the same reason.
pub fn _a_choice_the_answer_did_not_make(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    if (!rt::truthy(&v_last) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::contains(&self::_labels(&[rt::get(&v_understood, rt::k(K + 43 /* asks */))?])?, &rt::g(n::G_CHOICE))? {
        return Ok(V::None);
    }
    'l256: for x255 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w257 = x255;
        let u257 = rt::unpack(&w257, 2)?;
        v_index = u257[0].clone();
        v_candidate = u257[1].clone();
        if rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l256;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || rt::eq(&v_reply, &v_last) || rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(false)])?)) {
            continue 'l256;
        }
        if (rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?], &[])?) || rt::truthy(&self::_points_back(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?)) {
            continue 'l256;
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__a_choice_the_answer_did_not_make: rt::Sig = rt::Sig { name: "_a_choice_the_answer_did_not_make", params: &["candidates", "text", "memory", "last"], positional: 4, vararg: false, kwarg: false };

/// The index of the composer's own shorter form of the last answer, else None.
///
/// Asked only when every real candidate only says the last answer again (see `_choose`), and
/// only for a line the composer wrote as a cut of that answer: the frame is the module's and the
/// words behind it are the answer's own, in its own order. That is what makes it new - a person
/// who typed "what did you say" has read the paragraph once already - and it is why a stock line
/// in the fallback band is never taken for one.
pub fn _a_shorter_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    'l259: for x258 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w260 = x258;
        let u260 = rt::unpack(&w260, 2)?;
        v_index = u260[0].clone();
        v_candidate = u260[1].clone();
        if rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l259;
        }
        if rt::truthy(&crate::compose::fallback::is_the_answer_shorter(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_last.clone()])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_shorter_said_again: rt::Sig = rt::Sig { name: "_a_shorter_said_again", params: &["candidates", "last"], positional: 2, vararg: false, kwarg: false };

/// The index of the composer's said-it-already reply, when it is the only new thing here.
///
/// Asked only when no real candidate has anything new to say (see `_choose`). The composer owns
/// both halves of this - the reading of the line as a repeat and the wording - so the arbiter
/// only recognises the line and lets it through; it keeps no vocabulary of its own.
///
/// Only a repeat that has lost something counts. The whole answer said again still answers a
/// narrower question ("what about tea" is in the answer about water, word for word) and STYLE.md
/// would rather have it twice than a shrug; the opening of it, with the rest gone, does not.
pub fn _said_it_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_real = V::Undef;
    let mut v_first = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_figure = V::Undef;
    let mut v__name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v__says = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_left = V::Undef;
    let mut v_last_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    if (!rt::truthy(&v_last) || !rt::truthy(&crate::compose::fallback::says_it_already(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_real = V::list({ let mut l261: Vec<V> = Vec::new();
    for x262 in rt::iter(&v_candidates)? {
    let v_candidate = x262;
    if !rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? { continue; }
    l261.push(v_candidate.clone());
    }
l261 });
    if !rt::truthy(&v_real) {
        return Ok(V::None);
    }
    v_first = self::_content(&[rt::get(&rt::index(&v_real, &V::Int(0))?, rt::k(K + 0 /* reply */))?])?;
    if (!rt::truthy(&self::_echoes(&[v_first.clone(), v_last.clone(), V::Bool(false)])?) || rt::ge(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::sub(&V::int(rt::len(&rt::split(&v_last)?)?), &V::Int(3))?)?) {
        return Ok(V::None);
    }
    v_subject = rt::str(&{ let o263 = v_text.clone(); if rt::truthy(&o263) { o263 } else { rt::k(K + 1 /*  */).clone() } });
    'l266: for x264 in rt::iter(&{ let o265 = rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 51 /* FIGURE_ASKS */).clone(), rt::k(K + 7).clone()], &[])?; if rt::truthy(&o265) { o265 } else { rt::k(K + 7).clone() } })? {
        v_figure = x264;
        let r267: Result<(), rt::Exc> = 't267: {
            let w268 = v_figure.clone();
            let u268 = rt::tr!('t267, rt::unpack(&w268, 3));
            v__name = u268[0].clone();
            v_ask = u268[1].clone();
            v__says = u268[2].clone();
            Ok(())
        };
        if let Err(e267) = r267 {
            if e267.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l266;
            } else
            {
            return Err(e267);
            }
        }
        let r269: Result<(), rt::Exc> = 't269: {
            if rt::truthy(&rt::tr!('t269, rt::method(&v_ask, "search", &[rt::str(&{ let o270 = v_text.clone(); if rt::truthy(&o270) { o270 } else { rt::k(K + 1 /*  */).clone() } })], &[]))) {
                v_shorter = rt::tr!('t269, rt::method(&v_ask, "sub", &[rt::k(K + 24 /*   */).clone(), rt::str(&{ let o271 = v_text.clone(); if rt::truthy(&o271) { o271 } else { rt::k(K + 1 /*  */).clone() } })], &[]));
                if rt::tr!('t269, rt::lt(&V::int(rt::tr!('t269, rt::len(&v_shorter))), &V::int(rt::tr!('t269, rt::len(&v_subject))))) {
                    v_subject = v_shorter.clone();
                }
            }
            Ok(())
        };
        if let Err(e269) = r269 {
            if e269.is(&[rt::Kind::AttributeError]) {
                continue 'l266;
            } else
            {
            return Err(e269);
            }
        }
    }
    if !rt::is_none(&rt::g(n::G__repeat)) {
        v_left = V::list({ let mut l272: Vec<V> = Vec::new();
        for x273 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 9 /* [a-z']+ */).clone(), v_subject.clone()], &[])?)? {
        let v_word = x273;
        if !(!rt::contains(&rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 52 /* FIGURE_WORDS */).clone(), rt::k(K + 7).clone()], &[])?, &v_word)? && !rt::contains(&rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 53 /* FIGURE_SAYING */).clone(), rt::k(K + 7).clone()], &[])?, &v_word)?) { continue; }
        l272.push(v_word.clone());
        }
l272 });
        if !rt::truthy(&v_left) {
            return Ok(V::None);
        }
    }
    v_last_words = rt::b(B::set, &[rt::split(&v_last)?], &[])?;
    v_asked = V::list({ let mut l274: Vec<V> = Vec::new();
    for x275 in rt::iter(&crate::compose::fallback::content_words(&[v_subject.clone()])?)? {
    let v_word = x275;
    if !(rt::contains(&v_last_words, &v_word)? || rt::contains(&v_last_words, &rt::method(&v_word, "rstrip", &[rt::k(K + 11 /* s */).clone()], &[])?)? || rt::contains(&v_last_words, &rt::add(&v_word, rt::k(K + 11 /* s */))?)?) { continue; }
    l274.push(v_word.clone());
    }
l274 });
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[rt::split(&v_first)?], &[])?;
    v_missing = V::list({ let mut l276: Vec<V> = Vec::new();
    for x277 in rt::iter(&v_asked)? {
    let v_word = x277;
    if !(!rt::contains(&v_said, &v_word)? && !rt::contains(&v_said, &rt::method(&v_word, "rstrip", &[rt::k(K + 11 /* s */).clone()], &[])?)? && !rt::contains(&v_said, &rt::add(&v_word, rt::k(K + 11 /* s */))?)?) { continue; }
    l276.push(v_word.clone());
    }
l276 });
    if rt::lt(&rt::mul(&V::int(rt::len(&v_missing)?), &V::Int(2))?, &V::int(rt::len(&v_asked)?))? {
        return Ok(V::None);
    }
    'l279: for x278 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w280 = x278;
        let u280 = rt::unpack(&w280, 2)?;
        v_index = u280[0].clone();
        v_candidate = u280[1].clone();
        if (rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? && rt::truthy(&crate::compose::fallback::is_said_it_already(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__said_it_already: rt::Sig = rt::Sig { name: "_said_it_already", params: &["candidates", "text", "memory", "last"], positional: 4, vararg: false, kwarg: false };

/// The lines `chat` closes a conversation with, reduced the way a reply is compared.
pub fn _ack_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module = V::Undef;
    let mut v_pools = V::Undef;
    if rt::is_none(&rt::g(n::G_ACK_POOL)) {
        let r281: Result<(), rt::Exc> = 't281: {
            v_module = rt::tr!('t281, rt::import_module(rt::k(K + 54 /* .chat */), "bot.modules"));
            v_pools = { let o283 = rt::tr!('t281, rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 55 /* REPLIES */).clone(), V::None], &[])); if rt::truthy(&o283) { o283 } else { V::dict(rt::Dict::default()) } };
            rt::gset(n::G_ACK_POOL, rt::freeze({ let mut t284 = rt::Set::default();
            for x285 in rt::tr!('t281, rt::iter(&rt::tr!('t281, rt::method(&v_pools, "get", &[rt::k(K + 56 /* ack */).clone(), rt::k(K + 7).clone()], &[])))) {
            let v_line = x285;
            let y284 = rt::tr!('t281, self::_content(&[v_line.clone()]));
            rt::tr!('t281, rt::set_put(&mut t284, y284));
            }
t284 }));
            Ok(())
        };
        if let Err(e281) = r281 {
            {
                rt::gset(n::G_ACK_POOL, rt::b(B::frozenset, &[], &[])?);
            }
        }
    }
    return Ok(rt::g(n::G_ACK_POOL));
}
static SIG__ack_lines: rt::Sig = rt::Sig { name: "_ack_lines", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the understanding engine read the line as a question, else False.
///
/// "is that fair" after the answer about a dog on its own all day is a question, and chat's ack
/// pool answered it "Sounds good." while the card beside it said the sentence with the verdict in
/// it. The reading is the understanding engine's (`understood["kind"]`), so the arbiter keeps no
/// words of its own for what a question is.
pub fn _asks_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = rt::get(&{ let o287 = v_memory.clone(); if rt::truthy(&o287) { o287 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 59 /* kind */))?, "question") || rt::eq_str(&rt::get(&v_understood, rt::k(K + 58 /* intent */))?, "question"))));
}
static SIG__asks_a_question: rt::Sig = rt::Sig { name: "_asks_a_question", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot to rule on the plan on the table, else False.
///
/// The reading is the composer's (`bot/compose/judgement.py`), so nothing here is a second word
/// list for "is that a good idea": the module that owns the pools decides what the ask is.
pub fn _asks_for_a_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r288: Result<(), rt::Exc> = 't288: {
        let _ = rt::tr!('t288, rt::import_from(crate::compose::ID, "judgement"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t288, crate::compose::judgement::asks_for_a_judgement(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e288) = r288 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_for_a_judgement: rt::Sig = rt::Sig { name: "_asks_for_a_judgement", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reply hands the choice back rather than answering the line.
///
/// `chat`'s pool for "is that a good idea" says the decision is the person's to weigh and asks
/// what matters to them ("I cannot call that one for you. Tell me what matters most about getting
/// a cat..."). It is a better reply than the one it replaced, which signed the person off - and it
/// is still not an answer to the line: it asks the question back. A take from under the floor that
/// says the one thing the bot can say about the thing ("Yes, that is a reasonable way to do it -
/// getting a cat is worth doing. The one thing...") is the answer, so a hand-back does not outrank
/// it. Measured on twenty chats of a judgement asked after news: seven turns went from that answer
/// to a hand-back (#6689), and every one of them read worse.
///
/// The reading is the module's own: `chat` publishes `hands_it_back`, cut from its pools, so the
/// arbiter keeps no wording of anybody's.
pub fn _hands_the_decision_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_module = V::Undef;
    let r289: Result<(), rt::Exc> = 't289: {
        v_module = rt::tr!('t289, rt::import_module(rt::k(K + 54 /* .chat */), "bot.modules"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t289, rt::method(&v_module, "hands_it_back", &[v_reply.clone()], &[])))));
        Ok(())
    };
    if let Err(e289) = r289 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__hands_the_decision_back: rt::Sig = rt::Sig { name: "_hands_the_decision_back", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Is this candidate the composer's own reply to a report on the advice just given?
///
/// The reading is the composer's (`fallback.the_report_reply`), and it is the same call the
/// module proposing the reply makes, so the arbiter compares two replies rather than keeping a
/// second copy of the reading. It exists because a report on the advice is the composer's
/// subject, and the module that proposes its reply sits under the floor: "i wiped it and now its
/// worse" after the oven answer was answered by `chat`'s tired pool - the word "wiped" read as
/// tiredness - over the composer's "Stop and leave it alone. Worse is the answer ...", and
/// `_a_real_answer_besides` counted that pool line as an answer to the line.
pub fn _the_reply_is_the_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reply = V::Undef;
    let mut v_own = V::Undef;
    v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let r290: Result<(), rt::Exc> = 't290: {
        v_own = rt::tr!('t290, self::_content(&[rt::tr!('t290, crate::compose::fallback::the_report_reply(&[v_text.clone(), v_memory.clone()]))]));
        Ok(())
    };
    if let Err(e290) = r290 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::truthy(&v_own) && rt::eq(&v_own, &v_reply))));
}
static SIG__the_reply_is_the_report: rt::Sig = rt::Sig { name: "_the_reply_is_the_report", params: &["candidate", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The candidates of modules above the floor that said something to the line.
///
/// Being above the floor is not the same as answering: `chat` sits at 300 on every line and its
/// acknowledgement pool signs the conversation off ("Alright then - good luck with it."). A hook
/// that gives way to that hands the person a goodbye, which is what the whole of this rule is
/// meant to stop. The pool is read from the module that owns it, so nothing here is a second copy
/// of somebody's wording, and a reply that only repeats the last answer is not an answer either.
pub fn _real_answers_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_said = V::list(vec![]);
    'l292: for x291 in rt::iter(&v_candidates)? {
        v_candidate = x291;
        if rt::le(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l292;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &self::_content(&[v_last.clone()])?))) {
            continue 'l292;
        }
        if (rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "chat") && rt::contains(&self::_ack_lines(&[])?, &v_reply)?) {
            continue 'l292;
        }
        let _ = rt::method(&v_said, "append", &[v_candidate.clone()], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__real_answers_besides: rt::Sig = rt::Sig { name: "_real_answers_besides", params: &["candidates", "last"], positional: 2, vararg: false, kwarg: false };

/// The ask at the end of a line that states something first, or "" when the line has none.
///
/// Only a clause set off by a comma or a full stop counts, and only when it opens on a question
/// word, so "my sister is veggie and shes coming to dinner" on its own is left entirely alone.
pub fn _the_ask_after_the_facts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_ask = V::Undef;
    v_low = rt::method(&rt::lower(&{ let o293 = v_text.clone(); if rt::truthy(&o293) { o293 } else { rt::k(K + 1 /*  */).clone() } })?, "rstrip", &[rt::k(K + 60 /*  .?! */).clone()], &[])?;
    v_cut = rt::b(B::max, &[rt::method(&v_low, "rfind", &[rt::k(K + 30 /* , */).clone()], &[])?, rt::method(&v_low, "rfind", &[rt::k(K + 61 /* ; */).clone()], &[])?, rt::method(&v_low, "rfind", &[rt::k(K + 62 /* . */).clone()], &[])?], &[])?;
    if rt::le(&v_cut, &V::Int(0))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::lt(&V::int(rt::len(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::slice(&v_low, &V::None, &v_cut, &V::None)?], &[])?)?), &V::Int(3))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_ask = rt::method(&rt::slice(&v_low, &rt::add(&v_cut, &V::Int(1))?, &V::None, &V::None)?, "strip", &[rt::k(K + 60 /*  .?! */).clone()], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_THE_ASK_OPENS), "match", &[v_ask.clone()], &[])?) { v_ask.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_ask_after_the_facts: rt::Sig = rt::Sig { name: "_the_ask_after_the_facts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is made of nothing but the words the person has just used.
///
/// The store claims a line for the fact in it and says that fact back ("Your sister is veggie."),
/// which is the answer to a line that only states it and no answer at all to the question after
/// it. A reply that adds no word of its own has read nothing new, so it cannot be what the person
/// asked for.
pub fn _only_says_the_line_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[self::_content(&[v_reply.clone()])?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&{ let o294 = v_text.clone(); if rt::truthy(&o294) { o294 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?], &[])?;
    let z295 = V::set({ let mut t296 = rt::Set::default();
    for x297 in rt::iter(&v_said)? {
    let v_word = x297;
    let y296 = rt::method(&rt::g(n::G_THEIR_VOICE), "get", &[v_word.clone(), v_word.clone()], &[])?;
    rt::set_put(&mut t296, y296)?;
    }
t296 });
    rt::ior(&mut v_said, &z295)?;
    v_body = V::list({ let mut l298: Vec<V> = Vec::new();
    for x299 in rt::iter(&v_words)? {
    let v_word = x299;
    if !(!rt::contains(&rt::g(n::G_ECHO_STOP), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l298.push(v_word.clone());
    }
l298 });
    if !rt::truthy(&v_body) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r300 = true;
    'g300: for x301 in rt::iter(&v_body)? {
    let v_word = x301;
    if !rt::contains(&v_said, &v_word)? { r300 = false; break 'g300; }
    }
r300 }));
}
static SIG__only_says_the_line_back: rt::Sig = rt::Sig { name: "_only_says_the_line_back", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// The pool without the reply that only says the person's own line back, or None to keep it.
///
/// None when the line asks nothing after its facts, when every candidate in the pool says
/// something of its own, or when the only reply left is a floor line - a line whose one answer is
/// the fact said back keeps it, because telling the person less is worse than telling them what
/// they already knew.
pub fn _the_candidates_that_answer_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_pool = a[2].clone();
    let mut v_answering = V::Undef;
    if !rt::truthy(&self::_the_ask_after_the_facts(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_answering = V::list({ let mut l302: Vec<V> = Vec::new();
    for x303 in rt::iter(&v_pool)? {
    let v_index = x303;
    if !!rt::truthy(&self::_only_says_the_line_back(&[self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?, v_text.clone()])?) { continue; }
    l302.push(v_index.clone());
    }
l302 });
    if (!rt::truthy(&v_answering) || rt::eq(&V::int(rt::len(&v_answering)?), &V::int(rt::len(&v_pool)?))) {
        return Ok(V::None);
    }
    if !{ let mut r304 = false;
    'g304: for x305 in rt::iter(&v_answering)? {
    let v_index = x305;
    if rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &V::Int(0))? { r304 = true; break 'g304; }
    }
r304 } {
        return Ok(V::None);
    }
    return Ok(v_answering.clone());
}
static SIG__the_candidates_that_answer_the_ask: rt::Sig = rt::Sig { name: "_the_candidates_that_answer_the_ask", params: &["text", "candidates", "pool"], positional: 3, vararg: false, kwarg: false };

/// True when a module with a subject of its own proposed something beside this candidate.
///
/// A report on the advice can be the only reading of a line - "i wiped it and now its worse" is
/// not a question and names no subject to look up - and then the composer's reply is the answer,
/// not a pool line's. Where a card is beside it ("done that" after the emails answer still has
/// the next part of that answer to give), the card keeps the turn and this reading is not
/// consulted.
pub fn _a_card_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_other = V::Undef;
    let mut v_candidate = V::Undef;
    'l307: for x306 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w308 = x306;
        let u308 = rt::unpack(&w308, 2)?;
        v_other = u308[0].clone();
        v_candidate = u308[1].clone();
        if rt::eq(&v_other, &v_index) {
            continue 'l307;
        }
        if rt::contains(&rt::g(n::G_POOL_MODULES), &rt::get(&v_candidate, rt::k(K + 36 /* module */))?)? {
            continue 'l307;
        }
        if rt::truthy(&self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_card_besides: rt::Sig = rt::Sig { name: "_a_card_besides", params: &["candidates", "index"], positional: 2, vararg: false, kwarg: false };

/// True when some module above the floor said something to the line rather than closing it.
///
/// Being above the floor is not the same as answering: `chat` sits at 300 on every line and its
/// acknowledgement pool signs the conversation off ("Alright then - good luck with it."). A hook
/// that gives way to that hands the person a goodbye, which is what the whole of this rule is
/// meant to stop. The pool is read from the module that owns it, so nothing here is a second copy
/// of somebody's wording, and a reply that only repeats the last answer is not an answer either.
pub fn _a_real_answer_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_real_answers_besides(&[v_candidates.clone(), v_last.clone()])?)));
}
static SIG__a_real_answer_besides: rt::Sig = rt::Sig { name: "_a_real_answer_besides", params: &["candidates", "last"], positional: 2, vararg: false, kwarg: false };

/// True when the only answer above the floor hands the decision back, else False.
///
/// `_a_real_answer_besides` counts a hand-back as an answer, so that a hook from below the floor
/// cannot take the turn off it - the same reason a stock close is not counted: a hook that gives
/// way to a goodbye hands the person nothing. But a hand-back is not the answer to a judgement
/// either (see `_hands_the_decision_back`), and a take from under the floor that says the one
/// thing about the thing is a better reply than asking the question back. This is the test that
/// tells the two cases apart: everything above the floor here is a hand-back.
pub fn _only_a_hand_back_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_found = V::Bool(false);
    'l310: for x309 in rt::iter(&v_candidates)? {
        v_candidate = x309;
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l310;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &self::_content(&[v_last.clone()])?))) {
            continue 'l310;
        }
        if (rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "chat") && rt::contains(&self::_ack_lines(&[])?, &v_reply)?) {
            continue 'l310;
        }
        if !rt::truthy(&self::_hands_the_decision_back(&[{ let o311 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 1 /*  */).clone() } }])?) {
            return Ok(V::Bool(false));
        }
        v_found = V::Bool(true);
    }
    return Ok(v_found.clone());
}
static SIG__only_a_hand_back_besides: rt::Sig = rt::Sig { name: "_only_a_hand_back_besides", params: &["candidates", "last"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says a word from what the person has told the bot, else False.
///
/// A take from under the floor may beat a hand-back, but only where it is about the same thing:
/// the composer's pool for "is that a good idea" after "im thinking of getting a cat" says the cat
/// back ("getting a cat is worth doing"), and the pool it reaches on another line said "Honestly
/// I can't tell you what it's like there. What matters most to you about the trip?" after "im
/// thinking of going vegetarian" - a sentence about a trip nobody mentioned, which only surfaced
/// once the hand-back stopped outranking it. What separates them is the subject, so the reply has
/// to share a word with the thread that is not one every sentence holds.
pub fn _names_what_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[self::_content(&[v_text.clone()])?], &[])?], &[])?;
    'l316: for x312 in rt::iter(&rt::b(B::reversed, &[{ let o313 = rt::get(&{ let o315 = v_memory.clone(); if rt::truthy(&o315) { o315 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* turns */))?; if rt::truthy(&o313) { o313 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x312;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "update", &[rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[self::_content(&[rt::get(&v_turn, rt::k(K + 18 /* user */))?])?], &[])?], &[])?;
        }
        if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(80))? {
            break 'l316;
        }
    }
    let z317 = rt::g(n::G_NOT_A_SUBJECT_WORD);
    rt::isub(&mut v_said, &z317)?;
    v_words = rt::sub(&rt::b(B::set, &[rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[self::_content(&[v_reply.clone()])?], &[])?], &[])?, &rt::g(n::G_NOT_A_SUBJECT_WORD))?;
    if rt::meets(&v_said, &v_words)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r318 = false;
    'g318: for x319 in rt::iter(&v_said)? {
    let v_one = x319;
    for x320 in rt::iter(&v_words)? {
    let v_other = x320;
    if rt::truthy(&self::_one_word(&[v_one.clone(), v_other.clone()])?) { r318 = true; break 'g318; }
    }
    }
r318 }));
}
static SIG__names_what_they_said: rt::Sig = rt::Sig { name: "_names_what_they_said", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the two words are one word with an ending on, else False.
///
/// A word that only *opens* the other is not the same word: `card` opens `cardiac`, `pain` opens
/// `painting`, `care` opens `careers`, `read` opens `readable`, `star` opens `start`. Those were
/// taken for the same subject by the first form of this test, which let a cardiac rehab card
/// answer "my bank card was declined" and a book pick answer "im going to read before bed" - a
/// reply kept because it matched on a word, which is the fault this test exists to stop. So the
/// longer word is the whole of the shorter one plus one ending and nothing else, and an ending
/// that starts with a vowel is only taken on a stem that ends with a consonant ("care" is not the
/// stem of "careers"; that is "career" with a plural on it). A form this reads as a different
/// word - "worry"/"worries", "tire"/"tiring" - costs nothing: the test is only used to give a
/// reply credit for the line's subject, and a miss leaves the turn where it was.
pub fn _one_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_shorter = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_ending = V::Undef;
    let w321 = if rt::le(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_one.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_one.clone()]) };
    let u321 = rt::unpack(&w321, 2)?;
    v_shorter = u321[0].clone();
    v_longer = u321[1].clone();
    if rt::eq(&v_shorter, &v_longer) {
        return Ok(V::Bool(true));
    }
    if rt::lt(&V::int(rt::len(&v_shorter)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    v_tail = if rt::truthy(&rt::method(&v_longer, "startswith", &[v_shorter.clone()], &[])?) { rt::slice(&v_longer, &V::int(rt::len(&v_shorter)?), &V::None, &V::None)? } else { rt::k(K + 1 /*  */).clone() };
    if rt::contains(&rt::g(n::G_WORD_ENDINGS), &v_tail)? {
        if !(rt::contains(rt::k(K + 63 /* aeiou */), &rt::index(&v_tail, &V::Int(0))?)? && rt::contains(rt::k(K + 63 /* aeiou */), &rt::index(&v_shorter, &V::Int(-1))?)?) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(false));
    }
    if (rt::eq(&rt::slice(&v_tail, &V::None, &V::Int(1), &V::None)?, &rt::index(&v_shorter, &V::Int(-1))?) && rt::contains(&rt::g(n::G_WORD_ENDINGS), &rt::slice(&v_tail, &V::Int(1), &V::None, &V::None)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_shorter, "endswith", &[rt::k(K + 64 /* e */).clone()], &[])?) && rt::ge(&V::int(rt::len(&v_shorter)?), &V::Int(5))?) {
        'l323: for x322 in rt::iter(rt::k(K + 65))? {
            v_ending = x322;
            if rt::eq(&v_longer, &rt::add(&rt::slice(&v_shorter, &V::None, &V::Int(-1), &V::None)?, &v_ending)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__one_word: rt::Sig = rt::Sig { name: "_one_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The index of the store's hand-back when the line asks to hear that answer again, else None.
///
/// An ask to hear it again is answered by the answer, so no card that read a word of the ask as a
/// subject of its own may take the line first: "run that by me again" over a boiler answer was
/// taken by the knowledge entry that read the word "run" as exercise, and the person got a
/// heart-rate target for a run. The hand-back was in the list in every one of those turns and
/// lost the turn, because the card declared the subject as it comes and the store declared
/// nothing.
///
/// Only the store's own candidate, only when its reply is the answer already on the screen, and
/// never when the ask names a figure: there the number is lifted out of the answer and the card
/// that holds that number keeps the turn (`tests.test_a_repeat_ask_keeps_the_recall`).
pub fn _the_answer_handed_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_band = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_seen = V::Undef;
    if (!rt::truthy(&v_last) || !rt::truthy(&self::_a_repeat_to_hold(&[v_memory.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_band = V::list({ let mut l324: Vec<V> = Vec::new();
    for x325 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
    let u326 = rt::unpack(&x325, 2)?;
    let v_index = u326[0].clone();
    let v_candidate = u326[1].clone();
    if !(rt::contains(&rt::g(n::G_MEMORY_MODULES), &rt::get(&v_candidate, rt::k(K + 36 /* module */))?)? && rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))?) { continue; }
    l324.push(v_index.clone());
    }
l324 });
    'l328: for x327 in rt::iter(&v_band)? {
        v_index = x327;
        v_reply = self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?;
        if (rt::truthy(&v_reply) && rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(false)])?)) {
            return Ok(v_index.clone());
        }
    }
    v_seen = rt::b(B::set, &[rt::split(&self::_content(&[v_last.clone()])?)?], &[])?;
    'l330: for x329 in rt::iter(&v_band)? {
        v_index = x329;
        v_reply = self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?;
        if (rt::truthy(&v_reply) && rt::truthy(&self::_made_of_the_answer(&[v_reply.clone(), v_seen.clone()])?)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_answer_handed_back: rt::Sig = rt::Sig { name: "_the_answer_handed_back", params: &["candidates", "text", "memory", "last"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks for a number, time or amount rather than to hear it all again.
///
/// Read with the store's own patterns (`repeat.FIGURE_ASKS`), as `the_figure_asked` reads the
/// same line, so a figure ask added there is read here too.
pub fn _names_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_figure = V::Undef;
    let mut v__name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v__says = V::Undef;
    v_line = rt::str(&{ let o331 = v_text.clone(); if rt::truthy(&o331) { o331 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_line)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE_ASKED), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l334: for x332 in rt::iter(&{ let o333 = rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 51 /* FIGURE_ASKS */).clone(), rt::k(K + 7).clone()], &[])?; if rt::truthy(&o333) { o333 } else { rt::k(K + 7).clone() } })? {
        v_figure = x332;
        let r335: Result<(), rt::Exc> = 't335: {
            let w336 = v_figure.clone();
            let u336 = rt::tr!('t335, rt::unpack(&w336, 3));
            v__name = u336[0].clone();
            v_ask = u336[1].clone();
            v__says = u336[2].clone();
            Ok(())
        };
        if let Err(e335) = r335 {
            if e335.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l334;
            } else
            {
            return Err(e335);
            }
        }
        let r337: Result<(), rt::Exc> = 't337: {
            if rt::truthy(&rt::tr!('t337, rt::method(&v_ask, "search", &[v_line.clone()], &[]))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e337) = r337 {
            if e337.is(&[rt::Kind::AttributeError]) {
                continue 'l334;
            } else
            {
            return Err(e337);
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_figure: rt::Sig = rt::Sig { name: "_names_a_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The index of a candidate its module asks to be answered as it comes, else None.
///
/// Some answers are right whatever else proposed, but only on some of the lines their module
/// proposes on. A band cannot say that: it says "everything this module proposes" and the
/// module's other lines then take turns they should not. The memory store is the case that
/// found it: "my partner is vegetarian" then "places to eat near the old town" must be answered
/// from what the person said, and the same module's diet fact must not answer "where can i take
/// my dog" just because it was that high up the scale. So the module says which of its own
/// proposals this is, on the line in front of it, and the arbiter takes its word.
///
/// Read after the safety band, and before the never-repeat rule, the `ANSWERS_INSTEAD`
/// declaration and the specialist fit, because "answer this as it comes" is the whole of the
/// claim. A flagged reply that only repeats the bot's last turn is passed over - a module that
/// says "this line is mine" still has to say something new - and so is a hook that raises, so a
/// module cannot lose the turn by declaring badly.
///
/// A hook from below the floor does not take the turn off a module above it, though. A claim is
/// settled by PRIORITY everywhere else in this file (`_claims_instead`), and a module under the
/// floor has no higher claim on the line than anything that actually answered it: "im worn out
/// and flat this week" / "and" is answered from the store with the one thing that helps ("That
/// kind of tired needs an early night, not more coffee"), and a fallback-band hook that took the
/// turn said "that's as far as I can take it" over an answer nobody had been given yet. The same
/// held for every other band and it was not enforced: "i keep putting off my emails" /
/// "done that" gave the greeting's "How is it going with it so far?" over the next part of the
/// entry. Hooks above the floor are untouched: those exist to beat the store on the lines it
/// proposes on, which is the whole of the reason `answers` has one.
pub fn _as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_name = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_vetoed = V::Undef;
    let mut v_hand_back = V::Undef;
    let mut v_report = V::Undef;
    let mut v_reply = V::Undef;
    'l339: for x338 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w340 = x338;
        let u340 = rt::unpack(&w340, 2)?;
        v_index = u340[0].clone();
        v_candidate = u340[1].clone();
        v_name = rt::get(&v_candidate, rt::k(K + 36 /* module */))?;
        if !rt::truthy(&self::_declares_as_it_comes(&[v_name.clone(), v_text.clone(), v_memory.clone()])?) {
            continue 'l339;
        }
        v_thing = self::_the_thing_the_line_ruled_out(&[v_text.clone(), v_memory.clone()])?;
        v_vetoed = { let o341 = V::Bool(rt::truthy(&v_thing)); if !rt::truthy(&o341) { o341 } else { self::_every_real_answer_offers(&[v_thing.clone(), v_candidates.clone(), v_index.clone()])? } };
        if (rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? && rt::truthy(&self::_a_real_answer_besides(&[v_candidates.clone(), v_last.clone()])?) && !rt::truthy(&v_vetoed)) {
            v_hand_back = { let o342 = self::_only_a_hand_back_besides(&[v_candidates.clone(), v_last.clone()])?; if !rt::truthy(&o342) { o342 } else { self::_names_what_they_said(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_text.clone(), v_memory.clone()])? } };
            v_report = { let o345 = self::_the_reply_is_the_report(&[v_candidate.clone(), v_text.clone(), v_memory.clone()])?; if !rt::truthy(&o345) { o345 } else { { let o343 = { let o344 = crate::compose::fallback::a_report_that_says_something(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o344) { o344 } else { V::Bool(!rt::truthy(&self::_a_card_besides(&[v_candidates.clone(), v_index.clone()])?)) } }; if !rt::truthy(&o343) { o343 } else { V::Bool(!rt::truthy(&self::_a_declaring_specialist_besides(&[v_candidates.clone(), v_index.clone(), v_memory.clone(), v_text.clone()])?)) } } } };
            if !(rt::truthy(&v_hand_back) || rt::truthy(&v_report)) {
                continue 'l339;
            }
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l339;
        }
        if (!rt::truthy(&v_vetoed) && rt::lt(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_CHATTER))? && rt::truthy(&self::_a_declaring_specialist_besides(&[v_candidates.clone(), v_index.clone(), v_memory.clone(), v_text.clone()])?)) {
            continue 'l339;
        }
        if (rt::lt(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_CHATTER))? && rt::truthy(&self::_a_card_names_the_line(&[v_candidates.clone(), v_index.clone(), v_text.clone(), v_memory.clone()])?)) {
            continue 'l339;
        }
        if (rt::truthy(&v_last) && (rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(true)])?) || rt::truthy(&self::_the_answer_again_with_a_tail(&[v_reply.clone(), v_last.clone()])?)) && rt::truthy(&self::_a_fresh_answer_besides(&[v_candidates.clone(), v_index.clone(), v_last.clone()])?) && !rt::truthy(&self::_a_repeat_to_hold(&[v_memory.clone(), v_text.clone()])?)) {
            continue 'l339;
        }
        if (rt::truthy(&self::_the_ask_after_the_facts(&[v_text.clone()])?) && rt::truthy(&self::_only_says_the_line_back(&[v_reply.clone(), v_text.clone()])?) && rt::truthy(&self::_a_card_besides(&[v_candidates.clone(), v_index.clone()])?)) {
            continue 'l339;
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__as_it_comes: rt::Sig = rt::Sig { name: "_as_it_comes", params: &["text", "memory", "candidates", "last"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks about the bot itself, else False.
///
/// The reading is the composer's (`fallback.reads_as_about_itself`), the same one that makes the
/// claim: a question about the bot's own make, limits or handling of what it is told. It is read
/// here for the one thing the arbiter needs from it - that no entry about the world is a
/// specialist on such a line - and a reading that fails is not one.
pub fn _a_question_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    let r346: Result<(), rt::Exc> = 't346: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t346, crate::compose::fallback::reads_as_about_itself(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e346) = r346 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_question_about_the_bot: rt::Sig = rt::Sig { name: "_a_question_about_the_bot", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when another candidate's module declares a topic this line was read as.
///
/// A card that repeats the answer the person already has is not a specialist that read the line.
/// After "my boiler is making a noise" / "i already bled the radiators" the radiators entry
/// declared heating and read the bleeding instructions out a second time, over the store's own
/// line ("Then that part is out of the way: check the pressure is 1 to 1.5 bar"), and the person
/// was told to do what they had just said they did. The reading of "still telling them the step
/// they just took" is the store's (`already.tells_them_the_step_again`), so this file keeps no
/// vocabulary of its own.
pub fn _a_declaring_specialist_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_topics = V::Undef;
    let mut v_other = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_topics = rt::sub(&self::_line_topics(&[v_memory.clone()])?, &rt::g(n::G_NOT_A_SUBJECT))?;
    if !rt::truthy(&v_topics) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_text) && rt::truthy(&self::_a_question_about_the_bot(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    'l348: for x347 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w349 = x347;
        let u349 = rt::unpack(&w349, 2)?;
        v_other = u349[0].clone();
        v_candidate = u349[1].clone();
        if rt::eq(&v_other, &v_index) {
            continue 'l348;
        }
        if !rt::meets(&rt::b(B::set, &[self::_declared(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?], &[])?, &v_topics)? {
            continue 'l348;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if !rt::truthy(&v_reply) {
            continue 'l348;
        }
        if (!rt::is_none(&rt::g(n::G__already)) && rt::truthy(&rt::method(&rt::g(n::G__already), "tells_them_the_step_again", &[v_reply.clone(), v_text.clone(), v_memory.clone()], &[])?)) {
            continue 'l348;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_declaring_specialist_besides: rt::Sig = rt::Sig { name: "_a_declaring_specialist_besides", params: &["candidates", "index", "memory", "text"], positional: 4, vararg: false, kwarg: false };

/// True when a real candidate has an answer that is not the last one said again.
pub fn _a_fresh_answer_besides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_other = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    'l351: for x350 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w352 = x350;
        let u352 = rt::unpack(&w352, 2)?;
        v_other = u352[0].clone();
        v_candidate = u352[1].clone();
        if (rt::eq(&v_other, &v_index) || rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))?) {
            continue 'l351;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (rt::truthy(&v_reply) && !rt::eq(&v_reply, &v_last) && !rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(true)])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_fresh_answer_besides: rt::Sig = rt::Sig { name: "_a_fresh_answer_besides", params: &["candidates", "index", "last"], positional: 3, vararg: false, kwarg: false };

/// The index of a real candidate whose module says it answers a line another module claims.
///
/// "how do i unblock my sink" is answered with the plunger and the trap, and the line after it -
/// "i tried that and it didn't work" - is read by the composer as a report on that advice, so it
/// claims the turn as it comes. What the composer then says is about the attempt ("say what you
/// did and that it hasn't shifted"); the module that knows who does the job once a home fix has
/// run out ("a plumber, with the plunger and the trap already ruled out") has the answer, and the
/// claim takes the turn from it. That is a routing fault, and it cannot be fixed by looking for
/// the advice's words in the candidates' replies: word overlap let a wrong answer line through on
/// a phone-battery thread and turned "my knee is sore when i run / its not helping" into the
/// fallback's shrug.
///
/// So the claim is given up only to a module that says so itself: it declares
/// `CLAIMS_INSTEAD(text, memory) -> bool` and says yes only on the lines where its own proposal
/// is the answer to the claimed line, never to win turns. PRIORITY still settles the rest - a
/// claim from a module above the declaring one keeps the turn, so the memory store's reading of
/// "places to eat near the old town" is not displaced by a general answer - and the safety band
/// was read before this. A reply that only says the bot's last line again is not an answer, so
/// it does not displace anything.
pub fn _claims_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_above = a[4].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_name = V::Undef;
    let mut v_reply = V::Undef;
    'l354: for x353 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w355 = x353;
        let u355 = rt::unpack(&w355, 2)?;
        v_index = u355[0].clone();
        v_candidate = u355[1].clone();
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l354;
        }
        if (!rt::is_none(&v_above) && rt::le(&self::_priority(&[v_candidate.clone()])?, &v_above)?) {
            continue 'l354;
        }
        v_name = rt::get(&v_candidate, rt::k(K + 36 /* module */))?;
        if !rt::truthy(&self::_declares_claims_instead(&[v_name.clone(), v_text.clone(), v_memory.clone()])?) {
            continue 'l354;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l354;
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__claims_instead: rt::Sig = rt::Sig { name: "_claims_instead", params: &["text", "memory", "candidates", "last", "above"], positional: 5, vararg: false, kwarg: false };

/// True when the module says the claimed line is its own answer (README.md, "Interface").
pub fn _declares_claims_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_module = V::Undef;
    let mut v_hook = V::Undef;
    let r356: Result<(), rt::Exc> = 't356: {
        v_module = rt::tr!('t356, rt::import_module(&rt::tr!('t356, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        v_hook = rt::tr!('t356, rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_CLAIMS_INSTEAD), V::None], &[]));
        return Ok(V::Bool((rt::truthy(&rt::tr!('t356, rt::b(B::callable, &[v_hook.clone()], &[]))) && rt::truthy(&rt::tr!('t356, rt::call(&v_hook.clone(), &[v_text.clone(), v_memory.clone()], &[]))))));
        Ok(())
    };
    if let Err(e356) = r356 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__declares_claims_instead: rt::Sig = rt::Sig { name: "_declares_claims_instead", params: &["module_name", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the module says this line is one to answer as it comes (README.md, "Interface").
pub fn _declares_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_module = V::Undef;
    let mut v_hook = V::Undef;
    let r357: Result<(), rt::Exc> = 't357: {
        v_module = rt::tr!('t357, rt::import_module(&rt::tr!('t357, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        v_hook = rt::tr!('t357, rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_AS_IT_COMES), V::None], &[]));
        return Ok(V::Bool((rt::truthy(&rt::tr!('t357, rt::b(B::callable, &[v_hook.clone()], &[]))) && rt::truthy(&rt::tr!('t357, rt::call(&v_hook.clone(), &[v_text.clone(), v_memory.clone()], &[]))))));
        Ok(())
    };
    if let Err(e357) = r357 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__declares_as_it_comes: rt::Sig = rt::Sig { name: "_declares_as_it_comes", params: &["module_name", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the module says this line is about the conversation, not about the world.
///
/// The reading belongs to the module that has it (README.md, "Interface"): the memory store's
/// gate already knows every recap shape, so `_fit` asks it rather than growing a second word
/// list here. A module that cannot answer, or that raises, says nothing.
pub fn _asks_about_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_module = V::Undef;
    let mut v_hook = V::Undef;
    let r358: Result<(), rt::Exc> = 't358: {
        v_module = rt::tr!('t358, rt::import_module(&rt::tr!('t358, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        v_hook = rt::tr!('t358, rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_ABOUT_THE_CHAT), V::None], &[]));
        if !rt::truthy(&rt::tr!('t358, rt::b(B::callable, &[v_hook.clone()], &[]))) {
            v_hook = rt::tr!('t358, rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_OWN_ABOUT_THE_CHAT), V::None], &[]));
        }
        return Ok(V::Bool((rt::truthy(&rt::tr!('t358, rt::b(B::callable, &[v_hook.clone()], &[]))) && rt::truthy(&rt::tr!('t358, rt::call(&v_hook.clone(), &[v_text.clone(), v_memory.clone()], &[]))))));
        Ok(())
    };
    if let Err(e358) = r358 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_about_the_chat: rt::Sig = rt::Sig { name: "_asks_about_the_chat", params: &["module_name", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The index of the step out of the answer just given, on a line that asks for it, else None.
///
/// "where do i start" after an answer names nothing to look up: it asks which part of the answer
/// in hand to do first. The composer reads that and hands the step back ("The thing to do first:
/// Keep them short and filed."), and the entry that wrote the answer is asked by the same line and
/// writes the same answer again at full length, in its second wording - so the never-repeat rule
/// does not see a repeat either, and the specialist rule then gives the turn to the paragraph the
/// person has just read ("i want to stop biting my nails" / "where do i start" came back as the
/// nail-biting paragraph a second time).
///
/// What makes a reply a form of the answer is its words: nearly every one of them is a word the
/// answer used, or it runs to the answer's own length and is the answer again in other words. A
/// step is the shortest of them and one clause long; a paragraph is not. And the
/// paragraph has to be the answer again, not a part of it: a reply that runs to three quarters of
/// the answer's own length re-tells it, while an entry that has already taken a step out of the
/// answer ("The first thing I would change: Ease off running ...") says a third of it, and that
/// is answering the same way the composer does, so this rule leaves it alone. Nothing here reads
/// the topic, so a step that is genuinely about something else cannot be taken for the answer's
/// own (`names_nothing` and `MOVE_ASK` are the memory lane's readings, not a word list here).
pub fn _the_move_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_index = V::Undef;
    let mut v_words = V::Undef;
    let mut v_share = V::Undef;
    let mut v_of_the_answer = V::Undef;
    let mut v_re_tells = V::Undef;
    let mut v_sharing = V::Undef;
    let mut v_shortest = V::Undef;
    let mut v__ = V::Undef;
    let mut v_longest = V::Undef;
    if (!rt::truthy(&v_last) || rt::is_none(&rt::g(n::G__repeat))) {
        return Ok(V::None);
    }
    let r359: Result<(), rt::Exc> = 't359: {
        if (!rt::truthy(&rt::tr!('t359, rt::method(&rt::g(n::G__repeat), "names_nothing", &[v_text.clone()], &[]))) || !rt::truthy(&rt::tr!('t359, rt::method(&rt::tr!('t359, rt::getattr(&rt::g(n::G__repeat), "MOVE_ASK")), "search", &[rt::str(&{ let o360 = v_text.clone(); if rt::truthy(&o360) { o360 } else { rt::k(K + 1 /*  */).clone() } })], &[])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e359) = r359 {
        {
            return Ok(V::None);
        }
    }
    if rt::lt(&V::int(rt::len(&v_real)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_said = rt::split(&v_last)?;
    v_seen = rt::b(B::set, &[v_said.clone()], &[])?;
    v_forms = V::list(vec![]);
    v_whole = V::Bool(false);
    'l362: for x361 in rt::iter(&v_real)? {
        v_index = x361;
        v_words = rt::split(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)?;
        if !rt::truthy(&v_words) {
            continue 'l362;
        }
        v_share = rt::div(&rt::b(B::sum, &[rt::generator({ let mut l363: Vec<V> = Vec::new();
        for x364 in rt::iter(&v_words)? {
        let v_word = x364;
        if !rt::contains(&v_seen, &v_word)? { continue; }
        l363.push(V::Int(1));
        }
l363 })], &[])?, &V::int(rt::len(&v_words)?))?;
        v_of_the_answer = V::Bool(rt::ge(&v_share, &rt::g(n::G_MOVE_SHARE))?);
        v_re_tells = V::Bool((rt::ge(&V::int(rt::len(&v_said)?), &rt::g(n::G_MOVE_ANSWER_WORDS))? && rt::ge(&V::int(rt::len(&v_words)?), &rt::mul(&V::int(rt::len(&v_said)?), &rt::g(n::G_MOVE_WHOLE))?)?));
        if rt::truthy(&v_re_tells) {
            v_whole = V::Bool(true);
        }
        if (rt::truthy(&v_of_the_answer) || rt::truthy(&v_re_tells)) {
            let _ = rt::method(&v_forms, "append", &[V::tuple(vec![V::int(rt::len(&v_words)?), v_index.clone(), v_of_the_answer.clone()])], &[])?;
        }
    }
    if !rt::truthy(&v_whole) {
        return Ok(V::None);
    }
    v_sharing = V::list({ let mut l365: Vec<V> = Vec::new();
    for x366 in rt::iter(&v_forms)? {
    let v_form = x366;
    if !rt::truthy(&rt::index(&v_form, &V::Int(2))?) { continue; }
    l365.push(v_form.clone());
    }
l365 });
    if (rt::lt(&V::int(rt::len(&v_forms)?), &V::Int(2))? || !rt::truthy(&v_sharing)) {
        return Ok(V::None);
    }
    let w367 = rt::b(B::min, &[v_sharing.clone()], &[])?;
    let u367 = rt::unpack(&w367, 3)?;
    v_shortest = u367[0].clone();
    v_index = u367[1].clone();
    v__ = u367[2].clone();
    v_longest = rt::b(B::max, &[rt::generator({ let mut l368: Vec<V> = Vec::new();
    for x369 in rt::iter(&v_forms)? {
    let u370 = rt::unpack(&x369, 3)?;
    let v_length = u370[0].clone();
    let v__ = u370[1].clone();
    let v__ = u370[2].clone();
    l368.push(v_length.clone());
    }
l368 })], &[])?;
    if (rt::gt(&v_shortest, &rt::g(n::G_MOVE_WORDS))? || rt::gt(&rt::mul(&v_shortest, &V::Int(3))?, &rt::mul(&v_longest, &V::Int(2))?)?) {
        return Ok(V::None);
    }
    return Ok(v_index.clone());
}
static SIG__the_move_in_hand: rt::Sig = rt::Sig { name: "_the_move_in_hand", params: &["candidates", "real", "text", "last"], positional: 4, vararg: false, kwarg: false };

/// The index of the step that keeps the answer's sentence, where another hands over a piece.
///
/// "where do i start" after a how-to is answered by two modules at once: the composer, which
/// hands back the sentence the answer wrote its step in, and the entry that wrote the answer,
/// which builds "The first thing to do: <the step>" and stops the step at the answer's first
/// comma. Both are made of the answer's own words, so the never-repeat rule sees nothing, and
/// the specialist rule then gives the turn to the entry - half of an instruction, over the whole
/// of it. And the two are the same move: the short one's words are a run of the long one's.
///
/// So this decides one thing: where one candidate hands over a run of the answer that stops at
/// the answer's own comma, and another candidate carries that same run on past the comma, the
/// one that carries on takes the turn. Nothing else is read - no module name, no topic - and
/// where the answer's words run out the seed rule stands, as it does everywhere else.
///
/// A reply counts as a step only when it is made of the answer's own words (`MOVE_SHARE`, the
/// same test `_the_move_in_hand` makes) and is short enough to be one (`WHOLE_MOVE_WORDS`), so a
/// paragraph of the answer cannot be lifted over a step by this rule.
///
/// A reply that says the answer over again is not a step at all, however well its opening matches
/// (`_echoes`). "Same as before: <the answer>" is the entry's card for a bare follow-up, and the
/// longest of those reads as a whole sentence with the writer's own comma in it, so without this
/// guard the rule handed the turn to a repeat - the one thing STYLE.md forbids outright - because
/// it carried the answer past its comma. Handing a sentence back is only better than handing its
/// first clause over when the sentence is new.
pub fn _the_whole_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_written = a[4].clone();
    let mut v_answer = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_seen = V::Undef;
    let mut v__halves = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_absent = V::Undef;
    let mut v_index = V::Undef;
    let mut v_repeats = V::Undef;
    let mut v_quiet = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_last) || rt::is_none(&rt::g(n::G__repeat)) || rt::lt(&V::int(rt::len(&v_real)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    let r371: Result<(), rt::Exc> = 't371: {
        if (!rt::truthy(&rt::tr!('t371, rt::method(&rt::g(n::G__repeat), "names_nothing", &[v_text.clone()], &[]))) || !rt::truthy(&rt::tr!('t371, rt::method(&rt::tr!('t371, rt::getattr(&rt::g(n::G__repeat), "MOVE_ASK")), "search", &[rt::str(&{ let o372 = v_text.clone(); if rt::truthy(&o372) { o372 } else { rt::k(K + 1 /*  */).clone() } })], &[])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e371) = r371 {
        {
            return Ok(V::None);
        }
    }
    v_answer = rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::str(&{ let o373 = v_written.clone(); if rt::truthy(&o373) { o373 } else { v_last.clone() } }))?], &[])?;
    v_tokens = V::list({ let mut l374: Vec<V> = Vec::new();
    for x375 in rt::iter(&rt::method(&rt::g(n::G_TOKEN), "finditer", &[rt::lower(&v_answer)?], &[])?)? {
    let v_match = x375;
    l374.push(V::tuple(vec![rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::method(&v_match, "end", &[], &[])?]));
    }
l374 });
    if rt::lt(&V::int(rt::len(&v_tokens)?), &V::Int(4))? {
        return Ok(V::None);
    }
    v_seen = V::set({ let mut t376 = rt::Set::default();
    for x377 in rt::iter(&v_tokens)? {
    let u378 = rt::unpack(&x377, 2)?;
    let v_word = u378[0].clone();
    let v__ = u378[1].clone();
    let y376 = v_word.clone();
    rt::set_put(&mut t376, y376)?;
    }
t376 });
    v__halves = { static SIG: rt::Sig = rt::Sig { name: "_halves", params: &["skip_repeats"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_answer = v_answer.clone(); let v_candidates = v_candidates.clone(); let v_last = v_last.clone(); let v_real = v_real.clone(); let v_seen = v_seen.clone(); let v_tokens = v_tokens.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_skip_repeats = a[0].clone();
    let mut v_cut = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_index = V::Undef;
    let mut v_words = V::Undef;
    let mut v_run = V::Undef;
    let p379_0 = V::list(vec![]);
    let p379_1 = V::list(vec![]);
    v_cut = p379_0;
    v_whole = p379_1;
    'l381: for x380 in rt::iter(&v_real)? {
        v_index = x380;
        v_words = rt::split(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)?;
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_WHOLE_MOVE_WORDS))?) {
            continue 'l381;
        }
        if (rt::truthy(&v_skip_repeats) && rt::truthy(&self::_echoes(&[rt::str(&{ let o382 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o382) { o382 } else { rt::k(K + 1 /*  */).clone() } }), v_last.clone(), V::Bool(false)])?)) {
            continue 'l381;
        }
        if rt::lt(&rt::div(&rt::b(B::sum, &[rt::generator({ let mut l383: Vec<V> = Vec::new();
        for x384 in rt::iter(&v_words)? {
        let v_word = x384;
        if !rt::contains(&v_seen, &v_word)? { continue; }
        l383.push(V::Int(1));
        }
l383 })], &[])?, &V::int(rt::len(&v_words)?))?, &rt::g(n::G_MOVE_SHARE))? {
            continue 'l381;
        }
        v_run = self::_run_in_the_answer(&[v_words.clone(), v_tokens.clone(), v_answer.clone()])?;
        if (rt::truthy(&v_run) && rt::contains(&rt::g(n::G_CUT_MARKS), &rt::slice(&v_answer, &rt::index(&v_run, &V::Int(1))?, &rt::add(&rt::index(&v_run, &V::Int(1))?, &V::Int(1))?, &V::None)?)? && rt::ge(&rt::sub(&V::int(rt::len(&v_tokens)?), &rt::index(&v_run, &V::Int(2))?)?, &V::Int(2))?) {
            let _ = rt::method(&v_cut, "append", &[V::tuple(vec![v_words.clone(), rt::index(&v_run, &V::Int(0))?])], &[])?;
        } else {
            let _ = rt::method(&v_whole, "append", &[v_words.clone()], &[])?;
        }
    }
    return Ok(V::tuple(vec![v_cut.clone(), v_whole.clone()]));
}) };
    let w385 = rt::call(&v__halves.clone(), &[V::Bool(true)], &[])?;
    let u385 = rt::unpack(&w385, 2)?;
    v_cut = u385[0].clone();
    v_whole = u385[1].clone();
    if (!rt::truthy(&v_cut) && rt::truthy(&v_whole)) {
        v_absent = V::list({ let mut l386: Vec<V> = Vec::new();
        for x387 in rt::iter(&v_real)? {
        let v_index = x387;
        if !!rt::truthy(&self::_made_of_the_answer(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_seen.clone()])?) { continue; }
        l386.push(v_index.clone());
        }
l386 });
        if rt::truthy(&v_absent) {
            'l389: for x388 in rt::iter(&v_real)? {
                v_index = x388;
                if rt::truthy(&self::_made_of_the_answer(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_seen.clone()])?) {
                    return Ok(v_index.clone());
                }
            }
        }
    }
    if (!rt::truthy(&v_cut) || !rt::truthy(&v_whole)) {
        v_repeats = V::list({ let mut l390: Vec<V> = Vec::new();
        for x391 in rt::iter(&v_real)? {
        let v_index = x391;
        if !(rt::truthy(&self::_echoes(&[rt::str(&{ let o392 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o392) { o392 } else { rt::k(K + 1 /*  */).clone() } }), v_last.clone(), V::Bool(false)])?) && rt::truthy(&self::_made_of_the_answer(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_seen.clone()])?)) { continue; }
        l390.push(v_index.clone());
        }
l390 });
        v_quiet = V::list({ let mut l393: Vec<V> = Vec::new();
        for x394 in rt::iter(&v_repeats)? {
        let v_index = x394;
        if !!rt::truthy(&self::_announces_a_repeat(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?) { continue; }
        l393.push(v_index.clone());
        }
l393 });
        if (rt::truthy(&v_quiet) && rt::lt(&V::int(rt::len(&v_quiet)?), &V::int(rt::len(&v_repeats)?))?) {
            return Ok(rt::index(&v_quiet, &V::Int(0))?);
        }
        return Ok(V::None);
    }
    'l396: for x395 in rt::iter(&v_real)? {
        v_index = x395;
        v_words = rt::split(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?)?;
        if (!rt::truthy(&v_words) || !rt::contains(&v_whole, &v_words)?) {
            continue 'l396;
        }
        if { let mut r397 = false;
        'g397: for x398 in rt::iter(&v_cut)? {
        let u399 = rt::unpack(&x398, 2)?;
        let v__ = u399[0].clone();
        let v_run = u399[1].clone();
        if rt::truthy(&self::_carries_on(&[v_words.clone(), v_run.clone()])?) { r397 = true; break 'g397; }
        }
r397 } {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_whole_move: rt::Sig = rt::Sig { name: "_the_whole_move", params: &["candidates", "real", "text", "last", "written"], positional: 5, vararg: false, kwarg: false };

/// True when the reply is the answer's own words and next to nothing else, else False.
pub fn _made_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&self::_content(&[v_reply.clone()])?)?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::ge(&rt::div(&rt::b(B::sum, &[rt::generator({ let mut l402: Vec<V> = Vec::new();
    for x403 in rt::iter(&v_words)? {
    let v_word = x403;
    if !rt::contains(&v_seen, &v_word)? { continue; }
    l402.push(V::Int(1));
    }
l402 })], &[])?, &V::int(rt::len(&v_words)?))?, &rt::g(n::G_MOVE_SHARE))?)));
}
static SIG__made_of_the_answer: rt::Sig = rt::Sig { name: "_made_of_the_answer", params: &["reply", "seen"], positional: 2, vararg: false, kwarg: false };

/// Whether the line reports the thing the last answer was about coming back.
///
/// Read by `_choose` to keep an answer announced as a repeat off a line that says the trouble has
/// returned. The reading is `bot/memory/returned.says_it_happened_again`, which is where "the
/// thing came back" already lives, so there is one definition of it rather than two.
pub fn _the_line_is_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let r404: Result<(), rt::Exc> = 't404: {
        let _ = rt::tr!('t404, rt::import_from(crate::memory::ID, "returned"));
        Ok(())
    };
    if let Err(e404) = r404 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(crate::memory::returned::says_it_happened_again(&[v_text.clone()])?);
}
static SIG__the_line_is_news: rt::Sig = rt::Sig { name: "_the_line_is_news", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reply opens on one of the lead-ins the other lanes give an answer again in.
///
/// Those lead-ins are the other lanes' vocabulary, read here the way this rule reads the memory
/// lane's leads elsewhere (`_a_lead_line`): "Same as before: {reply}" is `bot/memory/topics.py`'s
/// `REPEAT`, and "As I said: {reply}" is `bot/modules/answers.py`'s `AGAIN`. A reply under one of
/// them says it is giving the answer again rather than answering, and STYLE.md forbids saying the
/// same thing twice in a row - so where every candidate left is the answer read out again, the
/// one that does not announce itself as a repeat is the one to give.
pub fn _announces_a_repeat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o405 = v_reply.clone(); if rt::truthy(&o405) { o405 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r406 = false;
    'g406: for x407 in rt::iter(&self::_repeat_leads(&[])?)? {
    let v_lead = x407;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_lead.clone()], &[])?) { r406 = true; break 'g406; }
    }
r406 }));
}
static SIG__announces_a_repeat: rt::Sig = rt::Sig { name: "_announces_a_repeat", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The lead-ins the other lanes put in front of an answer they are handing over again.
pub fn _repeat_leads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_leads = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_head = V::Undef;
    v_leads = V::list(vec![]);
    let r408: Result<(), rt::Exc> = 't408: {
        let _ = rt::tr!('t408, rt::import_from(crate::memory::ID, "topics"));
        'l410: for x409 in rt::tr!('t408, rt::iter(&rt::tr!('t408, rt::b(B::getattr_, &[V::Module(crate::memory::topics::ID), rt::k(K + 66 /* REPEAT_LEADS */).clone(), rt::k(K + 7).clone()], &[])))) {
            v_lead = x409;
            let _ = rt::tr!('t408, rt::method(&v_leads, "append", &[rt::tr!('t408, rt::join(rt::k(K + 24 /*   */), { let mut l411: Vec<V> = Vec::new();
            for x412 in rt::tr!('t408, rt::iter(&v_lead)) {
            let v_part = x412;
            l411.push(rt::str(&v_part));
            }
l411 }))], &[]));
        }
        Ok(())
    };
    if let Err(e408) = r408 {
        {
        }
    }
    let r413: Result<(), rt::Exc> = 't413: {
        let _ = rt::tr!('t413, rt::import_from(crate::modules::ID, "answers"));
        'l415: for x414 in rt::tr!('t413, rt::iter(&rt::tr!('t413, rt::b(B::getattr_, &[V::Module(crate::modules::answers::ID), rt::k(K + 67 /* AGAIN */).clone(), rt::k(K + 7).clone()], &[])))) {
            v_frame = x414;
            v_head = rt::tr!('t413, rt::lower(&rt::tr!('t413, rt::strip(&rt::tr!('t413, rt::index(&rt::tr!('t413, rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 68 /* { */).clone()], &[])), &V::Int(0)))))));
            if rt::truthy(&v_head) {
                let _ = rt::tr!('t413, rt::method(&v_leads, "append", &[v_head.clone()], &[]));
            }
        }
        Ok(())
    };
    if let Err(e413) = r413 {
        {
        }
    }
    return Ok(rt::b(B::tuple, &[v_leads.clone()], &[])?);
}
static SIG__repeat_leads: rt::Sig = rt::Sig { name: "_repeat_leads", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when `run` is a stretch of `words` with more of the answer's step after it.
pub fn _carries_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_run = a[1].clone();
    let mut v_length = V::Undef;
    let mut v_start = V::Undef;
    v_length = V::int(rt::len(&v_run)?);
    'l417: for x416 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &v_length)?], &[])?)? {
        v_start = x416;
        if rt::eq(&rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_length)?, &V::None)?, &v_run) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__carries_on: rt::Sig = rt::Sig { name: "_carries_on", params: &["words", "run"], positional: 2, vararg: false, kwarg: false };

/// The longest tail of these words that the answer says in one go: (words, end, index).
pub fn _run_in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_length = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_start = V::Undef;
    'l419: for x418 in rt::iter(&rt::b(B::range, &[rt::b(B::min, &[V::Int(8), V::int(rt::len(&v_words)?)], &[])?, V::Int(2), V::Int(-1)], &[])?)? {
        v_length = x418;
        v_tail = rt::slice(&v_words, &rt::neg(&v_length)?, &V::None, &V::None)?;
        'l421: for x420 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_tokens)?), &v_length)?, &V::Int(1))?], &[])?)? {
            v_start = x420;
            if { let mut r422 = true;
            'g422: for x423 in rt::iter(&rt::b(B::range, &[v_length.clone()], &[])?)? {
            let v_offset = x423;
            if !rt::eq(&rt::index(&rt::index(&v_tokens, &rt::add(&v_start, &v_offset)?)?, &V::Int(0))?, &rt::index(&v_tail, &v_offset)?) { r422 = false; break 'g422; }
            }
r422 } {
                return Ok(V::tuple(vec![v_tail.clone(), rt::index(&rt::index(&v_tokens, &rt::sub(&rt::add(&v_start, &v_length)?, &V::Int(1))?)?, &V::Int(1))?, rt::add(&v_start, &v_length)?]));
            }
        }
    }
    return Ok(V::None);
}
static SIG__run_in_the_answer: rt::Sig = rt::Sig { name: "_run_in_the_answer", params: &["words", "tokens", "answer"], positional: 3, vararg: false, kwarg: false };

/// Whether *reply* opens as comfort for a loss rather than as an answer about a thing.
pub fn _a_condolence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&self::_content(&[v_reply.clone()])?)?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__CONDOLENCE), "match", &[v_said.clone()], &[])?))));
}
static SIG__a_condolence: rt::Sig = rt::Sig { name: "_a_condolence", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether *reply* says a word of *line* that names something (four letters or more).
pub fn _says_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    v_said = V::set({ let mut t424 = rt::Set::default();
    for x425 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&self::_content(&[v_reply.clone()])?)?], &[])?)? {
    let v_word = x425;
    if !rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? { continue; }
    let y424 = v_word.clone();
    rt::set_put(&mut t424, y424)?;
    }
t424 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l427: for x426 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[v_line.clone()], &[])?)? {
        v_word = x426;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G__THE_NAMELESS), &v_word)?) {
            continue 'l427;
        }
        'l429: for x428 in rt::iter(&v_said)? {
            v_other = x428;
            if (rt::truthy(&rt::method(&v_other, "startswith", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[v_other.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_the_subject: rt::Sig = rt::Sig { name: "_says_the_subject", params: &["reply", "line"], positional: 2, vararg: false, kwarg: false };

/// The entry's answer to "why is this thing failing" beats the composer's condolence.
///
/// "why are my fish dying" was answered "I'm so sorry to hear that. It's a hard thing to carry -
/// I'm here if you want to talk about it, or if anything practical would help": the loss composer
/// read a pet going under as a bereavement, and the water entry's answer ("A fish sitting on the
/// bottom, or hanging at the surface gulping, is reacting to the water rather than to you, and
/// ammonia is the usual cause ...") was in the turn and lost, because it is an ordinary entry
/// under a module that reads the whole line. A condolence answers a loss somebody has had; a
/// question about why a living thing is failing asks for the cause, and the entry that names the
/// thing is the one that has it.
pub fn _the_cause_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_best = a[3].clone();
    let mut v_line = V::Undef;
    let mut v_index = V::Undef;
    if !rt::truthy(&self::_a_condolence(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?])?) {
        return Ok(V::None);
    }
    v_line = rt::lower(&self::_content(&[v_text.clone()])?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THE_CAUSE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_says_the_subject(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[v_line.clone()], &[])?], &[])?, &rt::g(n::G__PEOPLE))? {
        return Ok(V::None);
    }
    'l431: for x430 in rt::iter(&v_real)? {
        v_index = x430;
        if rt::eq(&v_index, &v_best) {
            continue 'l431;
        }
        if rt::truthy(&self::_says_the_subject(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_line.clone()])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_cause_asked_for: rt::Sig = rt::Sig { name: "_the_cause_asked_for", params: &["candidates", "real", "text", "best"], positional: 4, vararg: false, kwarg: false };

/// The store's date is the answer to a "when is it" ask, and a card about the subject is not.
///
/// "when do we fly" after "no in july" was answered with the airport check-in card, and "when is
/// my dentist appointment" after "im at the dentist on tuesday" with "ring practices near you and
/// ask whether they take new NHS patients" - the subject matched and the date did not, so the
/// specialist rule handed the turn to the card. A line that asks when something is wants the fact
/// back, and the store is the only module that has it (see bot/compose/facts.py).
pub fn _the_date_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_store = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&crate::compose::facts::asks_for_a_when(&[self::_content(&[v_text.clone()])?])?) {
        return Ok(V::None);
    }
    v_store = V::None;
    'l433: for x432 in rt::iter(&v_real)? {
        v_index = x432;
        v_candidate = rt::index(&v_candidates, &v_index)?;
        if !rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "memory_store") {
            continue 'l433;
        }
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_RECALL))? {
            continue 'l433;
        }
        if rt::truthy(&crate::compose::facts::the_fact_asked_for(&[self::_content(&[v_text.clone()])?, self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?])?) {
            v_store = v_index.clone();
            break 'l433;
        }
    }
    if rt::is_none(&v_store) {
        return Ok(V::None);
    }
    v_said = self::_content(&[rt::get(&rt::index(&v_candidates, &v_store)?, rt::k(K + 0 /* reply */))?])?;
    'l435: for x434 in rt::iter(&v_real)? {
        v_index = x434;
        if rt::eq(&v_index, &v_store) {
            continue 'l435;
        }
        if rt::truthy(&crate::compose::facts::the_same_date(&[self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?, v_said.clone()])?) {
            return Ok(V::None);
        }
    }
    return Ok(v_store.clone());
}
static SIG__the_date_fact: rt::Sig = rt::Sig { name: "_the_date_fact", params: &["candidates", "real", "text"], positional: 3, vararg: false, kwarg: false };

/// The index of the next part of the answer in hand, on a line that asks for more, else None.
///
/// "what else" after "The thing to do first: Keep them short and filed" asks for the part after
/// the step, and the entry that wrote the answer reads the line as the same question and hands
/// back the whole paragraph - the answer a third time, at the length it was the first time. The
/// memory lane walks the answer in order and hands back the part that comes next
/// (`bot/memory/repeat.py`: `NEXT_ASK`, `_another_part`), and this rule keeps the turn for it.
///
/// The line is picked out the way the step is: by the memory lane's own readings
/// (`asks_for_more`, `NEXT_LEADS`, `ALSO_LEADS` in bot/memory/repeat.py), so this rule keeps no
/// vocabulary of its own. Only the ask the memory lane reads as this one comes here, so nothing
/// else moves.
pub fn _the_next_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_leads = V::Undef;
    if (!rt::truthy(&v_last) || rt::is_none(&rt::g(n::G__repeat))) {
        return Ok(V::None);
    }
    let r436: Result<(), rt::Exc> = 't436: {
        if !rt::truthy(&rt::tr!('t436, rt::method(&rt::g(n::G__repeat), "asks_for_more", &[v_text.clone()], &[]))) {
            return Ok(V::None);
        }
        v_leads = rt::tr!('t436, rt::add(&rt::tr!('t436, rt::b(B::tuple, &[rt::tr!('t436, rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 70 /* NEXT_LEADS */).clone(), rt::k(K + 7).clone()], &[]))], &[])), &rt::tr!('t436, rt::b(B::tuple, &[rt::tr!('t436, rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 71 /* ALSO_LEADS */).clone(), rt::k(K + 7).clone()], &[]))], &[]))));
        Ok(())
    };
    if let Err(e436) = r436 {
        {
            return Ok(V::None);
        }
    }
    return Ok(self::_a_lead_line(&[v_candidates.clone(), v_leads.clone(), v_last.clone()])?);
}
static SIG__the_next_part: rt::Sig = rt::Sig { name: "_the_next_part", params: &["candidates", "text", "last"], positional: 3, vararg: false, kwarg: false };

/// The index of the memory lane's own short form of the answer in hand, else None.
///
/// Every line the memory lane hands back out of an answer opens with one of its leads ("The
/// thing to do first:", "After that:"), and the leads are that lane's constants, so recognising
/// the line costs the arbiter no vocabulary of its own. The lead alone does not pick between two
/// of them: an entry that takes a step out of its own answer says the same thing as the
/// composer's cut of it, and the one that says more is the better reply, so the longest wins.
/// The reply just given is no answer, and never answers itself.
pub fn _a_lead_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_leads = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_openers = V::Undef;
    let mut v_found = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_openers = V::tuple({ let mut l437: Vec<V> = Vec::new();
    for x438 in rt::iter(&v_leads)? {
    let v_lead = x438;
    if !rt::truthy(&rt::str(&v_lead)) { continue; }
    l437.push(rt::lower(&rt::strip(&rt::index(&rt::method(&rt::str(&v_lead), "split", &[rt::k(K + 68 /* { */).clone()], &[])?, &V::Int(0))?)?)?);
    }
l437 });
    if !rt::truthy(&v_openers) {
        return Ok(V::None);
    }
    v_found = V::list(vec![]);
    'l440: for x439 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w441 = x439;
        let u441 = rt::unpack(&w441, 2)?;
        v_index = u441[0].clone();
        v_candidate = u441[1].clone();
        v_reply = rt::strip(&rt::str(&{ let o442 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o442) { o442 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (!rt::truthy(&v_reply) || !rt::truthy(&rt::method(&rt::lower(&v_reply)?, "startswith", &[v_openers.clone()], &[])?)) {
            continue 'l440;
        }
        if (rt::truthy(&v_last) && rt::eq(&self::_content(&[v_reply.clone()])?, &v_last)) {
            continue 'l440;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![V::int(rt::len(&rt::split(&self::_content(&[v_reply.clone()])?)?)?), v_index.clone()])], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    return Ok(rt::index(&rt::index(&v_found, &V::Int(-1))?, &V::Int(1))?);
}
static SIG__a_lead_line: rt::Sig = rt::Sig { name: "_a_lead_line", params: &["candidates", "leads", "last"], positional: 3, vararg: false, kwarg: false };

/// True when the understanding engine reads the line as politeness and nothing else.
///
/// "cheers", "thanks", "ta", "ok", "nice one", "makes sense": the person has finished with
/// the last answer, not started a new question, so nothing it says can be about the thing the
/// conversation was on. A line that names a topic of its own is not this: "thank you for the
/// spinach tip" is read as thanks and about cooking, and keeps its routing unchanged.
pub fn _only_acknowledges(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_labels(&[rt::get(&v_understood, rt::k(K + 46 /* topics */))?])?) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 59 /* kind */))?, "thanks") {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 58 /* intent */))?, "ack") && !rt::truthy(&rt::get(&v_understood, rt::k(K + 43 /* asks */))?) && !rt::eq_str(&rt::get(&v_understood, rt::k(K + 59 /* kind */))?, "question"))));
}
static SIG__only_acknowledges: rt::Sig = rt::Sig { name: "_only_acknowledges", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the understanding engine reads the line as a check that the bot is here.
///
/// "u up?", "you there?", "still about?": the line asks whether the bot is listening, and it
/// names nothing of its own, so it inherits the topic of the conversation and a module that
/// answers that topic takes the turn. After "how do i unblock my sink" / "it worked", "u up?"
/// got "Same as before: Start with a plunger..." - the drain card read out a second time, where
/// the reply is "Still here. What's up?". A line that names a subject of its own is not this
/// ("you there in that photo with the dog?" is read as a question about a photo, not a check),
/// and neither is a thread the composer keeps (an emergency thread answers a "you there?" with
/// its own line - that is read before this). The reading is left alone, as it is for politeness
/// alone: only the topic rule is skipped, so the highest PRIORITY takes the turn.
pub fn _a_presence_check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_turns = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_labels(&[rt::get(&v_understood, rt::k(K + 46 /* topics */))?])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::get(&v_understood, rt::k(K + 73 /* presence */))?) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        if rt::contains(rt::k(K + 74), &rt::str(&{ let o443 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 36 /* module */))?; if rt::truthy(&o443) { o443 } else { rt::k(K + 1 /*  */).clone() } }))? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_presence_check: rt::Sig = rt::Sig { name: "_a_presence_check", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The index of the bot's own answer for a line that asks how it works, else None.
///
/// "how do you learn" is a question about the bot, and the study-tips entry answered it with how
/// to revise for an exam because the line has "learn" in it; "how do you know things" got the
/// same paragraph. A topic entry answers the topic a line is about, and on a line about the bot
/// itself the only thing it can match is the verb, so the composer's own answer is the one that
/// answers the question asked (STYLE.md).
///
/// Only the kinds the composer publishes claim this (`MY_WORKINGS`), and only from the fallback
/// band: the bot's own answers for the rest ("do you have feelings") are already beaten by a
/// module that has a better one, and displacing a module that read the line whole is not this
/// rule's business. "wrong" is one of them because nothing has a better answer there: a chat that
/// was on tomatoes answered "ok random question, do you ever make mistakes" with a tomato sauce
/// recipe.
/// The reading is the composer's (bot/compose/fallback.py `about_the_bot`), not a word list of
/// the arbiter's.
pub fn _about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    let r444: Result<(), rt::Exc> = 't444: {
        v_kind = rt::tr!('t444, crate::compose::fallback::about_the_bot(&[v_clean.clone()]));
        Ok(())
    };
    if let Err(e444) = r444 {
        {
            return Ok(V::None);
        }
    }
    if !rt::contains(&self::_my_workings(&[])?, &v_kind)? {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_candidates) || !rt::truthy(&self::_declares_topics(&[rt::get(&rt::index(&v_candidates, &V::Int(0))?, rt::k(K + 36 /* module */))?])?)) {
        return Ok(V::None);
    }
    'l446: for x445 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w447 = x445;
        let u447 = rt::unpack(&w447, 2)?;
        v_index = u447[0].clone();
        v_candidate = u447[1].clone();
        if (rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? || rt::truthy(&self::_declares_topics(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?)) {
            continue 'l446;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l446;
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__about_the_bot: rt::Sig = rt::Sig { name: "_about_the_bot", params: &["candidates", "clean", "last"], positional: 3, vararg: false, kwarg: false };

/// The index of the composer's honest line for a venue's opening hours, else None.
///
/// "what time does the post office on hill road close today" was answered with the
/// weekend-plans card: that entry keys on "today" and a bare "what", and on a question about a
/// branch's hours both are noise. "when does the post office close" was answered with the
/// postage-times card, and "when do the banks open today" with how to open a bank account.
/// Nobody here can know a named venue's hours, so the composer's honest line - where to find
/// today's figure - is the one that answers the question asked (STYLE.md), and it takes the
/// turn off an entry that matched one other word of the line.
///
/// The reading is the composer's (bot/compose/fallback.py `venue_hours`): a place has to be
/// named AND opening or closing has to be the ask, so "what time do hospitals let visitors in",
/// "what time does boarding start" and "what time is my appointment today" are untouched. The
/// candidate has to BE one of the composer's hours lines, from the fallback band, and it never
/// repeats the last reply.
pub fn _the_venue_hours_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_lines = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    let r448: Result<(), rt::Exc> = 't448: {
        if !rt::truthy(&rt::tr!('t448, crate::compose::fallback::venue_hours(&[v_clean.clone(), V::None]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e448) = r448 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&v_candidates) || !rt::truthy(&self::_declares_topics(&[rt::get(&rt::index(&v_candidates, &V::Int(0))?, rt::k(K + 36 /* module */))?])?)) {
        return Ok(V::None);
    }
    let r449: Result<(), rt::Exc> = 't449: {
        v_lines = rt::freeze({ let mut t450 = rt::Set::default();
        for x451 in rt::tr!('t449, rt::iter(&rt::tr!('t449, crate::compose::fallback::venue_hours_lines(&[])))) {
        let v_line = x451;
        let y450 = rt::tr!('t449, self::_content(&[v_line.clone()]));
        rt::tr!('t449, rt::set_put(&mut t450, y450));
        }
t450 });
        Ok(())
    };
    if let Err(e449) = r449 {
        {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        }
    }
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    'l453: for x452 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w454 = x452;
        let u454 = rt::unpack(&w454, 2)?;
        v_index = u454[0].clone();
        v_candidate = u454[1].clone();
        if (rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? || rt::truthy(&self::_declares_topics(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?)) {
            continue 'l453;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (rt::truthy(&v_reply) && rt::contains(&v_lines, &v_reply)? && !(rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_venue_hours_turn: rt::Sig = rt::Sig { name: "_the_venue_hours_turn", params: &["candidates", "clean", "last", "text"], positional: 4, vararg: false, kwarg: false };

/// The index of the composer's taste for a line that asks what the bot likes, else None.
///
/// The same shape as `_about_the_bot`: only a line the composer reads as a question about its
/// own taste, and only where a card that declares topics is in front of it. The composer's line
/// is one of its taste pools by construction (`reads_as_a_taste` checks the pool), so this rule
/// never hands the turn to a shrug or a nod, and a line whose taste the composer has no reply
/// for keeps whatever answered it.
pub fn _the_bots_own_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_asked = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::truthy(&v_candidates) || !rt::truthy(&self::_declares_topics(&[rt::get(&rt::index(&v_candidates, &V::Int(0))?, rt::k(K + 36 /* module */))?])?)) {
        return Ok(V::None);
    }
    let r455: Result<(), rt::Exc> = 't455: {
        v_asked = rt::tr!('t455, crate::compose::fallback::reads_as_a_taste(&[v_clean.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e455) = r455 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    let r456: Result<(), rt::Exc> = 't456: {
        v_lines = rt::freeze({ let mut t457 = rt::Set::default();
        for x458 in rt::tr!('t456, rt::iter(&{ let o459 = rt::tr!('t456, rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), rt::k(K + 75 /* TASTE_LINES */).clone(), rt::k(K + 7).clone()], &[])); if rt::truthy(&o459) { o459 } else { rt::k(K + 7).clone() } })) {
        let v_line = x458;
        let y457 = rt::tr!('t456, self::_content(&[v_line.clone()]));
        rt::tr!('t456, rt::set_put(&mut t457, y457));
        }
t457 });
        Ok(())
    };
    if let Err(e456) = r456 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    'l461: for x460 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w462 = x460;
        let u462 = rt::unpack(&w462, 2)?;
        v_index = u462[0].clone();
        v_candidate = u462[1].clone();
        if (rt::ge(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? || rt::truthy(&self::_declares_topics(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?)) {
            continue 'l461;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l461;
        }
        if rt::contains(&v_lines, &v_reply)? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_bots_own_taste: rt::Sig = rt::Sig { name: "_the_bots_own_taste", params: &["candidates", "clean", "memory", "last"], positional: 4, vararg: false, kwarg: false };

/// The kinds the composer claims as questions about how it works, from the composer.
pub fn _my_workings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let r463: Result<(), rt::Exc> = 't463: {
        return Ok(rt::tr!('t463, rt::b(B::frozenset, &[{ let o464 = rt::tr!('t463, rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), rt::k(K + 76 /* MY_WORKINGS */).clone(), rt::k(K + 7).clone()], &[])); if rt::truthy(&o464) { o464 } else { rt::k(K + 7).clone() } }], &[])));
        Ok(())
    };
    if let Err(e463) = r463 {
        {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        }
    }
    unreachable!();
}
static SIG__my_workings: rt::Sig = rt::Sig { name: "_my_workings", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when a module declares the topics it answers (README.md, "Interface").
pub fn _declares_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_module = V::Undef;
    let r465: Result<(), rt::Exc> = 't465: {
        v_module = rt::tr!('t465, rt::import_module(&rt::tr!('t465, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        Ok(())
    };
    if let Err(e465) = r465 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(rt::truthy(&self::_labels(&[rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_TOPICS), rt::k(K + 7).clone()], &[])?])?)));
}
static SIG__declares_topics: rt::Sig = rt::Sig { name: "_declares_topics", params: &["module_name"], positional: 1, vararg: false, kwarg: false };

/// The composer's reading of a line that is only a verdict on the news, or False.
pub fn _reads_as_a_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reader = V::Undef;
    v_reader = rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), rt::k(K + 77 /* reads_as_a_verdict */).clone(), V::None], &[])?;
    if rt::is_none(&v_reader) {
        return Ok(V::Bool(false));
    }
    let r466: Result<(), rt::Exc> = 't466: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t466, rt::call(&v_reader.clone(), &[v_text.clone(), v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e466) = r466 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__reads_as_a_verdict: rt::Sig = rt::Sig { name: "_reads_as_a_verdict", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The composer's own lines for a verdict on the news (bot/compose/fallback.py).
pub fn _verdict_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = V::Undef;
    let mut v_name = V::Undef;
    v_lines = rt::b(B::set, &[], &[])?;
    'l468: for x467 in rt::iter(rt::k(K + 78))? {
        v_name = x467;
        let r469: Result<(), rt::Exc> = 't469: {
            let _ = rt::tr!('t469, rt::method(&v_lines, "update", &[rt::tr!('t469, rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), v_name.clone(), rt::k(K + 7).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e469) = r469 {
            {
                continue 'l468;
            }
        }
    }
    return Ok(rt::freeze({ let mut t470 = rt::Set::default();
    for x471 in rt::iter(&v_lines)? {
    let v_line = x471;
    let y470 = self::_content(&[v_line.clone()])?;
    rt::set_put(&mut t470, y470)?;
    }
t470 }));
}
static SIG__verdict_lines: rt::Sig = rt::Sig { name: "_verdict_lines", params: &[], positional: 0, vararg: false, kwarg: false };

/// The index of the candidate whose reply IS the composer's verdict line, else None.
///
/// Matching the line rather than skipping the ones that are wrong is what makes the rule hold:
/// "im being evicted next week" then "thats a nightmare" was answered by the sleep entry
/// ("Nightmares usually follow stress, late food, alcohol or a heavy film before bed"), and
/// "my landlord wont fix the boiler" then "what a headache" by the headache entry, because any
/// card that happens to own the noun won the topic rule. A verdict has no subject of its own, so
/// the composer's line for it takes the turn and the cards that own the word stand down.
pub fn _the_verdict_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    'l473: for x472 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w474 = x472;
        let u474 = rt::unpack(&w474, 2)?;
        v_index = u474[0].clone();
        v_candidate = u474[1].clone();
        if rt::contains(&v_lines, &self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?)? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_verdict_turn: rt::Sig = rt::Sig { name: "_the_verdict_turn", params: &["candidates", "lines"], positional: 2, vararg: false, kwarg: false };

/// True while the conversation is inside a live emergency or its next line.
///
/// A verdict after "my husband hit me" is not a light turn: the person is still in the thread
/// the bot answered, and the composer's continuation ("You did the right thing telling someone.
/// Stay with a person you trust tonight...") is the turn. `_verdict_pool` is a light pool, so it
/// must stand down for the whole thread - the same judgment `_thread_index` makes, read here so
/// the verdict rule cannot take the turn before that block is reached. The composer's own reader
/// for the thread is asked first (it knows the wording), and the arbiter's own question after it
/// (was the last word a safety answer) so a thread the reading misses is still not answered with
/// a light line.
pub fn _in_a_careful_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v__target = V::Undef;
    let w475 = self::_composer_reading(&[v_clean.clone(), v_memory.clone()])?;
    let u475 = rt::unpack(&w475, 2)?;
    v_kind = u475[0].clone();
    v__target = u475[1].clone();
    if rt::contains(&V::tuple(vec![rt::g(n::G_THREAD), rt::g(n::G_CARE_THREAD)]), &v_kind)? {
        return Ok(V::Bool(true));
    }
    let r476: Result<(), rt::Exc> = 't476: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t476, rt::call(&rt::tr!('t476, rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), rt::k(K + 79 /* in_a_safety_thread */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["_memory"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v__memory = a[0].clone();
        Ok(V::Bool(false))
}) }], &[])), &[v_memory.clone()], &[])))));
        Ok(())
    };
    if let Err(e476) = r476 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__in_a_careful_thread: rt::Sig = rt::Sig { name: "_in_a_careful_thread", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of a line that could be what it is about, roughly singular.
///
/// A crude stem on purpose: "landlords" and "landlord" have to match for the test below to hold,
/// and the words a plural adds ("-es") are the same word to a reader.
pub fn _subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ending = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l479: for x477 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o478 = v_text.clone(); if rt::truthy(&o478) { o478 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x477;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_A_SUBJECT_WORD), &v_word)?) {
            continue 'l479;
        }
        'l481: for x480 in rt::iter(rt::k(K + 80))? {
            v_ending = x480;
            if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) {
                v_word = rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?, &if rt::eq_str(&v_ending, "ies") { rt::k(K + 12 /* y */).clone() } else { rt::k(K + 1 /*  */).clone() })?;
                break 'l481;
            }
        }
        let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__subject_words: rt::Sig = rt::Sig { name: "_subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a module's answer names something in the news the verdict is about.
///
/// The answer the pool must not take over is the one about the thing the person just told the
/// bot about, and it says so with the news's own words: chat's "Landlords have to do most
/// repairs in a reasonable time" is about the boiler, and the store's "That kind of tired needs
/// an early night" is about the tiredness. The answers the pool must take the turn from are about
/// the verdict's word instead: "Nightmares usually follow stress" for "what a nightmare" after a
/// question about washing, and a scarecrow joke for "thats a joke" after a broken laptop. Both of
/// those name nothing in the news, which is the reading here.
pub fn _about_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_news = V::Undef;
    let mut v_turns = V::Undef;
    v_news = rt::b(B::set, &[], &[])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o483 = v_memory.clone(); if rt::truthy(&o483) { o483 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* turns */))? } else { V::None };
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        let z484 = self::_subject_words(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 18 /* user */))?])?;
        rt::ior(&mut v_news, &z484)?;
        let z485 = self::_subject_words(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 47 /* bot */))?])?;
        rt::ior(&mut v_news, &z485)?;
    }
    return Ok(V::Bool(rt::meets(&v_news, &self::_subject_words(&[v_reply.clone()])?)?));
}
static SIG__about_the_news: rt::Sig = rt::Sig { name: "_about_the_news", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a candidate only re-tells the answer the bot has just given.
///
/// A verdict on the news asks to be heard, not answered again. After "my washing machine is
/// broken" the card's own second sentence came back as the answer to "what a pain" ("Check the
/// cheap things before you pay anyone..."), and after the landlord letter "what a headache" got
/// a second landlord paragraph. Both are the topic the last answer already covered, so the words
/// say it: when most of what the candidate says is already in the last answer, it is a re-telling
/// and not a second answer to the verdict (tidy-panther on #5479).
pub fn _says_the_same_thing_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shared = V::Undef;
    if !rt::truthy(&v_last) {
        return Ok(V::Bool(false));
    }
    v_words = self::_subject_words(&[v_reply.clone()])?;
    v_said = self::_subject_words(&[v_last.clone()])?;
    if (!rt::truthy(&v_words) || !rt::truthy(&v_said)) {
        return Ok(V::Bool(false));
    }
    v_shared = rt::bit_and(&v_words, &v_said)?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_shared)?), &V::Int(2))? && rt::ge(&rt::mul(&V::int(rt::len(&v_shared)?), &V::Int(2))?, &V::int(rt::len(&v_words)?))?)));
}
static SIG__says_the_same_thing_again: rt::Sig = rt::Sig { name: "_says_the_same_thing_again", params: &["reply", "last"], positional: 2, vararg: false, kwarg: false };

/// True when the module that answered last is now saying about this subject again.
///
/// A verdict asks to be heard, not answered again. After the landlord letter, "what a headache"
/// came back with a second landlord paragraph ("Landlords have to do most repairs in a reasonable
/// time, and anything that came with the flat counts"), and that is the subject the last answer
/// had already covered - so the pool is the turn, not another sentence on the same topic.
///
/// Whose words they are is what separates the two (tidy-panther, cowbird-note, blue-hedgehog on
/// #5479). The rest of the letter answer is the same module saying the letter again - `answers`
/// both times, ten content words of the one before it. The card for a pet that died that opens
/// "I'm sorry, that's one of the hardest days" comes from the card the person has not been given
/// yet, after `loss` said its condolence, and the two paragraphs share the words every condolence
/// in English shares: "sorry", "today", "gentle", "heavy". So it is not a re-telling at all, and
/// a second answer to the same question is: the module that answered last, saying it again.
pub fn _the_subject_was_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidate = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o487 = v_memory.clone(); if rt::truthy(&o487) { o487 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* turns */))? } else { V::None };
    if !(rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq(&rt::str(&{ let o489 = rt::get(&v_last, rt::k(K + 36 /* module */))?; if rt::truthy(&o489) { o489 } else { rt::k(K + 1 /*  */).clone() } }), &rt::str(&{ let o488 = rt::get(&v_candidate, rt::k(K + 36 /* module */))?; if rt::truthy(&o488) { o488 } else { rt::k(K + 1 /*  */).clone() } })) {
        return Ok(V::Bool(false));
    }
    v_said = V::set({ let mut t490 = rt::Set::default();
    for x491 in rt::iter(&self::_subject_words(&[rt::get(&v_last, rt::k(K + 47 /* bot */))?])?)? {
    let v_word = x491;
    if !rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? { continue; }
    let y490 = v_word.clone();
    rt::set_put(&mut t490, y490)?;
    }
t490 });
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::bit_and(&v_said, &V::set({ let mut t492 = rt::Set::default();
    for x493 in rt::iter(&self::_subject_words(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?)? {
    let v_word = x493;
    if !rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? { continue; }
    let y492 = v_word.clone();
    rt::set_put(&mut t492, y492)?;
    }
t492 }))?)?), &V::Int(2))?));
}
static SIG__the_subject_was_answered: rt::Sig = rt::Sig { name: "_the_subject_was_answered", params: &["candidate", "memory"], positional: 2, vararg: false, kwarg: false };

/// The index of the module's own answer to the verdict, or None.
///
/// Not the candidate that happens to be ranked first: the answer to the news can be ranked
/// below a card that only owns a word of it, so the whole list is asked.
///
/// The opener test (`A_VERDICT_BACK`) alone kept out a card that owns a word of the verdict - but
/// it also threw away the answers that are about the news: the card for a pet that died opens
/// "I'm sorry, that's one of the hardest days", which is not a verdict taken up, and gray-cypress
/// found it standing down. So the answer is kept either way round: a line written for the verdict
/// (the opener) or a line about the news (`_about_the_news`). An answer that says the last one
/// again is neither - it is not a second answer - so the pool is free to take that turn.
pub fn _the_verdict_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_module_name = V::Undef;
    let mut v_is_a_card = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    'l495: for x494 in rt::iter(&rt::add(&rt::g(n::G_KEEPS_ITS_OWN_ANSWER), &rt::g(n::G_ANSWERS_THE_NEWS))?)? {
        v_module_name = x494;
        v_is_a_card = V::Bool(rt::contains(&rt::g(n::G_ANSWERS_THE_NEWS), &v_module_name)?);
        'l497: for x496 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
            let w498 = x496;
            let u498 = rt::unpack(&w498, 2)?;
            v_index = u498[0].clone();
            v_candidate = u498[1].clone();
            if !rt::eq(&rt::str(&{ let o499 = rt::get(&v_candidate, rt::k(K + 36 /* module */))?; if rt::truthy(&o499) { o499 } else { rt::k(K + 1 /*  */).clone() } }), &v_module_name) {
                continue 'l497;
            }
            if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
                continue 'l497;
            }
            v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
            if !rt::truthy(&v_reply) {
                continue 'l497;
            }
            if (rt::truthy(&v_last) && (rt::eq(&v_reply, &v_last) || rt::truthy(&self::_echoes(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_last.clone(), V::Bool(false)])?))) {
                continue 'l497;
            }
            if rt::truthy(&self::_says_the_same_thing_again(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_last.clone()])?) {
                continue 'l497;
            }
            if (!rt::truthy(&v_is_a_card) && rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_BACK), "match", &[v_reply.clone()], &[])?)) {
                return Ok(v_index.clone());
            }
            if rt::truthy(&self::_about_the_news(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_memory.clone()])?) {
                if !rt::truthy(&self::_the_subject_was_answered(&[v_candidate.clone(), v_memory.clone()])?) {
                    return Ok(v_index.clone());
                }
                continue 'l497;
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_verdict_back: rt::Sig = rt::Sig { name: "_the_verdict_back", params: &["candidates", "last", "memory"], positional: 3, vararg: false, kwarg: false };

/// The index of the candidate a bare verdict on the news is answered with, else None.
///
/// "what a hassle" after an answer about cooking is the person saying how the news sits with
/// them. It has no subject of its own, so nothing may answer it with the topic the conversation
/// is on: the same-advice path matched "cooking" and answered "Nothing separate for a hassle - it
/// is the same advice: <the cooking answer>", which is the bot talking to itself, and any entry
/// that owns the verdict's noun answered the noun ("Nightmares usually follow stress").
///
/// Two turns keep the floor: a live emergency thread, where "thats annoying" is still that
/// thread, and a line a whole-line module read for itself (grief, loss) - after "my mum died last
/// week", "thats a shame" is not a light verdict, and the grief module's answer stands.
pub fn _verdict_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_clean = a[4].clone();
    let mut v_best = a[5].clone();
    let mut v_back = V::Undef;
    if !rt::truthy(&self::_reads_as_a_verdict(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_best)?])?, &rt::g(n::G_WHOLE_LINE_BAND))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_in_a_careful_thread(&[{ let o500 = v_clean.clone(); if rt::truthy(&o500) { o500 } else { v_text.clone() } }, v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_back = self::_the_verdict_back(&[v_candidates.clone(), v_last.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_back) {
        return Ok(v_back.clone());
    }
    return Ok(self::_the_verdict_turn(&[v_candidates.clone(), self::_verdict_lines(&[])?])?);
}
static SIG__verdict_reply: rt::Sig = rt::Sig { name: "_verdict_reply", params: &["candidates", "text", "memory", "last", "clean", "best"], positional: 6, vararg: false, kwarg: false };

/// The index of a candidate whose module answers in place of the topic entries, else None.
///
/// A topic entry matches a word or a topic id of the line, so on a line another module read as
/// a whole it can answer a different question: "some days i can't get out of bed since my mum
/// died" matched the gift-for-mum entry on "mum" and "get", "we had to put our cat down" matched
/// litter trays on "cat", and "what do i write in a condolence card" matched a card shop. A
/// module that declares `ANSWERS_INSTEAD` read the whole line and says so, so it wins the turn;
/// it proposes only on the lines it is sure of, so it is not a priority to raise.
///
/// Every candidate is looked at, not only the ones above priority 0: a module that read the
/// whole line may sit in the fallback band on purpose - it proposes nowhere else, so a low
/// priority is the honest place for it - and a declaration that only worked from the real band
/// would make "I answer in place of the entries" a promise the arbiter then broke. Measured on
/// main with no fallback-band declarer: no reply changes, so this only widens the door.
///
/// Checked after the safety band, so a real emergency is still the safety module's turn, and
/// before the specialist rule, so a topic entry cannot take the line back on a word. It also
/// carries what the composer's death rule used to do on the turns after a death: the loss
/// module answers "the anniversary is next week" and "i cant sleep" while the thread is still
/// a bereavement, and passes a practical ask inside it ("how do i cancel her phone contract")
/// to the topic entry that can answer it.
///
/// A declaring module can also carry `DEFERS_TO`, a test on another candidate's reply, for the
/// turns where an entry answers the line better than it can: the test passing lets that entry
/// keep the turn (`_defers`). It is opt-in, so a module that declares nothing here is unchanged.
pub fn _instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_own = a[3].clone();
    let mut v_clean = a[4].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_module = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_closer = V::Undef;
    'l502: for x501 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w503 = x501;
        let u503 = rt::unpack(&w503, 2)?;
        v_index = u503[0].clone();
        v_candidate = u503[1].clone();
        v_module = rt::get(&v_candidate, rt::k(K + 36 /* module */))?;
        if !rt::truthy(&self::_declares_instead(&[v_module.clone()])?) {
            continue 'l502;
        }
        if (rt::truthy(&v_last) && rt::eq(&self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?, &v_last)) {
            continue 'l502;
        }
        v_keeps = self::_defers(&[v_module.clone(), v_candidates.clone(), v_index.clone(), v_last.clone(), v_own.clone(), v_clean.clone(), v_text.clone()])?;
        if !rt::is_none(&v_keeps) {
            return Ok(v_keeps.clone());
        }
        v_subject = crate::compose::aboutness::after_a_change_of_subject(&[v_text.clone()])?;
        if rt::truthy(&v_subject) {
            v_closer = crate::compose::aboutness::the_better_answer(&[{ let o504 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o504) { o504 } else { rt::k(K + 1 /*  */).clone() } }, v_candidates.clone(), v_subject.clone(), v_index.clone(), V::Int(1)])?;
            if !rt::is_none(&v_closer) {
                continue 'l502;
            }
        }
        v_keeps = self::_the_entry_that_answers_the_ask(&[v_candidates.clone(), v_index.clone(), { let o505 = v_clean.clone(); if rt::truthy(&o505) { o505 } else { v_text.clone() } }])?;
        if !rt::is_none(&v_keeps) {
            return Ok(v_keeps.clone());
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__instead: rt::Sig = rt::Sig { name: "_instead", params: &["text", "candidates", "last", "own", "clean"], positional: 5, vararg: false, kwarg: false };

/// The words of the clause a two-part line puts its question in, else ().
///
/// The last clause only when it carries the ask: two or more words and one of four letters. A
/// line of one clause is not split at all, which is nearly every line, so the rule costs nothing
/// on "my dad died in march".
pub fn _the_ask_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_last = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::str(&{ let o506 = v_line.clone(); if rt::truthy(&o506) { o506 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 7).clone());
    }
    v_parts = V::list({ let mut l507: Vec<V> = Vec::new();
    for x508 in rt::iter(&rt::method(&rt::g(n::G_ASK_CLAUSE_SPLIT), "split", &[v_text.clone()], &[])?)? {
    let v_part = x508;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l507.push(rt::strip(&v_part)?);
    }
l507 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 7).clone());
    }
    v_last = rt::index(&v_parts, &V::Int(-1))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_THING), "search", &[rt::lower(&v_last)?], &[])?) {
        return Ok(rt::k(K + 7).clone());
    }
    v_words = V::tuple({ let mut l509: Vec<V> = Vec::new();
    for x510 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_last)?], &[])?)? {
    let v_word = x510;
    if !rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G_LONG_ENOUGH))? { continue; }
    l509.push(v_word.clone());
    }
l509 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(rt::k(K + 7).clone());
    }
    return Ok(v_words.clone());
}
static SIG__the_ask_clause: rt::Sig = rt::Sig { name: "_the_ask_clause", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The index of a reply that answers the clause the line asks in, else None.
///
/// A module that declares `ANSWERS_INSTEAD` reads the whole line and answers the situation it
/// recognises, and on a two-part line that situation is often in the clause before the question.
/// "a funeral on tuesday and i need something dark" was met with a condolence, while the reply
/// that says what to wear sat in the list at 7000 and named "dark": the person asked what to put
/// on, not how sorry the week is. So the declaring module stands back when another reply names a
/// word of the ask clause and its own reply names none of it - the closest reply to the line
/// keeps the turn, which is the rule the arbiter applies everywhere else.
///
/// Nothing here reads a wording of the module's own: a condolence on a line that asks for
/// nothing ("my dad died last month") names the ask clause's words often enough to keep its turn,
/// and the camel's-back case for the declaring module - "we had to put our cat down, can we bury
/// him at home" - is answered by the pets entry, which is the outcome `DEFERS_TO` already had.
pub fn _the_entry_that_answers_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_words = self::_the_ask_clause(&[v_line.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    'l512: for x511 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w513 = x511;
        let u513 = rt::unpack(&w513, 2)?;
        v_index = u513[0].clone();
        v_candidate = u513[1].clone();
        if (rt::eq(&v_index, &v_skip) || rt::truthy(&self::_declares_instead(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?)) {
            continue 'l512;
        }
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l512;
        }
        v_reply = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?;
        if (!rt::truthy(&v_reply) || !rt::truthy(&self::_about_the_line(&[v_reply.clone(), v_words.clone(), rt::default(n::G__about_the_line, 2)])?)) {
            continue 'l512;
        }
        if rt::truthy(&self::_about_the_line(&[rt::get(&rt::index(&v_candidates, &v_skip)?, rt::k(K + 0 /* reply */))?, v_words.clone(), rt::default(n::G__about_the_line, 2)])?) {
            return Ok(V::None);
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__the_entry_that_answers_the_ask: rt::Sig = rt::Sig { name: "_the_entry_that_answers_the_ask", params: &["candidates", "skip", "line"], positional: 3, vararg: false, kwarg: false };

/// The index of a candidate whose reply already does what the declaring module would say.
///
/// A module can read the whole line and still meet an entry that answers it better, because
/// the entry knows the topic and the module only recognises the situation: "we had to put our
/// cat down yesterday" is the pets entry's line (cremation, home burial, a paw print), and the
/// module's sympathy is the poorer answer. The module declares `DEFERS_TO`, a test on a reply,
/// so the arbiter still reads no wording of its own: a reply that passes it keeps the turn.
///
/// The test is called with the reply and the line (`test(reply, text)`), because the same reply
/// can be right for one line and wrong for the next: the pets entry answers "we had to put our
/// cat down yesterday" and is the wrong answer to "my cat died and i keep crying". A test
/// written for the reply alone (`test(reply)`) is called with the reply only.
pub fn _defers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_skip = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_own = a[4].clone();
    let mut v_clean = a[5].clone();
    let mut v_text = a[6].clone();
    let mut v_test = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    v_test = self::_defers_to(&[v_module_name.clone()])?;
    if rt::is_none(&v_test) {
        return Ok(V::None);
    }
    'l515: for x514 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w516 = x514;
        let u516 = rt::unpack(&w516, 2)?;
        v_index = u516[0].clone();
        v_candidate = u516[1].clone();
        if (rt::eq(&v_index, &v_skip) || rt::truthy(&self::_declares_instead(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?)) {
            continue 'l515;
        }
        if rt::lt(&rt::b(B::int, &[{ let o517 = rt::get(&v_candidate, rt::k(K + 2 /* priority */))?; if rt::truthy(&o517) { o517 } else { V::Int(0) } }], &[])?, &V::Int(0))? {
            continue 'l515;
        }
        if (rt::truthy(&v_own) && rt::le(&self::_match(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?, v_own.clone(), rt::k(K + 7).clone(), rt::k(K + 7).clone(), v_clean.clone()])?, &V::Int(0))?) {
            continue 'l515;
        }
        if (rt::truthy(&v_last) && rt::eq(&self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?, &v_last)) {
            continue 'l515;
        }
        v_reply = { let o518 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o518) { o518 } else { rt::k(K + 1 /*  */).clone() } };
        let r519: Result<(), rt::Exc> = 't519: {
            if rt::truthy(&rt::tr!('t519, rt::call(&v_test.clone(), &[v_reply.clone(), v_text.clone()], &[]))) {
                return Ok(v_index.clone());
            }
            Ok(())
        };
        if let Err(e519) = r519 {
            if e519.is(&[rt::Kind::TypeError]) {
                let r520: Result<(), rt::Exc> = 't520: {
                    if rt::truthy(&rt::tr!('t520, rt::call(&v_test.clone(), &[v_reply.clone()], &[]))) {
                        return Ok(v_index.clone());
                    }
                    Ok(())
                };
                if let Err(e520) = r520 {
                    {
                        continue 'l515;
                    }
                }
            } else
            {
                continue 'l515;
            }
        }
    }
    return Ok(V::None);
}
static SIG__defers: rt::Sig = rt::Sig { name: "_defers", params: &["module_name", "candidates", "skip", "last", "own", "clean", "text"], positional: 7, vararg: false, kwarg: false };

/// The declaring module's `DEFERS_TO` test on a reply, or None when it declares none.
pub fn _defers_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_module = V::Undef;
    let mut v_test = V::Undef;
    let r521: Result<(), rt::Exc> = 't521: {
        v_module = rt::tr!('t521, rt::import_module(&rt::tr!('t521, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        Ok(())
    };
    if let Err(e521) = r521 {
        {
            return Ok(V::None);
        }
    }
    v_test = rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_DEFERS), V::None], &[])?;
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_test.clone()], &[])?) { v_test.clone() } else { V::None });
}
static SIG__defers_to: rt::Sig = rt::Sig { name: "_defers_to", params: &["module_name"], positional: 1, vararg: false, kwarg: false };

/// True when a module says it answers in place of the topic entries (README.md, "Interface").
pub fn _declares_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_module = V::Undef;
    let r522: Result<(), rt::Exc> = 't522: {
        v_module = rt::tr!('t522, rt::import_module(&rt::tr!('t522, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        Ok(())
    };
    if let Err(e522) = r522 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(rt::truthy(&self::_labels(&[rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_INSTEAD), rt::k(K + 7).clone()], &[])?])?)));
}
static SIG__declares_instead: rt::Sig = rt::Sig { name: "_declares_instead", params: &["module_name"], positional: 1, vararg: false, kwarg: false };

/// The index of the composer's line for an apology about the chat pausing, or None.
///
/// "sorry for not replying" is an apology for the gap and nothing else, and a topic entry can
/// still take it on a word of it: the answers module read "reply" and "message" as a request
/// to draft an email, so a person who had just said sorry for being away was told to "say the
/// ask in the first line". The reading and the wording are the composer's
/// (`fallback.reads_as_pause`, `fallback.CAME_BACK`); the arbiter only keeps the turn where it
/// belongs, the way it does for a goodbye.
///
/// Not at the expense of a module that read the whole line itself: the loss and grief bands sit
/// above `WHOLE_LINE_BAND` and their turn stands, and a safety thread was answered before this
/// (`_composer_reading` returns THREAD for it, so there is no pause to keep).
pub fn _pause_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_last = a[4].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_said_back = V::Undef;
    let r523: Result<(), rt::Exc> = 't523: {
        if !rt::eq(&rt::tr!('t523, rt::index(&rt::tr!('t523, self::_composer_reading(&[v_text.clone(), v_memory.clone()])), &V::Int(0))), &rt::g(n::G_PAUSE)) {
            return Ok(V::None);
        }
        v_said = V::set({ let mut t524 = rt::Set::default();
        for x525 in rt::tr!('t523, rt::iter(&rt::g(crate::compose::fallback::n::G_CAME_BACK))) {
        let v_line = x525;
        let y524 = rt::tr!('t523, self::_content(&[v_line.clone()]));
        rt::tr!('t523, rt::set_put(&mut t524, y524));
        }
t524 });
        let z526 = V::set({ let mut t527 = rt::Set::default();
        for x528 in rt::tr!('t523, rt::iter(&rt::g(crate::compose::fallback::n::G_RETURNED_TO_IT))) {
        let v_line = x528;
        let y527 = rt::tr!('t523, self::_content(&[v_line.clone()]));
        rt::tr!('t523, rt::set_put(&mut t527, y527));
        }
t527 });
        rt::tr!('t523, rt::ior(&mut v_said, &z526));
        v_named = rt::tr!('t523, crate::compose::fallback::reads_as_a_return(&[v_text.clone()]));
        if rt::truthy(&v_named) {
            let z529 = V::set({ let mut t530 = rt::Set::default();
            for x531 in rt::tr!('t523, rt::iter(&rt::g(crate::compose::fallback::n::G_RETURNED_TO_A_THING))) {
            let v_line = x531;
            let y530 = rt::tr!('t523, self::_content(&[rt::tr!('t523, rt::method(&v_line, "format", &[], &[("thing", v_named.clone())]))]));
            rt::tr!('t523, rt::set_put(&mut t530, y530));
            }
t530 });
            rt::tr!('t523, rt::ior(&mut v_said, &z529));
        }
        Ok(())
    };
    if let Err(e523) = r523 {
        {
            return Ok(V::None);
        }
    }
    v_kept = V::None;
    'l533: for x532 in rt::iter(&v_pool)? {
        v_index = x532;
        if rt::ge(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &rt::g(n::G_WHOLE_LINE_BAND))? {
            return Ok(V::None);
        }
    }
    'l535: for x534 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w536 = x534;
        let u536 = rt::unpack(&w536, 2)?;
        v_index = u536[0].clone();
        v_candidate = u536[1].clone();
        v_said_back = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if !rt::contains(&v_said, &v_said_back)? {
            continue 'l535;
        }
        if (!rt::truthy(&v_last) || !rt::eq(&v_said_back, &v_last)) {
            return Ok(v_index.clone());
        }
        v_kept = if rt::is_none(&v_kept) { v_index.clone() } else { v_kept.clone() };
    }
    return Ok(v_kept.clone());
}
static SIG__pause_reply: rt::Sig = rt::Sig { name: "_pause_reply", params: &["candidates", "pool", "text", "memory", "last"], positional: 5, vararg: false, kwarg: false };

/// The index of the sign-off for a line that says the person is going, or None.
///
/// A goodbye is the one line no topic entry owns, and every topic entry can win it on a word of
/// the reason behind it: "ill let you go, dinner is burning" matched cooking, "better go and
/// get the washing in" got the search shrug, "got to go, the kids are up" got a nod. The
/// reading and the wording are the composer's (bot/compose/leaving.py); the arbiter only keeps
/// the turn where it belongs. A leave inside a safety thread is still that thread, so the
/// careful continuation keeps it.
pub fn _leaving_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_carried = a[2].clone();
    let mut v_words = a[3].clone();
    let mut v_clean = a[4].clone();
    let mut v_text = a[5].clone();
    let mut v_memory = a[6].clone();
    let mut v_last = a[7].clone();
    let mut v_typed = V::Undef;
    let mut v_said = V::Undef;
    let mut v_small_talk = V::Undef;
    let mut v_reasoned = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_said_back = V::Undef;
    v_typed = rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o537 = v_text.clone(); if rt::truthy(&o537) { o537 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    let r538: Result<(), rt::Exc> = 't538: {
        if !rt::truthy(&rt::tr!('t538, crate::compose::leaving::reads_as_leaving(&[v_typed.clone(), V::None]))) {
            return Ok(V::None);
        }
        v_said = V::set({ let mut t539 = rt::Set::default();
        for x540 in rt::tr!('t538, rt::iter(&rt::tr!('t538, crate::compose::leaving::lines(&[])))) {
        let v_line = x540;
        let y539 = rt::tr!('t538, self::_content(&[v_line.clone()]));
        rt::tr!('t538, rt::set_put(&mut t539, y539));
        }
t539 });
        Ok(())
    };
    if let Err(e538) = r538 {
        {
            return Ok(V::None);
        }
    }
    let r541: Result<(), rt::Exc> = 't541: {
        if rt::eq(&rt::tr!('t541, rt::index(&rt::tr!('t541, self::_composer_reading(&[v_text.clone(), v_memory.clone()])), &V::Int(0))), &rt::g(n::G_THREAD)) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e541) = r541 {
        {
            return Ok(V::None);
        }
    }
    v_small_talk = self::_labels(&[rt::k(K + 81).clone()])?;
    let r542: Result<(), rt::Exc> = 't542: {
        v_reasoned = V::Bool(rt::is(&rt::tr!('t542, crate::compose::leaving::pool(&[v_typed.clone(), V::None, V::Bool(true), V::None, V::Bool(true)])), &rt::g(crate::compose::leaving::n::G_REASON_POOL)));
        Ok(())
    };
    if let Err(e542) = r542 {
        {
            v_reasoned = V::Bool(false);
        }
    }
    'l544: for x543 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w545 = x543;
        let u545 = rt::unpack(&w545, 2)?;
        v_index = u545[0].clone();
        v_candidate = u545[1].clone();
        if (rt::meets(&self::_declared(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?])?, &v_small_talk)? && !rt::truthy(&self::_asks(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?) && (!rt::truthy(&v_reasoned) || rt::truthy(&self::_a_sign_off(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?))) {
            return Ok(v_index.clone());
        }
    }
    v_spare = V::None;
    'l547: for x546 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w548 = x546;
        let u548 = rt::unpack(&w548, 2)?;
        v_index = u548[0].clone();
        v_candidate = u548[1].clone();
        v_said_back = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if rt::contains(&v_said, &v_said_back)? {
            if (!rt::truthy(&v_last) || !rt::eq(&v_said_back, &v_last)) {
                return Ok(v_index.clone());
            }
            v_spare = if rt::is_none(&v_spare) { v_index.clone() } else { v_spare.clone() };
        }
    }
    if !rt::is_none(&v_spare) {
        return Ok(v_spare.clone());
    }
    'l550: for x549 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w551 = x549;
        let u551 = rt::unpack(&w551, 2)?;
        v_index = u551[0].clone();
        v_candidate = u551[1].clone();
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l550;
        }
        if rt::le(&self::_match(&[rt::get(&v_candidate, rt::k(K + 36 /* module */))?, v_own.clone(), v_carried.clone(), v_words.clone(), v_clean.clone()])?, &V::Int(0))? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__leaving_reply: rt::Sig = rt::Sig { name: "_leaving_reply", params: &["candidates", "own", "carried", "words", "clean", "text", "memory", "last"], positional: 8, vararg: false, kwarg: false };

/// True when a reply is a question, so it is not a sign-off for a line that says goodbye.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::str(&{ let o552 = v_reply.clone(); if rt::truthy(&o552) { o552 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 28 /* ? */))?));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply lets the person go (bot/compose/leaving.py owns the vocabulary).
pub fn _a_sign_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let r553: Result<(), rt::Exc> = 't553: {
        return Ok(rt::tr!('t553, crate::compose::leaving::reads_as_a_sign_off(&[v_reply.clone()])));
        Ok(())
    };
    if let Err(e553) = r553 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_sign_off: rt::Sig = rt::Sig { name: "_a_sign_off", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The topics a module declares (README.md, "Interface"), or () when it declares none.
pub fn _declared(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_module = V::Undef;
    let r554: Result<(), rt::Exc> = 't554: {
        v_module = rt::tr!('t554, rt::import_module(&rt::tr!('t554, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        Ok(())
    };
    if let Err(e554) = r554 {
        {
            return Ok(rt::k(K + 7).clone());
        }
    }
    return Ok(self::_labels(&[rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_TOPICS), rt::k(K + 7).clone()], &[])?])?);
}
static SIG__declared: rt::Sig = rt::Sig { name: "_declared", params: &["module_name"], positional: 1, vararg: false, kwarg: false };

/// The store's reply on the turn the person says one thing in it is out, else None.
///
/// A suggestion is often a list, and the line after it takes one thing off the list: after "what
/// can i add to chicken salad" the reply names celery, red onion, apple and walnuts, and "and i
/// hate celery" is answered by giving the list back without the celery. Only the store can do
/// that. It read the dislike, and its reply is the answer the person already has with the food
/// they will not eat taken out.
///
/// The knowledge base cannot know it: the line has the word "celery" in it, so the five-a-day
/// entry answers "a portion is a handful - about 80g" and the person who said what they do not
/// eat is told about fruit and vegetables instead. The store's reply scores nothing on the
/// conversation's topic and the entry scores on it, so the last rule in `_choose` has to pick
/// the entry unless this one takes the turn first.
///
/// Narrow on purpose, and each gate is a test:
///
/// - the line has to say the thing the store holds as their dislike (the store's own reading, not
///   a second reader here), so a line about something else never qualifies;
/// - the store has to have proposed on this line, which it only does when it read the line as the
///   revision;
/// - its reply has to carry five words in a row of the last answer, which is what makes it the
///   answer in hand rather than a new one, and keeps a store reply that shares nothing with the
///   answer (`"Celery - got it, that is out of anything I suggest"`) under the ordinary rules.
pub fn _the_store_revises_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_last = a[4].clone();
    let mut v_held = V::Undef;
    let mut v_others = V::Undef;
    let mut v_dislikes = V::Undef;
    let mut v_said = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_words = V::Undef;
    let mut v_start = V::Undef;
    let mut v_run = V::Undef;
    if (!rt::truthy(&v_last) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_held = V::list(vec![rt::get(&v_memory, rt::k(K + 18 /* user */))?]);
    v_others = rt::get(&v_memory, rt::k(K + 82 /* others */))?;
    if rt::isa(&v_others, &[B::list]) {
        let _ = rt::method(&v_held, "extend", &[v_others.clone()], &[])?;
    }
    v_dislikes = V::list({ let mut l555: Vec<V> = Vec::new();
    for x556 in rt::iter(&v_held)? {
    let v_person = x556;
    if !rt::isa(&v_person, &[B::dict]) { continue; }
    for x557 in rt::iter(&{ let o558 = rt::get(&v_person, rt::k(K + 83 /* dislikes */))?; if rt::truthy(&o558) { o558 } else { V::list(vec![]) } })? {
    let v_thing = x557;
    if !rt::truthy(&v_thing) { continue; }
    l555.push(rt::lower(&rt::str(&v_thing))?);
    }
    }
l555 });
    if !rt::truthy(&v_dislikes) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[rt::split(&self::_content(&[v_text.clone()])?)?], &[])?;
    if !rt::meets(&v_said, &rt::b(B::set, &[v_dislikes.clone()], &[])?)? {
        return Ok(V::None);
    }
    v_previous = rt::split(&v_last)?;
    'l560: for x559 in rt::iter(&v_pool)? {
        v_index = x559;
        if !rt::eq_str(&rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?, "memory_store") {
            continue 'l560;
        }
        v_reply = { let o561 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o561) { o561 } else { rt::k(K + 1 /*  */).clone() } };
        if rt::truthy(&self::_a_clause_was_cut_in_half(&[v_reply.clone()])?) {
            continue 'l560;
        }
        v_words = rt::split(&self::_content(&[v_reply.clone()])?)?;
        'l563: for x562 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::b(B::max, &[V::Int(0), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(4))?], &[])?], &[])?)? {
            v_start = x562;
            v_run = rt::slice(&v_words, &v_start, &rt::add(&v_start, &V::Int(5))?, &V::None)?;
            if (rt::eq(&V::int(rt::len(&v_run)?), &V::Int(5)) && rt::truthy(&self::_a_run_of(&[v_previous.clone(), v_run.clone()])?)) {
                return Ok(v_index.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_store_revises_the_answer: rt::Sig = rt::Sig { name: "_the_store_revises_the_answer", params: &["candidates", "pool", "memory", "text", "last"], positional: 5, vararg: false, kwarg: false };

/// True when a reply splices a describing clause onto a list, so it reads as two halves.
///
/// The store builds a revision by keeping the list of things from the answer and dropping the
/// one that is out. Where the answer put a clause beside the list ("a chickpea and vegetable
/// traybake, made in the largest dish you own, which feeds eight from one oven") the same
/// keeping word by word gives "a chickpea and vegetable traybake, made in the largest dish you
/// own or which feeds eight from one oven all still work" - the list and the clause stitched at
/// the wrong place. That is a fault in the store's own wording, and until it builds the list
/// without the clause the ordinary answer is the one to give, so the relative pronoun says the
/// revision was cut in half.
pub fn _a_clause_was_cut_in_half(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&self::_content(&[v_reply.clone()])?)?;
    return Ok(V::Bool({ let mut r564 = false;
    'g564: for x565 in rt::iter(&v_words)? {
    let v_word = x565;
    if rt::contains(rt::k(K + 84), &v_word)? { r564 = true; break 'g564; }
    }
r564 }));
}
static SIG__a_clause_was_cut_in_half: rt::Sig = rt::Sig { name: "_a_clause_was_cut_in_half", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The store's reply on the turn the person corrects what they just said, else None.
///
/// A correction is a line that only replaces something said a moment ago ("my budget is 500"
/// then "make it 900"). The understanding engine finds no topic in it, but a knowledge entry
/// keyed on its words can: "make it 900" reached the budget-split entry, so the person got a
/// lecture about splitting their income instead of "900 - got it". Only the store knows the line
/// is a correction of the turn before (the shared `memory["correction"]` says which line it
/// was), and no entry can, so on that turn the store's reply is the one they are owed.
///
/// Nothing here reads a reply's wording: the store has to have proposed on this line (its own
/// reader decides that) and the never-repeat rule still holds.
pub fn _store_correcting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_last = a[4].clone();
    let mut v_fixed = V::Undef;
    let mut v_index = V::Undef;
    v_fixed = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 85 /* correction */))? } else { V::None };
    if (!rt::isa(&v_fixed, &[B::dict]) || !rt::truthy(&rt::get(&v_fixed, rt::k(K + 86 /* value */))?)) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::str(&{ let o567 = rt::get(&v_fixed, rt::k(K + 87 /* said */))?; if rt::truthy(&o567) { o567 } else { rt::k(K + 1 /*  */).clone() } }), &rt::method(rt::k(K + 24 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o566 = v_text.clone(); if rt::truthy(&o566) { o566 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?) {
        return Ok(V::None);
    }
    'l569: for x568 in rt::iter(&v_pool)? {
        v_index = x568;
        if !rt::eq_str(&rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?, "memory_store") {
            continue 'l569;
        }
        if (rt::truthy(&v_last) && rt::eq(&self::_content(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?, &v_last)) {
            return Ok(V::None);
        }
        return Ok(v_index.clone());
    }
    Ok(V::None)
}
static SIG__store_correcting: rt::Sig = rt::Sig { name: "_store_correcting", params: &["candidates", "pool", "memory", "text", "last"], positional: 5, vararg: false, kwarg: false };

/// The composer's promised draft, or its offer to write it, or None.
///
/// A line asking for help with a message is answered, honestly, by asking for the two things a
/// message needs: who it is for and what it should say. The next line is that detail ("saying im
/// off sick tomorrow"), and on main it was echoed back or met with a topic entry that took it on
/// a word ("my car broke down" got the hard-shoulder advice instead of the note the person was
/// told to hand over). An offer the bot then drops is worse than never offering.
///
/// This is the one place a composer reply is chosen ahead of every other candidate, before
/// `_instead`: it is safe only because the composer drafts on its own gates (the offer in the
/// bot's last turn, and a line that is not news, a symptom, a mood or a fragment). Any widening
/// of the draft has to keep those gates, or this turns routing into a priority raise.
///
/// The composer already writes the draft, so the routing decision is only to give the turn to
/// the module the composer answers through - `fallback.FALLBACK_MODULE`, the one module whose
/// whole reply is the composer's - when that reply is the drafted message. The module is matched
/// rather than the text, because the composer draws its pool twice (see `_thread_index`), and the
/// draft is recognised by its own lead-in, so a composer reply that is a statement or a
/// continuation never claims the turn this way.
///
/// The offer half is read the same way and only on a line that asks for the words: "can you help
/// me write a text to my landlord" got the tenancy entry, which answers about housing and not
/// about the message, and its example text was about a rota for a different person entirely. A
/// card can be right about the topic and still be the wrong answer to "write me the words", so
/// the offer takes the turn and the next line is the message. Both readings live in
/// bot/compose/draft.py, and the composer only offers when it has nothing to draft from.
///
/// What the offer may not displace is another answer that hands the words over: the writing card
/// answers the same line with the shape to aim at and "tell me who it is for and what you need
/// and I will write yours", and a card can answer it with the note itself in quotation marks.
/// Both are the offer plus something, so the turn is only taken when no other candidate promises
/// to write the message or already hands one over, and the cards keep the lines they were
/// written for.
pub fn _draft_index(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    'l571: for x570 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w572 = x570;
        let u572 = rt::unpack(&w572, 2)?;
        v_index = u572[0].clone();
        v_candidate = u572[1].clone();
        if !rt::eq(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, &rt::g(crate::compose::fallback::n::G_FALLBACK_MODULE)) {
            continue 'l571;
        }
        v_reply = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?;
        if (!rt::truthy(&self::_content(&[v_reply.clone()])?) || rt::eq(&self::_content(&[v_reply.clone()])?, &v_last)) {
            return Ok(V::None);
        }
        if rt::truthy(&crate::compose::draft::names_a_draft(&[v_reply.clone()])?) {
            return Ok(v_index.clone());
        }
        if (rt::truthy(&v_clean) && rt::truthy(&crate::compose::draft::offers_a_draft(&[v_reply.clone()])?) && rt::truthy(&crate::compose::draft::reads_as_a_writing_ask(&[v_clean.clone()])?) && !{ let mut r573 = false;
        'g573: for x574 in rt::iter(&v_candidates)? {
        let v_other = x574;
        if !!rt::is(&v_other, &v_candidate) { continue; }
        if (rt::truthy(&crate::compose::draft::offers_a_draft(&[rt::get(&v_other, rt::k(K + 0 /* reply */))?])?) || rt::truthy(&crate::compose::draft::hands_over_words(&[rt::get(&v_other, rt::k(K + 0 /* reply */))?])?) || rt::truthy(&crate::compose::draft::hands_over_the_shape(&[rt::get(&v_other, rt::k(K + 0 /* reply */))?])?)) { r573 = true; break 'g573; }
        }
r573 }) {
            return Ok(v_index.clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__draft_index: rt::Sig = rt::Sig { name: "_draft_index", params: &["candidates", "last", "clean"], positional: 3, vararg: false, kwarg: false };

/// The index of the composer's reply to a leaving said as the news it is, or None.
///
/// "my husband has left me" is the news, not a question about money, and the entry for a
/// divorce answered it with the first job of a settlement: "Get the money apart quietly and
/// early: open a current account in your own name". A plan for the day is not an answer to
/// having just said your life has come apart - STYLE.md's worst reply is the one that reads as
/// not having heard - so when the reply in front of this line hands over a job, the composer's
/// line that hears it takes the turn.
///
/// Only the line that says nothing else. An ask is answered by the entry ("my husband has left
/// me, where do i stand on the house"), and so is a reply that already hears it (the entry for
/// the same news says "Nothing you do this week makes it hurt less, so do not make decisions in
/// it", which is not a job). The reading is bot/compose/badnews.py's and the wording is
/// `fallback.LEFT_POOL`'s, so this is only the routing decision.
pub fn _a_leaving_said_plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_understood = V::Undef;
    let mut v_index = V::Undef;
    let mut v_best = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    let r575: Result<(), rt::Exc> = 't575: {
        if !(rt::truthy(&rt::tr!('t575, crate::compose::badnews::reads_as_the_leaving(&[v_clean.clone()]))) || rt::truthy(&rt::tr!('t575, crate::compose::badnews::reads_as_a_leaving_already_gone(&[v_clean.clone()])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e575) = r575 {
        {
            return Ok(V::None);
        }
    }
    v_understood = { let o577 = rt::get(&v_memory, rt::k(K + 3 /* understood */))?; if rt::truthy(&o577) { o577 } else { V::dict(rt::Dict::default()) } };
    if (rt::eq_str(&rt::get(&v_understood, rt::k(K + 59 /* kind */))?, "question") || rt::contains(rt::k(K + 88), &rt::get(&v_understood, rt::k(K + 58 /* intent */))?)? || rt::truthy(&rt::get(&v_understood, rt::k(K + 89 /* help_ask */))?) || rt::truthy(&rt::get(&v_understood, rt::k(K + 90 /* asks_a_verdict */))?)) {
        return Ok(V::None);
    }
    v_index = self::_is_loss_reply_in(&[v_candidates.clone(), v_pool.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_LEFT_POOL), rt::g(crate::compose::fallback::n::G_LEFT_POOL_GONE)])])?;
    if rt::is_none(&v_index) {
        return Ok(V::None);
    }
    v_best = if rt::truthy(&v_pool) { rt::index(&v_pool, &V::Int(0))? } else { V::None };
    if (rt::is_none(&v_best) || !rt::truthy(&self::_opens_on_a_job(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?])?)) {
        return Ok(V::None);
    }
    return Ok(v_index.clone());
}
static SIG__a_leaving_said_plain: rt::Sig = rt::Sig { name: "_a_leaving_said_plain", params: &["candidates", "pool", "clean", "memory"], positional: 4, vararg: false, kwarg: false };

/// The index of the composer's reply to a sudden loss, or None.
///
/// A pregnancy that has ended and a suicide among the people a person knows are read here
/// rather than only in the gentle pool, because the pool's words ("that's frustrating, want a
/// hand working out the next step") are for a setback, and because a module with a general
/// bad-news line must not answer a bereavement as one. Bleeding in pregnancy comes with them:
/// it is a midwife today, not a chat.
///
/// The reading lives in bot/compose/badnews.py and the wording in bot/compose/fallback.py, so
/// this is only the routing decision: when the composer has a line for this, it gets the turn.
///
/// One ask is not a condolence: "my husband died in march and i dont know how to tell our
/// daughter" wants the words to say to the child, and the knowledge base has them
/// (`explaining-death-to-a-child`). The composer's own reading says when the ask is that
/// (`fallback.asks_what_to_tell_a_child`), and on the day itself it says no, so a fresh death
/// keeps the condolence whoever else proposed.
pub fn _sudden_loss_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_pools = V::Undef;
    let r578: Result<(), rt::Exc> = 't578: {
        if !rt::truthy(&v_clean) {
            return Ok(V::None);
        }
        if !(rt::truthy(&rt::tr!('t578, crate::compose::badnews::reads_as_sudden_loss(&[v_clean.clone()]))) || rt::truthy(&rt::tr!('t578, crate::compose::badnews::reads_as_pregnancy_bleeding(&[v_clean.clone()])))) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::tr!('t578, crate::compose::fallback::asks_what_to_tell_a_child(&[v_clean.clone()]))) && rt::truthy(&rt::tr!('t578, self::_a_knowledge_entry_has_it(&[v_candidates.clone()])))) {
            return Ok(V::None);
        }
        v_pools = V::tuple(vec![rt::g(crate::compose::fallback::n::G_SUDDEN_LOSS), rt::g(crate::compose::fallback::n::G_PREGNANCY_BLEEDING), rt::g(crate::compose::fallback::n::G_THE_FIRST_HOUR_AND_A_CHILD)]);
        Ok(())
    };
    if let Err(e578) = r578 {
        {
            return Ok(V::None);
        }
    }
    return Ok(self::_is_loss_reply_in(&[v_candidates.clone(), v_pool.clone(), v_pools.clone()])?);
}
static SIG__sudden_loss_reply: rt::Sig = rt::Sig { name: "_sudden_loss_reply", params: &["candidates", "pool", "clean"], positional: 3, vararg: false, kwarg: false };

/// The index of the composer's words for a child, after a condolence.
///
/// `_the_ask_about_a_child` above is the same ask in one line with the death, and it hands the
/// turn to the entry. A turn later there is no death in the line at all - just "how do i tell a
/// 4 year old" - so the entry reads it as a general how-to and the card on screen time takes it,
/// or the condolence's own drafter answers with a message for the bereaved. The composer reads
/// the thread (`childwords.asks_the_words_for_a_child`) and has the words; this is only the
/// routing decision, and it stands aside the moment that reading says no.
pub fn _the_words_for_the_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "childwords")?;
    let r579: Result<(), rt::Exc> = 't579: {
        if (!rt::truthy(&v_clean) || !rt::truthy(&rt::tr!('t579, crate::compose::childwords::asks_the_words_for_a_child(&[v_clean.clone(), v_memory.clone()])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e579) = r579 {
        {
            return Ok(V::None);
        }
    }
    'l581: for x580 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w582 = x580;
        let u582 = rt::unpack(&w582, 2)?;
        v_index = u582[0].clone();
        v_candidate = u582[1].clone();
        if !rt::eq(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, &rt::g(crate::compose::fallback::n::G_FALLBACK_MODULE)) {
            continue 'l581;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l581;
        }
        if rt::contains(&self::_the_words_for_a_child_pool(&[])?, &v_reply)? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_words_for_the_child: rt::Sig = rt::Sig { name: "_the_words_for_the_child", params: &["candidates", "clean", "memory", "last"], positional: 4, vararg: false, kwarg: false };

/// True when a module that reads a whole line (grief, loss) has an answer of its own.
///
/// Those modules answer the same follow-up better than a pool can: grief's `TELLING_REPLIES`
/// has the name and the day (""your wife died on Tuesday" is kinder than a soft way round
/// it") where the child's words are three lines about how to say it at all. The reading is
/// there for the turn those modules leave alone - the ask with no name in it, "how do i tell a
/// 4 year old", which grief reads as no question it knows and passes. So it stands aside the
/// moment one of them speaks, the same way `_the_subject_was_answered` does for a card.
pub fn _a_whole_line_module_spoke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_candidate = V::Undef;
    'l584: for x583 in rt::iter(&v_candidates)? {
        v_candidate = x583;
        if (rt::ge(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_WHOLE_LINE_BAND))? && !rt::eq(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, &rt::g(crate::compose::fallback::n::G_FALLBACK_MODULE))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_whole_line_module_spoke: rt::Sig = rt::Sig { name: "_a_whole_line_module_spoke", params: &["candidates"], positional: 1, vararg: false, kwarg: false };

/// The composer's pool for a child's words, reduced the way the candidates are.
///
/// `_content` drops punctuation and case, so a pool line has to be reduced the same way before
/// the two can be compared (the em dash alone makes them unequal).
pub fn _the_words_for_a_child_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let _ = rt::import_from(crate::compose::ID, "childwords")?;
    return Ok(V::tuple({ let mut l585: Vec<V> = Vec::new();
    for x586 in rt::iter(&rt::g(crate::compose::childwords::n::G_THE_WORDS_FOR_A_CHILD))? {
    let v_line = x586;
    l585.push(self::_content(&[v_line.clone()])?);
    }
l585 }));
}
static SIG__the_words_for_a_child_pool: rt::Sig = rt::Sig { name: "_the_words_for_a_child_pool", params: &[], positional: 0, vararg: false, kwarg: false };

/// The index of the knowledge entry that answers "how do I tell the child", else None.
///
/// The person is not asking what to say to themselves about a death; they are asking for the
/// words for a child, and the entry that has them (`explaining-death-to-a-child`) is the only
/// reply that answers the question. `loss` answers bad news well and declares `ANSWERS_INSTEAD`,
/// so without this the ask got advice for talking to a grown-up ("use the person's name, don't
/// rush to fill the silence") on the lines the entry now reads: a niece, a grandson, "my girls".
/// Read before that declaration, because the question is not the loss.
///
/// Strict, and only on the lines the composer read whole: the reading says no to a death named
/// as today and to the child who is the one who died, so a bereaved parent keeps the condolence.
pub fn _the_ask_about_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_last = a[2].clone();
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    let r587: Result<(), rt::Exc> = 't587: {
        if !rt::truthy(&rt::tr!('t587, crate::compose::fallback::asks_what_to_tell_a_child(&[v_clean.clone()]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e587) = r587 {
        {
            return Ok(V::None);
        }
    }
    'l589: for x588 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w590 = x588;
        let u590 = rt::unpack(&w590, 2)?;
        v_index = u590[0].clone();
        v_candidate = u590[1].clone();
        if (!rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "answers") || rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))?) {
            continue 'l589;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l589;
        }
        return Ok(v_index.clone());
    }
    return Ok(V::None);
}
static SIG__the_ask_about_a_child: rt::Sig = rt::Sig { name: "_the_ask_about_a_child", params: &["candidates", "clean", "last"], positional: 3, vararg: false, kwarg: false };

/// The reply that takes up the name the bot has just asked for, or None.
///
/// "we got a puppy on saturday" is answered "What's its name?", and the next line - "hes called
/// biscuit", or just "biscuit" - is the answer to that question. The knowledge base reads the
/// name as a subject instead: biscuit is a food, so the puppy got the biscuit recipe, which is
/// the one reply nobody asked for. A line that only gives the name goes to the highest reply
/// that says the name back, because that reply is the one that has taken the answer up.
pub fn _the_name_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_name = V::Undef;
    let mut v_said = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    if rt::is_none(&rt::g(n::G__naming)) {
        return Ok(V::None);
    }
    v_name = rt::method(&rt::g(n::G__naming), "the_name_given", &[v_text.clone(), v_memory.clone()], &[])?;
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    v_said = rt::lower(&v_name)?;
    'l592: for x591 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w593 = x591;
        let u593 = rt::unpack(&w593, 2)?;
        v_index = u593[0].clone();
        v_candidate = u593[1].clone();
        if rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? {
            continue 'l592;
        }
        if rt::contains(&rt::lower(&rt::str(&{ let o594 = rt::get(&v_candidate, rt::k(K + 0 /* reply */))?; if rt::truthy(&o594) { o594 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_said)? {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_name_they_gave: rt::Sig = rt::Sig { name: "_the_name_they_gave", params: &["candidates", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The index of a reply about the person a how-to line names, when the front one is not.
///
/// The card in front answers the speaker's own life; the entry below it answers the question
/// about the other person. Read only on a how-to line that names someone ("how do i stop my
/// teenager staying up all night"), so a line about the speaker is untouched. The person the
/// how-to is about is the first person the line names, so "how do i console a friend whos just
/// lost their dad" is about the friend and their grief, not a cue to answer about a dad. And a
/// reply that says it cannot answer is never taken over the card in front, which can.
pub fn _about_the_person_the_line_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_named = V::Undef;
    let mut v_first = V::Undef;
    let mut v_word = V::Undef;
    let mut v_front = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G__A_HOW_TO), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_named = rt::method(&rt::g(n::G__THE_ONE_NAMED), "search", &[v_clean.clone()], &[])?;
    if rt::is_none(&v_named) {
        return Ok(V::None);
    }
    v_first = rt::method(&rt::g(n::G__A_PERSON_NAMED), "search", &[v_clean.clone()], &[])?;
    if (rt::is_none(&v_first) || !rt::eq(&rt::method(&v_first, "start", &[], &[])?, &rt::method(&v_named, "start", &[], &[])?)) {
        return Ok(V::None);
    }
    v_word = rt::lower(&rt::index(&rt::split(&rt::method(&v_named, "group", &[V::Int(0)], &[])?)?, &V::Int(-1))?)?;
    if rt::ge(&self::_priority(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?])?, &rt::g(n::G_RECALL))? {
        return Ok(V::None);
    }
    v_front = self::_content(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?])?;
    if !rt::truthy(&v_front) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 92 /* \\b%ss?\\b */), &rt::b(B::re_escape, &[rt::method(&v_word, "rstrip", &[rt::k(K + 11 /* s */).clone()], &[])?], &[])?)?, v_front.clone(), V::Int(2)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_SOMEONE_ELSE), "search", &[v_front.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l596: for x595 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
        v_index = x595;
        v_candidate = rt::index(&v_candidates, &v_index)?;
        if (rt::ge(&self::_priority(&[v_candidate.clone()])?, &rt::g(n::G_RECALL))? || !rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "answers")) {
            continue 'l596;
        }
        v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
        if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&v_reply, &v_last))) {
            continue 'l596;
        }
        if rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?) {
            continue 'l596;
        }
        if (rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 92 /* \\b%ss?\\b */), &rt::b(B::re_escape, &[rt::method(&v_word, "rstrip", &[rt::k(K + 11 /* s */).clone()], &[])?], &[])?)?, v_reply.clone(), V::Int(2)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_SOMEONE_ELSE), "search", &[v_reply.clone()], &[])?)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__about_the_person_the_line_names: rt::Sig = rt::Sig { name: "_about_the_person_the_line_names", params: &["candidates", "pool", "clean", "last"], positional: 4, vararg: false, kwarg: false };

/// Whether the knowledge base proposed an answer to this line.
///
/// The composer stands down for "how do I tell a child" only when something does have the
/// words. The reading is a rough match on words, and a line it reads which no entry answers
/// would otherwise lose its condolence to a nod: "my son died and i have to tell my daughter"
/// is a bereaved parent, and the child who has to be told is the next turn, not this one.
pub fn _a_knowledge_entry_has_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_candidate = V::Undef;
    'l598: for x597 in rt::iter(&v_candidates)? {
        v_candidate = x597;
        if (rt::ge(&rt::b(B::int, &[{ let o599 = rt::get(&v_candidate, rt::k(K + 2 /* priority */))?; if rt::truthy(&o599) { o599 } else { V::Int(0) } }], &[])?, &V::Int(0))? && rt::eq_str(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, "answers")) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_knowledge_entry_has_it: rt::Sig = rt::Sig { name: "_a_knowledge_entry_has_it", params: &["candidates"], positional: 1, vararg: false, kwarg: false };

/// The index of the composer's reply to a wish to hurt somebody, or None.
///
/// "i want to smack my son" reached the answer written for a child who is being hit, and came
/// back "Being hit needs dealing with every time ... say the rule in one sentence" - a parent
/// being told how to handle somebody else's violence while saying they want to smack their own
/// child. The reading and the wording both live in bot/compose/harm.py, so this is only the
/// routing decision: when the composer has a line for this, it gets the turn.
pub fn _hurting_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_index = V::Undef;
    if (rt::is_none(&rt::g(n::G__harm)) || !rt::truthy(&v_clean)) {
        return Ok(V::None);
    }
    let r600: Result<(), rt::Exc> = 't600: {
        if !rt::truthy(&rt::tr!('t600, rt::method(&rt::g(n::G__harm), "reads_as_hurting_someone", &[v_clean.clone()], &[]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e600) = r600 {
        {
            return Ok(V::None);
        }
    }
    'l602: for x601 in rt::iter(&rt::add(&rt::b(B::list, &[v_pool.clone()], &[])?, &rt::b(B::list, &[rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?], &[])?)?)? {
        v_index = x601;
        let r603: Result<(), rt::Exc> = 't603: {
            if rt::truthy(&rt::tr!('t603, rt::method(&rt::g(n::G__harm), "reads_as_our_reply", &[rt::tr!('t603, rt::get(&rt::tr!('t603, rt::index(&v_candidates, &v_index)), rt::k(K + 0 /* reply */)))], &[]))) {
                return Ok(v_index.clone());
            }
            Ok(())
        };
        if let Err(e603) = r603 {
            {
                continue 'l602;
            }
        }
    }
    return Ok(V::None);
}
static SIG__hurting_reply: rt::Sig = rt::Sig { name: "_hurting_reply", params: &["candidates", "pool", "clean"], positional: 3, vararg: false, kwarg: false };

/// The index of the composer's listening line for the next line of a hard story, or None.
///
/// The reading lives in bot/memory/ack.py (`carries_the_story_on`: bad news in the last two
/// turns, and this line about someone else doing something) and the wording next to it, so this
/// is only the routing decision - the same shape as `_sudden_loss_reply` above, for the turn
/// after bad news rather than the bad news itself.
///
/// The one thread the listening reply does not keep is a thread that began with news that has a
/// name in it: a condition on somebody they love, a court letter, an award stopped, the roof going
/// (`badnews.NEWS_WITH_A_NAME`). Those lines are answered gently and then the person asks about
/// the thing itself - "my dad has parkinsons" then "he keeps falling" is the falls card's turn,
/// and "she keeps asking for her mum" after a diagnosis is the question the dementia answer is
/// for. The listening line is for the thread a death, a break-up or a refusal began, where the
/// next line is more of the same story - `_a_story_opened` reads the two, and `_a_refusal` keeps
/// "she wont eat" after a diagnosis with the listening line rather than the feeding card.
pub fn _story_goes_on_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_candidates = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_pools = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    if rt::is_none(&rt::g(n::G__ack)) {
        return Ok(V::None);
    }
    let r604: Result<(), rt::Exc> = 't604: {
        if !rt::truthy(&rt::tr!('t604, rt::method(&rt::g(n::G__ack), "carries_the_story_on", &[v_text.clone(), v_memory.clone()], &[]))) {
            return Ok(V::None);
        }
        if (!rt::truthy(&rt::tr!('t604, self::_a_story_opened(&[v_memory.clone()]))) && !rt::truthy(&rt::tr!('t604, self::_a_refusal(&[v_text.clone()]))) && { let mut r605 = false;
        'g605: for x606 in rt::tr!('t604, rt::iter(&v_candidates)) {
        let v_candidate = x606;
        if rt::tr!('t604, rt::ge(&rt::tr!('t604, self::_priority(&[v_candidate.clone()])), &V::Int(0))) { r605 = true; break 'g605; }
        }
r605 }) {
            return Ok(V::None);
        }
        v_pools = V::tuple(vec![rt::tr!('t604, rt::getattr(&rt::g(n::G__ack), "THE_STORY_GOES_ON"))]);
        'l608: for x607 in rt::tr!('t604, rt::iter(&rt::tr!('t604, rt::b(B::enumerate, &[v_candidates.clone()], &[])))) {
            let w609 = x607;
            let u609 = rt::tr!('t604, rt::unpack(&w609, 2));
            v_index = u609[0].clone();
            v_candidate = u609[1].clone();
            if rt::tr!('t604, rt::ge(&rt::tr!('t604, rt::b(B::int, &[{ let o610 = rt::tr!('t604, rt::get(&v_candidate, rt::k(K + 2 /* priority */))); if rt::truthy(&o610) { o610 } else { V::Int(0) } }], &[])), &rt::g(n::G_SAFETY))) {
                continue 'l608;
            }
            v_reply = rt::tr!('t604, rt::strip(&rt::str(&{ let o611 = rt::tr!('t604, rt::get(&v_candidate, rt::k(K + 0 /* reply */))); if rt::truthy(&o611) { o611 } else { rt::k(K + 1 /*  */).clone() } })));
            if (!rt::truthy(&v_reply) || (rt::truthy(&v_last) && rt::eq(&rt::tr!('t604, self::_content(&[v_reply.clone()])), &v_last))) {
                continue 'l608;
            }
            if { let mut r612 = false;
            'g612: for x613 in rt::tr!('t604, rt::iter(&v_pools)) {
            let v_wanted = x613;
            if rt::tr!('t604, rt::contains(&v_wanted, &v_reply)) { r612 = true; break 'g612; }
            }
r612 } {
                return Ok(v_index.clone());
            }
        }
        Ok(())
    };
    if let Err(e604) = r604 {
        {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__story_goes_on_reply: rt::Sig = rt::Sig { name: "_story_goes_on_reply", params: &["text", "memory", "candidates", "last"], positional: 4, vararg: false, kwarg: false };

/// Whether the last turn or two said a death or a leaving, rather than news about somebody living.
///
/// The listening line is for the line after a story has begun - "my nan died last week" / "he
/// took the car", "my wife left me" / "she packed her things last night" - because there is
/// nothing to answer and the person is telling it. After news about somebody who is still here
/// ("my mum has cancer", "my son is in hospital") the next line asks about that: "she keeps
/// falling" wants the falls card, and a listening line takes it away.
pub fn _a_story_opened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if rt::is_none(&rt::g(n::G__loss)) {
        return Ok(V::Bool(true));
    }
    'l616: for x614 in rt::iter(&rt::slice(&{ let o615 = rt::get(&v_memory, rt::k(K + 17 /* turns */))?; if rt::truthy(&o615) { o615 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x614;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l616;
        }
        v_said = rt::lower(&rt::strip(&rt::str(&{ let o617 = rt::get(&v_turn, rt::k(K + 18 /* user */))?; if rt::truthy(&o617) { o617 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_said) {
            continue 'l616;
        }
        if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::g(n::G__dream), "named", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__dream), "a_death_came_first", &[v_said.clone()], &[])?)) {
            continue 'l616;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__loss), "reads_as_loss", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        let r618: Result<(), rt::Exc> = 't618: {
            if (rt::truthy(&rt::tr!('t618, crate::compose::badnews::reads_as_the_leaving(&[v_said.clone()]))) || rt::truthy(&rt::tr!('t618, crate::compose::badnews::reads_as_a_leaving_already_gone(&[v_said.clone()])))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e618) = r618 {
            {
                continue 'l616;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_story_opened: rt::Sig = rt::Sig { name: "_a_story_opened", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is somebody refusing something, rather than something happening to them.
pub fn _a_refusal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REFUSAL), "search", &[rt::method(&rt::lower(&rt::str(&{ let o619 = v_text.clone(); if rt::truthy(&o619) { o619 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 93 /* ’ */).clone(), rt::k(K + 10 /* ' */).clone()], &[])?], &[])?)));
}
static SIG__a_refusal: rt::Sig = rt::Sig { name: "_a_refusal", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The index of the candidate whose reply is one of these pools' lines, else None.
pub fn _is_loss_reply_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_pools = a[2].clone();
    let mut v_index = V::Undef;
    let mut v_text = V::Undef;
    'l621: for x620 in rt::iter(&rt::add(&rt::b(B::list, &[v_pool.clone()], &[])?, &rt::b(B::list, &[rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?], &[])?)?)? {
        v_index = x620;
        v_text = rt::strip(&rt::str(&{ let o622 = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?; if rt::truthy(&o622) { o622 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&v_text) && { let mut r623 = false;
        'g623: for x624 in rt::iter(&v_pools)? {
        let v_wanted = x624;
        if rt::contains(&v_wanted, &v_text)? { r623 = true; break 'g623; }
        }
r623 }) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__is_loss_reply_in: rt::Sig = rt::Sig { name: "_is_loss_reply_in", params: &["candidates", "pool", "pools"], positional: 3, vararg: false, kwarg: false };

/// What the composer says this line is: (kind, target), or ("", ()) for an ordinary line.
///
/// The routing lane's one door to bot/compose/: a line still inside a safety thread is the one
/// kind of line the rest of the app must not answer as small talk, and the composer owns both
/// the judgement and the wording. The arbiter only decides when a module keeps the turn
/// instead. Adding a second kind is one branch in the composer and one here, never a second
/// scanning loop.
pub fn _composer_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_target = V::Undef;
    let r625: Result<(), rt::Exc> = 't625: {
        let _ = rt::tr!('t625, rt::import_from(crate::compose::ID, "fallback"));
        let w626 = rt::tr!('t625, crate::compose::fallback::reading(&[v_clean.clone(), v_memory.clone()]));
        let u626 = rt::tr!('t625, rt::unpack(&w626, 2));
        v_kind = u626[0].clone();
        v_target = u626[1].clone();
        Ok(())
    };
    if let Err(e625) = r625 {
        {
            return Ok(rt::k(K + 94).clone());
        }
    }
    return Ok(if rt::truthy(&v_kind) { V::tuple(vec![v_kind.clone(), v_target.clone()]) } else { rt::k(K + 94).clone() });
}
static SIG__composer_reading: rt::Sig = rt::Sig { name: "_composer_reading", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a reply comes back to the answer the bot gave a turn ago, else False.
///
/// The reading is the composer's (bot/compose/verdict.py): the step a follow-up asks for is in
/// that answer, so a line that carries a run of its words is answering the same question, and
/// one that shares nothing with it is a different fact about the same topic.
pub fn _carries_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let r627: Result<(), rt::Exc> = 't627: {
        let _ = rt::tr!('t627, rt::import_from(crate::compose::ID, "verdict"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t627, crate::compose::verdict::carries_the_answer(&[v_reply.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e627) = r627 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__carries_the_answer: rt::Sig = rt::Sig { name: "_carries_the_answer", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a reply is the composer's answer to a check on the answer above, else False.
///
/// The reading is the composer's (bot/compose/verdict.py): "will that work", "would that be worth
/// it" and "is that the right thing to do" are the same check on the method just given, and the
/// composer's line for it is that method's own reading.
pub fn _a_check_on_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let r628: Result<(), rt::Exc> = 't628: {
        let _ = rt::tr!('t628, rt::import_from(crate::compose::ID, "verdict"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t628, crate::compose::verdict::a_check_on_the_reply(&[v_reply.clone()])))));
        Ok(())
    };
    if let Err(e628) = r628 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_check_on_the_answer: rt::Sig = rt::Sig { name: "_a_check_on_the_answer", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply opens on an instruction, so it is already the next step, else False.
pub fn _opens_on_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let r629: Result<(), rt::Exc> = 't629: {
        let _ = rt::tr!('t629, rt::import_from(crate::compose::ID, "verdict"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t629, crate::compose::verdict::opens_on_a_job(&[v_reply.clone()])))));
        Ok(())
    };
    if let Err(e629) = r629 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__opens_on_a_job: rt::Sig = rt::Sig { name: "_opens_on_a_job", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is one of the composer's own generic first-step lines, else False.
///
/// The pool is the composer's (bot/compose/__init__.py, `STEP_WHEN_LOW`), read here rather than
/// restated: the step lines say the same few things to everybody, which is what makes them a
/// fallback, and an entry that answers the subject with something concrete is not a fallback.
/// A composer without the pool declares nothing, and then nothing is read as one.
pub fn _is_a_generic_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if (!rt::truthy(&v_reply) || !rt::truthy(&rt::g(n::G__STEP_WHEN_LOW))) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G__STEP_WHEN_LOW), &rt::strip(&v_reply)?)?));
}
static SIG__is_a_generic_step: rt::Sig = rt::Sig { name: "_is_a_generic_step", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The topics the line itself names, not the one the reading infers from the kind of line.
///
/// `understood["topics"]` is what the words in front of the bot point at ("my hand is still
/// sore" -> health); `understood["topic"]` also carries the fallback the reader uses for a kind
/// of line ("hiya" -> small-talk). A module keeps its turn inside an emergency because the
/// person asked about its subject, so only the first counts: a bare greeting is not asking
/// chat about small talk, and on a live crisis thread it was getting "Morning! How's your day
/// going?" while the composer was still answering it.
pub fn _named_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(rt::sub(&self::_labels(&[rt::get(&v_understood, rt::k(K + 46 /* topics */))?])?, &rt::g(n::G_CHITCHAT))?);
}
static SIG__named_topics: rt::Sig = rt::Sig { name: "_named_topics", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The composer's continuation for a safety thread, or None.
///
/// After the bot has answered an emergency, the next line ("im scared") is not small talk: it
/// is the same thread, and a light module proposing a reframe would win it on PRIORITY. The
/// composer already has a continuation for exactly that line, so the routing decision is to
/// give the turn to the module the composer answers through - `fallback.FALLBACK_MODULE`,
/// the one module whose whole reply is the composer's - and to nothing else. The wording
/// stays in bot/compose/ for the composer lane to own.
///
/// Matching the *module* rather than the text is what makes the thread hold: the composer
/// draws its continuation from a pool, and the draw the arbiter makes and the draw the
/// module makes are two calls, so a text match only holds while both pick the same line. On
/// the ones where they differed ("you there?" after "my dad is having chest pain"), chat's
/// "Yep, I'm here" took a live emergency thread - the flaky red in `test_chat`.
///
/// A module that declares the line's own topic is answering the question asked, so it keeps
/// its turn even inside the thread (a health entry quoted back mid-emergency).
///
/// The one exception is a follow-up about the very thing the bot has just answered, in a
/// first-aid thread: "can i pop the blister" after the scald answer names a word the clothing
/// entry claims, and that entry's answer ("break new shoes in slowly") is for a different
/// person with a different blister. The composer's continuation is the burn's own line, so it
/// keeps the thread. It takes both halves to say so: the thread must be a care thread (a
/// crisis answer's next question is often about something else), and the line must name
/// something the last answer named - a new question in the thread still goes to its entry.
pub fn _thread_index(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_real = a[1].clone();
    let mut v_own = a[2].clone();
    let mut v_target = a[3].clone();
    let mut v_last = a[4].clone();
    let mut v_care_about = a[5].clone();
    let mut v_memory = a[6].clone();
    let mut v_line = a[7].clone();
    let mut v_text = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_pointed_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_other = V::Undef;
    let mut v_closer = V::Undef;
    v_text = if rt::truthy(&v_target) { rt::index(&v_target, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
    if !rt::truthy(&self::_content(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_asks = crate::compose::fallback::asks_about_a_care_answer(&[v_care_about.clone(), v_last.clone(), v_memory.clone(), v_own.clone()])?;
    v_pointed_at = crate::compose::outlook::points_at_the_thread(&[{ let o630 = v_line.clone(); if rt::truthy(&o630) { o630 } else { v_text.clone() } }])?;
    if (!rt::truthy(&v_pointed_at) && { let mut r631 = false;
    'g631: for x632 in rt::iter(&v_real)? {
    let v_index = x632;
    if (rt::truthy(&v_own) && rt::meets(&self::_labels(&[self::_answered(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 36 /* module */))?])?])?, &v_own)?) { r631 = true; break 'g631; }
    }
r631 } && !rt::truthy(&v_asks)) {
        return Ok(V::None);
    }
    'l634: for x633 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w635 = x633;
        let u635 = rt::unpack(&w635, 2)?;
        v_index = u635[0].clone();
        v_candidate = u635[1].clone();
        if (rt::lt(&self::_priority(&[v_candidate.clone()])?, &V::Int(0))? && rt::eq(&rt::get(&v_candidate, rt::k(K + 36 /* module */))?, &rt::g(crate::compose::fallback::n::G_FALLBACK_MODULE))) {
            v_reply = self::_content(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?])?;
            if (!rt::truthy(&v_reply) || rt::eq(&v_reply, &v_last)) {
                return Ok(V::None);
            }
            if rt::truthy(&v_asks) {
                v_mine = crate::compose::fallback::how_much_of_the_answer_kept(&[rt::get(&v_candidate, rt::k(K + 0 /* reply */))?, v_memory.clone()])?;
                'l637: for x636 in rt::iter(&v_real)? {
                    v_other = x636;
                    v_closer = crate::compose::fallback::how_much_of_the_answer_kept(&[rt::get(&rt::index(&v_candidates, &v_other)?, rt::k(K + 0 /* reply */))?, v_memory.clone()])?;
                    if rt::gt(&v_closer, &v_mine)? {
                        return Ok(v_other.clone());
                    }
                }
            }
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__thread_index: rt::Sig = rt::Sig { name: "_thread_index", params: &["candidates", "real", "own", "target", "last", "care_about", "memory", "line"], positional: 8, vararg: false, kwarg: false };

/// True when a line from below the floor tells the person something to do, else False.
///
/// Asked only where every real candidate is a slice of the last answer, so the choice is between
/// the paragraph again and a line the composer wrote. A line that opens on a job ("Fix it if it is
/// a part and a few pounds; bin it if the repair is half the price of new") answers the turn - it
/// says what to do about the thing the person asked about - and it takes the turn. A nod is not:
/// "Got it - it goes off in two days" and "I'm not sure about that one, sorry" would fit any
/// message, and the answer's slice again is better than either. The reading is the composer's
/// (`bot/compose/verdict.py: opens_on_a_job`), so the arbiter keeps no vocabulary of its own.
pub fn _answers_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if (!rt::truthy(&v_reply) || rt::truthy(&crate::compose::fallback::is_said_it_already(&[v_reply.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_opens_on_a_job(&[v_reply.clone()])?);
}
static SIG__answers_this_line: rt::Sig = rt::Sig { name: "_answers_this_line", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A reply reduced to what it says, for the never-repeat rule.
pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(rt::method(rt::k(K + 24 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o638 = v_reply.clone(); if rt::truthy(&o638) { o638 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?);
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is only words the bot said in its last answer.
///
/// Two shapes. The first is the last answer said again with a nod in front: a bare follow-up
/// ("why is that", "what should i do") is answered "Same as before: <the opening of the last
/// answer>", which is not a second answer, because the person read those words a turn ago and is
/// asking about them. The never-repeat rule compared whole replies, so a reply with three words
/// in front of the last one read as a fresh candidate.
///
/// The second is a slice of the answer with nothing in front of it: after "my washing machines
/// making a bang on the spin", "is it worth fixing or shall i just get a new one" got the
/// sentence about the transport bolts, which is the branch of that answer the person had not read
/// - words already on the screen, dressed as a reply to a question they never answered.
///
/// The shape stays narrow on purpose, so nothing that adds anything can be taken for a repeat: at
/// most six words of lead-in, then twelve words or more of the last answer word for word, in one
/// run to the end of the reply. Anything the candidate says of its own after the run is new, and
/// a reply shorter than twelve words is a sentence a friend might choose to say again.
pub fn _echoes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_announced = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_run = V::Undef;
    let mut v_handed = V::Undef;
    v_words = rt::split(&self::_content(&[v_reply.clone()])?)?;
    v_previous = rt::split(&self::_content(&[v_last.clone()])?)?;
    if (rt::lt(&V::int(rt::len(&v_previous)?), &V::Int(12))? || rt::lt(&V::int(rt::len(&v_words)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    'l640: for x639 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::add(&rt::b(B::min, &[V::Int(6), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(12))?], &[])?, &V::Int(1))?], &[])?)? {
        v_lead = x639;
        v_run = rt::slice(&v_words, &v_lead, &V::None, &V::None)?;
        if (rt::ge(&V::int(rt::len(&v_run)?), &V::Int(12))? && rt::truthy(&self::_a_run_of(&[v_previous.clone(), v_run.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    if rt::truthy(&v_announced) {
        v_handed = self::_the_quoted_repeat(&[v_reply.clone()])?;
        if rt::truthy(&v_handed) {
            v_run = rt::split(&v_handed)?;
            if (rt::ge(&V::int(rt::len(&v_run)?), &V::Int(8))? && rt::truthy(&self::_a_run_of(&[v_previous.clone(), v_run.clone()])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__echoes: rt::Sig = rt::Sig { name: "_echoes", params: &["reply", "last", "announced"], positional: 3, vararg: false, kwarg: false };

/// True when the reply opens on the last answer and then adds a short remark of its own.
///
/// `_echoes` reads two shapes of repeat, and both of them end in the answer: a lead and then the
/// answer, or a slice of it with nothing after. This is the third shape, and the one a claim uses
/// to keep a line it should have given up: the whole answer, word for word from its first word,
/// and then a sentence of its own on the end.
///
/// "im knackered all the time" / "i only get about five hours sleep" is the case. The memory
/// store answers as it comes, and what it handed back was the tiredness answer from the top -
/// every word of it - with "Five hours is more than enough for all of that" added. The
/// knowledge entry beside it had the answer the line asked for ("Five hours is on the short side:
/// most adults need seven to nine"), and the store's tail was not only a repeat, it was the
/// opposite of what the card says. The tail is new, so `_echoes` leaves the whole reply alone;
/// this reading says the reply is the answer again, and settling a claim on it hands the person
/// the paragraph they read a turn ago.
///
/// Narrow on purpose: the answer has to be sixteen words or more, the reply has to open on it
/// from the first word, and what comes after may be no more than twelve. A store that quotes a
/// line and adds the one thing that matters most is doing its job, so that is not this shape.
pub fn _the_answer_again_with_a_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_same = V::Undef;
    v_words = rt::split(&self::_content(&[v_reply.clone()])?)?;
    v_previous = rt::split(&self::_content(&[v_last.clone()])?)?;
    if rt::lt(&V::int(rt::len(&v_previous)?), &rt::g(n::G_AGAIN_FIRST_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_same = V::Int(0);
    'l641: loop {
        if !(rt::lt(&v_same, &V::int(rt::len(&v_words)?))? && rt::lt(&v_same, &V::int(rt::len(&v_previous)?))? && rt::eq(&rt::index(&v_words, &v_same)?, &rt::index(&v_previous, &v_same)?)) { break 'l641; }
        let z642 = V::Int(1);
        rt::iadd(&mut v_same, &z642)?;
    }
    return Ok(V::Bool((rt::ge(&v_same, &rt::g(n::G_AGAIN_FIRST_WORDS))? && rt::le(&rt::sub(&V::int(rt::len(&v_words)?), &v_same)?, &rt::g(n::G_AGAIN_TAIL_WORDS))?)));
}
static SIG__the_answer_again_with_a_tail: rt::Sig = rt::Sig { name: "_the_answer_again_with_a_tail", params: &["reply", "last"], positional: 2, vararg: false, kwarg: false };

/// The part of the last answer a lead says it is handing back, or None.
///
/// A lead that names itself as a repeat ("It's what I said a moment ago: ...", "Same answer:
/// ...") is longer than the six words `_echoes` allows in front of a quote, so a reply wearing
/// one was read as a new answer when it was the paragraph again. The lead has to be one the
/// other lanes write themselves (`_repeat_leads`, the same list `_announces_a_repeat` reads),
/// and the words after it have to be the answer's, because a lead that says it is handing on the
/// *next* part of the answer ("There was a second bit to that answer: ...") is the answer the
/// person has not read yet and must not be taken for a repeat.
///
/// Not called `_announces_a_repeat`: that is the rule that settles a turn where every candidate
/// is the answer over again, and it answers yes or no. A second function of that name read every
/// reply as the quiet one and turned "what do i bring" from the answer in hand into a question.
pub fn _the_quoted_repeat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_heads = V::Undef;
    let mut v_head = V::Undef;
    v_text = self::_content(&[v_reply.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_heads = V::list({ let mut l643: Vec<V> = Vec::new();
    for x644 in rt::iter(&self::_repeat_leads(&[])?)? {
    let v_lead = x644;
    l643.push(self::_content(&[v_lead.clone()])?);
    }
l643 });
    let r645: Result<(), rt::Exc> = 't645: {
        let _ = rt::tr!('t645, rt::method(&v_heads, "extend", &[rt::generator({ let mut l646: Vec<V> = Vec::new();
        for x647 in rt::tr!('t645, rt::iter(&rt::tr!('t645, rt::b(B::getattr_, &[rt::g(n::G__repeat), rt::k(K + 95 /* LEADS */).clone(), rt::k(K + 7).clone()], &[])))) {
        let v_frame = x647;
        l646.push(rt::tr!('t645, self::_content(&[rt::tr!('t645, rt::index(&rt::tr!('t645, rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 68 /* { */).clone()], &[])), &V::Int(0)))])));
        }
l646 })], &[]));
        Ok(())
    };
    if let Err(e645) = r645 {
        {
        }
    }
    'l649: for x648 in rt::iter(&v_heads)? {
        v_head = x648;
        if (rt::truthy(&v_head) && rt::truthy(&rt::method(&v_text, "startswith", &[v_head.clone()], &[])?)) {
            return Ok(rt::strip(&rt::slice(&v_text, &V::int(rt::len(&v_head)?), &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_quoted_repeat: rt::Sig = rt::Sig { name: "_the_quoted_repeat", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the reply only says the answer above covers the thing, adding nothing.
pub fn _points_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_POINTS_BACK), "search", &[rt::str(&{ let o650 = v_reply.clone(); if rt::truthy(&o650) { o650 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__points_back: rt::Sig = rt::Sig { name: "_points_back", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when `run` is a continuous run of words inside `previous`, the last reply.
pub fn _a_run_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_previous = a[0].clone();
    let mut v_run = a[1].clone();
    let mut v_size = V::Undef;
    v_size = V::int(rt::len(&v_run)?);
    return Ok(V::Bool({ let mut r651 = false;
    'g651: for x652 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::add(&rt::sub(&V::int(rt::len(&v_previous)?), &v_size)?, &V::Int(1))?], &[])?)? {
    let v_start = x652;
    if rt::eq(&rt::slice(&v_previous, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?, &v_run) { r651 = true; break 'g651; }
    }
r651 }));
}
static SIG__a_run_of: rt::Sig = rt::Sig { name: "_a_run_of", params: &["previous", "run"], positional: 2, vararg: false, kwarg: false };

/// The last answer as the person read it: punctuation and case kept.
pub fn _the_answer_written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(rt::str(&{ let o653 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 47 /* bot */))?; if rt::truthy(&o653) { o653 } else { rt::k(K + 1 /*  */).clone() } }));
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_answer_written_out: rt::Sig = rt::Sig { name: "_the_answer_written_out", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(self::_content(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 47 /* bot */))?])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whole answers the bot has already given this person, as `_content` strings.
///
/// Only answers of two or three sentences count (`at least eight words`): a short "Got it." is
/// a thing a friend says twice and no repeat, and it is never the whole of a real answer. The
/// turn being answered is not in `memory["turns"]` yet, so this is the conversation so far.
///
/// A turn whose question is this line word for word is left out: the same question asked again
/// is answered again, in the wording the repeat frame gives it (`bot/memory/again.py`), and
/// that rule is what tells the person where the answer went. So this is only the answers to
/// other questions, which have no business coming back here.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::b(B::set, &[], &[])?;
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(v_said.clone());
    }
    v_asked = self::_content(&[v_text.clone()])?;
    'l655: for x654 in rt::iter(&v_turns)? {
        v_turn = x654;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l655;
        }
        if (rt::truthy(&v_asked) && rt::eq(&self::_content(&[rt::get(&v_turn, rt::k(K + 18 /* user */))?])?, &v_asked)) {
            continue 'l655;
        }
        v_reply = self::_content(&[rt::get(&v_turn, rt::k(K + 47 /* bot */))?])?;
        if rt::ge(&V::int(rt::len(&rt::split(&v_reply)?)?), &rt::g(n::G__SAID_BEFORE_WORDS))? {
            let _ = rt::method(&v_said, "add", &[v_reply.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// What this turn is about: (the topic the reading gives it, the topic only a stored record
/// names, the line's words, the whole line), all lower case.
///
/// The first set is the understanding engine's reading of this turn, `understood["topics"]`
/// (the line by itself) and `["topic"]` (the line plus what a follow-up inherits from the
/// conversation), and both count 2: they are one reading, and the engine has already decided
/// how much a follow-up leans on the line before. So on a follow-up the conversation's topic
/// ties with the line's own, and PRIORITY settles it - whether that is the right rule is
/// written down in the routing lane plan, not decided here. Only a record that names a topic
/// outright (`memory["topic"] = {"label": "cooking"}`, the shape the memory lane agreed) is
/// the weaker signal, at 1.
pub fn _about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_own = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_clean = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    v_own = rt::b(B::set, &[], &[])?;
    v_words = rt::b(B::set, &[], &[])?;
    if rt::isa(&v_understood, &[B::dict]) {
        let z656 = self::_labels(&[rt::get(&v_understood, rt::k(K + 46 /* topics */))?])?;
        rt::ior(&mut v_own, &z656)?;
        let z657 = self::_labels(&[rt::get(&v_understood, rt::k(K + 44 /* topic */))?])?;
        rt::ior(&mut v_own, &z657)?;
        'l659: for x658 in rt::iter(&self::_strings(&[rt::get(&v_understood, rt::k(K + 45 /* words */))?])?)? {
            v_word = x658;
            let _ = rt::method(&v_words, "update", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_word)?], &[])?], &[])?;
        }
    }
    v_carried = rt::sub(&self::_labels(&[rt::get(&v_memory, rt::k(K + 44 /* topic */))?])?, &v_own)?;
    v_clean = rt::method(rt::k(K + 24 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&v_text))?], &[])?], &[])?;
    let _ = rt::method(&v_words, "update", &[rt::split(&v_clean)?], &[])?;
    return Ok(V::tuple(vec![v_own.clone(), v_carried.clone(), v_words.clone(), v_clean.clone()]));
}
static SIG__about: rt::Sig = rt::Sig { name: "_about", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The strings in value, one level deep (a list, a tuple, a set, or one string).
pub fn _strings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::isa(&v_value, &[B::str]) {
        return Ok(V::list(vec![v_value.clone()]));
    }
    if rt::isa(&v_value, &[B::list, B::tuple, B::set, B::frozenset]) {
        return Ok(V::list({ let mut l660: Vec<V> = Vec::new();
        for x661 in rt::iter(&v_value)? {
        let v_item = x661;
        if !rt::isa(&v_item, &[B::str]) { continue; }
        l660.push(v_item.clone());
        }
l660 }));
    }
    return Ok(V::list(vec![]));
}
static SIG__strings: rt::Sig = rt::Sig { name: "_strings", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// One topic label, canonical: lower case words joined by spaces, so "small-talk",
/// "Small talk" and "small_talk" are the same topic.
pub fn _label(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::method(rt::k(K + 24 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&v_value))?], &[])?], &[])?);
}
static SIG__label: rt::Sig = rt::Sig { name: "_label", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The topic labels in a value the understanding engine or the conversation wrote: a label,
/// a list of labels, one of the records a lane writes (`{"id": ...}` from the understanding
/// engine, `{"label": ...}` or `{"text": ...}` from the memory store), or a mapping of topic
/// -> score. Anything else, including a whole memory dict, adds nothing.
///
/// A record is read from its label key only. The other keys of a record describe it ("turn",
/// "kind", "words") and are not labels, so reading them would make every specialist miss
/// the topic and the specialist rule silent.
pub fn _labels(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_item = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    if rt::isa(&v_value, &[B::str]) {
        let _ = rt::method(&v_found, "add", &[self::_label(&[v_value.clone()])?], &[])?;
    } else {
        if rt::isa(&v_value, &[B::dict]) {
            let z662 = self::_stored(&[v_value.clone()])?;
            rt::ior(&mut v_found, &z662)?;
            let mut else664 = true;
            'l664: for x663 in rt::iter(&rt::g(n::G_LABEL_KEYS))? {
                v_key = x663;
                if rt::isa(&rt::get(&v_value, &v_key)?, &[B::str]) {
                    let _ = rt::method(&v_found, "add", &[self::_label(&[rt::index(&v_value, &v_key)?])?], &[])?;
                    else664 = false;
                    break 'l664;
                }
            }
            if else664 {
                if rt::contains(&v_value, rt::k(K + 46 /* topics */))? {
                    let z665 = self::_labels(&[rt::get(&v_value, rt::k(K + 46 /* topics */))?])?;
                    rt::ior(&mut v_found, &z665)?;
                } else {
                    if (rt::truthy(&v_value) && { let mut r666 = true;
                    'g666: for x667 in rt::iter(&rt::method(&v_value, "values", &[], &[])?)? {
                    let v_item = x667;
                    if !!rt::isa(&v_item, &[B::dict, B::list, B::tuple]) { r666 = false; break 'g666; }
                    }
r666 }) {
                        'l669: for x668 in rt::iter(&v_value)? {
                            v_key = x668;
                            if (rt::isa(&v_key, &[B::str]) && !rt::contains(&rt::g(n::G_LABEL_KEYS), &v_key)?) {
                                let _ = rt::method(&v_found, "add", &[self::_label(&[v_key.clone()])?], &[])?;
                            }
                        }
                    }
                }
            }
        } else {
            if rt::isa(&v_value, &[B::list, B::tuple, B::set, B::frozenset]) {
                'l671: for x670 in rt::iter(&v_value)? {
                    v_item = x670;
                    let z672 = self::_labels(&[v_item.clone()])?;
                    rt::ior(&mut v_found, &z672)?;
                }
            }
        }
    }
    let _ = rt::method(&v_found, "discard", &[rt::k(K + 1 /*  */).clone()], &[])?;
    return Ok(v_found.clone());
}
static SIG__labels: rt::Sig = rt::Sig { name: "_labels", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The topic of the line the conversation is on, when a record only keeps the line itself
/// (`{"turn", "text", "words"}`, the shape the memory store writes). The stored line is read
/// with the understanding engine, the same reader the current line gets, so a follow-up ("and
/// how long?") is about what the earlier line was about and the specialist rule still fires.
pub fn _stored(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_text = V::Undef;
    v_text = if rt::isa(&rt::get(&v_record, rt::k(K + 5 /* text */))?, &[B::str]) { rt::get(&v_record, rt::k(K + 5 /* text */))? } else { rt::k(K + 1 /*  */).clone() };
    if !rt::truthy(&rt::strip(&v_text)?) {
        v_text = rt::method(rt::k(K + 24 /*   */), "join", &[self::_strings(&[rt::get(&v_record, rt::k(K + 45 /* words */))?])?], &[])?;
    }
    return Ok(self::_read_topic(&[v_text.clone()])?);
}
static SIG__stored: rt::Sig = rt::Sig { name: "_stored", params: &["record"], positional: 1, vararg: false, kwarg: false };

/// The topic id the understanding engine gives for a line, or nothing when it gives none.
pub fn _read_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_found = V::Undef;
    let mut v_read = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_score = V::Undef;
    v_key = rt::method(rt::k(K + 24 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o673 = v_text.clone(); if rt::truthy(&o673) { o673 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_key) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_found = rt::get(&rt::g(n::G_READ), &v_key)?;
    if rt::is_none(&v_found) {
        let r674: Result<(), rt::Exc> = 't674: {
            let _ = rt::tr!('t674, rt::import_from(crate::understanding::ID, "topics"));
            let _ = rt::tr!('t674, rt::import_from(crate::understanding::normalize::ID, "normalise"));
            v_read = rt::tr!('t674, crate::understanding::normalize::normalise(&[v_key.clone()]));
            let w675 = rt::tr!('t674, crate::understanding::topics::detect_topic(&[v_read.clone(), V::None, rt::tr!('t674, crate::understanding::topics::detect_entities(&[v_read.clone(), V::None])), V::None]));
            let u675 = rt::tr!('t674, rt::unpack(&w675, 2));
            v_topic = u675[0].clone();
            v_score = u675[1].clone();
            v_found = if (rt::truthy(&v_topic) && rt::tr!('t674, rt::ge(&v_score, &V::Int(2)))) { rt::tr!('t674, rt::set(vec![rt::tr!('t674, self::_label(&[v_topic.clone()]))])) } else { rt::tr!('t674, rt::b(B::set, &[], &[])) };
            Ok(())
        };
        if let Err(e674) = r674 {
            {
                v_found = rt::b(B::set, &[], &[])?;
            }
        }
        let w676 = v_found.clone();
        rt::set_index(&rt::g(n::G_READ), &v_key, w676)?;
    }
    return Ok(rt::b(B::set, &[v_found.clone()], &[])?);
}
static SIG__read_topic: rt::Sig = rt::Sig { name: "_read_topic", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The topic labels a module declares it answers. Declared per module, so it is read from
/// the module itself (README.md, "Interface").
pub fn _answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_module = V::Undef;
    let r677: Result<(), rt::Exc> = 't677: {
        v_module = rt::tr!('t677, rt::import_module(&rt::tr!('t677, rt::add(rt::k(K + 62 /* . */), &rt::str(&v_module_name))), "bot.modules"));
        Ok(())
    };
    if let Err(e677) = r677 {
        {
            return Ok(rt::b(B::set, &[], &[])?);
        }
    }
    return Ok(self::_labels(&[rt::b(B::getattr_, &[v_module.clone(), rt::g(n::G_DECLARED_TOPICS), rt::k(K + 7).clone()], &[])?])?);
}
static SIG__answered: rt::Sig = rt::Sig { name: "_answered", params: &["module_name"], positional: 1, vararg: false, kwarg: false };

/// How well a module's declared topics fit this turn: 2 for a topic id the reading gives
/// this turn (the line, or on a follow-up the conversation it is still on), 1 for one only a
/// stored record names, 1 for a declared phrase or word the line contains. 0 when it declares
/// nothing that fits, so a generalist keeps its PRIORITY over a specialist of some other
/// topic.
pub fn _match(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_module_name = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_carried = a[2].clone();
    let mut v_words = a[3].clone();
    let mut v_clean = a[4].clone();
    let mut v_score = V::Undef;
    let mut v_padded = V::Undef;
    let mut v_label = V::Undef;
    v_score = V::Int(0);
    v_padded = rt::add(&rt::add(rt::k(K + 24 /*   */), &v_clean)?, rt::k(K + 24 /*   */))?;
    'l679: for x678 in rt::iter(&self::_answered(&[v_module_name.clone()])?)? {
        v_label = x678;
        if rt::contains(&v_own, &v_label)? {
            let z680 = V::Int(2);
            rt::iadd(&mut v_score, &z680)?;
        } else {
            if rt::contains(&v_carried, &v_label)? {
                let z681 = V::Int(1);
                rt::iadd(&mut v_score, &z681)?;
            } else {
                if rt::contains(&v_label, rt::k(K + 24 /*   */))? {
                    if rt::contains(&v_padded, &rt::add(&rt::add(rt::k(K + 24 /*   */), &v_label)?, rt::k(K + 24 /*   */))?)? {
                        let z682 = V::Int(1);
                        rt::iadd(&mut v_score, &z682)?;
                    }
                } else {
                    if rt::contains(&v_words, &v_label)? {
                        let z683 = V::Int(1);
                        rt::iadd(&mut v_score, &z683)?;
                    }
                }
            }
        }
    }
    return Ok(v_score.clone());
}
static SIG__match: rt::Sig = rt::Sig { name: "_match", params: &["module_name", "own", "carried", "words", "clean"], positional: 5, vararg: false, kwarg: false };

/// The words the line says its subject with - what follows a determiner, else an empty set.
pub fn _the_subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l686: for x684 in rt::iter(&rt::method(&rt::g(n::G_A_SUBJECT_PHRASE), "findall", &[rt::lower(&rt::str(&{ let o685 = v_text.clone(); if rt::truthy(&o685) { o685 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_phrase = x684;
        let _ = rt::method(&v_words, "update", &[rt::generator({ let mut l687: Vec<V> = Vec::new();
        for x688 in rt::iter(&rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[v_phrase.clone()], &[])?)? {
        let v_word = x688;
        if !!rt::contains(&rt::g(n::G_NOT_A_SUBJECT_WORD), &v_word)? { continue; }
        l687.push(v_word.clone());
        }
l687 })], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__the_subject_words: rt::Sig = rt::Sig { name: "_the_subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of the line that say what it is about, else an empty set.
pub fn _the_lines_own_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* understood */))? } else { V::None };
    v_words = self::_the_subject_words(&[v_text.clone()])?;
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&v_understood)) {
        v_subject = rt::get(&v_understood, rt::k(K + 96 /* subject */))?;
        if (rt::isa(&v_subject, &[B::str]) && rt::truthy(&v_subject)) {
            let _ = rt::method(&v_words, "update", &[rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[rt::lower(&v_subject)?], &[])?], &[])?;
        }
        let _ = rt::method(&v_words, "update", &[rt::generator({ let mut l689: Vec<V> = Vec::new();
        for x690 in rt::iter(&self::_the_subject_words(&[{ let o691 = v_subject.clone(); if rt::truthy(&o691) { o691 } else { rt::k(K + 1 /*  */).clone() } }])?)? {
        let v_word = x690;
        if !!rt::contains(&rt::g(n::G_NOT_A_SUBJECT_WORD), &v_word)? { continue; }
        l689.push(v_word.clone());
        }
l689 })], &[])?;
    }
    return Ok(V::set({ let mut t692 = rt::Set::default();
    for x693 in rt::iter(&v_words)? {
    let v_word = x693;
    if !!rt::contains(&rt::g(n::G_NOT_A_SUBJECT_WORD), &v_word)? { continue; }
    let y692 = v_word.clone();
    rt::set_put(&mut t692, y692)?;
    }
t692 }));
}
static SIG__the_lines_own_words: rt::Sig = rt::Sig { name: "_the_lines_own_words", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The word and the endings English puts on it - "bins", "bin", "emptied", "emptying".
pub fn _the_forms_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    v_forms = rt::set(vec![v_word.clone()])?;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 97 /* es */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
        }
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 98 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        let _ = rt::method(&v_forms, "update", &[V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 99 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        let _ = rt::method(&v_forms, "update", &[V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 64 /* e */))?])], &[])?;
    }
    return Ok(V::set({ let mut t694 = rt::Set::default();
    for x695 in rt::iter(&v_forms)? {
    let v_form = x695;
    if !rt::ge(&V::int(rt::len(&v_form)?), &V::Int(3))? { continue; }
    let y694 = v_form.clone();
    rt::set_put(&mut t694, y694)?;
    }
t694 }));
}
static SIG__the_forms_of: rt::Sig = rt::Sig { name: "_the_forms_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when `said` is a form of `word` - "bin" for "bins", "empty" for "emptied".
pub fn _the_same_word_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(rt::contains(&self::_the_forms_of(&[v_word.clone()])?, &v_said)?));
}
static SIG__the_same_word_2: rt::Sig = rt::Sig { name: "_the_same_word", params: &["said", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says one of `words` as a word of its own, not merely a sound of it.
pub fn _names_a_word_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a_reply = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[self::_content(&[v_a_reply.clone()])?], &[])?;
    return Ok(V::Bool({ let mut r696 = false;
    'g696: for x697 in rt::iter(&v_said)? {
    let v_one = x697;
    for x698 in rt::iter(&v_words)? {
    let v_word = x698;
    if rt::truthy(&rt::call(&rt::g(n::G__the_same_word), &[v_one.clone(), v_word.clone()], &[])?) { r696 = true; break 'g696; }
    }
    }
r696 }));
}
static SIG__names_a_word_of: rt::Sig = rt::Sig { name: "_names_a_word_of", params: &["a_reply", "words"], positional: 2, vararg: false, kwarg: false };

/// True when another real candidate names the line's own words and this one names none.
///
/// A stock line can never name the thing the person said - it does not know it - so a take that
/// shares no word with the line is the one case where a card beside it answers more of the line
/// than the take does. Every line whose words the take does say is left alone, as is every line
/// with no card beside it: this passes over a candidate, it never chooses one, and no PRIORITY is
/// read or changed anywhere.
pub fn _a_card_names_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_other = V::Undef;
    let mut v_other_candidate = V::Undef;
    v_words = self::_the_lines_own_words(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_names_a_word_of(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    'l700: for x699 in rt::iter(&rt::b(B::enumerate, &[v_candidates.clone()], &[])?)? {
        let w701 = x699;
        let u701 = rt::unpack(&w701, 2)?;
        v_other = u701[0].clone();
        v_other_candidate = u701[1].clone();
        if (rt::eq(&v_other, &v_index) || rt::lt(&self::_priority(&[v_other_candidate.clone()])?, &V::Int(0))?) {
            continue 'l700;
        }
        if rt::truthy(&self::_names_a_word_of(&[rt::get(&v_other_candidate, rt::k(K + 0 /* reply */))?, v_words.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_card_names_the_line: rt::Sig = rt::Sig { name: "_a_card_names_the_line", params: &["candidates", "index", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// The index of the composer's line for a detail added to news the bot has just cheered.
///
/// Read only on the turn after a cheer this bot gave (`goodnews.the_reply_just_cheered`), and only
/// for a short line with nothing asked in it: which go it was ("first time", "third go") or the
/// score ("2-0"). Nothing in those names a subject, so every card in the list that matched the
/// conversation's topic is answering a question nobody asked - the driving-test one, the "That's
/// 2" arithmetic - and the pool that takes the detail as news is the answer. It never picks a
/// fallback and reads no PRIORITY: only a line of `goodnews`'s own pool takes the turn.
pub fn _a_detail_added_to_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_index = V::Undef;
    if !rt::truthy(&crate::compose::goodnews::reads_as_a_detail_of_the_news(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    'l703: for x702 in rt::iter(&v_pool)? {
        v_index = x702;
        if rt::lt(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &V::Int(0))? {
            continue 'l703;
        }
        if rt::truthy(&crate::compose::goodnews::reads_as_the_detail_line(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_detail_added_to_the_news: rt::Sig = rt::Sig { name: "_a_detail_added_to_the_news", params: &["candidates", "pool", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// True when two words are the same word with an ending on - "shrink", "shrinking",
/// "shrinkage". Five letters is the shortest run that does not join "there" to "these".
pub fn _shares_a_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_one)?), &V::Int(5))? && rt::ge(&V::int(rt::len(&v_other)?), &V::Int(5))? && rt::eq(&rt::slice(&v_one, &V::None, &V::Int(5), &V::None)?, &rt::slice(&v_other, &V::None, &V::Int(5), &V::None)?))));
}
static SIG__shares_a_stem: rt::Sig = rt::Sig { name: "_shares_a_stem", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The longest word the line has that the answer above does not, else "".
///
/// "also how do i stop it shrinking next time" adds "shrinking" to an answer about blotting a
/// coffee stain. The longest one is the one that names the new subject: the short words of a
/// follow-up ("next", "time", "stop") are also words of a hundred other replies, so a reply that
/// says one of them is not a reply about what was added.
pub fn _the_word_the_line_added(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o704 = v_last.clone(); if rt::truthy(&o704) { o704 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_words = V::list({ let mut l705: Vec<V> = Vec::new();
    for x706 in rt::iter(&rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[rt::lower(&rt::str(&{ let o707 = v_text.clone(); if rt::truthy(&o707) { o707 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x706;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT_WORD), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_NEW_WORD), &v_word)?) { continue; }
    l705.push(v_word.clone());
    }
l705 });
    v_fresh = V::list({ let mut l708: Vec<V> = Vec::new();
    for x709 in rt::iter(&v_words)? {
    let v_word = x709;
    if !!{ let mut r710 = false;
    'g710: for x711 in rt::iter(&v_said)? {
    let v_one = x711;
    if rt::truthy(&self::_shares_a_stem(&[v_word.clone(), v_one.clone()])?) { r710 = true; break 'g710; }
    }
r710 } { continue; }
    l708.push(v_word.clone());
    }
l708 });
    return Ok(if rt::truthy(&v_fresh) { rt::b(B::max, &[v_fresh.clone()], &[("key", V::Builtin(B::len))])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_word_the_line_added: rt::Sig = rt::Sig { name: "_the_word_the_line_added", params: &["text", "last"], positional: 2, vararg: false, kwarg: false };

/// True when every word of substance in the reply is already in the answer above.
///
/// "The thing to do first: Blot up as much as you can with kitchen paper" is the answer above with
/// a lead-in ("first" is not a word of substance), so the person has read it a turn ago and it
/// cannot be the answer to what they have just added. A fresh line says something of its own, and
/// one word of its own is enough: on "my son is 2" / "he isnt talking yet" / "should i worry" the
/// take "Yes - it is worth acting on rather than sitting on. Asking costs very little" is not a
/// repeat of the speech answer, so it keeps the turn.
pub fn _says_nothing_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_glue = V::Undef;
    let mut v_loose = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[self::_content(&[v_last.clone()])?], &[])?], &[])?;
    v_glue = rt::bit_or(&rt::g(n::G_NOT_A_SUBJECT_WORD), &rt::g(n::G_NOT_A_NEW_WORD))?;
    v_loose = V::list({ let mut l712: Vec<V> = Vec::new();
    for x713 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[self::_content(&[v_reply.clone()])?], &[])?)? {
    let v_word = x713;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && !rt::contains(&v_glue, &v_word)?) { continue; }
    l712.push(v_word.clone());
    }
l712 });
    v_fresh = V::list({ let mut l714: Vec<V> = Vec::new();
    for x715 in rt::iter(&v_loose)? {
    let v_word = x715;
    if !(!rt::contains(&v_said, &v_word)? && !{ let mut r716 = false;
    'g716: for x717 in rt::iter(&v_said)? {
    let v_one = x717;
    if rt::truthy(&self::_shares_a_stem(&[v_word.clone(), v_one.clone()])?) { r716 = true; break 'g716; }
    }
r716 }) { continue; }
    l714.push(v_word.clone());
    }
l714 });
    return Ok(V::Bool(rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(1))?));
}
static SIG__says_nothing_new: rt::Sig = rt::Sig { name: "_says_nothing_new", params: &["reply", "last"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says the word, endings and all - "Shrinkage" for "shrinking".
pub fn _names_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a_reply = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool({ let mut r718 = false;
    'g718: for x719 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[self::_content(&[v_a_reply.clone()])?], &[])?)? {
    let v_said = x719;
    if rt::truthy(&self::_shares_a_stem(&[v_said.clone(), v_word.clone()])?) { r718 = true; break 'g718; }
    }
r718 }));
}
static SIG__names_the_word: rt::Sig = rt::Sig { name: "_names_the_word", params: &["a_reply", "word"], positional: 2, vararg: false, kwarg: false };

/// The index of the reply that answers what the line has just added, where the one in front
/// does not name it at all.
///
/// A reply that repeats the answer above is not a reply to the part of the line that answer never
/// covered, however high its band: this passes over a take that leaves the added word out of its
/// own words, for a real candidate beside it that says it. Only what the line adds is read, and
/// only against the answer immediately above, so an answer that already covered the word keeps
/// its turn and a line with nothing new in it is untouched. The store's recall is left alone - a
/// hand-back that misses the added word is the memory lane's, not this rule's - and no PRIORITY is
/// read or changed.
pub fn _the_answer_that_names_what_the_line_added(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_added = V::Undef;
    let mut v_index = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_pool)?), &V::Int(2))? || !rt::truthy(&v_last)) {
        return Ok(V::None);
    }
    v_added = self::_the_word_the_line_added(&[v_text.clone(), v_last.clone()])?;
    if !rt::truthy(&v_added) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_says_nothing_new(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?, v_last.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_the_word(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?, v_added.clone()])?) {
        return Ok(V::None);
    }
    if rt::ge(&self::_priority(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?])?, &rt::g(n::G_RECALL))? {
        return Ok(V::None);
    }
    'l721: for x720 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
        v_index = x720;
        if rt::lt(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &V::Int(0))? {
            continue 'l721;
        }
        if rt::truthy(&self::_names_the_word(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_added.clone()])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_answer_that_names_what_the_line_added: rt::Sig = rt::Sig { name: "_the_answer_that_names_what_the_line_added", params: &["candidates", "pool", "text", "last"], positional: 4, vararg: false, kwarg: false };

/// The index of a card that names the line where the chosen take names nothing of it.
///
/// Read off the reading's own keywords, so a reply that shares one of them is about the line by
/// the same reading that says what the line is about. Only a take below the chatter band is
/// passed over, and only for a real candidate beside it: this never picks a fallback, and no
/// PRIORITY is read or changed.
pub fn _a_card_that_names_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_pool = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_pool)?), &V::Int(2))? || rt::ge(&self::_priority(&[rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?])?, &rt::g(n::G_CHATTER))?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_MEMORY_MODULES), &rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 36 /* module */))?)? && rt::truthy(&self::_a_recall_from_an_earlier_turn(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_words = self::_the_lines_own_words(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_words) || rt::truthy(&self::_names_a_word_of(&[rt::get(&rt::index(&v_candidates, &rt::index(&v_pool, &V::Int(0))?)?, rt::k(K + 0 /* reply */))?, v_words.clone()])?)) {
        return Ok(V::None);
    }
    'l723: for x722 in rt::iter(&rt::slice(&v_pool, &V::Int(1), &V::None, &V::None)?)? {
        v_index = x722;
        if rt::lt(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &V::Int(0))? {
            continue 'l723;
        }
        if rt::truthy(&self::_names_a_word_of(&[rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?, v_words.clone()])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_card_that_names_the_line: rt::Sig = rt::Sig { name: "_a_card_that_names_the_line", params: &["candidates", "pool", "text", "memory"], positional: 4, vararg: false, kwarg: false };

/// True when the line is only the ask to have the last answer put a plainer way.
///
/// The whole line has to be the ask: the words around the ask phrase are read, and one word of
/// the person's own - a thing, a skill, a part - means the line wants that thing, so it is left
/// alone. "explain the bit about the pressure" is a question about the pressure.
pub fn _a_line_asking_for_plainer_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_rest = V::Undef;
    v_clean = self::_content(&[v_text.clone()])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_A_PLAINER_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::g(n::G_A_PLAINER_ASK), "sub", &[rt::k(K + 24 /*   */).clone(), v_clean.clone()], &[])?;
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l724: Vec<V> = Vec::new();
    for x725 in rt::iter(&rt::method(&rt::g(n::G_A_SUBJECT_WORD), "findall", &[rt::lower(&v_rest)?], &[])?)? {
    let v_word = x725;
    if !!rt::contains(&rt::g(n::G_PLAIN_ASK_FILLER), &v_word)? { continue; }
    l724.push(v_word.clone());
    }
l724 }))));
}
static SIG__a_line_asking_for_plainer_words: rt::Sig = rt::Sig { name: "_a_line_asking_for_plainer_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is the previous answer, with a lead in front of it or without one.
pub fn _says_the_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_said = V::Undef;
    if (!rt::truthy(&v_reply) || !rt::truthy(&v_last)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_content(&[v_reply.clone()])?;
    if (rt::truthy(&v_said) && rt::eq(&v_said, &self::_content(&[v_last.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&self::_the_quoted_repeat(&[v_reply.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&self::_echoes(&[v_reply.clone(), v_last.clone(), V::Bool(true)])?)));
}
static SIG__says_the_answer_again: rt::Sig = rt::Sig { name: "_says_the_answer_again", params: &["reply", "last"], positional: 2, vararg: false, kwarg: false };

/// The candidate that explains the last answer, where the turn in hand is the answer again.
pub fn _a_plainer_reading_of_the_same_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_best = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_last = V::Undef;
    let mut v_about = V::Undef;
    let mut v_order = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&self::_a_line_asking_for_plainer_words(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_last = self::_last_reply(&[v_memory.clone()])?;
    if (!rt::truthy(&v_last) || !rt::truthy(&self::_says_the_answer_again(&[rt::get(&rt::index(&v_candidates, &v_best)?, rt::k(K + 0 /* reply */))?, v_last.clone()])?)) {
        return Ok(V::None);
    }
    v_about = self::_the_subject_words(&[v_last.clone()])?;
    if !rt::truthy(&v_about) {
        return Ok(V::None);
    }
    v_order = rt::b(B::sorted, &[rt::b(B::range, &[V::int(rt::len(&v_candidates)?)], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["index"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_candidates = v_candidates.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_index = a[0].clone();
    Ok(rt::neg(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?)?)
}) })])?;
    'l727: for x726 in rt::iter(&v_order)? {
        v_index = x726;
        if (rt::eq(&v_index, &v_best) || rt::lt(&self::_priority(&[rt::index(&v_candidates, &v_index)?])?, &V::Int(0))?) {
            continue 'l727;
        }
        v_reply = rt::get(&rt::index(&v_candidates, &v_index)?, rt::k(K + 0 /* reply */))?;
        if (!rt::truthy(&v_reply) || rt::truthy(&self::_says_the_answer_again(&[v_reply.clone(), v_last.clone()])?)) {
            continue 'l727;
        }
        if (rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?) || rt::truthy(&self::_points_back(&[v_reply.clone()])?)) {
            continue 'l727;
        }
        if rt::truthy(&self::_names_a_word_of(&[v_reply.clone(), v_about.clone()])?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_plainer_reading_of_the_same_answer: rt::Sig = rt::Sig { name: "_a_plainer_reading_of_the_same_answer", params: &["candidates", "best", "text", "memory"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_aboutness, rt::import_from(crate::compose::ID, "aboutness")?);
    rt::gset(n::G_badnews, rt::import_from(crate::compose::ID, "badnews")?);
    rt::gset(n::G_facts, rt::import_from(crate::compose::ID, "facts")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_leaving, rt::import_from(crate::compose::ID, "leaving")?);
    rt::gset(n::G_onscreen, rt::import_from(crate::compose::ID, "onscreen")?);
    rt::gset(n::G__outlook, rt::import_from(crate::compose::ID, "outlook")?);
    rt::gset(n::G__limit, rt::import_from(crate::compose::ID, "limit")?);
    rt::gset(n::G__narrow, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_reads_as_a_detail_of_the_news, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_detail_of_the_news")?);
    rt::gset(n::G_reads_as_the_detail_line, rt::import_from(crate::compose::goodnews::ID, "reads_as_the_detail_line")?);
    let r728: Result<(), rt::Exc> = 't728: {
        rt::gset(n::G__ack, rt::tr!('t728, rt::import_from(crate::memory::ID, "ack")));
        Ok(())
    };
    if let Err(e728) = r728 {
        {
            rt::gset(n::G__ack, V::None);
        }
    }
    let r729: Result<(), rt::Exc> = 't729: {
        rt::gset(n::G__recall, rt::tr!('t729, rt::import_from(crate::memory::ID, "recall")));
        rt::gset(n::G__repeat, rt::tr!('t729, rt::import_from(crate::memory::ID, "repeat")));
        Ok(())
    };
    if let Err(e729) = r729 {
        {
            let q730 = V::None;
            rt::gset(n::G__recall, q730.clone());
            rt::gset(n::G__repeat, q730.clone());
        }
    }
    let r731: Result<(), rt::Exc> = 't731: {
        rt::gset(n::G__loss, rt::tr!('t731, rt::import_from(crate::compose::ID, "loss")));
        Ok(())
    };
    if let Err(e731) = r731 {
        {
            rt::gset(n::G__loss, V::None);
        }
    }
    let r732: Result<(), rt::Exc> = 't732: {
        rt::gset(n::G__dream, rt::tr!('t732, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e732) = r732 {
        {
            rt::gset(n::G__dream, V::None);
        }
    }
    let r733: Result<(), rt::Exc> = 't733: {
        rt::gset(n::G__already, rt::tr!('t733, rt::import_from(crate::memory::ID, "already")));
        Ok(())
    };
    if let Err(e733) = r733 {
        {
            rt::gset(n::G__already, V::None);
        }
    }
    let r734: Result<(), rt::Exc> = 't734: {
        rt::gset(n::G__harm, rt::tr!('t734, rt::import_from(crate::compose::ID, "harm")));
        Ok(())
    };
    if let Err(e734) = r734 {
        {
            rt::gset(n::G__harm, V::None);
        }
    }
    let r735: Result<(), rt::Exc> = 't735: {
        rt::gset(n::G__there_is_a_chat, rt::tr!('t735, rt::import_from(crate::memory::ID, "there_is_a_chat")));
        Ok(())
    };
    if let Err(e735) = r735 {
        {
            rt::gset(n::G__there_is_a_chat, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["_memory"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v__memory = a[0].clone();
            Ok(V::Bool(false))
}) });
        }
    }
    let r736: Result<(), rt::Exc> = 't736: {
        rt::gset(n::G__repeat, rt::tr!('t736, rt::import_from(crate::memory::ID, "repeat")));
        Ok(())
    };
    if let Err(e736) = r736 {
        {
            rt::gset(n::G__repeat, V::None);
        }
    }
    let r737: Result<(), rt::Exc> = 't737: {
        rt::gset(n::G__recall, rt::tr!('t737, rt::import_from(crate::memory::ID, "recall")));
        Ok(())
    };
    if let Err(e737) = r737 {
        {
            rt::gset(n::G__recall, V::None);
        }
    }
    let r738: Result<(), rt::Exc> = 't738: {
        rt::gset(n::G__lineback, rt::tr!('t738, rt::import_from(crate::memory::ID, "lineback")));
        Ok(())
    };
    if let Err(e738) = r738 {
        {
            rt::gset(n::G__lineback, V::None);
        }
    }
    let r739: Result<(), rt::Exc> = 't739: {
        rt::gset(n::G__naming, rt::tr!('t739, rt::import_from(crate::memory::ID, "named")));
        Ok(())
    };
    if let Err(e739) = r739 {
        {
            rt::gset(n::G__naming, V::None);
        }
    }
    let r740: Result<(), rt::Exc> = 't740: {
        rt::gset(n::G_CARE_THREAD, rt::tr!('t740, rt::import_from(crate::compose::fallback::ID, "CARE_THREAD")));
        rt::gset(n::G_PAUSE, rt::tr!('t740, rt::import_from(crate::compose::fallback::ID, "PAUSE")));
        rt::gset(n::G_THREAD, rt::tr!('t740, rt::import_from(crate::compose::fallback::ID, "THREAD")));
        Ok(())
    };
    if let Err(e740) = r740 {
        {
            let p741_0 = rt::k(K + 100 /* thread */).clone();
            let p741_1 = rt::k(K + 101 /* care-thread */).clone();
            let p741_2 = rt::k(K + 102 /* pause */).clone();
            rt::gset(n::G_THREAD, p741_0);
            rt::gset(n::G_CARE_THREAD, p741_1);
            rt::gset(n::G_PAUSE, p741_2);
        }
    }
    let r742: Result<(), rt::Exc> = 't742: {
        rt::gset(n::G__STEP_WHEN_LOW, rt::tr!('t742, rt::import_from(crate::compose::ID, "STEP_WHEN_LOW")));
        Ok(())
    };
    if let Err(e742) = r742 {
        {
            rt::gset(n::G__STEP_WHEN_LOW, rt::k(K + 7).clone());
        }
    }
    let r743: Result<(), rt::Exc> = 't743: {
        rt::gset(n::G__cooking, rt::tr!('t743, rt::import_from(crate::knowledge::ID, "cooking")));
        Ok(())
    };
    if let Err(e743) = r743 {
        {
            rt::gset(n::G__cooking, V::None);
        }
    }
    let r744: Result<(), rt::Exc> = 't744: {
        rt::gset(n::G__ruledout, rt::tr!('t744, rt::import_from(crate::compose::ID, "ruledout")));
        Ok(())
    };
    if let Err(e744) = r744 {
        {
            rt::gset(n::G__ruledout, V::None);
        }
    }
    let r745: Result<(), rt::Exc> = 't745: {
        rt::gset(n::G__history, rt::tr!('t745, rt::import_from(crate::memory::ID, "history")));
        Ok(())
    };
    if let Err(e745) = r745 {
        {
            rt::gset(n::G__history, V::None);
        }
    }
    let r746: Result<(), rt::Exc> = 't746: {
        rt::gset(n::G__reading, rt::tr!('t746, rt::import_from(crate::compose::ID, "reading")));
        Ok(())
    };
    if let Err(e746) = r746 {
        {
            rt::gset(n::G__reading, V::None);
        }
    }
    rt::gset(n::G_DECLARED_TOPICS, rt::k(K + 103 /* ANSWERS */).clone());
    rt::gset(n::G_CHOICE, rt::k(K + 104 /* choice */).clone());
    rt::gset(n::G_DECLARED_INSTEAD, rt::k(K + 105 /* ANSWERS_INSTEAD */).clone());
    rt::gset(n::G_DECLARED_DEFERS, rt::k(K + 106 /* DEFERS_TO */).clone());
    rt::gset(n::G_DECLARED_AS_IT_COMES, rt::k(K + 107 /* TAKES_AS_IT_COMES */).clone());
    rt::gset(n::G_DECLARED_CLAIMS_INSTEAD, rt::k(K + 108 /* CLAIMS_INSTEAD */).clone());
    rt::gset(n::G_DECLARED_ABOUT_THE_CHAT, rt::k(K + 109 /* ASKS_ABOUT_THE_CHAT */).clone());
    rt::gset(n::G_OWN_ABOUT_THE_CHAT, rt::k(K + 110 /* _about_this_chat */).clone());
    rt::gset(n::G_SAFETY, V::Int(9000));
    rt::gset(n::G_CHATTER, V::Int(1000));
    rt::gset(n::G_RECALL, V::Int(7000));
    rt::gset(n::G_MOVE_WORDS, V::Int(26));
    rt::gset(n::G_MOVE_SHARE, V::Float(0.5));
    rt::gset(n::G_MOVE_WHOLE, V::Float(0.75));
    rt::gset(n::G_MOVE_ANSWER_WORDS, V::Int(30));
    rt::gset(n::G_WHOLE_LINE_BAND, V::Int(2000));
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 111 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_LABEL_KEYS, rt::k(K + 112).clone());
    rt::gset(n::G_READ, V::dict(rt::Dict::default()));
    rt::gset(n::G_choose, rt::def(&SIG_choose, vec![], self::choose));
    rt::gset(n::G__a_past_that_is_not_there, rt::def(&SIG__a_past_that_is_not_there, vec![], self::_a_past_that_is_not_there));
    rt::gset(n::G__SAID_BEFORE_WORDS, V::Int(8));
    rt::gset(n::G__an_answer_it_already_gave, rt::def(&SIG__an_answer_it_already_gave, vec![], self::_an_answer_it_already_gave));
    rt::gset(n::G_MEMORY_MODULES, rt::b(B::frozenset, &[rt::k(K + 113).clone()], &[])?);
    rt::gset(n::G__a_recall_from_an_earlier_turn, rt::def(&SIG__a_recall_from_an_earlier_turn, vec![], self::_a_recall_from_an_earlier_turn));
    rt::gset(n::G__the_kind_line_they_gave, rt::def(&SIG__the_kind_line_they_gave, vec![], self::_the_kind_line_they_gave));
    rt::gset(n::G__seed, rt::def(&SIG__seed, vec![], self::_seed));
    rt::gset(n::G__priority, rt::def(&SIG__priority, vec![], self::_priority));
    rt::gset(n::G__REFUSAL_UNDONE, rt::b(B::frozenset, &[rt::k(K + 114).clone()], &[])?);
    rt::gset(n::G__ALLERGY_LIFTED, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G__the_food_the_line_refused, rt::def(&SIG__the_food_the_line_refused, vec![], self::_the_food_the_line_refused));
    rt::gset(n::G__offers_the_food, rt::def(&SIG__offers_the_food, vec![], self::_offers_the_food));
    rt::gset(n::G__offers_what_the_line_ruled_out, rt::def(&SIG__offers_what_the_line_ruled_out, vec![], self::_offers_what_the_line_ruled_out));
    rt::gset(n::G__the_thing_the_line_ruled_out, rt::def(&SIG__the_thing_the_line_ruled_out, vec![], self::_the_thing_the_line_ruled_out));
    rt::gset(n::G__every_real_answer_offers, rt::def(&SIG__every_real_answer_offers, vec![], self::_every_real_answer_offers));
    rt::gset(n::G_A_CEILING, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 117))?], &[])?);
    rt::gset(n::G__the_cut_the_line_asked_for, rt::def(&SIG__the_cut_the_line_asked_for, vec![], self::_the_cut_the_line_asked_for));
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 118 /* \\b\\d[\\d,]*(?:\\.\\d+)?\\b */), &V::Int(0))?);
    rt::gset(n::G_A_WORKED_OUT, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_A_SUM_TO_WORK_OUT, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G__the_figures_they_gave, rt::def(&SIG__the_figures_they_gave, vec![], self::_the_figures_they_gave));
    rt::gset(n::G__says_back_one_of, rt::def(&SIG__says_back_one_of, vec![], self::_says_back_one_of));
    rt::gset(n::G__the_candidates_with_a_figure, rt::def(&SIG__the_candidates_with_a_figure, vec![], self::_the_candidates_with_a_figure));
    rt::gset(n::G__AN_AMENDMENT, rt::pattern(rt::k(K + 121), &V::Int(2))?);
    rt::gset(n::G__MONTHS, rt::pattern(rt::k(K + 122), &V::Int(2))?);
    rt::gset(n::G__amends_a_detail, rt::def(&SIG__amends_a_detail, vec![], self::_amends_a_detail));
    rt::gset(n::G__the_candidates_that_hand_the_detail_back, rt::def(&SIG__the_candidates_that_hand_the_detail_back, vec![], self::_the_candidates_that_hand_the_detail_back));
    rt::gset(n::G__asks_it_back, rt::def(&SIG__asks_it_back, vec![], self::_asks_it_back));
    rt::gset(n::G__the_candidates_that_give_the_shape, rt::def(&SIG__the_candidates_that_give_the_shape, vec![], self::_the_candidates_that_give_the_shape));
    rt::gset(n::G_DOING_WANTS, rt::b(B::frozenset, &[rt::k(K + 123).clone()], &[])?);
    rt::gset(n::G__the_line_asks_for_a_doing, rt::def(&SIG__the_line_asks_for_a_doing, vec![], self::_the_line_asks_for_a_doing));
    rt::gset(n::G_SAID_BACK, rt::pattern(rt::k(K + 124 /* ^(?:you said|you told me|you mentioned|as you said|still )\\b */), &V::Int(2))?);
    rt::gset(n::G__says_what_they_already_said, rt::def(&SIG__says_what_they_already_said, vec![], self::_says_what_they_already_said));
    rt::gset(n::G__the_same_word, rt::def(&SIG__the_same_word, vec![], self::_the_same_word));
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 125).clone());
    rt::gset(n::G__FIGURES, rt::pattern(&rt::add(&rt::add(rt::k(K + 126 /* \\b\\d[\\d,]*(?:\\.\\d+)?\\b|\\b(?: */), &rt::method(rt::k(K + 127 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G__NUMBER_WORDS, "_NUMBER_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 128 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__the_numbers_in, rt::def(&SIG__the_numbers_in, vec![], self::_the_numbers_in));
    rt::gset(n::G__names_the_answers_figure, rt::def(&SIG__names_the_answers_figure, vec![], self::_names_the_answers_figure));
    rt::gset(n::G__explains_the_method, rt::def(&SIG__explains_the_method, vec![], self::_explains_the_method));
    rt::gset(n::G__the_figure_they_asked_back, rt::def(&SIG__the_figure_they_asked_back, vec![], self::_the_figure_they_asked_back));
    rt::gset(n::G_A_MY_OWN_REPORT, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G_A_REPORT_ASKS, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G_A_DEFINITION, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G_A_REPORT_NOD, rt::pattern(rt::k(K + 132), &V::Int(2))?);
    rt::gset(n::G_A_CONTENT_WORD, rt::pattern(rt::k(K + 133 /* [a-z][a-z'-]{2,} */), &V::Int(0))?);
    rt::gset(n::G_REPORT_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 134))?], &[])?);
    rt::gset(n::G__the_words_the_report_names, rt::def(&SIG__the_words_the_report_names, vec![], self::_the_words_the_report_names));
    rt::gset(n::G__a_report_and_no_ask, rt::def(&SIG__a_report_and_no_ask, vec![], self::_a_report_and_no_ask));
    rt::gset(n::G__is_advice_about, rt::def(&SIG__is_advice_about, vec![], self::_is_advice_about));
    rt::gset(n::G__how_much_it_names, rt::def(&SIG__how_much_it_names, vec![], self::_how_much_it_names));
    rt::gset(n::G__the_advice_over_a_definition, rt::def(&SIG__the_advice_over_a_definition, vec![], self::_the_advice_over_a_definition));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    rt::gset(n::G_LONG_ENOUGH, V::Int(4));
    rt::gset(n::G__a_bare_doubt_reply, rt::def(&SIG__a_bare_doubt_reply, vec![], self::_a_bare_doubt_reply));
    rt::gset(n::G__places_the_figure, rt::def(&SIG__places_the_figure, vec![], self::_places_the_figure));
    rt::gset(n::G__the_card_that_places_the_figure, rt::def(&SIG__the_card_that_places_the_figure, vec![], self::_the_card_that_places_the_figure));
    rt::gset(n::G_LETTERS, rt::pattern(rt::k(K + 135 /* [a-z]+ */), &V::Int(0))?);
    rt::gset(n::G__says_only_the_line, rt::def(&SIG__says_only_the_line, vec![], self::_says_only_the_line));
    rt::gset(n::G__about_the_line, rt::def(&SIG__about_the_line, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_about_the_line));
    rt::gset(n::G__names_the_subject, rt::def(&SIG__names_the_subject, vec![], self::_names_the_subject));
    rt::gset(n::G_FIRST_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 136))?], &[])?);
    rt::gset(n::G_CARRIES_NO_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 137))?], &[])?);
    rt::gset(n::G__names_the_thing, rt::def(&SIG__names_the_thing, vec![], self::_names_the_thing));
    rt::gset(n::G__the_same_plain_word, rt::def(&SIG__the_same_plain_word, vec![], self::_the_same_plain_word));
    rt::gset(n::G_INFLECTED_ENDS, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?);
    rt::gset(n::G_DOUBT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 139))?], &[])?);
    rt::gset(n::G__reads_the_doubt, rt::def(&SIG__reads_the_doubt, vec![], self::_reads_the_doubt));
    rt::gset(n::G__a_bare_yes_no, rt::def(&SIG__a_bare_yes_no, vec![], self::_a_bare_yes_no));
    rt::gset(n::G__carried_words, rt::def(&SIG__carried_words, vec![], self::_carried_words));
    rt::gset(n::G__fit, rt::def(&SIG__fit, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), rt::k(K + 1 /*  */).clone(), rt::k(K + 1 /*  */).clone()], self::_fit));
    rt::gset(n::G__line_topics, rt::def(&SIG__line_topics, vec![], self::_line_topics));
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 140), &V::Int(0))?);
    rt::gset(n::G_REPEAT_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 141))?], &[])?);
    rt::gset(n::G__FRAME, V::None);
    rt::gset(n::G_THE_ANSWER_BANDS, rt::b(B::frozenset, &[rt::k(K + 142).clone()], &[])?);
    rt::gset(n::G__an_answer_behind_the_ask, rt::def(&SIG__an_answer_behind_the_ask, vec![], self::_an_answer_behind_the_ask));
    rt::gset(n::G__asks_for_the_answer_again, rt::def(&SIG__asks_for_the_answer_again, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_asks_for_the_answer_again));
    rt::gset(n::G__the_repeat_frame, rt::def(&SIG__the_repeat_frame, vec![], self::_the_repeat_frame));
    rt::gset(n::G__the_store_reads_a_repeat, rt::def(&SIG__the_store_reads_a_repeat, vec![], self::_the_store_reads_a_repeat));
    rt::gset(n::G__the_store_reads_an_explain_again_ask, rt::def(&SIG__the_store_reads_an_explain_again_ask, vec![], self::_the_store_reads_an_explain_again_ask));
    rt::gset(n::G__a_repeat_to_hold, rt::def(&SIG__a_repeat_to_hold, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_repeat_to_hold));
    rt::gset(n::G__a_choice_the_answer_did_not_make, rt::def(&SIG__a_choice_the_answer_did_not_make, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_choice_the_answer_did_not_make));
    rt::gset(n::G__a_shorter_said_again, rt::def(&SIG__a_shorter_said_again, vec![], self::_a_shorter_said_again));
    rt::gset(n::G__said_it_already, rt::def(&SIG__said_it_already, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_said_it_already));
    rt::gset(n::G_ACK_POOL, V::None);
    rt::gset(n::G__ack_lines, rt::def(&SIG__ack_lines, vec![], self::_ack_lines));
    rt::gset(n::G__asks_a_question, rt::def(&SIG__asks_a_question, vec![], self::_asks_a_question));
    rt::gset(n::G__asks_for_a_judgement, rt::def(&SIG__asks_for_a_judgement, vec![V::Undef, V::None], self::_asks_for_a_judgement));
    rt::gset(n::G__hands_the_decision_back, rt::def(&SIG__hands_the_decision_back, vec![], self::_hands_the_decision_back));
    rt::gset(n::G__the_reply_is_the_report, rt::def(&SIG__the_reply_is_the_report, vec![], self::_the_reply_is_the_report));
    rt::gset(n::G__real_answers_besides, rt::def(&SIG__real_answers_besides, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_real_answers_besides));
    rt::gset(n::G_POOL_MODULES, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?);
    rt::gset(n::G_THE_ASK_OPENS, rt::pattern(rt::k(K + 144), &V::Int(0))?);
    rt::gset(n::G_ECHO_STOP, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G_THEIR_VOICE, rt::k(K + 146).clone());
    rt::gset(n::G__the_ask_after_the_facts, rt::def(&SIG__the_ask_after_the_facts, vec![], self::_the_ask_after_the_facts));
    rt::gset(n::G__only_says_the_line_back, rt::def(&SIG__only_says_the_line_back, vec![], self::_only_says_the_line_back));
    rt::gset(n::G__the_candidates_that_answer_the_ask, rt::def(&SIG__the_candidates_that_answer_the_ask, vec![], self::_the_candidates_that_answer_the_ask));
    rt::gset(n::G__a_card_besides, rt::def(&SIG__a_card_besides, vec![], self::_a_card_besides));
    rt::gset(n::G__a_real_answer_besides, rt::def(&SIG__a_real_answer_besides, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_real_answer_besides));
    rt::gset(n::G__only_a_hand_back_besides, rt::def(&SIG__only_a_hand_back_besides, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_only_a_hand_back_besides));
    rt::gset(n::G_A_SUBJECT_WORD, rt::pattern(rt::k(K + 147 /* [a-z']{3,} */), &V::Int(0))?);
    rt::gset(n::G_A_SUBJECT_PHRASE, rt::pattern(rt::k(K + 148), &V::Int(0))?);
    rt::gset(n::G__names_what_they_said, rt::def(&SIG__names_what_they_said, vec![], self::_names_what_they_said));
    rt::gset(n::G_WORD_ENDINGS, rt::k(K + 149).clone());
    rt::gset(n::G__one_word, rt::def(&SIG__one_word, vec![], self::_one_word));
    rt::gset(n::G_A_MEASURE_ASKED, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G__the_answer_handed_back, rt::def(&SIG__the_answer_handed_back, vec![], self::_the_answer_handed_back));
    rt::gset(n::G__names_a_figure, rt::def(&SIG__names_a_figure, vec![], self::_names_a_figure));
    rt::gset(n::G__as_it_comes, rt::def(&SIG__as_it_comes, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_as_it_comes));
    rt::gset(n::G_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 151).clone()], &[])?);
    rt::gset(n::G__a_question_about_the_bot, rt::def(&SIG__a_question_about_the_bot, vec![], self::_a_question_about_the_bot));
    rt::gset(n::G__a_declaring_specialist_besides, rt::def(&SIG__a_declaring_specialist_besides, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_declaring_specialist_besides));
    rt::gset(n::G__a_fresh_answer_besides, rt::def(&SIG__a_fresh_answer_besides, vec![], self::_a_fresh_answer_besides));
    rt::gset(n::G__claims_instead, rt::def(&SIG__claims_instead, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), V::None], self::_claims_instead));
    rt::gset(n::G__declares_claims_instead, rt::def(&SIG__declares_claims_instead, vec![], self::_declares_claims_instead));
    rt::gset(n::G__declares_as_it_comes, rt::def(&SIG__declares_as_it_comes, vec![], self::_declares_as_it_comes));
    rt::gset(n::G__asks_about_the_chat, rt::def(&SIG__asks_about_the_chat, vec![], self::_asks_about_the_chat));
    rt::gset(n::G__the_move_in_hand, rt::def(&SIG__the_move_in_hand, vec![], self::_the_move_in_hand));
    rt::gset(n::G_WHOLE_MOVE_WORDS, V::Int(60));
    rt::gset(n::G_CUT_MARKS, rt::k(K + 152 /* ,;: */).clone());
    rt::gset(n::G_TOKEN, rt::pattern(rt::k(K + 153 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G__the_whole_move, rt::def(&SIG__the_whole_move, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_whole_move));
    rt::gset(n::G__made_of_the_answer, rt::def(&SIG__made_of_the_answer, vec![], self::_made_of_the_answer));
    rt::gset(n::G__the_line_is_news, rt::def(&SIG__the_line_is_news, vec![], self::_the_line_is_news));
    rt::gset(n::G__announces_a_repeat, rt::def(&SIG__announces_a_repeat, vec![], self::_announces_a_repeat));
    rt::gset(n::G__repeat_leads, rt::def(&SIG__repeat_leads, vec![], self::_repeat_leads));
    rt::gset(n::G__carries_on, rt::def(&SIG__carries_on, vec![], self::_carries_on));
    rt::gset(n::G__run_in_the_answer, rt::def(&SIG__run_in_the_answer, vec![], self::_run_in_the_answer));
    rt::gset(n::G_THE_CAUSE, rt::pattern(rt::k(K + 154), &V::Int(0))?);
    rt::gset(n::G__PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 155))?], &[])?);
    rt::gset(n::G__CONDOLENCE, rt::pattern(rt::k(K + 156), &V::Int(0))?);
    rt::gset(n::G__THE_NAMELESS, rt::b(B::frozenset, &[rt::split(rt::k(K + 157))?], &[])?);
    rt::gset(n::G__a_condolence, rt::def(&SIG__a_condolence, vec![], self::_a_condolence));
    rt::gset(n::G__says_the_subject, rt::def(&SIG__says_the_subject, vec![], self::_says_the_subject));
    rt::gset(n::G__the_cause_asked_for, rt::def(&SIG__the_cause_asked_for, vec![], self::_the_cause_asked_for));
    rt::gset(n::G__the_date_fact, rt::def(&SIG__the_date_fact, vec![], self::_the_date_fact));
    rt::gset(n::G__the_next_part, rt::def(&SIG__the_next_part, vec![], self::_the_next_part));
    rt::gset(n::G__a_lead_line, rt::def(&SIG__a_lead_line, vec![], self::_a_lead_line));
    rt::gset(n::G__only_acknowledges, rt::def(&SIG__only_acknowledges, vec![], self::_only_acknowledges));
    rt::gset(n::G__a_presence_check, rt::def(&SIG__a_presence_check, vec![], self::_a_presence_check));
    rt::gset(n::G__about_the_bot, rt::def(&SIG__about_the_bot, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_about_the_bot));
    rt::gset(n::G__the_venue_hours_turn, rt::def(&SIG__the_venue_hours_turn, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), rt::k(K + 1 /*  */).clone()], self::_the_venue_hours_turn));
    rt::gset(n::G__the_bots_own_taste, rt::def(&SIG__the_bots_own_taste, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_bots_own_taste));
    rt::gset(n::G__my_workings, rt::def(&SIG__my_workings, vec![], self::_my_workings));
    rt::gset(n::G__declares_topics, rt::def(&SIG__declares_topics, vec![], self::_declares_topics));
    rt::gset(n::G__reads_as_a_verdict, rt::def(&SIG__reads_as_a_verdict, vec![V::Undef, V::None], self::_reads_as_a_verdict));
    rt::gset(n::G__verdict_lines, rt::def(&SIG__verdict_lines, vec![], self::_verdict_lines));
    rt::gset(n::G__the_verdict_turn, rt::def(&SIG__the_verdict_turn, vec![], self::_the_verdict_turn));
    rt::gset(n::G__in_a_careful_thread, rt::def(&SIG__in_a_careful_thread, vec![], self::_in_a_careful_thread));
    rt::gset(n::G_KEEPS_ITS_OWN_ANSWER, rt::k(K + 158).clone());
    rt::gset(n::G_ANSWERS_THE_NEWS, rt::k(K + 159).clone());
    rt::gset(n::G_A_VERDICT_BACK, rt::pattern(rt::k(K + 160), &V::Int(0))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NOT_A_SUBJECT_WORD, rt::b(B::frozenset, &[rt::k(K + 161).clone()], &[])?);
    rt::gset(n::G__subject_words, rt::def(&SIG__subject_words, vec![], self::_subject_words));
    rt::gset(n::G__about_the_news, rt::def(&SIG__about_the_news, vec![], self::_about_the_news));
    rt::gset(n::G__says_the_same_thing_again, rt::def(&SIG__says_the_same_thing_again, vec![], self::_says_the_same_thing_again));
    rt::gset(n::G__the_subject_was_answered, rt::def(&SIG__the_subject_was_answered, vec![], self::_the_subject_was_answered));
    rt::gset(n::G__the_verdict_back, rt::def(&SIG__the_verdict_back, vec![V::Undef, rt::k(K + 1 /*  */).clone(), V::None], self::_the_verdict_back));
    rt::gset(n::G__verdict_reply, rt::def(&SIG__verdict_reply, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), rt::k(K + 1 /*  */).clone(), V::Int(0)], self::_verdict_reply));
    rt::gset(n::G__instead, rt::def(&SIG__instead, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), rt::k(K + 7).clone(), rt::k(K + 1 /*  */).clone()], self::_instead));
    rt::gset(n::G_ASK_CLAUSE_SPLIT, rt::pattern(rt::k(K + 162 /* ,|\\band\\b|\\bbut\\b|\\bsince\\b|\\bbecause\\b|\\bso\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_FOR_A_THING, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__the_ask_clause, rt::def(&SIG__the_ask_clause, vec![], self::_the_ask_clause));
    rt::gset(n::G__the_entry_that_answers_the_ask, rt::def(&SIG__the_entry_that_answers_the_ask, vec![], self::_the_entry_that_answers_the_ask));
    rt::gset(n::G__defers, rt::def(&SIG__defers, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), rt::k(K + 7).clone(), rt::k(K + 1 /*  */).clone(), rt::k(K + 1 /*  */).clone()], self::_defers));
    rt::gset(n::G__defers_to, rt::def(&SIG__defers_to, vec![], self::_defers_to));
    rt::gset(n::G__declares_instead, rt::def(&SIG__declares_instead, vec![], self::_declares_instead));
    rt::gset(n::G__pause_reply, rt::def(&SIG__pause_reply, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_pause_reply));
    rt::gset(n::G__leaving_reply, rt::def(&SIG__leaving_reply, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_leaving_reply));
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G__a_sign_off, rt::def(&SIG__a_sign_off, vec![], self::_a_sign_off));
    rt::gset(n::G__declared, rt::def(&SIG__declared, vec![], self::_declared));
    rt::gset(n::G__the_store_revises_the_answer, rt::def(&SIG__the_store_revises_the_answer, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_store_revises_the_answer));
    rt::gset(n::G__a_clause_was_cut_in_half, rt::def(&SIG__a_clause_was_cut_in_half, vec![], self::_a_clause_was_cut_in_half));
    rt::gset(n::G__store_correcting, rt::def(&SIG__store_correcting, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_store_correcting));
    rt::gset(n::G__draft_index, rt::def(&SIG__draft_index, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_draft_index));
    rt::gset(n::G__a_leaving_said_plain, rt::def(&SIG__a_leaving_said_plain, vec![], self::_a_leaving_said_plain));
    rt::gset(n::G__sudden_loss_reply, rt::def(&SIG__sudden_loss_reply, vec![], self::_sudden_loss_reply));
    rt::gset(n::G__the_words_for_the_child, rt::def(&SIG__the_words_for_the_child, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_words_for_the_child));
    rt::gset(n::G__a_whole_line_module_spoke, rt::def(&SIG__a_whole_line_module_spoke, vec![], self::_a_whole_line_module_spoke));
    rt::gset(n::G__the_words_for_a_child_pool, rt::def(&SIG__the_words_for_a_child_pool, vec![], self::_the_words_for_a_child_pool));
    rt::gset(n::G__the_ask_about_a_child, rt::def(&SIG__the_ask_about_a_child, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_ask_about_a_child));
    rt::gset(n::G__A_HOW_TO, rt::pattern(rt::k(K + 164), &V::Int(2))?);
    rt::gset(n::G__THE_ONE_NAMED, rt::pattern(rt::k(K + 165), &V::Int(2))?);
    rt::gset(n::G__A_PERSON_NAMED, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G__ABOUT_SOMEONE_ELSE, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G__the_name_they_gave, rt::def(&SIG__the_name_they_gave, vec![], self::_the_name_they_gave));
    rt::gset(n::G__about_the_person_the_line_names, rt::def(&SIG__about_the_person_the_line_names, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_about_the_person_the_line_names));
    rt::gset(n::G__a_knowledge_entry_has_it, rt::def(&SIG__a_knowledge_entry_has_it, vec![], self::_a_knowledge_entry_has_it));
    rt::gset(n::G__hurting_reply, rt::def(&SIG__hurting_reply, vec![], self::_hurting_reply));
    rt::gset(n::G__story_goes_on_reply, rt::def(&SIG__story_goes_on_reply, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_story_goes_on_reply));
    rt::gset(n::G__a_story_opened, rt::def(&SIG__a_story_opened, vec![], self::_a_story_opened));
    rt::gset(n::G_REFUSAL, rt::pattern(rt::k(K + 168), &V::Int(0))?);
    rt::gset(n::G__a_refusal, rt::def(&SIG__a_refusal, vec![], self::_a_refusal));
    rt::gset(n::G__is_loss_reply_in, rt::def(&SIG__is_loss_reply_in, vec![], self::_is_loss_reply_in));
    rt::gset(n::G__composer_reading, rt::def(&SIG__composer_reading, vec![], self::_composer_reading));
    rt::gset(n::G__carries_the_answer, rt::def(&SIG__carries_the_answer, vec![], self::_carries_the_answer));
    rt::gset(n::G__a_check_on_the_answer, rt::def(&SIG__a_check_on_the_answer, vec![], self::_a_check_on_the_answer));
    rt::gset(n::G__opens_on_a_job, rt::def(&SIG__opens_on_a_job, vec![], self::_opens_on_a_job));
    rt::gset(n::G__is_a_generic_step, rt::def(&SIG__is_a_generic_step, vec![], self::_is_a_generic_step));
    rt::gset(n::G__named_topics, rt::def(&SIG__named_topics, vec![], self::_named_topics));
    rt::gset(n::G_CHITCHAT, rt::b(B::frozenset, &[rt::k(K + 151).clone()], &[])?);
    rt::gset(n::G__thread_index, rt::def(&SIG__thread_index, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), V::None, rt::k(K + 1 /*  */).clone()], self::_thread_index));
    rt::gset(n::G__answers_this_line, rt::def(&SIG__answers_this_line, vec![], self::_answers_this_line));
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__echoes, rt::def(&SIG__echoes, vec![V::Undef, V::Undef, V::Bool(false)], self::_echoes));
    rt::gset(n::G_AGAIN_FIRST_WORDS, V::Int(16));
    rt::gset(n::G_AGAIN_TAIL_WORDS, V::Int(12));
    rt::gset(n::G__the_answer_again_with_a_tail, rt::def(&SIG__the_answer_again_with_a_tail, vec![], self::_the_answer_again_with_a_tail));
    rt::gset(n::G__the_quoted_repeat, rt::def(&SIG__the_quoted_repeat, vec![], self::_the_quoted_repeat));
    rt::gset(n::G_A_POINTS_BACK, rt::pattern(rt::k(K + 169), &V::Int(2))?);
    rt::gset(n::G__points_back, rt::def(&SIG__points_back, vec![], self::_points_back));
    rt::gset(n::G__a_run_of, rt::def(&SIG__a_run_of, vec![], self::_a_run_of));
    rt::gset(n::G__the_answer_written_out, rt::def(&SIG__the_answer_written_out, vec![], self::_the_answer_written_out));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G__about, rt::def(&SIG__about, vec![], self::_about));
    rt::gset(n::G__strings, rt::def(&SIG__strings, vec![], self::_strings));
    rt::gset(n::G__label, rt::def(&SIG__label, vec![], self::_label));
    rt::gset(n::G__labels, rt::def(&SIG__labels, vec![], self::_labels));
    rt::gset(n::G__stored, rt::def(&SIG__stored, vec![], self::_stored));
    rt::gset(n::G__read_topic, rt::def(&SIG__read_topic, vec![], self::_read_topic));
    rt::gset(n::G__answered, rt::def(&SIG__answered, vec![], self::_answered));
    rt::gset(n::G__match, rt::def(&SIG__match, vec![], self::_match));
    rt::gset(n::G__the_subject_words, rt::def(&SIG__the_subject_words, vec![], self::_the_subject_words));
    rt::gset(n::G__the_lines_own_words, rt::def(&SIG__the_lines_own_words, vec![], self::_the_lines_own_words));
    rt::gset(n::G__the_forms_of, rt::def(&SIG__the_forms_of, vec![], self::_the_forms_of));
    rt::gset(n::G__the_same_word, rt::def(&SIG__the_same_word_2, vec![], self::_the_same_word_2));
    rt::gset(n::G__names_a_word_of, rt::def(&SIG__names_a_word_of, vec![], self::_names_a_word_of));
    rt::gset(n::G__a_card_names_the_line, rt::def(&SIG__a_card_names_the_line, vec![], self::_a_card_names_the_line));
    rt::gset(n::G__a_detail_added_to_the_news, rt::def(&SIG__a_detail_added_to_the_news, vec![], self::_a_detail_added_to_the_news));
    rt::gset(n::G__shares_a_stem, rt::def(&SIG__shares_a_stem, vec![], self::_shares_a_stem));
    rt::gset(n::G_NOT_A_NEW_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 170))?], &[])?);
    rt::gset(n::G__the_word_the_line_added, rt::def(&SIG__the_word_the_line_added, vec![], self::_the_word_the_line_added));
    rt::gset(n::G__says_nothing_new, rt::def(&SIG__says_nothing_new, vec![], self::_says_nothing_new));
    rt::gset(n::G__names_the_word, rt::def(&SIG__names_the_word, vec![], self::_names_the_word));
    rt::gset(n::G__the_answer_that_names_what_the_line_added, rt::def(&SIG__the_answer_that_names_what_the_line_added, vec![], self::_the_answer_that_names_what_the_line_added));
    rt::gset(n::G__a_card_that_names_the_line, rt::def(&SIG__a_card_that_names_the_line, vec![], self::_a_card_that_names_the_line));
    rt::gset(n::G_A_PLAINER_ASK, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G_PLAIN_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 172))?], &[])?);
    rt::gset(n::G__a_line_asking_for_plainer_words, rt::def(&SIG__a_line_asking_for_plainer_words, vec![], self::_a_line_asking_for_plainer_words));
    rt::gset(n::G__says_the_answer_again, rt::def(&SIG__says_the_answer_again, vec![], self::_says_the_answer_again));
    rt::gset(n::G__a_plainer_reading_of_the_same_answer, rt::def(&SIG__a_plainer_reading_of_the_same_answer, vec![], self::_a_plainer_reading_of_the_same_answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
