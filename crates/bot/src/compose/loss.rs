//! Generated from `bot/compose/loss.py` by tools/py2rs.py.
//!
//! A death or a loss is never answered as small talk.
//!
//! "My dad died in march" answered with "Got it." is the kind of reply STYLE.md rules out: it is
//! careless, and it is also wrong — a death is not a thing to note and move on from. This reads a
//! death in the line and picks the reply the situation asks for:
//!
//! * the user's own loss -> plain sympathy, and an offer of company or a practical hand;
//! * someone else's loss ("my friend's mum died") -> what to say to that person, because that is
//!   the question behind the line even when it is phrased as a statement;
//! * a condolence card or message -> words they can actually use;
//! * a question about grief itself ("is it normal to still cry", "i can't sleep") -> a short,
//!   normalising answer and the one useful pointer (their GP if it stays heavy).
//!
//! Only a real death fires this: "my legs are dead", "dead against it", "my phone died", "nearly
//! died laughing", "a dead end" and "the deadline" are ordinary lines and must pass, so the dead
//! words need a person or a pet behind them, and never an object right before them.
//!
//! The pools vary and never repeat, like the fallback's (`_choose` in bot/compose/fallback.py).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 52;
const K: u32 = 5282;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6990;
    pub const G__dream: u32 = 6991;
    pub const G_normalise: u32 = 6992;
    pub const G_is_a_machine_word: u32 = 6993;
    pub const G_PEOPLE: u32 = 6994;
    pub const G_CLOSE_PEOPLE: u32 = 6995;
    pub const G_ROLE_PHRASE: u32 = 6996;
    pub const G_THING_ROLE: u32 = 6997;
    pub const G_TWO_WAY_ROLES: u32 = 6998;
    pub const G_THEIRS: u32 = 6999;
    pub const G_PLAIN: u32 = 7000;
    pub const G_A_PRICE: u32 = 7001;
    pub const G_PROCEEDINGS_ASK: u32 = 7002;
    pub const G_THIS_ONE: u32 = 7003;
    pub const G_A_DEATH_HAPPENED: u32 = 7004;
    pub const G_CORRECTS: u32 = 7005;
    pub const G__only_a_new_subject: u32 = 7006;
    pub const G__only_the_proceedings: u32 = 7007;
    pub const G_WAKE: u32 = 7008;
    pub const G_BURIED: u32 = 7009;
    pub const G_BURIED_OBJECT: u32 = 7010;
    pub const G_BURIED_ADJECTIVE: u32 = 7011;
    pub const G_DEATH_NOUN: u32 = 7012;
    pub const G_OWN_DEATH: u32 = 7013;
    pub const G_DEATH_CUE: u32 = 7014;
    pub const G_DEATH_COMPOUND: u32 = 7015;
    pub const G_FICTION: u32 = 7016;
    pub const G_OWN_WORRY: u32 = 7017;
    pub const G_THINGS: u32 = 7018;
    pub const G_PET_DEATH: u32 = 7019;
    pub const G_THING_DEATH: u32 = 7020;
    pub const G_DEATH_OF_OWNER: u32 = 7021;
    pub const G_DIED: u32 = 7022;
    pub const G_DYING: u32 = 7023;
    pub const G_PUT_DOWN: u32 = 7024;
    pub const G_PET_WORDS: u32 = 7025;
    pub const G_PEOPLE_PHRASES: u32 = 7026;
    pub const G_HUMAN_WORDS: u32 = 7027;
    pub const G_DEATHABLE: u32 = 7028;
    pub const G_MACHINE_ANIMALS: u32 = 7029;
    pub const G_MISADVENTURE: u32 = 7030;
    pub const G_SURVIVED: u32 = 7031;
    pub const G_LOSS_CONTEXT: u32 = 7032;
    pub const G_OWNED: u32 = 7033;
    pub const G_VERB_OBJECT: u32 = 7034;
    pub const G_KNOCKED_BY: u32 = 7035;
    pub const G_DEATH_SAID: u32 = 7036;
    pub const G_LOST: u32 = 7037;
    pub const G_LOST_BARE: u32 = 7038;
    pub const G_LOSE_A_PERSON: u32 = 7039;
    pub const G_LOST_FORMS: u32 = 7040;
    pub const G_LOSS_OF: u32 = 7041;
    pub const G_LOSING: u32 = 7042;
    pub const G_CLOSE: u32 = 7043;
    pub const G_NEWS_OF: u32 = 7044;
    pub const G_LOSS_GRIEF_CUE: u32 = 7045;
    pub const G_LOST_IN_A_PLACE: u32 = 7046;
    pub const G_PLACES: u32 = 7047;
    pub const G_UNNAMED: u32 = 7048;
    pub const G_MEDIA: u32 = 7049;
    pub const G_LOST_SELF: u32 = 7050;
    pub const G_PREY: u32 = 7051;
    pub const G_HUNTING: u32 = 7052;
    pub const G_LOST_THE: u32 = 7053;
    pub const G_LOST_THE_FOUND: u32 = 7054;
    pub const G_STILL_CRY: u32 = 7055;
    pub const G_OTHER_WEEPS: u32 = 7056;
    pub const G_THEIR_TEARS_IN_A_CLAUSE: u32 = 7057;
    pub const G_DEATH_AS_A_THING: u32 = 7058;
    pub const G_NOT_A_DEATH: u32 = 7059;
    pub const G_TOOK: u32 = 7060;
    pub const G_KILLED: u32 = 7061;
    pub const G_KILLED_IN: u32 = 7062;
    pub const G_STORY_MEDIUM: u32 = 7063;
    pub const G_STORY_INCIDENT: u32 = 7064;
    pub const G_GAME_TITLES: u32 = 7065;
    pub const G__killed_in_a_story: u32 = 7066;
    pub const G_WOULD_HAVE_BEEN: u32 = 7067;
    pub const G_PASSED_ON: u32 = 7068;
    pub const G_PASSED_ON_SUBJECT: u32 = 7069;
    pub const G_PASSED_ON_OBJECT: u32 = 7070;
    pub const G_MONTHS: u32 = 7071;
    pub const G_PASSED_ALONE: u32 = 7072;
    pub const G_PASSED_ALONE_TAIL: u32 = 7073;
    pub const G_PASSED_ALONE_HANDED: u32 = 7074;
    pub const G_PASSED_ALONE_NOUN: u32 = 7075;
    pub const G_PASSED_A_RESULT: u32 = 7076;
    pub const G_PASSED_DATE: u32 = 7077;
    pub const G_PASSED_TIME: u32 = 7078;
    pub const G_OBJECTS: u32 = 7079;
    pub const G_BEDTIME: u32 = 7080;
    pub const G_DEAD_IDIOM: u32 = 7081;
    pub const G_DEAD_PREDICATE: u32 = 7082;
    pub const G__dead_is_not_a_death: u32 = 7083;
    pub const G_GOING_TO_DIE: u32 = 7084;
    pub const G_CONDITIONAL_TAIL: u32 = 7085;
    pub const G_LAUGHING: u32 = 7086;
    pub const G_A_RELATION_IN_A_HARD_TIME: u32 = 7087;
    pub const G_THEIR_HARD_TIME_REPLIES: u32 = 7088;
    pub const G_SOMEONE_ELSES: u32 = 7089;
    pub const G_HIS_HERS: u32 = 7090;
    pub const G_SOMEONE_ELSES_OWN: u32 = 7091;
    pub const G_A_STRANGERS_ANIMAL: u32 = 7092;
    pub const G_CARD: u32 = 7093;
    pub const G_EULOGY_WORD: u32 = 7094;
    pub const G_EULOGY_ASK: u32 = 7095;
    pub const G_CARD_TO_WRITE: u32 = 7096;
    pub const G_WRITE_WORD: u32 = 7097;
    pub const G_WEAR: u32 = 7098;
    pub const G_ASK_WORDS: u32 = 7099;
    pub const G_QUESTION: u32 = 7100;
    pub const G_GRIEF_ASK_FORM: u32 = 7101;
    pub const G_PRACTICAL: u32 = 7102;
    pub const G_GRIEF_CUE: u32 = 7103;
    pub const G_SOMEONE_DYING: u32 = 7104;
    pub const G_THE_DAYS_BEFORE: u32 = 7105;
    pub const G_FIRST_DAYS_PERSON: u32 = 7106;
    pub const G_FIRST_DAYS_PET: u32 = 7107;
    pub const G_AT_THE_END: u32 = 7108;
    pub const G_DYING_NOW: u32 = 7109;
    pub const G_ANTICIPATED: u32 = 7110;
    pub const G_DYING_ALREADY: u32 = 7111;
    pub const G_is_dying_now: u32 = 7112;
    pub const G__WORKING_WITH_THE_DYING: u32 = 7113;
    pub const G__SAID_DYING: u32 = 7114;
    pub const G_dying_in_the_chat: u32 = 7115;
    pub const G__a_pet_of_ours: u32 = 7116;
    pub const G__the_end_is_near: u32 = 7117;
    pub const G__the_family_is_told: u32 = 7118;
    pub const G__the_vet_said_it: u32 = 7119;
    pub const G_THE_GIVE_UP_NAMES: u32 = 7120;
    pub const G_PEOPLE_AFTER_A_GIVE_UP: u32 = 7121;
    pub const G__the_give_up_is_about_somebody: u32 = 7122;
    pub const G_SAID_IT: u32 = 7123;
    pub const G_NOT_A_CARE_GIVER: u32 = 7124;
    pub const G__the_give_up_without_a_care_word: u32 = 7125;
    pub const G_DYING_REPLIES: u32 = 7126;
    pub const G_PUT_DOWN_REGRET_REPLIES: u32 = 7127;
    pub const G_LOSS_REPLIES: u32 = 7128;
    pub const G_DYING_SAY_REPLIES: u32 = 7129;
    pub const G_DYING_GRIEF_REPLIES: u32 = 7130;
    pub const G_GETTING_THROUGH_REPLIES: u32 = 7131;
    pub const G_GETTING_THROUGH_DYING_REPLIES: u32 = 7132;
    pub const G_REMEMBER_REPLIES: u32 = 7133;
    pub const G_MISLAID_REPLIES: u32 = 7134;
    pub const G_SAY_REPLIES: u32 = 7135;
    pub const G_NAMED_LOSS_SAY_REPLIES: u32 = 7136;
    pub const G_CARD_REPLIES: u32 = 7137;
    pub const G_GRIEF_REPLIES: u32 = 7138;
    pub const G_PET_GRIEF_REPLIES: u32 = 7139;
    pub const G_FUNERAL_REPLIES: u32 = 7140;
    pub const G_FUNERAL_COST_COMPARE_REPLIES: u32 = 7141;
    pub const G_FUNERAL_COST_ELSE: u32 = 7142;
    pub const G__A_DAY_PART: u32 = 7143;
    pub const G_A_PART_OF_THE_DAY: u32 = 7144;
    pub const G_SAY_THE_WORDS: u32 = 7145;
    pub const G__DEATH_IN_LINE: u32 = 7146;
    pub const G__FUNERAL_NOUN: u32 = 7147;
    pub const G__COST_NOUN: u32 = 7148;
    pub const G_FUNERAL_COST: u32 = 7149;
    pub const G__THE_ESTATE: u32 = 7150;
    pub const G_FUNERAL_HELP: u32 = 7151;
    pub const G_HELP_ASK: u32 = 7152;
    pub const G_FUNERAL_HELP_REPLIES: u32 = 7153;
    pub const G_QUIETER_ASK: u32 = 7154;
    pub const G_FUNERAL_COST_COMPARE: u32 = 7155;
    pub const G__BURIAL_SIDE: u32 = 7156;
    pub const G__CREMATION_SIDE: u32 = 7157;
    pub const G__PRONOUN_MONEY_ASK: u32 = 7158;
    pub const G__BILL_SUBJECT: u32 = 7159;
    pub const G__BILL_MONEY: u32 = 7160;
    pub const G__NOT_A_BILL_THREAD: u32 = 7161;
    pub const G__the_bill_was_the_last_turn: u32 = 7162;
    pub const G_LOSS_STILL_THE_THREAD: u32 = 7163;
    pub const G__loss_is_the_thread: u32 = 7164;
    pub const G_arrangement_cost_pool: u32 = 7165;
    pub const G_ACKNOWLEDGE: u32 = 7166;
    pub const G_OWN_STATE: u32 = 7167;
    pub const G_OWN_PET: u32 = 7168;
    pub const G_CLAUSE: u32 = 7169;
    pub const G_PUTTING_REGRETTED: u32 = 7170;
    pub const G_NOT_YET: u32 = 7171;
    pub const G_ESTIMATE: u32 = 7172;
    pub const G_NOTHING_MORE_TO_DO: u32 = 7173;
    pub const G_TREATMENT_STOPPED: u32 = 7174;
    pub const G_MEDICATION_STOPPED: u32 = 7175;
    pub const G_LAST_DRUG: u32 = 7176;
    pub const G_ON_THE_LAST_DRUG: u32 = 7177;
    pub const G_SELF_ON_THE_DRUG: u32 = 7178;
    pub const G_says_the_last_drug: u32 = 7179;
    pub const G_CARE_WHO: u32 = 7180;
    pub const G_DAYS_LEFT: u32 = 7181;
    pub const G_NOT_THE_END: u32 = 7182;
    pub const G_FINAL_DAYS: u32 = 7183;
    pub const G_COULD_BE_DAYS: u32 = 7184;
    pub const G_DAYS_WAIT_FOR: u32 = 7185;
    pub const G_LAST_STAGES: u32 = 7186;
    pub const G_NOT_GETTING_BETTER: u32 = 7187;
    pub const G_GIVEN_UP_ON: u32 = 7188;
    pub const G_PREPARE: u32 = 7189;
    pub const G_PREPARE_OTHERWISE: u32 = 7190;
    pub const G_OFF_LIFE_SUPPORT: u32 = 7191;
    pub const G_OFF_SUPPORT_WELL: u32 = 7192;
    pub const G_TOLD_US: u32 = 7193;
    pub const G_NOT_WORKING: u32 = 7194;
    pub const G_SERIOUS_CARE: u32 = 7195;
    pub const G_HOSPICE_CARE: u32 = 7196;
    pub const G_HOSPICE_JOB: u32 = 7197;
    pub const G_PALLIATIVE_ITSELF: u32 = 7198;
    pub const G_DYING_OTHER: u32 = 7199;
    pub const G_ASK_BARE: u32 = 7200;
    pub const G_asks_about_the_remains: u32 = 7201;
    pub const G_a_pet_died: u32 = 7202;
    pub const G_PRACTICAL_ASK: u32 = 7203;
    pub const G_ADMINISTRATION: u32 = 7204;
    pub const G_asks_the_administration: u32 = 7205;
    pub const G_ADMINISTRATION_KEYS: u32 = 7206;
    pub const G_administration_keys: u32 = 7207;
    pub const G_DEFINES: u32 = 7208;
    pub const G_THE_DEATH: u32 = 7209;
    pub const G_is_about_the_paperwork: u32 = 7210;
    pub const G_OPEN_ASK: u32 = 7211;
    pub const G_GET_THROUGH: u32 = 7212;
    pub const G_GET_THROUGH_TO: u32 = 7213;
    pub const G_GET_THROUGH_DAY: u32 = 7214;
    pub const G_GET_THROUGH_OBJECT: u32 = 7215;
    pub const G_GET_THROUGH_FILLER: u32 = 7216;
    pub const G_GET_THROUGH_THE_LOSS: u32 = 7217;
    pub const G__a_thing_of_its_own_to_get_through: u32 = 7218;
    pub const G_asks_for_a_decision: u32 = 7219;
    pub const G_BODY_FEELING: u32 = 7220;
    pub const G_feeling_about_the_body: u32 = 7221;
    pub const G_names_a_feeling: u32 = 7222;
    pub const G_acknowledges: u32 = 7223;
    pub const G_WHEN_ASK: u32 = 7224;
    pub const G_FUNERAL_WHEN_REPLIES: u32 = 7225;
    pub const G__when_asked: u32 = 7226;
    pub const G_a_part_of_the_day_asked: u32 = 7227;
    pub const G_ASKS_ABOUT_THE_FEELING: u32 = 7228;
    pub const G__asks_about_the_feeling: u32 = 7229;
    pub const G_SYMPATHY: u32 = 7230;
    pub const G_CARD_WORD: u32 = 7231;
    pub const G_ASK_FORM: u32 = 7232;
    pub const G_ASK_WE: u32 = 7233;
    pub const G_ASK_TAIL: u32 = 7234;
    pub const G_PET_ARRANGEMENT: u32 = 7235;
    pub const G_PET: u32 = 7236;
    pub const G_PET_HAS_HAD_ENOUGH_AFTER: u32 = 7237;
    pub const G_PET_HAS_HAD_ENOUGH: u32 = 7238;
    pub const G_SPEAKER_HAS_HAD_ENOUGH: u32 = 7239;
    pub const G_SPEAKER_TOO: u32 = 7240;
    pub const G_WISH_FRAME: u32 = 7241;
    pub const G_SPEAKER_TOO_REPLIES: u32 = 7242;
    pub const G_PET_AT_THE_END: u32 = 7243;
    pub const G_FILLERS: u32 = 7244;
    pub const G_FEELING_WORDS: u32 = 7245;
    pub const G_FEELING_REPLIES: u32 = 7246;
    pub const G__feeling: u32 = 7247;
    pub const G_HELLO_ON_ITS_OWN: u32 = 7248;
    pub const G_HELLO_AFTER: u32 = 7249;
    pub const G_TIME_SINCE_REPLIES: u32 = 7250;
    pub const G_ENDING_SINCE_REPLIES: u32 = 7251;
    pub const G__THE_ONE_WHO_LEFT: u32 = 7252;
    pub const G_AN_ENDING: u32 = 7253;
    pub const G_A_FEELING_BETTER_ASK: u32 = 7254;
    pub const G_ENDING_FEELINGS_REPLIES: u32 = 7255;
    pub const G__SPAN_COUNT: u32 = 7256;
    pub const G_A_SPAN: u32 = 7257;
    pub const G_A_SPAN_NO_NUMBER: u32 = 7258;
    pub const G_A_SPAN_LEAD: u32 = 7259;
    pub const G_A_SPAN_TAIL: u32 = 7260;
    pub const G_A_SPAN_ELSEWHERE: u32 = 7261;
    pub const G__how_long_since: u32 = 7262;
    pub const G_MISS_REPLIES: u32 = 7263;
    pub const G_MISS_SUBJECT: u32 = 7264;
    pub const G_MISS_VERB: u32 = 7265;
    pub const G_MISS_PEOPLE: u32 = 7266;
    pub const G_MISS_NOUN: u32 = 7267;
    pub const G_MISS_NOT_BETWEEN: u32 = 7268;
    pub const G_MISS_TAIL: u32 = 7269;
    pub const G_MISS_ANIMALS: u32 = 7270;
    pub const G_MISS_ANIMAL_NOUNS: u32 = 7271;
    pub const G_MISS_PRONOUN: u32 = 7272;
    pub const G_MISS_NOT: u32 = 7273;
    pub const G_ASK_AT_START: u32 = 7274;
    pub const G__missing_someone: u32 = 7275;
    pub const G_FEELING_STATES: u32 = 7276;
    pub const G_FEELING_ASK: u32 = 7277;
    pub const G_FEELING_ONLY_WORDS: u32 = 7278;
    pub const G_FEELING_PERSON_WORDS: u32 = 7279;
    pub const G__a_question_about_the_feeling: u32 = 7280;
    pub const G_GRIEF_SELF: u32 = 7281;
    pub const G_FAMILY: u32 = 7282;
    pub const G_SELF_OPENERS: u32 = 7283;
    pub const G_SELF_NOUNS: u32 = 7284;
    pub const G_WHEN_WORDS: u32 = 7285;
    pub const G_GRIEF_REFERRING: u32 = 7286;
    pub const G_GRIEF_POINTS_BACK: u32 = 7287;
    pub const G_GRIEF_OBJECTS: u32 = 7288;
    pub const G_REFERS_TO_THEM: u32 = 7289;
    pub const G_IDEA_ASK: u32 = 7290;
    pub const G_THREAD_TOPICS: u32 = 7291;
    pub const G_THEM: u32 = 7292;
    pub const G_ABSENCE: u32 = 7293;
    pub const G_STILL_LAYING: u32 = 7294;
    pub const G_STILL_WITHOUT: u32 = 7295;
    pub const G_STILL_CRYING: u32 = 7296;
    pub const G_STILL_AT_THE_DOOR: u32 = 7297;
    pub const G_STILL_SEEING: u32 = 7298;
    pub const G_THE_ROUTINE_REPLIES: u32 = 7299;
    pub const G_THE_JOBS_FOR_THEM_REPLIES: u32 = 7300;
    pub const G_THE_HOUSE_REPLIES: u32 = 7301;
    pub const G_THE_CANNOT_STOP_REPLIES: u32 = 7302;
    pub const G_THE_HABIT_REPLIES: u32 = 7303;
    pub const G__an_ask_in_the_line: u32 = 7304;
    pub const G_STILL_DOING_FOR_THEM: u32 = 7305;
    pub const G_HABIT_PATTERNS: u32 = 7306;
    pub const G__still_here: u32 = 7307;
    pub const G__a_habit_in: u32 = 7308;
    pub const G_AFTER_REPLIES: u32 = 7309;
    pub const G_GRIEF_FEELINGS: u32 = 7310;
    pub const G_REASSURING: u32 = 7311;
    pub const G_PEACE_IS_MINE: u32 = 7312;
    pub const G_WOULD_HAVE: u32 = 7313;
    pub const G_OCCASION: u32 = 7314;
    pub const G_WITHOUT: u32 = 7315;
    pub const G_TRADITION: u32 = 7316;
    pub const G_STILL_KEEP: u32 = 7317;
    pub const G_DAY_THING: u32 = 7318;
    pub const G_DAY_QUESTION: u32 = 7319;
    pub const G_KEEPS: u32 = 7320;
    pub const G_FUNERAL: u32 = 7321;
    pub const G_FUNERALS: u32 = 7322;
    pub const G_TELL_CHILD: u32 = 7323;
    pub const G_YEAR_OLD: u32 = 7324;
    pub const G__telling_a_child: u32 = 7325;
    pub const G_PRONOUN: u32 = 7326;
    pub const G_marks_a_day: u32 = 7327;
    pub const G_ASKS_ABOUT_THE_DAY: u32 = 7328;
    pub const G_asks_what_to_do: u32 = 7329;
    pub const G__plain: u32 = 7330;
    pub const G__about_them: u32 = 7331;
    pub const G__about_family: u32 = 7332;
    pub const G__own_state: u32 = 7333;
    pub const G_TIME_OF_DAY: u32 = 7334;
    pub const G_STATE_TAIL: u32 = 7335;
    pub const G__state_describes_them: u32 = 7336;
    pub const G_BODY_STATE: u32 = 7337;
    pub const G_THEMSELVES: u32 = 7338;
    pub const G_ASK_NORMAL: u32 = 7339;
    pub const G_NORMAL_TO_FEEL: u32 = 7340;
    pub const G_QUANTITY: u32 = 7341;
    pub const G__the_body_is_theirs: u32 = 7342;
    pub const G_MEASURE_TOPICS: u32 = 7343;
    pub const G_BODY_ANSWER: u32 = 7344;
    pub const G__a_body_with_its_own_answer: u32 = 7345;
    pub const G__names_a_subject: u32 = 7346;
    pub const G__own_subject: u32 = 7347;
    pub const G_STILL_ABOUT_THEM: u32 = 7348;
    pub const G_ABOUT_THEM_OPENS: u32 = 7349;
    pub const G_MISSING_SAID_AGAIN: u32 = 7350;
    pub const G__hands_over_a_detail: u32 = 7351;
    pub const G__thread_pool: u32 = 7352;
    pub const G__CONTRACTED: u32 = 7353;
    pub const G__PEOPLE_PRONOUNS: u32 = 7354;
    pub const G_DYING_TO: u32 = 7355;
    pub const G__NOT_A_CONTRACTION: u32 = 7356;
    pub const G__CAN_BE_DYING: u32 = 7357;
    pub const G__spoken: u32 = 7358;
    pub const G__tight: u32 = 7359;
    pub const G__their_thing_after: u32 = 7360;
    pub const G__another_person: u32 = 7361;
    pub const G__a_thing_of_theirs: u32 = 7362;
    pub const G__a_role_phrase: u32 = 7363;
    pub const G__has_person: u32 = 7364;
    pub const G__object_died: u32 = 7365;
    pub const G_FINDABLE: u32 = 7366;
    pub const G_LOST_THING_TO_FIND: u32 = 7367;
    pub const G_CANT_FIND_THING: u32 = 7368;
    pub const G_LEFT_THING: u32 = 7369;
    pub const G_REMEMBER_NOT_WHERE: u32 = 7370;
    pub const G_KEEP_LOSING_THING: u32 = 7371;
    pub const G_KEPT_GOING_MISSING: u32 = 7372;
    pub const G_GONE_THING: u32 = 7373;
    pub const G_WHERE_IS_THING: u32 = 7374;
    pub const G_WHERE_I_PUT_IT: u32 = 7375;
    pub const G_NOT_MISLAID: u32 = 7376;
    pub const G_NOT_A_THING_NEXT: u32 = 7377;
    pub const G__where_i_put_it: u32 = 7378;
    pub const G_WHERE_IS_THING_BARE: u32 = 7379;
    pub const G_LOCKED_OUT: u32 = 7380;
    pub const G_NOT_A_DOOR: u32 = 7381;
    pub const G_CAR_LOCK_OUT: u32 = 7382;
    pub const G_locked_out: u32 = 7383;
    pub const G_locked_out_of_the_car: u32 = 7384;
    pub const G__readable: u32 = 7385;
    pub const G_lost_thing_to_find: u32 = 7386;
    pub const G_FOUND_WHAT_WAS_LOST: u32 = 7387;
    pub const G_keeps_losing_thing: u32 = 7388;
    pub const G_found_what_was_lost: u32 = 7389;
    pub const G_lost_in_a_place: u32 = 7390;
    pub const G_SHED: u32 = 7391;
    pub const G__shed_after: u32 = 7392;
    pub const G_FEARED_NOT_YET: u32 = 7393;
    pub const G__feared_not_done: u32 = 7394;
    pub const G__lost_in_a_place_after: u32 = 7395;
    pub const G__can_die: u32 = 7396;
    pub const G_lost_a_thing: u32 = 7397;
    pub const G_words_of: u32 = 7398;
    pub const G_PET_DIED: u32 = 7399;
    pub const G__brought_in_prey: u32 = 7400;
    pub const G_IT_DIED: u32 = 7401;
    pub const G__a_pronoun_is_what_died: u32 = 7402;
    pub const G_a_thing_stopped: u32 = 7403;
    pub const G_reads_as_loss: u32 = 7404;
    pub const G__accident_death: u32 = 7405;
    pub const G__owned_deathable: u32 = 7406;
    pub const G__passed_on: u32 = 7407;
    pub const G__passed_alone: u32 = 7408;
    pub const G__death_noun: u32 = 7409;
    pub const G__unnamed_person: u32 = 7410;
    pub const G_PASSIVE_AUX: u32 = 7411;
    pub const G_REMAINS: u32 = 7412;
    pub const G_BURIABLE: u32 = 7413;
    pub const G__buried_person: u32 = 7414;
    pub const G__put_down: u32 = 7415;
    pub const G__names_a_stored_pet: u32 = 7416;
    pub const G__has_pet: u32 = 7417;
    pub const G__a_person_dying: u32 = 7418;
    pub const G__a_hard_time_that_is_theirs: u32 = 7419;
    pub const G_CHILDS_OWN_LOSS: u32 = 7420;
    pub const G_whose: u32 = 7421;
    pub const G_RELATIVE_PET_REPLIES: u32 = 7422;
    pub const G_STRANGER_ANIMAL_REPLIES: u32 = 7423;
    pub const G_TWO_WORD_PETS: u32 = 7424;
    pub const G_PLURAL_PAIRS: u32 = 7425;
    pub const G_one_of: u32 = 7426;
    pub const G_DEATH_WORD: u32 = 7427;
    pub const G_the_animal: u32 = 7428;
    pub const G_named_animal: u32 = 7429;
    pub const G_a_relative_pet: u32 = 7430;
    pub const G_a_strangers_animal: u32 = 7431;
    pub const G_SWAP_ASK: u32 = 7432;
    pub const G_SWAP_MOST_WORDS: u32 = 7433;
    pub const G_ASKS: u32 = 7434;
    pub const G_A_SWAP_INHERITS: u32 = 7435;
    pub const G__a_swap_of_the_question_before: u32 = 7436;
    pub const G__still_ahead: u32 = 7437;
    pub const G__HELPERS: u32 = 7438;
    pub const G__less_what_was_said: u32 = 7439;
    pub const G_KEEPING_JUDGED: u32 = 7440;
    pub const G_ENDING_ASKED: u32 = 7441;
    pub const G_KEEPING_GOING_REPLIES: u32 = 7442;
    pub const G_IS_IT_TIME_REPLIES: u32 = 7443;
    pub const G__an_animal_in_the_chat: u32 = 7444;
    pub const G__keeping_going: u32 = 7445;
    pub const G__first_days: u32 = 7446;
    pub const G_SAY_GOODBYE: u32 = 7447;
    pub const G_SAY_TO_WHO: u32 = 7448;
    pub const G_VISIT_TARGETS: u32 = 7449;
    pub const G__the_visit_ask: u32 = 7450;
    pub const G__the_animal_of: u32 = 7451;
    pub const G__grief_replies: u32 = 7452;
    pub const G__a_colour_is_worn: u32 = 7453;
    pub const G_reply_for: u32 = 7454;
    pub const G_RITUAL: u32 = 7455;
    pub const G_RITUAL_PERSON: u32 = 7456;
    pub const G_THREAD_TURNS: u32 = 7457;
    pub const G_asks_anything: u32 = 7458;
    pub const G_PAPER_ASK: u32 = 7459;
    pub const G_GIFT_THING_ASK: u32 = 7460;
    pub const G_IN_CARE: u32 = 7461;
    pub const G_NOT_A_BEDSIDE: u32 = 7462;
    pub const G__a_gift_for_someone_in_care: u32 = 7463;
    pub const G_is_practical_ask: u32 = 7464;
    pub const G_POOLS: u32 = 7465;
    pub const G_SAFETY_MODULES: u32 = 7466;
    pub const G_FALLBACK_MODULES: u32 = 7467;
    pub const G_ENDING_TURNS: u32 = 7468;
    pub const G__an_ending_in_the_chat: u32 = 7469;
    pub const G_continues: u32 = 7470;
}


