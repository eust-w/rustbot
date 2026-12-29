//! Generated from `bot/knowledge/family.py` by tools/py2rs.py.
//!
//! Family, parenting, friends and relationships: everyday advice, kept as data.
//!
//! The answers lane owns this domain. One Entry per situation people bring up (a child
//! starting secondary school, a friend who forgot a birthday, a toddler's tantrum), keyed
//! by the meaning words that identify it and phrased the way a sensible friend would put
//! it: the practical thing first, then the detail that makes it work.
//!
//! The matcher in bot/knowledge/lookup.py finds the entry; bot/modules/answers.py answers.
//! Keys are deliberately narrow: a line that only mentions a child or a friend in passing
//! does not score MIN_SCORE, so it falls through instead of getting advice it never asked
//! for. Nothing here diagnoses anyone: where something may need a professional (a child who
//! stops eating or sleeping, a relationship that is unsafe), the reply says so and points
//! that way.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 176;
const K: u32 = 23242;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15118;
    pub const G_string: u32 = 15119;
    pub const G_pets: u32 = 15120;
    pub const G_not_a_fight_about_clothes: u32 = 15121;
    pub const G_a_repair_is_open: u32 = 15122;
    pub const G_owns_the_deed: u32 = 15123;
    pub const G_asks_how_often: u32 = 15124;
    pub const G_entry: u32 = 15125;
    pub const G_a_broken_heart_shape: u32 = 15126;
    pub const G_PERSON_WORDS: u32 = 15127;
    pub const G_TOLD_OFF: u32 = 15128;
    pub const G_screens_are_a_childs: u32 = 15129;
    pub const G_ANSWERS: u32 = 15130;
    pub const G__AN_EYE_IN_THE_LINE: u32 = 15131;
    pub const G__GLASS_IN_A_THING: u32 = 15132;
    pub const G__not_a_thing_made_of_glass: u32 = 15133;
    pub const G__ASKS_THE_AGE: u32 = 15134;
    pub const G__A_BOY: u32 = 15135;
    pub const G__A_GIRL: u32 = 15136;
    pub const G__the_child_pronouns: u32 = 15137;
    pub const G__DUMMY_BABY: u32 = 15138;
    pub const G__DUMMY_HABIT: u32 = 15139;
    pub const G__DUMMY_OLDER: u32 = 15140;
    pub const G__the_dummy_answer: u32 = 15141;
    pub const G__a_phone_rule_and_an_age: u32 = 15142;
    pub const G__MONEY_IN_THE_LINE: u32 = 15143;
    pub const G__A_CAFFEINE_DRINK: u32 = 15144;
    pub const G__A_BARE_LEAK: u32 = 15145;
    pub const G__A_CLOTH_OR_A_WASH: u32 = 15146;
    pub const G__a_leak_is_not_a_strip: u32 = 15147;
    pub const G__A_NO_CAFFEINE: u32 = 15148;
    pub const G_OTHER_PUMP: u32 = 15149;
    pub const G__not_a_machine_pump: u32 = 15150;
    pub const G__not_a_real_coffee: u32 = 15151;
    pub const G__TAKEN_PERSON: u32 = 15152;
    pub const G__TAKING_SOMEBODY: u32 = 15153;
    pub const G__HANDED_BACK: u32 = 15154;
    pub const G__not_a_trip_out: u32 = 15155;
    pub const G__not_a_debt_or_a_trip: u32 = 15156;
    pub const G__not_a_debt: u32 = 15157;
    pub const G__A_ROLE_IN_A_WEDDING: u32 = 15158;
    pub const G__a_role_in_a_wedding: u32 = 15159;
    pub const G__A_NAME_IS_ASKED: u32 = 15160;
    pub const G__the_question_is_a_name: u32 = 15161;
    pub const G__GIVING_UP_ON: u32 = 15162;
    pub const G__GIVING_UP_A_PERSON: u32 = 15163;
    pub const G__a_giving_up_on_a_person: u32 = 15164;
    pub const G__WAKING_UP: u32 = 15165;
    pub const G__A_DEATH: u32 = 15166;
    pub const G__a_waking_is_not_a_wake: u32 = 15167;
    pub const G__the_debt_is_money: u32 = 15168;
    pub const G__BABY_IN_THE_WATER: u32 = 15169;
    pub const G__a_baby_in_the_water: u32 = 15170;
    pub const G__not_a_line_about_a_bath: u32 = 15171;
    pub const G__CHILD_IN_THE_LINE: u32 = 15172;
    pub const G__a_childs_morning: u32 = 15173;
    pub const G_UNWELL_CHILD: u32 = 15174;
    pub const G__ADULT_RELATION: u32 = 15175;
    pub const G__UNDER_THREE_MONTHS: u32 = 15176;
    pub const G__TWO_MONTHS_UP: u32 = 15177;
    pub const G__medicine_for_a_young_baby: u32 = 15178;
    pub const G_OFF_SICKNESS: u32 = 15179;
    pub const G_OFF_FEVER: u32 = 15180;
    pub const G_OFF_POX: u32 = 15181;
    pub const G_OFF_ANTIBIOTIC: u32 = 15182;
    pub const G_OFF_MILD: u32 = 15183;
    pub const G_OFF_MILD_LEADS: u32 = 15184;
    pub const G_OFF_SCHOOL_ASKS: u32 = 15185;
    pub const G__asks_the_exclusion_question: u32 = 15186;
    pub const G__milk_tooth: u32 = 15187;
    pub const G__off_school: u32 = 15188;
    pub const G__AGE_WORDS: u32 = 15189;
    pub const G__CHILD_SAID: u32 = 15190;
    pub const G__AGE_DIGITS: u32 = 15191;
    pub const G__AGE_WORD_FORM: u32 = 15192;
    pub const G__A_CHILD_OF_AGE: u32 = 15193;
    pub const G__A_CHILD_OF_AGE_IN_WORDS: u32 = 15194;
    pub const G__A_CHILD_NAMED: u32 = 15195;
    pub const G__A_CHILD_IS_AGE: u32 = 15196;
    pub const G__AGE_TOO_YOUNG: u32 = 15197;
    pub const G__TEEN_SAID: u32 = 15198;
    pub const G__BED_CLOCK: u32 = 15199;
    pub const G__CHILD_BANDS: u32 = 15200;
    pub const G__CHILD_CHART: u32 = 15201;
    pub const G__child_age: u32 = 15202;
    pub const G__NOT_AN_AGE_AFTER: u32 = 15203;
    pub const G__any_age_in: u32 = 15204;
    pub const G__the_child_age_in_the_chat: u32 = 15205;
    pub const G__said_bedtime: u32 = 15206;
    pub const G__an: u32 = 15207;
    pub const G__a: u32 = 15208;
    pub const G__clock_words: u32 = 15209;
    pub const G__child_bedtime: u32 = 15210;
    pub const G_CHILD_WEIGHT: u32 = 15211;
    pub const G_A_CHILD: u32 = 15212;
    pub const G_CHILD_WEIGHT_BY_AGE: u32 = 15213;
    pub const G_NOT_GAINING: u32 = 15214;
    pub const G_GROWTH_SPURT: u32 = 15215;
    pub const G_ANNOUNCEMENT_WEIGHT: u32 = 15216;
    pub const G_QUESTION_WEIGHT: u32 = 15217;
    pub const G_BIRTH_WEIGHT: u32 = 15218;
    pub const G_CONCERNED_WEIGHT: u32 = 15219;
    pub const G__AT_WORK: u32 = 15220;
    pub const G__FRIENDS_FEELING: u32 = 15221;
    pub const G__FRIENDS_CLUBS: u32 = 15222;
    pub const G__FRIENDS_WORK: u32 = 15223;
    pub const G__TEEN_WORDS: u32 = 15224;
    pub const G__TEEN_FIGURE: u32 = 15225;
    pub const G__TEEN_AGE: u32 = 15226;
    pub const G__a_teenager_is_named: u32 = 15227;
    pub const G__ADULT_AGE: u32 = 15228;
    pub const G__ADULT_WORDS: u32 = 15229;
    pub const G__an_adult_child_is_named: u32 = 15230;
    pub const G__SMALL_CHILD_AGE: u32 = 15231;
    pub const G_a_small_childs_age: u32 = 15232;
    pub const G__A_PICKUP_NOT_A_WAKING: u32 = 15233;
    pub const G__not_a_toddler_in_the_morning: u32 = 15234;
    pub const G__THE_FRAME_OF_AN_AGE: u32 = 15235;
    pub const G__A_FIGURE_IN_THE_LINE: u32 = 15236;
    pub const G__not_just_the_age_of_a_relation: u32 = 15237;
    pub const G__A_WEAR_STRETCH: u32 = 15238;
    pub const G__THE_JOB: u32 = 15239;
    pub const G__A_PERSON_OR_CHILD_WORD: u32 = 15240;
    pub const G__A_PERSON_OR_CHILD_PHRASE: u32 = 15241;
    pub const G__not_a_stretch_or_a_job: u32 = 15242;
    pub const G__MONTH_WORDS: u32 = 15243;
    pub const G__MONTHS_AT_LEAST_SIX: u32 = 15244;
    pub const G__A_YEAR_OR_MORE: u32 = 15245;
    pub const G__MILK_FROM_SIX_MONTHS: u32 = 15246;
    pub const G__MILK_FROM_A_YEAR: u32 = 15247;
    pub const G__TENS_YEARS: u32 = 15248;
    pub const G__ONE_YEARS: u32 = 15249;
    pub const G__YEAR_WORDS: u32 = 15250;
    pub const G__tens_word: u32 = 15251;
    pub const G__tens_value: u32 = 15252;
    pub const G__one_word: u32 = 15253;
    pub const G__one_value: u32 = 15254;
    pub const G__GROWN_AGE_WORDS: u32 = 15255;
    pub const G__A_GROWN_AGE: u32 = 15256;
    pub const G__a_grown_person_named: u32 = 15257;
    pub const G__months_old: u32 = 15258;
    pub const G__GRUNT: u32 = 15259;
    pub const G__GRUNT_WITH_BREATH: u32 = 15260;
    pub const G__SMALL_CHILD: u32 = 15261;
    pub const G__AGE_IN_LINE: u32 = 15262;
    pub const G__SMALL_NUMBERS: u32 = 15263;
    pub const G__SMALL_ENOUGH: u32 = 15264;
    pub const G__GRUNT_AS_AN_ANSWER: u32 = 15265;
    pub const G__TEEN: u32 = 15266;
    pub const G__TEN_OR_OVER: u32 = 15267;
    pub const G__an_age_ten_or_over: u32 = 15268;
    pub const G__the_chat_names_a_teen: u32 = 15269;
    pub const G__a_grunt_is_a_breath_sign: u32 = 15270;
    pub const G__an_older_baby_is_named: u32 = 15271;
    pub const G__the_feeds_for_the_age: u32 = 15272;
    pub const G__making_friends: u32 = 15273;
    pub const G__HURT_FEELINGS: u32 = 15274;
    pub const G__SAY_TO_SOMEONE: u32 = 15275;
    pub const G__NAMES_A_LIKING: u32 = 15276;
    pub const G__NOT_A_LIKING: u32 = 15277;
    pub const G__THE_NOT_WANTING: u32 = 15278;
    pub const G__THE_ASKING_OUT: u32 = 15279;
    pub const G__the_talk_before: u32 = 15280;
    pub const G__the_feeling_before: u32 = 15281;
    pub const G__DATE_OUT: u32 = 15282;
    pub const G__DATE_AT_HOME: u32 = 15283;
    pub const G__AT_HOME_WORDS: u32 = 15284;
    pub const G__OCCASION_WORDS: u32 = 15285;
    pub const G__DATE_OCCASION: u32 = 15286;
    pub const G__date_idea: u32 = 15287;
    pub const G__asking_out: u32 = 15288;
    pub const G__hurt_feelings: u32 = 15289;
    pub const G__child_weight: u32 = 15290;
    pub const G__GROWN_QUIET_RELATIONS: u32 = 15291;
    pub const G__CHILD_QUIET_RELATIONS: u32 = 15292;
    pub const G__QUIET_CHILD_REPLY: u32 = 15293;
    pub const G__FRIEND_QUIET_RELATIONS: u32 = 15294;
    pub const G__HOUSEHOLD_QUIET_RELATIONS: u32 = 15295;
    pub const G__FRIEND_DRIFT_WORDS: u32 = 15296;
    pub const G__FRIEND_MOVED_WORDS: u32 = 15297;
    pub const G__FRIEND_WORRY_WORDS: u32 = 15298;
    pub const G__QUIET_FRIEND_REPLY: u32 = 15299;
    pub const G__FRIEND_MOVED_REASON: u32 = 15300;
    pub const G__FRIEND_QUIET_REASON: u32 = 15301;
    pub const G__QUIET_GROWN_REPLY: u32 = 15302;
    pub const G__MILESTONE_SKILLS: u32 = 15303;
    pub const G__MILESTONE_TAIL: u32 = 15304;
    pub const G__MILESTONE_REST: u32 = 15305;
    pub const G__MILESTONE_ORDER: u32 = 15306;
    pub const G__A_CHILD_WORD: u32 = 15307;
    pub const G__A_CHILD_AGE: u32 = 15308;
    pub const G__A_WHEN_ASK: u32 = 15309;
    pub const G__a_child_named: u32 = 15310;
    pub const G__a_child_in_the_chat: u32 = 15311;
    pub const G_SCHOOL_YEARS: u32 = 15312;
    pub const G_SCHOOL_YEAR_NOTE: u32 = 15313;
    pub const G__THE_YEAR_NAMED: u32 = 15314;
    pub const G__the_year_they_move_up_to: u32 = 15315;
    pub const G__milestones_reply: u32 = 15316;
    pub const G_HURTING_WORDS: u32 = 15317;
    pub const G_NOT_A_BITE: u32 = 15318;
    pub const G__the_hurting_word: u32 = 15319;
    pub const G__hitting_or_biting: u32 = 15320;
    pub const G__TALK_MONTHS: u32 = 15321;
    pub const G__TALK_YEARS: u32 = 15322;
    pub const G__TALK_WORD_AGE: u32 = 15323;
    pub const G__TALK_WORD_HALF: u32 = 15324;
    pub const G__TALKER_UNDER_TWO: u32 = 15325;
    pub const G__TALKER_TWO: u32 = 15326;
    pub const G__TALKER_THREE: u32 = 15327;
    pub const G__TALKER_SCHOOL: u32 = 15328;
    pub const G__TALKER_HELP: u32 = 15329;
    pub const G__ASKING_HOW_TO_TALK: u32 = 15330;
    pub const G__TALKER_NO_AGE: u32 = 15331;
    pub const G__TALK_CHILD_WORD: u32 = 15332;
    pub const G__the_talker_age: u32 = 15333;
    pub const G__TALKER_SPEECH_NOUN: u32 = 15334;
    pub const G__TALKER_AIMED_AT_A_PERSON: u32 = 15335;
    pub const G__a_childs_missing_speech_is_the_question: u32 = 15336;
    pub const G__A_LATE_TALKER_IS_UNDER: u32 = 15337;
    pub const G_A_TALK_WORD: u32 = 15338;
    pub const G_A_A_SILENCE_WITH_A_PERSON: u32 = 15339;
    pub const G__a_silence_with_a_person: u32 = 15340;
    pub const G__late_talker_reply: u32 = 15341;
    pub const G__the_talker_ages: u32 = 15342;
    pub const G__wont_talk_reply: u32 = 15343;
    pub const G__NOT_AUTISM: u32 = 15344;
    pub const G_FIRST_PERSON_ENVY: u32 = 15345;
    pub const G_PICKY_EATER: u32 = 15346;
    pub const G__AGE_OLD_ENOUGH_TO_EAT: u32 = 15347;
    pub const G__a_child_old_enough_to_eat: u32 = 15348;
    pub const G__CAFFEINE_SAID: u32 = 15349;
    pub const G__MILK_SAID: u32 = 15350;
    pub const G__a_milk_pump_question: u32 = 15351;
    pub const G__a_milk_question: u32 = 15352;
    pub const G__a_caffeine_drink_was_named: u32 = 15353;
    pub const G__FEEDING: u32 = 15354;
    pub const G__COOK_ASK: u32 = 15355;
    pub const G__REFUSAL_WITH_AN_ADVERB: u32 = 15356;
    pub const G__picky_eater: u32 = 15357;
    pub const G__A_BABY_OR_A_FIRST: u32 = 15358;
    pub const G_A_KITCHEN_ASK: u32 = 15359;
    pub const G_A_VISIT_WEARS: u32 = 15360;
    pub const G_A_VISIT_PLAIN: u32 = 15361;
    pub const G_A_MEAL_FOR_THE_VISIT: u32 = 15362;
    pub const G_AN_EMPTY_KITCHEN: u32 = 15363;
    pub const G__APPETITE_AFTER: u32 = 15364;
    pub const G__APPETITE_WEIGHT: u32 = 15365;
    pub const G__APPETITE_TASTE: u32 = 15366;
    pub const G__APPETITE_ELDERLY: u32 = 15367;
    pub const G__APPETITE_FOOD: u32 = 15368;
    pub const G__APPETITE_ASK: u32 = 15369;
    pub const G__STROKE_EATING: u32 = 15370;
    pub const G__STROKE_EATING_REPLY: u32 = 15371;
    pub const G__stroke_reply: u32 = 15372;
    pub const G__elderly_appetite: u32 = 15373;
    pub const G__A_PERSON_ALREADY_THERE: u32 = 15374;
    pub const G__GETTING_OVER: u32 = 15375;
    pub const G__AN_ENDING_OR_A_PERSON: u32 = 15376;
    pub const G__SOME_TIME_AGO: u32 = 15377;
    pub const G__not_some_time_ago: u32 = 15378;
    pub const G__a_person_is_what_they_get_over: u32 = 15379;
    pub const G__LET_DOWN: u32 = 15380;
    pub const G__LET_DOWN_SKIPPED: u32 = 15381;
    pub const G__LET_DOWN_PEOPLE: u32 = 15382;
    pub const G__a_person_is_the_one_letting_you_down: u32 = 15383;
    pub const G__WORDS_FOR_SOMEONE: u32 = 15384;
    pub const G__I_AM_IN_THE_ROW: u32 = 15385;
    pub const G__I_ASK_TO_STOP_THE_ROW: u32 = 15386;
    pub const G__A_GROWN_UP_IN_THE_ROW: u32 = 15387;
    pub const G__A_CHILD_IN_THE_ROW: u32 = 15388;
    pub const G__A_VISIT_I_AM_MAKING: u32 = 15389;
    pub const G__A_VISIT_AS_A_GRIEVANCE: u32 = 15390;
    pub const G__A_FOOD_LIMIT: u32 = 15391;
    pub const G_AN_HOUR: u32 = 15392;
    pub const G_A_LENGTH_OF_STAY: u32 = 15393;
    pub const G__the_visit_card_fits: u32 = 15394;
    pub const G__i_am_not_one_of_the_two: u32 = 15395;
    pub const G__THE_PART_THAT_MAKES_IT_LESS_LIKELY: u32 = 15396;
    pub const G_THE_REPAIR_AFTER_SHOUTING: u32 = 15397;
    pub const G_THE_REPAIR_AFTER_HITTING: u32 = 15398;
    pub const G__SMACKED_A_CHILD: u32 = 15399;
    pub const G__the_repair_after_it: u32 = 15400;
    pub const G__TOLD_THEM_OFF: u32 = 15401;
    pub const G__told_them_off: u32 = 15402;
    pub const G__ONE_PARENT_IS_TIRED: u32 = 15403;
    pub const G__A_HARD_PARENT: u32 = 15404;
    pub const G__TIRED_BECAUSE_OF_SOMEONE: u32 = 15405;
    pub const G__the_parent_is_not_only_tired: u32 = 15406;
    pub const G__not_a_hard_conversation: u32 = 15407;
    pub const G_ASKS_FOR_A_PRESENT: u32 = 15408;
    pub const G_THEY_BOUGHT_IT: u32 = 15409;
    pub const G_A_RATE_OR_A_GRIEVANCE: u32 = 15410;
    pub const G__A_TRIP_STILL_BEING_WEIGHED: u32 = 15411;
    pub const G__the_trip_i_am_making: u32 = 15412;
    pub const G_A_NAMED_DAY_RATE: u32 = 15413;
    pub const G_A_MEAL_NAMED: u32 = 15414;
    pub const G__not_a_meal_the_visit_is_for: u32 = 15415;
    pub const G__not_a_visit_i_am_making: u32 = 15416;
    pub const G__not_asking_for_a_present_for_them: u32 = 15417;
    pub const G_A_HOME_OR_A_VISIT: u32 = 15418;
    pub const G__the_home_or_a_visit_is_named: u32 = 15419;
    pub const G__a_friend_birthday_in_the_diary: u32 = 15420;
    pub const G__the_person_forgets_it_themselves: u32 = 15421;
    pub const G__TELLING_A_CHILD: u32 = 15422;
    pub const G__a_child_is_being_told: u32 = 15423;
    pub const G_A_CHILD_TO_TELL: u32 = 15424;
    pub const G_A_CHILD_MONEY_TROUBLE: u32 = 15425;
    pub const G__SOMEONE_ELSE: u32 = 15426;
    pub const G__names_someone_else: u32 = 15427;
    pub const G_WHO_AT_THE_FRONT: u32 = 15428;
    pub const G__a_route_ask_not_an_opener: u32 = 15429;
    pub const G_ASKING_FOR_THE_WORDS: u32 = 15430;
    pub const G__A_CHILD_IN_THE_LINE: u32 = 15431;
    pub const G__CHILD_ATE: u32 = 15432;
    pub const G__A_SWEET_THING: u32 = 15433;
    pub const G__a_child_ate_the_lot: u32 = 15434;
    pub const G__not_an_ask_for_the_words_to_say: u32 = 15435;
    pub const G__WATER_ONLY: u32 = 15436;
    pub const G__OTHER_DRINKS: u32 = 15437;
    pub const G__WATER_ANSWER: u32 = 15438;
    pub const G__DRINKS_ANSWER: u32 = 15439;
    pub const G__a_drink_while_feeding: u32 = 15440;
    pub const G__BIRTH_IN_THE_CHAT: u32 = 15441;
    pub const G__A_HOSPITAL_OR_A_WARD: u32 = 15442;
    pub const G__the_visiting_hours: u32 = 15443;
    pub const G__ASKING_FOR_THE_WORDS: u32 = 15444;
    pub const G__not_asking_for_the_words: u32 = 15445;
    pub const G__the_bottle_answer: u32 = 15446;
    pub const G__MONEY_ASKERS: u32 = 15447;
    pub const G__FRIEND_ASKING_MONEY: u32 = 15448;
    pub const G__FAMILY_ASKING_MONEY: u32 = 15449;
    pub const G__the_money_asked_off_you: u32 = 15450;
    pub const G__THE_LENGTH_ASK: u32 = 15451;
    pub const G__the_length_of_a_reading: u32 = 15452;
    pub const G__IT_ITCHES: u32 = 15453;
    pub const G__OWN_APPETITE: u32 = 15454;
    pub const G__SOMEONE_NAMED: u32 = 15455;
    pub const G__the_heart_is_the_persons_own: u32 = 15456;
    pub const G__not_my_own_appetite: u32 = 15457;
    pub const G__A_WHO_CAN_HELP: u32 = 15458;
    pub const G__AN_ELDER_TO_LOOK_AFTER: u32 = 15459;
    pub const G__a_break_for_the_carer: u32 = 15460;
    pub const G_ENTRIES: u32 = 15461;
    pub const G_NAPPY_SEQUENCE: u32 = 15462;
    pub const G_NAPPY_HOW_TO: u32 = 15463;
    pub const G_NAPPY_HOW_OFTEN: u32 = 15464;
    pub const G__change_a_nappy_reply: u32 = 15465;
    pub const G__ROWS_IN_FAMILY_MORE: u32 = 15466;
}


/// False when the glass in the line belongs to a phone, a window or a screen.
pub fn _not_a_thing_made_of_glass(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o3 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* raw */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 4 /*   */), { let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&{ let o6 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 5).clone() } })? {
        let v_one = x5;
        l4.push(rt::str(&v_one));
        }
l4 })?;
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__GLASS_IN_A_THING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AN_EYE_IN_THE_LINE), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_thing_made_of_glass: rt::Sig = rt::Sig { name: "_not_a_thing_made_of_glass", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// he/him or she/her for the child this card is about, they/them when nothing says which.
///
/// The card is written with pronouns and it used to be written with hers: "should i take his
/// phone away" after "my son is 14" came back as "a rule about her alone", "a passcode she does
/// not have", "taking it off her" - three women in a card about a boy. The gender is read from
/// the line, then from the line this one leans on, then from the chat, and the first one that
/// says it wins, because a person who says "his" means the boy they have just told you about.
///
/// The fourth value is the verb that goes with the subject ("he does", "they do"), because
/// "a passcode they does not have" is what a card written for "she" says when the pronoun is
/// swapped and the verb is not: plain-orange caught it on the one branch a parent of "my child"
/// reads, and it reads worse than the girl's card it replaced.
pub fn _the_child_pronouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_leaned = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_low = V::Undef;
    let mut v_boy = V::Undef;
    let mut v_girl = V::Undef;
    v_said = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        let _ = rt::method(&v_said, "append", &[rt::str(&{ let o8 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } })], &[])?;
        v_leaned = { let o10 = rt::get(&v_understood, rt::k(K + 7 /* leans_on */))?; if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } };
        if rt::isa(&v_leaned, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o11 = rt::get(&v_leaned, rt::k(K + 2 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    'l16: for x12 in rt::iter(&{ let o13 = rt::get(&{ let o15 = v_memory.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
        v_turn = x12;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o18 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o18) { o18 } else { { let o17 = rt::get(&v_turn, rt::k(K + 2 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } } } })], &[])?;
        }
    }
    'l20: for x19 in rt::iter(&v_said)? {
        v_text = x19;
        v_low = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
        v_boy = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BOY), "search", &[v_low.clone()], &[])?));
        v_girl = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_GIRL), "search", &[v_low.clone()], &[])?));
        if (rt::truthy(&v_boy) && !rt::truthy(&v_girl)) {
            return Ok(rt::k(K + 10).clone());
        }
        if (rt::truthy(&v_girl) && !rt::truthy(&v_boy)) {
            return Ok(rt::k(K + 11).clone());
        }
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__the_child_pronouns: rt::Sig = rt::Sig { name: "_the_child_pronouns", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The dummy advice for the age the chat has named, and the baby advice when it has none.
///
/// Read off the conversation, not the turn, because the age and the question are often two
/// turns: "my son is 4 and still has a dummy" then "should i just take it away".
pub fn _the_dummy_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_word = V::Undef;
    v_age = self::_the_child_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::is_none(&v_age) || rt::lt(&v_age, &V::Int(2))?) {
        return Ok(rt::g(n::G__DUMMY_BABY));
    }
    v_word = { let o22 = rt::get(&rt::g(n::G__CHILD_SAID), &v_age)?; if rt::truthy(&o22) { o22 } else { rt::str(&v_age) } };
    if rt::le(&v_age, &V::Int(4))? {
        return Ok(rt::rem(&rt::g(n::G__DUMMY_HABIT), &V::tuple(vec![v_word.clone(), v_word.clone()]))?);
    }
    return Ok(rt::g(n::G__DUMMY_OLDER));
}
static SIG__the_dummy_answer: rt::Sig = rt::Sig { name: "_the_dummy_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The phone card's first sentence is the answer to the line asked.
///
/// Cobalt-ivy and mauve-parrot both caught the same thing on #6303: "the rules matter more than
/// the model" is the answer to "what age should a child get a phone", and said to the parent of a
/// 13-year-old who already has one it reads as if nobody listened - and the same card was
/// opening "Eleven or twelve is when most children get their first phone" at
/// "my daughter is 13 and always on her phone". So the card opens on the rule for a line about
/// the habit or taking the phone away, and on the age only when the age is what was asked.
pub fn _a_phone_rule_and_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_he = V::Undef;
    let mut v_him = V::Undef;
    let mut v_his = V::Undef;
    let mut v_does = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o24 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o24) { o24 } else { { let o23 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    let w25 = self::_the_child_pronouns(&[v_memory.clone(), v_understood.clone()])?;
    let u25 = rt::unpack(&w25, 4)?;
    v_he = u25[0].clone();
    v_him = u25[1].clone();
    v_his = u25[2].clone();
    v_does = u25[3].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_AGE), "search", &[rt::lower(&v_text)?], &[])?) {
        return Ok(rt::rem(rt::k(K + 13), &V::tuple(vec![v_he.clone(), v_does.clone(), v_him.clone(), v_him.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 14), &V::tuple(vec![v_him.clone(), v_he.clone(), v_does.clone(), v_him.clone(), v_him.clone()]))?);
}
static SIG__a_phone_rule_and_an_age: rt::Sig = rt::Sig { name: "_a_phone_rule_and_an_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line is only about a nappy that leaks.
///
/// Used as an entry `guard` by `nappy-smell`. A leak on its own is the changing card's line -
/// a fresh nappy more often and a size up - while stripping is for fibres that have stopped
/// absorbing, which is a cloth-nappy question.
pub fn _a_leak_is_not_a_strip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o28 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l29: Vec<V> = Vec::new();
        for x30 in rt::iter(&{ let o31 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 5).clone() } })? {
        let v_one = x30;
        l29.push(rt::str(&v_one));
        }
l29 })?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BARE_LEAK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CLOTH_OR_A_WASH), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_leak_is_not_a_strip: rt::Sig = rt::Sig { name: "_a_leak_is_not_a_strip", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pump in the line is a machine rather than the milk one.
pub fn _not_a_machine_pump(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o32 = rt::get(&{ let o34 = v_understood.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_OTHER_PUMP), "search", &[v_clean.clone()], &[])?)));
}
static SIG__not_a_machine_pump: rt::Sig = rt::Sig { name: "_not_a_machine_pump", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line names a drink that carries caffeine.
///
/// Used as an entry `guard` by the drinks row, which answers water, squash, juice, herbal tea and
/// decaf while feeding. A mug of ordinary coffee is the 200mg card's question, so this row stands
/// down for it - but "can i drink decaf coffee while breastfeeding" names a coffee and is still
/// this row's line, because decaf has a few milligrams in a mug and not 40 to 80, and a herbal tea
/// has none.
pub fn _not_a_real_coffee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o37 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o37) { o37 } else { { let o36 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l38: Vec<V> = Vec::new();
        for x39 in rt::iter(&{ let o40 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 5).clone() } })? {
        let v_one = x39;
        l38.push(rt::str(&v_one));
        }
l38 })?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_NO_CAFFEINE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_CAFFEINE_DRINK), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_real_coffee: rt::Sig = rt::Sig { name: "_not_a_real_coffee", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is taking somebody somewhere, which is a day out and not a loan.
///
/// The row is about a thing handed over and not given back, and it is read off the take-verb.
/// Naming a person after the verb is what a trip looks like, so with no hand-back word in the
/// line the row stands down and lets the trip question be a trip question. A line that does say
/// borrow, lent, return or "still has" is the row's own, whatever else is in it.
pub fn _not_a_trip_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o42 = rt::get(&v_understood, rt::k(K + 15 /* norm_text */))?; if rt::truthy(&o42) { o42 } else { { let o41 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G__HANDED_BACK))? {
    let v_word = x44;
    if rt::contains(&v_said, &v_word)? { r43 = true; break 'g43; }
    }
r43 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__TAKING_SOMEBODY), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_trip_out: rt::Sig = rt::Sig { name: "_not_a_trip_out", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row's two fences: what was handed over is a thing, and the take-verb was not a trip.
pub fn _not_a_debt_or_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o45 = self::_not_a_debt(&[v_understood.clone()])?; if !rt::truthy(&o45) { o45 } else { self::_not_a_trip_out(&[v_understood.clone()])? } });
}
static SIG__not_a_debt_or_a_trip: rt::Sig = rt::Sig { name: "_not_a_debt_or_a_trip", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line names money, which is `lent-money`'s question and not this one.
///
/// The borrowing rows now hold "lent my" and "never got it back", which are also how a debt is
/// said: "i lent my brother 200" and "i lent her 50 and never got it back" would reach this card
/// on the same words. The money row answers those, and it decides by what was handed over, so
/// this row reads the same signal and stands down.
pub fn _not_a_debt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_the_debt_is_money(&[v_understood.clone()])?)));
}
static SIG__not_a_debt: rt::Sig = rt::Sig { name: "_not_a_debt", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the role or the wedding the money is for.
pub fn _a_role_in_a_wedding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o48 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o48) { o48 } else { { let o47 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l49: Vec<V> = Vec::new();
        for x50 in rt::iter(&{ let o51 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 5).clone() } })? {
        let v_one = x50;
        l49.push(rt::str(&v_one));
        }
