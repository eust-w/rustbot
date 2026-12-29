//! Generated from `bot/modules/chat.py` by tools/py2rs.py.
//!
//! Small talk: greetings, thanks, short replies, goodbyes and simple feelings.
//!
//! Reads the line the way a friend would. A short reply ("ok", "lol", "nah") answers the bot's
//! last turn, so it is read in that light and answered in kind. A feeling ("I'm knackered",
//! "long day") gets a warm, concrete line back — never a therapist's question. Everything else is
//! left to the modules that know about it: this one passes unless the whole line is small talk.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 438;
const K: u32 = 67377;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 33684;
    pub const G_re: u32 = 33685;
    pub const G_LINGERED_LINE: u32 = 33686;
    pub const G_badnews: u32 = 33687;
    pub const G_circumstance: u32 = 33688;
    pub const G_doubted: u32 = 33689;
    pub const G_fallback: u32 = 33690;
    pub const G_greet_with: u32 = 33691;
    pub const G_nearly: u32 = 33692;
    pub const G_negated: u32 = 33693;
    pub const G_pick: u32 = 33694;
    pub const G_says_it_has_lingered: u32 = 33695;
    pub const G_step_when_low: u32 = 33696;
    pub const G_leaving_reading: u32 = 33697;
    pub const G_limit_line: u32 = 33698;
    pub const G_reads_as_bad_news: u32 = 33699;
    pub const G_reads_like_a_symptom: u32 = 33700;
    pub const G_a_detail_of_the_news: u32 = 33701;
    pub const G_asks_for_news: u32 = 33702;
    pub const G_MORE_OF_THE_NEWS: u32 = 33703;
    pub const G_MORE_OF_THE_NEWS_ARRIVAL: u32 = 33704;
    pub const G_MORE_OF_THE_NEWS_SCORE: u32 = 33705;
    pub const G_reads_as_a_pass: u32 = 33706;
    pub const G_reads_as_a_win_nobody_noticed: u32 = 33707;
    pub const G_reads_as_a_prize_in_a_message: u32 = 33708;
    pub const G_reads_as_good_news: u32 = 33709;
    pub const G_reply_for_a_win_from_a_past_year: u32 = 33710;
    pub const G_hope: u32 = 33711;
    pub const G_matters: u32 = 33712;
    pub const G_obstacle: u32 = 33713;
    pub const G_plan_steps: u32 = 33714;
    pub const G_asks_what_today_is: u32 = 33715;
    pub const G_another_size: u32 = 33716;
    pub const G__NO_REASON: u32 = 33717;
    pub const G_the_body_is_short_of_sleep: u32 = 33718;
    pub const G_breeds: u32 = 33719;
    pub const G_topics: u32 = 33720;
    pub const G_ADDRESSED: u32 = 33721;
    pub const G_EMOTION_WORDS: u32 = 33722;
    pub const G_THANKS_NOISE: u32 = 33723;
    pub const G_ANSWERING_A_QUOTED_ASK: u32 = 33724;
    pub const G_cue_about_person: u32 = 33725;
    pub const G_the_manners_question: u32 = 33726;
    pub const G_verdicts_a_thing: u32 = 33727;
    pub const G_shortage_of: u32 = 33728;
    pub const G_loss_reading: u32 = 33729;
    pub const G_onscreen: u32 = 33730;
    pub const G_unseen_reading: u32 = 33731;
    pub const G_harm_reading: u32 = 33732;
    pub const G_saidby_reading: u32 = 33733;
    pub const G_answer_reaction: u32 = 33734;
    pub const G_repair: u32 = 33735;
    pub const G_said_about_me: u32 = 33736;
    pub const G_DEEDS_WITH_A_CARD: u32 = 33737;
    pub const G_amends_to: u32 = 33738;
    pub const G_deed_of: u32 = 33739;
    pub const G_owns_the_deed: u32 = 33740;
    pub const G_with_the_feeling_named: u32 = 33741;
    pub const G_reading_reply: u32 = 33742;
    pub const G_urgent_reading: u32 = 33743;
    pub const G_stepwords: u32 = 33744;
    pub const G_verdict_reply: u32 = 33745;
    pub const G_doubt_reply: u32 = 33746;
    pub const G_occasionplan: u32 = 33747;
    pub const G_SOMEONE_TROUBLE: u32 = 33748;
    pub const G_WHO_SAID: u32 = 33749;
    pub const G_about: u32 = 33750;
    pub const G_about_the_person: u32 = 33751;
    pub const G_current: u32 = 33752;
    pub const G_person: u32 = 33753;
    pub const G_person_named: u32 = 33754;
    pub const G_trouble: u32 = 33755;
    pub const G_user: u32 = 33756;
    pub const G_you: u32 = 33757;
    pub const G_ack: u32 = 33758;
    pub const G__last_said: u32 = 33759;
    pub const G_remedy: u32 = 33760;
    pub const G_stuck_line: u32 = 33761;
    pub const G_thread: u32 = 33762;
    pub const G_JUDGEMENT_AFTER: u32 = 33763;
    pub const G_JUDGEMENT_NOUNS: u32 = 33764;
    pub const G__safety_thread: u32 = 33765;
    pub const G_names_nothing: u32 = 33766;
    pub const G__content_words: u32 = 33767;
    pub const G__same_again: u32 = 33768;
    pub const G_step_after: u32 = 33769;
    pub const G_passing_the_time: u32 = 33770;
    pub const G_the_years: u32 = 33771;
    pub const G_talked_to: u32 = 33772;
    pub const G_limits: u32 = 33773;
    pub const G_portions: u32 = 33774;
    pub const G_facts: u32 = 33775;
    pub const G_hours_after: u32 = 33776;
    pub const G_limit: u32 = 33777;
    pub const G_meant: u32 = 33778;
    pub const G_pile: u32 = 33779;
    pub const G_repeat: u32 = 33780;
    pub const G_tried: u32 = 33781;
    pub const G_more: u32 = 33782;
    pub const G_returned: u32 = 33783;
    pub const G_topic_memory: u32 = 33784;
    pub const G_A_MOVE: u32 = 33785;
    pub const G_a_person_getting_better: u32 = 33786;
    pub const G_nobody_around: u32 = 33787;
    pub const G_lookup: u32 = 33788;
    pub const G_travel_kb: u32 = 33789;
    pub const G_lexicon: u32 = 33790;
    pub const G_understanding: u32 = 33791;
    pub const G_KNOWN_PLACES: u32 = 33792;
    pub const G_PRIORITY: u32 = 33793;
    pub const G_ANSWERS: u32 = 33794;
    pub const G_TOKEN: u32 = 33795;
    pub const G_GREET_CORE: u32 = 33796;
    pub const G_GREET_FILLER: u32 = 33797;
    pub const G_THANKS_CORE: u32 = 33798;
    pub const G_THANKS_LOOSE: u32 = 33799;
    pub const G_HELP_ONLY: u32 = 33800;
    pub const G_THANKS_FILLER: u32 = 33801;
    pub const G_ACK_WORDS: u32 = 33802;
    pub const G_LAUGH_WORDS: u32 = 33803;
    pub const G_LAUGHTER: u32 = 33804;
    pub const G_SAYS_TOO_MUCH: u32 = 33805;
    pub const G_NO_WORDS: u32 = 33806;
    pub const G_NO_REFUSAL_CONTENT: u32 = 33807;
    pub const G_NOT_A_REFUSAL: u32 = 33808;
    pub const G__only_a_refusal: u32 = 33809;
    pub const G_A_MOOD_SAID_PLAINLY: u32 = 33810;
    pub const G_A_VERDICT_WORD: u32 = 33811;
    pub const G_A_VERDICT_WITH_A_ROLE: u32 = 33812;
    pub const G_NOT_A_BARE_VERDICT: u32 = 33813;
    pub const G_A_VERDICT_SAID_ALONE: u32 = 33814;
    pub const G_A_VERDICT_ON_ITS_OWN: u32 = 33815;
    pub const G_OWN_WORTH: u32 = 33816;
    pub const G_OWN_TRAIT: u32 = 33817;
    pub const G_SOCIAL_TRAIT_SETTING: u32 = 33818;
    pub const G_EVERYTHING_WRONG: u32 = 33819;
    pub const G_OWN_HARSH: u32 = 33820;
    pub const G_LET_SOMEONE_DOWN: u32 = 33821;
    pub const G_KEEPS_FAILING: u32 = 33822;
    pub const G_NOT_THE_PERSONS_OWN: u32 = 33823;
    pub const G_SELF_SUBJECT: u32 = 33824;
    pub const G__keeps_failing_theirs: u32 = 33825;
    pub const G__letting_someone_down: u32 = 33826;
    pub const G_ROLE_YOU_CAN_FAIL: u32 = 33827;
    pub const G_NOT_FAIR: u32 = 33828;
    pub const G_NOT_GREAT: u32 = 33829;
    pub const G_ASKS_A_QUESTION: u32 = 33830;
    pub const G_SELF_WORDS: u32 = 33831;
    pub const G__about_themselves: u32 = 33832;
    pub const G_FIRST_COPULA: u32 = 33833;
    pub const G_LEAD_IN_JUDGEMENT: u32 = 33834;
    pub const G_NOT_FAIR_WORDS: u32 = 33835;
    pub const G_OTHER_SUBJECT: u32 = 33836;
    pub const G__themselves_unfair: u32 = 33837;
    pub const G_REACTION_WORDS: u32 = 33838;
    pub const G_REACTION_WHAT_A: u32 = 33839;
    pub const G_REACTION_LEAD: u32 = 33840;
    pub const G_REACTION_TAIL: u32 = 33841;
    pub const G_REACTION_SUBJECT: u32 = 33842;
    pub const G_REACTION_COPULA: u32 = 33843;
    pub const G_REACTION_HOW: u32 = 33844;
    pub const G_REACTION_SIGH: u32 = 33845;
    pub const G_REACTION_SIGH_WORD: u32 = 33846;
    pub const G_REACTION_BARE_GOOD: u32 = 33847;
    pub const G_REACTION_BARE_FUNNY: u32 = 33848;
    pub const G__the_answer_met_it_as_news: u32 = 33849;
    pub const G__a_loss_before: u32 = 33850;
    pub const G__a_thread_to_come_back_to: u32 = 33851;
    pub const G__news_before: u32 = 33852;
    pub const G__nobody_would_call_it_nice: u32 = 33853;
    pub const G_REACTION_CHEERFUL: u32 = 33854;
    pub const G_AGREEMENT_ONLY: u32 = 33855;
    pub const G_GRUMBLE: u32 = 33856;
    pub const G_WEATHER: u32 = 33857;
    pub const G__the_agreement_pool: u32 = 33858;
    pub const G__reaction: u32 = 33859;
    pub const G__reaction_pool: u32 = 33860;
    pub const G_GOOD_NEWS_TURN: u32 = 33861;
    pub const G_OWN_WIN: u32 = 33862;
    pub const G_OWN_SETBACK: u32 = 33863;
    pub const G__turns_on_news: u32 = 33864;
    pub const G_ASKED_AFTER: u32 = 33865;
    pub const G__asks_after: u32 = 33866;
    pub const G_JUDGEMENT_TIME: u32 = 33867;
    pub const G_SELF_COPULA: u32 = 33868;
    pub const G__judged_as_a_noun: u32 = 33869;
    pub const G__when_not_why: u32 = 33870;
    pub const G_HARSH_WORDS: u32 = 33871;
    pub const G__judged_a_role: u32 = 33872;
    pub const G__judgement: u32 = 33873;
    pub const G_DONT_KNOW_WORDS: u32 = 33874;
    pub const G_BYE_CORE: u32 = 33875;
    pub const G_BYE_FILLER: u32 = 33876;
    pub const G_BYE_TIME: u32 = 33877;
    pub const G_BYE_VERB: u32 = 33878;
    pub const G_SMILES: u32 = 33879;
    pub const G_JOKE_ASK: u32 = 33880;
    pub const G_JOKE_ASKED: u32 = 33881;
    pub const G_RUNTIME_LIMIT: u32 = 33882;
    pub const G_JOKE_ADVICE: u32 = 33883;
    pub const G_PICK_WORDS: u32 = 33884;
    pub const G_WANTS_A_THING: u32 = 33885;
    pub const G_ASKS_ALOUD: u32 = 33886;
    pub const G_JOKES: u32 = 33887;
    pub const G_SHORT_JOKES: u32 = 33888;
    pub const G_ROLE_STOP: u32 = 33889;
    pub const G_COMPARED_ROLE: u32 = 33890;
    pub const G_ROLE_TO_PEOPLE: u32 = 33891;
    pub const G_ROLE: u32 = 33892;
    pub const G_ROLE_WORK: u32 = 33893;
    pub const G_NOT_A_ROLE_AFTER_ARTICLE: u32 = 33894;
    pub const G_AGE_BEFORE_A_ROLE: u32 = 33895;
    pub const G_PLAIN_TAIL: u32 = 33896;
    pub const G_OUT_OF_WORK: u32 = 33897;
    pub const G_RETIRED: u32 = 33898;
    pub const G_RETIRED_ASKING: u32 = 33899;
    pub const G_PLACE: u32 = 33900;
    pub const G_PLACE_TAIL: u32 = 33901;
    pub const G_PLACE_MOST: u32 = 33902;
    pub const G_PLACE_LAST: u32 = 33903;
    pub const G_PLACE_IDIOM: u32 = 33904;
    pub const G_PLACE_SPAN: u32 = 33905;
    pub const G_PLACE_NONE: u32 = 33906;
    pub const G_PLACE_POINTS: u32 = 33907;
    pub const G_GROWN_IN: u32 = 33908;
    pub const G_PLACE_POSITION: u32 = 33909;
    pub const G_PLACE_NOBODY: u32 = 33910;
    pub const G_AWAY_WORDS: u32 = 33911;
    pub const G_MOVING: u32 = 33912;
    pub const G_PLACE_THING_OPENS: u32 = 33913;
    pub const G_PLACE_TIME: u32 = 33914;
    pub const G_PLACE_TIME_OPENS: u32 = 33915;
    pub const G_TRIP: u32 = 33916;
    pub const G_PET_ANIMALS: u32 = 33917;
    pub const G_PET: u32 = 33918;
    pub const G_PET_ANY: u32 = 33919;
    pub const G_GOOD_NEWS: u32 = 33920;
    pub const G_LOST_JOB: u32 = 33921;
    pub const G__a_job_that_went: u32 = 33922;
    pub const G_JOB_STEP_ASK: u32 = 33923;
    pub const G__the_ask_after_a_job_that_went: u32 = 33924;
    pub const G_LOST_WEIGHT: u32 = 33925;
    pub const G_BAD_NEWS: u32 = 33926;
    pub const G_TIME_COUNT: u32 = 33927;
    pub const G_WHEN_DONE: u32 = 33928;
    pub const G_WITH_COMPANY: u32 = 33929;
    pub const G_WENT_TO: u32 = 33930;
    pub const G_WENT_TO_COMPANY: u32 = 33931;
    pub const G_WENT_TO_SEE: u32 = 33932;
    pub const G_WENT_TO_SEE_COMPANY: u32 = 33933;
    pub const G_WATCHED_THINGS: u32 = 33934;
    pub const G_WATCHED_DESCRIBER: u32 = 33935;
    pub const G_SAID_POOR: u32 = 33936;
    pub const G_NOT_A_NIGHT_OUT: u32 = 33937;
    pub const G__not_a_night_out: u32 = 33938;
    pub const G_NOT_A_PLACE_START: u32 = 33939;
    pub const G_WENT_WRONG: u32 = 33940;
    pub const G_WENT_WELL: u32 = 33941;
    pub const G_POOR_THING: u32 = 33942;
    pub const G__poor_word: u32 = 33943;
    pub const G_VERDICT_WELL: u32 = 33944;
    pub const G_VERDICT_POOR: u32 = 33945;
    pub const G_WENT_BAD_WEATHER: u32 = 33946;
    pub const G_STATUS: u32 = 33947;
    pub const G_JUST_DONE: u32 = 33948;
    pub const G_JUST_STARTED: u32 = 33949;
    pub const G_CAME_BACK: u32 = 33950;
    pub const G_BACK_FROM: u32 = 33951;
    pub const G_BEEN_TO: u32 = 33952;
    pub const G_WENT_TO_ANY: u32 = 33953;
    pub const G_TRIP_NOT_YET: u32 = 33954;
    pub const G_SOME_WHEN: u32 = 33955;
    pub const G_TRIP_TIME_TAIL: u32 = 33956;
    pub const G_TRIP_SHORT_COUNTRIES: u32 = 33957;
    pub const G_PRESENCE: u32 = 33958;
    pub const G_PAUSE: u32 = 33959;
    pub const G__LOST_TAIL: u32 = 33960;
    pub const G_LOST_ONLY: u32 = 33961;
    pub const G__AT_IT_TAIL: u32 = 33962;
    pub const G_AT_IT: u32 = 33963;
    pub const G__HOW_LONG_AT_IT: u32 = 33964;
    pub const G__asked_about_the_effort: u32 = 33965;
    pub const G__A_FORM: u32 = 33966;
    pub const G__A_THING_TO_MAKE: u32 = 33967;
    pub const G_STUCK_FEELING: u32 = 33968;
    pub const G__STUCK_ON: u32 = 33969;
    pub const G__STUCK_TAIL: u32 = 33970;
    pub const G_STUCK_ON_A_FORM: u32 = 33971;
    pub const G_STUCK_ON_A_THING: u32 = 33972;
    pub const G_RETURNED: u32 = 33973;
    pub const G_BID: u32 = 33974;
    pub const G_LEAVING: u32 = 33975;
    pub const G_HOME_AGAIN: u32 = 33976;
    pub const G_UNDERWAY: u32 = 33977;
    pub const G_IN_BED: u32 = 33978;
    pub const G_AWAKE_SINCE: u32 = 33979;
    pub const G_ERRAND: u32 = 33980;
    pub const G_WISH_LUCK: u32 = 33981;
    pub const G_NEWS_REPLIES: u32 = 33982;
    pub const G__as_a_pattern: u32 = 33983;
    pub const G_HANDS_IT_BACK: u32 = 33984;
    pub const G_hands_it_back: u32 = 33985;
    pub const G_POSITIVE: u32 = 33986;
    pub const G_FEELINGS: u32 = 33987;
    pub const G_FLAT_IDIOM: u32 = 33988;
    pub const G_NOT_LANDED: u32 = 33989;
    pub const G_GOOD_NEWS_SAID: u32 = 33990;
    pub const G_ANY_WORLD_NEWS_ON: u32 = 33991;
    pub const G_NOT_GLAD_WORDS: u32 = 33992;
    pub const G_ANNOUNCED_ONE: u32 = 33993;
    pub const G_NEWS_AFTER: u32 = 33994;
    pub const G_ASKED_ABOUT_THE_BOT: u32 = 33995;
    pub const G_SELF_INSULT: u32 = 33996;
    pub const G_MOOD_FOR: u32 = 33997;
    pub const G_NOT_MYSELF: u32 = 33998;
    pub const G_THING_WORDS: u32 = 33999;
    pub const G__a_thing_in_front: u32 = 34000;
    pub const G_SPENT_MONEY: u32 = 34001;
    pub const G_LOW_THING: u32 = 34002;
    pub const G_TIRED_PERSISTENT: u32 = 34003;
    pub const G_TIRED_DESPITE_SLEEP: u32 = 34004;
    pub const G_SLEEP_WORD: u32 = 34005;
    pub const G_ACT_GERUND: u32 = 34006;
    pub const G_IRREGULAR_DEED: u32 = 34007;
    pub const G_DEED_TAIL: u32 = 34008;
    pub const G_GUILT_WORD: u32 = 34009;
    pub const G_GUILT_DEED: u32 = 34010;
    pub const G_REGRET_DEED: u32 = 34011;
    pub const G_SICK_DEED: u32 = 34012;
    pub const G_BODY_FEELING_SHAPE: u32 = 34013;
    pub const G_BODY_PART_FEELING: u32 = 34014;
    pub const G_BODY_AT_THOUGHT: u32 = 34015;
    pub const G_BODY_BEFORE_AN_EVENT: u32 = 34016;
    pub const G_THOUGHT_UNNAMED: u32 = 34017;
    pub const G_SYMPTOM_IN_LINE: u32 = 34018;
    pub const G_ASKS_IF_NORMAL: u32 = 34019;
    pub const G_BUG_NAMED: u32 = 34020;
    pub const G_BODY_FEELING_WORDS: u32 = 34021;
    pub const G__body_is_a_feeling: u32 = 34022;
    pub const G__the_kind_of_worry: u32 = 34023;
    pub const G__line_as_read: u32 = 34024;
    pub const G__a_limit: u32 = 34025;
    pub const G__SAY: u32 = 34026;
    pub const G__THING: u32 = 34027;
    pub const G__TAIL: u32 = 34028;
    pub const G__HOW_I_READ_IT: u32 = 34029;
    pub const G__A_LIFE: u32 = 34030;
    pub const G__A_LOOSE_VERDICT: u32 = 34031;
    pub const G__THEIR_OWN_LIFE: u32 = 34032;
    pub const G__NOT_A_VERDICT_YET: u32 = 34033;
    pub const G__their_own_call: u32 = 34034;
    pub const G_AVOIDED_FEELING: u32 = 34035;
    pub const G__without_the_feeling_avoided: u32 = 34036;
    pub const G_FEELING_LEAD: u32 = 34037;
    pub const G_FEELING_SELF: u32 = 34038;
    pub const G_NOT_WORDS: u32 = 34039;
    pub const G_NOT_FILLERS: u32 = 34040;
    pub const G__negated: u32 = 34041;
    pub const G_CORRECTION_MARKERS: u32 = 34042;
    pub const G__denies_an_earlier_word: u32 = 34043;
    pub const G_NOT_HAPPY_ABOUT: u32 = 34044;
    pub const G_INTENSIFIERS: u32 = 34045;
    pub const G_INTENSIFIER_PAIRS: u32 = 34046;
    pub const G_DETERMINERS: u32 = 34047;
    pub const G_STATE_NOUNS: u32 = 34048;
    pub const G_OWN_STATES: u32 = 34049;
    pub const G_COPULA: u32 = 34050;
    pub const G_FUNCTION_WORDS: u32 = 34051;
    pub const G_STILL_ON_THEM: u32 = 34052;
    pub const G_FOND_OF_ME: u32 = 34053;
    pub const G_NOT_FOND: u32 = 34054;
    pub const G_FOND_REPLIES: u32 = 34055;
    pub const G__fond_of_the_bot: u32 = 34056;
    pub const G_MISS_ME: u32 = 34057;
    pub const G_MISS_YOU_REPLIES: u32 = 34058;
    pub const G_KIND_TO_ME: u32 = 34059;
    pub const G_PRAISED_ANSWER: u32 = 34060;
    pub const G_BARE_PRAISE: u32 = 34061;
    pub const G_DOUBT_FRAME: u32 = 34062;
    pub const G_BEFORE_PRAISE: u32 = 34063;
    pub const G_THANKS_AFTER: u32 = 34064;
    pub const G__praised_the_answer: u32 = 34065;
    pub const G_KIND_REPLIES: u32 = 34066;
    pub const G_ILL_SELF: u32 = 34067;
    pub const G_COLD_NAMED: u32 = 34068;
    pub const G_COMPLAINT_ONLY: u32 = 34069;
    pub const G_COLD_SORE: u32 = 34070;
    pub const G_COLD_SORE_FEELING: u32 = 34071;
    pub const G_COLD_SYMPTOM: u32 = 34072;
    pub const G_SAME_COLD: u32 = 34073;
    pub const G_NO_NOSE_WORDS: u32 = 34074;
    pub const G__the_same_cold_again: u32 = 34075;
    pub const G_ABILITY_WORDS: u32 = 34076;
    pub const G_ROUGH_DAY: u32 = 34077;
    pub const G_WHAT_A_DAY: u32 = 34078;
    pub const G_A_STRETCH: u32 = 34079;
    pub const G_A_STRETCH_THAT_DRAGS: u32 = 34080;
    pub const G__a_stretch_that_drags: u32 = 34081;
    pub const G_VENTED: u32 = 34082;
    pub const G_WORRY_FEELING: u32 = 34083;
    pub const G_WORRY_EVENT: u32 = 34084;
    pub const G_WORRY_PERSON: u32 = 34085;
    pub const G_WORRY_ABOUT_THING: u32 = 34086;
    pub const G_WORRY_WHEN: u32 = 34087;
    pub const G_CANT: u32 = 34088;
    pub const G_NOT_THE_SUBJECT: u32 = 34089;
    pub const G_INABILITY: u32 = 34090;
    pub const G_CANT_OPENING: u32 = 34091;
    pub const G_SPAN_TAIL: u32 = 34092;
    pub const G_ITS_BEEN: u32 = 34093;
    pub const G_LONG_SPAN: u32 = 34094;
    pub const G_STUCK: u32 = 34095;
    pub const G_STUCK_SAFETY: u32 = 34096;
    pub const G_NEG: u32 = 34097;
    pub const G_STUCK_IDIOM: u32 = 34098;
    pub const G_STUCK_OBJECT: u32 = 34099;
    pub const G_STUCK_SELF: u32 = 34100;
    pub const G_STUCK_DOES_SOMETHING: u32 = 34101;
    pub const G_STUCK_A_DEGREE_OR_A_TIME: u32 = 34102;
    pub const G_STUCK_AN_OBJECT: u32 = 34103;
    pub const G__doing_something_to_a_thing: u32 = 34104;
    pub const G_STUCK_REASON: u32 = 34105;
    pub const G_STUCK_FIXABLE: u32 = 34106;
    pub const G_STUCK_LOSS: u32 = 34107;
    pub const G_said_loss: u32 = 34108;
    pub const G_REPLIES: u32 = 34109;
    pub const G_OPINIONS: u32 = 34110;
    pub const G_CONTEXT_CHAT: u32 = 34111;
    pub const G__BOT_DAY: u32 = 34112;
    pub const G__EVENING: u32 = 34113;
    pub const G_PLANS_ASK: u32 = 34114;
    pub const G_PLANS_REPLIES: u32 = 34115;
    pub const G_PLANS_FILLER: u32 = 34116;
    pub const G__asks_about_plans: u32 = 34117;
    pub const G_BOT_ABOUT: u32 = 34118;
    pub const G_BOT_NOT_A_FEELING: u32 = 34119;
    pub const G_BOT_FEELING_WORDS: u32 = 34120;
    pub const G_BOT_FREQUENCY: u32 = 34121;
    pub const G_BOT_HOW_MUCH_OR_WHEN: u32 = 34122;
    pub const G_BOT_FEELING_ASK: u32 = 34123;
    pub const G_FEELING_NAMES: u32 = 34124;
    pub const G_BOT_MOOD_ASK: u32 = 34125;
    pub const G__a_feeling_named: u32 = 34126;
    pub const G_BOT_FEELING_REPLIES: u32 = 34127;
    pub const G_BOT_FEELING_NAMED: u32 = 34128;
    pub const G_BOT_FEELING_NAME_OF: u32 = 34129;
    pub const G__a_feeling_about_me: u32 = 34130;
    pub const G_SELF_ABOUT: u32 = 34131;
    pub const G_SELF_AFTER: u32 = 34132;
    pub const G_BOT_LIFE: u32 = 34133;
    pub const G_BOT_LIFE_AREA: u32 = 34134;
    pub const G__about_bot_life: u32 = 34135;
    pub const G__as_meant: u32 = 34136;
    pub const G_BOT_DOINGS: u32 = 34137;
    pub const G_BOT_WHEREABOUTS: u32 = 34138;
    pub const G_BOT_DOINGS_AHEAD: u32 = 34139;
    pub const G_AHEAD_TIME: u32 = 34140;
    pub const G_BEHIND_TIME: u32 = 34141;
    pub const G_BOT_NEVER: u32 = 34142;
    pub const G_BOT_DOINGS_BARE: u32 = 34143;
    pub const G_BEEN_UP_TO_SPAN: u32 = 34144;
    pub const G__a_shape_no_list_knows: u32 = 34145;
    pub const G__doings_pool: u32 = 34146;
    pub const G__a_sign_off_with_a_time: u32 = 34147;
    pub const G__about_bot_doings: u32 = 34148;
    pub const G__about_bot: u32 = 34149;
    pub const G_WHAT_ARE_YOU_CAN_DO: u32 = 34150;
    pub const G__self_only: u32 = 34151;
    pub const G__opinion: u32 = 34152;
    pub const G__context_follow_up: u32 = 34153;
    pub const G_A_LABEL_ON_THE_PERSON: u32 = 34154;
    pub const G_AE: u32 = 34155;
    pub const G_BUSY_RE: u32 = 34156;
    pub const G_BUSY_WORK: u32 = 34157;
    pub const G_LOAD_THING: u32 = 34158;
    pub const G_LOAD_WORD: u32 = 34159;
    pub const G_LOAD_TOOK_ON: u32 = 34160;
    pub const G_OVERLOAD: u32 = 34161;
    pub const G_LOAD_ASK: u32 = 34162;
    pub const G_LOAD_TURNED: u32 = 34163;
    pub const G_LOAD_SOMEONE_ELSE: u32 = 34164;
    pub const G_LOAD_FEELS: u32 = 34165;
    pub const G_PLAN_RE: u32 = 34166;
    pub const G_PLAN_STOP: u32 = 34167;
    pub const G_PLAN_TROUBLE: u32 = 34168;
    pub const G_PLAN_WORRY: u32 = 34169;
    pub const G_SORRY_TALK: u32 = 34170;
    pub const G_SAY_SOMETHING: u32 = 34171;
    pub const G_ASK_WHETHER_TO_SPEAK: u32 = 34172;
    pub const G_GO_AWAY: u32 = 34173;
    pub const G_VAGUE_WORDS: u32 = 34174;
    pub const G_SOFTEN: u32 = 34175;
    pub const G_INTENT_RE: u32 = 34176;
    pub const G_NEXT_REST: u32 = 34177;
    pub const G_NEXT_ACT: u32 = 34178;
    pub const G_NEXT_UP: u32 = 34179;
    pub const G_MY_NIGHT: u32 = 34180;
    pub const G_NOT_MY_NIGHT: u32 = 34181;
    pub const G_NEED_FOR: u32 = 34182;
    pub const G_NEED_RE: u32 = 34183;
    pub const G_QUESTION_STARTERS: u32 = 34184;
    pub const G_DOUBT: u32 = 34185;
    pub const G_INTENT_CONDITION: u32 = 34186;
    pub const G_EVENT_RE: u32 = 34187;
    pub const G_INTENT_STOP: u32 = 34188;
    pub const G_WANTED: u32 = 34189;
    pub const G_FEELING_WANT: u32 = 34190;
    pub const G_FEELING_THING: u32 = 34191;
    pub const G_LEAVE_SOMEONE: u32 = 34192;
    pub const G_STOPS_TOGETHER: u32 = 34193;
    pub const G_SAYS_NOTHING: u32 = 34194;
    pub const G_EVENT_OUTING: u32 = 34195;
    pub const G_EVENT_TIRED: u32 = 34196;
    pub const G_EVENT_STATE: u32 = 34197;
    pub const G__a_trip: u32 = 34198;
    pub const G__answers_it: u32 = 34199;
    pub const G__intent: u32 = 34200;
    pub const G__as_typed: u32 = 34201;
    pub const G__ON_THE_JOB: u32 = 34202;
    pub const G__THE_RUN_OF_IT: u32 = 34203;
    pub const G__a_detail_on_the_job: u32 = 34204;
    pub const G_A_RATE_OF_MONEY: u32 = 34205;
    pub const G_A_JUDGEMENT_ON_A_FIGURE: u32 = 34206;
    pub const G__overloaded: u32 = 34207;
    pub const G_JUDGED: u32 = 34208;
    pub const G__CONSIDERING: u32 = 34209;
    pub const G__CONSIDERING_TO: u32 = 34210;
    pub const G__judged: u32 = 34211;
    pub const G__STATEMENT: u32 = 34212;
    pub const G__BARE_DOING: u32 = 34213;
    pub const G__judged_thing: u32 = 34214;
    pub const G_AGAIN_ONLY: u32 = 34215;
    pub const G_NOT_AGAIN: u32 = 34216;
    pub const G_HOW_TO_ASKED: u32 = 34217;
    pub const G_THE_STEPS_AGAIN: u32 = 34218;
    pub const G_LOOKING_FORWARD: u32 = 34219;
    pub const G__the_steps_again: u32 = 34220;
    pub const G__a_care_turn: u32 = 34221;
    pub const G__short_talk: u32 = 34222;
    pub const G__a_forecast: u32 = 34223;
    pub const G_FEELING_POOLS: u32 = 34224;
    pub const G_FEELING_SAID: u32 = 34225;
    pub const G__tokens: u32 = 34226;
    pub const G__name: u32 = 34227;
    pub const G__the_lost_thread_asked: u32 = 34228;
    pub const G__after_a_lost_thread: u32 = 34229;
    pub const G__the_weight_said: u32 = 34230;
    pub const G_AHEAD: u32 = 34231;
    pub const G_NEEDS_AHEAD: u32 = 34232;
    pub const G_NOT_PROUD: u32 = 34233;
    pub const G_PROUD_OF_MYSELF: u32 = 34234;
    pub const G_PROUD_OF_ANOTHER: u32 = 34235;
    pub const G_CHEER_IN_LOSS: u32 = 34236;
    pub const G_CHEER_KINDS: u32 = 34237;
    pub const G__NOTHING_MUCH_FILLER: u32 = 34238;
    pub const G__NOTHING_MUCH_BETWEEN: u32 = 34239;
    pub const G__NOTHING_MUCH_DO: u32 = 34240;
    pub const G__NOTHING_MUCH_AFTER: u32 = 34241;
    pub const G__NOTHING_MUCH_TAIL: u32 = 34242;
    pub const G__nothing_much_span: u32 = 34243;
    pub const G__says_nothing_much: u32 = 34244;
    pub const G__the_line_on_the_screen: u32 = 34245;
    pub const G__thanks_that_fit: u32 = 34246;
    pub const G_FIRST_LINE_POOL: u32 = 34247;
    pub const G__reply: u32 = 34248;
    pub const G__the_part_of_day: u32 = 34249;
    pub const G__says_the_time_of_day: u32 = 34250;
    pub const G__mid_chat: u32 = 34251;
    pub const G__just_met: u32 = 34252;
    pub const G_PLAN_CLAUSE_OPENS: u32 = 34253;
    pub const G_PLAN_THINGS_OPEN: u32 = 34254;
    pub const G_PLAN_VERB_OPENS: u32 = 34255;
    pub const G__ing: u32 = 34256;
    pub const G__plan_clause: u32 = 34257;
    pub const G__is_greeting: u32 = 34258;
    pub const G_THANKS_FOR: u32 = 34259;
    pub const G_HOW_THEY_ARE_LINE: u32 = 34260;
    pub const G_ANSWERS_HOW_ARE_YOU: u32 = 34261;
    pub const G_NOT_GOOD: u32 = 34262;
    pub const G_HEDGE_LEAD: u32 = 34263;
    pub const G_HEDGE_TAIL: u32 = 34264;
    pub const G_ASKED_HOW_ARE_YOU: u32 = 34265;
    pub const G__a_hedge_answering_the_question: u32 = 34266;
    pub const G_HEDGED_OK_LINE: u32 = 34267;
    pub const G_HEDGED_LOW_LINE: u32 = 34268;
    pub const G_DENIAL_FILLER: u32 = 34269;
    pub const G__denies_a_good_word: u32 = 34270;
    pub const G__is_thanks: u32 = 34271;
    pub const G_A_NOD_BEFORE: u32 = 34272;
    pub const G_A_FIRM_NO: u32 = 34273;
    pub const G__without_the_at_all: u32 = 34274;
    pub const G__without_the_nod: u32 = 34275;
    pub const G_HOW_ARE_YOU: u32 = 34276;
    pub const G_HOW_ARE_YOU_CONTENT: u32 = 34277;
    pub const G__is_howareyou: u32 = 34278;
    pub const G_THE_MAKE: u32 = 34279;
    pub const G__asks_about_the_make: u32 = 34280;
    pub const G__is_bye: u32 = 34281;
    pub const G_LEAVES_ONLY: u32 = 34282;
    pub const G_LEAVING_WORDS: u32 = 34283;
    pub const G_DESCRIBES_THE_DAY: u32 = 34284;
    pub const G__leaves: u32 = 34285;
    pub const G_NIGHT_SIGNOFF: u32 = 34286;
    pub const G__bye_kind: u32 = 34287;
    pub const G__ending_bye: u32 = 34288;
    pub const G_EARLY_NIGHTS: u32 = 34289;
    pub const G_OTHER_AWAKE: u32 = 34290;
    pub const G_LOSS: u32 = 34291;
    pub const G_OTHER_SLEPT: u32 = 34292;
    pub const G_SPEAKER_LOST: u32 = 34293;
    pub const G_SORE_NIGHTS: u32 = 34294;
    pub const G_SYMPTOM: u32 = 34295;
    pub const G_END_OF_ROPE: u32 = 34296;
    pub const G_WORRY: u32 = 34297;
    pub const G_FREQUENCY_ONLY: u32 = 34298;
    pub const G_NIGHT_FREQUENCY: u32 = 34299;
    pub const G_NIGHT_FREQUENCY_KEPT: u32 = 34300;
    pub const G_BODY_FREQUENCY: u32 = 34301;
    pub const G_BODY_FREQUENCY_KEPT: u32 = 34302;
    pub const G__frequency_of_the_last_trouble: u32 = 34303;
    pub const G__A_CHILD_OR_THEM: u32 = 34304;
    pub const G__answers_has_the_frequency: u32 = 34305;
    pub const G__frequency_is_the_turn: u32 = 34306;
    pub const G_after: u32 = 34307;
    pub const G__early_start: u32 = 34308;
    pub const G__worry_kind: u32 = 34309;
    pub const G_SKILL: u32 = 34310;
    pub const G__without_skills: u32 = 34311;
    pub const G_EMOTION_FEELING: u32 = 34312;
    pub const G_PANIC_NOW: u32 = 34313;
    pub const G_PANIC_SOMEONE_ELSE: u32 = 34314;
    pub const G_SELF_CUE: u32 = 34315;
    pub const G_LOST_THE_THREAD: u32 = 34316;
    pub const G_THING_OF: u32 = 34317;
    pub const G_BARE_FILLER: u32 = 34318;
    pub const G_A_THANK_YOU_AT_THE_END: u32 = 34319;
    pub const G_PLAIN_GOOD_WORDS: u32 = 34320;
    pub const G_PLAIN_GOOD_ASKED: u32 = 34321;
    pub const G_PLAIN_GOOD_FRAME: u32 = 34322;
    pub const G_PLAIN_GOOD_FILLERS: u32 = 34323;
    pub const G_PLAIN_GOOD_TAIL: u32 = 34324;
    pub const G__the_bot_just_asked_them: u32 = 34325;
    pub const G_GOOD_POOLS: u32 = 34326;
    pub const G__a_thank_you_taken_off: u32 = 34327;
    pub const G__a_plain_good_answer: u32 = 34328;
    pub const G_MEANT_LEADS: u32 = 34329;
    pub const G__bare_feeling: u32 = 34330;
    pub const G_PERSON_WORDS: u32 = 34331;
    pub const G_CONTRACTIONS: u32 = 34332;
    pub const G_CAUSES_THE_FEELING: u32 = 34333;
    pub const G_HABIT_VERBS: u32 = 34334;
    pub const G_RELIEF_SAID: u32 = 34335;
    pub const G__says_relief: u32 = 34336;
    pub const G_CLAUSE_JOIN: u32 = 34337;
    pub const G_CLAUSE_SUBJECT: u32 = 34338;
    pub const G__starts_a_clause: u32 = 34339;
    pub const G__in_its_clause: u32 = 34340;
    pub const G__owned_by_a_thing: u32 = 34341;
    pub const G_OWN_BEEN: u32 = 34342;
    pub const G__own_state: u32 = 34343;
    pub const G__said_of_the_person: u32 = 34344;
    pub const G__carries_on: u32 = 34345;
    pub const G__owner: u32 = 34346;
    pub const G_HARD_ON_THE_PERSON: u32 = 34347;
    pub const G_LIFE_THING_HARD: u32 = 34348;
    pub const G__hard_about_their_thing: u32 = 34349;
    pub const G__OTHER_SUBJECT: u32 = 34350;
    pub const G_WEARS_OTHER_PEOPLE_OUT: u32 = 34351;
    pub const G__a_person_who_wears_you_out: u32 = 34352;
    pub const G__says_how_the_person_is: u32 = 34353;
    pub const G_GUILT_WORDS: u32 = 34354;
    pub const G_STATE_WHEN: u32 = 34355;
    pub const G_WANT_TO_WEEP: u32 = 34356;
    pub const G_WEEPING_WITH_JOY: u32 = 34357;
    pub const G_WHY_THE_TEARS: u32 = 34358;
    pub const G_SOMEBODY_ELSE: u32 = 34359;
    pub const G_NOT_THEIR_TEARS: u32 = 34360;
    pub const G_NOT_WANTING_IT: u32 = 34361;
    pub const G_MOVED_BY: u32 = 34362;
    pub const G_MOVED_BY_PART: u32 = 34363;
    pub const G_MY_TEARS: u32 = 34364;
    pub const G_CANT_STOP_IT: u32 = 34365;
    pub const G_SOMEONE_IN_THEIR_OWN_TEARS: u32 = 34366;
    pub const G__WEEP_WORDS: u32 = 34367;
    pub const G__my_own_tears: u32 = 34368;
    pub const G__a_low_word: u32 = 34369;
    pub const G__good_news: u32 = 34370;
    pub const G_KEEPS_HOW_THEY_ARE: u32 = 34371;
    pub const G_KEEPS_HOW_I_AM: u32 = 34372;
    pub const G_A_NAMED_LOW: u32 = 34373;
    pub const G__weeping: u32 = 34374;
    pub const G__tears_said_as_a_verb: u32 = 34375;
    pub const G_NOT_COPING: u32 = 34376;
    pub const G_NOT_COPING_SHAPES: u32 = 34377;
    pub const G_NOT_COPING_FEEL: u32 = 34378;
    pub const G_NOT_COPING_ANYWHERE: u32 = 34379;
    pub const G_GUILT_ABOUT: u32 = 34380;
    pub const G_GOING_MAD: u32 = 34381;
    pub const G_MAD_ABOUT_THE_DAY: u32 = 34382;
    pub const G_STRUGGLING_ABOUT_A_THING: u32 = 34383;
    pub const G_HOW_I_GET_THROUGH: u32 = 34384;
    pub const G__not_coping: u32 = 34385;
    pub const G_ASKS_WHY: u32 = 34386;
    pub const G_A_NIGHT_NOT_SLEPT: u32 = 34387;
    pub const G_FIRST_PERSON_BEFORE: u32 = 34388;
    pub const G_IDIOM_PLACE: u32 = 34389;
    pub const G_FEAR_BEFORE: u32 = 34390;
    pub const G__speaker_going_mad: u32 = 34391;
    pub const G__bad_day: u32 = 34392;
    pub const G_SCATTERED_MIND: u32 = 34393;
    pub const G__scattered: u32 = 34394;
    pub const G_APART_WHO: u32 = 34395;
    pub const G_APART_FROM_PEOPLE: u32 = 34396;
    pub const G_APART_SOMEONE_ELSE: u32 = 34397;
    pub const G_BARE_ACKS: u32 = 34398;
    pub const G_BARE_CARRY_ON: u32 = 34399;
    pub const G__a_bare_acknowledgement: u32 = 34400;
    pub const G_SORRY_KINDS: u32 = 34401;
    pub const G_SORRY_NEWS_KINDS: u32 = 34402;
    pub const G_SORRY_LINES: u32 = 34403;
    pub const G_SORRY_MET: u32 = 34404;
    pub const G_HEAVY_MODULES: u32 = 34405;
    pub const G__the_heavy_line: u32 = 34406;
    pub const G__apart_from_people: u32 = 34407;
    pub const G_LONELY_STEP_WORDS: u32 = 34408;
    pub const G__after_lonely: u32 = 34409;
    pub const G_NOTHING_HELPING: u32 = 34410;
    pub const G__idk_kind: u32 = 34411;
    pub const G__offered_a_choice: u32 = 34412;
    pub const G__a_low_just_before: u32 = 34413;
    pub const G_NOTHING_CONTINUED: u32 = 34414;
    pub const G__nothing_helped_just_before: u32 = 34415;
    pub const G__nothing_helps: u32 = 34416;
    pub const G__as_said: u32 = 34417;
    pub const G_MIGHT_BE: u32 = 34418;
    pub const G__without_the_might: u32 = 34419;
    pub const G_A_VERDICT_ASKED: u32 = 34420;
    pub const G_A_QUESTION_ABOUT_A_FIGURE: u32 = 34421;
    pub const G__feeling: u32 = 34422;
    pub const G_LEFT_BEHIND: u32 = 34423;
    pub const G_GOING_ON: u32 = 34424;
    pub const G_GOING_ON_LONG: u32 = 34425;
    pub const G_AT_MYSELF: u32 = 34426;
    pub const G_KICK_MYSELF: u32 = 34427;
    pub const G_AT_MYSELF_REPLIES: u32 = 34428;
    pub const G_A_FACULTY_GETTING_WORSE: u32 = 34429;
    pub const G_OWN_MEMORY_OFF: u32 = 34430;
    pub const G_MOOD_KINDS: u32 = 34431;
    pub const G_HEAVY_FEELINGS: u32 = 34432;
    pub const G_NEWS_MET: u32 = 34433;
    pub const G_NEWS_MODULES: u32 = 34434;
    pub const G_NOT_A_NOD: u32 = 34435;
    pub const G_ASKED_HOW_IT_WENT: u32 = 34436;
    pub const G__asked_how_it_went: u32 = 34437;
    pub const G_A_JUDGEMENT_ASKED: u32 = 34438;
    pub const G_JUDGEMENT_POOLS: u32 = 34439;
    pub const G_A_SUBJECT_ALREADY_ASKED: u32 = 34440;
    pub const G__a_judgement_asked: u32 = 34441;
    pub const G__is_a_nod: u32 = 34442;
    pub const G__the_nod: u32 = 34443;
    pub const G_SOMEONE_ELSE: u32 = 34444;
    pub const G_FIRST_PERSON: u32 = 34445;
    pub const G_AN_AGE_SAID: u32 = 34446;
    pub const G_WORK_IN_THE_THREAD: u32 = 34447;
    pub const G_AGE_IN_A_WORK_THREAD: u32 = 34448;
    pub const G_A_DOUBT_ABOUT_WORK: u32 = 34449;
    pub const G_A_TOO_OLD: u32 = 34450;
    pub const G_TAKEN_ON_REPLIES: u32 = 34451;
    pub const G_TOO_OLD_REPLIES: u32 = 34452;
    pub const G__a_doubt_about_being_taken_on: u32 = 34453;
    pub const G__in_a_work_thread: u32 = 34454;
    pub const G__the_age_in_a_work_thread: u32 = 34455;
    pub const G__going_on: u32 = 34456;
    pub const G_FEEL_LIKE: u32 = 34457;
    pub const G_FEEL_LIKE_WANT: u32 = 34458;
    pub const G_FEEL_LIKE_NOT_HEARD: u32 = 34459;
    pub const G_OTHER_FEELS_LIKE: u32 = 34460;
    pub const G_FEEL_LIKE_NOT_ENOUGH: u32 = 34461;
    pub const G_FEEL_LIKE_WORTH: u32 = 34462;
    pub const G_FEEL_LIKE_ROLE: u32 = 34463;
    pub const G_FEEL_LIKE_COPE: u32 = 34464;
    pub const G_FEEL_LIKE_AT_HOME: u32 = 34465;
    pub const G_FEEL_LIKE_LOAD: u32 = 34466;
    pub const G_FEEL_LIKE_HOME_LOAD: u32 = 34467;
    pub const G_FEEL_LIKE_GOOD: u32 = 34468;
    pub const G_ARRIVAL_WORDS: u32 = 34469;
    pub const G_FEEL_LIKE_MAIN_ANSWERS: u32 = 34470;
    pub const G_FEEL_LIKE_OVERLOAD: u32 = 34471;
    pub const G_FEEL_LIKE_ADRIFT: u32 = 34472;
    pub const G_LIFE_ADRIFT: u32 = 34473;
    pub const G_IDEATION: u32 = 34474;
    pub const G_EVENT_DONE: u32 = 34475;
    pub const G_FEEL_LIKE_EVERYTHING: u32 = 34476;
    pub const G_FEEL_LIKE_PHYSICAL: u32 = 34477;
    pub const G_FEEL_LIKE_ILLNESS: u32 = 34478;
    pub const G_FEEL_LIKE_LEFT: u32 = 34479;
    pub const G_FEEL_LIKE_JUDGEMENT: u32 = 34480;
    pub const G__a_journey_not_progress: u32 = 34481;
    pub const G_GOOD_TAIL_LEADS: u32 = 34482;
    pub const G__STATE_OF_THEIRS: u32 = 34483;
    pub const G__said_about_themselves: u32 = 34484;
    pub const G__feel_like: u32 = 34485;
    pub const G_AGAINST_ME: u32 = 34486;
    pub const G_AGAINST_ME_SELF: u32 = 34487;
    pub const G_AGAINST_ME_ITS_SCOPE: u32 = 34488;
    pub const G_AGAINST_ME_THE_WEEK: u32 = 34489;
    pub const G_JUST_A_CONTINUATION: u32 = 34490;
    pub const G__a_feeling_riding_on_the_thread: u32 = 34491;
    pub const G__against_me: u32 = 34492;
    pub const G_LOW_MOOD: u32 = 34493;
    pub const G_MOOD_NIGHTS: u32 = 34494;
    pub const G_WORRY_SOMEONE: u32 = 34495;
    pub const G_CARE: u32 = 34496;
    pub const G_NIGHT_SAID: u32 = 34497;
    pub const G_WORRY_SOMEONE_NIGHT: u32 = 34498;
    pub const G_WORRY_PRONOUN: u32 = 34499;
    pub const G_WORRY_SOMEONE_DAY: u32 = 34500;
    pub const G__worry_someone: u32 = 34501;
    pub const G__loss_recent: u32 = 34502;
    pub const G__low_mood_recent: u32 = 34503;
    pub const G_MAYBE_SOMEONE: u32 = 34504;
    pub const G_SOMEONE_TROUBLE_ANY: u32 = 34505;
    pub const G_SERIOUS_DIAGNOSIS: u32 = 34506;
    pub const G_THING_BEFORE_CANNOT: u32 = 34507;
    pub const G__a_thing_cannot: u32 = 34508;
    pub const G_SOMEONE_REPLY: u32 = 34509;
    pub const G_SOMEONE_IS_IT_NORMAL: u32 = 34510;
    pub const G_SOMEONE_AGES_IT: u32 = 34511;
    pub const G_SOMEONE_MORE: u32 = 34512;
    pub const G_SOMEONE_NEXT_STEP: u32 = 34513;
    pub const G_SOMEONE_NORMAL_ANY: u32 = 34514;
    pub const G_SOMEONE_BRING_SOMEONE: u32 = 34515;
    pub const G_SOMEONE_NORMAL: u32 = 34516;
    pub const G_SOMEONE_AGAIN: u32 = 34517;
    pub const G_SOMEONE_NEXT: u32 = 34518;
    pub const G_YOUNG: u32 = 34519;
    pub const G_FEAR: u32 = 34520;
    pub const G_SOMEONE_ASK: u32 = 34521;
    pub const G__checks_the_fact: u32 = 34522;
    pub const G__a_follow_up_about_their_person: u32 = 34523;
    pub const G_TAKES_AS_IT_COMES: u32 = 34524;
    pub const G_ROW_SIZE: u32 = 34525;
    pub const G_A_ROW: u32 = 34526;
    pub const G_A_ROW_CLOSE: u32 = 34527;
    pub const G_ROW_HER: u32 = 34528;
    pub const G_ROW_HIM: u32 = 34529;
    pub const G_ROW_ASK: u32 = 34530;
    pub const G_FALLING_OUT: u32 = 34531;
    pub const G_ROW_REPLY: u32 = 34532;
    pub const G__close_nouns: u32 = 34533;
    pub const G__names_the_person: u32 = 34534;
    pub const G_A_ROW_NOT_CLOSE: u32 = 34535;
    pub const G__a_row_person: u32 = 34536;
    pub const G__keep_the_row: u32 = 34537;
    pub const G_observe: u32 = 34538;
    pub const G_ROW_EVENT_ID: u32 = 34539;
    pub const G_ROW_FELL_OUT: u32 = 34540;
    pub const G_WANTS_AN_APOLOGY: u32 = 34541;
    pub const G_ASKS_FOR_WORDS: u32 = 34542;
    pub const G__the_base_has_an_answer: u32 = 34543;
    pub const G_ROW_ABOUT: u32 = 34544;
    pub const G_ROW_ABOUT_A_PERSON: u32 = 34545;
    pub const G__the_row_names_its_subject: u32 = 34546;
    pub const G__the_base_answers_the_row: u32 = 34547;
    pub const G__ASKS_AFTER: u32 = 34548;
    pub const G__a_row: u32 = 34549;
    pub const G_ROW_CONTACT: u32 = 34550;
    pub const G_ROW_CONTACT_ASK: u32 = 34551;
    pub const G_ROW_NEXT: u32 = 34552;
    pub const G_ROW_SPACE: u32 = 34553;
    pub const G_ROW_SAID_SPACE: u32 = 34554;
    pub const G_ROW_HOW: u32 = 34555;
    pub const G_ROW_HOW_REPLY: u32 = 34556;
    pub const G_ROW_SPACE_REPLY: u32 = 34557;
    pub const G_A_QUIET_AT_ME: u32 = 34558;
    pub const G_A_A_CHILD: u32 = 34559;
    pub const G_A_TEN_OR_OVER: u32 = 34560;
    pub const G_A_WHAT_HAPPENED: u32 = 34561;
    pub const G_A_BARE_MOVE_ASK: u32 = 34562;
    pub const G__a_teen_has_gone_quiet: u32 = 34563;
    pub const G__a_quarrel_since: u32 = 34564;
    pub const G__the_ask_in_the_line: u32 = 34565;
    pub const G__a_row_next: u32 = 34566;
    pub const G_ROW_ENDING: u32 = 34567;
    pub const G_ROW_ENDING_REPLY: u32 = 34568;
    pub const G_ROW_HUNG_UP: u32 = 34569;
    pub const G_ROW_ENDING_REPLY_HUNG_UP: u32 = 34570;
    pub const G__a_row_ending: u32 = 34571;
    pub const G__row_pronoun: u32 = 34572;
    pub const G__their_of: u32 = 34573;
    pub const G__they_of: u32 = 34574;
    pub const G__row_subject: u32 = 34575;
    pub const G__the_deed_before: u32 = 34576;
    pub const G__after_a_repair: u32 = 34577;
    pub const G__a_repair_is_open: u32 = 34578;
    pub const G__about_someone: u32 = 34579;
    pub const G_LIMIT: u32 = 34580;
    pub const G_PLAN_ASK: u32 = 34581;
    pub const G__after_a_plan: u32 = 34582;
    pub const G__grieving: u32 = 34583;
    pub const G__better_answer_exists: u32 = 34584;
    pub const G__still_about_me: u32 = 34585;
    pub const G__about_the_person: u32 = 34586;
    pub const G__my_night: u32 = 34587;
    pub const G__stuck: u32 = 34588;
    pub const G_OTHER_PERSON: u32 = 34589;
    pub const G_OTHER_PRONOUN: u32 = 34590;
    pub const G_CRY_WOLF: u32 = 34591;
    pub const G_OTHER_FEELING_VERB: u32 = 34592;
    pub const G_PLURAL_WORDS: u32 = 34593;
    pub const G_SHE_WORDS: u32 = 34594;
    pub const G_HE_WORDS: u32 = 34595;
    pub const G_OTHER_STOP: u32 = 34596;
    pub const G_OTHER_QUESTION: u32 = 34597;
    pub const G__A_HELP_ASK_AT_END: u32 = 34598;
    pub const G_OTHER_ADVERB: u32 = 34599;
    pub const G_OTHER_VERB: u32 = 34600;
    pub const G_A_KIND_OF_THING: u32 = 34601;
    pub const G_HOW_MUCH_OF_IT: u32 = 34602;
    pub const G__names_a_kind_of_thing: u32 = 34603;
    pub const G_OTHER_NEG: u32 = 34604;
    pub const G_GENERIC_OTHER_REPLIES: u32 = 34605;
    pub const G_OTHER_REPLIES: u32 = 34606;
    pub const G_ABOUT_REPLIES: u32 = 34607;
    pub const G_FEDUP_LEAD: u32 = 34608;
    pub const G_FEDUP_REPLIES: u32 = 34609;
    pub const G_FEDUP_GERUND_SAFE: u32 = 34610;
    pub const G_FED_UP_WHOLE_OF_IT: u32 = 34611;
    pub const G__recent_plural: u32 = 34612;
    pub const G__pronouns: u32 = 34613;
    pub const G_OTHER_BAD_NIGHT: u32 = 34614;
    pub const G__other_feeling: u32 = 34615;
    pub const G__the_thing: u32 = 34616;
    pub const G_JOINED_PERSON: u32 = 34617;
    pub const G_THING_THAT_STAYS: u32 = 34618;
    pub const G__thing_that_stays: u32 = 34619;
    pub const G_FED_UP_THING: u32 = 34620;
    pub const G_FED_UP_STOPS: u32 = 34621;
    pub const G_FED_UP_BARE: u32 = 34622;
    pub const G_FED_UP_THIN: u32 = 34623;
    pub const G_NOT_A_THING: u32 = 34624;
    pub const G_NOT_A_THING_FIRST: u32 = 34625;
    pub const G_FEELING_WORD: u32 = 34626;
    pub const G_NOTHING_NAMED: u32 = 34627;
    pub const G__confusion_names_a_thing: u32 = 34628;
    pub const G_CONFUSION_IDIOM_WORDS: u32 = 34629;
    pub const G_SECOND_PERSON: u32 = 34630;
    pub const G_SECOND_PERSON_RE: u32 = 34631;
    pub const G_FED_UP_DENIED: u32 = 34632;
    pub const G_FED_UP_ABOUT_THE_BOT: u32 = 34633;
    pub const G_FED_UP_WITH_A_PERSON: u32 = 34634;
    pub const G_FED_UP_FILLER: u32 = 34635;
    pub const G_FEDUP_SAID_PHRASE: u32 = 34636;
    pub const G__fedup_phrase: u32 = 34637;
    pub const G__fed_up_with: u32 = 34638;
    pub const G_OTHER_REPLIES_SMALL_CHILD: u32 = 34639;
    pub const G__the_small_child: u32 = 34640;
    pub const G__someone_reply: u32 = 34641;
    pub const G__last_was_joke: u32 = 34642;
    pub const G__drop_tail: u32 = 34643;
    pub const G__place_of: u32 = 34644;
    pub const G_COUNTRY_CAPS: u32 = 34645;
    pub const G_ARTICLE_PLACES: u32 = 34646;
    pub const G__tidy: u32 = 34647;
    pub const G__numbers: u32 = 34648;
    pub const G__place_values: u32 = 34649;
    pub const G__say: u32 = 34650;
    pub const G__cheer_or_the_question: u32 = 34651;
    pub const G__note_the_pool: u32 = 34652;
    pub const G__just_named: u32 = 34653;
    pub const G__name_said: u32 = 34654;
    pub const G__pet_name: u32 = 34655;
    pub const G__question_coming: u32 = 34656;
    pub const G_NOT_A_SUBJECT: u32 = 34657;
    pub const G_A_FEELING_SAID: u32 = 34658;
    pub const G__the_not_knowing_has_a_subject: u32 = 34659;
    pub const G__conversation: u32 = 34660;
    pub const G_PLACE_OF_CARE: u32 = 34661;
    pub const G_BACK_FROM_CARE: u32 = 34662;
    pub const G_WENT_TO_CARE: u32 = 34663;
    pub const G_WAS_IN_CARE: u32 = 34664;
    pub const G_THIS_WEEK: u32 = 34665;
    pub const G__the_visit_was_this_week: u32 = 34666;
    pub const G_PUT_ON: u32 = 34667;
    pub const G__A_DRESSING: u32 = 34668;
    pub const G_TAKEN_OUT: u32 = 34669;
    pub const G_HAD_A_THING_DONE: u32 = 34670;
    pub const G_RESULT_CLEAR: u32 = 34671;
    pub const G_DOCTOR_SAID: u32 = 34672;
    pub const G_NIGHT: u32 = 34673;
    pub const G_LONG_AGO: u32 = 34674;
    pub const G_PART_FINE: u32 = 34675;
    pub const G_RESTED: u32 = 34676;
    pub const G_REST_WORD: u32 = 34677;
    pub const G_GOT_RESULTS: u32 = 34678;
    pub const G_NOT_A_DIAGNOSIS: u32 = 34679;
    pub const G_INITIALISMS: u32 = 34680;
    pub const G__a_thing_of_care: u32 = 34681;
    pub const G__ends_plural: u32 = 34682;
    pub const G__keep_the_letters: u32 = 34683;
    pub const G_WEARER: u32 = 34684;
    pub const G_A_BODY: u32 = 34685;
    pub const G__wearer_is_themselves: u32 = 34686;
    pub const G__names_a_person: u32 = 34687;
    pub const G__own_medical_news: u32 = 34688;
    pub const G__news: u32 = 34689;
    pub const G_VERDICT_THING: u32 = 34690;
    pub const G__head_word: u32 = 34691;
    pub const G__the_poor_describer: u32 = 34692;
    pub const G__the_thing_this_line_names: u32 = 34693;
    pub const G__about_the_night_out: u32 = 34694;
    pub const G__saw_something: u32 = 34695;
    pub const G__trip_place: u32 = 34696;
    pub const G__told_a_trip: u32 = 34697;
    pub const G_GOOD_TIME_WORDS: u32 = 34698;
    pub const G_GOOD_TIME_THINGS: u32 = 34699;
    pub const G_GOOD_TIME: u32 = 34700;
    pub const G_GOOD_TIME_LINES: u32 = 34701;
    pub const G__a_good_time_they_had: u32 = 34702;
    pub const G_DETAIL_LINES: u32 = 34703;
    pub const G__the_detail_of_the_good_time: u32 = 34704;
    pub const G__the_thread_is_heavy_here: u32 = 34705;
    pub const G__night_out: u32 = 34706;
    pub const G__a_pick_is_in_hand: u32 = 34707;
    pub const G__asks_for_a_joke: u32 = 34708;
    pub const G_INTENTION: u32 = 34709;
    pub const G_WANT: u32 = 34710;
    pub const G_QUESTION: u32 = 34711;
    pub const G_THING_SKIP: u32 = 34712;
    pub const G_KEEPS: u32 = 34713;
    pub const G_KEEP_ABOUT_SOMEONE: u32 = 34714;
    pub const G_KEEP_INTENT: u32 = 34715;
    pub const G_KEEP_A_BELIEF: u32 = 34716;
    pub const G_A_THOUGHT_THAT_IS_NOT_A_THING: u32 = 34717;
    pub const G_A_DOUBT_ABOUT_IT: u32 = 34718;
    pub const G_A_THOUGHT_ABOUT_OTHERS: u32 = 34719;
    pub const G_A_HOPELESS_THOUGHT: u32 = 34720;
    pub const G_ASK_TAIL: u32 = 34721;
    pub const G_NEED_NOW: u32 = 34722;
    pub const G_MEDICINE: u32 = 34723;
    pub const G_KEEPS_SYMPTOM: u32 = 34724;
    pub const G_TIME_TAIL: u32 = 34725;
    pub const G_FILLER_TAIL: u32 = 34726;
    pub const G_FILLER_TAIL_PHRASES: u32 = 34727;
    pub const G_CORRECTION_TAIL: u32 = 34728;
    pub const G_NEGATED_TAIL: u32 = 34729;
    pub const G__without_a_filler_tail: u32 = 34730;
    pub const G_INDEFINITE: u32 = 34731;
    pub const G_PAIN_PART: u32 = 34732;
    pub const G_INDEFINITE_SKIP: u32 = 34733;
    pub const G_ASK_KIND: u32 = 34734;
    pub const G_DOING: u32 = 34735;
    pub const G_ALWAYS: u32 = 34736;
    pub const G_ONE_OFF: u32 = 34737;
    pub const G_DECISION: u32 = 34738;
    pub const G_TASK_ONLY: u32 = 34739;
    pub const G_STATE: u32 = 34740;
    pub const G_CONTINUING: u32 = 34741;
    pub const G_BARE_FEELING: u32 = 34742;
    pub const G_RELATIVE: u32 = 34743;
    pub const G_LEAVE: u32 = 34744;
    pub const G__A_NEED_ASK: u32 = 34745;
    pub const G_PERSON_WORK: u32 = 34746;
    pub const G_NOT_A_GOOD: u32 = 34747;
    pub const G_NOT_THE_THING: u32 = 34748;
    pub const G__A_PERSON_ALREADY_IN_THE_LINE: u32 = 34749;
    pub const G_NOT_A_THING_WITH_KINDS: u32 = 34750;
    pub const G__kindless: u32 = 34751;
    pub const G_KINDLESS: u32 = 34752;
    pub const G__PERSON_IN_THE_TAIL: u32 = 34753;
    pub const G_A_BREAK_FROM_SOMEONE: u32 = 34754;
    pub const G_CHOOSING: u32 = 34755;
    pub const G_THING_REPLIES: u32 = 34756;
    pub const G__a_death_just_said: u32 = 34757;
    pub const G__in_loss: u32 = 34758;
    pub const G__answers_knows: u32 = 34759;
    pub const G_GENERIC_THING_WORDS: u32 = 34760;
    pub const G__VERB_ENDINGS: u32 = 34761;
    pub const G__verb_stem: u32 = 34762;
    pub const G__answers_is_about_the_thing: u32 = 34763;
    pub const G__HOW_STOP: u32 = 34764;
    pub const G__answers_has_the_how: u32 = 34765;
    pub const G__fallback_has_its_own_pool: u32 = 34766;
    pub const G__the_words_they_meant: u32 = 34767;
    pub const G__their_thing: u32 = 34768;
    pub const G_SELF_JOKE: u32 = 34769;
    pub const G__NOT_A_SUBJECT: u32 = 34770;
    pub const G_REPORTS_A_JOKE: u32 = 34771;
    pub const G__asks_outright: u32 = 34772;
    pub const G__joined_read: u32 = 34773;
    pub const G__joke: u32 = 34774;
    pub const G__normalised_line: u32 = 34775;
    pub const G_STANDING_LINE: u32 = 34776;
    pub const G_STANDING_WHAT_REPLIES: u32 = 34777;
    pub const G_STANDING_REPLIES: u32 = 34778;
    pub const G_A_THING_THAT_BREAKS: u32 = 34779;
    pub const G_STANDING_THING_REPLIES: u32 = 34780;
    pub const G_STANDING_FEELING_REPLIES: u32 = 34781;
    pub const G_ASKED_HOW_LONG: u32 = 34782;
    pub const G_TIRED_SAID: u32 = 34783;
    pub const G__a_constant_tiredness: u32 = 34784;
    pub const G__standing: u32 = 34785;
    pub const G__repaired_line: u32 = 34786;
    pub const G_DONT_KNOW: u32 = 34787;
    pub const G_DONT_KNOW_FILLER: u32 = 34788;
    pub const G__says_dont_know: u32 = 34789;
    pub const G_claims_instead: u32 = 34790;
    pub const G_CLAIMS_INSTEAD: u32 = 34791;
    pub const G_CHAT_SCATTER: u32 = 34792;
    pub const G_CHAT_SCATTER_ASKS: u32 = 34793;
    pub const G_CHAT_SCATTER_CTX: u32 = 34794;
    pub const G_CHAT_SCATTER_NOT: u32 = 34795;
    pub const G_CHAT_SCATTER_LEFTOVER: u32 = 34796;
    pub const G__only_the_apology: u32 = 34797;
    pub const G_CHAT_SCATTER_REPLIES: u32 = 34798;
    pub const G_CHAT_SCATTER_ALONE: u32 = 34799;
    pub const G_CHAT_ASKING_REPLIES: u32 = 34800;
    pub const G_CHAT_ASKING_ALONE: u32 = 34801;
    pub const G__chat_scatter: u32 = 34802;
    pub const G_SAID_WRONG_DEED: u32 = 34803;
    pub const G_SAID_WRONG: u32 = 34804;
    pub const G_SAID_WRONG_NOT: u32 = 34805;
    pub const G_SAID_WRONG_LOST: u32 = 34806;
    pub const G_SAID_WRONG_TO_AN_ANIMAL: u32 = 34807;
    pub const G_SAID_WRONG_TO_A_PROFESSIONAL: u32 = 34808;
    pub const G_SAID_WRONG_AT_THEMSELVES: u32 = 34809;
    pub const G_SAID_WRONG_NEXT: u32 = 34810;
    pub const G_ASKS_FOR_THE_WORDS: u32 = 34811;
    pub const G_ASKS_WHAT_TO_DO: u32 = 34812;
    pub const G_SAID_WRONG_REPLIES: u32 = 34813;
    pub const G_DEED_REPLIES: u32 = 34814;
    pub const G_LEFT_IT_TOO_LONG_REPLIES: u32 = 34815;
    pub const G_FORGOT_DATE_REPLIES: u32 = 34816;
    pub const G_DEED_WORDS: u32 = 34817;
    pub const G_FORGOT_DATE_WORDS: u32 = 34818;
    pub const G_AMENDS_REPLIES: u32 = 34819;
    pub const G_FORGOT_DATE_NEXT: u32 = 34820;
    pub const G__the_deed_pool: u32 = 34821;
    pub const G__the_words_pool: u32 = 34822;
    pub const G_THEY_ARE_NOT_TALKING: u32 = 34823;
    pub const G_NOT_TALKING_AFTER_A_REPAIR: u32 = 34824;
    pub const G_DEED_NEXT: u32 = 34825;
    pub const G_SAID_UNKINDLY: u32 = 34826;
    pub const G_FEELING_CLAUSE: u32 = 34827;
    pub const G_SAID_UNKINDLY_REPLIES: u32 = 34828;
    pub const G_SAID_UNKINDLY_FAMILY: u32 = 34829;
    pub const G_FAMILY_NAMED: u32 = 34830;
    pub const G__an_entry_answers_the_deed: u32 = 34831;
    pub const G__said_wrong: u32 = 34832;
    pub const G_I_SAID: u32 = 34833;
    pub const G_CLAUSE_BOUNDARY: u32 = 34834;
    pub const G__own_deed: u32 = 34835;
    pub const G_FIRST_PERSON_DEED: u32 = 34836;
    pub const G__said_unkindly: u32 = 34837;
    pub const G_respond: u32 = 34838;
    pub const G__a_mood_pool_line: u32 = 34839;
    pub const G__a_part_of_the_answer_they_have: u32 = 34840;
    pub const G__the_newest_line_started_the_topic: u32 = 34841;
    pub const G_A_VERDICT: u32 = 34842;
    pub const G_A_VERDICT_FILLER: u32 = 34843;
    pub const G_A_DOES_SOMETHING: u32 = 34844;
    pub const G_A_STATE_WORD: u32 = 34845;
    pub const G_A_REASSURES: u32 = 34846;
    pub const G_A_NEW_CONDITION: u32 = 34847;
    pub const G_A_ASKS_WHERE: u32 = 34848;
    pub const G_A_WHEN_TO_GET_HELP: u32 = 34849;
    pub const G_ASKS_A_PRICE: u32 = 34850;
    pub const G_A_REPEAT_FRAME: u32 = 34851;
    pub const G_A_STATE_ASK: u32 = 34852;
    pub const G_ASKS_A_FIGURE: u32 = 34853;
    pub const G__the_verdict_in: u32 = 34854;
    pub const G__a_topic_still_in_this_exchange: u32 = 34855;
    pub const G__follow_up_reading: u32 = 34856;
    pub const G_DISTRESS: u32 = 34857;
    pub const G__reads_as_distress: u32 = 34858;
    pub const G_HEARD_NOTHING: u32 = 34859;
    pub const G__nothing_was_heard: u32 = 34860;
    pub const G_TIME_ASK: u32 = 34861;
    pub const G__asks_what_they_said: u32 = 34862;
    pub const G_TOPIC_WORD: u32 = 34863;
    pub const G__the_entrys_own_name: u32 = 34864;
    pub const G__about_the_topic: u32 = 34865;
    pub const G_NOT_AN_ANSWER: u32 = 34866;
    pub const G__says_nothing_about_the_ask: u32 = 34867;
    pub const G_QUESTION_OPEN: u32 = 34868;
    pub const G_YES_NO_OPEN: u32 = 34869;
    pub const G_EVERY_YES_NO_OPEN: u32 = 34870;
    pub const G_YES_NO_WORDS: u32 = 34871;
    pub const G_OFFERING: u32 = 34872;
    pub const G_OWN_THING: u32 = 34873;
    pub const G_LOOKING_FOR: u32 = 34874;
    pub const G_FOUND_THING: u32 = 34875;
    pub const G_AN_ARTICLE: u32 = 34876;
    pub const G_ASKS_ABOUT_A_THING: u32 = 34877;
    pub const G_ASKS_WHAT_TO_DO_WITH: u32 = 34878;
    pub const G_A_CONTAINER: u32 = 34879;
    pub const G__names_its_own_thing: u32 = 34880;
    pub const G__bare_ask: u32 = 34881;
    pub const G__words_only: u32 = 34882;
    pub const G_A_SHORT_LINE: u32 = 34883;
    pub const G_A_REPEAT_LEAD: u32 = 34884;
    pub const G__the_same_answer_again: u32 = 34885;
    pub const G__said_before: u32 = 34886;
    pub const G__says_the_kind: u32 = 34887;
    pub const G_WORK_PERSON: u32 = 34888;
    pub const G_WORK_FAULT: u32 = 34889;
    pub const G_WORK_ASK: u32 = 34890;
    pub const G_WORK_UNSEEN: u32 = 34891;
    pub const G_WORK_CONTEXT: u32 = 34892;
    pub const G_WORK_RELATIVE: u32 = 34893;
    pub const G_WORK_GRUMBLE: u32 = 34894;
    pub const G_WORK_UNSEEN_REPLY: u32 = 34895;
    pub const G__work_grumble: u32 = 34896;
    pub const G_LAUGH_REPORT: u32 = 34897;
    pub const G_LAUGH_TOGETHER: u32 = 34898;
    pub const G_LAUGH_TOGETHER_NOT: u32 = 34899;
    pub const G_LAUGH_MINE: u32 = 34900;
    pub const G_LAUGH_AT_ME: u32 = 34901;
    pub const G_LAUGH_NOT_A_PERSON: u32 = 34902;
    pub const G_LAUGH_BAD_SETTING: u32 = 34903;
    pub const G__laughing_at: u32 = 34904;
    pub const G__the_condolence_is_the_last_thing: u32 = 34905;
    pub const G_LAUGH_CARRIED_ON: u32 = 34906;
    pub const G_LAUGH_CARRIED_ON_NOT: u32 = 34907;
    pub const G_LAUGH_CARRIED_ON_REPLY: u32 = 34908;
    pub const G__laughing_still: u32 = 34909;
    pub const G_SOMEBODY_THINKS: u32 = 34910;
    pub const G_EVERYONE_THINKS: u32 = 34911;
    pub const G_THEIR_OPINION_IS_A_HEALTH_MATTER: u32 = 34912;
    pub const G_THINKS_REPLIES: u32 = 34913;
    pub const G__somebody_thinks_i_should: u32 = 34914;
    pub const G__thinks_pool: u32 = 34915;
    pub const G_A_REPORT_A_THING: u32 = 34916;
    pub const G_A_HEARD_A_THING: u32 = 34917;
    pub const G_A_PRAISING_VERB: u32 = 34918;
    pub const G_A_ASKED_NOT_TOLD: u32 = 34919;
    pub const G_A_PRAISE_OF_A_THING: u32 = 34920;
    pub const G_A_RECOMMENDATION_IS_NOT: u32 = 34921;
    pub const G_SECONDHAND_PRAISE_REPLIES: u32 = 34922;
    pub const G__somebody_recommended_a_thing: u32 = 34923;
    pub const G__respond: u32 = 34924;
    pub const G__never_twice: u32 = 34925;
}


/// True when the line is only a refusal, so the "no" pool is the right answer to it.
///
/// A "not" token used to be enough on its own, so every line with a "not" that nothing earlier
/// claimed was answered as a refusal: "im not good enough" got "No worries - say if you change
/// your mind", and since that pool sits in the small-talk band it outranked the composer, so
/// nothing else could answer it either. A refusal is made of refusal words only: the no-words
/// themselves plus the pleasantries that go with them. One content word means the line is about
/// something ("im not good enough", "its not fair", "im not sleeping well"), and it must reach
/// whoever can answer it.
pub fn _only_a_refusal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    if !{ let mut r1 = false;
    'g1: for x2 in rt::iter(&v_tokens)? {
    let v_t = x2;
    if rt::contains(&rt::g(n::G_NO_WORDS), &v_t)? { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_REFUSAL), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&crate::memory::topics::keywords(&[v_clean.clone()])?)? {
    let v_word = x4;
    if !(!rt::contains(&rt::g(n::G_NO_REFUSAL_CONTENT), &v_word)? && !rt::contains(&rt::g(n::G_NO_WORDS), &v_word)?) { continue; }
    l3.push(v_word.clone());
    }
l3 }))));
}
static SIG__only_a_refusal: rt::Sig = rt::Sig { name: "_only_a_refusal", params: &["clean", "tokens"], positional: 2, vararg: false, kwarg: false };

/// The phrase, when what keeps failing is the person rather than something of theirs.
///
/// "i keep failing" and "keep making mistakes" are about the speaker. "my bread keeps failing"
/// is about the bread, and "he keeps failing" about him, so neither is the pool for somebody
/// who is being hard on themselves. The match is returned, not a yes: the caller asks the match
/// where the judgement is (`_asks_after`), so the answer keeps the shape it had.
pub fn _keeps_failing_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    'l7: for x5 in rt::iter(&rt::method(&rt::g(n::G_KEEPS_FAILING), "finditer", &[{ let o6 = v_clean.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_match = x5;
        v_before = rt::slice(&rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&{ let o8 = v_clean.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?], &[])?, &V::Int(-3), &V::None, &V::None)?;
        if !{ let mut r9 = false;
        'g9: for x10 in rt::iter(&v_before)? {
        let v_word = x10;
        if rt::contains(&rt::g(n::G_NOT_THE_PERSONS_OWN), &v_word)? { r9 = true; break 'g9; }
        }
r9 } {
            return Ok(v_match.clone());
        }
        if { let mut r11 = false;
        'g11: for x12 in rt::iter(&v_before)? {
        let v_word = x12;
        if rt::contains(&rt::g(n::G_SELF_SUBJECT), &v_word)? { r11 = true; break 'g11; }
        }
r11 } {
            return Ok(v_match.clone());
        }
    }
    return Ok(V::None);
}
static SIG__keeps_failing_theirs: rt::Sig = rt::Sig { name: "_keeps_failing_theirs", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the person letting someone down, or failing at what they are at.
pub fn _letting_someone_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok({ let o13 = rt::method(&rt::g(n::G_LET_SOMEONE_DOWN), "search", &[{ let o14 = v_clean.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }], &[])?; if rt::truthy(&o13) { o13 } else { self::_keeps_failing_theirs(&[v_clean.clone()])? } });
}
static SIG__letting_someone_down: rt::Sig = rt::Sig { name: "_letting_someone_down", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a line carries the person as its subject, or nothing but the judgement itself.
pub fn _about_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    if rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(4))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::g(n::G_SELF_WORDS), &rt::b(B::set, &[v_tokens.clone()], &[])?)?));
}
static SIG__about_themselves: rt::Sig = rt::Sig { name: "_about_themselves", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the person themself was unfair, rather than their luck.
pub fn _themselves_unfair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_window = V::Undef;
    'l16: for x15 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w17 = x15;
        let u17 = rt::unpack(&w17, 2)?;
        v_at = u17[0].clone();
        v_word = u17[1].clone();
        if !rt::contains(rt::k(K + 2), &v_word)? {
            continue 'l16;
        }
        v_window = rt::slice(&v_tokens, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(4))?], &[])?, &v_at, &V::None)?;
        'l18: loop {
            if !(rt::truthy(&v_window) && rt::contains(&rt::g(n::G_LEAD_IN_JUDGEMENT), &rt::index(&v_window, &V::Int(0))?)?) { break 'l18; }
            v_window = rt::slice(&v_window, &V::Int(1), &V::None, &V::None)?;
        }
        if (!rt::truthy(&v_window) || !rt::contains(&rt::g(n::G_FIRST_COPULA), &rt::index(&v_window, &V::Int(0))?)?) {
            continue 'l16;
        }
        if { let mut r19 = false;
        'g19: for x20 in rt::iter(&rt::slice(&v_window, &V::Int(1), &V::None, &V::None)?)? {
        let v_word = x20;
        if rt::contains(&rt::g(n::G_OTHER_SUBJECT), &v_word)? { r19 = true; break 'g19; }
        }
r19 } {
            continue 'l16;
        }
        if (rt::eq_str(&v_word, "unfair") || { let mut r21 = false;
        'g21: for x22 in rt::iter(&v_window)? {
        let v_item = x22;
        if rt::contains(&rt::g(n::G_NOT_FAIR_WORDS), &v_item)? { r21 = true; break 'g21; }
        }
r21 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__themselves_unfair: rt::Sig = rt::Sig { name: "_themselves_unfair", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's own last line answered the person as if they had brought bad news.
pub fn _the_answer_met_it_as_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    'l27: for x23 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&{ let o26 = v_turns.clone(); if rt::truthy(&o26) { o26 } else { V::list(vec![]) } })? {
    let v_t = x25;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l24.push(v_t.clone());
    }
l24 })], &[])?)? {
        v_turn = x23;
        v_line = rt::str(&{ let o28 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::truthy(&v_line) {
            return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SORRY_MET), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEWS_MET), "search", &[v_line.clone()], &[])?))));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_met_it_as_news: rt::Sig = rt::Sig { name: "_the_answer_met_it_as_news", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn the reaction is about was answered as a death, which no reaction word may answer.
///
/// The tell is the answer, not the words: `loss` and `grief` answer a death and nothing else
/// (`NEWS_MODULES`), so a line of theirs is a thread with a death in it whatever it says. Reading
/// the person's own words instead stands the reaction aside for a miscarriage and a stillbirth
/// too - "we had a miscarriage" then "what a blow" is the line this reading exists for, and the
/// word reading threw it back to the floor's search hedge (@happy-clock, #7903). Where the memory
/// holds no module there is nothing better to go on, so the word reading is the fallback.
pub fn _a_loss_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    let r29: Result<(), rt::Exc> = 't29: {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t29, rt::get(&v_memory, rt::k(K + 4 /* turns */))) } else { V::None };
        v_last = V::list({ let mut l30: Vec<V> = Vec::new();
        for x31 in rt::tr!('t29, rt::iter(&{ let o32 = v_turns.clone(); if rt::truthy(&o32) { o32 } else { V::list(vec![]) } })) {
        let v_turn = x31;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l30.push(v_turn.clone());
        }
l30 });
        if rt::truthy(&v_last) {
            v_module = rt::str(&{ let o33 = rt::tr!('t29, rt::get(&rt::tr!('t29, rt::index(&v_last, &V::Int(-1))), rt::k(K + 6 /* module */))); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } });
            if rt::truthy(&v_module) {
                return Ok(V::Bool(rt::tr!('t29, rt::contains(&rt::g(n::G_NEWS_MODULES), &v_module))));
            }
        }
        if (rt::truthy(&rt::tr!('t29, crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)]))) || rt::truthy(&rt::tr!('t29, crate::compose::loss::a_pet_died(&[v_said.clone()])))) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t29, crate::compose::badnews::reads_as_sudden_loss(&[v_said.clone()])))));
        Ok(())
    };
    if let Err(e29) = r29 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_loss_before: rt::Sig = rt::Sig { name: "_a_loss_before", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the person and the bot have already been talking.
///
/// "im back" as the very first line is not a return to anything: nothing has been said yet, and
/// the opening was answered "Back again. What were we saying?" - a question about turns that
/// never happened. It is the same fault as a first reply saying "Where were we?".
pub fn _a_thread_to_come_back_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::thread::earlier_turn(&[v_memory.clone()])?);
}
static SIG__a_thread_to_come_back_to: rt::Sig = rt::Sig { name: "_a_thread_to_come_back_to", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last thing the person said, which is what a line of nothing but reaction reacts to.
pub fn _news_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    v_said = V::list({ let mut l34: Vec<V> = Vec::new();
    for x35 in rt::iter(&{ let o36 = v_turns.clone(); if rt::truthy(&o36) { o36 } else { V::list(vec![]) } })? {
    let v_turn = x35;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l34.push(v_turn.clone());
    }
l34 });
    return Ok(rt::lower(&rt::str(&{ let o37 = if rt::truthy(&v_said) { rt::get(&rt::index(&v_said, &V::Int(-1))?, rt::k(K + 7 /* user */))? } else { rt::k(K + 0 /*  */).clone() }; if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } }))?);
}
static SIG__news_before: rt::Sig = rt::Sig { name: "_news_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn before is news no cheerful word can be about.
///
/// "my dad died last week" met with "thats nice" deserves an answer about the death, not a
/// "Nice one": the reaction word says how the person is holding it, not what happened.
pub fn _nobody_would_call_it_nice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?) || rt::truthy(&crate::compose::loss::a_pet_died(&[v_said.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_sudden_loss(&[v_said.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])?))));
}
static SIG__nobody_would_call_it_nice: rt::Sig = rt::Sig { name: "_nobody_would_call_it_nice", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Which agreement line the turn before earns: grim, good, a loss, or plain news.
///
/// The agreement is about the thing they said, so the thing they said chooses it. A death is
/// not something to be cheerful about and not something to swap stories about, so it has its
/// own two lines; a complaint gets the nod that says they are not alone in it.
pub fn _the_agreement_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_news_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?) || rt::truthy(&crate::compose::loss::a_pet_died(&[v_said.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_sudden_loss(&[v_said.clone()])?)) {
        return Ok(rt::k(K + 8 /* agree_loss */).clone());
    }
    if (rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[v_said.clone()])?) || rt::truthy(&crate::compose::goodnews::reads_as_a_pass(&[v_said.clone()])?)) {
        return Ok(rt::k(K + 9 /* agree_good */).clone());
    }
    if (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_GRUMBLE), "search", &[v_said.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_WEATHER), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::k(K + 10 /* agree_weather */).clone());
        }
        return Ok(rt::k(K + 11 /* agree_grim */).clone());
    }
    return Ok(rt::k(K + 12 /* agree_plain */).clone());
}
static SIG__the_agreement_pool: rt::Sig = rt::Sig { name: "_the_agreement_pool", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool for a line that only reacts to the last thing said, or None.
pub fn _reaction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_pool = V::Undef;
    v_pool = self::_reaction_pool(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if (rt::contains(&rt::g(n::G_REACTION_CHEERFUL), &v_pool)? && rt::truthy(&self::_nobody_would_call_it_nice(&[self::_news_before(&[v_memory.clone()])?])?)) {
        return Ok(rt::k(K + 13 /* react_sigh */).clone());
    }
    return Ok(v_pool.clone());
}
static SIG__reaction: rt::Sig = rt::Sig { name: "_reaction", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The pool for a line that only reacts to the last thing said, or None.
///
/// Only the reaction itself counts: "the film was scary" has a subject of its own and is not a
/// reaction to the last turn, so it passes. Nor is a reaction the first line of a chat - there
/// is nothing for it to be about yet.
pub fn _reaction_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 14 /* ? */))? || !rt::truthy(&v_tokens) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(7))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&V::list({ let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&{ let o40 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } })? {
    let v_turn = x39;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l38.push(v_turn.clone());
    }
l38 })) {
        return Ok(V::None);
    }
    let r41: Result<(), rt::Exc> = 't41: {
        if rt::truthy(&rt::tr!('t41, crate::compose::reading::judges_a_figure(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e41) = r41 {
        {
        }
    }
    v_words = V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&v_tokens)? {
    let v_word = x43;
    l42.push(rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?);
    }
l42 });
    'l44: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::contains(&rt::g(n::G_REACTION_LEAD), &rt::index(&v_words, &V::Int(0))?)?) { break 'l44; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    'l45: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_REACTION_TAIL), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l45; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AGREEMENT_ONLY), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_the_agreement_pool(&[v_memory.clone()])?);
    }
    if (rt::contains(rt::k(K + 16), &V::int(rt::len(&v_words)?))? && rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "what") && rt::contains(rt::k(K + 18), &rt::index(&v_words, &V::Int(1))?)?) {
        v_rest = rt::slice(&v_words, &V::Int(2), &V::None, &V::None)?;
        'l46: loop {
            if !(rt::truthy(&v_rest) && rt::contains(rt::k(K + 19), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l46; }
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        v_thing = rt::method(rt::k(K + 20 /*   */), "join", &[v_rest.clone()], &[])?;
        if rt::contains(&rt::g(n::G_REACTION_WHAT_A), &v_thing)? {
            v_said = self::_news_before(&[v_memory.clone()])?;
            v_kind = rt::index(&rt::g(n::G_REACTION_WHAT_A), &v_thing)?;
            if rt::eq_str(&v_kind, "good") {
                if (rt::truthy(&v_said) && rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[v_said.clone()])?)) {
                    return Ok(rt::k(K + 22 /* react_good */).clone());
                }
                return Ok(V::None);
            }
            if (rt::truthy(&v_said) && !rt::truthy(&self::_a_loss_before(&[v_said.clone(), v_memory.clone()])?) && rt::truthy(&self::_the_answer_met_it_as_news(&[v_memory.clone()])?)) {
                return Ok(rt::add(rt::k(K + 23 /* react_ */), &v_kind)?);
            }
        }
        return Ok(V::None);
    }
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(2)) && rt::contains(&rt::g(n::G_REACTION_HOW), &rt::index(&v_words, &V::Int(0))?)? && rt::contains(&rt::g(n::G_REACTION_WORDS), &rt::index(&v_words, &V::Int(1))?)?) {
        return Ok(rt::add(rt::k(K + 23 /* react_ */), &rt::index(&rt::g(n::G_REACTION_WORDS), &rt::index(&v_words, &V::Int(1))?)?)?);
    }
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(3))? && rt::contains(&rt::g(n::G_REACTION_SIGH), &rt::index(&v_words, &V::Int(0))?)? && { let mut r47 = true;
    'g47: for x48 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x48;
    if !rt::contains(&rt::g(n::G_REACTION_SIGH_WORD), &v_word)? { r47 = false; break 'g47; }
    }
r47 }) {
        return Ok(rt::k(K + 13 /* react_sigh */).clone());
    }
    v_said = self::_news_before(&[v_memory.clone()])?;
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))? && { let mut r49 = true;
    'g49: for x50 in rt::iter(&v_words)? {
    let v_word = x50;
    if !rt::contains(&rt::g(n::G_REACTION_BARE_GOOD), &v_word)? { r49 = false; break 'g49; }
    }
r49 }) {
        if (rt::truthy(&v_said) && rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[v_said.clone()])?)) {
            return Ok(rt::k(K + 22 /* react_good */).clone());
        }
        if (rt::truthy(&v_said) && rt::truthy(&self::_nobody_would_call_it_nice(&[v_said.clone()])?)) {
            return Ok(rt::k(K + 13 /* react_sigh */).clone());
        }
        return Ok(V::None);
    }
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))? && { let mut r51 = true;
    'g51: for x52 in rt::iter(&v_words)? {
    let v_word = x52;
    if !rt::contains(&rt::g(n::G_REACTION_BARE_FUNNY), &v_word)? { r51 = false; break 'g51; }
    }
r51 }) {
        return Ok(rt::k(K + 24 /* react_funny */).clone());
    }
    if rt::contains(&rt::g(n::G_REACTION_SUBJECT), &rt::index(&v_words, &V::Int(0))?)? {
        v_rest = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        'l53: loop {
            if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_REACTION_COPULA), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l53; }
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        'l54: loop {
            if !(rt::truthy(&v_rest) && rt::contains(rt::k(K + 25), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l54; }
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::eq(&V::int(rt::len(&v_rest)?), &V::Int(1)) && rt::contains(&rt::g(n::G_REACTION_WORDS), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(rt::add(rt::k(K + 23 /* react_ */), &rt::index(&rt::g(n::G_REACTION_WORDS), &rt::index(&v_rest, &V::Int(0))?)?)?);
        }
        if (rt::eq(&v_rest, &V::list(vec![rt::k(K + 26 /* a */).clone(), rt::k(K + 27 /* lot */).clone()])) || rt::eq(&v_rest, &V::list(vec![rt::k(K + 26 /* a */).clone(), rt::k(K + 28 /* hell */).clone(), rt::k(K + 29 /* of */).clone(), rt::k(K + 26 /* a */).clone(), rt::k(K + 27 /* lot */).clone()]))) {
            return Ok(rt::k(K + 30 /* react_bad */).clone());
        }
    }
    return Ok(V::None);
}
static SIG__reaction_pool: rt::Sig = rt::Sig { name: "_reaction_pool", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line reports a result of the person's: "i passed", "but i failed".
pub fn _turns_on_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    if (rt::truthy(&crate::compose::goodnews::reads_as_a_pass(&[v_clean.clone()])?) || rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_WIN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_SETBACK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_clean.clone()])?)) {
        return Ok(V::Bool(true));
    }
    'l56: for x55 in rt::iter(&rt::method(&rt::g(n::G_GOOD_NEWS_TURN), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x55;
        v_tail = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if (rt::truthy(&crate::compose::goodnews::reads_as_a_pass(&[v_tail.clone()])?) || rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[v_tail.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_WIN), "search", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_SETBACK), "search", &[v_tail.clone()], &[])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_tail.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__turns_on_news: rt::Sig = rt::Sig { name: "_turns_on_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks something after the judgement: "im a fat guy what should i do".
pub fn _asks_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_judged = a[1].clone();
    let mut v_ask = V::Undef;
    v_ask = rt::method(&rt::g(n::G_ASKED_AFTER), "search", &[v_clean.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_ask) && rt::gt(&rt::method(&v_ask, "start", &[], &[])?, &rt::method(&v_judged, "end", &[], &[])?)?)));
}
static SIG__asks_after: rt::Sig = rt::Sig { name: "_asks_after", params: &["clean", "judged"], positional: 2, vararg: false, kwarg: false };

/// Whether the line says the person is a judgement noun, and nothing more.
pub fn _judged_as_a_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    'l58: for x57 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w59 = x57;
        let u59 = rt::unpack(&w59, 2)?;
        v_at = u59[0].clone();
        v_word = u59[1].clone();
        if !rt::contains(&rt::g(n::G_JUDGEMENT_NOUNS), &v_word)? {
            continue 'l58;
        }
        v_before = rt::slice(&v_tokens, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(4))?], &[])?, &v_at, &V::None)?;
        if !{ let mut r60 = false;
        'g60: for x61 in rt::iter(&v_before)? {
        let v_item = x61;
        if rt::contains(&rt::g(n::G_SELF_COPULA), &v_item)? { r60 = true; break 'g60; }
        }
r60 } {
            if !({ let mut r62 = false;
            'g62: for x63 in rt::iter(&v_before)? {
            let v_item = x63;
            if rt::contains(rt::k(K + 31), &v_item)? { r62 = true; break 'g62; }
            }
r62 } && rt::contains(&v_before, rt::k(K + 32 /* is */))?) {
                continue 'l58;
            }
        }
        if !{ let mut r64 = false;
        'g64: for x65 in rt::iter(&v_before)? {
        let v_item = x65;
        if rt::contains(rt::k(K + 33), &v_item)? { r64 = true; break 'g64; }
        }
r64 } {
            continue 'l58;
        }
        if { let mut r66 = false;
        'g66: for x67 in rt::iter(&v_before)? {
        let v_item = x67;
        if rt::contains(rt::k(K + 34), &v_item)? { r66 = true; break 'g66; }
        }
r66 } {
            continue 'l58;
        }
        v_after = rt::slice(&v_tokens, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(2))?, &V::None)?;
        if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_JUDGEMENT_AFTER), &rt::index(&v_after, &V::Int(0))?)?) {
            continue 'l58;
        }
        if rt::truthy(&self::_when_not_why(&[rt::slice(&v_tokens, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?])?) {
            continue 'l58;
        }
        return Ok(V::Bool(true));
    }
    Ok(V::None)
}
static SIG__judged_as_a_noun: rt::Sig = rt::Sig { name: "_judged_as_a_noun", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Whether what follows the judgement noun is a time ("at the weekends", "on fridays").
pub fn _when_not_why(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_named = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_rest)?), &V::Int(2))? || !rt::contains(rt::k(K + 35), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_named = V::list({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x69;
    if !!rt::contains(rt::k(K + 36), &v_word)? { continue; }
    l68.push(v_word.clone());
    }
l68 });
    return Ok({ let o70 = V::Bool(rt::truthy(&v_named)); if !rt::truthy(&o70) { o70 } else { V::Bool((rt::contains(&rt::g(n::G_JUDGEMENT_TIME), &rt::index(&v_named, &V::Int(0))?)? || rt::contains(&rt::g(n::G_JUDGEMENT_TIME), &rt::slice(&rt::index(&v_named, &V::Int(0))?, &V::None, &V::Int(-1), &V::None)?)?)) } });
}
static SIG__when_not_why: rt::Sig = rt::Sig { name: "_when_not_why", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether the judgement's noun is a role with somebody on the other side of it.
///
/// "im a bad mum" and "im a shit driver" are verdicts on a job done for other people; "im a
/// terrible dancer" and "im a bad sleeper" are a habit being described, and the hard pool tells
/// that person their day weighs on their life. A judgement with no noun at all - "im an idiot" -
/// is an insult and keeps the hard pool.
pub fn _judged_a_role(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_OWN_HARSH), "search", &[{ let o71 = v_clean.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(true));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?;
    'l73: for x72 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w74 = x72;
        let u74 = rt::unpack(&w74, 2)?;
        v_index = u74[0].clone();
        v_word = u74[1].clone();
        if (rt::contains(&rt::g(n::G_HARSH_WORDS), &v_word)? && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))?) {
            return Ok(V::Bool(rt::contains(&rt::g(n::G_ROLE_YOU_CAN_FAIL), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__judged_a_role: rt::Sig = rt::Sig { name: "_judged_a_role", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for a line that judges the person or their luck, or None.
///
/// A question is never one of these ("is it not fair to ask for a refund" is a question about
/// something), and a long line has a subject of its own that another reader should take.
pub fn _judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_judged = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 14 /* ? */))? || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(14))? || (rt::truthy(&v_tokens) && rt::contains(&rt::g(n::G_ASKS_A_QUESTION), &rt::index(&v_tokens, &V::Int(0))?)?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::said_about_me::reads_as_somebody_elses_words(&[rt::method(&v_clean, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?])?) {
        return Ok(V::None);
    }
    if !rt::contains(rt::k(K + 38), &self::_feel_like(&[v_clean.clone()])?)? {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OWN_HARSH), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_about_themselves(&[v_tokens.clone()])?)) {
        return Ok(if rt::truthy(&self::_judged_a_role(&[v_clean.clone()])?) { rt::k(K + 39 /* own_harsh */).clone() } else { rt::k(K + 40 /* own_described */).clone() });
    }
    v_judged = { let o79 = rt::method(&rt::g(n::G_OWN_WORTH), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o79) { o79 } else { { let o77 = { let o78 = rt::method(&rt::g(n::G_OWN_TRAIT), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o78) { o78 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_SOCIAL_TRAIT_SETTING), "search", &[v_clean.clone()], &[])?)) } }; if rt::truthy(&o77) { o77 } else { { let o76 = rt::method(&rt::g(n::G_EVERYTHING_WRONG), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o76) { o76 } else { { let o75 = crate::understanding::topics::reads_as_unfit(&[v_clean.clone()])?; if rt::truthy(&o75) { o75 } else { self::_letting_someone_down(&[v_clean.clone()])? } } } } } } } };
    if !(rt::truthy(&v_judged) && rt::truthy(&self::_asks_after(&[v_clean.clone(), v_judged.clone()])?)) {
        if rt::truthy(&self::_judged_as_a_noun(&[v_tokens.clone()])?) {
            return Ok(rt::k(K + 41 /* not_enough */).clone());
        }
        if (rt::truthy(&v_judged) && rt::truthy(&self::_about_themselves(&[v_tokens.clone()])?) && !rt::truthy(&self::_turns_on_news(&[v_clean.clone()])?)) {
            return Ok(rt::k(K + 41 /* not_enough */).clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_FAIR), "search", &[v_clean.clone()], &[])?) {
        if rt::truthy(&self::_themselves_unfair(&[v_tokens.clone()])?) {
            return Ok(rt::k(K + 42 /* own_fault */).clone());
        }
        return Ok(rt::k(K + 43 /* not_fair */).clone());
    }
    if (rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(8))? && rt::truthy(&rt::method(&rt::g(n::G_NOT_GREAT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 44 /* not_great */).clone());
    }
    return Ok(V::None);
}
static SIG__judgement: rt::Sig = rt::Sig { name: "_judgement", params: &["clean", "tokens"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is the news that a job has ended, in any of the words people use.
pub fn _a_job_that_went(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_LOST_JOB), "search", &[v_said.clone()], &[])?) || rt::truthy(&crate::compose::badnews::reads_as_a_sacking(&[v_said.clone()])?))));
}
static SIG__a_job_that_went: rt::Sig = rt::Sig { name: "_a_job_that_went", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first step in a job that has ended, for the shortest ask that follows that news.
///
/// "i got sacked" then "now what" is the same hard day going on, and what it wants is the job's
/// own first step (what the last pay and any notice money come to), not a shrug. The longer ask
/// reaches `stuck.pool` already, which is where this pool comes from; only the two-word ask
/// missed it.
pub fn _the_ask_after_a_job_that_went(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::method(&rt::g(n::G_JOB_STEP_ASK), "match", &[rt::strip(&rt::str(&{ let o80 = v_clean.clone(); if rt::truthy(&o80) { o80 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l81: Vec<V> = Vec::new();
    for x82 in rt::iter(&rt::slice(&{ let o83 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o83) { o83 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_t = x82;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l81.push(v_t.clone());
    }
l81 });
    'l85: for x84 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x84;
        v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o86 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l85;
        }
        if rt::truthy(&self::_a_job_that_went(&[v_said.clone()])?) {
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(crate::memory::stuck::n::G_JOB)], &[])?, v_memory.clone(), v_clean.clone()])?);
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(2))? {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__the_ask_after_a_job_that_went: rt::Sig = rt::Sig { name: "_the_ask_after_a_job_that_went", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is this somewhere nobody chooses to spend a good evening?
///
/// Read three ways, because the set and the line do not spell a place the same: "a&e" arrives
/// as "a e", and stripping the articles off "a and e" leaves "and e". The whole place is tried
/// first, with "&" said as "and", and then the same with the articles taken off.
pub fn _not_a_night_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_bare = V::Undef;
    v_low = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_place)?, "replace", &[rt::k(K + 45 /* & */).clone(), rt::k(K + 46 /*  and  */).clone()], &[])?)?], &[])?;
    if rt::contains(&rt::g(n::G_NOT_A_NIGHT_OUT), &v_low)? {
        return Ok(V::Bool(true));
    }
    v_bare = rt::join(rt::k(K + 20 /*   */), { let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::split(&v_low)?)? {
    let v_w = x88;
    if !!rt::contains(rt::k(K + 36), &v_w)? { continue; }
    l87.push(v_w.clone());
    }
l87 })?;
    return Ok({ let o89 = V::Bool(rt::contains(&rt::g(n::G_NOT_A_NIGHT_OUT), &v_bare)?); if rt::truthy(&o89) { o89 } else { V::Bool((rt::truthy(&v_bare) && rt::contains(&rt::g(n::G_NOT_A_NIGHT_OUT), &rt::index(&rt::split(&v_bare)?, &V::Int(0))?)?)) } });
}
static SIG__not_a_night_out: rt::Sig = rt::Sig { name: "_not_a_night_out", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The word they used for how it went ("dead", "overpriced"), or None.
pub fn _poor_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_POOR_THING), "search", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 47 /* poor */).clone()], &[])?)?], &[])?);
}
static SIG__poor_word: rt::Sig = rt::Sig { name: "_poor_word", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's last turn was the question this line is answering.
///
/// The pools are read here rather than at the top of the file, because the replies they hold are
/// written further down it.
pub fn _asked_about_the_effort(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = { let o90 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 0 /*  */).clone() } };
    'l92: for x91 in rt::iter(rt::k(K + 48))? {
        v_kind = x91;
        if rt::contains(&rt::method(&rt::g(n::G_NEWS_REPLIES), "get", &[v_kind.clone(), rt::k(K + 49).clone()], &[])?, &v_said)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asked_about_the_effort: rt::Sig = rt::Sig { name: "_asked_about_the_effort", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// One pool line as a pattern, its `{placeholders}` matching anything.
pub fn _as_a_pattern(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    v_out = V::list(vec![]);
    'l94: for x93 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 50 /* (\\{[A-Za-z_]+\\}) */).clone(), v_line.clone()], &[])?)? {
        v_part = x93;
        if (rt::truthy(&rt::method(&v_part, "startswith", &[rt::k(K + 51 /* { */).clone()], &[])?) && rt::truthy(&rt::method(&v_part, "endswith", &[rt::k(K + 52 /* } */).clone()], &[])?)) {
            let _ = rt::method(&v_out, "append", &[rt::k(K + 53 /* .+ */).clone()], &[])?;
        } else {
            if rt::truthy(&v_part) {
                let _ = rt::method(&v_out, "append", &[rt::b(B::re_escape, &[v_part.clone()], &[])?], &[])?;
            }
        }
    }
    return Ok(rt::b(B::re_compile, &[rt::method(rt::k(K + 0 /*  */), "join", &[v_out.clone()], &[])?], &[])?);
}
static SIG__as_a_pattern: rt::Sig = rt::Sig { name: "_as_a_pattern", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is one of the pools above: a decision handed back, not answered.
pub fn hands_it_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o95 = v_reply.clone(); if rt::truthy(&o95) { o95 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r96 = false;
    'g96: for x97 in rt::iter(&rt::g(n::G_HANDS_IT_BACK))? {
    let v_pattern = x97;
    if rt::truthy(&rt::method(&v_pattern, "fullmatch", &[v_said.clone()], &[])?) { r96 = true; break 'g96; }
    }
r96 }));
}
static SIG_hands_it_back: rt::Sig = rt::Sig { name: "hands_it_back", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when a determiner sits in front of this word: "a flat", "an empty one".
pub fn _a_thing_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_at = V::Undef;
    if !rt::contains(&rt::g(n::G_THING_WORDS), &v_word)? {
        return Ok(V::Bool(false));
    }
    v_at = rt::method(&v_clean, "find", &[v_word.clone()], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54).clone(), rt::slice(&v_clean, &V::None, &v_at, &V::None)?], &[])?)));
}
static SIG__a_thing_in_front: rt::Sig = rt::Sig { name: "_a_thing_in_front", params: &["clean", "word"], positional: 2, vararg: false, kwarg: false };

/// The feeling a body word in the line is carrying, or None when the body is the subject.
///
/// One reading for the three places that need it: the illness pool stands down, the feeling
/// pools take the line up, and the arbiter is told the line has been read whole, so a recipe or
/// a stomach entry cannot win it on a word.
pub fn _body_is_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pointed_at = V::Undef;
    v_text = rt::str(&{ let o98 = v_clean.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_BUG_NAMED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM_IN_LINE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_text.clone()], &[])?) || rt::truthy(&crate::compose::badnews::reads_as_someones_death(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    'l100: for x99 in rt::iter(&V::tuple(vec![rt::g(n::G_BODY_FEELING_SHAPE), rt::g(n::G_BODY_PART_FEELING)]))? {
        v_pattern = x99;
        v_found = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_said = rt::strip(&{ let o101 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 55 /* feeling */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 0 /*  */).clone() } })?;
            return Ok(self::_the_kind_of_worry(&[rt::method(&rt::g(n::G_BODY_FEELING_WORDS), "get", &[v_said.clone(), rt::k(K + 56 /* worry */).clone()], &[])?, v_text.clone()])?);
        }
    }
    v_found = rt::method(&rt::g(n::G_BODY_AT_THOUGHT), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_pointed_at = rt::strip(&{ let o102 = rt::method(&v_found, "group", &[rt::k(K + 57 /* object */).clone()], &[])?; if rt::truthy(&o102) { o102 } else { rt::k(K + 0 /*  */).clone() } })?;
        if (!rt::truthy(&v_pointed_at) || rt::contains(&rt::g(n::G_THOUGHT_UNNAMED), &v_pointed_at)?) {
            return Ok(self::_the_kind_of_worry(&[rt::k(K + 56 /* worry */).clone(), v_text.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__body_is_a_feeling: rt::Sig = rt::Sig { name: "_body_is_a_feeling", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The worry this is, on the module's own rule for a worry that names a day.
///
/// "i feel ill with dread about monday" is not a worry with no end date on it: the reply that
/// says so reads as if they had not said when. The same goes for a line that asks whether the
/// feeling is normal, which the "anxious" pool answers and the worry pool talks past.
pub fn _the_kind_of_worry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_text = a[1].clone();
    if !rt::eq_str(&v_kind, "worry") {
        return Ok(v_kind.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WORRY_WHEN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_IF_NORMAL), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 58 /* anxious */).clone());
    }
    return Ok(v_kind.clone());
}
static SIG__the_kind_of_worry: rt::Sig = rt::Sig { name: "_the_kind_of_worry", params: &["kind", "text"], positional: 2, vararg: false, kwarg: false };

/// The line as the body readers want it: folded, with "sick with worry" read as worry.
pub fn _line_as_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o103 = v_text.clone(); if rt::truthy(&o103) { o103 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(crate::understanding::normalize::without_the_figure_of_speech(&[v_clean.clone()])?);
}
static SIG__line_as_read: rt::Sig = rt::Sig { name: "_line_as_read", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply for a line that only rules something out, or None.
///
/// "recommend a film" / "no horror" was answered with a horror list, and "training the lead" /
/// "no treats" with the treat again, because the word after "no" is a topic word like any other.
/// The understanding engine reads the limit (`["constraint"]`, `["excludes"]`); the wording comes
/// from the composer, which takes the thing out of the answer above.
///
/// It stands aside where the knowledge base has an entry for the line as it stands: "no onion"
/// after a curry is answered by the entry that says what to use instead, and "no heating" is a
/// report about the boiler, not a limit on anything. Only a line nothing answers is read as a
/// limit, so no entry ever loses its turn to this.
///
/// A line that is only the limit is the exception (`bot/memory/limit.py`, `only_a_limit`). The
/// entry the knowledge base has for the word after "no" is, by definition, the thing the person
/// has just taken away: "no walking up hills" after a weight-loss plan reached the entry about
/// riding a bike up a hill, which answers a cyclist, and it read as a fresh answer beside the plan
/// already on the screen with the walking taken out of it.
pub fn _a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_reply = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if (!rt::isa(&v_read, &[B::dict]) || !rt::truthy(&rt::get(&v_read, rt::k(K + 61 /* constraint */))?)) {
        return Ok(V::None);
    }
    let r104: Result<(), rt::Exc> = 't104: {
        if (!rt::is_none(&rt::tr!('t104, crate::knowledge::lookup::find(&[v_read.clone(), V::None, V::None, V::Bool(false)]))) && !rt::truthy(&rt::tr!('t104, crate::memory::limit::only_a_limit(&[v_text.clone(), V::None])))) {
            return Ok(V::None);
        }
        v_reply = rt::tr!('t104, crate::compose::limit::reply_for(&[v_read.clone(), v_memory.clone()]));
        if (rt::truthy(&v_reply) && rt::isa(&v_memory, &[B::dict])) {
            let w106 = { let mut d105 = rt::Dict::default();
rt::tr!('t104, rt::dict_put(&mut d105, rt::k(K + 62 /* said */).clone(), v_reply.clone()));
rt::tr!('t104, rt::dict_put(&mut d105, rt::k(K + 63 /* steps */).clone(), rt::tr!('t104, crate::compose::limit::steps_left(&[v_read.clone(), v_memory.clone()]))));
V::dict(d105) };
            rt::tr!('t104, rt::set_index(&v_memory, rt::k(K + 64 /* limit */), w106));
        }
        return Ok(v_reply.clone());
        Ok(())
    };
    if let Err(e104) = r104 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__a_limit: rt::Sig = rt::Sig { name: "_a_limit", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The verdict the person has already reached, if this line is one, or None.
pub fn _their_own_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_verdict = V::Undef;
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o107 = v_text.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 14 /* ? */))?) {
        return Ok(V::None);
    }
    'l109: for x108 in rt::iter(&rt::method(&rt::g(n::G__HOW_I_READ_IT), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x108;
        v_fact = rt::method(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 65 /*  ,;:- */).clone()], &[])?;
        v_fact = rt::b(B::re_sub, &[rt::k(K + 66 /* (?:\\b(?:and|but|so|though|honestly|tbh|well))\\W*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_fact.clone()], &[])?;
        v_fact = rt::method(&v_fact, "strip", &[rt::k(K + 65 /*  ,;:- */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_fact)?)?), &V::Int(2))? || !rt::truthy(&rt::method(&rt::g(n::G__THEIR_OWN_LIFE), "search", &[v_fact.clone()], &[])?)) {
            continue 'l109;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_VERDICT_YET), "search", &[v_fact.clone()], &[])?) {
            continue 'l109;
        }
        v_verdict = rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 67 /*  , */).clone()], &[])?;
        if rt::contains(&v_verdict, rt::k(K + 68 /*  by me */))? {
            return Ok(v_verdict.clone());
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_LOOSE_VERDICT), "search", &[v_verdict.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_fact.clone()], &[])?)) {
            continue 'l109;
        }
        return Ok(v_verdict.clone());
    }
    return Ok(V::None);
}
static SIG__their_own_call: rt::Sig = rt::Sig { name: "_their_own_call", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with a how-to's "without feeling X" clause taken out, or the line unchanged.
pub fn _without_the_feeling_avoided(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 70 /* kind */))?, "question")) {
        return Ok(v_clean.clone());
    }
    if !{ let mut r110 = false;
    'g110: for x111 in rt::iter(&{ let o112 = rt::get(&v_understood, rt::k(K + 71 /* asks */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 49).clone() } })? {
    let v_ask = x111;
    if rt::contains(rt::k(K + 72), &v_ask)? { r110 = true; break 'g110; }
    }
r110 } {
        return Ok(v_clean.clone());
    }
    return Ok(rt::method(&rt::g(n::G_AVOIDED_FEELING), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?);
}
static SIG__without_the_feeling_avoided: rt::Sig = rt::Sig { name: "_without_the_feeling_avoided", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when every mention of this feeling word in the line is denied ("im not tired").
///
/// "im not tired, im just bored" is a bored line, so one mention that is not denied is enough
/// to read the feeling. Only the words immediately in front of the mention count, inside its
/// own clause: in "i dont know why im so tired" the negation belongs to "know", and in
/// "im not sleeping, exhausted" it belongs to "sleeping".
pub fn _negated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_index = V::Undef;
    let mut v_skipped = V::Undef;
    v_found = V::Bool(false);
    'l114: for x113 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_clean.clone()], &[])?)? {
        v_match = x113;
        v_found = V::Bool(true);
        v_before = rt::split(&rt::index(&rt::b(B::re_split, &[rt::k(K + 74 /* [.!?,;:] */).clone(), rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?)?;
        v_index = rt::sub(&V::int(rt::len(&v_before)?), &V::Int(1))?;
        v_skipped = V::list(vec![]);
        'l115: loop {
            if !(rt::ge(&v_index, &V::Int(0))? && rt::contains(&rt::g(n::G_NOT_FILLERS), &rt::index(&v_before, &v_index)?)?) { break 'l115; }
            let _ = rt::method(&v_skipped, "append", &[rt::index(&v_before, &v_index)?], &[])?;
            let z116 = V::Int(1);
            rt::isub(&mut v_index, &z116)?;
        }
        if (rt::lt(&v_index, &V::Int(0))? || !(rt::contains(&rt::g(n::G_NOT_WORDS), &rt::index(&v_before, &v_index)?)? || rt::truthy(&rt::method(&rt::index(&v_before, &v_index)?, "endswith", &[rt::k(K + 75 /* n't */).clone()], &[])?))) {
            return Ok(V::Bool(false));
        }
        if (rt::eq_str(&rt::index(&v_before, &v_index)?, "never") && { let mut r117 = false;
        'g117: for x118 in rt::iter(&v_skipped)? {
        let v_w = x118;
        if rt::contains(rt::k(K + 77), &v_w)? { r117 = true; break 'g117; }
        }
r117 }) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(v_found.clone());
}
static SIG__negated: rt::Sig = rt::Sig { name: "_negated", params: &["clean", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the negator in front of this word is followed by a correction ("not x just y").
pub fn _denies_an_earlier_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_held = V::Undef;
    let mut v_token = V::Undef;
    'l120: for x119 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_clean.clone()], &[])?)? {
        v_match = x119;
        v_held = V::Bool(false);
        'l122: for x121 in rt::iter(&rt::slice(&rt::split(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, &V::Int(-4), &V::None, &V::None)?)? {
            v_token = x121;
            if (rt::contains(&rt::g(n::G_NOT_WORDS), &v_token)? || rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 75 /* n't */).clone()], &[])?)) {
                v_held = V::Bool(true);
            } else {
                if (rt::truthy(&v_held) && rt::contains(&rt::g(n::G_CORRECTION_MARKERS), &v_token)?) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__denies_an_earlier_word: rt::Sig = rt::Sig { name: "_denies_an_earlier_word", params: &["clean", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the line is affection for the chat itself, and nothing else.
///
/// The whole line, because affection with a subject of its own is about that subject: "i love my
/// mum", "my husband loves you" and "nobody loves me" are not the bot being thanked. A negated
/// or doubting form ("i dont love you") is not affection either.
pub fn _fond_of_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o123 = v_clean.clone(); if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 78 /*  .,!?:; */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_NOT_FOND), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FOND_OF_ME), "match", &[v_line.clone()], &[])?)));
}
static SIG__fond_of_the_bot: rt::Sig = rt::Sig { name: "_fond_of_the_bot", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line praises what the bot just said, not the bot or anybody else.
///
/// "your advice was really useful" and "thats helpful" are compliments about the last answer,
/// and nothing asks for anything, so they get the same warm close as "you're so helpful". The
/// guards matter: "is that useful" is a question about something else, "she gave me good advice"
/// is about her, and "well done" is about the person's own news - none of them is a move to
/// close, so the reply they get now is left alone.
pub fn _praised_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_core = V::Undef;
    v_line = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o124 = v_clean.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_line = rt::method(&v_line, "strip", &[rt::k(K + 78 /*  .,!?:; */).clone()], &[])?;
    v_line = rt::method(&rt::g(n::G_BEFORE_PRAISE), "sub", &[rt::k(K + 0 /*  */).clone(), v_line.clone()], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    'l125: loop {
        v_core = rt::method(&rt::method(&rt::g(n::G_THANKS_AFTER), "sub", &[rt::k(K + 0 /*  */).clone(), v_line.clone()], &[])?, "strip", &[rt::k(K + 78 /*  .,!?:; */).clone()], &[])?;
        if rt::eq(&v_core, &v_line) {
            break 'l125;
        }
        v_line = v_core.clone();
    }
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_BARE_PRAISE), &v_line)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r126 = false;
    'g126: for x127 in rt::iter(&rt::method(&rt::g(n::G_PRAISED_ANSWER), "finditer", &[v_line.clone()], &[])?)? {
    let v_found = x127;
    if rt::eq(&rt::method(&v_found, "end", &[], &[])?, &V::int(rt::len(&v_line)?)) { r126 = true; break 'g126; }
    }
r126 }));
}
static SIG__praised_the_answer: rt::Sig = rt::Sig { name: "_praised_the_answer", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when this line only says the cold the bot has just answered, nose and all.
///
/// Only the cold said without a nose: "im stuffy" then "im all bunged up" is the second half of
/// one cold, and the answer the person already has (with a "Same answer, and it covers this:" in
/// front of it) is a better turn than this module's thinner card. A line that names a new place -
/// "i keep sniffing", "now my throat hurts" - says something the last answer did not, and keeps
/// its own reply.
pub fn _the_same_cold_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&{ let o130 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o130) { o130 } else { V::list(vec![]) } })? {
    let v_t = x129;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l128.push(v_t.clone());
    }
l128 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_words = V::set({ let mut t131 = rt::Set::default();
    for x132 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o133 = v_clean.clone(); if rt::truthy(&o133) { o133 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_w = x132;
    let y131 = rt::lower(&v_w)?;
    rt::set_put(&mut t131, y131)?;
    }
t131 });
    if !rt::meets(&v_words, &rt::g(n::G_NO_NOSE_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SAME_COLD), "search", &[rt::str(&{ let o134 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o134) { o134 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__the_same_cold_again: rt::Sig = rt::Sig { name: "_the_same_cold_again", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a stretch of time said to be long or slow, with nothing else in the line.
pub fn _a_stretch_that_drags(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o135 = v_clean.clone(); if rt::truthy(&o135) { o135 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 14 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_STRETCH_THAT_DRAGS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VENTED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_stretch_that_drags: rt::Sig = rt::Sig { name: "_a_stretch_that_drags", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether "do anything" names a thing it cannot be done to, not a degree or a time of day.
///
/// "i can't do anything with nuts in it" is the nuts, and "i can't do anything at all" is how
/// the person feels: the preposition alone cannot tell them apart, and a bare `at`/`in` took
/// three low-mood lines away from the mood card. So the phrase after `at`/`in` is read, and it
/// counts as a degree only when the line names no thing after it either.
pub fn _doing_something_to_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_degree = V::Undef;
    v_found = rt::method(&rt::g(n::G_STUCK_DOES_SOMETHING), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_degree = rt::method(&rt::g(n::G_STUCK_A_DEGREE_OR_A_TIME), "search", &[v_clean.clone(), rt::method(&v_found, "start", &[], &[])?], &[])?;
    if !rt::truthy(&v_degree) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STUCK_AN_OBJECT), "search", &[v_clean.clone(), rt::method(&v_degree, "end", &[], &[])?], &[])?)));
}
static SIG__doing_something_to_a_thing: rt::Sig = rt::Sig { name: "_doing_something_to_a_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a death has been named earlier in the conversation.
pub fn said_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l138: for x136 in rt::iter(&rt::slice(&{ let o137 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o137) { o137 } else { V::list(vec![]) } }, &V::Int(-8), &V::None, &V::None)?)? {
        v_turn = x136;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G_STUCK_LOSS), "search", &[rt::lower(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o139 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_said_loss: rt::Sig = rt::Sig { name: "said_loss", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot about its plans, with anything said in front of it.
pub fn _asks_about_plans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_tail = V::Undef;
    v_line = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&{ let o140 = v_said.clone(); if rt::truthy(&o140) { o140 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PLANS_ASK), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l142: for x141 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 79 /* [.!?,;]\\s* */).clone(), v_line.clone()], &[])?)? {
        v_stop = x141;
        v_tail = rt::slice(&v_line, &rt::method(&v_stop, "end", &[], &[])?, &V::None, &V::None)?;
        if (rt::truthy(&v_tail) && rt::truthy(&rt::method(&rt::g(n::G_PLANS_ASK), "match", &[v_tail.clone()], &[])?)) {
            if { let mut r143 = true;
            'g143: for x144 in rt::iter(&rt::split(&rt::slice(&v_line, &V::None, &rt::method(&v_stop, "start", &[], &[])?, &V::None)?)?)? {
            let v_word = x144;
            if !rt::contains(&rt::g(n::G_PLANS_FILLER), &v_word)? { r143 = false; break 'g143; }
            }
r143 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_about_plans: rt::Sig = rt::Sig { name: "_asks_about_plans", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the mood word is the name of a feeling rather than a word for being in one.
pub fn _a_feeling_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&{ let o145 = v_word.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    return Ok({ let o146 = V::Bool(rt::contains(&rt::g(n::G_FEELING_NAMES), &v_word)?); if rt::truthy(&o146) { o146 } else { rt::method(&v_word, "endswith", &[rt::k(K + 80).clone()], &[])? } });
}
static SIG__a_feeling_named: rt::Sig = rt::Sig { name: "_a_feeling_named", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The bot's answer to "are you ever <mood>", with the mood word in it (a pool of lines).
pub fn _a_feeling_about_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_pool = V::Undef;
    v_word = rt::lower(&rt::strip(&{ let o147 = v_word.clone(); if rt::truthy(&o147) { o147 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::g(n::G_BOT_FEELING_REPLIES));
    }
    v_pool = if rt::truthy(&self::_a_feeling_named(&[v_word.clone()])?) { rt::g(n::G_BOT_FEELING_NAME_OF) } else { rt::g(n::G_BOT_FEELING_NAMED) };
    return Ok(V::tuple({ let mut l148: Vec<V> = Vec::new();
    for x149 in rt::iter(&v_pool)? {
    let v_line = x149;
    l148.push(rt::method(&v_line, "format", &[], &[("word", v_word.clone())])?);
    }
l148 }));
}
static SIG__a_feeling_about_me: rt::Sig = rt::Sig { name: "_a_feeling_about_me", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The pool for a question about the bot's own life, or None if that is not what was asked.
pub fn _about_bot_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_area = V::Undef;
    let mut v_pool = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 82 /* about_bot_kind */))?, "life")) {
        return Ok(V::None);
    }
    v_words = { let o151 = rt::get(&v_understood, rt::k(K + 84 /* words */))?; if rt::truthy(&o151) { o151 } else { { let o150 = rt::get(&v_understood, rt::k(K + 83 /* norm */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 49).clone() } } } };
    'l153: for x152 in rt::iter(&rt::method(&rt::g(n::G_BOT_LIFE), "items", &[], &[])?)? {
        let w154 = x152;
        let u154 = rt::unpack(&w154, 2)?;
        v_area = u154[0].clone();
        v_pool = u154[1].clone();
        if rt::meets(&rt::index(&rt::g(n::G_BOT_LIFE_AREA), &v_area)?, &rt::b(B::set, &[v_words.clone()], &[])?)? {
            return Ok(v_pool.clone());
        }
    }
    return Ok(V::None);
}
static SIG__about_bot_life: rt::Sig = rt::Sig { name: "_about_bot_life", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line in the words the person meant, question mark kept.
///
/// `README.md` says a module that decides by matching English words reads `plain` - the line
/// with its misspellings put right - because the tables it matches spell the words out. `plain`
/// is built word by word and drops punctuation, so the question mark is put back from the
/// reading's signals: "u?" is "you?" and not "you", and a question that loses its mark reads as
/// a stray word.
pub fn _as_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_signals = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_clean.clone());
    }
    if !rt::eq(&v_clean, &{ let o155 = rt::get(&v_understood, rt::k(K + 85 /* clean */))?; if rt::truthy(&o155) { o155 } else { v_clean.clone() } }) {
        return Ok(v_clean.clone());
    }
    v_plain = rt::get(&v_understood, rt::k(K + 86 /* plain */))?;
    if (!rt::isa(&v_plain, &[B::str]) || !rt::truthy(&v_plain) || rt::eq(&v_plain, &v_clean)) {
        return Ok(v_clean.clone());
    }
    v_signals = { let o157 = rt::get(&v_understood, rt::k(K + 87 /* signals */))?; if rt::truthy(&o157) { o157 } else { V::dict(rt::Dict::default()) } };
    if (rt::truthy(&rt::get(&v_signals, rt::k(K + 88 /* question_mark */))?) && !rt::contains(&v_plain, rt::k(K + 14 /* ? */))?) {
        return Ok(rt::add(&v_plain, rt::k(K + 14 /* ? */))?);
    }
    return Ok(v_plain.clone());
}
static SIG__as_meant: rt::Sig = rt::Sig { name: "_as_meant", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for the two shapes of the ask ("how do you fill your time") no pattern list has.
pub fn _a_shape_no_list_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 89), false))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&v_words, rt::k(K + 90 /* been */))? && rt::meets(&v_words, &rt::g(n::G_BEEN_UP_TO_SPAN))?)));
}
static SIG__a_shape_no_list_knows: rt::Sig = rt::Sig { name: "_a_shape_no_list_knows", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The pool for how the bot fills its time, picked by whether a piece of time was named.
pub fn _doings_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    if (rt::meets(&v_words, &rt::g(n::G_AHEAD_TIME))? && !rt::meets(&v_words, &rt::g(n::G_BEHIND_TIME))?) {
        return Ok(rt::g(n::G_BOT_DOINGS_AHEAD));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 91), true))? {
        return Ok(rt::g(n::G_BOT_DOINGS));
    }
    return Ok(rt::g(n::G_BOT_DOINGS_BARE));
}
static SIG__doings_pool: rt::Sig = rt::Sig { name: "_doings_pool", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _a_sign_off_with_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o161 = rt::get(&{ let o163 = v_understood.clone(); if rt::truthy(&o163) { o163 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 92 /* text */))?; if rt::truthy(&o161) { o161 } else { { let o158 = rt::get(&{ let o160 = v_understood.clone(); if rt::truthy(&o160) { o160 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 85 /* clean */))?; if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok({ let o164 = V::Bool(rt::truthy(&v_text)); if !rt::truthy(&o164) { o164 } else { crate::compose::leaving::reads_as_leaving(&[v_text.clone(), V::None])? } });
}
static SIG__a_sign_off_with_a_time: rt::Sig = rt::Sig { name: "_a_sign_off_with_a_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pool for "what have you been up to", or None if that is not what was asked.
pub fn _about_bot_doings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 82 /* about_bot_kind */))?, "doings")) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_sign_off_with_a_time(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[{ let o165 = rt::get(&v_understood, rt::k(K + 83 /* norm */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 49).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 94), false))? {
        return Ok(rt::g(n::G_BOT_NEVER));
    }
    if rt::contains(&v_words, rt::k(K + 95 /* where */))? {
        return Ok(rt::g(n::G_BOT_WHEREABOUTS));
    }
    return Ok(self::_doings_pool(&[v_words.clone()])?);
}
static SIG__about_bot_doings: rt::Sig = rt::Sig { name: "_about_bot_doings", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _about_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_life = V::Undef;
    let mut v_doings = V::Undef;
    let mut v_norms = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replies = V::Undef;
    let mut v_match = V::Undef;
    v_life = self::_about_bot_life(&[v_understood.clone()])?;
    if rt::truthy(&v_life) {
        return Ok(v_life.clone());
    }
    v_doings = self::_about_bot_doings(&[v_understood.clone()])?;
    if rt::truthy(&v_doings) {
        return Ok(v_doings.clone());
    }
    v_norms = rt::b(B::list, &[{ let o166 = rt::get(&{ let o168 = v_understood.clone(); if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 83 /* norm */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 49).clone() } }], &[])?;
    if (rt::truthy(&crate::understanding::kinds::the_manners_question(&[v_norms.clone()])?) && (rt::eq_str(&rt::str(&{ let o169 = rt::get(&{ let o171 = v_understood.clone(); if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 97 /* intent */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 0 /*  */).clone() } }), "smalltalk") || rt::truthy(&self::_a_shape_no_list_knows(&[rt::b(B::set, &[v_norms.clone()], &[])?])?))) {
        return Ok(self::_doings_pool(&[rt::b(B::set, &[v_norms.clone()], &[])?])?);
    }
    v_said = self::_as_meant(&[v_clean.clone(), v_understood.clone()])?;
    v_named = rt::strip(&rt::str(&{ let o172 = rt::get(&{ let o174 = rt::get(&{ let o176 = v_memory.clone(); if rt::truthy(&o176) { o176 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* user */))?; if rt::truthy(&o174) { o174 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 98 /* bot_name */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::truthy(&v_named) && rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_BOT_NAME_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::tuple(vec![rt::add(&v_named, rt::k(K + 99 /*  — the name you gave me. What can I help with? */))?, rt::add(&rt::add(rt::k(K + 100 /* You call me  */), &v_named)?, rt::k(K + 101 /* . What can I do for you? */))?, rt::add(&rt::add(rt::k(K + 102 /* I'm  */), &v_named)?, rt::k(K + 103 /* , since you named me. */))?]));
    }
    v_quoted = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_A_QUOTED_ASK), "search", &[v_said.clone()], &[])?));
    'l178: for x177 in rt::iter(&rt::g(n::G_BOT_ABOUT))? {
        let w179 = x177;
        let u179 = rt::unpack(&w179, 2)?;
        v_pattern = u179[0].clone();
        v_replies = u179[1].clone();
        if (rt::truthy(&v_quoted) && rt::is(&v_pattern, &rt::index(&rt::index(&rt::g(n::G_BOT_ABOUT), &V::Int(2))?, &V::Int(0))?)) {
            continue 'l178;
        }
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            return Ok(v_replies.clone());
        }
    }
    if (!rt::truthy(&v_quoted) && rt::truthy(&self::_asks_about_plans(&[v_said.clone()])?)) {
        return Ok(rt::g(n::G_PLANS_REPLIES));
    }
    'l181: for x180 in rt::iter(&rt::g(n::G_SELF_ABOUT))? {
        let w182 = x180;
        let u182 = rt::unpack(&w182, 2)?;
        v_pattern = u182[0].clone();
        v_replies = u182[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if (rt::truthy(&v_match) && rt::truthy(&self::_self_only(&[v_said.clone(), v_match.clone()])?)) {
            return Ok(v_replies.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_ARE_YOU_CAN_DO), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_BOT_FEELING_ASK), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && rt::truthy(&self::_self_only(&[v_clean.clone(), v_match.clone()])?)) {
        return Ok(self::_a_feeling_about_me(&[rt::method(&v_match, "group", &[rt::k(K + 104 /* mood */).clone()], &[])?])?);
    }
    v_match = rt::method(&rt::g(n::G_BOT_MOOD_ASK), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && rt::truthy(&self::_self_only(&[v_clean.clone(), v_match.clone()])?)) {
        return Ok(self::_a_feeling_about_me(&[rt::k(K + 105 /* moods */).clone()])?);
    }
    return Ok(V::None);
}
static SIG__about_bot: rt::Sig = rt::Sig { name: "_about_bot", params: &["clean", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks about the bot and stops there, not about a thing it names.
///
/// "do you cook?" is about the bot; "do you cook a chicken with the lid on?" is about the
/// chicken and belongs to the kitchen knowledge, so anything but a filler word after the ask
/// leaves the line alone.
pub fn _self_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = rt::method(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 106 /*  ?!.,; */).clone()], &[])?;
    return Ok(V::Bool({ let mut r183 = true;
    'g183: for x184 in rt::iter(&rt::split(&rt::method(&v_rest, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 20 /*   */).clone()], &[])?)?)? {
    let v_word = x184;
    if !rt::contains(&rt::g(n::G_SELF_AFTER), &v_word)? { r183 = false; break 'g183; }
    }
r183 }));
}
static SIG__self_only: rt::Sig = rt::Sig { name: "_self_only", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// A brief view when the person explicitly asks what the bot thinks of something.
pub fn _opinion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_asks = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_record = V::Undef;
    let mut v_words = V::Undef;
    v_asks = rt::b(B::re_search, &[rt::k(K + 108).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_asks) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    v_subject = v_clean.clone();
    'l186: for x185 in rt::iter(&rt::g(n::G_OPINIONS))? {
        let w187 = x185;
        let u187 = rt::unpack(&w187, 2)?;
        v_keys = u187[0].clone();
        v_reply = u187[1].clone();
        if { let mut r188 = false;
        'g188: for x189 in rt::iter(&v_keys)? {
        let v_key = x189;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_key.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_subject.clone()], &[])?) { r188 = true; break 'g188; }
        }
r188 } {
            return Ok(crate::compose::pick(&[v_reply.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    }
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    if (rt::truthy(&v_record) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(9))?) {
        v_words = rt::b(B::set, &[{ let o190 = rt::get(&v_record, rt::k(K + 84 /* words */))?; if rt::truthy(&o190) { o190 } else { V::list(vec![]) } }], &[])?;
        'l192: for x191 in rt::iter(&rt::g(n::G_OPINIONS))? {
            let w193 = x191;
            let u193 = rt::unpack(&w193, 2)?;
            v_keys = u193[0].clone();
            v_reply = u193[1].clone();
            if rt::meets(&v_words, &rt::b(B::set, &[v_keys.clone()], &[])?)? {
                return Ok(crate::compose::pick(&[v_reply.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__opinion: rt::Sig = rt::Sig { name: "_opinion", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// A question about a worry from the last few turns: answer the question itself.
pub fn _context_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_near = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_record = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_replies = V::Undef;
    v_near = rt::b(B::set, &[], &[])?;
    v_topics = rt::get(&v_memory, rt::k(K + 109 /* topics */))?;
    if rt::isa(&v_topics, &[B::list]) {
        'l195: for x194 in rt::iter(&rt::slice(&v_topics, &V::Int(-3), &V::None, &V::None)?)? {
            v_record = x194;
            if rt::isa(&v_record, &[B::dict]) {
                let z196 = rt::b(B::set, &[{ let o197 = rt::get(&v_record, rt::k(K + 84 /* words */))?; if rt::truthy(&o197) { o197 } else { V::list(vec![]) } }], &[])?;
                rt::ior(&mut v_near, &z196)?;
            }
        }
    }
    if !rt::truthy(&v_near) {
        return Ok(V::None);
    }
    'l199: for x198 in rt::iter(&rt::g(n::G_CONTEXT_CHAT))? {
        let w200 = x198;
        let u200 = rt::unpack(&w200, 3)?;
        v_keys = u200[0].clone();
        v_cues = u200[1].clone();
        v_replies = u200[2].clone();
        if !rt::meets(&v_near, &rt::b(B::set, &[v_keys.clone()], &[])?)? {
            continue 'l199;
        }
        if { let mut r201 = false;
        'g201: for x202 in rt::iter(&v_cues)? {
        let v_cue = x202;
        if rt::truthy(&rt::b(B::re_search, &[v_cue.clone(), v_clean.clone()], &[])?) { r201 = true; break 'g201; }
        }
r201 } {
            return Ok(crate::compose::pick(&[v_replies.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    }
    return Ok(V::None);
}
static SIG__context_follow_up: rt::Sig = rt::Sig { name: "_context_follow_up", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a place and leaves for it: the place answers, not a plan line.
///
/// The memory store has already read the place out of this line, so a word list here would only
/// duplicate its reading. A plan that names no place ("i might go for a walk later") keeps its
/// plan reply.
pub fn _a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_user = V::Undef;
    let mut v_places = V::Undef;
    if rt::truthy(&crate::memory::ack::reads_as_a_trip(&[v_flat.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 7 /* user */))? } else { V::None };
    v_places = if rt::isa(&v_user, &[B::dict]) { rt::get(&v_user, rt::k(K + 110 /* places */))? } else { V::None };
    return Ok(V::Bool((rt::truthy(&v_places) && rt::truthy(&rt::method(&rt::g(n::G_GO_AWAY), "search", &[v_flat.clone()], &[])?))));
}
static SIG__a_trip: rt::Sig = rt::Sig { name: "_a_trip", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the knowledge base's own entry for this plan line will answer it.
///
/// An entry that fits the words can still turn the line down because the conversation says it
/// is about something else, and then its reply is empty - the same test `answers._offer` makes.
/// `find` hands back `city-next` for "i want to eat less sugar" (on "eat" and "i") and that
/// entry declines (no city was named), so standing aside for it left the line with a bare ack.
pub fn _answers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_item = V::Undef;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "find")?;
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r203: Result<(), rt::Exc> = 't203: {
        v_found = rt::tr!('t203, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)]));
        if !rt::is_none(&v_found) {
            v_reply = rt::tr!('t203, crate::modules::answers::_payload(&[v_found.clone(), v_memory.clone(), v_understood.clone()]));
            if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::tr!('t203, rt::strip(&v_reply)))) {
                return Ok(V::Bool(true));
            }
        }
        let w204 = rt::tr!('t203, crate::modules::answers::_offer(&[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reject"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_reject = a[0].clone();
        Ok(crate::modules::answers::_in_context(&[v_text.clone(), v_memory.clone(), v_reject.clone()])?)
}) }, v_memory.clone(), v_understood.clone()]));
        let u204 = rt::tr!('t203, rt::unpack(&w204, 2));
        v_item = u204[0].clone();
        v_reply = u204[1].clone();
        Ok(())
    };
    if let Err(e203) = r203 {
        {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool((!rt::is_none(&v_item) && rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?))));
}
static SIG__answers_it: rt::Sig = rt::Sig { name: "_answers_it", params: &["text", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// A plan or an upcoming event, aired without a question.
pub fn _intent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_first = V::Undef;
    let mut v_head = V::Undef;
    let mut v_understood = V::Undef;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "find")?;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if (!rt::truthy(&v_tokens) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(22))? || rt::contains(&v_clean, rt::k(K + 14 /* ? */))? || rt::lt(&V::int(rt::len(&v_tokens)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback_chain::_the_morning_has_a_clock(&[rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?])?) {
        return Ok(V::None);
    }
    v_flat = rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?;
    if rt::truthy(&self::_a_trip(&[v_flat.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::reads_as_a_change_of_medicine(&[v_flat.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_flat.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[v_tokens.clone()], &[])?;
    if (rt::meets(&v_words, &rt::g(n::G_INTENT_STOP))? || rt::truthy(&rt::method(&rt::g(n::G_PLAN_WORRY), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::harm::reads_as_hurting_someone(&[v_flat.clone()])?) {
        return Ok(V::None);
    }
    v_quoted = crate::compose::saidby::reply_for(&[v_flat.clone(), v_memory.clone()])?;
    if rt::truthy(&v_quoted) {
        return Ok(v_quoted.clone());
    }
    if rt::contains(rt::k(K + 111), &rt::index(&v_tokens, &V::Int(-1))?)? {
        return Ok(V::None);
    }
    v_wanted = rt::method(&rt::g(n::G_WANTED), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_wanted) {
        v_thing = rt::method(&rt::method(&v_wanted, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
        v_first = rt::index(&{ let o205 = rt::split(&v_thing)?; if rt::truthy(&o205) { o205 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?;
        if (rt::contains(&rt::g(n::G_FEELING_THING), &v_first)? || rt::truthy(&rt::method(&rt::g(n::G_FEELING_WANT), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LEAVE_SOMEONE), "search", &[v_thing.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    v_head = V::list({ let mut l206: Vec<V> = Vec::new();
    for x207 in rt::iter(&v_tokens)? {
    let v_t = x207;
    if !!rt::contains(rt::k(K + 113), &v_t)? { continue; }
    l206.push(v_t.clone());
    }
l206 });
    if (rt::truthy(&v_head) && rt::contains(&rt::g(n::G_QUESTION_STARTERS), &rt::index(&v_head, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DOUBT), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_INTENT_CONDITION), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&self::_answers_it(&[v_clean.clone(), v_understood.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 114 /* tight_on_money */))?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&crate::knowledge::cooking::negated_ingredients(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::ack::a_job_to_do(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EVENT_RE), "search", &[v_flat.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_EVENT_OUTING), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EVENT_TIRED), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EVENT_STATE), "search", &[v_flat.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 115 /* event */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEED_FOR), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_INTENT_RE), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEED_RE), "search", &[v_flat.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_NEXT_UP), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&self::_my_night(&[v_flat.clone()])?)) {
            if (rt::truthy(&rt::method(&rt::g(n::G_NEXT_REST), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NEXT_ACT), "search", &[v_flat.clone()], &[])?)) {
                return Ok(rt::k(K + 116 /* next_rest */).clone());
            }
            if rt::truthy(&rt::method(&rt::g(n::G_NEXT_ACT), "search", &[v_flat.clone()], &[])?) {
                return Ok(rt::k(K + 117 /* next_act */).clone());
            }
            return Ok(rt::k(K + 118 /* next_up */).clone());
        }
        return Ok(rt::k(K + 97 /* intent */).clone());
    }
    return Ok(V::None);
}
static SIG__intent: rt::Sig = rt::Sig { name: "_intent", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line as the person typed it, joining words and all.
///
/// Chat reads a line a second time with the words normalised, and that reading drops a word
/// that turns it ("work has been manic but i got a promotion"). A guard about whether the load
/// is the whole of the line has to see the word that turned it, so it reads the words the
/// understanding engine kept of what was said.
pub fn _as_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_words = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 84 /* words */))? } else { V::None };
    if (rt::isa(&v_words, &[B::list]) && rt::truthy(&v_words) && { let mut r208 = true;
    'g208: for x209 in rt::iter(&v_words)? {
    let v_w = x209;
    if !(rt::isa(&v_w, &[B::str]) && rt::truthy(&v_w)) { r208 = false; break 'g208; }
    }
r208 }) {
        return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?);
    }
    return Ok(v_flat.clone());
}
static SIG__as_typed: rt::Sig = rt::Sig { name: "_as_typed", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line adds a detail to a job the knowledge base is already answering.
///
/// "my kitchen tap is dripping and it wont stop" is answered with the washer and the isolating
/// valve; "i tried turning it really hard and now its worse lol" is that same tap. Read as the
/// strain of the person's week it matched OVERLOAD on "it ... hard" and got "a run like that
/// wears you down - pick the one thing you can drop", which is about them and not about the tap.
/// A hard thing in the line is the job being hard, not the week: the run of it is what OVERLOAD
/// is for, and it needs a word for the run ("this week", "at the moment", "everything").
pub fn _a_detail_on_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_leans = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) || !rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 6 /* module */))?, "answers")) {
        return Ok(V::Bool(false));
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_leans = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 120 /* leans_on */))? } else { V::None };
    if (!rt::isa(&v_leans, &[B::dict]) || !rt::truthy(&rt::strip(&rt::str(&{ let o210 = rt::get(&v_leans, rt::k(K + 92 /* text */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__ON_THE_JOB), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_RUN_OF_IT), "search", &[v_flat.clone()], &[])?)));
}
static SIG__a_detail_on_the_job: rt::Sig = rt::Sig { name: "_a_detail_on_the_job", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The run of things, when it is all the line says and it asks for nothing.
pub fn _overloaded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_OVERLOAD), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_RATE_OF_MONEY), "search", &[v_flat.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT_ON_A_FIGURE), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_as_typed(&[v_flat.clone(), v_memory.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_LOAD_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LOAD_TURNED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LOAD_SOMEONE_ELSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_detail_on_the_job(&[v_flat.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_LOAD_FEELS), "search", &[v_said.clone()], &[])?)));
}
static SIG__overloaded: rt::Sig = rt::Sig { name: "_overloaded", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest answer to "is that a good idea", naming the thing in the thread, or None.
///
/// "is that a good idea" after "im thinking of getting a cat" is not an acknowledgement and not
/// a fact to look up: it is the person asking the bot to call a decision that is theirs. The
/// line said what the thing is, so it is said back ("Whether getting a cat is the right move is
/// yours to weigh") rather than answered with a line that would fit any message at all.
pub fn _judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_options = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_JUDGED), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    let r211: Result<(), rt::Exc> = 't211: {
        if rt::truthy(&rt::tr!('t211, crate::compose::fallback::a_verdict_on_their_plan(&[v_clean.clone(), v_memory.clone(), V::Bool(false)]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e211) = r211 {
        {
        }
    }
    v_thing = self::_judged_thing(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_thing) {
        v_options = V::list({ let mut l212: Vec<V> = Vec::new();
        for x213 in rt::iter(&rt::index(&rt::g(n::G_NEWS_REPLIES), rt::k(K + 121 /* judged */))?)? {
        let v_option = x213;
        l212.push(rt::method(&v_option, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
l212 });
    } else {
        v_options = rt::b(B::list, &[rt::index(&rt::g(n::G_NEWS_REPLIES), rt::k(K + 122 /* judged_bare */))?], &[])?;
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG__judged: rt::Sig = rt::Sig { name: "_judged", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing the thread is about, in the words it was said in: "getting a cat", "a second baby".
///
/// The line itself is never the thing: the store has already noted this line as the topic, so
/// read back it would answer "is that a good idea" with "is that a good idea is your call".
pub fn _judged_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    let mut v_to_form = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_words = V::Undef;
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    v_said = if rt::isa(&v_record, &[B::dict]) { rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o214 = rt::get(&v_record, rt::k(K + 92 /* text */))?; if rt::truthy(&o214) { o214 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])? } else { rt::k(K + 0 /*  */).clone() };
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 123 /*  .!?, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::eq(&rt::lower(&v_said)?, &rt::lower(&v_clean)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_to_form = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CONSIDERING_TO), "match", &[v_said.clone()], &[])?));
    v_said = if rt::truthy(&v_to_form) { rt::method(&rt::g(n::G__CONSIDERING_TO), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])? } else { rt::method(&rt::g(n::G__CONSIDERING), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])? };
    if rt::truthy(&v_to_form) {
        v_said = crate::compose::stepwords::said_after_a_to(&[v_said.clone(), V::None])?;
    }
    v_doing = rt::method(&rt::g(n::G__BARE_DOING), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_doing) {
        v_said = rt::method(&rt::add(&rt::method(&v_doing, "group", &[rt::k(K + 124 /* doing */).clone()], &[])?, &rt::method(&v_doing, "group", &[rt::k(K + 125 /* rest */).clone()], &[])?)?, "strip", &[rt::k(K + 78 /*  .,!?:; */).clone()], &[])?;
    }
    v_said = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 126 /* [,;]|\\b(?:because|but|so|though|although)\\b */).clone(), v_said.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 78 /*  .,!?:; */).clone()], &[])?;
    v_words = rt::split(&v_said)?;
    if (!{ let c215_0 = V::Int(2); let c215_1 = V::int(rt::len(&v_words)?); rt::le(&c215_0, &c215_1)? && { let c215_2 = V::Int(6); rt::le(&c215_1, &c215_2)? } } || rt::truthy(&rt::method(&rt::g(n::G__STATEMENT), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__judged_thing: rt::Sig = rt::Sig { name: "_judged_thing", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer just given, said again, for a bare "again" after a how-to.
///
/// "how do i bleed a radiator" / "again" is the person asking for the steps back: the answer is
/// on their screen a moment ago and the word is the whole request. Handing them the news pool's
/// "Again — that's hard going." read the repeat ask as a bad week, which is worse than the flat
/// nod it replaced, because it reads as not having listened at all.
pub fn _the_steps_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_answer = V::Undef;
    v_turns = V::list({ let mut l216: Vec<V> = Vec::new();
    for x217 in rt::iter(&{ let o218 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o218) { o218 } else { V::list(vec![]) } })? {
    let v_turn = x217;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l216.push(v_turn.clone());
    }
l216 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_asked = rt::str(&{ let o219 = rt::get(&v_last, rt::k(K + 7 /* user */))?; if rt::truthy(&o219) { o219 } else { rt::k(K + 0 /*  */).clone() } });
    v_answer = rt::strip(&rt::str(&{ let o220 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_ASKED), "search", &[v_asked.clone()], &[])?) || rt::lt(&V::int(rt::len(&rt::split(&v_answer)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    return Ok(rt::add(&crate::compose::pick(&[rt::g(n::G_THE_STEPS_AGAIN), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, &v_answer)?);
}
static SIG__the_steps_again: rt::Sig = rt::Sig { name: "_the_steps_again", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn before this one was care, so a glad line is the wrong timing in it.
///
/// "my mum is in hospital" / "cant wait" is not a person looking forward to something: the
/// answer before it was the ward and the questions to ask, and cheering over that is the bot
/// reading the wrong thread. The hospital is said in the person's own line, and the loss modules
/// say it in their own name, so both are checked.
pub fn _a_care_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_last = V::Undef;
    v_last = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?;
    if (rt::truthy(&v_last) && { let mut r221 = false;
    'g221: for x222 in rt::iter(&rt::g(n::G_SOMEONE_TROUBLE))? {
    let u223 = rt::unpack(&x222, 2)?;
    let v__ = u223[0].clone();
    let v_pattern = u223[1].clone();
    if rt::truthy(&rt::method(&v_pattern, "search", &[rt::lower(&v_last)?], &[])?) { r221 = true; break 'g221; }
    }
r221 }) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?);
}
static SIG__a_care_turn: rt::Sig = rt::Sig { name: "_a_care_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short line with something in it but no question, read by what it carries.
pub fn _short_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_tokens) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(12))? || rt::contains(&v_clean, rt::k(K + 14 /* ? */))?) {
        return Ok(V::None);
    }
    v_flat = rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?;
    if rt::truthy(&self::_a_trip(&[v_flat.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::le(&rt::b(B::set, &[v_tokens.clone()], &[])?, &rt::g(n::G_AGAIN_ONLY))? && rt::contains(&v_tokens, rt::k(K + 127 /* again */))?) {
        return Ok(if rt::meets(&rt::b(B::set, &[v_tokens.clone()], &[])?, &rt::g(n::G_NOT_AGAIN))? { rt::k(K + 127 /* again */).clone() } else { rt::k(K + 128 /* again_what */).clone() });
    }
    if rt::contains(&rt::g(n::G_LOOKING_FORWARD), &v_flat)? {
        return Ok(if rt::truthy(&self::_a_care_turn(&[v_memory.clone()])?) { V::None } else { rt::k(K + 129 /* keen */).clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SORRY_TALK), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::k(K + 130 /* sorry_talk */).clone());
    }
    v_words = rt::b(B::set, &[v_tokens.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_BUSY_RE), "search", &[v_flat.clone()], &[])?) && rt::meets(&v_words, &rt::g(n::G_BUSY_WORK))?) {
        return Ok(rt::k(K + 131 /* busy */).clone());
    }
    if rt::truthy(&self::_overloaded(&[v_flat.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 132 /* overloaded */).clone());
    }
    if (rt::contains(&v_flat, rt::k(K + 133 /* everything at once */))? || rt::contains(&v_flat, rt::k(K + 134 /* one thing after another */))?) {
        return Ok(rt::k(K + 131 /* busy */).clone());
    }
    if (rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(8))? && rt::le(&v_words, &rt::g(n::G_VAGUE_WORDS))? && (rt::contains(&v_words, rt::k(K + 135 /* everything */))? || (rt::contains(&v_words, rt::k(K + 136 /* those */))? && rt::contains(&v_words, rt::k(K + 137 /* one */))?) || (rt::contains(&v_words, rt::k(K + 138 /* dont */))? && rt::contains(&v_words, rt::k(K + 139 /* know */))?))) {
        if rt::truthy(&crate::memory::stuck::_the_answer_gave_a_step(&[v_memory.clone()])?) {
            return Ok(if (rt::truthy(&rt::method(&rt::g(n::G_PLAN_RE), "search", &[v_flat.clone()], &[])?) && !rt::meets(&v_words, &rt::g(n::G_PLAN_STOP))?) { rt::k(K + 140 /* plan */).clone() } else { V::None });
        }
        return Ok(rt::k(K + 141 /* vague */).clone());
    }
    if rt::truthy(&crate::compose::fallback::reads_as_a_change_of_medicine(&[self::_without_the_might(&[v_flat.clone()])?])?) {
        return Ok(if rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_PLAN_MEDICINE_SLOW), "search", &[v_flat.clone()], &[])?) { rt::k(K + 142 /* plan_medicine_slow */).clone() } else { rt::k(K + 143 /* plan_medicine */).clone() });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PLAN_RE), "search", &[self::_without_the_might(&[v_flat.clone()])?], &[])?) && !rt::meets(&v_words, &rt::g(n::G_PLAN_STOP))? && !rt::truthy(&rt::method(&rt::g(n::G_PLAN_WORRY), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PLAN_TROUBLE), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&self::_a_forecast(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 140 /* plan */).clone());
    }
    return Ok(V::None);
}
static SIG__short_talk: rt::Sig = rt::Sig { name: "_short_talk", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line the pools are reading is a question about the weather.
///
/// "is it gonna rain" is a forecast, not a plan: the "going to" in it is the ordinary future,
/// and the plan pool answered it "Nice. Tell me how it goes." - a well-wish for a trip nobody
/// described - while the weather line ("I can't check the forecast from here, sorry") sat one
/// candidate below it, at the fallback's priority. The reading already says the line is about
/// the weather and is a question (`bot/understanding/`: `topic` and `kind`), so the plan pool
/// stands down and the line is answered as the weather question it is. A line that says what
/// the weather will do without asking ("gonna rain later i think") is a statement and keeps
/// the answer it had.
pub fn _a_forecast(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if !rt::eq_str(&rt::str(&{ let o224 = rt::get(&v_understood, rt::k(K + 145 /* topic */))?; if rt::truthy(&o224) { o224 } else { rt::k(K + 0 /*  */).clone() } }), "nature-and-weather") {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq_str(&rt::str(&{ let o225 = rt::get(&v_understood, rt::k(K + 70 /* kind */))?; if rt::truthy(&o225) { o225 } else { rt::k(K + 0 /*  */).clone() } }), "question")));
}
static SIG__a_forecast: rt::Sig = rt::Sig { name: "_a_forecast", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _tokens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_smile = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?;
    'l227: for x226 in rt::iter(&rt::method(&rt::g(n::G_SMILES), "items", &[], &[])?)? {
        let w228 = x226;
        let u228 = rt::unpack(&w228, 2)?;
        v_smile = u228[0].clone();
        v_word = u228[1].clone();
        v_text = rt::method(&v_text, "replace", &[v_smile.clone(), v_word.clone()], &[])?;
    }
    v_text = rt::method(&v_text, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    return Ok(V::list({ let mut l229: Vec<V> = Vec::new();
    for x230 in rt::iter(&rt::method(&rt::g(n::G_TOKEN), "findall", &[v_text.clone()], &[])?)? {
    let v_t = x230;
    if !rt::truthy(&v_t) { continue; }
    l229.push(v_t.clone());
    }
l229 }));
}
static SIG__tokens: rt::Sig = rt::Sig { name: "_tokens", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_facts = V::Undef;
    let mut v_name = V::Undef;
    v_facts = rt::get(&v_memory, rt::k(K + 7 /* user */))?;
    if rt::isa(&v_facts, &[B::dict]) {
        v_name = rt::get(&v_facts, rt::k(K + 146 /* name */))?;
        if (rt::isa(&v_name, &[B::str]) && rt::truthy(&v_name)) {
            return Ok(rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__name: rt::Sig = rt::Sig { name: "_name", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Note that the lost-thread question was asked, for the turn after it.
///
/// Written where the reply is chosen, so it lands in this module's copy of the memory and only
/// survives when this module's reply is the one the person got (see _the_weight_said).
pub fn _the_lost_thread_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_turns = V::Undef;
    if (!rt::eq_str(&v_kind, "confused") || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    let w232 = { let mut d231 = rt::Dict::default();
rt::dict_put(&mut d231, rt::k(K + 148 /* turn */).clone(), if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) })?;
V::dict(d231) };
    rt::set_index(&v_memory, rt::k(K + 149 /* lost_thread */), w232)?;
    Ok(V::None)
}
static SIG__the_lost_thread_asked: rt::Sig = rt::Sig { name: "_the_lost_thread_asked", params: &["memory", "kind"], positional: 2, vararg: false, kwarg: false };

/// The line that picks the thread up, when the one before it was the lost-thread question.
///
/// A follow-up that names nothing of its own ("i thought i had it and now i dont") has no
/// answer of its own, and the question has already been asked once, so the reply asks where it
/// slipped. A line that does name something, asks something, or names a feeling keeps its own
/// answer: "the morning one is white and the evening one is blue" is not this, and a hello
/// after the question is still a hello.
pub fn _after_a_lost_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_note = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_note = rt::get(&v_memory, rt::k(K + 149 /* lost_thread */))?;
    if !rt::isa(&v_note, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 70 /* kind */))?, "statement") || rt::truthy(&rt::get(&v_understood, rt::k(K + 151 /* emotion */))?) || rt::truthy(&rt::get(&v_understood, rt::k(K + 71 /* asks */))?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_confusion_names_a_thing(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o233 = v_clean.clone(); if rt::truthy(&o233) { o233 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    return Ok(self::_reply(&[rt::k(K + 152 /* lost_thread_more */).clone(), v_memory.clone(), V::None, rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?])?);
}
static SIG__after_a_lost_thread: rt::Sig = rt::Sig { name: "_after_a_lost_thread", params: &["clean", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// Note the pool this reply came from, and that a heavy line was answered, for the turn after.
///
/// Written where the reply is chosen, so it lands in this module's copy of the memory: the
/// arbiter keeps the copy of the module whose reply the person got, and a note made by a module
/// that lost is thrown away with its copy. That is what makes the note trustworthy - it is only
/// there when the heavy reply is the one that was said.
pub fn _the_weight_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_feeling = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    v_index = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
    let w235 = { let mut d234 = rt::Dict::default();
rt::dict_put(&mut d234, rt::k(K + 70 /* kind */).clone(), v_feeling.clone())?;
rt::dict_put(&mut d234, rt::k(K + 148 /* turn */).clone(), v_index.clone())?;
V::dict(d234) };
    rt::set_index(&v_memory, rt::k(K + 153 /* said_kind */), w235)?;
    if !rt::contains(&rt::g(n::G_HEAVY_FEELINGS), &v_feeling)? {
        return Ok(V::None);
    }
    let w237 = { let mut d236 = rt::Dict::default();
rt::dict_put(&mut d236, rt::k(K + 55 /* feeling */).clone(), v_feeling.clone())?;
rt::dict_put(&mut d236, rt::k(K + 148 /* turn */).clone(), v_index.clone())?;
V::dict(d236) };
    rt::set_index(&v_memory, rt::k(K + 154 /* heavy_reply */), w237)?;
    Ok(V::None)
}
static SIG__the_weight_said: rt::Sig = rt::Sig { name: "_the_weight_said", params: &["memory", "feeling"], positional: 2, vararg: false, kwarg: false };

/// (start, stop) of the phrase in these words, or None when no phrase is there.
///
/// "not much" and "nothing much" are spans; so is a lone "much" behind a form of "do"
/// ("havent done much today"). The words inside a "not ... much" span are checked here, which
/// is the whole point: "not eating much" is not this phrase.
pub fn _nothing_much_span(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_start = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_at = V::Undef;
    'l239: for x238 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w240 = x238;
        let u240 = rt::unpack(&w240, 2)?;
        v_i = u240[0].clone();
        v_word = u240[1].clone();
        if rt::contains(rt::k(K + 155), &v_word)? {
            return Ok(V::tuple(vec![v_i.clone(), rt::add(&v_i, &V::Int(1))?]));
        }
    }
    'l242: for x241 in rt::iter(rt::k(K + 156))? {
        v_opener = x241;
        if !rt::contains(&v_words, &v_opener)? {
            continue 'l242;
        }
        v_start = rt::method(&v_words, "index", &[v_opener.clone()], &[])?;
        if !rt::contains(&rt::slice(&v_words, &rt::add(&v_start, &V::Int(1))?, &V::None, &V::None)?, rt::k(K + 157 /* much */))? {
            continue 'l242;
        }
        v_stop = rt::method(&v_words, "index", &[rt::k(K + 157 /* much */).clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
        if { let mut r243 = true;
        'g243: for x244 in rt::iter(&rt::slice(&v_words, &rt::add(&v_start, &V::Int(1))?, &v_stop, &V::None)?)? {
        let v_word = x244;
        if !rt::contains(&rt::g(n::G__NOTHING_MUCH_BETWEEN), &v_word)? { r243 = false; break 'g243; }
        }
r243 } {
            return Ok(V::tuple(vec![v_start.clone(), rt::add(&v_stop, &V::Int(1))?]));
        }
        return Ok(V::None);
    }
    if rt::contains(&v_words, rt::k(K + 157 /* much */))? {
        v_at = rt::method(&v_words, "index", &[rt::k(K + 157 /* much */).clone()], &[])?;
        if { let mut r245 = false;
        'g245: for x246 in rt::iter(&rt::slice(&v_words, &V::None, &v_at, &V::None)?)? {
        let v_word = x246;
        if rt::contains(&rt::g(n::G__NOTHING_MUCH_DO), &v_word)? { r245 = true; break 'g245; }
        }
r245 } {
            return Ok(V::tuple(vec![v_at.clone(), rt::add(&v_at, &V::Int(1))?]));
        }
    }
    return Ok(V::None);
}
static SIG__nothing_much_span: rt::Sig = rt::Sig { name: "_nothing_much_span", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line says "not much" or "nothing much" and nothing else of its own.
///
/// The words around the phrase are the ones a spoken answer carries ("im", "yeah", "tbh"), and
/// the tail after a comma or a "just" is the rest of that answer ("not much, just working").
/// Anything else is a subject: a verb between "not" and "much", or a word after the phrase that
/// is not one of the doings above.
pub fn _says_nothing_much(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::b(B::set, &[v_tokens.clone()], &[])?;
    if !rt::meets(&v_said, &rt::const_set(rt::k(K + 158), true))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 159 /* \\bhow\\s+(?:much|many)\\b */).clone(), { let o247 = v_clean.clone(); if rt::truthy(&o247) { o247 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_said, rt::k(K + 157 /* much */))? && !(rt::meets(&v_said, &rt::const_set(rt::k(K + 160), true))? || rt::meets(&v_said, &rt::g(n::G__NOTHING_MUCH_DO))?)) {
        return Ok(V::Bool(false));
    }
    if rt::le(&v_said, &rt::g(n::G__NOTHING_MUCH_FILLER))? {
        return Ok(V::Bool(true));
    }
    v_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 161 /* [,;:]|\\s-\\s */).clone(), { let o248 = v_clean.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(1)], &[])?, &V::Int(0))?;
    v_words = self::_tokens(&[v_clause.clone()])?;
    v_span = self::_nothing_much_span(&[v_words.clone()])?;
    if rt::is_none(&v_span) {
        return Ok(V::Bool(false));
    }
    let w249 = v_span.clone();
    let u249 = rt::unpack(&w249, 2)?;
    v_start = u249[0].clone();
    v_stop = u249[1].clone();
    let p250_0 = rt::slice(&v_words, &V::None, &v_start, &V::None)?;
    let p250_1 = rt::slice(&v_words, &v_stop, &V::None, &V::None)?;
    v_before = p250_0;
    v_after = p250_1;
    'l252: for x251 in rt::iter(&rt::b(B::enumerate, &[v_after.clone()], &[])?)? {
        let w253 = x251;
        let u253 = rt::unpack(&w253, 2)?;
        v_at = u253[0].clone();
        v_word = u253[1].clone();
        if rt::contains(&rt::g(n::G__NOTHING_MUCH_TAIL), &v_word)? {
            v_after = rt::slice(&v_after, &V::None, &v_at, &V::None)?;
            break 'l252;
        }
    }
    if !rt::le(&rt::b(B::set, &[v_after.clone()], &[])?, &rt::bit_or(&rt::bit_or(&rt::g(n::G__NOTHING_MUCH_FILLER), &rt::g(n::G__NOTHING_MUCH_AFTER))?, &rt::g(n::G__NOTHING_MUCH_BETWEEN))?)? {
        return Ok(V::Bool(false));
    }
    if !rt::le(&rt::b(B::set, &[v_before.clone()], &[])?, &rt::bit_or(&rt::g(n::G__NOTHING_MUCH_FILLER), &rt::g(n::G__NOTHING_MUCH_DO))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__says_nothing_much: rt::Sig = rt::Sig { name: "_says_nothing_much", params: &["tokens", "clean"], positional: 2, vararg: false, kwarg: false };

/// The bot's last reply, looking past the turn it is answering now.
pub fn _the_line_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    'l256: for x254 in rt::iter(&rt::b(B::reversed, &[{ let o255 = v_turns.clone(); if rt::truthy(&o255) { o255 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x254;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 5 /* bot */))? } else { V::None };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(rt::strip(&v_said)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_line_on_the_screen: rt::Sig = rt::Sig { name: "_the_line_on_the_screen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thank-you pool that does not claim to have helped when the bot only asked.
///
/// "im learning to drive" is answered "Worth doing. What would you like help with first?", and a
/// "thank you" straight after it came back "Glad that helped." - a claim about a turn that answered
/// nothing. Nothing had helped yet: the bot had asked a question, and the question is on the
/// screen, so the line that says it helped is left out of the pool for that turn.
pub fn _thanks_that_fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_left = V::Undef;
    v_said = self::_the_line_on_the_screen(&[v_memory.clone()])?;
    if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?)) {
        return Ok(v_options.clone());
    }
    v_left = V::list({ let mut l257: Vec<V> = Vec::new();
    for x258 in rt::iter(&v_options)? {
    let v_option = x258;
    if !!rt::contains(&v_option, rt::k(K + 162 /* helped */))? { continue; }
    l257.push(v_option.clone());
    }
l257 });
    return Ok({ let o259 = v_left.clone(); if rt::truthy(&o259) { o259 } else { v_options.clone() } });
}
static SIG__thanks_that_fit: rt::Sig = rt::Sig { name: "_thanks_that_fit", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_name = a[2].clone();
    let mut v_seed = a[3].clone();
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_text = V::Undef;
    if !rt::truthy(&self::_mid_chat(&[v_memory.clone()])?) {
        v_kind = rt::method(&rt::g(n::G_FIRST_LINE_POOL), "get", &[v_kind.clone(), v_kind.clone()], &[])?;
    }
    if (rt::eq_str(&v_kind, "greeting") && rt::truthy(&self::_mid_chat(&[v_memory.clone()])?) && !rt::truthy(&self::_says_the_time_of_day(&[v_memory.clone()])?)) {
        if rt::truthy(&v_name) {
            return Ok(crate::compose::pick(&[V::list({ let mut l260: Vec<V> = Vec::new();
            for x261 in rt::iter(&rt::index(&rt::g(n::G_REPLIES), rt::k(K + 164 /* check_in_name */))?)? {
            let v_o = x261;
            l260.push(rt::method(&v_o, "format", &[], &[("name", v_name.clone())])?);
            }
l260 }), v_memory.clone(), v_seed.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 165 /* check_in */))?], &[])?, v_memory.clone(), v_seed.clone()])?);
    }
    if (rt::eq_str(&v_kind, "howareyou") && rt::truthy(&self::_mid_chat(&[v_memory.clone()])?)) {
        if rt::truthy(&self::said_loss(&[v_memory.clone()])?) {
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 167 /* howareyou_loss */))?], &[])?, v_memory.clone(), v_seed.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 168 /* howareyou_mid */))?], &[])?, v_memory.clone(), v_seed.clone()])?);
    }
    v_part = self::_the_part_of_day(&[v_memory.clone()])?;
    if (rt::eq_str(&v_kind, "greeting") && rt::truthy(&v_part)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), &rt::add(rt::k(K + 169 /* greeting_ */), &v_part)?)?], &[])?, v_memory.clone(), v_seed.clone()])?);
    }
    let _ = self::_the_weight_said(&[v_memory.clone(), v_kind.clone()])?;
    let _ = self::_the_lost_thread_asked(&[v_memory.clone(), v_kind.clone()])?;
    v_options = rt::index(&rt::g(n::G_REPLIES), &v_kind)?;
    if !rt::truthy(&self::_mid_chat(&[v_memory.clone()])?) {
        v_fresh = V::list({ let mut l262: Vec<V> = Vec::new();
        for x263 in rt::iter(&v_options)? {
        let v_o = x263;
        if !!rt::truthy(&crate::compose::onscreen::talks_about_the_conversation(&[v_o.clone()])?) { continue; }
        l262.push(v_o.clone());
        }
l262 });
        v_options = { let o264 = v_fresh.clone(); if rt::truthy(&o264) { o264 } else { v_options.clone() } };
    }
    if rt::eq_str(&v_kind, "thanks") {
        v_options = self::_thanks_that_fit(&[v_options.clone(), v_memory.clone()])?;
    }
    if (rt::truthy(&v_name) && rt::eq_str(&v_kind, "greeting")) {
        v_options = rt::index(&rt::g(n::G_REPLIES), rt::k(K + 171 /* greeting_name */))?;
    }
    if (rt::contains(&rt::g(n::G_CHEER_KINDS), &v_kind)? && rt::truthy(&self::_a_death_just_said(&[v_memory.clone()])?)) {
        v_options = rt::g(n::G_CHEER_IN_LOSS);
    } else {
        if rt::contains(rt::k(K + 172), &v_kind)? {
            v_fits = V::list({ let mut l265: Vec<V> = Vec::new();
            for x266 in rt::iter(&v_options)? {
            let v_o = x266;
            if !rt::contains(&rt::g(n::G_NEEDS_AHEAD), &v_o)? { continue; }
            l265.push(v_o.clone());
            }
l265 });
            if rt::truthy(&rt::method(&rt::g(n::G_AHEAD), "search", &[rt::str(&v_seed)], &[])?) {
                v_options = { let o267 = v_fits.clone(); if rt::truthy(&o267) { o267 } else { v_options.clone() } };
            } else {
                v_options = { let o268 = V::list({ let mut l269: Vec<V> = Vec::new();
                for x270 in rt::iter(&v_options)? {
                let v_o = x270;
                if !!rt::contains(&rt::g(n::G_NEEDS_AHEAD), &v_o)? { continue; }
                l269.push(v_o.clone());
                }
l269 }); if rt::truthy(&o268) { o268 } else { v_options.clone() } };
            }
        }
    }
    v_text = crate::compose::pick(&[V::list({ let mut l271: Vec<V> = Vec::new();
    for x272 in rt::iter(&v_options)? {
    let v_option = x272;
    l271.push(rt::method(&v_option, "format", &[], &[("name", v_name.clone())])?);
    }
l271 }), v_memory.clone(), v_seed.clone()])?;
    return Ok(v_text.clone());
}
static SIG__reply: rt::Sig = rt::Sig { name: "_reply", params: &["kind", "memory", "name", "seed"], positional: 4, vararg: false, kwarg: false };

/// Which part of the day a hello names, or None when it names none.
pub fn _the_part_of_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_words = if rt::isa(&v_read, &[B::dict]) { rt::split(&rt::lower(&rt::str(&{ let o273 = rt::get(&{ let o275 = v_read.clone(); if rt::truthy(&o275) { o275 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 86 /* plain */))?; if rt::truthy(&o273) { o273 } else { rt::k(K + 0 /*  */).clone() } }))?)? } else { V::list(vec![]) };
    'l277: for x276 in rt::iter(rt::k(K + 173))? {
        v_part = x276;
        if rt::contains(&v_words, &v_part)? {
            return Ok(v_part.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_part_of_day: rt::Sig = rt::Sig { name: "_the_part_of_day", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the hello names the part of the day: "good morning" keeps its morning.
///
/// Read from what the understanding engine made of the line, which is set before any module
/// answers. A hello that says which part of the day it is has already said something, and
/// answering it with a check-in throws that away.
pub fn _says_the_time_of_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_words = if rt::isa(&v_read, &[B::dict]) { rt::split(&rt::lower(&rt::str(&{ let o278 = rt::get(&{ let o280 = v_read.clone(); if rt::truthy(&o280) { o280 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 86 /* plain */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 0 /*  */).clone() } }))?)? } else { V::list(vec![]) };
    return Ok(V::Bool({ let mut r281 = false;
    'g281: for x282 in rt::iter(rt::k(K + 173))? {
    let v_word = x282;
    if rt::contains(&v_words, &v_word)? { r281 = true; break 'g281; }
    }
r281 }));
}
static SIG__says_the_time_of_day: rt::Sig = rt::Sig { name: "_says_the_time_of_day", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is somewhere in a conversation, not the first thing said.
///
/// "Is there an earlier turn?" is asked in one place, `bot/compose/onscreen.py`, so that this
/// module's pools and the arbiter's pick among the modules cannot disagree about it.
pub fn _mid_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::compose::onscreen::earlier_turn(&[v_memory.clone()])?);
}
static SIG__mid_chat: rt::Sig = rt::Sig { name: "_mid_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (name, plan) from what the user said on this turn, if they have just introduced
/// themselves. Welcome them once, rather than on every later line.
pub fn _just_met(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_log = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_name = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_entry = V::Undef;
    v_log = rt::get(&v_memory, rt::k(K + 174 /* facts_log */))?;
    if !rt::isa(&v_log, &[B::list]) {
        return Ok(rt::k(K + 175).clone());
    }
    let p283_0 = V::int(rt::len(&{ let o284 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o284) { o284 } else { V::list(vec![]) } })?);
    let p283_1 = rt::k(K + 0 /*  */).clone();
    let p283_2 = rt::k(K + 0 /*  */).clone();
    v_turn = p283_0;
    v_name = p283_1;
    v_plan = p283_2;
    'l286: for x285 in rt::iter(&rt::slice(&v_log, &V::Int(-6), &V::None, &V::None)?)? {
        v_entry = x285;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::eq(&rt::get(&v_entry, rt::k(K + 148 /* turn */))?, &v_turn)) {
            continue 'l286;
        }
        if (rt::eq_str(&rt::get(&v_entry, rt::k(K + 176 /* key */))?, "name") && rt::isa(&rt::get(&v_entry, rt::k(K + 177 /* value */))?, &[B::str])) {
            v_name = rt::index(&v_entry, rt::k(K + 177 /* value */))?;
        }
        if (rt::eq_str(&rt::get(&v_entry, rt::k(K + 176 /* key */))?, "plan") && rt::isa(&rt::get(&v_entry, rt::k(K + 177 /* value */))?, &[B::str])) {
            v_plan = rt::index(&v_entry, rt::k(K + 177 /* value */))?;
        }
    }
    return Ok(V::tuple(vec![v_name.clone(), v_plan.clone()]));
}
static SIG__just_met: rt::Sig = rt::Sig { name: "_just_met", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The -ing form of a plan's first verb: "learn" -> "learning", "save" -> "saving".
pub fn _ing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_word)?;
    if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 178 /* ie */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_low, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 179 /* ying */))?);
    }
    if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 180 /* e */).clone()], &[])?) && !rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 181 /* ee */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
        return Ok(rt::add(&rt::slice(&v_low, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 182 /* ing */))?);
    }
    if (rt::le(&V::int(rt::len(&v_low)?), &V::Int(4))? && rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 183 /* [^aeiou]*[aeiou][^aeiouwxy] */).clone(), v_low.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(&v_low, &rt::index(&v_low, &V::Int(-1))?)?, rt::k(K + 182 /* ing */))?);
    }
    return Ok(rt::add(&v_low, rt::k(K + 182 /* ing */))?);
}
static SIG__ing: rt::Sig = rt::Sig { name: "_ing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What to add to a first meeting, from the plan said on the same line, or "".
pub fn _plan_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_first = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o287 = v_plan.clone(); if rt::truthy(&o287) { o287 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 123 /*  .!?, */).clone()], &[])?;
    v_first = if rt::truthy(&v_text) { rt::lower(&rt::index(&rt::split(&v_text)?, &V::Int(0))?)? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::b(B::re_sub, &[rt::k(K + 184 /* \\b(im|ive|ill)\\b */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(rt::k(K + 185 /* i' */), &rt::slice(&rt::method(&v_m, "group", &[V::Int(0)], &[])?, &V::Int(1), &V::None, &V::None)?)?)
}) }, v_text.clone()], &[("flags", V::Int(2))])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 186 /* \\bwere\\b */).clone(), rt::k(K + 187 /* we're */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 188 /* \\bweve\\b */).clone(), rt::k(K + 189 /* we've */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    v_clause = crate::memory::you(&[v_said.clone()])?;
    if (rt::truthy(&rt::method(&rt::lower(&v_clause)?, "startswith", &[rt::k(K + 190 /* you */).clone()], &[])?) && rt::contains(&rt::g(n::G_PLAN_CLAUSE_OPENS), &v_first)?) {
        return Ok(rt::add(&rt::lower(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::contains(&rt::g(n::G_PLAN_THINGS_OPEN), &v_first)? {
        v_clause = rt::add(&rt::lower(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(rt::method(&rt::method(&v_clause, "rstrip", &[rt::k(K + 191 /* .!? */).clone()], &[])?, "rstrip", &[], &[])?);
    }
    v_words = rt::split(&v_clause)?;
    if (rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 182 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_first)?), &V::Int(4))?) {
        return Ok(rt::add(&rt::lower(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (rt::contains(&rt::g(n::G_PLAN_VERB_OPENS), &v_first)? && rt::truthy(&v_words)) {
        let w288 = self::_ing(&[rt::index(&v_words, &V::Int(0))?])?;
        rt::set_index(&v_words, &V::Int(0), w288)?;
        return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?);
    }
    if rt::eq_str(&v_first, "for") {
        return Ok(rt::add(&rt::add(rt::k(K + 193 /* saving  */), &rt::lower(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__plan_clause: rt::Sig = rt::Sig { name: "_plan_clause", params: &["plan"], positional: 1, vararg: false, kwarg: false };

pub fn _is_greeting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_tokens) && { let mut r291 = true;
    'g291: for x292 in rt::iter(&v_tokens)? {
    let v_t = x292;
    if !rt::contains(&rt::g(n::G_GREET_FILLER), &v_t)? { r291 = false; break 'g291; }
    }
r291 } && { let mut r293 = false;
    'g293: for x294 in rt::iter(&v_tokens)? {
    let v_t = x294;
    if rt::contains(&rt::g(n::G_GREET_CORE), &v_t)? { r293 = true; break 'g293; }
    }
r293 })));
}
static SIG__is_greeting: rt::Sig = rt::Sig { name: "_is_greeting", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Whether this hedge is the answer to how-are-you rather than a way of carrying a trouble.
///
/// "cant complain" after "how are you" is small talk, and it went unanswered on main ("One of
/// those days? What's up?"). The same words after "i lost my job" or "my mum died last month"
/// are how somebody carries the trouble, not an invitation to talk about the weekend: "could be
/// worse" there was answered "That'll do. Anything you're looking forward to?" by the pool this
/// branch feeds. So the pool takes the turn only when the hedge opens the chat or answers a
/// question the bot asked about the person. Otherwise the line is left to whatever answers a
/// line said in a hard week, which is where the listening replies are.
pub fn _a_hedge_answering_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_note = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(true));
    }
    v_note = rt::get(&v_memory, rt::k(K + 153 /* said_kind */))?;
    if (!rt::isa(&v_note, &[B::dict]) || !rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ASKED_HOW_ARE_YOU), &rt::get(&v_note, rt::k(K + 70 /* kind */))?)?));
}
static SIG__a_hedge_answering_the_question: rt::Sig = rt::Sig { name: "_a_hedge_answering_the_question", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when a negator in front of a good word turns it into the low feeling the line names.
///
/// "im not good" is not the good news "im good" is, and neither is "im not too good" - the
/// intensifier in the middle is why a bare check for the word "not" in the line answered both
/// with "Good to know." So the walk skips the words that only push the denial further out and
/// looks at the first real word after the negator.
pub fn _denies_a_good_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_word = V::Undef;
    'l296: for x295 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w297 = x295;
        let u297 = rt::unpack(&w297, 2)?;
        v_index = u297[0].clone();
        v_token = u297[1].clone();
        if !rt::contains(rt::k(K + 194), &v_token)? {
            continue 'l296;
        }
        'l299: for x298 in rt::iter(&rt::slice(&v_tokens, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
            v_word = x298;
            if rt::contains(&rt::g(n::G_DENIAL_FILLER), &v_word)? {
                continue 'l299;
            }
            if rt::contains(&rt::g(n::G_POSITIVE), &v_word)? {
                return Ok(V::Bool(true));
            }
            break 'l299;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__denies_a_good_word: rt::Sig = rt::Sig { name: "_denies_a_good_word", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

pub fn _is_thanks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_tokens) && { let mut r302 = false;
    'g302: for x303 in rt::iter(&v_tokens)? {
    let v_t = x303;
    if rt::contains(&rt::g(n::G_THANKS_CORE), &v_t)? { r302 = true; break 'g302; }
    }
r302 } && { let mut r304 = true;
    'g304: for x305 in rt::iter(&v_tokens)? {
    let v_t = x305;
    if !(rt::contains(&rt::g(n::G_THANKS_FILLER), &v_t)? || rt::contains(&rt::g(n::G_THANKS_LOOSE), &v_t)? || rt::contains(&rt::g(n::G_THANKS_CORE), &v_t)?) { r304 = false; break 'g304; }
    }
r304 })));
}
static SIG__is_thanks: rt::Sig = rt::Sig { name: "_is_thanks", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// The same line with the "at all" a no is said firmly with taken out.
pub fn _without_the_at_all(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_token = V::Undef;
    v_kept = V::list(vec![]);
    'l307: for x306 in rt::iter(&v_tokens)? {
        v_token = x306;
        if (rt::eq(&v_token, &rt::index(&rt::g(n::G_A_FIRM_NO), &V::Int(1))?) && rt::truthy(&v_kept) && rt::eq(&rt::index(&v_kept, &V::Int(-1))?, &rt::index(&rt::g(n::G_A_FIRM_NO), &V::Int(0))?)) {
            let _ = rt::method(&v_kept, "pop", &[], &[])?;
            continue 'l307;
        }
        let _ = rt::method(&v_kept, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__without_the_at_all: rt::Sig = rt::Sig { name: "_without_the_at_all", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// The same line with the acknowledgements around the thank-you dropped.
pub fn _without_the_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let p308_0 = V::Int(0);
    let p308_1 = V::int(rt::len(&v_tokens)?);
    v_start = p308_0;
    v_end = p308_1;
    'l309: loop {
        if !(rt::lt(&v_start, &rt::sub(&v_end, &V::Int(1))?)? && rt::contains(&rt::g(n::G_A_NOD_BEFORE), &rt::index(&v_tokens, &v_start)?)? && !rt::contains(&rt::g(n::G_THANKS_CORE), &rt::index(&v_tokens, &v_start)?)?) { break 'l309; }
        let z310 = V::Int(1);
        rt::iadd(&mut v_start, &z310)?;
    }
    'l311: loop {
        if !(rt::gt(&rt::sub(&v_end, &V::Int(1))?, &v_start)? && rt::contains(&rt::g(n::G_A_NOD_BEFORE), &rt::index(&v_tokens, &rt::sub(&v_end, &V::Int(1))?)?)? && !rt::contains(&rt::g(n::G_THANKS_CORE), &rt::index(&v_tokens, &rt::sub(&v_end, &V::Int(1))?)?)?) { break 'l311; }
        let z312 = V::Int(1);
        rt::isub(&mut v_end, &z312)?;
    }
    return Ok(if (rt::truthy(&v_start) || !rt::eq(&v_end, &V::int(rt::len(&v_tokens)?))) { rt::slice(&v_tokens, &v_start, &v_end, &V::None)? } else { v_tokens.clone() });
}
static SIG__without_the_nod: rt::Sig = rt::Sig { name: "_without_the_nod", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

pub fn _is_howareyou(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_rest_words = V::Undef;
    if !{ let c313_0 = V::Int(1); let c313_1 = V::int(rt::len(&v_tokens)?); rt::le(&c313_0, &c313_1)? && { let c313_2 = V::Int(7); rt::le(&c313_1, &c313_2)? } } {
        return Ok(V::Bool(false));
    }
    v_line = rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_HOW_ARE_YOU), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_asks_about_the_make(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::strip(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (rt::truthy(&rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "endswith", &[rt::k(K + 55 /* feeling */).clone()], &[])?) && rt::truthy(&rt::method(&v_rest, "startswith", &[rt::k(K + 195 /* about  */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 196 /* with\\s+(?:my|our|your|his|her|their|the)\\s+\\w */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_rest_words = rt::split(&v_rest)?;
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_HOW_ARE_YOU_CONTENT), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_rest_words, &V::None, &V::Int(2), &V::None)?], &[])?)?));
}
static SIG__is_howareyou: rt::Sig = rt::Sig { name: "_is_howareyou", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// True when the composer reads the line as a question about what the bot is made of.
pub fn _asks_about_the_make(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let r314: Result<(), rt::Exc> = 't314: {
        return Ok(V::Bool(rt::tr!('t314, rt::contains(&rt::g(n::G_THE_MAKE), &rt::tr!('t314, crate::compose::fallback::about_the_bot(&[v_line.clone()]))))));
        Ok(())
    };
    if let Err(e314) = r314 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_about_the_make: rt::Sig = rt::Sig { name: "_asks_about_the_make", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A goodbye, even with a short breather in front of it.
///
/// "talk later", "catch you later" and "Ha, fair enough. Talk later!" all say the person
/// is leaving. A plan to talk ("we should talk later about the boiler") is not a goodbye:
/// the words that carry the plan are outside the small set a goodbye is built from.
pub fn _is_bye(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    if (!rt::truthy(&v_tokens) || !{ let mut r315 = true;
    'g315: for x316 in rt::iter(&v_tokens)? {
    let v_t = x316;
    if !rt::contains(&rt::g(n::G_BYE_FILLER), &v_t)? { r315 = false; break 'g315; }
    }
r315 }) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_leaves(&[v_tokens.clone()])?);
}
static SIG__is_bye: rt::Sig = rt::Sig { name: "_is_bye", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// True when this clause is the act of leaving, not a word that only looks like one.
///
/// "ok, night then" and "catch you later" leave; "nice night" - said after they told you what
/// they did - is a comment about their evening, and "ok, see you at the weekend" is a plan.
pub fn _leaves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_going = V::Undef;
    let mut v_away = V::Undef;
    if !rt::truthy(&v_tokens) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_LEAVES_ONLY), &rt::b(B::tuple, &[v_tokens.clone()], &[])?)? || rt::eq(&rt::b(B::tuple, &[v_tokens.clone()], &[])?, rt::k(K + 197))) {
        return Ok(V::Bool(true));
    }
    if { let mut r317 = false;
    'g317: for x318 in rt::iter(&v_tokens)? {
    let v_t = x318;
    if rt::contains(rt::k(K + 198), &v_t)? { r317 = true; break 'g317; }
    }
r317 } {
        return Ok(V::Bool(true));
    }
    if ({ let mut r319 = false;
    'g319: for x320 in rt::iter(&v_tokens)? {
    let v_t = x320;
    if rt::contains(&rt::g(n::G_BYE_TIME), &v_t)? { r319 = true; break 'g319; }
    }
r319 } && { let mut r321 = false;
    'g321: for x322 in rt::iter(&v_tokens)? {
    let v_t = x322;
    if rt::contains(&rt::g(n::G_BYE_VERB), &v_t)? { r321 = true; break 'g321; }
    }
r321 }) {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&rt::index(&v_tokens, &V::Int(0))?, "see") && { let mut r323 = false;
    'g323: for x324 in rt::iter(&v_tokens)? {
    let v_t = x324;
    if rt::contains(rt::k(K + 200), &v_t)? { r323 = true; break 'g323; }
    }
r323 }) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 201).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_going = V::Bool({ let mut r325 = false;
    'g325: for x326 in rt::iter(&v_tokens)? {
    let v_t = x326;
    if rt::contains(rt::k(K + 202), &v_t)? { r325 = true; break 'g325; }
    }
r325 });
    v_away = V::Bool({ let mut r327 = false;
    'g327: for x328 in rt::iter(&v_tokens)? {
    let v_t = x328;
    if rt::contains(rt::k(K + 203), &v_t)? { r327 = true; break 'g327; }
    }
r327 });
    if (rt::truthy(&v_going) && rt::truthy(&v_away) && { let mut r329 = true;
    'g329: for x330 in rt::iter(&v_tokens)? {
    let v_t = x330;
    if !rt::contains(&rt::g(n::G_LEAVING_WORDS), &v_t)? { r329 = false; break 'g329; }
    }
r329 }) {
        return Ok(V::Bool(true));
    }
    if ({ let mut r331 = false;
    'g331: for x332 in rt::iter(&v_tokens)? {
    let v_t = x332;
    if rt::contains(&rt::g(n::G_BYE_TIME), &v_t)? { r331 = true; break 'g331; }
    }
r331 } && { let mut r333 = true;
    'g333: for x334 in rt::iter(&v_tokens)? {
    let v_t = x334;
    if !(rt::contains(&rt::g(n::G_BYE_TIME), &v_t)? || rt::contains(rt::k(K + 204), &v_t)?) { r333 = false; break 'g333; }
    }
r333 }) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&v_tokens, rt::k(K + 205 /* night */))? || rt::contains(&v_tokens, rt::k(K + 206 /* later */))?) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_DESCRIBES_THE_DAY), "search", &[rt::method(rt::k(K + 20 /*   */), "join", &[v_tokens.clone()], &[])?], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__leaves: rt::Sig = rt::Sig { name: "_leaves", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Which goodbye pool fits this sign-off: the night one only when the line says it is night.
pub fn _bye_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    return Ok(if { let mut r335 = false;
    'g335: for x336 in rt::iter(&v_tokens)? {
    let v_token = x336;
    if rt::contains(&rt::g(n::G_NIGHT_SIGNOFF), &v_token)? { r335 = true; break 'g335; }
    }
r335 } { rt::k(K + 207 /* bye_night */).clone() } else { rt::k(K + 208 /* bye */).clone() });
}
static SIG__bye_kind: rt::Sig = rt::Sig { name: "_bye_kind", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// The last clause is a goodbye even when the words before it are not filler.
///
/// "right, i'm going to make a start. catch you later!" says goodbye at the end; a plan to
/// talk ("we need to talk later about the boiler") is one clause and stays a plan.
pub fn _ending_bye(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clauses = V::Undef;
    if rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_clauses = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 209 /* clauses */))? } else { V::None };
    if !rt::truthy(&v_clauses) {
        v_clauses = V::list({ let mut l337: Vec<V> = Vec::new();
        for x338 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 210 /* [.!?]+ */).clone(), v_clean.clone()], &[])?)? {
        let v_part = x338;
        if !rt::truthy(&rt::strip(&v_part)?) { continue; }
        l337.push(self::_tokens(&[v_part.clone()])?);
        }
l337 });
    }
    return Ok({ let o339 = V::Bool(rt::gt(&V::int(rt::len(&v_clauses)?), &V::Int(1))?); if !rt::truthy(&o339) { o339 } else { self::_is_bye(&[rt::index(&v_clauses, &V::Int(-1))?])? } });
}
static SIG__ending_bye: rt::Sig = rt::Sig { name: "_ending_bye", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for a frequency said after a trouble, or None.
///
/// Only a line that is the frequency itself counts, and only when the turn before named a
/// trouble of the person's own: their sleep, or a symptom. A death or a worry in the last few
/// turns owns the frequency too ("my mum died" / "its every night" is grief, not sleep hygiene),
/// and someone else's night ("my son keeps waking up") is theirs, not the person's.
pub fn _frequency_of_the_last_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_frequency = V::Undef;
    let mut v_often = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_night_phrase = V::Undef;
    let mut v_night = V::Undef;
    let mut v_body = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_pool = V::Undef;
    v_frequency = rt::method(&rt::g(n::G_FREQUENCY_ONLY), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_frequency) {
        return Ok(V::None);
    }
    v_often = rt::strip(&rt::method(&v_frequency, "group", &[V::Int(1)], &[])?)?;
    v_often = rt::add(&rt::method(&rt::slice(&v_often, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_often, &V::Int(1), &V::None, &V::None)?)?;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o341 = rt::get(&v_last, rt::k(K + 7 /* user */))?; if rt::truthy(&o341) { o341 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&self::_loss_recent(&[v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_WORRY), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_night_phrase = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 211).clone(), v_often.clone(), V::Int(2)], &[])?));
    v_night = { let o343 = v_night_phrase.clone(); if !rt::truthy(&o343) { o343 } else { { let o342 = self::_my_night(&[v_said.clone()])?; if !rt::truthy(&o342) { o342 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_MY_NIGHT), "search", &[v_said.clone()], &[])?)) } } } };
    v_body = { let o346 = V::Bool(!rt::truthy(&v_night)); if !rt::truthy(&o346) { o346 } else { { let o345 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_MY_NIGHT), "search", &[v_said.clone()], &[])?)); if !rt::truthy(&o345) { o345 } else { { let o344 = rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_said.clone()], &[])?; if rt::truthy(&o344) { o344 } else { crate::compose::badnews::reads_like_a_symptom(&[v_said.clone()])? } } } } } };
    if !(rt::truthy(&v_night) || rt::truthy(&v_body)) {
        return Ok(V::None);
    }
    v_earlier = rt::str(&{ let o347 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o347) { o347 } else { rt::k(K + 0 /*  */).clone() } });
    v_kept = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 212 /* \\b(?:how long|how often|weeks?|months?)\\b */).clone(), v_earlier.clone(), V::Int(2)], &[])?));
    v_pool = if (rt::truthy(&v_night) && rt::truthy(&v_kept)) { rt::g(n::G_NIGHT_FREQUENCY_KEPT) } else { if rt::truthy(&v_night) { rt::g(n::G_NIGHT_FREQUENCY) } else { if rt::truthy(&v_kept) { rt::g(n::G_BODY_FREQUENCY_KEPT) } else { rt::g(n::G_BODY_FREQUENCY) } } };
    return Ok(V::tuple({ let mut l348: Vec<V> = Vec::new();
    for x349 in rt::iter(&v_pool)? {
    let v_line = x349;
    l348.push(rt::method(&v_line, "format", &[], &[("often", v_often.clone())])?);
    }
l348 }));
}
static SIG__frequency_of_the_last_trouble: rt::Sig = rt::Sig { name: "_frequency_of_the_last_trouble", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the knowledge base answers this frequency about the person themselves.
///
/// The entry's own answer is better than the general frequency line: it knows it is the
/// morning headache or the throat that is sore first thing. It is only stepped over when there
/// is no entry, or when the entry is about somebody else (the child-cough card after an adult
/// said "i have a cough"), because that one is the wrong person's answer.
pub fn _answers_has_the_frequency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_guess = V::Undef;
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let r350: Result<(), rt::Exc> = 't350: {
        let _ = rt::tr!('t350, rt::import_from(crate::modules::ID, "answers"));
        v_guess = rt::tr!('t350, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[]));
        v_said = rt::tr!('t350, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_clean.clone(), v_guess.clone()], &[]));
        Ok(())
    };
    if let Err(e350) = r350 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_flat = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?;
    if (!rt::truthy(&v_flat) || rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_OR_THEM), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o351 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o351) { o351 } else { V::list(vec![]) } };
    v_before = if rt::truthy(&v_turns) { rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o352 = rt::get(&{ let o354 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o354) { o354 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* bot */))?; if rt::truthy(&o352) { o352 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&rt::method(&v_flat, "startswith", &[rt::k(K + 213 /* same answer */).clone()], &[])?) || (rt::truthy(&v_before) && rt::contains(&v_flat, &rt::slice(&v_before, &V::None, &V::Int(60), &V::None)?)?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__answers_has_the_frequency: rt::Sig = rt::Sig { name: "_answers_has_the_frequency", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this line is a frequency after the person's own trouble, and this module has it.
///
/// The frequency is a line read whole: the trouble was named a turn earlier, so an entry that
/// answered it can match the line's topic and hand the whole paragraph over again ("i have a
/// cough" / "its every night"). The arbiter asks this module, so the next turn is this one.
///
/// An entry that answers the frequency about the person themselves keeps its turn: the morning
/// headache and the throat that is sore first thing are answers this line cannot improve on.
pub fn _frequency_is_the_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_END_OF_ROPE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_AWAKE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    let r355: Result<(), rt::Exc> = 't355: {
        if rt::truthy(&rt::tr!('t355, self::_answers_has_the_frequency(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t355, self::_frequency_of_the_last_trouble(&[v_clean.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e355) = r355 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__frequency_is_the_turn: rt::Sig = rt::Sig { name: "_frequency_is_the_turn", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Note when the reply just given was the answer to a frequency line.
///
/// The frequency reply is about the turn before it ("Every night, then ..."), not an answer of
/// its own, so a bare ask on the next turn ("what do i do now") has to read past it to the
/// trouble answer behind it. The composer cannot tell that from the module name alone, so this
/// marks the one turn; it is replaced on every following turn.
pub fn after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_behind = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    let r356: Result<(), rt::Exc> = 't356: {
        v_clean = rt::tr!('t356, rt::method(rt::k(K + 20 /*   */), "join", &[rt::tr!('t356, rt::split(&rt::tr!('t356, rt::method(&rt::tr!('t356, rt::lower(&rt::str(&{ let o357 = v_text.clone(); if rt::truthy(&o357) { o357 } else { rt::k(K + 0 /*  */).clone() } }))), "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[]))))], &[]));
        v_pool = rt::tr!('t356, self::_frequency_of_the_last_trouble(&[v_clean.clone(), v_memory.clone()]));
        let w359 = V::Bool((rt::truthy(&v_pool) && rt::tr!('t356, rt::contains(&v_pool, &rt::str(&{ let o358 = v_reply.clone(); if rt::truthy(&o358) { o358 } else { rt::k(K + 0 /*  */).clone() } })))));
        rt::tr!('t356, rt::set_index(&v_memory, rt::k(K + 214 /* frequency_reply */), w359));
        v_turns = rt::tr!('t356, rt::get(&v_memory, rt::k(K + 4 /* turns */)));
        v_behind = if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns)) { rt::tr!('t356, rt::index(&v_turns, &V::Int(-1))) } else { V::None };
        v_behind = if rt::isa(&v_behind, &[B::dict]) { v_behind.clone() } else { V::dict(rt::Dict::default()) };
        let w362 = if (rt::truthy(&rt::tr!('t356, rt::index(&v_memory, rt::k(K + 214 /* frequency_reply */)))) && rt::eq_str(&rt::tr!('t356, rt::get(&v_behind, rt::k(K + 6 /* module */))), "answers")) { rt::str(&{ let o361 = rt::tr!('t356, rt::get(&v_behind, rt::k(K + 5 /* bot */))); if rt::truthy(&o361) { o361 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        rt::tr!('t356, rt::set_index(&v_memory, rt::k(K + 215 /* frequency_answer */), w362));
        Ok(())
    };
    if let Err(e356) = r356 {
        {
            let w363 = V::Bool(false);
            rt::set_index(&v_memory, rt::k(K + 214 /* frequency_reply */), w363)?;
            let w364 = rt::k(K + 0 /*  */).clone();
            rt::set_index(&v_memory, rt::k(K + 215 /* frequency_answer */), w364)?;
        }
    }
    Ok(V::None)
}
static SIG_after: rt::Sig = rt::Sig { name: "after", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply for a night the person did not get, or None when the line says something else.
pub fn _early_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ours = V::Undef;
    let mut v_frequency = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replies = V::Undef;
    v_ours = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_LOST), "search", &[v_clean.clone()], &[])?));
    if (rt::truthy(&rt::method(&rt::g(n::G_END_OF_ROPE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_AWAKE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OTHER_SLEPT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&v_ours)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_loss_recent(&[v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_WORRY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_frequency = self::_frequency_of_the_last_trouble(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_frequency) {
        return Ok(v_frequency.clone());
    }
    'l366: for x365 in rt::iter(&rt::g(n::G_EARLY_NIGHTS))? {
        let w367 = x365;
        let u367 = rt::unpack(&w367, 2)?;
        v_pattern = u367[0].clone();
        v_replies = u367[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            if rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_clean.clone()], &[])?) {
                return Ok(rt::g(n::G_SORE_NIGHTS));
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_LOW_MOOD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_low_mood_recent(&[v_memory.clone()])?)) {
                return Ok(rt::g(n::G_MOOD_NIGHTS));
            }
            return Ok(v_replies.clone());
        }
    }
    return Ok(V::None);
}
static SIG__early_start: rt::Sig = rt::Sig { name: "_early_start", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which worry this is: about a person, about a named event, or about a thing.
///
/// "im worried about my mum" and "im worried about money" are not the same as "im nervous
/// about my driving test", and the driving-test reply ("nerves before something big are
/// normal") reads as cold on either. A named event keeps "anxious"; a person gets an answer
/// about them; anything else gets a worry reply that presumes nothing about a date.
pub fn _worry_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_WORRY_EVENT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 58 /* anxious */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORRY_PERSON), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 216 /* worry_person */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORRY_ABOUT_THING), "search", &[v_clean.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_WORRY_WHEN), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::k(K + 58 /* anxious */).clone());
        }
        return Ok(rt::k(K + 56 /* worry */).clone());
    }
    return Ok(rt::k(K + 58 /* anxious */).clone());
}
static SIG__worry_kind: rt::Sig = rt::Sig { name: "_worry_kind", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line with any "not great at <subject>" taken out, so a skill is not read as a mood.
pub fn _without_skills(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_SKILL), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?);
}
static SIG__without_skills: rt::Sig = rt::Sig { name: "_without_skills", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the last thing the bot said was a question, or when it has not spoken yet.
///
/// A good word with a thank-you on it ("great thanks", "lovely thanks") is how people close a
/// conversation after an answer: "how long do i roast a chicken" / "great thanks" is a thank-you,
/// not news, so it is only folded when the bot has just asked them something to answer.
pub fn _the_bot_just_asked_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::truthy(&v_memory) { V::list({ let mut l368: Vec<V> = Vec::new();
    for x369 in rt::iter(&{ let o370 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o370) { o370 } else { V::list(vec![]) } })? {
    let v_t = x369;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l368.push(v_t.clone());
    }
l368 }) } else { V::list(vec![]) };
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(&rt::str(&{ let o371 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o371) { o371 } else { rt::k(K + 0 /*  */).clone() } }), "rstrip", &[], &[])?;
    return Ok(rt::method(&v_said, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?);
}
static SIG__the_bot_just_asked_them: rt::Sig = rt::Sig { name: "_the_bot_just_asked_them", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line with a courtesy word at the end taken off, when what is left is a mood.
///
/// "not great thanks" is a person answering how they are, and the "thanks" is courtesy. Read
/// whole, the line was a thank-you, so the bot said "Alright then — good luck with it." to
/// someone who had just said things were not great. The courtesy word comes off, and only when
/// the words left are a mood the pools already answer: "ok thanks", "thanks for that" and a
/// question with a thank-you on the end keep their own replies.
pub fn _a_thank_you_taken_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_folded = V::Undef;
    let mut v_padded = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_folded = rt::method(&rt::method(&rt::g(n::G_A_THANK_YOU_AT_THE_END), "sub", &[rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])?, "strip", &[rt::k(K + 217 /*  ,.!? */).clone()], &[])?;
    if (!rt::truthy(&v_folded) || rt::eq(&v_folded, &v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_folded)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_padded = rt::add(&rt::add(rt::k(K + 20 /*   */), &v_folded)?, rt::k(K + 20 /*   */))?;
    'l373: for x372 in rt::iter(&rt::g(n::G_FEELINGS))? {
        let w374 = x372;
        let u374 = rt::unpack(&w374, 2)?;
        v_pool = u374[0].clone();
        v_words = u374[1].clone();
        'l376: for x375 in rt::iter(&v_words)? {
            v_word = x375;
            if rt::contains(&v_padded, &rt::add(&rt::add(rt::k(K + 20 /*   */), &v_word)?, rt::k(K + 20 /*   */))?)? {
                if (rt::contains(&rt::g(n::G_GOOD_POOLS), &v_pool)? && !rt::truthy(&self::_the_bot_just_asked_them(&[v_memory.clone()])?)) {
                    return Ok(rt::k(K + 0 /*  */).clone());
                }
                return Ok(v_folded.clone());
            }
        }
    }
    if rt::truthy(&self::_a_plain_good_answer(&[v_folded.clone(), v_memory.clone()])?) {
        return Ok(if rt::truthy(&self::_the_bot_just_asked_them(&[v_memory.clone()])?) { v_folded.clone() } else { rt::k(K + 0 /*  */).clone() });
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_thank_you_taken_off: rt::Sig = rt::Sig { name: "_a_thank_you_taken_off", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line that is only a good word (and maybe a "not bad") is the answer "im fine" gives.
pub fn _a_plain_good_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_soft = V::Undef;
    if rt::contains(&v_clean, rt::k(K + 14 /* ? */))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 218 /* \\bnot (?:too |half |so )?bad\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l377: Vec<V> = Vec::new();
    for x378 in rt::iter(&rt::split(&v_clean)?)? {
    let v_w = x378;
    if !rt::truthy(&rt::method(&v_w, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?) { continue; }
    l377.push(rt::method(&v_w, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?);
    }
l377 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(7))?) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r379 = false;
    'g379: for x380 in rt::iter(&v_words)? {
    let v_word = x380;
    if (rt::contains(&rt::g(n::G_PLAIN_GOOD_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLAIN_GOOD_ASKED), &v_word)?) { r379 = true; break 'g379; }
    }
r379 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r381 = true;
    'g381: for x382 in rt::iter(&v_words)? {
    let v_word = x382;
    if !(rt::contains(&rt::g(n::G_PLAIN_GOOD_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLAIN_GOOD_ASKED), &v_word)? || rt::contains(&rt::g(n::G_PLAIN_GOOD_FILLERS), &v_word)? || rt::contains(&rt::g(n::G_PLAIN_GOOD_TAIL), &v_word)?) { r381 = false; break 'g381; }
    }
r381 } {
        return Ok(V::Bool(false));
    }
    v_soft = V::Bool({ let mut r383 = false;
    'g383: for x384 in rt::iter(&v_words)? {
    let v_word = x384;
    if rt::contains(&rt::g(n::G_PLAIN_GOOD_ASKED), &v_word)? { r383 = true; break 'g383; }
    }
r383 });
    if (rt::truthy(&v_soft) && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PLAIN_GOOD_FRAME))? && !rt::truthy(&self::_the_bot_just_asked_them(&[v_memory.clone()])?)) {
        return Ok(V::Bool({ let mut r385 = true;
        'g385: for x386 in rt::iter(&v_words)? {
        let v_word = x386;
        if !(rt::contains(&rt::g(n::G_PLAIN_GOOD_WORDS), &v_word)? || rt::contains(&rt::g(n::G_PLAIN_GOOD_FILLERS), &v_word)?) { r385 = false; break 'g385; }
        }
r385 }));
    }
    return Ok(V::Bool(true));
}
static SIG__a_plain_good_answer: rt::Sig = rt::Sig { name: "_a_plain_good_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The feeling a line made only of a feeling word and fillers names, or None.
pub fn _bare_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    v_rest = V::list({ let mut l387: Vec<V> = Vec::new();
    for x388 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x388;
    l387.push(rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?);
    }
l387 });
    v_rest = V::list({ let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&v_rest)? {
    let v_word = x390;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_BARE_FILLER), &v_word)?) { continue; }
    l389.push(v_word.clone());
    }
l389 });
    if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(2))? || rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_NOT_WORDS))?) {
        return Ok(V::None);
    }
    'l392: for x391 in rt::iter(&rt::g(n::G_FEELINGS))? {
        let w393 = x391;
        let u393 = rt::unpack(&w393, 2)?;
        v_name = u393[0].clone();
        v_words = u393[1].clone();
        if { let mut r394 = true;
        'g394: for x395 in rt::iter(&v_rest)? {
        let v_word = x395;
        if !rt::contains(&v_words, &v_word)? { r394 = false; break 'g394; }
        }
r394 } {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__bare_feeling: rt::Sig = rt::Sig { name: "_bare_feeling", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a weight came off, whether or not it calls the feeling a mood.
pub fn _says_relief(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_RELIEF_SAID), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&crate::compose::negated(&[v_clean.clone(), rt::k(K + 219 /* relieved */).clone(), V::Int(3)])?))));
}
static SIG__says_relief: rt::Sig = rt::Sig { name: "_says_relief", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the words after a join word up to the feeling name a subject of their own.
pub fn _starts_a_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    return Ok(V::Bool({ let mut r396 = false;
    'g396: for x397 in rt::iter(&v_after)? {
    let v_word = x397;
    if rt::contains(&rt::g(n::G_CLAUSE_SUBJECT), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)? { r396 = true; break 'g396; }
    }
r396 }));
}
static SIG__starts_a_clause: rt::Sig = rt::Sig { name: "_starts_a_clause", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The words in front of a feeling word, back to the start of the clause it stands in.
pub fn _in_its_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l399: for x398 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_before)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x398;
        v_word = rt::index(&v_before, &v_index)?;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 220).clone()], &[])?) {
            return Ok(rt::slice(&v_before, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?);
        }
        if (rt::contains(&rt::g(n::G_CLAUSE_JOIN), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)? && rt::truthy(&self::_starts_a_clause(&[rt::slice(&v_before, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?])?)) {
            return Ok(rt::slice(&v_before, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?);
        }
    }
    return Ok(v_before.clone());
}
static SIG__in_its_clause: rt::Sig = rt::Sig { name: "_in_its_clause", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing the line names before the word is what the word is about.
///
/// "my phone battery is low again": the noun the copula is about is the battery, which is not
/// a way for a person to be, so the word describes it. "my mood is low" and "ive been low all
/// week" leave the noun empty or the person's own, so they are not owned by a thing.
pub fn _owned_by_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    if rt::contains(&rt::g(n::G_CAUSES_THE_FEELING), &rt::lower(&rt::slice(&v_clean, &rt::method(&v_match, "start", &[], &[])?, &rt::method(&v_match, "end", &[], &[])?, &V::None)?)?)? {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LABEL_ON_THE_PERSON), "search", &[v_clean.clone()], &[])?)));
    }
    v_before = self::_in_its_clause(&[rt::split(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?])?;
    v_owner = self::_owner(&[v_before.clone()])?;
    if rt::contains(&rt::g(n::G_PERSON_WORDS), &v_owner)? {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&v_owner) {
        return Ok(V::Bool(!rt::contains(&rt::g(n::G_OWN_STATES), &v_owner)?));
    }
    if !rt::truthy(&v_before) {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::method(&rt::index(&v_before, &V::Int(-1))?, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?;
    v_bare = rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::contains(&rt::g(n::G_FUNCTION_WORDS), &v_word)? || rt::contains(&rt::g(n::G_INTENSIFIERS), &v_word)? || rt::contains(&rt::g(n::G_CONTRACTIONS), &v_bare)? || rt::contains(&rt::g(n::G_HABIT_VERBS), &v_word)? || rt::truthy(&rt::method(&rt::g(n::G_COPULA), "match", &[v_word.clone()], &[])?) || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 221).clone()], &[])?)) || rt::contains(&rt::g(n::G_INTENSIFIER_PAIRS), &rt::lower(&rt::join(rt::k(K + 20 /*   */), { let mut l400: Vec<V> = Vec::new();
    for x401 in rt::iter(&rt::slice(&v_before, &V::Int(-2), &V::None, &V::None)?)? {
    let v_part = x401;
    l400.push(rt::method(&v_part, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?);
    }
l400 })?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_OWN_STATES), &v_word)?));
}
static SIG__owned_by_a_thing: rt::Sig = rt::Sig { name: "_owned_by_a_thing", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a state the speaker is in, not a thing that belongs to them.
pub fn _own_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_BEEN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l402: Vec<V> = Vec::new();
    for x403 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x403;
    l402.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?);
    }
l402 });
    'l405: for x404 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w406 = x404;
        let u406 = rt::unpack(&w406, 2)?;
        v_index = u406[0].clone();
        v_word = u406[1].clone();
        if (rt::contains(rt::k(K + 222), &v_word)? && { let mut r407 = false;
        'g407: for x408 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?)? {
        let v_near = x408;
        if rt::contains(&rt::g(n::G_STATE_NOUNS), &v_near)? { r407 = true; break 'g407; }
        }
r407 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__own_state: rt::Sig = rt::Sig { name: "_own_state", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a feeling word with no "i" in front is still said of the person.
///
/// It has to be leaned on by an intensifier - "so tired", "really down", "a bit low" - and
/// nothing the line names may take it over: "my battery is so low" is about the battery and
/// "low heat" is describing the heat, so both pass the turn on instead of getting sympathy.
pub fn _said_of_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_intensified = V::Undef;
    v_before = rt::split(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
    v_after = rt::split(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_owner = self::_owner(&[v_before.clone()])?;
    v_stated = { let o409 = V::Bool(rt::contains(&rt::g(n::G_STATE_NOUNS), &v_owner)?); if rt::truthy(&o409) { o409 } else { V::Bool((rt::truthy(&v_before) && rt::contains(rt::k(K + 222), &rt::lower(&rt::method(&rt::index(&v_before, &V::Int(-1))?, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)?)) } };
    if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_STATE_NOUNS), &rt::lower(&rt::method(&rt::index(&v_after, &V::Int(0))?, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&v_stated) {
        return Ok({ let o410 = V::Bool(!rt::truthy(&v_after)); if rt::truthy(&o410) { o410 } else { self::_carries_on(&[rt::index(&v_after, &V::Int(0))?])? } });
    }
    v_intensified = { let o411 = V::Bool(rt::truthy(&v_before)); if !rt::truthy(&o411) { o411 } else { V::Bool((rt::contains(&rt::g(n::G_INTENSIFIERS), &rt::index(&v_before, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_INTENSIFIER_PAIRS), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_before, &V::Int(-2), &V::None, &V::None)?], &[])?)?)) } };
    if !rt::truthy(&v_intensified) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_after) && !rt::truthy(&self::_carries_on(&[rt::index(&v_after, &V::Int(0))?])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::is_none(&v_owner) || rt::contains(&rt::g(n::G_OWN_STATES), &v_owner)?)));
}
static SIG__said_of_the_person: rt::Sig = rt::Sig { name: "_said_of_the_person", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether the word after a feeling word leaves it about the person: "nervous speaking".
pub fn _carries_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?;
    if rt::contains(&rt::g(n::G_FUNCTION_WORDS), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o412 = V::Bool(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?); if !rt::truthy(&o412) { o412 } else { rt::method(&v_word, "endswith", &[rt::k(K + 182 /* ing */).clone()], &[])? } });
}
static SIG__carries_on: rt::Sig = rt::Sig { name: "_carries_on", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The thing a verb in `before` is about, when there is one: "my mood is" -> "mood".
pub fn _owner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_word = V::Undef;
    'l414: for x413 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_before)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x413;
        if !rt::truthy(&rt::method(&rt::g(n::G_COPULA), "match", &[rt::method(&rt::index(&v_before, &v_index)?, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?], &[])?) {
            continue 'l414;
        }
        v_subject = V::list({ let mut l415: Vec<V> = Vec::new();
        for x416 in rt::iter(&rt::slice(&v_before, &V::None, &v_index, &V::None)?)? {
        let v_word = x416;
        if !(!rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)? && !rt::contains(&rt::g(n::G_FUNCTION_WORDS), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)? && !rt::contains(&rt::g(n::G_INTENSIFIERS), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)?) { continue; }
        l415.push(rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?);
        }
l415 });
        if !rt::truthy(&v_subject) {
            return Ok(V::None);
        }
        'l418: for x417 in rt::iter(&rt::b(B::reversed, &[v_subject.clone()], &[])?)? {
            v_word = x417;
            if rt::contains(&rt::g(n::G_STATE_NOUNS), &rt::lower(&v_word)?)? {
                return Ok(rt::lower(&v_word)?);
            }
        }
        return Ok(rt::lower(&rt::index(&v_subject, &V::Int(-1))?)?);
    }
    Ok(V::None)
}
static SIG__owner: rt::Sig = rt::Sig { name: "_owner", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// True when a word of strain is said of a thing of theirs, not of an object.
pub fn _hard_about_their_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    'l420: for x419 in rt::iter(&rt::g(n::G_HARD_ON_THE_PERSON))? {
        v_word = x419;
        v_at = rt::method(&v_clean, "find", &[v_word.clone()], &[])?;
        if (rt::gt(&v_at, &V::Int(0))? && rt::truthy(&rt::method(&rt::g(n::G_LIFE_THING_HARD), "search", &[rt::slice(&v_clean, &V::None, &v_at, &V::None)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__hard_about_their_thing: rt::Sig = rt::Sig { name: "_hard_about_their_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a word of strain has another person as its subject, not the person typing.
pub fn _a_person_who_wears_you_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_match = a[2].clone();
    let mut v_before = V::Undef;
    if !rt::contains(&rt::g(n::G_WEARS_OTHER_PEOPLE_OUT), &v_word)? {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_OTHER_PERSON), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__OTHER_SUBJECT), "search", &[v_before.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 223 /* \\b(?:i|im|i'm|we)\\b */).clone(), v_before.clone()], &[])?))));
}
static SIG__a_person_who_wears_you_out: rt::Sig = rt::Sig { name: "_a_person_who_wears_you_out", params: &["clean", "word", "match"], positional: 3, vararg: false, kwarg: false };

/// Whether this feeling word is said about the person, not about something of theirs.
///
/// Two things can make it theirs: the reading's own cue in front of the word is the person ("im
/// shattered", "so tired", "a bit down"), or the line says the state is theirs with their own
/// word for it ("my mood is low", "ive been low all week"). A thing the line names before the
/// word takes it instead - "my phone battery is low again", "ok so low heat then" - unless what
/// follows the word leaves it about the person after all.
pub fn _says_how_the_person_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_match = a[2].clone();
    if rt::truthy(&self::_a_person_who_wears_you_out(&[v_clean.clone(), v_word.clone(), v_match.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_owned_by_a_thing(&[v_clean.clone(), v_match.clone()])?) {
        return Ok(self::_said_of_the_person(&[v_clean.clone(), v_match.clone()])?);
    }
    if (rt::contains(&rt::g(n::G_HARD_ON_THE_PERSON), &v_word)? && rt::truthy(&rt::method(&rt::g(n::G_LIFE_THING_HARD), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o421 = crate::understanding::kinds::cue_about_person(&[v_clean.clone(), v_word.clone()])?; if rt::truthy(&o421) { o421 } else { self::_said_of_the_person(&[v_clean.clone(), v_match.clone()])? } });
}
static SIG__says_how_the_person_is: rt::Sig = rt::Sig { name: "_says_how_the_person_is", params: &["clean", "word", "match"], positional: 3, vararg: false, kwarg: false };

/// Whether the tears in the line are the person's own, not somebody else's.
///
/// "my daughter cried at the film" is hers, and a condolence or a question about the film
/// answers the wrong person. The first "i" has to come before the person named, the way the
/// rest of this module reads whose line it is.
pub fn _my_own_tears(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_moved = V::Undef;
    let mut v_before = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_someone = V::Undef;
    v_moved = rt::method(&rt::g(n::G_MOVED_BY), "search", &[v_clean.clone()], &[])?;
    v_before = if rt::truthy(&v_moved) { rt::slice(&v_clean, &V::None, &rt::method(&v_moved, "start", &[], &[])?, &V::None)? } else { v_clean.clone() };
    v_mine = rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[v_before.clone()], &[])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    v_someone = rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_before.clone()], &[])?;
    return Ok(V::Bool((!rt::truthy(&v_someone) || rt::lt(&rt::method(&v_mine, "start", &[], &[])?, &rt::method(&v_someone, "start", &[], &[])?)?)));
}
static SIG__my_own_tears: rt::Sig = rt::Sig { name: "_my_own_tears", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a low feeling of its own, other than the crying it denies.
pub fn _a_low_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v__name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    'l423: for x422 in rt::iter(&rt::g(n::G_FEELINGS))? {
        let w424 = x422;
        let u424 = rt::unpack(&w424, 2)?;
        v__name = u424[0].clone();
        v_words = u424[1].clone();
        'l426: for x425 in rt::iter(&v_words)? {
            v_word = x425;
            if rt::contains(&rt::g(n::G__WEEP_WORDS), &v_word)? {
                continue 'l426;
            }
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_clean.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_low_word: rt::Sig = rt::Sig { name: "_a_low_word", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is small good news, which is what the module answers first.
pub fn _good_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = rt::method(&v_clean, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&crate::compose::goodnews::asks_for_news(&[v_flat.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r427 = false;
    'g427: for x428 in rt::iter(&rt::g(n::G_GOOD_NEWS))? {
    let v_pattern = x428;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?) { r427 = true; break 'g427; }
    }
r427 }));
}
static SIG__good_news: rt::Sig = rt::Sig { name: "_good_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says they want to cry, and nothing about it points somewhere else.
pub fn _weeping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_WANT_TO_WEEP), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTING_IT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIR_TEARS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WEEPING_WITH_JOY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHY_THE_TEARS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_LOW), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_good_news(&[v_clean.clone()])?)));
}
static SIG__weeping: rt::Sig = rt::Sig { name: "_weeping", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for the person's own tears said as a plain verb ("i cry every morning"), or None.
///
/// The same guards `_weeping` uses, because it is the same sentence with the wanting taken out:
/// a why in the line belongs to the answer that explains the tears ("i keep crying and i dont
/// know why" is the pressure-valve entry's line), somebody else's tears are not the speaker's,
/// the tears of joy are not a low, and a line that also names a low of its own is that low.
/// On top of those, nobody may sit between the person and the verb: "should we let her cry it
/// out" is a question about a baby's sleep training, and a condolence about it answers the
/// wrong person.
pub fn _tears_said_as_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_MY_TEARS), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_IN_THEIR_OWN_TEARS), "search", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WANT_TO_WEEP), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTING_IT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_STOP_IT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIR_TEARS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WEEPING_WITH_JOY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHY_THE_TEARS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_LOW), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_good_news(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::_going_on(&[v_clean.clone()])?) { rt::k(K + 224 /* sad */).clone() } else { rt::k(K + 225 /* tears */).clone() });
}
static SIG__tears_said_as_a_verb: rt::Sig = rt::Sig { name: "_tears_said_as_a_verb", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says, in plain words, that the person is not doing well.
pub fn _not_coping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o429 = v_clean.clone(); if rt::truthy(&o429) { o429 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_GUILT_ABOUT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_NOT_COPING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_COPING_SHAPES), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_COPING_ANYWHERE), "search", &[v_text.clone()], &[])?) || rt::truthy(&self::_speaker_going_mad(&[v_text.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_I_GET_THROUGH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_STRUGGLING_ABOUT_A_THING), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_coping: rt::Sig = rt::Sig { name: "_not_coping", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the speaker themselves is going mad, in the idiom's own words.
pub fn _speaker_going_mad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    'l431: for x430 in rt::iter(&rt::method(&rt::g(n::G_GOING_MAD), "finditer", &[v_text.clone()], &[])?)? {
        v_at = x430;
        v_before = rt::slice(&v_text, &V::None, &rt::method(&v_at, "start", &[], &[])?, &V::None)?;
        v_after = rt::b(B::re_search, &[rt::k(K + 226 /* \\b(?:at|about)\\s+(.*)$ */).clone(), rt::slice(&v_text, &rt::method(&v_at, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if (rt::truthy(&v_after) && !rt::truthy(&rt::method(&rt::g(n::G_IDIOM_PLACE), "match", &[rt::method(&v_after, "group", &[V::Int(1)], &[])?], &[])?)) {
            continue 'l431;
        }
        if (rt::truthy(&v_after) && !rt::truthy(&rt::method(&rt::g(n::G_FEAR_BEFORE), "search", &[v_before.clone()], &[])?)) {
            continue 'l431;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON_BEFORE), "search", &[v_before.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__speaker_going_mad: rt::Sig = rt::Sig { name: "_speaker_going_mad", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a bad day said with a plain adjective, not a disclosure.
pub fn _bad_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o432 = v_clean.clone(); if rt::truthy(&o432) { o432 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHY), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GUILT_ABOUT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NIGHT_NOT_SLEPT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_NOT_COPING_FEEL), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_STRUGGLING_ABOUT_A_THING), "search", &[v_text.clone()], &[])?)));
}
static SIG__bad_day: rt::Sig = rt::Sig { name: "_bad_day", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the speaker's own mind will not settle.
pub fn _scattered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    v_match = rt::method(&rt::g(n::G_SCATTERED_MIND), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&rt::split(&rt::index(&rt::b(B::re_split, &[rt::k(K + 74 /* [.!?,;:] */).clone(), rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?)?, &V::Int(-3), &V::None, &V::None)?;
    return Ok(V::Bool(!{ let mut r433 = false;
    'g433: for x434 in rt::iter(&v_before)? {
    let v_word = x434;
    if rt::contains(&rt::g(n::G_NOT_WORDS), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?)? { r433 = true; break 'g433; }
    }
r433 }));
}
static SIG__scattered: rt::Sig = rt::Sig { name: "_scattered", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line only takes in what was said, or only asks for more of it.
pub fn _a_bare_acknowledgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o435 = v_clean.clone(); if rt::truthy(&o435) { o435 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    'l436: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 227), &rt::index(&v_words, &V::Int(0))?)?) { break 'l436; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool(rt::contains(&rt::bit_or(&rt::g(n::G_BARE_ACKS), &rt::g(n::G_BARE_CARRY_ON))?, &rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?)?));
}
static SIG__a_bare_acknowledgement: rt::Sig = rt::Sig { name: "_a_bare_acknowledgement", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line the hard news was in, or "" when the last reply was not about something hard.
///
/// The line is what seeds the pool, the way main's own `_the_nod` seeds it: with one seed for
/// every thread the four lines collapse to whichever one an empty seed lands on, which is the
/// stock line by another route - "i lost my job" and "my mum has cancer" got the same sentence.
///
/// Three readings, because hard replies come from three places: this module's feeling pools note
/// the turn they answered (see _the_weight_said); a piece of bad news is read from the sentence
/// the bot said back, since that pool is not a feeling and leaves no note; and a death or an
/// emergency is answered by another module entirely, so the module that took the last turn says
/// it - "my dad died last week" goes to bot/modules/grief.py, which this one never sees.
pub fn _the_heavy_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_note = V::Undef;
    let mut v_line = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_note = rt::get(&v_memory, rt::k(K + 154 /* heavy_reply */))?;
    if (rt::isa(&v_note, &[B::dict]) && rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        v_line = rt::get(&v_note, rt::k(K + 228 /* line */))?;
        if (rt::isa(&v_line, &[B::str]) && rt::truthy(&rt::strip(&v_line)?)) {
            return Ok(v_line.clone());
        }
        v_theirs = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 7 /* user */))? } else { rt::k(K + 0 /*  */).clone() };
        return Ok(rt::str(&{ let o437 = v_theirs.clone(); if rt::truthy(&o437) { o437 } else { rt::k(K + 0 /*  */).clone() } }));
    }
    v_last = V::dict(rt::Dict::default());
    'l440: for x439 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x439;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l440;
        }
        v_last = v_turn.clone();
        if !rt::truthy(&self::_a_bare_acknowledgement(&[rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o441 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o441) { o441 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?])?) {
            break 'l440;
        }
    }
    v_theirs = rt::get(&v_last, rt::k(K + 7 /* user */))?;
    v_seed = rt::str(&{ let o442 = v_theirs.clone(); if rt::truthy(&o442) { o442 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::contains(&rt::g(n::G_HEAVY_MODULES), &rt::get(&v_last, rt::k(K + 6 /* module */))?)? {
        return Ok(v_seed.clone());
    }
    v_said = rt::get(&v_last, rt::k(K + 5 /* bot */))?;
    if (rt::isa(&v_said, &[B::str]) && (rt::contains(&rt::g(n::G_SORRY_LINES), &rt::strip(&v_said)?)? || rt::truthy(&rt::method(&rt::g(n::G_SORRY_MET), "search", &[v_said.clone()], &[])?))) {
        return Ok(v_seed.clone());
    }
    if (rt::truthy(&rt::strip(&v_seed)?) && (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_theirs.clone(), V::None, V::Bool(false)])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_theirs.clone()])?))) {
        return Ok(v_seed.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_heavy_line: rt::Sig = rt::Sig { name: "_the_heavy_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the person says, in their own words, that they have lost touch with people.
pub fn _apart_from_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o443 = v_clean.clone(); if rt::truthy(&o443) { o443 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_APART_FROM_PEOPLE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_APART_SOMEONE_ELSE), "search", &[v_text.clone()], &[])?)));
}
static SIG__apart_from_people: rt::Sig = rt::Sig { name: "_apart_from_people", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The step asked for straight after a lonely reply, if that is what this line is.
pub fn _after_lonely(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_note = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_note = rt::get(&v_memory, rt::k(K + 154 /* heavy_reply */))?;
    if (!rt::isa(&v_note, &[B::dict]) || !rt::contains(rt::k(K + 229), &rt::get(&v_note, rt::k(K + 55 /* feeling */))?)?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o444 = v_clean.clone(); if rt::truthy(&o444) { o444 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(7))?) {
        return Ok(V::None);
    }
    if { let mut r445 = false;
    'g445: for x446 in rt::iter(&v_words)? {
    let v_word = x446;
    if !rt::contains(&rt::g(n::G_LONELY_STEP_WORDS), &v_word)? { r445 = true; break 'g445; }
    }
r445 } {
        return Ok(V::None);
    }
    if (!rt::meets(&rt::const_set(rt::k(K + 230), false), &rt::b(B::set, &[v_words.clone()], &[])?)? || !rt::contains(&v_words, rt::k(K + 231 /* do */))?) {
        return Ok(V::None);
    }
    return Ok(self::_reply(&[rt::k(K + 232 /* lonely_step */).clone(), v_memory.clone(), V::None, rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?])?);
}
static SIG__after_lonely: rt::Sig = rt::Sig { name: "_after_lonely", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which "i dont know" the person needs: the one after a question, the one in a heavy chat, ...
///
/// "i dont know" is never about itself - it answers what the bot said a turn before, so the pool
/// is chosen by that. Two chats on main show why: after the bot asked "What's taking most of it?"
/// (following "i feel really flat" / "work is just busy") the line got "No rush. If you tell me
/// the options, I'll help you pick", which offers to choose between options nobody mentioned, and
/// the same sentence came back in a chat about what to cook, where it is nearly right and still
/// cold. A fog in a heavy chat is not a request for a shortlist.
pub fn _idk_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_note = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 233 /* idk */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 233 /* idk */).clone());
    }
    v_note = rt::get(&v_memory, rt::k(K + 154 /* heavy_reply */))?;
    if (rt::isa(&v_note, &[B::dict]) && rt::contains(&rt::g(n::G_HEAVY_FEELINGS), &rt::get(&v_note, rt::k(K + 55 /* feeling */))?)? && rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        return Ok(rt::k(K + 234 /* idk_heavy */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::str(&{ let o447 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o447) { o447 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(rt::k(K + 233 /* idk */).clone());
    }
    if rt::truthy(&self::_offered_a_choice(&[v_said.clone()])?) {
        return Ok(rt::k(K + 235 /* idk_choice */).clone());
    }
    if rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) {
        return Ok(rt::k(K + 236 /* idk_asked */).clone());
    }
    return Ok(rt::k(K + 233 /* idk */).clone());
}
static SIG__idk_kind: rt::Sig = rt::Sig { name: "_idk_kind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's own last line put two or more things in front of the person.
///
/// A comma and an "or" in the same clause is a shortlist ("Quick: tuna pasta in 15, macaroni
/// cheese in 25, or a sausage traybake"). Nothing else here reads as one: a line that merely says
/// the word is not a menu, and the choice pool would be as wrong as the plain one was.
pub fn _offered_a_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_clause = V::Undef;
    'l450: for x448 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 237 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o449 = v_said.clone(); if rt::truthy(&o449) { o449 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_clause = x448;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 238 /* ,\\s*[^,.;:]{2,60},\\s*or\\s+[^,.;:]{2,60}\\s*\\.?\\s*$ */).clone(), v_clause.clone(), V::Int(2)], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__offered_a_choice: rt::Sig = rt::Sig { name: "_offered_a_choice", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line before this one said how the person feels, in a bad way.
///
/// A follow-up has to be read against what it is following. The reading of the previous line is
/// asked for again here rather than kept, the way bot/memory/ack.py does: memory["understood"]
/// is this turn's reading, and modules answer in any order.
pub fn _a_low_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_note = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_note = rt::get(&v_memory, rt::k(K + 154 /* heavy_reply */))?;
    if (rt::isa(&v_note, &[B::dict]) && rt::contains(&rt::g(n::G_HEAVY_FEELINGS), &rt::get(&v_note, rt::k(K + 55 /* feeling */))?)? && rt::eq(&rt::get(&v_note, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        return Ok(V::Bool(true));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 7 /* user */))? } else { V::None };
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::Bool(false));
    }
    let r451: Result<(), rt::Exc> = 't451: {
        v_read = rt::tr!('t451, crate::understanding::understand(&[v_said.clone(), V::None]));
        Ok(())
    };
    if let Err(e451) = r451 {
        {
            return Ok(V::Bool(false));
        }
    }
    if (!rt::eq_str(&rt::get(&v_read, rt::k(K + 97 /* intent */))?, "feeling") || rt::gt(&{ let o452 = rt::get(&v_read, rt::k(K + 239 /* polarity */))?; if rt::truthy(&o452) { o452 } else { V::Int(0) } }, &V::Int(0))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(rt::k(K + 240), &rt::get(&v_read, rt::k(K + 151 /* emotion */))?)?));
}
static SIG__a_low_just_before: rt::Sig = rt::Sig { name: "_a_low_just_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the last reply already said nothing was helping, and this names the small things.
///
/// Read from the bot's own line in the history rather than a note this module leaves: the pool's
/// lines are only ever said for this, and the arbiter keeps the copy of the memory of the module
/// whose reply the person got, so a note is not always this module's to keep.
pub fn _nothing_helped_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o453 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o453) { o453 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])? } else { rt::k(K + 0 /*  */).clone() };
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::index(&rt::g(n::G_REPLIES), rt::k(K + 241 /* nothing_helps */))?, &v_said)? && rt::truthy(&rt::method(&rt::g(n::G_NOTHING_CONTINUED), "search", &[v_clean.clone()], &[])?))));
}
static SIG__nothing_helped_just_before: rt::Sig = rt::Sig { name: "_nothing_helped_just_before", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// The answer to "nothing helps" straight after a low the person has just described.
pub fn _nothing_helps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_NOTHING_HELPING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !((rt::truthy(&self::_a_low_just_before(&[v_memory.clone()])?) && rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(8))?) || rt::truthy(&self::_nothing_helped_just_before(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(self::_reply(&[rt::k(K + 241 /* nothing_helps */).clone(), v_memory.clone(), V::None, v_clean.clone()])?);
}
static SIG__nothing_helps: rt::Sig = rt::Sig { name: "_nothing_helps", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line with the words that were wrong put right, for the matchers that read English.
///
/// The reading records each repair in `plain` - "bout" is "about", "tird" is "tired", "worrid"
/// is "worried" - and a matcher that decides by a word has to see it, or the same line typed at
/// speed and typed carefully take two different branches. Only the spelling changes: no word is
/// added, moved or taken away, so a pattern that needs a little word in front of a name ("worried
/// about my mum") finds it here and misses it in the words as typed.
pub fn _as_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_plain = V::Undef;
    if rt::isa(&v_understood, &[B::dict]) {
        v_plain = rt::get(&v_understood, rt::k(K + 86 /* plain */))?;
        if rt::truthy(&v_plain) {
            return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_plain))?)?], &[])?);
        }
    }
    return Ok(v_clean.clone());
}
static SIG__as_said: rt::Sig = rt::Sig { name: "_as_said", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line with a modal in front of a stated feeling taken off, or the line unchanged.
///
/// The test for "is this a feeling" is the feeling reader itself, asked about the state on its
/// own ("im depressed", "im low"): a word it answers is a feeling, one it passes on ("im late",
/// "im fine") keeps the reading it had.
pub fn _without_the_might(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_put = V::Undef;
    let mut v_with_states = V::Undef;
    v_put = { static SIG: rt::Sig = rt::Sig { name: "put", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_state = V::Undef;
    v_state = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 242 /* state */).clone()], &[])?)?;
    if !rt::truthy(&self::_feeling(&[rt::add(rt::k(K + 243 /* im  */), &v_state)?, V::None, V::None, V::Bool(false)])?) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::add(rt::k(K + 243 /* im  */), &v_state)?);
}) };
    v_with_states = rt::method(&rt::g(n::G_MIGHT_BE), "search", &[v_clean.clone()], &[])?;
    return Ok(if rt::truthy(&v_with_states) { rt::method(&rt::g(n::G_MIGHT_BE), "sub", &[v_put.clone(), v_clean.clone()], &[("count", V::Int(1))])? } else { v_clean.clone() });
}
static SIG__without_the_might: rt::Sig = rt::Sig { name: "_without_the_might", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The feeling the line names, if it is about how the person feels.
///
/// `kept` says the line is shaped "i keep <feeling>" (KEEPS_HOW_THEY_ARE), which is a cue the
/// mood is the speaker's in its own right: "i keep crying", "i keep getting upset".
pub fn _feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_bare = a[2].clone();
    let mut v_kept = a[3].clone();
    let mut v_rest = V::Undef;
    let mut v_tears = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_read = V::Undef;
    let mut v_denied = V::Undef;
    let mut v_denied_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    v_clean = self::_as_said(&[v_clean.clone(), v_understood.clone()])?;
    v_clean = self::_without_the_feeling_avoided(&[v_clean.clone(), v_understood.clone()])?;
    if rt::truthy(&crate::compose::harm::reads_as_hurting_someone(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 244 /* a_load_carried */))?)) {
        return Ok(rt::k(K + 245 /* carrying */).clone());
    }
    if rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_A_FIGURE), "search", &[self::_as_said(&[v_clean.clone(), v_understood.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_clean = rt::method(&rt::g(n::G_STATE_WHEN), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?;
    if (rt::isa(&v_understood, &[B::dict]) && !rt::contains(rt::k(K + 246), &rt::get(&v_understood, rt::k(K + 247 /* state_owner */))?)? && !rt::truthy(&rt::method(&rt::g(n::G_FEELING_SELF), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::is_none(&v_bare) {
        v_bare = self::_bare_feeling(&[v_clean.clone()])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LOW_THING), "search", &[v_clean.clone()], &[])?) {
        v_clean = rt::method(&rt::g(n::G_LOW_THING), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?;
    }
    if ((rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 248 /* shortage */))?)) || rt::truthy(&crate::understanding::kinds::shortage_of(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_clean = self::_without_skills(&[v_clean.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_FLAT_IDIOM), "search", &[v_clean.clone()], &[])?) {
        v_clean = rt::method(&rt::g(n::G_FLAT_IDIOM), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ANNOUNCED_ONE), "search", &[v_clean.clone()], &[])?) {
        v_rest = rt::method(&rt::g(n::G_ANNOUNCED_ONE), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_NEWS_AFTER), "search", &[v_rest.clone()], &[])?) {
            v_clean = v_rest.clone();
            v_bare = self::_bare_feeling(&[v_clean.clone()])?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MOOD_FOR), "search", &[v_clean.clone()], &[])?) {
        v_clean = rt::method(&rt::g(n::G_MOOD_FOR), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?;
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_MOVED_BY), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_MY_TEARS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_MOVED_BY_PART), "search", &[v_clean.clone()], &[])?))) && !rt::truthy(&self::_a_low_word(&[v_clean.clone()])?)) {
        if (rt::truthy(&self::_my_own_tears(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTING_IT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_bad_day(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_ROUGH_DAY), "search", &[v_clean.clone()], &[])?)) {
            return Ok(rt::k(K + 249 /* moved */).clone());
        }
        return Ok(V::None);
    }
    v_tears = self::_tears_said_as_a_verb(&[v_clean.clone()])?;
    if rt::truthy(&v_tears) {
        return Ok(v_tears.clone());
    }
    if rt::truthy(&self::_weeping(&[v_clean.clone()])?) {
        return Ok(if rt::truthy(&self::_going_on(&[v_clean.clone()])?) { rt::k(K + 224 /* sad */).clone() } else { rt::k(K + 225 /* tears */).clone() });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTING_IT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_a_low_word(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_asked = rt::method(&rt::g(n::G_ASKED_ABOUT_THE_BOT), "search", &[v_clean.clone()], &[])?;
    v_mine = rt::method(&rt::g(n::G_FEELING_SELF), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_asked) && (rt::is_none(&v_mine) || rt::lt(&rt::method(&v_asked, "start", &[], &[])?, &rt::method(&v_mine, "start", &[], &[])?)?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SELF_INSULT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_FEELING_SELF), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 224 /* sad */).clone());
    }
    if rt::truthy(&self::_not_coping(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 250 /* not_coping */).clone());
    }
    if rt::truthy(&self::_bad_day(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 251 /* bad_day */).clone());
    }
    if rt::truthy(&self::_apart_from_people(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 252 /* lonely_apart */).clone());
    }
    if rt::truthy(&self::_a_stretch_that_drags(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 253 /* long_stretch */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ROUGH_DAY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_A_DAY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 254 /* rough_day */).clone());
    }
    if rt::truthy(&self::_scattered(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 255 /* scattered */).clone());
    }
    if (rt::truthy(&v_bare) && !rt::truthy(&rt::method(&rt::g(n::G_PANIC_NOW), "search", &[v_clean.clone()], &[])?)) {
        return Ok(v_bare.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_MYSELF), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 224 /* sad */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PANIC_NOW), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PANIC_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&crate::compose::negated(&[v_clean.clone(), rt::k(K + 256 /* panic */).clone(), V::Int(3)])?)) {
        return Ok(rt::k(K + 256 /* panic */).clone());
    }
    v_read = V::None;
    if (rt::isa(&v_understood, &[B::dict]) && (rt::truthy(&rt::method(&rt::g(n::G_SELF_CUE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LOST_THE_THREAD), "search", &[v_clean.clone()], &[])?) || rt::eq_str(&rt::get(&v_understood, rt::k(K + 247 /* state_owner */))?, "self"))) {
        v_read = rt::get(&rt::g(n::G_EMOTION_FEELING), &rt::get(&v_understood, rt::k(K + 151 /* emotion */))?)?;
        if (rt::truthy(&v_read) && (rt::truthy(&rt::method(&rt::g(n::G_A_FACULTY_GETTING_WORSE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_MEMORY_OFF), "search", &[v_clean.clone()], &[])?)) && rt::truthy(&self::_answers_knows(&[v_clean.clone(), { let mut d454 = rt::Dict::default();
rt::dict_put(&mut d454, rt::k(K + 4 /* turns */).clone(), V::list(vec![]))?;
V::dict(d454) }])?)) {
            v_read = V::None;
        }
        if (rt::eq_str(&v_read, "confused") && rt::truthy(&self::_confusion_names_a_thing(&[v_understood.clone()])?)) {
            v_read = V::None;
        }
        if (rt::truthy(&v_read) && !rt::contains(rt::k(K + 246), &rt::get(&v_understood, rt::k(K + 247 /* state_owner */))?)?) {
            v_read = V::None;
        }
        if (rt::truthy(&v_read) && rt::truthy(&crate::compose::nearly(&[v_clean.clone(), v_read.clone(), V::Int(2)])?)) {
            v_read = V::None;
        }
        if (rt::eq_str(&v_read, "anxious") && rt::truthy(&rt::method(&rt::g(n::G_THING_OF), "search", &[v_clean.clone()], &[])?)) {
            v_read = self::_worry_kind(&[v_clean.clone()])?;
        }
        if (rt::eq_str(&v_read, "happy") && rt::truthy(&self::_says_relief(&[v_clean.clone()])?)) {
            v_read = rt::k(K + 219 /* relieved */).clone();
        } else {
            if (rt::eq_str(&v_read, "happy") && rt::truthy(&rt::method(&rt::g(n::G_RELIEF_SAID), "search", &[v_clean.clone()], &[])?) && rt::truthy(&crate::compose::negated(&[v_clean.clone(), rt::k(K + 219 /* relieved */).clone(), V::Int(3)])?)) {
                v_read = rt::k(K + 224 /* sad */).clone();
            }
        }
        if (rt::eq_str(&v_read, "annoyed") && rt::truthy(&rt::method(&rt::g(n::G_MAD_ABOUT_THE_DAY), "search", &[v_clean.clone()], &[])?)) {
            v_read = rt::k(K + 131 /* busy */).clone();
        }
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_FEELING_SELF), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEELING_LEAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_read) || rt::truthy(&self::_own_state(&[v_clean.clone()])?) || rt::truthy(&v_kept) || rt::truthy(&self::_hard_about_their_thing(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_REGRET_DEED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !{ let mut r455 = false;
    'g455: for x456 in rt::iter(&rt::g(n::G_GUILT_WORDS))? {
    let v_word = x456;
    if rt::truthy(&self::_negated(&[v_clean.clone(), v_word.clone()])?) { r455 = true; break 'g455; }
    }
r455 } {
        if (rt::truthy(&rt::method(&rt::g(n::G_GUILT_DEED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SICK_DEED), "search", &[v_clean.clone()], &[])?)) {
            return Ok(rt::k(K + 260 /* guilty */).clone());
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REGRET_DEED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_negated(&[v_clean.clone(), rt::k(K + 261 /* regret */).clone()])?)) {
        return Ok(rt::k(K + 260 /* guilty */).clone());
    }
    v_denied = V::Bool(false);
    v_denied_names = rt::b(B::set, &[], &[])?;
    'l458: for x457 in rt::iter(&rt::g(n::G_FEELINGS))? {
        let w459 = x457;
        let u459 = rt::unpack(&w459, 2)?;
        v_name = u459[0].clone();
        v_words = u459[1].clone();
        'l461: for x460 in rt::iter(&v_words)? {
            v_word = x460;
            v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_clean.clone()], &[])?;
            if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_in_front(&[v_clean.clone(), v_word.clone()])?) && rt::truthy(&self::_says_how_the_person_is(&[v_clean.clone(), v_word.clone(), v_match.clone()])?)) {
                if rt::contains(&rt::g(n::G_NOT_WORDS), &rt::index(&rt::split(&v_word)?, &V::Int(0))?)? {
                    return Ok(v_name.clone());
                }
                if rt::truthy(&self::_negated(&[v_clean.clone(), v_word.clone()])?) {
                    if rt::eq_str(&v_name, "happy") {
                        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_NOT_HAPPY_ABOUT), "search", &[v_clean.clone()], &[])?) { rt::k(K + 259 /* annoyed */).clone() } else { rt::k(K + 224 /* sad */).clone() });
                    }
                    v_denied = V::Bool(true);
                    let _ = rt::method(&v_denied_names, "add", &[v_name.clone()], &[])?;
                    continue 'l461;
                }
                if (rt::contains(&rt::g(n::G_ABILITY_WORDS), &v_word)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 262 /* \\s+(?:at|with)\\b */))?, v_clean.clone()], &[])?)) {
                    continue 'l461;
                }
                if (rt::eq_str(&v_name, "anxious") && rt::truthy(&rt::method(&rt::g(n::G_WORRY_FEELING), "search", &[v_clean.clone()], &[])?)) {
                    v_kind = self::_worry_kind(&[v_clean.clone()])?;
                    if rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[v_clean.clone()])?) {
                        continue 'l461;
                    }
                    if (rt::eq_str(&v_kind, "anxious") && rt::truthy(&self::_own_state(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_WORRY_EVENT), "search", &[v_clean.clone()], &[])?)) {
                        v_kind = rt::k(K + 56 /* worry */).clone();
                    }
                    return Ok(v_kind.clone());
                }
                if (rt::contains(rt::k(K + 263), &v_name)? && rt::truthy(&rt::method(&rt::g(n::G_WORRY_PERSON), "search", &[v_clean.clone()], &[])?)) {
                    return Ok(rt::k(K + 216 /* worry_person */).clone());
                }
                if (rt::eq_str(&v_name, "annoyed") && rt::eq_str(&v_word, "mad") && rt::truthy(&rt::method(&rt::g(n::G_MAD_ABOUT_THE_DAY), "search", &[v_clean.clone()], &[])?)) {
                    continue 'l461;
                }
                if (rt::contains(rt::k(K + 265), &v_word)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 266 /* \\s+(of|with)\\b */))?, v_clean.clone()], &[])?)) {
                    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 267))?, v_clean.clone()], &[])?) {
                        return Ok(rt::k(K + 224 /* sad */).clone());
                    }
                    return Ok(if !rt::eq_str(&v_word, "bored") { rt::k(K + 259 /* annoyed */).clone() } else { rt::k(K + 268 /* bored */).clone() });
                }
                if (rt::eq_str(&v_name, "tired") && (rt::truthy(&rt::method(&rt::g(n::G_TIRED_PERSISTENT), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_TIRED_DESPITE_SLEEP), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SLEEP_WORD), "search", &[v_clean.clone()], &[])?)))) {
                    return Ok(V::None);
                }
                if (rt::eq_str(&v_word, "spent") && rt::truthy(&rt::method(&rt::g(n::G_SPENT_MONEY), "search", &[v_clean.clone()], &[])?)) {
                    continue 'l461;
                }
                if (rt::eq_str(&v_name, "happy") && rt::truthy(&crate::compose::negated(&[v_clean.clone(), v_word.clone(), V::Int(3)])?)) {
                    return Ok(rt::k(K + 224 /* sad */).clone());
                }
                if (rt::truthy(&crate::compose::negated(&[v_clean.clone(), v_word.clone(), V::Int(3)])?) && !rt::truthy(&self::_denies_an_earlier_word(&[v_clean.clone(), v_word.clone()])?)) {
                    v_denied = V::Bool(true);
                    let _ = rt::method(&v_denied_names, "add", &[v_name.clone()], &[])?;
                    continue 'l461;
                }
                if rt::truthy(&crate::compose::nearly(&[v_clean.clone(), v_word.clone(), V::Int(2)])?) {
                    continue 'l461;
                }
                if (rt::eq_str(&v_name, "happy") && rt::truthy(&rt::method(&rt::g(n::G_NOT_LANDED), "search", &[v_clean.clone()], &[])?)) {
                    return Ok(rt::k(K + 224 /* sad */).clone());
                }
                if (rt::eq_str(&v_name, "happy") && rt::truthy(&crate::memory::ack::has_news(&[v_clean.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_LEFT_BEHIND), "search", &[v_clean.clone()], &[])?)) {
                    return Ok(V::None);
                }
                return Ok(v_name.clone());
            }
        }
    }
    if (rt::truthy(&v_denied) && !(rt::truthy(&v_read) && !rt::contains(&v_denied_names, &v_read)?)) {
        return Ok(rt::k(K + 271 /* not_feeling */).clone());
    }
    return Ok(v_read.clone());
}
static SIG__feeling: rt::Sig = rt::Sig { name: "_feeling", params: &["clean", "understood", "bare", "kept"], positional: 4, vararg: false, kwarg: false };

/// True when the line is the question form of a nod: "was it nice", "did it go ok".
pub fn _asked_how_it_went(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_ASKED_HOW_IT_WENT), "match", &[rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o462 = v_line.clone(); if rt::truthy(&o462) { o462 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG__asked_how_it_went: rt::Sig = rt::Sig { name: "_asked_how_it_went", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Which pool answers a judgement asked with nothing said yet, or "" for anything else.
pub fn _a_judgement_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_words = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_JUDGEMENT_ASKED), "match", &[rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o463 = v_line.clone(); if rt::truthy(&o463) { o463 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 272 /*  .,!? */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 273 /* word */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 274 /*  enough */).clone()], &[])?) {
        v_word = rt::k(K + 275 /* enough */).clone();
    }
    if rt::contains(&rt::g(n::G_A_SUBJECT_ALREADY_ASKED), &v_word)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_flat = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o464 = v_line.clone(); if rt::truthy(&o464) { o464 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::eq_str(&v_word, "good") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 276 /* \\bany good\\b */).clone(), v_flat.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 277 /* \\btoo (?:much|little)\\b */).clone(), v_flat.clone()], &[])?) {
        return Ok(rt::k(K + 278 /* too_much_no_subject */).clone());
    }
    if (rt::eq_str(&v_word, "suit") || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 280).clone(), v_flat.clone()], &[])?)) {
        return Ok(rt::k(K + 281 /* for_you_no_subject */).clone());
    }
    'l466: for x465 in rt::iter(&rt::g(n::G_JUDGEMENT_POOLS))? {
        let w467 = x465;
        let u467 = rt::unpack(&w467, 2)?;
        v_pool = u467[0].clone();
        v_words = u467[1].clone();
        if rt::contains(&v_words, &v_word)? {
            return Ok(v_pool.clone());
        }
    }
    return Ok(rt::k(K + 282 /* judge_no_subject */).clone());
}
static SIG__a_judgement_asked: rt::Sig = rt::Sig { name: "_a_judgement_asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A line that only acknowledges what was just said: it carries no subject of its own.
pub fn _is_a_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&rt::method(&rt::lower(&rt::str(&v_line))?, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 20 /*   */).clone()], &[])?;
    v_words = rt::split(&v_said)?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_NOD), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words)?), &V::Int(3))? && rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(crate::compose::fallback::n::G_ACKS))?)));
}
static SIG__is_a_nod: rt::Sig = rt::Sig { name: "_is_a_nod", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Which nod a bare acknowledgement gets, and what to seed it on: (kind, seed).
///
/// The seed is the line the news was in, so a cancer thread and a redundancy thread do not get
/// the same sentence twice: with one seed for every thread the four lines collapse to whichever
/// one a thread-shaped seed lands on, which is the stock line by another route.
pub fn _the_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_index = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 283).clone());
    }
    v_recent = V::list({ let mut l468: Vec<V> = Vec::new();
    for x469 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_t = x469;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l468.push(v_t.clone());
    }
l468 });
    'l471: for x470 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_recent)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x470;
        v_turn = rt::index(&v_recent, &v_index)?;
        if (rt::lt(&v_index, &rt::sub(&V::int(rt::len(&v_recent)?), &V::Int(1))?)? && !rt::truthy(&self::_is_a_nod(&[rt::str(&{ let o472 = rt::get(&rt::index(&v_recent, &rt::add(&v_index, &V::Int(1))?)?, rt::k(K + 7 /* user */))?; if rt::truthy(&o472) { o472 } else { rt::k(K + 0 /*  */).clone() } })])?)) {
            break 'l471;
        }
        if rt::contains(&rt::g(n::G_NEWS_MODULES), &rt::str(&{ let o473 = rt::get(&v_turn, rt::k(K + 6 /* module */))?; if rt::truthy(&o473) { o473 } else { rt::k(K + 0 /*  */).clone() } }))? {
            return Ok(V::tuple(vec![rt::k(K + 284 /* nod_after_news */).clone(), rt::str(&{ let o474 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o474) { o474 } else { rt::k(K + 0 /*  */).clone() } })]));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NEWS_MET), "search", &[rt::str(&{ let o475 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o475) { o475 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
            return Ok(V::tuple(vec![rt::k(K + 284 /* nod_after_news */).clone(), rt::str(&{ let o476 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o476) { o476 } else { rt::k(K + 0 /*  */).clone() } })]));
        }
        if rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[rt::str(&{ let o477 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o477) { o477 } else { rt::k(K + 0 /*  */).clone() } })])?) {
            return Ok(V::tuple(vec![rt::k(K + 284 /* nod_after_news */).clone(), rt::str(&{ let o478 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o478) { o478 } else { rt::k(K + 0 /*  */).clone() } })]));
        }
    }
    return Ok(rt::k(K + 283).clone());
}
static SIG__the_nod: rt::Sig = rt::Sig { name: "_the_nod", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to "will anyone take me on" in a thread about work, or None.
///
/// Only in that thread: the same words after a chat about a hobby are a different question, and
/// the reading below the lot is left to answer them. A work thread is one of the last three
/// turns naming work with something heavy in it, or an age said in it (the age worry and the
/// doubt are the same worry, and the person says them one after the other).
pub fn _a_doubt_about_being_taken_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_pool = V::Undef;
    v_said = rt::str(&{ let o479 = v_clean.clone(); if rt::truthy(&o479) { o479 } else { rt::k(K + 0 /*  */).clone() } });
    v_found = { let o480 = rt::method(&rt::g(n::G_A_DOUBT_ABOUT_WORK), "search", &[v_said.clone()], &[])?; if rt::truthy(&o480) { o480 } else { rt::method(&rt::g(n::G_A_TOO_OLD), "search", &[v_said.clone()], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_in_a_work_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G_A_TOO_OLD), "search", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?) { rt::g(n::G_TOO_OLD_REPLIES) } else { rt::g(n::G_TAKEN_ON_REPLIES) };
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG__a_doubt_about_being_taken_on: rt::Sig = rt::Sig { name: "_a_doubt_about_being_taken_on", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the last three turns are about work that has gone wrong.
///
/// "i lost my job last week" / "they gave me a month" / "will anyone take me on" is one thread,
/// and a job word three turns back without anything heavy in it ("i work in a warehouse") is a
/// thread about the job they still have, which is not this.
pub fn _in_a_work_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l482: for x481 in rt::iter(&rt::slice(&rt::slice(&v_turns, &V::None, &V::None, &V::Int(-1))?, &V::None, &V::Int(3), &V::None)?)? {
        v_turn = x481;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l482;
        }
        v_said = rt::str(&{ let o483 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o483) { o483 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_WORK_IN_THE_THREAD), "search", &[v_said.clone()], &[])?)) {
            continue 'l482;
        }
        if (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])?) || rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_AGE_SAID), "match", &[rt::strip(&v_said)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__in_a_work_thread: rt::Sig = rt::Sig { name: "_in_a_work_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to an age said after a job has gone, or None when that is not this turn.
///
/// Only an age on its own: "im 52 and no one will interview me" names the trouble itself and is
/// answered by whoever owns it. And only while the thread is about work - the last three turns
/// are walked because "i lost my job last week" / "they gave me a month" / "im 52" is one thread,
/// and a line about the age three turns back is not the thread any more.
pub fn _the_age_in_a_work_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_age = V::Undef;
    v_found = rt::method(&rt::g(n::G_AN_AGE_SAID), "match", &[rt::strip(&rt::str(&{ let o484 = v_clean.clone(); if rt::truthy(&o484) { o484 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_age = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
    if (rt::lt(&v_age, &V::Int(18))? || rt::gt(&v_age, &V::Int(99))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_in_a_work_thread(&[v_memory.clone()])?) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AGE_IN_A_WORK_THREAD), v_memory.clone(), v_clean.clone()])?, "replace", &[rt::k(K + 285 /* {age} */).clone(), rt::str(&v_age)], &[])?);
    }
    return Ok(V::None);
}
static SIG__the_age_in_a_work_thread: rt::Sig = rt::Sig { name: "_the_age_in_a_work_thread", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a mood is said to have been going on, in the person's own words.
///
/// Only then: "my husband is angry all the time" is about him, and the weeks-of-it line would be
/// advice for the wrong person.
pub fn _going_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_other = V::Undef;
    let mut v_mine = V::Undef;
    if !(rt::truthy(&rt::method(&rt::g(n::G_GOING_ON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEPS_HOW_I_AM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_other = rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_other) {
        return Ok(V::Bool(true));
    }
    v_mine = rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[v_clean.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_mine) && rt::lt(&rt::method(&v_mine, "start", &[], &[])?, &rt::method(&v_other, "start", &[], &[])?)?)));
}
static SIG__going_on: rt::Sig = rt::Sig { name: "_going_on", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when "get there" in this line is the way to a place, not a report of progress.
///
/// Only the journey words are read in their context ("there"), so the rest of the good-news
/// pool keeps its reading. A question or a time word in the 60 characters in front of the
/// phrase makes it the journey: "how do we get there", "what time should i get there", "how
/// early should we get there", "do i just get changed when i get there". Anything the person
/// reports about themselves keeps the good reading, including the "feel like" frame itself:
/// "i feel like im finally getting there".
pub fn _a_journey_not_progress(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_before = V::Undef;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 286 /* \\bthere\\b */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_clean, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(60))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 287 /* \\bfeels?\\b */).clone(), v_before.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ARRIVAL_WORDS), "search", &[v_before.clone()], &[])?)));
}
static SIG__a_journey_not_progress: rt::Sig = rt::Sig { name: "_a_journey_not_progress", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether the words in front of a good tail make it the person's own report.
///
/// "i feel like myself again", "im finally getting somewhere" and "im over the worst of it now"
/// are the person saying how they are doing. The same tails sit in ordinary lines: "how do i get
/// there", "what should i do first when i get there", "my son wont call me again", "i cut myself
/// again on glass". The reading that congratulates whoever said them is how "how do i get there"
/// came to be answered "That's a good thing to hear. Whatever you have been doing, keep it going
/// another week before you draw conclusions" - no answer at all to a person asking the way.
pub fn _said_about_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o485 = v_before.clone(); if rt::truthy(&o485) { o485 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    'l486: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_GOOD_TAIL_LEADS), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l486; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 288 /* \\b(?:feel|feels|feeling|felt)\\b */).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(-4), &V::None, &V::None)?], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__STATE_OF_THEIRS), "search", &[rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(-3), &V::None, &V::None)?], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 289 /* \\b(?:i'?m|i am|i'?ve|ive|we'?re|we are|were|been)$ */).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?], &[])?], &[])?)));
}
static SIG__said_about_themselves: rt::Sig = rt::Sig { name: "_said_about_themselves", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The reply for "i feel like ...", or None when the line is a want or about someone else.
///
/// "i feel like a curry" and "i feel like going out" are wants, and the patterns above do not
/// match them. Only the person writing is read here: "my mum feels like a failure" is a line
/// about her.
pub fn _feel_like(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_good = V::Undef;
    let mut v_match = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_PHYSICAL), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_ILLNESS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IDEATION), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_WANT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_NOT_HEARD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::unseen::reads(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_OVERLOAD), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIFE_ADRIFT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_MAIN_ANSWERS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EVENT_DONE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_HOME_LOAD), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_WORTH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_ROLE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_COPE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_good = rt::method(&rt::g(n::G_FEEL_LIKE_GOOD), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_good) && !rt::truthy(&self::_a_journey_not_progress(&[v_clean.clone(), v_good.clone()])?) && (rt::truthy(&self::_said_about_themselves(&[rt::slice(&v_clean, &V::None, &rt::method(&v_good, "start", &[], &[])?, &V::None)?])?) || (!rt::truthy(&rt::strip(&rt::slice(&v_clean, &V::None, &rt::method(&v_good, "start", &[], &[])?, &V::None)?)?) && rt::truthy(&rt::method(&rt::method(&v_good, "group", &[V::Int(0)], &[])?, "startswith", &[rt::k(K + 290 /* getting */).clone()], &[])?)))) {
        return Ok(rt::k(K + 291 /* feel_like_good */).clone());
    }
    v_match = rt::method(&rt::g(n::G_FEEL_LIKE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_EVERYTHING), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 292 /* against_me */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OTHER_FEELS_LIKE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 293 /* \\b(?:i|im|i'm|i've|ive|me|my|myself|we|us)\\b */).clone(), rt::slice(&v_clean, &V::None, &rt::method(&v_match, "end", &[], &[])?, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_NOT_ENOUGH), "search", &[v_clean.clone()], &[])?) {
        if rt::truthy(&self::_letting_someone_down(&[v_clean.clone()])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 294 /* feel_like_not_enough */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_LOAD), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 295 /* feel_like_load */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_LEFT), "search", &[v_clean.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_AT_HOME), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 296 /* feel_like_left */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_ADRIFT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 297 /* feel_like_adrift */).clone());
    }
    if rt::truthy(&crate::compose::fallback::_someone_else_minding(&[v_clean.clone(), rt::split(&v_clean)?, V::Bool(false)])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_FEEL_LIKE_JUDGEMENT), "search", &[rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 298 /* feel_like */).clone());
}
static SIG__feel_like: rt::Sig = rt::Sig { name: "_feel_like", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the comparison is about what they have just been saying.
pub fn _a_feeling_riding_on_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_JUST_A_CONTINUATION), "search", &[{ let o487 = v_clean.clone(); if rt::truthy(&o487) { o487 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::isa(&v_memory, &[B::dict]) || !(rt::truthy(&rt::get(&v_memory, rt::k(K + 4 /* turns */))?) || rt::truthy(&V::list(vec![])))) {
        return Ok(V::Bool(false));
    }
    let r488: Result<(), rt::Exc> = 't488: {
        let _ = rt::tr!('t488, rt::import_from(crate::memory::ID, "topics"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t488, crate::memory::topics::carried_topic(&[v_memory.clone(), v_clean.clone()])))));
        Ok(())
    };
    if let Err(e488) = r488 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_feeling_riding_on_the_thread: rt::Sig = rt::Sig { name: "_a_feeling_riding_on_the_thread", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// "nothing is going right" is a line about the week, not a thing to look up.
pub fn _against_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_AGAINST_ME), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_AGAINST_ME_SELF), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    'l490: for x489 in rt::iter(&rt::method(&rt::g(n::G_AGAINST_ME_ITS_SCOPE), "finditer", &[v_clean.clone()], &[])?)? {
        v_found = x489;
        if !rt::contains(&rt::g(n::G_AGAINST_ME_THE_WEEK), &rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)? {
            return Ok(V::None);
        }
    }
    return Ok(rt::k(K + 292 /* against_me */).clone());
}
static SIG__against_me: rt::Sig = rt::Sig { name: "_against_me", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The replies for a worry about a person they love, None when it is something else, and
/// "pass" when the line carries a problem that another part should answer.
///
/// "Nerves before something big are normal" is the right answer to a nerves line and the wrong
/// one to "im worried about my mum": the worry is about a person, so name them and take it
/// seriously. A night that went with it is said too — a night spent worrying is its own kind.
pub fn _worry_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_them = V::Undef;
    v_found = rt::method(&rt::g(n::G_WORRY_SOMEONE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_loss_recent(&[v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_END_OF_ROPE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_who = rt::method(&v_found, "group", &[rt::k(K + 299 /* who */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CARE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_AWAKE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 300 /* pass */).clone());
    }
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G_NIGHT_SAID), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_WORRY_SOMEONE_NIGHT) } else { rt::g(n::G_WORRY_SOMEONE_DAY) };
    v_them = rt::method(&rt::g(n::G_WORRY_PRONOUN), "get", &[v_who.clone(), rt::k(K + 301 /* them */).clone()], &[])?;
    return Ok(V::tuple({ let mut l491: Vec<V> = Vec::new();
    for x492 in rt::iter(&v_pool)? {
    let v_reply = x492;
    l491.push(rt::method(&v_reply, "format", &[], &[("who", v_who.clone()), ("them", v_them.clone())])?);
    }
l491 }));
}
static SIG__worry_someone: rt::Sig = rt::Sig { name: "_worry_someone", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a death was mentioned in the last few turns: a bad night then is grief.
pub fn _loss_recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o493 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o493) { o493 } else { V::list(vec![]) } };
    'l495: for x494 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x494;
        if rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[rt::lower(&rt::str(&{ let o496 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o496) { o496 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__loss_recent: rt::Sig = rt::Sig { name: "_loss_recent", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the last few turns said the mornings are hard: the waking is part of that.
pub fn _low_mood_recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l499: for x497 in rt::iter(&rt::slice(&{ let o498 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o498) { o498 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x497;
        if rt::truthy(&rt::method(&rt::g(n::G_LOW_MOOD), "search", &[rt::lower(&rt::str(&{ let o500 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o500) { o500 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__low_mood_recent: rt::Sig = rt::Sig { name: "_low_mood_recent", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Every "cannot" in the line is about a thing, so nothing is reported about the person.
pub fn _a_thing_cannot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G_SOMEONE_TROUBLE_ANY), "search", &[rt::method(&rt::g(n::G_THING_BEFORE_CANNOT), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?], &[])?)));
}
static SIG__a_thing_cannot: rt::Sig = rt::Sig { name: "_a_thing_cannot", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _checks_the_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r501: Result<(), rt::Exc> = 't501: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t501, crate::memory::thread::checking_a_fact(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e501) = r501 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__checks_the_fact: rt::Sig = rt::Sig { name: "_checks_the_fact", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A short ask after a person's trouble is answered about that person, not the topic in hand.
///
/// "my dad keeps saying the same story" then "is that a sign of anything" names nothing of its
/// own, so the specialist rule read the story in the chat and handed the turn to the story
/// entry, which wrote a story about the word "anything". The person's trouble is the subject
/// and this module already has the answer for the short asks after it; claim only those, and
/// only when the line is not the turn that first reported it.
pub fn _a_follow_up_about_their_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    v_record = crate::memory::topics::about(&[v_memory.clone()])?;
    if !rt::truthy(&v_record) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o502 = rt::get(&v_record, rt::k(K + 62 /* said */))?; if rt::truthy(&o502) { o502 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_clean)) {
        return Ok(V::Bool(false));
    }
    let r503: Result<(), rt::Exc> = 't503: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t503, self::_about_someone(&[v_clean.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e503) = r503 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_follow_up_about_their_person: rt::Sig = rt::Sig { name: "_a_follow_up_about_their_person", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines this module read whole and no entry has any business answering.
///
/// A row is told, not looked up, and the turns after it are the same conversation one step on.
/// Both carry a noun an entry matches: "i had a really silly argument with my sister" was
/// answered with a list of things to agree before a family party, "she slammed the door" with a
/// door closer, and "should i give her some space" with a couple's boundary script. Nothing in
/// an entry knows a row has just happened, so the arbiter asks here.
///
/// A check of the fact the bot just gave is here for the same reason. "is that right" after "how
/// long does chicken keep in the fridge" names nothing, so the specialist rule read the
/// conversation's topic on it and the entry answered the check by reading its own answer out
/// again. The person is asking whether the bot stands behind that answer, so the turn is this
/// module's (`thread.checking_a_fact` says which lines are a check).
///
/// A sentence of their own that landed badly is here for the same reason: "i said something
/// stupid at dinner" names a dinner and "i said the wrong thing to my sister" a sister, but the
/// subject is where or to whom it was said, not what the line is about (`_said_wrong`,
/// `_said_unkindly`). So is a verdict the person has already reached on their own life
/// (`_their_own_call`) and a feeling said through the body (`_body_is_a_feeling`): in both the
/// fact in the line is only what the turn is about, and an entry that answers the fact argues
/// with the person.
///
/// One definition, deliberately. This hook had grown a second and a third copy further down the
/// file and the last one wins, so the claims in the others never ran: "i argued with my best
/// friend" went back to a search hedge and "i feel sick to my stomach with guilt" to the stomach
/// entry. A claim belongs here, after the guard that keeps an emergency off it.
///
/// A line that only rules something out ("no horror" after a film, "no treats" after the lead)
/// is claimed on the same terms as the rest: it names no subject of its own, so every topic entry
/// about the word after "no" is a guess at a subject the person has just taken away. See
/// `_a_limit`.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v_how = V::Undef;
    let mut v_waited = V::Undef;
    if rt::truthy(&self::_checks_the_fact(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::compose::occasionplan::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    let r504: Result<(), rt::Exc> = 't504: {
        if rt::truthy(&rt::tr!('t504, crate::memory::repeat::asks_what_that_costs(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e504) = r504 {
        {
        }
    }
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o505 = v_text.clone(); if rt::truthy(&o505) { o505 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    if rt::truthy(&self::_a_follow_up_about_their_person(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_frequency_is_the_turn(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AT_IT), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    let r506: Result<(), rt::Exc> = 't506: {
        if !rt::is_none(&rt::tr!('t506, crate::memory::limits::reply(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e506) = r506 {
        {
        }
    }
    let r507: Result<(), rt::Exc> = 't507: {
        if rt::truthy(&rt::tr!('t507, crate::compose::reading::judges_a_figure(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e507) = r507 {
        {
        }
    }
    v_line = self::_line_as_read(&[v_text.clone()])?;
    let r508: Result<(), rt::Exc> = 't508: {
        v_named = rt::tr!('t508, rt::strip(&rt::str(&{ let o509 = rt::tr!('t508, rt::get(&{ let o511 = rt::tr!('t508, rt::get(&{ let o513 = v_memory.clone(); if rt::truthy(&o513) { o513 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* user */))); if rt::truthy(&o511) { o511 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 98 /* bot_name */))); if rt::truthy(&o509) { o509 } else { rt::k(K + 0 /*  */).clone() } })));
        if (!(rt::truthy(&v_named) && rt::truthy(&rt::tr!('t508, rt::method(&rt::g(crate::memory::facts::n::G_BOT_NAME_ASK), "search", &[v_line.clone()], &[])))) && rt::truthy(&rt::tr!('t508, self::_about_bot(&[v_line.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t508, rt::get(&{ let o515 = v_memory.clone(); if rt::truthy(&o515) { o515 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 60 /* understood */))) } else { V::None }, v_memory.clone()])))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e508) = r508 {
        {
        }
    }
    if rt::truthy(&self::_body_is_a_feeling(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_limit(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_their_own_call(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::compose::repair::amends_to(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_a_repair_is_open(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_NOT_TALKING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_THE_WORDS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_after_a_repair(&[v_memory.clone()])?) && !rt::eq(&self::_the_deed_before(&[v_memory.clone()])?, &rt::g(n::G_SAID_WRONG_DEED))) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_said_wrong(&[v_clean.clone()])?) || rt::truthy(&self::_said_unkindly(&[v_clean.clone()])?)) {
        return Ok(V::Bool(!rt::truthy(&self::_an_entry_answers_the_deed(&[v_clean.clone(), v_memory.clone()])?)));
    }
    v_said = rt::method(&rt::g(n::G_A_ROW), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_A_ROW_CLOSE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ROW_ASK), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::method(&v_clean, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER), "search", &[rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(18))?) {
        return Ok(V::Bool(true));
    }
    v_row = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 302 /* row */))? } else { V::None };
    if (!rt::isa(&v_row, &[B::dict]) || !rt::truthy(&rt::get(&v_row, rt::k(K + 301 /* them */))?) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(14))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_base_answers_the_row(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_how = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROW_HOW), "search", &[v_clean.clone()], &[])?));
    if (rt::truthy(&v_how) && rt::truthy(&rt::get(&v_row, rt::k(K + 303 /* handed_over */))?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_how) && (rt::truthy(&rt::method(&rt::g(n::G_WANTS_AN_APOLOGY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_WORDS), "search", &[v_clean.clone()], &[])?)) && !rt::is_none(&self::_the_base_has_an_answer(&[v_clean.clone(), rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ROW_ENDING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_how) || (rt::truthy(&rt::method(&rt::g(n::G_ROW_CONTACT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ROW_CONTACT_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_names_the_person(&[v_clean.clone(), v_row.clone()])?))) {
        return Ok(V::Bool(false));
    }
    v_waited = rt::sub(&V::int(rt::len(&{ let o516 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o516) { o516 } else { V::list(vec![]) } })?), &rt::b(B::int, &[{ let o517 = rt::get(&v_row, rt::k(K + 148 /* turn */))?; if rt::truthy(&o517) { o517 } else { V::Int(0) } }], &[])?)?;
    return Ok(V::Bool({ let c518_0 = V::Int(0); let c518_1 = v_waited.clone(); rt::lt(&c518_0, &c518_1)? && { let c518_2 = V::Int(3); rt::le(&c518_1, &c518_2)? } }));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The people a line names in the words this file knows: "mum", "sister", "housemate".
pub fn _close_nouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t519 = rt::Set::default();
    for x520 in rt::iter(&rt::method(&rt::g(n::G_A_ROW_CLOSE), "findall", &[rt::lower(&rt::str(&{ let o521 = v_text.clone(); if rt::truthy(&o521) { o521 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x520;
    let y519 = rt::slice(&v_word, &V::None, &V::Int(4), &V::None)?;
    rt::set_put(&mut t519, y519)?;
    }
t519 }));
}
static SIG__close_nouns: rt::Sig = rt::Sig { name: "_close_nouns", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a contact question says who it is about.
///
/// "should i ring her back tonight" is this row; "should i ring the council about the bins" is
/// not, and claiming it took the turn from the waste collection entry: the claim on the arbiter
/// was looser than the reply, so chat got the turn with nothing to say and the composer wrapped
/// the last line in "and take it from there".
///
/// A pronoun is the row's own person, because a row is said with them in it. A named person is
/// only the row's when the row was with that person: "me and my husband had a huge row" /
/// "should i ring my mum" is a question about the mum, and answering it with the row about the
/// husband put the wrong person in the reply.
pub fn _names_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_row = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_with_them = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 304 /* \\b(?:her|him|them|she|he|they)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_named = self::_close_nouns(&[v_clean.clone()])?;
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    v_with_them = self::_close_nouns(&[if rt::isa(&v_row, &[B::dict]) { rt::get(&{ let o523 = v_row.clone(); if rt::truthy(&o523) { o523 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 92 /* text */))? } else { rt::k(K + 0 /*  */).clone() }])?;
    if !rt::truthy(&v_with_them) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&v_named, &v_with_them)?));
}
static SIG__names_the_person: rt::Sig = rt::Sig { name: "_names_the_person", params: &["clean", "row"], positional: 2, vararg: false, kwarg: false };

/// Whether the row has someone the pool can speak about, named or not.
///
/// A named close person is the pool's own, and so is a row with nobody else in it; a row with
/// somebody outside that circle - a boss, a landlord, a neighbour - belongs to the machinery for
/// that trouble and not to the one about being at odds with someone close.
pub fn _a_row_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_ROW_CLOSE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_ROW_NOT_CLOSE), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_row_person: rt::Sig = rt::Sig { name: "_a_row_person", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Remember the row, so the turns after it belong to it whoever answers this one.
///
/// "she hung up on me" and "should i ring her back tonight" are about the row and nothing else in
/// the conversation says so. The row is kept from the line itself rather than from this module's
/// reply, because the line can be answered by the knowledge base ("i fell out with my best mate
/// has its own entry) and the turns after it are still the row.
pub fn _keep_the_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_ROW), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&self::_a_row_person(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ROW_ASK), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_clean, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(18))? || rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    let w526 = { let mut d524 = rt::Dict::default();
rt::dict_put(&mut d524, rt::k(K + 301 /* them */).clone(), self::_row_pronoun(&[v_clean.clone()])?)?;
rt::dict_put(&mut d524, rt::k(K + 305 /* they */).clone(), self::_row_subject(&[v_clean.clone()])?)?;
rt::dict_put(&mut d524, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o525 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o525) { o525 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d524, rt::k(K + 92 /* text */).clone(), v_clean.clone())?;
rt::dict_put(&mut d524, rt::k(K + 303 /* handed_over */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FALLING_OUT), "search", &[v_clean.clone()], &[])?)))?;
V::dict(d524) };
    rt::set_index(&v_memory, rt::k(K + 302 /* row */), w526)?;
    return Ok(rt::index(&v_memory, rt::k(K + 302 /* row */))?);
}
static SIG__keep_the_row: rt::Sig = rt::Sig { name: "_keep_the_row", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A row the person is in is remembered as they say it, not when this module answers it.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r527: Result<(), rt::Exc> = 't527: {
        let _ = rt::tr!('t527, self::_keep_the_row(&[rt::str(&{ let o528 = v_text.clone(); if rt::truthy(&o528) { o528 } else { rt::k(K + 0 /*  */).clone() } }), v_memory.clone()]));
        Ok(())
    };
    if let Err(e527) = r527 {
        {
        }
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The entry the knowledge base matched for this line, or None.
pub fn _the_base_has_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let r529: Result<(), rt::Exc> = 't529: {
        return Ok(rt::tr!('t529, crate::knowledge::lookup::find(&[rt::tr!('t529, crate::understanding::understand(&[v_clean.clone(), v_memory.clone()])), V::None, V::None, V::Bool(false)])));
        Ok(())
    };
    if let Err(e529) = r529 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_base_has_an_answer: rt::Sig = rt::Sig { name: "_the_base_has_an_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line says what the row is about and that thing is not a person.
pub fn _the_row_names_its_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_hit = V::Undef;
    'l531: for x530 in rt::iter(&rt::method(&rt::g(n::G_ROW_ABOUT), "finditer", &[v_clean.clone()], &[])?)? {
        v_hit = x530;
        if !rt::contains(&rt::g(n::G_ROW_ABOUT_A_PERSON), &rt::method(&v_hit, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_row_names_its_subject: rt::Sig = rt::Sig { name: "_the_row_names_its_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the entry the knowledge base matched for this line answers the row itself.
///
/// Two shapes: the entry is about being at odds with someone (its id says row, argue, sorry), or
/// the entry is the card for the thing the row is about and the line names it.
pub fn _the_base_answers_the_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_ident = V::Undef;
    v_found = self::_the_base_has_an_answer(&[v_clean.clone(), v_memory.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    v_ident = rt::str(&{ let o532 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 306 /* id */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o532) { o532 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G_ROW_EVENT_ID), "search", &[v_ident.clone()], &[])?) || rt::contains(&v_ident, &rt::g(n::G_ROW_FELL_OUT))?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_the_row_names_its_subject(&[v_clean.clone()])?);
}
static SIG__the_base_answers_the_row: rt::Sig = rt::Sig { name: "_the_base_answers_the_row", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The warm replies for a row with someone close, or None.
///
/// A row is told, not asked: what the person needs is a hand with the relationship, and the one
/// thing it is not is a search question. Nothing is said when the line names no one close, when
/// it asks something of its own, and when a death or an emergency is in the conversation, which
/// own the turn.
pub fn _a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_them = V::Undef;
    let mut v_they = V::Undef;
    v_said = rt::method(&rt::g(n::G_A_ROW), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::_a_row_person(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ROW_ASK), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_clean, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER), "search", &[rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(18))? || rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_them = self::_row_pronoun(&[v_clean.clone()])?;
    let _ = self::_keep_the_row(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&self::_the_base_answers_the_row(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_they = self::_row_subject(&[v_clean.clone()])?;
    return Ok(crate::compose::pick(&[V::tuple({ let mut l533: Vec<V> = Vec::new();
    for x534 in rt::iter(&rt::g(n::G_ROW_REPLY))? {
    let v_reply = x534;
    l533.push(rt::method(&v_reply, "format", &[], &[("them", v_them.clone()), ("they", v_they.clone()), ("their", self::_their_of(&[v_them.clone()])?)])?);
    }
l533 }), v_memory.clone(), v_clean.clone()])?);
}
static SIG__a_row: rt::Sig = rt::Sig { name: "_a_row", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line's silence is a teenager's withdrawal rather than a row to mend.
pub fn _a_teen_has_gone_quiet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o535 = v_text.clone(); if rt::truthy(&o535) { o535 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_QUIET_AT_ME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WHAT_HAPPENED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_A_CHILD), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_TEN_OR_OVER), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_teen_has_gone_quiet: rt::Sig = rt::Sig { name: "_a_teen_has_gone_quiet", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the chat has said what happened between them since the row was noted.
pub fn _a_quarrel_since(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = a[1].clone();
    let mut v_rows = V::Undef;
    let mut v_row = V::Undef;
    v_rows = V::list({ let mut l536: Vec<V> = Vec::new();
    for x537 in rt::iter(&{ let o538 = rt::get(&{ let o540 = v_memory.clone(); if rt::truthy(&o540) { o540 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o538) { o538 } else { V::list(vec![]) } })? {
    let v_t = x537;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l536.push(v_t.clone());
    }
l536 });
    'l543: for x541 in rt::iter(&rt::slice(&v_rows, &rt::b(B::max, &[V::Int(0), rt::b(B::int, &[{ let o542 = v_turn.clone(); if rt::truthy(&o542) { o542 } else { V::Int(0) } }], &[])?], &[])?, &V::None, &V::None)?)? {
        v_row = x541;
        if rt::truthy(&rt::method(&rt::g(n::G_A_WHAT_HAPPENED), "search", &[rt::lower(&rt::str(&{ let o544 = rt::get(&v_row, rt::k(K + 7 /* user */))?; if rt::truthy(&o544) { o544 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_quarrel_since: rt::Sig = rt::Sig { name: "_a_quarrel_since", params: &["memory", "turn"], positional: 2, vararg: false, kwarg: false };

/// The question a re-read line carries after the row it leans on, or the line itself.
///
/// The composer re-reads a short line with the subject it leans on in front of it, so a question
/// asked a turn after a row arrives here as "me and my mum had a massive row should i ring the
/// plumber". The row is not what the line asks, so the ask after it is what is answered.
pub fn _the_ask_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    v_said = rt::method(&rt::g(n::G_A_ROW), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_said) {
        v_tail = rt::strip(&rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?;
        if (rt::truthy(&v_tail) && rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER), "search", &[v_tail.clone()], &[])?)) {
            return Ok(v_tail.clone());
        }
    }
    return Ok(v_clean.clone());
}
static SIG__the_ask_in_the_line: rt::Sig = rt::Sig { name: "_the_ask_in_the_line", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The reply for a line that asks what to do next about a row from a turn or two ago, or None.
///
/// The row has to have been said out loud first (`memory["row"]`, written by `_a_row`), and the
/// line has to be about reaching the person: "should i ring her back tonight" is this row, while
/// "should i ring the plumber" after it is not.
pub fn _a_row_next(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_how = V::Undef;
    let mut v_space_said = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = self::_the_ask_in_the_line(&[v_clean.clone()])?;
    v_row = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 302 /* row */))? } else { V::None };
    if (!rt::isa(&v_row, &[B::dict]) || !rt::truthy(&rt::get(&v_row, rt::k(K + 301 /* them */))?)) {
        return Ok(V::None);
    }
    v_turn = V::int(rt::len(&{ let o545 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o545) { o545 } else { V::list(vec![]) } })?);
    if rt::gt(&rt::sub(&v_turn, &rt::b(B::int, &[{ let o546 = rt::get(&v_row, rt::k(K + 148 /* turn */))?; if rt::truthy(&o546) { o546 } else { V::Int(0) } }], &[])?)?, &V::Int(3))? {
        return Ok(V::None);
    }
    v_how = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROW_HOW), "search", &[v_clean.clone()], &[])?));
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BARE_MOVE_ASK), "match", &[v_clean.clone()], &[])?) && rt::truthy(&self::_a_teen_has_gone_quiet(&[{ let o547 = rt::get(&v_row, rt::k(K + 92 /* text */))?; if rt::truthy(&o547) { o547 } else { rt::k(K + 0 /*  */).clone() } }])?) && !rt::truthy(&self::_a_quarrel_since(&[v_memory.clone(), rt::get(&v_row, rt::k(K + 148 /* turn */))?])?)) {
        return Ok(V::None);
    }
    v_space_said = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROW_SAID_SPACE), "search", &[v_clean.clone()], &[])?));
    if rt::truthy(&self::_the_base_answers_the_row(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_how) && rt::truthy(&rt::get(&v_row, rt::k(K + 303 /* handed_over */))?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_how) && (rt::truthy(&rt::method(&rt::g(n::G_WANTS_AN_APOLOGY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_WORDS), "search", &[v_clean.clone()], &[])?)) && !rt::is_none(&self::_the_base_has_an_answer(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_how) && !rt::truthy(&v_space_said) && !(rt::truthy(&rt::method(&rt::g(n::G_ROW_CONTACT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ROW_CONTACT_ASK), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_how) && !rt::truthy(&v_space_said) && !rt::truthy(&self::_names_the_person(&[v_clean.clone(), v_row.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(14))? || rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_how) {
        v_pool = rt::g(n::G_ROW_HOW_REPLY);
    } else {
        if (rt::truthy(&v_space_said) || rt::truthy(&rt::method(&rt::g(n::G_ROW_SPACE), "search", &[v_clean.clone()], &[])?)) {
            v_pool = rt::g(n::G_ROW_SPACE_REPLY);
        } else {
            v_pool = rt::g(n::G_ROW_NEXT);
        }
    }
    return Ok(crate::compose::pick(&[V::tuple({ let mut l548: Vec<V> = Vec::new();
    for x549 in rt::iter(&v_pool)? {
    let v_line = x549;
    l548.push(rt::method(&v_line, "format", &[], &[("them", rt::index(&v_row, rt::k(K + 301 /* them */))?), ("they", self::_they_of(&[v_row.clone()])?), ("their", self::_their_of(&[rt::index(&v_row, rt::k(K + 301 /* them */))?])?)])?);
    }
l548 }), v_memory.clone(), v_clean.clone()])?);
}
static SIG__a_row_next: rt::Sig = rt::Sig { name: "_a_row_next", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for the line that says how the row ended, or None.
///
/// Only the turn or two after a row that was said out loud: on its own, "she hung up on me" is
/// not enough to answer without the row behind it.
pub fn _a_row_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = self::_the_ask_in_the_line(&[v_clean.clone()])?;
    v_row = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 302 /* row */))? } else { V::None };
    if (!rt::isa(&v_row, &[B::dict]) || !rt::truthy(&rt::get(&v_row, rt::k(K + 301 /* them */))?)) {
        return Ok(V::None);
    }
    v_turn = V::int(rt::len(&{ let o550 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o550) { o550 } else { V::list(vec![]) } })?);
    if rt::gt(&rt::sub(&v_turn, &rt::b(B::int, &[{ let o551 = rt::get(&v_row, rt::k(K + 148 /* turn */))?; if rt::truthy(&o551) { o551 } else { V::Int(0) } }], &[])?)?, &V::Int(3))? {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_ROW_ENDING), "search", &[v_clean.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_pool = rt::g(n::G_ROW_ENDING_REPLY);
    if rt::truthy(&rt::method(&rt::g(n::G_ROW_HUNG_UP), "search", &[v_clean.clone()], &[])?) {
        v_pool = rt::add(&rt::g(n::G_ROW_ENDING_REPLY), &rt::g(n::G_ROW_ENDING_REPLY_HUNG_UP))?;
    }
    return Ok(crate::compose::pick(&[V::tuple({ let mut l552: Vec<V> = Vec::new();
    for x553 in rt::iter(&v_pool)? {
    let v_line = x553;
    l552.push(rt::method(&v_line, "format", &[], &[("them", rt::index(&v_row, rt::k(K + 301 /* them */))?), ("they", self::_they_of(&[v_row.clone()])?), ("their", self::_their_of(&[rt::index(&v_row, rt::k(K + 301 /* them */))?])?)])?);
    }
l552 }), v_memory.clone(), v_clean.clone()])?);
}
static SIG__a_row_ending: rt::Sig = rt::Sig { name: "_a_row_ending", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// How the reply says the person they fell out with: hers and his where the line is clear.
pub fn _row_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_ROW_HER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 307 /* her */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ROW_HIM), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 308 /* him */).clone());
    }
    return Ok(rt::k(K + 301 /* them */).clone());
}
static SIG__row_pronoun: rt::Sig = rt::Sig { name: "_row_pronoun", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The possessive that goes with the object form the row keeps: her, his, their.
///
/// The subject form is not enough on its own: "ask her how it sounded from where she were
/// sitting" was the row's own sentence with a plural verb left in it, so the sentence is written
/// with the possessive instead and the pronoun never has to agree with a verb.
pub fn _their_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_them = a[0].clone();
    v_them = rt::lower(&rt::str(&{ let o554 = v_them.clone(); if rt::truthy(&o554) { o554 } else { rt::k(K + 301 /* them */).clone() } }))?;
    return Ok(rt::method(&{ let mut d555 = rt::Dict::default();
rt::dict_put(&mut d555, rt::k(K + 307 /* her */).clone(), rt::k(K + 307 /* her */).clone())?;
rt::dict_put(&mut d555, rt::k(K + 308 /* him */).clone(), rt::k(K + 309 /* his */).clone())?;
V::dict(d555) }, "get", &[v_them.clone(), rt::k(K + 310 /* their */).clone()], &[])?);
}
static SIG__their_of: rt::Sig = rt::Sig { name: "_their_of", params: &["them"], positional: 1, vararg: false, kwarg: false };

/// The subject form kept with the row, or "they" for a row recorded before it was kept.
pub fn _they_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    return Ok(rt::str(&{ let o556 = rt::get(&{ let o558 = v_row.clone(); if rt::truthy(&o558) { o558 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 305 /* they */))?; if rt::truthy(&o556) { o556 } else { rt::k(K + 305 /* they */).clone() } }));
}
static SIG__they_of: rt::Sig = rt::Sig { name: "_they_of", params: &["row"], positional: 1, vararg: false, kwarg: false };

/// The same person where the sentence needs a subject: "what she did", not "what her did".
pub fn _row_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_ROW_HER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 311 /* she */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ROW_HIM), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 312 /* he */).clone());
    }
    return Ok(rt::k(K + 305 /* they */).clone());
}
static SIG__row_subject: rt::Sig = rt::Sig { name: "_row_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The deed the line before this one reported, or None. The follow-up's pool follows it.
pub fn _the_deed_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_told = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_told = V::list({ let mut l559: Vec<V> = Vec::new();
    for x560 in rt::iter(&rt::slice(&{ let o561 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o561) { o561 } else { V::list(vec![]) } }, &V::Int(-1), &V::None, &V::None)?)? {
    let v_turn = x560;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l559.push(rt::get(&v_turn, rt::k(K + 7 /* user */))?);
    }
l559 });
    return Ok(if rt::truthy(&v_told) { crate::compose::repair::deed_of(&[rt::index(&v_told, &V::Int(0))?])? } else { V::None });
}
static SIG__the_deed_before: rt::Sig = rt::Sig { name: "_the_deed_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line before this one was a sentence of theirs that landed badly.
///
/// The repair is answered on the turn it is said, so the follow-up ("what do i do", "how do i
/// fix it") is the next step of the same repair rather than a fresh report about the person it
/// was said to. Without this the store's trouble record from that line answered "what do i
/// do" with a note to take to the GP about their mum.
pub fn _after_a_repair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_told = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_told = V::list({ let mut l562: Vec<V> = Vec::new();
    for x563 in rt::iter(&rt::slice(&{ let o564 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o564) { o564 } else { V::list(vec![]) } }, &V::Int(-1), &V::None, &V::None)?)? {
    let v_turn = x563;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l562.push(rt::get(&v_turn, rt::k(K + 7 /* user */))?);
    }
l562 });
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&if rt::truthy(&v_told) { rt::index(&v_told, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && (rt::truthy(&self::_said_wrong(&[v_said.clone()])?) || rt::truthy(&self::_said_unkindly(&[v_said.clone()])?) || rt::truthy(&crate::compose::repair::amends_to(&[v_said.clone()])?)))));
}
static SIG__after_a_repair: rt::Sig = rt::Sig { name: "_after_a_repair", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turns just said are one repair, with the asks in the middle of it.
///
/// The walk itself is the repair reading's (bot/compose/repair.py::a_repair_is_open), because
/// the knowledge base needs it as well: the card for a small child who is late talking answers
/// "hes not speaking to me" the day after an apology, and it has to stand down for the repair.
pub fn _a_repair_is_open(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::compose::repair::a_repair_is_open(&[v_memory.clone()])?);
}
static SIG__a_repair_is_open: rt::Sig = rt::Sig { name: "_a_repair_is_open", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply for a line about a person they love that reports something not right, or None.
pub fn _about_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_read = V::Undef;
    let mut v_above = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_asks_normal = V::Undef;
    let mut v_young_night = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_who = V::Undef;
    let mut v_mine_now = V::Undef;
    let mut v_first_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_more = V::Undef;
    let mut v_young = V::Undef;
    let mut v_kind = V::Undef;
    if rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_clean.clone(), V::None, V::Bool(false)])?) || rt::truthy(&self::_grieving(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_after_a_repair(&[v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_TROUBLE_ANY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_record = if rt::isa(&v_memory, &[B::dict]) { crate::memory::topics::about(&[v_memory.clone()])? } else { V::None };
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if (!rt::truthy(&v_record) && rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_AGES_IT), "search", &[v_clean.clone()], &[])?)) {
        v_above = rt::get(&{ let o566 = v_read.clone(); if rt::truthy(&o566) { o566 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 120 /* leans_on */))?;
        v_said = rt::str(&if rt::isa(&v_above, &[B::dict]) { rt::get(&{ let o568 = v_above.clone(); if rt::truthy(&o568) { o568 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 92 /* text */))? } else { { let o569 = v_above.clone(); if rt::truthy(&o569) { o569 } else { rt::k(K + 0 /*  */).clone() } } });
        v_kept = if rt::truthy(&v_said) { crate::memory::topics::trouble(&[v_said.clone()])? } else { V::None };
        if rt::contains(&rt::g(n::G_SOMEONE_NORMAL), &v_kept)? {
            return Ok(rt::index(&rt::g(n::G_SOMEONE_NORMAL), &v_kept)?);
        }
    }
    if (rt::truthy(&v_record) && rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(9))?) {
        v_kept = rt::get(&v_record, rt::k(K + 313 /* trouble */))?;
        v_asks_normal = rt::method(&rt::g(n::G_SOMEONE_IS_IT_NORMAL), "search", &[v_clean.clone()], &[])?;
        v_young_night = { let o572 = V::Bool(rt::eq_str(&v_kept, "sleep")); if !rt::truthy(&o572) { o572 } else { { let o571 = V::Bool(!rt::truthy(&v_asks_normal)); if !rt::truthy(&o571) { o571 } else { rt::method(&rt::g(n::G_YOUNG), "search", &[rt::str(&{ let o570 = rt::get(&v_record, rt::k(K + 62 /* said */))?; if rt::truthy(&o570) { o570 } else { rt::k(K + 0 /*  */).clone() } })], &[])? } } } };
        if (rt::contains(&rt::g(n::G_SOMEONE_NEXT), &v_kept)? && (rt::truthy(&v_asks_normal) || rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_NEXT_STEP), "search", &[v_clean.clone()], &[])?)) && !rt::truthy(&v_young_night)) {
            v_pool = if rt::truthy(&v_asks_normal) { V::tuple(vec![rt::index(&rt::g(n::G_SOMEONE_NORMAL), &v_kept)?]) } else { V::tuple(vec![rt::index(&rt::g(n::G_SOMEONE_NEXT), &v_kept)?]) };
            v_who = { let o573 = rt::get(&v_record, rt::k(K + 299 /* who */))?; if rt::truthy(&o573) { o573 } else { rt::k(K + 301 /* them */).clone() } };
            return Ok(rt::method(&rt::index(&v_pool, &V::Int(0))?, "format", &[], &[("who", v_who.clone())])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_AGES_IT), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_SOMEONE_NORMAL_ANY));
        }
    }
    v_mine_now = V::int(rt::len(&{ let o574 = rt::get(&{ let o576 = v_memory.clone(); if rt::truthy(&o576) { o576 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o574) { o574 } else { V::list(vec![]) } })?);
    v_first_said = if rt::truthy(&v_record) { rt::method(&v_record, "get", &[rt::k(K + 315 /* trouble_turn */).clone(), V::Int(-1)], &[])? } else { V::Int(-1) };
    if (rt::truthy(&v_record) && rt::lt(&v_first_said, &v_mine_now)? && rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(12))?) {
        v_kept = rt::get(&v_record, rt::k(K + 313 /* trouble */))?;
        v_pattern = rt::get(&rt::b(B::dict, &[rt::g(n::G_SOMEONE_TROUBLE)], &[])?, &v_kept)?;
        v_more = { let o578 = { let o579 = V::Bool(!rt::is_none(&v_pattern)); if !rt::truthy(&o579) { o579 } else { rt::method(&v_pattern, "search", &[v_clean.clone()], &[])? } }; if rt::truthy(&o578) { o578 } else { { let o577 = rt::method(&rt::g(n::G_SOMEONE_MORE), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o577) { o577 } else { V::Bool(rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(8))?) } } } };
        if (rt::contains(&rt::g(n::G_SOMEONE_AGAIN), &v_kept)? && rt::truthy(&v_more)) {
            return Ok(rt::index(&rt::g(n::G_SOMEONE_AGAIN), &v_kept)?);
        }
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_LIMIT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_clean.clone()])?)) && rt::truthy(&self::_after_a_plan(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_said_wrong(&[v_clean.clone()])?) || rt::truthy(&self::_said_unkindly(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_MAYBE_SOMEONE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_END_OF_ROPE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_who = rt::get(&{ let o581 = v_record.clone(); if rt::truthy(&o581) { o581 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 299 /* who */))?;
    if !rt::truthy(&v_who) {
        v_who = crate::memory::topics::person_named(&[v_clean.clone(), v_memory.clone()])?;
    }
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    v_young = rt::method(&rt::g(n::G_YOUNG), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_FEAR), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::a_date_of_ours_forgotten(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_kind = crate::memory::topics::trouble(&[v_clean.clone()])?;
    if (rt::eq_str(&v_kind, "hospital") && rt::truthy(&rt::method(&rt::g(n::G_SERIOUS_DIAGNOSIS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::method(&crate::compose::pick(&[rt::index(&rt::g(n::G_SOMEONE_REPLY), rt::k(K + 317 /* diagnosed */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("who", v_who.clone())])?);
    }
    if (rt::contains(&rt::g(n::G_SOMEONE_REPLY), &v_kind)? && !(rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_clean.clone()], &[])?) && rt::eq_str(&v_kind, "ill")) && !(rt::contains(rt::k(K + 319), &v_kind)? && rt::truthy(&v_young))) {
        return Ok(rt::method(&crate::compose::pick(&[rt::index(&rt::g(n::G_SOMEONE_REPLY), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("who", v_who.clone())])?);
    }
    if (rt::isa(&v_read, &[B::dict]) && rt::eq_str(&rt::get(&v_read, rt::k(K + 70 /* kind */))?, "question")) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_TROUBLE_ANY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_a_thing_cannot(&[v_clean.clone()])?) && !rt::truthy(&self::_still_about_me(&[v_clean.clone()])?) && !rt::truthy(&self::_better_answer_exists(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SOMEONE_ASK), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("who", v_who.clone())])?);
    }
    return Ok(V::None);
}
static SIG__about_someone: rt::Sig = rt::Sig { name: "_about_someone", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the chat is about a plan, so a limit on it is part of the plan.
///
/// The plan can be the question just asked ("what could i do with her") or the plan already on
/// the table ("we are going to york next weekend"): "my sister cant walk far" after either is a
/// limit on the trip, not a health report to date. A plan from further back is a different
/// conversation, so only the last couple of turns count.
pub fn _after_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_log = V::Undef;
    let mut v_newest = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_when = V::Undef;
    v_turns = V::list({ let mut l582: Vec<V> = Vec::new();
    for x583 in rt::iter(&{ let o584 = rt::get(&{ let o586 = v_memory.clone(); if rt::truthy(&o586) { o586 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o584) { o584 } else { V::list(vec![]) } })? {
    let v_t = x583;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l582.push(v_t.clone());
    }
l582 });
    v_mine = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_clean))?)?], &[])?;
    'l588: for x587 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x587;
        v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o589 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o589) { o589 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_mine)) {
            continue 'l588;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PLAN_ASK), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        break 'l588;
    }
    v_log = rt::get(&{ let o591 = v_memory.clone(); if rt::truthy(&o591) { o591 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 174 /* facts_log */))?;
    if rt::isa(&v_log, &[B::list]) {
        v_newest = V::int(rt::len(&v_turns)?);
        'l593: for x592 in rt::iter(&rt::b(B::reversed, &[v_log.clone()], &[])?)? {
            v_entry = x592;
            if !rt::isa(&v_entry, &[B::dict]) {
                continue 'l593;
            }
            if !rt::contains(rt::k(K + 320), &rt::get(&v_entry, rt::k(K + 176 /* key */))?)? {
                continue 'l593;
            }
            let r594: Result<(), rt::Exc> = 't594: {
                v_when = rt::tr!('t594, rt::b(B::int, &[rt::tr!('t594, rt::get(&v_entry, rt::k(K + 148 /* turn */)))], &[]));
                Ok(())
            };
            if let Err(e594) = r594 {
                if e594.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                    return Ok(V::Bool(false));
                } else
                {
                return Err(e594);
                }
            }
            return Ok(V::Bool(rt::le(&rt::sub(&v_newest, &v_when)?, &V::Int(3))?));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__after_a_plan: rt::Sig = rt::Sig { name: "_after_a_plan", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when this chat is still about a death, however the bot's sympathy was phrased.
///
/// "we lost the baby in february" then "my partner wont talk about it" is a person in grief
/// talking about their partner, not a report that needs a question about the partner's health.
/// The bot's own sympathy line is no guide - the fallback says it as readily as the loss module.
pub fn _grieving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_user = V::Undef;
    let mut v_said = V::Undef;
    if (rt::truthy(&crate::compose::loss::continues(&[v_memory.clone()])?) || rt::truthy(&crate::compose::badnews::reads_as_sudden_loss(&[v_clean.clone()])?)) {
        return Ok(V::Bool(true));
    }
    v_turns = V::list({ let mut l595: Vec<V> = Vec::new();
    for x596 in rt::iter(&{ let o597 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o597) { o597 } else { V::list(vec![]) } })? {
    let v_t = x596;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l595.push(v_t.clone());
    }
l595 });
    v_mine = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_clean))?)?], &[])?;
    'l599: for x598 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x598;
        v_user = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o600 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o600) { o600 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_user) || rt::eq(&v_user, &v_mine)) {
            continue 'l599;
        }
        v_said = rt::str(&{ let o601 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o601) { o601 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_user.clone(), V::None, V::Bool(false)])?) || rt::truthy(&crate::compose::badnews::reads_as_sudden_loss(&[v_user.clone()])?)) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool({ let mut r602 = false;
        'g602: for x603 in rt::iter(&rt::add(&rt::g(crate::compose::loss::n::G_POOLS), &V::tuple(vec![rt::g(crate::compose::fallback::n::G_SUDDEN_LOSS)]))?)? {
        let v_pool = x603;
        if rt::contains(&v_pool, &v_said)? { r602 = true; break 'g602; }
        }
r602 }));
    }
    return Ok(V::Bool(false));
}
static SIG__grieving: rt::Sig = rt::Sig { name: "_grieving", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the line has a real answer of its own, so a careful question would be worse.
///
/// "My daughter refuses to go into school some mornings" is answered by naming the one who can
/// act on it - the school office or a head of year - and "how long has that been going on with
/// your daughter?" answers nothing next to it. Same for a line the knowledge base knows: the
/// question is for a line nothing else can take.
pub fn _better_answer_exists(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let r604: Result<(), rt::Exc> = 't604: {
        if !rt::is_none(&rt::tr!('t604, crate::knowledge::lookup::find(&[rt::tr!('t604, crate::understanding::understand(&[v_clean.clone(), v_memory.clone()])), V::None, V::None, V::Bool(false)]))) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t604, crate::compose::fallback::who_settles(&[v_clean.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e604) = r604 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__better_answer_exists: rt::Sig = rt::Sig { name: "_better_answer_exists", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line, once the person's own name is taken out, is still about the user.
///
/// "my mum keeps asking when im having kids and it winds me up" is the person's own annoyance
/// with their mother, not a report that something is wrong with her; "my daughter wont tell me
/// whats wrong" is about the two of them, not her health. The careful question ("how long has
/// that been going on with your mum?") is for a line that is only about them.
pub fn _still_about_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[rt::method(&rt::g(n::G_WHO_SAID), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?], &[])?)));
}
static SIG__still_about_me: rt::Sig = rt::Sig { name: "_still_about_me", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True unless the reading says the line's word of mood belongs to a thing.
///
/// "low heat", "my phone battery is low" and "turn the heat down" name a state of an object,
/// so a kind word about how someone feels would answer a question nobody asked.
pub fn _about_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!(rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 247 /* state_owner */))?, "thing"))));
}
static SIG__about_the_person: rt::Sig = rt::Sig { name: "_about_the_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports the person's own broken night, so they are short of sleep.
pub fn _my_night(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::b(B::re_sub, &[rt::k(K + 322 /* \\s+ */).clone(), rt::k(K + 20 /*   */).clone(), rt::lower(&rt::str(&{ let o605 = v_clean.clone(); if rt::truthy(&o605) { o605 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_MY_NIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_MY_NIGHT), "search", &[v_text.clone()], &[])?)));
}
static SIG__my_night: rt::Sig = rt::Sig { name: "_my_night", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The kind of daily-life thing the person says they cannot do, or None.
///
/// "i can't get out of bed in the mornings" -> "mornings"; "i can't sleep" -> "sleep";
/// "i can't face going to work today" -> "work". None when the line is not a first-person
/// inability, is an idiom ("can't wait"), names a thing to fix or a reason ("can't eat
/// gluten", "can't work out my tax"), belongs to safety, or names a death - now or earlier
/// in the conversation, which owns the turn.
pub fn _stuck(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_pattern = V::Undef;
    if (!(rt::truthy(&rt::method(&rt::g(n::G_CANT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_OPENING), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ITS_BEEN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::knowledge::lookup::the_body_is_short_of_sleep(&[v_clean.clone()])?)) || rt::truthy(&rt::method(&rt::g(n::G_STUCK_SAFETY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_STUCK_IDIOM), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STUCK_REASON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STUCK_SELF), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_doing_something_to_a_thing(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STUCK_FIXABLE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_STUCK_LOSS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::said_loss(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::knowledge::lookup::the_body_is_short_of_sleep(&[v_clean.clone()])?) && !(rt::truthy(&rt::method(&rt::g(n::G_CANT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_OPENING), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ITS_BEEN), "search", &[v_clean.clone()], &[])?))) {
        return Ok(rt::k(K + 314 /* sleep */).clone());
    }
    'l607: for x606 in rt::iter(&rt::g(n::G_STUCK))? {
        let w608 = x606;
        let u608 = rt::unpack(&w608, 2)?;
        v_name = u608[0].clone();
        v_patterns = u608[1].clone();
        if (rt::eq_str(&v_name, "work") && rt::truthy(&rt::method(&rt::g(n::G_STUCK_OBJECT), "search", &[v_clean.clone()], &[])?)) {
            continue 'l607;
        }
        'l610: for x609 in rt::iter(&v_patterns)? {
            v_pattern = x609;
            if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_clean.clone()], &[])?) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__stuck: rt::Sig = rt::Sig { name: "_stuck", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the feeling word names a kind of thing rather than naming a mood.
///
/// Read only where the word ends the phrase and a determiner stands in front of it: "a labrador
/// cross", "a cross between the two", "the cross breed". "hes a bit cross" keeps its mood,
/// because "bit" is how much of it there is.
pub fn _names_a_kind_of_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_between = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_articles = V::Undef;
    let mut v_articles_at = V::Undef;
    let mut v_of_the_kind = V::Undef;
    if rt::truthy(&rt::strip(&rt::method(&v_after, "strip", &[rt::k(K + 324 /*  .,!?;: */).clone()], &[])?)?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l611: Vec<V> = Vec::new();
    for x612 in rt::iter(&rt::split(&rt::str(&{ let o613 = v_between.clone(); if rt::truthy(&o613) { o613 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x612;
    l611.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?)?);
    }
l611 });
    v_words = V::list({ let mut l614: Vec<V> = Vec::new();
    for x615 in rt::iter(&v_words)? {
    let v_word = x615;
    if !rt::truthy(&v_word) { continue; }
    l614.push(v_word.clone());
    }
l614 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_articles = rt::k(K + 33).clone();
    if rt::contains(&v_articles, &rt::index(&v_words, &V::Int(-1))?)? {
        return Ok(V::Bool(true));
    }
    v_articles_at = V::list({ let mut l616: Vec<V> = Vec::new();
    for x617 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u618 = rt::unpack(&x617, 2)?;
    let v_index = u618[0].clone();
    let v_word = u618[1].clone();
    if !rt::contains(&v_articles, &v_word)? { continue; }
    l616.push(v_index.clone());
    }
l616 });
    if !rt::truthy(&v_articles_at) {
        return Ok(V::Bool(false));
    }
    v_of_the_kind = rt::slice(&v_words, &rt::add(&rt::index(&v_articles_at, &V::Int(-1))?, &V::Int(1))?, &V::None, &V::None)?;
    if { let mut r619 = false;
    'g619: for x620 in rt::iter(&v_of_the_kind)? {
    let v_word = x620;
    if rt::contains(&rt::g(n::G_HOW_MUCH_OF_IT), &v_word)? { r619 = true; break 'g619; }
    }
r619 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&v_of_the_kind)));
}
static SIG__names_a_kind_of_thing: rt::Sig = rt::Sig { name: "_names_a_kind_of_thing", params: &["between", "after"], positional: 2, vararg: false, kwarg: false };

/// True when the last few lines named more than one person, so a bare "they" has one.
pub fn _recent_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&{ let o622 = v_memory.clone(); if rt::truthy(&o622) { o622 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::join(rt::k(K + 20 /*   */), { let mut l623: Vec<V> = Vec::new();
    for x624 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x624;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l623.push(rt::lower(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 7 /* user */).clone(), rt::k(K + 0 /*  */).clone()], &[])?))?);
    }
l623 })?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if { let mut r625 = false;
    'g625: for x626 in rt::iter(&rt::g(n::G_PLURAL_WORDS))? {
    let v_word = x626;
    if rt::contains(&rt::split(&v_said)?, &v_word)? { r625 = true; break 'g625; }
    }
r625 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_JOINED_PERSON), "search", &[v_said.clone()], &[])?)));
}
static SIG__recent_plural: rt::Sig = rt::Sig { name: "_recent_plural", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (her, her, False), (him, his, False) or (them, their, True): whose feeling it is.
///
/// The flag is plural, because "the kids are exhausted" needs "off their plates", not "for one
/// person, off her plate".
pub fn _pronouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&v_word)?;
    if rt::contains(&rt::g(n::G_PLURAL_WORDS), &v_word)? {
        return Ok(rt::k(K + 325).clone());
    }
    if rt::contains(&rt::g(n::G_SHE_WORDS), &v_word)? {
        return Ok(rt::k(K + 326).clone());
    }
    if rt::contains(&rt::g(n::G_HE_WORDS), &v_word)? {
        return Ok(rt::k(K + 327).clone());
    }
    return Ok(rt::k(K + 325).clone());
}
static SIG__pronouns: rt::Sig = rt::Sig { name: "_pronouns", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// (feeling, person) when the line is about how someone else feels, else None.
///
/// "my wife is really tired" and "she's been low" are about her, so the reply must not tell
/// the user to rest. The self check keeps "my mum is in hospital and i'm worried" as the
/// user's own worry.
pub fn _other_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_be_verb = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_fed = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pronouns = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_between = V::Undef;
    let mut v_glue = V::Undef;
    let mut v_their_verb = V::Undef;
    let mut v_after = V::Undef;
    let mut v_caused = V::Undef;
    let mut v_joined = V::Undef;
    v_body = rt::b(B::re_sub, &[rt::k(K + 328).clone(), rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])?;
    v_asked = rt::strip(&rt::method(&rt::g(n::G__A_HELP_ASK_AT_END), "sub", &[rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])?)?;
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) && rt::eq(&v_asked, &v_clean)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OTHER_STOP), "search", &[v_body.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_QUESTION), "search", &[v_asked.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CRY_WOLF), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_be_verb = V::Bool(false);
    v_match = rt::method(&rt::g(n::G_OTHER_PERSON), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p627_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        let p627_1 = rt::method(&v_match, "end", &[], &[])?;
        v_word = p627_0;
        v_start = p627_1;
    } else {
        v_match = rt::method(&rt::g(n::G_OTHER_PRONOUN), "match", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
        v_pronoun = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
        let p628_0 = rt::method(&rt::index(&rt::method(&v_pronoun, "split", &[rt::k(K + 37 /* ' */).clone()], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?;
        let p628_1 = rt::method(&v_match, "end", &[], &[])?;
        v_word = p628_0;
        v_start = p628_1;
        if rt::contains(rt::k(K + 330), &rt::lower(&v_word)?)? {
            if !rt::truthy(&self::_recent_plural(&[v_memory.clone()])?) {
                return Ok(V::None);
            }
        }
        v_be_verb = V::Bool((!rt::is_none(&rt::b(B::re_search, &[rt::k(K + 331 /* (?:'s|'re|s|re)$ */).clone(), v_pronoun.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_pronoun)?), &V::Int(2))?));
    }
    v_rest = rt::slice(&v_clean, &v_start, &V::None, &V::None)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 332 /* \\b(?:with|at|about|of|by)\\s+(?:me|us)\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::contains(&rt::g(n::G_SHE_WORDS), &rt::lower(&v_word)?)? && !rt::contains(&rt::g(n::G_HE_WORDS), &rt::lower(&v_word)?)?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 333 /* \\b(she|her|hers)\\b */).clone(), v_rest.clone()], &[])?) {
            v_word = rt::k(K + 311 /* she */).clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 334 /* \\b(he|him|his)\\b */).clone(), v_rest.clone()], &[])?) {
                v_word = rt::k(K + 312 /* he */).clone();
            }
        }
    }
    v_fed = rt::b(B::re_search, &[rt::k(K + 335 /* \\b(?:sick of|done with|had enough of|had it with)\\b\\s*(.*)$ */).clone(), v_rest.clone()], &[])?;
    if rt::truthy(&v_fed) {
        v_thing = self::_the_thing(&[rt::method(&v_fed, "group", &[V::Int(1)], &[])?])?;
        v_pronouns = self::_pronouns(&[v_word.clone()])?;
        if (rt::truthy(&v_thing) && rt::truthy(&self::_thing_that_stays(&[v_thing.clone()])?)) {
            return Ok(V::tuple({ let mut i629: Vec<V> = Vec::new();
i629.push(rt::k(K + 336 /* fedup */).clone());
i629.extend(rt::collect(&v_pronouns)?);
i629.push(v_thing.clone()); i629 }));
        }
        return Ok(V::tuple({ let mut i630: Vec<V> = Vec::new();
i630.push(rt::k(K + 259 /* annoyed */).clone());
i630.extend(rt::collect(&v_pronouns)?); i630 }));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OTHER_BAD_NIGHT), "search", &[v_rest.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 337), &self::_pronouns(&[v_word.clone()])?)?);
    }
    'l632: for x631 in rt::iter(&rt::g(n::G_FEELINGS))? {
        let w633 = x631;
        let u633 = rt::unpack(&w633, 2)?;
        v_name = u633[0].clone();
        v_words = u633[1].clone();
        'l635: for x634 in rt::iter(&v_words)? {
            v_feeling = x634;
            v_hit = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_feeling.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_rest.clone()], &[])?;
            if !rt::truthy(&v_hit) {
                continue 'l635;
            }
            v_between = rt::slice(&v_rest, &V::None, &rt::method(&v_hit, "start", &[], &[])?, &V::None)?;
            if rt::truthy(&self::_names_a_kind_of_thing(&[v_between.clone(), rt::slice(&v_rest, &rt::add(&rt::method(&v_hit, "start", &[], &[])?, &V::int(rt::len(&v_feeling)?))?, &V::None, &V::None)?])?) {
                continue 'l635;
            }
            v_glue = rt::strip(&rt::method(&rt::g(n::G_OTHER_ADVERB), "sub", &[rt::k(K + 0 /*  */).clone(), v_between.clone()], &[])?)?;
            v_their_verb = V::Bool((!rt::truthy(&v_glue) && !rt::truthy(&v_be_verb) && rt::contains(&rt::g(n::G_OTHER_FEELING_VERB), &v_feeling)?));
            if !(rt::truthy(&v_their_verb) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_VERB), "search", &[v_between.clone()], &[])?) || (rt::truthy(&v_be_verb) && !rt::truthy(&v_glue))) {
                continue 'l635;
            }
            if (!rt::truthy(&v_their_verb) && !rt::truthy(&crate::understanding::kinds::cue_about_person(&[v_clean.clone(), v_feeling.clone()])?)) {
                continue 'l635;
            }
            if rt::contains(&rt::g(n::G_WEARS_OTHER_PEOPLE_OUT), &v_feeling)? {
                continue 'l635;
            }
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 338 /* \\b(?:i'm|im|i am|i feel|i've|i have|me|my)\\b */).clone(), v_between.clone()], &[])?) {
                return Ok(V::None);
            }
            if rt::truthy(&rt::method(&rt::g(n::G_OTHER_NEG), "search", &[v_between.clone()], &[])?) {
                continue 'l635;
            }
            v_after = rt::slice(&v_rest, &rt::method(&v_hit, "start", &[], &[])?, &V::None, &V::None)?;
            if rt::truthy(&rt::b(B::re_match, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_feeling.clone()], &[])?)?, rt::k(K + 339 /* \\s+with\\s+(?:me|us|him|her|them)\\b */))?, v_after.clone()], &[])?) {
                return Ok(V::None);
            }
            v_caused = rt::b(B::re_match, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_feeling.clone()], &[])?)?, rt::k(K + 340 /* \\s+(?:of|about|with)\\s+(.+)$ */))?, v_after.clone()], &[])?;
            if rt::truthy(&v_caused) {
                v_thing = self::_the_thing(&[rt::method(&v_caused, "group", &[V::Int(1)], &[])?])?;
                if rt::contains(rt::k(K + 341), &v_feeling)? {
                    v_pronouns = self::_pronouns(&[v_word.clone()])?;
                    if (rt::truthy(&v_thing) && rt::truthy(&self::_thing_that_stays(&[v_thing.clone()])?)) {
                        return Ok(V::tuple({ let mut i636: Vec<V> = Vec::new();
i636.push(rt::k(K + 336 /* fedup */).clone());
i636.extend(rt::collect(&v_pronouns)?);
i636.push(v_thing.clone()); i636 }));
                    }
                    return Ok(V::tuple({ let mut i637: Vec<V> = Vec::new();
i637.push(if rt::eq_str(&v_feeling, "bored") { rt::k(K + 268 /* bored */).clone() } else { rt::k(K + 259 /* annoyed */).clone() });
i637.extend(rt::collect(&v_pronouns)?); i637 }));
                }
                if rt::contains(&rt::g(n::G_ABOUT_REPLIES), &v_name)? {
                    return Ok(V::tuple({ let mut i638: Vec<V> = Vec::new();
i638.push(rt::add(&v_name, rt::k(K + 342 /* _about */))?);
i638.extend(rt::collect(&self::_pronouns(&[v_word.clone()])?)?);
i638.push(v_thing.clone()); i638 }));
                }
                continue 'l635;
            }
            if (rt::eq_str(&v_feeling, "low") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 344 /* \\blow\\s+(?:on|in)\\b */).clone(), v_after.clone()], &[])?)) {
                continue 'l635;
            }
            if (rt::eq_str(&v_feeling, "spent") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 345 /* \\bspent\\s+(?:up|all|it|my|the|every)\\b */).clone(), v_after.clone()], &[])?)) {
                continue 'l635;
            }
            v_joined = rt::slice(&v_clean, &V::None, &rt::add(&v_start, &rt::method(&v_hit, "start", &[], &[])?)?, &V::None)?;
            if rt::truthy(&rt::method(&rt::g(n::G_JOINED_PERSON), "search", &[v_joined.clone()], &[])?) {
                return Ok(V::tuple(vec![v_name.clone(), rt::k(K + 301 /* them */).clone(), rt::k(K + 310 /* their */).clone(), V::Bool(true)]));
            }
            return Ok(V::tuple({ let mut i639: Vec<V> = Vec::new();
i639.push(v_name.clone());
i639.extend(rt::collect(&self::_pronouns(&[v_word.clone()])?)?); i639 }));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ROUGH_DAY), "search", &[v_rest.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 346 /* \\b(?:i'm|im|i am|i feel|i've|i had)\\b */).clone(), v_rest.clone()], &[])?)) {
        return Ok(V::tuple({ let mut i640: Vec<V> = Vec::new();
i640.push(rt::k(K + 269 /* tired */).clone());
i640.extend(rt::collect(&self::_pronouns(&[v_word.clone()])?)?); i640 }));
    }
    return Ok(V::None);
}
static SIG__other_feeling: rt::Sig = rt::Sig { name: "_other_feeling", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing after "of" / "about", on its own: "his job", "the birth", "starting school".
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_phrase = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o641 = v_phrase.clone(); if rt::truthy(&o641) { o641 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 324 /*  .,!?;: */).clone()], &[])?;
    v_phrase = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 347).clone(), v_phrase.clone()], &[])?, &V::Int(0))?)?;
    v_words = rt::split(&v_phrase)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_phrase.clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _thing_that_stays(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THING_THAT_STAYS), "match", &[{ let o642 = v_thing.clone(); if rt::truthy(&o642) { o642 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__thing_that_stays: rt::Sig = rt::Sig { name: "_thing_that_stays", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the line says what the person cannot follow, and it is a thing of theirs.
///
/// "im confused about my medication" names the medication, and the row for it answers (a weekly
/// box from the chemist, filled on a Sunday together); a pool line that asks "which part is
/// clear and which part is foggy?" throws that away. "im confused about it" names nothing, so
/// the pool is the answer.
pub fn _confusion_names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_named = rt::get(&v_understood, rt::k(K + 348 /* keywords */))?;
    if !rt::isa(&v_named, &[B::list]) {
        v_named = { let o643 = rt::get(&v_understood, rt::k(K + 84 /* words */))?; if rt::truthy(&o643) { o643 } else { V::list(vec![]) } };
    }
    'l645: for x644 in rt::iter(&v_named)? {
        v_word = x644;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l645;
        }
        v_word = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 349 /* .,!?;:'\"() */).clone()], &[])?)?;
        if (rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_NOTHING_NAMED), &v_word)? && !rt::contains(&rt::g(n::G_CONFUSION_IDIOM_WORDS), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__confusion_names_a_thing: rt::Sig = rt::Sig { name: "_confusion_names_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The phrase the line used for being fed up: "fed up of" in "im fed up of this flat".
pub fn _fedup_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_hit = V::Undef;
    v_hit = rt::method(&rt::g(n::G_FEDUP_SAID_PHRASE), "match", &[rt::slice(&rt::str(&{ let o646 = v_said.clone(); if rt::truthy(&o646) { o646 } else { rt::k(K + 0 /*  */).clone() } }), &v_at, &V::None, &V::None)?], &[])?;
    return Ok(if rt::truthy(&v_hit) { rt::method(&v_hit, "group", &[V::Int(1)], &[])? } else { rt::k(K + 350 /* tired of */).clone() });
}
static SIG__fedup_phrase: rt::Sig = rt::Sig { name: "_fedup_phrase", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// The thing a fed-up line names, in the second person, or "" when it names none.
pub fn _fed_up_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_hit = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_first = V::Undef;
    v_hit = rt::method(&rt::g(n::G_FED_UP_THING), "search", &[rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o647 = v_clean.clone(); if rt::truthy(&o647) { o647 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_hit) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_tail = rt::method(&rt::index(&rt::method(&rt::g(n::G_FED_UP_STOPS), "split", &[rt::method(&v_hit, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 351 /*  . */).clone()], &[])?;
    if !rt::truthy(&v_tail) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_parts = rt::split(&v_tail)?;
    'l648: loop {
        if !(rt::truthy(&v_parts) && rt::contains(&rt::g(n::G_FED_UP_FILLER), &rt::index(&v_parts, &V::Int(0))?)?) { break 'l648; }
        let _ = rt::method(&v_parts, "pop", &[V::Int(0)], &[])?;
    }
    'l649: loop {
        if !(rt::truthy(&v_parts) && rt::contains(&rt::g(n::G_FED_UP_FILLER), &rt::index(&v_parts, &V::Int(-1))?)?) { break 'l649; }
        let _ = rt::method(&v_parts, "pop", &[], &[])?;
    }
    v_tail = rt::method(rt::k(K + 20 /*   */), "join", &[v_parts.clone()], &[])?;
    if !rt::truthy(&v_tail) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_owner = rt::b(B::re_match, &[rt::k(K + 352 /* ^(?:my|our)\\b(.*)$ */).clone(), v_tail.clone()], &[])?;
    if (!rt::truthy(&v_owner) && !rt::truthy(&rt::method(&rt::g(n::G_FED_UP_BARE), "match", &[v_tail.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_first = rt::index(&rt::split(&v_tail)?, &V::Int(0))?;
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_tail)? || rt::contains(&rt::g(n::G_NOT_A_THING_FIRST), &v_first)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r650 = true;
    'g650: for x651 in rt::iter(&rt::split(&v_tail)?)? {
    let v_word = x651;
    if !rt::contains(&rt::g(n::G_FED_UP_THIN), &v_word)? { r650 = false; break 'g650; }
    }
r650 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&v_owner) {
        v_tail = rt::add(rt::k(K + 353 /* your */), &rt::method(&v_owner, "group", &[V::Int(1)], &[])?)?;
    }
    return Ok(rt::method(&rt::g(n::G_SECOND_PERSON_RE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(rt::index(&rt::g(n::G_SECOND_PERSON), &rt::method(&v_hit, "group", &[V::Int(1)], &[])?)?)
}) }, v_tail.clone()], &[])?);
}
static SIG__fed_up_with: rt::Sig = rt::Sig { name: "_fed_up_with", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The age of the one young child this chat has been told about, or None.
///
/// "my son is 4" then "he just cries all the time": the reply about him has to be about a small
/// child, not about an adult's low patch. Only a chat with one person in it counts, because with
/// two there is no telling which of them the pronoun means, and the reader that gave us the
/// pronoun is the one that knows.
pub fn _the_small_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_others = V::Undef;
    let mut v_age = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_others = V::list({ let mut l652: Vec<V> = Vec::new();
    for x653 in rt::iter(&{ let o654 = rt::get(&v_memory, rt::k(K + 354 /* others */))?; if rt::truthy(&o654) { o654 } else { V::list(vec![]) } })? {
    let v_entry = x653;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    l652.push(v_entry.clone());
    }
l652 });
    if !rt::eq(&V::int(rt::len(&v_others)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_age = rt::get(&rt::index(&v_others, &V::Int(0))?, rt::k(K + 355 /* age */))?;
    if (rt::isa(&v_age, &[B::int]) && { let c655_0 = V::Int(0); let c655_1 = v_age.clone(); rt::lt(&c655_0, &c655_1)? && { let c655_2 = V::Int(9); rt::lt(&c655_1, &c655_2)? } }) {
        return Ok(v_age.clone());
    }
    return Ok(V::None);
}
static SIG__the_small_child: rt::Sig = rt::Sig { name: "_the_small_child", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _someone_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_feeling = a[1].clone();
    let mut v_obj = a[2].clone();
    let mut v_poss = a[3].clone();
    let mut v_plural = a[4].clone();
    let mut v_thing = a[5].clone();
    let mut v_said = a[6].clone();
    let mut v_values = V::Undef;
    let mut v_fed = V::Undef;
    let mut v_options = V::Undef;
    v_values = { let mut d656 = rt::Dict::default();
rt::dict_put(&mut d656, rt::k(K + 356 /* obj */).clone(), v_obj.clone())?;
rt::dict_put(&mut d656, rt::k(K + 357 /* poss */).clone(), v_poss.clone())?;
rt::dict_put(&mut d656, rt::k(K + 358 /* plate */).clone(), if rt::truthy(&v_plural) { rt::k(K + 359 /* plates */).clone() } else { rt::k(K + 358 /* plate */).clone() })?;
rt::dict_put(&mut d656, rt::k(K + 360 /* target */).clone(), if rt::truthy(&v_plural) { rt::k(K + 361 /* to carry */).clone() } else { rt::k(K + 362 /* for one person to be carrying */).clone() })?;
rt::dict_put(&mut d656, rt::k(K + 321 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d656, rt::k(K + 363 /* subj */).clone(), rt::method(&{ let mut d657 = rt::Dict::default();
rt::dict_put(&mut d657, rt::k(K + 307 /* her */).clone(), rt::k(K + 311 /* she */).clone())?;
rt::dict_put(&mut d657, rt::k(K + 308 /* him */).clone(), rt::k(K + 312 /* he */).clone())?;
V::dict(d657) }, "get", &[v_obj.clone(), rt::k(K + 305 /* they */).clone()], &[])?)?;
V::dict(d656) };
    let w658 = if !rt::eq_str(&rt::index(&v_values, rt::k(K + 363 /* subj */))?, "they") { rt::k(K + 32 /* is */).clone() } else { rt::k(K + 364 /* are */).clone() };
    rt::set_index(&v_values, rt::k(K + 365 /* subj_is */), w658)?;
    let w659 = if !rt::eq_str(&rt::index(&v_values, rt::k(K + 363 /* subj */))?, "they") { rt::k(K + 366 /* Is */).clone() } else { rt::k(K + 367 /* Are */).clone() };
    rt::set_index(&v_values, rt::k(K + 368 /* Subj_is */), w659)?;
    let w660 = if !rt::eq_str(&rt::index(&v_values, rt::k(K + 363 /* subj */))?, "they") { rt::k(K + 369 /* does */).clone() } else { rt::k(K + 231 /* do */).clone() };
    rt::set_index(&v_values, rt::k(K + 370 /* subj_does */), w660)?;
    let w661 = if !rt::eq_str(&rt::index(&v_values, rt::k(K + 363 /* subj */))?, "they") { rt::k(K + 371 /* Has */).clone() } else { rt::k(K + 372 /* Have */).clone() };
    rt::set_index(&v_values, rt::k(K + 373 /* Subj_has */), w661)?;
    if (rt::eq_str(&v_feeling, "sad") && rt::truthy(&self::_the_small_child(&[v_memory.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_OTHER_REPLIES_SMALL_CHILD)], &[])?, v_memory.clone(), v_said.clone()])?);
    }
    if rt::eq_str(&v_feeling, "fedup") {
        v_fed = rt::b(B::re_search, &[rt::k(K + 374).clone(), { let o662 = v_said.clone(); if rt::truthy(&o662) { o662 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
        let w663 = rt::method(&rt::g(n::G_FEDUP_LEAD), "get", &[if rt::truthy(&v_fed) { rt::method(&v_fed, "group", &[V::Int(1)], &[])? } else { rt::k(K + 375 /* fed up */).clone() }, rt::k(K + 376 /* Being fed up with */).clone()], &[])?;
        rt::set_index(&v_values, rt::k(K + 377 /* lead */), w663)?;
        if rt::truthy(&rt::method(&{ let o664 = v_thing.clone(); if rt::truthy(&o664) { o664 } else { rt::k(K + 0 /*  */).clone() } }, "startswith", &[rt::k(K + 378).clone()], &[])?) {
            v_options = rt::b(B::list, &[rt::g(n::G_FEDUP_GERUND_SAFE)], &[])?;
        } else {
            v_options = rt::b(B::list, &[rt::g(n::G_FEDUP_REPLIES)], &[])?;
        }
        v_options = V::list({ let mut l665: Vec<V> = Vec::new();
        for x666 in rt::iter(&v_options)? {
        let v_option = x666;
        l665.push(rt::method(&v_option, "format", &[], &{ let mut w667: Vec<(&'static str, V)> = Vec::new(); w667.extend(rt::keywords(&v_values)?); w667 })?);
        }
l665 });
    } else {
        if rt::truthy(&rt::method(&v_feeling, "endswith", &[rt::k(K + 342 /* _about */).clone()], &[])?) {
            v_options = V::list({ let mut l668: Vec<V> = Vec::new();
            for x669 in rt::iter(&{ let o670 = rt::get(&rt::g(n::G_ABOUT_REPLIES), &rt::slice(&v_feeling, &V::None, &V::Int(-6), &V::None)?)?; if rt::truthy(&o670) { o670 } else { rt::g(n::G_GENERIC_OTHER_REPLIES) } })? {
            let v_option = x669;
            l668.push(rt::method(&v_option, "format", &[], &{ let mut w671: Vec<(&'static str, V)> = Vec::new(); w671.extend(rt::keywords(&v_values)?); w671 })?);
            }
l668 });
        } else {
            v_options = V::list({ let mut l672: Vec<V> = Vec::new();
            for x673 in rt::iter(&{ let o674 = rt::get(&rt::g(n::G_OTHER_REPLIES), &v_feeling)?; if rt::truthy(&o674) { o674 } else { rt::g(n::G_GENERIC_OTHER_REPLIES) } })? {
            let v_option = x673;
            l672.push(rt::method(&v_option, "format", &[], &{ let mut w675: Vec<(&'static str, V)> = Vec::new(); w675.extend(rt::keywords(&v_values)?); w675 })?);
            }
l672 });
        }
    }
    return Ok(rt::method(&crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "replace", &[rt::k(K + 379 /*    */).clone(), rt::k(K + 20 /*   */).clone()], &[])?);
}
static SIG__someone_reply: rt::Sig = rt::Sig { name: "_someone_reply", params: &["memory", "feeling", "obj", "poss", "plural", "thing", "said"], positional: 7, vararg: false, kwarg: false };

pub fn _last_was_joke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o676 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o676) { o676 } else { V::list(vec![]) } };
    if (!rt::truthy(&v_turns) || !rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 6 /* module */))?, "chat")) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::bit_or(&rt::b(B::set, &[rt::method(&rt::g(n::G_JOKES), "values", &[], &[])?], &[])?, &rt::b(B::set, &[rt::g(n::G_SHORT_JOKES)], &[])?)?, &rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?)?));
}
static SIG__last_was_joke: rt::Sig = rt::Sig { name: "_last_was_joke", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The phrase without what follows its place: "cork last year" is Cork.
///
/// Each tail is applied to the end of what is left, so "leeds at the moment" and "leeds
/// originally, but i live in bristol now" both come down to the name.
pub fn _drop_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_changed = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_shorter = V::Undef;
    v_phrase = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&{ let o677 = v_phrase.clone(); if rt::truthy(&o677) { o677 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    v_changed = V::Bool(true);
    'l678: loop {
        if !(rt::truthy(&v_phrase) && rt::truthy(&v_changed)) { break 'l678; }
        v_changed = V::Bool(false);
        'l680: for x679 in rt::iter(&rt::g(n::G_PLACE_TAIL))? {
            v_tail = x679;
            v_shorter = rt::method(&rt::method(&v_tail, "sub", &[rt::k(K + 0 /*  */).clone(), v_phrase.clone()], &[])?, "strip", &[rt::k(K + 381 /*  ,.;:-' */).clone()], &[])?;
            if !rt::eq(&v_shorter, &v_phrase) {
                let p681_0 = v_shorter.clone();
                let p681_1 = V::Bool(true);
                v_phrase = p681_0;
                v_changed = p681_1;
            }
        }
    }
    return Ok(rt::b(B::re_sub, &[rt::k(K + 382 /* \\s+(?:in|to|at|near|from|of|on)\\s*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_phrase.clone()], &[])?);
}
static SIG__drop_tail: rt::Sig = rt::Sig { name: "_drop_tail", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The place in what they said: "leeds with my two kids" is Leeds, and "a small flat in
/// manchester" is Manchester, not a small flat in Manchester.
pub fn _place_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_inner = V::Undef;
    v_phrase = self::_drop_tail(&[v_phrase.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PLACE_TIME_OPENS), "match", &[rt::method(&v_phrase, "strip", &[rt::k(K + 381 /*  ,.;:-' */).clone()], &[])?], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_phrase = rt::method(&crate::memory::facts::take_back_cut(&[v_phrase.clone()])?, "strip", &[rt::k(K + 381 /*  ,.;:-' */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PLACE_THING_OPENS), "match", &[v_phrase.clone()], &[])?) {
        v_inner = rt::method(&rt::g(n::G_PLACE_LAST), "match", &[v_phrase.clone()], &[])?;
        if rt::truthy(&v_inner) {
            v_phrase = self::_drop_tail(&[rt::method(&v_inner, "group", &[V::Int(1)], &[])?])?;
        }
    } else {
        v_phrase = rt::method(&rt::method(&rt::g(n::G_PLACE_TIME), "sub", &[rt::k(K + 0 /*  */).clone(), v_phrase.clone()], &[])?, "strip", &[rt::k(K + 381 /*  ,.;:-' */).clone()], &[])?;
    }
    if rt::contains(rt::k(K + 383), &rt::lower(&rt::method(&v_phrase, "strip", &[rt::k(K + 381 /*  ,.;:-' */).clone()], &[])?)?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PLACE_NOBODY), "match", &[v_phrase.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&v_phrase) || { let mut r682 = false;
    'g682: for x683 in rt::iter(&v_phrase)? {
    let v_char = x683;
    if rt::truthy(&rt::method(&v_char, "isdigit", &[], &[])?) { r682 = true; break 'g682; }
    }
r682 }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_phrase)?)?), &rt::g(n::G_PLACE_MOST))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G_PLACE_IDIOM), &rt::lower(&rt::index(&rt::split(&v_phrase)?, &V::Int(0))?)?)? || rt::contains(&rt::g(n::G_PLACE_IDIOM), &rt::lower(&v_phrase)?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_PLACE_POINTS), &rt::lower(&v_phrase)?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_phrase.clone());
}
static SIG__place_of: rt::Sig = rt::Sig { name: "_place_of", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Capitalise a place name: "new york" -> "New York", but "a small flat" -> "A small flat".
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_small = V::Undef;
    v_words = rt::split(&v_phrase)?;
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_COUNTRY_CAPS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(rt::add(&rt::index(&rt::g(n::G_COUNTRY_CAPS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?, &rt::slice(&v_phrase, &V::int(rt::len(&rt::index(&v_words, &V::Int(0))?)?), &V::None, &V::None)?)?);
    }
    if (rt::truthy(&v_words) && rt::eq_str(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "the")) {
        v_rest = rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?;
        if rt::contains(&rt::g(n::G_ARTICLE_PLACES), &rt::lower(&v_rest)?)? {
            return Ok(rt::add(rt::k(K + 385 /* The  */), &self::_tidy(&[v_rest.clone()])?)?);
        }
        return Ok(rt::add(rt::k(K + 386 /* The */), &if rt::truthy(&v_rest) { rt::add(rt::k(K + 20 /*   */), &v_rest)? } else { rt::k(K + 0 /*  */).clone() })?);
    }
    if (rt::truthy(&v_words) && rt::contains(rt::k(K + 387), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?, &if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::add(rt::k(K + 20 /*   */), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? } else { rt::k(K + 0 /*  */).clone() })?);
    }
    v_small = rt::const_set(rt::k(K + 388), true);
    return Ok(rt::join(rt::k(K + 20 /*   */), { let mut l684: Vec<V> = Vec::new();
    for x685 in rt::iter(&v_words)? {
    let v_w = x685;
    l684.push(if rt::contains(&v_small, &v_w)? { v_w.clone() } else { rt::add(&rt::method(&rt::slice(&v_w, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_w, &V::Int(1), &V::None, &V::None)?)? });
    }
l684 })?);
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Small numbers the way people say them: [4, 7] -> "four and seven".
pub fn _numbers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_values = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l686: Vec<V> = Vec::new();
    for x687 in rt::iter(&v_values)? {
    let v_value = x687;
    l686.push(rt::method(&rt::g(crate::memory::facts::n::G_KID_NUMBER_WORDS), "get", &[rt::b(B::int, &[v_value.clone()], &[])?, rt::str(&v_value)], &[])?);
    }
l686 });
    if rt::le(&V::int(rt::len(&v_words)?), &V::Int(1))? {
        return Ok(rt::method(rt::k(K + 0 /*  */), "join", &[v_words.clone()], &[])?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 389 /* ,  */), "join", &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 46 /*  and  */))?, &rt::index(&v_words, &V::Int(-1))?)?);
}
static SIG__numbers: rt::Sig = rt::Sig { name: "_numbers", params: &["values"], positional: 1, vararg: false, kwarg: false };

/// A place as the pools say it: {X} opens a sentence, {x} sits inside one.
///
/// A name keeps its capitals inside a sentence ("Back from Portugal", "Shame about Rome"), and a
/// name that carries "the" loses it in the middle ("Back from the US"), because "Back from The US"
/// is how a heading reads, not a sentence.
pub fn _place_values(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_inside = V::Undef;
    v_words = rt::split(&v_named)?;
    if (rt::truthy(&v_words) && rt::truthy(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::contains(rt::k(K + 36), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        v_inside = rt::add(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, &if rt::truthy(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?) { rt::add(rt::k(K + 20 /*   */), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? } else { rt::k(K + 0 /*  */).clone() })?;
    } else {
        v_inside = v_named.clone();
    }
    return Ok({ let mut d688 = rt::Dict::default();
rt::dict_put(&mut d688, rt::k(K + 390 /* X */).clone(), v_named.clone())?;
rt::dict_put(&mut d688, rt::k(K + 391 /* x */).clone(), v_inside.clone())?;
V::dict(d688) });
}
static SIG__place_values: rt::Sig = rt::Sig { name: "_place_values", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// One wording of a reply kind, rotating and never repeating the last few replies.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_values = a[2].clone();
    let mut v_opening = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_options = V::Undef;
    if !rt::truthy(&self::_mid_chat(&[v_memory.clone()])?) {
        v_opening = rt::get(&rt::g(n::G_FIRST_LINE_POOL), &v_kind)?;
        if rt::truthy(&v_opening) {
            return Ok(self::_reply(&[v_opening.clone(), v_memory.clone(), V::None, rt::default(n::G__reply, 3)])?);
        }
        v_fresh = V::list({ let mut l689: Vec<V> = Vec::new();
        for x690 in rt::iter(&rt::index(&rt::g(n::G_NEWS_REPLIES), &v_kind)?)? {
        let v_o = x690;
        if !!rt::truthy(&crate::compose::onscreen::talks_about_the_conversation(&[v_o.clone()])?) { continue; }
        l689.push(v_o.clone());
        }
l689 });
        if (rt::truthy(&v_fresh) && rt::lt(&V::int(rt::len(&v_fresh)?), &V::int(rt::len(&rt::index(&rt::g(n::G_NEWS_REPLIES), &v_kind)?)?))?) {
            return Ok(crate::compose::pick(&[V::list({ let mut l691: Vec<V> = Vec::new();
            for x692 in rt::iter(&v_fresh)? {
            let v_o = x692;
            l691.push(rt::method(&v_o, "format", &[], &{ let mut w693: Vec<(&'static str, V)> = Vec::new(); w693.extend(rt::keywords(&v_values)?); w693 })?);
            }
l691 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    }
    if (rt::contains(&rt::g(n::G_CHEER_KINDS), &v_kind)? && rt::truthy(&self::_a_death_just_said(&[v_memory.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_CHEER_IN_LOSS)], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_options = V::list({ let mut l694: Vec<V> = Vec::new();
    for x695 in rt::iter(&rt::index(&rt::g(n::G_NEWS_REPLIES), &v_kind)?)? {
    let v_option = x695;
    l694.push(rt::method(&v_option, "format", &[], &{ let mut w696: Vec<(&'static str, V)> = Vec::new(); w696.extend(rt::keywords(&v_values)?); w696 })?);
    }
l694 });
    if rt::eq_str(&v_kind, "good_news") {
        let _ = self::_note_the_pool(&[v_memory.clone(), v_kind.clone()])?;
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["kind", "memory"], positional: 2, vararg: false, kwarg: true };

/// The cheer for a win, or the question a win from a past year deserves instead.
///
/// The congratulations pool greets news as if it had just arrived, so a line that puts its win in
/// 1998 was congratulated on something twenty years old. It is read here rather than below
/// because this is where the pool is chosen: a module lower down can replace a line, but not one
/// that was never its to give.
pub fn _cheer_or_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_years_back = V::Undef;
    v_years_back = crate::compose::goodnews::reply_for_a_win_from_a_past_year(&[v_flat.clone()])?;
    if rt::truthy(&v_years_back) {
        let _ = self::_note_the_pool(&[v_memory.clone(), rt::k(K + 393 /* good_news_gone_by */).clone()])?;
        return Ok(v_years_back.clone());
    }
    return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 392 /* good_news */).clone(), v_memory.clone()], &[])?);
}
static SIG__cheer_or_the_question: rt::Sig = rt::Sig { name: "_cheer_or_the_question", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// Note which pool the answer came from, for the turn after (`_the_weight_said` says why a
/// note made here is trustworthy). The next turn is read for what was celebrated: a win the
/// person puts in a past year is a memory to ask about, not this morning's news, and which
/// wording of the cheer they got cannot decide that - the pool can.
pub fn _note_the_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    let w698 = { let mut d697 = rt::Dict::default();
rt::dict_put(&mut d697, rt::k(K + 70 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d697, rt::k(K + 148 /* turn */).clone(), if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) })?;
V::dict(d697) };
    rt::set_index(&v_memory, rt::k(K + 153 /* said_kind */), w698)?;
    Ok(V::None)
}
static SIG__note_the_pool: rt::Sig = rt::Sig { name: "_note_the_pool", params: &["memory", "kind"], positional: 2, vararg: false, kwarg: false };

/// The one pet a line has just named ("we named him biscuit"), or None.
///
/// The store keeps the name before this module replies, so the pet already carries it: the
/// line names that pet when the name it gives is the one the only pet now has.
pub fn _just_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_pets = V::Undef;
    let mut v_named = V::Undef;
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    v_pets = V::list({ let mut l699: Vec<V> = Vec::new();
    for x700 in rt::iter(&{ let o701 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 394 /* pets */))?; if rt::truthy(&o701) { o701 } else { V::list(vec![]) } })? {
    let v_pet = x700;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l699.push(v_pet.clone());
    }
l699 });
    v_named = V::list({ let mut l702: Vec<V> = Vec::new();
    for x703 in rt::iter(&v_pets)? {
    let v_pet = x703;
    if !rt::eq(&rt::lower(&rt::str(&{ let o704 = rt::get(&v_pet, rt::k(K + 146 /* name */))?; if rt::truthy(&o704) { o704 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_name)?) { continue; }
    l702.push(v_pet.clone());
    }
l702 });
    return Ok(if rt::truthy(&v_named) { rt::index(&v_named, &V::Int(-1))? } else { V::None });
}
static SIG__just_named: rt::Sig = rt::Sig { name: "_just_named", params: &["memory", "name"], positional: 2, vararg: false, kwarg: false };

/// A pet's name the way it is written: "Mr Whiskers", not "Mr whiskers".
///
/// The line is read in lower case, so a name of two words loses every capital it had: the reply
/// has to put them back, and it cannot know where they were, so it puts one on every word.
pub fn _name_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    v_name = rt::strip(&{ let o705 = v_name.clone(); if rt::truthy(&o705) { o705 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&v_name) && !{ let mut r706 = false;
    'g706: for x707 in rt::iter(&v_name)? {
    let v_char = x707;
    if rt::truthy(&rt::method(&v_char, "isupper", &[], &[])?) { r706 = true; break 'g706; }
    }
r706 }) {
        v_name = rt::join(rt::k(K + 20 /*   */), { let mut l708: Vec<V> = Vec::new();
        for x709 in rt::iter(&rt::split(&v_name)?)? {
        let v_word = x709;
        l708.push(rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?);
        }
l708 })?;
    }
    return Ok(v_name.clone());
}
static SIG__name_said: rt::Sig = rt::Sig { name: "_name_said", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The name given for the pet just mentioned ("a puppy called Sam"), or "".
///
/// Only the words between this pet and the next animal count, so "a dog and a cat called
/// Tom" does not name the dog Tom.
pub fn _pet_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_other = V::Undef;
    let mut v_found = V::Undef;
    let mut v_titled = V::Undef;
    v_rest = rt::slice(&v_flat, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
    v_stop = V::int(rt::len(&v_rest)?);
    'l711: for x710 in rt::iter(&rt::method(&rt::g(n::G_PET_ANY), "finditer", &[v_rest.clone()], &[])?)? {
        v_other = x710;
        v_stop = rt::b(B::min, &[v_stop.clone(), rt::method(&v_other, "start", &[], &[])?], &[])?;
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 395 /* \\b(?:called|named)\\s+(?:([a-z][a-z'-]+)\\s+)?([a-z][a-z'-]+) */).clone(), rt::slice(&v_rest, &V::None, &v_stop, &V::None)?], &[])?;
    if (rt::truthy(&v_found) && rt::truthy(&rt::method(&v_found, "group", &[V::Int(1)], &[])?) && rt::contains(&rt::g(crate::memory::facts::n::G_NOT_A_PRONOUN_NAME), &rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?) {
        return Ok(rt::method(&v_found, "group", &[V::Int(2)], &[])?);
    }
    v_titled = rt::method(&rt::g(crate::memory::facts::n::G_PET_NAME), "search", &[rt::slice(&v_rest, &V::None, &v_stop, &V::None)?], &[])?;
    if rt::truthy(&v_titled) {
        return Ok(crate::memory::facts::_with_title(&[v_titled.clone()])?);
    }
    if rt::truthy(&v_found) {
        return Ok(rt::method(&v_found, "group", &[V::Int(2)], &[])?);
    }
    return Ok({ let o712 = crate::memory::facts::pet_appositive(&[v_flat.clone(), rt::method(&v_match, "start", &[], &[])?])?; if rt::truthy(&o712) { o712 } else { rt::k(K + 0 /*  */).clone() } });
}
static SIG__pet_name: rt::Sig = rt::Sig { name: "_pet_name", params: &["flat", "match"], positional: 2, vararg: false, kwarg: false };

/// Does the line say a question is on its way without asking it yet?
///
/// "got a q abt me boiler", "quick question about my tax", "ive got a q". The reading labels
/// these `question_coming` because nothing has been asked, so there is nothing to answer; the
/// only good reply is room to ask. "Noted! What would be most useful to talk about?" is the
/// wrong shape for a line that has just said what it wants to talk about.
pub fn _question_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&{ let o713 = rt::get(&v_understood, rt::k(K + 71 /* asks */))?; if rt::truthy(&o713) { o713 } else { rt::k(K + 49).clone() } }, rt::k(K + 396 /* question_coming */))?));
}
static SIG__question_coming: rt::Sig = rt::Sig { name: "_question_coming", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the understanding engine already has a subject for this line to be about.
///
/// It works the topic out from the conversation, so "i dont know what to do" on its own reaches
/// nothing and carries no topic, while the same line after "i lost my job on friday" carries
/// work. A line with a topic is answered from the thing it is about, not with the question.
pub fn _the_not_knowing_has_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_topic = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_topic = rt::get(&v_understood, rt::k(K + 145 /* topic */))?;
    if rt::contains(&rt::g(n::G_A_FEELING_SAID), &rt::get(&v_understood, rt::k(K + 397 /* topic_own */))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&v_topic) && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_topic)?)));
}
static SIG__the_not_knowing_has_a_subject: rt::Sig = rt::Sig { name: "_the_not_knowing_has_a_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Presence checks, a pause, coming back, a bid for attention, leaving and getting home.
pub fn _conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_flat = V::Undef;
    let mut v_awake = V::Undef;
    let mut v_chore = V::Undef;
    if rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(8))? {
        return Ok(V::None);
    }
    v_flat = rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
    if rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STUCK_ON_A_FORM), "match", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 398 /* on_a_form */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STUCK_ON_A_THING), "match", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 399 /* on_the_thing */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STUCK_FEELING), "match", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 400 /* a_stuck_feeling */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AT_IT), "match", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 401 /* at_it */).clone(), v_memory.clone()], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__HOW_LONG_AT_IT), "match", &[v_flat.clone()], &[])?) && rt::truthy(&self::_asked_about_the_effort(&[v_memory.clone()])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 402 /* the_long_haul */).clone(), v_memory.clone()], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOST_ONLY), "match", &[v_flat.clone()], &[])?) && !rt::truthy(&self::_the_not_knowing_has_a_subject(&[v_memory.clone()])?) && !rt::truthy(&crate::memory::stuck::_the_answer_gave_a_step(&[v_memory.clone()])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 403 /* lost */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRESENCE), "search", &[v_flat.clone()], &[])?) {
        let _ = rt::import_from(crate::memory::ID, "tried")?;
        if !rt::truthy(&crate::memory::tried::still_going_on(&[v_clean.clone(), v_memory.clone()])?) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 404 /* presence */).clone(), v_memory.clone()], &[])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PAUSE), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 405 /* pause */).clone(), v_memory.clone()], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RETURNED), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AWAY_WORDS), "search", &[v_flat.clone()], &[])?) && rt::truthy(&self::_a_thread_to_come_back_to(&[v_memory.clone()])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 406 /* returned */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BID), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 407 /* bid */).clone(), v_memory.clone()], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOME_AGAIN), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AWAY_WORDS), "search", &[v_flat.clone()], &[])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 408 /* home_again */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LEAVING), "search", &[v_flat.clone()], &[])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 409 /* \\b(?:bed|sleep|sleeping|kip|nap)\\b */).clone(), v_flat.clone()], &[])?) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 410 /* leaving_bed */).clone(), v_memory.clone()], &[])?);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 411 /* leaving */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNDERWAY), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 412 /* underway */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_IN_BED), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 413 /* in_bed */).clone(), v_memory.clone()], &[])?);
    }
    v_awake = rt::method(&rt::g(n::G_AWAKE_SINCE), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_awake) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 414 /* awake */).clone(), v_memory.clone()], &[("when", rt::strip(&rt::method(&v_awake, "group", &[rt::k(K + 415 /* when */).clone()], &[])?)?)])?);
    }
    v_chore = rt::method(&rt::g(n::G_ERRAND), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_chore) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 416 /* chore */).clone(), v_memory.clone()], &[("what", rt::strip(&rt::method(&v_chore, "group", &[rt::k(K + 17 /* what */).clone()], &[])?)?)])?);
    }
    return Ok(V::None);
}
static SIG__conversation: rt::Sig = rt::Sig { name: "_conversation", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether a "i went to the doctor" line is the visit rather than a memory of one.
///
/// A time word settles it. Without one, "i went to the doctor" is still somebody telling you
/// about their day and "i went to the doctors in 2019" is not, so the line is read as the visit
/// when nothing in it puts it back in time and it is said in a handful of words: the long ones
/// are the ones with the story and the year in them.
pub fn _the_visit_was_this_week(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_THIS_WEEK), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_LONG_AGO), "search", &[v_flat.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(8))?)));
}
static SIG__the_visit_was_this_week: rt::Sig = rt::Sig { name: "_the_visit_was_this_week", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// The place or the test as the pools say it: {X} opens a sentence, {x} sits inside one.
///
/// A place takes its article back ("the hospital", "the dentist"), because "Hospital — that is
/// never a fun morning" reads like a heading; a test taken with "my" or "a" does not ("my scan"
/// is "the scan" in a sentence). `{A}` and `{a}` are the article for a diagnosis that needs one.
pub fn _a_thing_of_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_article = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_inside = V::Undef;
    let mut v_first = V::Undef;
    let mut v_vowel = V::Undef;
    v_words = V::list({ let mut l714: Vec<V> = Vec::new();
    for x715 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 322 /* \\s+ */).clone(), rt::strip(&rt::str(&{ let o716 = v_phrase.clone(); if rt::truthy(&o716) { o716 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x715;
    if !rt::truthy(&v_word) { continue; }
    l714.push(v_word.clone());
    }
l714 });
    v_bare = rt::join(rt::k(K + 20 /*   */), { let mut l717: Vec<V> = Vec::new();
    for x718 in rt::iter(&v_words)? {
    let v_word = x718;
    if !!rt::contains(rt::k(K + 36), &rt::lower(&v_word)?)? { continue; }
    l717.push(v_word.clone());
    }
l717 })?;
    v_bare = { let o719 = rt::b(B::re_sub, &[rt::k(K + 418 /* \\bdoctors\\b */).clone(), rt::k(K + 419 /* doctor */).clone(), v_bare.clone()], &[("flags", V::Int(2))])?; if rt::truthy(&o719) { o719 } else { rt::k(K + 417 /* visit */).clone() } };
    if rt::contains(rt::k(K + 420), &rt::b(B::re_sub, &[rt::k(K + 421 /* [^a-z&] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&v_bare)?], &[])?)? {
        return Ok({ let mut d720 = rt::Dict::default();
rt::dict_put(&mut d720, rt::k(K + 390 /* X */).clone(), rt::k(K + 422 /* A&E */).clone())?;
rt::dict_put(&mut d720, rt::k(K + 391 /* x */).clone(), rt::k(K + 422 /* A&E */).clone())?;
rt::dict_put(&mut d720, rt::k(K + 423 /* Xb */).clone(), rt::k(K + 422 /* A&E */).clone())?;
rt::dict_put(&mut d720, rt::k(K + 424 /* xb */).clone(), rt::k(K + 422 /* A&E */).clone())?;
rt::dict_put(&mut d720, rt::k(K + 425 /* A */).clone(), rt::k(K + 426 /* An */).clone())?;
rt::dict_put(&mut d720, rt::k(K + 26 /* a */).clone(), rt::k(K + 427 /* an */).clone())?;
V::dict(d720) });
    }
    v_inside = if rt::truthy(&v_article) { rt::add(rt::k(K + 428 /* the  */), &v_bare)? } else { v_bare.clone() };
    v_first = rt::lower(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?)?;
    v_vowel = { let o721 = V::Bool((rt::contains(rt::k(K + 431 /* aeiouw */), &v_first)? && !rt::truthy(&rt::method(&rt::lower(&v_bare)?, "startswith", &[rt::k(K + 430).clone()], &[])?))); if rt::truthy(&o721) { o721 } else { V::Bool(rt::contains(rt::k(K + 429), &self::_keep_the_letters(&[v_bare.clone()])?)?) } };
    return Ok({ let mut d722 = rt::Dict::default();
rt::dict_put(&mut d722, rt::k(K + 390 /* X */).clone(), self::_keep_the_letters(&[rt::add(&rt::method(&rt::slice(&v_inside, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_inside, &V::Int(1), &V::None, &V::None)?)?])?)?;
rt::dict_put(&mut d722, rt::k(K + 391 /* x */).clone(), self::_keep_the_letters(&[rt::lower(&v_inside)?])?)?;
rt::dict_put(&mut d722, rt::k(K + 423 /* Xb */).clone(), self::_keep_the_letters(&[rt::add(&rt::method(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_bare, &V::Int(1), &V::None, &V::None)?)?])?)?;
rt::dict_put(&mut d722, rt::k(K + 424 /* xb */).clone(), self::_keep_the_letters(&[rt::lower(&v_bare)?])?)?;
rt::dict_put(&mut d722, rt::k(K + 425 /* A */).clone(), if rt::truthy(&v_vowel) { rt::k(K + 426 /* An */).clone() } else { rt::k(K + 425 /* A */).clone() })?;
rt::dict_put(&mut d722, rt::k(K + 26 /* a */).clone(), if rt::truthy(&v_vowel) { rt::k(K + 427 /* an */).clone() } else { rt::k(K + 26 /* a */).clone() })?;
V::dict(d722) });
}
static SIG__a_thing_of_care: rt::Sig = rt::Sig { name: "_a_thing_of_care", params: &["phrase", "article"], positional: 2, vararg: false, kwarg: false };

/// Whether the last word of the phrase is a plural: "scan results" and "bloods" are.
pub fn _ends_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_word = V::Undef;
    v_word = if rt::truthy(&rt::split(&rt::str(&{ let o723 = v_phrase.clone(); if rt::truthy(&o723) { o723 } else { rt::k(K + 0 /*  */).clone() } }))?) { rt::lower(&rt::index(&rt::split(&rt::str(&{ let o724 = v_phrase.clone(); if rt::truthy(&o724) { o724 } else { rt::k(K + 0 /*  */).clone() } }))?, &V::Int(-1))?)? } else { rt::k(K + 0 /*  */).clone() };
    return Ok({ let o725 = rt::method(&v_word, "endswith", &[rt::k(K + 329 /* s */).clone()], &[])?; if !rt::truthy(&o725) { o725 } else { V::Bool(!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 432).clone()], &[])?)) } });
}
static SIG__ends_plural: rt::Sig = rt::Sig { name: "_ends_plural", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// A scan or a test named by its letters keeps them: "i had an mri" is the MRI, not the mri.
pub fn _keep_the_letters(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_letters = V::Undef;
    'l727: for x726 in rt::iter(&rt::method(&rt::g(n::G_INITIALISMS), "items", &[], &[])?)? {
        let w728 = x726;
        let u728 = rt::unpack(&w728, 2)?;
        v_word = u728[0].clone();
        v_letters = u728[1].clone();
        v_text = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 73 /* \\b */))?, v_letters.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    }
    return Ok(v_text.clone());
}
static SIG__keep_the_letters: rt::Sig = rt::Sig { name: "_keep_the_letters", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when what was put on is the person's own body, not somebody else's, and not a thing.
pub fn _wearer_is_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_found = rt::method(&rt::g(n::G_WEARER), "search", &[v_flat.clone(), rt::sub(&rt::method(&v_match, "end", &[], &[])?, &V::Int(1))?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(true));
    }
    if !rt::eq_str(&rt::lower(&{ let o729 = rt::method(&v_found, "group", &[rt::k(K + 434 /* owner */).clone()], &[])?; if rt::truthy(&o729) { o729 } else { rt::k(K + 0 /*  */).clone() } })?, "my") {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&V::list({ let mut l730: Vec<V> = Vec::new();
    for x731 in rt::iter(&rt::split(&rt::slice(&v_flat, &rt::method(&v_found, "end", &[rt::k(K + 434 /* owner */).clone()], &[])?, &V::None, &V::None)?)?)? {
    let v_word = x731;
    l730.push(rt::method(&v_word, "strip", &[rt::k(K + 435 /* .,!? */).clone()], &[])?);
    }
l730 }), &V::None, &V::Int(2), &V::None)?;
    if (rt::ge(&V::int(rt::len(&v_rest)?), &V::Int(2))? && rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "match", &[rt::b(B::re_sub, &[rt::k(K + 436 /* '?s$ */).clone(), rt::k(K + 0 /*  */).clone(), rt::index(&v_rest, &V::Int(0))?], &[("flags", V::Int(2))])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_A_BODY), &rt::lower(&rt::index(&v_rest, &V::Int(0))?)?)?)));
}
static SIG__wearer_is_themselves: rt::Sig = rt::Sig { name: "_wearer_is_themselves", params: &["flat", "match"], positional: 2, vararg: false, kwarg: false };

/// True when the word after "my" is somebody rather than a body part: "my son", "my mum".
///
/// "they said my son is fine" is a fact about the son, and the reply about a knee that came back
/// fine is about the wrong body. The word is checked against the relation words the store knows,
/// the same list that decides who a line is about, and against the people a line can name.
pub fn _names_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o732 = v_word.clone(); if rt::truthy(&o732) { o732 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_low)? || rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &v_low)? || rt::contains(&rt::g(crate::memory::facts::n::G__BUILT_KIN), &v_low)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "match", &[v_low.clone()], &[])?)));
}
static SIG__names_a_person: rt::Sig = rt::Sig { name: "_names_a_person", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Their own visit, scan, result or diagnosis, answered about that thing, or None.
///
/// The line has to be the person's own: "my mum came out of hospital" is `_about_someone`'s
/// line, and a line that reads as distress is left to the modules that answer distress.
/// Nothing is said that a doctor did not - the reply names what they were told and what to do
/// with it, and never a diagnosis, a dose or a prognosis of the bot's own.
pub fn _own_medical_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_part = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_dx = V::Undef;
    let mut v_visit = V::Undef;
    if rt::truthy(&self::_reads_as_distress(&[{ let o733 = v_clean.clone(); if rt::truthy(&o733) { o733 } else { v_flat.clone() } }])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_PART_FINE), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_part = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o734 = rt::method(&v_match, "group", &[rt::k(K + 437 /* part */).clone()], &[])?; if rt::truthy(&o734) { o734 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if (rt::truthy(&v_part) && rt::le(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::facts::n::G_NOT_A_PRONOUN_NAME), &rt::lower(&v_part)?)? && !rt::truthy(&self::_names_a_person(&[v_part.clone()])?)) {
            v_pool = if (rt::truthy(&rt::method(&rt::g(n::G_REST_WORD), "search", &[v_flat.clone()], &[])?) || rt::contains(&rt::g(n::G_RESTED), &rt::lower(&rt::index(&rt::split(&v_part)?, &V::Int(-1))?)?)?) { rt::k(K + 438 /* med_part_fine */).clone() } else { rt::k(K + 439 /* med_part_fine_result */).clone() };
            return Ok(rt::call(&rt::g(n::G__say), &[v_pool.clone(), v_memory.clone()], &{ let mut w735: Vec<(&'static str, V)> = Vec::new(); w735.extend(rt::keywords(&self::_a_thing_of_care(&[v_part.clone(), V::Bool(false)])?)?); w735 })?);
        }
    }
    v_match = rt::method(&rt::g(n::G_PUT_ON), "search", &[v_flat.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::g(n::G_LONG_AGO), "search", &[v_flat.clone()], &[])?) && rt::truthy(&self::_wearer_is_themselves(&[v_flat.clone(), v_match.clone()])?)) {
        v_thing = rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?;
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G__A_DRESSING), "search", &[v_thing.clone()], &[])?) { rt::k(K + 440 /* med_dressing */).clone() } else { rt::k(K + 441 /* med_wearing */).clone() };
        return Ok(rt::call(&rt::g(n::G__say), &[v_pool.clone(), v_memory.clone()], &{ let mut w736: Vec<(&'static str, V)> = Vec::new(); w736.extend(rt::keywords(&self::_a_thing_of_care(&[v_thing.clone(), V::Bool(true)])?)?); w736 })?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_RESULT_CLEAR), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_thing = rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?;
        v_plural = self::_ends_plural(&[v_thing.clone()])?;
        return Ok(rt::call(&rt::g(n::G__say), &[if rt::truthy(&v_plural) { rt::k(K + 442 /* med_clear_plural */).clone() } else { rt::k(K + 443 /* med_clear */).clone() }, v_memory.clone()], &{ let mut w737: Vec<(&'static str, V)> = Vec::new(); w737.extend(rt::keywords(&self::_a_thing_of_care(&[v_thing.clone(), V::Bool(!rt::truthy(&v_plural))])?)?); w737 })?);
    }
    v_match = rt::method(&rt::g(n::G_DOCTOR_SAID), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_dx = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o738 = rt::method(&v_match, "group", &[rt::k(K + 444 /* dx */).clone()], &[])?; if rt::truthy(&o738) { o738 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 445 /*  .,;! */).clone()], &[])?;
        if (rt::truthy(&v_dx) && !rt::contains(&rt::g(n::G_NOT_A_DIAGNOSIS), &rt::lower(&v_dx)?)? && rt::le(&V::int(rt::len(&rt::split(&v_dx)?)?), &V::Int(3))?) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 446 /* med_diagnosis */).clone(), v_memory.clone()], &{ let mut w739: Vec<(&'static str, V)> = Vec::new(); w739.extend(rt::keywords(&self::_a_thing_of_care(&[v_dx.clone(), V::Bool(false)])?)?); w739 })?);
        }
    }
    v_visit = if rt::truthy(&rt::method(&rt::g(n::G_NIGHT), "search", &[v_flat.clone()], &[])?) { rt::k(K + 447 /* med_visit_night */).clone() } else { rt::k(K + 448 /* med_visit */).clone() };
    v_match = rt::method(&rt::g(n::G_BACK_FROM_CARE), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::call(&rt::g(n::G__say), &[v_visit.clone(), v_memory.clone()], &{ let mut w740: Vec<(&'static str, V)> = Vec::new(); w740.extend(rt::keywords(&self::_a_thing_of_care(&[rt::method(&v_match, "group", &[rt::k(K + 449 /* place */).clone()], &[])?, V::Bool(true)])?)?); w740 })?);
    }
    v_match = rt::method(&rt::g(n::G_WENT_TO_CARE), "search", &[v_flat.clone()], &[])?;
    if (rt::truthy(&v_match) && rt::truthy(&self::_the_visit_was_this_week(&[v_flat.clone()])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[v_visit.clone(), v_memory.clone()], &{ let mut w741: Vec<(&'static str, V)> = Vec::new(); w741.extend(rt::keywords(&self::_a_thing_of_care(&[rt::method(&v_match, "group", &[rt::k(K + 449 /* place */).clone()], &[])?, V::Bool(true)])?)?); w741 })?);
    }
    v_match = rt::method(&rt::g(n::G_WAS_IN_CARE), "search", &[v_flat.clone()], &[])?;
    if (rt::truthy(&v_match) && rt::truthy(&self::_the_visit_was_this_week(&[v_flat.clone()])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[v_visit.clone(), v_memory.clone()], &{ let mut w742: Vec<(&'static str, V)> = Vec::new(); w742.extend(rt::keywords(&self::_a_thing_of_care(&[rt::method(&v_match, "group", &[rt::k(K + 449 /* place */).clone()], &[])?, V::Bool(true)])?)?); w742 })?);
    }
    v_match = rt::method(&rt::g(n::G_TAKEN_OUT), "search", &[v_flat.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::g(n::G_LONG_AGO), "search", &[v_flat.clone()], &[])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 450 /* med_out */).clone(), v_memory.clone()], &{ let mut w743: Vec<(&'static str, V)> = Vec::new(); w743.extend(rt::keywords(&self::_a_thing_of_care(&[rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?, V::Bool(true)])?)?); w743 })?);
    }
    v_match = rt::method(&rt::g(n::G_GOT_RESULTS), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 451 /* med_results */).clone(), v_memory.clone()], &{ let mut w744: Vec<(&'static str, V)> = Vec::new(); w744.extend(rt::keywords(&self::_a_thing_of_care(&[{ let o745 = rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?; if rt::truthy(&o745) { o745 } else { rt::k(K + 452 /* results */).clone() } }, V::Bool(true)])?)?); w744 })?);
    }
    v_match = rt::method(&rt::g(n::G_HAD_A_THING_DONE), "search", &[v_flat.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::g(n::G_LONG_AGO), "search", &[v_flat.clone()], &[])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[v_visit.clone(), v_memory.clone()], &{ let mut w746: Vec<(&'static str, V)> = Vec::new(); w746.extend(rt::keywords(&self::_a_thing_of_care(&[rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?, V::Bool(true)])?)?); w746 })?);
    }
    return Ok(V::None);
}
static SIG__own_medical_news: rt::Sig = rt::Sig { name: "_own_medical_news", params: &["flat", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// A short, warm reply to small news the user just told us, or None.
pub fn _news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_better = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_medical = V::Undef;
    let mut v_role_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_note = V::Undef;
    let mut v_place = V::Undef;
    let mut v_grown = V::Undef;
    let mut v_kids = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kids_word = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_said_ages = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_after = V::Undef;
    let mut v_named = V::Undef;
    let mut v_named_pet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_night = V::Undef;
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !{ let c747_0 = V::Int(1); let c747_1 = V::int(rt::len(&v_tokens)?); rt::le(&c747_0, &c747_1)? && { let c747_2 = V::Int(14); rt::le(&c747_1, &c747_2)? } }) {
        return Ok(V::None);
    }
    v_better = crate::memory::ack::a_person_getting_better(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_better) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_better.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 70 /* kind */))?, "question")) {
        return Ok(V::None);
    }
    v_clean = self::_as_said(&[v_clean.clone(), v_understood.clone()])?;
    if rt::truthy(&crate::compose::loss::reads_as_loss(&[v_clean.clone(), V::None, V::Bool(false)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::loss::lost_thing_to_find(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_flat = rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 37 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
    v_medical = self::_own_medical_news(&[v_flat.clone(), v_memory.clone(), v_clean.clone()])?;
    if rt::truthy(&v_medical) {
        return Ok(v_medical.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WISH_LUCK), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 453 /* wish_luck */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_CONDITION), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RETIRED), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RETIRED_ASKING), "search", &[v_flat.clone()], &[])?)) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 454 /* retired */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OUT_OF_WORK), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 455 /* out_of_work */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&crate::compose::circumstance::reads_as_situation(&[v_flat.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::said_about_me::reads_as_somebody_elses_words(&[v_flat.clone()])?) {
        return Ok(V::None);
    }
    v_role_line = rt::method(&rt::g(n::G_AGE_BEFORE_A_ROLE), "sub", &[rt::k(K + 243 /* im  */).clone(), v_flat.clone()], &[("count", V::Int(1))])?;
    v_match = { let o748 = rt::method(&rt::g(n::G_ROLE_WORK), "search", &[v_role_line.clone()], &[])?; if rt::truthy(&o748) { o748 } else { rt::method(&rt::g(n::G_ROLE), "search", &[v_role_line.clone()], &[])? } };
    if rt::truthy(&v_match) {
        v_phrase = crate::memory::facts::no_tone(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if !rt::truthy(&v_phrase) {
            return Ok(V::None);
        }
        v_words = rt::split(&v_phrase)?;
        if !(rt::truthy(&v_words) && { let mut r749 = true;
        'g749: for x750 in rt::iter(&v_words)? {
        let v_w = x750;
        if !!rt::contains(&rt::g(n::G_ROLE_STOP), &v_w)? { r749 = false; break 'g749; }
        }
r749 }) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_ROLE_TO_PEOPLE), "search", &[v_phrase.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_COMPARED_ROLE), "search", &[v_flat.clone()], &[])?) && rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_ROLE)))) {
            return Ok(V::None);
        }
        v_rest = if rt::gt(&rt::getattr(&rt::getattr(&v_match, "re")?, "groups")?, &V::Int(1))? { rt::method(&v_match, "group", &[V::Int(2)], &[])? } else { V::None };
        if rt::truthy(&v_rest) {
            v_rest = self::_place_of(&[v_rest.clone()])?;
        }
        if rt::truthy(&v_rest) {
            v_phrase = { let mut s751 = String::new(); rt::push_str(&mut s751, &v_phrase); s751.push_str(" in "); rt::push_str(&mut s751, &self::_tidy(&[v_rest.clone()])?); V::from(s751) };
            v_words = rt::split(&v_phrase)?;
        }
        if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(5))? && !{ let mut r752 = false;
        'g752: for x753 in rt::iter(&v_words)? {
        let v_w = x753;
        if rt::contains(rt::k(K + 456), &v_w)? { r752 = true; break 'g752; }
        }
r752 }) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 457 /* job */).clone(), v_memory.clone()], &[("x", v_phrase.clone()), ("X", rt::add(&rt::method(&rt::slice(&v_phrase, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_phrase, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_PLACE), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_said = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_note = crate::memory::facts::qualified_by(&[v_clean.clone()])?;
        v_place = self::_place_of(&[if rt::truthy(&v_note) { rt::index(&rt::method(&rt::g(crate::memory::facts::n::G_TAKE_BACK_SPLIT), "split", &[v_said.clone(), V::Int(1)], &[])?, &V::Int(0))? } else { v_said.clone() }])?;
        if (rt::truthy(&v_place) && rt::truthy(&rt::method(&rt::g(n::G_PLACE_SPAN), "match", &[rt::lower(&rt::strip(&v_place)?)?], &[])?)) {
            v_place = rt::k(K + 0 /*  */).clone();
        }
        v_grown = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_GROWN_IN), "search", &[v_flat.clone()], &[])?) && !rt::truthy(&crate::memory::facts::grown_up_in_a_place(&[v_place.clone()])?)));
        if (rt::truthy(&v_note) && rt::truthy(&v_place) && !rt::contains(&rt::bit_or(&rt::g(n::G_PLACE_NONE), &rt::g(n::G_PLACE_POSITION))?, &rt::lower(&v_place)?)? && !rt::truthy(&v_grown)) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 458 /* place_near */).clone(), v_memory.clone()], &[("place", self::_tidy(&[v_place.clone()])?), ("near", v_note.clone())])?);
        }
        if (rt::truthy(&v_place) && !rt::contains(&rt::bit_or(&rt::g(n::G_PLACE_NONE), &rt::g(n::G_PLACE_POSITION))?, &rt::lower(&v_place)?)? && !rt::truthy(&v_grown)) {
            if rt::truthy(&rt::method(&rt::g(n::G_MOVING), "search", &[v_clean.clone()], &[])?) {
                return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 459 /* moving */).clone(), v_memory.clone()], &[("place", self::_tidy(&[v_place.clone()])?)])?);
            }
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 449 /* place */).clone(), v_memory.clone()], &[("place", self::_tidy(&[v_place.clone()])?)])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 460 /* trip */).clone(), v_memory.clone()], &[])?);
    }
    v_kids = crate::memory::facts::kid_count(&[v_flat.clone()])?;
    if rt::truthy(&v_kids) {
        v_word = rt::method(&rt::g(crate::memory::facts::n::G_KID_NUMBER_WORDS), "get", &[v_kids.clone(), rt::str(&v_kids)], &[])?;
        v_kids_word = if rt::eq(&v_kids, &V::Int(1)) { rt::k(K + 461 /* kid */).clone() } else { rt::k(K + 462 /* kids */).clone() };
        v_ages = crate::memory::facts::kid_ages(&[v_flat.clone()])?;
        if (rt::truthy(&v_ages) && rt::eq(&V::int(rt::len(&v_ages)?), &v_kids)) {
            v_said_ages = self::_numbers(&[v_ages.clone()])?;
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 463 /* kids_aged */).clone(), v_memory.clone()], &[("x", rt::add(&rt::add(&rt::add(&rt::add(&v_word, rt::k(K + 20 /*   */))?, &v_kids_word)?, rt::k(K + 389 /* ,  */))?, &v_said_ages)?), ("X", rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 20 /*   */))?, &v_kids_word)?, rt::k(K + 389 /* ,  */))?, &v_said_ages)?)])?);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 462 /* kids */).clone(), v_memory.clone()], &[("x", rt::add(&rt::add(&v_word, rt::k(K + 20 /*   */))?, &v_kids_word)?), ("X", rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 20 /*   */))?, &v_kids_word)?)])?);
    }
    v_match = rt::method(&rt::g(n::G_PET), "search", &[v_flat.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_pet = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_after = rt::method(&rt::g(crate::memory::facts::n::G_AFTER_ANIMAL), "match", &[rt::method(&rt::slice(&v_flat, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(20))?, &V::None)?, "lstrip", &[], &[])?], &[])?;
        if !(rt::truthy(&v_after) && rt::contains(&rt::g(crate::memory::facts::n::G_PET_COMPOUND), &rt::lower(&rt::method(&v_after, "group", &[V::Int(0)], &[])?)?)?) {
            if !rt::truthy(&crate::memory::facts::another_animal(&[v_flat.clone(), v_pet.clone()])?) {
                v_named = self::_pet_name(&[v_flat.clone(), v_match.clone()])?;
                if rt::truthy(&v_named) {
                    return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 464 /* pet_named */).clone(), v_memory.clone()], &[("pet", v_pet.clone()), ("name", self::_name_said(&[v_named.clone()])?)])?);
                }
                return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 465 /* pet */).clone(), v_memory.clone()], &[("pet", v_pet.clone())])?);
            }
        }
    }
    v_named_pet = self::_just_named(&[v_memory.clone(), { let o755 = crate::memory::facts::pet_name_only(&[v_flat.clone(), V::Bool(false)])?; if rt::truthy(&o755) { o755 } else { { let o754 = crate::memory::facts::pet_name_only(&[v_flat.clone(), V::Bool(true)])?; if rt::truthy(&o754) { o754 } else { crate::memory::facts::bare_name(&[v_flat.clone()])? } } } }])?;
    if rt::truthy(&v_named_pet) {
        v_name = self::_tidy(&[rt::index(&v_named_pet, rt::k(K + 146 /* name */))?])?;
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 464 /* pet_named */).clone(), v_memory.clone()], &[("pet", rt::method(&v_named_pet, "get", &[rt::k(K + 466 /* animal */).clone(), rt::k(K + 465 /* pet */).clone()], &[])?), ("name", self::_name_said(&[v_name.clone()])?)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LOST_WEIGHT), "search", &[v_flat.clone()], &[])?) {
        let _ = rt::import_from(crate::memory::ID, "goals")?;
        v_planned = crate::memory::goals::the_loss_that_was_the_plan(&[v_flat.clone(), v_memory.clone()])?;
        if rt::truthy(&v_planned) {
            return Ok(v_planned.clone());
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 467 /* lost_weight */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&self::_a_job_that_went(&[v_flat.clone()])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 468 /* lost_job */).clone(), v_memory.clone()], &[])?);
    }
    'l757: for x756 in rt::iter(&rt::g(n::G_BAD_NEWS))? {
        v_pattern = x756;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 469 /* bad_news */).clone(), v_memory.clone()], &[])?);
        }
    }
    if (!rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_flat.clone()])?) && !rt::truthy(&crate::compose::goodnews::reads_as_a_win_nobody_noticed(&[v_flat.clone()])?) && !rt::truthy(&crate::compose::goodnews::reads_as_a_prize_in_a_message(&[v_flat.clone()])?)) {
        if rt::truthy(&crate::compose::goodnews::reads_as_a_pass(&[v_flat.clone()])?) {
            return Ok(self::_cheer_or_the_question(&[v_flat.clone(), v_memory.clone()])?);
        }
        'l759: for x758 in rt::iter(&rt::g(n::G_GOOD_NEWS))? {
            v_pattern = x758;
            v_match = rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?;
            if (rt::truthy(&v_match) && !rt::truthy(&crate::compose::negated(&[v_flat.clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?, V::Int(3)])?) && !rt::truthy(&crate::compose::doubted(&[v_flat.clone(), V::Int(4)])?)) {
                return Ok(self::_cheer_or_the_question(&[v_flat.clone(), v_memory.clone()])?);
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STATUS), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 470 /* status */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 471 /* \\bnothing (on|to watch)\\b|\\bnothing on (the )?(tv|telly)\\b */).clone(), v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 472 /* nothing_on */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CAME_BACK), "search", &[v_flat.clone()], &[])?) {
        v_trip = self::_told_a_trip(&[v_flat.clone(), v_memory.clone()])?;
        if rt::truthy(&v_trip) {
            return Ok(v_trip.clone());
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 473 /* came_back */).clone(), v_memory.clone()], &[])?);
    }
    v_trip = self::_told_a_trip(&[v_flat.clone(), v_memory.clone()])?;
    if rt::truthy(&v_trip) {
        return Ok(v_trip.clone());
    }
    v_night = self::_night_out(&[v_flat.clone(), v_memory.clone()])?;
    if rt::truthy(&v_night) {
        return Ok(v_night.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JUST_STARTED), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 474 /* just_started */).clone(), v_memory.clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JUST_DONE), "search", &[v_flat.clone()], &[])?) {
        if rt::truthy(&crate::memory::ack::nobody_around(&[rt::lower(&v_flat)?, v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[if rt::truthy(&rt::method(&rt::g(n::G_A_MOVE), "search", &[v_flat.clone()], &[])?) { rt::k(K + 475 /* move_done */).clone() } else { rt::k(K + 476 /* just_done */).clone() }, v_memory.clone()], &[])?);
    }
    return Ok(V::None);
}
static SIG__news: rt::Sig = rt::Sig { name: "_news", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The last word of a thing's name: "a good film" -> "film", "the grand prix" -> "prix".
pub fn _head_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l760: Vec<V> = Vec::new();
    for x761 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 477 /* [^a-z'-]+ */).clone(), rt::lower(&rt::str(&v_phrase))?], &[])?)? {
    let v_word = x761;
    if !rt::truthy(&v_word) { continue; }
    l760.push(v_word.clone());
    }
l760 });
    return Ok(if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(-1))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__head_word: rt::Sig = rt::Sig { name: "_head_word", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The complaint word in a thing's name ("a terrible gig" -> "terrible"), or "".
pub fn _the_poor_describer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_word = V::Undef;
    'l763: for x762 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_phrase))?)?)? {
        v_word = x762;
        if rt::contains(&rt::g(n::G_SAID_POOR), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_poor_describer: rt::Sig = rt::Sig { name: "_the_poor_describer", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The watched thing the line says a verdict about ("the match"), or "" when it names none.
pub fn _the_thing_this_line_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_VERDICT_THING), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?;
    'l765: for x764 in rt::iter(&V::tuple(vec![v_thing.clone(), if rt::truthy(&rt::method(&v_thing, "endswith", &[rt::k(K + 329 /* s */).clone()], &[])?) { rt::slice(&v_thing, &V::None, &V::Int(-1), &V::None)? } else { rt::k(K + 0 /*  */).clone() }]))? {
        v_word = x764;
        if rt::contains(&rt::g(n::G_WATCHED_THINGS), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_thing_this_line_names: rt::Sig = rt::Sig { name: "_the_thing_this_line_names", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A verdict on the place they mentioned last turn ("it was lovely", "it was quiet"), or None.
pub fn _about_the_night_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_seen = V::Undef;
    let mut v_own_thing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_values = V::Undef;
    v_seen = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 478 /* night_out */))? } else { V::None };
    if (!rt::isa(&v_seen, &[B::dict]) || !rt::truthy(&rt::get(&v_seen, rt::k(K + 449 /* place */))?)) {
        return Ok(V::None);
    }
    if !rt::eq(&V::int(rt::len(&{ let o766 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o766) { o766 } else { V::list(vec![]) } })?), &rt::add(&rt::method(&v_seen, "get", &[rt::k(K + 148 /* turn */).clone(), V::Int(-9)], &[])?, &V::Int(1))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !{ let c767_0 = V::Int(1); let c767_1 = V::int(rt::len(&v_tokens)?); rt::le(&c767_0, &c767_1)? && { let c767_2 = V::Int(8); rt::le(&c767_1, &c767_2)? } }) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WENT_TO_SEE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WENT_TO_SEE_COMPANY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WENT_TO), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WENT_TO_COMPANY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_own_thing = self::_the_thing_this_line_names(&[v_clean.clone()])?;
    v_named = if rt::truthy(&v_own_thing) { rt::add(rt::k(K + 428 /* the  */), &v_own_thing)? } else { rt::index(&v_seen, rt::k(K + 449 /* place */))? };
    v_values = self::_place_values(&[v_named.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_VERDICT_WELL), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 479 /* night_out_well */).clone(), v_memory.clone()], &{ let mut w768: Vec<(&'static str, V)> = Vec::new(); w768.extend(rt::keywords(&v_values)?); w768 })?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WENT_BAD_WEATHER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 480 /* night_out_weather */).clone(), v_memory.clone()], &{ let mut w769: Vec<(&'static str, V)> = Vec::new(); w769.extend(rt::keywords(&v_values)?); w769 })?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VERDICT_POOR), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 481 /* night_out_poor */).clone(), v_memory.clone()], &{ let mut w770: Vec<(&'static str, V)> = Vec::new(); w770.extend(rt::keywords(&v_values)?); w770 })?);
    }
    return Ok(V::None);
}
static SIG__about_the_night_out: rt::Sig = rt::Sig { name: "_about_the_night_out", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// A film, a match or a gig they went to and came back from, or None.
///
/// The thing they watched is read back to them, so "we went to see a film last night" gets a
/// question about the film instead of "Thanks for telling me". A line that already says how it
/// went is left to the pool that answers that.
pub fn _saw_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said_how = V::Undef;
    let mut v_named = V::Undef;
    let mut v_poor_describer = V::Undef;
    let mut v_poor = V::Undef;
    v_match = { let o771 = rt::method(&rt::g(n::G_WENT_TO_SEE), "search", &[v_flat.clone()], &[])?; if rt::truthy(&o771) { o771 } else { rt::method(&rt::g(n::G_WENT_TO_SEE_COMPANY), "search", &[v_flat.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
    v_words = V::list({ let mut l772: Vec<V> = Vec::new();
    for x773 in rt::iter(&rt::split(&v_thing)?)? {
    let v_w = x773;
    if !!rt::contains(rt::k(K + 36), &v_w)? { continue; }
    l772.push(v_w.clone());
    }
l772 });
    v_said_how = V::Int(0);
    'l774: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_WATCHED_DESCRIBER), &rt::index(&v_words, &V::Int(0))?)?) { break 'l774; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        let z775 = V::Int(1);
        rt::iadd(&mut v_said_how, &z775)?;
    }
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_WATCHED_THINGS), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_said_how) {
        v_named = self::_tidy(&[rt::join(rt::k(K + 20 /*   */), { let mut l776: Vec<V> = Vec::new();
        for x777 in rt::iter(&rt::split(&v_thing)?)? {
        let v_w = x777;
        if !!rt::contains(&rt::g(n::G_WATCHED_DESCRIBER), &v_w)? { continue; }
        l776.push(v_w.clone());
        }
l776 })?])?;
        if rt::isa(&v_memory, &[B::dict]) {
            let w780 = { let mut d778 = rt::Dict::default();
rt::dict_put(&mut d778, rt::k(K + 449 /* place */).clone(), v_named.clone())?;
rt::dict_put(&mut d778, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o779 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o779) { o779 } else { V::list(vec![]) } })?))?;
V::dict(d778) };
            rt::set_index(&v_memory, rt::k(K + 478 /* night_out */), w780)?;
        }
        v_poor_describer = self::_the_poor_describer(&[v_thing.clone()])?;
        if rt::truthy(&v_poor_describer) {
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 482 /* saw_it_poor */).clone(), v_memory.clone()], &[("p", v_poor_describer.clone()), ("X", v_named.clone()), ("x", rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 483 /* saw_it_told */).clone(), v_memory.clone()], &[("X", v_named.clone()), ("x", rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    v_named = self::_tidy(&[v_thing.clone()])?;
    v_poor = self::_poor_word(&[v_flat.clone()])?;
    if rt::truthy(&v_poor) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 484 /* night_out_poor_said */).clone(), v_memory.clone()], &[("p", v_poor.clone()), ("P", rt::add(&rt::method(&rt::slice(&v_poor, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_poor, &V::Int(1), &V::None, &V::None)?)?), ("X", v_named.clone()), ("x", rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WENT_WRONG), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WENT_WELL), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        let w783 = { let mut d781 = rt::Dict::default();
rt::dict_put(&mut d781, rt::k(K + 449 /* place */).clone(), v_named.clone())?;
rt::dict_put(&mut d781, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o782 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o782) { o782 } else { V::list(vec![]) } })?))?;
V::dict(d781) };
        rt::set_index(&v_memory, rt::k(K + 478 /* night_out */), w783)?;
    }
    return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 485 /* saw_it */).clone(), v_memory.clone()], &[("X", v_named.clone()), ("x", rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__saw_something: rt::Sig = rt::Sig { name: "_saw_something", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The place a trip line names, or "" when it names none the bot can stand behind.
///
/// A city or a country the bot knows is a place it can answer about. So is a name they wrote
/// with a capital ("we went to Cornwall"), and a single word the line gives a time to ("we went
/// to cornwall in august"). A lower-case name the bot cannot place, with an article in front of
/// it, could as easily be the tip as a place, so nothing is guessed at there.
pub fn _trip_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    let mut v_article = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_short = V::Undef;
    v_name = self::_place_of(&[v_phrase.clone()])?;
    if !rt::truthy(&v_name) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::split(&v_name)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_low = V::list({ let mut l784: Vec<V> = Vec::new();
    for x785 in rt::iter(&v_words)? {
    let v_word = x785;
    l784.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 486 /* -'’ */).clone()], &[])?);
    }
l784 });
    if !{ let mut r786 = true;
    'g786: for x787 in rt::iter(&v_low)? {
    let v_word = x787;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { r786 = false; break 'g786; }
    }
r786 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_article = V::Bool(rt::contains(rt::k(K + 36), &rt::index(&v_low, &V::Int(0))?)?);
    v_bare = rt::join(rt::k(K + 20 /*   */), { let mut l788: Vec<V> = Vec::new();
    for x789 in rt::iter(&v_low)? {
    let v_word = x789;
    if !!rt::contains(rt::k(K + 36), &v_word)? { continue; }
    l788.push(v_word.clone());
    }
l788 })?;
    if (rt::contains(&rt::g(n::G_KNOWN_PLACES), &v_bare)? || rt::contains(&rt::g(crate::memory::facts::n::G_COUNTRIES), &v_bare)? || rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &v_bare)?) {
        return Ok(v_name.clone());
    }
    if (rt::truthy(&v_article) && rt::contains(&rt::g(n::G_TRIP_SHORT_COUNTRIES), &v_bare)?) {
        return Ok(v_name.clone());
    }
    v_typed = if rt::isa(&v_memory, &[B::dict]) { rt::str(&{ let o790 = rt::get(&{ let o792 = rt::get(&v_memory, rt::k(K + 60 /* understood */))?; if rt::truthy(&o792) { o792 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 92 /* text */))?; if rt::truthy(&o790) { o790 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    if { let mut r793 = false;
    'g793: for x794 in rt::iter(&rt::split(&v_typed)?)? {
    let v_word = x794;
    if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::contains(&v_low, &rt::lower(&v_word)?)?) { r793 = true; break 'g793; }
    }
r793 } {
        return Ok(v_name.clone());
    }
    v_shorter = self::_place_of(&[rt::method(&rt::g(n::G_TRIP_TIME_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_name.clone()], &[])?])?;
    if (rt::truthy(&v_shorter) && (rt::contains(&rt::g(n::G_KNOWN_PLACES), &rt::lower(&v_shorter)?)? || rt::contains(&rt::g(crate::memory::facts::n::G_COUNTRIES), &rt::lower(&v_shorter)?)? || rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &rt::lower(&v_shorter)?)?)) {
        return Ok(v_shorter.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOME_WHEN), "search", &[rt::str(&v_phrase)], &[])?) {
        if (rt::eq(&V::int(rt::len(&v_low)?), &V::Int(1)) && !rt::truthy(&v_article)) {
            return Ok(v_name.clone());
        }
        v_short = rt::split(&self::_place_of(&[rt::method(&rt::g(n::G_TRIP_TIME_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_name.clone()], &[])?])?)?;
        if (rt::eq(&V::int(rt::len(&v_short)?), &V::Int(1)) && !rt::contains(rt::k(K + 36), &rt::lower(&rt::index(&v_short, &V::Int(0))?)?)?) {
            return Ok(rt::index(&v_short, &V::Int(0))?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__trip_place: rt::Sig = rt::Sig { name: "_trip_place", params: &["phrase", "memory"], positional: 2, vararg: false, kwarg: false };

/// A trip they told me about by name, answered about the place, or None.
///
/// "we went to lisbon", "i've been to japan", "we got back from spain on friday". The place is
/// kept the way the night out is kept, so the next line about how it went is answered about the
/// trip rather than read back to them.
pub fn _told_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_named = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_TRIP_NOT_YET), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    'l796: for x795 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_BACK_FROM), rt::k(K + 487 /* back_from */).clone()]), V::tuple(vec![rt::g(n::G_BEEN_TO), rt::k(K + 488 /* been_to */).clone()]), V::tuple(vec![rt::g(n::G_WENT_TO_ANY), rt::k(K + 489 /* day_out */).clone()])]))? {
        let w797 = x795;
        let u797 = rt::unpack(&w797, 2)?;
        v_pattern = u797[0].clone();
        v_kind = u797[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l796;
        }
        v_place = self::_trip_place(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, v_memory.clone()])?;
        if !rt::truthy(&v_place) {
            continue 'l796;
        }
        if rt::truthy(&self::_not_a_night_out(&[v_place.clone()])?) {
            continue 'l796;
        }
        v_bare = rt::join(rt::k(K + 20 /*   */), { let mut l798: Vec<V> = Vec::new();
        for x799 in rt::iter(&rt::split(&rt::lower(&v_place)?)?)? {
        let v_w = x799;
        if !!rt::contains(rt::k(K + 36), &v_w)? { continue; }
        l798.push(v_w.clone());
        }
l798 })?;
        if rt::contains(&rt::g(n::G_NOT_A_PLACE_START), &rt::index(&rt::split(&v_bare)?, &V::Int(0))?)? {
            continue 'l796;
        }
        v_named = self::_tidy(&[v_place.clone()])?;
        if rt::isa(&v_memory, &[B::dict]) {
            let w802 = { let mut d800 = rt::Dict::default();
rt::dict_put(&mut d800, rt::k(K + 449 /* place */).clone(), v_named.clone())?;
rt::dict_put(&mut d800, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o801 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o801) { o801 } else { V::list(vec![]) } })?))?;
V::dict(d800) };
            rt::set_index(&v_memory, rt::k(K + 478 /* night_out */), w802)?;
        }
        return Ok(rt::call(&rt::g(n::G__say), &[v_kind.clone(), v_memory.clone()], &{ let mut w803: Vec<(&'static str, V)> = Vec::new(); w803.extend(rt::keywords(&self::_place_values(&[v_named.clone()])?)?); w803 })?);
    }
    return Ok(V::None);
}
static SIG__told_a_trip: rt::Sig = rt::Sig { name: "_told_a_trip", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// A good time the person had, named back to them, or None.
pub fn _a_good_time_they_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G_GOOD_TIME), "search", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::add(&rt::add(&rt::add(rt::k(K + 490 /* a  */), &rt::method(&v_match, "group", &[rt::k(K + 21 /* good */).clone()], &[])?)?, rt::k(K + 20 /*   */))?, &rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?)?;
    if rt::isa(&v_memory, &[B::dict]) {
        let w806 = { let mut d804 = rt::Dict::default();
rt::dict_put(&mut d804, rt::k(K + 321 /* thing */).clone(), rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?)?;
rt::dict_put(&mut d804, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o805 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o805) { o805 } else { V::list(vec![]) } })?))?;
V::dict(d804) };
        rt::set_index(&v_memory, rt::k(K + 491 /* good_time */), w806)?;
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l807: Vec<V> = Vec::new();
    for x808 in rt::iter(&rt::g(n::G_GOOD_TIME_LINES))? {
    let v_line = x808;
    l807.push(rt::method(&v_line, "format", &[], &[("X", self::_tidy(&[v_said.clone()])?)])?);
    }
l807 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__a_good_time_they_had: rt::Sig = rt::Sig { name: "_a_good_time_they_had", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pleasant detail of the good time just named, answered about that time, or None.
pub fn _the_detail_of_the_good_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_tokens = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_seen = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_article = V::Undef;
    v_seen = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 491 /* good_time */))? } else { V::None };
    if (!rt::isa(&v_seen, &[B::dict]) || !rt::truthy(&rt::get(&v_seen, rt::k(K + 321 /* thing */))?)) {
        return Ok(V::None);
    }
    if !rt::eq(&V::int(rt::len(&{ let o809 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o809) { o809 } else { V::list(vec![]) } })?), &rt::add(&rt::method(&v_seen, "get", &[rt::k(K + 148 /* turn */).clone(), V::Int(-9)], &[])?, &V::Int(1))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !{ let c810_0 = V::Int(3); let c810_1 = V::int(rt::len(&v_tokens)?); rt::le(&c810_0, &c810_1)? && { let c810_2 = V::Int(30); rt::le(&c810_1, &c810_2)? } }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 492 /* \\b(?:but|however|though|except|apart from)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r811 = false;
    'g811: for x812 in rt::iter(&rt::g(n::G_BAD_NEWS))? {
    let v_pattern = x812;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?) { r811 = true; break 'g811; }
    }
r811 } {
        return Ok(V::None);
    }
    v_thing = rt::index(&v_seen, rt::k(K + 321 /* thing */))?;
    v_article = if rt::contains(rt::k(K + 493 /* aeiou */), &rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 427 /* an */).clone() } else { rt::k(K + 26 /* a */).clone() };
    return Ok(crate::compose::pick(&[V::list({ let mut l813: Vec<V> = Vec::new();
    for x814 in rt::iter(&rt::g(n::G_DETAIL_LINES))? {
    let v_line = x814;
    l813.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone()), ("article", v_article.clone())])?);
    }
l813 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__the_detail_of_the_good_time: rt::Sig = rt::Sig { name: "_the_detail_of_the_good_time", params: &["flat", "clean", "tokens", "memory"], positional: 4, vararg: false, kwarg: false };

/// True in a thread with a death, an emergency or a hospital stay in it.
pub fn _the_thread_is_heavy_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let r815: Result<(), rt::Exc> = 't815: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t815, crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])))));
        Ok(())
    };
    if let Err(e815) = r815 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_thread_is_heavy_here: rt::Sig = rt::Sig { name: "_the_thread_is_heavy_here", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A good time the person had, named back to them, or None.
pub fn _a_good_time_they_had_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G_GOOD_TIME), "search", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_thread_is_heavy_here(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::add(&rt::add(&rt::add(rt::k(K + 490 /* a  */), &rt::method(&v_match, "group", &[rt::k(K + 21 /* good */).clone()], &[])?)?, rt::k(K + 20 /*   */))?, &rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?)?;
    if rt::isa(&v_memory, &[B::dict]) {
        let w818 = { let mut d816 = rt::Dict::default();
rt::dict_put(&mut d816, rt::k(K + 321 /* thing */).clone(), rt::method(&v_match, "group", &[rt::k(K + 321 /* thing */).clone()], &[])?)?;
rt::dict_put(&mut d816, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o817 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o817) { o817 } else { V::list(vec![]) } })?))?;
V::dict(d816) };
        rt::set_index(&v_memory, rt::k(K + 491 /* good_time */), w818)?;
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l819: Vec<V> = Vec::new();
    for x820 in rt::iter(&rt::g(n::G_GOOD_TIME_LINES))? {
    let v_line = x820;
    l819.push(rt::method(&v_line, "format", &[], &[("X", self::_tidy(&[v_said.clone()])?)])?);
    }
l819 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__a_good_time_they_had_2: rt::Sig = rt::Sig { name: "_a_good_time_they_had", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pleasant detail of the good time just named, answered about that time, or None.
pub fn _the_detail_of_the_good_time_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_tokens = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_seen = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_article = V::Undef;
    v_seen = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 491 /* good_time */))? } else { V::None };
    if (!rt::isa(&v_seen, &[B::dict]) || !rt::truthy(&rt::get(&v_seen, rt::k(K + 321 /* thing */))?)) {
        return Ok(V::None);
    }
    if !rt::eq(&V::int(rt::len(&{ let o821 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o821) { o821 } else { V::list(vec![]) } })?), &rt::add(&rt::method(&v_seen, "get", &[rt::k(K + 148 /* turn */).clone(), V::Int(-9)], &[])?, &V::Int(1))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !{ let c822_0 = V::Int(3); let c822_1 = V::int(rt::len(&v_tokens)?); rt::le(&c822_0, &c822_1)? && { let c822_2 = V::Int(30); rt::le(&c822_1, &c822_2)? } }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 492 /* \\b(?:but|however|though|except|apart from)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_thread_is_heavy_here(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r823 = false;
    'g823: for x824 in rt::iter(&rt::g(n::G_BAD_NEWS))? {
    let v_pattern = x824;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?) { r823 = true; break 'g823; }
    }
r823 } {
        return Ok(V::None);
    }
    v_thing = rt::index(&v_seen, rt::k(K + 321 /* thing */))?;
    v_article = if rt::contains(rt::k(K + 493 /* aeiou */), &rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 427 /* an */).clone() } else { rt::k(K + 26 /* a */).clone() };
    return Ok(crate::compose::pick(&[V::list({ let mut l825: Vec<V> = Vec::new();
    for x826 in rt::iter(&rt::g(n::G_DETAIL_LINES))? {
    let v_line = x826;
    l825.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone()), ("article", v_article.clone())])?);
    }
l825 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__the_detail_of_the_good_time_2: rt::Sig = rt::Sig { name: "_the_detail_of_the_good_time", params: &["flat", "clean", "tokens", "memory"], positional: 4, vararg: false, kwarg: false };

/// A warm, specific reply to somewhere they went and came back from, or None.
///
/// The place is read out of their own words and put back in front of them, so the reply is
/// about the pub they mentioned rather than a line that would fit any message.
pub fn _night_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_detail = V::Undef;
    let mut v_good_time = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_named = V::Undef;
    let mut v_values = V::Undef;
    let mut v_poor_describer = V::Undef;
    let mut v_bare_place = V::Undef;
    let mut v_poor = V::Undef;
    v_detail = rt::call(&rt::g(n::G__the_detail_of_the_good_time), &[v_flat.clone(), v_flat.clone(), rt::split(&v_flat)?, v_memory.clone()], &[])?;
    if rt::truthy(&v_detail) {
        return Ok(v_detail.clone());
    }
    v_good_time = rt::call(&rt::g(n::G__a_good_time_they_had), &[v_flat.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_good_time) {
        return Ok(v_good_time.clone());
    }
    v_detail = rt::call(&rt::g(n::G__the_detail_of_the_good_time), &[v_flat.clone(), v_flat.clone(), rt::split(&v_flat)?, v_memory.clone()], &[])?;
    if rt::truthy(&v_detail) {
        return Ok(v_detail.clone());
    }
    v_good_time = rt::call(&rt::g(n::G__a_good_time_they_had), &[v_flat.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_good_time) {
        return Ok(v_good_time.clone());
    }
    v_seen = self::_saw_something(&[v_flat.clone(), v_memory.clone()])?;
    if rt::truthy(&v_seen) {
        return Ok(v_seen.clone());
    }
    v_match = { let o827 = rt::method(&rt::g(n::G_WENT_TO), "search", &[v_flat.clone()], &[])?; if rt::truthy(&o827) { o827 } else { rt::method(&rt::g(n::G_WENT_TO_COMPANY), "search", &[v_flat.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_place = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
    v_words = rt::split(&v_place)?;
    if (!rt::truthy(&v_place) || rt::contains(rt::k(K + 494), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_not_a_night_out(&[v_place.clone()])?) {
        return Ok(V::None);
    }
    v_bare = rt::join(rt::k(K + 20 /*   */), { let mut l828: Vec<V> = Vec::new();
    for x829 in rt::iter(&v_words)? {
    let v_w = x829;
    if !!rt::contains(rt::k(K + 36), &v_w)? { continue; }
    l828.push(v_w.clone());
    }
l828 })?;
    if rt::contains(&rt::g(n::G_NOT_A_PLACE_START), &rt::index(&rt::split(&v_bare)?, &V::Int(0))?)? {
        return Ok(V::None);
    }
    v_named = self::_tidy(&[v_place.clone()])?;
    v_values = { let mut d830 = rt::Dict::default();
rt::dict_put(&mut d830, rt::k(K + 390 /* X */).clone(), v_named.clone())?;
rt::dict_put(&mut d830, rt::k(K + 391 /* x */).clone(), rt::add(&rt::lower(&rt::slice(&v_named, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)?)?;
V::dict(d830) };
    v_poor_describer = self::_the_poor_describer(&[v_place.clone()])?;
    if (rt::truthy(&v_poor_describer) && !rt::truthy(&self::_poor_word(&[v_flat.clone()])?)) {
        v_bare_place = self::_tidy(&[rt::join(rt::k(K + 20 /*   */), { let mut l831: Vec<V> = Vec::new();
        for x832 in rt::iter(&v_words)? {
        let v_w = x832;
        if !!rt::contains(&rt::g(n::G_SAID_POOR), &v_w)? { continue; }
        l831.push(v_w.clone());
        }
l831 })?])?;
        if rt::truthy(&v_bare_place) {
            if rt::isa(&v_memory, &[B::dict]) {
                let w835 = { let mut d833 = rt::Dict::default();
rt::dict_put(&mut d833, rt::k(K + 449 /* place */).clone(), v_bare_place.clone())?;
rt::dict_put(&mut d833, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o834 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o834) { o834 } else { V::list(vec![]) } })?))?;
V::dict(d833) };
                rt::set_index(&v_memory, rt::k(K + 478 /* night_out */), w835)?;
            }
            return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 495 /* day_out_poor */).clone(), v_memory.clone()], &{ let mut w836: Vec<(&'static str, V)> = Vec::new(); w836.push(("p", v_poor_describer.clone())); w836.extend(rt::keywords(&self::_place_values(&[v_bare_place.clone()])?)?); w836 })?);
        }
    }
    v_poor = self::_poor_word(&[v_flat.clone()])?;
    if rt::truthy(&v_poor) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 484 /* night_out_poor_said */).clone(), v_memory.clone()], &{ let mut w837: Vec<(&'static str, V)> = Vec::new(); w837.push(("p", v_poor.clone())); w837.push(("P", rt::add(&rt::method(&rt::slice(&v_poor, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_poor, &V::Int(1), &V::None, &V::None)?)?)); w837.extend(rt::keywords(&v_values)?); w837 })?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WENT_WRONG), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        let w840 = { let mut d838 = rt::Dict::default();
rt::dict_put(&mut d838, rt::k(K + 449 /* place */).clone(), v_named.clone())?;
rt::dict_put(&mut d838, rt::k(K + 148 /* turn */).clone(), V::int(rt::len(&{ let o839 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o839) { o839 } else { V::list(vec![]) } })?))?;
V::dict(d838) };
        rt::set_index(&v_memory, rt::k(K + 478 /* night_out */), w840)?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WENT_WELL), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 496 /* day_out_well */).clone(), v_memory.clone()], &{ let mut w841: Vec<(&'static str, V)> = Vec::new(); w841.extend(rt::keywords(&v_values)?); w841 })?);
    }
    return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 489 /* day_out */).clone(), v_memory.clone()], &{ let mut w842: Vec<(&'static str, V)> = Vec::new(); w842.extend(rt::keywords(&v_values)?); w842 })?);
}
static SIG__night_out: rt::Sig = rt::Sig { name: "_night_out", params: &["flat", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the chat's own last exchange was about a pick: a film, a series, a book, a gig.
///
/// "what can i watch tonight" then "im in the mood for something funny" is a film request, and
/// the joke line answered it with a pun about a scarecrow because the line names no medium of
/// its own. The medium the line leaves out is the one the chat is already on.
pub fn _a_pick_is_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::lower(&rt::join(rt::k(K + 20 /*   */), { let mut l843: Vec<V> = Vec::new();
    for x844 in rt::iter(rt::k(K + 497))? {
    let v_key = x844;
    l843.push(rt::str(&{ let o845 = rt::get(&v_last, &v_key)?; if rt::truthy(&o845) { o845 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l843 })?)?;
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G_PICK_WORDS))?));
}
static SIG__a_pick_is_in_hand: rt::Sig = rt::Sig { name: "_a_pick_is_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line wants a joke, not a pick from the telly, the shelf or the player.
///
/// "tell me a joke about cheese" and "say something funny" want a joke. "recommend something
/// funny to watch tonight" wants a film, and a joke there drops the request, so the pick is
/// left to the module that answers it (or to the fallback) instead. The medium can be the one
/// the chat is already on: "im in the mood for something funny" after the films.
pub fn _asks_for_a_joke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_THING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_ALOUD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_a_pick_is_in_hand(&[v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JOKE_ADVICE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SELF_JOKE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_fond_of_the_bot(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JOKE_ASKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RUNTIME_LIMIT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_JOKE_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[v_tokens.clone()], &[])?, &rt::g(n::G_PICK_WORDS))?));
}
static SIG__asks_for_a_joke: rt::Sig = rt::Sig { name: "_asks_for_a_joke", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The thing with a filler, or anything after a comma, taken off the end of it.
///
/// "a new kitchen, maybe in the spring" is about the kitchen and "a cup of tea actually" about
/// the cup of tea. Only a filler is dropped from the end, so a thing said with its purpose
/// ("a tent for two") is left alone, and a single word is never dropped: "i want more" is not
/// a thing with "more" bolted on. A tail that opens with a correction is the other way round:
/// "a kitchen, no, a bathroom" is about the bathroom.
pub fn _without_a_filler_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_words = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_phrase = V::Undef;
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o846 = v_thing.clone(); if rt::truthy(&o846) { o846 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    let w847 = rt::method(&v_said, "partition", &[rt::k(K + 107 /* , */).clone()], &[])?;
    let u847 = rt::unpack(&w847, 3)?;
    v_head = u847[0].clone();
    v__ = u847[1].clone();
    v_tail = u847[2].clone();
    v_head = rt::method(&v_head, "strip", &[rt::k(K + 498 /*  ,;: */).clone()], &[])?;
    if rt::truthy(&v_tail) {
        v_fixed = rt::method(&rt::g(n::G_CORRECTION_TAIL), "match", &[v_tail.clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_NEGATED_TAIL), "match", &[v_tail.clone()], &[])?) {
            v_said = { let o848 = v_head.clone(); if rt::truthy(&o848) { o848 } else { if rt::truthy(&v_fixed) { rt::method(&v_fixed, "group", &[rt::k(K + 499 /* t */).clone()], &[])? } else { v_said.clone() } } };
        } else {
            if rt::truthy(&v_fixed) {
                v_said = rt::method(&v_fixed, "group", &[rt::k(K + 499 /* t */).clone()], &[])?;
            } else {
                if rt::truthy(&v_head) {
                    v_said = v_head.clone();
                }
            }
        }
    }
    v_words = rt::split(&v_said)?;
    v_changed = V::Bool(true);
    'l849: loop {
        if !(rt::truthy(&v_changed) && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?) { break 'l849; }
        v_changed = V::Bool(false);
        'l851: for x850 in rt::iter(&rt::g(n::G_FILLER_TAIL_PHRASES))? {
            v_phrase = x850;
            if (rt::gt(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_phrase)?))? && { let mut r852 = true;
            'g852: for x853 in rt::iter(&rt::b(B::zip, &[rt::slice(&v_words, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None, &V::None)?, v_phrase.clone()], &[])?)? {
            let u854 = rt::unpack(&x853, 2)?;
            let v_word = u854[0].clone();
            let v_want = u854[1].clone();
            if !rt::eq(&rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 191 /* .!? */).clone()], &[])?, &v_want) { r852 = false; break 'g852; }
            }
r852 }) {
                v_words = rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None)?;
                v_changed = V::Bool(true);
                break 'l851;
            }
        }
    }
    'l855: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_FILLER_TAIL), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 191 /* .!? */).clone()], &[])?)?) { break 'l855; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__without_a_filler_tail: rt::Sig = rt::Sig { name: "_without_a_filler_tail", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when this word is not a thing that comes in kinds somebody picks between.
pub fn _kindless(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_w = V::Undef;
    let mut v_tail = V::Undef;
    v_w = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 500 /*  .,!?;:'’\"() */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_NOT_A_THING_WITH_KINDS), &v_w)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_NOT_A_GOOD), &v_w)? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_w)?) {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::modules::particles::ID, "a_job_word")?;
    if rt::truthy(&crate::modules::particles::a_job_word(&[v_w.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_w, "endswith", &[rt::k(K + 501 /* ies */).clone()], &[])?) && rt::contains(&rt::g(n::G_NOT_A_GOOD), &rt::add(&rt::slice(&v_w, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 502 /* y */))?)?) {
        return Ok(V::Bool(true));
    }
    'l857: for x856 in rt::iter(rt::k(K + 503))? {
        v_tail = x856;
        if (rt::truthy(&rt::method(&v_w, "endswith", &[v_tail.clone()], &[])?) && rt::contains(&rt::g(n::G_NOT_A_GOOD), &rt::slice(&v_w, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::truthy(&crate::understanding::breeds::the_kind_of(&[v_w.clone()])?)));
}
static SIG__kindless: rt::Sig = rt::Sig { name: "_kindless", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when one of the last two turns said that a person or a pet died, and it is news.
///
/// A cheer is out of place in the turn or two after a death, and nowhere else. The wider read
/// (`_in_loss`, six turns) is right for the pools that answer a bereavement; for a celebration it
/// went on muting a chat long after the room had moved on: "my dad died in march / thanks im ok /
/// work has been busy honestly / i got the job" is a new job and good news.
///
/// A death dated as a story is not news either, and the dating is read where it is already read -
/// "my dad died when i was 12" is a fact about a childhood, so a job after it is still good news.
pub fn _a_death_just_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l859: for x858 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x858;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 7 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            continue 'l859;
        }
        if !rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?) {
            continue 'l859;
        }
        if rt::truthy(&crate::compose::urgent::reads_as_a_story(&[crate::compose::loss::_spoken(&[v_said.clone()])?])?) {
            continue 'l859;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_death_just_said: rt::Sig = rt::Sig { name: "_a_death_just_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when someone in this conversation has said that a person or a pet died.
pub fn _in_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r860 = false;
    'g860: for x861 in rt::iter(&rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?)? {
    let v_turn = x861;
    if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&crate::compose::loss::reads_as_loss(&[{ let o862 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o862) { o862 } else { rt::k(K + 0 /*  */).clone() } }, V::None, V::Bool(false)])?)) { r860 = true; break 'g860; }
    }
r860 }));
}
static SIG__in_loss: rt::Sig = rt::Sig { name: "_in_loss", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the knowledge base has a real answer for this line.
///
/// "i need a side for the barbecue" and "i need a copy of my birth certificate" are not
/// shopping choices: something knows what they are, and this module must not take the turn
/// from it with a question about which kind they want.
pub fn _answers_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r863: Result<(), rt::Exc> = 't863: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t863, rt::strip(&{ let o864 = rt::tr!('t863, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), v_memory.clone()], &[])); if rt::truthy(&o864) { o864 } else { rt::k(K + 0 /*  */).clone() } })))));
        Ok(())
    };
    if let Err(e863) = r863 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__answers_knows: rt::Sig = rt::Sig { name: "_answers_knows", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A word with its verb ending off, so "forgetting", "forgot" and "forget" agree.
pub fn _verb_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    v_word = rt::method(&rt::lower(&rt::str(&{ let o865 = v_word.clone(); if rt::truthy(&o865) { o865 } else { rt::k(K + 0 /*  */).clone() } }))?, "strip", &[rt::k(K + 37 /* ' */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 504 /* ied */).clone()], &[])?) {
        v_word = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 502 /* y */))?;
    }
    'l867: for x866 in rt::iter(&rt::g(n::G__VERB_ENDINGS))? {
        v_ending = x866;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            break 'l867;
        }
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?) && !rt::contains(rt::k(K + 493 /* aeiou */), &rt::index(&v_word, &V::Int(-1))?)?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__verb_stem: rt::Sig = rt::Sig { name: "_verb_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the knowledge base's best entry is about the thing this line named.
///
/// The chat module's stock replies ("start with the smallest version of it", "is it the same
/// every time") are about whatever the person named, so a knowledge answer about that same
/// thing is the better turn: "i want to build better habits" is the habit-building tips and
/// "i keep starting and stopping" is never-miss-twice.
///
/// An entry that matched on a word which says nothing about the thing is not that answer:
/// "i want to learn to cook more" reached the memorise-these-faster entry on "learn" and
/// "more", and it names cooking, so the first-step reply keeps the turn.
pub fn _answers_is_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_verbs = a[3].clone();
    let mut v_scratch = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_line = V::Undef;
    let mut v_stems = V::Undef;
    let mut v_word = V::Undef;
    let r868: Result<(), rt::Exc> = 't868: {
        let _ = rt::tr!('t868, rt::import_from(crate::knowledge::lookup::ID, "find"));
        let _ = rt::tr!('t868, rt::import_from(crate::understanding::ID, "understand"));
        v_scratch = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t868, rt::b(B::dict, &[v_memory.clone()], &[])) } else { V::dict(rt::Dict::default()) };
        v_entry = rt::tr!('t868, crate::knowledge::lookup::find(&[rt::tr!('t868, crate::understanding::understand(&[v_text.clone(), v_scratch.clone()])), V::None, V::None, V::Bool(false)]));
        if rt::is_none(&v_entry) {
            return Ok(V::Bool(false));
        }
        v_said = rt::tr!('t868, rt::b(B::set, &[], &[]));
        'l872: for x870 in rt::tr!('t868, rt::iter(&{ let o871 = rt::tr!('t868, rt::getattr(&v_entry, "key")); if rt::truthy(&o871) { o871 } else { rt::k(K + 49).clone() } })) {
            v_part = x870;
            'l874: for x873 in rt::tr!('t868, rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })) {
                v_piece = x873;
                let _ = rt::tr!('t868, rt::method(&v_said, "update", &[rt::tr!('t868, rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::tr!('t868, rt::lower(&rt::str(&v_piece)))], &[]))], &[]));
            }
        }
        v_line = rt::tr!('t868, rt::add(&rt::tr!('t868, rt::add(rt::k(K + 20 /*   */), &rt::tr!('t868, rt::method(rt::k(K + 20 /*   */), "join", &[rt::tr!('t868, rt::split(&rt::tr!('t868, rt::lower(&rt::str(&{ let o875 = v_text.clone(); if rt::truthy(&o875) { o875 } else { rt::k(K + 0 /*  */).clone() } })))))], &[])))), rt::k(K + 20 /*   */)));
        'l878: for x876 in rt::tr!('t868, rt::iter(&{ let o877 = rt::tr!('t868, rt::getattr(&v_entry, "key")); if rt::truthy(&o877) { o877 } else { rt::k(K + 49).clone() } })) {
            v_part = x876;
            'l880: for x879 in rt::tr!('t868, rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })) {
                v_piece = x879;
                v_piece = rt::tr!('t868, rt::method(rt::k(K + 20 /*   */), "join", &[rt::tr!('t868, rt::split(&rt::tr!('t868, rt::lower(&rt::str(&v_piece)))))], &[]));
                if (rt::tr!('t868, rt::ge(&rt::tr!('t868, rt::method(&v_piece, "count", &[rt::k(K + 20 /*   */).clone()], &[])), &V::Int(2))) && rt::tr!('t868, rt::contains(&v_line, &v_piece))) {
                    return Ok(V::Bool(true));
                }
            }
        }
        v_stems = V::set({ let mut t881 = rt::Set::default();
        for x882 in rt::tr!('t868, rt::iter(&v_verbs)) {
        let v_verb = x882;
        if !rt::truthy(&v_verb) { continue; }
        let y881 = rt::tr!('t868, self::_verb_stem(&[v_verb.clone()]));
        rt::tr!('t868, rt::set_put(&mut t881, y881));
        }
t881 });
        'l885: for x883 in rt::tr!('t868, rt::iter(&rt::tr!('t868, rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::tr!('t868, rt::lower(&rt::str(&{ let o884 = v_thing.clone(); if rt::truthy(&o884) { o884 } else { rt::k(K + 0 /*  */).clone() } })))], &[])))) {
            v_word = x883;
            if (rt::tr!('t868, rt::contains(&rt::g(n::G_GENERIC_THING_WORDS), &v_word)) || rt::tr!('t868, rt::contains(&v_stems, &rt::tr!('t868, self::_verb_stem(&[v_word.clone()]))))) {
                continue 'l885;
            }
            if (rt::tr!('t868, rt::contains(&v_said, &v_word)) || rt::tr!('t868, rt::contains(&v_said, &rt::tr!('t868, rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)))) || rt::tr!('t868, rt::contains(&v_said, &rt::tr!('t868, rt::add(&v_word, rt::k(K + 329 /* s */)))))) {
                return Ok(V::Bool(true));
            }
        }
        return Ok(V::Bool(false));
        Ok(())
    };
    if let Err(e868) = r868 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__answers_is_about_the_thing: rt::Sig = rt::Sig { name: "_answers_is_about_the_thing", params: &["text", "thing", "memory", "verbs"], positional: 4, vararg: false, kwarg: false };

/// True when "how do i <thing>" reaches an entry whose key covers every content word of it.
///
/// "i need to make room on my mac" is the Mac storage steps said as a want, and a plan to start
/// it is a reply about the wrong thing. A near miss is not: "i need to learn to drive" reaches
/// the memorise-faster entry, which names no driving, so it keeps the plan rather than an answer
/// about revising.
pub fn _answers_has_the_how(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_content = V::Undef;
    let r886: Result<(), rt::Exc> = 't886: {
        let _ = rt::tr!('t886, rt::import_from(crate::knowledge::ID, "lookup"));
        let _ = rt::tr!('t886, rt::import_from(crate::understanding::ID, "understand"));
        v_found = rt::tr!('t886, crate::knowledge::lookup::find(&[rt::tr!('t886, crate::understanding::understand(&[rt::tr!('t886, rt::add(rt::k(K + 505 /* how do i  */), &v_thing)), V::None])), V::None, V::None, V::Bool(false)]));
        if rt::is_none(&v_found) {
            return Ok(V::Bool(false));
        }
        v_content = V::set({ let mut t887 = rt::Set::default();
        for x888 in rt::tr!('t886, rt::iter(&rt::tr!('t886, rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::tr!('t886, rt::lower(&v_thing))], &[])))) {
        let v_word = x888;
        if !(!rt::tr!('t886, rt::contains(&rt::g(n::G__HOW_STOP), &v_word)) && rt::tr!('t886, rt::gt(&V::int(rt::tr!('t886, rt::len(&v_word))), &V::Int(1)))) { continue; }
        let y887 = v_word.clone();
        rt::tr!('t886, rt::set_put(&mut t887, y887));
        }
t887 });
        return Ok(V::Bool((rt::truthy(&v_content) && rt::tr!('t886, rt::le(&v_content, &rt::tr!('t886, crate::knowledge::lookup::key_words(&[v_found.clone()])))))));
        Ok(())
    };
    if let Err(e886) = r886 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__answers_has_the_how: rt::Sig = rt::Sig { name: "_answers_has_the_how", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the fallback already has a named pool for this line.
///
/// A kept habit ("i keep losing my keys") is answered by a pool of real advice - give the keys
/// one home, one diary for the birthdays - and a line about it must not be turned into a stock
/// question about how often it happens. The pools live in the fallback, not in the knowledge
/// base, so `_answers_knows` does not see them.
pub fn _fallback_has_its_own_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_pattern = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::ID, "loss")?;
    v_plain = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o889 = v_text.clone(); if rt::truthy(&o889) { o889 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    let r890: Result<(), rt::Exc> = 't890: {
        if rt::truthy(&rt::tr!('t890, crate::compose::loss::keeps_losing_thing(&[v_plain.clone()]))) {
            return Ok(V::Bool(true));
        }
        'l892: for x891 in rt::tr!('t890, rt::iter(&V::tuple(vec![rt::g(crate::compose::fallback::n::G_FORGET_A_DATE), rt::g(crate::compose::fallback::n::G_FORGET_A_SECRET), rt::g(crate::compose::fallback::n::G_FORGETS_A_CLASH), rt::g(crate::compose::fallback::n::G_FORGETS_AGAIN)]))) {
            v_pattern = x891;
            if rt::truthy(&rt::tr!('t890, rt::method(&v_pattern, "search", &[v_plain.clone()], &[]))) {
                return Ok(V::Bool(true));
            }
        }
        return Ok(rt::tr!('t890, crate::compose::fallback::_is_rumination(&[v_plain.clone()])));
        Ok(())
    };
    if let Err(e890) = r890 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__fallback_has_its_own_pool: rt::Sig = rt::Sig { name: "_fallback_has_its_own_pool", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line as the person meant it, when the understanding repaired it.
///
/// "i want 2 go home" was answered "2 go home — fair enough. What's stopped it happening so
/// far?", and "i want 2 get fit" the same: the chat table already reads a "2" after a verb as
/// "to" and a spelling like "thinkin" as thinking, and this pool was cutting the thing out of
/// the line as typed, so the digit and the typo were handed straight back to the person. The
/// repair is the understanding's own (`plain`), not a second list here, so a digit that is a
/// count keeps it: "i want 4 cats" and "i want 2 eggs" are still four cats and two eggs.
pub fn _the_words_they_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_meant = V::Undef;
    let mut v_was = V::Undef;
    let mut v_is_ = V::Undef;
    v_plain = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 86 /* plain */))? } else { V::None };
    v_plain = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o893 = v_plain.clone(); if rt::truthy(&o893) { o893 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_plain) || rt::eq(&v_plain, &v_clean)) {
        return Ok(v_clean.clone());
    }
    let p894_0 = rt::split(&v_clean)?;
    let p894_1 = rt::split(&v_plain)?;
    v_typed = p894_0;
    v_meant = p894_1;
    if !rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_meant)?)) {
        return Ok(v_clean.clone());
    }
    'l896: for x895 in rt::iter(&rt::b(B::zip, &[v_typed.clone(), v_meant.clone()], &[])?)? {
        let w897 = x895;
        let u897 = rt::unpack(&w897, 2)?;
        v_was = u897[0].clone();
        v_is_ = u897[1].clone();
        if rt::eq(&v_was, &v_is_) {
            continue 'l896;
        }
        if (rt::contains(rt::k(K + 506), &v_was)? || rt::truthy(&rt::method(&v_was, "startswith", &[v_is_.clone()], &[])?) || rt::truthy(&rt::method(&v_is_, "startswith", &[v_was.clone()], &[])?)) {
            continue 'l896;
        }
        return Ok(v_clean.clone());
    }
    return Ok(v_plain.clone());
}
static SIG__the_words_they_meant: rt::Sig = rt::Sig { name: "_the_words_they_meant", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// A reply about the thing the person named, or None when the line names nothing.
pub fn _their_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_quoted = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_verbs = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_first = V::Undef;
    let mut v_stopping = V::Undef;
    let mut v_words = V::Undef;
    let mut v_problem = V::Undef;
    let mut v_problem_read = V::Undef;
    let mut v_problem_part = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    let mut v_label = V::Undef;
    let mut v_options = V::Undef;
    let mut v_pool = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_clean = self::_the_words_they_meant(&[v_clean.clone(), v_understood.clone()])?;
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 14 /* ? */).clone()], &[])?) || !{ let c898_0 = V::Int(3); let c898_1 = V::int(rt::len(&v_tokens)?); rt::le(&c898_0, &c898_1)? && { let c898_2 = V::Int(16); rt::le(&c898_1, &c898_2)? } }) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THING_SKIP), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MEDICINE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_clean.clone(), V::None, V::Bool(false)])?) || rt::truthy(&self::_in_loss(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::harm::reads_as_hurting_someone(&[v_clean.clone()])?) {
        return Ok(crate::compose::harm::reply_for(&[v_clean.clone(), v_memory.clone()])?);
    }
    v_quoted = crate::compose::saidby::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_quoted) {
        return Ok(v_quoted.clone());
    }
    if rt::truthy(&crate::compose::fallback_chain::_the_morning_has_a_clock(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(crate::memory::ack::n::G_WANTS_ANSWER), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_TAIL), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::contains(&rt::add(&rt::add(rt::k(K + 20 /*   */), &v_clean)?, rt::k(K + 20 /*   */))?, rt::k(K + 507 /*  but  */))? {
        return Ok(V::None);
    }
    if rt::contains(&rt::add(&rt::add(rt::k(K + 20 /*   */), &v_clean)?, rt::k(K + 20 /*   */))?, rt::k(K + 508 /*  without  */))? {
        return Ok(V::None);
    }
    v_flat = rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?, "strip", &[rt::k(K + 112 /*  .,!;: */).clone()], &[])?;
    v_verbs = rt::k(K + 49).clone();
    'l900: for x899 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 509 /* intention */).clone(), rt::g(n::G_INTENTION)]), V::tuple(vec![rt::k(K + 510 /* want */).clone(), rt::g(n::G_WANT)]), V::tuple(vec![rt::k(K + 511 /* always */).clone(), rt::g(n::G_ALWAYS)]), V::tuple(vec![rt::k(K + 512 /* keeps */).clone(), rt::g(n::G_KEEPS)])]))? {
        let w901 = x899;
        let u901 = rt::unpack(&w901, 2)?;
        v_kind = u901[0].clone();
        v_pattern = u901[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_flat.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l900;
        }
        if rt::eq_str(&v_kind, "keeps") {
            v_said = rt::strip(&{ let o902 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o902) { o902 } else { rt::k(K + 0 /*  */).clone() } })?;
            if (rt::contains(&rt::g(n::G_KEEP_A_BELIEF), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? && rt::truthy(&rt::method(&rt::g(n::G_A_THOUGHT_THAT_IS_NOT_A_THING), "match", &[v_said.clone()], &[])?)) {
                if rt::truthy(&rt::method(&rt::g(n::G_A_HOPELESS_THOUGHT), "search", &[v_flat.clone()], &[])?) {
                    return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 250 /* not_coping */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
                }
                if (rt::truthy(&rt::method(&rt::g(n::G_A_THOUGHT_ABOUT_OTHERS), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DOUBT_ABOUT_IT), "search", &[v_said.clone()], &[])?)) {
                    return Ok(V::None);
                }
            }
            if rt::contains(&rt::g(n::G_KEEP_INTENT), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
                v_kind = rt::k(K + 510 /* want */).clone();
                v_thing = rt::strip(&{ let o903 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o903) { o903 } else { rt::k(K + 0 /*  */).clone() } })?;
            } else {
                v_verbs = V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?]);
                v_thing = rt::strip(&rt::add(&rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 20 /*   */))?, &{ let o904 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o904) { o904 } else { rt::k(K + 0 /*  */).clone() } })?)?;
            }
        } else {
            v_thing = rt::strip(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 513 /* \\bso that\\b|\\bso (?:i|we) (?:can|could|will|would)\\b */).clone(), v_flat.clone()], &[])?) {
            return Ok(V::None);
        }
        v_thing = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 514 /* \\b(?:because|but|so|though|although)\\b */).clone(), v_thing.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 498 /*  ,;: */).clone()], &[])?;
        v_thing = rt::method(&rt::method(&rt::g(n::G_TIME_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?, "strip", &[rt::k(K + 498 /*  ,;: */).clone()], &[])?;
        v_first = rt::index(&{ let o905 = rt::split(&v_thing)?; if rt::truthy(&o905) { o905 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?;
        if rt::contains(&rt::g(n::G_BARE_FEELING), &rt::lower(&v_thing)?)? {
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 250 /* not_coping */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if (rt::contains(&rt::g(n::G_FEELING_THING), &v_first)? || rt::truthy(&rt::method(&rt::g(n::G_FEELING_WANT), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LEAVE_SOMEONE), "search", &[v_thing.clone()], &[])?) || rt::contains(&rt::g(n::G_CONTINUING), &rt::lower(&v_thing)?)?) {
            return Ok(V::None);
        }
        v_stopping = rt::method(&rt::g(n::G_STOPS_TOGETHER), "match", &[v_thing.clone()], &[])?;
        if rt::truthy(&v_stopping) {
            if rt::contains(&rt::g(n::G_SAYS_NOTHING), &rt::lower(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_stopping, "group", &[rt::k(K + 515 /* subject */).clone()], &[])?)?], &[])?)?)? {
                return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 250 /* not_coping */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
            }
            return Ok(V::None);
        }
        v_thing = self::_without_a_filler_tail(&[v_thing.clone()])?;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 516 /* \\b(?:i|i'm|im|i've|i'd|we|we're|us)\\b */).clone(), v_thing.clone()], &[])?) {
            return Ok(V::None);
        }
        v_words = rt::split(&v_thing)?;
        if !{ let c906_0 = V::Int(1); let c906_1 = V::int(rt::len(&v_words)?); rt::le(&c906_0, &c906_1)? && { let c906_2 = V::Int(8); rt::le(&c906_1, &c906_2)? } } {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 517), &rt::index(&v_words, &V::Int(0))?)? && rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_LEAVE), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 518), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G__A_NEED_ASK), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_clean.clone()])?) {
            return Ok(V::None);
        }
        v_problem = if rt::contains(&rt::g(n::G_INDEFINITE), &rt::index(&v_words, &V::Int(0))?)? { rt::join(rt::k(K + 20 /*   */), { let mut l907: Vec<V> = Vec::new();
        for x908 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
        let v_w = x908;
        if !!rt::contains(&rt::g(n::G_INDEFINITE_SKIP), &v_w)? { continue; }
        l907.push(v_w.clone());
        }
l907 })? } else { v_thing.clone() };
        if (rt::contains(&rt::g(n::G_INDEFINITE), &rt::index(&v_words, &V::Int(0))?)? && (rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?) || ((rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_problem.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PAIN_PART), "search", &[v_problem.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PAIN_PART), "search", &[v_thing.clone()], &[])?)) && (rt::truthy(&self::_answers_knows(&[rt::add(rt::k(K + 519 /* what helps  */), &v_problem)?, v_memory.clone()])?) || rt::truthy(&self::_answers_knows(&[rt::add(rt::k(K + 519 /* what helps  */), &v_thing)?, v_memory.clone()])?))))) {
            return Ok(V::None);
        }
        if (rt::contains(&rt::g(n::G_INDEFINITE), &rt::index(&v_words, &V::Int(0))?)? && rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_problem.clone()], &[])?)) {
            v_problem_read = crate::understanding::understand(&[v_problem.clone(), v_memory.clone()])?;
            v_problem_part = if rt::isa(&v_problem_read, &[B::dict]) { rt::get(&v_problem_read, rt::k(K + 520 /* body */))? } else { V::None };
            if (rt::truthy(&v_problem_part) && rt::contains(&rt::g(n::G_REPLIES), &rt::add(rt::k(K + 521 /* ill_ */), &v_problem_part)?)?) {
                return Ok(self::_reply(&[rt::add(rt::k(K + 521 /* ill_ */), &v_problem_part)?, v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
            }
        }
        v_someone = rt::method(&rt::g(n::G__PERSON_IN_THE_TAIL), "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_someone) && !rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?)) {
            v_said = crate::memory::thread::your_words(&[v_thing.clone()])?;
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_BREAK_FROM_SOMEONE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("X", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?), ("them", rt::method(&v_someone, "group", &[rt::k(K + 299 /* who */).clone()], &[])?)])?);
        }
        if rt::contains(&rt::g(n::G_INDEFINITE), &rt::index(&v_words, &V::Int(0))?)? {
            v_rest = V::list({ let mut l909: Vec<V> = Vec::new();
            for x910 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
            let v_w = x910;
            if !!rt::contains(&rt::g(n::G_INDEFINITE_SKIP), &v_w)? { continue; }
            l909.push(v_w.clone());
            }
l909 });
            v_said = crate::memory::thread::your_words(&[v_thing.clone()])?;
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ASK_KIND), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("x", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?), ("adj", if rt::truthy(&v_rest) { rt::index(&v_rest, &V::Int(0))? } else { rt::k(K + 321 /* thing */).clone() })])?);
        }
        if (rt::contains(rt::k(K + 518), &v_kind)? && rt::meets(&V::set({ let mut t911 = rt::Set::default();
        for x912 in rt::iter(&v_words)? {
        let v_w = x912;
        let y911 = rt::lower(&v_w)?;
        rt::set_put(&mut t911, y911)?;
        }
t911 }), &rt::g(n::G_NEED_NOW))?) {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 522), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G_KEEPS_SYMPTOM), "search", &[v_thing.clone()], &[])?)) {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 522), &v_kind)? && rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 522), &v_kind)? && rt::truthy(&self::_fallback_has_its_own_pool(&[v_clean.clone()])?)) {
            return Ok(V::None);
        }
        if (rt::contains(rt::k(K + 523), &v_kind)? && rt::truthy(&self::_answers_is_about_the_thing(&[v_clean.clone(), v_thing.clone(), v_memory.clone(), v_verbs.clone()])?) && rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        if rt::contains(rt::k(K + 524), &rt::index(&v_words, &V::Int(0))?)? {
            v_head = rt::index(&rt::split(&rt::index(&rt::b(B::re_split, &[rt::k(K + 525 /* \\b(?:for|on|in|at|with|to|about|from)\\b */).clone(), rt::method(rt::k(K + 20 /*   */), "join", &[v_words.clone()], &[])?], &[])?, &V::Int(0))?)?, &V::Int(-1))?;
            if (rt::truthy(&rt::method(&rt::g(n::G_PERSON_WORK), "search", &[v_head.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RELATIVE), "search", &[v_thing.clone()], &[])?) || rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?)) {
                return Ok(V::None);
            }
            let _ = rt::import_from(crate::modules::particles::ID, "a_thing_without_its_tail")?;
            v_said = crate::modules::particles::a_thing_without_its_tail(&[crate::memory::thread::your_words(&[v_thing.clone()])?])?;
            v_label = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
            if rt::contains(&rt::g(n::G__A_PERSON_ALREADY_IN_THE_LINE), &rt::lower(&v_head)?)? {
                return Ok(V::None);
            }
            if rt::truthy(&self::_kindless(&[v_head.clone()])?) {
                v_options = V::list({ let mut l913: Vec<V> = Vec::new();
                for x914 in rt::iter(&rt::g(n::G_KINDLESS))? {
                let v_option = x914;
                l913.push(rt::method(&v_option, "format", &[], &[("x", v_said.clone()), ("X", v_label.clone())])?);
                }
l913 });
                return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
            }
            v_options = V::list({ let mut l915: Vec<V> = Vec::new();
            for x916 in rt::iter(&rt::g(n::G_CHOOSING))? {
            let v_option = x916;
            l915.push(rt::method(&v_option, "format", &[], &[("X", v_label.clone()), ("head", v_head.clone())])?);
            }
l915 });
            return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&rt::method(&rt::g(crate::memory::ack::n::G_DEATH_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_STATE), "search", &[v_thing.clone()], &[])?) || rt::contains(&rt::g(n::G_ONE_OFF), &rt::index(&v_words, &V::Int(0))?)?) {
            return Ok(V::None);
        }
        if (rt::truthy(&self::_answers_has_the_how(&[v_thing.clone(), v_memory.clone()])?) && rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        v_pool = rt::index(&rt::g(n::G_THING_REPLIES), &v_kind)?;
        if (rt::eq_str(&v_kind, "keeps") && rt::truthy(&rt::method(&rt::g(n::G_KEEP_ABOUT_SOMEONE), "search", &[v_clean.clone()], &[])?)) {
            v_pool = rt::index(&rt::g(n::G_THING_REPLIES), rt::k(K + 526 /* keeps_someone */))?;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_DECISION), "search", &[v_thing.clone()], &[])?) || (rt::eq_str(&v_kind, "want") && !rt::contains(&rt::g(n::G_DOING), &rt::index(&v_words, &V::Int(0))?)?)) {
            v_pool = V::tuple({ let mut l917: Vec<V> = Vec::new();
            for x918 in rt::iter(&v_pool)? {
            let v_option = x918;
            if !!{ let mut r919 = false;
            'g919: for x920 in rt::iter(&rt::g(n::G_TASK_ONLY))? {
            let v_bad = x920;
            if rt::contains(&v_option, &v_bad)? { r919 = true; break 'g919; }
            }
r919 } { continue; }
            l917.push(v_option.clone());
            }
l917 });
        }
        if !rt::truthy(&v_pool) {
            return Ok(V::None);
        }
        v_said = crate::memory::thread::your_words(&[v_thing.clone()])?;
        v_options = V::list({ let mut l921: Vec<V> = Vec::new();
        for x922 in rt::iter(&v_pool)? {
        let v_option = x922;
        l921.push(rt::method(&v_option, "format", &[], &[("x", v_said.clone()), ("X", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
l921 });
        return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(V::None);
}
static SIG__their_thing: rt::Sig = rt::Sig { name: "_their_thing", params: &["clean", "tokens", "memory", "understood"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks for a joke in so many words ("tell me a joke", "make me laugh").
///
/// A word boundary cannot tell a request from a report: `joke` is in "my mate made a joke about
/// my dad dying" as well as in "tell me a joke". This is the narrow reading, for the two places
/// where a joke must not arrive unless it was asked for: a thread with a death on it, and a line
/// reporting somebody else's joke.
pub fn _asks_outright(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok({ let o923 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_JOKE_ASK), "search", &[v_clean.clone()], &[])?)); if rt::truthy(&o923) { o923 } else { rt::method(&rt::strip(&v_clean)?, "startswith", &[rt::k(K + 527 /* joke */).clone()], &[])? } });
}
static SIG__asks_outright: rt::Sig = rt::Sig { name: "_asks_outright", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line was joined onto the topic it follows before it was read here.
///
/// The follow-up reader (`_follow_up_reading`) reads the earlier turn's words in front of the
/// ask, which is how "how many lessons will i need" reaches the driving entry. Read that way,
/// though, a word from a turn ago counts as a word in this line: "my mate made a joke about my
/// dad dying" followed by "what would you say to him" asked for a joke, one turn after a death,
/// and got a pun about a scarecrow. A joke is said to the line in front of the bot, and that
/// line was already read by the call before this one.
pub fn _joined_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(if rt::isa(&v_memory, &[B::dict]) { V::Bool(rt::truthy(&rt::get(&v_memory, rt::k(K + 528 /* joined_read */))?)) } else { V::Bool(false) });
}
static SIG__joined_read: rt::Sig = rt::Sig { name: "_joined_read", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short, clean joke, about the subject if the user named one.
pub fn _joke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_asked_by_name = V::Undef;
    let mut v_after_joke = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_key = V::Undef;
    let mut v_joke = V::Undef;
    if rt::truthy(&crate::understanding::kinds::verdicts_a_thing(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_joined_read(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_asked_by_name = self::_asks_for_a_joke(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if (!rt::truthy(&self::_asks_outright(&[v_clean.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_REPORTS_A_JOKE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_asks_outright(&[v_clean.clone()])?) && rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 529 /* loss */))?)) {
        return Ok(V::None);
    }
    v_after_joke = { let o927 = self::_last_was_joke(&[v_memory.clone()])?; if !rt::truthy(&o927) { o927 } else { { let o926 = V::Bool(rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(8))?); if !rt::truthy(&o926) { o926 } else { V::Bool({ let mut r924 = false;
    'g924: for x925 in rt::iter(&v_tokens)? {
    let v_t = x925;
    if rt::contains(rt::k(K + 530), &v_t)? { r924 = true; break 'g924; }
    }
r924 }) } } } };
    if !(rt::truthy(&v_asked_by_name) || rt::truthy(&v_after_joke) || (rt::contains(&v_tokens, rt::k(K + 527 /* joke */))? && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(10))? && !(rt::truthy(&rt::method(&rt::g(n::G_JOKE_ADVICE), "search", &[v_clean.clone()], &[])?) || rt::meets(&rt::b(B::set, &[v_tokens.clone()], &[])?, &rt::g(n::G_PICK_WORDS))?) && !rt::truthy(&rt::method(&rt::g(n::G_SELF_JOKE), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_subject = V::None;
    v_match = rt::b(B::re_search, &[rt::k(K + 531).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_subject = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?;
        if rt::contains(&rt::g(n::G__NOT_A_SUBJECT), &v_subject)? {
            v_subject = V::None;
        }
    }
    v_words = V::set({ let mut t928 = rt::Set::default();
    for x929 in rt::iter(&v_tokens)? {
    let v_t = x929;
    let y928 = rt::method(&v_t, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?;
    rt::set_put(&mut t928, y928)?;
    }
t928 });
    'l931: for x930 in rt::iter(&rt::method(&rt::g(n::G_JOKES), "items", &[], &[])?)? {
        let w932 = x930;
        let u932 = rt::unpack(&w932, 2)?;
        v_key = u932[0].clone();
        v_joke = u932[1].clone();
        if (rt::contains(&v_words, &v_key)? || rt::contains(&{ let o933 = v_subject.clone(); if rt::truthy(&o933) { o933 } else { rt::k(K + 0 /*  */).clone() } }, &v_key)?) {
            return Ok(v_joke.clone());
        }
    }
    'l935: for x934 in rt::iter(&rt::method(&rt::g(n::G_JOKES), "items", &[], &[])?)? {
        let w936 = x934;
        let u936 = rt::unpack(&w936, 2)?;
        v_key = u936[0].clone();
        v_joke = u936[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 73 /* \\b */), &v_key)?, rt::k(K + 532 /* s?\\b */))?, v_clean.clone()], &[])?) {
            return Ok(v_joke.clone());
        }
    }
    if rt::truthy(&v_subject) {
        return Ok(rt::add(&{ let mut s937 = String::new(); s937.push_str("I don't know a good "); rt::push_str(&mut s937, &v_subject); s937.push_str(" one, sorry. "); V::from(s937) }, &crate::compose::pick(&[rt::g(n::G_SHORT_JOKES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?)?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_SHORT_JOKES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__joke: rt::Sig = rt::Sig { name: "_joke", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line read as ordinary words, or None when that is what was typed anyway.
pub fn _normalised_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_norm = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_norm = rt::get(&v_understood, rt::k(K + 83 /* norm */))?;
    if (!rt::isa(&v_norm, &[B::list]) || !rt::truthy(&v_norm) || rt::eq(&v_norm, &rt::get(&v_understood, rt::k(K + 84 /* words */))?)) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[v_norm.clone()], &[])?);
}
static SIG__normalised_line: rt::Sig = rt::Sig { name: "_normalised_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True for a tiredness the line says goes on: "im tired all the time", "always exhausted".
pub fn _a_constant_tiredness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_TIRED_SAID), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_TIRED_PERSISTENT), "search", &[v_clean.clone()], &[])?))));
}
static SIG__a_constant_tiredness: rt::Sig = rt::Sig { name: "_a_constant_tiredness", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The reply to a length of time said on its own, when it is about a problem.
pub fn _standing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_length = V::Undef;
    let mut v_bucket = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last_bot = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_said = V::Undef;
    let mut v_subjects = V::Undef;
    let mut v_about = V::Undef;
    let mut v_subject = V::Undef;
    v_match = rt::method(&rt::g(n::G_STANDING_LINE), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_length = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 533 /* \\b(?:days?)\\b */).clone(), v_length.clone()], &[])?) {
        v_bucket = rt::k(K + 534 /* days */).clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 535 /* \\bweeks?\\b */).clone(), v_length.clone()], &[])?) {
            v_bucket = rt::k(K + 536 /* weeks */).clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 537 /* \\bmonths?\\b */).clone(), v_length.clone()], &[])?) {
                v_bucket = rt::k(K + 538 /* months */).clone();
            } else {
                if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 539 /* \\bsince\\b */).clone(), v_length.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 540).clone(), v_length.clone()], &[])?)) {
                    v_bucket = rt::k(K + 534 /* days */).clone();
                } else {
                    v_bucket = rt::k(K + 541 /* long */).clone();
                }
            }
        }
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    v_last_bot = rt::k(K + 0 /*  */).clone();
    'l940: for x938 in rt::iter(&rt::b(B::reversed, &[{ let o939 = v_turns.clone(); if rt::truthy(&o939) { o939 } else { rt::k(K + 49).clone() } }], &[])?)? {
        v_turn = x938;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 5 /* bot */))?)) {
            v_last_bot = rt::str(&{ let o941 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o941) { o941 } else { rt::k(K + 0 /*  */).clone() } });
            break 'l940;
        }
    }
    v_topic = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 145 /* topic */))? } else { V::None };
    v_said = if rt::isa(&v_topic, &[B::dict]) { rt::str(&{ let o942 = rt::get(&v_topic, rt::k(K + 92 /* text */))?; if rt::truthy(&o942) { o942 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    v_subjects = if rt::truthy(&v_said) { V::list(vec![v_said.clone()]) } else { V::list(vec![]) };
    'l945: for x943 in rt::iter(&rt::b(B::reversed, &[{ let o944 = v_turns.clone(); if rt::truthy(&o944) { o944 } else { rt::k(K + 49).clone() } }], &[])?)? {
        v_turn = x943;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 7 /* user */))?)) {
            let _ = rt::method(&v_subjects, "append", &[rt::str(&{ let o946 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o946) { o946 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            if rt::ge(&V::int(rt::len(&v_subjects)?), &V::Int(3))? {
                break 'l945;
            }
        }
    }
    v_about = rt::k(K + 0 /*  */).clone();
    'l948: for x947 in rt::iter(&v_subjects)? {
        v_subject = x947;
        if (rt::truthy(&v_subject) && (rt::truthy(&self::_feeling(&[v_subject.clone(), V::None, V::None, V::Bool(false)])?) || rt::truthy(&self::_stuck(&[v_subject.clone(), V::None])?) || rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_subject.clone()], &[])?) || rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[v_subject.clone()])?) || rt::truthy(&self::_a_constant_tiredness(&[v_subject.clone()])?))) {
            v_about = v_subject.clone();
            break 'l948;
        }
    }
    if (!rt::truthy(&v_about) && rt::truthy(&rt::method(&rt::g(n::G_A_THING_THAT_BREAKS), "search", &[rt::method(rt::k(K + 20 /*   */), "join", &[v_subjects.clone()], &[])?], &[])?)) {
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_STANDING_THING_REPLIES), &v_bucket)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASKED_HOW_LONG), "search", &[v_last_bot.clone()], &[])?) || rt::truthy(&v_about)) {
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_STANDING_WHAT_REPLIES), &v_bucket)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&v_about) && rt::truthy(&self::_feeling(&[v_about.clone(), V::None, V::None, V::Bool(false)])?) && rt::contains(&rt::g(n::G_STANDING_FEELING_REPLIES), &v_bucket)?) {
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_STANDING_FEELING_REPLIES), &v_bucket)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_STANDING_REPLIES), &v_bucket)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__standing: rt::Sig = rt::Sig { name: "_standing", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line with its spelling put right, in the person's own words (`plain`).
pub fn _repaired_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_plain = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_plain = rt::get(&v_understood, rt::k(K + 86 /* plain */))?;
    if (!rt::isa(&v_plain, &[B::str]) || !rt::truthy(&rt::strip(&v_plain)?)) {
        return Ok(V::None);
    }
    return Ok(v_plain.clone());
}
static SIG__repaired_line: rt::Sig = rt::Sig { name: "_repaired_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line does nothing but say the person does not know.
pub fn _says_dont_know(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    if (!rt::truthy(&v_tokens) || rt::gt(&V::int(rt::len(&v_tokens)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_DONT_KNOW), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&rt::b(B::set, &[v_tokens.clone()], &[])?, &rt::g(n::G_DONT_KNOW_FILLER))?));
}
static SIG__says_dont_know: rt::Sig = rt::Sig { name: "_says_dont_know", params: &["clean", "tokens"], positional: 2, vararg: false, kwarg: false };

/// The arbiter's `CLAIMS_INSTEAD`: this line's next step is this module's answer.
///
/// "i tried that and it didn't work" after a how-to is a report on the advice, and the composer
/// claims those lines as it comes, so its own line - how to say the attempt went - is what the
/// person got even when this module had the next step in the thread ("a plumber, with the plunger
/// and the trap already ruled out"). Said here rather than in the arbiter because only the module
/// that has the answer can say whether it has one: `tried.pool_for` is the same reading that
/// produces the reply below, so a line it reads as a plain report that the answer did not work is
/// the line, and nothing else is claimed.
///
/// No is the safe answer, and it is also the common one: with no pool, or a report that carries
/// its own verdict ("that helped a bit", "it made it worse"), the composer's outcome line keeps
/// the turn.
pub fn claims_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o949 = v_text.clone(); if rt::truthy(&o949) { o949 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&self::_a_bare_acknowledgement(&[v_clean.clone()])?) && rt::truthy(&self::_the_heavy_line(&[v_memory.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&crate::memory::portions::an_ask(&[v_clean.clone(), v_memory.clone()])?) || rt::truthy(&crate::memory::portions::a_count_to_fill(&[v_clean.clone(), v_memory.clone()])?) || rt::truthy(&crate::memory::portions::a_bare_count_to_fill(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(true));
    }
    let r950: Result<(), rt::Exc> = 't950: {
        if rt::truthy(&rt::tr!('t950, crate::memory::tried::pool_for(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e950) = r950 {
        {
        }
    }
    if (rt::truthy(&self::_a_repair_is_open(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_NOT_TALKING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REGRET_DEED), "search", &[v_clean.clone()], &[])?)));
}
static SIG_claims_instead: rt::Sig = rt::Sig { name: "claims_instead", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the apology match leaves no question of its own behind it.
pub fn _only_the_apology(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_rest = if rt::truthy(&v_match) { rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)? } else { v_clean.clone() };
    v_words = V::list({ let mut l951: Vec<V> = Vec::new();
    for x952 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x952;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l951.push(v_word.clone());
    }
l951 });
    return Ok(V::Bool(rt::lt(&V::int(rt::len(&V::list({ let mut l953: Vec<V> = Vec::new();
    for x954 in rt::iter(&v_words)? {
    let v_word = x954;
    if !!rt::contains(&rt::g(n::G_CHAT_SCATTER_LEFTOVER), &v_word)? { continue; }
    l953.push(v_word.clone());
    }
l953 }))?), &V::Int(2))?));
}
static SIG__only_the_apology: rt::Sig = rt::Sig { name: "_only_the_apology", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// A reply to an apology for how the chat is going, naming what the chat is holding.
///
/// Returns None when the line is not that, and None too when the chat is empty: a scatter
/// apology on turn one of a chat has nothing to show for itself, and the "ask away" replies
/// already there are the better answer.
pub fn _chat_scatter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_shape = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_with_a_list = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_held = V::Undef;
    let mut v_said = V::Undef;
    v_shape = rt::method(&rt::g(n::G_CHAT_SCATTER), "search", &[v_clean.clone()], &[])?;
    v_asks = rt::method(&rt::g(n::G_CHAT_SCATTER_ASKS), "search", &[v_clean.clone()], &[])?;
    if !(rt::truthy(&v_shape) || rt::truthy(&v_asks)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CHAT_SCATTER_NOT), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_CHAT_SCATTER_CTX), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_only_the_apology(&[v_clean.clone(), { let o955 = v_shape.clone(); if rt::truthy(&o955) { o955 } else { v_asks.clone() } }])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_shape) {
        let p956_0 = rt::g(n::G_CHAT_SCATTER_REPLIES);
        let p956_1 = rt::g(n::G_CHAT_SCATTER_ALONE);
        v_with_a_list = p956_0;
        v_alone = p956_1;
    } else {
        let p957_0 = rt::g(n::G_CHAT_ASKING_REPLIES);
        let p957_1 = rt::g(n::G_CHAT_ASKING_ALONE);
        v_with_a_list = p957_0;
        v_alone = p957_1;
    }
    v_held = crate::memory::thread::on_the_table(&[v_memory.clone(), V::Int(3)])?;
    if rt::ge(&V::int(rt::len(&v_held)?), &V::Int(2))? {
        v_said = crate::memory::thread::in_a_list(&[v_held.clone()])?;
        return Ok(crate::compose::pick(&[V::list({ let mut l958: Vec<V> = Vec::new();
        for x959 in rt::iter(&v_with_a_list)? {
        let v_option = x959;
        l958.push(rt::method(&v_option, "format", &[], &[("list", v_said.clone())])?);
        }
l958 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&v_held) || rt::truthy(&v_shape)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_alone.clone()], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(V::None);
}
static SIG__chat_scatter: rt::Sig = rt::Sig { name: "_chat_scatter", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for the deed, because a missed day and a call that was never made differ.
pub fn _the_deed_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_deed = a[0].clone();
    if rt::eq_str(&v_deed, "forgot a date") {
        return Ok(rt::g(n::G_FORGOT_DATE_REPLIES));
    }
    if rt::eq_str(&v_deed, "left it too long") {
        return Ok(rt::g(n::G_LEFT_IT_TOO_LONG_REPLIES));
    }
    return Ok(rt::g(n::G_DEED_REPLIES));
}
static SIG__the_deed_pool: rt::Sig = rt::Sig { name: "_the_deed_pool", params: &["deed"], positional: 1, vararg: false, kwarg: false };

/// The words asked for after a deed: a missed day has its own sentence to say.
pub fn _the_words_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_deed = a[0].clone();
    return Ok(if rt::eq_str(&v_deed, "forgot a date") { rt::g(n::G_FORGOT_DATE_WORDS) } else { rt::g(n::G_DEED_WORDS) });
}
static SIG__the_words_pool: rt::Sig = rt::Sig { name: "_the_words_pool", params: &["deed"], positional: 1, vararg: false, kwarg: false };

/// True when a card of its own answers this deed, so the turn is that card's.
///
/// "i shouted at them again tonight" has a card naming the deed and the next step, and the
/// composer's short repair is a step down from it. Only the deeds that had such a card on main
/// are let through (`DEEDS_WITH_A_CARD`): for the rest, what answered the line was written for
/// the person it happened to, which is the whole reason the composer took the turn.
pub fn _an_entry_answers_the_deed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    if !rt::contains(&rt::g(n::G_DEEDS_WITH_A_CARD), &crate::compose::repair::deed_of(&[v_clean.clone()])?)? {
        return Ok(V::Bool(false));
    }
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let r960: Result<(), rt::Exc> = 't960: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t960, crate::knowledge::lookup::find(&[v_read.clone(), V::None, V::None, V::Bool(false)])))));
        Ok(())
    };
    if let Err(e960) = r960 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__an_entry_answers_the_deed: rt::Sig = rt::Sig { name: "_an_entry_answers_the_deed", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _said_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&crate::compose::repair::owns_the_deed(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG_NOT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG_LOST), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG_TO_AN_ANIMAL), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG_TO_A_PROFESSIONAL), "search", &[v_clean.clone()], &[])?))));
}
static SIG__said_wrong: rt::Sig = rt::Sig { name: "_said_wrong", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the speech verb at `start` has the person themself as its speaker.
pub fn _own_deed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_opening = V::Undef;
    v_opening = rt::slice(&v_clean, &rt::b(B::max, &[rt::generator({ let mut l961: Vec<V> = Vec::new();
    for x962 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BOUNDARY), "finditer", &[rt::slice(&v_clean, &V::None, &v_start, &V::None)?], &[])?)? {
    let v_b = x962;
    l961.push(rt::method(&v_b, "end", &[], &[])?);
    }
l961 })], &[("default", V::Int(0))])?, &v_start, &V::None)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON_DEED), "match", &[v_opening.clone()], &[])?) || !rt::truthy(&rt::strip(&v_opening)?))));
}
static SIG__own_deed: rt::Sig = rt::Sig { name: "_own_deed", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

pub fn _said_unkindly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_matched = V::Undef;
    if (rt::truthy(&self::_said_wrong(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_I_SAID), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l964: for x963 in rt::iter(&rt::method(&rt::g(n::G_SAID_UNKINDLY), "finditer", &[v_clean.clone()], &[])?)? {
        v_matched = x963;
        if (rt::truthy(&rt::method(&rt::g(n::G_FEELING_CLAUSE), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_matched, "start", &[rt::k(K + 273 /* word */).clone()], &[])?, &V::None)?], &[])?) && rt::truthy(&self::_own_deed(&[v_clean.clone(), rt::method(&v_matched, "start", &[], &[])?])?)) {
            continue 'l964;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__said_unkindly: rt::Sig = rt::Sig { name: "_said_unkindly", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_narrowed = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_hoped = V::Undef;
    let mut v_resized = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_greeted = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_retry = V::Undef;
    if rt::truthy(&crate::memory::when::asks_what_today_is(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_step = if rt::isa(&v_memory, &[B::dict]) { crate::memory::plan::carry_on(&[v_text.clone(), v_memory.clone()])? } else { V::None };
    if !rt::is_none(&v_step) {
        return Ok(v_step.clone());
    }
    if !(rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 544 /* greet */))?)) {
        v_answer = crate::memory::obstacle::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    if !(rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 544 /* greet */))?)) {
        v_narrowed = crate::memory::ack::a_limit_for_the_plan(&[v_text.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_narrowed) {
            return Ok(v_narrowed.clone());
        }
    }
    v_theirs = crate::memory::matters::what_they_say(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_theirs) {
        return Ok(v_theirs.clone());
    }
    v_hoped = crate::memory::hope::answer_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_hoped) {
        return Ok(v_hoped.clone());
    }
    v_resized = crate::memory::size::answer_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_resized) {
        return Ok(v_resized.clone());
    }
    v_reply = self::_respond(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if (rt::is_none(&v_reply) || rt::truthy(&self::_the_same_answer_again(&[v_reply.clone(), v_memory.clone(), v_text.clone()])?)) {
        v_fixed = crate::compose::verdict::the_fix_asked(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_fixed) {
            v_reply = v_fixed.clone();
        }
    }
    if (!rt::is_none(&v_reply) && rt::truthy(&self::_the_same_answer_again(&[v_reply.clone(), v_memory.clone(), v_text.clone()])?) && !(rt::truthy(&crate::memory::repeat::asks_to_put_it_right(&[v_text.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_A_REPEAT_LEAD), "match", &[v_reply.clone()], &[])?))) {
        v_reply = V::None;
    }
    v_greeted = if rt::isa(&v_memory, &[B::dict]) { rt::method(&v_memory, "pop", &[rt::k(K + 544 /* greet */).clone(), V::None], &[])? } else { V::None };
    if rt::truthy(&v_greeted) {
        if rt::is_none(&v_reply) {
            return Ok(self::_reply(&[rt::k(K + 545 /* meet */).clone(), v_memory.clone(), v_greeted.clone(), rt::default(n::G__reply, 3)])?);
        }
        v_reply = crate::compose::greet_with(&[v_greeted.clone(), v_reply.clone()])?;
    }
    if !rt::is_none(&v_reply) {
        return Ok(v_reply.clone());
    }
    v_typed = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    'l966: for x965 in rt::iter(&V::tuple(vec![self::_repaired_line(&[v_memory.clone()])?, self::_normalised_line(&[v_memory.clone()])?]))? {
        v_retry = x965;
        if (rt::is_none(&v_retry) || rt::eq(&rt::strip(&v_retry)?, &v_typed)) {
            continue 'l966;
        }
        if rt::gt(&V::int(rt::len(&self::_tokens(&[v_retry.clone()])?)?), &V::Int(8))? {
            continue 'l966;
        }
        v_reply = self::_respond(&[v_retry.clone(), v_memory.clone(), V::Bool(false)])?;
        if !rt::is_none(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(self::_follow_up_reading(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a reply is one of the lines a heavy feeling is answered with.
///
/// A mood pool answers a line that says how the person is; it is not an answer to a question
/// about what to do next. "im feeling down today" / "i dont know why" / "can you help" read
/// with the topic in front of it reached the sad pool and handed back "That sounds rough ...",
/// which is a stock line that fits any message and answers no ask at all.
pub fn _a_mood_pool_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    v_flat = self::_words_only(&[v_said.clone()])?;
    if !rt::truthy(&v_flat) {
        return Ok(V::Bool(false));
    }
    'l968: for x967 in rt::iter(&rt::g(n::G_HEAVY_FEELINGS))? {
        v_kind = x967;
        'l971: for x969 in rt::iter(&{ let o970 = rt::get(&rt::g(n::G_REPLIES), &v_kind)?; if rt::truthy(&o970) { o970 } else { rt::k(K + 49).clone() } })? {
            v_line = x969;
            if (rt::isa(&v_line, &[B::str]) && rt::eq(&self::_words_only(&[v_line.clone()])?, &v_flat)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_mood_pool_line: rt::Sig = rt::Sig { name: "_a_mood_pool_line", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer already on the screen that answers this ask, or None.
///
/// A follow-up that asks for a part of what they were just told - "how much do they cost" after
/// the driving answer had already said "Lessons run 25 to 40 pounds an hour" - names no entry of
/// its own, so the carry led back to the entry that had answered and the line got the search
/// hedge with the answer two lines up. `bot/memory/narrow.py` reads the property the line asks
/// for (money, time, heat, amount, distance, order) off a paragraph, and it returns None rather
/// than guess, so a line whose part cannot be found safely is left to the fallback as before.
pub fn _a_part_of_the_answer_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_asked_rates = V::Undef;
    let mut v_part = V::Undef;
    let mut v_last_rates = V::Undef;
    v_last = rt::k(K + 0 /*  */).clone();
    v_previous = rt::k(K + 0 /*  */).clone();
    'l974: for x972 in rt::iter(&rt::b(B::reversed, &[{ let o973 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o973) { o973 } else { rt::k(K + 49).clone() } }], &[])?)? {
        v_turn = x972;
        if rt::isa(&v_turn, &[B::dict]) {
            if (!rt::truthy(&v_last) && rt::truthy(&rt::get(&v_turn, rt::k(K + 5 /* bot */))?)) {
                v_last = rt::str(&rt::index(&v_turn, rt::k(K + 5 /* bot */))?);
            }
            if rt::truthy(&rt::get(&v_turn, rt::k(K + 7 /* user */))?) {
                v_previous = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 7 /* user */))?))?)?], &[])?;
                break 'l974;
            }
        }
    }
    if !rt::truthy(&rt::strip(&v_last)?) {
        return Ok(V::None);
    }
    v_asked = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o975 = v_clean.clone(); if rt::truthy(&o975) { o975 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&v_asked) && rt::truthy(&v_previous) && (rt::eq(&v_asked, &v_previous) || rt::contains(&v_previous, &v_asked)?)) {
        return Ok(V::None);
    }
    v_cause = crate::memory::again::the_cause_said_again(&[v_last.clone(), v_memory.clone()])?;
    if rt::truthy(&v_cause) {
        return Ok(v_cause.clone());
    }
    let _ = rt::import_from(crate::memory::narrow::ID, "NO_SET_TIME")?;
    let _ = rt::import_from(crate::memory::narrow::ID, "narrow")?;
    let _ = rt::import_from(crate::memory::topics::ID, "_the_rates_in")?;
    v_asked_rates = crate::memory::topics::_the_rates_in(&[v_clean.clone()])?;
    if (rt::truthy(&v_asked_rates) && !rt::meets(&v_asked_rates, &crate::memory::topics::_the_rates_in(&[v_last.clone()])?)?) {
        return Ok(V::None);
    }
    let r976: Result<(), rt::Exc> = 't976: {
        v_part = rt::tr!('t976, crate::memory::narrow::narrow(&[v_last.clone(), v_clean.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)]));
        Ok(())
    };
    if let Err(e976) = r976 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(V::None);
    }
    if rt::eq(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&v_part)?)?], &[])?, &rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&v_last)?)?], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 546 /* \\d */).clone(), v_part.clone()], &[])?) && !rt::truthy(&rt::method(&v_part, "startswith", &[rt::g(crate::memory::narrow::n::G_NO_SET_TIME)], &[])?)) {
        return Ok(V::None);
    }
    v_last_rates = crate::memory::topics::_the_rates_in(&[v_last.clone()])?;
    if (rt::truthy(&v_last_rates) && !rt::meets(&crate::memory::topics::_the_rates_in(&[v_part.clone()])?, &v_last_rates)?) {
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_part)?);
}
static SIG__a_part_of_the_answer_they_have: rt::Sig = rt::Sig { name: "_a_part_of_the_answer_they_have", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the last line said is the one the newest topic began on.
///
/// A topic record remembers the turn it started on (`memory["topics"][-1]["turn"]`, and the
/// list holds the topic the last line touched last), so a follow-up that adds to a topic begun
/// earlier carries it without starting one: "should i talk to the school" is the school-start
/// topic still, six turns after it was said. Nothing about the words tells those apart - a
/// follow-up names as much as any line - so the record is what says it.
pub fn _the_newest_line_started_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_records = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_record = V::Undef;
    v_records = rt::get(&v_memory, rt::k(K + 109 /* topics */))?;
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if (!rt::isa(&v_records, &[B::list]) || !rt::truthy(&v_records) || !rt::isa(&v_turns, &[B::list])) {
        return Ok(V::Bool(false));
    }
    v_record = rt::index(&v_records, &V::Int(-1))?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::get(&v_record, rt::k(K + 148 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)));
}
static SIG__the_newest_line_started_the_topic: rt::Sig = rt::Sig { name: "_the_newest_line_started_the_topic", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer already on the screen that says whether it is safe, or what to
/// do about it. A yes/no follow-up - "is it safe to drive", "is it ruined", "is that too late" -
/// asks for a part of the card they were just given, and the card has it in words rather than in
/// a figure. A line that asks for a figure is not read here (that is `narrow`'s).
pub fn _the_verdict_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_last = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_asked = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o977 = v_clean.clone(); if rt::truthy(&o977) { o977 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_asked) || !rt::truthy(&rt::method(&rt::g(n::G_EVERY_YES_NO_OPEN), "match", &[v_asked.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_FIGURE), "search", &[v_asked.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEW_CONDITION), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_ASKS_WHERE), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    v_last = rt::k(K + 0 /*  */).clone();
    v_previous = rt::k(K + 0 /*  */).clone();
    'l980: for x978 in rt::iter(&rt::b(B::reversed, &[{ let o979 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o979) { o979 } else { rt::k(K + 49).clone() } }], &[])?)? {
        v_turn = x978;
        if rt::isa(&v_turn, &[B::dict]) {
            if (!rt::truthy(&v_last) && rt::truthy(&rt::get(&v_turn, rt::k(K + 5 /* bot */))?)) {
                v_last = rt::str(&rt::index(&v_turn, rt::k(K + 5 /* bot */))?);
            }
            if rt::truthy(&rt::get(&v_turn, rt::k(K + 7 /* user */))?) {
                v_previous = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 7 /* user */))?))?)?], &[])?;
                break 'l980;
            }
        }
    }
    if !rt::truthy(&rt::strip(&v_last)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_previous) && (rt::eq(&v_asked, &v_previous) || rt::contains(&v_previous, &v_asked)?)) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l981: Vec<V> = Vec::new();
    for x982 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 237 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_last)?], &[])?)? {
    let v_one = x982;
    l981.push(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&v_one)?], &[])?);
    }
l981 });
    'l984: for x983 in rt::iter(&rt::slice(&v_sentences, &V::Int(1), &V::None, &V::None)?)? {
        v_said = x983;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(4))? || !rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT), "search", &[v_said.clone()], &[])?)) {
            continue 'l984;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_WHEN_TO_GET_HELP), "search", &[v_said.clone()], &[])?) {
            continue 'l984;
        }
        return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 547).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 548 /* . */))? });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_PRICE), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_REPEAT_FRAME), "search", &[v_last.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_STATE_ASK), "match", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    v_named = rt::freeze({ let mut t985 = rt::Set::default();
    for x986 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 549 /* [a-z']{4,} */).clone(), v_previous.clone()], &[])?)? {
    let v_word = x986;
    if !!rt::contains(&rt::g(n::G_A_VERDICT_FILLER), &v_word)? { continue; }
    let y985 = v_word.clone();
    rt::set_put(&mut t985, y985)?;
    }
t985 });
    'l988: for x987 in rt::iter(&rt::slice(&v_sentences, &V::Int(1), &V::Int(3), &V::None)?)? {
        v_said = x987;
        if rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(4))? {
            continue 'l988;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_DOES_SOMETHING), "match", &[v_said.clone()], &[])?) || !(rt::truthy(&rt::method(&rt::g(n::G_A_STATE_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_REASSURES), "search", &[v_said.clone()], &[])?))) {
            continue 'l988;
        }
        if rt::truthy(&rt::method(&v_named, "intersection", &[rt::b(B::re_findall, &[rt::k(K + 549 /* [a-z']{4,} */).clone(), rt::lower(&v_said)?], &[])?], &[])?) {
            return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 547).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 548 /* . */))? });
        }
    }
    return Ok(V::None);
}
static SIG__the_verdict_in: rt::Sig = rt::Sig { name: "_the_verdict_in", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the topic was set in the last few lines, so the chat is still in it.
///
/// A reply that is the newest topic's answer word for word can be walked past into the topic
/// before it, but only into one the person is still in. "my son is starting secondary school" /
/// ... / "hes quite anxious anyway" / "should i talk to the school" / "when should i do that" is
/// one exchange and the answer the ask wants is the anxious line's. A subject left several
/// turns ago is not brought back that way: "my passport runs out in june" / "were going to
/// spain in august" / ... / "what does that cost" got the Spain card on a passport question
/// when the walk was allowed to go that far back.
pub fn _a_topic_still_in_this_exchange(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_records = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_record = V::Undef;
    let mut v_began = V::Undef;
    v_records = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 109 /* topics */))? } else { V::None };
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::isa(&v_records, &[B::list]) || !rt::isa(&v_turns, &[B::list])) {
        return Ok(V::Bool(false));
    }
    'l990: for x989 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x989;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l990;
        }
        if !rt::eq(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o991 = rt::get(&v_record, rt::k(K + 92 /* text */))?; if rt::truthy(&o991) { o991 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_topic) {
            continue 'l990;
        }
        v_began = rt::get(&v_record, rt::k(K + 148 /* turn */))?;
        if !rt::isa(&v_began, &[B::int]) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::le(&rt::sub(&V::int(rt::len(&v_turns)?), &v_began)?, &V::Int(3))?));
    }
    return Ok(V::Bool(false));
}
static SIG__a_topic_still_in_this_exchange: rt::Sig = rt::Sig { name: "_a_topic_still_in_this_exchange", params: &["topic", "memory"], positional: 2, vararg: false, kwarg: false };

/// A follow-up read again with the topic it follows, when the line on its own found nothing.
///
/// The words a knowledge entry is keyed on are often in the earlier line rather than in the
/// ask: "how many lessons will i need" after "im learning to drive" names no subject, so the
/// line as typed reached no entry and the bot hedged, while the same question with the topic
/// written out - "im learning to drive how many lessons will i need" - is answered. Nothing is
/// read this way until the line has failed on its own, mid-emergency the topic starts again
/// from the line itself, and the sentence just given is never said twice.
pub fn _follow_up_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_verdict = V::Undef;
    let mut v_part = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_topics_said = V::Undef;
    let mut v_recent_said = V::Undef;
    let mut v_readings = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_stay = V::Undef;
    let mut v_carries_past_the_newest = V::Undef;
    let mut v_index = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_reading_memory = V::Undef;
    let mut v_said = V::Undef;
    let mut v_current = V::Undef;
    if (rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) || rt::truthy(&self::_reads_as_distress(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_verdict = self::_the_verdict_in(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    if !rt::truthy(&self::_bare_ask(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::narrow::ID, "NO_SET_TIME")?;
    v_part = self::_a_part_of_the_answer_they_have(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_part) && rt::truthy(&rt::method(&v_part, "startswith", &[rt::g(crate::memory::narrow::n::G_NO_SET_TIME)], &[])?)) {
        return Ok(v_part.clone());
    }
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 60 /* understood */))?, &[B::dict]) && rt::truthy(&rt::get(&rt::index(&v_memory, rt::k(K + 60 /* understood */))?, rt::k(K + 82 /* about_bot_kind */))?)) {
        return Ok(V::None);
    }
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 60 /* understood */))?, &[B::dict]) && rt::truthy(&rt::get(&rt::index(&v_memory, rt::k(K + 60 /* understood */))?, rt::k(K + 550 /* someone_new */))?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::topics::ID, "context")?;
    let _ = rt::import_from(crate::memory::topics::ID, "a_stay_with_the_place")?;
    let _ = rt::import_from(crate::memory::topics::ID, "asks_how_long_to_stay")?;
    let _ = rt::import_from(crate::memory::topics::ID, "the_city_of")?;
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    v_topics_said = V::list({ let mut l992: Vec<V> = Vec::new();
    for x993 in rt::iter(&rt::b(B::reversed, &[crate::memory::topics::context(&[v_memory.clone(), V::Int(3)])?], &[])?)? {
    let v_line = x993;
    l992.push(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o994 = v_line.clone(); if rt::truthy(&o994) { o994 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
    }
l992 });
    v_recent_said = V::list({ let mut l995: Vec<V> = Vec::new();
    for x996 in rt::iter(&rt::slice(&{ let o997 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o997) { o997 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x996;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l995.push(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o998 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o998) { o998 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
    }
l995 });
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 60 /* understood */))?, &[B::dict]) && rt::eq_str(&rt::get(&rt::index(&v_memory, rt::k(K + 60 /* understood */))?, rt::k(K + 70 /* kind */))?, "question") && { let mut r999 = false;
    'g999: for x1000 in rt::iter(&V::tuple({ let mut i1001: Vec<V> = Vec::new();
i1001.extend(rt::collect(&v_topics_said)?);
i1001.extend(rt::collect(&v_recent_said)?); i1001 }))? {
    let v_line = x1000;
    if rt::truthy(&rt::method(&rt::g(n::G__NO_REASON), "match", &[v_line.clone()], &[])?) { r999 = true; break 'g999; }
    }
r999 }) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_topics_said) && rt::truthy(&self::_nothing_was_heard(&[v_memory.clone(), rt::index(&v_topics_said, &V::Int(0))?])?)) {
        return Ok(V::None);
    }
    if { let mut r1002 = false;
    'g1002: for x1003 in rt::iter(&v_topics_said)? {
    let v_topic = x1003;
    if rt::truthy(&self::_reads_as_distress(&[v_topic.clone()])?) { r1002 = true; break 'g1002; }
    }
r1002 } {
        return Ok(V::None);
    }
    v_readings = V::list(vec![]);
    'l1005: for x1004 in rt::iter(&v_topics_said)? {
        v_topic = x1004;
        if (!rt::truthy(&v_topic) || rt::eq(&v_topic, &v_clean) || rt::truthy(&crate::memory::topics::names_nothing(&[v_topic.clone()])?)) {
            continue 'l1005;
        }
        if rt::truthy(&self::_names_its_own_thing(&[v_text.clone(), v_topic.clone()])?) {
            continue 'l1005;
        }
        v_stay = crate::memory::topics::a_stay_with_the_place(&[v_clean.clone(), v_topic.clone()])?;
        if !rt::is_none(&v_stay) {
            let _ = rt::method(&v_readings, "append", &[V::tuple(vec![v_topic.clone(), v_stay.clone()])], &[])?;
        } else {
            if (rt::truthy(&crate::memory::topics::asks_how_long_to_stay(&[v_clean.clone()])?) && rt::truthy(&crate::memory::topics::the_city_of(&[v_topic.clone()])?)) {
                continue 'l1005;
            } else {
                let _ = rt::method(&v_readings, "append", &[V::tuple(vec![v_topic.clone(), rt::add(&rt::add(&v_topic, rt::k(K + 20 /*   */))?, &v_clean)?])], &[])?;
            }
        }
    }
    if !rt::truthy(&v_readings) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    v_carries_past_the_newest = { let o1008 = crate::memory::topics::names_nothing(&[v_clean.clone()])?; if !rt::truthy(&o1008) { o1008 } else { { let o1007 = V::Bool(!rt::truthy(&v_topics_said)); if rt::truthy(&o1007) { o1007 } else { { let o1006 = crate::memory::topics::names_nothing(&[rt::index(&v_topics_said, &V::Int(0))?])?; if rt::truthy(&o1006) { o1006 } else { V::Bool(!rt::truthy(&self::_the_newest_line_started_the_topic(&[v_memory.clone()])?)) } } } } } };
    'l1010: for x1009 in rt::iter(&rt::b(B::enumerate, &[v_readings.clone()], &[])?)? {
        let w1011 = x1009;
        let u1011 = rt::unpack(&w1011, 2)?;
        v_index = u1011[0].clone();
        let w1012 = u1011[1].clone();
        let u1012 = rt::unpack(&w1012, 2)?;
        v_topic = u1012[0].clone();
        v_reading = u1012[1].clone();
        if (rt::truthy(&v_index) && !rt::truthy(&v_carries_past_the_newest)) {
            return Ok(V::None);
        }
        if rt::eq(&v_reading, &v_clean) {
            continue 'l1010;
        }
        v_reading_memory = rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?;
        let w1013 = crate::understanding::understand(&[v_reading.clone(), v_reading_memory.clone()])?;
        rt::set_index(&v_reading_memory, rt::k(K + 60 /* understood */), w1013)?;
        let w1014 = V::Bool(true);
        rt::set_index(&v_reading_memory, rt::k(K + 528 /* joined_read */), w1014)?;
        v_said = rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_reading.clone(), v_reading_memory.clone()], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&self::_said_before(&[v_said.clone(), v_memory.clone()])?)) {
            if (rt::truthy(&rt::get(&v_memory, rt::k(K + 551 /* entry_answer */))?) || rt::truthy(&rt::get(&v_memory, rt::k(K + 552 /* entry_answers */))?)) {
                v_part = self::_a_part_of_the_answer_they_have(&[v_clean.clone(), v_memory.clone()])?;
                if rt::truthy(&v_part) {
                    return Ok(v_part.clone());
                }
                continue 'l1010;
            }
            v_said = self::_respond(&[v_reading.clone(), v_reading_memory.clone(), V::Bool(true)])?;
            v_current = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
            if (rt::truthy(&v_said) && rt::isa(&v_current, &[B::dict]) && rt::eq_str(&rt::get(&v_current, rt::k(K + 70 /* kind */))?, "question") && rt::truthy(&self::_a_mood_pool_line(&[v_said.clone()])?)) {
                v_said = V::None;
            }
            if (rt::truthy(&v_said) && rt::truthy(&self::_says_nothing_about_the_ask(&[v_said.clone()])?)) {
                v_said = V::None;
            }
        }
        if !rt::truthy(&v_said) {
            continue 'l1010;
        }
        if (rt::truthy(&self::_said_before(&[v_said.clone(), v_memory.clone()])?) || rt::truthy(&self::_said_before(&[{ let o1015 = crate::memory::again::unframed(&[v_said.clone()])?; if rt::truthy(&o1015) { o1015 } else { v_said.clone() } }, v_memory.clone()])?)) {
            v_part = self::_a_part_of_the_answer_they_have(&[v_clean.clone(), v_memory.clone()])?;
            if rt::truthy(&v_part) {
                return Ok(v_part.clone());
            }
            if (rt::eq(&v_index, &V::Int(0)) && rt::truthy(&rt::slice(&v_topics_said, &V::Int(1), &V::Int(2), &V::None)?) && rt::truthy(&self::_a_topic_still_in_this_exchange(&[rt::index(&v_topics_said, &V::Int(1))?, v_memory.clone()])?)) {
                continue 'l1010;
            }
            return Ok(V::None);
        }
        if !rt::truthy(&self::_says_the_kind(&[v_clean.clone(), v_said.clone()])?) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_asks_what_they_said(&[v_said.clone(), v_memory.clone()])?) {
            continue 'l1010;
        }
        if !rt::truthy(&self::_about_the_topic(&[v_reading.clone(), v_reading_memory.clone(), v_topic.clone()])?) {
            continue 'l1010;
        }
        return Ok(v_said.clone());
    }
    return Ok(V::None);
}
static SIG__follow_up_reading: rt::Sig = rt::Sig { name: "_follow_up_reading", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a line is about ending it, or about being at the end of what they can take.
pub fn _reads_as_distress(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DISTRESS), "search", &[rt::add(&rt::add(rt::k(K + 20 /*   */), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1016 = v_line.clone(); if rt::truthy(&o1016) { o1016 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 20 /*   */))?], &[])?)));
}
static SIG__reads_as_distress: rt::Sig = rt::Sig { name: "_reads_as_distress", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line a topic came from was answered by the fallback, so nothing was taken.
pub fn _nothing_was_heard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_records = V::Undef;
    let mut v_record = V::Undef;
    let mut v_index = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    v_records = rt::get(&v_memory, rt::k(K + 109 /* topics */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::isa(&v_records, &[B::list])) {
        return Ok(V::Bool(false));
    }
    'l1018: for x1017 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x1017;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l1018;
        }
        if !rt::eq(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1019 = rt::get(&v_record, rt::k(K + 92 /* text */))?; if rt::truthy(&o1019) { o1019 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_topic) {
            continue 'l1018;
        }
        v_index = rt::get(&v_record, rt::k(K + 148 /* turn */))?;
        if (!rt::isa(&v_index, &[B::int]) || !{ let c1020_0 = V::Int(0); let c1020_1 = v_index.clone(); rt::le(&c1020_0, &c1020_1)? && { let c1020_2 = V::int(rt::len(&v_turns)?); rt::lt(&c1020_1, &c1020_2)? } }) {
            return Ok(V::Bool(false));
        }
        v_turn = if rt::isa(&rt::index(&v_turns, &v_index)?, &[B::dict]) { rt::index(&v_turns, &v_index)? } else { V::dict(rt::Dict::default()) };
        return Ok(V::Bool(rt::contains(&rt::g(n::G_HEARD_NOTHING), &rt::get(&v_turn, rt::k(K + 6 /* module */))?)?));
    }
    return Ok(V::Bool(false));
}
static SIG__nothing_was_heard: rt::Sig = rt::Sig { name: "_nothing_was_heard", params: &["memory", "topic"], positional: 2, vararg: false, kwarg: false };

/// A reply that asks how long it has been going on when the person has just said.
///
/// The pools are written for a line that has not said yet, and a widened reading puts the
/// person's own words back in front of the ask: "ive been like this since about march" plus
/// "what should i do" is read as a fresh line, so the pool's question comes back at somebody
/// who answered it last turn. `compose.trouble.DURATION` is the same reading of a duration.
pub fn _asks_what_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_TIME_ASK), "search", &[rt::str(&{ let o1022 = v_said.clone(); if rt::truthy(&o1022) { o1022 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::compose::trouble::ID, "DURATION")?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    'l1024: for x1023 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) }], &[])?)? {
        v_turn = x1023;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1024;
        }
        v_line = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1025 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o1025) { o1025 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(crate::compose::trouble::n::G_DURATION), "search", &[rt::add(&rt::add(rt::k(K + 20 /*   */), &v_line)?, rt::k(K + 20 /*   */))?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_what_they_said: rt::Sig = rt::Sig { name: "_asks_what_they_said", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of a knowledge entry's first key part: what that entry says it is about.
pub fn _the_entrys_own_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_first = V::Undef;
    let mut v_options = V::Undef;
    let mut v_found = V::Undef;
    let mut v_option = V::Undef;
    let mut v_word = V::Undef;
    v_key = { let o1026 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 176 /* key */).clone(), rt::k(K + 49).clone()], &[])?; if rt::truthy(&o1026) { o1026 } else { rt::k(K + 49).clone() } };
    v_first = if rt::truthy(&v_key) { rt::index(&v_key, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
    v_options = if rt::isa(&v_first, &[B::str]) { V::tuple(vec![v_first.clone()]) } else { rt::b(B::tuple, &[{ let o1027 = v_first.clone(); if rt::truthy(&o1027) { o1027 } else { rt::k(K + 49).clone() } }], &[])? };
    v_found = rt::b(B::set, &[], &[])?;
    'l1029: for x1028 in rt::iter(&v_options)? {
        v_option = x1028;
        'l1031: for x1030 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_option))?)?)? {
            v_word = x1030;
            let _ = rt::method(&v_found, "add", &[{ let o1032 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?; if rt::truthy(&o1032) { o1032 } else { v_word.clone() } }], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_entrys_own_name: rt::Sig = rt::Sig { name: "_the_entrys_own_name", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True unless the widened line lands on an entry that shares nothing with the topic.
///
/// A follow-up is answered from what the *topic* is about, so the entry that answers the
/// widened line has to be keyed on a word the topic itself said. Checking the keys of the
/// entry rather than its text keeps this independent of every reply's wording.
pub fn _about_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_topic = a[2].clone();
    let mut v_item = V::Undef;
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_things = V::Undef;
    let mut v_asked = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "lookup")?;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    v_item = crate::knowledge::lookup::find(&[crate::understanding::understand(&[v_reading.clone(), rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?])?, V::None, V::None, V::Bool(false)])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(true));
    }
    v_said = V::set({ let mut t1033 = rt::Set::default();
    for x1034 in rt::iter(&rt::method(&rt::g(n::G_TOPIC_WORD), "findall", &[v_topic.clone()], &[])?)? {
    let v_word = x1034;
    let y1033 = { let o1035 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?; if rt::truthy(&o1035) { o1035 } else { v_word.clone() } };
    rt::set_put(&mut t1033, y1033)?;
    }
t1033 });
    v_read = crate::understanding::understand(&[v_topic.clone(), rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?])?;
    v_subject = rt::get(&v_read, rt::k(K + 515 /* subject */))?;
    v_named = V::set({ let mut t1036 = rt::Set::default();
    for x1037 in rt::iter(&rt::method(&rt::g(n::G_TOPIC_WORD), "findall", &[rt::str(&{ let o1038 = v_subject.clone(); if rt::truthy(&o1038) { o1038 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_word = x1037;
    let y1036 = { let o1039 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?; if rt::truthy(&o1039) { o1039 } else { v_word.clone() } };
    rt::set_put(&mut t1036, y1036)?;
    }
t1036 });
    if rt::meets(&crate::knowledge::lookup::key_words(&[v_item.clone()])?, &v_named)? {
        return Ok(V::Bool(true));
    }
    v_name = self::_the_entrys_own_name(&[v_item.clone()])?;
    v_things = V::set({ let mut t1040 = rt::Set::default();
    for x1041 in rt::iter(&{ let o1042 = rt::get(&v_read, rt::k(K + 553 /* entities */))?; if rt::truthy(&o1042) { o1042 } else { V::list(vec![]) } })? {
    let v_entity = x1041;
    if !rt::contains(rt::k(K + 554), &rt::str(&{ let o1043 = rt::get(&v_entity, rt::k(K + 555 /* type */))?; if rt::truthy(&o1043) { o1043 } else { rt::k(K + 0 /*  */).clone() } }))? { continue; }
    for x1044 in rt::iter(&rt::method(&rt::g(n::G_TOPIC_WORD), "findall", &[rt::str(&{ let o1045 = rt::get(&v_entity, rt::k(K + 92 /* text */))?; if rt::truthy(&o1045) { o1045 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_word = x1044;
    let y1040 = { let o1046 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?; if rt::truthy(&o1046) { o1046 } else { v_word.clone() } };
    rt::set_put(&mut t1040, y1040)?;
    }
    }
t1040 });
    v_asked = rt::sub(&V::set({ let mut t1047 = rt::Set::default();
    for x1048 in rt::iter(&rt::method(&rt::g(n::G_TOPIC_WORD), "findall", &[v_reading.clone()], &[])?)? {
    let v_word = x1048;
    let y1047 = { let o1049 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?; if rt::truthy(&o1049) { o1049 } else { v_word.clone() } };
    rt::set_put(&mut t1047, y1047)?;
    }
t1047 }), &v_said)?;
    return Ok(V::Bool(rt::meets(&v_name, &rt::sub(&v_things, &v_asked)?)?));
}
static SIG__about_the_topic: rt::Sig = rt::Sig { name: "_about_the_topic", params: &["reading", "memory", "topic"], positional: 3, vararg: false, kwarg: false };

pub fn _says_nothing_about_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r1050 = false;
    'g1050: for x1051 in rt::iter(&rt::g(n::G_NOT_AN_ANSWER))? {
    let v_kind = x1051;
    if !rt::contains(&rt::g(n::G_REPLIES), &v_kind)? { continue; }
    if rt::contains(&rt::index(&rt::g(n::G_REPLIES), &v_kind)?, &v_said)? { r1050 = true; break 'g1050; }
    }
r1050 }));
}
static SIG__says_nothing_about_the_ask: rt::Sig = rt::Sig { name: "_says_nothing_about_the_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a thing of its own, which the line being carried does not name.
///
/// "wheres my phone", "where is the remote", "my car is making a noise" are about the thing they
/// name; a line that asks how long, how much or why about nothing of its own ("how long does it
/// take", "how many lessons will i need") is about the topic, and keeps it.
pub fn _names_its_own_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1052 = v_text.clone(); if rt::truthy(&o1052) { o1052 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    v_named = rt::method(&rt::g(n::G_OWN_THING), "findall", &[v_clean.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_LOOKING_FOR), "match", &[v_clean.clone()], &[])?) {
        let z1053 = V::list({ let mut l1054: Vec<V> = Vec::new();
        for x1055 in rt::iter(&rt::method(&rt::g(n::G_FOUND_THING), "findall", &[v_clean.clone()], &[])?)? {
        let v_word = x1055;
        if !!rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? { continue; }
        l1054.push(v_word.clone());
        }
l1054 });
        rt::iadd(&mut v_named, &z1053)?;
    }
    if (!rt::truthy(&v_named) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_A_THING), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OFFERING), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO_WITH), "match", &[v_clean.clone()], &[])?)) {
        let z1056 = V::list({ let mut l1057: Vec<V> = Vec::new();
        for x1058 in rt::iter(&rt::method(&rt::g(n::G_AN_ARTICLE), "findall", &[v_clean.clone()], &[])?)? {
        let v_word = x1058;
        if !(!rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? && !rt::contains(&rt::g(n::G_A_CONTAINER), &v_word)?) { continue; }
        l1057.push(v_word.clone());
        }
l1057 });
        rt::iadd(&mut v_named, &z1056)?;
    }
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1059 = v_topic.clone(); if rt::truthy(&o1059) { o1059 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_bare = V::set({ let mut t1060 = rt::Set::default();
    for x1061 in rt::iter(&v_said)? {
    let v_word = x1061;
    let y1060 = rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?;
    rt::set_put(&mut t1060, y1060)?;
    }
t1060 });
    return Ok(V::Bool(!{ let mut r1062 = false;
    'g1062: for x1063 in rt::iter(&v_named)? {
    let v_word = x1063;
    if (rt::contains(&v_said, &v_word)? || rt::contains(&v_bare, &rt::method(&v_word, "rstrip", &[rt::k(K + 329 /* s */).clone()], &[])?)?) { r1062 = true; break 'g1062; }
    }
r1062 }));
}
static SIG__names_its_own_thing: rt::Sig = rt::Sig { name: "_names_its_own_thing", params: &["text", "topic"], positional: 2, vararg: false, kwarg: false };

/// A short question with no subject of its own: the shapes that need the topic.
///
/// "how many lessons will i need", "why is that happening", "how much do they cost" name
/// nothing the knowledge base is keyed on, and the words it is keyed on are in the line
/// before. A longer line, or one offering a subject of its own, is a line of its own.
pub fn _bare_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1064 = v_text.clone(); if rt::truthy(&o1064) { o1064 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    v_words = rt::split(&v_clean)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(8))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OFFERING), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_QUESTION_OPEN), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_YES_NO_OPEN), "match", &[v_clean.clone()], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_YES_NO_WORDS))?)));
}
static SIG__bare_ask: rt::Sig = rt::Sig { name: "_bare_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A line reduced to its words, for comparing two of them without the punctuation.
///
/// "Top the pressure up to between 1." is the sentence the person was given in the middle of
/// a longer one, and the full stop at the end of the cut kept the comparison from seeing it.
pub fn _words_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 556 /* [^0-9a-z]+ */).clone(), rt::k(K + 20 /*   */).clone(), rt::lower(&rt::str(&{ let o1065 = v_text.clone(); if rt::truthy(&o1065) { o1065 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?], &[])?);
}
static SIG__words_only: rt::Sig = rt::Sig { name: "_words_only", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this reply is, word for word, one the bot has just given.
///
/// Not `_said_before`, which also matches a sentence or a piece of a sentence: a card's middle
/// line is reused on purpose all through a conversation, and standing down for that would take
/// a good answer away. This is the whole reply, and only over the last few turns: a line that
/// comes back to the same subject much later has earned the paragraph again.
pub fn _the_same_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_readings = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_after = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_bot = V::Undef;
    let mut v_was = V::Undef;
    let mut v_reading = V::Undef;
    if rt::truthy(&crate::memory::meant::reads_it(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o1066 = v_line.clone(); if rt::truthy(&o1066) { o1066 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?)?), &rt::g(n::G_A_SHORT_LINE))? {
        return Ok(V::Bool(false));
    }
    v_flat = self::_words_only(&[v_said.clone()])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(12))? {
        return Ok(V::Bool(false));
    }
    v_typed = rt::lower(&rt::str(&{ let o1067 = v_said.clone(); if rt::truthy(&o1067) { o1067 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r1068 = false;
    'g1068: for x1069 in rt::iter(&rt::g(n::G_MEANT_LEADS))? {
    let v_lead = x1069;
    if rt::truthy(&rt::method(&v_typed, "startswith", &[v_lead.clone()], &[])?) { r1068 = true; break 'g1068; }
    }
r1068 } {
        return Ok(V::Bool(false));
    }
    v_readings = V::list(vec![v_flat.clone()]);
    v_lead = rt::method(&rt::g(n::G_A_REPEAT_LEAD), "match", &[rt::str(&{ let o1070 = v_said.clone(); if rt::truthy(&o1070) { o1070 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if rt::truthy(&v_lead) {
        v_after = self::_words_only(&[rt::slice(&rt::str(&v_said), &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?])?;
        if rt::ge(&V::int(rt::len(&rt::split(&v_after)?)?), &V::Int(12))? {
            let _ = rt::method(&v_readings, "append", &[v_after.clone()], &[])?;
        }
    }
    'l1072: for x1071 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x1071;
        v_bot = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 5 /* bot */))? } else { V::None };
        if !rt::isa(&v_bot, &[B::str]) {
            continue 'l1072;
        }
        v_was = self::_words_only(&[v_bot.clone()])?;
        'l1074: for x1073 in rt::iter(&v_readings)? {
            v_reading = x1073;
            if (rt::eq(&v_was, &v_reading) || (rt::gt(&V::int(rt::len(&rt::split(&v_was)?)?), &V::int(rt::len(&rt::split(&v_reading)?)?))? && rt::truthy(&rt::method(&v_was, "startswith", &[v_reading.clone()], &[])?))) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_same_answer_again: rt::Sig = rt::Sig { name: "_the_same_answer_again", params: &["said", "memory", "line"], positional: 3, vararg: false, kwarg: false };

/// Anything the bot has already said in this conversation is not an answer now.
///
/// Whole replies and the sentences of them: the tomato entry read again with the topic in
/// front came back as the first sentence of the paragraph the person had just been given.
/// The punctuation is not part of it: a sentence cut short by the sentence splitter ("between
/// 1.") is still the sentence the person was given ("between 1 and 1.5 bar").
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_bot = V::Undef;
    let mut v_said_bot = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o1075 = v_said.clone(); if rt::truthy(&o1075) { o1075 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    v_flat = self::_words_only(&[v_said.clone()])?;
    if !rt::truthy(&v_flat) {
        return Ok(V::Bool(true));
    }
    v_pieces = V::list({ let mut l1076: Vec<V> = Vec::new();
    for x1077 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 237 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_piece = x1077;
    l1076.push(self::_words_only(&[v_piece.clone()])?);
    }
l1076 });
    v_pieces = V::list({ let mut l1078: Vec<V> = Vec::new();
    for x1079 in rt::iter(&v_pieces)? {
    let v_piece = x1079;
    if !rt::ge(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(4))? { continue; }
    l1078.push(v_piece.clone());
    }
l1078 });
    'l1081: for x1080 in rt::iter(&v_turns)? {
        v_turn = x1080;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1081;
        }
        v_bot = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o1082 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o1082) { o1082 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        if !rt::truthy(&v_bot) {
            continue 'l1081;
        }
        v_said_bot = self::_words_only(&[v_bot.clone()])?;
        if !rt::truthy(&v_said_bot) {
            continue 'l1081;
        }
        if rt::eq(&v_flat, &v_said_bot) {
            return Ok(V::Bool(true));
        }
        if (rt::ge(&V::int(rt::len(&rt::split(&v_said_bot)?)?), &V::Int(4))? && (rt::contains(&v_said_bot, &v_flat)? || rt::contains(&v_flat, &v_said_bot)?)) {
            return Ok(V::Bool(true));
        }
        if { let mut r1083 = false;
        'g1083: for x1084 in rt::iter(&v_pieces)? {
        let v_piece = x1084;
        if rt::contains(&v_said_bot, &v_piece)? { r1083 = true; break 'g1083; }
        }
r1083 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the answer carries the kind of figure the ask wanted.
///
/// `how much do they cost` asks for a price, and the driving entry's duration line is not one:
/// a confident answer to a different question is worse for the person than the hedge.
pub fn _says_the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_kind = V::Undef;
    let _ = rt::import_from(crate::memory::narrow::ID, "SPANS")?;
    let _ = rt::import_from(crate::memory::narrow::ID, "kind_of")?;
    v_kind = crate::memory::narrow::kind_of(&[v_ask.clone()])?;
    if (rt::is_none(&v_kind) || !rt::contains(&rt::g(crate::memory::narrow::n::G_SPANS), &v_kind)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::index(&rt::g(crate::memory::narrow::n::G_SPANS), &v_kind)?, "search", &[rt::str(&{ let o1085 = v_said.clone(); if rt::truthy(&o1085) { o1085 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__says_the_kind: rt::Sig = rt::Sig { name: "_says_the_kind", params: &["ask", "said"], positional: 2, vararg: false, kwarg: false };

/// A complaint about a person at work, answered as the grumble it is (or None).
///
/// Only a line that names a behaviour and asks for nothing: the ones that name a procedure
/// belong to the knowledge base (`_answers_knows`), and "my boss is fine but the hours are
/// awful" is a complaint about the job, which the fallback's own pool answers better.
pub fn _work_grumble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tokens = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_a_fault = V::Undef;
    let mut v_unseen = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_tokens)?), &V::Int(4))? || rt::contains(&v_clean, rt::k(K + 507 /*  but  */))? || rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_a_fault = { let o1086 = rt::method(&rt::g(n::G_WORK_PERSON), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o1086) { o1086 } else { rt::method(&rt::g(n::G_WORK_FAULT), "search", &[v_clean.clone()], &[])? } };
    v_unseen = { let o1087 = rt::method(&rt::g(n::G_WORK_UNSEEN), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o1087) { o1087 } else { rt::method(&rt::g(n::G_WORK_CONTEXT), "search", &[v_clean.clone()], &[])? } };
    if !(rt::truthy(&v_a_fault) || rt::truthy(&v_unseen)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORK_ASK), "search", &[rt::method(&rt::g(n::G_WORK_RELATIVE), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_answers_knows(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[if (rt::truthy(&v_unseen) && !rt::truthy(&v_a_fault)) { rt::g(n::G_WORK_UNSEEN_REPLY) } else { rt::g(n::G_WORK_GRUMBLE) }, v_memory.clone(), v_clean.clone()])?);
}
static SIG__work_grumble: rt::Sig = rt::Sig { name: "_work_grumble", params: &["clean", "tokens", "memory"], positional: 3, vararg: false, kwarg: false };

/// The person saying they laughed at something, or None.
///
/// "im cracking up at this sitcom" used to get the composer's "Thanks for telling me — I'm
/// here if you want to dig into any of that", which is the coldest line the bot has for
/// somebody sharing a laugh; "i was in stitches" and "he had me in stitches" got "I'm
/// listening — say more if it helps"; and "im crying laughing at this video" reached the
/// grief pool's "Sorry to hear that. A walk and someone to talk to usually help" because
/// "crying" is a sad word. None of the three is a person in trouble.
pub fn _laughing_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_together = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || rt::contains(&v_clean, rt::k(K + 14 /* ? */))?) {
        return Ok(V::None);
    }
    v_together = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_LAUGH_TOGETHER), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LAUGH_TOGETHER_NOT), "search", &[v_clean.clone()], &[])?)));
    if (!rt::truthy(&rt::method(&rt::g(n::G_LAUGH_REPORT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&v_together)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LAUGH_AT_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LAUGH_BAD_SETTING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_together) && !rt::truthy(&rt::method(&rt::g(n::G_LAUGH_MINE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LAUGH_NOT_A_PERSON), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 557 /* \\bhowl */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        let w1089 = V::int(rt::len(&{ let o1088 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o1088) { o1088 } else { V::list(vec![]) } })?);
        rt::set_index(&v_memory, rt::k(K + 558 /* laughed */), w1089)?;
    }
    return Ok(rt::k(K + 559 /* laughing */).clone());
}
static SIG__laughing_at: rt::Sig = rt::Sig { name: "_laughing_at", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the turn before this nod was the condolence, or the room the nod before got.
///
/// "mm" and "ok" answer whatever was said last. After a death they are the person taking it in,
/// and the pool for a grief thread answers them with room to say more. After the egg timer they
/// are a nod about eggs: a chat that moved on is not a chat about the death, and the condolence
/// has to be the last thing said for the nod to be about it.
pub fn _the_condolence_is_the_last_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l1090: Vec<V> = Vec::new();
    for x1091 in rt::iter(&{ let o1092 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o1092) { o1092 } else { V::list(vec![]) } })? {
    let v_t = x1091;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l1090.push(v_t.clone());
    }
l1090 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::contains(rt::k(K + 560), &rt::str(&{ let o1093 = rt::get(&v_last, rt::k(K + 6 /* module */))?; if rt::truthy(&o1093) { o1093 } else { rt::k(K + 0 /*  */).clone() } }))? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(crate::compose::loss::n::G_AFTER_REPLIES), &rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o1094 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o1094) { o1094 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&crate::compose::loss::reads_as_loss(&[rt::str(&{ let o1095 = rt::get(&v_last, rt::k(K + 7 /* user */))?; if rt::truthy(&o1095) { o1095 } else { rt::k(K + 0 /*  */).clone() } }), V::None, V::Bool(false)])?)));
}
static SIG__the_condolence_is_the_last_thing: rt::Sig = rt::Sig { name: "_the_condolence_is_the_last_thing", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The next line is the same laugh carried on, or None.
pub fn _laughing_still(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_was = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_was = rt::get(&v_memory, rt::k(K + 558 /* laughed */))?;
    if (!rt::isa(&v_was, &[B::int]) || rt::isa(&v_was, &[B::bool])) {
        return Ok(V::None);
    }
    if !rt::eq(&V::int(rt::len(&{ let o1096 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o1096) { o1096 } else { V::list(vec![]) } })?), &rt::add(&v_was, &V::Int(1))?) {
        return Ok(V::None);
    }
    if (!rt::isa(&v_clean, &[B::str]) || rt::contains(&v_clean, rt::k(K + 14 /* ? */))? || !rt::truthy(&rt::method(&rt::g(n::G_LAUGH_CARRIED_ON), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_LAUGH_BAD_SETTING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LAUGH_CARRIED_ON_NOT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_LAUGH_CARRIED_ON_REPLY), v_memory.clone(), v_clean.clone()])?);
}
static SIG__laughing_still: rt::Sig = rt::Sig { name: "_laughing_still", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Who thinks what the person should do, for a line that reports somebody's opinion.
///
/// Returns (who, named) or None. The named action is not put in the reply (see above); it is what
/// tells a suggestion apart from a report, and its length is what stops a long clause being read
/// as one.
pub fn _somebody_thinks_i_should(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_named = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1097 = v_clean.clone(); if rt::truthy(&o1097) { o1097 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 14 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(26))?) {
        return Ok(V::None);
    }
    v_found = { let o1098 = rt::method(&rt::g(n::G_SOMEBODY_THINKS), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1098) { o1098 } else { rt::method(&rt::g(n::G_EVERYONE_THINKS), "search", &[v_text.clone()], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_who = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 299 /* who */).clone()], &[])?)?], &[])?;
    v_named = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 561 /* named */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 562 /*  .,! */).clone()], &[])?;
    if (!rt::truthy(&v_named) || rt::gt(&V::int(rt::len(&rt::split(&v_named)?)?), &V::Int(10))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THEIR_OPINION_IS_A_HEALTH_MATTER), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_who.clone(), v_named.clone()]));
}
static SIG__somebody_thinks_i_should: rt::Sig = rt::Sig { name: "_somebody_thinks_i_should", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The replies for that line, with the person it came from named in them.
pub fn _thinks_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    if (!rt::contains(rt::k(K + 563), &v_who)? && !rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 564 /* my  */).clone()], &[])?)) {
        v_who = rt::add(rt::k(K + 565 /* your  */), &v_who)?;
    }
    return Ok(V::list({ let mut l1099: Vec<V> = Vec::new();
    for x1100 in rt::iter(&rt::g(n::G_THINKS_REPLIES))? {
    let v_line = x1100;
    l1099.push(rt::method(&v_line, "format", &[], &[("who", v_who.clone()), ("who_cap", rt::add(&rt::method(&rt::index(&v_who, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
l1099 }));
}
static SIG__thinks_pool: rt::Sig = rt::Sig { name: "_thinks_pool", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is somebody praising a thing the person might try, or None.
pub fn _somebody_recommended_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1101 = v_clean.clone(); if rt::truthy(&o1101) { o1101 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 14 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(24))?) {
        return Ok(V::None);
    }
    v_found = { let o1102 = rt::method(&rt::g(n::G_A_REPORT_A_THING), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1102) { o1102 } else { rt::method(&rt::g(n::G_A_HEARD_A_THING), "search", &[v_text.clone()], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 125 /* rest */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 562 /*  .,! */).clone()], &[])?;
    if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_ASKED_NOT_TOLD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_PRAISING_VERB), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PRAISE_OF_A_THING), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 566 /* \\b(?:told|tells?)\\s+me\\s+to\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 567 /* \\bi(?:'m|\\s+am)\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_RECOMMENDATION_IS_NOT), "search", &[v_rest.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(v_rest.clone());
}
static SIG__somebody_recommended_a_thing: rt::Sig = rt::Sig { name: "_somebody_recommended_a_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_as_said = a[2].clone();
    let mut v_planned = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_still_in = V::Undef;
    let mut v_news_detail = V::Undef;
    let mut v_said_detail = V::Undef;
    let mut v_record = V::Undef;
    let mut v_doubt = V::Undef;
    let mut v_aged = V::Undef;
    let mut v_deed = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_addressed = V::Undef;
    let mut v_company = V::Undef;
    let mut v_years_turn = V::Undef;
    let mut v_a_limit = V::Undef;
    let mut v_thanks_off = V::Undef;
    let mut v_step = V::Undef;
    let mut v_picked_up = V::Undef;
    let mut v_still_at_it = V::Undef;
    let mut v_laughing = V::Undef;
    let mut v_nothing = V::Undef;
    let mut v_held = V::Undef;
    let mut v_own_call = V::Undef;
    let mut v_body_feeling = V::Undef;
    let mut v_read = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_symptom = V::Undef;
    let mut v_cold = V::Undef;
    let mut v_part = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_scattered = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_said = V::Undef;
    let mut v_live_emergency = V::Undef;
    let mut v_polarity = V::Undef;
    let mut v_low = V::Undef;
    let mut v_met = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_join = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_laughed = V::Undef;
    let mut v_chatty = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_limited = V::Undef;
    let mut v_piled = V::Undef;
    let mut v_total = V::Undef;
    let mut v_portion = V::Undef;
    let mut v_came_back = V::Undef;
    let mut v_not_worked = V::Undef;
    let mut v_attempt = V::Undef;
    let mut v_acted = V::Undef;
    let mut v_next_step = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_the_hours = V::Undef;
    let mut v_conversation = V::Undef;
    let mut v_grumble = V::Undef;
    let mut v_joke = V::Undef;
    let mut v_other = V::Undef;
    let mut v_fedup_at = V::Undef;
    let mut v_named = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_tired_of = V::Undef;
    let mut v_options = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_judgement = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_reaction = V::Undef;
    let mut v_about = V::Undef;
    let mut v_opinion = V::Undef;
    let mut v_worry_someone = V::Undef;
    let mut v_early = V::Undef;
    let mut v_row = V::Undef;
    let mut v_row_next = V::Undef;
    let mut v_row_ending = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_follow_up = V::Undef;
    let mut v_standing = V::Undef;
    let mut v_read_as = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_like = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn_no = V::Undef;
    let mut v_plainer = V::Undef;
    let mut v_against = V::Undef;
    let mut v_stuck = V::Undef;
    let mut v_days = V::Undef;
    let mut v_news = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_carried_on = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_doubted = V::Undef;
    let mut v_checked = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_nod = V::Undef;
    let mut v_nod_seed = V::Undef;
    let mut v_job_step = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_again_steps = V::Undef;
    let mut v_told = V::Undef;
    let mut v_short = V::Undef;
    let mut v_again = V::Undef;
    let mut v_what = V::Undef;
    let mut v_heavy = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_thinks = V::Undef;
    let mut v_recommended = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_self_positive = V::Undef;
    let mut v_answered = V::Undef;
    v_planned = crate::compose::occasionplan::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_planned) {
        return Ok(v_planned.clone());
    }
    v_clean = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 59 /* ’ */).clone(), rt::k(K + 37 /* ' */).clone()], &[])?)?], &[])?;
    v_clean = crate::understanding::normalize::without_the_figure_of_speech(&[v_clean.clone()])?;
    v_clean = self::_without_the_might(&[v_clean.clone()])?;
    v_tokens = self::_tokens(&[v_text.clone()])?;
    if !rt::truthy(&v_tokens) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asked_how_it_went(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_still_in = crate::memory::tried::in_care_pool(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_still_in) {
        return Ok(crate::compose::pick(&[v_still_in.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_news_detail = crate::compose::goodnews::a_detail_of_the_news(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_news_detail) && !rt::truthy(&self::_a_death_just_said(&[v_memory.clone()])?)) {
        v_said_detail = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&v_clean)?], &[])?;
        return Ok(rt::call(&rt::g(n::G__say), &[if rt::eq_str(&v_news_detail, "attempt") { rt::k(K + 569 /* more_of_the_news */).clone() } else { if rt::eq_str(&v_news_detail, "arrival") { rt::k(K + 571 /* more_of_the_news_arrival */).clone() } else { rt::k(K + 572 /* more_of_the_news_score */).clone() } }, v_memory.clone()], &[("X", rt::add(&rt::method(&rt::slice(&v_said_detail, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said_detail, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_BRING_SOMEONE), "search", &[v_clean.clone()], &[])?) {
        v_record = if rt::isa(&v_memory, &[B::dict]) { crate::memory::topics::about(&[v_memory.clone()])? } else { V::None };
        if (rt::truthy(&v_record) && rt::eq_str(&rt::get(&v_record, rt::k(K + 313 /* trouble */))?, "hospital")) {
            return Ok(V::None);
        }
    }
    v_doubt = self::_a_doubt_about_being_taken_on(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_doubt) {
        return Ok(v_doubt.clone());
    }
    v_aged = self::_the_age_in_a_work_thread(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_aged) {
        return Ok(v_aged.clone());
    }
    if rt::truthy(&crate::compose::repair::amends_to(&[v_clean.clone()])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AMENDS_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&self::_a_repair_is_open(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_NOT_TALKING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_NOT_TALKING_AFTER_A_REPAIR), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&self::_after_a_repair(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_THE_WORDS), "search", &[v_clean.clone()], &[])?)) {
        v_deed = self::_the_deed_before(&[v_memory.clone()])?;
        if !rt::eq(&v_deed, &rt::g(n::G_SAID_WRONG_DEED)) {
            return Ok(crate::compose::pick(&[self::_the_words_pool(&[v_deed.clone()])?, v_memory.clone(), v_clean.clone()])?);
        }
    }
    if (rt::truthy(&self::_after_a_repair(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO), "search", &[v_clean.clone()], &[])?)) {
        if rt::eq(&self::_the_deed_before(&[v_memory.clone()])?, &rt::g(n::G_SAID_WRONG_DEED)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_SAID_WRONG_NEXT), v_memory.clone(), v_clean.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_DEED_NEXT), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&self::_said_wrong(&[v_clean.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG_AT_THEMSELVES), "search", &[v_clean.clone()], &[])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_AT_MYSELF_REPLIES), v_memory.clone(), v_clean.clone()])?);
        }
        v_deed = crate::compose::repair::deed_of(&[v_clean.clone()])?;
        if (rt::truthy(&v_deed) && !rt::eq(&v_deed, &rt::g(n::G_SAID_WRONG_DEED)) && !rt::truthy(&rt::method(&rt::g(n::G_SAID_WRONG), "search", &[v_clean.clone()], &[])?)) {
            return Ok(crate::compose::repair::with_the_feeling_named(&[crate::compose::pick(&[self::_the_deed_pool(&[v_deed.clone()])?, v_memory.clone(), v_clean.clone()])?, v_clean.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_SAID_WRONG_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&self::_said_unkindly(&[v_clean.clone()])?) {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_FAMILY_NAMED), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_SAID_UNKINDLY_FAMILY) } else { rt::g(n::G_SAID_UNKINDLY_REPLIES) };
        return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
    }
    v_addressed = crate::memory::warmth::reply(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_addressed) {
        return Ok(v_addressed.clone());
    }
    v_company = crate::memory::passing_the_time::reply(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_company) {
        return Ok(v_company.clone());
    }
    v_years_turn = crate::memory::the_years::reply(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_years_turn) {
        return Ok(v_years_turn.clone());
    }
    v_a_limit = crate::memory::limits::reply(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_a_limit) {
        return Ok(v_a_limit.clone());
    }
    v_thanks_off = self::_a_thank_you_taken_off(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_thanks_off) && rt::truthy(&self::_a_plain_good_answer(&[v_thanks_off.clone(), v_memory.clone()])?)) {
        return Ok(self::_reply(&[rt::k(K + 573 /* positive */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&v_thanks_off) {
        v_clean = v_thanks_off.clone();
        v_text = v_thanks_off.clone();
        v_tokens = self::_tokens(&[v_clean.clone()])?;
    }
    v_tokens = self::_without_the_at_all(&[v_tokens.clone()])?;
    v_step = self::_after_lonely(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_step) {
        return Ok(v_step.clone());
    }
    v_picked_up = self::_after_a_lost_thread(&[v_clean.clone(), rt::get(&v_memory, rt::k(K + 60 /* understood */))?, v_memory.clone()])?;
    if rt::truthy(&v_picked_up) {
        return Ok(v_picked_up.clone());
    }
    v_still_at_it = self::_laughing_still(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_still_at_it) {
        return Ok(v_still_at_it.clone());
    }
    v_laughing = self::_laughing_at(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_laughing) {
        return Ok(self::_reply(&[v_laughing.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    v_nothing = self::_nothing_helps(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_nothing) {
        return Ok(v_nothing.clone());
    }
    v_held = self::_a_limit(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_held) {
        return Ok(v_held.clone());
    }
    v_own_call = self::_their_own_call(&[v_clean.clone()])?;
    if rt::truthy(&v_own_call) {
        return Ok(self::_reply(&[rt::k(K + 574 /* own_call */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    v_body_feeling = self::_body_is_a_feeling(&[v_clean.clone()])?;
    if rt::truthy(&v_body_feeling) {
        return Ok(self::_reply(&[v_body_feeling.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_asks = V::Bool((rt::isa(&v_read, &[B::dict]) && rt::eq_str(&rt::get(&v_read, rt::k(K + 70 /* kind */))?, "question")));
    v_symptom = rt::method(&rt::g(n::G_COLD_SYMPTOM), "search", &[v_clean.clone()], &[])?;
    v_cold = V::Bool((rt::truthy(&v_symptom) || rt::truthy(&rt::method(&rt::g(n::G_COLD_NAMED), "search", &[v_clean.clone()], &[])?)));
    v_part = if rt::isa(&v_read, &[B::dict]) { rt::get(&v_read, rt::k(K + 520 /* body */))? } else { V::None };
    v_bare = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_COMPLAINT_ONLY), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&v_asks)));
    if ((rt::truthy(&rt::method(&rt::g(n::G_ILL_SELF), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&v_symptom) && !rt::truthy(&v_asks)) || rt::truthy(&v_part) || rt::truthy(&v_bare)) && !rt::truthy(&rt::method(&rt::g(n::G_SICK_DEED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BODY_BEFORE_AN_EVENT), "search", &[v_clean.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_COLD_SORE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COLD_SYMPTOM), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COLD_SORE_FEELING), "search", &[v_clean.clone()], &[])?)) {
            if !rt::truthy(&rt::method(&rt::g(n::G_COLD_NAMED), "search", &[rt::method(&rt::g(n::G_COLD_SORE), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?], &[])?) {
                return Ok(V::None);
            }
        }
        if (rt::truthy(&v_part) && rt::contains(&rt::g(n::G_REPLIES), &rt::add(rt::k(K + 521 /* ill_ */), &v_part)?)?) {
            return Ok(self::_reply(&[rt::add(rt::k(K + 521 /* ill_ */), &v_part)?, v_memory.clone(), self::_name(&[v_memory.clone()])?, v_text.clone()])?);
        }
        if (rt::truthy(&v_cold) && rt::truthy(&self::_the_same_cold_again(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&crate::compose::says_it_has_lingered(&[v_clean.clone(), V::Bool(true)])?) {
            return Ok(self::_reply(&[rt::k(K + 575 /* ill_lasting */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_text.clone()])?);
        }
        return Ok(self::_reply(&[if rt::truthy(&v_cold) { rt::k(K + 576 /* cold */).clone() } else { rt::k(K + 318 /* ill */).clone() }, v_memory.clone(), self::_name(&[v_memory.clone()])?, v_text.clone()])?);
    }
    if (rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[v_clean.clone()])?) && rt::truthy(&crate::compose::says_it_has_lingered(&[v_clean.clone(), V::Bool(false)])?) && !rt::truthy(&rt::method(&rt::g(n::G_SICK_DEED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_scattered = self::_chat_scatter(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_scattered) {
        return Ok(v_scattered.clone());
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None };
    v_said = if rt::truthy(&v_as_said) { self::_as_said(&[v_clean.clone(), v_understood.clone()])? } else { v_clean.clone() };
    v_live_emergency = crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?;
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 404 /* presence */))?)) {
        if rt::truthy(&v_live_emergency) {
            return Ok(V::None);
        }
        let _ = rt::import_from(crate::memory::ID, "tried")?;
        if rt::truthy(&crate::memory::tried::still_going_on(&[v_text.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok(rt::call(&rt::g(n::G__say), &[rt::k(K + 404 /* presence */).clone(), v_memory.clone()], &[])?);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 97 /* intent */))?, "opening")) {
        return Ok(self::_reply(&[rt::k(K + 577 /* opening */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 578 /* asks_back */))?) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(12))? && !rt::truthy(&v_live_emergency)) {
        v_polarity = rt::get(&v_understood, rt::k(K + 239 /* polarity */))?;
        v_low = { let o1103 = V::Bool((rt::isa(&v_polarity, &[B::int]) && rt::lt(&v_polarity, &V::Int(0))?)); if rt::truthy(&o1103) { o1103 } else { V::Bool(rt::truthy(&self::_a_low_word(&[v_clean.clone()])?)) } };
        return Ok(self::_reply(&[if rt::truthy(&v_low) { rt::k(K + 579 /* back_low */).clone() } else { rt::k(K + 580 /* back */).clone() }, v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    let w1104 = self::_just_met(&[v_memory.clone()])?;
    let u1104 = rt::unpack(&w1104, 2)?;
    v_met = u1104[0].clone();
    v_plan = u1104[1].clone();
    if rt::truthy(&v_met) {
        v_said = self::_plan_clause(&[v_plan.clone()])?;
        if rt::truthy(&v_said) {
            v_join = if rt::truthy(&rt::method(&rt::lower(&v_said)?, "startswith", &[rt::k(K + 190 /* you */).clone()], &[])?) { rt::k(K + 581 /*  — that */).clone() } else { rt::k(K + 0 /*  */).clone() };
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 582 /* Hi  */), &v_met)?, rt::k(K + 583 /*  — good to meet you, and  */))?, &v_said)?, &v_join)?, rt::k(K + 584 /*  sounds like a good one. What do you need a hand with? */))?);
        }
        v_kind = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 70 /* kind */))? } else { V::None };
        if rt::contains(rt::k(K + 585), &v_kind)? {
            return Ok(self::_reply(&[rt::k(K + 545 /* meet */).clone(), v_memory.clone(), v_met.clone(), rt::default(n::G__reply, 3)])?);
        }
        let w1105 = v_met.clone();
        rt::set_index(&v_memory, rt::k(K + 544 /* greet */), w1105)?;
    }
    if (rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(6))? && rt::truthy(&self::_says_nothing_much(&[v_tokens.clone(), v_clean.clone()])?)) {
        return Ok(self::_reply(&[rt::k(K + 586 /* notmuch */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_laughed = V::Bool((rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 97 /* intent */))?, "laugh") && { let c1108_0 = V::Int(0); let c1108_1 = V::int(rt::len(&v_tokens)?); rt::lt(&c1108_0, &c1108_1)? && { let c1108_2 = V::Int(8); rt::le(&c1108_1, &c1108_2)? } } && { let mut r1109 = true;
    'g1109: for x1110 in rt::iter(&v_tokens)? {
    let v_t = x1110;
    if !(rt::truthy(&crate::understanding::lexicon::is_a_laugh(&[v_t.clone()])?) || rt::contains(&rt::g(n::G_ACK_WORDS), &v_t)? || rt::contains(&rt::g(n::G_THANKS_FILLER), &v_t)?) { r1109 = false; break 'g1109; }
    }
r1109 }));
    v_chatty = { let o1115 = v_laughed.clone(); if rt::truthy(&o1115) { o1115 } else { V::Bool((rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(8))? && !rt::truthy(&rt::method(&rt::g(n::G_SAYS_TOO_MUCH), "search", &[v_clean.clone()], &[])?) && { let mut r1113 = true;
    'g1113: for x1114 in rt::iter(&v_tokens)? {
    let v_t = x1114;
    if !(rt::contains(&rt::g(n::G_ACK_WORDS), &v_t)? || rt::contains(&rt::g(n::G_LAUGH_WORDS), &v_t)? || rt::contains(&rt::g(n::G_THANKS_FILLER), &v_t)?) { r1113 = false; break 'g1113; }
    }
r1113 })) } };
    if (rt::truthy(&self::_is_bye(&[v_tokens.clone()])?) || rt::truthy(&self::_ending_bye(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(self::_reply(&[self::_bye_kind(&[v_tokens.clone()])?, v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_bare = V::list({ let mut l1116: Vec<V> = Vec::new();
    for x1117 in rt::iter(&v_tokens)? {
    let v_token = x1117;
    if !(!rt::contains(&rt::g(n::G_ADDRESSED), &v_token)? && !rt::contains(&rt::g(n::G_THANKS_NOISE), &v_token)?) { continue; }
    l1116.push(v_token.clone());
    }
l1116 });
    if rt::truthy(&self::_a_hedge_answering_the_question(&[v_memory.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_HEDGED_LOW_LINE), "match", &[v_clean.clone()], &[])?) {
            return Ok(self::_reply(&[rt::k(K + 588 /* hedged_low */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HEDGED_OK_LINE), "match", &[v_clean.clone()], &[])?) {
            return Ok(self::_reply(&[rt::k(K + 589 /* hedged_ok */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
    }
    if (rt::truthy(&self::_is_thanks(&[v_bare.clone()])?) || rt::truthy(&self::_is_thanks(&[v_tokens.clone()])?) || rt::truthy(&self::_is_thanks(&[self::_without_the_nod(&[v_tokens.clone()])?])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_ANSWERS_HOW_ARE_YOU), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THANKS_FOR), "search", &[v_clean.clone()], &[])?)) {
            return Ok(self::_reply(&[rt::k(K + 573 /* positive */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
        return Ok(self::_reply(&[rt::k(K + 170 /* thanks */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_moved = crate::memory::limit::move_after_a_limit(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_moved) {
        return Ok(v_moved.clone());
    }
    v_limited = crate::memory::limit::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_limited) {
        return Ok(v_limited.clone());
    }
    v_piled = crate::memory::pile::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_piled) {
        return Ok(v_piled.clone());
    }
    v_total = crate::memory::portions::the_total_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_total) {
        return Ok(v_total.clone());
    }
    v_portion = crate::memory::portions::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_portion) {
        return Ok(v_portion.clone());
    }
    v_came_back = crate::memory::returned::pool_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_came_back) {
        let _ = rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), { let o1118 = crate::memory::returned::the_whole_of_it(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o1118) { o1118 } else { v_came_back.clone() } }], &[])?;
        return Ok(v_came_back.clone());
    }
    v_not_worked = crate::memory::tried::pool_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_not_worked) {
        return Ok(crate::compose::pick(&[v_not_worked.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_attempt = crate::memory::remedy::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_attempt) {
        return Ok(v_attempt.clone());
    }
    v_acted = crate::memory::tried::acted_pool(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_acted) {
        return Ok(crate::compose::pick(&[v_acted.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_next_step = crate::memory::carried_on::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_next_step) {
        return Ok(v_next_step.clone());
    }
    v_verdict = self::_about_the_night_out(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    v_the_hours = crate::memory::hours::answer_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_the_hours) {
        return Ok(v_the_hours.clone());
    }
    v_conversation = self::_conversation(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_conversation) {
        return Ok(v_conversation.clone());
    }
    v_grumble = self::_work_grumble(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_grumble) {
        return Ok(v_grumble.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_KICK_MYSELF), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AT_MYSELF_REPLIES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&self::_is_greeting(&[v_tokens.clone()])?) {
        return Ok(self::_reply(&[rt::k(K + 163 /* greeting */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&self::_is_howareyou(&[v_tokens.clone()])?) {
        return Ok(self::_reply(&[rt::k(K + 166 /* howareyou */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_joke = self::_joke(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_joke) {
        return Ok(v_joke.clone());
    }
    v_other = self::_other_feeling(&[v_clean.clone(), v_memory.clone()])?;
    v_fedup_at = rt::b(B::re_search, &[rt::k(K + 590).clone(), v_said.clone()], &[])?;
    v_named = rt::method(&rt::g(n::G_OTHER_PERSON), "search", &[v_said.clone()], &[])?;
    v_corrected = { let o1119 = rt::method(&rt::g(n::G_FED_UP_DENIED), "search", &[v_said.clone()], &[])?; if !rt::truthy(&o1119) { o1119 } else { self::_bare_feeling(&[rt::method(&rt::g(n::G_STATE_WHEN), "sub", &[rt::k(K + 20 /*   */).clone(), rt::method(&rt::g(n::G_FED_UP_DENIED), "sub", &[rt::k(K + 20 /*   */).clone(), v_said.clone()], &[])?], &[])?])? } };
    if (!rt::truthy(&v_other) && rt::truthy(&v_fedup_at) && !rt::truthy(&v_corrected) && !rt::truthy(&rt::method(&rt::g(n::G_FED_UP_ABOUT_THE_BOT), "search", &[rt::slice(&v_said, &V::None, &rt::method(&v_fedup_at, "start", &[], &[])?, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FED_UP_WITH_A_PERSON), "search", &[v_said.clone()], &[])?) && !(rt::truthy(&v_named) && rt::lt(&rt::method(&v_named, "start", &[], &[])?, &rt::method(&v_fedup_at, "start", &[], &[])?)?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_FED_UP_DENIED), "search", &[v_said.clone()], &[])?) {
            return Ok(self::_reply(&[rt::k(K + 271 /* not_feeling */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_AT_MYSELF), "search", &[v_clean.clone()], &[])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_AT_MYSELF_REPLIES), v_memory.clone(), v_clean.clone()])?);
        }
        if rt::truthy(&self::_not_coping(&[v_clean.clone()])?) {
            return Ok(self::_reply(&[rt::k(K + 250 /* not_coping */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FED_UP_WHOLE_OF_IT), "search", &[v_said.clone()], &[])?) {
            return Ok(self::_reply(&[rt::k(K + 250 /* not_coping */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
        let _ = self::_the_weight_said(&[v_memory.clone(), rt::k(K + 259 /* annoyed */).clone()])?;
        v_tired_of = self::_fed_up_with(&[v_said.clone()])?;
        if rt::truthy(&v_tired_of) {
            if (rt::truthy(&rt::method(&v_tired_of, "startswith", &[rt::k(K + 591 /* being  */).clone()], &[])?) || rt::truthy(&rt::method(&v_tired_of, "startswith", &[rt::k(K + 592 /* having  */).clone()], &[])?)) {
                v_options = rt::b(B::list, &[rt::g(n::G_FEDUP_GERUND_SAFE)], &[])?;
            } else {
                v_options = rt::b(B::list, &[rt::g(n::G_FEDUP_REPLIES)], &[])?;
            }
            v_lead = rt::method(&rt::g(n::G_FEDUP_LEAD), "get", &[self::_fedup_phrase(&[v_said.clone(), rt::method(&v_fedup_at, "start", &[], &[])?])?, rt::k(K + 593 /* Being tired of */).clone()], &[])?;
            return Ok(crate::compose::pick(&[V::list({ let mut l1120: Vec<V> = Vec::new();
            for x1121 in rt::iter(&v_options)? {
            let v_option = x1121;
            l1120.push(rt::method(&v_option, "format", &[], &[("thing", v_tired_of.clone()), ("obj", rt::k(K + 190 /* you */).clone()), ("lead", v_lead.clone())])?);
            }
l1120 }), v_memory.clone(), v_text.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 594 /* venting */))?, v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MISS_ME), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_MISS_YOU_REPLIES), v_memory.clone(), v_text.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STILL_ON_THEM), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_reply(&[rt::k(K + 595 /* missing */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&self::_fond_of_the_bot(&[v_clean.clone()])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_FOND_REPLIES), v_memory.clone(), v_text.clone()])?);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_KIND_TO_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_praised_the_answer(&[v_clean.clone()])?)) && !rt::truthy(&rt::method(&rt::g(n::G_DOUBT_FRAME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_KIND_REPLIES), v_memory.clone(), v_text.clone()])?);
    }
    v_judgement = self::_judgement(&[self::_as_said(&[v_clean.clone(), v_understood.clone()])?, v_tokens.clone()])?;
    if rt::truthy(&v_judgement) {
        v_seed = if rt::contains(rt::k(K + 596), &v_judgement)? { v_clean.clone() } else { rt::k(K + 0 /*  */).clone() };
        return Ok(self::_reply(&[v_judgement.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_seed.clone()])?);
    }
    v_reaction = self::_reaction(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reaction) {
        v_seed = if !rt::truthy(&rt::method(&v_reaction, "startswith", &[rt::k(K + 597 /* agree */).clone()], &[])?) { v_clean.clone() } else { rt::add(&rt::add(&v_clean, rt::k(K + 598 /* | */))?, &self::_news_before(&[v_memory.clone()])?)? };
        return Ok(self::_reply(&[v_reaction.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VENTED), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_reply(&[rt::k(K + 594 /* venting */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if (rt::truthy(&crate::compose::goodnews::asks_for_news(&[v_clean.clone()])?) && !(rt::truthy(&rt::method(&rt::g(n::G_ANY_WORLD_NEWS_ON), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_LIVE_NOT_WORLDS), "search", &[v_clean.clone()], &[])?))) {
        return Ok(self::_reply(&[rt::k(K + 599 /* no_news */).clone(), v_memory.clone(), V::None, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GOOD_NEWS_SAID), "search", &[v_clean.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_LANDED), "search", &[v_clean.clone()], &[])?) || { let mut r1122 = false;
        'g1122: for x1123 in rt::iter(&rt::g(n::G_NOT_GLAD_WORDS))? {
        let v_word = x1123;
        if rt::truthy(&crate::compose::negated(&[v_clean.clone(), v_word.clone(), V::Int(3)])?) { r1122 = true; break 'g1122; }
        }
r1122 }) {
            return Ok(self::_reply(&[rt::k(K + 600 /* good_news_not_landed */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
        }
        return Ok(self::_reply(&[rt::k(K + 258 /* happy */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_about = self::_about_bot(&[v_clean.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 60 /* understood */))? } else { V::None }, v_memory.clone()])?;
    if rt::truthy(&v_about) {
        return Ok(crate::compose::pick(&[v_about.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::isa(&rt::get(&v_memory, rt::k(K + 60 /* understood */))?, &[B::dict]) && rt::truthy(&rt::get(&rt::index(&v_memory, rt::k(K + 60 /* understood */))?, rt::k(K + 82 /* about_bot_kind */))?)) {
        return Ok(V::None);
    }
    v_opinion = self::_opinion(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_opinion) {
        return Ok(v_opinion.clone());
    }
    v_worry_someone = self::_worry_someone(&[v_said.clone(), v_memory.clone()])?;
    if rt::eq_str(&v_worry_someone, "pass") {
        return Ok(V::None);
    }
    if rt::truthy(&v_worry_someone) {
        return Ok(crate::compose::pick(&[v_worry_someone.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_early = self::_early_start(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_early) {
        return Ok(crate::compose::pick(&[v_early.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_row = self::_a_row(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_row) {
        return Ok(v_row.clone());
    }
    v_row_next = self::_a_row_next(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_row_next) {
        return Ok(v_row_next.clone());
    }
    v_row_ending = self::_a_row_ending(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_row_ending) {
        return Ok(v_row_ending.clone());
    }
    v_someone = self::_about_someone(&[v_clean.clone(), v_memory.clone()])?;
    v_follow_up = self::_context_follow_up(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_someone) && rt::contains(&rt::b(B::set, &[rt::method(&rt::g(n::G_SOMEONE_NORMAL), "values", &[], &[])?], &[])?, &v_someone)? && (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_IS_IT_NORMAL), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_NEXT_STEP), "search", &[v_clean.clone()], &[])?))) {
        return Ok(v_someone.clone());
    }
    if rt::truthy(&v_follow_up) {
        return Ok(v_follow_up.clone());
    }
    if (rt::truthy(&v_other) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(16))?) {
        if !rt::truthy(&crate::compose::badnews::reads_as_news_with_a_name(&[v_clean.clone()])?) {
            return Ok(rt::call(&rt::g(n::G__someone_reply), &{ let mut i1124: Vec<V> = Vec::new();
i1124.push(v_memory.clone());
i1124.extend(rt::collect(&v_other)?); i1124 }, &[("said", v_said.clone())])?);
        }
    }
    v_standing = self::_standing(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_standing) {
        return Ok(v_standing.clone());
    }
    v_bare = self::_bare_feeling(&[rt::method(&rt::g(n::G_STATE_WHEN), "sub", &[rt::k(K + 20 /*   */).clone(), v_clean.clone()], &[])?])?;
    v_read_as = if rt::truthy(&v_as_said) { v_understood.clone() } else { V::None };
    v_feeling = self::_feeling(&[v_clean.clone(), v_read_as.clone(), v_bare.clone(), V::Bool(false)])?;
    if (!rt::truthy(&v_feeling) && rt::truthy(&rt::method(&rt::g(n::G_KEEPS_HOW_THEY_ARE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_answers_knows(&[v_text.clone(), v_memory.clone()])?)) {
        v_feeling = self::_feeling(&[v_clean.clone(), v_read_as.clone(), v_bare.clone(), V::Bool(true)])?;
    }
    if (rt::contains(&rt::g(n::G_MOOD_KINDS), &v_feeling)? && rt::truthy(&self::_going_on(&[v_clean.clone()])?)) {
        v_feeling = if rt::truthy(&rt::method(&rt::g(n::G_GOING_ON_LONG), "search", &[v_clean.clone()], &[])?) { rt::k(K + 601 /* ongoing */).clone() } else { rt::k(K + 602 /* recurring */).clone() };
    }
    v_asks = V::Bool((rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 70 /* kind */))?, "question")));
    if rt::eq_str(&v_feeling, "carrying") {
        v_feeling = if rt::truthy(&self::_answers_knows(&[v_text.clone(), v_memory.clone()])?) { V::None } else { rt::k(K + 250 /* not_coping */).clone() };
    }
    if (rt::contains(&rt::g(n::G_MOOD_KINDS), &v_feeling)? && rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_ASKED), "search", &[v_clean.clone()], &[])?)) {
        v_feeling = V::None;
    }
    if (rt::contains(&rt::g(n::G_MOOD_KINDS), &v_feeling)? && rt::truthy(&self::_answers_knows(&[v_text.clone(), v_memory.clone()])?)) {
        v_feeling = V::None;
    }
    if (rt::eq_str(&v_feeling, "rough_day") && rt::truthy(&v_asks) && rt::truthy(&self::_answers_knows(&[v_text.clone(), v_memory.clone()])?)) {
        v_feeling = V::None;
    }
    v_like = self::_feel_like(&[v_clean.clone()])?;
    if (rt::truthy(&v_like) && rt::truthy(&self::_a_feeling_riding_on_the_thread(&[v_clean.clone(), v_memory.clone()])?)) {
        v_like = V::None;
    }
    if (rt::truthy(&v_like) && !rt::eq_str(&v_like, "feel_like")) {
        return Ok(self::_reply(&[v_like.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    if (rt::truthy(&v_someone) && rt::truthy(&v_asks) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(22))?) {
        return Ok(v_someone.clone());
    }
    if (rt::truthy(&v_feeling) && (rt::truthy(&v_bare) || rt::truthy(&self::_about_the_person(&[v_understood.clone()])?)) && (rt::truthy(&v_chatty) || rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(12))? || !rt::truthy(&v_asks))) {
        if rt::contains(rt::k(K + 603), &v_feeling)? {
            let _ = self::_the_weight_said(&[v_memory.clone(), v_feeling.clone()])?;
            v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
            v_turn_no = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
            if rt::eq(&rt::get(&v_memory, rt::k(K + 604 /* mood_advice */))?, &rt::sub(&v_turn_no, &V::Int(1))?) {
                let w1125 = v_turn_no.clone();
                rt::set_index(&v_memory, rt::k(K + 604 /* mood_advice */), w1125)?;
                return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 605 /* recurring_next */))?], &[])?, v_memory.clone(), v_clean.clone()])?);
            }
            let w1126 = v_turn_no.clone();
            rt::set_index(&v_memory, rt::k(K + 604 /* mood_advice */), w1126)?;
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), &v_feeling)?], &[])?, v_memory.clone(), v_clean.clone()])?);
        }
        if (rt::eq_str(&v_feeling, "annoyed") && rt::truthy(&rt::method(&rt::g(n::G_AT_MYSELF), "search", &[v_clean.clone()], &[])?)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_AT_MYSELF_REPLIES), v_memory.clone(), v_clean.clone()])?);
        }
        if (rt::eq_str(&v_feeling, "happy") && rt::truthy(&rt::method(&rt::g(n::G_NOT_PROUD), "search", &[v_clean.clone()], &[])?)) {
            v_feeling = rt::k(K + 260 /* guilty */).clone();
        } else {
            if (rt::eq_str(&v_feeling, "happy") && rt::truthy(&rt::method(&rt::g(n::G_PROUD_OF_MYSELF), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PROUD_OF_ANOTHER), "search", &[v_clean.clone()], &[])?)) {
                v_feeling = rt::k(K + 606 /* proud */).clone();
            }
        }
        if (rt::eq_str(&v_feeling, "happy") && rt::truthy(&rt::method(&rt::g(n::G_DOUBT_FRAME), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_praised_the_answer(&[v_clean.clone()])?)) {
            v_feeling = V::None;
        }
        if (rt::eq_str(&v_feeling, "confused") && rt::isa(&v_memory, &[B::dict])) {
            v_plainer = crate::memory::meant::answer_for(&[v_clean.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_plainer) && rt::truthy(&rt::method(&rt::lower(&v_plainer)?, "startswith", &[rt::g(n::G_MEANT_LEADS)], &[])?)) {
                return Ok(v_plainer.clone());
            }
        }
        if rt::contains(rt::k(K + 607), &v_feeling)? {
            return Ok(self::_reply(&[v_feeling.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
        }
        return Ok(self::_reply(&[v_feeling.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, if rt::contains(rt::k(K + 608), &v_feeling)? { v_clean.clone() } else { rt::k(K + 0 /*  */).clone() }])?);
    }
    if rt::truthy(&v_like) {
        return Ok(self::_reply(&[v_like.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    v_against = self::_against_me(&[v_clean.clone()])?;
    if rt::truthy(&v_against) {
        return Ok(self::_reply(&[v_against.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    v_stuck = self::_stuck(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_stuck) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(16))?) {
        if !(rt::eq_str(&v_stuck, "effort") && rt::truthy(&self::_answers_knows(&[v_text.clone(), v_memory.clone()])?)) {
            v_kind = if rt::contains(&rt::g(n::G_REPLIES), &rt::add(rt::k(K + 610 /* stuck_ */), &v_stuck)?)? { rt::add(rt::k(K + 610 /* stuck_ */), &v_stuck)? } else { rt::k(K + 611 /* stuck */).clone() };
            if (rt::contains(rt::k(K + 612), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G_LONG_SPAN), "search", &[v_clean.clone()], &[])?)) {
                'l1128: for x1127 in rt::iter(&V::tuple(vec![rt::rem(rt::k(K + 613 /* stuck_%s_days */), &v_stuck)?, rt::k(K + 614 /* stuck_sleep_days */).clone()]))? {
                    v_days = x1127;
                    if rt::contains(&rt::g(n::G_REPLIES), &v_days)? {
                        v_kind = v_days.clone();
                        break 'l1128;
                    }
                }
            }
            return Ok(self::_reply(&[v_kind.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
        }
    }
    if (rt::truthy(&self::_my_night(&[v_clean.clone()])?) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(18))?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 615 /* stuck_sleep */))?], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    v_someone = self::_about_someone(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_someone) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(22))?) {
        return Ok(v_someone.clone());
    }
    v_news = self::_news(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_news) {
        return Ok(v_news.clone());
    }
    if rt::truthy(&self::_question_coming(&[v_understood.clone()])?) {
        return Ok(self::_reply(&[rt::k(K + 577 /* opening */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_thing = self::_their_thing(&[v_clean.clone(), v_tokens.clone(), v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(v_thing.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAY_SOMETHING), "search", &[rt::b(B::re_sub, &[rt::k(K + 616 /* \\s+(?:though|tho)$ */).clone(), rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASK_WHETHER_TO_SPEAK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_reply(&[rt::k(K + 617 /* say_something */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&self::_says_dont_know(&[v_clean.clone(), v_tokens.clone()])?) {
        return Ok(self::_reply(&[self::_idk_kind(&[v_memory.clone()])?, v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_carried_on = if rt::isa(&v_memory, &[B::dict]) { crate::memory::more::reply_for(&[v_text.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_carried_on) {
        return Ok(v_carried_on.clone());
    }
    v_plan = self::_intent(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_plan) {
        if rt::contains(rt::k(K + 618), &v_plan)? {
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::index(&rt::g(n::G_REPLIES), &v_plan)?], &[])?, v_memory.clone(), v_clean.clone()])?);
        }
        return Ok(self::_reply(&[v_plan.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_reading = crate::compose::reading::reply_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reading) {
        return Ok(v_reading.clone());
    }
    v_doubted = if rt::isa(&v_memory, &[B::dict]) { crate::compose::doubt::reply_for(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_doubted) {
        return Ok(v_doubted.clone());
    }
    v_verdict = { let o1129 = crate::compose::verdict::reply_for(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o1129) { o1129 } else { crate::compose::verdict::next_step(&[v_clean.clone(), v_memory.clone()])? } };
    if (rt::truthy(&v_verdict) && !rt::contains(&rt::g(crate::compose::verdict::n::G_QUESTION_BACK_LINES), &v_verdict)?) {
        return Ok(v_verdict.clone());
    }
    v_step = crate::compose::step_when_low(&[v_clean.clone(), v_memory.clone(), rt::bit_or(&rt::g(n::G_FEELING_SAID), &rt::g(crate::compose::fallback::n::G_COMFORT_SAID))?])?;
    if rt::truthy(&v_step) {
        return Ok(v_step.clone());
    }
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    v_held = if rt::isa(&v_memory, &[B::dict]) { crate::memory::thread::checking_the_verdict(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_held) {
        return Ok(v_held.clone());
    }
    v_checked = if rt::isa(&v_memory, &[B::dict]) { crate::memory::thread::checking_a_fact(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_checked) {
        return Ok(v_checked.clone());
    }
    v_judged = self::_judged(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_judged) {
        return Ok(v_judged.clone());
    }
    if (rt::contains(&v_tokens, rt::k(K + 619 /* help */))? && { let mut r1130 = true;
    'g1130: for x1131 in rt::iter(&v_tokens)? {
    let v_t = x1131;
    if !rt::contains(&rt::g(n::G_HELP_ONLY), &v_t)? { r1130 = false; break 'g1130; }
    }
r1130 }) {
        let w1132 = self::_the_nod(&[v_memory.clone()])?;
        let u1132 = rt::unpack(&w1132, 2)?;
        v_nod = u1132[0].clone();
        v_nod_seed = u1132[1].clone();
        if rt::eq_str(&v_nod, "ack") {
            return Ok(self::_reply(&[rt::k(K + 621 /* help_ask */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
        }
    }
    v_job_step = if !rt::truthy(&v_live_emergency) { self::_the_ask_after_a_job_that_went(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_job_step) {
        return Ok(v_job_step.clone());
    }
    v_steps = if !rt::truthy(&v_live_emergency) { crate::memory::stuck::pool(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_steps) {
        v_again_steps = if rt::isa(&v_memory, &[B::dict]) { crate::memory::repeat::answer_for(&[v_text.clone(), v_memory.clone()])? } else { V::None };
        if rt::truthy(&v_again_steps) {
            return Ok(v_again_steps.clone());
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_steps.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_A_TOLD_BACK), "search", &[v_clean.clone()], &[])?)) {
        v_told = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_told) {
            return Ok(v_told.clone());
        }
    }
    v_short = self::_short_talk(&[v_clean.clone(), v_tokens.clone(), v_memory.clone()])?;
    if rt::truthy(&v_short) {
        if rt::eq_str(&v_short, "again_what") {
            v_steps = self::_the_steps_again(&[v_memory.clone()])?;
            if rt::truthy(&v_steps) {
                return Ok(v_steps.clone());
            }
        }
        return Ok(self::_reply(&[v_short.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, if rt::eq_str(&v_short, "overloaded") { v_clean.clone() } else { rt::k(K + 0 /*  */).clone() }])?);
    }
    v_again = if rt::isa(&v_memory, &[B::dict]) { crate::memory::repeat::answer_for(&[v_text.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_again) {
        return Ok(v_again.clone());
    }
    v_what = crate::memory::meant::answer_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_what) {
        return Ok(v_what.clone());
    }
    v_heavy = if rt::truthy(&self::_a_bare_acknowledgement(&[v_clean.clone()])?) { self::_the_heavy_line(&[v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&v_heavy) {
        return Ok(self::_reply(&[rt::k(K + 284 /* nod_after_news */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_heavy.clone()])?);
    }
    if rt::truthy(&self::_a_plain_good_answer(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_reply(&[rt::k(K + 573 /* positive */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_THEY_ARE_LINE), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_denies_a_good_word(&[v_tokens.clone()])?)) {
        return Ok(self::_reply(&[rt::k(K + 573 /* positive */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 622 /* \\bnot (?:too |half )?bad\\b */).clone(), v_clean.clone()], &[])?) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(8))?) {
        let w1133 = self::_the_nod(&[v_memory.clone()])?;
        let u1133 = rt::unpack(&w1133, 2)?;
        v_nod = u1133[0].clone();
        v_nod_seed = u1133[1].clone();
        return Ok(self::_reply(&[v_nod.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_nod_seed.clone()])?);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 623 /* agrees_to_try */))?) && rt::le(&V::int(rt::len(&v_tokens)?), &V::Int(10))?) {
        return Ok(self::_reply(&[rt::k(K + 624 /* try_ack */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
    }
    if !rt::truthy(&self::_mid_chat(&[v_memory.clone()])?) {
        v_asked = self::_a_judgement_asked(&[v_clean.clone()])?;
        if rt::truthy(&v_asked) {
            return Ok(self::_reply(&[v_asked.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_clean.clone()])?);
        }
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 625 /* asks_a_verdict */))?) && rt::truthy(&crate::compose::verdict::answers_the_ask(&[{ let o1134 = rt::get(&v_understood, rt::k(K + 85 /* clean */))?; if rt::truthy(&o1134) { o1134 } else { v_text.clone() } }, v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_thinks = self::_somebody_thinks_i_should(&[v_clean.clone()])?;
    if (rt::truthy(&v_thinks) && !rt::truthy(&crate::compose::fallback::_a_relationship_ending(&[v_clean.clone()])?)) {
        return Ok(crate::compose::pick(&[self::_thinks_pool(&[rt::index(&v_thinks, &V::Int(0))?])?, v_memory.clone(), v_text.clone()])?);
    }
    v_recommended = self::_somebody_recommended_a_thing(&[v_clean.clone()])?;
    if rt::truthy(&v_recommended) {
        return Ok(crate::compose::pick(&[rt::g(n::G_SECONDHAND_PRAISE_REPLIES), v_memory.clone(), v_text.clone()])?);
    }
    if (!rt::truthy(&v_chatty) || rt::truthy(&v_live_emergency)) {
        if (!rt::truthy(&v_live_emergency) && rt::isa(&v_memory, &[B::dict])) {
            v_carried = crate::memory::repeat::carried_on(&[v_text.clone(), v_memory.clone()])?;
            if rt::truthy(&v_carried) {
                return Ok(v_carried.clone());
            }
        }
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 626 /* agreement */))?)) {
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 82 /* about_bot_kind */))?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_laughed) || { let mut r1135 = false;
    'g1135: for x1136 in rt::iter(&v_tokens)? {
    let v_t = x1136;
    if rt::contains(&rt::g(n::G_LAUGH_WORDS), &v_t)? { r1135 = true; break 'g1135; }
    }
r1135 }) {
        return Ok(self::_reply(&[rt::k(K + 587 /* laugh */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if (rt::contains(&v_tokens, rt::k(K + 627 /* worries */))? || rt::contains(&v_tokens, rt::k(K + 628 /* problem */))?) {
        let w1137 = self::_the_nod(&[v_memory.clone()])?;
        let u1137 = rt::unpack(&w1137, 2)?;
        v_nod = u1137[0].clone();
        v_nod_seed = u1137[1].clone();
        return Ok(self::_reply(&[v_nod.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_nod_seed.clone()])?);
    }
    if rt::truthy(&self::_only_a_refusal(&[v_clean.clone(), v_tokens.clone()])?) {
        return Ok(self::_reply(&[rt::k(K + 629 /* no */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if ({ let mut r1138 = false;
    'g1138: for x1139 in rt::iter(&v_tokens)? {
    let v_t = x1139;
    if rt::contains(rt::k(K + 630), &v_t)? { r1138 = true; break 'g1138; }
    }
r1138 } || (rt::contains(&v_tokens, rt::k(K + 631 /* not */))? && rt::contains(&v_tokens, rt::k(K + 632 /* sure */))?) || (rt::contains(&v_tokens, rt::k(K + 138 /* dont */))? && rt::contains(&v_tokens, rt::k(K + 139 /* know */))?)) {
        return Ok(self::_reply(&[self::_idk_kind(&[v_memory.clone()])?, v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_GOOD), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_reply(&[rt::k(K + 251 /* bad_day */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_self_positive = V::Bool(({ let mut r1142 = false;
    'g1142: for x1143 in rt::iter(&v_tokens)? {
    let v_t = x1143;
    if rt::contains(rt::k(K + 634), &v_t)? { r1142 = true; break 'g1142; }
    }
r1142 } && !rt::truthy(&self::_denies_a_good_word(&[v_tokens.clone()])?) && { let mut r1144 = true;
    'g1144: for x1145 in rt::iter(&v_tokens)? {
    let v_t = x1145;
    if !(rt::contains(&rt::g(n::G_POSITIVE), &v_t)? || rt::contains(rt::k(K + 633), &v_t)?) { r1144 = false; break 'g1144; }
    }
r1144 }));
    if rt::truthy(&v_self_positive) {
        return Ok(self::_reply(&[rt::k(K + 573 /* positive */).clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, rt::default(n::G__reply, 3)])?);
    }
    v_answered = if rt::isa(&v_memory, &[B::dict]) { crate::compose::reaction::reply_for(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if rt::truthy(&v_answered) {
        return Ok(v_answered.clone());
    }
    let w1146 = self::_the_nod(&[v_memory.clone()])?;
    let u1146 = rt::unpack(&w1146, 2)?;
    v_nod = u1146[0].clone();
    v_nod_seed = u1146[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_NOD), "match", &[v_clean.clone()], &[])?) && rt::truthy(&crate::compose::fallback::_a_good_time(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(self::_reply(&[v_nod.clone(), v_memory.clone(), self::_name(&[v_memory.clone()])?, v_nod_seed.clone()])?);
}
static SIG__respond: rt::Sig = rt::Sig { name: "_respond", params: &["text", "memory", "as_said"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_LINGERED_LINE, rt::import_from(crate::compose::ID, "LINGERED_LINE")?);
    rt::gset(n::G_badnews, rt::import_from(crate::compose::ID, "badnews")?);
    rt::gset(n::G_circumstance, rt::import_from(crate::compose::ID, "circumstance")?);
    rt::gset(n::G_doubted, rt::import_from(crate::compose::ID, "doubted")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_greet_with, rt::import_from(crate::compose::ID, "greet_with")?);
    rt::gset(n::G_nearly, rt::import_from(crate::compose::ID, "nearly")?);
    rt::gset(n::G_negated, rt::import_from(crate::compose::ID, "negated")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_says_it_has_lingered, rt::import_from(crate::compose::ID, "says_it_has_lingered")?);
    rt::gset(n::G_step_when_low, rt::import_from(crate::compose::ID, "step_when_low")?);
    rt::gset(n::G_leaving_reading, rt::import_from(crate::compose::ID, "leaving")?);
    rt::gset(n::G_limit_line, rt::import_from(crate::compose::ID, "limit")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_reads_like_a_symptom, rt::import_from(crate::compose::badnews::ID, "reads_like_a_symptom")?);
    rt::gset(n::G_a_detail_of_the_news, rt::import_from(crate::compose::goodnews::ID, "a_detail_of_the_news")?);
    rt::gset(n::G_asks_for_news, rt::import_from(crate::compose::goodnews::ID, "asks_for_news")?);
    rt::gset(n::G_MORE_OF_THE_NEWS, rt::import_from(crate::compose::goodnews::ID, "MORE_OF_THE_NEWS")?);
    rt::gset(n::G_MORE_OF_THE_NEWS_ARRIVAL, rt::import_from(crate::compose::goodnews::ID, "MORE_OF_THE_NEWS_ARRIVAL")?);
    rt::gset(n::G_MORE_OF_THE_NEWS_SCORE, rt::import_from(crate::compose::goodnews::ID, "MORE_OF_THE_NEWS_SCORE")?);
    rt::gset(n::G_reads_as_a_pass, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_pass")?);
    rt::gset(n::G_reads_as_a_win_nobody_noticed, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_win_nobody_noticed")?);
    rt::gset(n::G_reads_as_a_prize_in_a_message, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_prize_in_a_message")?);
    rt::gset(n::G_reads_as_good_news, rt::import_from(crate::compose::goodnews::ID, "reads_as_good_news")?);
    rt::gset(n::G_reply_for_a_win_from_a_past_year, rt::import_from(crate::compose::goodnews::ID, "reply_for_a_win_from_a_past_year")?);
    rt::gset(n::G_hope, rt::import_from(crate::memory::ID, "hope")?);
    rt::gset(n::G_matters, rt::import_from(crate::memory::ID, "matters")?);
    rt::gset(n::G_obstacle, rt::import_from(crate::memory::ID, "obstacle")?);
    rt::gset(n::G_plan_steps, rt::import_from(crate::memory::ID, "plan")?);
    rt::gset(n::G_asks_what_today_is, rt::import_from(crate::memory::when::ID, "asks_what_today_is")?);
    rt::gset(n::G_another_size, rt::import_from(crate::memory::ID, "size")?);
    rt::gset(n::G__NO_REASON, rt::import_from(crate::memory::cause::ID, "NO_REASON")?);
    rt::gset(n::G_the_body_is_short_of_sleep, rt::import_from(crate::knowledge::lookup::ID, "the_body_is_short_of_sleep")?);
    rt::gset(n::G_breeds, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_topics, rt::import_from(crate::understanding::ID, "topics")?);
    rt::gset(n::G_ADDRESSED, rt::import_from(crate::understanding::kinds::ID, "ADDRESSED")?);
    rt::gset(n::G_EMOTION_WORDS, rt::import_from(crate::understanding::kinds::ID, "EMOTION_WORDS")?);
    rt::gset(n::G_THANKS_NOISE, rt::import_from(crate::understanding::kinds::ID, "THANKS_NOISE")?);
    rt::gset(n::G_ANSWERING_A_QUOTED_ASK, rt::import_from(crate::understanding::kinds::ID, "ANSWERING_A_QUOTED_ASK")?);
    rt::gset(n::G_cue_about_person, rt::import_from(crate::understanding::kinds::ID, "cue_about_person")?);
    rt::gset(n::G_the_manners_question, rt::import_from(crate::understanding::kinds::ID, "the_manners_question")?);
    rt::gset(n::G_verdicts_a_thing, rt::import_from(crate::understanding::kinds::ID, "verdicts_a_thing")?);
    rt::gset(n::G_shortage_of, rt::import_from(crate::understanding::kinds::ID, "shortage_of")?);
    rt::gset(n::G_loss_reading, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_onscreen, rt::import_from(crate::compose::ID, "onscreen")?);
    rt::gset(n::G_unseen_reading, rt::import_from(crate::compose::ID, "unseen")?);
    rt::gset(n::G_harm_reading, rt::import_from(crate::compose::ID, "harm")?);
    rt::gset(n::G_saidby_reading, rt::import_from(crate::compose::ID, "saidby")?);
    rt::gset(n::G_answer_reaction, rt::import_from(crate::compose::ID, "reaction")?);
    rt::gset(n::G_repair, rt::import_from(crate::compose::ID, "repair")?);
    rt::gset(n::G_said_about_me, rt::import_from(crate::compose::ID, "said_about_me")?);
    rt::gset(n::G_DEEDS_WITH_A_CARD, rt::import_from(crate::compose::repair::ID, "DEEDS_WITH_A_CARD")?);
    rt::gset(n::G_amends_to, rt::import_from(crate::compose::repair::ID, "amends_to")?);
    rt::gset(n::G_deed_of, rt::import_from(crate::compose::repair::ID, "deed_of")?);
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_with_the_feeling_named, rt::import_from(crate::compose::repair::ID, "with_the_feeling_named")?);
    rt::gset(n::G_reading_reply, rt::import_from(crate::compose::ID, "reading")?);
    rt::gset(n::G_urgent_reading, rt::import_from(crate::compose::ID, "urgent")?);
    rt::gset(n::G_stepwords, rt::import_from(crate::compose::ID, "stepwords")?);
    rt::gset(n::G_verdict_reply, rt::import_from(crate::compose::ID, "verdict")?);
    rt::gset(n::G_doubt_reply, rt::import_from(crate::compose::ID, "doubt")?);
    rt::gset(n::G_occasionplan, rt::import_from(crate::compose::ID, "occasionplan")?);
    rt::gset(n::G_SOMEONE_TROUBLE, rt::import_from(crate::memory::ID, "PERSON_TROUBLE")?);
    rt::gset(n::G_WHO_SAID, rt::import_from(crate::memory::ID, "WHO_SAID")?);
    rt::gset(n::G_about, rt::import_from(crate::memory::ID, "about")?);
    rt::gset(n::G_about_the_person, rt::import_from(crate::memory::ID, "about")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::ID, "current")?);
    rt::gset(n::G_person, rt::import_from(crate::memory::ID, "person")?);
    rt::gset(n::G_person_named, rt::import_from(crate::memory::ID, "person_named")?);
    rt::gset(n::G_trouble, rt::import_from(crate::memory::ID, "trouble")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_you, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::ID, "current")?);
    rt::gset(n::G__last_said, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_you, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_remedy, rt::import_from(crate::memory::ID, "remedy")?);
    rt::gset(n::G_stuck_line, rt::import_from(crate::memory::ID, "stuck")?);
    rt::gset(n::G_thread, rt::import_from(crate::memory::ID, "thread")?);
    rt::gset(n::G_JUDGEMENT_AFTER, rt::import_from(crate::memory::facts::ID, "JUDGEMENT_AFTER")?);
    rt::gset(n::G_JUDGEMENT_NOUNS, rt::import_from(crate::memory::facts::ID, "JUDGEMENT_NOUNS")?);
    rt::gset(n::G__safety_thread, rt::import_from(crate::memory::topics::ID, "in_a_safety_thread")?);
    rt::gset(n::G_names_nothing, rt::import_from(crate::memory::topics::ID, "names_nothing")?);
    rt::gset(n::G__content_words, rt::import_from(crate::memory::topics::ID, "keywords")?);
    rt::gset(n::G__same_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_step_after, rt::import_from(crate::memory::ID, "carried_on")?);
    rt::gset(n::G_passing_the_time, rt::import_from(crate::memory::ID, "passing_the_time")?);
    rt::gset(n::G_the_years, rt::import_from(crate::memory::ID, "the_years")?);
    rt::gset(n::G_talked_to, rt::import_from(crate::memory::ID, "warmth")?);
    rt::gset(n::G_limits, rt::import_from(crate::memory::ID, "limits")?);
    rt::gset(n::G_portions, rt::import_from(crate::memory::ID, "portions")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_hours_after, rt::import_from(crate::memory::ID, "hours")?);
    rt::gset(n::G_limit, rt::import_from(crate::memory::ID, "limit")?);
    rt::gset(n::G_meant, rt::import_from(crate::memory::ID, "meant")?);
    rt::gset(n::G_pile, rt::import_from(crate::memory::ID, "pile")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_tried, rt::import_from(crate::memory::ID, "tried")?);
    rt::gset(n::G_more, rt::import_from(crate::memory::ID, "more")?);
    rt::gset(n::G_returned, rt::import_from(crate::memory::ID, "returned")?);
    rt::gset(n::G_topic_memory, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_A_MOVE, rt::import_from(crate::memory::ack::ID, "A_MOVE")?);
    rt::gset(n::G_a_person_getting_better, rt::import_from(crate::memory::ack::ID, "a_person_getting_better")?);
    rt::gset(n::G_nobody_around, rt::import_from(crate::memory::ack::ID, "nobody_around")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_travel_kb, rt::import_from(crate::knowledge::ID, "travel")?);
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_understanding, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_KNOWN_PLACES, rt::import_from(crate::understanding::topics::ID, "PLACES")?);
    rt::gset(n::G_PRIORITY, V::Int(300));
    rt::gset(n::G_ANSWERS, rt::k(K + 635).clone());
    rt::gset(n::G_TOKEN, rt::pattern(rt::k(K + 636 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_GREET_CORE, rt::const_set(rt::k(K + 637), true));
    rt::gset(n::G_GREET_FILLER, rt::const_set(rt::k(K + 638), true));
    rt::gset(n::G_THANKS_CORE, rt::const_set(rt::k(K + 639), true));
    rt::gset(n::G_THANKS_LOOSE, rt::const_set(rt::k(K + 640), true));
    rt::gset(n::G_HELP_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 641 /* help me us please pls a bit of then now thanks you sir mate */))?], &[])?);
    rt::gset(n::G_THANKS_FILLER, rt::const_set(rt::k(K + 642), true));
    rt::gset(n::G_ACK_WORDS, rt::const_set(rt::k(K + 643), true));
    rt::gset(n::G_LAUGH_WORDS, rt::const_set(rt::k(K + 644), true));
    rt::gset(n::G_LAUGHTER, rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_LAUGHTER, "LAUGHTER")?], &[])?);
    rt::gset(n::G_SAYS_TOO_MUCH, rt::pattern(rt::k(K + 645), &V::Int(2))?);
    rt::gset(n::G_NO_WORDS, rt::const_set(rt::k(K + 646), true));
    rt::gset(n::G_NO_REFUSAL_CONTENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 647))?], &[])?);
    rt::gset(n::G_NOT_A_REFUSAL, rt::pattern(rt::k(K + 648), &V::Int(2))?);
    rt::gset(n::G__only_a_refusal, rt::def(&SIG__only_a_refusal, vec![], self::_only_a_refusal));
    rt::gset(n::G_A_MOOD_SAID_PLAINLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 649 /* awful terrible */))?], &[])?);
    rt::gset(n::G_A_VERDICT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 650))?], &[])?);
    rt::gset(n::G_A_VERDICT_WITH_A_ROLE, rt::method(rt::k(K + 598 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_A_VERDICT_WORD, "A_VERDICT_WORD")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_NOT_A_BARE_VERDICT, rt::b(B::frozenset, &[rt::split(rt::k(K + 651 /* waste mess wreck disaster */))?], &[])?);
    rt::gset(n::G_A_VERDICT_SAID_ALONE, rt::bit_or(&rt::g_checked(n::G_A_VERDICT_WORD, "A_VERDICT_WORD")?, &rt::sub(&rt::g_checked(crate::memory::facts::n::G_SELF_JUDGEMENT, "SELF_JUDGEMENT")?, &rt::g_checked(n::G_NOT_A_BARE_VERDICT, "NOT_A_BARE_VERDICT")?)?)?);
    rt::gset(n::G_A_VERDICT_ON_ITS_OWN, rt::method(rt::k(K + 598 /* | */), "join", &[rt::b(B::sorted, &[rt::sub(&rt::g_checked(n::G_A_VERDICT_SAID_ALONE, "A_VERDICT_SAID_ALONE")?, &rt::g_checked(n::G_A_MOOD_SAID_PLAINLY, "A_MOOD_SAID_PLAINLY")?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_OWN_WORTH, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 652), &rt::g_checked(n::G_A_VERDICT_WITH_A_ROLE, "A_VERDICT_WITH_A_ROLE")?)?, rt::k(K + 653))?, &rt::g_checked(n::G_A_VERDICT_ON_ITS_OWN, "A_VERDICT_ON_ITS_OWN")?)?, rt::k(K + 654 /* )\\b(?!\\s+at\\b)) */))?, &V::Int(0))?);
    rt::gset(n::G_OWN_TRAIT, rt::pattern(&rt::add(&rt::add(rt::k(K + 655), &rt::method(rt::k(K + 598 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::understanding::lexicon::n::G_TRAITS, "TRAITS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 656))?, &V::Int(0))?);
    rt::gset(n::G_SOCIAL_TRAIT_SETTING, rt::pattern(rt::k(K + 657), &V::Int(0))?);
    rt::gset(n::G_EVERYTHING_WRONG, rt::pattern(rt::k(K + 658), &V::Int(0))?);
    rt::gset(n::G_OWN_HARSH, rt::pattern(rt::k(K + 659), &V::Int(0))?);
    rt::gset(n::G_LET_SOMEONE_DOWN, rt::pattern(rt::k(K + 660), &V::Int(2))?);
    rt::gset(n::G_KEEPS_FAILING, rt::pattern(rt::k(K + 661), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_PERSONS_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 662))?], &[])?);
    rt::gset(n::G_SELF_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 663 /* i im i'm ive i've me myself we us */))?], &[])?);
    rt::gset(n::G__keeps_failing_theirs, rt::def(&SIG__keeps_failing_theirs, vec![], self::_keeps_failing_theirs));
    rt::gset(n::G__letting_someone_down, rt::def(&SIG__letting_someone_down, vec![], self::_letting_someone_down));
    rt::gset(n::G_ROLE_YOU_CAN_FAIL, rt::g_checked(crate::memory::facts::n::G_ROLE_YOU_CAN_FAIL, "ROLE_YOU_CAN_FAIL")?);
    rt::gset(n::G_NOT_FAIR, rt::pattern(rt::k(K + 664), &V::Int(0))?);
    rt::gset(n::G_NOT_GREAT, rt::pattern(rt::k(K + 665), &V::Int(0))?);
    rt::gset(n::G_ASKS_A_QUESTION, rt::const_set(rt::k(K + 666), true));
    rt::gset(n::G_SELF_WORDS, rt::b(B::frozenset, &[rt::k(K + 667).clone()], &[])?);
    rt::gset(n::G__about_themselves, rt::def(&SIG__about_themselves, vec![], self::_about_themselves));
    rt::gset(n::G_FIRST_COPULA, rt::b(B::frozenset, &[rt::k(K + 668).clone()], &[])?);
    rt::gset(n::G_LEAD_IN_JUDGEMENT, rt::b(B::frozenset, &[rt::k(K + 669).clone()], &[])?);
    rt::gset(n::G_NOT_FAIR_WORDS, rt::b(B::frozenset, &[rt::k(K + 670).clone()], &[])?);
    rt::gset(n::G_OTHER_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 671).clone()], &[])?);
    rt::gset(n::G__themselves_unfair, rt::def(&SIG__themselves_unfair, vec![], self::_themselves_unfair));
    rt::gset(n::G_REACTION_WORDS, rt::k(K + 672).clone());
    rt::gset(n::G_REACTION_WHAT_A, rt::k(K + 673).clone());
    rt::gset(n::G_REACTION_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 674))?], &[])?);
    rt::gset(n::G_REACTION_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 675 /* though tho honestly tbh really stuff mate isnt it hey eh */))?], &[])?);
    rt::gset(n::G_REACTION_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 676 /* that thats this it its */))?], &[])?);
    rt::gset(n::G_REACTION_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 677 /* is was s sounds seems feels look looks */))?], &[])?);
    rt::gset(n::G_REACTION_HOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 678 /* how so very proper pretty really that that s thats */))?], &[])?);
    rt::gset(n::G_REACTION_SIGH, rt::b(B::frozenset, &[rt::split(rt::k(K + 679 /* oh aw ah ooh */))?], &[])?);
    rt::gset(n::G_REACTION_SIGH_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 680))?], &[])?);
    rt::gset(n::G_REACTION_BARE_GOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 681))?], &[])?);
    rt::gset(n::G_REACTION_BARE_FUNNY, rt::b(B::frozenset, &[rt::split(rt::k(K + 682 /* hilarious funny hysterical */))?], &[])?);
    rt::gset(n::G__the_answer_met_it_as_news, rt::def(&SIG__the_answer_met_it_as_news, vec![], self::_the_answer_met_it_as_news));
    rt::gset(n::G__a_loss_before, rt::def(&SIG__a_loss_before, vec![V::Undef, V::None], self::_a_loss_before));
    rt::gset(n::G__a_thread_to_come_back_to, rt::def(&SIG__a_thread_to_come_back_to, vec![], self::_a_thread_to_come_back_to));
    rt::gset(n::G__news_before, rt::def(&SIG__news_before, vec![], self::_news_before));
    rt::gset(n::G__nobody_would_call_it_nice, rt::def(&SIG__nobody_would_call_it_nice, vec![], self::_nobody_would_call_it_nice));
    rt::gset(n::G_REACTION_CHEERFUL, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 683), false)], &[])?);
    rt::gset(n::G_AGREEMENT_ONLY, rt::pattern(rt::k(K + 684), &V::Int(2))?);
    rt::gset(n::G_GRUMBLE, rt::pattern(rt::k(K + 685), &V::Int(2))?);
    rt::gset(n::G_WEATHER, rt::pattern(rt::k(K + 686), &V::Int(2))?);
    rt::gset(n::G__the_agreement_pool, rt::def(&SIG__the_agreement_pool, vec![], self::_the_agreement_pool));
    rt::gset(n::G__reaction, rt::def(&SIG__reaction, vec![], self::_reaction));
    rt::gset(n::G__reaction_pool, rt::def(&SIG__reaction_pool, vec![], self::_reaction_pool));
    rt::gset(n::G_GOOD_NEWS_TURN, rt::pattern(rt::k(K + 687 /* \\b(?:but|though|although|except)\\b(.*)$ */), &V::Int(2))?);
    rt::gset(n::G_OWN_WIN, rt::pattern(rt::k(K + 688), &V::Int(2))?);
    rt::gset(n::G_OWN_SETBACK, rt::pattern(rt::k(K + 689), &V::Int(2))?);
    rt::gset(n::G__turns_on_news, rt::def(&SIG__turns_on_news, vec![], self::_turns_on_news));
    rt::gset(n::G_ASKED_AFTER, rt::pattern(rt::k(K + 690), &V::Int(0))?);
    rt::gset(n::G__asks_after, rt::def(&SIG__asks_after, vec![], self::_asks_after));
    rt::gset(n::G_JUDGEMENT_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 691))?], &[])?);
    rt::gset(n::G_SELF_COPULA, rt::b(B::frozenset, &[rt::k(K + 692).clone()], &[])?);
    rt::gset(n::G__judged_as_a_noun, rt::def(&SIG__judged_as_a_noun, vec![], self::_judged_as_a_noun));
    rt::gset(n::G__when_not_why, rt::def(&SIG__when_not_why, vec![], self::_when_not_why));
    rt::gset(n::G_HARSH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 693))?], &[])?);
    rt::gset(n::G__judged_a_role, rt::def(&SIG__judged_a_role, vec![], self::_judged_a_role));
    rt::gset(n::G__judgement, rt::def(&SIG__judgement, vec![], self::_judgement));
    rt::gset(n::G_DONT_KNOW_WORDS, rt::const_set(rt::k(K + 694), true));
    rt::gset(n::G_BYE_CORE, rt::const_set(rt::k(K + 695), true));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_BYE_FILLER, rt::const_set(rt::k(K + 696), true));
    let mut y1147 = rt::g_checked(n::G_BYE_FILLER, "BYE_FILLER")?;
    let z1147 = rt::g_checked(n::G_LAUGH_WORDS, "LAUGH_WORDS")?;
    rt::ior(&mut y1147, &z1147)?;
    rt::gset(n::G_BYE_FILLER, y1147);
    rt::gset(n::G_BYE_TIME, rt::const_set(rt::k(K + 697), true));
    rt::gset(n::G_BYE_VERB, rt::const_set(rt::k(K + 698), true));
    rt::gset(n::G_SMILES, rt::k(K + 699).clone());
    rt::gset(n::G_JOKE_ASK, rt::pattern(rt::k(K + 700), &V::Int(0))?);
    rt::gset(n::G_JOKE_ASKED, rt::pattern(rt::k(K + 701), &V::Int(0))?);
    rt::gset(n::G_RUNTIME_LIMIT, rt::pattern(rt::k(K + 702), &V::Int(2))?);
    rt::gset(n::G_JOKE_ADVICE, rt::pattern(rt::k(K + 703), &V::Int(0))?);
    rt::gset(n::G_PICK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 704))?], &[])?);
    rt::gset(n::G_WANTS_A_THING, rt::pattern(rt::k(K + 705), &V::Int(0))?);
    rt::gset(n::G_ASKS_ALOUD, rt::pattern(rt::k(K + 706), &V::Int(0))?);
    rt::gset(n::G_JOKES, rt::k(K + 707).clone());
    rt::gset(n::G_SHORT_JOKES, rt::k(K + 708).clone());
    rt::gset(n::G_ROLE_STOP, rt::const_set(rt::k(K + 709), true));
    rt::gset(n::G_COMPARED_ROLE, rt::pattern(rt::k(K + 710), &V::Int(0))?);
    rt::gset(n::G_ROLE_TO_PEOPLE, rt::pattern(rt::k(K + 711), &V::Int(0))?);
    rt::gset(n::G_ROLE, rt::pattern(rt::k(K + 712), &V::Int(0))?);
    rt::gset(n::G_ROLE_WORK, rt::pattern(rt::k(K + 713 /* \\bi work as an? ([a-z]+(?: [a-z]+){0,2}?)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_ROLE_AFTER_ARTICLE, rt::k(K + 714).clone());
    rt::gset(n::G_AGE_BEFORE_A_ROLE, rt::pattern(&rt::add(&rt::add(rt::k(K + 715), &rt::g_checked(n::G_NOT_A_ROLE_AFTER_ARTICLE, "NOT_A_ROLE_AFTER_ARTICLE")?)?, rt::k(K + 716 /* ))) */))?, &V::Int(0))?);
    rt::gset(n::G_PLAIN_TAIL, rt::k(K + 717).clone());
    rt::gset(n::G_OUT_OF_WORK, rt::pattern(&rt::add(rt::k(K + 718), &rt::g_checked(n::G_PLAIN_TAIL, "PLAIN_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_RETIRED, rt::pattern(&rt::add(&rt::add(rt::k(K + 719), &rt::g_checked(n::G_PLAIN_TAIL, "PLAIN_TAIL")?)?, rt::k(K + 720 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_RETIRED_ASKING, rt::pattern(rt::k(K + 721), &V::Int(0))?);
    rt::gset(n::G_PLACE, rt::pattern(rt::k(K + 722), &V::Int(0))?);
    rt::gset(n::G_PLACE_TAIL, V::tuple({ let mut l1148: Vec<V> = Vec::new();
    for x1149 in rt::iter(rt::k(K + 723))? {
    let v_tail = x1149;
    l1148.push(rt::pattern(&v_tail, &V::Int(0))?);
    }
l1148 }));
    rt::gset(n::G_PLACE_MOST, V::Int(4));
    rt::gset(n::G_PLACE_LAST, rt::pattern(rt::k(K + 724 /* ^.*\\bin\\s+([a-z][a-z' -]*)$ */), &V::Int(0))?);
    rt::gset(n::G_PLACE_IDIOM, rt::b(B::frozenset, &[rt::k(K + 725).clone()], &[])?);
    rt::gset(n::G_PLACE_SPAN, rt::pattern(rt::k(K + 726), &V::Int(0))?);
    rt::gset(n::G_PLACE_NONE, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 727), true)], &[])?);
    rt::gset(n::G_PLACE_POINTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 728))?], &[])?);
    rt::gset(n::G_GROWN_IN, rt::pattern(rt::k(K + 729 /* \\bgrew up in\\b|\\bbrought up in\\b|\\braised in\\b */), &V::Int(0))?);
    rt::gset(n::G_PLACE_POSITION, rt::b(B::frozenset, &[rt::k(K + 730).clone()], &[])?);
    rt::gset(n::G_PLACE_NOBODY, rt::pattern(rt::k(K + 731), &V::Int(0))?);
    rt::gset(n::G_AWAY_WORDS, rt::pattern(rt::k(K + 732), &V::Int(0))?);
    rt::gset(n::G_MOVING, rt::pattern(rt::k(K + 733 /* \\b(?:moving|relocating|relocate|relocation)\\b */), &V::Int(0))?);
    rt::gset(n::G_PLACE_THING_OPENS, rt::pattern(rt::k(K + 734 /* ^(?:a|an|the|my|our|his|her|their|this|that)\\b */), &V::Int(2))?);
    rt::gset(n::G_PLACE_TIME, rt::pattern(rt::k(K + 735), &V::Int(2))?);
    rt::gset(n::G_PLACE_TIME_OPENS, rt::pattern(rt::k(K + 736), &V::Int(2))?);
    rt::gset(n::G_TRIP, rt::pattern(rt::k(K + 737), &V::Int(0))?);
    rt::gset(n::G_PET_ANIMALS, rt::k(K + 738).clone());
    rt::gset(n::G_PET, rt::pattern(&rt::add(&rt::add(rt::k(K + 739), &rt::g_checked(n::G_PET_ANIMALS, "PET_ANIMALS")?)?, rt::k(K + 73 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_PET_ANY, rt::pattern(&rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::g_checked(n::G_PET_ANIMALS, "PET_ANIMALS")?)?, rt::k(K + 73 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_GOOD_NEWS, V::tuple(vec![rt::pattern(rt::k(K + 740), &V::Int(0))?, rt::pattern(rt::k(K + 741), &V::Int(0))?, rt::pattern(rt::k(K + 742 /* \\bwe (won|got it|did it)\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 743), &V::Int(0))?, rt::pattern(rt::k(K + 744), &V::Int(0))?, rt::pattern(rt::k(K + 745 /* \\b(the kids|everyone|the family|they) loved it\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 746), &V::Int(0))?]));
    rt::gset(n::G_LOST_JOB, rt::pattern(rt::k(K + 747), &V::Int(0))?);
    rt::gset(n::G__a_job_that_went, rt::def(&SIG__a_job_that_went, vec![], self::_a_job_that_went));
    rt::gset(n::G_JOB_STEP_ASK, rt::pattern(rt::k(K + 748), &V::Int(2))?);
    rt::gset(n::G__the_ask_after_a_job_that_went, rt::def(&SIG__the_ask_after_a_job_that_went, vec![], self::_the_ask_after_a_job_that_went));
    rt::gset(n::G_LOST_WEIGHT, rt::pattern(rt::k(K + 749), &V::Int(0))?);
    rt::gset(n::G_BAD_NEWS, V::tuple(vec![rt::pattern(rt::k(K + 750 /* \\b(didn't|didnt|did not) (get|make|pass|win)\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 751), &V::Int(0))?, rt::pattern(rt::k(K + 752 /* \\bi (failed|didn't pass|didnt pass)\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 753), &V::Int(0))?, rt::pattern(rt::k(K + 754), &V::Int(0))?, rt::pattern(rt::k(K + 755 /* \\bgot (cancelled|canceled|postponed)\\b */), &V::Int(0))?]));
    rt::gset(n::G_TIME_COUNT, rt::k(K + 756).clone());
    rt::gset(n::G_WHEN_DONE, rt::add(&rt::add(rt::k(K + 757), &rt::g_checked(n::G_TIME_COUNT, "TIME_COUNT")?)?, rt::k(K + 758))?);
    rt::gset(n::G_WITH_COMPANY, rt::k(K + 759).clone());
    rt::gset(n::G_WENT_TO, rt::pattern(&rt::add(&rt::add(rt::k(K + 760), &rt::g_checked(n::G_WHEN_DONE, "WHEN_DONE")?)?, rt::k(K + 73 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_WENT_TO_COMPANY, rt::pattern(&rt::add(&rt::add(rt::k(K + 760), &rt::g_checked(n::G_WITH_COMPANY, "WITH_COMPANY")?)?, rt::k(K + 761 /* \\s*[.!]?\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_WENT_TO_SEE, rt::pattern(&rt::add(&rt::add(rt::k(K + 762), &rt::g_checked(n::G_WHEN_DONE, "WHEN_DONE")?)?, rt::k(K + 73 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_WENT_TO_SEE_COMPANY, rt::pattern(&rt::add(&rt::add(rt::k(K + 762), &rt::g_checked(n::G_WITH_COMPANY, "WITH_COMPANY")?)?, rt::k(K + 761 /* \\s*[.!]?\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_WATCHED_THINGS, rt::b(B::frozenset, &[rt::k(K + 763).clone()], &[])?);
    rt::gset(n::G_WATCHED_DESCRIBER, rt::b(B::frozenset, &[rt::k(K + 764).clone()], &[])?);
    rt::gset(n::G_SAID_POOR, rt::b(B::frozenset, &[rt::k(K + 765).clone()], &[])?);
    rt::gset(n::G_NOT_A_NIGHT_OUT, rt::b(B::frozenset, &[rt::k(K + 766).clone()], &[])?);
    rt::gset(n::G__not_a_night_out, rt::def(&SIG__not_a_night_out, vec![], self::_not_a_night_out));
    rt::gset(n::G_NOT_A_PLACE_START, rt::b(B::frozenset, &[rt::k(K + 767).clone()], &[])?);
    rt::gset(n::G_WENT_WRONG, rt::pattern(rt::k(K + 768), &V::Int(0))?);
    rt::gset(n::G_WENT_WELL, rt::pattern(rt::k(K + 769), &V::Int(0))?);
    rt::gset(n::G_POOR_THING, rt::pattern(rt::k(K + 770), &V::Int(2))?);
    rt::gset(n::G__poor_word, rt::def(&SIG__poor_word, vec![], self::_poor_word));
    rt::gset(n::G_VERDICT_WELL, rt::pattern(rt::k(K + 771), &V::Int(0))?);
    rt::gset(n::G_VERDICT_POOR, rt::pattern(rt::k(K + 772), &V::Int(0))?);
    rt::gset(n::G_WENT_BAD_WEATHER, rt::pattern(rt::k(K + 773), &V::Int(0))?);
    rt::gset(n::G_STATUS, rt::pattern(rt::k(K + 774), &V::Int(0))?);
    rt::gset(n::G_JUST_DONE, rt::pattern(rt::k(K + 775 /* \\bjust (finished|done|sent|booked|moved)\\b */), &V::Int(0))?);
    rt::gset(n::G_JUST_STARTED, rt::pattern(rt::k(K + 776 /* \\bjust started\\b */), &V::Int(0))?);
    rt::gset(n::G_CAME_BACK, rt::pattern(rt::k(K + 777 /* \\bjust got back\\b */), &V::Int(0))?);
    rt::gset(n::G_BACK_FROM, rt::pattern(rt::k(K + 778), &V::Int(0))?);
    rt::gset(n::G_BEEN_TO, rt::pattern(rt::k(K + 779), &V::Int(0))?);
    rt::gset(n::G_WENT_TO_ANY, rt::pattern(rt::k(K + 780), &V::Int(0))?);
    rt::gset(n::G_TRIP_NOT_YET, rt::pattern(rt::k(K + 781), &V::Int(0))?);
    rt::gset(n::G_SOME_WHEN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 782), &rt::g_checked(n::G_TIME_COUNT, "TIME_COUNT")?)?, rt::k(K + 783))?, &rt::g_checked(n::G_TIME_COUNT, "TIME_COUNT")?)?, rt::k(K + 784))?, &V::Int(0))?);
    rt::gset(n::G_TRIP_TIME_TAIL, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 785), &rt::g_checked(n::G_TIME_COUNT, "TIME_COUNT")?)?, rt::k(K + 786))?, &rt::g_checked(n::G_TIME_COUNT, "TIME_COUNT")?)?, rt::k(K + 787))?, &V::Int(0))?);
    rt::gset(n::G_TRIP_SHORT_COUNTRIES, rt::b(B::frozenset, &[rt::k(K + 788).clone()], &[])?);
    rt::gset(n::G_PRESENCE, rt::pattern(rt::k(K + 789), &V::Int(0))?);
    rt::gset(n::G_PAUSE, rt::pattern(rt::k(K + 790), &V::Int(0))?);
    rt::gset(n::G__LOST_TAIL, rt::k(K + 791).clone());
    rt::gset(n::G_LOST_ONLY, rt::pattern(&rt::add(rt::k(K + 792), &rt::g_checked(n::G__LOST_TAIL, "_LOST_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__AT_IT_TAIL, rt::k(K + 793).clone());
    rt::gset(n::G_AT_IT, rt::pattern(&rt::add(rt::k(K + 794), &rt::g_checked(n::G__AT_IT_TAIL, "_AT_IT_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__HOW_LONG_AT_IT, rt::pattern(rt::k(K + 795), &V::Int(0))?);
    rt::gset(n::G__asked_about_the_effort, rt::def(&SIG__asked_about_the_effort, vec![], self::_asked_about_the_effort));
    rt::gset(n::G__A_FORM, rt::k(K + 796 /* (?:[a-z]+\\s+){0,3}forms? */).clone());
    rt::gset(n::G__A_THING_TO_MAKE, rt::add(&rt::add(rt::k(K + 797), &rt::g_checked(n::G__A_FORM, "_A_FORM")?)?, rt::k(K + 720 /* ) */))?);
    rt::gset(n::G_STUCK_FEELING, rt::pattern(rt::k(K + 798), &V::Int(0))?);
    rt::gset(n::G__STUCK_ON, rt::k(K + 799).clone());
    rt::gset(n::G__STUCK_TAIL, rt::k(K + 800).clone());
    rt::gset(n::G_STUCK_ON_A_FORM, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G__STUCK_ON, "_STUCK_ON")?, &rt::g_checked(n::G__A_FORM, "_A_FORM")?)?, &rt::g_checked(n::G__STUCK_TAIL, "_STUCK_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_STUCK_ON_A_THING, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G__STUCK_ON, "_STUCK_ON")?, &rt::g_checked(n::G__A_THING_TO_MAKE, "_A_THING_TO_MAKE")?)?, &rt::g_checked(n::G__STUCK_TAIL, "_STUCK_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_RETURNED, rt::pattern(rt::k(K + 801), &V::Int(0))?);
    rt::gset(n::G_BID, rt::pattern(rt::k(K + 802), &V::Int(0))?);
    rt::gset(n::G_LEAVING, rt::pattern(rt::k(K + 803), &V::Int(0))?);
    rt::gset(n::G_HOME_AGAIN, rt::pattern(rt::k(K + 804), &V::Int(0))?);
    rt::gset(n::G_UNDERWAY, rt::pattern(rt::k(K + 805), &V::Int(0))?);
    rt::gset(n::G_IN_BED, rt::pattern(rt::k(K + 806), &V::Int(0))?);
    rt::gset(n::G_AWAKE_SINCE, rt::pattern(rt::k(K + 807), &V::Int(0))?);
    rt::gset(n::G_ERRAND, rt::pattern(rt::k(K + 808), &V::Int(0))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_WISH_LUCK, rt::pattern(rt::k(K + 809), &V::Int(0))?);
    rt::gset(n::G_NEWS_REPLIES, { let mut d1150 = rt::Dict::default();
rt::dict_put(&mut d1150, rt::k(K + 121 /* judged */).clone(), rt::k(K + 810).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 122 /* judged_bare */).clone(), rt::k(K + 811).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 455 /* out_of_work */).clone(), rt::k(K + 812).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 454 /* retired */).clone(), rt::k(K + 813).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 457 /* job */).clone(), rt::k(K + 814).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 449 /* place */).clone(), rt::k(K + 815).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 458 /* place_near */).clone(), rt::k(K + 816).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 459 /* moving */).clone(), rt::k(K + 817).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 460 /* trip */).clone(), rt::k(K + 818).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 462 /* kids */).clone(), rt::k(K + 819).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 463 /* kids_aged */).clone(), rt::k(K + 820).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 487 /* back_from */).clone(), rt::k(K + 821).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 488 /* been_to */).clone(), rt::k(K + 822).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 448 /* med_visit */).clone(), rt::k(K + 823).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 447 /* med_visit_night */).clone(), rt::k(K + 824).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 451 /* med_results */).clone(), rt::k(K + 825).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 442 /* med_clear_plural */).clone(), rt::k(K + 826).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 443 /* med_clear */).clone(), rt::k(K + 827).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 446 /* med_diagnosis */).clone(), rt::k(K + 828).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 438 /* med_part_fine */).clone(), rt::k(K + 829).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 439 /* med_part_fine_result */).clone(), rt::k(K + 830).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 441 /* med_wearing */).clone(), rt::k(K + 831).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 440 /* med_dressing */).clone(), rt::k(K + 832).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 450 /* med_out */).clone(), rt::k(K + 833).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 465 /* pet */).clone(), rt::k(K + 834).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 464 /* pet_named */).clone(), rt::k(K + 835).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 392 /* good_news */).clone(), rt::k(K + 836).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 569 /* more_of_the_news */).clone(), rt::g_checked(n::G_MORE_OF_THE_NEWS, "MORE_OF_THE_NEWS")?)?;
rt::dict_put(&mut d1150, rt::k(K + 572 /* more_of_the_news_score */).clone(), rt::g_checked(n::G_MORE_OF_THE_NEWS_SCORE, "MORE_OF_THE_NEWS_SCORE")?)?;
rt::dict_put(&mut d1150, rt::k(K + 571 /* more_of_the_news_arrival */).clone(), rt::g_checked(n::G_MORE_OF_THE_NEWS_ARRIVAL, "MORE_OF_THE_NEWS_ARRIVAL")?)?;
rt::dict_put(&mut d1150, rt::k(K + 469 /* bad_news */).clone(), rt::k(K + 837).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 468 /* lost_job */).clone(), rt::k(K + 838).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 467 /* lost_weight */).clone(), rt::k(K + 839).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 472 /* nothing_on */).clone(), rt::k(K + 840).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 470 /* status */).clone(), rt::k(K + 841).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 483 /* saw_it_told */).clone(), rt::k(K + 842).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 482 /* saw_it_poor */).clone(), rt::k(K + 843).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 495 /* day_out_poor */).clone(), rt::k(K + 844).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 485 /* saw_it */).clone(), rt::k(K + 845).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 489 /* day_out */).clone(), rt::k(K + 846).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 496 /* day_out_well */).clone(), rt::k(K + 847).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 479 /* night_out_well */).clone(), rt::k(K + 848).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 481 /* night_out_poor */).clone(), rt::k(K + 849).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 480 /* night_out_weather */).clone(), rt::k(K + 850).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 484 /* night_out_poor_said */).clone(), rt::k(K + 851).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 475 /* move_done */).clone(), rt::k(K + 852).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 476 /* just_done */).clone(), rt::k(K + 853).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 474 /* just_started */).clone(), rt::k(K + 854).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 473 /* came_back */).clone(), rt::k(K + 855).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 404 /* presence */).clone(), rt::k(K + 856).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 405 /* pause */).clone(), rt::k(K + 857).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 403 /* lost */).clone(), rt::k(K + 858).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 401 /* at_it */).clone(), rt::k(K + 859).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 402 /* the_long_haul */).clone(), rt::k(K + 860).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 400 /* a_stuck_feeling */).clone(), rt::k(K + 861).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 398 /* on_a_form */).clone(), rt::k(K + 862).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 399 /* on_the_thing */).clone(), rt::k(K + 863).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 406 /* returned */).clone(), rt::k(K + 864).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 407 /* bid */).clone(), rt::k(K + 865).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 411 /* leaving */).clone(), rt::k(K + 866).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 410 /* leaving_bed */).clone(), rt::k(K + 867).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 408 /* home_again */).clone(), rt::k(K + 868).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 453 /* wish_luck */).clone(), rt::k(K + 869).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 412 /* underway */).clone(), rt::k(K + 870).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 413 /* in_bed */).clone(), rt::k(K + 871).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 414 /* awake */).clone(), rt::k(K + 872).clone())?;
rt::dict_put(&mut d1150, rt::k(K + 416 /* chore */).clone(), rt::k(K + 873).clone())?;
V::dict(d1150) });
    rt::gset(n::G__as_a_pattern, rt::def(&SIG__as_a_pattern, vec![], self::_as_a_pattern));
    rt::gset(n::G_HANDS_IT_BACK, V::tuple({ let mut l1151: Vec<V> = Vec::new();
    for x1152 in rt::iter(rt::k(K + 874))? {
    let v_kind = x1152;
    for x1153 in rt::iter(&rt::index(&rt::g_checked(n::G_NEWS_REPLIES, "NEWS_REPLIES")?, &v_kind)?)? {
    let v_line = x1153;
    l1151.push(self::_as_a_pattern(&[v_line.clone()])?);
    }
    }
l1151 }));
    rt::gset(n::G_hands_it_back, rt::def(&SIG_hands_it_back, vec![], self::hands_it_back));
    let mut y1154 = rt::g_checked(n::G_ACK_WORDS, "ACK_WORDS")?;
    let z1154 = rt::const_set(rt::k(K + 875), true);
    rt::ior(&mut y1154, &z1154)?;
    rt::gset(n::G_ACK_WORDS, y1154);
    rt::gset(n::G_POSITIVE, rt::const_set(rt::k(K + 876), true));
    rt::gset(n::G_FEELINGS, rt::k(K + 877).clone());
    rt::gset(n::G_FLAT_IDIOM, rt::pattern(rt::k(K + 878 /* \\bflat\\s+(?:out|broke)\\b|\\bflat as (?:a|an) \\w+ */), &V::Int(0))?);
    rt::gset(n::G_NOT_LANDED, rt::pattern(rt::k(K + 879), &V::Int(0))?);
    rt::gset(n::G_GOOD_NEWS_SAID, rt::pattern(rt::k(K + 880), &V::Int(0))?);
    rt::gset(n::G_ANY_WORLD_NEWS_ON, rt::pattern(rt::k(K + 881 /* \\bany\\s+news\\s+(?:on|about|of)\\s+\\w */), &V::Int(0))?);
    rt::gset(n::G_NOT_GLAD_WORDS, rt::k(K + 882).clone());
    rt::gset(n::G_ANNOUNCED_ONE, rt::pattern(rt::k(K + 883), &V::Int(0))?);
    rt::gset(n::G_NEWS_AFTER, rt::pattern(rt::k(K + 884), &V::Int(2))?);
    rt::gset(n::G_ASKED_ABOUT_THE_BOT, rt::pattern(rt::k(K + 885), &V::Int(0))?);
    rt::gset(n::G_SELF_INSULT, rt::pattern(rt::k(K + 886), &V::Int(0))?);
    rt::gset(n::G_MOOD_FOR, rt::pattern(rt::k(K + 887 /* \\bin (?:a|the) mood for\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_MYSELF, rt::pattern(rt::k(K + 888), &V::Int(0))?);
    rt::gset(n::G_THING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 889 /* flat empty blank hollow numb */))?], &[])?);
    rt::gset(n::G__a_thing_in_front, rt::def(&SIG__a_thing_in_front, vec![], self::_a_thing_in_front));
    rt::gset(n::G_SPENT_MONEY, rt::pattern(rt::k(K + 890 /* \\bspent\\s+(?:up|all|it|my|the|every|so\\s+much)\\b */), &V::Int(0))?);
    rt::gset(n::G_LOW_THING, rt::pattern(rt::k(K + 891), &V::Int(0))?);
    rt::gset(n::G_TIRED_PERSISTENT, rt::pattern(rt::k(K + 892), &V::Int(0))?);
    rt::gset(n::G_TIRED_DESPITE_SLEEP, rt::pattern(rt::k(K + 893), &V::Int(0))?);
    rt::gset(n::G_SLEEP_WORD, rt::pattern(rt::k(K + 894 /* \\b(?:sleep|sleeping|slept|hours|nights?)\\b */), &V::Int(0))?);
    rt::gset(n::G_ACT_GERUND, rt::k(K + 895).clone());
    rt::gset(n::G_IRREGULAR_DEED, rt::k(K + 896).clone());
    rt::gset(n::G_DEED_TAIL, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 897 /* (?:about|for|over)\\s+(?:not\\s+[a-z]+ing\\b| */), &rt::g_checked(n::G_ACT_GERUND, "ACT_GERUND")?)?, rt::k(K + 898 /* \\b)|that\\s+i\\s+(?:[a-z]+ed\\b| */))?, &rt::g_checked(n::G_IRREGULAR_DEED, "IRREGULAR_DEED")?)?, rt::k(K + 720 /* ) */))?);
    rt::gset(n::G_GUILT_WORD, rt::k(K + 899).clone());
    rt::gset(n::G_GUILT_DEED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 900), &rt::g_checked(n::G_GUILT_WORD, "GUILT_WORD")?)?, rt::k(K + 901 /* \\s+(?: */))?, &rt::g_checked(n::G_DEED_TAIL, "DEED_TAIL")?)?, rt::k(K + 720 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G_REGRET_DEED, rt::pattern(rt::k(K + 902), &V::Int(0))?);
    rt::gset(n::G_SICK_DEED, rt::pattern(&rt::add(&rt::add(rt::k(K + 903), &rt::g_checked(n::G_IRREGULAR_DEED, "IRREGULAR_DEED")?)?, rt::k(K + 904 /* )|(?:(?:about|for|over)\\s+not\\s+[a-z]+ing\\b)) */))?, &V::Int(0))?);
    rt::gset(n::G_BODY_FEELING_SHAPE, rt::pattern(rt::k(K + 905), &V::Int(0))?);
    rt::gset(n::G_BODY_PART_FEELING, rt::pattern(rt::k(K + 906), &V::Int(0))?);
    rt::gset(n::G_BODY_AT_THOUGHT, rt::pattern(rt::k(K + 907), &V::Int(0))?);
    rt::gset(n::G_BODY_BEFORE_AN_EVENT, rt::pattern(rt::k(K + 908), &V::Int(2))?);
    rt::gset(n::G_THOUGHT_UNNAMED, rt::b(B::frozenset, &[rt::k(K + 909).clone()], &[])?);
    rt::gset(n::G_SYMPTOM_IN_LINE, rt::pattern(rt::k(K + 910), &V::Int(0))?);
    rt::gset(n::G_ASKS_IF_NORMAL, rt::pattern(rt::k(K + 911), &V::Int(0))?);
    rt::gset(n::G_BUG_NAMED, rt::pattern(rt::k(K + 912), &V::Int(0))?);
    rt::gset(n::G_BODY_FEELING_WORDS, rt::k(K + 913).clone());
    rt::gset(n::G__body_is_a_feeling, rt::def(&SIG__body_is_a_feeling, vec![], self::_body_is_a_feeling));
    rt::gset(n::G__the_kind_of_worry, rt::def(&SIG__the_kind_of_worry, vec![], self::_the_kind_of_worry));
    rt::gset(n::G__line_as_read, rt::def(&SIG__line_as_read, vec![], self::_line_as_read));
    rt::gset(n::G__a_limit, rt::def(&SIG__a_limit, vec![], self::_a_limit));
    rt::gset(n::G__SAY, rt::k(K + 914).clone());
    rt::gset(n::G__THING, rt::k(K + 915 /* (?:it|that|this|them|every minute of it) */).clone());
    rt::gset(n::G__TAIL, rt::k(K + 916).clone());
    rt::gset(n::G__HOW_I_READ_IT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 917), &rt::g_checked(n::G__SAY, "_SAY")?)?, rt::k(K + 918 /* \\s*(?:love|like|enjoy|prefer)\\s+ */))?, &rt::g_checked(n::G__THING, "_THING")?)?, rt::k(K + 919))?, &rt::g_checked(n::G__THING, "_THING")?)?, rt::k(K + 920))?, rt::k(K + 921 /* |(?:(?:i|we)(?:'ve| have)?\\s+)?(?:no|zero)\\s+regrets */))?, rt::k(K + 922))?, rt::k(K + 923))?, rt::k(K + 924))?, rt::k(K + 925))?, rt::k(K + 926))?, rt::k(K + 927 /* |better now\\b */))?, rt::k(K + 928))?, rt::k(K + 929))?, rt::k(K + 930))?, rt::k(K + 931 /* |(?:it|that|this)\\s+(?:doesn'?t|does not|dont)\\s+bother\\s+me */))?, rt::k(K + 720 /* ) */))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, rt::k(K + 932 /* [.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G__A_LIFE, rt::pattern(rt::k(K + 933), &V::Int(2))?);
    rt::gset(n::G__A_LOOSE_VERDICT, rt::pattern(rt::k(K + 934), &V::Int(2))?);
    rt::gset(n::G__THEIR_OWN_LIFE, rt::pattern(rt::k(K + 935 /* \\b(?:i|we|i'm|im|i am|we're|we are|my|our|i've|ive|we've)\\b */), &V::Int(2))?);
    rt::gset(n::G__NOT_A_VERDICT_YET, rt::pattern(rt::k(K + 936), &V::Int(2))?);
    rt::gset(n::G__their_own_call, rt::def(&SIG__their_own_call, vec![], self::_their_own_call));
    rt::gset(n::G_AVOIDED_FEELING, rt::pattern(rt::k(K + 937 /* \\bwithout\\s+(?:feeling|being)\\b[^.!?,;:]* */), &V::Int(0))?);
    rt::gset(n::G__without_the_feeling_avoided, rt::def(&SIG__without_the_feeling_avoided, vec![], self::_without_the_feeling_avoided));
    rt::gset(n::G_FEELING_LEAD, rt::pattern(rt::k(K + 938), &V::Int(0))?);
    rt::gset(n::G_FEELING_SELF, rt::pattern(rt::k(K + 939 /* \\b(i'm|im|i am|i feel|i felt|feeling|feel)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_WORDS, rt::b(B::frozenset, &[rt::k(K + 940).clone()], &[])?);
    rt::gset(n::G_NOT_FILLERS, rt::b(B::frozenset, &[rt::k(K + 941).clone()], &[])?);
    rt::gset(n::G__negated, rt::def(&SIG__negated, vec![], self::_negated));
    rt::gset(n::G_CORRECTION_MARKERS, rt::b(B::frozenset, &[rt::k(K + 942).clone()], &[])?);
    rt::gset(n::G__denies_an_earlier_word, rt::def(&SIG__denies_an_earlier_word, vec![], self::_denies_an_earlier_word));
    rt::gset(n::G_NOT_HAPPY_ABOUT, rt::pattern(rt::k(K + 943), &V::Int(0))?);
    rt::gset(n::G_INTENSIFIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 944))?], &[])?);
    rt::gset(n::G_INTENSIFIER_PAIRS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 945), true)], &[])?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 946))?], &[])?);
    rt::gset(n::G_STATE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 947))?], &[])?);
    rt::gset(n::G_OWN_STATES, rt::bit_or(&rt::b(B::frozenset, &[rt::const_set(rt::k(K + 948), true)], &[])?, &rt::g_checked(n::G_STATE_NOUNS, "STATE_NOUNS")?)?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_COPULA, rt::pattern(rt::k(K + 949 /* \\b(?:is|are|was|were|am|feels?|seems?|looks?|gets?|got)\\b */), &V::Int(0))?);
    rt::gset(n::G_FUNCTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 950))?], &[])?);
    rt::gset(n::G_STILL_ON_THEM, rt::pattern(rt::k(K + 951), &V::Int(0))?);
    rt::gset(n::G_FOND_OF_ME, rt::pattern(rt::k(K + 952), &V::Int(0))?);
    rt::gset(n::G_NOT_FOND, rt::pattern(rt::k(K + 953), &V::Int(0))?);
    rt::gset(n::G_FOND_REPLIES, rt::k(K + 954).clone());
    rt::gset(n::G__fond_of_the_bot, rt::def(&SIG__fond_of_the_bot, vec![], self::_fond_of_the_bot));
    rt::gset(n::G_MISS_ME, rt::pattern(rt::k(K + 955), &V::Int(0))?);
    rt::gset(n::G_MISS_YOU_REPLIES, rt::k(K + 956).clone());
    rt::gset(n::G_KIND_TO_ME, rt::pattern(rt::k(K + 957), &V::Int(0))?);
    rt::gset(n::G_PRAISED_ANSWER, rt::pattern(rt::k(K + 958), &V::Int(0))?);
    rt::gset(n::G_BARE_PRAISE, rt::b(B::frozenset, &[rt::k(K + 959).clone()], &[])?);
    rt::gset(n::G_DOUBT_FRAME, rt::pattern(rt::k(K + 960), &V::Int(0))?);
    rt::gset(n::G_BEFORE_PRAISE, rt::pattern(rt::k(K + 961 /* ^(?:ok|okay|yeah|yep|yes|ah|oh|right|cool|so)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_THANKS_AFTER, rt::pattern(rt::k(K + 962 /* \\s*,?\\s*(?:thanks|thank you|cheers|ta|anyway)\\s*[.!]*$ */), &V::Int(0))?);
    rt::gset(n::G__praised_the_answer, rt::def(&SIG__praised_the_answer, vec![], self::_praised_the_answer));
    rt::gset(n::G_KIND_REPLIES, rt::k(K + 963).clone());
    rt::gset(n::G_ILL_SELF, rt::pattern(rt::k(K + 964), &V::Int(2))?);
    rt::gset(n::G_COLD_NAMED, rt::pattern(rt::k(K + 965), &V::Int(2))?);
    rt::gset(n::G_COMPLAINT_ONLY, rt::pattern(rt::k(K + 966), &V::Int(2))?);
    rt::gset(n::G_COLD_SORE, rt::pattern(rt::k(K + 967), &V::Int(2))?);
    rt::gset(n::G_COLD_SORE_FEELING, rt::pattern(rt::k(K + 968), &V::Int(2))?);
    rt::gset(n::G_COLD_SYMPTOM, rt::pattern(rt::k(K + 969), &V::Int(2))?);
    rt::gset(n::G_SAME_COLD, rt::pattern(rt::k(K + 970), &V::Int(2))?);
    rt::gset(n::G_NO_NOSE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 971 /* stuffy stuffed bunged blocked congested congestion */))?], &[])?);
    rt::gset(n::G__the_same_cold_again, rt::def(&SIG__the_same_cold_again, vec![], self::_the_same_cold_again));
    rt::gset(n::G_ABILITY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 972))?], &[])?);
    rt::gset(n::G_ROUGH_DAY, rt::pattern(rt::k(K + 973), &V::Int(0))?);
    rt::gset(n::G_WHAT_A_DAY, rt::pattern(rt::k(K + 974 /* \\bwhat a (day|week|morning)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_STRETCH, rt::k(K + 975).clone());
    rt::gset(n::G_A_STRETCH_THAT_DRAGS, rt::pattern(&rt::add(&rt::add(rt::k(K + 976), &rt::g_checked(n::G_A_STRETCH, "A_STRETCH")?)?, rt::k(K + 977))?, &V::Int(2))?);
    rt::gset(n::G__a_stretch_that_drags, rt::def(&SIG__a_stretch_that_drags, vec![], self::_a_stretch_that_drags));
    rt::gset(n::G_VENTED, rt::pattern(rt::k(K + 978), &V::Int(0))?);
    rt::gset(n::G_WORRY_FEELING, rt::pattern(rt::k(K + 979), &V::Int(0))?);
    rt::gset(n::G_WORRY_EVENT, rt::pattern(rt::k(K + 980), &V::Int(0))?);
    rt::gset(n::G_WORRY_PERSON, rt::pattern(rt::k(K + 981), &V::Int(0))?);
    rt::gset(n::G_WORRY_ABOUT_THING, rt::pattern(rt::k(K + 982 /* \\b(?:about|of)\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G_WORRY_WHEN, rt::pattern(rt::k(K + 983), &V::Int(0))?);
    rt::gset(n::G_CANT, rt::pattern(rt::k(K + 984), &V::Int(0))?);
    rt::gset(n::G_NOT_THE_SUBJECT, rt::k(K + 985).clone());
    rt::gset(n::G_INABILITY, rt::k(K + 986).clone());
    rt::gset(n::G_CANT_OPENING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 987), &rt::g_checked(n::G_INABILITY, "INABILITY")?)?, rt::k(K + 73 /* \\b */))?, &rt::g_checked(n::G_NOT_THE_SUBJECT, "NOT_THE_SUBJECT")?)?, rt::k(K + 720 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G_SPAN_TAIL, rt::k(K + 988).clone());
    rt::gset(n::G_ITS_BEEN, rt::pattern(rt::k(K + 989), &V::Int(0))?);
    rt::gset(n::G_LONG_SPAN, rt::pattern(rt::k(K + 990), &V::Int(2))?);
    rt::gset(n::G_STUCK, V::tuple(vec![rt::k(K + 991).clone(), rt::k(K + 992).clone(), V::tuple(vec![rt::k(K + 993 /* eating */).clone(), V::tuple(vec![rt::add(&rt::add(rt::k(K + 994), &rt::g_checked(n::G_SPAN_TAIL, "SPAN_TAIL")?)?, rt::k(K + 995 /* )\\b) */))?, rt::k(K + 996 /* \\b(?:face food|face a meal|face meals)\\b */).clone(), rt::k(K + 997 /* \\bsince i (?:ate|eaten|slept|sleep)\\b */).clone()])]), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::k(K + 1000).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone()]));
    rt::gset(n::G_STUCK_SAFETY, rt::pattern(rt::k(K + 1003), &V::Int(0))?);
    rt::gset(n::G_NEG, rt::k(K + 1004 /* (?:can'?t|cant|can not|cannot|couldn'?t|couldnt|could not) */).clone());
    rt::gset(n::G_STUCK_IDIOM, rt::pattern(&rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::g_checked(n::G_NEG, "NEG")?)?, rt::k(K + 1005))?, &V::Int(0))?);
    rt::gset(n::G_STUCK_OBJECT, rt::pattern(rt::k(K + 1006 /* \\bwork(?:s|ed|ing)?\\s+(?:the|this|that|my|a|an|it|out)\\b */), &V::Int(0))?);
    rt::gset(n::G_STUCK_SELF, rt::pattern(rt::k(K + 1007 /* \\b(?:do|doing|did|get|getting|got)\\b[^.?!]{0,20}\\bright\\b */), &V::Int(0))?);
    rt::gset(n::G_STUCK_DOES_SOMETHING, rt::pattern(rt::k(K + 1008), &V::Int(0))?);
    rt::gset(n::G_STUCK_A_DEGREE_OR_A_TIME, rt::pattern(rt::k(K + 1009), &V::Int(0))?);
    rt::gset(n::G_STUCK_AN_OBJECT, rt::pattern(rt::k(K + 1010 /* \\b(?:with|on|about|to|for)\\b */), &V::Int(0))?);
    rt::gset(n::G__doing_something_to_a_thing, rt::def(&SIG__doing_something_to_a_thing, vec![], self::_doing_something_to_a_thing));
    rt::gset(n::G_STUCK_REASON, rt::pattern(rt::k(K + 1011), &V::Int(0))?);
    rt::gset(n::G_STUCK_FIXABLE, rt::pattern(rt::k(K + 1012), &V::Int(0))?);
    rt::gset(n::G_STUCK_LOSS, rt::pattern(rt::k(K + 1013), &V::Int(0))?);
    rt::gset(n::G_said_loss, rt::def(&SIG_said_loss, vec![], self::said_loss));
    rt::gset(n::G_REPLIES, rt::import_from(crate::modules::chat_replies::ID, "REPLIES")?);
    rt::gset(n::G_OPINIONS, rt::k(K + 1014).clone());
    let w1155 = rt::g_checked(n::G_LINGERED_LINE, "LINGERED_LINE")?;
    rt::set_index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, rt::k(K + 575 /* ill_lasting */), w1155)?;
    rt::gset(n::G_CONTEXT_CHAT, rt::k(K + 1015).clone());
    rt::gset(n::G__BOT_DAY, rt::k(K + 1016 /* (?:day|weekend|week|evening|morning|night) */).clone());
    rt::gset(n::G__EVENING, rt::k(K + 1017).clone());
    rt::gset(n::G_PLANS_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1018), &rt::g_checked(n::G__EVENING, "_EVENING")?)?, rt::k(K + 1019 /* )(?![a-z])\\s*(?:(?:for |this |next |on )? */))?, &rt::g_checked(n::G__EVENING, "_EVENING")?)?, rt::k(K + 1020 /* )?\\s*[?!.,;]*$ */))?, &V::Int(0))?);
    rt::gset(n::G_PLANS_REPLIES, rt::k(K + 1021).clone());
    rt::gset(n::G_PLANS_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1022))?], &[])?);
    rt::gset(n::G__asks_about_plans, rt::def(&SIG__asks_about_plans, vec![], self::_asks_about_plans));
    rt::gset(n::G_BOT_ABOUT, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1023), &V::Int(0))?, rt::k(K + 1024).clone()]), V::tuple(vec![rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1025), &rt::g_checked(n::G__BOT_DAY, "_BOT_DAY")?)?, rt::k(K + 1026 /* (?: been| going| gone)?|and (?:your|ur)  */))?, &rt::g_checked(n::G__BOT_DAY, "_BOT_DAY")?)?, rt::k(K + 1027 /* (?: been| going| gone)?|(?:was|were|is|are|did) (?:your|ur)  */))?, &rt::g_checked(n::G__BOT_DAY, "_BOT_DAY")?)?, rt::k(K + 1028))?, &V::Int(0))?, rt::k(K + 1029).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1030), &V::Int(0))?, rt::k(K + 1031).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1032), &V::Int(0))?, rt::k(K + 1033).clone()])]));
    rt::gset(n::G_BOT_NOT_A_FEELING, rt::b(B::frozenset, &[rt::k(K + 1034).clone()], &[])?);
    rt::gset(n::G_BOT_FEELING_WORDS, rt::sub(&rt::bit_or(&rt::freeze({ let mut t1156 = rt::Set::default();
    for x1157 in rt::iter(&rt::g_checked(n::G_FEELINGS, "FEELINGS")?)? {
    let u1158 = rt::unpack(&x1157, 2)?;
    let v__name = u1158[0].clone();
    let v_words = u1158[1].clone();
    for x1159 in rt::iter(&v_words)? {
    let v_phrase = x1159;
    for x1160 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x1160;
    if !(rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y1156 = v_word.clone();
    rt::set_put(&mut t1156, y1156)?;
    }
    }
    }
t1156 }), &V::set({ let mut t1161 = rt::Set::default();
    for x1162 in rt::iter(&rt::g_checked(crate::understanding::lexicon::n::G_FEELINGS, "FEELINGS")?)? {
    let v_word = x1162;
    if !(rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y1161 = v_word.clone();
    rt::set_put(&mut t1161, y1161)?;
    }
t1161 }))?, &rt::g_checked(n::G_BOT_NOT_A_FEELING, "BOT_NOT_A_FEELING")?)?);
    rt::gset(n::G_BOT_FREQUENCY, rt::k(K + 1035).clone());
    rt::gset(n::G_BOT_HOW_MUCH_OR_WHEN, rt::k(K + 1036).clone());
    rt::gset(n::G_BOT_FEELING_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1037 /* \\b(?:(?:do|can|did|have) (?:you|u|ya)  */), &rt::g_checked(n::G_BOT_FREQUENCY, "BOT_FREQUENCY")?)?, rt::k(K + 1038 /* (?:get|feel|be|become|been) |(?:do|did) (?:you|u|ya)  */))?, &rt::g_checked(n::G_BOT_FREQUENCY, "BOT_FREQUENCY")?)?, rt::k(K + 1039))?, &rt::g_checked(n::G_BOT_FREQUENCY, "BOT_FREQUENCY")?)?, rt::k(K + 1040))?, &rt::method(rt::k(K + 598 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_BOT_FEELING_WORDS, "BOT_FEELING_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 1041 /* )\\b */))?, &rt::g_checked(n::G_BOT_HOW_MUCH_OR_WHEN, "BOT_HOW_MUCH_OR_WHEN")?)?, &V::Int(0))?);
    rt::gset(n::G_FEELING_NAMES, rt::b(B::frozenset, &[rt::k(K + 1042).clone()], &[])?);
    rt::gset(n::G_BOT_MOOD_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 1043 /* \\b(?:(?:are|were) (?:you|u|ya)  */), &rt::g_checked(n::G_BOT_FREQUENCY, "BOT_FREQUENCY")?)?, rt::k(K + 1044))?, &V::Int(0))?);
    rt::gset(n::G__a_feeling_named, rt::def(&SIG__a_feeling_named, vec![], self::_a_feeling_named));
    rt::gset(n::G_BOT_FEELING_REPLIES, rt::k(K + 1045).clone());
    rt::gset(n::G_BOT_FEELING_NAMED, rt::k(K + 1046).clone());
    rt::gset(n::G_BOT_FEELING_NAME_OF, rt::k(K + 1047).clone());
    rt::gset(n::G__a_feeling_about_me, rt::def(&SIG__a_feeling_about_me, vec![], self::_a_feeling_about_me));
    rt::gset(n::G_SELF_ABOUT, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1048), &V::Int(0))?, rt::k(K + 1049).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1050), &V::Int(0))?, rt::k(K + 1051).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1052), &V::Int(0))?, rt::k(K + 1053).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1054), &V::Int(0))?, rt::k(K + 1055).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1056), &V::Int(0))?, rt::k(K + 1057).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1058), &V::Int(0))?, rt::k(K + 1059).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1060), &V::Int(0))?, rt::k(K + 1061).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1062), &V::Int(0))?, rt::k(K + 1063).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1064), &V::Int(0))?, rt::k(K + 1065).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1066), &V::Int(0))?, rt::k(K + 1067).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1068), &V::Int(0))?, rt::k(K + 1069).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1070), &V::Int(0))?, rt::k(K + 1071).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1072), &V::Int(0))?, rt::k(K + 1073).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1074), &V::Int(0))?, rt::k(K + 1075).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1076 /* \\b(?:are your answers always right|are you always right)\\b */), &V::Int(0))?, rt::k(K + 1077).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1078), &V::Int(0))?, rt::k(K + 1079).clone()]), V::tuple(vec![rt::pattern(&rt::add(&rt::add(rt::k(K + 1080 /* \\b(?:did|have|do) (?:you|u|ya)  */), &rt::g_checked(n::G_BOT_FREQUENCY, "BOT_FREQUENCY")?)?, rt::k(K + 1081))?, &V::Int(0))?, rt::k(K + 1082).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1083), &V::Int(0))?, rt::k(K + 1084).clone()])]));
    rt::gset(n::G_SELF_AFTER, rt::const_set(rt::k(K + 1085), true));
    rt::gset(n::G_BOT_LIFE, rt::k(K + 1086).clone());
    rt::gset(n::G_BOT_LIFE_AREA, { let mut d1163 = rt::Dict::default();
rt::dict_put(&mut d1163, rt::k(K + 1087 /* people */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 1088))?], &[])?)?;
rt::dict_put(&mut d1163, rt::k(K + 1089 /* home */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 1090))?], &[])?)?;
rt::dict_put(&mut d1163, rt::k(K + 323 /* work */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 1091))?], &[])?)?;
rt::dict_put(&mut d1163, rt::k(K + 520 /* body */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 1092 /* body face hands feet hair birthday age born */))?], &[])?)?;
V::dict(d1163) });
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G__about_bot_life, rt::def(&SIG__about_bot_life, vec![], self::_about_bot_life));
    rt::gset(n::G__as_meant, rt::def(&SIG__as_meant, vec![], self::_as_meant));
    rt::gset(n::G_BOT_DOINGS, rt::k(K + 1093).clone());
    rt::gset(n::G_BOT_WHEREABOUTS, rt::k(K + 1094).clone());
    rt::gset(n::G_BOT_DOINGS_AHEAD, rt::k(K + 1095).clone());
    rt::gset(n::G_AHEAD_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 1096 /* tonight tomorrow later weekend weekends week weeks */))?], &[])?);
    rt::gset(n::G_BEHIND_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 1097 /* did done been was were had yesterday last */))?], &[])?);
    rt::gset(n::G_BOT_NEVER, rt::k(K + 1098).clone());
    rt::gset(n::G_BOT_DOINGS_BARE, rt::k(K + 1099).clone());
    rt::gset(n::G_BEEN_UP_TO_SPAN, rt::b(B::frozenset, &[rt::split(rt::k(K + 1100 /* week weeks month months year years */))?], &[])?);
    rt::gset(n::G__a_shape_no_list_knows, rt::def(&SIG__a_shape_no_list_knows, vec![], self::_a_shape_no_list_knows));
    rt::gset(n::G__doings_pool, rt::def(&SIG__doings_pool, vec![], self::_doings_pool));
    rt::gset(n::G__a_sign_off_with_a_time, rt::def(&SIG__a_sign_off_with_a_time, vec![], self::_a_sign_off_with_a_time));
    rt::gset(n::G__about_bot_doings, rt::def(&SIG__about_bot_doings, vec![], self::_about_bot_doings));
    rt::gset(n::G__about_bot, rt::def(&SIG__about_bot, vec![V::Undef, V::None, V::None], self::_about_bot));
    rt::gset(n::G_WHAT_ARE_YOU_CAN_DO, rt::pattern(rt::k(K + 1101 /* \\bwhat are you\\s+(?:good|best|bad|worst|into|wearing|like)\\b */), &V::Int(0))?);
    rt::gset(n::G__self_only, rt::def(&SIG__self_only, vec![], self::_self_only));
    rt::gset(n::G__opinion, rt::def(&SIG__opinion, vec![], self::_opinion));
    rt::gset(n::G__context_follow_up, rt::def(&SIG__context_follow_up, vec![], self::_context_follow_up));
    rt::gset(n::G_A_LABEL_ON_THE_PERSON, rt::pattern(rt::k(K + 1102), &V::Int(0))?);
    rt::gset(n::G_AE, rt::k(K + 1103).clone());
    rt::gset(n::G_BUSY_RE, rt::pattern(rt::k(K + 1104), &V::Int(0))?);
    rt::gset(n::G_BUSY_WORK, rt::const_set(rt::k(K + 1105), true));
    rt::gset(n::G_LOAD_THING, rt::k(K + 1106).clone());
    rt::gset(n::G_LOAD_WORD, rt::k(K + 1107).clone());
    rt::gset(n::G_LOAD_TOOK_ON, rt::k(K + 1108 /* (?:taken|took|taking|take|takes)\\s+on\\b */).clone());
    rt::gset(n::G_OVERLOAD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 73 /* \\b */), &rt::g_checked(n::G_LOAD_THING, "LOAD_THING")?)?, rt::k(K + 1109 /* \\s*(?:has|have|had|s|is|was|were)?\\s*(?:been|bin)?\\s*(?:(?! */))?, &rt::g_checked(n::G_LOAD_TOOK_ON, "LOAD_TOOK_ON")?)?, rt::k(K + 1110 /* )[^.!?]){0,16}\\b */))?, &rt::g_checked(n::G_LOAD_WORD, "LOAD_WORD")?)?, rt::k(K + 1111))?, &V::Int(0))?);
    rt::gset(n::G_LOAD_ASK, rt::pattern(rt::k(K + 1112), &V::Int(0))?);
    rt::gset(n::G_LOAD_TURNED, rt::pattern(rt::k(K + 1113 /* \\b(?:but|though|although|until|except)\\b */), &V::Int(0))?);
    rt::gset(n::G_LOAD_SOMEONE_ELSE, rt::pattern(rt::k(K + 1114), &V::Int(0))?);
    rt::gset(n::G_LOAD_FEELS, rt::pattern(rt::k(K + 1115), &V::Int(0))?);
    rt::gset(n::G_PLAN_RE, rt::pattern(rt::k(K + 1116), &V::Int(0))?);
    rt::gset(n::G_PLAN_STOP, rt::const_set(rt::k(K + 1117), true));
    rt::gset(n::G_PLAN_TROUBLE, rt::pattern(rt::k(K + 1118), &V::Int(0))?);
    rt::gset(n::G_PLAN_WORRY, rt::pattern(rt::k(K + 1119), &V::Int(0))?);
    rt::gset(n::G_SORRY_TALK, rt::pattern(rt::k(K + 1120), &V::Int(0))?);
    rt::gset(n::G_SAY_SOMETHING, rt::pattern(rt::k(K + 1121), &V::Int(0))?);
    rt::gset(n::G_ASK_WHETHER_TO_SPEAK, rt::pattern(rt::k(K + 1122), &V::Int(0))?);
    rt::gset(n::G_GO_AWAY, rt::pattern(rt::k(K + 1123), &V::Int(0))?);
    rt::gset(n::G_VAGUE_WORDS, rt::const_set(rt::k(K + 1124), true));
    rt::gset(n::G_SOFTEN, rt::k(K + 1125).clone());
    rt::gset(n::G_INTENT_RE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1126 /* \\b(?:i  */), &rt::g_checked(n::G_SOFTEN, "SOFTEN")?)?, rt::k(K + 1127 /* (?:want to|wanna|plan to|plan on|started)|(?:im|i am)  */))?, &rt::g_checked(n::G_SOFTEN, "SOFTEN")?)?, rt::k(K + 1128))?, &rt::g_checked(n::G_SOFTEN, "SOFTEN")?)?, rt::k(K + 1129 /* have decided to|(?:ive|i've)  */))?, &rt::g_checked(n::G_SOFTEN, "SOFTEN")?)?, rt::k(K + 1130))?, &V::Int(0))?);
    rt::gset(n::G_NEXT_REST, rt::pattern(rt::k(K + 1131), &V::Int(0))?);
    rt::gset(n::G_NEXT_ACT, rt::pattern(rt::k(K + 1132), &V::Int(0))?);
    rt::gset(n::G_NEXT_UP, rt::pattern(rt::k(K + 1133), &V::Int(0))?);
    rt::gset(n::G_MY_NIGHT, rt::pattern(rt::k(K + 1134), &V::Int(0))?);
    rt::gset(n::G_NOT_MY_NIGHT, rt::pattern(rt::k(K + 1135), &V::Int(0))?);
    rt::gset(n::G_NEED_FOR, rt::pattern(rt::k(K + 1136), &V::Int(0))?);
    rt::gset(n::G_NEED_RE, rt::pattern(rt::k(K + 1137), &V::Int(0))?);
    rt::gset(n::G_QUESTION_STARTERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1138))?], &[])?);
    rt::gset(n::G_DOUBT, rt::pattern(rt::k(K + 1139), &V::Int(0))?);
    rt::gset(n::G_INTENT_CONDITION, rt::pattern(rt::k(K + 1140 /* \\b(?:without|so that|instead of|as long as|rather than)\\b */), &V::Int(0))?);
    rt::gset(n::G_EVENT_RE, rt::pattern(rt::k(K + 1141), &V::Int(0))?);
    rt::gset(n::G_INTENT_STOP, rt::const_set(rt::k(K + 1142), true));
    rt::gset(n::G_WANTED, rt::pattern(rt::k(K + 1143), &V::Int(0))?);
    rt::gset(n::G_FEELING_WANT, rt::pattern(rt::k(K + 1144), &V::Int(0))?);
    rt::gset(n::G_FEELING_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1145))?], &[])?);
    rt::gset(n::G_LEAVE_SOMEONE, rt::pattern(rt::k(K + 1146), &V::Int(0))?);
    rt::gset(n::G_STOPS_TOGETHER, rt::pattern(rt::k(K + 1147), &V::Int(0))?);
    rt::gset(n::G_SAYS_NOTHING, rt::b(B::frozenset, &[rt::k(K + 1148).clone()], &[])?);
    rt::gset(n::G_EVENT_OUTING, rt::pattern(rt::k(K + 1149), &V::Int(0))?);
    rt::gset(n::G_EVENT_TIRED, rt::pattern(rt::k(K + 1150), &V::Int(0))?);
    rt::gset(n::G_EVENT_STATE, rt::pattern(rt::k(K + 1151), &V::Int(0))?);
    rt::gset(n::G__a_trip, rt::def(&SIG__a_trip, vec![], self::_a_trip));
    rt::gset(n::G__answers_it, rt::def(&SIG__answers_it, vec![], self::_answers_it));
    rt::gset(n::G__intent, rt::def(&SIG__intent, vec![], self::_intent));
    rt::gset(n::G__as_typed, rt::def(&SIG__as_typed, vec![], self::_as_typed));
    rt::gset(n::G__ON_THE_JOB, rt::pattern(rt::k(K + 1152 /* \\b(?:it|its|it's|that|that's|this|them|they|those|these)\\b */), &V::Int(2))?);
    rt::gset(n::G__THE_RUN_OF_IT, rt::pattern(rt::k(K + 1153), &V::Int(2))?);
    rt::gset(n::G__a_detail_on_the_job, rt::def(&SIG__a_detail_on_the_job, vec![], self::_a_detail_on_the_job));
    rt::gset(n::G_A_RATE_OF_MONEY, rt::pattern(rt::k(K + 1154), &V::Int(2))?);
    rt::gset(n::G_A_JUDGEMENT_ON_A_FIGURE, rt::pattern(rt::k(K + 1155), &V::Int(2))?);
    rt::gset(n::G__overloaded, rt::def(&SIG__overloaded, vec![], self::_overloaded));
    rt::gset(n::G_JUDGED, rt::pattern(rt::k(K + 1156), &V::Int(0))?);
    rt::gset(n::G__CONSIDERING, rt::pattern(rt::k(K + 1157), &V::Int(0))?);
    rt::gset(n::G__CONSIDERING_TO, rt::pattern(rt::k(K + 1158), &V::Int(0))?);
    rt::gset(n::G__judged, rt::def(&SIG__judged, vec![], self::_judged));
    rt::gset(n::G__STATEMENT, rt::pattern(rt::k(K + 1159), &V::Int(0))?);
    rt::gset(n::G__BARE_DOING, rt::pattern(rt::k(K + 1160), &V::Int(0))?);
    rt::gset(n::G__judged_thing, rt::def(&SIG__judged_thing, vec![], self::_judged_thing));
    rt::gset(n::G_AGAIN_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 1161 /* again not oh no and over yet it on this time really */))?], &[])?);
    rt::gset(n::G_NOT_AGAIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 1162 /* not no oh */))?], &[])?);
    rt::gset(n::G_HOW_TO_ASKED, rt::pattern(rt::k(K + 1163), &V::Int(2))?);
    rt::gset(n::G_THE_STEPS_AGAIN, rt::k(K + 1164).clone());
    rt::gset(n::G_LOOKING_FORWARD, rt::b(B::frozenset, &[rt::k(K + 1165).clone()], &[])?);
    rt::gset(n::G__the_steps_again, rt::def(&SIG__the_steps_again, vec![], self::_the_steps_again));
    rt::gset(n::G__a_care_turn, rt::def(&SIG__a_care_turn, vec![], self::_a_care_turn));
    rt::gset(n::G__short_talk, rt::def(&SIG__short_talk, vec![], self::_short_talk));
    rt::gset(n::G__a_forecast, rt::def(&SIG__a_forecast, vec![], self::_a_forecast));
    rt::gset(n::G_FEELING_POOLS, rt::k(K + 1166).clone());
    rt::gset(n::G_FEELING_SAID, rt::b(B::frozenset, &[V::list({ let mut l1164: Vec<V> = Vec::new();
    for x1165 in rt::iter(&rt::g_checked(n::G_FEELING_POOLS, "FEELING_POOLS")?)? {
    let v_name = x1165;
    for x1166 in rt::iter(&rt::index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, &v_name)?)? {
    let v_text = x1166;
    if !rt::isa(&v_text, &[B::str]) { continue; }
    l1164.push(v_text.clone());
    }
    }
l1164 })], &[])?);
    rt::gset(n::G__tokens, rt::def(&SIG__tokens, vec![], self::_tokens));
    rt::gset(n::G__name, rt::def(&SIG__name, vec![], self::_name));
    rt::gset(n::G__the_lost_thread_asked, rt::def(&SIG__the_lost_thread_asked, vec![], self::_the_lost_thread_asked));
    rt::gset(n::G__after_a_lost_thread, rt::def(&SIG__after_a_lost_thread, vec![], self::_after_a_lost_thread));
    rt::gset(n::G__the_weight_said, rt::def(&SIG__the_weight_said, vec![], self::_the_weight_said));
    rt::gset(n::G_AHEAD, rt::pattern(rt::k(K + 1167), &V::Int(2))?);
    rt::gset(n::G_NEEDS_AHEAD, rt::k(K + 1168).clone());
    rt::gset(n::G_NOT_PROUD, rt::pattern(rt::k(K + 1169 /* \\b(?:not|never|hardly|nothing|no)\\b[^.?!]{0,20}?\\bproud\\b */), &V::Int(2))?);
    rt::gset(n::G_PROUD_OF_MYSELF, rt::pattern(rt::k(K + 1170), &V::Int(2))?);
    rt::gset(n::G_PROUD_OF_ANOTHER, rt::pattern(rt::k(K + 1171), &V::Int(2))?);
    rt::gset(n::G_CHEER_IN_LOSS, rt::k(K + 1172).clone());
    rt::gset(n::G_CHEER_KINDS, rt::b(B::frozenset, &[rt::k(K + 1173).clone()], &[])?);
    rt::gset(n::G__NOTHING_MUCH_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1174))?], &[])?);
    rt::gset(n::G__NOTHING_MUCH_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 1175))?], &[])?);
    rt::gset(n::G__NOTHING_MUCH_DO, rt::b(B::frozenset, &[rt::split(rt::k(K + 1176))?], &[])?);
    rt::gset(n::G__NOTHING_MUCH_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1177))?], &[])?);
    rt::gset(n::G__NOTHING_MUCH_TAIL, rt::b(B::frozenset, &[rt::k(K + 1178).clone()], &[])?);
    rt::gset(n::G__nothing_much_span, rt::def(&SIG__nothing_much_span, vec![], self::_nothing_much_span));
    rt::gset(n::G__says_nothing_much, rt::def(&SIG__says_nothing_much, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_says_nothing_much));
    rt::gset(n::G__the_line_on_the_screen, rt::def(&SIG__the_line_on_the_screen, vec![], self::_the_line_on_the_screen));
    rt::gset(n::G__thanks_that_fit, rt::def(&SIG__thanks_that_fit, vec![], self::_thanks_that_fit));
    rt::gset(n::G_FIRST_LINE_POOL, rt::k(K + 1179).clone());
    rt::gset(n::G__reply, rt::def(&SIG__reply, vec![V::Undef, V::Undef, V::None, rt::k(K + 0 /*  */).clone()], self::_reply));
    rt::gset(n::G__the_part_of_day, rt::def(&SIG__the_part_of_day, vec![], self::_the_part_of_day));
    rt::gset(n::G__says_the_time_of_day, rt::def(&SIG__says_the_time_of_day, vec![], self::_says_the_time_of_day));
    rt::gset(n::G__mid_chat, rt::def(&SIG__mid_chat, vec![], self::_mid_chat));
    rt::gset(n::G__just_met, rt::def(&SIG__just_met, vec![], self::_just_met));
    rt::gset(n::G_PLAN_CLAUSE_OPENS, rt::b(B::frozenset, &[rt::k(K + 1180).clone()], &[])?);
    rt::gset(n::G_PLAN_THINGS_OPEN, rt::b(B::frozenset, &[rt::k(K + 1181).clone()], &[])?);
    rt::gset(n::G_PLAN_VERB_OPENS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1182))?], &[])?);
    rt::gset(n::G__ing, rt::def(&SIG__ing, vec![], self::_ing));
    rt::gset(n::G__plan_clause, rt::def(&SIG__plan_clause, vec![], self::_plan_clause));
    rt::gset(n::G__is_greeting, rt::def(&SIG__is_greeting, vec![], self::_is_greeting));
    rt::gset(n::G_THANKS_FOR, rt::pattern(rt::k(K + 1183), &V::Int(0))?);
    rt::gset(n::G_HOW_THEY_ARE_LINE, rt::pattern(rt::k(K + 1184), &V::Int(0))?);
    rt::gset(n::G_ANSWERS_HOW_ARE_YOU, rt::pattern(rt::k(K + 1185), &V::Int(0))?);
    rt::gset(n::G_NOT_GOOD, rt::pattern(rt::k(K + 1186), &V::Int(2))?);
    rt::gset(n::G_HEDGE_LEAD, rt::k(K + 1187).clone());
    rt::gset(n::G_HEDGE_TAIL, rt::k(K + 1188).clone());
    rt::gset(n::G_ASKED_HOW_ARE_YOU, rt::k(K + 1189).clone());
    rt::gset(n::G__a_hedge_answering_the_question, rt::def(&SIG__a_hedge_answering_the_question, vec![], self::_a_hedge_answering_the_question));
    rt::gset(n::G_HEDGED_OK_LINE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 1190 /* ^\\W* */), &rt::g_checked(n::G_HEDGE_LEAD, "HEDGE_LEAD")?)?, rt::k(K + 1191))?, &rt::g_checked(n::G_HEDGE_TAIL, "HEDGE_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_HEDGED_LOW_LINE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 1190 /* ^\\W* */), &rt::g_checked(n::G_HEDGE_LEAD, "HEDGE_LEAD")?)?, rt::k(K + 1192))?, &rt::g_checked(n::G_HEDGE_TAIL, "HEDGE_TAIL")?)?, &V::Int(2))?);
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_DENIAL_FILLER, rt::const_set(rt::k(K + 1193), true));
    rt::gset(n::G__denies_a_good_word, rt::def(&SIG__denies_a_good_word, vec![], self::_denies_a_good_word));
    rt::gset(n::G__is_thanks, rt::def(&SIG__is_thanks, vec![], self::_is_thanks));
    rt::gset(n::G_A_NOD_BEFORE, rt::b(B::frozenset, &[rt::sub(&rt::g_checked(n::G_ACK_WORDS, "ACK_WORDS")?, &rt::g_checked(n::G_NO_WORDS, "NO_WORDS")?)?], &[])?);
    rt::gset(n::G_A_FIRM_NO, rt::k(K + 1194).clone());
    rt::gset(n::G__without_the_at_all, rt::def(&SIG__without_the_at_all, vec![], self::_without_the_at_all));
    rt::gset(n::G__without_the_nod, rt::def(&SIG__without_the_nod, vec![], self::_without_the_nod));
    rt::gset(n::G_HOW_ARE_YOU, rt::pattern(rt::k(K + 1195), &V::Int(0))?);
    rt::gset(n::G_HOW_ARE_YOU_CONTENT, rt::k(K + 1196).clone());
    rt::gset(n::G__is_howareyou, rt::def(&SIG__is_howareyou, vec![], self::_is_howareyou));
    rt::gset(n::G_THE_MAKE, rt::b(B::frozenset, &[rt::k(K + 1197).clone()], &[])?);
    rt::gset(n::G__asks_about_the_make, rt::def(&SIG__asks_about_the_make, vec![], self::_asks_about_the_make));
    rt::gset(n::G__is_bye, rt::def(&SIG__is_bye, vec![], self::_is_bye));
    rt::gset(n::G_LEAVES_ONLY, rt::k(K + 1198).clone());
    rt::gset(n::G_LEAVING_WORDS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1199), true)], &[])?);
    rt::gset(n::G_DESCRIBES_THE_DAY, rt::pattern(rt::k(K + 1200), &V::Int(0))?);
    rt::gset(n::G__leaves, rt::def(&SIG__leaves, vec![], self::_leaves));
    rt::gset(n::G_NIGHT_SIGNOFF, rt::const_set(rt::k(K + 1201), true));
    rt::gset(n::G__bye_kind, rt::def(&SIG__bye_kind, vec![], self::_bye_kind));
    rt::gset(n::G__ending_bye, rt::def(&SIG__ending_bye, vec![], self::_ending_bye));
    rt::gset(n::G_EARLY_NIGHTS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1202), &V::Int(0))?, rt::k(K + 1203).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1204), &V::Int(0))?, rt::k(K + 1205).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1206), &V::Int(0))?, rt::k(K + 1207).clone()])]));
    rt::gset(n::G_OTHER_AWAKE, rt::pattern(rt::k(K + 1208), &V::Int(0))?);
    rt::gset(n::G_LOSS, rt::pattern(rt::k(K + 1209), &V::Int(0))?);
    rt::gset(n::G_OTHER_SLEPT, rt::pattern(rt::k(K + 1210), &V::Int(0))?);
    rt::gset(n::G_SPEAKER_LOST, rt::pattern(rt::k(K + 1211), &V::Int(0))?);
    rt::gset(n::G_SORE_NIGHTS, rt::k(K + 1212).clone());
    rt::gset(n::G_SYMPTOM, rt::pattern(rt::k(K + 1213), &V::Int(0))?);
    rt::gset(n::G_END_OF_ROPE, rt::pattern(rt::k(K + 1214), &V::Int(0))?);
    rt::gset(n::G_WORRY, rt::pattern(rt::k(K + 1215), &V::Int(0))?);
    rt::gset(n::G_FREQUENCY_ONLY, rt::pattern(rt::k(K + 1216), &V::Int(2))?);
    rt::gset(n::G_NIGHT_FREQUENCY, rt::k(K + 1217).clone());
    rt::gset(n::G_NIGHT_FREQUENCY_KEPT, rt::k(K + 1218).clone());
    rt::gset(n::G_BODY_FREQUENCY, rt::k(K + 1219).clone());
    rt::gset(n::G_BODY_FREQUENCY_KEPT, rt::k(K + 1220).clone());
    rt::gset(n::G__frequency_of_the_last_trouble, rt::def(&SIG__frequency_of_the_last_trouble, vec![V::Undef, V::None], self::_frequency_of_the_last_trouble));
    rt::gset(n::G__A_CHILD_OR_THEM, rt::pattern(rt::k(K + 1221), &V::Int(2))?);
    rt::gset(n::G__answers_has_the_frequency, rt::def(&SIG__answers_has_the_frequency, vec![], self::_answers_has_the_frequency));
    rt::gset(n::G__frequency_is_the_turn, rt::def(&SIG__frequency_is_the_turn, vec![V::Undef, V::None], self::_frequency_is_the_turn));
    rt::gset(n::G_after, rt::def(&SIG_after, vec![V::Undef, V::Undef, V::None], self::after));
    rt::gset(n::G__early_start, rt::def(&SIG__early_start, vec![V::Undef, V::None], self::_early_start));
    rt::gset(n::G__worry_kind, rt::def(&SIG__worry_kind, vec![], self::_worry_kind));
    rt::gset(n::G_SKILL, rt::pattern(rt::k(K + 1222), &V::Int(0))?);
    rt::gset(n::G__without_skills, rt::def(&SIG__without_skills, vec![], self::_without_skills));
    rt::gset(n::G_EMOTION_FEELING, rt::k(K + 1223).clone());
    rt::gset(n::G_PANIC_NOW, rt::pattern(rt::k(K + 1224), &V::Int(0))?);
    rt::gset(n::G_PANIC_SOMEONE_ELSE, rt::pattern(rt::k(K + 1225), &V::Int(0))?);
    rt::gset(n::G_SELF_CUE, rt::pattern(rt::k(K + 1226), &V::Int(0))?);
    rt::gset(n::G_LOST_THE_THREAD, rt::pattern(rt::k(K + 1227), &V::Int(0))?);
    rt::gset(n::G_THING_OF, rt::pattern(rt::k(K + 1228 /* \\bof\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G_BARE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1229))?], &[])?);
    rt::gset(n::G_A_THANK_YOU_AT_THE_END, rt::pattern(rt::k(K + 1230), &V::Int(2))?);
    rt::gset(n::G_PLAIN_GOOD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1231 /* good great fine grand brilliant lovely perfect cool sweet */))?], &[])?);
    rt::gset(n::G_PLAIN_GOOD_ASKED, rt::b(B::frozenset, &[rt::split(rt::k(K + 1232 /* ok okay alright well */))?], &[])?);
    rt::gset(n::G_PLAIN_GOOD_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 1233 /* feel feeling felt */))?], &[])?);
    rt::gset(n::G_PLAIN_GOOD_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1234))?], &[])?);
    rt::gset(n::G_PLAIN_GOOD_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 1235))?], &[])?);
    rt::gset(n::G__the_bot_just_asked_them, rt::def(&SIG__the_bot_just_asked_them, vec![], self::_the_bot_just_asked_them));
    rt::gset(n::G_GOOD_POOLS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1236), false)], &[])?);
    rt::gset(n::G__a_thank_you_taken_off, rt::def(&SIG__a_thank_you_taken_off, vec![V::Undef, V::None], self::_a_thank_you_taken_off));
    rt::gset(n::G__a_plain_good_answer, rt::def(&SIG__a_plain_good_answer, vec![V::Undef, V::None], self::_a_plain_good_answer));
    rt::gset(n::G_MEANT_LEADS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l1167: Vec<V> = Vec::new();
    for x1168 in rt::iter(&rt::add(&rt::g_checked(crate::memory::meant::n::G_REPEAT_LEADS, "REPEAT_LEADS")?, &rt::g_checked(crate::memory::meant::n::G_LEADS, "LEADS")?)?)? {
    let v_lead = x1168;
    l1167.push(rt::lower(&rt::strip(&rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 51 /* { */).clone(), V::Int(1)], &[])?, &V::Int(0))?)?)?);
    }
l1167 })], &[])?], &[])?);
    rt::gset(n::G__bare_feeling, rt::def(&SIG__bare_feeling, vec![], self::_bare_feeling));
    rt::gset(n::G_PERSON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1237))?], &[])?);
    rt::gset(n::G_CONTRACTIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1238))?], &[])?);
    rt::gset(n::G_CAUSES_THE_FEELING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1239))?], &[])?);
    rt::gset(n::G_HABIT_VERBS, rt::b(B::frozenset, &[rt::k(K + 1240).clone()], &[])?);
    rt::gset(n::G_RELIEF_SAID, rt::pattern(rt::k(K + 1241), &V::Int(2))?);
    rt::gset(n::G__says_relief, rt::def(&SIG__says_relief, vec![], self::_says_relief));
    rt::gset(n::G_CLAUSE_JOIN, rt::b(B::frozenset, &[rt::k(K + 1242).clone()], &[])?);
    rt::gset(n::G_CLAUSE_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 1243).clone()], &[])?);
    rt::gset(n::G__starts_a_clause, rt::def(&SIG__starts_a_clause, vec![], self::_starts_a_clause));
    rt::gset(n::G__in_its_clause, rt::def(&SIG__in_its_clause, vec![], self::_in_its_clause));
    rt::gset(n::G__owned_by_a_thing, rt::def(&SIG__owned_by_a_thing, vec![], self::_owned_by_a_thing));
    rt::gset(n::G_OWN_BEEN, rt::pattern(rt::k(K + 1244 /* \\b(?:i'?ve|ive|we'?ve|weve)\\s+(?:been|had)\\b */), &V::Int(0))?);
    rt::gset(n::G__own_state, rt::def(&SIG__own_state, vec![], self::_own_state));
    rt::gset(n::G__said_of_the_person, rt::def(&SIG__said_of_the_person, vec![], self::_said_of_the_person));
    rt::gset(n::G__carries_on, rt::def(&SIG__carries_on, vec![], self::_carries_on));
    rt::gset(n::G__owner, rt::def(&SIG__owner, vec![], self::_owner));
    rt::gset(n::G_HARD_ON_THE_PERSON, rt::b(B::frozenset, &[rt::k(K + 1245).clone()], &[])?);
    rt::gset(n::G_LIFE_THING_HARD, rt::pattern(rt::k(K + 1246), &V::Int(2))?);
    rt::gset(n::G__hard_about_their_thing, rt::def(&SIG__hard_about_their_thing, vec![], self::_hard_about_their_thing));
    rt::gset(n::G__OTHER_SUBJECT, rt::pattern(rt::k(K + 1247 /* \\b(?:he|she|they|him|her|them)\\b */), &V::Int(2))?);
    rt::gset(n::G_WEARS_OTHER_PEOPLE_OUT, rt::b(B::frozenset, &[rt::k(K + 1248).clone()], &[])?);
    rt::gset(n::G__a_person_who_wears_you_out, rt::def(&SIG__a_person_who_wears_you_out, vec![], self::_a_person_who_wears_you_out));
    rt::gset(n::G__says_how_the_person_is, rt::def(&SIG__says_how_the_person_is, vec![], self::_says_how_the_person_is));
    rt::gset(n::G_GUILT_WORDS, rt::k(K + 1249).clone());
    rt::gset(n::G_STATE_WHEN, rt::pattern(rt::k(K + 1250), &V::Int(2))?);
    rt::gset(n::G_WANT_TO_WEEP, rt::pattern(rt::k(K + 1251), &V::Int(0))?);
    rt::gset(n::G_WEEPING_WITH_JOY, rt::pattern(rt::k(K + 1252), &V::Int(2))?);
    rt::gset(n::G_WHY_THE_TEARS, rt::pattern(rt::k(K + 1253 /* \\b(?:why|how come|any idea why)\\b */), &V::Int(2))?);
    rt::gset(n::G_SOMEBODY_ELSE, rt::pattern(rt::k(K + 1254), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIR_TEARS, rt::pattern(rt::k(K + 1255), &V::Int(2))?);
    rt::gset(n::G_NOT_WANTING_IT, rt::pattern(rt::k(K + 1256), &V::Int(2))?);
    rt::gset(n::G_MOVED_BY, rt::pattern(rt::k(K + 1257), &V::Int(2))?);
    rt::gset(n::G_MOVED_BY_PART, rt::pattern(rt::k(K + 1258), &V::Int(2))?);
    rt::gset(n::G_MY_TEARS, rt::pattern(rt::k(K + 1259), &V::Int(2))?);
    rt::gset(n::G_CANT_STOP_IT, rt::pattern(rt::k(K + 1260 /* \\b(?:can'?t|cant|cannot|couldn'?t|couldnt)\\s+stop\\b */), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_IN_THEIR_OWN_TEARS, rt::pattern(rt::k(K + 1261 /* \\b(?:him|her|them|me|us|you|my|his|their|your)\\b */), &V::Int(2))?);
    rt::gset(n::G__WEEP_WORDS, rt::b(B::frozenset, &[rt::k(K + 1262).clone()], &[])?);
    rt::gset(n::G__my_own_tears, rt::def(&SIG__my_own_tears, vec![], self::_my_own_tears));
    rt::gset(n::G__a_low_word, rt::def(&SIG__a_low_word, vec![], self::_a_low_word));
    rt::gset(n::G__good_news, rt::def(&SIG__good_news, vec![], self::_good_news));
    rt::gset(n::G_KEEPS_HOW_THEY_ARE, rt::pattern(rt::k(K + 1263 /* \\b(?:i|we)\\s+(?:keep|keeps|kept)\\b */), &V::Int(0))?);
    rt::gset(n::G_KEEPS_HOW_I_AM, rt::pattern(rt::k(K + 1264 /* \\bi\\s+(?:keep|keeps|kept)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_NAMED_LOW, rt::pattern(rt::k(K + 1265), &V::Int(0))?);
    rt::gset(n::G__weeping, rt::def(&SIG__weeping, vec![], self::_weeping));
    rt::gset(n::G__tears_said_as_a_verb, rt::def(&SIG__tears_said_as_a_verb, vec![], self::_tears_said_as_a_verb));
    rt::gset(n::G_NOT_COPING, rt::pattern(rt::k(K + 1266), &V::Int(0))?);
    rt::gset(n::G_NOT_COPING_SHAPES, rt::pattern(rt::k(K + 1267), &V::Int(0))?);
    rt::gset(n::G_NOT_COPING_FEEL, rt::pattern(rt::k(K + 1268), &V::Int(0))?);
    rt::gset(n::G_NOT_COPING_ANYWHERE, rt::pattern(rt::k(K + 1269), &V::Int(0))?);
    rt::gset(n::G_GUILT_ABOUT, rt::pattern(rt::k(K + 1270 /* \\b(?:awful|bad|terrible|dreadful|guilty)\\s+about\\b */), &V::Int(0))?);
    rt::gset(n::G_GOING_MAD, rt::pattern(rt::k(K + 1271), &V::Int(0))?);
    rt::gset(n::G_MAD_ABOUT_THE_DAY, rt::pattern(rt::k(K + 1272), &V::Int(0))?);
    rt::gset(n::G_STRUGGLING_ABOUT_A_THING, rt::pattern(rt::k(K + 1273), &V::Int(0))?);
    rt::gset(n::G_HOW_I_GET_THROUGH, rt::pattern(rt::k(K + 1274), &V::Int(0))?);
    rt::gset(n::G__not_coping, rt::def(&SIG__not_coping, vec![], self::_not_coping));
    rt::gset(n::G_ASKS_WHY, rt::pattern(rt::k(K + 1275), &V::Int(0))?);
    rt::gset(n::G_A_NIGHT_NOT_SLEPT, rt::pattern(rt::k(K + 1276), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON_BEFORE, rt::pattern(rt::k(K + 1277 /* \\b(?:i|im|i'm|i am|i've|ive|me|myself)\\b[^.]{0,9}$ */), &V::Int(0))?);
    rt::gset(n::G_IDIOM_PLACE, rt::pattern(rt::k(K + 1278), &V::Int(0))?);
    rt::gset(n::G_FEAR_BEFORE, rt::pattern(rt::k(K + 1279), &V::Int(0))?);
    rt::gset(n::G__speaker_going_mad, rt::def(&SIG__speaker_going_mad, vec![], self::_speaker_going_mad));
    rt::gset(n::G__bad_day, rt::def(&SIG__bad_day, vec![], self::_bad_day));
    rt::gset(n::G_SCATTERED_MIND, rt::pattern(rt::k(K + 1280), &V::Int(0))?);
    rt::gset(n::G__scattered, rt::def(&SIG__scattered, vec![], self::_scattered));
    rt::gset(n::G_APART_WHO, rt::k(K + 1281).clone());
    rt::gset(n::G_APART_FROM_PEOPLE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1282), &rt::g_checked(n::G_APART_WHO, "APART_WHO")?)?, rt::k(K + 1283))?, &V::Int(2))?);
    rt::gset(n::G_APART_SOMEONE_ELSE, rt::pattern(rt::k(K + 1284), &V::Int(2))?);
    rt::gset(n::G_BARE_ACKS, rt::b(B::frozenset, &[rt::k(K + 1285).clone()], &[])?);
    rt::gset(n::G_BARE_CARRY_ON, rt::b(B::frozenset, &[rt::k(K + 1286).clone()], &[])?);
    rt::gset(n::G__a_bare_acknowledgement, rt::def(&SIG__a_bare_acknowledgement, vec![], self::_a_bare_acknowledgement));
    rt::gset(n::G_SORRY_KINDS, rt::b(B::frozenset, &[rt::k(K + 1287).clone()], &[])?);
    rt::gset(n::G_SORRY_NEWS_KINDS, rt::b(B::frozenset, &[rt::k(K + 1288).clone()], &[])?);
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_SORRY_LINES, rt::bit_or(&rt::freeze({ let mut t1169 = rt::Set::default();
    for x1170 in rt::iter(&rt::g_checked(n::G_SORRY_KINDS, "SORRY_KINDS")?)? {
    let v_kind = x1170;
    for x1171 in rt::iter(&rt::method(&rt::g_checked(n::G_REPLIES, "REPLIES")?, "get", &[v_kind.clone(), rt::k(K + 49).clone()], &[])?)? {
    let v_line = x1171;
    if !!rt::contains(&v_line, rt::k(K + 51 /* { */))? { continue; }
    let y1169 = v_line.clone();
    rt::set_put(&mut t1169, y1169)?;
    }
    }
t1169 }), &rt::freeze({ let mut t1172 = rt::Set::default();
    for x1173 in rt::iter(&rt::g_checked(n::G_SORRY_NEWS_KINDS, "SORRY_NEWS_KINDS")?)? {
    let v_kind = x1173;
    for x1174 in rt::iter(&rt::method(&rt::g_checked(n::G_NEWS_REPLIES, "NEWS_REPLIES")?, "get", &[v_kind.clone(), rt::k(K + 49).clone()], &[])?)? {
    let v_line = x1174;
    if !!rt::contains(&v_line, rt::k(K + 51 /* { */))? { continue; }
    let y1172 = v_line.clone();
    rt::set_put(&mut t1172, y1172)?;
    }
    }
t1172 }))?);
    rt::gset(n::G_SORRY_MET, rt::pattern(rt::k(K + 1289), &V::Int(2))?);
    rt::gset(n::G_HEAVY_MODULES, rt::b(B::frozenset, &[rt::k(K + 1290).clone()], &[])?);
    rt::gset(n::G__the_heavy_line, rt::def(&SIG__the_heavy_line, vec![], self::_the_heavy_line));
    rt::gset(n::G__apart_from_people, rt::def(&SIG__apart_from_people, vec![], self::_apart_from_people));
    rt::gset(n::G_LONELY_STEP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1291))?], &[])?);
    rt::gset(n::G__after_lonely, rt::def(&SIG__after_lonely, vec![], self::_after_lonely));
    rt::gset(n::G_NOTHING_HELPING, rt::pattern(rt::k(K + 1292), &V::Int(2))?);
    rt::gset(n::G__idk_kind, rt::def(&SIG__idk_kind, vec![], self::_idk_kind));
    rt::gset(n::G__offered_a_choice, rt::def(&SIG__offered_a_choice, vec![], self::_offered_a_choice));
    rt::gset(n::G__a_low_just_before, rt::def(&SIG__a_low_just_before, vec![], self::_a_low_just_before));
    rt::gset(n::G_NOTHING_CONTINUED, rt::pattern(rt::k(K + 1293), &V::Int(2))?);
    rt::gset(n::G__nothing_helped_just_before, rt::def(&SIG__nothing_helped_just_before, vec![], self::_nothing_helped_just_before));
    rt::gset(n::G__nothing_helps, rt::def(&SIG__nothing_helps, vec![], self::_nothing_helps));
    rt::gset(n::G__as_said, rt::def(&SIG__as_said, vec![], self::_as_said));
    rt::gset(n::G_MIGHT_BE, rt::pattern(rt::k(K + 1294), &V::Int(2))?);
    rt::gset(n::G__without_the_might, rt::def(&SIG__without_the_might, vec![], self::_without_the_might));
    rt::gset(n::G_A_VERDICT_ASKED, rt::pattern(rt::k(K + 1295), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ABOUT_A_FIGURE, rt::pattern(rt::k(K + 1296), &V::Int(0))?);
    rt::gset(n::G__feeling, rt::def(&SIG__feeling, vec![V::Undef, V::None, V::None, V::Bool(false)], self::_feeling));
    rt::gset(n::G_LEFT_BEHIND, rt::pattern(rt::k(K + 1297), &V::Int(0))?);
    rt::gset(n::G_GOING_ON, rt::pattern(rt::k(K + 1298), &V::Int(0))?);
    rt::gset(n::G_GOING_ON_LONG, rt::pattern(rt::k(K + 1299), &V::Int(0))?);
    rt::gset(n::G_AT_MYSELF, rt::pattern(rt::k(K + 1300), &V::Int(2))?);
    rt::gset(n::G_KICK_MYSELF, rt::pattern(rt::k(K + 1301), &V::Int(2))?);
    rt::gset(n::G_AT_MYSELF_REPLIES, rt::index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, rt::k(K + 1302 /* at_myself */))?);
    rt::gset(n::G_A_FACULTY_GETTING_WORSE, rt::pattern(rt::k(K + 1303), &V::Int(0))?);
    rt::gset(n::G_OWN_MEMORY_OFF, rt::pattern(rt::k(K + 1304), &V::Int(0))?);
    rt::gset(n::G_MOOD_KINDS, rt::b(B::frozenset, &[rt::k(K + 1305).clone()], &[])?);
    rt::gset(n::G_HEAVY_FEELINGS, rt::b(B::frozenset, &[rt::k(K + 1306).clone()], &[])?);
    rt::gset(n::G_NEWS_MET, rt::pattern(rt::k(K + 1307), &V::Int(2))?);
    rt::gset(n::G_NEWS_MODULES, rt::b(B::frozenset, &[rt::k(K + 560).clone()], &[])?);
    rt::gset(n::G_NOT_A_NOD, rt::pattern(rt::k(K + 1308), &V::Int(2))?);
    rt::gset(n::G_ASKED_HOW_IT_WENT, rt::pattern(rt::k(K + 1309), &V::Int(2))?);
    rt::gset(n::G__asked_how_it_went, rt::def(&SIG__asked_how_it_went, vec![], self::_asked_how_it_went));
    rt::gset(n::G_A_JUDGEMENT_ASKED, rt::pattern(rt::k(K + 1310), &V::Int(2))?);
    rt::gset(n::G_JUDGEMENT_POOLS, V::tuple(vec![V::tuple(vec![rt::k(K + 1311 /* enough_no_subject */).clone(), rt::b(B::frozenset, &[rt::k(K + 1312).clone()], &[])?]), V::tuple(vec![rt::k(K + 278 /* too_much_no_subject */).clone(), rt::b(B::frozenset, &[rt::k(K + 1313).clone()], &[])?]), V::tuple(vec![rt::k(K + 1314 /* help_no_subject */).clone(), rt::b(B::frozenset, &[rt::k(K + 1315).clone()], &[])?]), V::tuple(vec![rt::k(K + 1316 /* work_no_subject */).clone(), rt::b(B::frozenset, &[rt::k(K + 1317).clone()], &[])?])]));
    rt::gset(n::G_A_SUBJECT_ALREADY_ASKED, rt::b(B::frozenset, &[rt::k(K + 1318).clone()], &[])?);
    rt::gset(n::G__a_judgement_asked, rt::def(&SIG__a_judgement_asked, vec![], self::_a_judgement_asked));
    rt::gset(n::G__is_a_nod, rt::def(&SIG__is_a_nod, vec![], self::_is_a_nod));
    rt::gset(n::G__the_nod, rt::def(&SIG__the_nod, vec![], self::_the_nod));
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 1319), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON, rt::pattern(rt::k(K + 1320 /* \\b(?:i|im|ive|id|i'm|i've|i'd|feel|feeling|felt)\\b */), &V::Int(0))?);
    rt::gset(n::G_AN_AGE_SAID, rt::pattern(rt::k(K + 1321), &V::Int(2))?);
    rt::gset(n::G_WORK_IN_THE_THREAD, rt::pattern(rt::k(K + 1322), &V::Int(2))?);
    rt::gset(n::G_AGE_IN_A_WORK_THREAD, rt::k(K + 1323).clone());
    rt::gset(n::G_A_DOUBT_ABOUT_WORK, rt::pattern(rt::k(K + 1324), &V::Int(2))?);
    rt::gset(n::G_A_TOO_OLD, rt::pattern(rt::k(K + 1325), &V::Int(2))?);
    rt::gset(n::G_TAKEN_ON_REPLIES, rt::k(K + 1326).clone());
    rt::gset(n::G_TOO_OLD_REPLIES, rt::k(K + 1327).clone());
    rt::gset(n::G__a_doubt_about_being_taken_on, rt::def(&SIG__a_doubt_about_being_taken_on, vec![], self::_a_doubt_about_being_taken_on));
    rt::gset(n::G__in_a_work_thread, rt::def(&SIG__in_a_work_thread, vec![], self::_in_a_work_thread));
    rt::gset(n::G__the_age_in_a_work_thread, rt::def(&SIG__the_age_in_a_work_thread, vec![], self::_the_age_in_a_work_thread));
    rt::gset(n::G__going_on, rt::def(&SIG__going_on, vec![], self::_going_on));
    rt::gset(n::G_FEEL_LIKE, rt::pattern(rt::k(K + 1328), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_WANT, rt::pattern(rt::k(K + 1329), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_NOT_HEARD, rt::pattern(rt::k(K + 1330), &V::Int(0))?);
    rt::gset(n::G_OTHER_FEELS_LIKE, rt::pattern(rt::k(K + 1331), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_NOT_ENOUGH, rt::pattern(rt::k(K + 1332), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_WORTH, rt::pattern(rt::k(K + 1333), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_ROLE, rt::pattern(rt::k(K + 1334), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_COPE, rt::pattern(rt::k(K + 1335), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_AT_HOME, rt::pattern(rt::k(K + 1336), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_LOAD, rt::pattern(rt::k(K + 1337), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_HOME_LOAD, rt::pattern(rt::k(K + 1338), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_GOOD, rt::pattern(rt::k(K + 1339), &V::Int(0))?);
    rt::gset(n::G_ARRIVAL_WORDS, rt::pattern(rt::k(K + 1340), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_MAIN_ANSWERS, rt::pattern(rt::k(K + 1341), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_OVERLOAD, rt::pattern(rt::k(K + 1342), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_ADRIFT, rt::pattern(rt::k(K + 1343), &V::Int(0))?);
    rt::gset(n::G_LIFE_ADRIFT, rt::pattern(rt::k(K + 1344), &V::Int(0))?);
    rt::gset(n::G_IDEATION, rt::pattern(rt::k(K + 1345), &V::Int(0))?);
    rt::gset(n::G_EVENT_DONE, rt::pattern(rt::k(K + 1346), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_EVERYTHING, rt::pattern(rt::k(K + 1347), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_PHYSICAL, rt::pattern(rt::k(K + 1348), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_ILLNESS, rt::pattern(rt::k(K + 1349), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_LEFT, rt::pattern(rt::k(K + 1350), &V::Int(0))?);
    rt::gset(n::G_FEEL_LIKE_JUDGEMENT, rt::pattern(rt::k(K + 1351), &V::Int(0))?);
    rt::gset(n::G__a_journey_not_progress, rt::def(&SIG__a_journey_not_progress, vec![], self::_a_journey_not_progress));
    rt::gset(n::G_GOOD_TAIL_LEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1352))?], &[])?);
    rt::gset(n::G__STATE_OF_THEIRS, rt::pattern(rt::k(K + 1353), &V::Int(0))?);
    rt::gset(n::G__said_about_themselves, rt::def(&SIG__said_about_themselves, vec![], self::_said_about_themselves));
    rt::gset(n::G__feel_like, rt::def(&SIG__feel_like, vec![], self::_feel_like));
    rt::gset(n::G_AGAINST_ME, rt::pattern(rt::k(K + 1354), &V::Int(0))?);
    rt::gset(n::G_AGAINST_ME_SELF, rt::pattern(rt::k(K + 1355), &V::Int(0))?);
    rt::gset(n::G_AGAINST_ME_ITS_SCOPE, rt::pattern(rt::k(K + 1356), &V::Int(0))?);
    rt::gset(n::G_AGAINST_ME_THE_WEEK, rt::b(B::frozenset, &[rt::split(rt::k(K + 1357))?], &[])?);
    rt::gset(n::G_JUST_A_CONTINUATION, rt::pattern(rt::k(K + 1358), &V::Int(0))?);
    rt::gset(n::G__a_feeling_riding_on_the_thread, rt::def(&SIG__a_feeling_riding_on_the_thread, vec![], self::_a_feeling_riding_on_the_thread));
    rt::gset(n::G__against_me, rt::def(&SIG__against_me, vec![], self::_against_me));
    rt::gset(n::G_LOW_MOOD, rt::pattern(rt::k(K + 1359), &V::Int(0))?);
    rt::gset(n::G_MOOD_NIGHTS, rt::k(K + 1360).clone());
    rt::gset(n::G_WORRY_SOMEONE, rt::pattern(rt::k(K + 1361), &V::Int(0))?);
    rt::gset(n::G_CARE, rt::pattern(rt::k(K + 1362), &V::Int(0))?);
    rt::gset(n::G_NIGHT_SAID, rt::pattern(rt::k(K + 1363), &V::Int(0))?);
    rt::gset(n::G_WORRY_SOMEONE_NIGHT, rt::k(K + 1364).clone());
    rt::gset(n::G_WORRY_PRONOUN, rt::k(K + 1365).clone());
    rt::gset(n::G_WORRY_SOMEONE_DAY, rt::k(K + 1366).clone());
    rt::gset(n::G__worry_someone, rt::def(&SIG__worry_someone, vec![V::Undef, V::None], self::_worry_someone));
    rt::gset(n::G__loss_recent, rt::def(&SIG__loss_recent, vec![], self::_loss_recent));
    rt::gset(n::G__low_mood_recent, rt::def(&SIG__low_mood_recent, vec![], self::_low_mood_recent));
    rt::gset(n::G_MAYBE_SOMEONE, rt::pattern(rt::k(K + 1367), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_TROUBLE_ANY, rt::pattern(rt::k(K + 1368), &V::Int(0))?);
    rt::gset(n::G_SERIOUS_DIAGNOSIS, rt::pattern(rt::k(K + 1369), &V::Int(0))?);
    rt::gset(n::G_THING_BEFORE_CANNOT, rt::pattern(rt::k(K + 1370), &V::Int(0))?);
    rt::gset(n::G__a_thing_cannot, rt::def(&SIG__a_thing_cannot, vec![], self::_a_thing_cannot));
    rt::gset(n::G_SOMEONE_REPLY, rt::k(K + 1371).clone());
    rt::gset(n::G_SOMEONE_IS_IT_NORMAL, rt::pattern(rt::k(K + 1372), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_AGES_IT, rt::pattern(rt::k(K + 1373), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_MORE, rt::pattern(rt::k(K + 1374), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_NEXT_STEP, rt::pattern(rt::k(K + 1375), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_NORMAL_ANY, rt::k(K + 1376).clone());
    rt::gset(n::G_SOMEONE_BRING_SOMEONE, rt::pattern(rt::k(K + 1377), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_NORMAL, rt::k(K + 1378).clone());
    rt::gset(n::G_SOMEONE_AGAIN, rt::k(K + 1379).clone());
    rt::gset(n::G_SOMEONE_NEXT, rt::k(K + 1380).clone());
    rt::gset(n::G_YOUNG, rt::pattern(rt::k(K + 1381), &V::Int(0))?);
    rt::gset(n::G_FEAR, rt::pattern(rt::k(K + 1382), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_ASK, rt::k(K + 1383).clone());
    rt::gset(n::G__checks_the_fact, rt::def(&SIG__checks_the_fact, vec![], self::_checks_the_fact));
    rt::gset(n::G__a_follow_up_about_their_person, rt::def(&SIG__a_follow_up_about_their_person, vec![], self::_a_follow_up_about_their_person));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_ROW_SIZE, rt::k(K + 1384).clone());
    rt::gset(n::G_A_ROW, rt::pattern(&rt::add(&rt::add(rt::k(K + 1385), &rt::g_checked(n::G_ROW_SIZE, "ROW_SIZE")?)?, rt::k(K + 1386))?, &V::Int(0))?);
    rt::gset(n::G_A_ROW_CLOSE, rt::pattern(rt::k(K + 1387), &V::Int(0))?);
    rt::gset(n::G_ROW_HER, rt::pattern(rt::k(K + 1388), &V::Int(0))?);
    rt::gset(n::G_ROW_HIM, rt::pattern(rt::k(K + 1389), &V::Int(0))?);
    rt::gset(n::G_ROW_ASK, rt::pattern(rt::k(K + 1390), &V::Int(0))?);
    rt::gset(n::G_FALLING_OUT, rt::pattern(rt::k(K + 1391), &V::Int(0))?);
    rt::gset(n::G_ROW_REPLY, rt::k(K + 1392).clone());
    rt::gset(n::G__close_nouns, rt::def(&SIG__close_nouns, vec![], self::_close_nouns));
    rt::gset(n::G__names_the_person, rt::def(&SIG__names_the_person, vec![V::Undef, V::None], self::_names_the_person));
    rt::gset(n::G_A_ROW_NOT_CLOSE, rt::pattern(rt::k(K + 1393), &V::Int(0))?);
    rt::gset(n::G__a_row_person, rt::def(&SIG__a_row_person, vec![], self::_a_row_person));
    rt::gset(n::G__keep_the_row, rt::def(&SIG__keep_the_row, vec![], self::_keep_the_row));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_ROW_EVENT_ID, rt::pattern(rt::k(K + 1394), &V::Int(2))?);
    rt::gset(n::G_ROW_FELL_OUT, rt::k(K + 1395 /* fell-out */).clone());
    rt::gset(n::G_WANTS_AN_APOLOGY, rt::pattern(rt::k(K + 1396 /* \\b(?:sorry|apolog\\w*)\\b */), &V::Int(0))?);
    rt::gset(n::G_ASKS_FOR_WORDS, rt::pattern(rt::k(K + 1397), &V::Int(0))?);
    rt::gset(n::G__the_base_has_an_answer, rt::def(&SIG__the_base_has_an_answer, vec![], self::_the_base_has_an_answer));
    rt::gset(n::G_ROW_ABOUT, rt::pattern(rt::k(K + 1398), &V::Int(0))?);
    rt::gset(n::G_ROW_ABOUT_A_PERSON, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1399), true)], &[])?);
    rt::gset(n::G__the_row_names_its_subject, rt::def(&SIG__the_row_names_its_subject, vec![], self::_the_row_names_its_subject));
    rt::gset(n::G__the_base_answers_the_row, rt::def(&SIG__the_base_answers_the_row, vec![], self::_the_base_answers_the_row));
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G__ASKS_AFTER, rt::pattern(rt::k(K + 1400), &V::Int(0))?);
    rt::gset(n::G__a_row, rt::def(&SIG__a_row, vec![V::Undef, V::None], self::_a_row));
    rt::gset(n::G_ROW_CONTACT, rt::pattern(rt::k(K + 1401), &V::Int(0))?);
    rt::gset(n::G_ROW_CONTACT_ASK, rt::pattern(rt::k(K + 1402), &V::Int(0))?);
    rt::gset(n::G_ROW_NEXT, rt::k(K + 1403).clone());
    rt::gset(n::G_ROW_SPACE, rt::pattern(rt::k(K + 1404), &V::Int(0))?);
    rt::gset(n::G_ROW_SAID_SPACE, rt::pattern(rt::k(K + 1405), &V::Int(0))?);
    rt::gset(n::G_ROW_HOW, rt::pattern(rt::k(K + 1406), &V::Int(0))?);
    rt::gset(n::G_ROW_HOW_REPLY, rt::k(K + 1407).clone());
    rt::gset(n::G_ROW_SPACE_REPLY, rt::k(K + 1408).clone());
    rt::gset(n::G_A_QUIET_AT_ME, rt::pattern(rt::k(K + 1409), &V::Int(0))?);
    rt::gset(n::G_A_A_CHILD, rt::pattern(rt::k(K + 1410), &V::Int(0))?);
    rt::gset(n::G_A_TEN_OR_OVER, rt::pattern(rt::k(K + 1411), &V::Int(0))?);
    rt::gset(n::G_A_WHAT_HAPPENED, rt::pattern(rt::k(K + 1412), &V::Int(0))?);
    rt::gset(n::G_A_BARE_MOVE_ASK, rt::pattern(rt::k(K + 1413), &V::Int(2))?);
    rt::gset(n::G__a_teen_has_gone_quiet, rt::def(&SIG__a_teen_has_gone_quiet, vec![], self::_a_teen_has_gone_quiet));
    rt::gset(n::G__a_quarrel_since, rt::def(&SIG__a_quarrel_since, vec![], self::_a_quarrel_since));
    rt::gset(n::G__the_ask_in_the_line, rt::def(&SIG__the_ask_in_the_line, vec![], self::_the_ask_in_the_line));
    rt::gset(n::G__a_row_next, rt::def(&SIG__a_row_next, vec![], self::_a_row_next));
    rt::gset(n::G_ROW_ENDING, rt::pattern(rt::k(K + 1414), &V::Int(0))?);
    rt::gset(n::G_ROW_ENDING_REPLY, rt::k(K + 1415).clone());
    rt::gset(n::G_ROW_HUNG_UP, rt::pattern(rt::k(K + 1416), &V::Int(0))?);
    rt::gset(n::G_ROW_ENDING_REPLY_HUNG_UP, rt::k(K + 1417).clone());
    rt::gset(n::G__a_row_ending, rt::def(&SIG__a_row_ending, vec![], self::_a_row_ending));
    rt::gset(n::G__row_pronoun, rt::def(&SIG__row_pronoun, vec![], self::_row_pronoun));
    rt::gset(n::G__their_of, rt::def(&SIG__their_of, vec![], self::_their_of));
    rt::gset(n::G__they_of, rt::def(&SIG__they_of, vec![], self::_they_of));
    rt::gset(n::G__row_subject, rt::def(&SIG__row_subject, vec![], self::_row_subject));
    rt::gset(n::G__the_deed_before, rt::def(&SIG__the_deed_before, vec![], self::_the_deed_before));
    rt::gset(n::G__after_a_repair, rt::def(&SIG__after_a_repair, vec![], self::_after_a_repair));
    rt::gset(n::G__a_repair_is_open, rt::def(&SIG__a_repair_is_open, vec![], self::_a_repair_is_open));
    rt::gset(n::G__about_someone, rt::def(&SIG__about_someone, vec![], self::_about_someone));
    rt::gset(n::G_FIRST_PERSON, rt::pattern(rt::k(K + 1418 /* \\b(?:i|im|i'm|me|my|mine|us|our|we)\\b */), &V::Int(0))?);
    rt::gset(n::G_LIMIT, rt::pattern(rt::k(K + 1419), &V::Int(0))?);
    rt::gset(n::G_PLAN_ASK, rt::pattern(rt::k(K + 1420), &V::Int(0))?);
    rt::gset(n::G__after_a_plan, rt::def(&SIG__after_a_plan, vec![], self::_after_a_plan));
    rt::gset(n::G__grieving, rt::def(&SIG__grieving, vec![], self::_grieving));
    rt::gset(n::G__better_answer_exists, rt::def(&SIG__better_answer_exists, vec![], self::_better_answer_exists));
    rt::gset(n::G__still_about_me, rt::def(&SIG__still_about_me, vec![], self::_still_about_me));
    rt::gset(n::G__about_the_person, rt::def(&SIG__about_the_person, vec![], self::_about_the_person));
    rt::gset(n::G__my_night, rt::def(&SIG__my_night, vec![], self::_my_night));
    rt::gset(n::G__stuck, rt::def(&SIG__stuck, vec![V::Undef, V::None], self::_stuck));
    rt::gset(n::G_OTHER_PERSON, rt::pattern(rt::k(K + 1421), &V::Int(0))?);
    rt::gset(n::G_OTHER_PRONOUN, rt::pattern(rt::k(K + 1422 /* ^(?:he|she|they)(?:'s|s|'re|re)?\\b */), &V::Int(0))?);
    rt::gset(n::G_CRY_WOLF, rt::pattern(rt::k(K + 1423 /* \\bcries?\\s+wolf\\b|\\bcrying\\s+wolf\\b */), &V::Int(2))?);
    rt::gset(n::G_OTHER_FEELING_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1424))?], &[])?);
    rt::gset(n::G_PLURAL_WORDS, rt::const_set(rt::k(K + 1425), true));
    rt::gset(n::G_SHE_WORDS, rt::const_set(rt::k(K + 1426), true));
    rt::gset(n::G_HE_WORDS, rt::const_set(rt::k(K + 1427), true));
    rt::gset(n::G_OTHER_STOP, rt::pattern(rt::k(K + 1428), &V::Int(0))?);
    rt::gset(n::G_OTHER_QUESTION, rt::pattern(rt::k(K + 1429), &V::Int(0))?);
    rt::gset(n::G__A_HELP_ASK_AT_END, rt::pattern(rt::k(K + 1430), &V::Int(0))?);
    rt::gset(n::G_OTHER_ADVERB, rt::pattern(rt::k(K + 1431), &V::Int(0))?);
    rt::gset(n::G_OTHER_VERB, rt::pattern(rt::k(K + 1432), &V::Int(0))?);
    rt::gset(n::G_A_KIND_OF_THING, rt::pattern(rt::k(K + 1433 /* \\b(?:a|an|the)\\s+(?:[a-z][a-z'-]*\\s+){0,3}$ */), &V::Int(2))?);
    rt::gset(n::G_HOW_MUCH_OF_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 1434))?], &[])?);
    rt::gset(n::G__names_a_kind_of_thing, rt::def(&SIG__names_a_kind_of_thing, vec![], self::_names_a_kind_of_thing));
    rt::gset(n::G_OTHER_NEG, rt::pattern(rt::k(K + 1435), &V::Int(0))?);
    rt::gset(n::G_GENERIC_OTHER_REPLIES, rt::k(K + 1436).clone());
    rt::gset(n::G_OTHER_REPLIES, rt::k(K + 1437).clone());
    rt::gset(n::G_ABOUT_REPLIES, rt::k(K + 1438).clone());
    rt::gset(n::G_FEDUP_LEAD, rt::k(K + 1439).clone());
    rt::gset(n::G_FEDUP_REPLIES, rt::k(K + 1440).clone());
    rt::gset(n::G_FEDUP_GERUND_SAFE, rt::k(K + 1441).clone());
    rt::gset(n::G_FED_UP_WHOLE_OF_IT, rt::pattern(rt::k(K + 1442), &V::Int(0))?);
    rt::gset(n::G__recent_plural, rt::def(&SIG__recent_plural, vec![], self::_recent_plural));
    rt::gset(n::G__pronouns, rt::def(&SIG__pronouns, vec![], self::_pronouns));
    rt::gset(n::G_OTHER_BAD_NIGHT, rt::pattern(rt::k(K + 1443), &V::Int(0))?);
    rt::gset(n::G__other_feeling, rt::def(&SIG__other_feeling, vec![V::Undef, V::None], self::_other_feeling));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_JOINED_PERSON, rt::pattern(rt::k(K + 1444), &V::Int(0))?);
    rt::gset(n::G_THING_THAT_STAYS, rt::pattern(rt::k(K + 1445 /* ^(?:my|his|her|their|our|the|this|that|these|those)\\b */), &V::Int(0))?);
    rt::gset(n::G__thing_that_stays, rt::def(&SIG__thing_that_stays, vec![], self::_thing_that_stays));
    rt::gset(n::G_FED_UP_THING, rt::pattern(rt::k(K + 1446), &V::Int(0))?);
    rt::gset(n::G_FED_UP_STOPS, rt::pattern(rt::k(K + 1447), &V::Int(0))?);
    rt::gset(n::G_FED_UP_BARE, rt::pattern(rt::k(K + 1448 /* ^(?:being\\s+)?[a-z][a-z'-]*(?:\\s+[a-z][a-z'-]*){0,2}$ */), &V::Int(0))?);
    rt::gset(n::G_FED_UP_THIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 1449))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1450))?], &[])?);
    rt::gset(n::G_NOT_A_THING_FIRST, rt::b(B::frozenset, &[rt::split(rt::k(K + 1451))?], &[])?);
    rt::gset(n::G_FEELING_WORD, rt::bit_or(&rt::freeze({ let mut t1175 = rt::Set::default();
    for x1176 in rt::iter(&rt::method(&rt::g_checked(n::G_EMOTION_WORDS, "EMOTION_WORDS")?, "values", &[], &[])?)? {
    let v_words = x1176;
    for x1177 in rt::iter(&v_words)? {
    let v_word = x1177;
    let y1175 = v_word.clone();
    rt::set_put(&mut t1175, y1175)?;
    }
    }
t1175 }), &rt::b(B::frozenset, &[rt::split(rt::k(K + 1452))?], &[])?)?);
    rt::gset(n::G_NOTHING_NAMED, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_BARE_FILLER, "BARE_FILLER")?, &rt::g_checked(n::G_NOT_A_THING, "NOT_A_THING")?)?, &rt::g_checked(n::G_FEELING_WORD, "FEELING_WORD")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1453))?], &[])?)?);
    rt::gset(n::G__confusion_names_a_thing, rt::def(&SIG__confusion_names_a_thing, vec![], self::_confusion_names_a_thing));
    rt::gset(n::G_CONFUSION_IDIOM_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1454))?], &[])?);
    rt::gset(n::G_SECOND_PERSON, rt::k(K + 1455).clone());
    rt::gset(n::G_SECOND_PERSON_RE, rt::pattern(rt::k(K + 1456 /* \\b(my|our|me|us|mine|ours)\\b */), &V::Int(0))?);
    rt::gset(n::G_FED_UP_DENIED, rt::pattern(rt::k(K + 1457), &V::Int(0))?);
    rt::gset(n::G_FED_UP_ABOUT_THE_BOT, rt::pattern(rt::k(K + 1458), &V::Int(0))?);
    rt::gset(n::G_FED_UP_WITH_A_PERSON, rt::pattern(rt::k(K + 1459), &V::Int(0))?);
    rt::gset(n::G_FED_UP_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1460))?], &[])?);
    rt::gset(n::G_FEDUP_SAID_PHRASE, rt::pattern(rt::k(K + 1461), &V::Int(0))?);
    rt::gset(n::G__fedup_phrase, rt::def(&SIG__fedup_phrase, vec![], self::_fedup_phrase));
    rt::gset(n::G__fed_up_with, rt::def(&SIG__fed_up_with, vec![], self::_fed_up_with));
    rt::gset(n::G_OTHER_REPLIES_SMALL_CHILD, rt::k(K + 1462).clone());
    rt::gset(n::G__the_small_child, rt::def(&SIG__the_small_child, vec![], self::_the_small_child));
    rt::gset(n::G__someone_reply, rt::def(&SIG__someone_reply, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_someone_reply));
    rt::gset(n::G__last_was_joke, rt::def(&SIG__last_was_joke, vec![], self::_last_was_joke));
    rt::gset(n::G__drop_tail, rt::def(&SIG__drop_tail, vec![], self::_drop_tail));
    rt::gset(n::G__place_of, rt::def(&SIG__place_of, vec![], self::_place_of));
    rt::gset(n::G_COUNTRY_CAPS, rt::k(K + 1463).clone());
    rt::gset(n::G_ARTICLE_PLACES, rt::const_set(rt::k(K + 1464), true));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__numbers, rt::def(&SIG__numbers, vec![], self::_numbers));
    rt::gset(n::G__place_values, rt::def(&SIG__place_values, vec![], self::_place_values));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![], self::_say));
    rt::gset(n::G__cheer_or_the_question, rt::def(&SIG__cheer_or_the_question, vec![], self::_cheer_or_the_question));
    rt::gset(n::G__note_the_pool, rt::def(&SIG__note_the_pool, vec![], self::_note_the_pool));
    rt::gset(n::G__just_named, rt::def(&SIG__just_named, vec![], self::_just_named));
    rt::gset(n::G__name_said, rt::def(&SIG__name_said, vec![], self::_name_said));
    rt::gset(n::G__pet_name, rt::def(&SIG__pet_name, vec![], self::_pet_name));
    rt::gset(n::G__question_coming, rt::def(&SIG__question_coming, vec![], self::_question_coming));
    rt::gset(n::G_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1465), false)], &[])?);
    rt::gset(n::G_A_FEELING_SAID, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1466), false)], &[])?);
    rt::gset(n::G__the_not_knowing_has_a_subject, rt::def(&SIG__the_not_knowing_has_a_subject, vec![], self::_the_not_knowing_has_a_subject));
    rt::gset(n::G__conversation, rt::def(&SIG__conversation, vec![], self::_conversation));
    rt::gset(n::G_PLACE_OF_CARE, rt::k(K + 1467).clone());
    rt::gset(n::G_BACK_FROM_CARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1468), &rt::g_checked(n::G_PLACE_OF_CARE, "PLACE_OF_CARE")?)?, rt::k(K + 1041 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WENT_TO_CARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1469), &rt::g_checked(n::G_PLACE_OF_CARE, "PLACE_OF_CARE")?)?, rt::k(K + 1041 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WAS_IN_CARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1470 /* \\b(?:i|we)\\s+(?:was|were)\\s+(?:in|at)\\s+(?P<place> */), &rt::g_checked(n::G_PLACE_OF_CARE, "PLACE_OF_CARE")?)?, rt::k(K + 1041 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_THIS_WEEK, rt::pattern(rt::k(K + 1471), &V::Int(2))?);
    rt::gset(n::G__the_visit_was_this_week, rt::def(&SIG__the_visit_was_this_week, vec![], self::_the_visit_was_this_week));
    rt::gset(n::G_PUT_ON, rt::pattern(rt::k(K + 1472), &V::Int(2))?);
    rt::gset(n::G__A_DRESSING, rt::pattern(rt::k(K + 1473 /* bandage|dressing|plaster(?!\\s+cast) */), &V::Int(2))?);
    rt::gset(n::G_TAKEN_OUT, rt::pattern(rt::k(K + 1474), &V::Int(2))?);
    rt::gset(n::G_HAD_A_THING_DONE, rt::pattern(rt::k(K + 1475), &V::Int(2))?);
    rt::gset(n::G_RESULT_CLEAR, rt::pattern(rt::k(K + 1476), &V::Int(2))?);
    rt::gset(n::G_DOCTOR_SAID, rt::pattern(rt::k(K + 1477), &V::Int(2))?);
    rt::gset(n::G_NIGHT, rt::pattern(rt::k(K + 1478), &V::Int(2))?);
    rt::gset(n::G_LONG_AGO, rt::pattern(rt::k(K + 1479), &V::Int(2))?);
    rt::gset(n::G_PART_FINE, rt::pattern(rt::k(K + 1480), &V::Int(2))?);
    rt::gset(n::G_RESTED, rt::b(B::frozenset, &[rt::split(rt::k(K + 1481))?], &[])?);
    rt::gset(n::G_REST_WORD, rt::pattern(rt::k(K + 1482 /* \\b(?:rest|resting|physio|exercises|take it easy|ice it)\\b */), &V::Int(2))?);
    rt::gset(n::G_GOT_RESULTS, rt::pattern(rt::k(K + 1483), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DIAGNOSIS, rt::b(B::frozenset, &[rt::k(K + 1484).clone()], &[])?);
    rt::gset(n::G_SOMEBODY_ELSE, rt::pattern(rt::k(K + 1485), &V::Int(2))?);
    rt::gset(n::G_INITIALISMS, rt::k(K + 1486).clone());
    rt::gset(n::G__a_thing_of_care, rt::def(&SIG__a_thing_of_care, vec![V::Undef, V::Bool(true)], self::_a_thing_of_care));
    rt::gset(n::G__ends_plural, rt::def(&SIG__ends_plural, vec![], self::_ends_plural));
    rt::gset(n::G__keep_the_letters, rt::def(&SIG__keep_the_letters, vec![], self::_keep_the_letters));
    rt::gset(n::G_WEARER, rt::pattern(rt::k(K + 1487), &V::Int(2))?);
    rt::gset(n::G_A_BODY, rt::bit_or(&rt::g_checked(n::G_RESTED, "RESTED")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1488))?], &[])?)?);
    rt::gset(n::G__wearer_is_themselves, rt::def(&SIG__wearer_is_themselves, vec![], self::_wearer_is_themselves));
    rt::gset(n::G__names_a_person, rt::def(&SIG__names_a_person, vec![], self::_names_a_person));
    rt::gset(n::G__own_medical_news, rt::def(&SIG__own_medical_news, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_own_medical_news));
    rt::gset(n::G__news, rt::def(&SIG__news, vec![], self::_news));
    rt::gset(n::G_VERDICT_THING, rt::pattern(rt::k(K + 1489), &V::Int(0))?);
    rt::gset(n::G__head_word, rt::def(&SIG__head_word, vec![], self::_head_word));
    rt::gset(n::G__the_poor_describer, rt::def(&SIG__the_poor_describer, vec![], self::_the_poor_describer));
    rt::gset(n::G__the_thing_this_line_names, rt::def(&SIG__the_thing_this_line_names, vec![], self::_the_thing_this_line_names));
    rt::gset(n::G__about_the_night_out, rt::def(&SIG__about_the_night_out, vec![], self::_about_the_night_out));
    rt::gset(n::G__saw_something, rt::def(&SIG__saw_something, vec![], self::_saw_something));
    rt::gset(n::G__trip_place, rt::def(&SIG__trip_place, vec![], self::_trip_place));
    rt::gset(n::G__told_a_trip, rt::def(&SIG__told_a_trip, vec![], self::_told_a_trip));
    rt::gset(n::G_GOOD_TIME_WORDS, rt::k(K + 1490).clone());
    rt::gset(n::G_GOOD_TIME_THINGS, rt::k(K + 1491).clone());
    rt::gset(n::G_GOOD_TIME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1492), &rt::g_checked(n::G_GOOD_TIME_WORDS, "GOOD_TIME_WORDS")?)?, rt::k(K + 1493 /* )\\s+(?P<thing> */))?, &rt::g_checked(n::G_GOOD_TIME_THINGS, "GOOD_TIME_THINGS")?)?, rt::k(K + 1494 /* )(?:\\s+out)?\\b(?:\\s+(?:today|tonight)\\b|\\s+ */))?, &rt::g_checked(n::G_WHEN_DONE, "WHEN_DONE")?)?, rt::k(K + 1495 /* )?(?:\\s+with\\s+[a-z][a-z' -]{1,20})?\\s*[.!]?$ */))?, &V::Int(0))?);
    rt::gset(n::G_GOOD_TIME_LINES, rt::k(K + 1496).clone());
    rt::gset(n::G__a_good_time_they_had, rt::def(&SIG__a_good_time_they_had, vec![], self::_a_good_time_they_had));
    rt::gset(n::G_DETAIL_LINES, rt::k(K + 1497).clone());
    rt::gset(n::G__the_detail_of_the_good_time, rt::def(&SIG__the_detail_of_the_good_time, vec![], self::_the_detail_of_the_good_time));
    rt::gset(n::G_GOOD_TIME_THINGS, rt::k(K + 1498).clone());
    Ok(())
}

fn init_8() -> R<()> {
    rt::gset(n::G_GOOD_TIME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1499), &rt::g_checked(n::G_GOOD_TIME_THINGS, "GOOD_TIME_THINGS")?)?, rt::k(K + 1494 /* )(?:\\s+out)?\\b(?:\\s+(?:today|tonight)\\b|\\s+ */))?, &rt::g_checked(n::G_WHEN_DONE, "WHEN_DONE")?)?, rt::k(K + 1500))?, &V::Int(0))?);
    rt::gset(n::G_GOOD_TIME_LINES, rt::k(K + 1496).clone());
    rt::gset(n::G_DETAIL_LINES, rt::k(K + 1497).clone());
    rt::gset(n::G__the_thread_is_heavy_here, rt::def(&SIG__the_thread_is_heavy_here, vec![], self::_the_thread_is_heavy_here));
    rt::gset(n::G__a_good_time_they_had, rt::def(&SIG__a_good_time_they_had_2, vec![], self::_a_good_time_they_had_2));
    rt::gset(n::G__the_detail_of_the_good_time, rt::def(&SIG__the_detail_of_the_good_time_2, vec![], self::_the_detail_of_the_good_time_2));
    rt::gset(n::G__night_out, rt::def(&SIG__night_out, vec![], self::_night_out));
    rt::gset(n::G__a_pick_is_in_hand, rt::def(&SIG__a_pick_is_in_hand, vec![], self::_a_pick_is_in_hand));
    rt::gset(n::G__asks_for_a_joke, rt::def(&SIG__asks_for_a_joke, vec![V::Undef, V::Undef, V::None], self::_asks_for_a_joke));
    rt::gset(n::G_INTENTION, rt::pattern(rt::k(K + 1501), &V::Int(0))?);
    rt::gset(n::G_WANT, rt::pattern(&rt::add(&rt::add(rt::k(K + 1502 /* \\b(?:i|we)\\s+ */), &rt::g_checked(n::G_SOFTEN, "SOFTEN")?)?, rt::k(K + 1503 /* (?:want|need|fancy|would like|'d like)\\s+(?:to\\s+)?(.+)$ */))?, &V::Int(0))?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 1504), &V::Int(0))?);
    rt::gset(n::G_THING_SKIP, rt::pattern(rt::k(K + 1505), &V::Int(0))?);
    rt::gset(n::G_KEEPS, rt::pattern(rt::k(K + 1506 /* \\b(?:i|we)\\s+keep\\s+(\\w+ing)\\b\\s*(.*)$ */), &V::Int(0))?);
    rt::gset(n::G_KEEP_ABOUT_SOMEONE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1507 /* \\b(?: */), &rt::method(rt::k(K + 598 /* | */), "join", &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?)?, rt::k(K + 1508))?, &V::Int(0))?);
    rt::gset(n::G_KEEP_INTENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 1509 /* meaning wanting thinking trying hoping planning */))?], &[])?);
    rt::gset(n::G_KEEP_A_BELIEF, rt::b(B::frozenset, &[rt::k(K + 1510).clone()], &[])?);
    rt::gset(n::G_A_THOUGHT_THAT_IS_NOT_A_THING, rt::pattern(rt::k(K + 1511), &V::Int(0))?);
    rt::gset(n::G_A_DOUBT_ABOUT_IT, rt::pattern(rt::k(K + 1512), &V::Int(2))?);
    rt::gset(n::G_A_THOUGHT_ABOUT_OTHERS, rt::pattern(rt::k(K + 1513 /* ^(?:everyone|everyones|everybody|nobody|no one|people)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_HOPELESS_THOUGHT, rt::pattern(rt::k(K + 1514 /* \\b(?:not\\s+worth|no\\s+point|hopeless|no\\s+hope|too\\s+late)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASK_TAIL, rt::pattern(rt::k(K + 1515 /* \\b(?:any tips|any advice|tips|advice)\\b */), &V::Int(2))?);
    rt::gset(n::G_NEED_NOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 1516))?], &[])?);
    rt::gset(n::G_MEDICINE, rt::pattern(rt::k(K + 1517), &V::Int(2))?);
    rt::gset(n::G_KEEPS_SYMPTOM, rt::pattern(rt::k(K + 1518), &V::Int(2))?);
    rt::gset(n::G_TIME_TAIL, rt::pattern(rt::k(K + 1519), &V::Int(2))?);
    rt::gset(n::G_FILLER_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 1520))?], &[])?);
    rt::gset(n::G_FILLER_TAIL_PHRASES, V::tuple({ let mut l1178: Vec<V> = Vec::new();
    for x1179 in rt::iter(&rt::method(&rt::method(rt::k(K + 1521), "replace", &[rt::k(K + 1522 /* \n */).clone(), rt::k(K + 598 /* | */).clone()], &[])?, "split", &[rt::k(K + 598 /* | */).clone()], &[])?)? {
    let v_phrase = x1179;
    if !rt::truthy(&rt::strip(&v_phrase)?) { continue; }
    l1178.push(rt::split(&v_phrase)?);
    }
l1178 }));
    rt::gset(n::G_CORRECTION_TAIL, rt::pattern(rt::k(K + 1523), &V::Int(2))?);
    rt::gset(n::G_NEGATED_TAIL, rt::pattern(rt::k(K + 1524), &V::Int(2))?);
    rt::gset(n::G__without_a_filler_tail, rt::def(&SIG__without_a_filler_tail, vec![], self::_without_a_filler_tail));
    rt::gset(n::G_INDEFINITE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1525 /* something anything stuff things some */))?], &[])?);
    rt::gset(n::G_PAIN_PART, rt::pattern(rt::k(K + 1526), &V::Int(0))?);
    rt::gset(n::G_INDEFINITE_SKIP, rt::b(B::frozenset, &[rt::split(rt::k(K + 1527 /* to for that which like of */))?], &[])?);
    rt::gset(n::G_ASK_KIND, rt::k(K + 1528).clone());
    rt::gset(n::G_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1529))?], &[])?);
    rt::gset(n::G_ALWAYS, rt::pattern(rt::k(K + 1530 /* \\b(?:i'm|im|i am|we're|we are)\\s+always\\s+(.+)$ */), &V::Int(0))?);
    rt::gset(n::G_ONE_OFF, rt::b(B::frozenset, &[rt::split(rt::k(K + 1531))?], &[])?);
    rt::gset(n::G_DECISION, rt::pattern(rt::k(K + 1532), &V::Int(2))?);
    rt::gset(n::G_TASK_ONLY, rt::k(K + 1533).clone());
    rt::gset(n::G_STATE, rt::pattern(rt::k(K + 1534), &V::Int(2))?);
    rt::gset(n::G_CONTINUING, rt::b(B::frozenset, &[rt::k(K + 1535).clone()], &[])?);
    rt::gset(n::G_BARE_FEELING, rt::b(B::frozenset, &[rt::k(K + 1536).clone()], &[])?);
    rt::gset(n::G_RELATIVE, rt::pattern(rt::k(K + 1537 /* \\b(?:that|which|who|whose|where)\\b */), &V::Int(2))?);
    rt::gset(n::G_LEAVE, rt::pattern(rt::k(K + 1538), &V::Int(2))?);
    rt::gset(n::G__A_NEED_ASK, rt::pattern(rt::k(K + 1539 /* \\bdo\\s+(?:i|we|you)\\s+(?:really\\s+|even\\s+|still\\s+)?need\\b */), &V::Int(2))?);
    rt::gset(n::G_PERSON_WORK, rt::pattern(rt::k(K + 1540 /* (?:er|or|ian|ist|man|woman|guy|person|smith)$ */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_GOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 1541))?], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1542))?], &[])?);
    rt::gset(n::G__A_PERSON_ALREADY_IN_THE_LINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1543 /* him her them me us you they he she we mine yours ours */))?], &[])?);
    rt::gset(n::G_NOT_A_THING_WITH_KINDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1544))?], &[])?);
    rt::gset(n::G__kindless, rt::def(&SIG__kindless, vec![], self::_kindless));
    rt::gset(n::G_KINDLESS, rt::k(K + 1545).clone());
    rt::gset(n::G__PERSON_IN_THE_TAIL, rt::pattern(rt::k(K + 1546), &V::Int(0))?);
    rt::gset(n::G_A_BREAK_FROM_SOMEONE, rt::k(K + 1547).clone());
    rt::gset(n::G_CHOOSING, rt::k(K + 1548).clone());
    rt::gset(n::G_THING_REPLIES, rt::k(K + 1549).clone());
    rt::gset(n::G__a_death_just_said, rt::def(&SIG__a_death_just_said, vec![], self::_a_death_just_said));
    rt::gset(n::G__in_loss, rt::def(&SIG__in_loss, vec![], self::_in_loss));
    rt::gset(n::G__answers_knows, rt::def(&SIG__answers_knows, vec![], self::_answers_knows));
    rt::gset(n::G_GENERIC_THING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1550))?], &[])?);
    rt::gset(n::G__VERB_ENDINGS, rt::k(K + 1551).clone());
    rt::gset(n::G__verb_stem, rt::def(&SIG__verb_stem, vec![], self::_verb_stem));
    rt::gset(n::G__answers_is_about_the_thing, rt::def(&SIG__answers_is_about_the_thing, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 49).clone()], self::_answers_is_about_the_thing));
    rt::gset(n::G__HOW_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 1552))?], &[])?);
    rt::gset(n::G__answers_has_the_how, rt::def(&SIG__answers_has_the_how, vec![], self::_answers_has_the_how));
    rt::gset(n::G__fallback_has_its_own_pool, rt::def(&SIG__fallback_has_its_own_pool, vec![], self::_fallback_has_its_own_pool));
    rt::gset(n::G__the_words_they_meant, rt::def(&SIG__the_words_they_meant, vec![], self::_the_words_they_meant));
    rt::gset(n::G__their_thing, rt::def(&SIG__their_thing, vec![V::Undef, V::Undef, V::Undef, V::None], self::_their_thing));
    rt::gset(n::G_SELF_JOKE, rt::pattern(rt::k(K + 1553), &V::Int(0))?);
    rt::gset(n::G__NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 1554))?], &[])?);
    rt::gset(n::G_REPORTS_A_JOKE, rt::pattern(rt::k(K + 1555), &V::Int(0))?);
    rt::gset(n::G__asks_outright, rt::def(&SIG__asks_outright, vec![], self::_asks_outright));
    rt::gset(n::G__joined_read, rt::def(&SIG__joined_read, vec![], self::_joined_read));
    rt::gset(n::G__joke, rt::def(&SIG__joke, vec![], self::_joke));
    rt::gset(n::G__normalised_line, rt::def(&SIG__normalised_line, vec![], self::_normalised_line));
    rt::gset(n::G_STANDING_LINE, rt::pattern(rt::k(K + 1556), &V::Int(0))?);
    rt::gset(n::G_STANDING_WHAT_REPLIES, rt::k(K + 1557).clone());
    rt::gset(n::G_STANDING_REPLIES, rt::k(K + 1558).clone());
    rt::gset(n::G_A_THING_THAT_BREAKS, rt::pattern(rt::k(K + 1559), &V::Int(2))?);
    rt::gset(n::G_STANDING_THING_REPLIES, rt::k(K + 1560).clone());
    rt::gset(n::G_STANDING_FEELING_REPLIES, rt::k(K + 1561).clone());
    rt::gset(n::G_ASKED_HOW_LONG, rt::pattern(rt::k(K + 1562), &V::Int(2))?);
    rt::gset(n::G_TIRED_SAID, rt::pattern(rt::k(K + 1563), &V::Int(0))?);
    rt::gset(n::G__a_constant_tiredness, rt::def(&SIG__a_constant_tiredness, vec![], self::_a_constant_tiredness));
    rt::gset(n::G__standing, rt::def(&SIG__standing, vec![], self::_standing));
    rt::gset(n::G__repaired_line, rt::def(&SIG__repaired_line, vec![], self::_repaired_line));
    rt::gset(n::G_DONT_KNOW, rt::pattern(rt::k(K + 1564), &V::Int(0))?);
    rt::gset(n::G_DONT_KNOW_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1565))?], &[])?);
    rt::gset(n::G__says_dont_know, rt::def(&SIG__says_dont_know, vec![], self::_says_dont_know));
    rt::gset(n::G_claims_instead, rt::def(&SIG_claims_instead, vec![], self::claims_instead));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::g(n::G_claims_instead));
    rt::gset(n::G_CHAT_SCATTER, rt::pattern(rt::k(K + 1566), &V::Int(0))?);
    rt::gset(n::G_CHAT_SCATTER_ASKS, rt::pattern(rt::k(K + 1567), &V::Int(0))?);
    rt::gset(n::G_CHAT_SCATTER_CTX, rt::pattern(rt::k(K + 1568), &V::Int(0))?);
    rt::gset(n::G_CHAT_SCATTER_NOT, rt::pattern(rt::k(K + 1569), &V::Int(0))?);
    rt::gset(n::G_CHAT_SCATTER_LEFTOVER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1570))?], &[])?);
    rt::gset(n::G__only_the_apology, rt::def(&SIG__only_the_apology, vec![], self::_only_the_apology));
    rt::gset(n::G_CHAT_SCATTER_REPLIES, rt::k(K + 1571).clone());
    rt::gset(n::G_CHAT_SCATTER_ALONE, rt::k(K + 1572).clone());
    rt::gset(n::G_CHAT_ASKING_REPLIES, rt::k(K + 1573).clone());
    rt::gset(n::G_CHAT_ASKING_ALONE, rt::k(K + 1574).clone());
    rt::gset(n::G__chat_scatter, rt::def(&SIG__chat_scatter, vec![], self::_chat_scatter));
    rt::gset(n::G_SAID_WRONG_DEED, rt::k(K + 1575 /* said the wrong thing */).clone());
    rt::gset(n::G_SAID_WRONG, rt::pattern(rt::k(K + 1576), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_NOT, rt::pattern(rt::k(K + 1577), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_LOST, rt::pattern(rt::k(K + 1578), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_TO_AN_ANIMAL, rt::pattern(rt::k(K + 1579), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_TO_A_PROFESSIONAL, rt::pattern(rt::k(K + 1580), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_AT_THEMSELVES, rt::pattern(rt::k(K + 1581), &V::Int(0))?);
    rt::gset(n::G_SAID_WRONG_NEXT, rt::k(K + 1582).clone());
    rt::gset(n::G_ASKS_FOR_THE_WORDS, rt::g_checked(crate::compose::repair::n::G_ASKS_FOR_THE_WORDS, "ASKS_FOR_THE_WORDS")?);
    rt::gset(n::G_ASKS_WHAT_TO_DO, rt::g_checked(crate::compose::repair::n::G_ASKS_WHAT_TO_DO, "ASKS_WHAT_TO_DO")?);
    rt::gset(n::G_SAID_WRONG_REPLIES, rt::k(K + 1583).clone());
    rt::gset(n::G_DEED_REPLIES, rt::k(K + 1584).clone());
    rt::gset(n::G_LEFT_IT_TOO_LONG_REPLIES, rt::k(K + 1585).clone());
    rt::gset(n::G_FORGOT_DATE_REPLIES, rt::k(K + 1586).clone());
    rt::gset(n::G_DEED_WORDS, rt::k(K + 1587).clone());
    rt::gset(n::G_FORGOT_DATE_WORDS, rt::k(K + 1588).clone());
    rt::gset(n::G_AMENDS_REPLIES, rt::k(K + 1589).clone());
    rt::gset(n::G_FORGOT_DATE_NEXT, rt::k(K + 1590).clone());
    rt::gset(n::G__the_deed_pool, rt::def(&SIG__the_deed_pool, vec![], self::_the_deed_pool));
    rt::gset(n::G__the_words_pool, rt::def(&SIG__the_words_pool, vec![], self::_the_words_pool));
    rt::gset(n::G_THEY_ARE_NOT_TALKING, rt::pattern(rt::k(K + 1591), &V::Int(0))?);
    rt::gset(n::G_NOT_TALKING_AFTER_A_REPAIR, rt::k(K + 1592).clone());
    rt::gset(n::G_DEED_NEXT, rt::k(K + 1593).clone());
    rt::gset(n::G_SAID_UNKINDLY, rt::pattern(rt::k(K + 1594), &V::Int(0))?);
    rt::gset(n::G_FEELING_CLAUSE, rt::pattern(rt::k(K + 1595), &V::Int(0))?);
    rt::gset(n::G_SAID_UNKINDLY_REPLIES, rt::k(K + 1596).clone());
    rt::gset(n::G_SAID_UNKINDLY_FAMILY, rt::k(K + 1597).clone());
    rt::gset(n::G_FAMILY_NAMED, rt::pattern(rt::k(K + 1598), &V::Int(0))?);
    rt::gset(n::G__an_entry_answers_the_deed, rt::def(&SIG__an_entry_answers_the_deed, vec![], self::_an_entry_answers_the_deed));
    rt::gset(n::G__said_wrong, rt::def(&SIG__said_wrong, vec![], self::_said_wrong));
    rt::gset(n::G_I_SAID, rt::pattern(rt::k(K + 1599), &V::Int(0))?);
    rt::gset(n::G_CLAUSE_BOUNDARY, rt::pattern(rt::k(K + 1600), &V::Int(0))?);
    rt::gset(n::G__own_deed, rt::def(&SIG__own_deed, vec![], self::_own_deed));
    rt::gset(n::G_FIRST_PERSON_DEED, rt::pattern(rt::k(K + 1601 /* ^\\s*(?:and\\s+|but\\s+|so\\s+|then\\s+|because\\s+)?(?:i|we)\\b */), &V::Int(0))?);
    rt::gset(n::G__said_unkindly, rt::def(&SIG__said_unkindly, vec![], self::_said_unkindly));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__a_mood_pool_line, rt::def(&SIG__a_mood_pool_line, vec![], self::_a_mood_pool_line));
    rt::gset(n::G__a_part_of_the_answer_they_have, rt::def(&SIG__a_part_of_the_answer_they_have, vec![], self::_a_part_of_the_answer_they_have));
    rt::gset(n::G__the_newest_line_started_the_topic, rt::def(&SIG__the_newest_line_started_the_topic, vec![], self::_the_newest_line_started_the_topic));
    rt::gset(n::G_A_VERDICT, rt::pattern(rt::k(K + 1602), &V::Int(2))?);
    rt::gset(n::G_A_VERDICT_FILLER, rt::b(B::frozenset, &[rt::k(K + 1603).clone()], &[])?);
    rt::gset(n::G_A_DOES_SOMETHING, rt::pattern(rt::k(K + 1604), &V::Int(2))?);
    rt::gset(n::G_A_STATE_WORD, rt::pattern(rt::k(K + 1605), &V::Int(2))?);
    rt::gset(n::G_A_REASSURES, rt::pattern(rt::k(K + 1606), &V::Int(2))?);
    rt::gset(n::G_A_NEW_CONDITION, rt::pattern(rt::k(K + 1607), &V::Int(2))?);
    rt::gset(n::G_A_ASKS_WHERE, rt::pattern(rt::k(K + 1608), &V::Int(2))?);
    Ok(())
}

fn init_9() -> R<()> {
    rt::gset(n::G_A_WHEN_TO_GET_HELP, rt::pattern(rt::k(K + 1609), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_PRICE, rt::pattern(rt::k(K + 1610), &V::Int(2))?);
    rt::gset(n::G_A_REPEAT_FRAME, rt::pattern(rt::k(K + 1611), &V::Int(2))?);
    rt::gset(n::G_A_STATE_ASK, rt::pattern(rt::k(K + 1612), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_FIGURE, rt::pattern(rt::k(K + 1613), &V::Int(2))?);
    rt::gset(n::G__the_verdict_in, rt::def(&SIG__the_verdict_in, vec![], self::_the_verdict_in));
    rt::gset(n::G__a_topic_still_in_this_exchange, rt::def(&SIG__a_topic_still_in_this_exchange, vec![], self::_a_topic_still_in_this_exchange));
    rt::gset(n::G__follow_up_reading, rt::def(&SIG__follow_up_reading, vec![], self::_follow_up_reading));
    rt::gset(n::G_DISTRESS, rt::pattern(rt::k(K + 1614), &V::Int(2))?);
    rt::gset(n::G__reads_as_distress, rt::def(&SIG__reads_as_distress, vec![], self::_reads_as_distress));
    rt::gset(n::G_HEARD_NOTHING, rt::b(B::frozenset, &[rt::k(K + 1615).clone()], &[])?);
    rt::gset(n::G__nothing_was_heard, rt::def(&SIG__nothing_was_heard, vec![], self::_nothing_was_heard));
    rt::gset(n::G_TIME_ASK, rt::pattern(rt::k(K + 1616 /* \\bhow long\\b|\\bwhen did\\b|\\bsince when\\b */), &V::Int(2))?);
    rt::gset(n::G__asks_what_they_said, rt::def(&SIG__asks_what_they_said, vec![], self::_asks_what_they_said));
    rt::gset(n::G_TOPIC_WORD, rt::pattern(rt::k(K + 1617 /* [a-z]+ */), &V::Int(0))?);
    rt::gset(n::G__the_entrys_own_name, rt::def(&SIG__the_entrys_own_name, vec![], self::_the_entrys_own_name));
    rt::gset(n::G__about_the_topic, rt::def(&SIG__about_the_topic, vec![], self::_about_the_topic));
    rt::gset(n::G_NOT_AN_ANSWER, rt::k(K + 1618).clone());
    rt::gset(n::G__says_nothing_about_the_ask, rt::def(&SIG__says_nothing_about_the_ask, vec![], self::_says_nothing_about_the_ask));
    rt::gset(n::G_QUESTION_OPEN, rt::pattern(rt::k(K + 1619 /* ^\\W*(?:how|what|which|when|where|who|why)(?:'s|s)?\\b */), &V::Int(0))?);
    rt::gset(n::G_YES_NO_OPEN, rt::pattern(rt::k(K + 1620 /* ^\\W*(?:can|could|would|should)\\b */), &V::Int(0))?);
    rt::gset(n::G_EVERY_YES_NO_OPEN, rt::pattern(rt::k(K + 1621), &V::Int(0))?);
    rt::gset(n::G_YES_NO_WORDS, V::Int(5));
    rt::gset(n::G_OFFERING, rt::pattern(rt::k(K + 1622 /* ^\\W*(?:what|how)s?\\s+about\\b */), &V::Int(0))?);
    rt::gset(n::G_OWN_THING, rt::pattern(rt::k(K + 1623 /* \\b(?:my|our|his|her|their)\\s+([a-z]{2,}) */), &V::Int(0))?);
    rt::gset(n::G_LOOKING_FOR, rt::pattern(rt::k(K + 1624 /* ^\\W*where(?:'s|s| is| are| was| were)\\b */), &V::Int(0))?);
    rt::gset(n::G_FOUND_THING, rt::pattern(rt::k(K + 1625 /* \\b(?:the|this|that|these|those|your)\\s+([a-z]{2,}) */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1626))?], &[])?);
    rt::gset(n::G_AN_ARTICLE, rt::pattern(rt::k(K + 1627 /* \\b(?:a|an|the)\\s+([a-z]{2,}) */), &V::Int(0))?);
    rt::gset(n::G_ASKS_ABOUT_A_THING, rt::pattern(rt::k(K + 1628), &V::Int(0))?);
    rt::gset(n::G_ASKS_WHAT_TO_DO_WITH, rt::pattern(rt::k(K + 1629), &V::Int(0))?);
    rt::gset(n::G_A_CONTAINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1630))?], &[])?);
    rt::gset(n::G__names_its_own_thing, rt::def(&SIG__names_its_own_thing, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_names_its_own_thing));
    rt::gset(n::G__bare_ask, rt::def(&SIG__bare_ask, vec![], self::_bare_ask));
    rt::gset(n::G__words_only, rt::def(&SIG__words_only, vec![], self::_words_only));
    rt::gset(n::G_A_SHORT_LINE, V::Int(5));
    rt::gset(n::G_A_REPEAT_LEAD, rt::pattern(rt::k(K + 1631 /* ^[^:]{0,80}:\\s* */), &V::Int(0))?);
    rt::gset(n::G__the_same_answer_again, rt::def(&SIG__the_same_answer_again, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_same_answer_again));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G__says_the_kind, rt::def(&SIG__says_the_kind, vec![], self::_says_the_kind));
    rt::gset(n::G_WORK_PERSON, rt::pattern(rt::k(K + 1632), &V::Int(2))?);
    rt::gset(n::G_WORK_FAULT, rt::pattern(rt::k(K + 1633), &V::Int(2))?);
    rt::gset(n::G_WORK_ASK, rt::pattern(rt::k(K + 1634), &V::Int(2))?);
    rt::gset(n::G_WORK_UNSEEN, rt::pattern(rt::k(K + 1635), &V::Int(2))?);
    rt::gset(n::G_WORK_CONTEXT, rt::pattern(rt::k(K + 1636), &V::Int(2))?);
    rt::gset(n::G_WORK_RELATIVE, rt::pattern(rt::k(K + 1637 /* \\bwhat i (?:do|did|have done)\\b|\\bhow i feel\\b */), &V::Int(2))?);
    rt::gset(n::G_WORK_GRUMBLE, rt::k(K + 1638).clone());
    rt::gset(n::G_WORK_UNSEEN_REPLY, rt::k(K + 1639).clone());
    rt::gset(n::G__work_grumble, rt::def(&SIG__work_grumble, vec![], self::_work_grumble));
    rt::gset(n::G_LAUGH_REPORT, rt::pattern(rt::k(K + 1640), &V::Int(0))?);
    rt::gset(n::G_LAUGH_TOGETHER, rt::pattern(rt::k(K + 1641), &V::Int(0))?);
    rt::gset(n::G_LAUGH_TOGETHER_NOT, rt::pattern(rt::k(K + 1642 /* \\b(?:pressure|strain|stress|weight|workload|load)\\b */), &V::Int(0))?);
    rt::gset(n::G_LAUGH_MINE, rt::pattern(rt::k(K + 1643 /* \\b(?:i|im|i'm|ive|i've|we|we're|weve|we've|me)\\b */), &V::Int(0))?);
    rt::gset(n::G_LAUGH_AT_ME, rt::pattern(rt::k(K + 1644 /* \\b(?:at|over|about)\\s+(?:me|us|my\\s+\\w+)\\b */), &V::Int(0))?);
    rt::gset(n::G_LAUGH_NOT_A_PERSON, rt::pattern(rt::k(K + 1645), &V::Int(0))?);
    rt::gset(n::G_LAUGH_BAD_SETTING, rt::pattern(rt::k(K + 1646), &V::Int(0))?);
    rt::gset(n::G__laughing_at, rt::def(&SIG__laughing_at, vec![V::Undef, V::None], self::_laughing_at));
    rt::gset(n::G__the_condolence_is_the_last_thing, rt::def(&SIG__the_condolence_is_the_last_thing, vec![], self::_the_condolence_is_the_last_thing));
    rt::gset(n::G_LAUGH_CARRIED_ON, rt::pattern(rt::k(K + 1647), &V::Int(0))?);
    rt::gset(n::G_LAUGH_CARRIED_ON_NOT, rt::pattern(rt::k(K + 1648), &V::Int(0))?);
    rt::gset(n::G_LAUGH_CARRIED_ON_REPLY, rt::k(K + 1649).clone());
    rt::gset(n::G__laughing_still, rt::def(&SIG__laughing_still, vec![], self::_laughing_still));
    rt::gset(n::G_SOMEBODY_THINKS, rt::pattern(rt::k(K + 1650), &V::Int(2))?);
    rt::gset(n::G_EVERYONE_THINKS, rt::pattern(rt::k(K + 1651), &V::Int(2))?);
    rt::gset(n::G_THEIR_OPINION_IS_A_HEALTH_MATTER, rt::pattern(rt::k(K + 1652), &V::Int(2))?);
    rt::gset(n::G_THINKS_REPLIES, rt::k(K + 1653).clone());
    rt::gset(n::G__somebody_thinks_i_should, rt::def(&SIG__somebody_thinks_i_should, vec![], self::_somebody_thinks_i_should));
    rt::gset(n::G__thinks_pool, rt::def(&SIG__thinks_pool, vec![], self::_thinks_pool));
    rt::gset(n::G_A_REPORT_A_THING, rt::pattern(rt::k(K + 1654), &V::Int(2))?);
    rt::gset(n::G_A_HEARD_A_THING, rt::pattern(rt::k(K + 1655), &V::Int(2))?);
    rt::gset(n::G_A_PRAISING_VERB, rt::pattern(rt::k(K + 1656), &V::Int(2))?);
    rt::gset(n::G_A_ASKED_NOT_TOLD, rt::pattern(rt::k(K + 1657), &V::Int(2))?);
    rt::gset(n::G_A_PRAISE_OF_A_THING, rt::pattern(rt::k(K + 1658), &V::Int(2))?);
    rt::gset(n::G_A_RECOMMENDATION_IS_NOT, rt::pattern(rt::k(K + 1659), &V::Int(2))?);
    rt::gset(n::G_SECONDHAND_PRAISE_REPLIES, rt::k(K + 1660).clone());
    rt::gset(n::G__somebody_recommended_a_thing, rt::def(&SIG__somebody_recommended_a_thing, vec![], self::_somebody_recommended_a_thing));
    rt::gset(n::G__respond, rt::def(&SIG__respond, vec![V::Undef, V::Undef, V::Bool(true)], self::_respond));
    rt::gset(n::G__never_twice, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_respond, crate::memory::again::replied(&[rt::g_checked(n::G_respond, "respond")?])?);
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
    init_6()?;
    init_7()?;
    init_8()?;
    init_9()?;
    Ok(())
}