/// True when the line only puts a different thing in place of the earlier one.
pub fn _only_a_new_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_found = rt::method(&rt::g(n::G_CORRECTS), "match", &[rt::strip(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 1 /* rest */).clone()], &[])?, "strip", &[rt::k(K + 2 /*  .!?, */).clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_rest) && rt::le(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(3))? && !rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[v_rest.clone()], &[])?))));
}
static SIG__only_a_new_subject: rt::Sig = rt::Sig { name: "_only_a_new_subject", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line only asks about funerals as a thing, so the knowledge base answers it.
pub fn _only_the_proceedings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DEATH_HAPPENED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_has_person(&[v_words.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_unnamed_person(&[v_words.clone(), v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_THIS_ONE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CARD_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_PRICE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PROCEEDINGS_ASK), "search", &[v_clean.clone()], &[])?))));
}
static SIG__only_the_proceedings: rt::Sig = rt::Sig { name: "_only_the_proceedings", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the thing "killed in/on" points at is a story, not an incident.
pub fn _killed_in_a_story(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_GAME_TITLES), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G_KILLED_IN), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l3: for x2 in rt::iter(&rt::slice(&rt::split(&rt::slice(&v_clean, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?, &V::None, &V::Int(4), &V::None)?)? {
        v_word = x2;
        if rt::contains(&rt::g(n::G_STORY_INCIDENT), &v_word)? {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G_STORY_MEDIUM), &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__killed_in_a_story: rt::Sig = rt::Sig { name: "_killed_in_a_story", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the "dead" at `index` is not a death.
///
/// Either it describes the word after it ("dead birds", "dead leaves on the lawn") or the two
/// words are an idiom ("dead easy", "dead against it", "the battery is dead").
pub fn _dead_is_not_a_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_following = V::Undef;
    if rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? {
        return Ok(V::Bool(false));
    }
    v_following = rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G_DEAD_IDIOM), &v_following)? || !rt::contains(&rt::g(n::G_DEAD_PREDICATE), &v_following)?)));
}
static SIG__dead_is_not_a_death: rt::Sig = rt::Sig { name: "_dead_is_not_a_death", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when someone of ours is dying but not dead: "my dad is dying", "she's terminal".
///
/// Kept apart from `reads_as_loss` on purpose - the reading is the reader's, and this only
/// decides which wording fits. A pet dying counts: the dog in front of them has not gone yet.
pub fn is_dying_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_said = if rt::isa(&v_text, &[B::str]) { v_text.clone() } else { rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])? };
    v_said = self::_spoken(&[v_said.clone()])?;
    v_clean = self::_tight(&[v_said.clone()])?;
    v_words = self::words_of(&[v_said.clone()])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_DYING_NOW), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_the_end_is_near(&[v_clean.clone(), v_words.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_AT_THE_END), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DYING_ALREADY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WORKING_WITH_THE_DYING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SAID_DYING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_the_end_is_near(&[v_clean.clone(), v_words.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_DYING_NOW), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_family_is_told(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o4 = V::Bool(rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::bit_or(&rt::bit_or(&rt::g(n::G_HUMAN_WORDS), &rt::g(n::G_PET_WORDS))?, &rt::g(n::G__PEOPLE_PRONOUNS))?)?); if rt::truthy(&o4) { o4 } else { self::_a_role_phrase(&[v_clean.clone()])? } });
}
static SIG_is_dying_now: rt::Sig = rt::Sig { name: "is_dying_now", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line earlier in this chat said that someone of ours is dying.
///
/// The question after it ("is it normal to cry all the time", "how do i cope") is about the
/// person asking, and it says nothing about a death, so on its own it reads as a bereavement
/// and gets the answer for after the funeral. The chat already knows which week this is.
pub fn dying_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_history = V::Undef;
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_history = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_history, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l6: for x5 in rt::iter(&rt::slice(&v_history, &rt::neg(&v_turns)?, &V::None, &V::None)?)? {
        v_said = x5;
        v_text = if rt::isa(&v_said, &[B::dict]) { rt::get(&v_said, rt::k(K + 5 /* user */))? } else { V::None };
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&self::is_dying_now(&[v_text.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_dying_in_the_chat: rt::Sig = rt::Sig { name: "dying_in_the_chat", params: &["memory", "turns"], positional: 2, vararg: false, kwarg: false };

/// True when the one dying is an animal, so the vet has the timeline and not a hospice.
pub fn _a_pet_of_ours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    if rt::is_none(&v_words) {
        v_words = self::words_of(&[v_line.clone()])?;
    }
    v_said = rt::b(B::set, &[v_words.clone()], &[])?;
    return Ok(V::Bool((rt::meets(&v_said, &rt::g(n::G_PET_WORDS))? && !rt::meets(&v_said, &rt::g(n::G_HUMAN_WORDS))?)));
}
static SIG__a_pet_of_ours: rt::Sig = rt::Sig { name: "_a_pet_of_ours", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the treatment has run out or the days are counted.
///
/// These are the sentences somebody's dying arrives in, and none of them has a death word in it:
/// "the doctor said theres nothing more they can do", "the vet says theres not much more they can
/// do", "theyve stopped mums chemo", "the hospital said theres nothing else they can try", "the
/// consultant said its a matter of time", "my dad has weeks left". The reader above knew "dying",
/// "terminal" and "hospice" and answered all of them as small talk.
///
/// The who is what keeps the reading honest: a give-up is about somebody dying when a doctor, a
/// vet or a hospital says it, while the council, the mechanic and the bank say the same sentence
/// about a noise, a car and a loan and each has an entry that answers it.
pub fn _the_end_is_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_somebody = V::Undef;
    if rt::is_none(&v_words) {
        v_words = self::words_of(&[v_tight.clone()])?;
    }
    v_who = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CARE_WHO), "search", &[v_tight.clone()], &[])?));
    if (rt::truthy(&v_who) && (rt::truthy(&rt::method(&rt::g(n::G_NOTHING_MORE_TO_DO), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TREATMENT_STOPPED), "search", &[v_tight.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKING), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SERIOUS_CARE), "search", &[v_tight.clone()], &[])?)))) {
        if (!rt::truthy(&rt::method(&rt::g(n::G_NOTHING_MORE_TO_DO), "search", &[v_tight.clone()], &[])?) || rt::truthy(&self::_the_give_up_is_about_somebody(&[v_tight.clone(), v_words.clone(), V::Bool(false)])?)) {
            return Ok(V::Bool(true));
        }
    }
    if rt::truthy(&self::_the_give_up_without_a_care_word(&[v_tight.clone(), v_who.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MEDICATION_STOPPED), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SERIOUS_CARE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::says_the_last_drug(&[v_tight.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_somebody = { let o10 = self::_has_person(&[v_words.clone()])?; if rt::truthy(&o10) { o10 } else { { let o9 = self::_has_pet(&[v_words.clone()])?; if rt::truthy(&o9) { o9 } else { { let o8 = V::Bool(rt::contains(&v_words, rt::k(K + 7 /* she */))?); if rt::truthy(&o8) { o8 } else { { let o7 = V::Bool(rt::contains(&v_words, rt::k(K + 6 /* he */))?); if rt::truthy(&o7) { o7 } else { V::Bool(rt::meets(&rt::g(n::G_HUMAN_WORDS), &rt::b(B::set, &[v_words.clone()], &[])?)?) } } } } } } } };
    if rt::truthy(&rt::method(&rt::g(n::G_FINAL_DAYS), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (!rt::truthy(&v_somebody) && !rt::truthy(&v_who)) {
        return Ok(self::_the_family_is_told(&[v_tight.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DAYS_LEFT), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_END), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COULD_BE_DAYS), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_END), "search", &[v_tight.clone()], &[])?)) {
        return Ok({ let o13 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_DAYS_WAIT_FOR), "search", &[v_tight.clone()], &[])?)); if !rt::truthy(&o13) { o13 } else { { let o12 = v_who.clone(); if rt::truthy(&o12) { o12 } else { { let o11 = self::_has_person(&[v_words.clone()])?; if rt::truthy(&o11) { o11 } else { self::_has_pet(&[v_words.clone()])? } } } } } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LAST_STAGES), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_GETTING_BETTER), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GIVEN_UP_ON), "search", &[v_tight.clone()], &[])?) && rt::truthy(&v_who)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PREPARE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&v_who) && !rt::truthy(&rt::method(&rt::g(n::G_PREPARE_OTHERWISE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OFF_LIFE_SUPPORT), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OFF_SUPPORT_WELL), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOSPICE_CARE), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOSPICE_JOB), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PALLIATIVE_ITSELF), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&self::asks_anything(&[v_tight.clone(), V::None])?) && !rt::truthy(&rt::method(&rt::g(n::G__WORKING_WITH_THE_DYING), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_end_is_near: rt::Sig = rt::Sig { name: "_the_end_is_near", params: &["tight", "words"], positional: 2, vararg: false, kwarg: false };

/// True for the give-up that names nobody but carries the specialist's word.
///
/// "theyve said its palliative now", "the consultant said the treatment isnt working anymore",
/// "the doctor said to prepare ourselves": the person is in the chat, not in the line, and the
/// other readings answered these as small talk. Only the words that are a death in every context
/// are here - a specialist or an oncologist, palliative care, hospice - so "my acne treatment isnt
/// working anymore" and "are you a consultant" stay where they were.
pub fn _the_family_is_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_serious = V::Undef;
    v_serious = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SERIOUS_CARE), "search", &[v_tight.clone()], &[])?));
    if (rt::truthy(&v_serious) && (rt::truthy(&rt::method(&rt::g(n::G_NOT_WORKING), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PREPARE), "search", &[v_tight.clone()], &[])?))) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_PREPARE_OTHERWISE), "search", &[v_tight.clone()], &[])?)));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PALLIATIVE_ITSELF), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&self::asks_anything(&[v_tight.clone(), V::None])?) && !rt::truthy(&rt::method(&rt::g(n::G__WORKING_WITH_THE_DYING), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COULD_BE_DAYS), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_TOLD_US), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_DAYS_WAIT_FOR), "search", &[v_tight.clone()], &[])?)));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OFF_LIFE_SUPPORT), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OFF_SUPPORT_WELL), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOSPICE_CARE), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOSPICE_JOB), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_family_is_told: rt::Sig = rt::Sig { name: "_the_family_is_told", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when a vet is the one who said it, so the animal's own pool answers.
pub fn _the_vet_said_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok({ let o14 = V::Bool((rt::contains(&rt::split(&v_tight)?, rt::k(K + 9 /* vet */))? || rt::contains(&rt::split(&v_tight)?, rt::k(K + 8 /* vets */))?)); if !rt::truthy(&o14) { o14 } else { V::Bool(!rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_HUMAN_WORDS))?) } });
}
static SIG__the_vet_said_it: rt::Sig = rt::Sig { name: "_the_vet_said_it", params: &["tight", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the doctor's giving up is about somebody, else False.
///
/// "The doctor said theres nothing more they can do" is the sentence this whole cluster is about.
/// "The doctor said theres nothing more they can do about my knee" is an orthopaedic
/// appointment, and the same words sit in front of a back, a hip, a shoulder and a pain. Nothing
/// before the verb separates them, so what the giving up names decides it:
///
/// - no object at all ("nothing more they can do") is the whole of somebody's care;
/// - an object that is a person ("for my mum", "about him") or their illness ("about the
///   cancer", "for the tumour") is the same news;
/// - an object that is a body part or a thing ("about my knee", "about the pain") is not, and the
///   line goes back to the ordinary answers, each of which has one.
///
/// Only the text after the verb is read, so the specialist in front of it ("the doctor said",
/// "the consultant said") cannot stand in for the person the giving up is about.
///
/// `third_person_only` is for the reading that has no care word at all to carry it (see
/// `_the_give_up_without_a_care_word`): there, "nothing more they can do for me" is the speaker
/// talking about themselves, which the care words already cover, and only somebody else counts.
pub fn _the_give_up_is_about_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_third_person_only = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_named_words = V::Undef;
    let mut v_last = V::Undef;
    v_named = rt::method(&rt::g(n::G_THE_GIVE_UP_NAMES), "search", &[v_tight.clone()], &[])?;
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(!rt::truthy(&v_third_person_only)));
    }
    v_subject = rt::method(&v_named, "group", &[V::Int(1)], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_SERIOUS_CARE), "search", &[v_subject.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_named_words = self::words_of(&[v_subject.clone()])?;
    if !rt::truthy(&v_named_words) {
        return Ok(V::Bool(!rt::truthy(&v_third_person_only)));
    }
    v_last = rt::index(&v_named_words, &V::Int(-1))?;
    if (rt::truthy(&v_third_person_only) && rt::contains(rt::k(K + 10), &v_last)?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o15 = V::Bool(rt::contains(&rt::g(n::G_PEOPLE_AFTER_A_GIVE_UP), &v_last)?); if rt::truthy(&o15) { o15 } else { self::_has_person(&[V::list(vec![v_last.clone()])])? } });
}
static SIG__the_give_up_is_about_somebody: rt::Sig = rt::Sig { name: "_the_give_up_is_about_somebody", params: &["tight", "words", "third_person_only"], positional: 3, vararg: false, kwarg: false };

/// True for the give-up that names a person but no doctor, else False.
///
/// "they said there is nothing more they can do for her" has the shape and the person but none of
/// the words `CARE_WHO` wants, so it stayed small talk while the same sentence with "the doctor"
/// in front of it was read. Somebody said it, and it is about a third person: that is the news.
/// "My boss said theres nothing more he can do for me" is the speaker's own job, which the care
/// words cover when it is care at all, and an institution saying it about a pupil or a tenant is
/// an institution's answer, so neither is here.
pub fn _the_give_up_without_a_care_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_who = a[1].clone();
    if (rt::truthy(&v_who) || !rt::truthy(&rt::method(&rt::g(n::G_NOTHING_MORE_TO_DO), "search", &[v_tight.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_SAID_IT), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CARE_GIVER), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_the_give_up_is_about_somebody(&[v_tight.clone(), V::None, V::Bool(true)])?);
}
static SIG__the_give_up_without_a_care_word: rt::Sig = rt::Sig { name: "_the_give_up_without_a_care_word", params: &["tight", "who"], positional: 2, vararg: false, kwarg: false };

/// True when the last answer was about the arrangements and what they cost.
pub fn _the_bill_was_the_last_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&{ let o18 = rt::get(&{ let o20 = v_memory.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o18) { o18 } else { V::list(vec![]) } })? {
    let v_t = x17;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l16.push(v_t.clone());
    }
l16 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::contains(&rt::g(n::G__NOT_A_BILL_THREAD), &rt::get(&v_last, rt::k(K + 11 /* module */))?)? {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o21 = rt::get(&v_last, rt::k(K + 12 /* bot */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__BILL_SUBJECT), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__BILL_MONEY), "search", &[v_said.clone()], &[])?))));
}
static SIG__the_bill_was_the_last_turn: rt::Sig = rt::Sig { name: "_the_bill_was_the_last_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when a death has been talked about in the last few turns of this conversation.
pub fn _loss_is_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_turns = V::Undef;
    v_record = rt::get(&{ let o23 = v_memory.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* loss */))?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o24 = rt::get(&{ let o26 = v_memory.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 14).clone() } };
    return Ok(V::Bool(rt::le(&rt::sub(&V::int(rt::len(&v_turns)?), &rt::b(B::int, &[{ let o27 = rt::get(&v_record, rt::k(K + 15 /* turn */))?; if rt::truthy(&o27) { o27 } else { V::Int(0) } }], &[])?)?, &rt::g(n::G_LOSS_STILL_THE_THREAD))?));
}
static SIG__loss_is_the_thread: rt::Sig = rt::Sig { name: "_loss_is_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The cost of the arrangements, asked on its own: the pool to answer with, or None.
///
/// Read before `is_practical_ask`, which stands the composer aside for every other practical
/// question inside a bereavement: a price question with no death in it is not one of those, and
/// the modules it was standing aside for had nothing about a funeral to say. A comparison of the
/// two ("is cremation cheaper than burial") has its own pool, because the answer is which of them
/// costs less rather than where the money goes.
pub fn arrangement_cost_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tight = a[1].clone();
    let mut v_memory = a[2].clone();
    v_tight = if rt::is_none(&v_tight) { self::_tight(&[v_line.clone()])? } else { v_tight.clone() };
    if (rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_COST_ELSE), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__DEATH_IN_LINE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PRONOUN_MONEY_ASK), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_the_bill_was_the_last_turn(&[v_memory.clone()])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_COST_COMPARE), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK), "search", &[v_tight.clone()], &[])?)) {
            return Ok(rt::g(n::G_FUNERAL_COST_COMPARE_REPLIES));
        }
        return Ok(rt::g(n::G_FUNERAL_HELP_REPLIES));
    }
    if rt::truthy(&self::_loss_is_the_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_COST), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_HELP), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::asks_anything(&[v_line.clone(), v_tight.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_QUIETER_ASK), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_COST_COMPARE), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_HELP), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_ESTATE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_FUNERAL_HELP_REPLIES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FUNERAL_COST_COMPARE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__BURIAL_SIDE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__CREMATION_SIDE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_FUNERAL_COST_COMPARE_REPLIES));
    }
    return Ok(V::None);
}
static SIG_arrangement_cost_pool: rt::Sig = rt::Sig { name: "arrangement_cost_pool", params: &["line", "tight", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line says somebody has been started on the drug that ends the treatment.
///
/// "they put my dad on morphine", "they started my mum on morphine", "she is on a syringe
/// driver now": the cure has stopped, the comfort has started, and it is the sentence a family
/// hears in the room. The person's own painkiller is not that news ("im on morphine for my
/// back", "i was put on morphine after my op"), so the first person switches it off.
pub fn says_the_last_drug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_ON_THE_LAST_DRUG), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_SELF_ON_THE_DRUG), "search", &[v_tight.clone()], &[])?)));
}
static SIG_says_the_last_drug: rt::Sig = rt::Sig { name: "says_the_last_drug", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when the pets entry is the answer to what the line asks.
///
/// The entry knows one thing: what happens to the body, and that the vet can arrange it, so it
/// keeps the turn only for a line that asks about the body - "can we bury him at home", "what do
/// i do with his bed". A line that asks something else is a person the card has no answer for:
/// "my dog died, when should i get another one" got the cremation paragraph, and "our hamster
/// died, is it my fault" got a paw print. The condolence answers those.
///
/// A line that asks nothing at all is not this reading's business either: `bot/modules/loss.py`
/// asks `asks_for_a_decision` first, so a bare "my dog died" is met rather than carded, and this
/// only decides which asks the card answers. It reads the ask itself (`ASK_BARE` is the shape
/// with no wh-word and no modal, "is it my fault"), so it is not standing on that call.
pub fn asks_about_the_remains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tight = a[1].clone();
    v_line = rt::str(&{ let o28 = v_line.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } });
    v_tight = if rt::is_none(&v_tight) { self::_tight(&[v_line.clone()])? } else { v_tight.clone() };
    if !rt::truthy(&rt::method(&rt::g(n::G_PET_ARRANGEMENT), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&self::asks_anything(&[v_line.clone(), v_tight.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_WE), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_TAIL), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_BARE), "search", &[v_tight.clone()], &[])?))));
}
static SIG_asks_about_the_remains: rt::Sig = rt::Sig { name: "asks_about_the_remains", params: &["line", "tight"], positional: 2, vararg: false, kwarg: false };