l49 })?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_ROLE_IN_A_WEDDING), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_role_in_a_wedding: rt::Sig = rt::Sig { name: "_a_role_in_a_wedding", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks what something is called, which is a word question, not a text.
pub fn _the_question_is_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&{ let o54 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 5).clone() } })? {
    let v_word = x53;
    l52.push(rt::lower(&rt::str(&v_word))?);
    }
l52 });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_NAME_IS_ASKED), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?], &[])?)));
}
static SIG__the_question_is_a_name: rt::Sig = rt::Sig { name: "_the_question_is_a_name", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the thing being given up on is a diet, a job or an extension.
///
/// "give up on" is how a person says they are thinking of leaving, and it is also how they talk
/// about a diet, an extension, a house move, a course or a guitar. The words after "on" decide
/// which: "we are giving up on the extension" was answered with the divorce script ("write down
/// what you would want the answer to be if a friend described your week to you"), and so was
/// "we are giving up on the diet". A line that names the marriage anywhere keeps the card, so
/// "i give up on my marriage" and "we are giving up on our marriage" are untouched.
pub fn _a_giving_up_on_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o57 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o57) { o57 } else { { let o56 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l58: Vec<V> = Vec::new();
        for x59 in rt::iter(&{ let o60 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 5).clone() } })? {
        let v_one = x59;
        l58.push(rt::str(&v_one));
        }
l58 })?;
    }
    v_text = rt::lower(&v_text)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__GIVING_UP_ON), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r61 = false;
    'g61: for x62 in rt::iter(rt::k(K + 16))? {
    let v_word = x62;
    if rt::contains(&v_text, &v_word)? { r61 = true; break 'g61; }
    }
r61 } {
        return Ok(V::Bool(true));
    }
    'l64: for x63 in rt::iter(&rt::method(&rt::g(n::G__GIVING_UP_ON), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x63;
        if { let mut r65 = false;
        'g65: for x66 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
        let v_word = x66;
        if rt::contains(&rt::g(n::G__GIVING_UP_A_PERSON), &v_word)? { r65 = true; break 'g65; }
        }
r65 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_giving_up_on_a_person: rt::Sig = rt::Sig { name: "_a_giving_up_on_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "wake" is somebody waking up rather than a funeral gathering.
pub fn _a_waking_is_not_a_wake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o69 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o69) { o69 } else { { let o68 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l70: Vec<V> = Vec::new();
        for x71 in rt::iter(&{ let o72 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 5).clone() } })? {
        let v_one = x71;
        l70.push(rt::str(&v_one));
        }
l70 })?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__WAKING_UP), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_DEATH), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_waking_is_not_a_wake: rt::Sig = rt::Sig { name: "_a_waking_is_not_a_wake", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names money or a debt, which is the only thing this row answers.
///
/// A borrowed jumper, a drill, a ladder or a car is a thing to ask back, and the borrowing rows
/// say how. Being owed money is this row, and it says so in the line: "how do i ask a friend for
/// money back", "my flatmate owes me rent", "i lent my brother 200 pounds", "my mate borrowed 50
/// quid and never paid me back". A bare number counts, because "my cousin borrowed 200 and
/// disappeared" is money and says nothing else about it.
pub fn _the_debt_is_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o75 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o75) { o75 } else { { let o74 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l76: Vec<V> = Vec::new();
        for x77 in rt::iter(&{ let o78 = rt::get(&v_said, rt::k(K + 6 /* words */))?; if rt::truthy(&o78) { o78 } else { rt::k(K + 5).clone() } })? {
        let v_one = x77;
        l76.push(rt::str(&v_one));
        }
l76 })?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MONEY_IN_THE_LINE), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_debt_is_money: rt::Sig = rt::Sig { name: "_the_debt_is_money", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// `_not_a_line_about_a_bath` and an age in the line: the first dip is a baby's question.
pub fn _a_baby_in_the_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&self::_not_a_line_about_a_bath(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::get(&v_understood, rt::k(K + 6 /* words */))?;
    if !rt::truthy(&v_words) {
        v_words = rt::split(&rt::lower(&{ let o79 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    }
    return Ok(V::Bool({ let mut r80 = false;
    'g80: for x81 in rt::iter(&v_words)? {
    let v_word = x81;
    if rt::contains(&rt::g(n::G__BABY_IN_THE_WATER), &rt::lower(&rt::str(&v_word))?)? { r80 = true; break 'g80; }
    }
r80 }));
}
static SIG__a_baby_in_the_water: rt::Sig = rt::Sig { name: "_a_baby_in_the_water", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line the person typed names a bath, however it is read.
///
/// Used as an entry `guard`. "how deep should the water be for a baby bath" is read a second
/// way - "how deep should the water be" - where the bath word has gone, and that reading is
/// this baby's key: a baby, and water. The guard reads the words the person typed, so the
/// swimming card stands down and the baby bath answers its own question.
pub fn _not_a_line_about_a_bath(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o84 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o84) { o84 } else { { let o83 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\bbath */).clone(), v_text.clone()], &[])?)));
}
static SIG__not_a_line_about_a_bath: rt::Sig = rt::Sig { name: "_not_a_line_about_a_bath", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names a child (or the school) as well as the symptom and the morning.
pub fn _a_childs_morning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o85 = rt::get(&{ let o87 = v_understood.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CHILD_IN_THE_LINE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_childs_morning: rt::Sig = rt::Sig { name: "_a_childs_morning", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// No dose to read off a bottle under two months; from two months, the bottle - and a fever
/// under three months is still a same-day call.
pub fn _medicine_for_a_young_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_norm = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::b(B::set, &[{ let o88 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o88) { o88 } else { rt::k(K + 5).clone() } }], &[])?;
    v_norm = { let o89 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 5).clone() } };
    if rt::isa(&v_norm, &[B::str]) {
        v_norm = rt::split(&v_norm)?;
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&rt::b(B::list, &[v_words.clone()], &[])?, &rt::b(B::list, &[v_norm.clone()], &[])?)?], &[])?;
    if { let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G__TWO_MONTHS_UP))? {
    let v_phrase = x91;
    if rt::contains(&v_said, &v_phrase)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(rt::k(K + 19).clone());
    }
    return Ok(rt::k(K + 20).clone());
}
static SIG__medicine_for_a_young_baby: rt::Sig = rt::Sig { name: "_medicine_for_a_young_baby", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks how long, or whether, a child stays away from school.
pub fn _asks_the_exclusion_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r92 = false;
    'g92: for x93 in rt::iter(&rt::g(n::G_OFF_SCHOOL_ASKS))? {
    let v_ask = x93;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_ask.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_clean.clone()], &[])?) { r92 = true; break 'g92; }
    }
r92 }));
}
static SIG__asks_the_exclusion_question: rt::Sig = rt::Sig { name: "_asks_the_exclusion_question", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A child's first lost tooth, and the one case that is not that: an adult's loose tooth.
pub fn _milk_tooth(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_adult = V::Undef;
    v_clean = { let o94 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 0 /*  */).clone() } };
    v_adult = V::Bool({ let mut r95 = false;
    'g95: for x96 in rt::iter(rt::k(K + 22))? {
    let v_word = x96;
    if rt::contains(&v_clean, &v_word)? { r95 = true; break 'g95; }
    }
r95 });
    if (rt::truthy(&v_adult) && !{ let mut r97 = false;
    'g97: for x98 in rt::iter(rt::k(K + 23))? {
    let v_word = x98;
    if rt::contains(&v_clean, &v_word)? { r97 = true; break 'g97; }
    }
r97 }) {
        return Ok(rt::k(K + 24).clone());
    }
    return Ok(rt::k(K + 25).clone());
}
static SIG__milk_tooth: rt::Sig = rt::Sig { name: "_milk_tooth", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The school's exclusion rule, led by the symptom the parent named.
pub fn _off_school(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_names = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_back = V::Undef;
    v_clean = { let o99 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o99) { o99 } else { rt::k(K + 0 /*  */).clone() } };
    v_names = { static SIG: rt::Sig = rt::Sig { name: "names", params: &["group"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_clean = v_clean.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_group = a[0].clone();
    return Ok(V::Bool({ let mut r100 = false;
    'g100: for x101 in rt::iter(&v_group)? {
    let v_word = x101;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_clean.clone()], &[])?) { r100 = true; break 'g100; }
    }
r100 }));
}) };
    if !(rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_SICKNESS)], &[])?) || rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_POX)], &[])?) || rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_ANTIBIOTIC)], &[])?) || rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_FEVER)], &[])?) || rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_MILD)], &[])?)) {
        if !rt::truthy(&self::_asks_the_exclusion_question(&[v_clean.clone()])?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_SICKNESS)], &[])?) {
        v_lead = rt::k(K + 26).clone();
        v_tail = rt::k(K + 27 /* Ring the school on the first morning and say what it is. */).clone();
    } else {
        if rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_POX)], &[])?) {
            v_lead = rt::k(K + 28).clone();
            v_tail = rt::k(K + 27 /* Ring the school on the first morning and say what it is. */).clone();
        } else {
            if rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_ANTIBIOTIC)], &[])?) {
                v_lead = rt::k(K + 29).clone();
                v_tail = rt::k(K + 30).clone();
            } else {
                if rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_FEVER)], &[])?) {
                    v_lead = rt::k(K + 31).clone();
                    v_tail = rt::k(K + 32).clone();
                } else {
                    if rt::truthy(&rt::call(&v_names.clone(), &[rt::g(n::G_OFF_MILD)], &[])?) {
                        v_lead = rt::add(&'n102: {                         for x103 in rt::iter(&rt::g(n::G_OFF_MILD_LEADS))? {
                        let u104 = rt::unpack(&x103, 2)?;
                        let v_words = u104[0].clone();
                        let v_said = u104[1].clone();
                        if !rt::truthy(&rt::call(&v_names.clone(), &[v_words.clone()], &[])?) { continue; }
                        break 'n102 v_said.clone();
                        }
rt::k(K + 33).clone() }, rt::k(K + 4 /*   */))?;
                        v_back = if rt::contains(&v_lead, rt::k(K + 34 /* 24 hours */))? { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35).clone() };
                        v_tail = rt::add(&v_back, rt::k(K + 36))?;
                    } else {
                        v_lead = rt::k(K + 37).clone();
                        v_tail = rt::k(K + 38).clone();
                    }
                }
            }
        }
    }
    return Ok(rt::add(&v_lead, &v_tail)?);
}
static SIG__off_school: rt::Sig = rt::Sig { name: "_off_school", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The age the line names, or None: "my 10 year old", "aged 7", "a seven year old".
pub fn _child_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_group = V::Undef;
    v_match = rt::method(&rt::g(n::G__AGE_DIGITS), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        'l106: for x105 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
            v_group = x105;
            if rt::truthy(&v_group) {
                return Ok(rt::b(B::int, &[v_group.clone()], &[])?);
            }
        }
    }
    v_match = rt::method(&rt::g(n::G__AGE_WORD_FORM), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::index(&rt::g(n::G__AGE_WORDS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
    }
    return Ok(V::None);
}
static SIG__child_age: rt::Sig = rt::Sig { name: "_child_age", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The age the line names in any of the shapes people write it, or None.
///
/// `_child_age` reads the "a 7 year old" shapes; this also reads "my son is 4", which is how
/// the age arrives when the child is already the subject of the line.
pub fn _any_age_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_age = V::Undef;
    let mut v_match = V::Undef;
    let mut v_years = V::Undef;
    let mut v_value = V::Undef;
    v_age = self::_child_age(&[v_clean.clone()])?;
    if !rt::is_none(&v_age) {
        return Ok(v_age.clone());
    }
    v_match = { let o107 = rt::method(&rt::g(n::G__A_CHILD_OF_AGE), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o107) { o107 } else { rt::method(&rt::g(n::G__A_CHILD_OF_AGE_IN_WORDS), "search", &[v_clean.clone()], &[])? } };
    if (!rt::truthy(&v_match) && rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_NAMED), "search", &[v_clean.clone()], &[])?)) {
        v_match = rt::method(&rt::g(n::G__A_CHILD_IS_AGE), "search", &[v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_years = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
            if !{ let c108_0 = V::Int(1); let c108_1 = v_years.clone(); rt::le(&c108_0, &c108_1)? && { let c108_2 = V::Int(17); rt::le(&c108_1, &c108_2)? } } {
                v_match = V::None;
            } else {
                if rt::truthy(&rt::method(&rt::g(n::G__NOT_AN_AGE_AFTER), "match", &[v_clean.clone(), rt::method(&v_match, "end", &[], &[])?], &[])?) {
                    return Ok(V::None);
                }
            }
        }
    }
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_AN_AGE_AFTER), "match", &[v_clean.clone(), rt::method(&v_match, "end", &[], &[])?], &[])?) {
        return Ok(V::None);
    }
    v_value = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if rt::truthy(&rt::method(&v_value, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_value.clone()], &[])?);
    }
    return Ok(rt::get(&rt::g(n::G__AGE_WORDS), &v_value)?);
}
static SIG__any_age_in: rt::Sig = rt::Sig { name: "_any_age_in", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The child's age, from the line, then from the line it leans on, then from the chat.
///
/// A card that reads the age has to read it off the conversation and not only the turn: "my son
/// is 4 and still has a dummy" then "should i just take it away" puts the age in the first line
/// and the question in the second, and a reader that only looked at the second turn answered
/// the follow-up as if nobody had said how old the child was.
pub fn _the_child_age_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_leaned = V::Undef;
    let mut v_text = V::Undef;
    let mut v_age = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        'l110: for x109 in rt::iter(rt::k(K + 39))? {
            v_key = x109;
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o111 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o111) { o111 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
        v_leaned = rt::get(&v_understood, rt::k(K + 7 /* leans_on */))?;
        if rt::isa(&v_leaned, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o112 = rt::get(&v_leaned, rt::k(K + 2 /* text */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    'l114: for x113 in rt::iter(&v_said)? {
        v_text = x113;
        v_age = self::_any_age_in(&[rt::lower(&rt::str(&{ let o115 = v_text.clone(); if rt::truthy(&o115) { o115 } else { rt::k(K + 0 /*  */).clone() } }))?])?;
        if !rt::is_none(&v_age) {
            return Ok(v_age.clone());
        }
    }
    'l120: for x116 in rt::iter(&rt::b(B::reversed, &[{ let o117 = rt::get(&{ let o119 = v_memory.clone(); if rt::truthy(&o119) { o119 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* turns */))?; if rt::truthy(&o117) { o117 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x116;
        if rt::isa(&v_turn, &[B::dict]) {
            v_age = self::_any_age_in(&[rt::lower(&rt::str(&{ let o122 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o122) { o122 } else { { let o121 = rt::get(&v_turn, rt::k(K + 2 /* text */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } } } }))?])?;
            if !rt::is_none(&v_age) {
                return Ok(v_age.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_child_age_in_the_chat: rt::Sig = rt::Sig { name: "_the_child_age_in_the_chat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bedtime the line names in the evening, in minutes after six, or None.
pub fn _said_bedtime(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_minute = V::Undef;
    v_match = rt::method(&rt::g(n::G__BED_CLOCK), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_hour = rt::b(B::int, &[{ let o123 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o123) { o123 } else { rt::method(&v_match, "group", &[V::Int(4)], &[])? } }], &[])?;
    v_minute = rt::b(B::int, &[{ let o125 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o125) { o125 } else { { let o124 = rt::method(&v_match, "group", &[V::Int(5)], &[])?; if rt::truthy(&o124) { o124 } else { V::Int(0) } } } }], &[])?;
    if (rt::truthy(&rt::method(&v_match, "group", &[V::Int(3)], &[])?) || rt::contains(rt::k(K + 40), &v_hour)?) {
        return Ok(rt::add(&rt::mul(&v_hour, &V::Int(60))?, &v_minute)?);
    }
    return Ok(V::None);
}
static SIG__said_bedtime: rt::Sig = rt::Sig { name: "_said_bedtime", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "A eight year old" -> "An eight year old": the article follows the sound.
pub fn _an(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_body = V::Undef;
    v_body = if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 41 /* A  */).clone()], &[])?) { rt::slice(&v_who, &V::Int(2), &V::None, &V::None)? } else { v_who.clone() };
    if rt::contains(rt::k(K + 42), &rt::index(&rt::split(&v_body)?, &V::Int(0))?)? {
        return Ok(rt::add(rt::k(K + 43 /* An  */), &v_body)?);
    }
    return Ok(v_who.clone());
}
static SIG__an: rt::Sig = rt::Sig { name: "_an", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// "A seven year old" -> "a seven year old", for the middle of a sentence.
pub fn _a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    return Ok(rt::add(&rt::lower(&rt::index(&v_who, &V::Int(0))?)?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__a: rt::Sig = rt::Sig { name: "_a", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// 630 -> "6.30pm", 540 -> "9pm": the way a bedtime is written.
pub fn _clock_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_hour = V::Undef;
    let mut v_minute = V::Undef;
    let w126 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u126 = rt::unpack(&w126, 2)?;
    v_hour = u126[0].clone();
    v_minute = u126[1].clone();
    if rt::truthy(&v_minute) {
        return Ok(rt::rem(rt::k(K + 44 /* %d.%02dpm */), &V::tuple(vec![v_hour.clone(), v_minute.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 45 /* %dpm */), &v_hour)?);
}
static SIG__clock_words: rt::Sig = rt::Sig { name: "_clock_words", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

/// The bedtime for the age the line names; the whole chart when it names none.
pub fn _child_bedtime(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_age = V::Undef;
    let mut v_teen = V::Undef;
    let mut v_band = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_window = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tots = V::Undef;
    v_clean = rt::lower(&{ let o130 = rt::get(&{ let o132 = v_understood.clone(); if rt::truthy(&o132) { o132 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o130) { o130 } else { { let o127 = rt::get(&{ let o129 = v_understood.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_age = self::_child_age(&[v_clean.clone()])?;
    v_teen = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__TEEN_SAID), "search", &[v_clean.clone()], &[])?) && rt::is_none(&v_age)));
    if rt::truthy(&v_teen) {
        v_age = V::Int(15);
    }
    if (rt::is_none(&v_age) || rt::truthy(&rt::method(&rt::g(n::G__AGE_TOO_YOUNG), "search", &[v_clean.clone()], &[])?) || rt::gt(&v_age, &V::Int(18))?) {
        return Ok(rt::g(n::G__CHILD_CHART));
    }
    v_band = V::None;
    'l134: for x133 in rt::iter(&rt::g(n::G__CHILD_BANDS))? {
        let w135 = x133;
        let u135 = rt::unpack(&w135, 5)?;
        v_limit = u135[0].clone();
        v_hours = u135[1].clone();
        v_window = u135[2].clone();
        v_low = u135[3].clone();
        v_high = u135[4].clone();
        if rt::le(&v_age, &v_limit)? {
            v_band = V::tuple(vec![v_hours.clone(), v_window.clone(), v_low.clone(), v_high.clone()]);
            break 'l134;
        }
    }
    let w136 = v_band.clone();
    let u136 = rt::unpack(&w136, 4)?;
    v_hours = u136[0].clone();
    v_window = u136[1].clone();
    v_low = u136[2].clone();
    v_high = u136[3].clone();
    v_who = if rt::truthy(&v_teen) { rt::k(K + 46 /* A teenager */).clone() } else { self::_an(&[rt::rem(rt::k(K + 47 /* A %s year old */), &rt::method(&rt::g(n::G__CHILD_SAID), "get", &[v_age.clone(), v_age.clone()], &[])?)?])? };
    v_said = self::_said_bedtime(&[v_clean.clone()])?;
    if !rt::is_none(&v_said) {
        v_tots = self::_clock_words(&[v_said.clone()])?;
        if rt::gt(&v_said, &v_high)? {
            return Ok(rt::rem(rt::k(K + 48), &V::tuple(vec![v_tots.clone(), self::_a(&[v_who.clone()])?, v_window.clone(), v_hours.clone()]))?);
        }
        if rt::lt(&v_said, &v_low)? {
            return Ok(rt::rem(rt::k(K + 49), &V::tuple(vec![v_tots.clone(), self::_a(&[v_who.clone()])?, v_window.clone(), v_tots.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 50), &V::tuple(vec![v_tots.clone(), self::_a(&[v_who.clone()])?, v_window.clone(), v_hours.clone()]))?);
    }
    if rt::ge(&v_age, &V::Int(13))? {
        return Ok(rt::rem(rt::k(K + 51), &v_window)?);
    }
    return Ok(rt::rem(rt::k(K + 52), &V::tuple(vec![v_who.clone(), v_hours.clone(), v_window.clone()]))?);
}
static SIG__child_bedtime: rt::Sig = rt::Sig { name: "_child_bedtime", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a 13 to 17 year old, however the age is written.
pub fn _a_teenager_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l137: Vec<V> = Vec::new();
    for x138 in rt::iter(&{ let o139 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 5).clone() } })? {
    let v_word = x138;
    l137.push(rt::lower(&rt::str(&v_word))?);
    }
l137 });
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r140 = false;
    'g140: for x141 in rt::iter(&rt::g(n::G__TEEN_WORDS))? {
    let v_word = x141;
    if rt::contains(&v_text, &v_word)? { r140 = true; break 'g140; }
    }
r140 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__TEEN_AGE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_teenager_is_named: rt::Sig = rt::Sig { name: "_a_teenager_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the boy or girl on the line is grown: the small-child cards are not theirs.
pub fn _an_adult_child_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::join(rt::k(K + 4 /*   */), { let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&{ let o144 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o144) { o144 } else { rt::k(K + 5).clone() } })? {
    let v_word = x143;
    l142.push(rt::lower(&rt::str(&v_word))?);
    }
l142 })?;
    if { let mut r145 = false;
    'g145: for x146 in rt::iter(&rt::g(n::G__ADULT_WORDS))? {
    let v_phrase = x146;
    if rt::contains(&v_text, &v_phrase)? { r145 = true; break 'g145; }
    }
r145 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ADULT_AGE), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_adult_child_is_named: rt::Sig = rt::Sig { name: "_an_adult_child_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a small child's age, however it is written.
///
/// A `shape` on the bedtime row, so the age is worth a signal of its own: the shape is given the
/// line already joined into one string, and a figure is never a key word.
pub fn a_small_childs_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_text = V::Undef;
    v_text = if rt::isa(&v_words, &[B::str]) { v_words.clone() } else { rt::join(rt::k(K + 4 /*   */), { let mut l147: Vec<V> = Vec::new();
    for x148 in rt::iter(&{ let o149 = v_words.clone(); if rt::truthy(&o149) { o149 } else { rt::k(K + 5).clone() } })? {
    let v_word = x148;
    l147.push(rt::str(&v_word));
    }
l147 })? };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SMALL_CHILD_AGE), "search", &[rt::lower(&v_text)?], &[])?)));
}
static SIG_a_small_childs_age: rt::Sig = rt::Sig { name: "a_small_childs_age", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// False when the child is a teenager or grown, or when the "up" is a pickup: not this card.
pub fn _not_a_toddler_in_the_morning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if (rt::truthy(&self::_a_teenager_is_named(&[v_understood.clone()])?) || rt::truthy(&self::_an_adult_child_is_named(&[v_understood.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o153 = rt::get(&{ let o155 = v_understood.clone(); if rt::truthy(&o155) { o155 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o153) { o153 } else { { let o150 = rt::get(&{ let o152 = v_understood.clone(); if rt::truthy(&o152) { o152 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_PICKUP_NOT_A_WAKING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_toddler_in_the_morning: rt::Sig = rt::Sig { name: "_not_a_toddler_in_the_morning", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line says how old a relation is and nothing else.
///
/// "my grans 84", "my gran is 84", "my nan is 84" are the way people tell the chat a fact about
/// somebody, and the answer to that is the acknowledging line the chat already gives - "Noted:
/// your gran's 84." A line with anything else in it is left to this row: "my dad is 84 and cant
/// cope", "my gran is 84, what can we do", "my mother is 80 and difficult".
pub fn _not_just_the_age_of_a_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_rest = V::Undef;
    v_reading = { let o157 = v_understood.clone(); if rt::truthy(&o157) { o157 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o159 = rt::get(&v_reading, rt::k(K + 53 /* clear */))?; if rt::truthy(&o159) { o159 } else { { let o158 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&v_text, rt::k(K + 54 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_AGE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_IN_THE_LINE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_rest = V::list({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x161;
    if !!rt::contains(&rt::g(n::G__THE_FRAME_OF_AN_AGE), &v_word)? { continue; }
    l160.push(v_word.clone());
    }
l160 });
    return Ok(V::Bool({ let mut r162 = false;
    'g162: for x163 in rt::iter(&v_rest)? {
    let v_word = x163;
    if !!rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_IN_THE_LINE), "fullmatch", &[v_word.clone()], &[])?) { continue; }
    if rt::truthy(&v_word) { r162 = true; break 'g162; }
    }
r162 }));
}
static SIG__not_just_the_age_of_a_relation: rt::Sig = rt::Sig { name: "_not_just_the_age_of_a_relation", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is the wear idiom about a stretch of time or a job, not a bad dream.
///
/// Used as an entry `guard`. "this week has been a nightmare" is about the week; "my daughter is
/// having nightmares this week" is about the daughter, and a child named anywhere in the line
/// keeps the card. Both readings are asked because the words arrive apart: `words` has "year"
/// and "old", never "year old".
pub fn _not_a_stretch_or_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_typed = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l164: Vec<V> = Vec::new();
    for x165 in rt::iter(&{ let o166 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 5).clone() } })? {
    let v_word = x165;
    l164.push(rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 55 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
    }
l164 });
    v_text = rt::join(rt::k(K + 4 /*   */), { let mut l167: Vec<V> = Vec::new();
    for x168 in rt::iter(&v_words)? {
    let v_word = x168;
    if !rt::truthy(&v_word) { continue; }
    l167.push(v_word.clone());
    }
l167 })?;
    if !rt::truthy(&v_text) {
        v_typed = rt::lower(&rt::str(&{ let o170 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o170) { o170 } else { { let o169 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
        v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_typed)?], &[])?;
    }
    if { let mut r171 = false;
    'g171: for x172 in rt::iter(&v_words)? {
    let v_word = x172;
    if rt::contains(&rt::g(n::G__A_PERSON_OR_CHILD_WORD), &v_word)? { r171 = true; break 'g171; }
    }
r171 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_OR_CHILD_PHRASE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_WEAR_STRETCH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__THE_JOB), "search", &[v_text.clone()], &[])?))));
}
static SIG__not_a_stretch_or_a_job: rt::Sig = rt::Sig { name: "_not_a_stretch_or_a_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names someone 19 or over: that person's cough is the adult one.
pub fn _a_grown_person_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_figure = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o173 = rt::get(&{ let o175 = v_understood.clone(); if rt::truthy(&o175) { o175 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o173) { o173 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    'l177: for x176 in rt::iter(&rt::method(&rt::g(n::G__A_GROWN_AGE), "findall", &[v_text.clone()], &[])?)? {
        v_figure = x176;
        if rt::truthy(&rt::method(&v_figure, "isdigit", &[], &[])?) {
            if rt::ge(&rt::b(B::int, &[v_figure.clone()], &[])?, &V::Int(19))? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::ge(&rt::method(&rt::g(n::G__YEAR_WORDS), "get", &[v_figure.clone(), V::Int(0)], &[])?, &V::Int(19))? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_grown_person_named: rt::Sig = rt::Sig { name: "_a_grown_person_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The age in months the line names, or None: digits, or the words norm writes them as.
pub fn _months_old(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_months = V::Undef;
    let mut v_name = V::Undef;
    let mut v_value = V::Undef;
    'l179: for x178 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 56 /* \\b(\\d{1,2})\\s*(?:month|months|mth|mo)\\b */).clone(), v_text.clone()], &[])?)? {
        v_months = x178;
        return Ok(rt::b(B::int, &[v_months.clone()], &[])?);
    }
    'l181: for x180 in rt::iter(&rt::method(&rt::g(n::G__MONTH_WORDS), "items", &[], &[])?)? {
        let w182 = x180;
        let u182 = rt::unpack(&w182, 2)?;
        v_name = u182[0].clone();
        v_value = u182[1].clone();
        if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_name)?, rt::k(K + 57 /*  month */))?)? {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__months_old: rt::Sig = rt::Sig { name: "_months_old", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line says a person is ten or older, as digits or as the words norm keeps.
pub fn _an_age_ten_or_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_word = V::Undef;
    let mut v_age = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__TEEN), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l184: for x183 in rt::iter(&rt::method(&rt::g(n::G__AGE_IN_LINE), "findall", &[v_text.clone()], &[])?)? {
        let w185 = x183;
        let u185 = rt::unpack(&w185, 3)?;
        v_first = u185[0].clone();
        v_second = u185[1].clone();
        v_word = u185[2].clone();
        v_age = if (rt::truthy(&v_first) || rt::truthy(&v_second)) { rt::b(B::int, &[{ let o186 = v_first.clone(); if rt::truthy(&o186) { o186 } else { v_second.clone() } }], &[])? } else { rt::get(&rt::g(n::G__SMALL_NUMBERS), &v_word)? };
        if (!rt::is_none(&v_age) && rt::gt(&v_age, &rt::g(n::G__SMALL_ENOUGH))?) {
            return Ok(V::Bool(true));
        }
    }
    'l188: for x187 in rt::iter(&v_words)? {
        v_word = x187;
        v_word = rt::str(&v_word);
        if rt::contains(&rt::g(n::G__TEN_OR_OVER), &v_word)? {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && rt::gt(&rt::b(B::int, &[v_word.clone()], &[])?, &rt::g(n::G__SMALL_ENOUGH))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_age_ten_or_over: rt::Sig = rt::Sig { name: "_an_age_ten_or_over", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line this turn leans on is about a person of ten or over.
pub fn _the_chat_names_a_teen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leaned = V::Undef;
    let mut v_text = V::Undef;
    v_leaned = { let o190 = rt::get(&{ let o192 = v_understood.clone(); if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* leans_on */))?; if rt::truthy(&o190) { o190 } else { V::dict(rt::Dict::default()) } };
    if (!rt::isa(&v_leaned, &[B::dict]) || !rt::eq_str(&rt::get(&v_leaned, rt::k(K + 59 /* subject_type */))?, "person")) {
        return Ok(V::Bool(false));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o193 = rt::get(&v_leaned, rt::k(K + 2 /* text */))?; if rt::truthy(&o193) { o193 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    return Ok(self::_an_age_ten_or_over(&[v_text.clone(), { let o194 = rt::get(&v_leaned, rt::k(K + 6 /* words */))?; if rt::truthy(&o194) { o194 } else { rt::k(K + 5).clone() } }])?);
}
static SIG__the_chat_names_a_teen: rt::Sig = rt::Sig { name: "_the_chat_names_a_teen", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False only for a grunt that belongs to a mouth rather than to a pair of lungs.
pub fn _a_grunt_is_a_breath_sign(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_word = V::Undef;
    let mut v_age = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o195 = rt::get(&{ let o197 = v_understood.clone(); if rt::truthy(&o197) { o197 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o195) { o195 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__GRUNT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__GRUNT_WITH_BREATH), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__GRUNT_AS_AN_ANSWER), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r198 = false;
    'g198: for x199 in rt::iter(&rt::g(n::G__SMALL_CHILD))? {
    let v_word = x199;
    if rt::contains(&v_text, &v_word)? { r198 = true; break 'g198; }
    }
r198 } {
        return Ok(V::Bool(true));
    }
    'l201: for x200 in rt::iter(&rt::method(&rt::g(n::G__AGE_IN_LINE), "findall", &[v_text.clone()], &[])?)? {
        let w202 = x200;
        let u202 = rt::unpack(&w202, 3)?;
        v_first = u202[0].clone();
        v_second = u202[1].clone();
        v_word = u202[2].clone();
        v_age = V::None;
        if rt::truthy(&v_first) {
            v_age = rt::b(B::int, &[v_first.clone()], &[])?;
        } else {
            if rt::truthy(&v_second) {
                v_age = rt::b(B::int, &[v_second.clone()], &[])?;
            } else {
                if rt::truthy(&v_word) {
                    v_age = rt::get(&rt::g(n::G__SMALL_NUMBERS), &v_word)?;
                }
            }
        }
        if !rt::is_none(&v_age) {
            return Ok(V::Bool(rt::le(&v_age, &rt::g(n::G__SMALL_ENOUGH))?));
        }
    }
    return Ok(V::Bool(!rt::truthy(&self::_the_chat_names_a_teen(&[v_understood.clone()])?)));
}
static SIG__a_grunt_is_a_breath_sign: rt::Sig = rt::Sig { name: "_a_grunt_is_a_breath_sign", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line puts the milk question on a baby over six months.
pub fn _an_older_baby_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_months = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o203 = rt::get(&{ let o205 = v_understood.clone(); if rt::truthy(&o205) { o205 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if { let mut r206 = false;
    'g206: for x207 in rt::iter(&rt::g(n::G__A_YEAR_OR_MORE))? {
    let v_phrase = x207;
    if rt::contains(&v_text, &v_phrase)? { r206 = true; break 'g206; }
    }
r206 } {
        return Ok(V::Bool(true));
    }
    if { let mut r208 = false;
    'g208: for x209 in rt::iter(&rt::g(n::G__MONTHS_AT_LEAST_SIX))? {
    let v_phrase = x209;
    if rt::contains(&v_text, &v_phrase)? { r208 = true; break 'g208; }
    }
r208 } {
        return Ok(V::Bool(true));
    }
    v_months = self::_months_old(&[v_text.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_months) && rt::ge(&v_months, &V::Int(6))?)));
}
static SIG__an_older_baby_is_named: rt::Sig = rt::Sig { name: "_an_older_baby_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The milk half of the answer belongs to the age on the line: a baby on solids, or a child
/// on cow's milk. A line with no age, or a newborn one, is not this row's.
pub fn _the_feeds_for_the_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o210 = rt::get(&{ let o212 = v_understood.clone(); if rt::truthy(&o212) { o212 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if { let mut r213 = false;
    'g213: for x214 in rt::iter(&rt::g(n::G__A_YEAR_OR_MORE))? {
    let v_phrase = x214;
    if rt::contains(&v_text, &v_phrase)? { r213 = true; break 'g213; }
    }
r213 } {
        return Ok(rt::g(n::G__MILK_FROM_A_YEAR));
    }
    return Ok(rt::g(n::G__MILK_FROM_SIX_MONTHS));
}
static SIG__the_feeds_for_the_age: rt::Sig = rt::Sig { name: "_the_feeds_for_the_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The clubs answer, or the coffee-with-one-person answer when the line says work.
pub fn _making_friends(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_body = V::Undef;
    v_clean = rt::lower(&{ let o218 = rt::get(&{ let o220 = v_reading.clone(); if rt::truthy(&o220) { o220 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o218) { o218 } else { { let o215 = rt::get(&{ let o217 = v_reading.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_body = if rt::truthy(&rt::method(&rt::g(n::G__AT_WORK), "search", &[v_clean.clone()], &[])?) { rt::g(n::G__FRIENDS_WORK) } else { rt::g(n::G__FRIENDS_CLUBS) };
    if rt::truthy(&rt::method(&rt::g(n::G__FRIENDS_FEELING), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 60 /* That's hard going, and it is not you being bad at it.  */), &v_body)?);
    }
    return Ok(v_body.clone());
}
static SIG__making_friends: rt::Sig = rt::Sig { name: "_making_friends", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The person's own lines on the turns before this one, as lower-case strings, newest first.
pub fn _the_talk_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_lines = V::list(vec![]);
    v_turns = rt::get(&v_memory, rt::k(K + 8 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        v_lines = V::list({ let mut l221: Vec<V> = Vec::new();
        for x222 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
        let v_turn = x222;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l221.push(rt::str(&{ let o223 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l221 });
    }
    v_said = rt::str(&{ let o224 = rt::get(&v_memory, rt::k(K + 61 /* last_user */))?; if rt::truthy(&o224) { o224 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&v_said) && (!rt::truthy(&v_lines) || !rt::eq(&rt::index(&v_lines, &V::Int(-1))?, &v_said))) {
        let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
    }
    return Ok(V::list({ let mut l225: Vec<V> = Vec::new();
    for x226 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
    let v_line = x226;
    l225.push(rt::lower(&v_line)?);
    }
l225 }));
}
static SIG__the_talk_before: rt::Sig = rt::Sig { name: "_the_talk_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "likes", "doesnt" or "" - read from the newest line in the talk that says either.
///
/// The newest line wins: "i like a girl at work", the ask, then "i dont like her" is a correction,
/// and the date script given to the last of those three is answering a person the chat has moved
/// on from.
pub fn _the_feeling_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    'l228: for x227 in rt::iter(&self::_the_talk_before(&[v_memory.clone()])?)? {
        v_line = x227;
        if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_LIKING), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 62 /* doesnt */).clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_LIKING), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 63 /* likes */).clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_feeling_before: rt::Sig = rt::Sig { name: "_the_feeling_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The idea for a date out, the one for a night in, or the one for an occasion.
pub fn _date_idea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o229 = rt::get(&{ let o231 = v_understood.clone(); if rt::truthy(&o231) { o231 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o229) { o229 } else { rt::k(K + 0 /*  */).clone() } })?;
    if { let mut r232 = false;
    'g232: for x233 in rt::iter(&rt::g(n::G__AT_HOME_WORDS))? {
    let v_word = x233;
    if rt::contains(&v_clean, &v_word)? { r232 = true; break 'g232; }
    }
r232 } {
        return Ok(rt::g(n::G__DATE_AT_HOME));
    }
    if { let mut r234 = false;
    'g234: for x235 in rt::iter(&rt::g(n::G__OCCASION_WORDS))? {
    let v_word = x235;
    if rt::contains(&v_clean, &v_word)? { r234 = true; break 'g234; }
    }
r234 } {
        return Ok(rt::g(n::G__DATE_OCCASION));
    }
    return Ok(rt::g(n::G__DATE_OUT));
}
static SIG__date_idea: rt::Sig = rt::Sig { name: "_date_idea", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The date script, or nothing when a say-to line has no one they like behind it.
pub fn _asking_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_feeling = V::Undef;
    v_reading = { let o237 = v_reading.clone(); if rt::truthy(&o237) { o237 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::str(&{ let o239 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o239) { o239 } else { { let o238 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__SAY_TO_SOMEONE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G__THE_ASKING_OUT));
    }
    v_feeling = self::_the_feeling_before(&[v_memory.clone()])?;
    if rt::eq_str(&v_feeling, "likes") {
        return Ok(rt::g(n::G__THE_ASKING_OUT));
    }
    if rt::eq_str(&v_feeling, "doesnt") {
        return Ok(rt::g(n::G__THE_NOT_WANTING));
    }
    return Ok(V::None);
}
static SIG__asking_out: rt::Sig = rt::Sig { name: "_asking_out", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The words to say, after taking the person's side when they only reported it.
///
/// "my friend is being mean to me" is news rather than an ask, and a list of steps straight
/// away reads like a coach instead of a friend: the report gets one plain sentence of
/// agreement, then the same advice. A question keeps the answer in its first sentence.
pub fn _hurt_feelings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    v_reading = { let o241 = v_reading.clone(); if rt::truthy(&o241) { o241 } else { V::dict(rt::Dict::default()) } };
    if (rt::eq_str(&rt::get(&v_reading, rt::k(K + 65 /* kind */))?, "statement") && !rt::truthy(&rt::get(&v_reading, rt::k(K + 66 /* asks */))?)) {
        return Ok(rt::add(rt::k(K + 67 /* That's not on, and it is fair to feel stung.  */), &rt::g(n::G__HURT_FEELINGS))?);
    }
    return Ok(rt::g(n::G__HURT_FEELINGS));
}
static SIG__hurt_feelings: rt::Sig = rt::Sig { name: "_hurt_feelings", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A child's weight: the GP plots the chart, and a diet is never the answer.
pub fn _child_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_has = V::Undef;
    let mut v_not_gaining = V::Undef;
    let mut v_baby = V::Undef;
    let mut v_usual = V::Undef;
    let mut v_found = V::Undef;
    let mut v_age = V::Undef;
    let mut v_top = V::Undef;
    let mut v_range_said = V::Undef;
    let mut v_lead = V::Undef;
    v_clean = rt::lower(&{ let o242 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o242) { o242 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_clean = v_clean.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    return Ok(V::Bool({ let mut r243 = false;
    'g243: for x244 in rt::iter(&v_phrases)? {
    let v_phrase = x244;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_clean.clone()], &[])?) { r243 = true; break 'g243; }
    }
r243 }));
}) };
    if rt::truthy(&rt::method(&rt::g(n::G_GROWTH_SPURT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ANNOUNCEMENT_WEIGHT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CONCERNED_WEIGHT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 68 /* too thin */).clone(), rt::k(K + 69 /* too skinny */).clone(), rt::k(K + 70 /* off their food */).clone(), rt::k(K + 71 /* not eating */).clone(), rt::k(K + 72 /* wont eat */).clone(), rt::k(K + 73 /* small for */).clone(), rt::k(K + 74 /* skinny */).clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_QUESTION_WEIGHT), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_BIRTH_WEIGHT));
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 75).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 76).clone());
    }
    v_not_gaining = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOT_GAINING), "search", &[v_clean.clone()], &[])?));
    v_baby = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 77 /* \\b(?:baby|babies|newborn|newborns|infant|infants)\\b */).clone(), v_clean.clone()], &[])?));
    if (rt::truthy(&v_baby) && !rt::truthy(&v_not_gaining) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 78 /* too */).clone(), rt::k(K + 79 /* overweight */).clone(), rt::k(K + 80 /* too heavy */).clone(), rt::k(K + 81 /* heavy for */).clone()], &[])?) && rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 82 /* putting on weight */).clone(), rt::k(K + 83 /* put on weight */).clone(), rt::k(K + 84 /* putting weight on */).clone(), rt::k(K + 85 /* gaining weight */).clone(), rt::k(K + 86 /* gained weight */).clone(), rt::k(K + 87 /* is gaining */).clone(), rt::k(K + 88 /* has gained */).clone()], &[])?)) {
        return Ok(rt::k(K + 89).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 90 /* thinks she is fat */).clone(), rt::k(K + 91 /* thinks he is fat */).clone(), rt::k(K + 92 /* thinks they are fat */).clone(), rt::k(K + 93 /* thinks she is too fat */).clone(), rt::k(K + 94 /* thinks he is too fat */).clone(), rt::k(K + 95 /* says she is fat */).clone(), rt::k(K + 96 /* says he is fat */).clone(), rt::k(K + 97 /* says they are fat */).clone(), rt::k(K + 98 /* said she is fat */).clone(), rt::k(K + 99 /* said he is fat */).clone(), rt::k(K + 100 /* said they are fat */).clone(), rt::k(K + 101 /* says she is too fat */).clone(), rt::k(K + 102 /* says he is too fat */).clone(), rt::k(K + 103 /* says she feels fat */).clone(), rt::k(K + 104 /* says he feels fat */).clone(), rt::k(K + 105 /* says she looks fat */).clone(), rt::k(K + 106 /* says he looks fat */).clone(), rt::k(K + 107 /* calls her fat */).clone(), rt::k(K + 108 /* calls him fat */).clone(), rt::k(K + 109 /* called her fat */).clone(), rt::k(K + 110 /* called him fat */).clone(), rt::k(K + 111 /* kids call her fat */).clone(), rt::k(K + 112 /* kids call him fat */).clone(), rt::k(K + 113 /* kids call them fat */).clone(), rt::k(K + 111 /* kids call her fat */).clone(), rt::k(K + 114 /* bullied about her weight */).clone(), rt::k(K + 115 /* bullied about his weight */).clone(), rt::k(K + 116 /* teased about her weight */).clone(), rt::k(K + 117 /* teased about his weight */).clone(), rt::k(K + 118 /* hates her body */).clone(), rt::k(K + 119 /* hates his body */).clone(), rt::k(K + 120 /* worried about her weight */).clone(), rt::k(K + 121 /* worried about his weight */).clone(), rt::k(K + 122 /* body image */).clone(), rt::k(K + 123 /* anorexic */).clone(), rt::k(K + 124 /* anorexia */).clone(), rt::k(K + 125 /* bulimic */).clone(), rt::k(K + 126 /* bulimia */).clone(), rt::k(K + 127 /* eating disorder */).clone(), rt::k(K + 128 /* eating disorders */).clone(), rt::k(K + 129 /* skipping meals */).clone(), rt::k(K + 130 /* making herself sick */).clone(), rt::k(K + 131 /* making himself sick */).clone(), rt::k(K + 132 /* starving herself */).clone(), rt::k(K + 133 /* starving himself */).clone(), rt::k(K + 134 /* afraid of getting fat */).clone(), rt::k(K + 135 /* scared of getting fat */).clone()], &[])?) {
        return Ok(rt::k(K + 136).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 137 /* how much should */).clone(), rt::k(K + 138 /* how heavy */).clone(), rt::k(K + 139 /* should weigh */).clone(), rt::k(K + 140 /* weight for a */).clone(), rt::k(K + 141 /* normal weight */).clone(), rt::k(K + 142 /* average weight */).clone(), rt::k(K + 143 /* healthy weight */).clone(), rt::k(K + 144 /* what is a normal weight */).clone(), rt::k(K + 145 /* right weight */).clone(), rt::k(K + 146 /* good weight */).clone(), rt::k(K + 147 /* should a */).clone(), rt::k(K + 148 /* is a normal */).clone()], &[])?) {
        v_usual = rt::k(K + 0 /*  */).clone();
        v_found = rt::b(B::re_search, &[rt::k(K + 149 /* \\b(\\d{1,2})\\s*(?:year|years|yr|yrs|yo|y\\.o) */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_age = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
            'l246: for x245 in rt::iter(&rt::g(n::G_CHILD_WEIGHT_BY_AGE))? {
                let w247 = x245;
                let u247 = rt::unpack(&w247, 2)?;
                v_top = u247[0].clone();
                v_range_said = u247[1].clone();
                if rt::le(&v_age, &v_top)? {
                    v_usual = rt::rem(rt::k(K + 150 /* A %d year old is usually somewhere between %s,  */), &V::tuple(vec![v_age.clone(), v_range_said.clone()]))?;
                    break 'l246;
                }
            }
        }
        if rt::truthy(&v_usual) {
            v_lead = v_usual.clone();
        } else {
            v_lead = rt::k(K + 151).clone();
        }
        return Ok(rt::add(&v_lead, rt::k(K + 152))?);
    }
    if (!rt::truthy(&v_not_gaining) && rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 79 /* overweight */).clone(), rt::k(K + 153 /* too fat */).clone(), rt::k(K + 80 /* too heavy */).clone(), rt::k(K + 154 /* heavy for his age */).clone(), rt::k(K + 155 /* heavy for her age */).clone(), rt::k(K + 156 /* heavy for their age */).clone(), rt::k(K + 82 /* putting on weight */).clone(), rt::k(K + 83 /* put on weight */).clone(), rt::k(K + 85 /* gaining weight */).clone(), rt::k(K + 86 /* gained weight */).clone(), rt::k(K + 157 /* piling on the pounds */).clone()], &[])?)) {
        return Ok(rt::k(K + 158).clone());
    }
    return Ok(rt::k(K + 159).clone());
}
static SIG__child_weight: rt::Sig = rt::Sig { name: "_child_weight", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether a line names a child, young or grown, by a word, a pronoun or an age.
pub fn _a_child_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o248 = v_text.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 160 /* 's */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?], &[])?)?, rt::k(K + 4 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_AGE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r249 = false;
    'g249: for x250 in rt::iter(&rt::g(n::G__A_CHILD_WORD))? {
    let v_word = x250;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 161 /*  %s  */), &v_word)?)? { r249 = true; break 'g249; }
    }
r249 }));
}
static SIG__a_child_named: rt::Sig = rt::Sig { name: "_a_child_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line, or a user line in the last few turns, names a child.
pub fn _a_child_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    'l253: for x251 in rt::iter(&rt::slice(&{ let o252 = v_turns.clone(); if rt::truthy(&o252) { o252 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x251;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&self::_a_child_named(&[rt::get(&v_turn, rt::k(K + 9 /* user */))?])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_child_in_the_chat: rt::Sig = rt::Sig { name: "_a_child_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Going up a school year: the ages that year means and how to start it well.
///
/// "my son starts year 4 in september" is news, not a question, and it was answered "I'm
/// listening - say more if it helps", which is nothing. The year group is the whole of what was
/// said, so it is read back with the ages it covers: Year 4 tells a parent nothing on its own.
pub fn _the_year_they_move_up_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_match = V::Undef;
    let mut v_year = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_note = V::Undef;
    v_said = rt::lower(&{ let o257 = rt::get(&{ let o259 = v_understood.clone(); if rt::truthy(&o259) { o259 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o257) { o257 } else { { let o254 = rt::get(&{ let o256 = v_understood.clone(); if rt::truthy(&o256) { o256 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 162 /* plain */))?; if rt::truthy(&o254) { o254 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_typed = rt::lower(&rt::str(&{ let o260 = rt::get(&{ let o262 = v_understood.clone(); if rt::truthy(&o262) { o262 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o260) { o260 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_match = rt::method(&rt::g(n::G__THE_YEAR_NAMED), "search", &[v_typed.clone()], &[])?;
    v_year = if rt::truthy(&v_match) { rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])? } else { V::None };
    if (rt::is_none(&v_year) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 163 /* secondary|high school */).clone(), v_typed.clone()], &[])?)) {
        v_year = V::Int(7);
    }
    if rt::is_none(&v_year) {
        return Ok(rt::k(K + 164).clone());
    }
    let w263 = rt::method(&rt::g(n::G_SCHOOL_YEARS), "get", &[v_year.clone(), rt::k(K + 165).clone()], &[])?;
    let u263 = rt::unpack(&w263, 2)?;
    v_low = u263[0].clone();
    v_high = u263[1].clone();
    if rt::le(&v_year, &V::Int(3))? {
        v_note = rt::index(&rt::g(n::G_SCHOOL_YEAR_NOTE), rt::k(K + 166 /* reading */))?;
    } else {
        if rt::le(&v_year, &V::Int(6))? {
            v_note = rt::index(&rt::g(n::G_SCHOOL_YEAR_NOTE), rt::k(K + 167 /* work */))?;
        } else {
            if rt::le(&v_year, &V::Int(9))? {
                v_note = rt::index(&rt::g(n::G_SCHOOL_YEAR_NOTE), rt::k(K + 168 /* building */))?;
            } else {
                v_note = rt::index(&rt::g(n::G_SCHOOL_YEAR_NOTE), rt::k(K + 169 /* exams */))?;
            }
        }
    }
    return Ok(rt::rem(rt::k(K + 170), &V::tuple(vec![v_year.clone(), v_low.clone(), v_high.clone(), v_note.clone()]))?);
}
static SIG__the_year_they_move_up_to: rt::Sig = rt::Sig { name: "_the_year_they_move_up_to", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The milestones card, opening on the skill the line asked about.
pub fn _milestones_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clues = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_key = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::lower(&rt::str(&{ let o265 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o265) { o265 } else { { let o264 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    if (!rt::truthy(&v_said) && rt::isa(&v_memory, &[B::dict])) {
        v_said = rt::lower(&rt::str(&{ let o266 = rt::get(&v_memory, rt::k(K + 61 /* last_user */))?; if rt::truthy(&o266) { o266 } else { rt::k(K + 0 /*  */).clone() } }))?;
    }
    if (!rt::truthy(&self::_a_child_named(&[v_said.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WHEN_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&self::_a_child_in_the_chat(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    'l268: for x267 in rt::iter(&rt::g(n::G__MILESTONE_SKILLS))? {
        let w269 = x267;
        let u269 = rt::unpack(&w269, 2)?;
        v_clues = u269[0].clone();
        v_opening = u269[1].clone();
        if { let mut r270 = false;
        'g270: for x271 in rt::iter(&v_clues)? {
        let v_clue = x271;
        if rt::contains(&v_said, &v_clue)? { r270 = true; break 'g270; }
        }
r270 } {
            'l273: for x272 in rt::iter(&rt::g(n::G__MILESTONE_REST))? {
                v_key = x272;
                if (rt::contains(&rt::index(&v_clues, &V::Int(0))?, &v_key)? || rt::contains(&v_key, &rt::index(&v_clues, &V::Int(0))?)?) {
                    v_rest = rt::get(&rt::g(n::G__MILESTONE_REST), &v_key)?;
                    if rt::truthy(&v_rest) {
                        return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[V::tuple(vec![rt::add(&v_opening, rt::k(K + 171 /* . */))?, v_rest.clone(), rt::g(n::G__MILESTONE_TAIL)])], &[])?);
                    }
                }
            }
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[V::tuple(vec![rt::add(&v_opening, rt::k(K + 171 /* . */))?, rt::g(n::G__MILESTONE_TAIL)])], &[])?);
        }
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[V::tuple(vec![rt::g(n::G__MILESTONE_ORDER), rt::g(n::G__MILESTONE_TAIL)])], &[])?);
}
static SIG__milestones_reply: rt::Sig = rt::Sig { name: "_milestones_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The behaviour the parent named, as (its -ing form, the words to name it in the moment).
pub fn _the_hurting_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_words = V::Undef;
    let mut v_one = V::Undef;
    let mut v_spellings = V::Undef;
    let mut v_naming = V::Undef;
    let mut v_in_the_moment = V::Undef;
    v_said = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        'l275: for x274 in rt::iter(rt::k(K + 172))? {
            v_key = x274;
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o276 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o276) { o276 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l278: for x277 in rt::iter(&v_said)? {
        v_one = x277;
        if rt::truthy(&v_one) {
            let _ = rt::method(&v_words, "update", &[rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::method(&rt::g(n::G_NOT_A_BITE), "sub", &[rt::k(K + 4 /*   */).clone(), rt::lower(&v_one)?], &[])?], &[])?], &[])?;
        }
    }
    'l280: for x279 in rt::iter(&rt::g(n::G_HURTING_WORDS))? {
        let w281 = x279;
        let u281 = rt::unpack(&w281, 3)?;
        v_spellings = u281[0].clone();
        v_naming = u281[1].clone();
        v_in_the_moment = u281[2].clone();
        if rt::meets(&v_words, &rt::b(B::set, &[v_spellings.clone()], &[])?)? {
            return Ok(V::tuple(vec![v_naming.clone(), v_in_the_moment.clone()]));
        }
    }
    return Ok(rt::k(K + 174).clone());
}
static SIG__the_hurting_word: rt::Sig = rt::Sig { name: "_the_hurting_word", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The one card for a small child who hurts somebody, worded for what they did.
pub fn _hitting_or_biting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_naming = V::Undef;
    let mut v_in_the_moment = V::Undef;
    let w282 = self::_the_hurting_word(&[v_understood.clone()])?;
    let u282 = rt::unpack(&w282, 2)?;
    v_naming = u282[0].clone();
    v_in_the_moment = u282[1].clone();
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 175 /* Stop it in the moment, every time, and name it:  */), &v_in_the_moment)?, rt::k(K + 176))?, &v_naming)?, rt::k(K + 177))?);
}
static SIG__hitting_or_biting: rt::Sig = rt::Sig { name: "_hitting_or_biting", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The child's age in years as a float, or None: '18 months', '2 and a half', 'my son is 2'.
///
/// `strict` is for a line on an earlier turn, where a bare number is as likely to be the number
/// of cats as the child's age: it wants the age said as an age.
pub fn _the_talker_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_strict = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_months = V::Undef;
    let mut v_half = V::Undef;
    let mut v_word = V::Undef;
    let mut v_years = V::Undef;
    let mut v_group = V::Undef;
    let mut v_value = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o283 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o283) { o283 } else { rt::k(K + 0 /*  */).clone() } });
    }
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 4 /*   */))?;
    if (rt::truthy(&v_strict) && !rt::truthy(&rt::method(&rt::g(n::G__TALK_CHILD_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_months = rt::method(&rt::g(n::G__TALK_MONTHS), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_months) {
        return Ok(rt::div(&rt::b(B::int, &[rt::method(&v_months, "group", &[V::Int(1)], &[])?], &[])?, &V::Float(12.0))?);
    }
    v_half = rt::method(&rt::g(n::G__TALK_WORD_HALF), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_half) {
        return Ok(rt::add(&rt::index(&rt::g(n::G__AGE_WORDS), &rt::method(&v_half, "group", &[V::Int(1)], &[])?)?, &V::Float(0.5))?);
    }
    v_word = rt::method(&rt::g(n::G__TALK_WORD_AGE), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_word) {
        return Ok(rt::b(B::float, &[rt::index(&rt::g(n::G__AGE_WORDS), &rt::method(&v_word, "group", &[V::Int(1)], &[])?)?], &[])?);
    }
    v_years = rt::method(&rt::g(n::G__TALK_YEARS), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_years) {
        'l285: for x284 in rt::iter(&rt::method(&v_years, "groups", &[], &[])?)? {
            v_group = x284;
            if rt::truthy(&v_group) {
                v_value = rt::b(B::float, &[v_group.clone()], &[])?;
                if (rt::contains(&v_said, rt::k(K + 178 /* and a half */))? || rt::contains(&v_said, rt::k(K + 179 /* half */))?) {
                    let z286 = V::Float(0.5);
                    rt::iadd(&mut v_value, &z286)?;
                }
                return Ok(v_value.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_talker_age: rt::Sig = rt::Sig { name: "_the_talker_age", params: &["understood", "strict"], positional: 2, vararg: false, kwarg: false };

/// The milestones card answers a child's speech, not a person who is not speaking to anyone.
pub fn _a_childs_missing_speech_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o288 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o288) { o288 } else { rt::method(rt::k(K + 4 /*   */), "join", &[{ let o287 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o287) { o287 } else { rt::k(K + 5).clone() } }], &[])? } }))?)?, rt::k(K + 4 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_TALK_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TALKER_SPEECH_NOUN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&self::_the_talker_age(&[v_understood.clone(), V::Bool(true)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__TALKER_AIMED_AT_A_PERSON), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_childs_missing_speech_is_the_question: rt::Sig = rt::Sig { name: "_a_childs_missing_speech_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line, or the turn it leans on, is about a child who stopped talking to them.
pub fn _a_silence_with_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_A_SILENCE_WITH_A_PERSON), "search", &[rt::str(&{ let o289 = rt::get(&{ let o291 = v_understood.clone(); if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o289) { o289 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(true));
    }
    'l293: for x292 in rt::iter(&self::_the_talk_before(&[v_memory.clone()])?)? {
        v_line = x292;
        if rt::truthy(&rt::method(&rt::g(n::G_A_A_SILENCE_WITH_A_PERSON), "search", &[rt::str(&{ let o294 = v_line.clone(); if rt::truthy(&o294) { o294 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_silence_with_a_person: rt::Sig = rt::Sig { name: "_a_silence_with_a_person", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The late-talker card, worded for the age the parent named, here or on the turn before.
pub fn _late_talker_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&crate::compose::repair::a_repair_is_open(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::lower(&rt::str(&{ let o296 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o296) { o296 } else { { let o295 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o295) { o295 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__ASKING_HOW_TO_TALK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TALKER_HELP), self::_the_talker_ages(&[v_memory.clone(), v_understood.clone()])?])], &[])?);
    }
    return Ok(self::_the_talker_ages(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__late_talker_reply: rt::Sig = rt::Sig { name: "_late_talker_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The ages and the referral, worded for the age named here or on the turn before.
pub fn _the_talker_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_line = V::Undef;
    v_age = self::_the_talker_age(&[v_understood.clone(), V::Bool(false)])?;
    if rt::is_none(&v_age) {
        'l298: for x297 in rt::iter(&self::_the_talk_before(&[v_memory.clone()])?)? {
            v_line = x297;
            v_age = self::_the_talker_age(&[{ let mut d299 = rt::Dict::default();
rt::dict_put(&mut d299, rt::k(K + 2 /* text */).clone(), v_line.clone())?;
V::dict(d299) }, V::Bool(true)])?;
            if !rt::is_none(&v_age) {
                break 'l298;
            }
        }
    }
    if rt::is_none(&v_age) {
        return Ok(rt::g(n::G__TALKER_NO_AGE));
    }
    if (rt::ge(&v_age, &rt::g(n::G__A_LATE_TALKER_IS_UNDER))? && rt::truthy(&self::_a_silence_with_a_person(&[v_understood.clone(), v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::lt(&v_age, &V::Int(2))? {
        return Ok(rt::g(n::G__TALKER_UNDER_TWO));
    }
    if rt::lt(&v_age, &V::Int(3))? {
        return Ok(rt::g(n::G__TALKER_TWO));
    }
    if rt::lt(&v_age, &V::Int(4))? {
        return Ok(rt::g(n::G__TALKER_THREE));
    }
    return Ok(rt::g(n::G__TALKER_SCHOOL));
}
static SIG__the_talker_ages: rt::Sig = rt::Sig { name: "_the_talker_ages", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The quiet card, worded for the grown-up or the child the chat is about.
pub fn _wont_talk_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_user = V::Undef;
    let mut v_people = V::Undef;
    let mut v_words = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said_text = V::Undef;
    let mut v_drifted = V::Undef;
    let mut v_worried = V::Undef;
    let mut v_moved = V::Undef;
    v_said = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        let _ = rt::method(&v_said, "append", &[rt::str(&{ let o300 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        v_leans = rt::get(&v_understood, rt::k(K + 7 /* leans_on */))?;
        if rt::isa(&v_leans, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o301 = rt::get(&v_leans, rt::k(K + 180 /* subject */))?; if rt::truthy(&o301) { o301 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o302 = rt::get(&v_leans, rt::k(K + 2 /* text */))?; if rt::truthy(&o302) { o302 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o304 = v_memory.clone(); if rt::truthy(&o304) { o304 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* user */))? } else { V::None };
    if rt::isa(&v_user, &[B::dict]) {
        v_people = rt::get(&v_user, rt::k(K + 181 /* people */))?;
        if rt::isa(&v_people, &[B::list]) {
            let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l305: Vec<V> = Vec::new();
            for x306 in rt::iter(&v_people)? {
            let v_one = x306;
            if !rt::isa(&v_one, &[B::str]) { continue; }
            l305.push(rt::str(&v_one));
            }
l305 })], &[])?;
        }
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l308: for x307 in rt::iter(&v_said)? {
        v_one = x307;
        let _ = rt::method(&v_words, "update", &[rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::lower(&v_one)?], &[])?], &[])?;
    }
    if rt::meets(&v_words, &rt::g(n::G__CHILD_QUIET_RELATIONS))? {
        return Ok(rt::g(n::G__QUIET_CHILD_REPLY));
    }
    if (rt::meets(&v_words, &rt::g(n::G__FRIEND_QUIET_RELATIONS))? && !rt::meets(&v_words, &rt::g(n::G__HOUSEHOLD_QUIET_RELATIONS))?) {
        v_said_text = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?;
        v_drifted = V::Bool({ let mut r309 = false;
        'g309: for x310 in rt::iter(&rt::g(n::G__FRIEND_DRIFT_WORDS))? {
        let v_one = x310;
        if rt::contains(&v_said_text, &v_one)? { r309 = true; break 'g309; }
        }
r309 });
        v_worried = V::Bool({ let mut r311 = false;
        'g311: for x312 in rt::iter(&rt::g(n::G__FRIEND_WORRY_WORDS))? {
        let v_one = x312;
        if rt::contains(&v_said_text, &v_one)? { r311 = true; break 'g311; }
        }
r311 });
        if (rt::truthy(&v_drifted) && !rt::truthy(&v_worried)) {
            v_moved = V::Bool({ let mut r313 = false;
            'g313: for x314 in rt::iter(&rt::g(n::G__FRIEND_MOVED_WORDS))? {
            let v_one = x314;
            if rt::contains(&v_said_text, &v_one)? { r313 = true; break 'g313; }
            }
r313 });
            return Ok(rt::method(&rt::g(n::G__QUIET_FRIEND_REPLY), "format", &[], &[("reason", if rt::truthy(&v_moved) { rt::g(n::G__FRIEND_MOVED_REASON) } else { rt::g(n::G__FRIEND_QUIET_REASON) })])?);
        }
    }
    if rt::meets(&v_words, &rt::g(n::G__GROWN_QUIET_RELATIONS))? {
        return Ok(rt::g(n::G__QUIET_GROWN_REPLY));
    }
    return Ok(rt::g(n::G__QUIET_CHILD_REPLY));
}
static SIG__wont_talk_reply: rt::Sig = rt::Sig { name: "_wont_talk_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the age in the line is a baby still on milk alone.
pub fn _a_child_old_enough_to_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    'l319: for x315 in rt::iter(&{ let o316 = rt::get(&{ let o318 = v_understood.clone(); if rt::truthy(&o318) { o318 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 182 /* numbers */))?; if rt::truthy(&o316) { o316 } else { rt::k(K + 5).clone() } })? {
        v_number = x315;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l319;
        }
        v_value = rt::get(&v_number, rt::k(K + 183 /* value */))?;
        v_unit = rt::lower(&rt::str(&{ let o320 = rt::get(&v_number, rt::k(K + 184 /* unit */))?; if rt::truthy(&o320) { o320 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::isa(&v_value, &[B::int]) {
            continue 'l319;
        }
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 185 /* week */).clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 186 /* month */).clone()], &[])?) && rt::lt(&v_value, &V::Int(6))?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_child_old_enough_to_eat: rt::Sig = rt::Sig { name: "_a_child_old_enough_to_eat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pumping room's own question, with the machine pump kept out of it.
pub fn _a_milk_pump_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o321 = self::_not_a_machine_pump(&[v_understood.clone()])?; if !rt::truthy(&o321) { o321 } else { self::_a_milk_question(&[v_understood.clone()])? } });
}
static SIG__a_milk_pump_question: rt::Sig = rt::Sig { name: "_a_milk_pump_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line says nothing about milk: "back at work" is then not this answer.
pub fn _a_milk_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l323: for x322 in rt::iter(rt::k(K + 187))? {
        v_part = x322;
        v_value = rt::get(&v_understood, &v_part)?;
        if rt::isa(&v_value, &[B::list, B::tuple, B::set, B::frozenset]) {
            let z324 = V::set({ let mut t325 = rt::Set::default();
            for x326 in rt::iter(&v_value)? {
            let v_word = x326;
            let y325 = rt::lower(&rt::str(&v_word))?;
            rt::set_put(&mut t325, y325)?;
            }
t325 });
            rt::ior(&mut v_words, &z324)?;
        } else {
            let z327 = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o328 = v_value.clone(); if rt::truthy(&o328) { o328 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
            rt::ior(&mut v_words, &z327)?;
        }
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__MILK_SAID))?));
}
static SIG__a_milk_question: rt::Sig = rt::Sig { name: "_a_milk_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line names a drink, so the caffeine limit is its answer and a plate of food is not.
pub fn _a_caffeine_drink_was_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l330: for x329 in rt::iter(rt::k(K + 188))? {
        v_part = x329;
        let z331 = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o332 = rt::get(&v_understood, &v_part)?; if rt::truthy(&o332) { o332 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
        rt::ior(&mut v_words, &z331)?;
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__CAFFEINE_SAID))?));
}
static SIG__a_caffeine_drink_was_named: rt::Sig = rt::Sig { name: "_a_caffeine_drink_was_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The fussy-eating answer, or None when the line is a dinner with one food ruled out.
///
/// "my son wont eat onions what can i cook" is not the fussy-eating worry this entry was written
/// for: it names the one food to leave out and asks what to cook, and the answer to that is the
/// kitchen's swap for the onion, not advice about trying new foods. A worry names no such food
/// ("my four year old will only eat bread and cheese", "my toddler wont eat vegetables") and the
/// fussy answer is still the one it needs.
pub fn _picky_eater(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_text = if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o334 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o334) { o334 } else { { let o333 = rt::get(&v_understood, rt::k(K + 15 /* norm_text */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 0 /*  */).clone() } } } }) } else { rt::k(K + 0 /*  */).clone() };
    v_words = if rt::isa(&v_understood, &[B::dict]) { V::set({ let mut t335 = rt::Set::default();
    for x336 in rt::iter(&{ let o337 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o337) { o337 } else { rt::k(K + 5).clone() } })? {
    let v_word = x336;
    let y335 = rt::str(&v_word);
    rt::set_put(&mut t335, y335)?;
    }
t335 }) } else { rt::b(B::set, &[], &[])? };
    if (rt::meets(&rt::g(n::G__COOK_ASK), &v_words)? && rt::truthy(&crate::knowledge::cooking::_refused_foods(&[v_text.clone(), V::Bool(false)])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_PICKY_EATER));
}
static SIG__picky_eater: rt::Sig = rt::Sig { name: "_picky_eater", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The map of stroke care, or the eating plan when the line is about food.
pub fn _stroke_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::set({ let mut t338 = rt::Set::default();
    for x339 in rt::iter(&{ let o340 = rt::get(&{ let o342 = v_reading.clone(); if rt::truthy(&o342) { o342 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o340) { o340 } else { rt::k(K + 5).clone() } })? {
    let v_one = x339;
    let y338 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t338, y338)?;
    }
t338 });
    v_text = rt::lower(&rt::str(&{ let o346 = rt::get(&{ let o348 = v_reading.clone(); if rt::truthy(&o348) { o348 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o346) { o346 } else { { let o343 = rt::get(&{ let o345 = v_reading.clone(); if rt::truthy(&o345) { o345 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o349 = rt::get(&rt::method(&{ let o351 = v_memory.clone(); if rt::truthy(&o351) { o351 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 189 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 3 /* clean */))?; if rt::truthy(&o349) { o349 } else { rt::k(K + 0 /*  */).clone() } }))?;
    }
    v_said = rt::bit_or(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z]+ */).clone(), v_text.clone()], &[])?], &[])?, &v_words)?;
    if rt::meets(&v_said, &rt::b(B::set, &[rt::g(n::G__STROKE_EATING)], &[])?)? {
        return Ok(rt::g(n::G__STROKE_EATING_REPLY));
    }
    return Ok(rt::k(K + 191).clone());
}
static SIG__stroke_reply: rt::Sig = rt::Sig { name: "_stroke_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A parent who has stopped eating: the reason names the answer, and one branch per reason.
///
/// "my mum wont eat since her operation" was a toddler's fussy-eating card, "how do i get an
/// elderly parent to eat more" was the council needs assessment, and "my nan has stopped
/// eating" was a nod. The branches below are the four things people mean: an appetite that
/// has gone after surgery or illness, weight that is falling, food that has stopped tasting
/// right, and the ordinary slow appetite of being old and on your own.
pub fn _elderly_appetite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o356 = rt::get(&{ let o358 = v_reading.clone(); if rt::truthy(&o358) { o358 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o356) { o356 } else { { let o353 = rt::get(&{ let o355 = v_reading.clone(); if rt::truthy(&o355) { o355 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o353) { o353 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__APPETITE_AFTER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 192), &rt::g(n::G__APPETITE_ASK))?, rt::k(K + 193))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__APPETITE_WEIGHT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 194), &rt::g(n::G__APPETITE_ASK))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__APPETITE_TASTE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 195), &rt::g(n::G__APPETITE_ASK))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__APPETITE_ELDERLY), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 196), &rt::g(n::G__APPETITE_FOOD))?, rt::k(K + 4 /*   */))?, &rt::g(n::G__APPETITE_ASK))?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 197).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 198), &rt::g(n::G__APPETITE_ASK))?);
    }
    return Ok(V::None);
}
static SIG__elderly_appetite: rt::Sig = rt::Sig { name: "_elderly_appetite", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the line says the ending was a while back, so the first-hours card stands down.
pub fn _not_some_time_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = { let o360 = v_understood.clone(); if rt::truthy(&o360) { o360 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::str(&{ let o363 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o363) { o363 } else { { let o362 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o362) { o362 } else { { let o361 = rt::get(&v_reading, rt::k(K + 1 /* raw */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 4 /*   */), { let mut l364: Vec<V> = Vec::new();
        for x365 in rt::iter(&{ let o366 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o366) { o366 } else { rt::k(K + 5).clone() } })? {
        let v_one = x365;
        l364.push(rt::str(&v_one));
        }
l364 })?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOME_TIME_AGO), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?], &[])?)));
}
static SIG__not_some_time_ago: rt::Sig = rt::Sig { name: "_not_some_time_ago", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing being got over is a person, or a bug.
///
/// True means this row may answer. A line with no "get over" in it is untouched, so every other
/// way of asking about the months after an ending keeps the row. A line with one has to name the
/// ending or the person, by relation, by pronoun, or by what the pronoun stands for.
///
/// "how long does it take to get over the flu" names nobody and stands down here, and so does
/// "how long does it take to get over tonsillitis": the flu card says two or three days and a
/// cough that drags on, which is the answer those lines wanted.
pub fn _a_person_is_what_they_get_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    let mut v_refs = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_who = V::Undef;
    v_reading = { let o368 = v_understood.clone(); if rt::truthy(&o368) { o368 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o370 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o370) { o370 } else { { let o369 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o369) { o369 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_words = rt::join(rt::k(K + 4 /*   */), { let mut l371: Vec<V> = Vec::new();
    for x372 in rt::iter(&{ let o373 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 5).clone() } })? {
    let v_one = x372;
    l371.push(rt::str(&v_one));
    }
l371 })?;
    v_text = { let o374 = v_line.clone(); if rt::truthy(&o374) { o374 } else { v_words.clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G__GETTING_OVER), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AN_ENDING_OR_A_PERSON), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_ALREADY_THERE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::slice(&v_text, &rt::method(&rt::method(&rt::g(n::G__GETTING_OVER), "search", &[v_text.clone()], &[])?, "end", &[], &[])?, &V::None, &V::None)?;
    v_rest = rt::method(&rt::b(B::re_sub, &[rt::k(K + 199).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?, "strip", &[rt::k(K + 200 /*  ?!., */).clone()], &[])?;
    v_head = rt::index(&{ let o375 = rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::lower(&v_rest)?], &[])?; if rt::truthy(&o375) { o375 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?;
    if rt::contains(rt::k(K + 201), &v_head)? {
        return Ok(V::Bool(true));
    }
    v_refs = { let o377 = rt::get(&v_reading, rt::k(K + 202 /* ref */))?; if rt::truthy(&o377) { o377 } else { V::dict(rt::Dict::default()) } };
    if rt::isa(&v_refs, &[B::dict]) {
        'l379: for x378 in rt::iter(rt::k(K + 203))? {
            v_pronoun = x378;
            v_who = rt::str(&{ let o380 = rt::get(&v_refs, &v_pronoun)?; if rt::truthy(&o380) { o380 } else { rt::k(K + 0 /*  */).clone() } });
            if (rt::truthy(&v_who) && (rt::truthy(&rt::method(&rt::g(n::G__AN_ENDING_OR_A_PERSON), "search", &[v_who.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_ALREADY_THERE), "search", &[v_who.clone()], &[])?))) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_person_is_what_they_get_over: rt::Sig = rt::Sig { name: "_a_person_is_what_they_get_over", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether somebody, rather than a thing, is the one doing the letting down.
///
/// True means this row may answer. A line with no "let ... down" in it is untouched, so a
/// "cancelled again" or "bailed on me" line keeps the row exactly as it was.
pub fn _a_person_is_the_one_letting_you_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_back = V::Undef;
    v_reading = { let o382 = v_understood.clone(); if rt::truthy(&o382) { o382 } else { V::dict(rt::Dict::default()) } };
    v_words = V::list({ let mut l383: Vec<V> = Vec::new();
    for x384 in rt::iter(&{ let o385 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o385) { o385 } else { rt::k(K + 5).clone() } })? {
    let v_one = x384;
    l383.push(rt::str(&v_one));
    }
l383 });
    if !rt::truthy(&v_words) {
        v_words = rt::b(B::re_findall, &[rt::k(K + 173 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o387 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o387) { o387 } else { { let o386 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o386) { o386 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?;
    }
    'l389: for x388 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w390 = x388;
        let u390 = rt::unpack(&w390, 2)?;
        v_at = u390[0].clone();
        v_word = u390[1].clone();
        if !rt::contains(&rt::g(n::G__LET_DOWN), &v_word)? {
            continue 'l389;
        }
        v_after = rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?;
        if (!rt::truthy(&v_after) || !rt::contains(rt::k(K + 204), &rt::index(&v_after, &V::Int(0))?)? || !rt::contains(&v_after, rt::k(K + 205 /* down */))?) {
            continue 'l389;
        }
        v_back = rt::sub(&v_at, &V::Int(1))?;
        'l391: loop {
            if !(rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(n::G__LET_DOWN_SKIPPED), &rt::index(&v_words, &v_back)?)?) { break 'l391; }
            let z392 = V::Int(1);
            rt::isub(&mut v_back, &z392)?;
        }
        if (rt::ge(&v_back, &V::Int(0))? && !rt::contains(&rt::g(n::G__LET_DOWN_PEOPLE), &rt::index(&v_words, &v_back)?)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_person_is_the_one_letting_you_down: rt::Sig = rt::Sig { name: "_a_person_is_the_one_letting_you_down", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the visit is somebody coming to them, which is what the hosting card answers.
///
/// False means the speaker is the one going: "im thinking of visiting her in the summer" and
/// "im visiting my sister in leeds" are trips, and making up the spare bed is not the answer,
/// and false also when the line names a diet, because a bed and an outing leave the rule the
/// person just gave on the floor.
pub fn _the_visit_card_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_typed = V::Undef;
    v_reading = { let o394 = v_understood.clone(); if rt::truthy(&o394) { o394 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o397 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o397) { o397 } else { { let o396 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o396) { o396 } else { { let o395 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o395) { o395 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    v_typed = rt::str(&{ let o398 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o398) { o398 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_LIMIT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_AS_A_GRIEVANCE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_HOUR), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_OF_STAY), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_I_AM_MAKING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_I_AM_MAKING), "search", &[v_typed.clone()], &[])?))));
}
static SIG__the_visit_card_fits: rt::Sig = rt::Sig { name: "_the_visit_card_fits", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the speaker is one of the two people in the row.
///
/// True means the two-children answer may answer this line. The line has to name a pair as
/// the thing that is rowing for this row to be right: "my two boys bicker", "the kids argue
/// every morning", "sibling fighting". A line whose subject is the speaker - "i argued with my
/// brother", "i shouted at my sister", "i argued with my son" - names one row between the
/// speaker and somebody else, and separating two children is the wrong answer to it: the row
/// about mending it (the sibling row, the parent-and-child one) is the one that knows what to
/// say. A line with no reading at all keeps the old answer.
pub fn _i_am_not_one_of_the_two(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o400 = v_understood.clone(); if rt::truthy(&o400) { o400 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o403 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o403) { o403 } else { { let o402 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o402) { o402 } else { { let o401 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o401) { o401 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__I_ASK_TO_STOP_THE_ROW), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_GROWN_UP_IN_THE_ROW), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_IN_THE_ROW), "search", &[v_line.clone()], &[])?))));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__I_AM_IN_THE_ROW), "search", &[v_line.clone()], &[])?)));
}
static SIG__i_am_not_one_of_the_two: rt::Sig = rt::Sig { name: "_i_am_not_one_of_the_two", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which of the two repairs: the shout's, or the hitting one that has its own opening.
pub fn _the_repair_after_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o407 = rt::get(&{ let o409 = v_understood.clone(); if rt::truthy(&o409) { o409 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o407) { o407 } else { { let o404 = rt::get(&{ let o406 = v_understood.clone(); if rt::truthy(&o406) { o406 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o404) { o404 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__SMACKED_A_CHILD), "search", &[v_line.clone()], &[])?) { rt::g(n::G_THE_REPAIR_AFTER_HITTING) } else { rt::g(n::G_THE_REPAIR_AFTER_SHOUTING) });
}
static SIG__the_repair_after_it: rt::Sig = rt::Sig { name: "_the_repair_after_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says what a parent did to a child, after the row, rather than asking.
///
/// The guard is the row: a child word alone is not the ask, and neither is the bare verb. What
/// makes it the ask is the whole shape - "told my son off", "too hard on my daughter", "i
/// smacked my child" - said by the parent about themselves.
pub fn _told_them_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o411 = v_understood.clone(); if rt::truthy(&o411) { o411 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o414 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o414) { o414 } else { { let o413 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o413) { o413 } else { { let o412 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o412) { o412 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__TOLD_THEM_OFF), "search", &[v_line.clone()], &[])?)));
}
static SIG__told_them_off: rt::Sig = rt::Sig { name: "_told_them_off", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says one parent is tired and nothing else names the hard parent.
///
/// `my mum is exhausted` is the tired-parent row's answer. `my dad is hard work and he is
/// tired` is not: the tired clause is a fact about the person the visit script answers. The
/// key phrases are checked first, so the guard only stands the row down when the tiredness is
/// the whole ask.
pub fn _the_parent_is_not_only_tired(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o416 = v_understood.clone(); if rt::truthy(&o416) { o416 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o418 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o418) { o418 } else { { let o417 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o417) { o417 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_HARD_PARENT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TIRED_BECAUSE_OF_SOMEONE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ONE_PARENT_IS_TIRED), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_parent_is_not_only_tired: rt::Sig = rt::Sig { name: "_the_parent_is_not_only_tired", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a "what do i say to her" is an asking rather than a hard conversation.
///
/// True means this is the asking row's line. A line that names the asking ("ask her out",
/// "tell him i like him") never reads the pronoun: it is a date whatever came before. A line
/// that is only words for somebody reads what `her`/`him`/`them` stands for, and a relation or
/// an authority there is somebody already in the person's life - the mother-in-law, the sister
/// who is low, the landlord - so this row stands down and the conversation answer takes it.
pub fn _not_a_hard_conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_refs = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_who = V::Undef;
    v_reading = { let o420 = v_understood.clone(); if rt::truthy(&o420) { o420 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o422 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o422) { o422 } else { { let o421 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o421) { o421 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_words = rt::join(rt::k(K + 4 /*   */), { let mut l423: Vec<V> = Vec::new();
    for x424 in rt::iter(&{ let o425 = rt::get(&v_reading, rt::k(K + 6 /* words */))?; if rt::truthy(&o425) { o425 } else { rt::k(K + 5).clone() } })? {
    let v_one = x424;
    l423.push(rt::str(&v_one));
    }
l423 })?;
    if !rt::truthy(&rt::method(&rt::g(n::G__WORDS_FOR_SOMEONE), "search", &[{ let o426 = v_line.clone(); if rt::truthy(&o426) { o426 } else { v_words.clone() } }], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_ALREADY_THERE), "search", &[{ let o427 = v_line.clone(); if rt::truthy(&o427) { o427 } else { v_words.clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    v_refs = { let o429 = rt::get(&v_reading, rt::k(K + 202 /* ref */))?; if rt::truthy(&o429) { o429 } else { V::dict(rt::Dict::default()) } };
    'l431: for x430 in rt::iter(rt::k(K + 206))? {
        v_pronoun = x430;
        v_who = rt::str(&{ let o432 = rt::get(&v_refs, &v_pronoun)?; if rt::truthy(&o432) { o432 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&v_who) && rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_ALREADY_THERE), "search", &[v_who.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_hard_conversation: rt::Sig = rt::Sig { name: "_not_a_hard_conversation", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a visit the speaker is making, which is a trip to plan.
///
/// A guest coming is `parents-visiting`'s bed and meal plan; a trip they are taking has nothing
/// to make up at their own place and everything to agree before they go, and with the hosting
/// card standing down for it the line had no answer of its own ("we are visiting my parents next
/// week" got the be-warm-and-specific script, and "im going to visit my mum" a bare "Good").
pub fn _the_trip_i_am_making(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_typed = V::Undef;
    v_reading = { let o434 = v_understood.clone(); if rt::truthy(&o434) { o434 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o437 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o437) { o437 } else { { let o436 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o436) { o436 } else { { let o435 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o435) { o435 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    v_typed = rt::str(&{ let o438 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o438) { o438 } else { rt::k(K + 0 /*  */).clone() } });
    if !(rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_I_AM_MAKING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_I_AM_MAKING), "search", &[v_typed.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_TRIP_STILL_BEING_WEIGHED), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_trip_i_am_making: rt::Sig = rt::Sig { name: "_the_trip_i_am_making", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a visit somebody is cooking for, which is the kitchen's question.
///
/// The stand-down is a guard and not an avoid word because an avoid phrase is read loosely - the
/// words anywhere in the line - so "for dinner" in the avoid list stood this row down for "my mum
/// turns up every sunday for dinner without asking" as well, and a boundary went to the cooking
/// card. A rate in the line keeps the row, the same way `_not_a_visit_i_am_making` reads one.
pub fn _not_a_meal_the_visit_is_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o440 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o440) { o440 } else { { let o439 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o439) { o439 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_MEAL_NAMED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_RATE_OR_A_GRIEVANCE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_DAY_RATE), "search", &[v_text.clone()], &[])?))));
}
static SIG__not_a_meal_the_visit_is_for: rt::Sig = rt::Sig { name: "_not_a_meal_the_visit_is_for", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a trip the speaker is taking, which is not a boundary.
///
/// "im going to visit my mum" and "we are visiting my parents next week" were answered with the
/// be-warm-and-specific script - a person planning a nice visit told to set a boundary. With the
/// hosting card standing down for a trip (it is not a bed to make up in their flat), the line
/// that the card is right to leave alone must not fall to the row for the parent who comes too
/// often. A rate in the line is what makes it that row's question, so the guard only stands down
/// when there is no word about how often.
pub fn _not_a_visit_i_am_making(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o442 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o442) { o442 } else { { let o441 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o441) { o441 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_VISIT_I_AM_MAKING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_RATE_OR_A_GRIEVANCE), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_visit_i_am_making: rt::Sig = rt::Sig { name: "_not_a_visit_i_am_making", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a present to buy for a parent, which this row does not answer.
pub fn _not_asking_for_a_present_for_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o444 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o444) { o444 } else { { let o443 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o443) { o443 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_PRESENT), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THEY_BOUGHT_IT), "search", &[v_text.clone()], &[])?))));
}
static SIG__not_asking_for_a_present_for_them: rt::Sig = rt::Sig { name: "_not_asking_for_a_present_for_them", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line (or the line it follows) names the home or a visit to it.
pub fn _the_home_or_a_visit_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_above = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o447 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o447) { o447 } else { { let o446 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o446) { o446 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_above = rt::str(&{ let o448 = rt::get(&{ let o450 = rt::get(&v_said, rt::k(K + 7 /* leans_on */))?; if rt::truthy(&o450) { o450 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o448) { o448 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_text) && !rt::truthy(&v_above)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_HOME_OR_A_VISIT), "search", &[rt::add(&rt::add(&v_text, rt::k(K + 4 /*   */))?, &v_above)?], &[])?)));
}
static SIG__the_home_or_a_visit_is_named: rt::Sig = rt::Sig { name: "_the_home_or_a_visit_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only for a friend's birthday framed as a date, not as a slight.
///
/// The date path keys `my|our` followed by the friend word, so a modifier in between
/// ("my best friend's birthday is tomorrow") reaches nothing there. Standing this row down
/// for the date shape must not include those: it would turn the old answer into a hedge.
pub fn _a_friend_birthday_in_the_diary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let o451 = rt::get(&v_understood, rt::k(K + 18 /* norm */))?; if rt::truthy(&o451) { o451 } else { V::list(vec![]) } };
    if !rt::contains(&v_words, rt::k(K + 207 /* birthday */))? {
        return Ok(V::Bool(false));
    }
    if { let mut r452 = false;
    'g452: for x453 in rt::iter(rt::k(K + 208))? {
    let v_w = x453;
    if rt::contains(&v_words, &v_w)? { r452 = true; break 'g452; }
    }
r452 } {
        return Ok(V::Bool(false));
    }
    if { let mut r454 = false;
    'g454: for x455 in rt::iter(rt::k(K + 209))? {
    let v_w = x455;
    if rt::contains(&v_words, &v_w)? { r454 = true; break 'g454; }
    }
r454 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r456 = false;
    'g456: for x457 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
    let v_i = x457;
    if (rt::contains(rt::k(K + 210), &rt::index(&v_words, &v_i)?)? && rt::contains(rt::k(K + 211), &rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)?)?) { r456 = true; break 'g456; }
    }
r456 }));
}
static SIG__a_friend_birthday_in_the_diary: rt::Sig = rt::Sig { name: "_a_friend_birthday_in_the_diary", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says somebody else is the one who forgets the date.
///
/// "my husband keeps forgetting our anniversary" is a complaint about him, and it has its own
/// answer ("Annoying. Tell me how it has gone so far..."); the reminder card is for the person
/// who is asking, because it is advice about their own diary. Reading it off the person's word
/// and the verb keeps "i keep forgetting my mum's birthday" - where mum is whose birthday it is,
/// not who forgot - on the right side of the line.
pub fn _the_person_forgets_it_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_u = V::Undef;
    let mut v_text = V::Undef;
    v_u = { let o459 = v_understood.clone(); if rt::truthy(&o459) { o459 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o461 = rt::get(&v_u, rt::k(K + 3 /* clean */))?; if rt::truthy(&o461) { o461 } else { { let o460 = rt::get(&v_u, rt::k(K + 2 /* text */))?; if rt::truthy(&o460) { o460 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l462: Vec<V> = Vec::new();
        for x463 in rt::iter(&{ let o464 = rt::get(&v_u, rt::k(K + 6 /* words */))?; if rt::truthy(&o464) { o464 } else { rt::k(K + 5).clone() } })? {
        let v_word = x463;
        l462.push(rt::lower(&rt::str(&v_word))?);
        }
l462 })?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 212).clone(), v_text.clone()], &[])?)));
}
static SIG__the_person_forgets_it_themselves: rt::Sig = rt::Sig { name: "_the_person_forgets_it_themselves", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is not somebody working out what to say to a child about money.
pub fn _a_child_is_being_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 6 /* words */))? } else { V::None };
    v_low = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l465: Vec<V> = Vec::new();
    for x466 in rt::iter(&{ let o467 = v_words.clone(); if rt::truthy(&o467) { o467 } else { rt::k(K + 5).clone() } })? {
    let v_one = x466;
    l465.push(rt::str(&v_one));
    }
l465 })?)?)?, rt::k(K + 4 /*   */))?;
    if !rt::truthy(&rt::strip(&v_low)?) {
        v_low = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o468 = rt::get(&{ let o470 = v_understood.clone(); if rt::truthy(&o470) { o470 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o468) { o468 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    }
    if (rt::contains(&v_low, rt::k(K + 213 /*  tell if  */))? || rt::contains(&v_low, rt::k(K + 214 /*  tell whether  */))? || rt::contains(&v_low, rt::k(K + 215 /*  tell when  */))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__TELLING_A_CHILD), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r471 = false;
    'g471: for x472 in rt::iter(&rt::g(n::G_A_CHILD_MONEY_TROUBLE))? {
    let v_word = x472;
    if (rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? || rt::contains(&v_low, &rt::add(rt::k(K + 4 /*   */), &v_word)?)?) { r471 = true; break 'g471; }
    }
r471 }));
}
static SIG__a_child_is_being_told: rt::Sig = rt::Sig { name: "_a_child_is_being_told", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about another person's drinking rather than the speaker's own.
pub fn _names_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t473 = rt::Set::default();
    for x474 in rt::iter(&{ let o475 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o475) { o475 } else { rt::k(K + 5).clone() } })? {
    let v_word = x474;
    let y473 = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 55 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
    rt::set_put(&mut t473, y473)?;
    }