/// True when the death in the line is a pet's, so the pets entry is the answer to it.
///
/// "we had to put our cat down yesterday" and "my dog died last night" are that entry's lines.
/// "my aunt died and her dog needs a home" is a person's death with a live dog in the next
/// clause, and the cremation card is not the answer to that. Read clause by clause, and reuse
/// this file's reading of a death so "dead birds" and "put my cat to sleep at night" stay out.
///
/// A death still to come is not a death (`NOT_YET`): the dog is alive on the day before.
pub fn a_pet_died(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(&rt::lower(&rt::str(&{ let o29 = v_line.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_YET), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PUTTING_REGRETTED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l31: for x30 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[v_text.clone()], &[])?)? {
        v_clause = x30;
        if !rt::truthy(&rt::method(&rt::g(n::G_OWN_PET), "search", &[v_clause.clone()], &[])?) {
            continue 'l31;
        }
        v_words = self::_plain(&[v_clause.clone()])?;
        if (rt::truthy(&v_words) && rt::truthy(&self::reads_as_loss(&[v_clause.clone(), v_words.clone(), V::Bool(false)])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_pet_died: rt::Sig = rt::Sig { name: "a_pet_died", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about the paperwork or the money a death leaves behind.
///
/// Read on the words of the administration themselves, not on the shape of the ask: "is the
/// cremation expensive" and "my dad died last week how long does probate take" are the funeral
/// and the probate entries' lines, while "is it normal to still cry" is about the person and
/// belongs to the condolence.
pub fn asks_the_administration(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o32 = v_line.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ADMINISTRATION), "search", &[v_text.clone()], &[])?)));
}
static SIG_asks_the_administration: rt::Sig = rt::Sig { name: "asks_the_administration", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The pieces of paperwork a line or a reply names, as plain keys.
pub fn administration_keys(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lowered = V::Undef;
    v_lowered = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(rt::freeze({ let mut t34 = rt::Set::default();
    for x35 in rt::iter(&rt::g(n::G_ADMINISTRATION_KEYS))? {
    let u36 = rt::unpack(&x35, 2)?;
    let v_key = u36[0].clone();
    let v_pattern = u36[1].clone();
    if !rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_lowered.clone()], &[])?) { continue; }
    let y34 = v_key.clone();
    rt::set_put(&mut t34, y34)?;
    }
t34 }));
}
static SIG_administration_keys: rt::Sig = rt::Sig { name: "administration_keys", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the reply answers the paperwork the line named, not merely the right shape.
///
/// Three things have to hold, and each of them was a real turn: the reply has to name the same
/// piece of paperwork the line named ("what do i bring to the funeral" was answered with the
/// wake food list, which names none), it has to say whose paperwork it is ("i have to sort out
/// her pension" was answered with a card about paying into your own), and it must not be a
/// definition of the word ("what do i do about her will" got what a will is).
pub fn is_about_the_paperwork(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_text = V::Undef;
    if !rt::meets(&self::administration_keys(&[v_line.clone()])?, &self::administration_keys(&[v_reply.clone()])?)? {
        return Ok(V::Bool(false));
    }
    v_text = rt::str(&{ let o37 = v_reply.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G_DEFINES), "match", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_THE_DEATH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_is_about_the_paperwork: rt::Sig = rt::Sig { name: "is_about_the_paperwork", params: &["reply", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the "get through" ask is about something that has an answer of its own.
///
/// The pool belongs to the loss: a pronoun, a bare day or week, a date, a ceremony. Anything
/// else in the object names a thing with its own subject - night shifts, the rota, a driving
/// test, the exam period, the paperwork - and the entry that knows that thing is the answer.
pub fn _a_thing_of_its_own_to_get_through(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::method(&rt::g(n::G_GET_THROUGH_OBJECT), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l39: for x38 in rt::iter(&self::words_of(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?)? {
        v_word = x38;
        if (rt::contains(&rt::g(n::G_GET_THROUGH_FILLER), &v_word)? || rt::contains(&rt::g(n::G_GET_THROUGH_THE_LOSS), &v_word)?) {
            continue 'l39;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_of_its_own_to_get_through: rt::Sig = rt::Sig { name: "_a_thing_of_its_own_to_get_through", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to do now, not how the person feels.
///
/// "my dog died" and "we had to put our cat down yesterday" say the thing and ask for nothing:
/// the card's "nothing has to be decided today, the vet can arrange cremation" is colder than
/// a sympathy on that day. "my rabbit died, do we need to bury it deep" and "what do i do with
/// her bed" do ask, and the pets entry is the only thing that knows.
pub fn asks_for_a_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o40 = v_line.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PRACTICAL_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG_asks_for_a_decision: rt::Sig = rt::Sig { name: "asks_for_a_decision", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a feeling word in the line is about the body, not about the person.
pub fn feeling_about_the_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BODY_FEELING), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o41 = v_line.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_feeling_about_the_body: rt::Sig = rt::Sig { name: "feeling_about_the_body", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line talks about the person's own feelings, so sympathy beats the card.
///
/// "my cat died and i keep crying" is not a question about cremation; "we had to put our cat
/// down yesterday" is, and the pets entry earns that turn. The loss module reads this before it
/// lets another candidate keep the turn (`DEFERS_TO`).
pub fn names_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o42 = v_line.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OWN_STATE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ABSENCE), "search", &[v_text.clone()], &[])?))));
}
static SIG_names_a_feeling: rt::Sig = rt::Sig { name: "names_a_feeling", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a reply says the sad thing in its own words, so an entry that does can speak.
///
/// Public because the loss module hands it to the arbiter as `DEFERS_TO`: a topic entry that
/// already acknowledges the death (the pets entry, with cremation and a paw print) is a better
/// answer than a generic sympathy, so the arbiter lets it keep the turn.
pub fn acknowledges(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ACKNOWLEDGE), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o43 = v_reply.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_acknowledges: rt::Sig = rt::Sig { name: "acknowledges", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True for a line asking when the funeral is, rather than whether to go.
pub fn _when_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "search", &[v_tight.clone()], &[])?)));
}
static SIG__when_asked: rt::Sig = rt::Sig { name: "_when_asked", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about a part of the service, not whether to be at it.
///
/// "what song should i play at my dads funeral", "what reading should i do at mums funeral",
/// "should we have flowers at the funeral" and "should i take my kids to my mums funeral" all
/// reached the funeral card ("If you can make it, go"), which is about turning up. The music,
/// the readings, the flowers, the length and whether the children come are each a knowledge
/// row, and the person asking is often the one arranging the day. A line asking what to *say*
/// stays here: the words for a funeral are this file's.
pub fn a_part_of_the_day_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_PART_OF_THE_DAY), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_SAY_THE_WORDS), "search", &[v_tight.clone()], &[])?)));
}
static SIG_a_part_of_the_day_asked: rt::Sig = rt::Sig { name: "a_part_of_the_day_asked", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// Whether the question is about the feeling rather than about the death or the day.
pub fn _asks_about_the_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_THE_FEELING), "search", &[v_tight.clone()], &[])?)));
}
static SIG__asks_about_the_feeling: rt::Sig = rt::Sig { name: "_asks_about_the_feeling", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// The feeling the line names, if it names one of ours, else "".
pub fn _feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_word = V::Undef;
    'l45: for x44 in rt::iter(&rt::split(&v_tight)?)? {
        v_word = x44;
        if rt::contains(&rt::g(n::G_FEELING_WORDS), &v_word)? {
            return Ok(rt::index(&rt::g(n::G_FEELING_WORDS), &v_word)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__feeling: rt::Sig = rt::Sig { name: "_feeling", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when the line says only how long it has been, inside a bereavement chat.
///
/// "its been a year", "six months now", "nearly two years". The span has to be there, the line
/// has to be short, and it must not name anything else with a length in it - a job, a course, a
/// habit - because those are their own subjects even three lines after a death.
pub fn _how_long_since(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_span = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::truthy(&v_tight) || rt::gt(&V::int(rt::len(&rt::split(&v_tight)?)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASK_FORM), "search", &[v_tight.clone()], &[])?) || rt::contains(&v_tight, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SPAN_ELSEWHERE), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_span = rt::method(&rt::g(n::G_A_SPAN), "search", &[v_tight.clone()], &[])?;
    if !rt::truthy(&v_span) {
        v_span = rt::method(&rt::g(n::G_A_SPAN_NO_NUMBER), "search", &[v_tight.clone()], &[])?;
    }
    if !rt::truthy(&v_span) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::strip(&rt::add(&rt::add(&rt::slice(&v_tight, &V::None, &rt::method(&v_span, "start", &[], &[])?, &V::None)?, rt::k(K + 3 /*   */))?, &rt::slice(&v_tight, &rt::method(&v_span, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    if rt::gt(&rt::add(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(2))?, &V::Int(6))? {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_SPAN_LEAD), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SPAN_TAIL), "search", &[v_rest.clone()], &[])?) || rt::le(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(2))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__how_long_since: rt::Sig = rt::Sig { name: "_how_long_since", params: &["tight", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line says they miss a person or a pet, without saying that anyone died.
pub fn _missing_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_noun = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_named = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_MISS_VERB), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASK_AT_START), "match", &[v_text.clone()], &[])?) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_noun = rt::method(&rt::g(n::G_MISS_NOUN), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_noun) && rt::truthy(&rt::method(&rt::g(n::G_MISS_NOT_BETWEEN), "search", &[rt::method(&v_noun, "group", &[V::Int(0)], &[])?], &[])?)) {
        v_noun = V::None;
    }
    if !(rt::truthy(&v_noun) || rt::truthy(&rt::method(&rt::g(n::G_MISS_PRONOUN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MISS_NOT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = { let o46 = v_noun.clone(); if rt::truthy(&o46) { o46 } else { rt::method(&rt::g(n::G_MISS_PRONOUN), "search", &[v_text.clone()], &[])? } };
    if (rt::truthy(&v_noun) && !rt::truthy(&rt::method(&rt::g(n::G_MISS_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        v_rest = rt::strip(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
        v_animal = V::Bool(rt::contains(&rt::g(n::G_MISS_ANIMALS), &rt::lower(&rt::index(&rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, &V::Int(-1))?)?)?);
        v_named = rt::b(B::re_match, &[rt::k(K + 19 /* ([A-Za-z]+)([.!?]?)(.*)$ */).clone(), v_rest.clone()], &[])?;
        if !(rt::truthy(&v_animal) && rt::truthy(&v_named) && !rt::contains(&rt::g(n::G_MISS_ANIMAL_NOUNS), &rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)? && rt::truthy(&rt::method(&rt::g(n::G_MISS_TAIL), "match", &[rt::method(&v_named, "group", &[V::Int(3)], &[])?], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__missing_someone: rt::Sig = rt::Sig { name: "_missing_someone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about a feeling itself and names nothing else to be about.
///
/// Main has a reader of its own called `_asks_about_the_feeling(tight)` a few hundred lines up,
/// and its call site passes one argument: a second function of the same name here does not
/// replace that call, it breaks it - the later definition wins and the call raises a TypeError
/// that the module's own `except` swallows, so the loss stands down for every line that reaches
/// it. Hence the different name.
///
/// The person can be named and it is still the feeling: "i feel guilty about her" asks about the
/// guilt, and the answer to it is the same one the line gets standing alone. What ends it is a
/// deed or a thing in the line - "i feel guilty about shouting at her" is about the shouting.
pub fn _a_question_about_the_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_FEELING_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&v_words, &rt::g(n::G_FEELING_STATES))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::sub(&rt::sub(&v_words, &rt::g(n::G_FEELING_STATES))?, &rt::g(n::G_FEELING_ONLY_WORDS))?, &rt::g(n::G_FEELING_PERSON_WORDS))?)));
}
static SIG__a_question_about_the_feeling: rt::Sig = rt::Sig { name: "_a_question_about_the_feeling", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line puts a question, whatever its punctuation.
///
/// `QUESTION` is the grief shapes ("is it normal", "why do i"); this is the ordinary ask that no
/// pool here answers: "should i still set a place for him", "do i keep the bowls out".
pub fn _an_ask_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_ASK_AT_START), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20).clone(), v_line.clone()], &[])?)));
}
static SIG__an_ask_in_the_line: rt::Sig = rt::Sig { name: "_an_ask_in_the_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The pool for the habit a line reports, or None.
///
/// It is asked only once a death is read in the line, because the habit alone is not a death:
/// "i still see my dad every sunday" and "the office feels so empty without my team" are
/// somebody alive and away, and the loss pool says the person is gone. `ABSENCE` stays where it
/// is for the same reason - inside a thread that already has the death. What this adds is the
/// line that carries both: "my dad died in march and i keep reaching for the phone to ring
/// him" is a death said again with the part they actually want to talk about, and the condolence
/// is the stock answer STYLE.md rules out.
pub fn _still_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_pool = V::Undef;
    if (rt::contains(&v_line, rt::k(K + 18 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_an_ask_in_the_line(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MISS_NOT), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_a_thing_of_theirs(&[v_words.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_only_the_proceedings(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?, v_words.clone()])?) {
        return Ok(V::None);
    }
    'l48: for x47 in rt::iter(&rt::g(n::G_HABIT_PATTERNS))? {
        let w49 = x47;
        let u49 = rt::unpack(&w49, 2)?;
        v_pattern = u49[0].clone();
        v_pool = u49[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_pool.clone());
        }
    }
    return Ok(V::None);
}
static SIG__still_here: rt::Sig = rt::Sig { name: "_still_here", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports one of the habits the pools above answer, whatever the pool.
pub fn _a_habit_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G_HABIT_PATTERNS))? {
    let u52 = rt::unpack(&x51, 2)?;
    let v_pattern = u52[0].clone();
    let v__pool = u52[1].clone();
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) { r50 = true; break 'g50; }
    }
r50 }));
}
static SIG__a_habit_in: rt::Sig = rt::Sig { name: "_a_habit_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how to explain a death to a child of the user's.
///
/// "i have to tell my boss my dad died" is not this: the person being told is not a child.
/// Neither is "how do i tell people about my son", where the child is who died rather than who
/// has to be told.
pub fn _telling_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_between = V::Undef;
    v_found = rt::method(&rt::g(n::G_TELL_CHILD), "search", &[v_tight.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_YEAR_OLD), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21 /* \\b(?:tell|explain)\\w*\\b */).clone(), v_tight.clone()], &[])?))));
    }
    v_between = { let o53 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o53) { o53 } else { rt::k(K + 0 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22 /* \\b(?:about|of|people|everyone|office|work|boss)\\b */).clone(), v_between.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__telling_a_child: rt::Sig = rt::Sig { name: "_telling_a_child", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a day that matters and someone who is not there for it.
///
/// Strong evidence, enough on its own: the age someone would have been ("my mum would have been
/// 70 this week", "he would have been 60 next month"), and an occasion with the missing person
/// in it ("the first christmas without my dad"). An age in the conditional is only a person if
/// the line names one, so "the cake would have been 20 minutes" is left alone.
/// Weak evidence, only enough once the chat is already about a loss (`known`): the tradition
/// ("we always did a lunch for her birthday, what do i do instead") and the question about
/// keeping it going ("should i still do a cake"). A line on its own that says only "my sisters
/// birthday is coming up and i dont know what to do" is a question about a present, and must not
/// be read as a bereavement.
pub fn marks_a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_raw = V::Undef;
    let mut v_words = V::Undef;
    let mut v_tight = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_day_named = V::Undef;
    if rt::isa(&v_text, &[B::str]) {
        v_raw = rt::method(rt::k(K + 3 /*   */), "join", &[self::_plain(&[v_text.clone()])?], &[])?;
        v_words = rt::split(&v_raw)?;
    } else {
        v_words = rt::b(B::list, &[{ let o54 = v_text.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 14).clone() } }], &[])?;
        v_raw = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?;
    }
    v_tight = rt::join(rt::k(K + 3 /*   */), { let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&v_words)? {
    let v_word = x56;
    if !!rt::contains(&rt::g(n::G_FILLERS), &v_word)? { continue; }
    l55.push(v_word.clone());
    }
l55 })?;
    v_subject = { let o57 = self::_has_person(&[v_words.clone()])?; if rt::truthy(&o57) { o57 } else { V::Bool(rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PRONOUN))?) } };
    if rt::truthy(&rt::method(&rt::g(n::G_WOULD_HAVE), "search", &[v_tight.clone()], &[])?) {
        return Ok(v_subject.clone());
    }
    v_day_named = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DAY_THING), "search", &[v_raw.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OCCASION), "search", &[v_tight.clone()], &[])?) || rt::truthy(&self::_has_person(&[v_words.clone()])?)));
    if (rt::truthy(&v_known) && ((rt::truthy(&rt::method(&rt::g(n::G_TRADITION), "search", &[v_tight.clone()], &[])?) && rt::truthy(&v_day_named)) || (rt::truthy(&rt::method(&rt::g(n::G_STILL_KEEP), "search", &[v_raw.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_DAY_THING), "search", &[v_raw.clone()], &[])?)) || (rt::truthy(&rt::method(&rt::g(n::G_DAY_QUESTION), "search", &[v_tight.clone()], &[])?) && rt::truthy(&v_day_named)))) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_OCCASION), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WITHOUT), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_marks_a_day: rt::Sig = rt::Sig { name: "marks_a_day", params: &["text", "known"], positional: 2, vararg: false, kwarg: false };

/// True when the line about the day also asks what to do about it.
///
/// "we always did a lunch for her birthday, i don't know what to do instead" asks; "my mum would
/// have been 70 this week" does not, however much the day is on their mind.
pub fn asks_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_raw = V::Undef;
    let mut v_words = V::Undef;
    if rt::isa(&v_text, &[B::str]) {
        v_raw = rt::method(rt::k(K + 3 /*   */), "join", &[self::_plain(&[v_text.clone()])?], &[])?;
        v_words = rt::split(&v_raw)?;
    } else {
        v_words = rt::b(B::list, &[{ let o58 = v_text.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 14).clone() } }], &[])?;
        v_raw = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?;
    }
    if rt::contains(&rt::str(&{ let o59 = v_text.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 18 /* ? */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_THE_DAY), "search", &[v_raw.clone()], &[])?)));
}
static SIG_asks_what_to_do: rt::Sig = rt::Sig { name: "asks_what_to_do", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line as words: lower case, apostrophes and punctuation flattened.
pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(&rt::lower(&rt::str(&{ let o60 = v_text.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?;
    return Ok(V::list({ let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x62;
    l61.push(rt::method(&v_word, "strip", &[rt::k(K + 23 /* .,!?;:\"'() */).clone()], &[])?);
    }
l61 }));
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about the person talking, not about the pub or the boss.
pub fn _about_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::strip(&{ let o63 = v_line.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&v_text, "startswith", &[rt::g(n::G_SELF_OPENERS)], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::split(&v_text)?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "my") && rt::contains(&rt::g(n::G_SELF_NOUNS), &rt::method(&rt::index(&v_words, &V::Int(1))?, "strip", &[rt::k(K + 24 /* ,.!? */).clone()], &[])?)?)));
}
static SIG__about_them: rt::Sig = rt::Sig { name: "_about_them", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a family member as its subject: "my mum isnt coping".
pub fn _about_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 26), &rt::index(&v_words, &V::Int(0))?)? && { let mut r66 = false;
    'g66: for x67 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::Int(3), &V::None)?)? {
    let v_word = x67;
    if rt::contains(&rt::g(n::G_FAMILY), &rt::method(&v_word, "strip", &[rt::k(K + 24 /* ,.!? */).clone()], &[])?)? { r66 = true; break 'g66; }
    }
r66 })));
}
static SIG__about_family: rt::Sig = rt::Sig { name: "_about_family", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The person's own state: "can't sleep", "so tired", "the mornings are hard" - but not
/// "i lost my keys this morning".
pub fn _own_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l69: for x68 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w70 = x68;
        let u70 = rt::unpack(&w70, 2)?;
        v_index = u70[0].clone();
        v_word = u70[1].clone();
        if (rt::contains(&rt::g(n::G_GRIEF_SELF), &v_word)? && !(rt::truthy(&v_index) && rt::contains(&rt::g(n::G_WHEN_WORDS), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__own_state: rt::Sig = rt::Sig { name: "_own_state", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a state word in the line describes the person, not a thing they named.
///
/// "i feel so bad", "it was really hard", "the mornings are hard" are the person's own state.
/// "i have a bad cough", "my boss is hard work" are a subject with an answer of its own: the
/// state word there only describes that thing, so the line is not the bereavement.
pub fn _state_describes_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l72: for x71 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w73 = x71;
        let u73 = rt::unpack(&w73, 2)?;
        v_index = u73[0].clone();
        v_word = u73[1].clone();
        if (rt::contains(&rt::g(n::G_GRIEF_SELF), &v_word)? && (rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? || rt::contains(&rt::g(n::G_STATE_TAIL), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__state_describes_them: rt::Sig = rt::Sig { name: "_state_describes_them", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what the loss is doing to the person's own body or appetite.
pub fn _the_body_is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_QUANTITY), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NORMAL_TO_FEEL), "match", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_THEMSELVES), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_NORMAL), "match", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::tuple, &[v_words.clone()], &[])?;
    'l75: for x74 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w76 = x74;
        let u76 = rt::unpack(&w76, 2)?;
        v_index = u76[0].clone();
        v_word = u76[1].clone();
        if (rt::contains(&rt::g(n::G_BODY_STATE), &v_word)? && (rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? || rt::contains(&rt::g(n::G_STATE_TAIL), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_body_is_theirs: rt::Sig = rt::Sig { name: "_the_body_is_theirs", params: &["tight", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports the person's own body in a way that has a practical answer.
///
/// "i cant sleep", "i keep waking at 3", "i have no appetite", "i cant face food": sleep and
/// food have entries, and a turn into a bereavement they are the better answer. "how much water
/// should i drink" is a quantity asked about water, so it does not count.
pub fn _a_body_with_its_own_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_QUANTITY), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_THEMSELVES), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r77 = false;
    'g77: for x78 in rt::iter(&v_words)? {
    let v_word = x78;
    if rt::contains(&rt::g(n::G_BODY_ANSWER), &v_word)? { r77 = true; break 'g77; }
    }
r77 }));
}
static SIG__a_body_with_its_own_answer: rt::Sig = rt::Sig { name: "_a_body_with_its_own_answer", params: &["tight", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the reader gave the line a subject of its own to be answered.
///
/// `_own_subject` with the measure topics taken out: "how long does this go on for" is read as
/// maths and numbers, and a length asked about the loss is still the loss.
pub fn _names_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topics = a[0].clone();
    if (!rt::isa(&v_topics, &[B::list, B::tuple]) || !rt::truthy(&v_topics)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::sub(&rt::sub(&rt::b(B::set, &[v_topics.clone()], &[])?, &rt::g(n::G_THREAD_TOPICS))?, &rt::g(n::G_MEASURE_TOPICS))?)));
}
static SIG__names_a_subject: rt::Sig = rt::Sig { name: "_names_a_subject", params: &["topics"], positional: 1, vararg: false, kwarg: false };

/// True when the reader gave the line a subject that has an answer of its own.
///
/// A cough, a bad back, a broken boiler, a lost job: the line names something the bot knows
/// about, and a bereavement chat does not stop it being that. Only the topics that are the
/// bereavement itself, or fillers, leave the thread where it is.
pub fn _own_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topics = a[0].clone();
    if (!rt::isa(&v_topics, &[B::list, B::tuple]) || !rt::truthy(&v_topics)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::sub(&rt::b(B::set, &[v_topics.clone()], &[])?, &rt::g(n::G_THREAD_TOPICS))?)));
}
static SIG__own_subject: rt::Sig = rt::Sig { name: "_own_subject", params: &["topics"], positional: 1, vararg: false, kwarg: false };

/// Whether the line adds something new about the person rather than the missing said again.
///
/// "i miss my nan" then "she taught me to bake" is a friend's cue: the detail is the thing to
/// answer, and the store's own line - "She taught you to bake. That is a lot to carry on top of
/// how you feel" - beats the company pool, which would say the same warm thing to any line at
/// all. "i miss my mum" then "i keep expecting her to call" is the missing again with nothing
/// new in it, and that one is the pool's. "she died two years ago" opens on her as well, and the
/// death modules have their own answer for it, so the thread stands aside for that too.
pub fn _hands_over_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THEM_OPENS), "match", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_MISSING_SAID_AGAIN), "search", &[v_tight.clone()], &[])?))));
}
static SIG__hands_over_a_detail: rt::Sig = rt::Sig { name: "_hands_over_a_detail", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// The pool behind the bot's last line, when that line was the what-to-say advice.
///
/// "what do i say to my friend" then "its a workmate, i barely know him" is the same question
/// about what to say, not the person's own bereavement, so the advice continues.
pub fn _thread_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l79: Vec<V> = Vec::new();
    for x80 in rt::iter(&{ let o81 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o81) { o81 } else { V::list(vec![]) } })? {
    let v_t = x80;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l79.push(v_t.clone());
    }