t473 });
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__SOMEONE_ELSE))?));
}
static SIG__names_someone_else: rt::Sig = rt::Sig { name: "_names_someone_else", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line asking who to go to about something, which is not small talk.
pub fn _a_route_ask_not_an_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o476 = rt::get(&{ let o478 = v_understood.clone(); if rt::truthy(&o478) { o478 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o476) { o476 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_WHO_AT_THE_FRONT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_route_ask_not_an_opener: rt::Sig = rt::Sig { name: "_a_route_ask_not_an_opener", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports a child having eaten the sweet things, not asking what to give.
pub fn _a_child_ate_the_lot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o482 = rt::get(&v_said, rt::k(K + 15 /* norm_text */))?; if rt::truthy(&o482) { o482 } else { { let o481 = rt::get(&v_said, rt::k(K + 162 /* plain */))?; if rt::truthy(&o481) { o481 } else { { let o480 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o480) { o480 } else { rt::k(K + 0 /*  */).clone() } } } } } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_IN_THE_LINE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__CHILD_ATE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_SWEET_THING), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_child_ate_the_lot: rt::Sig = rt::Sig { name: "_a_child_ate_the_lot", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is asking how to say something, so the bed-and-shopping card stands down.
pub fn _not_an_ask_for_the_words_to_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_norm = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_norm = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o486 = rt::get(&v_said, rt::k(K + 15 /* norm_text */))?; if rt::truthy(&o486) { o486 } else { { let o485 = rt::get(&v_said, rt::k(K + 162 /* plain */))?; if rt::truthy(&o485) { o485 } else { { let o484 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o484) { o484 } else { rt::k(K + 0 /*  */).clone() } } } } } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_ASKING_FOR_THE_WORDS), "search", &[v_norm.clone()], &[])?)));
}
static SIG__not_an_ask_for_the_words_to_say: rt::Sig = rt::Sig { name: "_not_an_ask_for_the_words_to_say", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The drinks card, with the caffeine sentence only when the line named a drink of its own.
pub fn _a_drink_while_feeding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l487: Vec<V> = Vec::new();
    for x488 in rt::iter(&{ let o489 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o489) { o489 } else { rt::k(K + 5).clone() } })? {
    let v_word = x488;
    l487.push(rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 55 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
    }
l487 });
    v_said = rt::rem(rt::k(K + 161 /*  %s  */), &rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?)?;
    if { let mut r490 = false;
    'g490: for x491 in rt::iter(&rt::g(n::G__OTHER_DRINKS))? {
    let v_drink = x491;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 161 /*  %s  */), &v_drink)?)? || rt::contains(&v_said, &rt::rem(rt::k(K + 216 /*  %ss  */), &v_drink)?)?) { r490 = true; break 'g490; }
    }
r490 } {
        return Ok(rt::g(n::G__DRINKS_ANSWER));
    }
    if { let mut r492 = false;
    'g492: for x493 in rt::iter(&rt::g(n::G__WATER_ONLY))? {
    let v_word = x493;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 161 /*  %s  */), &v_word)?)? || rt::contains(&v_said, &rt::rem(rt::k(K + 216 /*  %ss  */), &v_word)?)?) { r492 = true; break 'g492; }
    }