l79 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::str(&{ let o82 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 12 /* bot */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_SAY_REPLIES), &v_last)? {
        return Ok(rt::g(n::G_SAY_REPLIES));
    }
    if rt::contains(&rt::g(n::G_MISS_REPLIES), &v_last)? {
        return Ok(rt::g(n::G_MISS_REPLIES));
    }
    return Ok(V::None);
}
static SIG__thread_pool: rt::Sig = rt::Sig { name: "_thread_pool", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line with the contractions spelled out, so "my mum's dying" matches "my mum is dying".
///
/// People write the contraction and often drop the apostrophe - "my mum's dying", "my dads
/// dying", "my nan's in a hospice" - and both readers wanted the copula spelled out, so those
/// lines were answered as if nobody were dying.
pub fn _spoken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_spell = V::Undef;
    v_spell = { static SIG: rt::Sig = rt::Sig { name: "spell", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_base = V::Undef;
    v_base = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if (rt::contains(&rt::g(n::G__CAN_BE_DYING), &v_base)? && !rt::contains(&rt::g(n::G__NOT_A_CONTRACTION), &rt::add(&v_base, rt::k(K + 27 /* s */))?)?) {
        return Ok(rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 28 /*  is  */))?);
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
}) };
    return Ok(rt::method(&rt::g(n::G__CONTRACTED), "sub", &[v_spell.clone(), v_text.clone()], &[])?);
}
static SIG__spoken: rt::Sig = rt::Sig { name: "_spoken", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line without filler words, for phrase matching: "what do I even say" is "what do
/// I say".
pub fn _tight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::join(rt::k(K + 3 /*   */), { let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&self::_plain(&[v_text.clone()])?)? {
    let v_word = x84;
    if !!rt::contains(&rt::g(n::G_FILLERS), &v_word)? { continue; }
    l83.push(v_word.clone());
    }
l83 })?);
}
static SIG__tight: rt::Sig = rt::Sig { name: "_tight", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word after the person is one of their things rather than a place or a time.
///
/// "i lost my carer badge", "i lost my nurse notes", "i lost my mums keys": the person is the
/// qualifier and the thing after them is what went missing.
pub fn _their_thing_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = rt::split(&rt::slice(&v_clean, &v_start, &V::None, &V::None)?)?;
    return Ok(V::Bool((rt::truthy(&v_rest) && rt::contains(&rt::bit_or(&rt::g(n::G_OBJECTS), &rt::g(n::G_THEIRS))?, &rt::index(&v_rest, &V::Int(0))?)?)));
}
static SIG__their_thing_after: rt::Sig = rt::Sig { name: "_their_thing_after", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a person who is not the role word a thing has borrowed.
///
/// "the drain cleaner died" is a blocked pipe; "my mum thinks the drain cleaner died" is still
/// about the pipe, but "my mum died and the drain cleaner is in the cupboard" has a person in it
/// and keeps the death reading.
pub fn _another_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = a[1].clone();
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::sub(&rt::g(n::G_HUMAN_WORDS), &rt::g(n::G_TWO_WAY_ROLES))?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROLE_PHRASE), "search", &[v_clean.clone()], &[])?)));
}
static SIG__another_person: rt::Sig = rt::Sig { name: "_another_person", params: &["words", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when a person word is only the qualifier of one of their things.
///
/// "my carer badge", "my nurse notes", "my carer allowance letter": the thing after the person
/// is what the line is about, and the person is whose it is. Read as a person, a badge that has
/// stopped got a condolence.
pub fn _a_thing_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_others = V::Undef;
    'l86: for x85 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w87 = x85;
        let u87 = rt::unpack(&w87, 2)?;
        v_index = u87[0].clone();
        v_word = u87[1].clone();
        if (rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? || !rt::contains(&rt::bit_or(&rt::g(n::G_OBJECTS), &rt::g(n::G_THEIRS))?, &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?) {
            continue 'l86;
        }
        v_stem = if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 29 /* 's */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? } else { if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 27 /* s */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() } };
        if (!rt::contains(&rt::g(n::G_PEOPLE), &v_word)? && !rt::contains(&rt::g(n::G_PEOPLE), &v_stem)?) {
            continue 'l86;
        }
        v_others = V::list({ let mut l88: Vec<V> = Vec::new();
        for x89 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let u90 = rt::unpack(&x89, 2)?;
        let v_place = u90[0].clone();
        let v_other = u90[1].clone();
        if !(!rt::eq(&v_place, &v_index) && (rt::contains(&rt::g(n::G_PEOPLE), &v_other)? || (rt::gt(&V::int(rt::len(&v_other)?), &V::Int(2))? && rt::truthy(&rt::method(&v_other, "endswith", &[rt::k(K + 27 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_PEOPLE), &rt::slice(&v_other, &V::None, &V::Int(-1), &V::None)?)?))) { continue; }
        l88.push(v_other.clone());
        }
l88 });
        if !rt::truthy(&v_others) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_of_theirs: rt::Sig = rt::Sig { name: "_a_thing_of_theirs", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a person a death can be said about with two words.
///
/// "my home help died" and "my night carer died" name nobody word by word: "help" is the commonest
/// verb in the language and "night" is a time of day. The whole phrase is the person, so it is read
/// as one.
pub fn _a_role_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROLE_PHRASE), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_role_phrase: rt::Sig = rt::Sig { name: "_a_role_phrase", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a person or a pet is named, in any form people type it.
///
/// "my mum's birthday", "my mums anniversary" and "my sisters wedding" are the same person as
/// "my mum", "my sister": a possessive and a plural are how the line says whose day it is, and
/// without them the day went unread.
pub fn _has_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_index = V::Undef;
    'l92: for x91 in rt::iter(&v_words)? {
        v_word = x91;
        if rt::contains(&rt::g(n::G_PEOPLE), &v_word)? {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 29 /* 's */).clone()], &[])?) && rt::contains(&rt::g(n::G_PEOPLE), &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 27 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_PEOPLE), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    'l94: for x93 in rt::iter(&rt::g(n::G_PEOPLE_PHRASES))? {
        let w95 = x93;
        let u95 = rt::unpack(&w95, 2)?;
        v_first = u95[0].clone();
        v_second = u95[1].clone();
        'l97: for x96 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
            let w98 = x96;
            let u98 = rt::unpack(&w98, 2)?;
            v_index = u98[0].clone();
            v_word = u98[1].clone();
            if (rt::eq(&v_word, &v_first) && rt::eq(&rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?, &v_second)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(self::_a_role_phrase(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?])?);
}
static SIG__has_person: rt::Sig = rt::Sig { name: "_has_person", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the thing before "died"/"dead" is an object, not a person.
pub fn _object_died(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l100: for x99 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w101 = x99;
        let u101 = rt::unpack(&w101, 2)?;
        v_index = u101[0].clone();
        v_word = u101[1].clone();
        if (rt::contains(rt::k(K + 30), &v_word)? && rt::truthy(&v_index)) {
            if rt::contains(&rt::g(n::G_OBJECTS), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)? {
                return Ok(V::Bool(true));
            }
            if (rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_OBJECTS), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(2))?)?)? && rt::contains(rt::k(K + 31), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__object_died: rt::Sig = rt::Sig { name: "_object_died", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks where a thing was put, people and errands aside.
pub fn _where_i_put_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    'l103: for x102 in rt::iter(&rt::method(&rt::g(n::G_WHERE_I_PUT_IT), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x102;
        v_rest = rt::split(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_NOT_MISLAID), &rt::index(&v_rest, &V::Int(0))?)?) {
            if (rt::eq(&V::int(rt::len(&v_rest)?), &V::Int(1)) || rt::contains(&rt::g(n::G_NOT_A_THING_NEXT), &rt::index(&v_rest, &V::Int(1))?)?) {
                continue 'l103;
            }
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__where_i_put_it: rt::Sig = rt::Sig { name: "_where_i_put_it", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when they are shut out of their home or car: "im locked out, i lost my keys".
///
/// Kept apart from `lost_thing_to_find` because the answer is different in kind: a search is
/// no use to someone standing in the street, and the way back in is the urgent half. A digital
/// account ("locked out of my email") and the cat being shut out are not this.
pub fn locked_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_LOCKED_OUT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DOOR), "search", &[v_said.clone()], &[])?)));
}
static SIG_locked_out: rt::Sig = rt::Sig { name: "locked_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the thing they are shut out of is the car, which has its own way in.
pub fn locked_out_of_the_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CAR_LOCK_OUT), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?], &[])?)));
}
static SIG_locked_out_of_the_car: rt::Sig = rt::Sig { name: "locked_out_of_the_car", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the engine's repairs in it: "wheres my keys" reads as "where is my keys".
///
/// The patterns below match a line as it was typed, and people type "wheres", "weres",
/// "whers" and "where r" far more often than "where's". The understanding engine already knows
/// every one of those spellings, so the repairs are taken from it rather than listed again here:
/// a table of misspellings in a composer is a second copy of the engine's, and it lags it.
pub fn _readable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_read = V::Undef;
    let r104: Result<(), rt::Exc> = 't104: {
        v_read = rt::tr!('t104, crate::understanding::normalize::normalise(&[rt::str(&{ let o105 = v_text.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 0 /*  */).clone() } })]));
        Ok(())
    };
    if let Err(e104) = r104 {
        {
            return Ok(rt::str(&{ let o106 = v_text.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 0 /*  */).clone() } }));
        }
    }
    return Ok({ let o108 = rt::method(rt::k(K + 3 /*   */), "join", &[{ let o109 = rt::get(&v_read, rt::k(K + 32 /* norm */))?; if rt::truthy(&o109) { o109 } else { V::list(vec![]) } }], &[])?; if rt::truthy(&o108) { o108 } else { rt::str(&{ let o107 = v_text.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 0 /*  */).clone() } }) } });
}
static SIG__readable: rt::Sig = rt::Sig { name: "_readable", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is something mislaid and findable: "i lost my keys", "ive lost my bag".
///
/// Kept separate from `lost_a_thing`, which also reads a job, a match and a train of thought:
/// those are disappointments and idioms, and the answer to them is not "retrace your steps".
pub fn lost_thing_to_find(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[self::_readable(&[v_text.clone()])?])?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_LOST_THING_TO_FIND), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CANT_FIND_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHERE_IS_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&self::_where_i_put_it(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_WHERE_IS_THING_BARE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LEFT_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GONE_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEP_LOSING_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REMEMBER_NOT_WHERE), "search", &[v_said.clone()], &[])?))));
}
static SIG_lost_thing_to_find: rt::Sig = rt::Sig { name: "lost_thing_to_find", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the same thing goes missing again and again: "i keep losing my keys".
///
/// The answer to that is a habit rather than a search, so it gets its own pool.
pub fn keeps_losing_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_KEEP_LOSING_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEPT_GOING_MISSING), "search", &[v_said.clone()], &[])?))));
}
static SIG_keeps_losing_thing: rt::Sig = rt::Sig { name: "keeps_losing_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a thing that was being looked for has turned up.
///
/// Only worth a reply of its own when the last line was that search, so the caller checks
/// `lost_thing_to_find(`the previous line`)` as well.
pub fn found_what_was_lost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FOUND_WHAT_WAS_LOST), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?], &[])?)));
}
static SIG_found_what_was_lost: rt::Sig = rt::Sig { name: "found_what_was_lost", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a person was lost in an everyday place: "i lost my son at the park".
///
/// It reads the person the line lost, then looks for a place after it. Kept public because the
/// modules that answer a lost child or a lost parent need the same reading, and because it is
/// the guard that keeps the sympathy away from a panic.
pub fn lost_in_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_group = V::Undef;
    let mut v_found = V::Undef;
    let mut v_place = V::Undef;
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[self::words_of(&[v_text.clone()])?], &[])?;
    'l111: for x110 in rt::iter(&rt::g(n::G_LOST_FORMS))? {
        let w112 = x110;
        let u112 = rt::unpack(&w112, 2)?;
        v_pattern = u112[0].clone();
        v_group = u112[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if (!rt::truthy(&v_found) || !rt::contains(&rt::g(n::G_DEATHABLE), &rt::method(&v_found, "group", &[v_group.clone()], &[])?)?) {
            continue 'l111;
        }
        v_place = rt::method(&rt::g(n::G_LOST_IN_A_PLACE), "search", &[v_clean.clone(), rt::method(&v_found, "end", &[], &[])?], &[])?;
        return Ok(V::Bool((rt::truthy(&v_place) && rt::contains(&rt::g(n::G_PLACES), &rt::method(&v_place, "group", &[V::Int(1)], &[])?)?)));
    }
    return Ok(V::Bool(false));
}
static SIG_lost_in_a_place: rt::Sig = rt::Sig { name: "lost_in_a_place", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the relation is the weight rather than the person.
pub fn _shed_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SHED), "match", &[v_clean.clone(), v_start.clone()], &[])?)));
}
static SIG__shed_after: rt::Sig = rt::Sig { name: "_shed_after", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the verb a match begins at sits behind a frame that keeps it in the future.
///
/// The frame ends on the verb itself, so a match that starts before the frame's end is the verb
/// the frame is about: "i dont want to lose my mum" matches at "lose", four letters before the
/// frame ends.
pub fn _feared_not_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_frame = V::Undef;
    'l114: for x113 in rt::iter(&rt::method(&rt::g(n::G_FEARED_NOT_YET), "finditer", &[v_clean.clone()], &[])?)? {
        v_frame = x113;
        if (rt::le(&rt::method(&v_frame, "start", &[], &[])?, &v_start)? && { let c115_0 = V::Int(4); let c115_1 = rt::sub(&rt::method(&v_frame, "end", &[], &[])?, &v_start)?; rt::le(&c115_0, &c115_1)? && { let c115_2 = V::Int(6); rt::le(&c115_1, &c115_2)? } }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__feared_not_done: rt::Sig = rt::Sig { name: "_feared_not_done", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// True when an everyday place follows the person at *start*.
///
/// "losing my son at the park" is a mislaid child, not a bereavement, and the -ing form and the
/// noun form have to use the same list of places as "i lost my son at the park".
pub fn _lost_in_a_place_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_place = V::Undef;
    v_place = rt::method(&rt::g(n::G_LOST_IN_A_PLACE), "search", &[v_clean.clone(), v_start.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_place) && rt::contains(&rt::g(n::G_PLACES), &rt::method(&v_place, "group", &[V::Int(1)], &[])?)?)));
}
static SIG__lost_in_a_place_after: rt::Sig = rt::Sig { name: "_lost_in_a_place_after", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// What can die in this line. A mouse in a line about a computer cannot: "i lost my mouse"
/// is a bad afternoon with a mouse mat, not a bereavement, and it wants the search for a lost
/// thing rather than sympathy. "my pet mouse died" keeps the animal reading.
pub fn _can_die(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&crate::understanding::topics::is_a_machine_word(&[v_clean.clone()])?) {
        return Ok(rt::sub(&rt::g(n::G_DEATHABLE), &rt::g(n::G_MACHINE_ANIMALS))?);
    }
    return Ok(rt::g(n::G_DEATHABLE));
}
static SIG__can_die: rt::Sig = rt::Sig { name: "_can_die", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line says something was lost and it is not a person or a pet.
///
/// A follow-up to sympathy is read as still part of the loss, and a negative word is often all
/// that is in the line ("it was really hard"). "i lost my keys", "i lost my phone" and "i lost
/// the plot a bit today" are also negative and are not the loss: they belong to the modules
/// that know about keys and phones, or to no module at all.
pub fn lost_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_deathable = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_group = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_words = self::words_of(&[v_text.clone()])?;
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?;
    v_deathable = self::_can_die(&[v_clean.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 33 /* \\blost\\s+it\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l117: for x116 in rt::iter(&rt::g(n::G_LOST_FORMS))? {
        let w118 = x116;
        let u118 = rt::unpack(&w118, 2)?;
        v_pattern = u118[0].clone();
        v_group = u118[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l117;
        }
        v_thing = rt::method(&v_found, "group", &[v_group.clone()], &[])?;
        if (rt::contains(&v_deathable, &v_thing)? || rt::contains(&rt::g(n::G_LOST_SELF), &v_thing)?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 34 /* \\b(?:lost|losing|lose)\\s+the\\s+([a-z]+) */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_lost_a_thing: rt::Sig = rt::Sig { name: "lost_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line's words, lower case and without punctuation: the reading both functions use.
pub fn words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_plain(&[v_text.clone()])?);
}
static SIG_words_of: rt::Sig = rt::Sig { name: "words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a living pet has brought something dead in, which is not a loss.
pub fn _brought_in_prey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if !(rt::truthy(&self::_has_pet(&[v_words.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_PREY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_HUNTING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_PET_DIED), "search", &[rt::method(&rt::g(n::G_PREY), "sub", &[rt::k(K + 3 /*   */).clone(), v_clean.clone()], &[])?], &[])?)));
}
static SIG__brought_in_prey: rt::Sig = rt::Sig { name: "_brought_in_prey", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// True when "it" is what died and the line names a thing that could be the "it".
///
/// "i bought a phone for my daughter and it died" is a fault; "my dad died last week" is not,
/// and neither is a family noun with a pronoun that names no thing ("my nan ... then it died"
/// about a car still names the car, so the thing decides, not the pronoun).
pub fn _a_pronoun_is_what_died(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_IT_DIED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r119 = false;
    'g119: for x120 in rt::iter(&v_words)? {
    let v_word = x120;
    if rt::contains(&rt::g(n::G_THINGS), &v_word)? { r119 = true; break 'g119; }
    }
r119 }));
}
static SIG__a_pronoun_is_what_died: rt::Sig = rt::Sig { name: "_a_pronoun_is_what_died", params: &["words", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the death word in the line is about a thing, not a person or a pet.
///
/// A phone, a laptop, a boiler and a car all "die", and "dead" is also an intensifier: "my
/// trainers are dead comfy", "the pub was dead quiet", "im dead tired". Read on its own the
/// word says a bereavement, which is why the composer's doubt floor ("is that normal" after "my
/// laptop battery dies fast") has to be able to ask this before it reaches for the condolence.
/// Only the death words are read here, so a line that says a person died stays a death however
/// much of the rest of it is about a thing: "my nan died and the boiler went the same week" is
/// still their nan.
pub fn a_thing_stopped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    if rt::is_none(&v_words) {
        v_words = self::words_of(&[v_text.clone()])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_object_died(&[v_words.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r121 = false;
    'g121: for x122 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u123 = rt::unpack(&x122, 2)?;
    let v_place = u123[0].clone();
    let v_word = u123[1].clone();
    if (rt::eq_str(&v_word, "dead") && rt::truthy(&self::_dead_is_not_a_death(&[v_words.clone(), v_place.clone()])?)) { r121 = true; break 'g121; }
    }
r121 }));
}
static SIG_a_thing_stopped: rt::Sig = rt::Sig { name: "a_thing_stopped", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a death or a loss of a person or a pet.
///
/// `a_pet` says the line names an animal the store already holds ("rex died"): a name is not in
/// any of the word lists, so without it a death said by name alone is read as small talk.
pub fn reads_as_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_a_pet = a[2].clone();
    let mut v_deathable = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_person = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_lost_the = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_group = V::Undef;
    let mut v_found = V::Undef;
    let mut v_losing = V::Undef;
    let mut v_a_pronoun = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&v_words) {
        v_words = self::words_of(&[v_text.clone()])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_deathable = self::_can_die(&[rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?])?;
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r124 = false;
    'g124: for x125 in rt::iter(&rt::g(n::G_LAUGHING))? {
    let v_phrase = x125;
    if rt::contains(&v_clean, &v_phrase)? { r124 = true; break 'g124; }
    }
r124 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::lost_in_a_place(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WOULD_HAVE_BEEN), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&self::_has_person(&[v_words.clone()])?) || rt::truthy(&self::_unnamed_person(&[v_words.clone(), v_clean.clone()])?))) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_brought_in_prey(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_thing_of_theirs(&[v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_pronoun_is_what_died(&[v_words.clone(), v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_person = { let o126 = self::_has_person(&[v_words.clone()])?; if rt::truthy(&o126) { o126 } else { self::_unnamed_person(&[v_words.clone(), v_clean.clone()])? } };
    if rt::truthy(&self::_the_end_is_near(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_only_the_proceedings(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_person) && rt::truthy(&rt::method(&rt::g(n::G_THING_ROLE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_another_person(&[v_words.clone(), v_clean.clone()])?)) {
        v_person = V::Bool(false);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PLAIN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_passed_alone(&[v_clean.clone(), v_person.clone()])?) || rt::truthy(&self::_passed_on(&[v_clean.clone(), v_person.clone()])?) || rt::truthy(&self::_death_noun(&[v_clean.clone(), v_words.clone(), v_person.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WAKE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_buried_person(&[v_clean.clone(), v_words.clone(), v_person.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SYMPATHY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_CARD_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TOOK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_KILLED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_killed_in_a_story(&[v_clean.clone()])?) && (rt::truthy(&v_person) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::b(B::set, &[rt::g(n::G_PASSED_ON_SUBJECT)], &[])?)?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_put_down(&[v_clean.clone(), v_words.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_person) && rt::truthy(&rt::method(&rt::g(n::G_STILL_CRY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OTHER_WEEPS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THEIR_TEARS_IN_A_CLAUSE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DEATH_AS_A_THING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DEATH), "search", &[v_clean.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_OWN_WORRY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THING_DEATH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PET_DEATH), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_FICTION), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&v_person)) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_DEATH_COMPOUND), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        v_owner = rt::method(&rt::g(n::G_DEATH_OF_OWNER), "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_owner) && rt::contains(&rt::g(n::G_THINGS), &rt::index(&rt::split(&rt::method(&v_owner, "group", &[V::Int(1)], &[])?)?, &V::Int(-1))?)? && !rt::truthy(&v_person)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    v_lost_the = rt::method(&rt::g(n::G_LOST_THE), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_lost_the) && rt::contains(&v_deathable, &rt::method(&v_lost_the, "group", &[V::Int(1)], &[])?)? && !rt::contains(&rt::g(n::G_PET_WORDS), &rt::method(&v_lost_the, "group", &[V::Int(1)], &[])?)? && !rt::truthy(&rt::method(&rt::g(n::G_LOST_THE_FOUND), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    'l128: for x127 in rt::iter(&rt::g(n::G_LOST_FORMS))? {
        let w129 = x127;
        let u129 = rt::unpack(&w129, 2)?;
        v_pattern = u129[0].clone();
        v_group = u129[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::contains(&v_deathable, &rt::method(&v_found, "group", &[v_group.clone()], &[])?)?) {
            if rt::truthy(&self::_their_thing_after(&[v_clean.clone(), rt::method(&v_found, "end", &[], &[])?])?) {
                continue 'l128;
            }
            if (rt::truthy(&self::_lost_in_a_place_after(&[v_clean.clone(), rt::method(&v_found, "end", &[], &[])?])?) || rt::truthy(&self::_shed_after(&[v_clean.clone(), rt::method(&v_found, "end", &[], &[])?])?) || rt::truthy(&self::_feared_not_done(&[v_clean.clone(), rt::method(&v_found, "start", &[], &[])?])?)) {
                continue 'l128;
            }
            return Ok(V::Bool(true));
        }
    }
    'l131: for x130 in rt::iter(&V::tuple(vec![rt::g(n::G_LOSS_OF), rt::g(n::G_NEWS_OF)]))? {
        v_pattern = x130;
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::contains(&v_deathable, &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?) {
            if (rt::is(&v_pattern, &rt::g(n::G_LOSS_OF)) && rt::truthy(&self::_lost_in_a_place_after(&[v_clean.clone(), rt::method(&v_found, "end", &[], &[])?])?)) {
                continue 'l131;
            }
            return Ok(V::Bool(true));
        }
    }
    v_losing = rt::method(&rt::g(n::G_LOSING), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_losing) && rt::contains(&v_deathable, &rt::method(&v_losing, "group", &[V::Int(1)], &[])?)? && (rt::contains(&rt::g(n::G_CLOSE), &rt::method(&v_losing, "group", &[V::Int(1)], &[])?)? || rt::truthy(&rt::method(&rt::g(n::G_LOSS_GRIEF_CUE), "search", &[v_clean.clone()], &[])?)) && !rt::truthy(&self::_shed_after(&[v_clean.clone(), rt::method(&v_losing, "end", &[], &[])?])?) && !rt::truthy(&self::_feared_not_done(&[v_clean.clone(), rt::method(&v_losing, "start", &[], &[])?])?) && !rt::truthy(&self::_lost_in_a_place_after(&[v_clean.clone(), rt::method(&v_losing, "end", &[], &[])?])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::marks_a_day(&[v_clean.clone(), V::Bool(false)])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_TAIL), "search", &[v_clean.clone()], &[])?) && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_HUMAN_WORDS))?) {
        return Ok(V::Bool(false));
    }
    v_a_pronoun = V::Bool(rt::meets(&rt::b(B::set, &[self::words_of(&[self::_spoken(&[v_clean.clone()])?])?], &[])?, &rt::g(n::G__PEOPLE_PRONOUNS))?);
    if (rt::truthy(&rt::method(&rt::g(n::G_ANTICIPATED), "search", &[self::_spoken(&[v_clean.clone()])?], &[])?) && (rt::truthy(&v_person) || rt::truthy(&v_a_pronoun)) && !rt::truthy(&self::_object_died(&[v_words.clone()])?) && !(rt::truthy(&rt::method(&rt::g(n::G__WORKING_WITH_THE_DYING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SAID_DYING), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    if (!rt::truthy(&v_person) && rt::truthy(&v_a_pronoun) && rt::truthy(&rt::method(&rt::g(n::G_DYING_NOW), "search", &[self::_spoken(&[v_clean.clone()])?], &[])?) && !rt::truthy(&self::_object_died(&[v_words.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_DYING_TO), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOING_TO_DIE), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&v_person) || rt::truthy(&v_a_pronoun)) && !rt::truthy(&self::_object_died(&[v_words.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_a_pet) && (rt::truthy(&rt::method(&rt::g(n::G_DYING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[v_clean.clone()], &[])?)) && !rt::truthy(&self::_object_died(&[v_words.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DEATH), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_accident_death(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_DYING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[v_clean.clone()], &[])?)) && rt::truthy(&v_person) && !rt::truthy(&self::_object_died(&[v_words.clone()])?)) {
        'l133: for x132 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
            let w134 = x132;
            let u134 = rt::unpack(&w134, 2)?;
            v_index = u134[0].clone();
            v_word = u134[1].clone();
            if (rt::eq_str(&v_word, "dead") && rt::truthy(&self::_dead_is_not_a_death(&[v_words.clone(), v_index.clone()])?)) {
                continue 'l133;
            }
            if rt::contains(rt::k(K + 30), &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_loss: rt::Sig = rt::Sig { name: "reads_as_loss", params: &["text", "words", "a_pet"], positional: 3, vararg: false, kwarg: false };

/// True when the line says someone of ours died in an accident, without the word "died".
///
/// The passive is what makes it a death rather than a mishap of the speaker's doing: "my cat was
/// run over last night" is a loss, "i ran over a cat" is not the same line from the wheel. The
/// loss also has to be of ours - an owner and a person or a pet - so "the shed was knocked down"
/// and "we were run over by the rush" stay ordinary lines, and a line that says the person is
/// fine ("was run over but hes ok", "she's in hospital") is a fright, not a bereavement.
pub fn _accident_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_victim = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_MISADVENTURE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SURVIVED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DEATH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VERB_OBJECT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_victim = self::_owned_deathable(&[v_clean.clone()])?;
    if !rt::truthy(&v_victim) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&rt::g(n::G_PET_WORDS), &v_victim)? && rt::truthy(&rt::method(&rt::g(n::G_KNOCKED_BY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DEATH_SAID), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__accident_death: rt::Sig = rt::Sig { name: "_accident_death", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The person or pet an accident happened to, or None.
///
/// Every word after the owner is tried, so the adjective in "our old dog" and "my little
/// brother" does not stand in for the one that can die.
pub fn _owned_deathable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_owner = V::Undef;
    let mut v_word = V::Undef;
    'l136: for x135 in rt::iter(&rt::method(&rt::g(n::G_OWNED), "finditer", &[v_clean.clone()], &[])?)? {
        v_owner = x135;
        'l138: for x137 in rt::iter(&rt::split(&rt::method(&v_owner, "group", &[V::Int(1)], &[])?)?)? {
            v_word = x137;
            if rt::contains(&rt::g(n::G_DEATHABLE), &v_word)? {
                return Ok(v_word.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__owned_deathable: rt::Sig = rt::Sig { name: "_owned_deathable", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when "passed on" is a death, not a declined offer.
///
/// "my nan passed on in march" and "she passed on last year" are bereavements; "i passed on the
/// message to my boss", "we passed on the house" and "i passed on dessert" are not. A person or
/// pet has to be the subject, and the word after "on" must not be an object.
pub fn _passed_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_before = V::Undef;
    let mut v__ = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    if !rt::contains(&v_clean, &rt::g(n::G_PASSED_ON))? {
        return Ok(V::Bool(false));
    }
    let w139 = rt::method(&v_clean, "partition", &[rt::g(n::G_PASSED_ON)], &[])?;
    let u139 = rt::unpack(&w139, 3)?;
    v_before = u139[0].clone();
    v__ = u139[1].clone();
    v_after = u139[2].clone();
    if (!rt::truthy(&v_person) && !rt::meets(&rt::b(B::set, &[rt::slice(&rt::split(&v_before)?, &V::Int(-3), &V::None, &V::None)?], &[])?, &rt::g(n::G_PASSED_ON_SUBJECT))?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&v_after)?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(true));
    }
    if !rt::contains(&rt::g(n::G_PASSED_ON_OBJECT), &rt::index(&v_rest, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&rt::index(&v_rest, &V::Int(0))?, "the") && rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_rest, &V::Int(1))?)? || rt::truthy(&rt::method(&rt::slice(&rt::index(&v_rest, &V::Int(1))?, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?) || rt::contains(rt::k(K + 37), &rt::index(&v_rest, &V::Int(1))?)?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__passed_on: rt::Sig = rt::Sig { name: "_passed_on", params: &["clean", "person"], positional: 2, vararg: false, kwarg: false };

/// True when "passed" on its own is a death, not a test, a deadline or a plate.
///
/// "my grandad passed in jan", "my dad passed last year" and "she passed suddenly" are
/// bereavements; "i passed my test", "the deadline passed" and "he passed me the salt" are not.
/// A person or pet has to be the subject, and what follows has to be a date, a time or nothing.
pub fn _passed_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    let mut v_nxt = V::Undef;
    v_words = rt::split(&v_clean)?;
    if !rt::contains(&v_words, &rt::g(n::G_PASSED_ALONE))? {
        return Ok(V::Bool(false));
    }
    'l141: for x140 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w142 = x140;
        let u142 = rt::unpack(&w142, 2)?;
        v_i = u142[0].clone();
        v_word = u142[1].clone();
        if !rt::eq(&v_word, &rt::g(n::G_PASSED_ALONE)) {
            continue 'l141;
        }
        if (!rt::truthy(&v_person) && !rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &V::Int(4))?], &[])?, &v_i, &V::None)?], &[])?, &rt::g(n::G_PASSED_ON_SUBJECT))?) {
            continue 'l141;
        }
        if rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &V::None, &v_i, &V::None)?], &[])?, &rt::g(n::G_PASSED_A_RESULT))? {
            continue 'l141;
        }
        v_rest = rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?;
        if !rt::truthy(&v_rest) {
            return Ok(V::Bool(true));
        }
        v_head = rt::index(&v_rest, &V::Int(0))?;
        v_nxt = if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? { rt::index(&v_rest, &V::Int(1))? } else { rt::k(K + 0 /*  */).clone() };
        if rt::contains(&rt::g(n::G_PASSED_ALONE_TAIL), &v_head)? {
            continue 'l141;
        }
        if rt::contains(rt::k(K + 38), &v_head)? {
            if rt::eq_str(&v_head, "at") {
                if rt::contains(&rt::g(n::G_PASSED_TIME), &v_nxt)? {
                    return Ok(V::Bool(true));
                }
                continue 'l141;
            }
            if (rt::contains(&rt::g(n::G_PASSED_DATE), &v_nxt)? || rt::contains(&rt::g(n::G_PASSED_TIME), &v_nxt)? || rt::truthy(&rt::method(&rt::slice(&v_nxt, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?)) {
                return Ok(V::Bool(true));
            }
            continue 'l141;
        }
        if (rt::eq_str(&v_head, "it") && rt::contains(rt::k(K + 41), &v_nxt)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_PASSED_ON_OBJECT), &v_head)? || rt::contains(&rt::g(n::G_PASSED_ALONE_HANDED), &v_head)? || rt::contains(&rt::g(n::G_PASSED_ALONE_NOUN), &v_head)?) {
            continue 'l141;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__passed_alone: rt::Sig = rt::Sig { name: "_passed_alone", params: &["clean", "person"], positional: 2, vararg: false, kwarg: false };

/// True when the word "death" in this line is someone's death, not a word doing another job.
///
/// An owner makes it a particular death ("his death", "my mums death"), so it counts on its own.
/// A bare article needs a bereavement cue as well, which is the general rule that also protects
/// the proper nouns nobody listed ("the death star lego set", "death valley", "the death
/// toll"). Fiction, the speaker's own death and object deaths are all read out.
pub fn _death_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_person = a[2].clone();
    let mut v_owned = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_stem = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_DEATH_NOUN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DEATH), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THING_DEATH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PET_DEATH), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DEATH_COMPOUND), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FICTION), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&v_person)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_WORRY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_person) {
        return Ok(V::Bool(true));
    }
    v_owned = rt::method(&rt::g(n::G_OWN_DEATH), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_owned) {
        v_owner = rt::index(&rt::split(&rt::slice(&v_clean, &rt::method(&v_owned, "start", &[], &[])?, &rt::method(&v_owned, "end", &[], &[])?, &V::None)?)?, &V::Int(0))?;
        if rt::contains(rt::k(K + 42), &v_owner)? {
            return Ok(V::Bool(true));
        }
        v_stem = rt::method(&rt::method(&v_owner, "rstrip", &[rt::k(K + 27 /* s */).clone()], &[])?, "rstrip", &[rt::k(K + 17 /* ' */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_PEOPLE), &v_stem)? || rt::contains(&rt::g(n::G_PEOPLE), &v_owner)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DEATH_CUE), "search", &[v_clean.clone()], &[])?)));
}
static SIG__death_noun: rt::Sig = rt::Sig { name: "_death_noun", params: &["clean", "words", "person"], positional: 3, vararg: false, kwarg: false };

/// True only when "someone"/"people" is a real death: the line asks what to say about it.
///
/// "what do i say when someone dies" is the same question as "what do i say to my friend", so
/// the ask has to be there. A show or a film dying is never anyone's loss.
pub fn _unnamed_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = a[1].clone();
    if !{ let mut r143 = false;
    'g143: for x144 in rt::iter(&v_words)? {
    let v_word = x144;
    if rt::contains(&rt::g(n::G_UNNAMED), &v_word)? { r143 = true; break 'g143; }
    }
r143 } {
        return Ok(V::Bool(false));
    }
    if { let mut r145 = false;
    'g145: for x146 in rt::iter(&v_words)? {
    let v_word = x146;
    if rt::contains(&rt::g(n::G_MEDIA), &v_word)? { r145 = true; break 'g145; }
    }
r145 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_clean.clone()], &[])?)));
}
static SIG__unnamed_person: rt::Sig = rt::Sig { name: "_unnamed_person", params: &["words", "clean"], positional: 2, vararg: false, kwarg: false };

/// True for "we buried my dad", false for "i buried the fence posts" and "the dog buried a
/// bone": after the verb, the thing being buried has to be a person or a pet. A passive
/// "be buried" is read from the subject in front of it, which the line names as a person or
/// not at all.
pub fn _buried_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_person = a[2].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_BURIED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l148: for x147 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w149 = x147;
        let u149 = rt::unpack(&w149, 2)?;
        v_index = u149[0].clone();
        v_word = u149[1].clone();
        if !rt::contains(rt::k(K + 43), &v_word)? {
            continue 'l148;
        }
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G_PASSIVE_AUX), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            if (rt::truthy(&v_person) || rt::truthy(&self::_has_pet(&[v_words.clone()])?) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::b(B::set, &[rt::g(n::G_REMAINS)], &[])?)?) {
                return Ok(V::Bool(true));
            }
            return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::b(B::set, &[rt::g(n::G_BURIABLE)], &[])?)?));
        }
        v_rest = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(5))?, &V::None)?;
        'l150: loop {
            if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_BURIED_ADJECTIVE), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l150; }
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::truthy(&v_rest) && rt::contains(rt::k(K + 44), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_BURIED_OBJECT), &rt::index(&v_rest, &V::Int(0))?)?) {
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
            'l151: loop {
                if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_BURIED_ADJECTIVE), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l151; }
                v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
            }
            if !rt::truthy(&v_rest) {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(rt::contains(&rt::g(n::G_PEOPLE), &rt::index(&v_rest, &V::Int(0))?)?));
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__buried_person: rt::Sig = rt::Sig { name: "_buried_person", params: &["clean", "words", "person"], positional: 3, vararg: false, kwarg: false };

/// True when "put down" / "put to sleep" is about a pet that died, not a nap or a phone.
pub fn _put_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_PUT_DOWN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if ({ let mut r152 = false;
    'g152: for x153 in rt::iter(&rt::g(n::G_BEDTIME))? {
    let v_phrase = x153;
    if rt::contains(&v_clean, &v_phrase)? { r152 = true; break 'g152; }
    }
r152 } && !{ let mut r154 = false;
    'g154: for x155 in rt::iter(&rt::g(n::G_LOSS_CONTEXT))? {
    let v_phrase = x155;
    if rt::contains(&v_clean, &v_phrase)? { r154 = true; break 'g154; }
    }
r154 }) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_has_pet(&[v_words.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r156 = false;
    'g156: for x157 in rt::iter(&rt::g(n::G_LOSS_CONTEXT))? {
    let v_phrase = x157;
    if rt::contains(&v_clean, &v_phrase)? { r156 = true; break 'g156; }
    }
r156 }));
}
static SIG__put_down: rt::Sig = rt::Sig { name: "_put_down", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a pet the store holds: "rex died" is about a pet the bot knows.
pub fn _names_a_stored_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_name = V::Undef;
    v_known = { let o159 = rt::get(&{ let o161 = v_memory.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))?; if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } };
    v_pets = rt::add(&rt::b(B::list, &[{ let o162 = rt::get(&v_known, rt::k(K + 45 /* pets */))?; if rt::truthy(&o162) { o162 } else { V::list(vec![]) } }], &[])?, &rt::b(B::list, &[{ let o163 = rt::get(&v_known, rt::k(K + 46 /* pets_gone */))?; if rt::truthy(&o163) { o163 } else { V::list(vec![]) } }], &[])?)?;
    v_said = rt::b(B::set, &[self::words_of(&[v_text.clone()])?], &[])?;
    'l165: for x164 in rt::iter(&v_pets)? {
        v_pet = x164;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l165;
        }
        v_name = rt::lower(&rt::strip(&rt::str(&{ let o166 = rt::get(&v_pet, rt::k(K + 47 /* name */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_name) && rt::gt(&V::int(rt::len(&v_name)?), &V::Int(2))? && rt::contains(&v_said, &v_name)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_stored_pet: rt::Sig = rt::Sig { name: "_names_a_stored_pet", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _has_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r167 = false;
    'g167: for x168 in rt::iter(&v_words)? {
    let v_word = x168;
    if rt::contains(&rt::g(n::G_PET_WORDS), &v_word)? { r167 = true; break 'g167; }
    }
r167 }));
}
static SIG__has_pet: rt::Sig = rt::Sig { name: "_has_pet", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a death that is still ahead is somebody's: "my dad is dying", "shes dying".
///
/// A phone dies, a battery dies, the house plants die. The person is read from the same words
/// the rest of the loss code uses (`_has_person`), so a relation that is not the closest family
/// counts too: "my carer is dying" and "my other half is dying" were both the person in front
/// of them, and both fell through to an echo or to the money answer that reads "half" as a
/// split.
pub fn _a_person_dying(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l169: Vec<V> = Vec::new();
    for x170 in rt::iter(&rt::split(&v_tight)?)? {
    let v_word = x170;
    l169.push(rt::method(&v_word, "strip", &[rt::k(K + 48 /* ,.?! */).clone()], &[])?);
    }
l169 });
    if { let mut r171 = false;
    'g171: for x172 in rt::iter(&v_words)? {
    let v_word = x172;
    if rt::contains(rt::k(K + 49), &v_word)? { r171 = true; break 'g171; }
    }
r171 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_has_person(&[v_words.clone()])?);
}
static SIG__a_person_dying: rt::Sig = rt::Sig { name: "_a_person_dying", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a person close to the user is having the hard time.
///
/// "my mum is lonely since dad died" is about the mum, and "i'm lonely since dad died" is about
/// the person typing - so the relation has to be the subject, the state has to be theirs, and a
/// death has to be in the line. A pet in the line is somebody else's answer (`a_relative_pet`),
/// and so is a line about what to say to them.
pub fn _a_hard_time_that_is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(&rt::lower(&rt::str(&{ let o173 = v_line.clone(); if rt::truthy(&o173) { o173 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_RELATION_IN_A_HARD_TIME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::the_animal(&[v_text.clone()])?)));
}
static SIG__a_hard_time_that_is_theirs: rt::Sig = rt::Sig { name: "_a_hard_time_that_is_theirs", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// 'someone' when the loss belongs to someone else, else 'own'.
///
/// Three shapes: a friend named with their relation ("my friend's mum"), a relation or an
/// animal named as his or hers ("her dad", "their dog"), and a household named with a
/// possessive or a neighbour's animal said as the street's ("my mum's cat", "the cat next
/// door"). All of them mean the same thing: the person in front of us is not the bereaved one,
/// so the reply is what to say rather than sympathy for them.
pub fn whose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_CHILDS_OWN_LOSS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_STRANGERS_ANIMAL), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 50 /* own */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSES), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HIS_HERS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSES_OWN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_STRANGERS_ANIMAL), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 51 /* someone */).clone());
    }
    return Ok(rt::k(K + 50 /* own */).clone());
}
static SIG_whose: rt::Sig = rt::Sig { name: "whose", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The animal in the singular, because "A cats is family" is not a sentence.
pub fn one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_PLURAL_PAIRS), "get", &[v_animal.clone(), v_animal.clone()], &[])?);
}
static SIG_one_of: rt::Sig = rt::Sig { name: "one_of", params: &["animal"], positional: 1, vararg: false, kwarg: false };

/// The animal the line names ("dog", "guinea pig"), or "" when it names none.
pub fn the_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_death = V::Undef;
    let mut v_before = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_text = rt::method(&rt::lower(&rt::str(&{ let o174 = v_line.clone(); if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?;
    v_words = self::words_of(&[v_text.clone()])?;
    v_named = V::list({ let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&v_words)? {
    let v_word = x176;
    if !rt::contains(&rt::g(n::G_PET_WORDS), &v_word)? { continue; }
    l175.push(v_word.clone());
    }
l175 });
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_death = rt::method(&rt::g(n::G_DEATH_WORD), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_death) {
        v_before = V::list({ let mut l177: Vec<V> = Vec::new();
        for x178 in rt::iter(&self::words_of(&[rt::slice(&v_text, &V::None, &rt::method(&v_death, "start", &[], &[])?, &V::None)?])?)? {
        let v_word = x178;
        if !rt::contains(&rt::g(n::G_PET_WORDS), &v_word)? { continue; }
        l177.push(v_word.clone());
        }
l177 });
        v_named = { let o179 = v_before.clone(); if rt::truthy(&o179) { o179 } else { v_named.clone() } };
    }
    'l181: for x180 in rt::iter(&rt::g(n::G_TWO_WORD_PETS))? {
        let w182 = x180;
        let u182 = rt::unpack(&w182, 2)?;
        v_first = u182[0].clone();
        v_second = u182[1].clone();
        if (rt::contains(&v_words, &v_first)? && rt::contains(&v_words, &v_second)?) {
            return Ok({ let mut s183 = String::new(); rt::push_str(&mut s183, &v_first); s183.push_str(" "); rt::push_str(&mut s183, &v_second); V::from(s183) });
        }
    }
    return Ok(rt::index(&v_named, &V::Int(-1))?);
}
static SIG_the_animal: rt::Sig = rt::Sig { name: "the_animal", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The pool with the animal the line named in it: "my mum's dog died" hears about the dog.
///
/// "pet" is the word when the line names no animal at all, which reads in every one of these
/// sentences and cannot be wrong the way a guessed animal can.
pub fn named_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_replies = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_animal = V::Undef;
    v_animal = { let o184 = self::the_animal(&[v_line.clone()])?; if rt::truthy(&o184) { o184 } else { rt::k(K + 52 /* pet */).clone() } };
    return Ok(V::tuple({ let mut l185: Vec<V> = Vec::new();
    for x186 in rt::iter(&v_replies)? {
    let v_reply = x186;
    l185.push(rt::method(&v_reply, "format", &[], &[("animal", v_animal.clone()), ("one", self::one_of(&[v_animal.clone()])?)])?);
    }
l185 }));
}
static SIG_named_animal: rt::Sig = rt::Sig { name: "named_animal", params: &["replies", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the animal that died was someone else's in the family: "my mum's cat died".
pub fn a_relative_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_SOMEONE_ELSES_OWN), "search", &[rt::method(&rt::lower(&rt::str(&{ let o187 = v_line.clone(); if rt::truthy(&o187) { o187 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_match) && rt::contains(&rt::g(n::G_PET_WORDS), &rt::method(&v_match, "group", &[rt::k(K + 53 /* who */).clone()], &[])?)?)));
}
static SIG_a_relative_pet: rt::Sig = rt::Sig { name: "a_relative_pet", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the animal that died belongs to nobody in the house: "the cat next door".
pub fn a_strangers_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_STRANGERS_ANIMAL), "search", &[rt::method(&rt::lower(&rt::str(&{ let o188 = v_line.clone(); if rt::truthy(&o188) { o188 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* ’ */).clone(), rt::k(K + 17 /* ' */).clone()], &[])?], &[])?)));
}
static SIG_a_strangers_animal: rt::Sig = rt::Sig { name: "a_strangers_animal", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line only swaps the thing in the question before it, and that question asked
/// something this file's funeral card does not answer.
///
/// "what about the wake" a turn after "what should i wear to a funeral" is the wear question
/// with the wake in it, so the clothes answer fits and "Go if you can, even just for the
/// service" is advice for a different question. The card keeps the line when the question
/// before was about going, about what to say, or when nothing was asked before at all.
pub fn _a_swap_of_the_question_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_tight_line = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_tight_line = self::_tight(&[v_text.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SWAP_ASK), "match", &[v_tight_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&self::_plain(&[v_text.clone()])?)?), &rt::g(n::G_SWAP_MOST_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_previous = rt::k(K + 0 /*  */).clone();
    'l193: for x189 in rt::iter(&rt::b(B::reversed, &[rt::slice(&V::list({ let mut l190: Vec<V> = Vec::new();
    for x191 in rt::iter(&{ let o192 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o192) { o192 } else { V::list(vec![]) } })? {
    let v_t = x191;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l190.push(v_t.clone());
    }
l190 }), &V::None, &V::Int(8), &V::None)?], &[])?)? {
        v_turn = x189;
        v_line = rt::str(&{ let o194 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o194) { o194 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&rt::strip(&v_line)?) || rt::eq(&self::_plain(&[v_line.clone()])?, &self::_plain(&[v_text.clone()])?)) {
            continue 'l193;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[self::_plain(&[v_line.clone()])?], &[])?], &[])?) {
            v_previous = v_line.clone();
            break 'l193;
        }
    }
    if (!rt::truthy(&v_previous) || !rt::truthy(&self::_plain(&[v_previous.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SWAP_INHERITS), "search", &[self::_tight(&[v_previous.clone()])?], &[])?)));
}
static SIG__a_swap_of_the_question_before: rt::Sig = rt::Sig { name: "_a_swap_of_the_question_before", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for a death that has not come yet, or None when it has.
///
/// A chat about a pet the vet has given weeks to, or a parent in the last stages, is at the
/// days before - and the answer to "what do i do now" there is about those days, never the card
/// for what happens to a body.
pub fn _still_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_tight_line = V::Undef;
    let mut v_last = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 13 /* loss */))?;
    if (rt::isa(&v_record, &[B::dict]) && rt::truthy(&rt::get(&v_record, rt::k(K + 54 /* ahead */))?)) {
        v_pool = if rt::truthy(&rt::get(&v_record, rt::k(K + 52 /* pet */))?) { rt::g(n::G_THE_DAYS_BEFORE) } else { rt::g(n::G_SOMEONE_DYING) };
        return Ok(self::_less_what_was_said(&[v_pool.clone(), V::list({ let mut l195: Vec<V> = Vec::new();
        for x196 in rt::iter(&{ let o197 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o197) { o197 } else { V::list(vec![]) } })? {
        let v_t = x196;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l195.push(v_t.clone());
        }
l195 })])?);
    }
    v_turns = V::list({ let mut l198: Vec<V> = Vec::new();
    for x199 in rt::iter(&{ let o200 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o200) { o200 } else { V::list(vec![]) } })? {
    let v_t = x199;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l198.push(v_t.clone());
    }
l198 });
    'l202: for x201 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x201;
        v_line = rt::str(&{ let o203 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 0 /*  */).clone() } });
        v_tight_line = self::_tight(&[v_line.clone()])?;
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_NOT_YET), "search", &[v_tight_line.clone()], &[])?)) {
            continue 'l202;
        }
        if rt::truthy(&self::_has_pet(&[self::_plain(&[v_line.clone()])?])?) {
            return Ok(self::_less_what_was_said(&[rt::g(n::G_THE_DAYS_BEFORE), v_turns.clone()])?);
        }
        if rt::truthy(&self::_a_person_dying(&[v_tight_line.clone()])?) {
            return Ok(self::_less_what_was_said(&[rt::g(n::G_SOMEONE_DYING), v_turns.clone()])?);
        }
    }
    v_last = if rt::truthy(&v_turns) { rt::str(&{ let o204 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 12 /* bot */))?; if rt::truthy(&o204) { o204 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_last) && rt::contains(&rt::g(n::G_THE_DAYS_BEFORE), &v_last)?) {
        return Ok(self::_less_what_was_said(&[rt::g(n::G_THE_DAYS_BEFORE), v_turns.clone()])?);
    }
    if (rt::truthy(&v_last) && rt::contains(&rt::g(n::G_SOMEONE_DYING), &v_last)?) {
        return Ok(self::_less_what_was_said(&[rt::g(n::G_SOMEONE_DYING), v_turns.clone()])?);
    }
    return Ok(V::None);
}
static SIG__still_ahead: rt::Sig = rt::Sig { name: "_still_ahead", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool with the advice this chat has already been given taken out.
///
/// "my dad is dying" then "what do i do now": the answer to the second is about the days before
/// it, and the bot had already said to ask the doctor what to expect. Handing that back with the
/// words rearranged reads as a bot that is not listening, so a line the chat has already had -
/// and a line that sends them to the same people - is not offered again (fast-shelf, #3379).
pub fn _less_what_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_said = V::list({ let mut l205: Vec<V> = Vec::new();
    for x206 in rt::iter(&{ let o207 = v_turns.clone(); if rt::truthy(&o207) { o207 } else { V::list(vec![]) } })? {
    let v_t = x206;
    if !rt::truthy(&rt::strip(&rt::str(&{ let o208 = rt::get(&v_t, rt::k(K + 12 /* bot */))?; if rt::truthy(&o208) { o208 } else { rt::k(K + 0 /*  */).clone() } }))?) { continue; }
    l205.push(rt::strip(&rt::str(&{ let o209 = rt::get(&v_t, rt::k(K + 12 /* bot */))?; if rt::truthy(&o209) { o209 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l205 });
    if !rt::truthy(&v_said) {
        return Ok(v_pool.clone());
    }
    v_kept = V::list({ let mut l210: Vec<V> = Vec::new();
    for x211 in rt::iter(&v_pool)? {
    let v_line = x211;
    if !(!rt::contains(&v_said, &rt::strip(&v_line)?)? && !(rt::truthy(&rt::method(&rt::g(n::G__HELPERS), "search", &[v_line.clone()], &[])?) && { let mut r212 = false;
    'g212: for x213 in rt::iter(&v_said)? {
    let v_one = x213;
    if rt::truthy(&rt::method(&rt::g(n::G__HELPERS), "search", &[v_one.clone()], &[])?) { r212 = true; break 'g212; }
    }
r212 })) { continue; }
    l210.push(v_line.clone());
    }
l210 });
    return Ok({ let o214 = rt::b(B::tuple, &[v_kept.clone()], &[])?; if rt::truthy(&o214) { o214 } else { v_pool.clone() } });
}
static SIG__less_what_was_said: rt::Sig = rt::Sig { name: "_less_what_was_said", params: &["pool", "turns"], positional: 2, vararg: false, kwarg: false };

/// True when a line earlier in this chat named an animal of ours.
///
/// "is it cruel to keep him going" carries no animal in it, and the only way to know it is a dog
/// "or a cat is the line before it: "my dog is 12 and going blind" then "he keeps bumping into
/// "things". Read off the turns, never assumed.
pub fn _an_animal_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_history = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_history = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if !rt::isa(&v_history, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l216: for x215 in rt::iter(&rt::slice(&v_history, &rt::neg(&v_turns)?, &V::None, &V::None)?)? {
        v_turn = x215;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 5 /* user */))? } else { V::None };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[self::_tight(&[v_said.clone()])?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_animal_in_the_chat: rt::Sig = rt::Sig { name: "_an_animal_in_the_chat", params: &["memory", "turns"], positional: 2, vararg: false, kwarg: false };

/// The pool for whether to keep an animal going, or None when the line is not that question.
///
/// Kept to animals: the end of a person's life is a different question with a different answer,
/// and the lines that ask it are handled by the dying pools above. When the line names no animal,
/// the chat has to have one, so "is it cruel to keep him going" after "my dog is 12" reads and
/// "is it cruel to keep him going" on its own does not.
pub fn _keeping_going(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_judged = V::Undef;
    let mut v_where = V::Undef;
    v_judged = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_KEEPING_JUDGED), "search", &[v_tight.clone()], &[])?));
    if (!rt::truthy(&v_judged) && !rt::truthy(&rt::method(&rt::g(n::G_ENDING_ASKED), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_where = if rt::truthy(&v_judged) { rt::g(n::G_KEEPING_GOING_REPLIES) } else { rt::g(n::G_IS_IT_TIME_REPLIES) };
    if rt::truthy(&self::_has_pet(&[v_words.clone()])?) {
        return Ok(v_where.clone());
    }
    if rt::truthy(&self::_has_person(&[v_words.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_an_animal_in_the_chat(&[v_memory.clone(), V::Int(6)])?) {
        return Ok(v_where.clone());
    }
    return Ok(V::None);
}
static SIG__keeping_going: rt::Sig = rt::Sig { name: "_keeping_going", params: &["tight", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// The pool for the days just after a death: the animal's, or a person's.
pub fn _first_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_pet = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 13 /* loss */))?;
    v_pet = { let o217 = V::Bool(rt::isa(&v_record, &[B::dict])); if !rt::truthy(&o217) { o217 } else { rt::get(&v_record, rt::k(K + 52 /* pet */))? } };
    return Ok(if rt::truthy(&v_pet) { rt::g(n::G_FIRST_DAYS_PET) } else { rt::g(n::G_FIRST_DAYS_PERSON) });
}
static SIG__first_days: rt::Sig = rt::Sig { name: "_first_days", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to say to the person who is dying, not what to tell others.
pub fn _the_visit_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAY_GOODBYE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l219: for x218 in rt::iter(&rt::method(&rt::g(n::G_SAY_TO_WHO), "finditer", &[v_clean.clone()], &[])?)? {
        v_found = x218;
        if !rt::contains(&rt::g(n::G_VISIT_TARGETS), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__the_visit_ask: rt::Sig = rt::Sig { name: "_the_visit_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The animal this turn is about: the one the line names, else the one the loss was about.
pub fn _the_animal_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_animal = V::Undef;
    let mut v_record = V::Undef;
    v_animal = self::the_animal(&[v_text.clone()])?;
    if rt::truthy(&v_animal) {
        return Ok(v_animal.clone());
    }
    v_record = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o221 = v_memory.clone(); if rt::truthy(&o221) { o221 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* loss */))? } else { V::None };
    if rt::isa(&v_record, &[B::dict]) {
        return Ok(self::the_animal(&[rt::str(&{ let o222 = rt::get(&v_record, rt::k(K + 53 /* who */))?; if rt::truthy(&o222) { o222 } else { rt::k(K + 0 /*  */).clone() } })])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_animal_of: rt::Sig = rt::Sig { name: "_the_animal_of", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for "does it get easier": a pet's death is answered with the animal in it.
///
/// Only the person's own animal counts: "my friend's dog died" is a line about what to say to
/// your friend, and a line about the gap in *your* day would be somebody else's grief.
pub fn _grief_replies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_animal = V::Undef;
    let mut v_singular = V::Undef;
    let mut v_article = V::Undef;
    if rt::eq_str(&self::whose(&[v_line.clone()])?, "someone") {
        return Ok(rt::g(n::G_GRIEF_REPLIES));
    }
    v_animal = self::_the_animal_of(&[v_line.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_animal) {
        return Ok(rt::g(n::G_GRIEF_REPLIES));
    }
    if rt::truthy(&rt::method(&v_animal, "endswith", &[rt::k(K + 27 /* s */).clone()], &[])?) {
        v_singular = rt::slice(&v_animal, &V::None, &V::Int(-1), &V::None)?;
        if (rt::contains(&rt::g(n::G_PET_WORDS), &v_singular)? || rt::truthy(&rt::method(&v_singular, "endswith", &[rt::k(K + 55 /*  pig */).clone()], &[])?)) {
            v_animal = v_singular.clone();
        }
    }
    v_article = if rt::contains(rt::k(K + 56 /* aeiou */), &rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 57 /* an */).clone() } else { rt::k(K + 58 /* a */).clone() };
    return Ok(V::tuple({ let mut l223: Vec<V> = Vec::new();
    for x224 in rt::iter(&rt::g(n::G_PET_GRIEF_REPLIES))? {
    let v_reply = x224;
    l223.push(rt::method(&v_reply, "format", &[], &[("animal", v_animal.clone()), ("article", v_article.clone())])?);
    }
l223 }));
}
static SIG__grief_replies: rt::Sig = rt::Sig { name: "_grief_replies", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a colour of clothes (the knowledge base's own reading).
pub fn _a_colour_is_worn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let r225: Result<(), rt::Exc> = 't225: {
        let _ = rt::tr!('t225, rt::import_from(crate::knowledge::ID, "lookup"));
        return Ok(rt::tr!('t225, crate::knowledge::lookup::a_colour_is_worn(&[v_line.clone()])));
        Ok(())
    };
    if let Err(e225) = r225 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_colour_is_worn: rt::Sig = rt::Sig { name: "_a_colour_is_worn", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The pool the line asks for, or None when it is not about a death.
///
/// The caller picks from the pool, so the wording still varies and never repeats. A follow-up
/// to the bot's own sympathy ("what do I even say to him", "i still can't sleep") is read the
/// same way, because the family of a death keeps asking the same few things.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_topics = a[3].clone();
    let mut v_mood = a[4].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_tight = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_cost_pool = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_keeping = V::Undef;
    let mut v_ahead_now = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_habit = V::Undef;
    let mut v_words_now = V::Undef;
    let mut v_said = V::Undef;
    v_words = self::words_of(&[v_text.clone()])?;
    v_line = if (rt::isa(&v_clean, &[B::str]) && rt::truthy(&v_clean)) { v_clean.clone() } else { rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])? };
    v_tight = self::_tight(&[v_line.clone()])?;
    if (rt::truthy(&self::_a_colour_is_worn(&[v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_DEATH_HAPPENED), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G__dream), "SETTLED_IT")?, "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__dream), "told_in_the_turn_before", &[v_memory.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::g(n::G__dream), "a_dream_is_not_happening", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__dream), "a_death_came_first", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_only_a_new_subject(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DYING_OTHER), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_TOO), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WISH_FRAME), "search", &[v_tight.clone()], &[])?)) {
        v_rest = rt::strip(&rt::method(&rt::g(n::G_SPEAKER_TOO), "sub", &[rt::k(K + 3 /*   */).clone(), v_tight.clone()], &[])?)?;
        v_animal = { let o226 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_rest.clone()], &[])?)); if !rt::truthy(&o226) { o226 } else { self::_a_pet_of_ours(&[v_rest.clone(), v_words.clone()])? } };
        if (rt::truthy(&self::is_dying_now(&[v_rest.clone()])?) || rt::truthy(&self::_the_end_is_near(&[v_rest.clone(), v_words.clone()])?) || (rt::truthy(&v_animal) && (rt::truthy(&rt::method(&rt::g(n::G_AT_THE_END), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PET_AT_THE_END), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PET_HAS_HAD_ENOUGH), "search", &[v_rest.clone()], &[])?)))) {
            return Ok(rt::g(n::G_SPEAKER_TOO_REPLIES));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PET_HAS_HAD_ENOUGH), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_a_pet_of_ours(&[v_line.clone(), v_words.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_HAS_HAD_ENOUGH), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_THE_DAYS_BEFORE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PET_AT_THE_END), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_a_pet_of_ours(&[v_line.clone(), v_words.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_HAS_HAD_ENOUGH), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_THE_DAYS_BEFORE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AT_THE_END), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_HAS_HAD_ENOUGH), "search", &[v_tight.clone()], &[])?)) {
        if rt::truthy(&self::is_dying_now(&[v_tight.clone()])?) {
            if (rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_a_pet_of_ours(&[v_line.clone(), v_words.clone()])?)) {
                return Ok(rt::g(n::G_THE_DAYS_BEFORE));
            }
            if (rt::contains(&v_line, rt::k(K + 18 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&v_line, "startswith", &[rt::k(K + 59).clone()], &[])?)) {
                return Ok(rt::g(n::G_DYING_SAY_REPLIES));
            }
            return Ok(rt::g(n::G_DYING_REPLIES));
        }
    }
    if (rt::truthy(&self::_the_visit_ask(&[v_tight.clone()])?) && rt::truthy(&self::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?)) {
        return Ok(rt::g(n::G_DYING_SAY_REPLIES));
    }
    v_asking = { let o229 = V::Bool(rt::contains(&v_line, rt::k(K + 18 /* ? */))?); if rt::truthy(&o229) { o229 } else { { let o228 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_FORM), "search", &[v_tight.clone()], &[])?)); if rt::truthy(&o228) { o228 } else { { let o227 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?)); if rt::truthy(&o227) { o227 } else { rt::method(&v_line, "startswith", &[rt::k(K + 59).clone()], &[])? } } } } } };
    if (rt::truthy(&rt::method(&rt::g(n::G_EULOGY_WORD), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_EULOGY_ASK), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WEAR), "search", &[v_tight.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_swap_of_the_question_before(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_gift_for_someone_in_care(&[v_tight.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_telling_a_child(&[v_tight.clone()])?) {
        return Ok(V::None);
    }
    v_cost_pool = { let o230 = self::arrangement_cost_pool(&[v_line.clone(), v_tight.clone(), v_memory.clone()])?; if rt::truthy(&o230) { o230 } else { self::arrangement_cost_pool(&[v_text.clone(), v_tight.clone(), v_memory.clone()])? } };
    if rt::truthy(&v_cost_pool) {
        return Ok(v_cost_pool.clone());
    }
    if (rt::truthy(&self::is_practical_ask(&[v_line.clone(), v_tight.clone()])?) || rt::truthy(&self::is_practical_ask(&[v_text.clone(), v_tight.clone()])?)) {
        return Ok(V::None);
    }
    if ((!rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_END), "search", &[v_tight.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_ESTIMATE), "search", &[v_tight.clone()], &[])?) || rt::truthy(&self::_the_end_is_near(&[v_tight.clone(), v_words.clone()])?))) && (rt::truthy(&self::_has_pet(&[v_words.clone()])?) || rt::truthy(&self::_a_person_dying(&[v_tight.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CARE_WHO), "search", &[v_tight.clone()], &[])?))) {
        v_pet = { let o231 = self::_has_pet(&[v_words.clone()])?; if rt::truthy(&o231) { o231 } else { self::_the_vet_said_it(&[v_tight.clone(), v_words.clone()])? } };
        return Ok(if rt::truthy(&v_pet) { rt::g(n::G_THE_DAYS_BEFORE) } else { rt::g(n::G_SOMEONE_DYING) });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OPEN_ASK), "match", &[v_tight.clone()], &[])?) {
        v_ahead = self::_still_ahead(&[v_memory.clone()])?;
        if !rt::is_none(&v_ahead) {
            return Ok(v_ahead.clone());
        }
    }
    if rt::truthy(&self::lost_in_a_place(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_MISLAID_REPLIES));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_GET_THROUGH), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GET_THROUGH_DAY), "search", &[v_tight.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_GET_THROUGH_TO), "search", &[v_tight.clone()], &[])?)) {
        v_ahead = V::Bool((rt::truthy(&self::is_dying_now(&[v_tight.clone()])?) || rt::truthy(&self::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?) || rt::truthy(&self::_still_ahead(&[v_memory.clone()])?)));
        if rt::truthy(&self::_a_thing_of_its_own_to_get_through(&[v_tight.clone()])?) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_ahead) || rt::truthy(&self::continues(&[v_memory.clone()])?) || rt::truthy(&self::reads_as_loss(&[v_text.clone(), v_words.clone(), self::_names_a_stored_pet(&[v_text.clone(), v_memory.clone()])?])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_GET_THROUGH_DAY), "search", &[v_tight.clone()], &[])?) {
                return Ok(rt::g(n::G_REMEMBER_REPLIES));
            }
            if rt::truthy(&v_ahead) {
                return Ok(rt::g(n::G_GETTING_THROUGH_DYING_REPLIES));
            }
            return Ok(rt::g(n::G_GETTING_THROUGH_REPLIES));
        }
    }
    if (!rt::truthy(&self::continues(&[v_memory.clone()])?) && rt::truthy(&self::_an_ending_in_the_chat(&[v_memory.clone()])?)) {
        if (rt::truthy(&self::_how_long_since(&[v_tight.clone(), rt::split(&v_tight)?])?) && !rt::truthy(&self::_names_a_subject(&[v_topics.clone()])?)) {
            return Ok(rt::g(n::G_ENDING_SINCE_REPLIES));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_FEELING_BETTER_ASK), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[{ let o232 = v_topics.clone(); if rt::truthy(&o232) { o232 } else { rt::k(K + 14).clone() } }], &[])?, &rt::g(n::G_THREAD_TOPICS))?, &rt::g(n::G_MEASURE_TOPICS))?, &rt::const_set(rt::k(K + 60), false))?)) {
            return Ok(rt::g(n::G_ENDING_FEELINGS_REPLIES));
        }
    }
    v_keeping = self::_keeping_going(&[v_tight.clone(), v_words.clone(), v_memory.clone()])?;
    if rt::truthy(&v_keeping) {
        return Ok(v_keeping.clone());
    }
    if rt::truthy(&self::reads_as_loss(&[v_text.clone(), v_words.clone(), self::_names_a_stored_pet(&[v_text.clone(), v_memory.clone()])?])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_CARD), "search", &[v_tight.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) || rt::truthy(&v_asking) || (rt::truthy(&rt::method(&rt::g(n::G_CARD_TO_WRITE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_WRITE_WORD), "search", &[v_tight.clone()], &[])?)))) {
            return Ok(rt::g(n::G_CARD_REPLIES));
        }
        v_ahead_now = { let o236 = self::is_dying_now(&[v_line.clone()])?; if rt::truthy(&o236) { o236 } else { { let o235 = self::_the_end_is_near(&[v_tight.clone(), v_words.clone()])?; if rt::truthy(&o235) { o235 } else { { let o234 = self::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?; if !rt::truthy(&o234) { o234 } else { { let o233 = rt::method(&rt::g(n::G_TREATMENT_STOPPED), "search", &[v_tight.clone()], &[])?; if rt::truthy(&o233) { o233 } else { rt::method(&rt::g(n::G_NOTHING_MORE_TO_DO), "search", &[v_tight.clone()], &[])? } } } } } } } };
        if (rt::truthy(&v_ahead_now) && !(rt::truthy(&rt::method(&rt::g(n::G_FUNERAL), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WAKE), "search", &[v_tight.clone()], &[])?))) {
            if (rt::truthy(&self::_a_pet_of_ours(&[v_line.clone(), v_words.clone()])?) || rt::truthy(&self::_the_vet_said_it(&[v_tight.clone(), v_words.clone()])?)) {
                return Ok(rt::g(n::G_THE_DAYS_BEFORE));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) {
                return Ok(rt::g(n::G_DYING_SAY_REPLIES));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) {
                return Ok(rt::g(n::G_DYING_GRIEF_REPLIES));
            }
            return Ok(rt::g(n::G_DYING_REPLIES));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) {
            return Ok(rt::g(n::G_SAY_REPLIES));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_YET), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PUTTING_REGRETTED), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_tight.clone()], &[])?) {
                return Ok(rt::g(n::G_THE_DAYS_BEFORE));
            }
            if rt::truthy(&self::_a_person_dying(&[v_tight.clone()])?) {
                return Ok(rt::g(n::G_SOMEONE_DYING));
            }
        }
        if ((rt::truthy(&rt::method(&rt::g(n::G_FUNERAL), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WAKE), "search", &[v_tight.clone()], &[])?)) && (rt::truthy(&v_asking) || rt::eq_str(&self::whose(&[v_line.clone()])?, "someone")) && !rt::truthy(&self::_feeling(&[v_tight.clone()])?)) {
            if rt::truthy(&self::_when_asked(&[v_tight.clone()])?) {
                return Ok(rt::g(n::G_FUNERAL_WHEN_REPLIES));
            }
            return Ok(rt::g(n::G_FUNERAL_REPLIES));
        }
        if (rt::truthy(&self::marks_a_day(&[v_tight.clone(), V::Bool(false)])?) && rt::truthy(&self::asks_what_to_do(&[v_tight.clone()])?)) {
            return Ok(rt::g(n::G_REMEMBER_REPLIES));
        }
        v_feeling = self::_feeling(&[v_tight.clone()])?;
        if (rt::truthy(&v_feeling) && rt::truthy(&self::_asks_about_the_feeling(&[v_tight.clone()])?)) {
            return Ok(rt::index(&rt::g(n::G_FEELING_REPLIES), &v_feeling)?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) {
            return Ok(self::_grief_replies(&[v_line.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&v_feeling) {
            return Ok(rt::index(&rt::g(n::G_FEELING_REPLIES), &v_feeling)?);
        }
        if rt::eq_str(&self::whose(&[v_line.clone()])?, "someone") {
            if rt::truthy(&self::a_relative_pet(&[v_line.clone()])?) {
                return Ok(self::named_animal(&[rt::g(n::G_RELATIVE_PET_REPLIES), v_line.clone()])?);
            }
            if rt::truthy(&self::a_strangers_animal(&[v_line.clone()])?) {
                return Ok(self::named_animal(&[rt::g(n::G_STRANGER_ANIMAL_REPLIES), v_line.clone()])?);
            }
            if rt::meets(&rt::b(B::set, &[self::words_of(&[v_line.clone()])?], &[])?, &rt::g(n::G_CLOSE))? {
                return Ok(rt::g(n::G_NAMED_LOSS_SAY_REPLIES));
            }
            return Ok(rt::g(n::G_SAY_REPLIES));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PUTTING_REGRETTED), "search", &[v_tight.clone()], &[])?) {
            return Ok(rt::g(n::G_PUT_DOWN_REGRET_REPLIES));
        }
        v_habit = self::_still_here(&[v_line.clone(), { let o237 = v_words.clone(); if rt::truthy(&o237) { o237 } else { rt::split(&v_tight)? } }])?;
        if rt::truthy(&v_habit) {
            return Ok(v_habit.clone());
        }
        if (rt::truthy(&self::_a_hard_time_that_is_theirs(&[v_tight.clone()])?) && rt::eq_str(&self::whose(&[v_line.clone()])?, "own")) {
            return Ok(rt::g(n::G_THEIR_HARD_TIME_REPLIES));
        }
        return Ok(rt::g(n::G_LOSS_REPLIES));
    }
    if !rt::truthy(&self::continues(&[v_memory.clone()])?) {
        if rt::truthy(&self::_missing_someone(&[v_tight.clone()])?) {
            return Ok(rt::g(n::G_MISS_REPLIES));
        }
        return Ok(V::None);
    }
    if (rt::truthy(&self::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?) && (rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_feeling(&[v_tight.clone()])?))) {
        return Ok(rt::g(n::G_DYING_GRIEF_REPLIES));
    }
    if (rt::truthy(&self::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?) && rt::truthy(&self::_the_visit_ask(&[v_tight.clone()])?)) {
        return Ok(rt::g(n::G_DYING_SAY_REPLIES));
    }
    if (rt::is(&self::_thread_pool(&[v_memory.clone()])?, &rt::g(n::G_MISS_REPLIES)) && !rt::truthy(&rt::method(&rt::g(n::G_GRIEF_ASK_FORM), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REFERS_TO_THEM), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__DEATH_IN_LINE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_a_body_with_its_own_answer(&[v_tight.clone(), rt::split(&v_tight)?])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HELLO_ON_ITS_OWN), "match", &[v_tight.clone()], &[])?) {
        return Ok(rt::g(n::G_HELLO_AFTER));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OPEN_ASK), "match", &[v_tight.clone()], &[])?) {
        return Ok({ let o238 = self::_still_ahead(&[v_memory.clone()])?; if rt::truthy(&o238) { o238 } else { self::_first_days(&[v_memory.clone()])? } });
    }
    if (rt::truthy(&self::marks_a_day(&[v_line.clone(), V::Bool(true)])?) && rt::truthy(&self::asks_what_to_do(&[v_line.clone()])?)) {
        return Ok(rt::g(n::G_REMEMBER_REPLIES));
    }
    if (!rt::truthy(&v_asking) && rt::truthy(&self::_a_habit_in(&[rt::add(&rt::add(&v_tight, rt::k(K + 3 /*   */))?, &v_line)?])?) && (rt::truthy(&self::continues(&[v_memory.clone()])?) || rt::contains(&V::tuple(vec![rt::g(n::G_MISS_REPLIES), rt::g(n::G_AFTER_REPLIES), rt::g(n::G_THE_HABIT_REPLIES)]), &self::_thread_pool(&[v_memory.clone()])?)?)) {
        v_habit = self::_still_here(&[v_line.clone(), rt::split(&v_tight)?])?;
        if rt::truthy(&v_habit) {
            return Ok(v_habit.clone());
        }
    }
    if (rt::is(&self::_thread_pool(&[v_memory.clone()])?, &rt::g(n::G_MISS_REPLIES)) && !rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_STILL_ABOUT_THEM), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&self::_a_question_about_the_feeling(&[v_line.clone(), rt::b(B::set, &[rt::split(&v_tight)?], &[])?])?) && !rt::truthy(&self::_hands_over_a_detail(&[v_tight.clone()])?)) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RITUAL), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_RITUAL_PERSON), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if rt::truthy(&self::lost_a_thing(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CARD), "search", &[v_tight.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_CARD_TO_WRITE), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_WRITE_WORD), "search", &[v_tight.clone()], &[])?)))) {
        return Ok(rt::g(n::G_CARD_REPLIES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?) {
        return Ok(rt::g(n::G_SAY_REPLIES));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_FUNERAL), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WAKE), "search", &[v_tight.clone()], &[])?)) && rt::truthy(&v_asking) && !rt::truthy(&self::_feeling(&[v_tight.clone()])?)) {
        if rt::truthy(&self::_when_asked(&[v_tight.clone()])?) {
            return Ok(rt::g(n::G_FUNERAL_WHEN_REPLIES));
        }
        return Ok(rt::g(n::G_FUNERAL_REPLIES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GRIEF_POINTS_BACK), "match", &[v_tight.clone()], &[])?) {
        return Ok(self::_grief_replies(&[v_line.clone(), v_memory.clone()])?);
    }
    v_words_now = rt::split(&v_tight)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&self::_names_a_subject(&[v_topics.clone()])?) && !rt::truthy(&self::_state_describes_them(&[v_words_now.clone()])?) && !rt::truthy(&self::_the_body_is_theirs(&[v_tight.clone(), v_words_now.clone()])?))) {
        return Ok(self::_grief_replies(&[v_line.clone(), v_memory.clone()])?);
    }
    v_said = rt::b(B::set, &[v_words_now.clone()], &[])?;
    if rt::meets(&v_said, &rt::g(n::G_GRIEF_FEELINGS))? {
        if rt::truthy(&self::_a_question_about_the_feeling(&[v_line.clone(), v_said.clone()])?) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&self::_about_family(&[v_words_now.clone()])?) && rt::meets(&v_said, &rt::g(n::G_GRIEF_SELF))?) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REFERS_TO_THEM), "search", &[v_tight.clone()], &[])?) && rt::truthy(&self::_about_them(&[v_tight.clone()])?) && !rt::eq_str(&v_mood, "positive")) {
        if (rt::truthy(&rt::method(&rt::g(n::G_IDEA_ASK), "search", &[v_tight.clone()], &[])?) || (rt::truthy(&v_asking) && rt::truthy(&self::_own_subject(&[v_topics.clone()])?))) {
            return Ok(V::None);
        }
        if rt::is(&self::_thread_pool(&[v_memory.clone()])?, &rt::g(n::G_SAY_REPLIES)) {
            return Ok(rt::g(n::G_SAY_REPLIES));
        }
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ABSENCE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_asking)) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REASSURING), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&v_asking) && !rt::truthy(&self::_own_subject(&[v_topics.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_PEACE_IS_MINE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::truthy(&self::_how_long_since(&[v_tight.clone(), v_words_now.clone()])?) && !rt::truthy(&self::_names_a_subject(&[v_topics.clone()])?)) {
        return Ok(rt::g(n::G_TIME_SINCE_REPLIES));
    }
    if (rt::truthy(&self::_own_subject(&[v_topics.clone()])?) && !rt::truthy(&self::_state_describes_them(&[v_words_now.clone()])?)) {
        return Ok(V::None);
    }
    if ((rt::truthy(&self::_about_them(&[v_tight.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_OF_DAY), "search", &[v_tight.clone()], &[])?)) && rt::truthy(&self::_own_state(&[v_words_now.clone()])?)) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if { let mut r239 = false;
    'g239: for x240 in rt::iter(&rt::add(&rt::g(n::G_GRIEF_REFERRING), &rt::g(n::G_GRIEF_OBJECTS))?)? {
    let v_phrase = x240;
    if rt::contains(&v_tight, &v_phrase)? { r239 = true; break 'g239; }
    }
r239 } {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if rt::eq_str(&v_mood, "negative") {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABSENCE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_AFTER_REPLIES));
    }
    if (rt::isa(&v_topics, &[B::list, B::tuple]) && rt::truthy(&v_topics)) {
        if !rt::truthy(&rt::sub(&rt::b(B::set, &[v_topics.clone()], &[])?, &rt::const_set(rt::k(K + 63), true))?) {
            return Ok(self::_grief_replies(&[v_line.clone(), v_memory.clone()])?);
        }
    }
    if rt::truthy(&self::_missing_someone(&[v_tight.clone()])?) {
        return Ok(rt::g(n::G_MISS_REPLIES));
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory", "clean", "topics", "mood"], positional: 5, vararg: false, kwarg: false };

/// True when the line puts a question, however it is written.
///
/// One reading for the whole composer: "can we bury him at home" asks, "my dog died yesterday"
/// does not, and "my cat died, should we bury her" asks in its second half. A bare "?" counts,
/// and so does a wh-word or a modal at the front without one.
pub fn asks_anything(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tight = a[1].clone();
    v_line = rt::str(&{ let o241 = v_line.clone(); if rt::truthy(&o241) { o241 } else { rt::k(K + 0 /*  */).clone() } });
    v_tight = if rt::is_none(&v_tight) { self::_tight(&[v_line.clone()])? } else { v_tight.clone() };
    return Ok({ let o243 = V::Bool(rt::contains(&v_line, rt::k(K + 18 /* ? */))?); if rt::truthy(&o243) { o243 } else { { let o242 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_FORM), "search", &[v_tight.clone()], &[])?)); if rt::truthy(&o242) { o242 } else { rt::method(&v_line, "startswith", &[rt::k(K + 64).clone()], &[])? } } } });
}
static SIG_asks_anything: rt::Sig = rt::Sig { name: "asks_anything", params: &["line", "tight"], positional: 2, vararg: false, kwarg: false };