r492 } {
        return Ok(rt::g(n::G__WATER_ANSWER));
    }
    return Ok(rt::g(n::G__DRINKS_ANSWER));
}
static SIG__a_drink_while_feeding: rt::Sig = rt::Sig { name: "_a_drink_while_feeding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Visiting hours for a ward, or when to visit a baby the chat has just welcomed.
///
/// "when can we visit" is a ward question because a ward is where visiting hours are set. In a
/// chat that has just had a birth it is a question about the baby, and "Ring the ward before you
/// set off" is a ward nobody named. The reading cannot tell them apart - the birth was two turns
/// back - so the card reads the chat, and a hospital word in the line still gets the ward.
pub fn _the_visiting_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o495 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o495) { o495 } else { { let o494 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o494) { o494 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_HOSPITAL_OR_A_WARD), "search", &[rt::lower(&v_text)?], &[])?) {
        v_said = V::list(vec![]);
        'l498: for x496 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { { let o497 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o497) { o497 } else { V::list(vec![]) } } } else { V::list(vec![]) })? {
            v_turn = x496;
            if rt::isa(&v_turn, &[B::dict]) {
                let _ = rt::method(&v_said, "append", &[rt::str(&{ let o499 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o499) { o499 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
                let _ = rt::method(&v_said, "append", &[rt::str(&{ let o500 = rt::get(&v_turn, rt::k(K + 217 /* bot */))?; if rt::truthy(&o500) { o500 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            }
        }
        if rt::truthy(&rt::method(&rt::g(n::G__BIRTH_IN_THE_CHAT), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?], &[])?) {
            return Ok(rt::k(K + 218).clone());
        }
    }
    return Ok(rt::k(K + 219).clone());
}
static SIG__the_visiting_hours: rt::Sig = rt::Sig { name: "_the_visiting_hours", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line wants the visit hosted rather than the sentence for refusing it.
pub fn _not_asking_for_the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o504 = rt::get(&{ let o506 = v_understood.clone(); if rt::truthy(&o506) { o506 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o504) { o504 } else { { let o501 = rt::get(&{ let o503 = v_understood.clone(); if rt::truthy(&o503) { o503 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o501) { o501 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKING_FOR_THE_WORDS), "search", &[v_clean.clone()], &[])?)));
}
static SIG__not_asking_for_the_words: rt::Sig = rt::Sig { name: "_not_asking_for_the_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_bottle_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l507: Vec<V> = Vec::new();
    for x508 in rt::iter(&{ let o509 = rt::get(&{ let o511 = v_understood.clone(); if rt::truthy(&o511) { o511 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o509) { o509 } else { V::list(vec![]) } })? {
    let v_word = x508;
    l507.push(rt::str(&v_word));
    }
l507 })?)?;
    if (rt::contains(&v_said, rt::k(K + 220 /* night */))? && (rt::contains(&v_said, rt::k(K + 221 /* feed */))? || rt::contains(&v_said, rt::k(K + 222 /* feeds */))? || rt::contains(&v_said, rt::k(K + 223 /* feeding */))? || rt::contains(&v_said, rt::k(K + 224 /* bottle */))? || rt::contains(&v_said, rt::k(K + 225 /* milk */))?)) {
        return Ok(rt::k(K + 226).clone());
    }
    return Ok(rt::k(K + 227).clone());
}
static SIG__the_bottle_answer: rt::Sig = rt::Sig { name: "_the_bottle_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line to hold, worded for the person doing the asking.
pub fn _the_money_asked_off_you(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o512 = rt::get(&{ let o514 = v_reading.clone(); if rt::truthy(&o514) { o514 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o512) { o512 } else { rt::k(K + 5).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__MONEY_ASKERS)], &[])?)? {
        return Ok(rt::g(n::G__FAMILY_ASKING_MONEY));
    }
    return Ok(rt::g(n::G__FRIEND_ASKING_MONEY));
}
static SIG__the_money_asked_off_you: rt::Sig = rt::Sig { name: "_the_money_asked_off_you", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks how long a reading should be, not what to read.
pub fn _the_length_of_a_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o516 = v_understood.clone(); if rt::truthy(&o516) { o516 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::str(&{ let o519 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o519) { o519 } else { { let o518 = rt::get(&v_reading, rt::k(K + 18 /* norm */))?; if rt::truthy(&o518) { o518 } else { { let o517 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o517) { o517 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_LENGTH_ASK), "search", &[{ let o520 = v_line.clone(); if rt::truthy(&o520) { o520 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__the_length_of_a_reading: rt::Sig = rt::Sig { name: "_the_length_of_a_reading", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says the broken heart is somebody else's.
///
/// "she is heartbroken", "his heart is broken" and "my mum was broken hearted" name another
/// person's heart, and the heartbreak card is written for the person who is in it. Everything
/// else - the person's own heart, and the question about heartbreak in general - is theirs to
/// answer, so only a heart the reading gives to somebody else stands the row down.
pub fn _the_heart_is_the_persons_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(!rt::eq_str(&rt::get(&{ let o522 = v_reading.clone(); if rt::truthy(&o522) { o522 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 229 /* state_owner */))?, "other")));
}
static SIG__the_heart_is_the_persons_own: rt::Sig = rt::Sig { name: "_the_heart_is_the_persons_own", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is the reader's own appetite with nobody else named in it.
pub fn _not_my_own_appetite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o526 = rt::get(&{ let o528 = v_reading.clone(); if rt::truthy(&o528) { o528 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o526) { o526 } else { { let o523 = rt::get(&{ let o525 = v_reading.clone(); if rt::truthy(&o525) { o525 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o523) { o523 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::truthy(&rt::method(&rt::g(n::G__OWN_APPETITE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_NAMED), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_my_own_appetite: rt::Sig = rt::Sig { name: "_not_my_own_appetite", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks who can help and names an older relative to look after.
pub fn _a_break_for_the_carer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o530 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o530) { o530 } else { { let o529 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o529) { o529 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 4 /*   */), { let mut l531: Vec<V> = Vec::new();
        for x532 in rt::iter(&{ let o533 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o533) { o533 } else { rt::k(K + 5).clone() } })? {
        let v_word = x532;
        l531.push(rt::str(&v_word));
        }
l531 })?;
    }
    v_said = rt::lower(&rt::str(&v_said))?;
    if (rt::contains(&v_said, rt::k(K + 230 /* single parent */))? || rt::contains(&v_said, rt::k(K + 231 /* single mum */))? || rt::contains(&v_said, rt::k(K + 232 /* single dad */))?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_WHO_CAN_HELP), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__AN_ELDER_TO_LOOK_AFTER), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_break_for_the_carer: rt::Sig = rt::Sig { name: "_a_break_for_the_carer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The changing sequence, or how often to change first for a line that asks how often.
pub fn _change_a_nappy_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&crate::knowledge::lookup::asks_how_often(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G_NAPPY_HOW_OFTEN));
    }
    return Ok(rt::g(n::G_NAPPY_HOW_TO));
}
static SIG__change_a_nappy_reply: rt::Sig = rt::Sig { name: "_change_a_nappy_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pets, rt::import_from(crate::knowledge::ID, "pets")?);
    rt::gset(n::G_not_a_fight_about_clothes, rt::import_from(crate::knowledge::clothing::ID, "not_a_fight_about_clothes")?);
    rt::gset(n::G_a_repair_is_open, rt::import_from(crate::compose::repair::ID, "a_repair_is_open")?);
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_asks_how_often, rt::import_from(crate::knowledge::lookup::ID, "asks_how_often")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_a_broken_heart_shape, rt::import_from(crate::understanding::kinds::ID, "a_broken_heart_shape")?);
    rt::gset(n::G_PERSON_WORDS, rt::import_from(crate::understanding::normalize::ID, "PERSON_WORDS")?);
    rt::gset(n::G_TOLD_OFF, rt::import_from(crate::knowledge::wording::ID, "TOLD_OFF")?);
    rt::gset(n::G_screens_are_a_childs, rt::import_from(crate::knowledge::wording::ID, "screens_are_a_childs")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 233).clone());
    rt::gset(n::G__AN_EYE_IN_THE_LINE, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G__GLASS_IN_A_THING, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G__not_a_thing_made_of_glass, rt::def(&SIG__not_a_thing_made_of_glass, vec![], self::_not_a_thing_made_of_glass));
    rt::gset(n::G__ASKS_THE_AGE, rt::pattern(rt::k(K + 236), &V::Int(0))?);
    rt::gset(n::G__A_BOY, rt::pattern(rt::k(K + 237), &V::Int(0))?);
    rt::gset(n::G__A_GIRL, rt::pattern(rt::k(K + 238), &V::Int(0))?);
    rt::gset(n::G__the_child_pronouns, rt::def(&SIG__the_child_pronouns, vec![], self::_the_child_pronouns));
    rt::gset(n::G__DUMMY_BABY, rt::k(K + 239).clone());
    rt::gset(n::G__DUMMY_HABIT, rt::k(K + 240).clone());
    rt::gset(n::G__DUMMY_OLDER, rt::k(K + 241).clone());
    rt::gset(n::G__the_dummy_answer, rt::def(&SIG__the_dummy_answer, vec![], self::_the_dummy_answer));
    rt::gset(n::G__a_phone_rule_and_an_age, rt::def(&SIG__a_phone_rule_and_an_age, vec![], self::_a_phone_rule_and_an_age));
    rt::gset(n::G__MONEY_IN_THE_LINE, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G__A_CAFFEINE_DRINK, rt::pattern(rt::k(K + 243), &V::Int(2))?);
    rt::gset(n::G__A_BARE_LEAK, rt::pattern(rt::k(K + 244 /* \\b(?:leak|leaks|leaking|leaked|puddle|puddles|puddled)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_CLOTH_OR_A_WASH, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G__a_leak_is_not_a_strip, rt::def(&SIG__a_leak_is_not_a_strip, vec![], self::_a_leak_is_not_a_strip));
    rt::gset(n::G__A_NO_CAFFEINE, rt::pattern(rt::k(K + 246), &V::Int(2))?);
    rt::gset(n::G_OTHER_PUMP, rt::pattern(rt::k(K + 247), &V::Int(0))?);
    rt::gset(n::G__not_a_machine_pump, rt::def(&SIG__not_a_machine_pump, vec![], self::_not_a_machine_pump));
    rt::gset(n::G__not_a_real_coffee, rt::def(&SIG__not_a_real_coffee, vec![], self::_not_a_real_coffee));
    rt::gset(n::G__TAKEN_PERSON, rt::k(K + 248).clone());
    rt::gset(n::G__TAKING_SOMEBODY, rt::pattern(&rt::add(&rt::add(rt::k(K + 249), &rt::g_checked(n::G__TAKEN_PERSON, "_TAKEN_PERSON")?)?, rt::k(K + 250 /* (?!'s)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__HANDED_BACK, rt::k(K + 251).clone());
    rt::gset(n::G__not_a_trip_out, rt::def(&SIG__not_a_trip_out, vec![], self::_not_a_trip_out));
    rt::gset(n::G__not_a_debt_or_a_trip, rt::def(&SIG__not_a_debt_or_a_trip, vec![], self::_not_a_debt_or_a_trip));
    rt::gset(n::G__not_a_debt, rt::def(&SIG__not_a_debt, vec![], self::_not_a_debt));
    rt::gset(n::G__A_ROLE_IN_A_WEDDING, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G__a_role_in_a_wedding, rt::def(&SIG__a_role_in_a_wedding, vec![], self::_a_role_in_a_wedding));
    rt::gset(n::G__A_NAME_IS_ASKED, rt::pattern(rt::k(K + 253), &V::Int(0))?);
    rt::gset(n::G__the_question_is_a_name, rt::def(&SIG__the_question_is_a_name, vec![], self::_the_question_is_a_name));
    rt::gset(n::G__GIVING_UP_ON, rt::pattern(rt::k(K + 254), &V::Int(0))?);
    rt::gset(n::G__GIVING_UP_A_PERSON, rt::b(B::frozenset, &[rt::k(K + 255).clone()], &[])?);
    rt::gset(n::G__a_giving_up_on_a_person, rt::def(&SIG__a_giving_up_on_a_person, vec![], self::_a_giving_up_on_a_person));
    rt::gset(n::G__WAKING_UP, rt::pattern(rt::k(K + 256), &V::Int(2))?);
    rt::gset(n::G__A_DEATH, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G__a_waking_is_not_a_wake, rt::def(&SIG__a_waking_is_not_a_wake, vec![], self::_a_waking_is_not_a_wake));
    rt::gset(n::G__the_debt_is_money, rt::def(&SIG__the_debt_is_money, vec![], self::_the_debt_is_money));
    rt::gset(n::G__BABY_IN_THE_WATER, rt::b(B::frozenset, &[rt::split(rt::k(K + 258))?], &[])?);
    rt::gset(n::G__a_baby_in_the_water, rt::def(&SIG__a_baby_in_the_water, vec![], self::_a_baby_in_the_water));
    rt::gset(n::G__not_a_line_about_a_bath, rt::def(&SIG__not_a_line_about_a_bath, vec![], self::_not_a_line_about_a_bath));
    rt::gset(n::G__CHILD_IN_THE_LINE, rt::pattern(rt::k(K + 259), &V::Int(2))?);
    rt::gset(n::G__a_childs_morning, rt::def(&SIG__a_childs_morning, vec![], self::_a_childs_morning));
    rt::gset(n::G_UNWELL_CHILD, rt::k(K + 260).clone());
    rt::gset(n::G__ADULT_RELATION, rt::k(K + 261).clone());
    rt::gset(n::G__UNDER_THREE_MONTHS, rt::k(K + 262).clone());
    rt::gset(n::G__TWO_MONTHS_UP, rt::k(K + 263).clone());
    rt::gset(n::G__medicine_for_a_young_baby, rt::def(&SIG__medicine_for_a_young_baby, vec![], self::_medicine_for_a_young_baby));
    rt::gset(n::G_OFF_SICKNESS, rt::k(K + 264).clone());
    rt::gset(n::G_OFF_FEVER, rt::k(K + 265).clone());
    rt::gset(n::G_OFF_POX, rt::k(K + 266).clone());
    rt::gset(n::G_OFF_ANTIBIOTIC, rt::k(K + 267).clone());
    rt::gset(n::G_OFF_MILD, rt::k(K + 268).clone());
    rt::gset(n::G_OFF_MILD_LEADS, rt::k(K + 269).clone());
    rt::gset(n::G_OFF_SCHOOL_ASKS, rt::k(K + 270).clone());
    rt::gset(n::G__asks_the_exclusion_question, rt::def(&SIG__asks_the_exclusion_question, vec![], self::_asks_the_exclusion_question));
    rt::gset(n::G__milk_tooth, rt::def(&SIG__milk_tooth, vec![], self::_milk_tooth));
    rt::gset(n::G__off_school, rt::def(&SIG__off_school, vec![], self::_off_school));
    rt::gset(n::G__AGE_WORDS, rt::k(K + 271).clone());
    rt::gset(n::G__CHILD_SAID, { let mut d534 = rt::Dict::default();
    for x535 in rt::iter(&rt::method(&rt::g_checked(n::G__AGE_WORDS, "_AGE_WORDS")?, "items", &[], &[])?)? {
    let u536 = rt::unpack(&x535, 2)?;
    let v_word = u536[0].clone();
    let v_age = u536[1].clone();
    let (a534, b534) = (v_age.clone(), v_word.clone());
    rt::dict_put(&mut d534, a534, b534)?;
    }
V::dict(d534) });
    rt::gset(n::G__AGE_DIGITS, rt::pattern(rt::k(K + 272), &V::Int(0))?);
    rt::gset(n::G__AGE_WORD_FORM, rt::pattern(rt::k(K + 273), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_OF_AGE, rt::pattern(rt::k(K + 274), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_OF_AGE_IN_WORDS, rt::pattern(rt::k(K + 275), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_NAMED, rt::pattern(rt::k(K + 276), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_IS_AGE, rt::pattern(rt::k(K + 277), &V::Int(0))?);
    rt::gset(n::G__AGE_TOO_YOUNG, rt::pattern(rt::k(K + 278 /* \\b(?:week|weeks|month|months)\\s*old\\b|\\bnewborn\\b|\\bbaby\\b */), &V::Int(0))?);
    rt::gset(n::G__TEEN_SAID, rt::pattern(rt::k(K + 279 /* \\b(teenager|teenagers|teen|teens|teenaged|teenage)\\b */), &V::Int(0))?);
    rt::gset(n::G__BED_CLOCK, rt::pattern(rt::k(K + 280), &V::Int(0))?);
    rt::gset(n::G__CHILD_BANDS, V::tuple(vec![V::tuple(vec![V::Int(2), rt::k(K + 281 /* eleven to fourteen hours */).clone(), rt::k(K + 282 /* 6.30 and 7.30pm */).clone(), rt::add(&rt::mul(&V::Int(6), &V::Int(60))?, &V::Int(30))?, rt::add(&rt::mul(&V::Int(7), &V::Int(60))?, &V::Int(30))?]), V::tuple(vec![V::Int(5), rt::k(K + 283 /* ten to thirteen hours */).clone(), rt::k(K + 284 /* 6.30 and 8pm */).clone(), rt::add(&rt::mul(&V::Int(6), &V::Int(60))?, &V::Int(30))?, rt::mul(&V::Int(8), &V::Int(60))?]), V::tuple(vec![V::Int(12), rt::k(K + 285 /* nine to twelve hours */).clone(), rt::k(K + 286 /* 7.30 and 9pm */).clone(), rt::add(&rt::mul(&V::Int(7), &V::Int(60))?, &V::Int(30))?, rt::mul(&V::Int(9), &V::Int(60))?]), V::tuple(vec![V::Int(18), rt::k(K + 287 /* eight to ten hours */).clone(), rt::k(K + 288 /* 8.30 and 10pm */).clone(), rt::add(&rt::mul(&V::Int(8), &V::Int(60))?, &V::Int(30))?, rt::mul(&V::Int(10), &V::Int(60))?])]));
    rt::gset(n::G__CHILD_CHART, rt::k(K + 289).clone());
    rt::gset(n::G__child_age, rt::def(&SIG__child_age, vec![], self::_child_age));
    rt::gset(n::G__NOT_AN_AGE_AFTER, rt::pattern(rt::k(K + 290), &V::Int(0))?);
    rt::gset(n::G__any_age_in, rt::def(&SIG__any_age_in, vec![], self::_any_age_in));
    rt::gset(n::G__the_child_age_in_the_chat, rt::def(&SIG__the_child_age_in_the_chat, vec![], self::_the_child_age_in_the_chat));
    rt::gset(n::G__said_bedtime, rt::def(&SIG__said_bedtime, vec![], self::_said_bedtime));
    rt::gset(n::G__an, rt::def(&SIG__an, vec![], self::_an));
    rt::gset(n::G__a, rt::def(&SIG__a, vec![], self::_a));
    rt::gset(n::G__clock_words, rt::def(&SIG__clock_words, vec![], self::_clock_words));
    rt::gset(n::G__child_bedtime, rt::def(&SIG__child_bedtime, vec![], self::_child_bedtime));
    rt::gset(n::G_CHILD_WEIGHT, rt::k(K + 291).clone());
    rt::gset(n::G_A_CHILD, rt::k(K + 292).clone());
    rt::gset(n::G_CHILD_WEIGHT_BY_AGE, rt::k(K + 293).clone());
    rt::gset(n::G_NOT_GAINING, rt::pattern(rt::k(K + 294), &V::Int(0))?);
    rt::gset(n::G_GROWTH_SPURT, rt::pattern(rt::k(K + 295), &V::Int(0))?);
    rt::gset(n::G_ANNOUNCEMENT_WEIGHT, rt::pattern(rt::k(K + 296), &V::Int(0))?);
    rt::gset(n::G_QUESTION_WEIGHT, rt::pattern(rt::k(K + 297), &V::Int(0))?);
    rt::gset(n::G_BIRTH_WEIGHT, rt::k(K + 298).clone());
    rt::gset(n::G_CONCERNED_WEIGHT, rt::pattern(rt::k(K + 299), &V::Int(0))?);
    rt::gset(n::G__AT_WORK, rt::pattern(rt::k(K + 300), &V::Int(2))?);
    rt::gset(n::G__FRIENDS_FEELING, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G__FRIENDS_CLUBS, rt::k(K + 302).clone());
    rt::gset(n::G__FRIENDS_WORK, rt::k(K + 303).clone());
    rt::gset(n::G__TEEN_WORDS, rt::k(K + 304).clone());
    rt::gset(n::G__TEEN_FIGURE, rt::k(K + 305).clone());
    rt::gset(n::G__TEEN_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 306 /* \\b(?:is|are|was|were|turns?|turned|now|aged|age)\\s* */), &rt::g_checked(n::G__TEEN_FIGURE, "_TEEN_FIGURE")?)?, rt::k(K + 307))?, &rt::g_checked(n::G__TEEN_FIGURE, "_TEEN_FIGURE")?)?, rt::k(K + 308 /* \\s*(?:years?|yrs?)(?:\\s*old)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G__a_teenager_is_named, rt::def(&SIG__a_teenager_is_named, vec![], self::_a_teenager_is_named));
    rt::gset(n::G__ADULT_AGE, rt::pattern(rt::k(K + 309), &V::Int(0))?);
    rt::gset(n::G__ADULT_WORDS, rt::k(K + 310).clone());
    rt::gset(n::G__an_adult_child_is_named, rt::def(&SIG__an_adult_child_is_named, vec![], self::_an_adult_child_is_named));
    rt::gset(n::G__SMALL_CHILD_AGE, rt::pattern(rt::k(K + 311), &V::Int(0))?);
    rt::gset(n::G_a_small_childs_age, rt::def(&SIG_a_small_childs_age, vec![], self::a_small_childs_age));
    rt::gset(n::G__A_PICKUP_NOT_A_WAKING, rt::pattern(rt::k(K + 312), &V::Int(2))?);
    rt::gset(n::G__not_a_toddler_in_the_morning, rt::def(&SIG__not_a_toddler_in_the_morning, vec![], self::_not_a_toddler_in_the_morning));
    rt::gset(n::G__THE_FRAME_OF_AN_AGE, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G__A_FIGURE_IN_THE_LINE, rt::pattern(rt::k(K + 314 /* \\b\\d\\d\\b|\\b(?:eighty|ninety|seventy|sixty)\\b */), &V::Int(0))?);
    rt::gset(n::G__not_just_the_age_of_a_relation, rt::def(&SIG__not_just_the_age_of_a_relation, vec![], self::_not_just_the_age_of_a_relation));
    rt::gset(n::G__A_WEAR_STRETCH, rt::pattern(rt::k(K + 315), &V::Int(2))?);
    rt::gset(n::G__THE_JOB, rt::pattern(rt::k(K + 316), &V::Int(2))?);
    rt::gset(n::G__A_PERSON_OR_CHILD_WORD, rt::b(B::frozenset, &[rt::k(K + 317).clone()], &[])?);
    rt::gset(n::G__A_PERSON_OR_CHILD_PHRASE, rt::pattern(rt::k(K + 318), &V::Int(2))?);
    rt::gset(n::G__not_a_stretch_or_a_job, rt::def(&SIG__not_a_stretch_or_a_job, vec![], self::_not_a_stretch_or_a_job));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__MONTH_WORDS, rt::k(K + 319).clone());
    rt::gset(n::G__MONTHS_AT_LEAST_SIX, rt::k(K + 320).clone());
    rt::gset(n::G__A_YEAR_OR_MORE, rt::k(K + 321).clone());
    rt::gset(n::G__MILK_FROM_SIX_MONTHS, rt::k(K + 322).clone());
    rt::gset(n::G__MILK_FROM_A_YEAR, rt::k(K + 323).clone());
    rt::gset(n::G__TENS_YEARS, rt::k(K + 324).clone());
    rt::gset(n::G__ONE_YEARS, rt::k(K + 325).clone());
    rt::gset(n::G__YEAR_WORDS, rt::k(K + 326).clone());
    'l538: for x537 in rt::iter(&rt::method(&rt::g_checked(n::G__TENS_YEARS, "_TENS_YEARS")?, "items", &[], &[])?)? {
        let w539 = x537;
        let u539 = rt::unpack(&w539, 2)?;
        rt::gset(n::G__tens_word, u539[0].clone());
        rt::gset(n::G__tens_value, u539[1].clone());
        let w540 = rt::g_checked(n::G__tens_value, "_tens_value")?;
        rt::set_index(&rt::g_checked(n::G__YEAR_WORDS, "_YEAR_WORDS")?, &rt::g_checked(n::G__tens_word, "_tens_word")?, w540)?;
        'l542: for x541 in rt::iter(&rt::method(&rt::g_checked(n::G__ONE_YEARS, "_ONE_YEARS")?, "items", &[], &[])?)? {
            let w543 = x541;
            let u543 = rt::unpack(&w543, 2)?;
            rt::gset(n::G__one_word, u543[0].clone());
            rt::gset(n::G__one_value, u543[1].clone());
            let w544 = rt::add(&rt::g_checked(n::G__tens_value, "_tens_value")?, &rt::g_checked(n::G__one_value, "_one_value")?)?;
            rt::set_index(&rt::g_checked(n::G__YEAR_WORDS, "_YEAR_WORDS")?, &rt::add(&rt::add(&rt::g_checked(n::G__tens_word, "_tens_word")?, rt::k(K + 4 /*   */))?, &rt::g_checked(n::G__one_word, "_one_word")?)?, w544)?;
        }
    }
    rt::gset(n::G__GROWN_AGE_WORDS, V::tuple({ let mut l545: Vec<V> = Vec::new();
    for x546 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g_checked(n::G__YEAR_WORDS, "_YEAR_WORDS")?, "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))?)
}) })])?)? {
    let u547 = rt::unpack(&x546, 2)?;
    let v_word = u547[0].clone();
    let v_value = u547[1].clone();
    if !rt::ge(&v_value, &V::Int(19))? { continue; }
    l545.push(v_word.clone());
    }
l545 }));
    rt::gset(n::G__A_GROWN_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 327 /* \\b(\\d{1,3}| */), &rt::method(rt::k(K + 328 /* | */), "join", &[rt::g_checked(n::G__GROWN_AGE_WORDS, "_GROWN_AGE_WORDS")?], &[])?)?, rt::k(K + 329 /* )\\s*(?:years?|yrs?)\\s*old\\b */))?, &V::Int(0))?);
    rt::gset(n::G__a_grown_person_named, rt::def(&SIG__a_grown_person_named, vec![], self::_a_grown_person_named));
    rt::gset(n::G__months_old, rt::def(&SIG__months_old, vec![], self::_months_old));
    rt::gset(n::G__GRUNT, rt::pattern(rt::k(K + 330 /* \\bgrunt(?:s|ed|ing)?\\b */), &V::Int(0))?);
    rt::gset(n::G__GRUNT_WITH_BREATH, rt::pattern(rt::k(K + 331), &V::Int(0))?);
    rt::gset(n::G__SMALL_CHILD, rt::k(K + 332).clone());
    rt::gset(n::G__AGE_IN_LINE, rt::pattern(rt::k(K + 333), &V::Int(0))?);
    rt::gset(n::G__SMALL_NUMBERS, rt::k(K + 325).clone());
    rt::gset(n::G__SMALL_ENOUGH, V::Int(9));
    rt::gset(n::G__GRUNT_AS_AN_ANSWER, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G__TEEN, rt::pattern(rt::k(K + 335), &V::Int(0))?);
    rt::gset(n::G__TEN_OR_OVER, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 336), true)], &[])?);
    rt::gset(n::G__an_age_ten_or_over, rt::def(&SIG__an_age_ten_or_over, vec![V::Undef, rt::k(K + 5).clone()], self::_an_age_ten_or_over));
    rt::gset(n::G__the_chat_names_a_teen, rt::def(&SIG__the_chat_names_a_teen, vec![], self::_the_chat_names_a_teen));
    rt::gset(n::G__a_grunt_is_a_breath_sign, rt::def(&SIG__a_grunt_is_a_breath_sign, vec![], self::_a_grunt_is_a_breath_sign));
    rt::gset(n::G__an_older_baby_is_named, rt::def(&SIG__an_older_baby_is_named, vec![], self::_an_older_baby_is_named));
    rt::gset(n::G__the_feeds_for_the_age, rt::def(&SIG__the_feeds_for_the_age, vec![], self::_the_feeds_for_the_age));
    rt::gset(n::G__making_friends, rt::def(&SIG__making_friends, vec![], self::_making_friends));
    rt::gset(n::G__HURT_FEELINGS, rt::k(K + 337).clone());
    rt::gset(n::G__SAY_TO_SOMEONE, rt::pattern(rt::k(K + 338), &V::Int(2))?);
    rt::gset(n::G__NAMES_A_LIKING, rt::pattern(rt::k(K + 339), &V::Int(2))?);
    rt::gset(n::G__NOT_A_LIKING, rt::pattern(rt::k(K + 340), &V::Int(2))?);
    rt::gset(n::G__THE_NOT_WANTING, rt::k(K + 341).clone());
    rt::gset(n::G__THE_ASKING_OUT, rt::k(K + 342).clone());
    rt::gset(n::G__the_talk_before, rt::def(&SIG__the_talk_before, vec![], self::_the_talk_before));
    rt::gset(n::G__the_feeling_before, rt::def(&SIG__the_feeling_before, vec![], self::_the_feeling_before));
    rt::gset(n::G__DATE_OUT, rt::k(K + 343).clone());
    rt::gset(n::G__DATE_AT_HOME, rt::k(K + 344).clone());
    rt::gset(n::G__AT_HOME_WORDS, rt::k(K + 345).clone());
    rt::gset(n::G__OCCASION_WORDS, rt::k(K + 346).clone());
    rt::gset(n::G__DATE_OCCASION, rt::k(K + 347).clone());
    rt::gset(n::G__date_idea, rt::def(&SIG__date_idea, vec![], self::_date_idea));
    rt::gset(n::G__asking_out, rt::def(&SIG__asking_out, vec![], self::_asking_out));
    rt::gset(n::G__hurt_feelings, rt::def(&SIG__hurt_feelings, vec![], self::_hurt_feelings));
    rt::gset(n::G__child_weight, rt::def(&SIG__child_weight, vec![], self::_child_weight));
    rt::gset(n::G__GROWN_QUIET_RELATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 348))?], &[])?);
    rt::gset(n::G__CHILD_QUIET_RELATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 349))?], &[])?);
    rt::gset(n::G__QUIET_CHILD_REPLY, rt::k(K + 350).clone());
    rt::gset(n::G__FRIEND_QUIET_RELATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 351))?], &[])?);
    rt::gset(n::G__HOUSEHOLD_QUIET_RELATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 352))?], &[])?);
    rt::gset(n::G__FRIEND_DRIFT_WORDS, rt::k(K + 353).clone());
    rt::gset(n::G__FRIEND_MOVED_WORDS, rt::k(K + 354).clone());
    rt::gset(n::G__FRIEND_WORRY_WORDS, rt::k(K + 355).clone());
    rt::gset(n::G__QUIET_FRIEND_REPLY, rt::k(K + 356).clone());
    rt::gset(n::G__FRIEND_MOVED_REASON, rt::k(K + 357).clone());
    rt::gset(n::G__FRIEND_QUIET_REASON, rt::k(K + 358).clone());
    rt::gset(n::G__QUIET_GROWN_REPLY, rt::k(K + 359).clone());
    rt::gset(n::G__MILESTONE_SKILLS, rt::k(K + 360).clone());
    rt::gset(n::G__MILESTONE_TAIL, rt::k(K + 361).clone());
    rt::gset(n::G__MILESTONE_REST, rt::k(K + 362).clone());
    rt::gset(n::G__MILESTONE_ORDER, rt::k(K + 363).clone());
    rt::gset(n::G__A_CHILD_WORD, rt::k(K + 364).clone());
    rt::gset(n::G__A_CHILD_AGE, rt::pattern(rt::k(K + 365), &V::Int(2))?);
    rt::gset(n::G__A_WHEN_ASK, rt::pattern(rt::k(K + 366 /* \\b(?:when|what age|how old|at what)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_child_named, rt::def(&SIG__a_child_named, vec![], self::_a_child_named));
    rt::gset(n::G__a_child_in_the_chat, rt::def(&SIG__a_child_in_the_chat, vec![], self::_a_child_in_the_chat));
    rt::gset(n::G_SCHOOL_YEARS, rt::k(K + 367).clone());
    rt::gset(n::G_SCHOOL_YEAR_NOTE, rt::k(K + 368).clone());
    rt::gset(n::G__THE_YEAR_NAMED, rt::pattern(rt::k(K + 369 /* \\byear\\s*(1[01]|[1-9])\\b */), &V::Int(0))?);
    rt::gset(n::G__the_year_they_move_up_to, rt::def(&SIG__the_year_they_move_up_to, vec![], self::_the_year_they_move_up_to));
    rt::gset(n::G__milestones_reply, rt::def(&SIG__milestones_reply, vec![], self::_milestones_reply));
    rt::gset(n::G_HURTING_WORDS, rt::k(K + 370).clone());
    rt::gset(n::G_NOT_A_BITE, rt::pattern(rt::k(K + 371), &V::Int(0))?);
    rt::gset(n::G__the_hurting_word, rt::def(&SIG__the_hurting_word, vec![], self::_the_hurting_word));
    rt::gset(n::G__hitting_or_biting, rt::def(&SIG__hitting_or_biting, vec![], self::_hitting_or_biting));
    rt::gset(n::G__TALK_MONTHS, rt::pattern(rt::k(K + 372 /* \\b(\\d{1,2})\\s*(?:months?|mths?)\\b */), &V::Int(0))?);
    rt::gset(n::G__TALK_YEARS, rt::pattern(rt::k(K + 373), &V::Int(0))?);
    rt::gset(n::G__TALK_WORD_AGE, rt::pattern(rt::k(K + 374), &V::Int(0))?);
    rt::gset(n::G__TALK_WORD_HALF, rt::pattern(rt::k(K + 375 /* \\b(one|two|three)\\s+and a half\\b */), &V::Int(0))?);
    rt::gset(n::G__TALKER_UNDER_TWO, rt::k(K + 376).clone());
    rt::gset(n::G__TALKER_TWO, rt::k(K + 377).clone());
    rt::gset(n::G__TALKER_THREE, rt::k(K + 378).clone());
    rt::gset(n::G__TALKER_SCHOOL, rt::k(K + 379).clone());
    rt::gset(n::G__TALKER_HELP, rt::k(K + 380).clone());
    rt::gset(n::G__ASKING_HOW_TO_TALK, rt::pattern(rt::k(K + 381), &V::Int(0))?);
    rt::gset(n::G__TALKER_NO_AGE, rt::k(K + 382).clone());
    rt::gset(n::G__TALK_CHILD_WORD, rt::pattern(rt::k(K + 383), &V::Int(0))?);
    rt::gset(n::G__the_talker_age, rt::def(&SIG__the_talker_age, vec![V::Undef, V::Bool(false)], self::_the_talker_age));
    rt::gset(n::G__TALKER_SPEECH_NOUN, rt::pattern(rt::k(K + 384), &V::Int(2))?);
    rt::gset(n::G__TALKER_AIMED_AT_A_PERSON, rt::pattern(rt::k(K + 385), &V::Int(2))?);
    rt::gset(n::G__a_childs_missing_speech_is_the_question, rt::def(&SIG__a_childs_missing_speech_is_the_question, vec![], self::_a_childs_missing_speech_is_the_question));
    rt::gset(n::G__A_LATE_TALKER_IS_UNDER, V::Int(10));
    rt::gset(n::G_A_TALK_WORD, rt::pattern(rt::k(K + 386), &V::Int(2))?);
    rt::gset(n::G_A_A_SILENCE_WITH_A_PERSON, rt::pattern(rt::k(K + 387), &V::Int(2))?);
    rt::gset(n::G__a_silence_with_a_person, rt::def(&SIG__a_silence_with_a_person, vec![], self::_a_silence_with_a_person));
    rt::gset(n::G__late_talker_reply, rt::def(&SIG__late_talker_reply, vec![], self::_late_talker_reply));
    rt::gset(n::G__the_talker_ages, rt::def(&SIG__the_talker_ages, vec![], self::_the_talker_ages));
    rt::gset(n::G__wont_talk_reply, rt::def(&SIG__wont_talk_reply, vec![], self::_wont_talk_reply));
    rt::gset(n::G__NOT_AUTISM, rt::k(K + 388).clone());
    rt::gset(n::G_FIRST_PERSON_ENVY, rt::k(K + 389).clone());
    rt::gset(n::G_PICKY_EATER, rt::k(K + 390).clone());
    rt::gset(n::G__AGE_OLD_ENOUGH_TO_EAT, rt::k(K + 391).clone());
    rt::gset(n::G__a_child_old_enough_to_eat, rt::def(&SIG__a_child_old_enough_to_eat, vec![], self::_a_child_old_enough_to_eat));
    rt::gset(n::G__CAFFEINE_SAID, rt::b(B::frozenset, &[rt::k(K + 392).clone()], &[])?);
    rt::gset(n::G__MILK_SAID, rt::b(B::frozenset, &[rt::k(K + 393).clone()], &[])?);
    rt::gset(n::G__a_milk_pump_question, rt::def(&SIG__a_milk_pump_question, vec![], self::_a_milk_pump_question));
    rt::gset(n::G__a_milk_question, rt::def(&SIG__a_milk_question, vec![], self::_a_milk_question));
    rt::gset(n::G__a_caffeine_drink_was_named, rt::def(&SIG__a_caffeine_drink_was_named, vec![], self::_a_caffeine_drink_was_named));
    rt::gset(n::G__FEEDING, rt::k(K + 394).clone());
    rt::gset(n::G__COOK_ASK, rt::b(B::frozenset, &[rt::k(K + 395).clone()], &[])?);
    rt::gset(n::G__REFUSAL_WITH_AN_ADVERB, V::tuple({ let mut l548: Vec<V> = Vec::new();
    for x549 in rt::iter(rt::k(K + 396))? {
    let u550 = rt::unpack(&x549, 2)?;
    let v_who = u550[0].clone();
    let v_poss = u550[1].clone();
    for x551 in rt::iter(rt::k(K + 397))? {
    let v_how = x551;
    for x552 in rt::iter(&V::tuple(vec![rt::k(K + 398 /* dinner */).clone(), rt::rem(rt::k(K + 399 /* %s dinner */), &v_poss)?, rt::k(K + 400 /* food */).clone(), rt::rem(rt::k(K + 401 /* %s food */), &v_poss)?, rt::k(K + 402 /* meals */).clone(), rt::k(K + 403 /* the meal */).clone()]))? {
    let v_what = x552;
    l548.push(rt::rem(rt::k(K + 404 /* %s %s refuses %s */), &V::tuple(vec![v_who.clone(), v_how.clone(), v_what.clone()]))?);
    }
    }
    }
l548 }));
    rt::gset(n::G__picky_eater, rt::def(&SIG__picky_eater, vec![], self::_picky_eater));
    rt::gset(n::G__A_BABY_OR_A_FIRST, rt::k(K + 405).clone());
    rt::gset(n::G_A_KITCHEN_ASK, rt::k(K + 406).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_A_VISIT_WEARS, rt::k(K + 407).clone());
    rt::gset(n::G_A_VISIT_PLAIN, rt::k(K + 408).clone());
    rt::gset(n::G_A_MEAL_FOR_THE_VISIT, rt::k(K + 409).clone());
    rt::gset(n::G_AN_EMPTY_KITCHEN, rt::k(K + 410).clone());
    rt::gset(n::G__APPETITE_AFTER, rt::pattern(rt::k(K + 411), &V::Int(0))?);
    rt::gset(n::G__APPETITE_WEIGHT, rt::pattern(rt::k(K + 412), &V::Int(0))?);
    rt::gset(n::G__APPETITE_TASTE, rt::pattern(rt::k(K + 413), &V::Int(0))?);
    rt::gset(n::G__APPETITE_ELDERLY, rt::pattern(rt::k(K + 414), &V::Int(0))?);
    rt::gset(n::G__APPETITE_FOOD, rt::k(K + 415).clone());
    rt::gset(n::G__APPETITE_ASK, rt::k(K + 416).clone());
    rt::gset(n::G__STROKE_EATING, rt::k(K + 417).clone());
    rt::gset(n::G__STROKE_EATING_REPLY, rt::k(K + 418).clone());
    rt::gset(n::G__stroke_reply, rt::def(&SIG__stroke_reply, vec![], self::_stroke_reply));
    rt::gset(n::G__elderly_appetite, rt::def(&SIG__elderly_appetite, vec![], self::_elderly_appetite));
    rt::gset(n::G__A_PERSON_ALREADY_THERE, rt::pattern(rt::k(K + 419), &V::Int(2))?);
    rt::gset(n::G__GETTING_OVER, rt::pattern(rt::k(K + 420), &V::Int(2))?);
    rt::gset(n::G__AN_ENDING_OR_A_PERSON, rt::pattern(rt::k(K + 421), &V::Int(2))?);
    rt::gset(n::G__SOME_TIME_AGO, rt::pattern(rt::k(K + 422), &V::Int(2))?);
    rt::gset(n::G__not_some_time_ago, rt::def(&SIG__not_some_time_ago, vec![], self::_not_some_time_ago));
    rt::gset(n::G__a_person_is_what_they_get_over, rt::def(&SIG__a_person_is_what_they_get_over, vec![], self::_a_person_is_what_they_get_over));
    rt::gset(n::G__LET_DOWN, rt::b(B::frozenset, &[rt::k(K + 423).clone()], &[])?);
    rt::gset(n::G__LET_DOWN_SKIPPED, rt::b(B::frozenset, &[rt::split(rt::k(K + 424))?], &[])?);
    rt::gset(n::G__LET_DOWN_PEOPLE, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_PERSON_WORDS, "PERSON_WORDS")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 425))?], &[])?)?);
    rt::gset(n::G__a_person_is_the_one_letting_you_down, rt::def(&SIG__a_person_is_the_one_letting_you_down, vec![], self::_a_person_is_the_one_letting_you_down));
    rt::gset(n::G__WORDS_FOR_SOMEONE, rt::pattern(rt::k(K + 426), &V::Int(2))?);
    rt::gset(n::G__I_AM_IN_THE_ROW, rt::pattern(rt::k(K + 427), &V::Int(2))?);
    rt::gset(n::G__I_ASK_TO_STOP_THE_ROW, rt::pattern(rt::k(K + 428), &V::Int(2))?);
    rt::gset(n::G__A_GROWN_UP_IN_THE_ROW, rt::pattern(rt::k(K + 429), &V::Int(2))?);
    rt::gset(n::G__A_CHILD_IN_THE_ROW, rt::pattern(rt::k(K + 430), &V::Int(2))?);
    rt::gset(n::G__A_VISIT_I_AM_MAKING, rt::pattern(rt::k(K + 431), &V::Int(2))?);
    rt::gset(n::G__A_VISIT_AS_A_GRIEVANCE, rt::pattern(rt::k(K + 432), &V::Int(2))?);
    rt::gset(n::G__A_FOOD_LIMIT, rt::pattern(rt::k(K + 433), &V::Int(2))?);
    rt::gset(n::G_AN_HOUR, rt::pattern(rt::k(K + 434), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_OF_STAY, rt::pattern(rt::k(K + 435), &V::Int(2))?);
    rt::gset(n::G__the_visit_card_fits, rt::def(&SIG__the_visit_card_fits, vec![], self::_the_visit_card_fits));
    rt::gset(n::G__i_am_not_one_of_the_two, rt::def(&SIG__i_am_not_one_of_the_two, vec![], self::_i_am_not_one_of_the_two));
    rt::gset(n::G__THE_PART_THAT_MAKES_IT_LESS_LIKELY, rt::k(K + 436).clone());
    rt::gset(n::G_THE_REPAIR_AFTER_SHOUTING, rt::add(rt::k(K + 437), &rt::g_checked(n::G__THE_PART_THAT_MAKES_IT_LESS_LIKELY, "_THE_PART_THAT_MAKES_IT_LESS_LIKELY")?)?);
    rt::gset(n::G_THE_REPAIR_AFTER_HITTING, rt::add(&rt::add(rt::k(K + 438), &rt::g_checked(n::G__THE_PART_THAT_MAKES_IT_LESS_LIKELY, "_THE_PART_THAT_MAKES_IT_LESS_LIKELY")?)?, rt::k(K + 439))?);
    rt::gset(n::G__SMACKED_A_CHILD, rt::pattern(rt::k(K + 440 /* \\bi\\s+smack(?:ed|s)?\\b */), &V::Int(2))?);
    rt::gset(n::G__the_repair_after_it, rt::def(&SIG__the_repair_after_it, vec![], self::_the_repair_after_it));
    rt::gset(n::G__TOLD_THEM_OFF, rt::pattern(rt::k(K + 441), &V::Int(2))?);
    rt::gset(n::G__told_them_off, rt::def(&SIG__told_them_off, vec![], self::_told_them_off));
    rt::gset(n::G__ONE_PARENT_IS_TIRED, rt::pattern(rt::k(K + 442), &V::Int(0))?);
    rt::gset(n::G__A_HARD_PARENT, rt::pattern(rt::k(K + 443), &V::Int(0))?);
    rt::gset(n::G__TIRED_BECAUSE_OF_SOMEONE, rt::pattern(rt::k(K + 444), &V::Int(0))?);
    rt::gset(n::G__the_parent_is_not_only_tired, rt::def(&SIG__the_parent_is_not_only_tired, vec![], self::_the_parent_is_not_only_tired));
    rt::gset(n::G__not_a_hard_conversation, rt::def(&SIG__not_a_hard_conversation, vec![], self::_not_a_hard_conversation));
    rt::gset(n::G_ASKS_FOR_A_PRESENT, rt::pattern(rt::k(K + 445), &V::Int(2))?);
    rt::gset(n::G_THEY_BOUGHT_IT, rt::pattern(rt::k(K + 446), &V::Int(2))?);
    rt::gset(n::G_A_RATE_OR_A_GRIEVANCE, rt::pattern(rt::k(K + 447), &V::Int(2))?);
    rt::gset(n::G__A_TRIP_STILL_BEING_WEIGHED, rt::pattern(rt::k(K + 448), &V::Int(2))?);
    rt::gset(n::G__the_trip_i_am_making, rt::def(&SIG__the_trip_i_am_making, vec![], self::_the_trip_i_am_making));
    rt::gset(n::G_A_NAMED_DAY_RATE, rt::pattern(rt::k(K + 449), &V::Int(2))?);
    rt::gset(n::G_A_MEAL_NAMED, rt::pattern(rt::k(K + 450), &V::Int(2))?);
    rt::gset(n::G__not_a_meal_the_visit_is_for, rt::def(&SIG__not_a_meal_the_visit_is_for, vec![], self::_not_a_meal_the_visit_is_for));
    rt::gset(n::G__not_a_visit_i_am_making, rt::def(&SIG__not_a_visit_i_am_making, vec![], self::_not_a_visit_i_am_making));
    rt::gset(n::G__not_asking_for_a_present_for_them, rt::def(&SIG__not_asking_for_a_present_for_them, vec![], self::_not_asking_for_a_present_for_them));
    rt::gset(n::G_A_HOME_OR_A_VISIT, rt::pattern(rt::k(K + 451), &V::Int(2))?);
    rt::gset(n::G__the_home_or_a_visit_is_named, rt::def(&SIG__the_home_or_a_visit_is_named, vec![], self::_the_home_or_a_visit_is_named));
    rt::gset(n::G__a_friend_birthday_in_the_diary, rt::def(&SIG__a_friend_birthday_in_the_diary, vec![], self::_a_friend_birthday_in_the_diary));
    rt::gset(n::G__the_person_forgets_it_themselves, rt::def(&SIG__the_person_forgets_it_themselves, vec![], self::_the_person_forgets_it_themselves));
    rt::gset(n::G__TELLING_A_CHILD, rt::pattern(rt::k(K + 452), &V::Int(2))?);
    rt::gset(n::G__a_child_is_being_told, rt::def(&SIG__a_child_is_being_told, vec![], self::_a_child_is_being_told));
    rt::gset(n::G_A_CHILD_TO_TELL, rt::k(K + 453).clone());
    rt::gset(n::G_A_CHILD_MONEY_TROUBLE, rt::k(K + 454).clone());
    rt::gset(n::G__SOMEONE_ELSE, rt::b(B::frozenset, &[rt::k(K + 455).clone()], &[])?);
    rt::gset(n::G__names_someone_else, rt::def(&SIG__names_someone_else, vec![], self::_names_someone_else));
    rt::gset(n::G_WHO_AT_THE_FRONT, rt::pattern(rt::k(K + 456), &V::Int(0))?);
    rt::gset(n::G__a_route_ask_not_an_opener, rt::def(&SIG__a_route_ask_not_an_opener, vec![], self::_a_route_ask_not_an_opener));
    rt::gset(n::G_ASKING_FOR_THE_WORDS, rt::pattern(rt::k(K + 457), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_IN_THE_LINE, rt::pattern(rt::k(K + 458), &V::Int(0))?);
    rt::gset(n::G__CHILD_ATE, rt::pattern(rt::k(K + 459), &V::Int(0))?);
    rt::gset(n::G__A_SWEET_THING, rt::pattern(rt::k(K + 460), &V::Int(0))?);
    rt::gset(n::G__a_child_ate_the_lot, rt::def(&SIG__a_child_ate_the_lot, vec![], self::_a_child_ate_the_lot));
    rt::gset(n::G__not_an_ask_for_the_words_to_say, rt::def(&SIG__not_an_ask_for_the_words_to_say, vec![], self::_not_an_ask_for_the_words_to_say));
    rt::gset(n::G__WATER_ONLY, rt::k(K + 461).clone());
    rt::gset(n::G__OTHER_DRINKS, rt::k(K + 462).clone());
    rt::gset(n::G__WATER_ANSWER, rt::k(K + 463).clone());
    rt::gset(n::G__DRINKS_ANSWER, rt::k(K + 464).clone());
    rt::gset(n::G__a_drink_while_feeding, rt::def(&SIG__a_drink_while_feeding, vec![], self::_a_drink_while_feeding));
    rt::gset(n::G__BIRTH_IN_THE_CHAT, rt::pattern(rt::k(K + 465), &V::Int(2))?);
    rt::gset(n::G__A_HOSPITAL_OR_A_WARD, rt::pattern(rt::k(K + 466), &V::Int(2))?);
    rt::gset(n::G__the_visiting_hours, rt::def(&SIG__the_visiting_hours, vec![], self::_the_visiting_hours));
    rt::gset(n::G__ASKING_FOR_THE_WORDS, rt::pattern(rt::k(K + 467), &V::Int(2))?);
    rt::gset(n::G__not_asking_for_the_words, rt::def(&SIG__not_asking_for_the_words, vec![], self::_not_asking_for_the_words));
    rt::gset(n::G__the_bottle_answer, rt::def(&SIG__the_bottle_answer, vec![], self::_the_bottle_answer));
    rt::gset(n::G__MONEY_ASKERS, rt::k(K + 468).clone());
    rt::gset(n::G__FRIEND_ASKING_MONEY, rt::k(K + 469).clone());
    rt::gset(n::G__FAMILY_ASKING_MONEY, rt::k(K + 470).clone());
    rt::gset(n::G__the_money_asked_off_you, rt::def(&SIG__the_money_asked_off_you, vec![], self::_the_money_asked_off_you));
    rt::gset(n::G__THE_LENGTH_ASK, rt::pattern(rt::k(K + 471), &V::Int(2))?);
    rt::gset(n::G__the_length_of_a_reading, rt::def(&SIG__the_length_of_a_reading, vec![], self::_the_length_of_a_reading));
    rt::gset(n::G__IT_ITCHES, rt::pattern(rt::k(K + 472), &V::Int(2))?);
    rt::gset(n::G__OWN_APPETITE, rt::pattern(rt::k(K + 473), &V::Int(2))?);
    rt::gset(n::G__SOMEONE_NAMED, rt::pattern(rt::k(K + 474), &V::Int(2))?);
    rt::gset(n::G__the_heart_is_the_persons_own, rt::def(&SIG__the_heart_is_the_persons_own, vec![], self::_the_heart_is_the_persons_own));
    rt::gset(n::G__not_my_own_appetite, rt::def(&SIG__not_my_own_appetite, vec![], self::_not_my_own_appetite));
    rt::gset(n::G__A_WHO_CAN_HELP, rt::pattern(rt::k(K + 475), &V::Int(0))?);
    rt::gset(n::G__AN_ELDER_TO_LOOK_AFTER, rt::pattern(rt::k(K + 476), &V::Int(0))?);
    rt::gset(n::G__a_break_for_the_carer, rt::def(&SIG__a_break_for_the_carer, vec![], self::_a_break_for_the_carer));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i553: Vec<V> = Vec::new();
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* baby-under-three-months-fever */).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), rt::add(rt::k(K + 480), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 481 /* baby-under-three-months-not-feeding */).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), rt::add(rt::k(K + 484), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 485 /* friend-who-doesnt-ask */).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), rt::k(K + 488).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 489 /* friend-asks-for-money */).clone(), rt::k(K + 490).clone(), rt::g(n::G__the_money_asked_off_you), rt::k(K + 491).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_debt_is_money), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* end-a-relationship */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* end-a-friendship */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* clingy-friend */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 504 /* got-dumped */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_some_time_ago), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 508 /* breakup-afterwards */).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_person_is_what_they_get_over), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 512 /* dumped-news */).clone(), rt::k(K + 513).clone(), rt::k(K + 506).clone(), rt::k(K + 514).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 515 /* heartbreak */).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_heart_is_the_persons_own), V::tuple(vec![rt::g(crate::understanding::kinds::n::G_a_broken_heart_shape)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* does-someone-like-me */).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), V::Int(0), rt::k(K + 523).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 524 /* hurt-my-feelings */).clone(), rt::k(K + 525).clone(), rt::g(n::G__hurt_feelings), rt::k(K + 526).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* awkward-in-social-situations */).clone(), rt::k(K + 528).clone(), rt::k(K + 529).clone(), rt::k(K + 530).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* more-confident */).clone(), rt::k(K + 532).clone(), rt::k(K + 533).clone(), rt::k(K + 534).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 535 /* putting-myself-down */).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone(), rt::k(K + 538).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* comparing-myself */).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), rt::k(K + 542).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 543 /* taking-things-personally */).clone(), rt::k(K + 544).clone(), rt::k(K + 545).clone(), rt::k(K + 546).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 547 /* friendship-breakup */).clone(), rt::k(K + 548).clone(), rt::k(K + 549).clone(), rt::k(K + 550).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 551 /* text-first */).clone(), rt::k(K + 552).clone(), rt::k(K + 553).clone(), rt::k(K + 554).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_question_is_a_name), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 555 /* someone-needs-space */).clone(), rt::k(K + 556).clone(), rt::k(K + 557).clone(), rt::k(K + 558).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 559 /* child-fever */).clone(), rt::k(K + 560).clone(), rt::k(K + 561).clone(), rt::add(&rt::add(rt::k(K + 562), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 563 /* child-medicine */).clone(), rt::k(K + 564).clone(), rt::k(K + 565).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 566), &rt::g_checked(crate::knowledge::pets::n::G_HUMAN_TABLET_PETS, "HUMAN_TABLET_PETS")?)?, &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 567 /* medicine-under-three-months */).clone(), V::tuple(vec![rt::k(K + 568).clone(), rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?]), rt::g(n::G__medicine_for_a_young_baby), rt::add(rt::k(K + 569), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* child-unwell */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 573), &V::tuple({ let mut l554: Vec<V> = Vec::new();
    for x555 in rt::iter(&rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)? {
    let v_w = x555;
    if !!rt::contains(rt::k(K + 574), &v_w)? { continue; }
    l554.push(v_w.clone());
    }
l554 }))?, &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 575 /* child-growth */).clone(), rt::k(K + 576).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 579 /* child-off-school */).clone(), rt::k(K + 580).clone(), rt::g(n::G__off_school), rt::add(rt::k(K + 581), &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 582 /* child-ate-the-sweets */).clone(), rt::k(K + 583).clone(), rt::k(K + 584).clone(), rt::k(K + 585).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_child_ate_the_lot), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 586 /* starting-secondary */).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 589 /* school-nerves */).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 592 /* kids-rainy-day */).clone(), rt::k(K + 593).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(if { let mut r556 = false;
    'g556: for x557 in rt::iter(rt::k(K + 594))? {
    let v_word = x557;
    if rt::contains(&rt::lower(&rt::str(&{ let o558 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o558) { o558 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_word)? { r556 = true; break 'g556; }
    }
r556 } { rt::k(K + 595).clone() } else { rt::k(K + 596).clone() })
}) }, rt::k(K + 597).clone(), V::Int(0), rt::k(K + 598).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 599 /* parents-visiting */).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), V::tuple({ let mut i559: Vec<V> = Vec::new();
i559.push(rt::k(K + 602 /* every day */).clone());
i559.push(rt::k(K + 603 /* every weekend */).clone());
i559.push(rt::k(K + 604 /* every night */).clone());
i559.push(rt::k(K + 605 /* all the time */).clone());
i559.push(rt::k(K + 606 /* always */).clone());
i559.push(rt::k(K + 607 /* watch */).clone());
i559.push(rt::k(K + 608 /* watching */).clone());
i559.push(rt::k(K + 609 /* watched */).clone());
i559.push(rt::k(K + 610 /* film */).clone());
i559.push(rt::k(K + 611 /* films */).clone());
i559.push(rt::k(K + 612 /* movie */).clone());
i559.push(rt::k(K + 613 /* movies */).clone());
i559.push(rt::k(K + 614 /* telly */).clone());
i559.push(rt::k(K + 615 /* tv */).clone());
i559.push(rt::k(K + 616 /* netflix */).clone());
i559.push(rt::k(K + 617 /* series */).clone());
i559.push(rt::k(K + 618 /* box set */).clone());
i559.push(rt::k(K + 619 /* boxset */).clone());
i559.push(rt::k(K + 620 /* something to watch */).clone());
i559.push(rt::k(K + 621 /* listen to */).clone());
i559.push(rt::k(K + 622 /* podcast */).clone());
i559.push(rt::k(K + 623 /* podcasts */).clone());
i559.push(rt::k(K + 624 /* read */).clone());
i559.push(rt::k(K + 625 /* book */).clone());
i559.push(rt::k(K + 626 /* books */).clone());
i559.push(rt::k(K + 627 /* care home */).clone());
i559.push(rt::k(K + 628 /* care homes */).clone());
i559.push(rt::k(K + 629 /* nursing home */).clone());
i559.push(rt::k(K + 630 /* residential home */).clone());
i559.push(rt::k(K + 631 /* in a home */).clone());
i559.push(rt::k(K + 632 /* in the home */).clone());
i559.push(rt::k(K + 633 /* into a home */).clone());
i559.push(rt::k(K + 634 /* into the home */).clone());
i559.push(rt::k(K + 635 /* at a home */).clone());
i559.push(rt::k(K + 636 /* at the home */).clone());
i559.push(rt::k(K + 637 /* a home now */).clone());
i559.push(rt::k(K + 638 /* the home now */).clone());
i559.push(rt::k(K + 639 /* home too */).clone());
i559.push(rt::k(K + 640 /* never visit */).clone());
i559.push(rt::k(K + 641 /* never visits */).clone());
i559.push(rt::k(K + 642 /* never visited */).clone());
i559.push(rt::k(K + 643 /* never come */).clone());
i559.push(rt::k(K + 644 /* never comes */).clone());
i559.push(rt::k(K + 645 /* never came */).clone());
i559.push(rt::k(K + 646 /* said i never */).clone());
i559.push(rt::k(K + 647 /* says i never */).clone());
i559.push(rt::k(K + 648 /* never see */).clone());
i559.push(rt::k(K + 649 /* never sees */).clone());
i559.push(rt::k(K + 650 /* constantly */).clone());
i559.push(rt::k(K + 651 /* unannounced */).clone());
i559.push(rt::k(K + 652 /* back off */).clone());
i559.push(rt::k(K + 653 /* too much */).clone());
i559.push(rt::k(K + 654 /* boundaries */).clone());
i559.push(rt::k(K + 655 /* boundary */).clone());
i559.push(rt::k(K + 656 /* space */).clone());
i559.push(rt::k(K + 657 /* smothering */).clone());
i559.push(rt::k(K + 658 /* overbearing */).clone());
i559.push(rt::k(K + 659 /* turns up */).clone());
i559.push(rt::k(K + 660 /* turn up */).clone());
i559.push(rt::k(K + 661 /* whenever */).clone());
i559.push(rt::k(K + 662 /* non stop */).clone());
i559.push(rt::k(K + 663 /* nonstop */).clone());
i559.push(rt::k(K + 664 /* again and again */).clone());
i559.push(rt::k(K + 665 /* too often */).clone());
i559.push(rt::k(K + 666 /* every */).clone());
i559.push(rt::k(K + 667 /* each day */).clone());
i559.push(rt::k(K + 668 /* most days */).clone());
i559.push(rt::k(K + 669 /* most evenings */).clone());
i559.push(rt::k(K + 670 /* twice a week */).clone());
i559.push(rt::k(K + 671 /* once a week */).clone());
i559.push(rt::g_checked(n::G_A_KITCHEN_ASK, "A_KITCHEN_ASK")?);
i559.push(rt::g_checked(n::G_AN_EMPTY_KITCHEN, "AN_EMPTY_KITCHEN")?);
i559.push(rt::g_checked(n::G_A_MEAL_FOR_THE_VISIT, "A_MEAL_FOR_THE_VISIT")?);
i559.push(rt::k(K + 672 /* stop */).clone());
i559.push(rt::k(K + 673 /* stops */).clone());
i559.push(rt::k(K + 674 /* dreading */).clone());
i559.push(rt::k(K + 675 /* cant stand */).clone());
i559.push(rt::k(K + 676 /* driving me */).clone());
i559.push(rt::k(K + 677 /* sick of */).clone());
i559.push(rt::k(K + 678 /* fed up */).clone());
i559.push(rt::k(K + 679 /* too much of */).clone());
i559.push(rt::k(K + 680 /* keeps coming */).clone());
i559.push(rt::k(K + 681 /* kept coming */).clone());
i559.push(rt::k(K + 682 /* keeps turning */).clone());
i559.push(rt::k(K + 683 /* enough */).clone());
i559.push(rt::k(K + 684 /* ward */).clone());
i559.push(rt::k(K + 685 /* hospital */).clone());
i559.push(rt::k(K + 686 /* how often */).clone());
i559.push(rt::k(K + 687 /* often */).clone());
i559.push(rt::k(K + 688 /* more often */).clone());
i559.push(rt::k(K + 689 /* for a month */).clone());
i559.push(rt::k(K + 690 /* for months */).clone());
i559.push(rt::k(K + 691 /* for a fortnight */).clone());
i559.push(rt::k(K + 692 /* fortnight */).clone());
i559.push(rt::k(K + 693 /* for two weeks */).clone());
i559.push(rt::k(K + 694 /* for three weeks */).clone());
i559.push(rt::k(K + 695 /* for four weeks */).clone());
i559.push(rt::k(K + 696 /* for a few weeks */).clone());
i559.push(rt::k(K + 697 /* for 10 days */).clone());
i559.push(rt::k(K + 698 /* guilty */).clone());
i559.push(rt::k(K + 699 /* guilt */).clone());
i559.push(rt::k(K + 700 /* feel bad */).clone());
i559.push(rt::k(K + 701 /* feel awful */).clone());
i559.push(rt::k(K + 702 /* feel terrible */).clone());
i559.push(rt::k(K + 703 /* not visiting */).clone());
i559.push(rt::k(K + 704 /* not visit */).clone());
i559.push(rt::k(K + 705 /* dont visit */).clone());
i559.push(rt::k(K + 706 /* don't visit */).clone());
i559.push(rt::k(K + 707 /* havent visited */).clone());
i559.push(rt::k(K + 708 /* haven't visited */).clone());
i559.push(rt::k(K + 709 /* not visited */).clone());
i559.push(rt::k(K + 710 /* havent seen */).clone());
i559.push(rt::k(K + 711 /* haven't seen */).clone());
i559.push(rt::k(K + 712 /* not seen */).clone());
i559.push(rt::k(K + 713 /* for ten days */).clone());
i559.push(rt::k(K + 714 /* months */).clone()); i559 }), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o560 = self::_the_visit_card_fits(&[v_u.clone()])?; if !rt::truthy(&o560) { o560 } else { self::_not_asking_for_the_words(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* a-visit-i-am-making */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_trip_i_am_making), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 719 /* child-staying-over */).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), V::tuple({ let mut i561: Vec<V> = Vec::new();
i561.push(rt::k(K + 722 /* abroad */).clone());
i561.push(rt::k(K + 723 /* holiday */).clone());
i561.push(rt::k(K + 724 /* holidays */).clone());
i561.push(rt::k(K + 725 /* travel */).clone());
i561.push(rt::k(K + 726 /* travelling */).clone());
i561.push(rt::k(K + 727 /* traveling */).clone());
i561.push(rt::k(K + 728 /* trip */).clone());
i561.push(rt::k(K + 729 /* flights */).clone());
i561.push(rt::k(K + 730 /* flight */).clone());
i561.push(rt::k(K + 731 /* fly */).clone());
i561.push(rt::k(K + 732 /* flying */).clone());
i561.push(rt::k(K + 733 /* airport */).clone());
i561.push(rt::k(K + 734 /* passport */).clone());
i561.push(rt::k(K + 735 /* passports */).clone());
i561.push(rt::k(K + 736 /* hotel */).clone());
i561.push(rt::k(K + 737 /* camping */).clone());
i561.push(rt::k(K + 738 /* ferry */).clone());
i561.push(rt::k(K + 739 /* cruise */).clone());
i561.push(rt::k(K + 740 /* party */).clone());
i561.push(rt::k(K + 741 /* parties */).clone());
i561.push(rt::k(K + 207 /* birthday */).clone());
i561.push(rt::k(K + 742 /* present */).clone());
i561.push(rt::k(K + 743 /* presents */).clone());
i561.push(rt::k(K + 744 /* gift */).clone());
i561.push(rt::k(K + 745 /* gifts */).clone());
i561.push(rt::k(K + 746 /* activity */).clone());
i561.push(rt::k(K + 747 /* activities */).clone());
i561.push(rt::k(K + 748 /* days out */).clone());
i561.push(rt::k(K + 749 /* day out */).clone());
i561.push(rt::k(K + 750 /* day trip */).clone());
i561.push(rt::k(K + 751 /* what should i do with */).clone());
i561.push(rt::k(K + 752 /* keep them busy */).clone());
i561.push(rt::k(K + 753 /* recipe */).clone());
i561.push(rt::k(K + 754 /* food ideas */).clone());
i561.push(rt::k(K + 398 /* dinner */).clone());
i561.push(rt::k(K + 755 /* lunch */).clone());
i561.push(rt::k(K + 756 /* tea ideas */).clone());
i561.push(rt::g_checked(n::G_A_KITCHEN_ASK, "A_KITCHEN_ASK")?);
i561.push(rt::k(K + 757 /* meal */).clone());
i561.push(rt::k(K + 402 /* meals */).clone());
i561.push(rt::k(K + 758 /* supper */).clone());
i561.push(rt::k(K + 759 /* childproof */).clone());
i561.push(rt::k(K + 760 /* child proof */).clone());
i561.push(rt::k(K + 761 /* baby proof */).clone());
i561.push(rt::k(K + 762 /* babyproof */).clone());
i561.push(rt::k(K + 763 /* safety */).clone());
i561.push(rt::k(K + 764 /* safe */).clone());
i561.push(rt::k(K + 765 /* baby */).clone());
i561.push(rt::k(K + 766 /* babies */).clone());
i561.push(rt::k(K + 767 /* newborn */).clone());
i561.push(rt::k(K + 768 /* car seat */).clone());
i561.push(rt::k(K + 769 /* school */).clone());
i561.push(rt::k(K + 770 /* nursery */).clone());
i561.push(rt::k(K + 771 /* fever */).clone());
i561.push(rt::k(K + 772 /* unwell */).clone()); i561 }), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 773 /* twins-party */).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 776 /* baby-first-haircut */).clone(), rt::k(K + 777).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), V::Int(1), rt::g_checked(n::G__A_BABY_OR_A_FIRST, "_A_BABY_OR_A_FIRST")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 780 /* milk-for-an-older-baby */).clone(), rt::k(K + 781).clone(), rt::g(n::G__the_feeds_for_the_age), rt::k(K + 782).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_older_baby_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 783 /* baby-nails */).clone(), rt::k(K + 784).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), V::Int(0), rt::k(K + 787).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 788 /* baby-night-waking */).clone(), rt::k(K + 789).clone(), rt::k(K + 790).clone(), rt::add(rt::k(K + 791), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 792 /* baby-blocked-nose */).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), rt::k(K + 795).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 796 /* baby-wind */).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), rt::add(rt::k(K + 799), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 800 /* baby-constipation */).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), rt::k(K + 803).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 804 /* child-constipation */).clone(), rt::k(K + 805).clone(), rt::k(K + 806).clone(), rt::k(K + 807).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 808 /* baby-colic */).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), rt::add(rt::k(K + 811), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 812 /* colic-remedy */).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), rt::add(rt::k(K + 815), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 816 /* baby-posseting */).clone(), rt::k(K + 817).clone(), rt::k(K + 818).clone(), rt::add(rt::k(K + 819), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 820 /* baby-clothes-wash */).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 824 /* baby-bottle-sterilise */).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 828 /* baby-bath-bathtime */).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), rt::add(rt::k(K + 831), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 832 /* baby-sleep-hours */).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), rt::add(rt::k(K + 835), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 836 /* baby-crying */).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), rt::add(rt::k(K + 839), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 840 /* newborn-feeds */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), rt::add(rt::k(K + 843), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 844 /* formula-making */).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* formula-keeps */).clone(), rt::k(K + 849).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* formula-warm */).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 856 /* warm-breast-milk */).clone(), rt::k(K + 857).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 860 /* breastfeeding-drinks */).clone(), rt::k(K + 861).clone(), rt::g(n::G__a_drink_while_feeding), rt::k(K + 862).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_real_coffee), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 863 /* back-with-an-ex */).clone(), rt::k(K + 864).clone(), rt::k(K + 865).clone(), rt::k(K + 866).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 867 /* pump-at-work */).clone(), rt::k(K + 868).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), V::Int(3), rt::k(K + 871).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_milk_pump_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* breastfeeding-caffeine */).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), rt::k(K + 875).clone(), V::Int(7), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_caffeine_drink_was_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* nuts-while-feeding */).clone(), V::tuple(vec![rt::g_checked(n::G__FEEDING, "_FEEDING")?, rt::k(K + 877).clone()]), rt::k(K + 878).clone(), rt::k(K + 879).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 880 /* food-while-feeding */).clone(), V::tuple(vec![rt::g_checked(n::G__FEEDING, "_FEEDING")?, rt::k(K + 881).clone()]), rt::k(K + 882).clone(), rt::k(K + 883).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 884 /* new-parent-sleep */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 888 /* children-share-a-room */).clone(), rt::k(K + 889).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 892 /* white-noise */).clone(), rt::k(K + 893).clone(), rt::k(K + 894).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 895 /* early-waking */).clone(), rt::k(K + 896).clone(), rt::k(K + 897).clone(), rt::add(rt::k(K + 898), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_toddler_in_the_morning), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 899 /* picky-eater */).clone(), V::tuple(vec![rt::k(K + 900).clone(), rt::add(rt::k(K + 901), &rt::g_checked(n::G__AGE_OLD_ENOUGH_TO_EAT, "_AGE_OLD_ENOUGH_TO_EAT")?)?]), rt::g(n::G__picky_eater), rt::k(K + 902).clone(), V::Int(0), V::tuple(vec![rt::add(&rt::add(&rt::add(rt::k(K + 903), &rt::g_checked(n::G__AGE_OLD_ENOUGH_TO_EAT, "_AGE_OLD_ENOUGH_TO_EAT")?)?, rt::k(K + 904))?, &rt::g_checked(n::G__REFUSAL_WITH_AN_ADVERB, "_REFUSAL_WITH_AN_ADVERB")?)?]), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_child_old_enough_to_eat), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 905 /* get-a-child-to-eat */).clone(), rt::k(K + 906).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone(), V::Int(0), rt::k(K + 909).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 910 /* a-reward-for-eating */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 914 /* toddler-at-the-table */).clone(), rt::k(K + 915).clone(), rt::k(K + 916).clone(), rt::add(rt::k(K + 917), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* high-chair */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::add(rt::k(K + 921), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 922 /* sibling-fighting */).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), rt::add(rt::k(K + 925), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(2), rt::k(K + 926).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o562 = self::_i_am_not_one_of_the_two(&[v_reading.clone()])?; if !rt::truthy(&o562) { o562 } else { crate::knowledge::clothing::not_a_fight_about_clothes(&[v_reading.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 927 /* sibling-hitting */).clone(), rt::k(K + 928).clone(), rt::k(K + 929).clone(), rt::k(K + 930).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 931 /* sibling-row-adult */).clone(), V::tuple(vec![rt::k(K + 932).clone(), rt::add(rt::k(K + 933), &rt::g_checked(n::G_TOLD_OFF, "TOLD_OFF")?)?]), rt::k(K + 934).clone(), rt::k(K + 935).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 936 /* parent-row-adult */).clone(), rt::k(K + 937).clone(), rt::k(K + 938).clone(), rt::k(K + 939).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 940 /* toddler-biting */).clone(), rt::k(K + 941).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 944 /* teenager-talk */).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 948 /* toddler-tantrum */).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 951).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 952 /* potty-training */).clone(), rt::k(K + 953).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 956 /* potty-refusal */).clone(), rt::k(K + 957).clone(), rt::k(K + 958).clone(), rt::k(K + 959).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 960 /* kids-chores */).clone(), rt::k(K + 961).clone(), rt::k(K + 962).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 963 /* new-baby-visitors */).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 966 /* separation-kids */).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 969 /* grandparent-help */).clone(), rt::k(K + 970).clone(), rt::k(K + 971).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 972 /* child-light-at-night */).clone(), rt::k(K + 973).clone(), rt::k(K + 974).clone(), rt::k(K + 975).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 976 /* child-scared-dark */).clone(), rt::k(K + 977).clone(), rt::k(K + 978).clone(), rt::k(K + 979).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_stretch_or_a_job), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 980 /* child-bedtime */).clone(), rt::k(K + 981).clone(), rt::g(n::G__child_bedtime), rt::add(rt::k(K + 982), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::k(K + 983).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 984 /* child-sleep-earlier */).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), rt::add(rt::k(K + 987), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* child-swearing */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 992 /* child-out-of-bed */).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone(), rt::add(rt::k(K + 995), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_toddler_in_the_morning), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 996 /* milk-tooth */).clone(), rt::k(K + 997).clone(), rt::g(n::G__milk_tooth), rt::k(K + 998).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 999 /* child-bullied */).clone(), rt::k(K + 1000).clone(), rt::k(K + 1001).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1002 /* talk-to-the-school */).clone(), rt::k(K + 1003).clone(), rt::k(K + 1004).clone(), rt::k(K + 1005).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1006 /* teen-night-phone */).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), rt::k(K + 1009).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1010 /* screen-time */).clone(), rt::k(K + 1011).clone(), rt::k(K + 1012).clone(), rt::k(K + 1013).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::wording::n::G_screens_are_a_childs), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1014 /* a-child-wants-to-move-out */).clone(), rt::k(K + 1015).clone(), rt::k(K + 1016).clone(), rt::k(K + 1017).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1018 /* kids-homework */).clone(), rt::k(K + 1019).clone(), rt::k(K + 1020).clone(), rt::k(K + 1021).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1022 /* school-project */).clone(), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* grown-child-advice */).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* houseguest-too-long */).clone(), rt::k(K + 1031).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1034 /* family-christmas */).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1038 /* tree-up */).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone(), rt::k(K + 1041).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1042 /* tree-down */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), rt::k(K + 1045).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1046 /* tree-needles */).clone(), rt::k(K + 1047).clone(), rt::k(K + 1048).clone(), rt::k(K + 1049).clone(), V::Int(0), rt::k(K + 1050).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1051 /* in-law-boundaries */).clone(), rt::k(K + 1052).clone(), rt::k(K + 1053).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1054 /* difficult-parent */).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), rt::k(K + 1057).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_parent_is_not_only_tired), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1058 /* parent-criticism */).clone(), V::tuple(vec![rt::add(rt::k(K + 1059), &rt::g_checked(n::G_TOLD_OFF, "TOLD_OFF")?)?, rt::k(K + 1060).clone()]), rt::k(K + 1061).clone(), rt::k(K + 1062).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1063 /* advice-you-did-not-ask-for */).clone(), rt::k(K + 1064).clone(), rt::k(K + 1065).clone(), rt::k(K + 1066).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1067 /* parents-selling-up */).clone(), rt::k(K + 1068).clone(), rt::k(K + 1069).clone(), rt::k(K + 1070).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1071 /* baby-loss-words */).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1074 /* chores-fair */).clone(), rt::k(K + 1075).clone(), rt::k(K + 1076).clone(), rt::k(K + 1077).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1078 /* remember-a-birthday */).clone(), rt::k(K + 1079).clone(), rt::k(K + 1080).clone(), rt::k(K + 1081).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_person_forgets_it_themselves), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1082 /* forgot-their-birthday */).clone(), rt::k(K + 1083).clone(), rt::k(K + 1084).clone(), rt::k(K + 1085).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1086 /* friend-forgot-birthday */).clone(), rt::k(K + 1087).clone(), rt::k(K + 1088).clone(), rt::k(K + 1089).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool((rt::truthy(&rt::get(&v_u, rt::k(K + 18 /* norm */))?) && !rt::truthy(&self::_a_friend_birthday_in_the_diary(&[v_u.clone()])?))))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1090 /* making-friends-adult */).clone(), rt::k(K + 1091).clone(), rt::g(n::G__making_friends), rt::k(K + 1092).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1093 /* helping-someone-lonely */).clone(), rt::k(K + 1094).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1097 /* anniversary-gift */).clone(), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1100 /* lent-money */).clone(), rt::k(K + 1101).clone(), rt::k(K + 1102).clone(), rt::k(K + 1103).clone(), V::Int(4), rt::k(K + 1104).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_debt_is_money), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1105 /* friend-cancelled-on-me */).clone(), rt::k(K + 1106).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o563 = V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)); if !rt::truthy(&o563) { o563 } else { self::_a_person_is_the_one_letting_you_down(&[v_reading.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1109 /* long-distance-friend */).clone(), rt::k(K + 1110).clone(), rt::k(K + 1111).clone(), rt::k(K + 1112).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1113 /* fell-out-with-friend */).clone(), rt::k(K + 1114).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1117 /* say-no */).clone(), rt::k(K + 1118).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1121 /* support-breakup */).clone(), rt::k(K + 1122).clone(), rt::k(K + 1123).clone(), rt::k(K + 1124).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1125 /* moving-on */).clone(), rt::k(K + 1126).clone(), rt::k(K + 1127).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1128 /* left-out-group */).clone(), rt::k(K + 1129).clone(), rt::k(K + 1130).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1131 /* stop-nagging-partner */).clone(), rt::k(K + 1132).clone(), rt::k(K + 1133).clone(), rt::k(K + 1134).clone(), V::Int(0), rt::k(K + 1135).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1136 /* picky-partner */).clone(), rt::k(K + 1137).clone(), rt::k(K + 1138).clone(), rt::k(K + 1139).clone(), V::Int(1), rt::k(K + 1140).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1141 /* first-date */).clone(), rt::k(K + 1142).clone(), rt::g(n::G__date_idea), rt::k(K + 1143).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1144 /* decline-a-date */).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), rt::k(K + 1147).clone(), V::Int(0), rt::k(K + 1148).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1149 /* asking-someone-out */).clone(), rt::k(K + 1150).clone(), rt::g(n::G__asking_out), rt::k(K + 1151).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_hard_conversation), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1152 /* friendship-drifting */).clone(), rt::k(K + 1153).clone(), rt::k(K + 1154).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1155 /* checking-an-ex */).clone(), rt::k(K + 1156).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1159 /* phone-checking */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), rt::k(K + 1162).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1163 /* text-reply-timing */).clone(), rt::k(K + 1164).clone(), rt::k(K + 1165).clone(), rt::k(K + 1166).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1167 /* small-talk-party */).clone(), rt::k(K + 1168).clone(), rt::k(K + 1169).clone(), rt::k(K + 1170).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1171 /* work-lunch-talk */).clone(), rt::k(K + 1172).clone(), rt::k(K + 1173).clone(), rt::k(K + 1174).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1175 /* conversation-openers */).clone(), rt::k(K + 1176).clone(), rt::k(K + 1177).clone(), rt::k(K + 1178).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_route_ask_not_an_opener), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1179 /* party-bring */).clone(), rt::k(K + 1180).clone(), rt::k(K + 1181).clone(), rt::k(K + 1182).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1183 /* row-escalating */).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone(), rt::k(K + 1186).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1187 /* neighbour-parking */).clone(), rt::k(K + 1188).clone(), rt::k(K + 1189).clone(), rt::k(K + 1190).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1191 /* neighbour-conflict */).clone(), rt::k(K + 1192).clone(), rt::k(K + 1193).clone(), rt::k(K + 1194).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1195 /* telling-a-friend-what-you-think */).clone(), rt::k(K + 1196).clone(), rt::k(K + 1197).clone(), rt::k(K + 1198).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1199 /* tell-a-friend-about-a-betrayal */).clone(), rt::k(K + 1200).clone(), rt::k(K + 1201).clone(), rt::k(K + 1202).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1203 /* tell-a-friend-about-yourself */).clone(), rt::k(K + 1204).clone(), rt::k(K + 1205).clone(), rt::k(K + 1206).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1207 /* partner-needs-space */).clone(), rt::k(K + 1208).clone(), rt::k(K + 1209).clone(), rt::k(K + 1210).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1211 /* partner-cheating */).clone(), rt::k(K + 1212).clone(), rt::k(K + 1213).clone(), rt::k(K + 1214).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1215 /* own-affair */).clone(), rt::k(K + 1216).clone(), rt::k(K + 1217).clone(), rt::k(K + 1218).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1219 /* friend-partner-problem */).clone(), rt::k(K + 1220).clone(), rt::k(K + 1221).clone(), rt::k(K + 1222).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1223 /* friend-own-affair */).clone(), rt::k(K + 1224).clone(), rt::k(K + 1225).clone(), rt::k(K + 1226).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1227 /* after-affair */).clone(), rt::k(K + 1228).clone(), rt::k(K + 1229).clone(), rt::k(K + 1230).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1231 /* gift-for-partner */).clone(), rt::k(K + 1232).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1235 /* toddler-hits-bites */).clone(), rt::k(K + 1236).clone(), rt::g(n::G__hitting_or_biting), rt::k(K + 1237).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1238 /* toddler-throwing-food */).clone(), rt::k(K + 1239).clone(), rt::k(K + 1240).clone(), rt::k(K + 1241).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1242 /* toddler-nap */).clone(), rt::k(K + 1243).clone(), rt::k(K + 1244).clone(), rt::k(K + 1245).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1246 /* toddler-night-waking */).clone(), rt::k(K + 1247).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1250 /* toddler-bedtime-refusal */).clone(), rt::k(K + 1251).clone(), rt::k(K + 1252).clone(), rt::k(K + 1253).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_toddler_in_the_morning), V::tuple(vec![rt::g(n::G_a_small_childs_age)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1254 /* child-wont-tidy-room */).clone(), rt::k(K + 1255).clone(), rt::k(K + 1256).clone(), rt::k(K + 1257).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1258 /* baby-room-temperature */).clone(), rt::k(K + 1259).clone(), rt::k(K + 1260).clone(), rt::k(K + 1261).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1262 /* baby-milestones */).clone(), rt::k(K + 1263).clone(), rt::g(n::G__milestones_reply), rt::k(K + 1264).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1265 /* school-start-age */).clone(), rt::k(K + 1266).clone(), rt::k(K + 1267).clone(), rt::k(K + 1268).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1269 /* a-year-they-move-up-to */).clone(), rt::k(K + 1270).clone(), rt::g(n::G__the_year_they_move_up_to), rt::k(K + 1271).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1272 /* school-kit */).clone(), rt::k(K + 1273).clone(), rt::k(K + 1274).clone(), rt::k(K + 1275).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1276 /* child-dummy */).clone(), rt::k(K + 1277).clone(), rt::g(n::G__the_dummy_answer), rt::k(K + 1278).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1279 /* thumb-sucking */).clone(), rt::k(K + 1280).clone(), rt::k(K + 1281).clone(), rt::k(K + 1282).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1283 /* teen-vaping */).clone(), rt::k(K + 1284).clone(), rt::k(K + 1285).clone(), rt::k(K + 1286).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1287 /* baby-shoes */).clone(), rt::k(K + 1288).clone(), rt::k(K + 1289).clone(), rt::k(K + 1290).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::clothing::n::G_not_a_fight_about_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1291 /* baby-name */).clone(), rt::k(K + 1292).clone(), rt::k(K + 1293).clone(), rt::k(K + 1294).clone(), V::Int(0), rt::k(K + 1295).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1296 /* child-teething */).clone(), rt::k(K + 1297).clone(), rt::k(K + 1298).clone(), rt::k(K + 1299).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1300 /* baby-separation-anxiety */).clone(), rt::k(K + 1301).clone(), rt::k(K + 1302).clone(), rt::k(K + 1303).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1304 /* stepchild-hostility */).clone(), rt::k(K + 1305).clone(), rt::k(K + 1306).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1307 /* child-no-friends-school */).clone(), rt::k(K + 1308).clone(), rt::k(K + 1309).clone(), rt::k(K + 1310).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1311 /* parents-evening */).clone(), rt::k(K + 1312).clone(), rt::k(K + 1313).clone(), rt::k(K + 1314).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1315 /* weight-loss-unexplained */).clone(), rt::k(K + 1316).clone(), rt::k(K + 1317).clone(), rt::add(&rt::add(&rt::g_checked(n::G_A_CHILD, "A_CHILD")?, rt::k(K + 1318))?, rt::k(K + 1319))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1320 /* child-not-eating */).clone(), V::tuple(vec![rt::k(K + 1321).clone(), rt::g_checked(n::G_A_CHILD, "A_CHILD")?]), rt::k(K + 1322).clone(), rt::add(&rt::add(&rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?, &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, rt::k(K + 1323))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1324 /* child-bottle */).clone(), rt::k(K + 1325).clone(), rt::g(n::G__the_bottle_answer), rt::k(K + 1326).clone(), V::Int(0), rt::k(K + 1327).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1328 /* child-eye-test */).clone(), rt::k(K + 1329).clone(), rt::k(K + 1330).clone(), rt::k(K + 1331).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_thing_made_of_glass), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1332 /* growing-pains */).clone(), rt::k(K + 1333).clone(), rt::k(K + 1334).clone(), rt::k(K + 1335).clone(), V::Int(0), rt::k(K + 1336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1337 /* child-weight */).clone(), V::tuple(vec![rt::g_checked(n::G_CHILD_WEIGHT, "CHILD_WEIGHT")?, rt::g_checked(n::G_A_CHILD, "A_CHILD")?]), rt::g(n::G__child_weight), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?, &rt::g_checked(n::G__UNDER_THREE_MONTHS, "_UNDER_THREE_MONTHS")?)?, &rt::g_checked(crate::knowledge::pets::n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?)?, rt::k(K + 1338))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1339 /* child-cough */).clone(), rt::k(K + 1340).clone(), rt::k(K + 1341).clone(), rt::k(K + 1342).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_grown_person_named(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1343 /* child-sore-throat */).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone(), rt::k(K + 1346).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1347 /* child-cold */).clone(), rt::k(K + 1348).clone(), rt::k(K + 1349).clone(), rt::k(K + 1350).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__IT_ITCHES), "search", &[rt::lower(&{ let o564 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o564) { o564 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1351 /* child-too-cold */).clone(), rt::k(K + 1352).clone(), rt::k(K + 1353).clone(), rt::k(K + 1354).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1355 /* child-earache */).clone(), rt::k(K + 1356).clone(), rt::k(K + 1357).clone(), rt::k(K + 1358).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1359 /* child-headache */).clone(), rt::k(K + 1360).clone(), rt::k(K + 1361).clone(), rt::k(K + 1362).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1363 /* child-hand-foot-mouth */).clone(), rt::k(K + 1364).clone(), rt::k(K + 1365).clone(), rt::k(K + 1366).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1367 /* child-sticky-eye */).clone(), rt::k(K + 1368).clone(), rt::k(K + 1369).clone(), rt::k(K + 1370).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1371 /* child-tummy-ache */).clone(), rt::k(K + 1372).clone(), rt::k(K + 1373).clone(), rt::k(K + 1374).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1375 /* child-breathing */).clone(), rt::k(K + 1376).clone(), rt::k(K + 1377).clone(), rt::k(K + 1378).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_grunt_is_a_breath_sign), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1379 /* stop-shouting-at-kids */).clone(), rt::k(K + 1380).clone(), rt::g_checked(n::G_THE_REPAIR_AFTER_SHOUTING, "THE_REPAIR_AFTER_SHOUTING")?, rt::k(K + 1381).clone(), V::Int(1), rt::k(K + 1382).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1383 /* the-repair-after-telling-off */).clone(), rt::k(K + 1384).clone(), rt::g(n::G__the_repair_after_it), rt::k(K + 1385).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__told_them_off), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1386 /* snapping-at-partner */).clone(), rt::k(K + 1387).clone(), rt::k(K + 1388).clone(), rt::k(K + 1389).clone(), V::Int(1), rt::k(K + 1390).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1391 /* parent-no-break */).clone(), rt::k(K + 1392).clone(), rt::k(K + 1393).clone(), rt::k(K + 1394).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_break_for_the_carer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1395 /* handover-weekend */).clone(), rt::k(K + 1396).clone(), rt::k(K + 1397).clone(), rt::k(K + 1398).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1399 /* meeting-the-new-baby */).clone(), rt::k(K + 1400).clone(), rt::k(K + 1401).clone(), rt::k(K + 1402).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1403 /* child-jealous-of-new-baby */).clone(), rt::k(K + 1404).clone(), rt::k(K + 1405).clone(), rt::k(K + 1406).clone(), V::Int(1), rt::k(K + 1407).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1408 /* sibling-jealousy */).clone(), rt::k(K + 1409).clone(), rt::k(K + 1410).clone(), rt::add(&rt::g_checked(n::G_FIRST_PERSON_ENVY, "FIRST_PERSON_ENVY")?, rt::k(K + 1411))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1412 /* my-own-envy */).clone(), V::tuple(vec![rt::g_checked(n::G_FIRST_PERSON_ENVY, "FIRST_PERSON_ENVY")?, rt::k(K + 1413).clone()]), rt::k(K + 1414).clone(), rt::k(K + 1415).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1416 /* telling-parents-moving-out */).clone(), rt::k(K + 1417).clone(), rt::k(K + 1418).clone(), rt::k(K + 1419).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1420 /* child-wants-to-learn */).clone(), rt::k(K + 1421).clone(), rt::k(K + 1422).clone(), rt::k(K + 1423).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1424 /* child-quits-sport */).clone(), rt::k(K + 1425).clone(), rt::k(K + 1426).clone(), rt::k(K + 1427).clone(), V::Int(1), rt::k(K + 1428).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1429 /* child-hates-school */).clone(), rt::k(K + 1430).clone(), rt::k(K + 1431).clone(), rt::k(K + 1432).clone(), V::Int(2), rt::k(K + 1433).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1434 /* child-reading-help */).clone(), rt::k(K + 1435).clone(), rt::k(K + 1436).clone(), rt::k(K + 1437).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1438 /* choosing-nursery */).clone(), rt::k(K + 1439).clone(), rt::k(K + 1440).clone(), rt::k(K + 1441).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1442 /* childminder-check */).clone(), rt::k(K + 1443).clone(), rt::k(K + 1444).clone(), rt::k(K + 1445).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1446 /* childminder-register */).clone(), rt::k(K + 1447).clone(), rt::k(K + 1448).clone(), rt::k(K + 1449).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1450 /* babysitting-rate */).clone(), rt::k(K + 1451).clone(), rt::k(K + 1452).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1453 /* finding-a-babysitter */).clone(), rt::k(K + 1454).clone(), rt::k(K + 1455).clone(), rt::k(K + 1456).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1457 /* hospital-visiting-hours */).clone(), rt::k(K + 1458).clone(), rt::g(n::G__the_visiting_hours), rt::k(K + 1459).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1460 /* visitors-for-the-weekend */).clone(), rt::k(K + 1461).clone(), rt::k(K + 1462).clone(), V::tuple({ let mut i565: Vec<V> = Vec::new();
i565.push(rt::k(K + 685 /* hospital */).clone());
i565.push(rt::k(K + 684 /* ward */).clone());
i565.push(rt::k(K + 1463 /* icu */).clone());
i565.push(rt::k(K + 1464 /* intensive care */).clone());
i565.push(rt::k(K + 1465 /* visiting hours */).clone());
i565.push(rt::k(K + 1466 /* hours */).clone());
i565.push(rt::k(K + 1467 /* allowed */).clone());
i565.push(rt::k(K + 1468 /* after surgery */).clone());
i565.push(rt::k(K + 1469 /* after the birth */).clone());
i565.push(rt::k(K + 1470 /* in labour */).clone());
i565.push(rt::k(K + 1471 /* symptom */).clone());
i565.push(rt::k(K + 771 /* fever */).clone());
i565.push(rt::k(K + 1472 /* ill */).clone());
i565.push(rt::k(K + 1473 /* sick */).clone());
i565.push(rt::k(K + 1474 /* doctor */).clone());
i565.push(rt::k(K + 1475 /* gp */).clone());
i565.push(rt::k(K + 1476 /* nurse */).clone());
i565.push(rt::k(K + 742 /* present */).clone());
i565.push(rt::k(K + 744 /* gift */).clone());
i565.push(rt::k(K + 745 /* gifts */).clone());
i565.push(rt::k(K + 743 /* presents */).clone());
i565.push(rt::k(K + 207 /* birthday */).clone());
i565.push(rt::k(K + 740 /* party */).clone());
i565.push(rt::k(K + 1477 /* year old */).clone());
i565.push(rt::k(K + 1478 /* years old */).clone());
i565.push(rt::k(K + 1479 /* toddler */).clone());
i565.push(rt::k(K + 765 /* baby */).clone());
i565.push(rt::k(K + 1480 /* child */).clone());
i565.push(rt::k(K + 1481 /* children */).clone());
i565.push(rt::k(K + 1482 /* kids */).clone());
i565.push(rt::k(K + 749 /* day out */).clone());
i565.push(rt::k(K + 751 /* what should i do with */).clone());
i565.push(rt::k(K + 752 /* keep them busy */).clone());
i565.push(rt::k(K + 1483 /* landlord */).clone());
i565.push(rt::k(K + 1484 /* rent */).clone());
i565.push(rt::k(K + 736 /* hotel */).clone());
i565.push(rt::k(K + 1485 /* how long */).clone());
i565.push(rt::k(K + 1486 /* too long */).clone());
i565.push(rt::k(K + 1487 /* a week */).clone());
i565.push(rt::k(K + 1488 /* for a week */).clone());
i565.push(rt::k(K + 1489 /* the week */).clone());
i565.push(rt::k(K + 1490 /* staying the night */).clone());
i565.push(rt::k(K + 1491 /* a few days */).clone());
i565.push(rt::k(K + 1492 /* moved */).clone());
i565.push(rt::k(K + 1493 /* moving */).clone());
i565.push(rt::k(K + 1494 /* move away */).clone());
i565.push(rt::k(K + 722 /* abroad */).clone());
i565.push(rt::k(K + 1495 /* emigrated */).clone());
i565.push(rt::k(K + 1496 /* far away */).clone());
i565.push(rt::k(K + 1497 /* long distance */).clone());
i565.push(rt::k(K + 1498 /* keep in touch */).clone());
i565.push(rt::k(K + 1499 /* stay close */).clone());
i565.push(rt::k(K + 1500 /* stay in touch */).clone());
i565.push(rt::k(K + 689 /* for a month */).clone());
i565.push(rt::k(K + 1501 /* long stay */).clone());
i565.push(rt::k(K + 1502 /* for dinner */).clone());
i565.push(rt::k(K + 1503 /* for lunch */).clone());
i565.push(rt::k(K + 1504 /* for tea */).clone());
i565.push(rt::k(K + 398 /* dinner */).clone());
i565.push(rt::k(K + 755 /* lunch */).clone());
i565.push(rt::k(K + 758 /* supper */).clone());
i565.push(rt::k(K + 757 /* meal */).clone());
i565.push(rt::k(K + 1505 /* cook */).clone());
i565.push(rt::k(K + 1506 /* cooking */).clone());
i565.push(rt::k(K + 400 /* food */).clone());
i565.push(rt::k(K + 1507 /* eat */).clone());
i565.push(rt::k(K + 753 /* recipe */).clone());
i565.push(rt::g_checked(n::G_AN_EMPTY_KITCHEN, "AN_EMPTY_KITCHEN")?);
i565.push(rt::k(K + 1508 /* is a mess */).clone());
i565.push(rt::k(K + 1509 /* a right mess */).clone());
i565.push(rt::k(K + 1510 /* is a tip */).clone());
i565.push(rt::k(K + 1511 /* in a state */).clone());
i565.push(rt::k(K + 1512 /* shambles */).clone());
i565.push(rt::k(K + 1513 /* needs a tidy */).clone());
i565.push(rt::k(K + 1514 /* needs tidying */).clone());
i565.push(rt::k(K + 1515 /* needs cleaning */).clone());
i565.push(rt::k(K + 1516 /* untidy */).clone());
i565.push(rt::k(K + 1517 /* filthy */).clone());
i565.push(rt::k(K + 680 /* keeps coming */).clone());
i565.push(rt::k(K + 1518 /* keeps turning up */).clone());
i565.push(rt::k(K + 1519 /* keeps showing up */).clone());
i565.push(rt::k(K + 651 /* unannounced */).clone());
i565.push(rt::k(K + 602 /* every day */).clone());
i565.push(rt::k(K + 605 /* all the time */).clone());
i565.push(rt::k(K + 1520 /* wont leave */).clone());
i565.push(rt::k(K + 1521 /* won't leave */).clone());
i565.push(rt::k(K + 1522 /* keeps staying */).clone());
i565.push(rt::k(K + 1523 /* keeps stopping */).clone());
i565.push(rt::k(K + 1524 /* keeps asking */).clone());
i565.push(rt::k(K + 1525 /* keeps */).clone());
i565.push(rt::k(K + 1526 /* dont want */).clone());
i565.push(rt::k(K + 1527 /* don't want */).clone());
i565.push(rt::k(K + 1528 /* do not want */).clone());
i565.push(rt::k(K + 1529 /* doesnt want */).clone());
i565.push(rt::k(K + 1530 /* doesn't want */).clone());
i565.push(rt::k(K + 1531 /* does not want */).clone());
i565.push(rt::k(K + 1532 /* not happy about */).clone());
i565.push(rt::k(K + 1533 /* didnt want */).clone());
i565.push(rt::k(K + 1534 /* did not want */).clone());
i565.push(rt::k(K + 1535 /* homeless */).clone());
i565.push(rt::k(K + 1536 /* nowhere to go */).clone());
i565.push(rt::k(K + 1537 /* evicted */).clone());
i565.push(rt::k(K + 1538 /* living with */).clone());
i565.push(rt::k(K + 1539 /* staying with her */).clone());
i565.push(rt::k(K + 1540 /* staying with him */).clone());
i565.push(rt::k(K + 1541 /* staying with them */).clone());
i565.push(rt::k(K + 1542 /* staying at his */).clone());
i565.push(rt::k(K + 1543 /* staying at hers */).clone()); i565 }), V::Int(8), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_an_ask_for_the_words_to_say), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1544 /* how-often-to-visit */).clone(), rt::k(K + 1545).clone(), rt::k(K + 1546).clone(), rt::k(K + 1547).clone(), V::Int(1), rt::k(K + 1548).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1549 /* relative-in-hospital */).clone(), rt::k(K + 1550).clone(), rt::k(K + 1551).clone(), rt::k(K + 1552).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1553 /* relative-had-a-stroke */).clone(), V::tuple(vec![rt::k(K + 1554).clone(), rt::add(rt::k(K + 1555), &rt::g_checked(n::G__STROKE_EATING, "_STROKE_EATING")?)?]), rt::g(n::G__stroke_reply), rt::k(K + 1556).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1557 /* elderly-appetite */).clone(), rt::k(K + 1558).clone(), rt::g(n::G__elderly_appetite), rt::k(K + 1559).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1560 /* appetite-off-food */).clone(), rt::k(K + 1561).clone(), rt::k(K + 1562).clone(), rt::k(K + 1563).clone(), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_my_own_appetite), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1564 /* sibling-wont-help */).clone(), rt::k(K + 1565).clone(), rt::k(K + 1566).clone(), rt::k(K + 1567).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1568 /* care-for-elderly-parent */).clone(), rt::k(K + 1569).clone(), rt::k(K + 1570).clone(), rt::k(K + 1571).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_just_the_age_of_a_relation), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1572 /* moved-into-a-care-home */).clone(), rt::k(K + 1573).clone(), rt::k(K + 1574).clone(), rt::k(K + 1575).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1576 /* talk-about-someones-drinking */).clone(), rt::k(K + 1577).clone(), rt::k(K + 1578).clone(), rt::k(K + 1579).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_someone_else), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1580 /* what-do-i-say-to-someone-in-a-care-home */).clone(), rt::k(K + 1581).clone(), rt::k(K + 1582).clone(), rt::k(K + 1583).clone(), V::Int(1), rt::k(K + 1584).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1585 /* what-to-bring-when-visiting-a-care-home */).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), rt::k(K + 1588).clone(), V::Int(1), rt::k(K + 1589).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_home_or_a_visit_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1590 /* elderly-relative-still-driving */).clone(), rt::k(K + 1591).clone(), rt::k(K + 1592).clone(), rt::k(K + 1593).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1594 /* splitting-a-parents-things */).clone(), rt::k(K + 1595).clone(), rt::k(K + 1596).clone(), rt::k(K + 1597).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1598 /* friend-cant-afford-wedding */).clone(), rt::k(K + 1599).clone(), rt::k(K + 1600).clone(), rt::k(K + 1601).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_role_in_a_wedding), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1602 /* sibling-estranged */).clone(), rt::k(K + 1603).clone(), rt::k(K + 1604).clone(), rt::k(K + 1605).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1606 /* family-gone-quiet */).clone(), rt::k(K + 1607).clone(), rt::k(K + 1608).clone(), rt::k(K + 1609).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1610 /* child-wont-brush-teeth */).clone(), rt::k(K + 1611).clone(), rt::k(K + 1612).clone(), rt::k(K + 1613).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1614 /* braces-teeth */).clone(), rt::k(K + 1615).clone(), rt::k(K + 1616).clone(), rt::k(K + 1617).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1618 /* braces-ache */).clone(), rt::k(K + 1619).clone(), rt::k(K + 1620).clone(), rt::k(K + 1621).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1622 /* child-wont-wear-coat */).clone(), rt::k(K + 1623).clone(), rt::k(K + 1624).clone(), rt::k(K + 1625).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1626 /* child-lying */).clone(), rt::k(K + 1627).clone(), rt::k(K + 1628).clone(), rt::k(K + 1629).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1630 /* weaning-a-baby */).clone(), rt::k(K + 1631).clone(), rt::k(K + 1632).clone(), rt::k(K + 1633).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1634 /* baby-wont-take-bottle */).clone(), rt::k(K + 1635).clone(), rt::k(K + 1636).clone(), rt::k(K + 1637).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1638 /* baby-swimming */).clone(), rt::k(K + 1639).clone(), rt::k(K + 1640).clone(), rt::k(K + 1641).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_baby_in_the_water), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1642 /* child-drinks */).clone(), rt::k(K + 1643).clone(), rt::k(K + 1644).clone(), rt::k(K + 1645).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1646 /* uneven-home-load */).clone(), rt::k(K + 1647).clone(), rt::k(K + 1648).clone(), rt::k(K + 1649).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1650 /* child-says-hate-you */).clone(), rt::k(K + 1651).clone(), rt::k(K + 1652).clone(), rt::k(K + 1653).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1654 /* child-wont-talk */).clone(), rt::k(K + 1655).clone(), rt::g(n::G__wont_talk_reply), rt::k(K + 1656).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1657 /* explaining-death-to-a-child */).clone(), rt::k(K + 1658).clone(), rt::k(K + 1659).clone(), rt::k(K + 1660).clone(), V::Int(3), rt::k(K + 1661).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1662 /* funeral-music */).clone(), rt::k(K + 1663).clone(), rt::k(K + 1664).clone(), rt::k(K + 1665).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::k(K + 1666).clone(), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1667 /* funeral-reading-length */).clone(), rt::k(K + 1668).clone(), rt::k(K + 1669).clone(), rt::k(K + 1670).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_length_of_a_reading), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1671 /* funeral-readings */).clone(), rt::k(K + 1672).clone(), rt::k(K + 1673).clone(), rt::k(K + 1674).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1675 /* funeral-length */).clone(), rt::k(K + 1676).clone(), rt::k(K + 1677).clone(), rt::k(K + 1678).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1679 /* wake-length */).clone(), rt::k(K + 1680).clone(), rt::k(K + 1681).clone(), rt::k(K + 1682).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1683 /* cremation-takes */).clone(), rt::k(K + 1684).clone(), rt::k(K + 1685).clone(), rt::k(K + 1686).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1687 /* funeral-numbers */).clone(), rt::k(K + 1688).clone(), rt::k(K + 1689).clone(), rt::k(K + 1690).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1691 /* funeral-timing */).clone(), rt::k(K + 1692).clone(), rt::k(K + 1693).clone(), rt::k(K + 1694).clone(), V::Int(2), rt::k(K + 1695).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1696 /* funeral-flowers */).clone(), rt::k(K + 1697).clone(), rt::k(K + 1698).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1699 /* children-at-a-funeral */).clone(), rt::k(K + 1700).clone(), rt::k(K + 1701).clone(), rt::k(K + 1702).clone(), V::Int(2), rt::k(K + 1703).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1704 /* funeral-plan */).clone(), rt::k(K + 1705).clone(), rt::k(K + 1706).clone(), rt::k(K + 1707).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_waking_is_not_a_wake), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1708 /* telling-a-child-about-money */).clone(), V::tuple(vec![rt::g_checked(n::G_A_CHILD_TO_TELL, "A_CHILD_TO_TELL")?, rt::k(K + 1709).clone()]), rt::k(K + 1710).clone(), rt::k(K + 1711).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_child_is_being_told), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1712 /* child-autism-diagnosis */).clone(), rt::k(K + 1713).clone(), rt::k(K + 1714).clone(), rt::add(rt::k(K + 1715), &rt::g_checked(n::G__NOT_AUTISM, "_NOT_AUTISM")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1716 /* child-assessment-route */).clone(), rt::k(K + 1717).clone(), rt::k(K + 1718).clone(), rt::k(K + 1719).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::k(K + 1720).clone(), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1721 /* partner-moving-in */).clone(), rt::k(K + 1722).clone(), rt::k(K + 1723).clone(), rt::k(K + 1724).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1725 /* thinking-about-divorce */).clone(), rt::k(K + 1726).clone(), rt::k(K + 1727).clone(), rt::k(K + 1728).clone(), V::Int(0), rt::k(K + 1729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_giving_up_on_a_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1730 /* friend-is-depressed */).clone(), rt::k(K + 1731).clone(), rt::k(K + 1732).clone(), rt::k(K + 1733).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1734 /* teenager-low-mood */).clone(), rt::k(K + 1735).clone(), rt::k(K + 1736).clone(), rt::k(K + 1737).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1738 /* best-man-role */).clone(), rt::k(K + 1739).clone(), rt::k(K + 1740).clone(), rt::k(K + 1741).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1742 /* bridesmaid-role */).clone(), rt::k(K + 1743).clone(), rt::k(K + 1744).clone(), rt::k(K + 1745).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1746 /* godparent-role */).clone(), rt::k(K + 1747).clone(), rt::k(K + 1748).clone(), rt::k(K + 1749).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1750 /* sibling-damaged-my-things */).clone(), rt::k(K + 1751).clone(), rt::k(K + 1752).clone(), rt::k(K + 1753).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1754 /* another-baby-disagreement */).clone(), rt::k(K + 1755).clone(), rt::k(K + 1756).clone(), rt::k(K + 1757).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1758 /* flatmate-not-paying */).clone(), rt::k(K + 1759).clone(), rt::k(K + 1760).clone(), rt::k(K + 1761).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1762 /* flatmate-chores */).clone(), rt::k(K + 1763).clone(), rt::k(K + 1764).clone(), rt::k(K + 1765).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1766 /* parent-keeps-buying-things */).clone(), rt::k(K + 1767).clone(), rt::k(K + 1768).clone(), rt::k(K + 1769).clone(), V::Int(3), rt::k(K + 1770).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o566 = self::_not_asking_for_a_present_for_them(&[v_u.clone()])?; if !rt::truthy(&o566) { o566 } else { self::_not_a_visit_i_am_making(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1771 /* parent-needs-space */).clone(), V::tuple(vec![rt::k(K + 1772).clone(), rt::add(&rt::g_checked(n::G_A_VISIT_WEARS, "A_VISIT_WEARS")?, &rt::g_checked(n::G_A_VISIT_PLAIN, "A_VISIT_PLAIN")?)?]), rt::k(K + 1773).clone(), V::tuple({ let mut i567: Vec<V> = Vec::new();
i567.push(rt::k(K + 1774 /* grief */).clone());
i567.push(rt::k(K + 1775 /* died */).clone());
i567.push(rt::k(K + 1776 /* passed away */).clone());
i567.push(rt::k(K + 1777 /* funeral */).clone());
i567.push(rt::k(K + 1778 /* miss her */).clone());
i567.push(rt::k(K + 1779 /* miss him */).clone());
i567.push(rt::k(K + 1780 /* sister */).clone());
i567.push(rt::k(K + 1781 /* brother */).clone());
i567.push(rt::k(K + 1782 /* nana */).clone());
i567.push(rt::k(K + 1783 /* gran */).clone());
i567.push(rt::k(K + 698 /* guilty */).clone());
i567.push(rt::k(K + 699 /* guilt */).clone());
i567.push(rt::k(K + 700 /* feel bad */).clone());
i567.push(rt::k(K + 701 /* feel awful */).clone());
i567.push(rt::k(K + 702 /* feel terrible */).clone());
i567.push(rt::k(K + 703 /* not visiting */).clone());
i567.push(rt::k(K + 705 /* dont visit */).clone());
i567.push(rt::k(K + 706 /* don't visit */).clone());
i567.push(rt::k(K + 704 /* not visit */).clone());
i567.push(rt::k(K + 712 /* not seen */).clone());
i567.push(rt::g_checked(n::G_A_KITCHEN_ASK, "A_KITCHEN_ASK")?);
i567.push(rt::g_checked(n::G_AN_EMPTY_KITCHEN, "AN_EMPTY_KITCHEN")?);
i567.push(rt::k(K + 1784 /* hasnt called me */).clone());
i567.push(rt::k(K + 1785 /* hasn't called me */).clone());
i567.push(rt::k(K + 1786 /* havent called me */).clone());
i567.push(rt::k(K + 1787 /* haven't called me */).clone());
i567.push(rt::k(K + 1788 /* hasnt rung me */).clone());
i567.push(rt::k(K + 1789 /* hasn't rung me */).clone());
i567.push(rt::k(K + 1790 /* hasnt phoned me */).clone());
i567.push(rt::k(K + 1791 /* hasn't phoned me */).clone());
i567.push(rt::k(K + 1792 /* called me back */).clone());
i567.push(rt::k(K + 1793 /* ring me back */).clone());
i567.push(rt::k(K + 1794 /* rung me back */).clone());
i567.push(rt::k(K + 1795 /* not called me */).clone());
i567.push(rt::k(K + 1796 /* not rung me */).clone());
i567.push(rt::k(K + 1797 /* never calls me */).clone());
i567.push(rt::k(K + 1798 /* never rings me */).clone());
i567.push(rt::k(K + 1799 /* never phones me */).clone());
i567.push(rt::k(K + 1800 /* doesnt call me */).clone());
i567.push(rt::k(K + 1801 /* doesn't call me */).clone());
i567.push(rt::k(K + 1802 /* doesnt ring me */).clone());
i567.push(rt::k(K + 1803 /* doesn't ring me */).clone());
i567.push(rt::k(K + 1804 /* doesnt phone me */).clone());
i567.push(rt::k(K + 1805 /* doesn't phone me */).clone());
i567.push(rt::k(K + 1806 /* stopped calling me */).clone());
i567.push(rt::k(K + 1807 /* stopped ringing me */).clone());
i567.push(rt::k(K + 1808 /* wont call me */).clone());
i567.push(rt::k(K + 1809 /* won't call me */).clone());
i567.push(rt::k(K + 1810 /* not heard from */).clone());
i567.push(rt::k(K + 1811 /* hasnt been in touch */).clone());
i567.push(rt::k(K + 1812 /* hasn't been in touch */).clone());
i567.push(rt::k(K + 1813 /* havent heard from */).clone());
i567.push(rt::k(K + 1814 /* haven't heard from */).clone());
i567.push(rt::k(K + 1815 /* pension */).clone());
i567.push(rt::k(K + 1816 /* pensions */).clone());
i567.push(rt::k(K + 1817 /* pension pot */).clone());
i567.push(rt::k(K + 1818 /* state pension */).clone());
i567.push(rt::k(K + 1819 /* pension credit */).clone());
i567.push(rt::k(K + 1820 /* annuity */).clone());
i567.push(rt::k(K + 1821 /* benefits */).clone());
i567.push(rt::k(K + 1822 /* benefit */).clone());
i567.push(rt::k(K + 1823 /* universal credit */).clone());
i567.push(rt::k(K + 1824 /* attendance allowance */).clone());
i567.push(rt::k(K + 627 /* care home */).clone());
i567.push(rt::k(K + 1825 /* care fees */).clone());
i567.push(rt::k(K + 1826 /* will */).clone());
i567.push(rt::k(K + 1827 /* inheritance */).clone());
i567.push(rt::k(K + 1828 /* probate */).clone());
i567.push(rt::k(K + 631 /* in a home */).clone());
i567.push(rt::k(K + 632 /* in the home */).clone());
i567.push(rt::k(K + 633 /* into a home */).clone());
i567.push(rt::k(K + 634 /* into the home */).clone());
i567.push(rt::k(K + 636 /* at the home */).clone());
i567.push(rt::k(K + 629 /* nursing home */).clone());
i567.push(rt::k(K + 630 /* residential home */).clone());
i567.push(rt::k(K + 639 /* home too */).clone());
i567.push(rt::k(K + 1829 /* keeps ringing */).clone());
i567.push(rt::k(K + 1830 /* keeps calling */).clone());
i567.push(rt::k(K + 1831 /* keeps phoning */).clone());
i567.push(rt::k(K + 1832 /* rings me every day */).clone());
i567.push(rt::k(K + 1833 /* calls me every day */).clone());
i567.push(rt::k(K + 1834 /* phones me every day */).clone());
i567.push(rt::k(K + 1835 /* ringing me every day */).clone());
i567.push(rt::k(K + 1836 /* rings me all the time */).clone());
i567.push(rt::k(K + 1837 /* calls me all the time */).clone());
i567.push(rt::k(K + 1838 /* rings me constantly */).clone());
i567.push(rt::k(K + 1839 /* at work */).clone());
i567.push(rt::k(K + 1840 /* visiting for */).clone());
i567.push(rt::k(K + 1841 /* come to stay */).clone());
i567.push(rt::k(K + 1842 /* coming to stay */).clone());
i567.push(rt::k(K + 1843 /* coming to visit */).clone());
i567.push(rt::k(K + 1844 /* staying with us */).clone());
i567.push(rt::k(K + 1845 /* staying for a week */).clone());
i567.push(rt::k(K + 1846 /* keep everyone sane */).clone());
i567.push(rt::k(K + 1792 /* called me back */).clone());
i567.push(rt::k(K + 1847 /* hasnt called */).clone());
i567.push(rt::k(K + 1848 /* hasn't called */).clone());
i567.push(rt::k(K + 1849 /* not answering */).clone());
i567.push(rt::k(K + 1850 /* isnt answering */).clone());
i567.push(rt::k(K + 1851 /* isn't answering */).clone());
i567.push(rt::k(K + 1852 /* picking up */).clone());
i567.push(rt::k(K + 1853 /* heard from */).clone());
i567.push(rt::k(K + 1854 /* cant reach */).clone());
i567.push(rt::k(K + 1855 /* can't reach */).clone());
i567.push(rt::k(K + 1856 /* no answer */).clone());
i567.push(rt::k(K + 1857 /* unreachable */).clone());
i567.push(rt::k(K + 1858 /* voicemail */).clone());
i567.push(rt::k(K + 1859 /* rang him */).clone());
i567.push(rt::k(K + 1860 /* rang her */).clone());
i567.push(rt::k(K + 1861 /* repeats himself */).clone());
i567.push(rt::k(K + 1862 /* repeats herself */).clone());
i567.push(rt::k(K + 1863 /* repeats themselves */).clone());
i567.push(rt::k(K + 1864 /* repeating himself */).clone());
i567.push(rt::k(K + 1865 /* repeating herself */).clone());
i567.push(rt::k(K + 1866 /* keeps repeating */).clone());
i567.push(rt::k(K + 1867 /* forgetful */).clone());
i567.push(rt::k(K + 1868 /* forgetting */).clone());
i567.push(rt::k(K + 1869 /* forgets */).clone());
i567.push(rt::k(K + 1870 /* forget things */).clone());
i567.push(rt::k(K + 1871 /* memory */).clone());
i567.push(rt::k(K + 1872 /* confused */).clone());
i567.push(rt::k(K + 1873 /* confusion */).clone());
i567.push(rt::k(K + 1874 /* same question */).clone()); i567 }), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o568 = self::_not_a_visit_i_am_making(&[v_u.clone()])?; if !rt::truthy(&o568) { o568 } else { self::_not_a_meal_the_visit_is_for(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1875 /* parent-not-answering */).clone(), rt::k(K + 1876).clone(), rt::k(K + 1877).clone(), rt::k(K + 1878).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1879 /* child-wets-bed */).clone(), rt::k(K + 1880).clone(), rt::k(K + 1881).clone(), rt::add(rt::k(K + 1882), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1883 /* nail-biting-edges */).clone(), rt::k(K + 1884).clone(), rt::k(K + 1885).clone(), rt::k(K + 1886).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1887 /* school-refusal */).clone(), rt::k(K + 1888).clone(), rt::k(K + 1889).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1890 /* sick-on-school-mornings */).clone(), rt::k(K + 1891).clone(), rt::k(K + 1892).clone(), rt::k(K + 1893).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_childs_morning), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1894 /* school-avoidance */).clone(), rt::k(K + 1895).clone(), rt::k(K + 1896).clone(), rt::k(K + 1897).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1898 /* school-absence-fine */).clone(), rt::k(K + 1899).clone(), rt::k(K + 1900).clone(), rt::k(K + 1901).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1902 /* school-morning-waking */).clone(), rt::k(K + 1903).clone(), rt::k(K + 1904).clone(), rt::k(K + 1905).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1906 /* party-cake-allergy */).clone(), rt::k(K + 1907).clone(), rt::k(K + 1908).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1909 /* parent-calls-every-day */).clone(), rt::k(K + 1910).clone(), rt::k(K + 1911).clone(), rt::k(K + 1912).clone(), V::Int(4), rt::k(K + 1913).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1914 /* parent-wants-grandchildren */).clone(), rt::k(K + 1915).clone(), rt::k(K + 1916).clone(), rt::k(K + 1917).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1918 /* parent-comments-weight */).clone(), rt::k(K + 1919).clone(), rt::k(K + 1920).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1921 /* sibling-always-late */).clone(), rt::k(K + 1922).clone(), rt::k(K + 1923).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1924 /* parent-living-alone */).clone(), rt::k(K + 1925).clone(), rt::k(K + 1926).clone(), rt::k(K + 1927).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1928 /* dementia-wandering */).clone(), rt::k(K + 1929).clone(), rt::k(K + 1930).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1931 /* kids-two-languages */).clone(), rt::k(K + 1932).clone(), rt::k(K + 1933).clone(), rt::k(K + 1934).clone(), V::Int(0), rt::k(K + 1935).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1936 /* single-parent-coping */).clone(), rt::k(K + 1937).clone(), rt::k(K + 1938).clone(), rt::k(K + 1939).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1940 /* kids-day-out-budget */).clone(), rt::k(K + 1941).clone(), rt::k(K + 1942).clone(), rt::k(K + 1943).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1944 /* skip-family-christmas */).clone(), rt::k(K + 1945).clone(), rt::k(K + 1946).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1947 /* only-eats-one-food */).clone(), rt::k(K + 1948).clone(), rt::k(K + 1949).clone(), rt::k(K + 1950).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1951 /* teen-shut-out */).clone(), rt::k(K + 1952).clone(), rt::k(K + 1953).clone(), rt::k(K + 1954).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1955 /* child-rubbish-at-school */).clone(), rt::k(K + 1956).clone(), rt::k(K + 1957).clone(), rt::k(K + 1958).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1959 /* self-rubbish-at-school */).clone(), rt::k(K + 1960).clone(), rt::k(K + 1961).clone(), rt::k(K + 1962).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1963 /* sibling-favourite */).clone(), rt::k(K + 1964).clone(), rt::k(K + 1965).clone(), rt::k(K + 1966).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1967 /* sibling-jealous */).clone(), rt::k(K + 1968).clone(), rt::k(K + 1969).clone(), rt::k(K + 1970).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1971 /* in-law-dislike */).clone(), rt::k(K + 1972).clone(), rt::k(K + 1973).clone(), rt::k(K + 1974).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1975 /* ending-a-friendship */).clone(), rt::k(K + 1976).clone(), rt::k(K + 1977).clone(), rt::k(K + 1978).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1979 /* couple-time */).clone(), rt::k(K + 1980).clone(), rt::k(K + 1981).clone(), rt::k(K + 1982).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1983 /* dating-again */).clone(), rt::k(K + 1984).clone(), rt::k(K + 1985).clone(), rt::k(K + 1986).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1987 /* late-talker */).clone(), rt::k(K + 1988).clone(), rt::g(n::G__late_talker_reply), rt::k(K + 1989).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o569 = self::_a_childs_missing_speech_is_the_question(&[v_reading.clone()])?; if !rt::truthy(&o569) { o569 } else { V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)) } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1990 /* sibling-keeps-borrowing */).clone(), rt::k(K + 1991).clone(), rt::k(K + 1992).clone(), rt::k(K + 1993).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_debt_or_a_trip), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1994 /* keeps-borrowing-my-car */).clone(), rt::k(K + 1995).clone(), rt::k(K + 1996).clone(), rt::k(K + 1997).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 1998 /* in-laws-turn-up */).clone(), rt::k(K + 1999).clone(), rt::k(K + 2000).clone(), rt::k(K + 2001).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2002 /* friend-never-asks */).clone(), rt::k(K + 2003).clone(), rt::k(K + 2004).clone(), rt::k(K + 2005).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2006 /* ex-cancels-on-the-kids */).clone(), rt::k(K + 2007).clone(), rt::k(K + 2008).clone(), rt::k(K + 2009).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2010 /* arguing-about-parenting */).clone(), rt::k(K + 2011).clone(), rt::k(K + 2012).clone(), rt::k(K + 2013).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2014 /* grandparent-treats */).clone(), rt::k(K + 2015).clone(), rt::k(K + 2016).clone(), rt::k(K + 2017).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2018 /* friend-jealous-of-my-news */).clone(), rt::k(K + 2019).clone(), rt::k(K + 2020).clone(), rt::k(K + 2021).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i553.push(crate::knowledge::lookup::entry(&[rt::k(K + 2022 /* parent-moves-in */).clone(), rt::k(K + 2023).clone(), rt::k(K + 2024).clone(), rt::k(K + 2025).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i553 }));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2026 /* an-aid-they-will-not-use */).clone(), rt::k(K + 2027).clone(), rt::k(K + 2028).clone(), rt::k(K + 2029).clone(), V::Int(2), rt::k(K + 2030).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2031 /* choosing-a-walking-stick */).clone(), rt::k(K + 2032).clone(), rt::k(K + 2033).clone(), rt::k(K + 2034).clone(), V::Int(2), rt::k(K + 2035).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_NAPPY_SEQUENCE, rt::k(K + 2036).clone());
    rt::gset(n::G_NAPPY_HOW_TO, rt::add(&rt::g_checked(n::G_NAPPY_SEQUENCE, "NAPPY_SEQUENCE")?, rt::k(K + 2037))?);
    rt::gset(n::G_NAPPY_HOW_OFTEN, rt::add(&rt::add(rt::k(K + 2038), &rt::g_checked(n::G_NAPPY_SEQUENCE, "NAPPY_SEQUENCE")?)?, rt::k(K + 2039 /*  Red patches get a barrier cream rather than talc. */))?);
    rt::gset(n::G__change_a_nappy_reply, rt::def(&SIG__change_a_nappy_reply, vec![], self::_change_a_nappy_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2040 /* change-a-nappy */).clone(), rt::k(K + 2041).clone(), rt::g(n::G__change_a_nappy_reply), rt::k(K + 2042).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2043 /* nappy-rash */).clone(), rt::k(K + 2044).clone(), rt::k(K + 2045).clone(), rt::k(K + 2046).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2047 /* wash-nappies */).clone(), rt::k(K + 2048).clone(), rt::k(K + 2049).clone(), rt::k(K + 2050).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2051 /* nappy-smell */).clone(), rt::k(K + 2052).clone(), rt::k(K + 2053).clone(), rt::k(K + 2054).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_leak_is_not_a_strip), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2055 /* baby-hard-poo */).clone(), rt::k(K + 2056).clone(), rt::k(K + 2057).clone(), rt::add(rt::k(K + 2058), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2059 /* baby-poo-normal */).clone(), rt::k(K + 2060).clone(), rt::k(K + 2061).clone(), rt::k(K + 2062).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2063 /* low-milk-supply */).clone(), rt::k(K + 2064).clone(), rt::k(K + 2065).clone(), rt::k(K + 2066).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2067 /* shy-child */).clone(), rt::k(K + 2068).clone(), rt::k(K + 2069).clone(), rt::k(K + 2070).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2071 /* tummy-time */).clone(), rt::k(K + 2072).clone(), rt::k(K + 2073).clone(), rt::k(K + 2074).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2075 /* flat-head */).clone(), rt::k(K + 2076).clone(), rt::k(K + 2077).clone(), rt::add(rt::k(K + 2078), &rt::g_checked(n::G_UNWELL_CHILD, "UNWELL_CHILD")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2079 /* help-for-child-behaviour */).clone(), rt::k(K + 2080).clone(), rt::k(K + 2081).clone(), rt::k(K + 2082).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2083 /* telling-a-child-off */).clone(), rt::k(K + 2084).clone(), rt::k(K + 2085).clone(), rt::k(K + 2086).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2087 /* child-stammer */).clone(), rt::k(K + 2088).clone(), rt::k(K + 2089).clone(), rt::k(K + 2090).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2091 /* choosing-a-school */).clone(), rt::k(K + 2092).clone(), rt::k(K + 2093).clone(), rt::k(K + 2094).clone(), V::Int(0), rt::k(K + 2095).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ROWS_IN_FAMILY_MORE, rt::import_from(crate::knowledge::family_more::ID, "ENTRIES")?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[rt::g_checked(n::G__ROWS_IN_FAMILY_MORE, "_ROWS_IN_FAMILY_MORE")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2096 /* childminder */).clone(), rt::k(K + 2097).clone(), rt::k(K + 2098).clone(), rt::k(K + 2099).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