/// True for a gift asked for a person in care: the present entry answers it, not sympathy.
pub fn _a_gift_for_someone_in_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tight = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_GIFT_THING_ASK), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_IN_CARE), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_BEDSIDE), "search", &[v_tight.clone()], &[])?))));
}
static SIG__a_gift_for_someone_in_care: rt::Sig = rt::Sig { name: "_a_gift_for_someone_in_care", params: &["tight"], positional: 1, vararg: false, kwarg: false };

/// True for a practical question inside a bereavement: what a funeral costs, probate.
///
/// The composer does not answer these, and the person is still bereaved: "how long does probate
/// take" followed by "i cant sleep" is one conversation, so this is also what `continues` reads
/// to keep the thread open past the answer modules' reply.
pub fn is_practical_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tight = a[1].clone();
    let mut v_asking = V::Undef;
    let mut v_opened_late = V::Undef;
    v_line = rt::str(&{ let o244 = v_line.clone(); if rt::truthy(&o244) { o244 } else { rt::k(K + 0 /*  */).clone() } });
    v_tight = if rt::is_none(&v_tight) { self::_tight(&[v_line.clone()])? } else { v_tight.clone() };
    v_asking = { let o245 = self::asks_anything(&[v_line.clone(), v_tight.clone()])?; if rt::truthy(&o245) { o245 } else { V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 65 /* \\s*(?:who|who's|whos|whose|where|which)\\b */).clone(), v_tight.clone()], &[])?)) } };
    v_opened_late = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ASK_WE), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_TAIL), "search", &[v_line.clone()], &[])?)));
    if ((rt::truthy(&rt::method(&rt::g(n::G_FUNERAL), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FUNERALS), "search", &[v_tight.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WAKE), "search", &[v_tight.clone()], &[])?)) && rt::truthy(&self::a_part_of_the_day_asked(&[v_tight.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if ((rt::truthy(&v_asking) || rt::truthy(&v_opened_late)) && rt::truthy(&rt::method(&rt::g(n::G_PET_ARRANGEMENT), "search", &[v_tight.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_opened_late) && rt::truthy(&rt::method(&rt::g(n::G_PAPER_ASK), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GRIEF_CUE), "search", &[v_tight.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_PRACTICAL), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GRIEF_CUE), "search", &[v_tight.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_tight.clone()], &[])?))));
}
static SIG_is_practical_ask: rt::Sig = rt::Sig { name: "is_practical_ask", params: &["line", "tight"], positional: 2, vararg: false, kwarg: false };

/// True when the chat holds a break-up, so the gap and the how-long ask are about that.
///
/// An ending is nobody's death, so `reads_as_loss` leaves those lines alone and the pools above
/// never see them; the chat still holds an ending, and "its been 3 weeks" said after it is about
/// that. It reads back past this file's own answers - the second and third follow-up in the same
/// chat are still the same chat - and stops at the first turn that is something else, so an
/// ending with a sleepless night or a job after it is history and those answers stand.
pub fn _an_ending_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_stepped = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l246: Vec<V> = Vec::new();
    for x247 in rt::iter(&{ let o248 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o248) { o248 } else { V::list(vec![]) } })? {
    let v_t = x247;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l246.push(v_t.clone());
    }
l246 });
    v_stepped = V::Int(0);
    'l249: loop {
        if !(rt::truthy(&v_turns) && rt::lt(&v_stepped, &rt::g(n::G_ENDING_TURNS))?) { break 'l249; }
        v_said = rt::str(&{ let o250 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* user */))?; if rt::truthy(&o250) { o250 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::truthy(&rt::method(&rt::g(n::G_AN_ENDING), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if !rt::contains(rt::k(K + 66), &rt::str(&{ let o251 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* module */))?; if rt::truthy(&o251) { o251 } else { rt::k(K + 0 /*  */).clone() } }))? {
            return Ok(V::Bool(false));
        }
        let p252_0 = rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?;
        let p252_1 = rt::add(&v_stepped, &V::Int(1))?;
        v_turns = p252_0;
        v_stepped = p252_1;
    }
    return Ok(V::Bool(false));
}
static SIG__an_ending_in_the_chat: rt::Sig = rt::Sig { name: "_an_ending_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line was sympathy or what to say, so this is still that chat.
///
/// A safety answer does not end the thread: whatever was last said about the death still stands.
/// When the death itself arrived inside the emergency ("my mum died and i cant breathe"), the
/// sympathy was never said, so the line that was answered as an emergency is read instead.
///
/// A practical question inside a bereavement is the same shape for a different reason: "how long
/// does probate take" is answered by the answer modules, not by a pool, and the answer must not
/// close the thread - the next line ("i cant sleep") is still about the person who died. So the
/// thread reads past up to THREAD_TURNS of those turns, and it closes on any other kind of line.
pub fn continues(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_looked_past = V::Undef;
    let mut v_stepped = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    v_turns = V::list({ let mut l253: Vec<V> = Vec::new();
    for x254 in rt::iter(&{ let o255 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o255) { o255 } else { V::list(vec![]) } })? {
    let v_t = x254;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l253.push(v_t.clone());
    }
l253 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_looked_past = V::Bool(false);
    v_stepped = V::Int(0);
    'l256: loop {
        if !(rt::truthy(&v_turns) && rt::lt(&v_stepped, &rt::g(n::G_THREAD_TURNS))?) { break 'l256; }
        if rt::contains(&rt::g(n::G_SAFETY_MODULES), &rt::str(&{ let o257 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* module */))?; if rt::truthy(&o257) { o257 } else { rt::k(K + 0 /*  */).clone() } }))? {
            let p258_0 = rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?;
            let p258_1 = V::Bool(true);
            v_turns = p258_0;
            v_looked_past = p258_1;
            continue 'l256;
        }
        if rt::truthy(&self::is_practical_ask(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* user */))?, V::None])?) {
            let p259_0 = rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?;
            let p259_1 = V::Bool(true);
            let p259_2 = rt::add(&v_stepped, &V::Int(1))?;
            v_turns = p259_0;
            v_looked_past = p259_1;
            v_stepped = p259_2;
            continue 'l256;
        }
        break 'l256;
    }
    if !rt::truthy(&v_turns) {
        if !rt::truthy(&v_looked_past) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool({ let mut r260 = false;
        'g260: for x261 in rt::iter(&{ let o262 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o262) { o262 } else { V::list(vec![]) } })? {
        let v_turn = x261;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        if rt::truthy(&self::reads_as_loss(&[rt::str(&{ let o263 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 0 /*  */).clone() } }), V::None, V::Bool(false)])?) { r260 = true; break 'g260; }
        }
r260 }));
    }
    v_last = rt::str(&{ let o264 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 12 /* bot */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&v_last) && { let mut r265 = false;
    'g265: for x266 in rt::iter(&rt::g(n::G_POOLS))? {
    let v_pool = x266;
    if rt::contains(&v_pool, &v_last)? { r265 = true; break 'g265; }
    }
r265 }) {
        return Ok(V::Bool(true));
    }
    v_module = rt::str(&{ let o267 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* module */))?; if rt::truthy(&o267) { o267 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok({ let o270 = V::Bool(rt::truthy(&v_module)); if !rt::truthy(&o270) { o270 } else { { let o269 = V::Bool(!rt::contains(&rt::add(&rt::g(n::G_FALLBACK_MODULES), &rt::g(n::G_SAFETY_MODULES))?, &v_module)?); if !rt::truthy(&o269) { o269 } else { self::reads_as_loss(&[rt::str(&{ let o268 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* user */))?; if rt::truthy(&o268) { o268 } else { rt::k(K + 0 /*  */).clone() } }), V::None, V::Bool(false)])? } } } });
}
static SIG_continues: rt::Sig = rt::Sig { name: "continues", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    let r271: Result<(), rt::Exc> = 't271: {
        rt::gset(n::G__dream, rt::tr!('t271, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e271) = r271 {
        {
            rt::gset(n::G__dream, V::None);
        }
    }
    rt::gset(n::G_normalise, rt::import_from(crate::understanding::ID, "normalise")?);
    rt::gset(n::G_is_a_machine_word, rt::import_from(crate::understanding::topics::ID, "is_a_machine_word")?);
    rt::gset(n::G_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 67).clone()], &[])?);
    rt::gset(n::G_CLOSE_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 68).clone()], &[])?);
    rt::gset(n::G_ROLE_PHRASE, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G_PEOPLE, rt::bit_or(&rt::g_checked(n::G_PEOPLE, "PEOPLE")?, &rt::g_checked(n::G_CLOSE_PEOPLE, "CLOSE_PEOPLE")?)?);
    rt::gset(n::G_THING_ROLE, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G_TWO_WAY_ROLES, rt::b(B::frozenset, &[rt::k(K + 71).clone()], &[])?);
    rt::gset(n::G_THEIRS, rt::b(B::frozenset, &[rt::k(K + 72).clone()], &[])?);
    rt::gset(n::G_PLAIN, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_A_PRICE, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G_PROCEEDINGS_ASK, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_THIS_ONE, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_A_DEATH_HAPPENED, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_CORRECTS, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G__only_a_new_subject, rt::def(&SIG__only_a_new_subject, vec![], self::_only_a_new_subject));
    rt::gset(n::G__only_the_proceedings, rt::def(&SIG__only_the_proceedings, vec![], self::_only_the_proceedings));
    rt::gset(n::G_WAKE, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G_BURIED, rt::pattern(rt::k(K + 80 /* \\bburied\\b */), &V::Int(0))?);
    rt::gset(n::G_BURIED_OBJECT, rt::k(K + 81).clone());
    rt::gset(n::G_BURIED_ADJECTIVE, rt::k(K + 82).clone());
    rt::gset(n::G_DEATH_NOUN, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G_OWN_DEATH, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_DEATH_CUE, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G_DEATH_COMPOUND, rt::pattern(rt::k(K + 86), &V::Int(0))?);
    rt::gset(n::G_FICTION, rt::pattern(rt::k(K + 87), &V::Int(0))?);
    rt::gset(n::G_OWN_WORRY, rt::pattern(rt::k(K + 88), &V::Int(0))?);
    rt::gset(n::G_THINGS, rt::b(B::frozenset, &[rt::k(K + 89).clone()], &[])?);
    rt::gset(n::G_PET_DEATH, rt::pattern(rt::k(K + 90), &V::Int(0))?);
    rt::gset(n::G_THING_DEATH, rt::pattern(&rt::add(&rt::add(rt::k(K + 91 /* \\b(?: */), &rt::method(rt::k(K + 92 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_THINGS, "THINGS")?], &[])?], &[])?)?, rt::k(K + 93 /* )(?:'s|s'|s)?\\s+deaths?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_DEATH_OF_OWNER, rt::pattern(rt::k(K + 94), &V::Int(0))?);
    rt::gset(n::G_DIED, rt::pattern(rt::k(K + 95 /* \\b(died|dying|dead|dies)\\b */), &V::Int(0))?);
    rt::gset(n::G_DYING, rt::pattern(rt::k(K + 96 /* \\b(died|dies)\\b */), &V::Int(0))?);
    rt::gset(n::G_PUT_DOWN, rt::pattern(rt::k(K + 97), &V::Int(0))?);
    rt::gset(n::G_PET_WORDS, rt::b(B::frozenset, &[rt::k(K + 98).clone()], &[])?);
    rt::gset(n::G_PEOPLE_PHRASES, rt::k(K + 99).clone());
    rt::gset(n::G_HUMAN_WORDS, rt::sub(&rt::g_checked(n::G_PEOPLE, "PEOPLE")?, &rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?)?);
    rt::gset(n::G_DEATHABLE, rt::bit_or(&rt::g_checked(n::G_PEOPLE, "PEOPLE")?, &rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?)?);
    rt::gset(n::G_MACHINE_ANIMALS, rt::b(B::frozenset, &[rt::k(K + 100).clone()], &[])?);
    rt::gset(n::G_MISADVENTURE, rt::pattern(rt::k(K + 101), &V::Int(0))?);
    rt::gset(n::G_SURVIVED, rt::pattern(rt::k(K + 102), &V::Int(0))?);
    rt::gset(n::G_LOSS_CONTEXT, rt::k(K + 103).clone());
    rt::gset(n::G_OWNED, rt::pattern(rt::k(K + 104 /* \\b(?:my|our|his|her|their)\\s+((?:\\w+\\s+){0,2}\\w+) */), &V::Int(0))?);
    rt::gset(n::G_VERB_OBJECT, rt::pattern(rt::k(K + 105), &V::Int(0))?);
    rt::gset(n::G_KNOCKED_BY, rt::pattern(rt::k(K + 106), &V::Int(0))?);
    rt::gset(n::G_DEATH_SAID, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G_LOST, rt::pattern(rt::k(K + 108), &V::Int(0))?);
    rt::gset(n::G_LOST_BARE, rt::pattern(rt::k(K + 109), &V::Int(0))?);
    rt::gset(n::G_LOSE_A_PERSON, rt::pattern(rt::k(K + 110), &V::Int(0))?);
    rt::gset(n::G_LOST_FORMS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_LOST, "LOST")?, V::Int(2)]), V::tuple(vec![rt::g_checked(n::G_LOST_BARE, "LOST_BARE")?, V::Int(1)]), V::tuple(vec![rt::g_checked(n::G_LOSE_A_PERSON, "LOSE_A_PERSON")?, V::Int(1)])]));
    rt::gset(n::G_LOSS_OF, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G_LOSING, rt::pattern(rt::k(K + 112 /* \\blosing\\s+(?:my|our|his|her|their|a|an|the)\\s+([a-z]+) */), &V::Int(0))?);
    rt::gset(n::G_CLOSE, rt::b(B::frozenset, &[rt::k(K + 113).clone()], &[])?);
    rt::gset(n::G_NEWS_OF, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G_LOSS_GRIEF_CUE, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G_LOST_IN_A_PLACE, rt::pattern(rt::k(K + 116), &V::Int(0))?);
    rt::gset(n::G_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 117))?], &[])?);
    rt::gset(n::G_UNNAMED, rt::b(B::frozenset, &[rt::k(K + 118).clone()], &[])?);
    rt::gset(n::G_MEDIA, rt::b(B::frozenset, &[rt::k(K + 119).clone()], &[])?);
    rt::gset(n::G_LOST_SELF, rt::b(B::frozenset, &[rt::k(K + 120).clone()], &[])?);
    rt::gset(n::G_PREY, rt::pattern(rt::k(K + 121), &V::Int(0))?);
    rt::gset(n::G_HUNTING, rt::pattern(rt::k(K + 122), &V::Int(0))?);
    rt::gset(n::G_LOST_THE, rt::pattern(rt::k(K + 123 /* \\b(?:we|i|he|she|they)\\s+lost\\s+the\\s+([a-z]+)\\b */), &V::Int(0))?);
    rt::gset(n::G_LOST_THE_FOUND, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    rt::gset(n::G_STILL_CRY, rt::pattern(rt::k(K + 125), &V::Int(0))?);
    rt::gset(n::G_OTHER_WEEPS, rt::pattern(rt::k(K + 126), &V::Int(2))?);
    rt::gset(n::G_THEIR_TEARS_IN_A_CLAUSE, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G_DEATH_AS_A_THING, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G_NOT_A_DEATH, rt::pattern(rt::k(K + 129), &V::Int(0))?);
    rt::gset(n::G_TOOK, rt::pattern(rt::k(K + 130 /* \\b(took|taken|take)\\s+(?:his|her|their)\\s+own life\\b */), &V::Int(0))?);
    rt::gset(n::G_KILLED, rt::pattern(rt::k(K + 131), &V::Int(0))?);
    rt::gset(n::G_KILLED_IN, rt::pattern(rt::k(K + 132 /* \\bkilled\\s+(?:in|on|during|at)\\b */), &V::Int(0))?);
    rt::gset(n::G_STORY_MEDIUM, rt::b(B::frozenset, &[rt::split(rt::k(K + 133))?], &[])?);
    rt::gset(n::G_STORY_INCIDENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 134))?], &[])?);
    rt::gset(n::G_GAME_TITLES, rt::pattern(rt::k(K + 135), &V::Int(0))?);
    rt::gset(n::G__killed_in_a_story, rt::def(&SIG__killed_in_a_story, vec![], self::_killed_in_a_story));
    rt::gset(n::G_WOULD_HAVE_BEEN, rt::pattern(rt::k(K + 136), &V::Int(0))?);
    rt::gset(n::G_PASSED_ON, rt::k(K + 137 /* passed on */).clone());
    rt::gset(n::G_PASSED_ON_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 49).clone()], &[])?);
    rt::gset(n::G_PASSED_ON_OBJECT, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?);
    rt::gset(n::G_MONTHS, rt::b(B::frozenset, &[rt::k(K + 139).clone()], &[])?);
    rt::gset(n::G_PASSED_ALONE, rt::k(K + 140 /* passed */).clone());
    rt::gset(n::G_PASSED_ALONE_TAIL, rt::b(B::frozenset, &[rt::k(K + 141).clone()], &[])?);
    rt::gset(n::G_PASSED_ALONE_HANDED, rt::b(B::frozenset, &[rt::k(K + 142).clone()], &[])?);
    rt::gset(n::G_PASSED_ALONE_NOUN, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?);
    rt::gset(n::G_PASSED_A_RESULT, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?);
    rt::gset(n::G_PASSED_DATE, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G_PASSED_TIME, rt::b(B::frozenset, &[rt::k(K + 146).clone()], &[])?);
    rt::gset(n::G_OBJECTS, rt::b(B::frozenset, &[rt::k(K + 147).clone()], &[])?);
    rt::gset(n::G_BEDTIME, rt::k(K + 148).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_DEAD_IDIOM, rt::b(B::frozenset, &[rt::k(K + 149).clone()], &[])?);
    rt::gset(n::G_DEAD_PREDICATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 150))?], &[])?);
    rt::gset(n::G__dead_is_not_a_death, rt::def(&SIG__dead_is_not_a_death, vec![], self::_dead_is_not_a_death));
    rt::gset(n::G_GOING_TO_DIE, rt::pattern(rt::k(K + 151), &V::Int(0))?);
    rt::gset(n::G_CONDITIONAL_TAIL, rt::pattern(rt::k(K + 152), &V::Int(0))?);
    rt::gset(n::G_LAUGHING, rt::k(K + 153).clone());
    rt::gset(n::G_A_RELATION_IN_A_HARD_TIME, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_THEIR_HARD_TIME_REPLIES, rt::k(K + 155).clone());
    rt::gset(n::G_SOMEONE_ELSES, rt::pattern(rt::k(K + 156), &V::Int(0))?);
    rt::gset(n::G_HIS_HERS, rt::pattern(rt::k(K + 157), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_ELSES_OWN, rt::pattern(&rt::add(&rt::add(rt::k(K + 158), &rt::method(rt::k(K + 92 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PEOPLE, "PEOPLE")?], &[])?], &[])?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_STRANGERS_ANIMAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 160 /* \\b(?:the|a|an|this|that)\\s+(?:[a-z]+\\s+){0,2}?(?: */), &rt::method(rt::k(K + 92 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?], &[])?], &[])?)?, rt::k(K + 161))?, &V::Int(0))?);
    rt::gset(n::G_CARD, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G_EULOGY_WORD, rt::pattern(rt::k(K + 163 /* \\b(eulogy|eulogies)\\b */), &V::Int(0))?);
    rt::gset(n::G_EULOGY_ASK, rt::pattern(rt::k(K + 164), &V::Int(0))?);
    rt::gset(n::G_CARD_TO_WRITE, rt::pattern(rt::k(K + 165 /* \\b(card|cards|condolence|condolences|sympathy|note)\\b */), &V::Int(0))?);
    rt::gset(n::G_WRITE_WORD, rt::pattern(rt::k(K + 166), &V::Int(0))?);
    rt::gset(n::G_WEAR, rt::pattern(rt::k(K + 167), &V::Int(0))?);
    rt::gset(n::G_ASK_WORDS, rt::pattern(rt::k(K + 168), &V::Int(0))?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 169), &V::Int(0))?);
    rt::gset(n::G_GRIEF_ASK_FORM, rt::pattern(rt::k(K + 170), &V::Int(0))?);
    rt::gset(n::G_PRACTICAL, rt::pattern(rt::k(K + 171), &V::Int(0))?);
    rt::gset(n::G_GRIEF_CUE, rt::pattern(rt::k(K + 172), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_DYING, rt::k(K + 173).clone());
    rt::gset(n::G_THE_DAYS_BEFORE, rt::k(K + 174).clone());
    rt::gset(n::G_FIRST_DAYS_PERSON, rt::k(K + 175).clone());
    rt::gset(n::G_FIRST_DAYS_PET, rt::k(K + 176).clone());
    rt::gset(n::G_AT_THE_END, rt::pattern(rt::k(K + 177), &V::Int(0))?);
    rt::gset(n::G_DYING_NOW, rt::pattern(rt::k(K + 178), &V::Int(0))?);
    rt::gset(n::G_ANTICIPATED, rt::pattern(rt::k(K + 179), &V::Int(0))?);
    rt::gset(n::G_DYING_ALREADY, rt::pattern(rt::k(K + 180), &V::Int(0))?);
    rt::gset(n::G_is_dying_now, rt::def(&SIG_is_dying_now, vec![], self::is_dying_now));
    rt::gset(n::G__WORKING_WITH_THE_DYING, rt::pattern(rt::k(K + 181), &V::Int(0))?);
    rt::gset(n::G__SAID_DYING, rt::pattern(rt::k(K + 182 /* \\bdying\\b */), &V::Int(0))?);
    rt::gset(n::G_dying_in_the_chat, rt::def(&SIG_dying_in_the_chat, vec![V::Undef, V::Int(6)], self::dying_in_the_chat));
    rt::gset(n::G__a_pet_of_ours, rt::def(&SIG__a_pet_of_ours, vec![V::Undef, V::None], self::_a_pet_of_ours));
    rt::gset(n::G__the_end_is_near, rt::def(&SIG__the_end_is_near, vec![V::Undef, V::None], self::_the_end_is_near));
    rt::gset(n::G__the_family_is_told, rt::def(&SIG__the_family_is_told, vec![], self::_the_family_is_told));
    rt::gset(n::G__the_vet_said_it, rt::def(&SIG__the_vet_said_it, vec![], self::_the_vet_said_it));
    rt::gset(n::G_THE_GIVE_UP_NAMES, rt::pattern(rt::k(K + 183), &V::Int(0))?);
    rt::gset(n::G_PEOPLE_AFTER_A_GIVE_UP, rt::b(B::frozenset, &[rt::k(K + 184).clone()], &[])?);
    rt::gset(n::G__the_give_up_is_about_somebody, rt::def(&SIG__the_give_up_is_about_somebody, vec![V::Undef, V::Undef, V::Bool(false)], self::_the_give_up_is_about_somebody));
    rt::gset(n::G_SAID_IT, rt::pattern(rt::k(K + 185 /* \\b(?:said|says|say|told|tells|telling)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_CARE_GIVER, rt::pattern(rt::k(K + 186), &V::Int(0))?);
    rt::gset(n::G__the_give_up_without_a_care_word, rt::def(&SIG__the_give_up_without_a_care_word, vec![], self::_the_give_up_without_a_care_word));
    rt::gset(n::G_DYING_REPLIES, rt::add(&rt::g_checked(n::G_SOMEONE_DYING, "SOMEONE_DYING")?, rt::k(K + 187))?);
    rt::gset(n::G_PUT_DOWN_REGRET_REPLIES, rt::k(K + 188).clone());
    rt::gset(n::G_LOSS_REPLIES, rt::k(K + 189).clone());
    rt::gset(n::G_DYING_SAY_REPLIES, rt::k(K + 190).clone());
    rt::gset(n::G_DYING_GRIEF_REPLIES, rt::k(K + 191).clone());
    rt::gset(n::G_GETTING_THROUGH_REPLIES, rt::k(K + 192).clone());
    rt::gset(n::G_GETTING_THROUGH_DYING_REPLIES, rt::k(K + 193).clone());
    rt::gset(n::G_REMEMBER_REPLIES, rt::k(K + 194).clone());
    rt::gset(n::G_MISLAID_REPLIES, rt::k(K + 195).clone());
    rt::gset(n::G_SAY_REPLIES, rt::k(K + 196).clone());
    rt::gset(n::G_NAMED_LOSS_SAY_REPLIES, V::tuple(vec![rt::index(&rt::g_checked(n::G_SAY_REPLIES, "SAY_REPLIES")?, &V::Int(0))?, rt::index(&rt::g_checked(n::G_SAY_REPLIES, "SAY_REPLIES")?, &V::Int(2))?]));
    rt::gset(n::G_CARD_REPLIES, rt::k(K + 197).clone());
    rt::gset(n::G_GRIEF_REPLIES, rt::k(K + 198).clone());
    rt::gset(n::G_PET_GRIEF_REPLIES, rt::k(K + 199).clone());
    rt::gset(n::G_FUNERAL_REPLIES, rt::k(K + 200).clone());
    rt::gset(n::G_FUNERAL_COST_COMPARE_REPLIES, rt::k(K + 201).clone());
    rt::gset(n::G_FUNERAL_COST_ELSE, rt::pattern(rt::k(K + 202), &V::Int(0))?);
    rt::gset(n::G__A_DAY_PART, rt::k(K + 203).clone());
    rt::gset(n::G_A_PART_OF_THE_DAY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 204 /* \\b(?:what|which|any)\\b(?:\\W+\\w+){0,5}\\W+ */), &rt::g_checked(n::G__A_DAY_PART, "_A_DAY_PART")?)?, rt::k(K + 205))?, &rt::g_checked(n::G__A_DAY_PART, "_A_DAY_PART")?)?, rt::k(K + 206))?, &rt::g_checked(n::G__A_DAY_PART, "_A_DAY_PART")?)?, rt::k(K + 207))?, &rt::g_checked(n::G__A_DAY_PART, "_A_DAY_PART")?)?, rt::k(K + 208 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_SAY_THE_WORDS, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G__DEATH_IN_LINE, rt::pattern(rt::k(K + 210), &V::Int(0))?);
    rt::gset(n::G__FUNERAL_NOUN, rt::k(K + 211).clone());
    let mut y272 = rt::g_checked(n::G__FUNERAL_NOUN, "_FUNERAL_NOUN")?;
    let z272 = rt::k(K + 212 /* undertakers?|funeral directors?) */).clone();
    rt::iadd(&mut y272, &z272)?;
    rt::gset(n::G__FUNERAL_NOUN, y272);
    rt::gset(n::G__COST_NOUN, rt::k(K + 213).clone());
    let mut y273 = rt::g_checked(n::G__COST_NOUN, "_COST_NOUN")?;
    let z273 = rt::k(K + 214).clone();
    rt::iadd(&mut y273, &z273)?;
    rt::gset(n::G__COST_NOUN, y273);
    let mut y274 = rt::g_checked(n::G__COST_NOUN, "_COST_NOUN")?;
    let z274 = rt::k(K + 215 /* how much) */).clone();
    rt::iadd(&mut y274, &z274)?;
    rt::gset(n::G__COST_NOUN, y274);
    rt::gset(n::G_FUNERAL_COST, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 208 /* \\b */), &rt::g_checked(n::G__FUNERAL_NOUN, "_FUNERAL_NOUN")?)?, rt::k(K + 216 /* \\b[^.?!]{0,30}?\\b */))?, &rt::g_checked(n::G__COST_NOUN, "_COST_NOUN")?)?, rt::k(K + 217 /* \\b|\\b */))?, &rt::g_checked(n::G__COST_NOUN, "_COST_NOUN")?)?, rt::k(K + 216 /* \\b[^.?!]{0,30}?\\b */))?, &rt::g_checked(n::G__FUNERAL_NOUN, "_FUNERAL_NOUN")?)?, rt::k(K + 208 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G__THE_ESTATE, rt::pattern(rt::k(K + 218 /* \\b(?:estate|probate|inheritance|the will)\\b */), &V::Int(0))?);
    rt::gset(n::G_FUNERAL_HELP, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 208 /* \\b */), &rt::g_checked(n::G__FUNERAL_NOUN, "_FUNERAL_NOUN")?)?, rt::k(K + 219))?, &rt::g_checked(n::G__FUNERAL_NOUN, "_FUNERAL_NOUN")?)?, rt::k(K + 208 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_HELP_ASK, rt::pattern(rt::k(K + 220), &V::Int(0))?);
    rt::gset(n::G_FUNERAL_HELP_REPLIES, rt::k(K + 221).clone());
    rt::gset(n::G_QUIETER_ASK, rt::pattern(rt::k(K + 222 /* \\b(?:which|cheaper|cheapest|how much|prices?)\\b */), &V::Int(0))?);
    rt::gset(n::G_FUNERAL_COST_COMPARE, rt::pattern(rt::k(K + 223), &V::Int(0))?);
    rt::gset(n::G__BURIAL_SIDE, rt::pattern(rt::k(K + 224), &V::Int(0))?);
    rt::gset(n::G__CREMATION_SIDE, rt::pattern(rt::k(K + 225), &V::Int(0))?);
    rt::gset(n::G__PRONOUN_MONEY_ASK, rt::pattern(rt::k(K + 226), &V::Int(0))?);
    rt::gset(n::G__BILL_SUBJECT, rt::pattern(rt::k(K + 227), &V::Int(0))?);
    rt::gset(n::G__BILL_MONEY, rt::pattern(rt::k(K + 228), &V::Int(0))?);
    rt::gset(n::G__NOT_A_BILL_THREAD, rt::b(B::frozenset, &[rt::k(K + 229).clone()], &[])?);
    rt::gset(n::G__the_bill_was_the_last_turn, rt::def(&SIG__the_bill_was_the_last_turn, vec![], self::_the_bill_was_the_last_turn));
    rt::gset(n::G_LOSS_STILL_THE_THREAD, V::Int(3));
    rt::gset(n::G__loss_is_the_thread, rt::def(&SIG__loss_is_the_thread, vec![], self::_loss_is_the_thread));
    rt::gset(n::G_arrangement_cost_pool, rt::def(&SIG_arrangement_cost_pool, vec![V::Undef, V::None, V::None], self::arrangement_cost_pool));
    rt::gset(n::G_ACKNOWLEDGE, rt::pattern(rt::k(K + 230), &V::Int(0))?);
    rt::gset(n::G_OWN_STATE, rt::pattern(rt::k(K + 231), &V::Int(0))?);
    rt::gset(n::G_OWN_PET, rt::pattern(&rt::add(&rt::add(rt::k(K + 232), &rt::method(rt::k(K + 92 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?], &[])?], &[])?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 233), &V::Int(0))?);
    rt::gset(n::G_PUTTING_REGRETTED, rt::pattern(rt::k(K + 234), &V::Int(0))?);
    rt::gset(n::G_NOT_YET, rt::pattern(rt::k(K + 235), &V::Int(0))?);
    rt::gset(n::G_ESTIMATE, rt::pattern(rt::k(K + 236), &V::Int(0))?);
    rt::gset(n::G_NOTHING_MORE_TO_DO, rt::pattern(rt::k(K + 237), &V::Int(0))?);
    rt::gset(n::G_TREATMENT_STOPPED, rt::pattern(rt::k(K + 238), &V::Int(0))?);
    rt::gset(n::G_MEDICATION_STOPPED, rt::pattern(rt::k(K + 239), &V::Int(0))?);
    rt::gset(n::G_LAST_DRUG, rt::k(K + 240).clone());
    rt::gset(n::G_ON_THE_LAST_DRUG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 241), &rt::g_checked(n::G_LAST_DRUG, "LAST_DRUG")?)?, rt::k(K + 242))?, &rt::g_checked(n::G_LAST_DRUG, "LAST_DRUG")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_SELF_ON_THE_DRUG, rt::pattern(&rt::add(&rt::add(rt::k(K + 243), &rt::g_checked(n::G_LAST_DRUG, "LAST_DRUG")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_says_the_last_drug, rt::def(&SIG_says_the_last_drug, vec![], self::says_the_last_drug));
    rt::gset(n::G_CARE_WHO, rt::pattern(rt::k(K + 244), &V::Int(0))?);
    rt::gset(n::G_DAYS_LEFT, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G_NOT_THE_END, rt::pattern(rt::k(K + 246), &V::Int(0))?);
    rt::gset(n::G_FINAL_DAYS, rt::pattern(rt::k(K + 247), &V::Int(0))?);
    rt::gset(n::G_COULD_BE_DAYS, rt::pattern(rt::k(K + 248), &V::Int(0))?);
    rt::gset(n::G_DAYS_WAIT_FOR, rt::pattern(rt::k(K + 249), &V::Int(0))?);
    rt::gset(n::G_LAST_STAGES, rt::pattern(rt::k(K + 250), &V::Int(0))?);
    rt::gset(n::G_NOT_GETTING_BETTER, rt::pattern(rt::k(K + 251), &V::Int(0))?);
    rt::gset(n::G_GIVEN_UP_ON, rt::pattern(rt::k(K + 252 /* \\bgiven\\s+up\\s+on\\b|\\bhave\\s+given\\s+up\\b|\\bgive\\s+up\\s+on\\b */), &V::Int(0))?);
    rt::gset(n::G_PREPARE, rt::pattern(rt::k(K + 253), &V::Int(0))?);
    rt::gset(n::G_PREPARE_OTHERWISE, rt::pattern(rt::k(K + 254), &V::Int(0))?);
    rt::gset(n::G_OFF_LIFE_SUPPORT, rt::pattern(rt::k(K + 255), &V::Int(0))?);
    rt::gset(n::G_OFF_SUPPORT_WELL, rt::pattern(rt::k(K + 256), &V::Int(0))?);
    rt::gset(n::G_TOLD_US, rt::pattern(rt::k(K + 257), &V::Int(0))?);
    rt::gset(n::G_NOT_WORKING, rt::pattern(rt::k(K + 258), &V::Int(0))?);
    rt::gset(n::G_SERIOUS_CARE, rt::pattern(rt::k(K + 259), &V::Int(0))?);
    rt::gset(n::G_HOSPICE_CARE, rt::pattern(rt::k(K + 260), &V::Int(0))?);
    rt::gset(n::G_HOSPICE_JOB, rt::pattern(rt::k(K + 261), &V::Int(0))?);
    rt::gset(n::G_PALLIATIVE_ITSELF, rt::pattern(rt::k(K + 262 /* \\bpalliative\\b */), &V::Int(0))?);
    rt::gset(n::G_DYING_OTHER, rt::pattern(rt::k(K + 263), &V::Int(0))?);
    rt::gset(n::G_ASK_BARE, rt::pattern(rt::k(K + 264 /* \\b(?:is|was|isn'?t|wasn'?t)\\s+(?:it|that|this)\\b */), &V::Int(0))?);
    rt::gset(n::G_asks_about_the_remains, rt::def(&SIG_asks_about_the_remains, vec![V::Undef, V::None], self::asks_about_the_remains));
    rt::gset(n::G_a_pet_died, rt::def(&SIG_a_pet_died, vec![], self::a_pet_died));
    rt::gset(n::G_PRACTICAL_ASK, rt::pattern(rt::k(K + 265), &V::Int(0))?);
    rt::gset(n::G_ADMINISTRATION, rt::pattern(rt::k(K + 266), &V::Int(2))?);
    rt::gset(n::G_asks_the_administration, rt::def(&SIG_asks_the_administration, vec![], self::asks_the_administration));
    rt::gset(n::G_ADMINISTRATION_KEYS, rt::k(K + 267).clone());
    rt::gset(n::G_administration_keys, rt::def(&SIG_administration_keys, vec![], self::administration_keys));
    rt::gset(n::G_DEFINES, rt::pattern(rt::k(K + 268 /* ^\\s*(?:a|an|the)\\s+[\\w'-]+\\s+(?:says|means|is)\\b */), &V::Int(2))?);
    rt::gset(n::G_THE_DEATH, rt::pattern(rt::k(K + 269), &V::Int(2))?);
    rt::gset(n::G_is_about_the_paperwork, rt::def(&SIG_is_about_the_paperwork, vec![], self::is_about_the_paperwork));
    rt::gset(n::G_OPEN_ASK, rt::pattern(rt::k(K + 270), &V::Int(0))?);
    rt::gset(n::G_GET_THROUGH, rt::pattern(rt::k(K + 271), &V::Int(0))?);
    rt::gset(n::G_GET_THROUGH_TO, rt::pattern(rt::k(K + 272 /* \\bget(?:s|ting)?\\s+through\\s+to\\b */), &V::Int(0))?);
    rt::gset(n::G_GET_THROUGH_DAY, rt::pattern(rt::k(K + 273), &V::Int(0))?);
    rt::gset(n::G_GET_THROUGH_OBJECT, rt::pattern(rt::k(K + 274 /* \\bget(?:ting)?\\s+through\\s+([a-z' ]{1,60}) */), &V::Int(0))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_GET_THROUGH_FILLER, rt::b(B::frozenset, &[rt::k(K + 275).clone()], &[])?);
    rt::gset(n::G_GET_THROUGH_THE_LOSS, rt::b(B::frozenset, &[rt::k(K + 276).clone()], &[])?);
    rt::gset(n::G__a_thing_of_its_own_to_get_through, rt::def(&SIG__a_thing_of_its_own_to_get_through, vec![], self::_a_thing_of_its_own_to_get_through));
    rt::gset(n::G_asks_for_a_decision, rt::def(&SIG_asks_for_a_decision, vec![], self::asks_for_a_decision));
    rt::gset(n::G_BODY_FEELING, rt::pattern(rt::k(K + 277), &V::Int(0))?);
    rt::gset(n::G_feeling_about_the_body, rt::def(&SIG_feeling_about_the_body, vec![], self::feeling_about_the_body));
    rt::gset(n::G_names_a_feeling, rt::def(&SIG_names_a_feeling, vec![], self::names_a_feeling));
    rt::gset(n::G_acknowledges, rt::def(&SIG_acknowledges, vec![], self::acknowledges));
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 278), &V::Int(0))?);
    rt::gset(n::G_FUNERAL_WHEN_REPLIES, rt::k(K + 279).clone());
    rt::gset(n::G__when_asked, rt::def(&SIG__when_asked, vec![], self::_when_asked));
    rt::gset(n::G_a_part_of_the_day_asked, rt::def(&SIG_a_part_of_the_day_asked, vec![], self::a_part_of_the_day_asked));
    rt::gset(n::G_ASKS_ABOUT_THE_FEELING, rt::pattern(rt::k(K + 280), &V::Int(2))?);
    rt::gset(n::G__asks_about_the_feeling, rt::def(&SIG__asks_about_the_feeling, vec![], self::_asks_about_the_feeling));
    rt::gset(n::G_SYMPATHY, rt::pattern(rt::k(K + 281 /* \\b(sympathy|condolence|condolences|bereavement)\\b */), &V::Int(0))?);
    rt::gset(n::G_CARD_WORD, rt::pattern(rt::k(K + 282 /* \\b(card|cards|message|note|letter|text)\\b */), &V::Int(0))?);
    rt::gset(n::G_ASK_FORM, rt::pattern(rt::k(K + 283 /* \\b(should i|do i|can i|how do i|shall i|would you)\\b */), &V::Int(0))?);
    rt::gset(n::G_ASK_WE, rt::pattern(rt::k(K + 284), &V::Int(0))?);
    rt::gset(n::G_ASK_TAIL, rt::pattern(rt::k(K + 285), &V::Int(0))?);
    rt::gset(n::G_PET_ARRANGEMENT, rt::pattern(rt::k(K + 286), &V::Int(0))?);
    rt::gset(n::G_PET, rt::pattern(rt::k(K + 287), &V::Int(0))?);
    rt::gset(n::G_PET_HAS_HAD_ENOUGH_AFTER, rt::k(K + 288).clone());
    rt::gset(n::G_PET_HAS_HAD_ENOUGH, rt::pattern(&rt::add(&rt::add(rt::k(K + 289), &rt::g_checked(n::G_PET_HAS_HAD_ENOUGH_AFTER, "PET_HAS_HAD_ENOUGH_AFTER")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_SPEAKER_HAS_HAD_ENOUGH, rt::pattern(rt::k(K + 290), &V::Int(0))?);
    rt::gset(n::G_SPEAKER_TOO, rt::pattern(rt::k(K + 291), &V::Int(0))?);
    rt::gset(n::G_WISH_FRAME, rt::pattern(rt::k(K + 292), &V::Int(0))?);
    rt::gset(n::G_SPEAKER_TOO_REPLIES, rt::k(K + 293).clone());
    rt::gset(n::G_PET_AT_THE_END, rt::pattern(rt::k(K + 294), &V::Int(0))?);
    rt::gset(n::G_FILLERS, rt::b(B::frozenset, &[rt::k(K + 295).clone()], &[])?);
    rt::gset(n::G_FEELING_WORDS, rt::k(K + 296).clone());
    rt::gset(n::G_FEELING_REPLIES, rt::k(K + 297).clone());
    rt::gset(n::G__feeling, rt::def(&SIG__feeling, vec![], self::_feeling));
    rt::gset(n::G_HELLO_ON_ITS_OWN, rt::pattern(rt::k(K + 298), &V::Int(0))?);
    rt::gset(n::G_HELLO_AFTER, rt::k(K + 299).clone());
    rt::gset(n::G_TIME_SINCE_REPLIES, rt::k(K + 300).clone());
    rt::gset(n::G_ENDING_SINCE_REPLIES, rt::k(K + 301).clone());
    rt::gset(n::G__THE_ONE_WHO_LEFT, rt::k(K + 302).clone());
    rt::gset(n::G_AN_ENDING, rt::pattern(&rt::add(&rt::add(rt::k(K + 303), &rt::g_checked(n::G__THE_ONE_WHO_LEFT, "_THE_ONE_WHO_LEFT")?)?, rt::k(K + 304))?, &V::Int(2))?);
    rt::gset(n::G_A_FEELING_BETTER_ASK, rt::pattern(rt::k(K + 305), &V::Int(2))?);
    rt::gset(n::G_ENDING_FEELINGS_REPLIES, rt::k(K + 306).clone());
    rt::gset(n::G__SPAN_COUNT, rt::k(K + 307).clone());
    rt::gset(n::G_A_SPAN, rt::pattern(&rt::rem(rt::k(K + 308), &rt::g_checked(n::G__SPAN_COUNT, "_SPAN_COUNT")?)?, &V::Int(2))?);
    rt::gset(n::G_A_SPAN_NO_NUMBER, rt::pattern(rt::k(K + 309), &V::Int(2))?);
    rt::gset(n::G_A_SPAN_LEAD, rt::pattern(rt::k(K + 310), &V::Int(2))?);
    rt::gset(n::G_A_SPAN_TAIL, rt::pattern(rt::k(K + 311), &V::Int(2))?);
    rt::gset(n::G_A_SPAN_ELSEWHERE, rt::pattern(rt::k(K + 312), &V::Int(2))?);
    rt::gset(n::G__how_long_since, rt::def(&SIG__how_long_since, vec![], self::_how_long_since));
    rt::gset(n::G_MISS_REPLIES, rt::k(K + 313).clone());
    rt::gset(n::G_MISS_SUBJECT, rt::k(K + 314 /* (?:i|we|i'm|im|i've|ive|we're|were|we've|weve) */).clone());
    rt::gset(n::G_MISS_VERB, rt::pattern(&rt::add(&rt::add(rt::k(K + 208 /* \\b */), &rt::g_checked(n::G_MISS_SUBJECT, "MISS_SUBJECT")?)?, rt::k(K + 315))?, &V::Int(2))?);
    rt::gset(n::G_MISS_PEOPLE, rt::bit_or(&rt::g_checked(n::G_PEOPLE, "PEOPLE")?, &rt::b(B::frozenset, &[rt::k(K + 316).clone()], &[])?)?);
    rt::gset(n::G_MISS_NOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 317 /* \\b(?:my|our|his|her|their)\\s+(?:[a-z]+\\s+){0,2}(?: */), &rt::method(rt::k(K + 92 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MISS_PEOPLE, "MISS_PEOPLE")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_MISS_NOT_BETWEEN, rt::pattern(rt::k(K + 318), &V::Int(2))?);
    rt::gset(n::G_MISS_TAIL, rt::pattern(rt::k(K + 319), &V::Int(2))?);
    rt::gset(n::G_MISS_ANIMALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 320))?], &[])?);
    rt::gset(n::G_MISS_ANIMAL_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 321))?], &[])?);
    rt::gset(n::G_MISS_PRONOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 208 /* \\b */), &rt::g_checked(n::G_MISS_SUBJECT, "MISS_SUBJECT")?)?, rt::k(K + 322))?, &V::Int(2))?);
    rt::gset(n::G_MISS_NOT, rt::pattern(rt::k(K + 323), &V::Int(2))?);
    rt::gset(n::G_ASK_AT_START, rt::pattern(rt::k(K + 324), &V::Int(2))?);
    rt::gset(n::G__missing_someone, rt::def(&SIG__missing_someone, vec![], self::_missing_someone));
    rt::gset(n::G_FEELING_STATES, rt::b(B::frozenset, &[rt::k(K + 325).clone()], &[])?);
    rt::gset(n::G_FEELING_ASK, rt::pattern(rt::k(K + 326), &V::Int(2))?);
    rt::gset(n::G_FEELING_ONLY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 327))?], &[])?);
    rt::gset(n::G_FEELING_PERSON_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::k(K + 328).clone()], &[])?, &rt::g_checked(n::G_MISS_PEOPLE, "MISS_PEOPLE")?)?);
    rt::gset(n::G__a_question_about_the_feeling, rt::def(&SIG__a_question_about_the_feeling, vec![], self::_a_question_about_the_feeling));
    rt::gset(n::G_GRIEF_SELF, rt::b(B::frozenset, &[rt::k(K + 329).clone()], &[])?);
    rt::gset(n::G_FAMILY, rt::b(B::frozenset, &[rt::k(K + 330).clone()], &[])?);
    rt::gset(n::G_SELF_OPENERS, rt::k(K + 331).clone());
    rt::gset(n::G_SELF_NOUNS, rt::b(B::frozenset, &[rt::k(K + 332).clone()], &[])?);
    rt::gset(n::G_WHEN_WORDS, rt::b(B::frozenset, &[rt::k(K + 333).clone()], &[])?);
    rt::gset(n::G_GRIEF_REFERRING, rt::k(K + 334).clone());
    rt::gset(n::G_GRIEF_POINTS_BACK, rt::pattern(rt::k(K + 335), &V::Int(2))?);
    rt::gset(n::G_GRIEF_OBJECTS, rt::k(K + 336).clone());
    rt::gset(n::G_REFERS_TO_THEM, rt::pattern(rt::k(K + 337 /* \\b(?:him|her|them|his|hers|their)\\b */), &V::Int(0))?);
    rt::gset(n::G_IDEA_ASK, rt::pattern(rt::k(K + 338), &V::Int(0))?);
    rt::gset(n::G_THREAD_TOPICS, rt::b(B::frozenset, &[rt::k(K + 339).clone()], &[])?);
    rt::gset(n::G_THEM, rt::k(K + 340).clone());
    rt::gset(n::G_ABSENCE, rt::pattern(&rt::add(&rt::add(rt::k(K + 341), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 342))?, &V::Int(0))?);
    rt::gset(n::G_STILL_LAYING, rt::pattern(rt::k(K + 343), &V::Int(2))?);
    rt::gset(n::G_STILL_WITHOUT, rt::pattern(rt::k(K + 344), &V::Int(2))?);
    rt::gset(n::G_STILL_CRYING, rt::pattern(rt::k(K + 345), &V::Int(2))?);
    rt::gset(n::G_STILL_AT_THE_DOOR, rt::pattern(rt::k(K + 346), &V::Int(2))?);
    rt::gset(n::G_STILL_SEEING, rt::pattern(&rt::add(&rt::add(rt::k(K + 347), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 208 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_THE_ROUTINE_REPLIES, rt::k(K + 348).clone());
    rt::gset(n::G_THE_JOBS_FOR_THEM_REPLIES, rt::k(K + 349).clone());
    rt::gset(n::G_THE_HOUSE_REPLIES, rt::k(K + 350).clone());
    rt::gset(n::G_THE_CANNOT_STOP_REPLIES, rt::k(K + 351).clone());
    rt::gset(n::G_THE_HABIT_REPLIES, rt::k(K + 352).clone());
    rt::gset(n::G__an_ask_in_the_line, rt::def(&SIG__an_ask_in_the_line, vec![], self::_an_ask_in_the_line));
    rt::gset(n::G_STILL_DOING_FOR_THEM, rt::pattern(rt::k(K + 353), &V::Int(2))?);
    rt::gset(n::G_HABIT_PATTERNS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_STILL_LAYING, "STILL_LAYING")?, rt::g_checked(n::G_THE_ROUTINE_REPLIES, "THE_ROUTINE_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_STILL_DOING_FOR_THEM, "STILL_DOING_FOR_THEM")?, rt::g_checked(n::G_THE_JOBS_FOR_THEM_REPLIES, "THE_JOBS_FOR_THEM_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_STILL_WITHOUT, "STILL_WITHOUT")?, rt::g_checked(n::G_THE_HOUSE_REPLIES, "THE_HOUSE_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_STILL_CRYING, "STILL_CRYING")?, rt::g_checked(n::G_THE_CANNOT_STOP_REPLIES, "THE_CANNOT_STOP_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_STILL_SEEING, "STILL_SEEING")?, rt::g_checked(n::G_THE_HABIT_REPLIES, "THE_HABIT_REPLIES")?]), V::tuple(vec![rt::g_checked(n::G_STILL_AT_THE_DOOR, "STILL_AT_THE_DOOR")?, rt::g_checked(n::G_THE_HABIT_REPLIES, "THE_HABIT_REPLIES")?])]));
    rt::gset(n::G__still_here, rt::def(&SIG__still_here, vec![], self::_still_here));
    rt::gset(n::G__a_habit_in, rt::def(&SIG__a_habit_in, vec![], self::_a_habit_in));
    rt::gset(n::G_AFTER_REPLIES, rt::k(K + 354).clone());
    rt::gset(n::G_GRIEF_FEELINGS, rt::b(B::frozenset, &[rt::k(K + 355).clone()], &[])?);
    rt::gset(n::G_GRIEF_SELF, rt::b(B::frozenset, &[rt::k(K + 329).clone()], &[])?);
    rt::gset(n::G_FAMILY, rt::b(B::frozenset, &[rt::k(K + 330).clone()], &[])?);
    rt::gset(n::G_SELF_OPENERS, rt::k(K + 331).clone());
    rt::gset(n::G_SELF_NOUNS, rt::b(B::frozenset, &[rt::k(K + 332).clone()], &[])?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_WHEN_WORDS, rt::b(B::frozenset, &[rt::k(K + 333).clone()], &[])?);
    rt::gset(n::G_GRIEF_REFERRING, rt::k(K + 334).clone());
    rt::gset(n::G_GRIEF_POINTS_BACK, rt::pattern(rt::k(K + 335), &V::Int(2))?);
    rt::gset(n::G_GRIEF_OBJECTS, rt::k(K + 336).clone());
    rt::gset(n::G_REFERS_TO_THEM, rt::pattern(rt::k(K + 337 /* \\b(?:him|her|them|his|hers|their)\\b */), &V::Int(0))?);
    rt::gset(n::G_IDEA_ASK, rt::pattern(rt::k(K + 338), &V::Int(0))?);
    rt::gset(n::G_THREAD_TOPICS, rt::b(B::frozenset, &[rt::k(K + 339).clone()], &[])?);
    rt::gset(n::G_THEM, rt::k(K + 340).clone());
    rt::gset(n::G_ABSENCE, rt::pattern(&rt::add(&rt::add(rt::k(K + 341), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 342))?, &V::Int(0))?);
    rt::gset(n::G_REASSURING, rt::pattern(rt::k(K + 356), &V::Int(0))?);
    rt::gset(n::G_PEACE_IS_MINE, rt::pattern(rt::k(K + 357), &V::Int(0))?);
    rt::gset(n::G_WOULD_HAVE, rt::pattern(rt::k(K + 358), &V::Int(0))?);
    rt::gset(n::G_OCCASION, rt::pattern(rt::k(K + 359), &V::Int(0))?);
    rt::gset(n::G_WITHOUT, rt::pattern(rt::k(K + 360 /* \\bwithout\\s+(?:my|our|his|her|them|him|mum|dad)\\b */), &V::Int(0))?);
    rt::gset(n::G_TRADITION, rt::pattern(rt::k(K + 361), &V::Int(0))?);
    rt::gset(n::G_STILL_KEEP, rt::pattern(rt::k(K + 362), &V::Int(0))?);
    rt::gset(n::G_DAY_THING, rt::pattern(rt::k(K + 363), &V::Int(0))?);
    rt::gset(n::G_DAY_QUESTION, rt::pattern(rt::k(K + 364), &V::Int(0))?);
    rt::gset(n::G_KEEPS, V::tuple(vec![rt::g_checked(n::G_TRADITION, "TRADITION")?, rt::g_checked(n::G_STILL_KEEP, "STILL_KEEP")?]));
    rt::gset(n::G_FUNERAL, rt::pattern(rt::k(K + 365 /* \\b(funeral|memorial|service|viewing|burial|cremation)\\b */), &V::Int(0))?);
    rt::gset(n::G_FUNERALS, rt::pattern(rt::k(K + 366), &V::Int(0))?);
    rt::gset(n::G_TELL_CHILD, rt::pattern(rt::k(K + 367), &V::Int(0))?);
    rt::gset(n::G_YEAR_OLD, rt::pattern(rt::k(K + 368 /* \\d+\\s*(?:year|yr)s?[\\s-]*old */), &V::Int(0))?);
    rt::gset(n::G__telling_a_child, rt::def(&SIG__telling_a_child, vec![], self::_telling_a_child));
    rt::gset(n::G_PRONOUN, rt::b(B::frozenset, &[rt::k(K + 49).clone()], &[])?);
    rt::gset(n::G_marks_a_day, rt::def(&SIG_marks_a_day, vec![V::Undef, V::Bool(false)], self::marks_a_day));
    rt::gset(n::G_ASKS_ABOUT_THE_DAY, rt::pattern(rt::k(K + 369), &V::Int(0))?);
    rt::gset(n::G_asks_what_to_do, rt::def(&SIG_asks_what_to_do, vec![], self::asks_what_to_do));
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__about_them, rt::def(&SIG__about_them, vec![], self::_about_them));
    rt::gset(n::G__about_family, rt::def(&SIG__about_family, vec![], self::_about_family));
    rt::gset(n::G__own_state, rt::def(&SIG__own_state, vec![], self::_own_state));
    rt::gset(n::G_TIME_OF_DAY, rt::pattern(rt::k(K + 370 /* ^\\s*the\\s+(?:mornings?|nights?|evenings?|weekends?|days?)\\b */), &V::Int(0))?);
    rt::gset(n::G_STATE_TAIL, rt::b(B::frozenset, &[rt::k(K + 371).clone()], &[])?);
    rt::gset(n::G__state_describes_them, rt::def(&SIG__state_describes_them, vec![], self::_state_describes_them));
    rt::gset(n::G_BODY_STATE, rt::b(B::frozenset, &[rt::k(K + 372).clone()], &[])?);
    rt::gset(n::G_THEMSELVES, rt::pattern(rt::k(K + 373 /* \\b(?:i|im|i'm|me|my|myself)\\b */), &V::Int(0))?);
    rt::gset(n::G_ASK_NORMAL, rt::pattern(rt::k(K + 374 /* ^is (?:it|that) normal\\b */), &V::Int(0))?);
    rt::gset(n::G_NORMAL_TO_FEEL, rt::pattern(rt::k(K + 375), &V::Int(0))?);
    rt::gset(n::G_QUANTITY, rt::pattern(rt::k(K + 376 /* \\bhow (?:much|many)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_body_is_theirs, rt::def(&SIG__the_body_is_theirs, vec![], self::_the_body_is_theirs));
    rt::gset(n::G_MEASURE_TOPICS, rt::b(B::frozenset, &[rt::k(K + 377).clone()], &[])?);
    rt::gset(n::G_BODY_ANSWER, rt::b(B::frozenset, &[rt::k(K + 378).clone()], &[])?);
    rt::gset(n::G__a_body_with_its_own_answer, rt::def(&SIG__a_body_with_its_own_answer, vec![], self::_a_body_with_its_own_answer));
    rt::gset(n::G__names_a_subject, rt::def(&SIG__names_a_subject, vec![], self::_names_a_subject));
    rt::gset(n::G__own_subject, rt::def(&SIG__own_subject, vec![], self::_own_subject));
    rt::gset(n::G_STILL_ABOUT_THEM, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G_ABOUT_THEM_OPENS, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G_MISSING_SAID_AGAIN, rt::pattern(rt::k(K + 381), &V::Int(2))?);
    rt::gset(n::G__hands_over_a_detail, rt::def(&SIG__hands_over_a_detail, vec![], self::_hands_over_a_detail));
    rt::gset(n::G__thread_pool, rt::def(&SIG__thread_pool, vec![], self::_thread_pool));
    rt::gset(n::G__CONTRACTED, rt::pattern(rt::k(K + 382), &V::Int(0))?);
    rt::gset(n::G__PEOPLE_PRONOUNS, rt::b(B::frozenset, &[rt::k(K + 383).clone()], &[])?);
    rt::gset(n::G_DYING_TO, rt::pattern(rt::k(K + 384), &V::Int(0))?);
    rt::gset(n::G__NOT_A_CONTRACTION, rt::b(B::frozenset, &[rt::k(K + 385).clone()], &[])?);
    rt::gset(n::G__CAN_BE_DYING, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_PEOPLE, "PEOPLE")?], &[])?, &rt::g_checked(n::G__PEOPLE_PRONOUNS, "_PEOPLE_PRONOUNS")?)?);
    rt::gset(n::G__spoken, rt::def(&SIG__spoken, vec![], self::_spoken));
    rt::gset(n::G__tight, rt::def(&SIG__tight, vec![], self::_tight));
    rt::gset(n::G__their_thing_after, rt::def(&SIG__their_thing_after, vec![], self::_their_thing_after));
    rt::gset(n::G__another_person, rt::def(&SIG__another_person, vec![], self::_another_person));
    rt::gset(n::G__a_thing_of_theirs, rt::def(&SIG__a_thing_of_theirs, vec![], self::_a_thing_of_theirs));
    rt::gset(n::G__a_role_phrase, rt::def(&SIG__a_role_phrase, vec![], self::_a_role_phrase));
    rt::gset(n::G__has_person, rt::def(&SIG__has_person, vec![], self::_has_person));
    rt::gset(n::G__object_died, rt::def(&SIG__object_died, vec![], self::_object_died));
    rt::gset(n::G_FINDABLE, rt::k(K + 386).clone());
    rt::gset(n::G_LOST_THING_TO_FIND, rt::pattern(&rt::add(&rt::add(rt::k(K + 387), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_CANT_FIND_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 388), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_LEFT_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 389), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_REMEMBER_NOT_WHERE, rt::pattern(&rt::add(&rt::add(rt::k(K + 390), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_KEEP_LOSING_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 391), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_KEPT_GOING_MISSING, rt::pattern(&rt::add(&rt::add(rt::k(K + 392 /* \\b(?:my|our|his|her|their|the)\\s+(?: */), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 393))?, &V::Int(0))?);
    rt::gset(n::G_GONE_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 394 /* \\b(?:my|our|his|her|their)\\s+(?: */), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 395))?, &V::Int(0))?);
    rt::gset(n::G_WHERE_IS_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 396), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 159 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_WHERE_I_PUT_IT, rt::pattern(rt::k(K + 397), &V::Int(0))?);
    rt::gset(n::G_NOT_MISLAID, rt::bit_or(&rt::g_checked(n::G_PEOPLE, "PEOPLE")?, &rt::b(B::frozenset, &[rt::k(K + 398).clone()], &[])?)?);
    rt::gset(n::G_NOT_A_THING_NEXT, rt::b(B::frozenset, &[rt::k(K + 399).clone()], &[])?);
    rt::gset(n::G__where_i_put_it, rt::def(&SIG__where_i_put_it, vec![], self::_where_i_put_it));
    rt::gset(n::G_WHERE_IS_THING_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 400), &rt::g_checked(n::G_FINDABLE, "FINDABLE")?)?, rt::k(K + 401 /* )\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_LOCKED_OUT, rt::pattern(rt::k(K + 402), &V::Int(0))?);
    rt::gset(n::G_NOT_A_DOOR, rt::pattern(rt::k(K + 403), &V::Int(0))?);
    rt::gset(n::G_CAR_LOCK_OUT, rt::pattern(rt::k(K + 404), &V::Int(0))?);
    rt::gset(n::G_locked_out, rt::def(&SIG_locked_out, vec![], self::locked_out));
    rt::gset(n::G_locked_out_of_the_car, rt::def(&SIG_locked_out_of_the_car, vec![], self::locked_out_of_the_car));
    rt::gset(n::G__readable, rt::def(&SIG__readable, vec![], self::_readable));
    rt::gset(n::G_lost_thing_to_find, rt::def(&SIG_lost_thing_to_find, vec![], self::lost_thing_to_find));
    rt::gset(n::G_FOUND_WHAT_WAS_LOST, rt::pattern(rt::k(K + 405), &V::Int(0))?);
    rt::gset(n::G_keeps_losing_thing, rt::def(&SIG_keeps_losing_thing, vec![], self::keeps_losing_thing));
    rt::gset(n::G_found_what_was_lost, rt::def(&SIG_found_what_was_lost, vec![], self::found_what_was_lost));
    rt::gset(n::G_lost_in_a_place, rt::def(&SIG_lost_in_a_place, vec![], self::lost_in_a_place));
    rt::gset(n::G_SHED, rt::pattern(rt::k(K + 406), &V::Int(0))?);
    rt::gset(n::G__shed_after, rt::def(&SIG__shed_after, vec![], self::_shed_after));
    rt::gset(n::G_FEARED_NOT_YET, rt::pattern(rt::k(K + 407), &V::Int(2))?);
    rt::gset(n::G__feared_not_done, rt::def(&SIG__feared_not_done, vec![], self::_feared_not_done));
    rt::gset(n::G__lost_in_a_place_after, rt::def(&SIG__lost_in_a_place_after, vec![], self::_lost_in_a_place_after));
    rt::gset(n::G__can_die, rt::def(&SIG__can_die, vec![], self::_can_die));
    rt::gset(n::G_lost_a_thing, rt::def(&SIG_lost_a_thing, vec![], self::lost_a_thing));
    rt::gset(n::G_words_of, rt::def(&SIG_words_of, vec![], self::words_of));
    rt::gset(n::G_PET_DIED, rt::pattern(rt::k(K + 408), &V::Int(0))?);
    rt::gset(n::G__brought_in_prey, rt::def(&SIG__brought_in_prey, vec![], self::_brought_in_prey));
    rt::gset(n::G_IT_DIED, rt::pattern(rt::k(K + 409 /* \\bit\\s+(?:just\\s+|has\\s+|had\\s+|finally\\s+)?(?:died|dies)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_pronoun_is_what_died, rt::def(&SIG__a_pronoun_is_what_died, vec![], self::_a_pronoun_is_what_died));
    rt::gset(n::G_a_thing_stopped, rt::def(&SIG_a_thing_stopped, vec![V::Undef, V::None], self::a_thing_stopped));
    rt::gset(n::G_reads_as_loss, rt::def(&SIG_reads_as_loss, vec![V::Undef, V::None, V::Bool(false)], self::reads_as_loss));
    rt::gset(n::G__accident_death, rt::def(&SIG__accident_death, vec![], self::_accident_death));
    rt::gset(n::G__owned_deathable, rt::def(&SIG__owned_deathable, vec![], self::_owned_deathable));
    rt::gset(n::G__passed_on, rt::def(&SIG__passed_on, vec![], self::_passed_on));
    rt::gset(n::G__passed_alone, rt::def(&SIG__passed_alone, vec![], self::_passed_alone));
    rt::gset(n::G__death_noun, rt::def(&SIG__death_noun, vec![], self::_death_noun));
    rt::gset(n::G__unnamed_person, rt::def(&SIG__unnamed_person, vec![], self::_unnamed_person));
    rt::gset(n::G_PASSIVE_AUX, rt::k(K + 410).clone());
    rt::gset(n::G_REMAINS, rt::k(K + 411).clone());
    rt::gset(n::G_BURIABLE, rt::k(K + 412).clone());
    rt::gset(n::G__buried_person, rt::def(&SIG__buried_person, vec![V::Undef, V::Undef, V::Bool(false)], self::_buried_person));
    rt::gset(n::G__put_down, rt::def(&SIG__put_down, vec![], self::_put_down));
    rt::gset(n::G__names_a_stored_pet, rt::def(&SIG__names_a_stored_pet, vec![], self::_names_a_stored_pet));
    rt::gset(n::G__has_pet, rt::def(&SIG__has_pet, vec![], self::_has_pet));
    rt::gset(n::G__a_person_dying, rt::def(&SIG__a_person_dying, vec![], self::_a_person_dying));
    rt::gset(n::G__a_hard_time_that_is_theirs, rt::def(&SIG__a_hard_time_that_is_theirs, vec![], self::_a_hard_time_that_is_theirs));
    rt::gset(n::G_CHILDS_OWN_LOSS, rt::pattern(rt::k(K + 413), &V::Int(2))?);
    rt::gset(n::G_whose, rt::def(&SIG_whose, vec![], self::whose));
    rt::gset(n::G_RELATIVE_PET_REPLIES, rt::k(K + 414).clone());
    rt::gset(n::G_STRANGER_ANIMAL_REPLIES, rt::k(K + 415).clone());
    rt::gset(n::G_TWO_WORD_PETS, rt::k(K + 416).clone());
    rt::gset(n::G_PLURAL_PAIRS, rt::k(K + 417).clone());
    rt::gset(n::G_one_of, rt::def(&SIG_one_of, vec![], self::one_of));
    rt::gset(n::G_DEATH_WORD, rt::pattern(rt::k(K + 418), &V::Int(0))?);
    rt::gset(n::G_the_animal, rt::def(&SIG_the_animal, vec![], self::the_animal));
    rt::gset(n::G_named_animal, rt::def(&SIG_named_animal, vec![], self::named_animal));
    rt::gset(n::G_a_relative_pet, rt::def(&SIG_a_relative_pet, vec![], self::a_relative_pet));
    rt::gset(n::G_a_strangers_animal, rt::def(&SIG_a_strangers_animal, vec![], self::a_strangers_animal));
    rt::gset(n::G_SWAP_ASK, rt::pattern(rt::k(K + 419), &V::Int(0))?);
    rt::gset(n::G_SWAP_MOST_WORDS, V::Int(8));
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 420), &V::Int(2))?);
    rt::gset(n::G_A_SWAP_INHERITS, rt::pattern(rt::k(K + 421), &V::Int(0))?);
    rt::gset(n::G__a_swap_of_the_question_before, rt::def(&SIG__a_swap_of_the_question_before, vec![], self::_a_swap_of_the_question_before));
    rt::gset(n::G__still_ahead, rt::def(&SIG__still_ahead, vec![], self::_still_ahead));
    rt::gset(n::G__HELPERS, rt::pattern(rt::k(K + 422), &V::Int(2))?);
    rt::gset(n::G__less_what_was_said, rt::def(&SIG__less_what_was_said, vec![], self::_less_what_was_said));
    rt::gset(n::G_KEEPING_JUDGED, rt::pattern(rt::k(K + 423), &V::Int(0))?);
    rt::gset(n::G_ENDING_ASKED, rt::pattern(rt::k(K + 424), &V::Int(0))?);
    rt::gset(n::G_KEEPING_GOING_REPLIES, rt::k(K + 425).clone());
    rt::gset(n::G_IS_IT_TIME_REPLIES, rt::k(K + 426).clone());
    rt::gset(n::G__an_animal_in_the_chat, rt::def(&SIG__an_animal_in_the_chat, vec![V::Undef, V::Int(6)], self::_an_animal_in_the_chat));
    rt::gset(n::G__keeping_going, rt::def(&SIG__keeping_going, vec![], self::_keeping_going));
    rt::gset(n::G__first_days, rt::def(&SIG__first_days, vec![], self::_first_days));
    rt::gset(n::G_SAY_GOODBYE, rt::pattern(rt::k(K + 427), &V::Int(0))?);
    rt::gset(n::G_SAY_TO_WHO, rt::pattern(rt::k(K + 428), &V::Int(0))?);
    rt::gset(n::G_VISIT_TARGETS, rt::b(B::frozenset, &[rt::k(K + 429).clone()], &[])?);
    rt::gset(n::G__the_visit_ask, rt::def(&SIG__the_visit_ask, vec![], self::_the_visit_ask));
    rt::gset(n::G__the_animal_of, rt::def(&SIG__the_animal_of, vec![], self::_the_animal_of));
    rt::gset(n::G__grief_replies, rt::def(&SIG__grief_replies, vec![], self::_grief_replies));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G__a_colour_is_worn, rt::def(&SIG__a_colour_is_worn, vec![], self::_a_colour_is_worn));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::Undef, V::None, V::None, V::None], self::reply_for));
    rt::gset(n::G_RITUAL, rt::pattern(rt::k(K + 430), &V::Int(0))?);
    rt::gset(n::G_RITUAL_PERSON, rt::pattern(rt::k(K + 431), &V::Int(0))?);
    rt::gset(n::G_THREAD_TURNS, V::Int(6));
    rt::gset(n::G_asks_anything, rt::def(&SIG_asks_anything, vec![V::Undef, V::None], self::asks_anything));
    rt::gset(n::G_PAPER_ASK, rt::pattern(rt::k(K + 432), &V::Int(0))?);
    rt::gset(n::G_GIFT_THING_ASK, rt::pattern(rt::k(K + 433), &V::Int(0))?);
    rt::gset(n::G_IN_CARE, rt::pattern(rt::k(K + 434 /* \\b(?:hospice|hospital|ward|icu|hdu|hospice bed)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_BEDSIDE, rt::pattern(rt::k(K + 435), &V::Int(0))?);
    rt::gset(n::G__a_gift_for_someone_in_care, rt::def(&SIG__a_gift_for_someone_in_care, vec![], self::_a_gift_for_someone_in_care));
    rt::gset(n::G_is_practical_ask, rt::def(&SIG_is_practical_ask, vec![V::Undef, V::None], self::is_practical_ask));
    rt::gset(n::G_POOLS, rt::add(&V::tuple(vec![rt::g_checked(n::G_LOSS_REPLIES, "LOSS_REPLIES")?, rt::g_checked(n::G_SAY_REPLIES, "SAY_REPLIES")?, rt::g_checked(n::G_CARD_REPLIES, "CARD_REPLIES")?, rt::g_checked(n::G_GRIEF_REPLIES, "GRIEF_REPLIES")?, rt::g_checked(n::G_FUNERAL_REPLIES, "FUNERAL_REPLIES")?, rt::g_checked(n::G_FUNERAL_COST_COMPARE_REPLIES, "FUNERAL_COST_COMPARE_REPLIES")?, rt::g_checked(n::G_FUNERAL_HELP_REPLIES, "FUNERAL_HELP_REPLIES")?, rt::g_checked(n::G_REMEMBER_REPLIES, "REMEMBER_REPLIES")?, rt::g_checked(n::G_FUNERAL_WHEN_REPLIES, "FUNERAL_WHEN_REPLIES")?, rt::g_checked(n::G_AFTER_REPLIES, "AFTER_REPLIES")?, rt::g_checked(n::G_HELLO_AFTER, "HELLO_AFTER")?, rt::g_checked(n::G_MISS_REPLIES, "MISS_REPLIES")?, rt::g_checked(n::G_THE_ROUTINE_REPLIES, "THE_ROUTINE_REPLIES")?, rt::g_checked(n::G_THE_HOUSE_REPLIES, "THE_HOUSE_REPLIES")?, rt::g_checked(n::G_THE_CANNOT_STOP_REPLIES, "THE_CANNOT_STOP_REPLIES")?, rt::g_checked(n::G_THE_HABIT_REPLIES, "THE_HABIT_REPLIES")?, rt::g_checked(n::G_THE_JOBS_FOR_THEM_REPLIES, "THE_JOBS_FOR_THEM_REPLIES")?, rt::g_checked(n::G_GETTING_THROUGH_REPLIES, "GETTING_THROUGH_REPLIES")?]), &rt::b(B::tuple, &[rt::method(&rt::g_checked(n::G_FEELING_REPLIES, "FEELING_REPLIES")?, "values", &[], &[])?], &[])?)?);
    rt::gset(n::G_SAFETY_MODULES, rt::k(K + 436).clone());
    rt::gset(n::G_FALLBACK_MODULES, rt::k(K + 437).clone());
    rt::gset(n::G_ENDING_TURNS, V::Int(3));
    rt::gset(n::G__an_ending_in_the_chat, rt::def(&SIG__an_ending_in_the_chat, vec![], self::_an_ending_in_the_chat));
    rt::gset(n::G_continues, rt::def(&SIG_continues, vec![], self::continues));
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
