//! Generated from `bot/compose/fallback_chain.py` by tools/py2rs.py.
//!
//! Rows of fallback, kept in their own file so fallback.py stays under the publisher's 1 MiB limit.
//!
//! Nothing here is new: every name below was written in fallback.py and moved out unchanged, verbatim
//! and in the same order, when that file went over the limit. It is imported from the last line
//! of fallback.py, so the two still read as one module.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 25;
const K: u32 = 2187;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 3075;
    pub const G_re: u32 = 3076;
    pub const G_string: u32 = 3077;
    pub const G_ack: u32 = 3078;
    pub const G_facts: u32 = 3079;
    pub const G_history: u32 = 3080;
    pub const G_last_bot: u32 = 3081;
    pub const G_last_user: u32 = 3082;
    pub const G_obstacle: u32 = 3083;
    pub const G_reject: u32 = 3084;
    pub const G_repeat: u32 = 3085;
    pub const G_swap: u32 = 3086;
    pub const G_stuck_line: u32 = 3087;
    pub const G_understand: u32 = 3088;
    pub const G_understanding_kinds: u32 = 3089;
    pub const G_GOING_BOTH_WAYS: u32 = 3090;
    pub const G_ANSWERING_A_QUOTED_ASK: u32 = 3091;
    pub const G_greeting_only: u32 = 3092;
    pub const G_the_manners_question: u32 = 3093;
    pub const G_two_ends_of_one_scale: u32 = 3094;
    pub const G_verdicts_a_thing: u32 = 3095;
    pub const G_IDIOM_PHRASES: u32 = 3096;
    pub const G_THE_PEOPLE: u32 = 3097;
    pub const G_is_a_machine_word: u32 = 3098;
    pub const G_A_STEP_ASK: u32 = 3099;
    pub const G_DOUBT: u32 = 3100;
    pub const G_DOUBTED: u32 = 3101;
    pub const G_LINGERED_LINE: u32 = 3102;
    pub const G_NEARLY: u32 = 3103;
    pub const G_says_it_has_lingered: u32 = 3104;
    pub const G_step_when_low: u32 = 3105;
    pub const G_turned: u32 = 3106;
    pub const G_turns_round: u32 = 3107;
    pub const G_NO_LAUGH_OR_SCARES: u32 = 3108;
    pub const G_NOTHING_THAT_LIMITS: u32 = 3109;
    pub const G_a_limit_on_the_answer: u32 = 3110;
    pub const G_badnews: u32 = 3111;
    pub const G_circumstance: u32 = 3112;
    pub const G_draft: u32 = 3113;
    pub const G_finding_out: u32 = 3114;
    pub const G_goodnews: u32 = 3115;
    pub const G_handoff: u32 = 3116;
    pub const G_harm: u32 = 3117;
    pub const G_leaving: u32 = 3118;
    pub const G_loss: u32 = 3119;
    pub const G_morning_after: u32 = 3120;
    pub const G_no_eyes: u32 = 3121;
    pub const G_onething: u32 = 3122;
    pub const G_pick: u32 = 3123;
    pub const G_prices: u32 = 3124;
    pub const G_quantity: u32 = 3125;
    pub const G_answer_reaction: u32 = 3126;
    pub const G_remark: u32 = 3127;
    pub const G_safetyask: u32 = 3128;
    pub const G_trouble: u32 = 3129;
    pub const G_unseen: u32 = 3130;
    pub const G_why: u32 = 3131;
    pub const G_worn: u32 = 3132;
    pub const G_a_postcode_lookup: u32 = 3133;
    pub const G_reads_as_a_story: u32 = 3134;
    pub const G_reads_as_a_closed_door: u32 = 3135;
    pub const G_reads_as_an_award_lost: u32 = 3136;
    pub const G_reads_as_bad_news: u32 = 3137;
    pub const G_reads_as_heavy_news: u32 = 3138;
    pub const G_reads_as_news_with_a_name: u32 = 3139;
    pub const G_reads_as_pregnancy_bleeding: u32 = 3140;
    pub const G_reads_as_the_leaving: u32 = 3141;
    pub const G_reads_as_a_leaving_already_gone: u32 = 3142;
    pub const G_reads_as_a_pet_condition: u32 = 3143;
    pub const G_reads_as_the_speakers_own_plan: u32 = 3144;
    pub const G_reads_as_sudden_loss: u32 = 3145;
    pub const G_reads_as_a_carer_body: u32 = 3146;
    pub const G_reads_for_a_carer: u32 = 3147;
    pub const G_reads_for_a_pet: u32 = 3148;
    pub const G_reads_as_a_pet_low: u32 = 3149;
    pub const G_reads_like_a_symptom: u32 = 3150;
    pub const G_reads_as_an_occasion: u32 = 3151;
    pub const G_reads_as_a_win_nobody_noticed: u32 = 3152;
    pub const G_reads_as_a_win_a_cost_came_with: u32 = 3153;
    pub const G_reads_as_a_clear_result: u32 = 3154;
    pub const G_reads_as_good_news: u32 = 3155;
    pub const G_reads_as_news_to_come: u32 = 3156;
    pub const G_reads_as_recovery: u32 = 3157;
    pub const G_reads_as_settled: u32 = 3158;
    pub const G_worry_on_the_table: u32 = 3159;
    pub const G_A_CARE_HOME: u32 = 3160;
    pub const G_A_CARE_HOME_BRING: u32 = 3161;
    pub const G_A_CARE_HOME_GUILT: u32 = 3162;
    pub const G_A_CARE_HOME_MOVED: u32 = 3163;
    pub const G_A_CARE_HOME_VISITING: u32 = 3164;
    pub const G_A_DISMISSAL: u32 = 3165;
    pub const G_A_FREE_TIME_ASK: u32 = 3166;
    pub const G_A_LOVE_FOR_PEOPLE: u32 = 3167;
    pub const G_A_LOVE_FOR_SOMEONE: u32 = 3168;
    pub const G_A_SORRY_ON_ITS_OWN: u32 = 3169;
    pub const G_ABOUT: u32 = 3170;
    pub const G_ABOUT_ITSELF_KINDS: u32 = 3171;
    pub const G_ABOUT_SELF: u32 = 3172;
    pub const G_ABOUT_TALLY: u32 = 3173;
    pub const G_ABOUT_THEM_BEFORE_COPULA: u32 = 3174;
    pub const G_ABOUT_WORDS: u32 = 3175;
    pub const G_ACK: u32 = 3176;
    pub const G_ACKS: u32 = 3177;
    pub const G_AGREEMENTS: u32 = 3178;
    pub const G_ACK_AFTER_TROUBLE: u32 = 3179;
    pub const G_ACK_WARM: u32 = 3180;
    pub const G_ACTS_FOR_ME: u32 = 3181;
    pub const G_ADVICE_AGAIN: u32 = 3182;
    pub const G_ADVICE_COOL: u32 = 3183;
    pub const G_ADVICE_COOL_WORDS: u32 = 3184;
    pub const G_ADVICE_LENGTH: u32 = 3185;
    pub const G_ADVICE_LENGTH_BARE: u32 = 3186;
    pub const G_ADVICE_TIME: u32 = 3187;
    pub const G_ADVICE_TURNS: u32 = 3188;
    pub const G_ADVICE_WORDS: u32 = 3189;
    pub const G_ADVICE_WORSE: u32 = 3190;
    pub const G_AFRAID_AFTER: u32 = 3191;
    pub const G_AFTER_RESOLVED: u32 = 3192;
    pub const G_AGREEMENT: u32 = 3193;
    pub const G_AIM_FAILING: u32 = 3194;
    pub const G_AIM_HEADS: u32 = 3195;
    pub const G_AIM_NEGATORS: u32 = 3196;
    pub const G_ALIVE: u32 = 3197;
    pub const G_ANIMALS: u32 = 3198;
    pub const G_APOLOGY_ANSWER: u32 = 3199;
    pub const G_ASKED_IF_I_SAW_LINES: u32 = 3200;
    pub const G_ASKING_WORDS: u32 = 3201;
    pub const G_ASK_ONLY: u32 = 3202;
    pub const G_ASK_OUT_ANSWER: u32 = 3203;
    pub const G_AT_IT_EXTRA: u32 = 3204;
    pub const G_AT_IT_NOT: u32 = 3205;
    pub const G_AXIS_MIN: u32 = 3206;
    pub const G_A_BIRTHDAY_STILL_TO_COME: u32 = 3207;
    pub const G_A_CHILD_LEAVING: u32 = 3208;
    pub const G_A_CHILD_LEFT: u32 = 3209;
    pub const G_A_COST_SOMEBODY_ASKS: u32 = 3210;
    pub const G_A_DAY_AHEAD: u32 = 3211;
    pub const G_A_DAY_AHEAD_TENSE: u32 = 3212;
    pub const G_A_DREAD: u32 = 3213;
    pub const G_A_GOOD_TIME: u32 = 3214;
    pub const G_A_GOOD_TIME_IN_A_CARE_THREAD: u32 = 3215;
    pub const G_A_HOW_THE_TIME_WENT: u32 = 3216;
    pub const G_A_JOB_ON: u32 = 3217;
    pub const G_A_JOB_SOON: u32 = 3218;
    pub const G_A_LAUGH: u32 = 3219;
    pub const G_A_MOOD_WITH_A_CATCH: u32 = 3220;
    pub const G_A_NEWS_OF_SOMETHING_ELSE: u32 = 3221;
    pub const G_A_NEWS_OF_WEATHER: u32 = 3222;
    pub const G_A_PAUSE_WORD: u32 = 3223;
    pub const G_A_PERSON: u32 = 3224;
    pub const G_A_PLACE_I_DONT_KNOW: u32 = 3225;
    pub const G_A_REST_OF_A_GOOD_DAY: u32 = 3226;
    pub const G_A_REST_OF_A_HARD_DAY: u32 = 3227;
    pub const G_A_SMALL_DAY: u32 = 3228;
    pub const G_A_SUGGESTED: u32 = 3229;
    pub const G_A_SUGGESTED_BY_SOMEONE: u32 = 3230;
    pub const G_A_THING_AHEAD: u32 = 3231;
    pub const G_A_THING_BOUGHT: u32 = 3232;
    pub const G_A_THING_DONE: u32 = 3233;
    pub const G_A_THING_GONE: u32 = 3234;
    pub const G_A_THING_LOOKS_SAD: u32 = 3235;
    pub const G_A_THING_ON: u32 = 3236;
    pub const G_A_THING_SEEN_TO: u32 = 3237;
    pub const G_A_THING_THEY_REGRET: u32 = 3238;
    pub const G_A_BETRAYAL: u32 = 3239;
    pub const G_A_WANT_IT_OVER: u32 = 3240;
    pub const G_BABY_FOOD_NAMES: u32 = 3241;
    pub const G_BABY_WHO: u32 = 3242;
    pub const G_BAD_STRETCH: u32 = 3243;
    pub const G_BAD_STRETCH_REPLIES: u32 = 3244;
    pub const G_BARE_FOLLOW_UP_CARE_REPLIES: u32 = 3245;
    pub const G_BARE_FOLLOW_UP_REPLIES: u32 = 3246;
    pub const G_BARE_PICK_AFTER_NEWS: u32 = 3247;
    pub const G_BARE_PICK_BRING: u32 = 3248;
    pub const G_BARE_PICK_DO: u32 = 3249;
    pub const G_BARE_PICK_GET: u32 = 3250;
    pub const G_BARE_PICK_KIND: u32 = 3251;
    pub const G_BARE_PICK_TAKE: u32 = 3252;
    pub const G_BARE_PICK_WEAR: u32 = 3253;
    pub const G_BARE_PICK_WEAR_COLD: u32 = 3254;
    pub const G_BARE_PICK_WEAR_HOT: u32 = 3255;
    pub const G_BARE_PICK_WEAR_WET: u32 = 3256;
    pub const G_BARE_PICK_WHICH: u32 = 3257;
    pub const G_BEHIND_ON_MONEY: u32 = 3258;
    pub const G_BLACKED_OUT_SIGHT: u32 = 3259;
    pub const G_BODY_ALSO: u32 = 3260;
    pub const G_BODY_BUNGED: u32 = 3261;
    pub const G_BODY_COLD: u32 = 3262;
    pub const G_BODY_HOT: u32 = 3263;
    pub const G_BODY_HUNGRY: u32 = 3264;
    pub const G_BODY_LEAD: u32 = 3265;
    pub const G_BODY_LIGHT_HEAD: u32 = 3266;
    pub const G_BODY_PARTS: u32 = 3267;
    pub const G_BODY_PART_QUALIFIER: u32 = 3268;
    pub const G_BODY_PART_TAIL: u32 = 3269;
    pub const G_BODY_POOLS: u32 = 3270;
    pub const G_BODY_QUEASY: u32 = 3271;
    pub const G_BODY_SAYS_WHY: u32 = 3272;
    pub const G_BODY_SITUATION: u32 = 3273;
    pub const G_BODY_STATES: u32 = 3274;
    pub const G_BODY_SUBJECT: u32 = 3275;
    pub const G_BODY_TAIL: u32 = 3276;
    pub const G_BODY_THIRSTY: u32 = 3277;
    pub const G_BODY_WORD_FOR_A_THING: u32 = 3278;
    pub const G_BOUGHT_VERB: u32 = 3279;
    pub const G_BOUND_FOR: u32 = 3280;
    pub const G_BURN_AFTER: u32 = 3281;
    pub const G_BURN_BLISTER: u32 = 3282;
    pub const G_BUYING_WORDS: u32 = 3283;
    pub const G_CALL_ANSWER: u32 = 3284;
    pub const G_CALL_WORDS: u32 = 3285;
    pub const G_CAME_BACK: u32 = 3286;
    pub const G_CARD_LINES: u32 = 3287;
    pub const G_CARD_VALIDITY: u32 = 3288;
    pub const G_CARE_AFTER: u32 = 3289;
    pub const G_CARE_AFTER_ANIMAL: u32 = 3290;
    pub const G_CARE_AFTER_ANIMAL_STILL: u32 = 3291;
    pub const G_CARE_AFTER_STILL: u32 = 3292;
    pub const G_CARE_BETTER: u32 = 3293;
    pub const G_CARE_HERE: u32 = 3294;
    pub const G_CARE_HURTS: u32 = 3295;
    pub const G_CARE_INJURY: u32 = 3296;
    pub const G_CARE_MODULES: u32 = 3297;
    pub const G_CARE_NOT_RESOLVED: u32 = 3298;
    pub const G_CARE_PHRASES: u32 = 3299;
    pub const G_CARE_POINTER: u32 = 3300;
    pub const G_CARE_PRONOUNS: u32 = 3301;
    pub const G_CARE_RESOLVED: u32 = 3302;
    pub const G_CARE_SEEN: u32 = 3303;
    pub const G_CARE_SEEN_ANIMAL: u32 = 3304;
    pub const G_CARE_THREAD: u32 = 3305;
    pub const G_CARE_VISIT: u32 = 3306;
    pub const G_CARE_VISIT_WARD: u32 = 3307;
    pub const G_CARE_WORDS: u32 = 3308;
    pub const G_CARING: u32 = 3309;
    pub const G_CARING_FOR_A_BODY: u32 = 3310;
    pub const G_CHECK_PHRASES: u32 = 3311;
    pub const G_CHILD_AT_HOME: u32 = 3312;
    pub const G_CHILD_FAINT: u32 = 3313;
    pub const G_CHILD_FAINT_ANSWER: u32 = 3314;
    pub const G_CHOICE_BETWEEN_PEOPLE: u32 = 3315;
    pub const G_CHOICE_HEALTH: u32 = 3316;
    pub const G_CHOICE_LIGHT: u32 = 3317;
    pub const G_CHOICE_LIGHT_PICK: u32 = 3318;
    pub const G_CHOICE_PEOPLE: u32 = 3319;
    pub const G_CHOICE_PHARMACIST: u32 = 3320;
    pub const G_CHOICE_STAKES: u32 = 3321;
    pub const G_CHOICE_THERAPY: u32 = 3322;
    pub const G_CHOICE_WEIGH: u32 = 3323;
    pub const G_CLOSED_DOOR: u32 = 3324;
    pub const G_COMFORT_SAID: u32 = 3325;
    pub const G_COMPLAINT_WORDS: u32 = 3326;
    pub const G_COMPLAIN_WHO: u32 = 3327;
    pub const G_CONGRATS: u32 = 3328;
    pub const G_CONTACT_ANSWER: u32 = 3329;
    pub const G_COPULA: u32 = 3330;
    pub const G_CRISIS_AFTER: u32 = 3331;
    pub const G_CRISIS_AFTER_THEM: u32 = 3332;
    pub const G_CRISIS_BETTER: u32 = 3333;
    pub const G_CRISIS_BETTER_THEM: u32 = 3334;
    pub const G_CRISIS_WORDS: u32 = 3335;
    pub const G_CROWD: u32 = 3336;
    pub const G_CUT_FOR: u32 = 3337;
    pub const G_DARK_THING: u32 = 3338;
    pub const G_DATES_KEEP_SLIPPING: u32 = 3339;
    pub const G_DECLINED_PLAN: u32 = 3340;
    pub const G_DECLINED_PLAN_GENTLE: u32 = 3341;
    pub const G_DENTIST_WHO: u32 = 3342;
    pub const G_DETAILS_IN_A_WARM_LINE: u32 = 3343;
    pub const G_DEVICE_WHO: u32 = 3344;
    pub const G_DISH_DETERMINER: u32 = 3345;
    pub const G_DISH_PARTICIPLE: u32 = 3346;
    pub const G_DITHER_DECIDE: u32 = 3347;
    pub const G_DITHER_ABOUT_A_PERSON: u32 = 3348;
    pub const G_STUCK_AFTER_TROUBLE: u32 = 3349;
    pub const G_RUN_OUT_LINES: u32 = 3350;
    pub const G_DITHER_OPEN_LINES: u32 = 3351;
    pub const G_DITHER_TWO_WAY_LINES: u32 = 3352;
    pub const G_DONE_NOT_A_PERSON: u32 = 3353;
    pub const G_DONE_NOT_THIS: u32 = 3354;
    pub const G_DONE_ONLY_A_THING: u32 = 3355;
    pub const G_DONE_VERB: u32 = 3356;
    pub const G_DOUBLE_BOOKED: u32 = 3357;
    pub const G_EASING_FILLER: u32 = 3358;
    pub const G_EATEN_KIND: u32 = 3359;
    pub const G_EATING: u32 = 3360;
    pub const G_EMERGENCY_AFTER: u32 = 3361;
    pub const G_EMERGENCY_ANSWER: u32 = 3362;
    pub const G_EMERGENCY_BETTER: u32 = 3363;
    pub const G_EMERGENCY_BETTER_THEM: u32 = 3364;
    pub const G_EMERGENCY_NOT_WORKED: u32 = 3365;
    pub const G_EMERGENCY_WORDS: u32 = 3366;
    pub const G_EMPTY: u32 = 3367;
    pub const G_ENDINGS: u32 = 3368;
    pub const G_EXPERT_WORDS: u32 = 3369;
    pub const G_FAINT_COMING_ANSWER: u32 = 3370;
    pub const G_FALLBACK_MODULE: u32 = 3371;
    pub const G_FAVOURITE_GENERAL: u32 = 3372;
    pub const G_FAVOURITE_WORDS: u32 = 3373;
    pub const G_FILLERS: u32 = 3374;
    pub const G_FILLING_FOODS: u32 = 3375;
    pub const G_FILLING_WORDS: u32 = 3376;
    pub const G_FIRST_PERSON: u32 = 3377;
    pub const G_FLAT: u32 = 3378;
    pub const G_FLAT_CORE: u32 = 3379;
    pub const G_FLAT_LEAD: u32 = 3380;
    pub const G_FLOPPY_WAKE: u32 = 3381;
    pub const G_FORECAST: u32 = 3382;
    pub const G_FORECAST_AFTER_SAFETY: u32 = 3383;
    pub const G_FORECAST_A_FALL: u32 = 3384;
    pub const G_FORECAST_BODY_WORDS: u32 = 3385;
    pub const G_FORECAST_HE_SHE: u32 = 3386;
    pub const G_FORECAST_ILL: u32 = 3387;
    pub const G_FORECAST_OFF_THEIR_FOOD: u32 = 3388;
    pub const G_FORECAST_PERMISSION: u32 = 3389;
    pub const G_FORECAST_PERSON: u32 = 3390;
    pub const G_FORECAST_PET: u32 = 3391;
    pub const G_FORECAST_PET_HARM: u32 = 3392;
    pub const G_FORECAST_POOLS: u32 = 3393;
    pub const G_FORECAST_RELATION: u32 = 3394;
    pub const G_FORECAST_SELF: u32 = 3395;
    pub const G_FORECAST_SOMEONE_STRUGGLING: u32 = 3396;
    pub const G_FORECAST_STRUGGLE: u32 = 3397;
    pub const G_FORGETTING: u32 = 3398;
    pub const G_FORGET_A_THING: u32 = 3399;
    pub const G_FOUND_IT: u32 = 3400;
    pub const G_FRAME_WORDS: u32 = 3401;
    pub const G_FUEL_WORDS: u32 = 3402;
    pub const G_FUME_WORDS: u32 = 3403;
    pub const G_GADGET_WORDS: u32 = 3404;
    pub const G_GAS_ANSWER: u32 = 3405;
    pub const G_GAS_WORDS: u32 = 3406;
    pub const G_GENERIC_WORDS: u32 = 3407;
    pub const G_GIFT_WORDS: u32 = 3408;
    pub const G_GONE_VERB: u32 = 3409;
    pub const G_GOOD_TIME_WORDS: u32 = 3410;
    pub const G_GO_ANSWER: u32 = 3411;
    pub const G_GO_TO_BE_SEEN: u32 = 3412;
    pub const G_GREETING: u32 = 3413;
    pub const G_GREETING_AFTER: u32 = 3414;
    pub const G_GREETING_WORDS: u32 = 3415;
    pub const G_GRIEF_AFTER: u32 = 3416;
    pub const G_GRIEVANCE: u32 = 3417;
    pub const G_GRIEVANCE_HARM: u32 = 3418;
    pub const G_GRIEVANCE_HARM_PHRASES: u32 = 3419;
    pub const G_GRIEVANCE_HEALTH: u32 = 3420;
    pub const G_GRIEVANCE_HEALTH_PHRASES: u32 = 3421;
    pub const G_GRIEVANCE_IMPACT: u32 = 3422;
    pub const G_GRIEVANCE_NOT_A_THING: u32 = 3423;
    pub const G_GRIEVANCE_PEOPLE: u32 = 3424;
    pub const G_GRIEVANCE_PHRASES: u32 = 3425;
    pub const G_GRIEVANCE_PRONOUN: u32 = 3426;
    pub const G_GRIEVANCE_STRAIN: u32 = 3427;
    pub const G_GRIEVANCE_STRAIN_SAID: u32 = 3428;
    pub const G_GROWN_UP_WORDS: u32 = 3429;
    pub const G_HABIT_ACT: u32 = 3430;
    pub const G_HABIT_REPLY: u32 = 3431;
    pub const G_HAND: u32 = 3432;
    pub const G_HANDED_BACK: u32 = 3433;
    pub const G_HAZARD_AFTER: u32 = 3434;
    pub const G_HAZARD_WORDS: u32 = 3435;
    pub const G_HEALTH_RECORD: u32 = 3436;
    pub const G_HEALTH_RECORD_LINES: u32 = 3437;
    pub const G_HEALTH_WHO: u32 = 3438;
    pub const G_HEALTH_WORDS: u32 = 3439;
    pub const G_HEALTH_WORLD: u32 = 3440;
    pub const G_HANDS_BACK: u32 = 3441;
    pub const G_HEDGE_POOL: u32 = 3442;
    pub const G_HELLO_STILL_THERE: u32 = 3443;
    pub const G_HELLO_WITH_YOU: u32 = 3444;
    pub const G_HELP: u32 = 3445;
    pub const G_HELPLINE_NOT_AN_AMBULANCE: u32 = 3446;
    pub const G_HELP_ALREADY: u32 = 3447;
    pub const G_HELP_TAIL: u32 = 3448;
    pub const G_HELP_TOPIC: u32 = 3449;
    pub const G_HELP_TOPIC_ANY: u32 = 3450;
    pub const G_HOLD_AFTER: u32 = 3451;
    pub const G_HOUSE_VERB: u32 = 3452;
    pub const G_HOW_ARE_YOU: u32 = 3453;
    pub const G_HOW_ARE_YOU_ASKS: u32 = 3454;
    pub const G_HOW_ARE_YOU_GOING_ON: u32 = 3455;
    pub const G_HOW_ARE_YOU_GOING_ON_AFTER: u32 = 3456;
    pub const G_HOW_ARE_YOU_TAGS: u32 = 3457;
    pub const G_HOW_TO_DECIDE_FILLER: u32 = 3458;
    pub const G_HOW_TO_DECIDE_LINES: u32 = 3459;
    pub const G_HUMAN_EMPTY: u32 = 3460;
    pub const G_IDENTITY: u32 = 3461;
    pub const G_IDIOM_GLAD: u32 = 3462;
    pub const G_IDIOM_SHY: u32 = 3463;
    pub const G_ILL_AFTER: u32 = 3464;
    pub const G_ILL_BEFORE: u32 = 3465;
    pub const G_ILL_SAID_OF_A_BODY: u32 = 3466;
    pub const G_ILL_WILL_VERBS: u32 = 3467;
    pub const G_IMPERATIVE: u32 = 3468;
    pub const G_INVITED: u32 = 3469;
    pub const G_INVITED_TO_TALK: u32 = 3470;
    pub const G_INVITE_ACTIVITY: u32 = 3471;
    pub const G_INVITE_FILLER: u32 = 3472;
    pub const G_INVITE_NEVER: u32 = 3473;
    pub const G_INVITE_PRONOUN: u32 = 3474;
    pub const G_JUDGE_ASKS_FINE: u32 = 3475;
    pub const G_JUDGE_ASKS_MAD: u32 = 3476;
    pub const G_JUDGE_ASKS_SLIGHT: u32 = 3477;
    pub const G_JUDGE_BARE_FACES: u32 = 3478;
    pub const G_JUDGE_FINE: u32 = 3479;
    pub const G_JUDGE_FINE_PLAIN: u32 = 3480;
    pub const G_JUDGE_LEAD: u32 = 3481;
    pub const G_JUDGE_NOD_WORDS: u32 = 3482;
    pub const G_JUDGE_NOT_A_GERUND: u32 = 3483;
    pub const G_JUDGE_NOT_A_VERDICT: u32 = 3484;
    pub const G_JUDGE_NOUN: u32 = 3485;
    pub const G_JUDGE_NO_PLAN: u32 = 3486;
    pub const G_JUDGE_NO_PLAN_FINE: u32 = 3487;
    pub const G_JUDGE_NO_PLAN_MAD: u32 = 3488;
    pub const G_JUDGE_NO_PLAN_MIND: u32 = 3489;
    pub const G_JUDGE_ONLY_A_PLAN: u32 = 3490;
    pub const G_JUDGE_PLAN_STOP: u32 = 3491;
    pub const G_JUDGE_SANE: u32 = 3492;
    pub const G_JUDGE_SANE_PLAIN: u32 = 3493;
    pub const G_JUDGE_SELF_JUDGING: u32 = 3494;
    pub const G_JUDGE_SOUNDS_FINE: u32 = 3495;
    pub const G_JUDGE_WISH_ANGRY: u32 = 3496;
    pub const G_JUDGE_WORTH: u32 = 3497;
    pub const G_JUDGE_WORTH_PLAIN: u32 = 3498;
    pub const G_JUNK_CUES: u32 = 3499;
    pub const G_KEEPS_FORGETTING: u32 = 3500;
    pub const G_KNOCKED: u32 = 3501;
    pub const G_KNOCKED_SPOTS: u32 = 3502;
    pub const G_LANDED_BAD: u32 = 3503;
    pub const G_LANGUAGE_FLUENCY: u32 = 3504;
    pub const G_LATE_BEHIND_LINES: u32 = 3505;
    pub const G_LATE_NOW_LINES: u32 = 3506;
    pub const G_LAUGHING_WORDS: u32 = 3507;
    pub const G_LEFT_POOL: u32 = 3508;
    pub const G_LEFT_POOL_GONE: u32 = 3509;
    pub const G_LIVE_DELAY_WORDS: u32 = 3510;
    pub const G_LIVE_HOURS_ASK: u32 = 3511;
    pub const G_LIVE_YES_NO_OPEN: u32 = 3512;
    pub const G_LIVE_INDOOR: u32 = 3513;
    pub const G_LIVE_JOURNEY_ENDS: u32 = 3514;
    pub const G_LIVE_KINDS: u32 = 3515;
    pub const G_LIVE_NEWS_REPLY: u32 = 3516;
    pub const G_LIVE_NOT: u32 = 3517;
    pub const G_LIVE_NOT_HOURS: u32 = 3518;
    pub const G_LIVE_OPEN_CLOSE: u32 = 3519;
    pub const G_LIVE_PAPER_WORDS: u32 = 3520;
    pub const G_LIVE_ROAD_NAME: u32 = 3521;
    pub const G_LIVE_ROADS_NOT: u32 = 3522;
    pub const G_LIVE_ROAD_WORDS: u32 = 3523;
    pub const G_LIVE_SETTING: u32 = 3524;
    pub const G_LIVE_SKY: u32 = 3525;
    pub const G_LIVE_SKY_OFF: u32 = 3526;
    pub const G_LIVE_SKY_WHY: u32 = 3527;
    pub const G_LIVE_SOON: u32 = 3528;
    pub const G_LIVE_STRONG: u32 = 3529;
    pub const G_LIVE_TAKE_ALLOWED: u32 = 3530;
    pub const G_LIVE_TAKE_ASK: u32 = 3531;
    pub const G_LIVE_TRAVEL_WORDS: u32 = 3532;
    pub const G_LIVE_VENUE: u32 = 3533;
    pub const G_LIVE_VENUE_RE: u32 = 3534;
    pub const G_LIVE_WEAR: u32 = 3535;
    pub const G_LIVE_WEATHER_WORDS: u32 = 3536;
    pub const G_LOCKED_OUT_LINES: u32 = 3537;
    pub const G_LOCKED_OUT_OF_THE_CAR: u32 = 3538;
    pub const G_LOST_A_THING: u32 = 3539;
    pub const G_LOST_A_THING_AGAIN: u32 = 3540;
    pub const G_LOW_DAY_REPLIES: u32 = 3541;
    pub const G_LUMP: u32 = 3542;
    pub const G_MANNERS_ONLY: u32 = 3543;
    pub const G_MEDS_WORDS: u32 = 3544;
    pub const G_MEMORY: u32 = 3545;
    pub const G_MESS_PLACES: u32 = 3546;
    pub const G_MILESTONE: u32 = 3547;
    pub const G_MILESTONE_EVENT: u32 = 3548;
    pub const G_MISHAP_BACK: u32 = 3549;
    pub const G_MODEL_NAMED_WORDS: u32 = 3550;
    pub const G_MONEY_WORDS: u32 = 3551;
    pub const G_MOOD_AFTER: u32 = 3552;
    pub const G_MOOD_BEFORE: u32 = 3553;
    pub const G_MOUTH_WORDS: u32 = 3554;
    pub const G_MOVE_ON_AFTER: u32 = 3555;
    pub const G_MYSELF: u32 = 3556;
    pub const G_MY_DOING: u32 = 3557;
    pub const G_MY_OWN: u32 = 3558;
    pub const G_MY_OWN_DAY: u32 = 3559;
    pub const G_MY_PICK: u32 = 3560;
    pub const G_MY_PICK_ASK: u32 = 3561;
    pub const G_MY_PICK_NOTE: u32 = 3562;
    pub const G_MY_RECORDS: u32 = 3563;
    pub const G_MY_WORKINGS: u32 = 3564;
    pub const G_NAMED_NEGATIVE: u32 = 3565;
    pub const G_NAMED_TYPES: u32 = 3566;
    pub const G_NARROW_ANSWERED: u32 = 3567;
    pub const G_NARROW_SUBSTANCE: u32 = 3568;
    pub const G_NARROW_WORDS: u32 = 3569;
    pub const G_NEGATIVE: u32 = 3570;
    pub const G_NEGATIVE_CUES: u32 = 3571;
    pub const G_NEGATORS: u32 = 3572;
    pub const G_NOTHING_AT_ALL: u32 = 3573;
    pub const G_CONTRAST: u32 = 3574;
    pub const G_NETWORK_WORDS: u32 = 3575;
    pub const G_NEUTRAL: u32 = 3576;
    pub const G_NEVER_MIND: u32 = 3577;
    pub const G_A_CORRECTION_TAKEN: u32 = 3578;
    pub const G_NEWS_TO_COME: u32 = 3579;
    pub const G_NOT_AN_ANSWER: u32 = 3580;
    pub const G_NOT_A_FORM: u32 = 3581;
    pub const G_NOT_A_NAME: u32 = 3582;
    pub const G_NOT_A_VERDICT_SUBJECT: u32 = 3583;
    pub const G_NOT_CHOSEN: u32 = 3584;
    pub const G_NOT_ENOUGH_REPLY: u32 = 3585;
    pub const G_NOT_FIT_ENOUGH: u32 = 3586;
    pub const G_NOT_NOTED: u32 = 3587;
    pub const G_NOT_PEOPLE_WORDS: u32 = 3588;
    pub const G_NOT_THEIR_VERB: u32 = 3589;
    pub const G_NOT_TOO_OLD: u32 = 3590;
    pub const G_NO_DIRECTION_REPLY: u32 = 3591;
    pub const G_NO_MORE_OF: u32 = 3592;
    pub const G_NO_WORDS_ASKING: u32 = 3593;
    pub const G_NO_WORDS_AT_THE_CARE: u32 = 3594;
    pub const G_NO_WORDS_SOMEONE: u32 = 3595;
    pub const G_NO_WORDS_STUCK: u32 = 3596;
    pub const G_OCCASION: u32 = 3597;
    pub const G_ONE_SKILL_RATED: u32 = 3598;
    pub const G_ONGOING_WORDS: u32 = 3599;
    pub const G_ONLY_FRONT: u32 = 3600;
    pub const G_OPINION_ASKS: u32 = 3601;
    pub const G_OURS: u32 = 3602;
    pub const G_OUTCOME_LINES: u32 = 3603;
    pub const G_OWN_PERSON: u32 = 3604;
    pub const G_OWN_PLACE: u32 = 3605;
    pub const G_PARTICLE: u32 = 3606;
    pub const G_PASSED_OUT_ANSWER: u32 = 3607;
    pub const G_PASSED_OUT_PERSON: u32 = 3608;
    pub const G_PASSWORD_TROUBLE: u32 = 3609;
    pub const G_PAST_STATE_CUES: u32 = 3610;
    pub const G_PAUSE: u32 = 3611;
    pub const G_PENDING_DOUBT: u32 = 3612;
    pub const G_PENDING_LANDED: u32 = 3613;
    pub const G_PENDING_WAITING: u32 = 3614;
    pub const G_PENDING_WHEN: u32 = 3615;
    pub const G_PERSON_WORDS: u32 = 3616;
    pub const G_PEST_WHO: u32 = 3617;
    pub const G_PETROL_WORDS: u32 = 3618;
    pub const G_PET_CONDITION_TROUBLE: u32 = 3619;
    pub const G_PET_LOW_REPLY: u32 = 3620;
    pub const G_PET_TROUBLE: u32 = 3621;
    pub const G_PICKS_A_MECHANISM: u32 = 3622;
    pub const G_PICK_ONLY_WORDS: u32 = 3623;
    pub const G_PLAIN_WORDS: u32 = 3624;
    pub const G_PLAN: u32 = 3625;
    pub const G_PLAN_DONE: u32 = 3626;
    pub const G_PLAN_DONE_ACK: u32 = 3627;
    pub const G_PLAN_KNOCKED: u32 = 3628;
    pub const G_PLASTER_IT: u32 = 3629;
    pub const G_POINTING: u32 = 3630;
    pub const G_POSITIVE: u32 = 3631;
    pub const G_POSITIVE_CUES: u32 = 3632;
    pub const G_A_WAIT_ENDING: u32 = 3633;
    pub const G_SOMETHING_CAME_APART: u32 = 3634;
    pub const G_PRAISE: u32 = 3635;
    pub const G_PREGNANCY_BLEEDING: u32 = 3636;
    pub const G_PRESENCE_LEFTOVER: u32 = 3637;
    pub const G_PRESENT: u32 = 3638;
    pub const G_PUNT: u32 = 3639;
    pub const G_QUESTION_OPENERS: u32 = 3640;
    pub const G_QUESTION_WORDS: u32 = 3641;
    pub const G_QUIET_MODULES: u32 = 3642;
    pub const G_QUOTE_LINES: u32 = 3643;
    pub const G_REACTIONS_CARE: u32 = 3644;
    pub const G_REACTIONS_SAID: u32 = 3645;
    pub const G_REACTION_DISBELIEF: u32 = 3646;
    pub const G_REACTION_DISBELIEF_SAID: u32 = 3647;
    pub const G_REACTION_LEAD: u32 = 3648;
    pub const G_REACTION_MISHAP: u32 = 3649;
    pub const G_REACTION_MISHAP_SAID: u32 = 3650;
    pub const G_REACTION_OUCH: u32 = 3651;
    pub const G_REACTION_OUCH_SAID: u32 = 3652;
    pub const G_REACTION_RELIEF: u32 = 3653;
    pub const G_REACTION_RELIEF_SAID: u32 = 3654;
    pub const G_REACTION_REPEAT: u32 = 3655;
    pub const G_REACTION_REPEAT_FIRST: u32 = 3656;
    pub const G_REACTION_WORD: u32 = 3657;
    pub const G_REACTION_WORDS: u32 = 3658;
    pub const G_REFUSED_REPLIES: u32 = 3659;
    pub const G_RELATIONSHIP_DECISION: u32 = 3660;
    pub const G_RELIEF: u32 = 3661;
    pub const G_REPAIR_RULE: u32 = 3662;
    pub const G_REPORT_FILLER: u32 = 3663;
    pub const G_REQUEST_CUES: u32 = 3664;
    pub const G_RESOLVED_AFTER: u32 = 3665;
    pub const G_RESOLVED_AFTER_THEM: u32 = 3666;
    pub const G_RING_FOR_HELP: u32 = 3667;
    pub const G_RING_THE_POLICE: u32 = 3668;
    pub const G_ROUTINE: u32 = 3669;
    pub const G_ROUTINE_NOT: u32 = 3670;
    pub const G_ROUTINE_PHRASES: u32 = 3671;
    pub const G_ROUTINE_WORDS: u32 = 3672;
    pub const G_RULED_OUT_DETERMINER: u32 = 3673;
    pub const G_RUMINATION_REPLIES: u32 = 3674;
    pub const G_SAFETY_WORDS: u32 = 3675;
    pub const G_SAME_AGAIN: u32 = 3676;
    pub const G_SCHOOL_TROUBLE: u32 = 3677;
    pub const G_SCHOOL_WHO: u32 = 3678;
    pub const G_SCHOOL_WORDS: u32 = 3679;
    pub const G_SECRETS_KEEP_SLIPPING: u32 = 3680;
    pub const G_SEEN_TO_VERB: u32 = 3681;
    pub const G_SELF_BLAME: u32 = 3682;
    pub const G_SELF_EATING_WORDS: u32 = 3683;
    pub const G_SELF_FILLER: u32 = 3684;
    pub const G_SELF_GROUP: u32 = 3685;
    pub const G_SELF_JOB: u32 = 3686;
    pub const G_SELF_JUDGEMENT: u32 = 3687;
    pub const G_SELF_NOBODY: u32 = 3688;
    pub const G_SELF_NOUN: u32 = 3689;
    pub const G_SICKNESS: u32 = 3690;
    pub const G_SOMEBODY_HURT: u32 = 3691;
    pub const G_SOMEONE_ELSES_DAY: u32 = 3692;
    pub const G_SOMEONE_GONE: u32 = 3693;
    pub const G_SOMEONE_LEAVING: u32 = 3694;
    pub const G_SOMEONE_SERIOUSLY_ILL: u32 = 3695;
    pub const G_SORE_AMBIGUOUS: u32 = 3696;
    pub const G_SORE_HANDS: u32 = 3697;
    pub const G_SORE_ORDINARY: u32 = 3698;
    pub const G_SORE_SERIOUS: u32 = 3699;
    pub const G_SORE_WORDS: u32 = 3700;
    pub const G_RETURNED_TO_A_THING: u32 = 3701;
    pub const G_RETURNED_TO_IT: u32 = 3702;
    pub const G_RETURNED_TO_IT_FIRST: u32 = 3703;
    pub const G_SORRY_FOR_ASKING: u32 = 3704;
    pub const G_SORRY_ON_ITS_OWN: u32 = 3705;
    pub const G_STATE_CUES: u32 = 3706;
    pub const G_STILL_HERE_AFTER: u32 = 3707;
    pub const G_STRETCH_OF_TIME: u32 = 3708;
    pub const G_SUDDEN_LOSS: u32 = 3709;
    pub const G_SUMMONS_RANG: u32 = 3710;
    pub const G_SUMMONS_SEEN: u32 = 3711;
    pub const G_SUMMONS_WRITTEN: u32 = 3712;
    pub const G_SYMPTOM: u32 = 3713;
    pub const G_SYMPTOM_COLD: u32 = 3714;
    pub const G_SYMPTOM_WORDS: u32 = 3715;
    pub const G_TAG_CONFIRM: u32 = 3716;
    pub const G_TAG_UNSURE: u32 = 3717;
    pub const G_TASTES: u32 = 3718;
    pub const G_TASTE_GENERAL: u32 = 3719;
    pub const G_TELL_HARD_LINES: u32 = 3720;
    pub const G_TENANT_WHO: u32 = 3721;
    pub const G_THANKS: u32 = 3722;
    pub const G_THANKS_AFTER: u32 = 3723;
    pub const G_THANKS_ONLY: u32 = 3724;
    pub const G_THANKS_THEN_SAID: u32 = 3725;
    pub const G_THANKS_WORDS: u32 = 3726;
    pub const G_THANK_WORDS: u32 = 3727;
    pub const G_THE_FIRST_HOUR_AND_A_CHILD: u32 = 3728;
    pub const G_THING_AFTER: u32 = 3729;
    pub const G_THING_STATES: u32 = 3730;
    pub const G_THING_SUBJECT: u32 = 3731;
    pub const G_THREAD: u32 = 3732;
    pub const G_THREAD_PEOPLE: u32 = 3733;
    pub const G_THREAD_TURNS: u32 = 3734;
    pub const G_TIGHT_MONEY: u32 = 3735;
    pub const G_TIGHT_MONEY_MORE: u32 = 3736;
    pub const G_TIPS_AHEAD: u32 = 3737;
    pub const G_TIPS_CLAUSE: u32 = 3738;
    pub const G_TIPS_LINES: u32 = 3739;
    pub const G_TIPS_OWNER: u32 = 3740;
    pub const G_TIPS_THING: u32 = 3741;
    pub const G_TIPS_UNIT: u32 = 3742;
    pub const G_TIPS_VERB: u32 = 3743;
    pub const G_TIRED: u32 = 3744;
    pub const G_TOO_MUCH: u32 = 3745;
    pub const G_TOO_MUCH_PHRASES: u32 = 3746;
    pub const G_TRADER_WORDS: u32 = 3747;
    pub const G_TRADES_WHO: u32 = 3748;
    pub const G_TRADE_OFF_LEAN: u32 = 3749;
    pub const G_TREATMENT_HARM: u32 = 3750;
    pub const G_TRIED_HELPED_ELSEWHERE: u32 = 3751;
    pub const G_TRIED_HELPED_REPLIES: u32 = 3752;
    pub const G_ELDER_AID_REPLIES: u32 = 3753;
    pub const G_ELDER_CLINIC_REPLIES: u32 = 3754;
    pub const G_ELDER_DOCTOR_REPLIES: u32 = 3755;
    pub const G_ELDER_HELP_REPLIES: u32 = 3756;
    pub const G_TRIED_IT_REPLIES: u32 = 3757;
    pub const G_TRIED_NO_CHANGE_ELSEWHERE: u32 = 3758;
    pub const G_TRIED_NO_CHANGE_REPLIES: u32 = 3759;
    pub const G_TRIED_WORSE_ELSEWHERE: u32 = 3760;
    pub const G_TRIED_WORSE_REPLIES: u32 = 3761;
    pub const G_TROUBLE_CUES: u32 = 3762;
    pub const G_UNKNOWN: u32 = 3763;
    pub const G_UNKNOWN_ABOUT_A_PET: u32 = 3764;
    pub const G_UNKNOWN_ABOUT_SOMEONE: u32 = 3765;
    pub const G_UNKNOWN_DECIDE: u32 = 3766;
    pub const G_UNKNOWN_HEALTH: u32 = 3767;
    pub const G_UNKNOWN_MONEY: u32 = 3768;
    pub const G_UNKNOWN_REALISTIC: u32 = 3769;
    pub const G_UNKNOWN_REALISTIC_CARE: u32 = 3770;
    pub const G_UNKNOWN_TOO_LATE: u32 = 3771;
    pub const G_UNKNOWN_WHO: u32 = 3772;
    pub const G_UNKNOWN_WORD: u32 = 3773;
    pub const G_UNKNOWN_WEIRD_BARE: u32 = 3774;
    pub const G_UNKNOWN_WORRY: u32 = 3775;
    pub const G_VERDICT_ANNOY: u32 = 3776;
    pub const G_VERDICT_BAD: u32 = 3777;
    pub const G_VERDICT_FIRST: u32 = 3778;
    pub const G_VERDICT_HEAVY: u32 = 3779;
    pub const G_VERDICT_LUCK: u32 = 3780;
    pub const G_VERDICT_NUMB: u32 = 3781;
    pub const G_VERDICT_QUEUE: u32 = 3782;
    pub const G_VERDICT_ROUGH: u32 = 3783;
    pub const G_VERDICT_SETBACK: u32 = 3784;
    pub const G_VERDICT_SHAME: u32 = 3785;
    pub const G_VERDICT_WORD: u32 = 3786;
    pub const G_VET_WHO: u32 = 3787;
    pub const G_VIEW_AFTER_A_DEATH: u32 = 3788;
    pub const G_VIEW_ASK_LINES: u32 = 3789;
    pub const G_VIEW_COMPANY: u32 = 3790;
    pub const G_VIEW_DECIDE: u32 = 3791;
    pub const G_VIEW_HANDBACK: u32 = 3792;
    pub const G_VIEW_LEAD_IN: u32 = 3793;
    pub const G_VIEW_LINES: u32 = 3794;
    pub const G_VIEW_MIRROR_LINES: u32 = 3795;
    pub const G_VIEW_NO_SUBJECT: u32 = 3796;
    pub const G_VIEW_ONLY_WORDS: u32 = 3797;
    pub const G_VIEW_ON_GOOD_NEWS: u32 = 3798;
    pub const G_VISIT_PRONOUNS: u32 = 3799;
    pub const G_WALKED_INTO_POOL: u32 = 3800;
    pub const G_WASNT_THERE: u32 = 3801;
    pub const G_WHERE_SOMETHING_WRONG: u32 = 3802;
    pub const G_WHOLE_LIST_AFTER: u32 = 3803;
    pub const G_WHO_TO_ASK: u32 = 3804;
    pub const G_WHY_AFTER_TASTE: u32 = 3805;
    pub const G_WILD_BIRDS: u32 = 3806;
    pub const G_WIN_IN_A_SILENCE: u32 = 3807;
    pub const G_WIN_AND_A_COST: u32 = 3808;
    pub const G_WITH_YOU_AFTER: u32 = 3809;
    pub const G_WORDING_LINES: u32 = 3810;
    pub const G_WORD_ANYWHERE: u32 = 3811;
    pub const G_WORD_FIXES: u32 = 3812;
    pub const G_WORK_ABOUT: u32 = 3813;
    pub const G_WORK_WHO: u32 = 3814;
    pub const G_WORRY_FILLER: u32 = 3815;
    pub const G_WORRY_WORDS: u32 = 3816;
    pub const G_YOURS: u32 = 3817;
    pub const G_YOU_SUBJECTS: u32 = 3818;
    pub const G__A_PERSON: u32 = 3819;
    pub const G__A_SOCIAL_THING: u32 = 3820;
    pub const G__BOUNDED: u32 = 3821;
    pub const G__COPULA: u32 = 3822;
    pub const G__CREATIVE: u32 = 3823;
    pub const G__DAY_WORDS: u32 = 3824;
    pub const G__ECHO_FILLER: u32 = 3825;
    pub const G__ISSUER: u32 = 3826;
    pub const G__MONEY_NOUN: u32 = 3827;
    pub const G__NOT_AN_OWN_THING: u32 = 3828;
    pub const G__NO_DAY_OF_THEIR_OWN: u32 = 3829;
    pub const G__OPENING_QUESTIONS: u32 = 3830;
    pub const G__START_ASK: u32 = 3831;
    pub const G__SUBJECT_AFTER_AM: u32 = 3832;
    pub const G__THING_DONE_LINES: u32 = 3833;
    pub const G__THREAD_PEOPLE: u32 = 3834;
    pub const G__VERDICT_DET: u32 = 3835;
    pub const G__VERDICT_LEAD: u32 = 3836;
    pub const G__WAS: u32 = 3837;
    pub const G__WOUND: u32 = 3838;
    pub const G_A_BAD_TIME_TOLD: u32 = 3839;
    pub const G_A_DAY_ASKED_PLAIN: u32 = 3840;
    pub const G_A_NAMED_AFTER: u32 = 3841;
    pub const G_A_NAMED_AFTER_THEM: u32 = 3842;
    pub const G_A_NAME_STORY: u32 = 3843;
    pub const G_A_NAME_TOLD: u32 = 3844;
    pub const G_A_PLAN_THAT_FELL_THROUGH: u32 = 3845;
    pub const G_A_STATE_NOW: u32 = 3846;
    pub const G_A_STATE_PAST: u32 = 3847;
    pub const G_A_THING_CAME_OUT_WRONG: u32 = 3848;
    pub const G_ABSENCE: u32 = 3849;
    pub const G_A_BOOKING_AHEAD: u32 = 3850;
    pub const G_A_BOOKING_AHEAD_DATED: u32 = 3851;
    pub const G_A_WAY_OF_BEING: u32 = 3852;
    pub const G_BARE_PICK_LOST: u32 = 3853;
    pub const G_DITHER_SUBJECT: u32 = 3854;
    pub const G_HABIT_PROBLEM_ACT: u32 = 3855;
    pub const G_HEAVY_NEWS: u32 = 3856;
    pub const G_HURT_EVENT: u32 = 3857;
    pub const G_LEFT_BEHIND: u32 = 3858;
    pub const G_NAMED_BODIES: u32 = 3859;
    pub const G_NOT_WHAT_I_SAID: u32 = 3860;
    pub const G_NUMBER_PLACES: u32 = 3861;
    pub const G_ONLINE_ASK: u32 = 3862;
    pub const G_PASSED_OUT: u32 = 3863;
    pub const G_PASSING_OUT_A_THING: u32 = 3864;
    pub const G_PAUSE_IN_A_SAFETY_THREAD: u32 = 3865;
    pub const G_PRIVACY_ASK: u32 = 3866;
    pub const G_PRIVACY_SHAPES: u32 = 3867;
    pub const G_THE_DAY: u32 = 3868;
    pub const G_WORDING_SOMEONE: u32 = 3869;
    pub const G__LANDED: u32 = 3870;
    pub const G_A_BIT_PAST_IT: u32 = 3871;
    pub const G_A_CHILD: u32 = 3872;
    pub const G_A_COMPARISON_OF_STANDING: u32 = 3873;
    pub const G_A_HELP_WORD: u32 = 3874;
    pub const G_BODY_PART: u32 = 3875;
    pub const G_CANNOT_ANYTHING: u32 = 3876;
    pub const G_CANNOT_ANYTHING_ASK: u32 = 3877;
    pub const G_CANNOT_READ_YOURS: u32 = 3878;
    pub const G_CANNOT_SEE_ANYTHING: u32 = 3879;
    pub const G_CANNOT_SEE_ANYTHING_LINES: u32 = 3880;
    pub const G_CANNOT_YOUR_OWN: u32 = 3881;
    pub const G_DATE_AHEAD: u32 = 3882;
    pub const G_DITHER: u32 = 3883;
    pub const G_DITHER_OPEN: u32 = 3884;
    pub const G_DITHER_YES_NO: u32 = 3885;
    pub const G_EMBARRASSED: u32 = 3886;
    pub const G_EMERGENCY_CALL: u32 = 3887;
    pub const G_FLAT_LINE: u32 = 3888;
    pub const G_FOOD_TOPICS: u32 = 3889;
    pub const G_FORGETS_AGAIN: u32 = 3890;
    pub const G_FORGETS_A_CLASH: u32 = 3891;
    pub const G_FORGET_A_DATE: u32 = 3892;
    pub const G_FORGET_A_SECRET: u32 = 3893;
    pub const G_FRIGHTENED: u32 = 3894;
    pub const G_HANDS_IT_BACK: u32 = 3895;
    pub const G_HAND_BACK: u32 = 3896;
    pub const G_HARM_ANYWHERE: u32 = 3897;
    pub const G_HARM_NAMED: u32 = 3898;
    pub const G_HARM_ON_ME: u32 = 3899;
    pub const G_A_HURT_MYSELF: u32 = 3900;
    pub const G_HEALTH_MODIFIER: u32 = 3901;
    pub const G_HELP_SERVICE: u32 = 3902;
    pub const G_A_GOODNESS_ASKED_OF_ME: u32 = 3903;
    pub const G_A_SKILL_ASKED_OF_ME: u32 = 3904;
    pub const G_ASKED_A_RATING: u32 = 3905;
    pub const G_ASKED_IF_GOOD: u32 = 3906;
    pub const G_I_RATE_A_SKILL: u32 = 3907;
    pub const G_LATE_ASKS: u32 = 3908;
    pub const G_LATE_NOT_A_TIME: u32 = 3909;
    pub const G_LATE_NOT_IT: u32 = 3910;
    pub const G_LATE_NOW: u32 = 3911;
    pub const G_LAUGHED_AT: u32 = 3912;
    pub const G_LEAVING_A_PERSON: u32 = 3913;
    pub const G_LOST_QUESTION: u32 = 3914;
    pub const G_NEGATIVE_LINE: u32 = 3915;
    pub const G_NOT_LEAVING_ANYONE: u32 = 3916;
    pub const G_NOT_SELF: u32 = 3917;
    pub const G_OWN_THING: u32 = 3918;
    pub const G_reads_as_a_change_of_medicine: u32 = 3919;
    pub const G_PLAN_MEDICINE_REPLY: u32 = 3920;
    pub const G_PLAN_MEDICINE_SLOW: u32 = 3921;
    pub const G_PLAN_MEDICINE_SLOW_REPLY: u32 = 3922;
    pub const G_PLAN_IDIOM: u32 = 3923;
    pub const G_PLAN_NOT_YET: u32 = 3924;
    pub const G_POLICE_CALL: u32 = 3925;
    pub const G_QUOTE_ASKS: u32 = 3926;
    pub const G_RATES_A_SKILL: u32 = 3927;
    pub const G_SELF_BLAME_ASKS: u32 = 3928;
    pub const G_SELF_SUBJECT: u32 = 3929;
    pub const G_SO_NOTHING_LIVE: u32 = 3930;
    pub const G_SYMPTOM_LINGERS: u32 = 3931;
    pub const G_TELL_HARD: u32 = 3932;
    pub const G_TELL_NOT_WORDS: u32 = 3933;
    pub const G_THANKS_GOOD_AGAIN: u32 = 3934;
    pub const G_THANKS_NO_BETTER: u32 = 3935;
    pub const G_THANKS_WENT_BADLY: u32 = 3936;
    pub const G_THE_LEAVE_HAS_HAPPENED: u32 = 3937;
    pub const G_WORDING_ASKS: u32 = 3938;
    pub const G_WORDING_ASKS_WHO: u32 = 3939;
    pub const G_WORDING_SAYS: u32 = 3940;
    pub const G_WORDING_TELL: u32 = 3941;
    pub const G_WORDING_WHERE: u32 = 3942;
    pub const G_WOULD_HAVE_BEEN: u32 = 3943;
    pub const G__CAUGHT: u32 = 3944;
    pub const G__ILL: u32 = 3945;
    pub const G__LUMP: u32 = 3946;
    pub const G__a_bad_line_above: u32 = 3947;
    pub const G__a_care_thread_to_leave_alone: u32 = 3948;
    pub const G__a_carer_refused: u32 = 3949;
    pub const G__a_cost_somebody_asks: u32 = 3950;
    pub const G__a_day_ahead: u32 = 3951;
    pub const G__a_dead_end: u32 = 3952;
    pub const G__a_declined_plan: u32 = 3953;
    pub const G__a_doable: u32 = 3954;
    pub const G__a_good_time: u32 = 3955;
    pub const G__a_guessed_result: u32 = 3956;
    pub const G__a_hard_week: u32 = 3957;
    pub const G__a_knock_into_a_thing: u32 = 3958;
    pub const G__a_knock_on_oneself: u32 = 3959;
    pub const G__a_leaning_side: u32 = 3960;
    pub const G__a_loss_recently: u32 = 3961;
    pub const G__a_mishap: u32 = 3962;
    pub const G__a_mishap_to_ask_about: u32 = 3963;
    pub const G__a_mood_word: u32 = 3964;
    pub const G__a_no_from_the_bot: u32 = 3965;
    pub const G__a_place_asked_about: u32 = 3966;
    pub const G__a_plan_on_the_table: u32 = 3967;
    pub const G__a_question_about_the_person: u32 = 3968;
    pub const G__a_refusal_to_answer: u32 = 3969;
    pub const G__a_relationship_ending: u32 = 3970;
    pub const G__a_start_ask: u32 = 3971;
    pub const G__a_subject_above: u32 = 3972;
    pub const G__a_tally_of_its_own_day: u32 = 3973;
    pub const G__a_thing_they_started: u32 = 3974;
    pub const G__a_time_in_it: u32 = 3975;
    pub const G__a_verdict_line: u32 = 3976;
    pub const G__a_verdict_on_their_plan: u32 = 3977;
    pub const G__about: u32 = 3978;
    pub const G__action: u32 = 3979;
    pub const G__after_advice: u32 = 3980;
    pub const G__after_safety: u32 = 3981;
    pub const G__an_invitation: u32 = 3982;
    pub const G__an_open_result: u32 = 3983;
    pub const G__answered_recently: u32 = 3984;
    pub const G__asks_for_help: u32 = 3985;
    pub const G__asks_how_are_you: u32 = 3986;
    pub const G__came_back: u32 = 3987;
    pub const G__dreading: u32 = 3988;
    pub const G__grief_thread: u32 = 3989;
    pub const G__grievance_thread: u32 = 3990;
    pub const G__hedged_recently: u32 = 3991;
    pub const G__help_topic: u32 = 3992;
    pub const G__in_a_care_thread: u32 = 3993;
    pub const G__in_a_loss_thread: u32 = 3994;
    pub const G__in_a_pool: u32 = 3995;
    pub const G__in_an_aim: u32 = 3996;
    pub const G__in_sudden_loss_thread: u32 = 3997;
    pub const G__is_a_tips_ask: u32 = 3998;
    pub const G__is_presence_check: u32 = 3999;
    pub const G__is_rumination: u32 = 4000;
    pub const G__live: u32 = 4001;
    pub const G__looking_forward: u32 = 4002;
    pub const G__matchable: u32 = 4003;
    pub const G__money_decision: u32 = 4004;
    pub const G__my_pick: u32 = 4005;
    pub const G__named_draft: u32 = 4006;
    pub const G__names_their_age: u32 = 4007;
    pub const G__news_above: u32 = 4008;
    pub const G__no_words: u32 = 4009;
    pub const G__occasion_pool: u32 = 4010;
    pub const G__only_the_stuck_phrase: u32 = 4011;
    pub const G__opens_a_question: u32 = 4012;
    pub const G__own_feeling: u32 = 4013;
    pub const G__plain: u32 = 4014;
    pub const G__plan_reported: u32 = 4015;
    pub const G__reaction_pool: u32 = 4016;
    pub const G__reads_as_a_question_when_repaired: u32 = 4017;
    pub const G__reads_as_dither: u32 = 4018;
    pub const G__reads_as_greeting: u32 = 4019;
    pub const G__reads_as_illness: u32 = 4020;
    pub const G__reads_as_question: u32 = 4021;
    pub const G__run_out: u32 = 4022;
    pub const G__a_promise_that_keeps_moving: u32 = 4023;
    pub const G__says_only_what_they_said: u32 = 4024;
    pub const G__self_line: u32 = 4025;
    pub const G__someone_else_dropped_it: u32 = 4026;
    pub const G__someone_else_minding: u32 = 4027;
    pub const G__am_i_a_nuisance: u32 = 4028;
    pub const G__something_funny: u32 = 4029;
    pub const G__sorry_for_asking: u32 = 4030;
    pub const G__summons_pool: u32 = 4031;
    pub const G__taste: u32 = 4032;
    pub const G__acknowledges_alone: u32 = 4033;
    pub const G__thanks_news_went_badly: u32 = 4034;
    pub const G__thanks_then_said: u32 = 4035;
    pub const G__thanks_with_more: u32 = 4036;
    pub const G__the_answers_take_it: u32 = 4037;
    pub const G__asks_for_words: u32 = 4038;
    pub const G__the_ask_for_words_behind_a_doubt: u32 = 4039;
    pub const G__the_bot_says_it_cannot: u32 = 4040;
    pub const G__the_day_described: u32 = 4041;
    pub const G__the_heavy_pool: u32 = 4042;
    pub const G__the_last_line_was_a_fault: u32 = 4043;
    pub const G__the_last_line_was_bad_news: u32 = 4044;
    pub const G__the_last_line_was_heavy: u32 = 4045;
    pub const G__the_line_before: u32 = 4046;
    pub const G__the_line_cancels: u32 = 4047;
    pub const G__the_live_thing_named: u32 = 4048;
    pub const G__the_news_landed: u32 = 4049;
    pub const G__the_person_already_said_it: u32 = 4050;
    pub const G__the_person_they_are_stuck_on: u32 = 4051;
    pub const G__the_stretch_of_time: u32 = 4052;
    pub const G__the_turn_before_was_a_heavy_one: u32 = 4053;
    pub const G__the_view_asked_for: u32 = 4054;
    pub const G__their_contact_number: u32 = 4055;
    pub const G__their_own_slip: u32 = 4056;
    pub const G__thing_done_pool: u32 = 4057;
    pub const G__thing_done_scan: u32 = 4058;
    pub const G__thread_is_about_the_body: u32 = 4059;
    pub const G__tips: u32 = 4060;
    pub const G__trouble: u32 = 4061;
    pub const G__unknown: u32 = 4062;
    pub const G__verdict_pool: u32 = 4063;
    pub const G__wants_it_over: u32 = 4064;
    pub const G__weighs_a_choice: u32 = 4065;
    pub const G__what_no_eyes_already_says: u32 = 4066;
    pub const G__who_for: u32 = 4067;
    pub const G__words: u32 = 4068;
    pub const G_a_comparison_of_standing: u32 = 4069;
    pub const G_a_continuation_of_the_tight_week: u32 = 4070;
    pub const G_a_fresh_death_and_the_words: u32 = 4071;
    pub const G_a_happening_now: u32 = 4072;
    pub const G_a_loss_in_the_thread: u32 = 4073;
    pub const G_asks_for_more: u32 = 4074;
    pub const G_in_a_safety_thread: u32 = 4075;
    pub const G_is_a_hedge: u32 = 4076;
    pub const G_reading: u32 = 4077;
    pub const G_reads_as_a_narrowing: u32 = 4078;
    pub const G_reads_as_a_report: u32 = 4079;
    pub const G_reads_as_a_return: u32 = 4080;
    pub const G__a_chat_behind_it: u32 = 4081;
    pub const G_reads_as_if_i_saw: u32 = 4082;
    pub const G_reads_as_someone_close_is_ill: u32 = 4083;
    pub const G_the_advice: u32 = 4084;
    pub const G_the_answer_to_cut: u32 = 4085;
    pub const G_the_bound_said: u32 = 4086;
    pub const G_the_dislike_ask: u32 = 4087;
    pub const G_the_limits_said: u32 = 4088;
    pub const G_the_lost_ask_reply: u32 = 4089;
    pub const G_unknown_pool: u32 = 4090;
    pub const G_who_settles: u32 = 4091;
    pub const G_WEATHER_COLD: u32 = 4092;
    pub const G_WEATHER_HOT: u32 = 4093;
    pub const G_WEATHER_WET: u32 = 4094;
    pub const G_FEEL_COPULA: u32 = 4095;
    pub const G__body_state: u32 = 4096;
    pub const G__a_part_in_a_state: u32 = 4097;
    pub const G__a_part_is_cold: u32 = 4098;
    pub const G__state_from: u32 = 4099;
    pub const G__the_state: u32 = 4100;
    pub const G_HABIT_STATED: u32 = 4101;
    pub const G_HABIT_NOT: u32 = 4102;
    pub const G_HABIT_MIND_IT: u32 = 4103;
    pub const G__habit_is_a_problem: u32 = 4104;
    pub const G_reads_as_a_flat_habit: u32 = 4105;
    pub const G__flat_habit_stated: u32 = 4106;
    pub const G_NOT_ABOUT_THEM: u32 = 4107;
    pub const G__a_claim_about_a_thing: u32 = 4108;
    pub const G_ACT_OPENER: u32 = 4109;
    pub const G_ACT_THING: u32 = 4110;
    pub const G_ADDRESSED: u32 = 4111;
    pub const G_BOOKING_THING: u32 = 4112;
    pub const G_A_MESSAGE_OR_A_FORM: u32 = 4113;
    pub const G_KEEP_ME_POSTED: u32 = 4114;
    pub const G_ACT_FOR_ME: u32 = 4115;
    pub const G_REMIND_ME: u32 = 4116;
    pub const G_ACT_REPORT_TAIL: u32 = 4117;
    pub const G_ACT_CHOICE: u32 = 4118;
    pub const G_ACT_OWN_STEP: u32 = 4119;
    pub const G_ACT_SETTING: u32 = 4120;
    pub const G_POLITE_ASK: u32 = 4121;
    pub const G_ACTS_IN_A_DIARY: u32 = 4122;
    pub const G_ACTS_ON_A_PHONE: u32 = 4123;
    pub const G_ACTS_AN_ERRAND: u32 = 4124;
    pub const G_HANDS_IT_OVER_HERE: u32 = 4125;
    pub const G_NOT_A_THING_TO_GET: u32 = 4126;
    pub const G_CAN_DO_ITSELF: u32 = 4127;
    pub const G_ACTS_ON_A_PHONE_LINES: u32 = 4128;
    pub const G_ACTS_AN_ERRAND_LINES: u32 = 4129;
    pub const G_ACTS_IN_A_DIARY_LINES: u32 = 4130;
    pub const G_ACTS_ON_A_CLOCK_LINES: u32 = 4131;
    pub const G_ACTS_ON_A_DOCUMENT_LINES: u32 = 4132;
    pub const G_ORDER_OPENER: u32 = 4133;
    pub const G_ORDER_A_MESSAGE: u32 = 4134;
    pub const G_ORDER_A_BUY: u32 = 4135;
    pub const G_ORDER_A_RECORD: u32 = 4136;
    pub const G_ORDER_A_CLOCK: u32 = 4137;
    pub const G_ORDER_A_DOCUMENT: u32 = 4138;
    pub const G_ORDER_A_REPORT: u32 = 4139;
    pub const G_ORDER_NOT_A_JOB: u32 = 4140;
    pub const G__an_order_it_cannot_do: u32 = 4141;
    pub const G__act_asked_of_me: u32 = 4142;
    pub const G__the_store_has_the_recall: u32 = 4143;
    pub const G__acts_for_me: u32 = 4144;
    pub const G__reads_as_a_bad_stretch: u32 = 4145;
    pub const G__cue_negated: u32 = 4146;
    pub const G__a_state_in_the_past: u32 = 4147;
    pub const G__the_win_is_someone_elses: u32 = 4148;
    pub const G_THINGS_THAT_STOP: u32 = 4149;
    pub const G_THINGS_THAT_STOP_AFTER_UP: u32 = 4150;
    pub const G_THE_WORDS_BETWEEN: u32 = 4151;
    pub const G_PLEASURE_WORD: u32 = 4152;
    pub const G_NOTHING_AND_A_PLEASURE: u32 = 4153;
    pub const G_A_COMPARISON: u32 = 4154;
    pub const G_NOTHING_NEGATED: u32 = 4155;
    pub const G_PLEASURE_GONE_OUT: u32 = 4156;
    pub const G_FEELING_NOTHING: u32 = 4157;
    pub const G_PLEASURE_ABOUT_ONE_THING: u32 = 4158;
    pub const G_reads_as_no_pleasure: u32 = 4159;
    pub const G_ABOUT_THE_BOT_LINES: u32 = 4160;
    pub const G_ABOUT_THE_BOT: u32 = 4161;
    pub const G_reads_as_a_question_about_the_bot: u32 = 4162;
    pub const G_PLEASURE_GONE_LINES: u32 = 4163;
    pub const G__a_thing_stopping_after: u32 = 4164;
    pub const G__A_HURT_DONE: u32 = 4165;
    pub const G__A_BODY_WORD: u32 = 4166;
    pub const G__A_HARM_HAD: u32 = 4167;
    pub const G__A_ILLNESS_WORD: u32 = 4168;
    pub const G__A_HARM_ILL: u32 = 4169;
    pub const G__A_HARM_ILL_NOT: u32 = 4170;
    pub const G__A_HARM_IDIOM: u32 = 4171;
    pub const G__A_HARM_KNOCK: u32 = 4172;
    pub const G__A_OUT_OF_SOCKET: u32 = 4173;
    pub const G__A_IN_AGONY: u32 = 4174;
    pub const G__A_PART_WENT: u32 = 4175;
    pub const G__A_SOMEONE: u32 = 4176;
    pub const G__A_HURT_BY_SOMEONE: u32 = 4177;
    pub const G__A_HURT_BY_SOMEONE_NOT: u32 = 4178;
    pub const G__A_PART_OUT: u32 = 4179;
    pub const G__A_PROGNOSIS: u32 = 4180;
    pub const G__A_PROGNOSIS_THAT_IS_NOT: u32 = 4181;
    pub const G__a_harm_said: u32 = 4182;
    pub const G__A_BREAK_THAT_IS_GOOD: u32 = 4183;
    pub const G__BREAK_WORDS: u32 = 4184;
    pub const G__mood: u32 = 4185;
    pub const G__no_such_thing_before: u32 = 4186;
    pub const G__mixed_seed: u32 = 4187;
    pub const G_SAYS_A_FEELING: u32 = 4188;
    pub const G_A_FEELING_IN_THE_LINE: u32 = 4189;
    pub const G__only_what_the_line_gives: u32 = 4190;
    pub const G__choose: u32 = 4191;
    pub const G__a_birthday_still_to_come: u32 = 4192;
    pub const G__the_birthday_said_back: u32 = 4193;
    pub const G__ROUTINE_NOT_SHAPE: u32 = 4194;
    pub const G__UNDERTAKING: u32 = 4195;
    pub const G__somebody_elses_day_in_thread: u32 = 4196;
    pub const G_A_LIST_ON_THE_TABLE: u32 = 4197;
    pub const G__the_person_named_a_list: u32 = 4198;
    pub const G__routine_pool: u32 = 4199;
    pub const G__asks_the_bot: u32 = 4200;
    pub const G__reads: u32 = 4201;
    pub const G_ASK_SHAPE: u32 = 4202;
    pub const G_FRAME_PREFIX: u32 = 4203;
    pub const G__restated: u32 = 4204;
    pub const G__answers_the_correction: u32 = 4205;
    pub const G_A_MOOD: u32 = 4206;
    pub const G_NEAR_MISS: u32 = 4207;
    pub const G_NEAR_MISS_REPLY: u32 = 4208;
    pub const G__a_near_miss: u32 = 4209;
    pub const G__a_things_state: u32 = 4210;
    pub const G__A_CORRECTION: u32 = 4211;
    pub const G_TAKING_SOMETHING_BACK: u32 = 4212;
    pub const G_SAYS_A_THING: u32 = 4213;
    pub const G_THE_THING_ITSELF: u32 = 4214;
    pub const G_ASKS_AFTER_THE_OPENER: u32 = 4215;
    pub const G_THE_OPENER: u32 = 4216;
    pub const G__a_chat_to_correct: u32 = 4217;
    pub const G__takes_something_back: u32 = 4218;
    pub const G__a_lateness_report: u32 = 4219;
    pub const G_HURT_SOMEBODY: u32 = 4220;
    pub const G_HURT_BUT_FINE: u32 = 4221;
    pub const G_HURT_FIGURE: u32 = 4222;
    pub const G_HURT_ON_THE_SPEAKER: u32 = 4223;
    pub const G_HURT_DEATH: u32 = 4224;
    pub const G__somebody_hurt: u32 = 4225;
    pub const G_LOW_DAY: u32 = 4226;
    pub const G_LOW_DAY_MINE: u32 = 4227;
    pub const G_LOW_DAY_NOT_MINE: u32 = 4228;
    pub const G__a_low_day: u32 = 4229;
    pub const G_LOVE_ONE: u32 = 4230;
    pub const G_LOVE_GROUP: u32 = 4231;
    pub const G_LOVE_PERSON: u32 = 4232;
    pub const G_LOVE_OPENER: u32 = 4233;
    pub const G_LOVE_TAIL: u32 = 4234;
    pub const G_LOVES_SOMEONE: u32 = 4235;
    pub const G_LOVES_A_GROUP: u32 = 4236;
    pub const G_LOVES_PEOPLE: u32 = 4237;
    pub const G_LOVE_START: u32 = 4238;
    pub const G__loves_people: u32 = 4239;
    pub const G__loves_someone: u32 = 4240;
    pub const G_A_CLOCK: u32 = 4241;
    pub const G_A_TIME_SAID: u32 = 4242;
    pub const G_CLOCK_THE_DEPARTURE: u32 = 4243;
    pub const G_CLOCK_SHAPE: u32 = 4244;
    pub const G_A_LENGTH: u32 = 4245;
    pub const G_CLOCK_NOT_THIS: u32 = 4246;
    pub const G_CLOCK_ASKED: u32 = 4247;
    pub const G_CLOCK_ABOUT_THE_JOB: u32 = 4248;
    pub const G_CLOCK_SOMEONE_ELSE: u32 = 4249;
    pub const G_AT_THE_CLOCK: u32 = 4250;
    pub const G__the_clock_pool: u32 = 4251;
    pub const G__the_time_said: u32 = 4252;
    pub const G__the_morning_has_a_clock: u32 = 4253;
    pub const G_reply_for: u32 = 4254;
    pub const G_OPTION_ON_THE_TABLE: u32 = 4255;
    pub const G__options_already_up: u32 = 4256;
    pub const G__reads_value: u32 = 4257;
    pub const G_COUNTDOWN_ASK: u32 = 4258;
    pub const G_COUNTDOWN_TO: u32 = 4259;
    pub const G_COUNTDOWN_AFTER_CARE: u32 = 4260;
    pub const G_COUNTED: u32 = 4261;
    pub const G__a_countdown_in_a_care_thread: u32 = 4262;
    pub const G__reply_for: u32 = 4263;
    pub const G_A_REGRET_DOING: u32 = 4264;
    pub const G_NOT_A_REGRET: u32 = 4265;
    pub const G_SNAPPED_A_PHOTO: u32 = 4266;
    pub const G_A_MISTAKE: u32 = 4267;
    pub const G_THE_JOB_NAMED: u32 = 4268;
    pub const G_NOT_A_JOB_BUT_A_PERSON: u32 = 4269;
    pub const G_WHO_DID_IT: u32 = 4270;
    pub const G_A_WRONG_PLAIN: u32 = 4271;
    pub const G_A_WRONG_SAID: u32 = 4272;
    pub const G_A_WRONG_AIMED: u32 = 4273;
    pub const G_A_WRONG_ABOUT_A_THING: u32 = 4274;
    pub const G_FOUND_IT_OUT: u32 = 4275;
    pub const G_FOUND_OUT: u32 = 4276;
    pub const G__a_betrayal: u32 = 4277;
    pub const G__a_thing_they_regret: u32 = 4278;
    pub const G_DAY_PAST: u32 = 4279;
    pub const G_A_DAY_SUBJECT: u32 = 4280;
    pub const G_PAST_DOING: u32 = 4281;
    pub const G_A_SYMPTOM_PHRASE: u32 = 4282;
    pub const G_NOT_A_DAY_DONE: u32 = 4283;
    pub const G__a_care_home_line: u32 = 4284;
    pub const G_HAVE_GOT_A_THING: u32 = 4285;
    pub const G__a_day_told_instead_of_the_receipt: u32 = 4286;
    pub const G_A_CROWD: u32 = 4287;
    pub const G_A_MILESTONE: u32 = 4288;
    pub const G_NOT_A_CROWD_AHEAD: u32 = 4289;
    pub const G_CROWD_ORDER: u32 = 4290;
    pub const G_A_CROWD_AHEAD: u32 = 4291;
    pub const G__the_crowd_is_ahead: u32 = 4292;
    pub const G_A_HARD_DAY_MOOD: u32 = 4293;
    pub const G__the_rest_of_the_day: u32 = 4294;
    pub const G__an_emotion: u32 = 4295;
    pub const G__just_asked_about_the_day: u32 = 4296;
    pub const G__A_NEGATIVE_AUXILIARY: u32 = 4297;
    pub const G_NOT_A_DAY_SAID: u32 = 4298;
    pub const G__A_TELLING_OF_WRONG: u32 = 4299;
    pub const G_A_BETRAYAL_FOUND_OUT: u32 = 4300;
    pub const G__AN_ASKING: u32 = 4301;
    pub const G__AN_ATTEMPT_COUNT: u32 = 4302;
    pub const G_AN_ATTEMPT_AT_SOMEONE: u32 = 4303;
    pub const G_SOMEONE_ELSE_NAMED: u32 = 4304;
    pub const G_A_CHILDHOOD_MEMORY: u32 = 4305;
    pub const G_THEIR_OWN_DOING: u32 = 4306;
    pub const G_A_VISIT: u32 = 4307;
    pub const G__a_day_of_someone_else: u32 = 4308;
    pub const G_A_BARE_MODIFIER: u32 = 4309;
    pub const G__a_thing_happened: u32 = 4310;
    pub const G_A_THING_GOT_AHEAD: u32 = 4311;
    pub const G_GOT_AHEAD_GONE: u32 = 4312;
    pub const G_A_MONTH: u32 = 4313;
    pub const G_GOT_AHEAD_NOT_A_DATE: u32 = 4314;
    pub const G__a_thing_got_ahead: u32 = 4315;
    pub const G_PROBLEM_STATED: u32 = 4316;
    pub const G_SOMETHING_UP: u32 = 4317;
    pub const G__a_problem_stated: u32 = 4318;
    pub const G_WEAR_ASK: u32 = 4319;
    pub const G_WEAR_WHEN_NOTHING_ANSWERS: u32 = 4320;
    pub const G_NOTHING_TO_WEAR: u32 = 4321;
    pub const G_NOTHING_TO_WEAR_REPLIES: u32 = 4322;
    pub const G__says_there_is_nothing_to_wear: u32 = 4323;
    pub const G__a_wear_ask_about_a_day: u32 = 4324;
    pub const G_HOT_FIGURE: u32 = 4325;
    pub const G_WEATHER_SUN: u32 = 4326;
    pub const G_COLD_FIGURE: u32 = 4327;
    pub const G__the_wear_pool_for_the_line: u32 = 4328;
    pub const G__a_small_day: u32 = 4329;
    pub const G_A_BAD_THING_NAMED: u32 = 4330;
    pub const G_A_HAND_OUT: u32 = 4331;
    pub const G_A_DAY_WENT_WRONG: u32 = 4332;
    pub const G__A_SYMPATHY: u32 = 4333;
    pub const G__A_BODY_UNWELL: u32 = 4334;
    pub const G__A_DETAIL_OPENING: u32 = 4335;
    pub const G_A_LOOKING_BACK: u32 = 4336;
    pub const G__a_detail_about_what_was_said: u32 = 4337;
    pub const G_SOMEONE_DONE_WRONG: u32 = 4338;
    pub const G_BAD_DAY_ANYWAY: u32 = 4339;
    pub const G__a_dish_name: u32 = 4340;
    pub const G__a_report_with_no_pronoun: u32 = 4341;
    pub const G__repaired_of: u32 = 4342;
    pub const G_takes_as_it_comes: u32 = 4343;
    pub const G_TAKES_AS_IT_COMES: u32 = 4344;
    pub const G_A_NAME_IS_NOT_A_DAY: u32 = 4345;
    pub const G_A_NAMES_TOLD: u32 = 4346;
    pub const G_A_NAME_A_HOUSEHOLD_TAKES: u32 = 4347;
    pub const G_NOT_A_NAME_WORD: u32 = 4348;
    pub const G__a_name_told: u32 = 4349;
    pub const G_NAMED_AFTER: u32 = 4350;
    pub const G_A_POSSESSIVE_OF_MINE: u32 = 4351;
    pub const G__named_after_reply: u32 = 4352;
    pub const G__a_name_told_reply: u32 = 4353;
    pub const G_STATE_NOT_A_DOING: u32 = 4354;
    pub const G_BARE_STATE: u32 = 4355;
    pub const G_STATE_THEN: u32 = 4356;
    pub const G_STATE_IN_THE_PAST: u32 = 4357;
    pub const G_PLAN_THAT_FELL_THROUGH: u32 = 4358;
    pub const G__a_state_of_theirs: u32 = 4359;
    pub const G_RESULT_WENT_WRONG: u32 = 4360;
    pub const G_BOT_WAS_SORRY: u32 = 4361;
    pub const G_A_DAY_SAID_BADLY: u32 = 4362;
    pub const G_A_DOING_GONE_BADLY: u32 = 4363;
    pub const G_A_THING_SKIPPED: u32 = 4364;
    pub const G_A_MEAL_SKIPPED: u32 = 4365;
    pub const G__a_day_said_badly: u32 = 4366;
    pub const G__the_last_exchange: u32 = 4367;
    pub const G__the_day_was_already_bad: u32 = 4368;
    pub const G__a_detail_of_a_bad_day: u32 = 4369;
    pub const G_A_BEING_DONE_NOW: u32 = 4370;
    pub const G_A_DECISION_NOT_A_DAY: u32 = 4371;
    pub const G_A_WISH: u32 = 4372;
    pub const G_A_SUM_STATED: u32 = 4373;
    pub const G_PRICE_NOUNS: u32 = 4374;
    pub const G_NO_THING_SAID: u32 = 4375;
    pub const G_MONEY_IN_NOUNS: u32 = 4376;
    pub const G_MONEY_IN_SHAPES: u32 = 4377;
    pub const G__money_came_to_them: u32 = 4378;
    pub const G__a_sum_with_nothing_beside_it: u32 = 4379;
    pub const G_A_ASKING_WORD: u32 = 4380;
    pub const G_A_REPORTED_NOT_LIVED: u32 = 4381;
    pub const G_A_NEWS_IS_A_CHANGE: u32 = 4382;
    pub const G_A_NEWS_IS_WEATHER: u32 = 4383;
    pub const G__a_report_from_elsewhere: u32 = 4384;
    pub const G__a_small_day_shape: u32 = 4385;
    pub const G__a_bad_time_told: u32 = 4386;
    pub const G__a_day_asked_without_a_cheer: u32 = 4387;
}


/// Which body state the whole line is ("cold", "hot", "hungry", "thirsty"), or None.
///
/// Only a line that is the state and nothing else comes here: "im cold" is this reading, and
/// "im cold water" and "im boiling eggs" are things rather than states. A question is not a
/// report of one ("im cold?" is a person checking they said it), and a line with "but" in it
/// is a mixed one the trouble and feeling pools answer better.
pub fn _body_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_start = V::Undef;
    let mut v_state = V::Undef;
    let mut v_after = V::Undef;
    let mut v_part_state = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 0 /* ? */))? || rt::contains(&v_clean, rt::k(K + 1 /*  but  */))? || rt::contains(&v_clean, rt::k(K + 2 /*  not  */))?) {
        return Ok(V::None);
    }
    v_flat = rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 3 /* light-headed */).clone(), rt::k(K + 4 /* lightheaded */).clone()], &[])?, "replace", &[rt::k(K + 5 /* light headed */).clone(), rt::k(K + 4 /* lightheaded */).clone()], &[])?;
    v_flat = rt::method(&rt::method(&v_flat, "replace", &[rt::k(K + 6 /* bunged-up */).clone(), rt::k(K + 7 /* bungedup */).clone()], &[])?, "replace", &[rt::k(K + 8 /* bunged up */).clone(), rt::k(K + 7 /* bungedup */).clone()], &[])?;
    v_flat = rt::method(&rt::method(&v_flat, "replace", &[rt::k(K + 9 /* blocked-up */).clone(), rt::k(K + 10 /* blockedup */).clone()], &[])?, "replace", &[rt::k(K + 11 /* blocked up */).clone(), rt::k(K + 10 /* blockedup */).clone()], &[])?;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::split(&v_flat)?)? {
    let v_w = x2;
    l1.push(rt::method(&v_w, "strip", &[rt::k(K + 12 /* .,!?;: */).clone()], &[])?);
    }
l1 });
    v_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_words)? {
    let v_w = x4;
    if !rt::truthy(&v_w) { continue; }
    l3.push(v_w.clone());
    }
l3 });
    if (!rt::truthy(&v_words) || rt::truthy(&crate::compose::fallback::_opens_a_question(&[v_words.clone()])?)) {
        return Ok(V::None);
    }
    'l6: for x5 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
        v_index = x5;
        if (!rt::contains(rt::k(K + 13), &rt::index(&v_words, &v_index)?)? && !(rt::eq_str(&rt::index(&v_words, &v_index)?, "i") && (rt::eq_str(&rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?, "am") || rt::contains(&rt::g(n::G_FEEL_COPULA), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?))) {
            continue 'l6;
        }
        if { let mut r7 = false;
        'g7: for x8 in rt::iter(&rt::slice(&v_words, &V::None, &v_index, &V::None)?)? {
        let v_w = x8;
        if !rt::contains(&rt::g(n::G_BODY_LEAD), &v_w)? { r7 = true; break 'g7; }
        }
r7 } {
            continue 'l6;
        }
        v_start = if rt::eq_str(&rt::index(&v_words, &v_index)?, "i") { rt::add(&v_index, &V::Int(2))? } else { rt::add(&v_index, &V::Int(1))? };
        if rt::truthy(&rt::method(&rt::g(n::G_GOING_BOTH_WAYS), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        let w9 = self::_state_from(&[rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&v_words, &v_start, &V::None, &V::None)?], &[])?])?;
        let u9 = rt::unpack(&w9, 2)?;
        v_state = u9[0].clone();
        v_after = u9[1].clone();
        if rt::truthy(&v_state) {
            return Ok(v_state.clone());
        }
    }
    v_part_state = self::_a_part_in_a_state(&[v_clean.clone()])?;
    if rt::truthy(&v_part_state) {
        return Ok(v_part_state.clone());
    }
    return Ok(V::None);
}
static SIG__body_state: rt::Sig = rt::Sig { name: "_body_state", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Which body state the line says of a part of them, or None: "my hands are clammy".
///
/// A nose or an ear has no answer of its own, so a cold one is the person being cold, and the
/// same goes for a clammy hand or a pale face: the pools answer a state of the body, not only a
/// state said with "im", so "my hands are clammy" gets the line "im clammy" gets. The state word
/// can come after a qualifier ("my nose is really cold", "my hands are a bit clammy") and can be
/// said twice ("my nose is freezing cold"), which is how people say it; anything else in the line
/// before the state word ("my ears are red and cold") says something else is going on, and anything
/// after it ("my face is pale and i feel sick") makes it more than a state, so both keep
/// whatever reading they had.
pub fn _a_part_in_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_state = V::Undef;
    let mut v_rest = V::Undef;
    v_part = rt::method(&rt::g(n::G_BODY_PART), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::split(&rt::method(&v_part, "group", &[rt::k(K + 17 /* rest */).clone()], &[])?)?)? {
    let v_w = x11;
    l10.push(rt::method(&v_w, "strip", &[rt::k(K + 12 /* .,!?;: */).clone()], &[])?);
    }
l10 });
    v_words = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&v_words)? {
    let v_w = x13;
    if !rt::truthy(&v_w) { continue; }
    l12.push(v_w.clone());
    }
l12 });
    'l15: for x14 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 2)?;
        v_index = u16[0].clone();
        v_word = u16[1].clone();
        v_state = self::_the_state(&[v_word.clone()])?;
        if !rt::truthy(&v_state) {
            if !rt::contains(&rt::g(n::G_BODY_PART_QUALIFIER), &v_word)? {
                return Ok(V::None);
            }
            continue 'l15;
        }
        if rt::eq_str(&v_state, "hot") {
            return Ok(V::None);
        }
        v_rest = V::list({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_w = x18;
        if !!rt::eq_str(&v_w, "and") { continue; }
        l17.push(v_w.clone());
        }
l17 });
        if { let mut r19 = true;
        'g19: for x20 in rt::iter(&v_rest)? {
        let v_w = x20;
        if !(rt::contains(&rt::g(n::G_BODY_PART_TAIL), &v_w)? || rt::eq(&self::_the_state(&[v_w.clone()])?, &v_state)) { r19 = false; break 'g19; }
        }
r19 } {
            return Ok(v_state.clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__a_part_in_a_state: rt::Sig = rt::Sig { name: "_a_part_in_a_state", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The old name for the same reading, kept because the export list in fallback.py names it.
///
/// It answered only a part being cold ("my nose is freezing"); it reads any state a pool answers
/// now, so the name says less than the function does.
pub fn _a_part_is_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::eq_str(&self::_a_part_in_a_state(&[v_clean.clone()])?, "cold")));
}
static SIG__a_part_is_cold: rt::Sig = rt::Sig { name: "_a_part_is_cold", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// (state, words after it) for the state the rest of the line names, or (None, []) .
pub fn _state_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_state = V::Undef;
    let mut v_tail = V::Undef;
    if !rt::truthy(&v_rest) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    v_words = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&rt::split(&v_rest)?)? {
    let v_w = x22;
    l21.push(rt::method(&v_w, "strip", &[rt::k(K + 12 /* .,!?;: */).clone()], &[])?);
    }
l21 });
    'l24: for x23 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_index = u25[0].clone();
        v_word = u25[1].clone();
        v_state = self::_the_state(&[v_word.clone()])?;
        if !rt::truthy(&v_state) {
            continue 'l24;
        }
        v_tail = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?;
        if (rt::truthy(&v_tail) && rt::eq_str(&rt::index(&v_tail, &V::Int(0))?, "and") && rt::eq(&V::int(rt::len(&v_tail)?), &V::Int(2)) && rt::contains(&rt::g(n::G_BODY_ALSO), &rt::index(&v_tail, &V::Int(1))?)?) {
            return Ok(V::tuple(vec![v_state.clone(), V::list(vec![])]));
        }
        if (!rt::truthy(&v_tail) || { let mut r26 = true;
        'g26: for x27 in rt::iter(&v_tail)? {
        let v_w = x27;
        if !rt::contains(&rt::g(n::G_BODY_TAIL), &v_w)? { r26 = false; break 'g26; }
        }
r26 }) {
            return Ok(V::tuple(vec![v_state.clone(), v_tail.clone()]));
        }
        if rt::contains(&rt::g(n::G_BODY_SITUATION), &rt::method(rt::k(K + 16 /*   */), "join", &[v_tail.clone()], &[])?)? {
            return Ok(V::tuple(vec![v_state.clone(), v_tail.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, V::list(vec![])]));
}
static SIG__state_from: rt::Sig = rt::Sig { name: "_state_from", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The body-state name for this one word, or None.
pub fn _the_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_pool = V::Undef;
    'l29: for x28 in rt::iter(&rt::method(&rt::g(n::G_BODY_STATES), "items", &[], &[])?)? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_name = u30[0].clone();
        v_pool = u30[1].clone();
        if rt::contains(&v_pool, &v_word)? {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_state: rt::Sig = rt::Sig { name: "_the_state", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the repeated doing is one a person would want a hand with.
pub fn _habit_is_a_problem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_HABIT_PROBLEM_ACT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HABIT_MIND_IT), "search", &[v_clean.clone()], &[])?))));
}
static SIG__habit_is_a_problem: rt::Sig = rt::Sig { name: "_habit_is_a_problem", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the composer's habit pool claims this line.
///
/// Read by `chat` before it turns the same line into its own stock question ("Annoying. Is it
/// the same every time, or does it vary?"): a habit said flatly is answered here, and the
/// module above stands aside so the two readings cannot disagree about who answers. So this is
/// the branch's own gate and nothing else - a recurrence and a doing, no question, and no mood
/// word. A claim the reply does not keep is worse than no claim at all: `chat` would stand down
/// and the echo ("Noted: you keep interrupting your sister") would answer instead.
pub fn reads_as_a_flat_habit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o31 = v_text.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 21 /*  */).clone() } })]);
    v_repaired = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* plain */))? } else { V::None };
    if (rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &rt::index(&v_said, &V::Int(0))?)) {
        let _ = rt::method(&v_said, "append", &[v_repaired.clone()], &[])?;
    }
    'l35: for x34 in rt::iter(&v_said)? {
        v_line = x34;
        if rt::truthy(&self::_flat_habit_stated(&[v_line.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_flat_habit: rt::Sig = rt::Sig { name: "reads_as_a_flat_habit", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// The gate itself, for one spelling of the line.
pub fn _flat_habit_stated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&v_raw)?)?], &[])?;
    v_words = rt::split(&v_clean)?;
    let r36: Result<(), rt::Exc> = 't36: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t36, rt::method(&rt::g(n::G_HABIT_STATED), "search", &[v_clean.clone()], &[]))) && !rt::truthy(&rt::tr!('t36, rt::method(&rt::g(n::G_HABIT_NOT), "search", &[v_clean.clone()], &[]))) && rt::eq_str(&rt::tr!('t36, self::_mood(&[v_words.clone(), v_clean.clone()])), "neutral") && !rt::truthy(&rt::tr!('t36, crate::compose::fallback::_reads_as_question(&[v_raw.clone(), v_words.clone()]))) && rt::truthy(&rt::tr!('t36, self::_habit_is_a_problem(&[v_clean.clone()]))))));
        Ok(())
    };
    if let Err(e36) = r36 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__flat_habit_stated: rt::Sig = rt::Sig { name: "_flat_habit_stated", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// True when the bad word belongs to a thing named with "the" ("the weather is ...").
///
/// A stretch of time is the exception: "the week was rubbish" and "the day was awful" are how
/// people say it went for them, so the noun after "the" has to be something other than time.
pub fn _a_claim_about_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_NOT_ABOUT_THEM), "search", &[rt::add(&v_before, rt::k(K + 16 /*   */))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_found) && !rt::contains(&rt::g(n::G_STRETCH_OF_TIME), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)));
}
static SIG__a_claim_about_a_thing: rt::Sig = rt::Sig { name: "_a_claim_about_a_thing", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a job in the world typed as an order, or None.
///
/// Only the shapes where the doing can only be the person's are read: a message to somebody, a
/// purchase or a booking, something put in their calendar or notes, a timer, and a document. The
/// offer after the limit is what makes it an answer - the words, the choosing, the order to do
/// things in - so a line that is a thing to work out keeps the advice it gets elsewhere.
pub fn _an_order_it_cannot_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_bare = V::Undef;
    v_bare = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 24 /* [^a-z0-9 ']+ */).clone(), rt::k(K + 16 /*   */).clone(), rt::lower(&rt::str(&{ let o37 = v_clean.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ORDER_OPENER), "match", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_REPORT), "search", &[v_bare.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_NOT_A_JOB), "search", &[v_bare.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_CLOCK), "search", &[v_bare.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_ON_A_CLOCK_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_RECORD), "search", &[v_bare.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_IN_A_DIARY_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_MESSAGE), "search", &[v_bare.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_ON_A_PHONE_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_BUY), "search", &[v_bare.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_AN_ERRAND_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDER_A_DOCUMENT), "search", &[v_bare.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_ON_A_DOCUMENT_LINES));
    }
    return Ok(V::None);
}
static SIG__an_order_it_cannot_do: rt::Sig = rt::Sig { name: "_an_order_it_cannot_do", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a job asked of the bot in the polite form, or None.
///
/// Only the polite form is read: the imperative has `_acts_for_me` and `ACTS_FOR_ME` already,
/// and its house tasks ("put the kettle on") are a different offer from these.
pub fn _act_asked_of_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_POLITE_ASK), "match", &[rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o38 = v_clean.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 17 /* rest */).clone()], &[])?)?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G_CAN_DO_ITSELF), "match", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACTS_IN_A_DIARY), "search", &[v_rest.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_IN_A_DIARY_LINES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_EMERGENCY_CALL), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_POLICE_CALL), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_THING_TO_GET), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HANDS_IT_OVER_HERE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACTS_AN_ERRAND), "search", &[v_rest.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_AN_ERRAND_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACTS_ON_A_PHONE), "search", &[v_rest.clone()], &[])?) {
        return Ok(rt::g(n::G_ACTS_ON_A_PHONE_LINES));
    }
    return Ok(V::None);
}
static SIG__act_asked_of_me: rt::Sig = rt::Sig { name: "_act_asked_of_me", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the memory store has the line a "remind me ..." asks for.
///
/// The store is asked rather than a list of words here, because only the store knows what it can
/// hand back: it answers "remind me what we said about the boiler" and "remind me where we
/// started", and returns nothing for "remind me who my sister is". A word list in this file would
/// be a second, drifting copy of that knowledge - the first cut of this had one, and every shape
/// it waved through but the store could not answer fell to a nod ("Got it. Is there anything
/// you'd like a hand with?") where the limit had been the honest answer.
pub fn _the_store_has_the_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let r39: Result<(), rt::Exc> = 't39: {
        let _ = rt::tr!('t39, rt::import_from(crate::modules::ID, "memory_store"));
        Ok(())
    };
    if let Err(e39) = r39 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r40: Result<(), rt::Exc> = 't40: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t40, crate::modules::memory_store::respond(&[v_clean.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }])))));
        Ok(())
    };
    if let Err(e40) = r40 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_store_has_the_recall: rt::Sig = rt::Sig { name: "_the_store_has_the_recall", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line tells the bot to do a job in the world, which it cannot do.
pub fn _acts_for_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_bare = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_verb = V::Undef;
    v_bare = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 24 /* [^a-z0-9 ']+ */).clone(), rt::k(K + 16 /*   */).clone(), rt::lower(&rt::str(&{ let o42 = v_clean.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_KEEP_ME_POSTED), "search", &[v_bare.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MESSAGE_OR_A_FORM), "search", &[v_bare.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_no_eyes), "writes_the_message", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_no_eyes), "cannot_see_your_thing", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_no_eyes), "look_at_a_body_lines", &[v_clean.clone(), v_bare.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REMIND_ME), "match", &[v_bare.clone()], &[])?) {
        return Ok(V::Bool(!rt::truthy(&self::_the_store_has_the_recall(&[v_clean.clone(), v_memory.clone()])?)));
    }
    v_opener = rt::method(&rt::g(n::G_ACT_OPENER), "match", &[v_bare.clone()], &[])?;
    if !rt::truthy(&v_opener) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::slice(&v_bare, &rt::method(&v_opener, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_ACT_REPORT_TAIL), "search", &[v_tail.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ACT_FOR_ME), "search", &[v_bare.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_ACT_CHOICE), "search", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ACT_OWN_STEP), "match", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ACT_SETTING), "search", &[v_bare.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACT_FOR_ME), "search", &[v_bare.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_verb = rt::index(&rt::split(&v_bare)?, &V::Int(0))?;
    if (!rt::contains(&rt::g(n::G_HOUSE_VERB), &v_verb)? && !rt::truthy(&rt::method(&rt::g(n::G_ADDRESSED), "match", &[v_bare.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::contains(rt::k(K + 25), &v_verb)? {
        return Ok(V::Bool(false));
    }
    if rt::contains(rt::k(K + 26), &v_verb)? {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BOOKING_THING), "search", &[v_bare.clone()], &[])?)));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ADDRESSED), "match", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ACT_THING), "search", &[v_bare.clone()], &[])?))));
}
static SIG__acts_for_me: rt::Sig = rt::Sig { name: "_acts_for_me", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a bad stretch of time and nothing else.
pub fn _reads_as_a_bad_stretch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_words = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&rt::split(&v_clean)?)? {
    let v_w = x44;
    l43.push(rt::method(&v_w, "strip", &[rt::k(K + 12 /* .,!?;: */).clone()], &[])?);
    }
l43 });
    'l46: for x45 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w47 = x45;
        let u47 = rt::unpack(&w47, 2)?;
        v_index = u47[0].clone();
        v_word = u47[1].clone();
        if !rt::contains(&rt::g(n::G_BAD_STRETCH), &v_word)? {
            continue 'l46;
        }
        v_before = rt::method(rt::k(K + 16 /*   */), "join", &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?], &[])?;
        if rt::truthy(&self::_a_claim_about_a_thing(&[v_before.clone()])?) {
            continue 'l46;
        }
        v_after = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?;
        if (rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 27 /* few */).clone()]), V::list(vec![rt::k(K + 28 /* couple */).clone()])]), &rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?)? && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))?) {
            v_after = rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_STRETCH_OF_TIME), &rt::index(&v_after, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
        if (!rt::truthy(&v_after) && { let mut r48 = false;
        'g48: for x49 in rt::iter(&rt::split(&v_before)?)? {
        let v_w = x49;
        if rt::contains(&rt::g(n::G_STRETCH_OF_TIME), &v_w)? { r48 = true; break 'g48; }
        }
r48 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__reads_as_a_bad_stretch: rt::Sig = rt::Sig { name: "_reads_as_a_bad_stretch", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a negator stands just in front of the cue: "not finished", "not yet finished".
///
/// Two words is the widest that stays honest. One misses "not yet sorted"; three starts
/// swallowing real wins - "i cant believe i finished it" and "not bad, i finished it" are both
/// good news with a negator three words away. Three is only enough when a doubt word sits
/// between them: "i don't think i'm happy" is not happy, and `turns_round` tells that apart
/// from the "can't believe" that is delight.
pub fn _cue_negated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    'l51: for x50 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w52 = x50;
        let u52 = rt::unpack(&w52, 2)?;
        v_index = u52[0].clone();
        v_word = u52[1].clone();
        if !rt::eq(&v_word, &v_cue) {
            continue 'l51;
        }
        if { let mut r53 = false;
        'g53: for x54 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?)? {
        let v_other = x54;
        if rt::contains(&rt::g(n::G_NEGATORS), &v_other)? { r53 = true; break 'g53; }
        }
r53 } {
            return Ok(V::Bool(true));
        }
        v_before = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(3))?], &[])?, &v_index, &V::None)?;
        if rt::meets(&rt::b(B::set, &[v_before.clone()], &[])?, &rt::g(n::G_DOUBTED))? {
            return Ok(V::Bool(true));
        }
        if (rt::meets(&rt::b(B::set, &[v_before.clone()], &[])?, &rt::g(n::G_DOUBT))? && rt::truthy(&rt::call(&rt::g(n::G_turns_round), &[v_before.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__cue_negated: rt::Sig = rt::Sig { name: "_cue_negated", params: &["words", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when the state word at `index` is said in the past: "my wife was pregnant".
pub fn _a_state_in_the_past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(3))?], &[])?, &v_index, &V::None)?], &[])?, &rt::g(n::G__WAS))?));
}
static SIG__a_state_in_the_past: rt::Sig = rt::Sig { name: "_a_state_in_the_past", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the good thing at `index` is a crowd's, not the person's own.
///
/// Reads back to the nearest subject and stops at the first one: "my friend told me i should be
/// proud" is still the person's own pride, because the "i" is nearer the cue than the friend.
/// What counts as someone else's is a crowd - the thing a person can be measured against, "everyone
/// else", "all my mates". A relation on their own is not: "my mum finally finished chemo" is news
/// a person is glad of, and withholding that cheer is not what this is for.
///
/// A crowd feeling something about the person is still the person's: "everyone is happy for us",
/// "everyone's proud of me" - the words after the cue say who it is about, so they are read too.
pub fn _the_win_is_someone_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_after = V::Undef;
    let mut v_j = V::Undef;
    let mut v_word = V::Undef;
    v_after = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?;
    if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_ABOUT_WORDS), &rt::index(&v_after, &V::Int(0))?)? && rt::meets(&rt::b(B::set, &[rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?], &[])?, &rt::g(n::G_PERSON_WORDS))?) {
        return Ok(V::Bool(false));
    }
    'l56: for x55 in rt::iter(&rt::b(B::range, &[rt::sub(&v_index, &V::Int(1))?, rt::b(B::max, &[V::Int(-1), rt::sub(&v_index, &V::Int(7))?], &[])?, V::Int(-1)], &[])?)? {
        v_j = x55;
        v_word = rt::index(&v_words, &v_j)?;
        if rt::contains(&rt::g(n::G_YOU_SUBJECTS), &v_word)? {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G_CROWD), &v_word)? {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::getattr(&rt::g(n::G_loss), "PEOPLE")?, &v_word)? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 29 /* s */).clone()], &[])?) && rt::contains(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_j, &V::Int(3))?], &[])?, &rt::add(&v_j, &V::Int(1))?, &V::None)?, rt::k(K + 30 /* all */))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_win_is_someone_elses: rt::Sig = rt::Sig { name: "_the_win_is_someone_elses", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a person saying the pleasure has gone out of everything.
pub fn reads_as_no_pleasure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o57 = v_clean.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_COMPARISON), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOTHING_THAT_LIMITS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLEASURE_ABOUT_ONE_THING), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FEELING_NOTHING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLEASURE_GONE_OUT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOTHING_AND_A_PLEASURE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOTHING_NEGATED), "search", &[v_text.clone()], &[])?)));
}
static SIG_reads_as_no_pleasure: rt::Sig = rt::Sig { name: "reads_as_no_pleasure", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True for "can you drive", "can you feel pain": the whole line, about this program.
pub fn reads_as_a_question_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o58 = v_clean.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_BOT), "match", &[v_text.clone()], &[])?))));
}
static SIG_reads_as_a_question_about_the_bot: rt::Sig = rt::Sig { name: "reads_as_a_question_about_the_bot", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the words after a cue name that thing stopping ("has finally died").
pub fn _a_thing_stopping_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_i = a[1].clone();
    let mut v_after = V::Undef;
    v_after = rt::b(B::list, &[rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &rt::add(&v_i, &V::Int(5))?, &V::None)?], &[])?;
    'l59: loop {
        if !(rt::truthy(&v_after) && rt::contains(&rt::g(n::G_THE_WORDS_BETWEEN), &rt::index(&v_after, &V::Int(0))?)?) { break 'l59; }
        let _ = rt::method(&v_after, "pop", &[V::Int(0)], &[])?;
    }
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_THINGS_THAT_STOP), &rt::index(&v_after, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_THINGS_THAT_STOP_AFTER_UP), &rt::index(&v_after, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(rt::k(K + 31), &rt::index(&v_after, &V::Int(1))?)?) {
        return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_after)?), &V::Int(2)) || rt::contains(rt::k(K + 32), &rt::index(&v_after, &V::Int(2))?)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_stopping_after: rt::Sig = rt::Sig { name: "_a_thing_stopping_after", params: &["words", "i"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports a harm done to the person, or an illness they have.
///
/// Read by `_mood`, so the line is a bad line and the warm pool answers it rather than the day
/// pool asking how it went. A line that already says it is over ("i broke my wrist years ago")
/// is still a harm they told the bot about, and the warm line fits it better than a cheer.
pub fn _a_harm_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o60 = v_clean.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_HARM_IDIOM), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PART_OUT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_PROGNOSIS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PROGNOSIS_THAT_IS_NOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HURT_DONE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_BODY_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HURT_BY_SOMEONE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_HURT_BY_SOMEONE_NOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HARM_ILL), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_HARM_ILL_NOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_HARM_HAD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PART_WENT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HARM_KNOCK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_OUT_OF_SOCKET), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_IN_AGONY), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_harm_said: rt::Sig = rt::Sig { name: "_a_harm_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// 'positive', 'negative' or 'neutral', from the words of a statement.
///
/// A cue only says which way the line goes when nothing in front of it turns it round: "not
/// happy" is a bad line, not a good one, and a cue that is turned round the other way ("not
/// terrible") is left out rather than counted either way. Without this the cheerful pool
/// congratulates someone who has just said they feel awful, which is the reply people
/// remember. A cue inside an aim is not a mood at all ("i want to lose weight"), and neither is
/// one behind "nearly"/"almost" ("i nearly finished it"), which is not done and not condoled.
pub fn _mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_good = V::Undef;
    let mut v_bad = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_window = V::Undef;
    let mut v_back = V::Undef;
    v_words = rt::b(B::tuple, &[v_words.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_ack), "only_a_dislike", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 23 /* neutral */).clone());
    }
    if rt::truthy(&crate::compose::limit::a_limit_on_the_answer(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 23 /* neutral */).clone());
    }
    if rt::truthy(&self::reads_as_no_pleasure(&[v_clean.clone()])?) {
        return Ok(rt::k(K + 33 /* negative */).clone());
    }
    let q61 = V::Bool(false);
    v_good = q61.clone();
    v_bad = q61.clone();
    if (rt::contains(&v_words, rt::k(K + 34 /* ill */))? && rt::truthy(&crate::compose::fallback::_reads_as_illness(&[v_clean.clone()])?)) {
        v_bad = V::Bool(true);
    }
    if (!rt::truthy(&v_good) && rt::truthy(&self::_a_harm_said(&[v_clean.clone()])?) && !rt::truthy(&rt::call(&rt::g(n::G_reads_like_a_symptom), &[v_clean.clone()], &[])?)) {
        v_bad = V::Bool(true);
    }
    'l63: for x62 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w64 = x62;
        let u64 = rt::unpack(&w64, 2)?;
        v_i = u64[0].clone();
        v_word = u64[1].clone();
        if rt::truthy(&crate::compose::fallback::_in_an_aim(&[v_clean.clone(), v_word.clone()])?) {
            continue 'l63;
        }
        if (rt::contains(&rt::g(n::G_JUNK_CUES), &v_word)? && rt::truthy(&crate::compose::fallback::_a_mood_word(&[v_words.clone(), v_word.clone()])?)) {
            v_bad = V::Bool(true);
            continue 'l63;
        }
        if (rt::contains(&rt::g(n::G__BREAK_WORDS), &v_word)? && rt::truthy(&rt::method(&rt::g(n::G__A_BREAK_THAT_IS_GOOD), "search", &[v_clean.clone()], &[])?)) {
            v_good = V::Bool(true);
            continue 'l63;
        }
        if (!rt::contains(&rt::g(n::G_POSITIVE_CUES), &v_word)? && !rt::contains(&rt::g(n::G_NEGATIVE_CUES), &v_word)?) {
            continue 'l63;
        }
        if rt::contains(&rt::g(n::G_A_MOOD_WITH_A_CATCH), &v_word)? {
            v_before = rt::b(B::set, &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &V::Int(3))?], &[])?, &v_i, &V::None)?], &[])?;
            v_after = if rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)? } else { rt::k(K + 21 /*  */).clone() };
            if rt::eq_str(&v_after, "up") {
                v_good = V::Bool(true);
                continue 'l63;
            }
            if (!rt::meets(&v_before, &rt::index(&rt::g(n::G_A_MOOD_WITH_A_CATCH), &v_word)?)? && !rt::contains(rt::k(K + 36), &v_after)?) {
                continue 'l63;
            }
        }
        v_window = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &V::Int(3))?], &[])?, &v_i, &V::None)?;
        if rt::meets(&rt::b(B::set, &[v_window.clone()], &[])?, &rt::g(n::G_NEARLY))? {
            continue 'l63;
        }
        v_back = self::_cue_negated(&[v_words.clone(), v_word.clone()])?;
        if (rt::contains(&rt::g(n::G_PAST_STATE_CUES), &v_word)? && rt::truthy(&self::_a_state_in_the_past(&[v_words.clone(), v_i.clone()])?)) {
            continue 'l63;
        }
        if (rt::contains(&rt::g(n::G_POSITIVE_CUES), &v_word)? && rt::truthy(&self::_a_thing_stopping_after(&[v_words.clone(), v_i.clone()])?)) {
            continue 'l63;
        }
        if rt::contains(&rt::g(n::G_POSITIVE_CUES), &v_word)? {
            if rt::truthy(&self::_no_such_thing_before(&[v_words.clone(), v_i.clone()])?) {
                v_back = V::Bool(true);
            }
            if rt::truthy(&v_back) {
                if rt::contains(&rt::g(n::G_STATE_CUES), &v_word)? {
                    v_bad = V::Bool(true);
                }
            } else {
                if (rt::contains(&rt::g(n::G_A_WAIT_ENDING), &v_word)? && rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_CAME_APART), "search", &[{ let o65 = v_clean.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 21 /*  */).clone() } }], &[])?)) {
                    continue 'l63;
                } else {
                    if rt::truthy(&self::_the_win_is_someone_elses(&[v_words.clone(), v_i.clone()])?) {
                        continue 'l63;
                    } else {
                        v_good = V::Bool(true);
                    }
                }
            }
        } else {
            if (!rt::truthy(&v_back) || rt::meets(&rt::b(B::set, &[v_window.clone()], &[])?, &rt::g(n::G_AIM_HEADS))?) {
                v_bad = V::Bool(true);
            }
        }
    }
    if rt::truthy(&v_bad) {
        return Ok(rt::k(K + 33 /* negative */).clone());
    }
    if rt::truthy(&v_good) {
        return Ok(rt::k(K + 37 /* positive */).clone());
    }
    return Ok(rt::k(K + 23 /* neutral */).clone());
}
static SIG__mood: rt::Sig = rt::Sig { name: "_mood", params: &["words", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the cue is the thing a word meaning none of it is said about.
///
/// "nobody makes me feel good" puts three words between the quantity and the cue, so the
/// three-word window the negators are read in is not wide enough; a contrast word starts a new
/// claim and ends the search ("nobody believed i could do it but i did" is good news).
pub fn _no_such_thing_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_i = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_word = V::Undef;
    'l67: for x66 in rt::iter(&rt::b(B::range, &[V::Int(1), V::Int(9)], &[])?)? {
        v_step = x66;
        if rt::lt(&rt::sub(&v_i, &v_step)?, &V::Int(0))? {
            return Ok(V::Bool(false));
        }
        v_word = rt::index(&v_words, &rt::sub(&v_i, &v_step)?)?;
        if rt::contains(&rt::g(n::G_CONTRAST), &v_word)? {
            return Ok(V::Bool(false));
        }
        if (rt::contains(&rt::g(n::G_NOTHING_AT_ALL), &v_word)? || (rt::eq_str(&v_word, "one") && rt::ge(&rt::sub(&rt::sub(&v_i, &v_step)?, &V::Int(1))?, &V::Int(0))? && rt::eq_str(&rt::index(&v_words, &rt::sub(&rt::sub(&v_i, &v_step)?, &V::Int(1))?)?, "no"))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__no_such_thing_before: rt::Sig = rt::Sig { name: "_no_such_thing_before", params: &["words", "i"], positional: 2, vararg: false, kwarg: false };

/// A number that changes when the line changes.
///
/// `_choose` adds up letter values, which two lines of the same length can share: the four
/// outcome pools are all about the same length, so a sum gave several threads the same sentence.
pub fn _mixed_seed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_value = V::Undef;
    let mut v_char = V::Undef;
    v_value = V::Int(7);
    'l70: for x68 in rt::iter(&rt::str(&{ let o69 = v_text.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 21 /*  */).clone() } }))? {
        v_char = x68;
        v_value = rt::rem(&rt::add(&rt::mul(&v_value, &V::Int(31))?, &rt::b(B::ord, &[v_char.clone()], &[])?)?, &V::Int(1000003))?;
    }
    return Ok(v_value.clone());
}
static SIG__mixed_seed: rt::Sig = rt::Sig { name: "_mixed_seed", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool minus the lines that tell the person how they feel, unless they said it.
pub fn _only_what_the_line_gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_line = V::Undef;
    let mut v_asserts = V::Undef;
    let mut v_sentence = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_FEELING_IN_THE_LINE), "search", &[{ let o71 = v_clean.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 21 /*  */).clone() } }], &[])?) {
        return Ok(v_pool.clone());
    }
    v_kept = V::list(vec![]);
    'l73: for x72 in rt::iter(&v_pool)? {
        v_line = x72;
        v_asserts = V::Bool(false);
        'l75: for x74 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 40 /* (?<=[.!?])\\s+ */).clone(), v_line.clone()], &[])?)? {
            v_sentence = x74;
            if rt::truthy(&rt::method(&rt::method(&v_sentence, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 0 /* ? */).clone()], &[])?) {
                continue 'l75;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_SAYS_A_FEELING), "search", &[v_sentence.clone()], &[])?) {
                v_asserts = V::Bool(true);
                break 'l75;
            }
        }
        if !rt::truthy(&v_asserts) {
            let _ = rt::method(&v_kept, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok({ let o76 = rt::b(B::tuple, &[v_kept.clone()], &[])?; if rt::truthy(&o76) { o76 } else { v_pool.clone() } });
}
static SIG__only_what_the_line_gives: rt::Sig = rt::Sig { name: "_only_what_the_line_gives", params: &["pool", "clean"], positional: 2, vararg: false, kwarg: false };

/// One option, varied by the line itself and never the reply just given.
///
/// A pool as short as NEUTRAL's three lines cannot keep the five-reply promise: once all three
/// are in the window nothing is fresh, and restoring the whole pool brings back the line just
/// used - "stacked up with emails" straight after "back to school", two of the same kind of
/// reply in a row, which reads like the bot stopped listening. So the wide window holds while
/// it can, and what is never repeated is the reply just given.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_seed_text = a[3].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_last = V::Undef;
    let mut v_seed = V::Undef;
    v_turns = { let o77 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o77) { o77 } else { V::list(vec![]) } };
    v_recent = V::list({ let mut l78: Vec<V> = Vec::new();
    for x79 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
    let v_t = x79;
    if !rt::truthy(&rt::get(&v_t, rt::k(K + 42 /* bot */))?) { continue; }
    l78.push(rt::get(&v_t, rt::k(K + 42 /* bot */))?);
    }
l78 });
    v_fresh = V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&v_options)? {
    let v_o = x81;
    if !!rt::contains(&v_recent, &v_o)? { continue; }
    l80.push(v_o.clone());
    }
l80 });
    if !rt::truthy(&v_fresh) {
        v_last = if rt::truthy(&v_recent) { rt::index(&v_recent, &V::Int(-1))? } else { V::None };
        v_fresh = { let o82 = V::list({ let mut l83: Vec<V> = Vec::new();
        for x84 in rt::iter(&v_options)? {
        let v_o = x84;
        if !!rt::eq(&v_o, &v_last) { continue; }
        l83.push(v_o.clone());
        }
l83 }); if rt::truthy(&o82) { o82 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    }
    if !rt::truthy(&v_fresh) {
        return Ok(V::None);
    }
    if rt::is_none(&v_seed_text) {
        v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l85: Vec<V> = Vec::new();
        for x86 in rt::iter(&v_clean)? {
        let v_c = x86;
        l85.push(rt::b(B::ord, &[v_c.clone()], &[])?);
        }
l85 })], &[])?)?;
    } else {
        v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &self::_mixed_seed(&[v_seed_text.clone()])?)?;
    }
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["options", "memory", "clean", "seed_text"], positional: 4, vararg: false, kwarg: false };

/// The one birthday this line gave a figure for, from the people the store now holds.
///
/// The store keeps a birthday still to come beside the age the person is ("my mum is 72 and she
/// is 73 next month" is 72 now, 73 next month), so the figure and the day are both there to say
/// back. Only the entry whose number and day are in this line counts, so an age filed turns ago
/// cannot take over a line about somebody else, and only one entry: two birthdays in one line is
/// not one thing to name.
pub fn _a_birthday_still_to_come(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_met = V::Undef;
    let mut v_one = V::Undef;
    let mut v_age = V::Undef;
    let mut v_when = V::Undef;
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&{ let o87 = v_clean.clone(); if rt::truthy(&o87) { o87 } else { rt::k(K + 21 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_met = V::list(vec![]);
    'l90: for x88 in rt::iter(&{ let o89 = rt::get(&v_memory, rt::k(K + 43 /* others */))?; if rt::truthy(&o89) { o89 } else { V::list(vec![]) } })? {
        v_one = x88;
        if (!rt::isa(&v_one, &[B::dict]) || rt::truthy(&rt::get(&v_one, rt::k(K + 44 /* pronoun */))?) || !rt::truthy(&rt::get(&v_one, rt::k(K + 45 /* who */))?)) {
            continue 'l90;
        }
        let p91_0 = rt::get(&v_one, rt::k(K + 46 /* to_come */))?;
        let p91_1 = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o92 = rt::get(&v_one, rt::k(K + 41 /* turns */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
        v_age = p91_0;
        v_when = p91_1;
        if (!rt::isa(&v_age, &[B::int]) || !rt::truthy(&v_when)) {
            continue 'l90;
        }
        if (!rt::contains(&v_said, &rt::str(&v_age))? || !rt::contains(&v_said, &v_when)?) {
            continue 'l90;
        }
        let _ = rt::method(&v_met, "append", &[v_one.clone()], &[])?;
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_met)?), &V::Int(1)) { rt::index(&v_met, &V::Int(0))? } else { V::None });
}
static SIG__a_birthday_still_to_come: rt::Sig = rt::Sig { name: "_a_birthday_still_to_come", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool above with the person, the figure and the day filled in.
pub fn _the_birthday_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_birthday = a[0].clone();
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_who = rt::lower(&rt::str(&{ let o93 = rt::get(&v_birthday, rt::k(K + 45 /* who */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 21 /*  */).clone() } }))?;
    if (rt::truthy(&v_who) && !rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 47).clone()], &[])?)) {
        v_who = rt::add(rt::k(K + 48 /* your  */), &v_who)?;
    }
    v_age = rt::str(&rt::get(&v_birthday, rt::k(K + 46 /* to_come */))?);
    v_when = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o94 = rt::get(&v_birthday, rt::k(K + 41 /* turns */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?;
    v_said = V::list(vec![]);
    'l96: for x95 in rt::iter(&rt::g(n::G_A_BIRTHDAY_STILL_TO_COME))? {
        v_line = x95;
        v_line = rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 49 /* {who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 50 /* {age} */).clone(), v_age.clone()], &[])?, "replace", &[rt::k(K + 51 /* {when} */).clone(), v_when.clone()], &[])?;
        let _ = rt::method(&v_said, "append", &[rt::add(&rt::method(&rt::slice(&v_line, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_line, &V::Int(1), &V::None, &V::None)?)?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_said.clone()], &[])?);
}
static SIG__the_birthday_said_back: rt::Sig = rt::Sig { name: "_the_birthday_said_back", params: &["birthday"], positional: 1, vararg: false, kwarg: false };

/// True when the thread, not the line, belongs to somebody else's day.
///
/// `the baby is 8 months and still not sleeping through` / `weve tried a bedtime routine`: the
/// second line names nobody, so the words on the line cannot see the baby, and the method for
/// an adult's day ("give it a fixed slot - what are you not getting to?") answers nothing in
/// that thread. The line before it is the whole of the test, and it is read for the same words
/// the line itself is read for - no module has to have answered it, because a chat line naming
/// a puppy is as much a puppy thread as a knowledge line naming one.
///
/// A death is the exception, and it is the reason this is not just a word check: `my dog died
/// last night` then `help me get organised` is a person arranging their own day while grieving,
/// and a dog that has died has no routine to protect.
pub fn _somebody_elses_day_in_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_said_words = V::Undef;
    v_turns = rt::slice(&V::list({ let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(&{ let o99 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o99) { o99 } else { V::list(vec![]) } })? {
    let v_t = x98;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l97.push(v_t.clone());
    }
l97 }), &V::Int(-1), &V::None, &V::None)?;
    'l101: for x100 in rt::iter(&v_turns)? {
        v_turn = x100;
        v_said = rt::lower(&rt::str(&{ let o102 = rt::get(&v_turn, rt::k(K + 52 /* user */))?; if rt::truthy(&o102) { o102 } else { rt::k(K + 21 /*  */).clone() } }))?;
        if ({ let mut r103 = false;
        'g103: for x104 in rt::iter(&rt::g(n::G__NO_DAY_OF_THEIR_OWN))? {
        let v_word = x104;
        if rt::contains(&v_said, &v_word)? { r103 = true; break 'g103; }
        }
r103 } || rt::truthy(&rt::method(&rt::g(n::G_loss), "reads_as_loss", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
        v_said_words = V::set({ let mut t105 = rt::Set::default();
        for x106 in rt::iter(&rt::split(&v_said)?)? {
        let v_w = x106;
        let y105 = rt::method(&v_w, "strip", &[rt::k(K + 53 /* .,!?;:'\"() */).clone()], &[])?;
        rt::set_put(&mut t105, y105)?;
        }
t105 });
        if (rt::meets(&v_said_words, &rt::g(n::G_ROUTINE_NOT))? || rt::truthy(&rt::method(&rt::g(n::G__ROUTINE_NOT_SHAPE), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__somebody_elses_day_in_thread: rt::Sig = rt::Sig { name: "_somebody_elses_day_in_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the person's own last line or two put a list of things on the table.
///
/// Only their lines: the bot's last reply is not evidence of a list, because the cards that are
/// not about lists at all ("ring a crisis line now", "here is one about a parrot") would pass
/// for one and the size-of-the-list pool would answer them.
pub fn _the_person_named_a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::slice(&V::list({ let mut l107: Vec<V> = Vec::new();
    for x108 in rt::iter(&{ let o109 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o109) { o109 } else { V::list(vec![]) } })? {
    let v_t = x108;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l107.push(v_t.clone());
    }
l107 }), &V::Int(-2), &V::None, &V::None)?;
    return Ok(V::Bool({ let mut r110 = false;
    'g110: for x111 in rt::iter(&v_turns)? {
    let v_turn = x111;
    if rt::truthy(&rt::method(&rt::g(n::G_A_LIST_ON_THE_TABLE), "search", &[rt::lower(&rt::str(&{ let o112 = rt::get(&v_turn, rt::k(K + 52 /* user */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?) { r110 = true; break 'g110; }
    }
r110 }));
}
static SIG__the_person_named_a_list: rt::Sig = rt::Sig { name: "_the_person_named_a_list", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool for a line about the shape of the speaker's day, or None if it is not one.
pub fn _routine_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    v_words = rt::b(B::set, &[v_words.clone()], &[])?;
    if (!rt::is_none(&v_memory) && rt::truthy(&rt::method(&rt::g(n::G_stuck_line), "the_advice_was_to_get_seen", &[v_memory.clone()], &[])?) && ({ let mut r113 = false;
    'g113: for x114 in rt::iter(&rt::g(n::G_TOO_MUCH_PHRASES))? {
    let v_phrase = x114;
    if rt::contains(&v_clean, &v_phrase)? { r113 = true; break 'g113; }
    }
r113 } || rt::meets(&v_words, &rt::const_set(rt::k(K + 54), true))?)) {
        return Ok(rt::getattr(&rt::g(n::G_stuck_line), "URGENT_ALREADY_GIVEN")?);
    }
    if { let mut r115 = false;
    'g115: for x116 in rt::iter(&rt::g(n::G_TOO_MUCH_PHRASES))? {
    let v_phrase = x116;
    if !!rt::contains(&rt::g(n::G__START_ASK), &v_phrase)? { continue; }
    if rt::contains(&v_clean, &v_phrase)? { r115 = true; break 'g115; }
    }
r115 } {
        return Ok(rt::g(n::G_TOO_MUCH));
    }
    if (rt::truthy(&crate::compose::fallback::_money_decision(&[v_clean.clone()])?) && rt::meets(&v_words, &rt::g(n::G_BEHIND_ON_MONEY))?) {
        return Ok(rt::g(n::G_UNKNOWN_MONEY));
    }
    if { let mut r117 = false;
    'g117: for x118 in rt::iter(&rt::method(&rt::g(n::G__UNDERTAKING), "findall", &[v_clean.clone()], &[])?)? {
    let v_word = x118;
    if !rt::contains(&rt::g(n::G__DAY_WORDS), &v_word)? { r117 = true; break 'g117; }
    }
r117 } {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_ROUTINE_NOT))? || rt::truthy(&rt::method(&rt::g(n::G__ROUTINE_NOT_SHAPE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_memory) && rt::truthy(&self::_somebody_elses_day_in_thread(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if { let mut r119 = false;
    'g119: for x120 in rt::iter(&rt::g(n::G_ROUTINE_PHRASES))? {
    let v_phrase = x120;
    if rt::contains(&v_clean, &v_phrase)? { r119 = true; break 'g119; }
    }
r119 } {
        return Ok(rt::g(n::G_ROUTINE));
    }
    if rt::meets(&v_words, &rt::g(n::G_ROUTINE_WORDS))? {
        return Ok(if rt::meets(&v_words, &rt::const_set(rt::k(K + 54), true))? { rt::g(n::G_TOO_MUCH) } else { rt::g(n::G_ROUTINE) });
    }
    if { let mut r121 = false;
    'g121: for x122 in rt::iter(&rt::g(n::G__START_ASK))? {
    let v_phrase = x122;
    if rt::contains(&v_clean, &v_phrase)? { r121 = true; break 'g121; }
    }
r121 } {
        return Ok(if rt::truthy(&self::_the_person_named_a_list(&[v_memory.clone()])?) { rt::g(n::G_TOO_MUCH) } else { V::None });
    }
    return Ok(V::None);
}
static SIG__routine_pool: rt::Sig = rt::Sig { name: "_routine_pool", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks the bot for something: an imperative, or an ask for options.
pub fn _asks_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_norm = V::Undef;
    if rt::meets(&rt::b(B::set, &[{ let o123 = rt::get(&v_understood, rt::k(K + 56 /* asks */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 55).clone() } }], &[])?, &rt::const_set(rt::k(K + 57), true))? {
        return Ok(V::Bool(true));
    }
    v_norm = { let o124 = rt::get(&v_understood, rt::k(K + 58 /* norm */))?; if rt::truthy(&o124) { o124 } else { V::list(vec![]) } };
    return Ok(V::Bool((rt::truthy(&v_norm) && rt::contains(&rt::g(n::G_IMPERATIVE), &rt::index(&v_norm, &V::Int(0))?)?)));
}
static SIG__asks_the_bot: rt::Sig = rt::Sig { name: "_asks_the_bot", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The words of a line the way `_mood` wants them: lowercase, no punctuation.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::tuple, &[rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o125 = v_text.clone(); if rt::truthy(&o125) { o125 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a cue reads the typed line or the same line with its words put right.
///
/// "me n my gf r arguin a lot" is the same line as "my girlfriend and i keep arguing a lot",
/// and the reading has already repaired it (bot/understanding's `plain`): the cue "arguing" is
/// in what the person said even though they typed "arguin". Every pool in this file tests the
/// typed line first, so a line that reads with no repair is untouched; the repaired line is
/// only ever a second try, never a replacement.
pub fn _reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pred = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_lower = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_ask = V::Undef;
    v_ask = { static SIG: rt::Sig = rt::Sig { name: "ask", params: &["text"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_lower = v_lower.clone(); let v_memory = v_memory.clone(); let v_pred = v_pred.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(if !rt::is_none(&v_memory) { rt::call(&v_pred.clone(), &[if rt::truthy(&v_lower) { rt::lower(&v_text)? } else { v_text.clone() }, v_memory.clone()], &[])? } else { rt::call(&v_pred.clone(), &[if rt::truthy(&v_lower) { rt::lower(&v_text)? } else { v_text.clone() }], &[])? });
}) };
    if rt::truthy(&rt::call(&v_ask.clone(), &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_clean)) {
        return Ok(V::Bool(rt::truthy(&rt::call(&v_ask.clone(), &[v_repaired.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__reads: rt::Sig = rt::Sig { name: "_reads", params: &["pred", "clean", "repaired", "lower", "memory"], positional: 5, vararg: false, kwarg: false };

/// The ask a correction points at ("no i meant <this>" -> "<this>"), or the empty string.
pub fn _restated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_focus = V::Undef;
    if !rt::eq_str(&rt::get(&v_understood, rt::k(K + 61 /* intent */))?, "correction") {
        return Ok(rt::k(K + 21 /*  */).clone());
    }
    v_focus = rt::strip(&rt::method(rt::k(K + 16 /*   */), "join", &[{ let o126 = rt::get(&v_understood, rt::k(K + 62 /* focus */))?; if rt::truthy(&o126) { o126 } else { V::list(vec![]) } }], &[])?)?;
    v_focus = rt::method(&rt::method(&rt::g(n::G_FRAME_PREFIX), "sub", &[rt::k(K + 21 /*  */).clone(), v_focus.clone()], &[])?, "strip", &[rt::k(K + 63 /*  ,.!? */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_focus)?)?), &V::Int(2))? {
        return Ok(rt::k(K + 21 /*  */).clone());
    }
    if { let mut r127 = true;
    'g127: for x128 in rt::iter(&rt::split(&v_focus)?)? {
    let v_word = x128;
    if !rt::contains(&rt::g(n::G_FRAME_WORDS), &rt::lower(&v_word)?)? { r127 = false; break 'g127; }
    }
r127 } {
        return Ok(rt::k(K + 21 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ASK_SHAPE), "search", &[rt::lower(&v_focus)?], &[])?) {
        return Ok(rt::k(K + 21 /*  */).clone());
    }
    return Ok(v_focus.clone());
}
static SIG__restated: rt::Sig = rt::Sig { name: "_restated", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pointed-at ask answered from the thread, or None when it has only a punt in it.
pub fn _answers_the_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_restated = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_sub = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_reply = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "verdict")?;
    v_sub = rt::b(B::dict, &[v_memory.clone()], &[])?;
    let w131 = rt::b(B::dict, &[{ let o130 = rt::get(&v_memory, rt::k(K + 64 /* compose */))?; if rt::truthy(&o130) { o130 } else { V::dict(rt::Dict::default()) } }], &[])?;
    rt::set_index(&v_sub, rt::k(K + 64 /* compose */), w131)?;
    let w132 = rt::call(&rt::g(n::G_understand), &[v_restated.clone(), v_memory.clone()], &[])?;
    rt::set_index(&v_sub, rt::k(K + 65 /* understood */), w132)?;
    let w133 = V::Bool(true);
    rt::set_index(&v_sub, rt::k(K + 66 /* correction_answered */), w133)?;
    'l135: for x134 in rt::iter(&V::tuple(vec![rt::g(crate::compose::verdict::n::G_next_step), rt::g(crate::compose::verdict::n::G_reply_for), rt::g(n::G_reply_for)]))? {
        v_pool = x134;
        v_reply = rt::call(&v_pool.clone(), &[v_restated.clone(), v_sub.clone()], &[])?;
        if (rt::truthy(&v_reply) && !{ let mut r136 = false;
        'g136: for x137 in rt::iter(&rt::g(n::G_PUNT))? {
        let v_punt = x137;
        if rt::contains(&rt::lower(&v_reply)?, &v_punt)? { r136 = true; break 'g136; }
        }
r136 }) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__answers_the_correction: rt::Sig = rt::Sig { name: "_answers_the_correction", params: &["restated", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is a result they almost had ("i almost got the job", "i nearly won").
pub fn _a_near_miss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NEAR_MISS), "search", &[rt::str(&{ let o138 = v_clean.clone(); if rt::truthy(&o138) { o138 } else { rt::k(K + 21 /*  */).clone() } })], &[])?)));
}
static SIG__a_near_miss: rt::Sig = rt::Sig { name: "_a_near_miss", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the state the line names belongs to a thing of the person's, not to the person.
///
/// "my lawn looks sad" is a report about a lawn; "im sad" is a person's own state, "my mum is sad"
/// is somebody else's, and "the weather is grim" is the day rather than a thing that can be seen
/// to. The shared reading in memory already says whose the state is (state_owner), so the composer
/// asks it rather than re-reading the line.
pub fn _a_things_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_text = V::Undef;
    v_understood = { let o140 = rt::get(&{ let o142 = v_memory.clone(); if rt::truthy(&o142) { o142 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* understood */))?; if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o143 = v_clean.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 21 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 68 /* state_owner */))?, "thing") && rt::truthy(&rt::method(&rt::g(n::G_OWN_THING), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_MOOD), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_things_state: rt::Sig = rt::Sig { name: "_a_things_state", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot has said anything this chat for a line to be putting right.
pub fn _a_chat_to_correct(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 41 /* turns */))? } else { V::None };
    'l146: for x144 in rt::iter(&{ let o145 = v_turns.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 55).clone() } })? {
        v_turn = x144;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o147 = rt::get(&v_turn, rt::k(K + 42 /* bot */))?; if rt::truthy(&o147) { o147 } else { rt::k(K + 21 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_chat_to_correct: rt::Sig = rt::Sig { name: "_a_chat_to_correct", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line opens by correcting something and is not then asking a question.
///
/// "no it was my idea not the kids" is the person putting the bot right about who had the idea.
/// Three things keep it to that. The chat has to be under way, because a correction is a reply to
/// something said here and "no onions in it" as the opening line is somebody telling the bot what
/// they are cooking. The line must not go on to ask anything ("no what about the other one"). And
/// the rest of it has to say a thing rather than name one: a verb, or the thing behind its own
/// article. A correction with nothing on the end of it ("no", "no that's not it") is the
/// withdrawal pool's, and "no heating since friday" is the sentence.
pub fn _takes_something_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_body = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::str(&{ let o148 = v_clean.clone(); if rt::truthy(&o148) { o148 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))? || !rt::truthy(&rt::method(&rt::g(n::G_TAKING_SOMETHING_BACK), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_a_chat_to_correct(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_body = rt::method(&rt::method(&rt::g(n::G_THE_OPENER), "sub", &[rt::k(K + 21 /*  */).clone(), v_text.clone()], &[("count", V::Int(1))])?, "strip", &[rt::k(K + 69 /*  ,.;:- */).clone()], &[])?;
    if (rt::truthy(&v_body) && rt::truthy(&rt::method(&rt::g(n::G_TAKING_SOMETHING_BACK), "match", &[v_body.clone()], &[])?)) {
        v_body = rt::method(&rt::g(n::G_THE_OPENER), "sub", &[rt::k(K + 21 /*  */).clone(), rt::method(&rt::g(n::G_TAKING_SOMETHING_BACK), "sub", &[rt::k(K + 21 /*  */).clone(), v_body.clone()], &[("count", V::Int(1))])?], &[("count", V::Int(1))])?;
    }
    if (rt::lt(&V::int(rt::len(&rt::split(&v_body)?)?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(n::G_ASKS_AFTER_THE_OPENER), "match", &[v_body.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SAYS_A_THING), "search", &[v_body.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_THING_ITSELF), "match", &[v_body.clone()], &[])?))));
}
static SIG__takes_something_back: rt::Sig = rt::Sig { name: "_takes_something_back", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The speaker's own lateness, stated and not asked about - the one line the pool is for.
///
/// Read off the typed line first, then off the reading's `norm_text` when that found nothing:
/// chat-speak is written the way people type it, and the reader has already put it back into
/// words (`gona` -> "going to", `bot/understanding/normalize.py`). "im gona be late for work"
/// is the same report as "im gonna be late for work", and the pool that read only the typed
/// words answered a person rushing out of the door with the neutral nod.
pub fn _a_lateness_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_normalised = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_between = V::Undef;
    let mut v_after = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 0 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LATE_ASKS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LATE_NOT_A_TIME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::eq_str(&self::_mood(&[rt::call(&rt::g(n::G__words), &[v_clean.clone()], &[])?, v_clean.clone()])?, "neutral") {
        return Ok(V::Bool(false));
    }
    v_read = v_clean.clone();
    v_hit = rt::method(&rt::g(n::G_LATE_NOW), "search", &[v_read.clone()], &[])?;
    if (rt::is_none(&v_hit) && rt::truthy(&v_normalised)) {
        v_read = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::method(&v_normalised, "replace", &[rt::k(K + 70 /*  |  */).clone(), rt::k(K + 16 /*   */).clone()], &[])?)?], &[])?;
        v_hit = rt::method(&rt::g(n::G_LATE_NOW), "search", &[v_read.clone()], &[])?;
    }
    if rt::is_none(&v_hit) {
        return Ok(V::Bool(false));
    }
    v_between = { let o149 = rt::method(&v_hit, "group", &[V::Int(1)], &[])?; if rt::truthy(&o149) { o149 } else { rt::k(K + 21 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G_LATE_NOT_IT), "search", &[v_between.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&{ let o150 = rt::method(&v_hit, "group", &[V::Int(0)], &[])?; if rt::truthy(&o150) { o150 } else { rt::k(K + 21 /*  */).clone() } }, "endswith", &[rt::k(K + 71 /* behind */).clone()], &[])?) {
        v_after = rt::slice(&v_read, &rt::method(&v_hit, "end", &[], &[])?, &V::None, &V::None)?;
        if { let mut r151 = false;
        'g151: for x152 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z']+ */).clone(), v_after.clone()], &[])?)? {
        let v_word = x152;
        if rt::contains(&rt::getattr(&rt::g(n::G_loss), "SELF_NOUNS")?, &v_word)? { r151 = true; break 'g151; }
        }
r151 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_lateness_report: rt::Sig = rt::Sig { name: "_a_lateness_report", params: &["clean", "normalised"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that says somebody the person loves has been hurt, or None.
pub fn _somebody_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 56 /* asks */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_HURT_SOMEBODY), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HURT_DEATH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_HURT_EVENT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HURT_ON_THE_SPEAKER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HURT_BUT_FINE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HURT_FIGURE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_who = rt::b(B::re_sub, &[rt::k(K + 72 /* ^(?:my|our)\\b */).clone(), rt::k(K + 73 /* your */).clone(), rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?;
    return Ok(self::_choose(&[V::tuple({ let mut l153: Vec<V> = Vec::new();
    for x154 in rt::iter(&rt::g(n::G_SOMEBODY_HURT))? {
    let v_line = x154;
    l153.push(rt::method(&v_line, "format", &[], &[("who", v_who.clone())])?);
    }
l153 }), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__somebody_hurt: rt::Sig = rt::Sig { name: "_somebody_hurt", params: &["clean", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// True when the line says one of the person's own days went badly, and nothing else.
pub fn _a_low_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&rt::get(&{ let o156 = v_understood.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 75 /* kind */))?, "question") {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LOW_DAY_NOT_MINE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_clean, rt::k(K + 76 /* , */))? || rt::contains(&v_clean, rt::k(K + 77 /*  because  */))? || rt::contains(&v_clean, rt::k(K + 78 /*  cos  */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_LOW_DAY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_LOW_DAY_MINE), "match", &[v_clean.clone()], &[])?))));
}
static SIG__a_low_day: rt::Sig = rt::Sig { name: "_a_low_day", params: &["clean", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many of their own people the whole line says they love: 0, 1 or 2 (two or more).
pub fn _loves_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    if rt::contains(&{ let o157 = v_clean.clone(); if rt::truthy(&o157) { o157 } else { rt::k(K + 21 /*  */).clone() } }, rt::k(K + 0 /* ? */))? {
        return Ok(V::Int(0));
    }
    v_text = rt::strip(&{ let o158 = v_clean.clone(); if rt::truthy(&o158) { o158 } else { rt::k(K + 21 /*  */).clone() } })?;
    if (rt::contains(&rt::add(&rt::add(rt::k(K + 16 /*   */), &v_text)?, rt::k(K + 16 /*   */))?, rt::k(K + 1 /*  but  */))? || rt::contains(&rt::add(&rt::add(rt::k(K + 16 /*   */), &v_text)?, rt::k(K + 16 /*   */))?, rt::k(K + 79 /*  though  */))?) {
        return Ok(V::Int(0));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOVES_A_GROUP), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LOVES_PEOPLE), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Int(2));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LOVES_SOMEONE), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Int(1));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOVE_START), "match", &[v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 80).clone(), v_text.clone()], &[])?)) {
        return Ok(V::Int(1));
    }
    return Ok(V::Int(0));
}
static SIG__loves_people: rt::Sig = rt::Sig { name: "_loves_people", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is the person saying they love someone of their own.
pub fn _loves_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::_loves_people(&[v_clean.clone()])?)));
}
static SIG__loves_someone: rt::Sig = rt::Sig { name: "_loves_someone", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool with the time worked into the lines, so the reply names it back.
pub fn _the_clock_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_at = a[0].clone();
    v_at = rt::strip(&{ let o159 = v_at.clone(); if rt::truthy(&o159) { o159 } else { rt::k(K + 21 /*  */).clone() } })?;
    if !rt::truthy(&v_at) {
        return Ok(rt::g(n::G_AT_THE_CLOCK));
    }
    return Ok(V::tuple({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&rt::g(n::G_AT_THE_CLOCK))? {
    let v_line = x161;
    l160.push(rt::method(&v_line, "format", &[], &[("at", v_at.clone()), ("At", rt::add(&rt::method(&rt::slice(&v_at, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_at, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
l160 }));
}
static SIG__the_clock_pool: rt::Sig = rt::Sig { name: "_the_clock_pool", params: &["at"], positional: 1, vararg: false, kwarg: false };

/// The clock time in the line, as the person said it, with its match.
///
/// A time said with the little word in front of it ("by 7.45", "for 6am") and a time said in
/// front of the thing that leaves ("catch the 7.15 train") are the same morning, and both have
/// to be quoted back the way they were given, minutes and all.
pub fn _the_time_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok({ let o162 = rt::method(&rt::g(n::G_A_TIME_SAID), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o162) { o162 } else { rt::method(&rt::g(n::G_CLOCK_THE_DEPARTURE), "search", &[v_clean.clone()], &[])? } });
}
static SIG__the_time_said: rt::Sig = rt::Sig { name: "_the_time_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line puts a clock time on somebody having to be somewhere.
pub fn _the_morning_has_a_clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 0 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_CLOCK_ASKED), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CLOCK_NOT_THIS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CLOCK_SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CLOCK_ABOUT_THE_JOB), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::_the_time_said(&[v_clean.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH), "match", &[rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CLOCK_SHAPE), "search", &[v_clean.clone()], &[])?) || rt::is(&rt::getattr(&v_said, "re")?, &rt::g(n::G_CLOCK_THE_DEPARTURE)))));
}
static SIG__the_morning_has_a_clock: rt::Sig = rt::Sig { name: "_the_morning_has_a_clock", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// One short reply that fits the kind of line, never repeating the last few.
///
/// `verdict=False` is for a caller asking what the composer would say about a line *as a thing*
/// rather than as this turn: the memory store asks it that way (`bot/memory/cause.py`,
/// `_the_bot_would_only_shrug`) to find out whether the words on their own already have an
/// answer, and the verdict pool is the answer to the turn, not to the words. Left in, "im so
/// tired" then "thats annoying" made the store think the composer had answered and stand down,
/// and the pool's line then lost the turn to chat's - the store's own line about that tiredness
/// is the better answer and the one it gave on main (gray-cypress on #5479).
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_verdict = a[2].clone();
    let mut v_alone = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    if (rt::truthy(&v_verdict) && rt::isa(&v_memory, &[B::dict])) {
        v_alone = { let o163 = rt::method(&rt::g(n::G_ack), "a_person_named_alone", &[crate::compose::fallback::_matchable(&[v_text.clone()])?, v_memory.clone()], &[])?; if rt::truthy(&o163) { o163 } else { rt::method(&rt::g(n::G_ack), "a_person_pointed_at", &[crate::compose::fallback::_matchable(&[v_text.clone()])?, v_memory.clone()], &[])? } };
        if rt::truthy(&v_alone) {
            return Ok(v_alone.clone());
        }
    }
    v_said = self::_reply_for(&[v_text.clone(), v_memory.clone(), V::None, v_verdict.clone()])?;
    if (rt::truthy(&v_verdict) && rt::truthy(&v_said) && rt::truthy(&rt::call(&rt::g(n::G_is_a_hedge), &[v_said.clone()], &[])?)) {
        v_clean = crate::compose::fallback::_matchable(&[v_text.clone()])?;
        v_pool = crate::compose::fallback::_a_verdict_on_their_plan(&[v_clean.clone(), v_memory.clone(), V::Bool(true)])?;
        if rt::truthy(&v_pool) {
            return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::truthy(&v_verdict) && rt::truthy(&v_said)) {
        let _ = rt::import_from(crate::compose::ID, "fallback")?;
        if (rt::truthy(&crate::compose::fallback::nothing_said_yet(&[v_memory.clone()])?) && rt::truthy(&crate::compose::fallback::brings_nothing_of_its_own(&[v_text.clone()])?) && rt::truthy(&crate::compose::fallback::assumes_an_earlier_turn(&[v_said.clone()])?)) {
            return Ok(self::_choose(&[rt::g(crate::compose::fallback::n::G_NOTHING_SAID_YET), v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
        }
    }
    return Ok(v_said.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory", "verdict"], positional: 3, vararg: false, kwarg: false };

/// True when the things to choose between were named in the last turn or two.
pub fn _options_already_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::slice(&V::list({ let mut l164: Vec<V> = Vec::new();
    for x165 in rt::iter(&{ let o166 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o166) { o166 } else { V::list(vec![]) } })? {
    let v_t = x165;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l164.push(v_t.clone());
    }
l164 }), &V::Int(-2), &V::None, &V::None)?;
    'l168: for x167 in rt::iter(&v_turns)? {
        v_turn = x167;
        v_said = rt::str(&{ let o169 = rt::get(&v_turn, rt::k(K + 42 /* bot */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 21 /*  */).clone() } });
        v_asked = rt::str(&{ let o170 = rt::get(&v_turn, rt::k(K + 52 /* user */))?; if rt::truthy(&o170) { o170 } else { rt::k(K + 21 /*  */).clone() } });
        if (rt::truthy(&V::int(rt::len(&rt::method(&rt::g(n::G_OPTION_ON_THE_TABLE), "findall", &[rt::lower(&v_said)?], &[])?)?)) || rt::contains(&rt::lower(&v_asked)?, rt::k(K + 81 /*  or  */))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__options_already_up: rt::Sig = rt::Sig { name: "_options_already_up", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool a cue picks out of the typed line, or out of the same line with its words put
/// right, or None.
///
/// `_reads` is the same idea for a cue that only says yes or no. The pools that pick a reply out
/// of a line need the pool itself back, and they were handed the typed line alone: "im ment to be
/// goin to a weddin nxt week" was answered "I'm listening - say more if it helps" while the same
/// line spelled properly got "Something to look forward to, then", because "next week" is a
/// spelling the reading puts right and the pool never saw the mended line. As in `_reads`, the
/// typed line is asked first, so a line that needs no repair is untouched.
pub fn _reads_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pred = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_found = V::Undef;
    v_found = if rt::is_none(&v_memory) { rt::call(&v_pred.clone(), &[v_clean.clone()], &[])? } else { rt::call(&v_pred.clone(), &[v_clean.clone(), v_memory.clone()], &[])? };
    if (rt::truthy(&v_found) || !rt::truthy(&v_repaired) || rt::eq(&v_repaired, &v_clean)) {
        return Ok(v_found.clone());
    }
    return Ok(if rt::is_none(&v_memory) { rt::call(&v_pred.clone(), &[v_repaired.clone()], &[])? } else { rt::call(&v_pred.clone(), &[v_repaired.clone(), v_memory.clone()], &[])? });
}
static SIG__reads_value: rt::Sig = rt::Sig { name: "_reads_value", params: &["pred", "clean", "repaired", "memory"], positional: 4, vararg: false, kwarg: false };

/// The date, said plainly, in a thread where the last real answer was an emergency.
pub fn _a_countdown_in_a_care_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_count = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "in_a_safety_thread")?;
    if !rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o172 = v_repaired.clone(); if rt::truthy(&o172) { o172 } else { { let o171 = v_clean.clone(); if rt::truthy(&o171) { o171 } else { rt::k(K + 21 /*  */).clone() } } } }))?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_COUNTDOWN_ASK), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_COUNTDOWN_TO), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::maths::ID, "solve")?;
    v_reading = { let mut d173 = rt::Dict::default();
rt::dict_put(&mut d173, rt::k(K + 82 /* clean */).clone(), v_said.clone())?;
rt::dict_put(&mut d173, rt::k(K + 83 /* words */).clone(), rt::split(&v_said)?)?;
rt::dict_put(&mut d173, rt::k(K + 75 /* kind */).clone(), rt::k(K + 74 /* question */).clone())?;
V::dict(d173) };
    v_count = crate::knowledge::maths::solve(&[v_said.clone(), v_reading.clone(), V::dict(rt::Dict::default())])?;
    if (!rt::isa(&v_count, &[B::str]) || !rt::truthy(&rt::strip(&v_count)?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_COUNTED), "match", &[rt::lower(&rt::strip(&v_count)?)?], &[])?) {
        return Ok(V::None);
    }
    v_count = rt::add(&rt::method(&rt::strip(&v_count)?, "rstrip", &[rt::k(K + 84 /* . */).clone()], &[])?, rt::k(K + 84 /* . */))?;
    return Ok(self::_choose(&[V::tuple({ let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&rt::g(n::G_COUNTDOWN_AFTER_CARE))? {
    let v_line = x176;
    l175.push(rt::method(&v_line, "format", &[], &[("count", v_count.clone())])?);
    }
l175 }), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__a_countdown_in_a_care_thread: rt::Sig = rt::Sig { name: "_a_countdown_in_a_care_thread", params: &["memory", "clean", "repaired", "understood"], positional: 4, vararg: false, kwarg: false };

/// The composer's reply to this turn (`reply_for`), with the reading already made.
pub fn _reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_verdict = a[3].clone();
    let mut v_state = V::Undef;
    let mut v_was_taste = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_after = V::Undef;
    let mut v_at_a_time = V::Undef;
    let mut v_hurt = V::Undef;
    let mut v_safety_ask = V::Undef;
    let mut v_returned = V::Undef;
    let mut v_drafted = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_tried_reply = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_doable = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_reaction = V::Undef;
    let mut v_again = V::Undef;
    let mut v_the_day = V::Undef;
    let mut v_view = V::Undef;
    let mut v_no_words = V::Undef;
    let mut v_asks_for_help = V::Undef;
    let mut v_opens_with_hello = V::Undef;
    let mut v_bye = V::Undef;
    let mut v_loved = V::Undef;
    let mut v_going_on = V::Undef;
    let mut v_restated = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_wondered = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_help_topic = V::Undef;
    let mut v_leaning = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_place_ask = V::Undef;
    let mut v_saying_ask = V::Undef;
    let mut v_about = V::Undef;
    let mut v_awkward = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_action = V::Undef;
    let mut v_asks_for_words = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_number = V::Undef;
    let mut v_cannot = V::Undef;
    let mut v_live = V::Undef;
    let mut v_own = V::Undef;
    let mut v_routine = V::Undef;
    let mut v_why_follow_up = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_ordered = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_invited = V::Undef;
    let mut v_limits = V::Undef;
    let mut v_axis = V::Undef;
    let mut v_part = V::Undef;
    let mut v_bound = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_handed = V::Undef;
    let mut v_body_lines = V::Undef;
    let mut v_cannot_see = V::Undef;
    let mut v_step = V::Undef;
    let mut v_unknown = V::Undef;
    let mut v_situation = V::Undef;
    let mut v_broken_into = V::Undef;
    let mut v_is_a_child = V::Undef;
    let mut v_has_happened = V::Undef;
    let mut v_tips = V::Undef;
    let mut v_free_time = V::Undef;
    let mut v_lost = V::Undef;
    let mut v_routed = V::Undef;
    let mut v_told = V::Undef;
    let mut v_mood = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_condition = V::Undef;
    let mut v_occasion = V::Undef;
    let mut v_ahead_pool = V::Undef;
    let mut v_birthday = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_arrived = V::Undef;
    let mut v_regretted = V::Undef;
    let mut v_idiom = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_promise = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_about_a_person = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_named_after = V::Undef;
    let mut v_summons = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_arranged = V::Undef;
    let mut v_reported = V::Undef;
    let mut v_together = V::Undef;
    let mut v_of_theirs = V::Undef;
    let mut v_got_ahead = V::Undef;
    let mut v_mooded = V::Undef;
    let mut v_wear = V::Undef;
    let mut v_disliked = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_landed = V::Undef;
    let mut v_named = V::Undef;
    let mut v_suggestion = V::Undef;
    let mut v_who = V::Undef;
    let mut v_care = V::Undef;
    let mut v_wrecked = V::Undef;
    let mut v_sum_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_positive = V::Undef;
    let mut v_one_thing = V::Undef;
    let mut v_narrowed = V::Undef;
    if rt::is_none(&v_understood) {
        v_understood = rt::get(&v_memory, rt::k(K + 65 /* understood */))?;
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = rt::call(&rt::g(n::G_understand), &[v_text.clone(), v_memory.clone()], &[])?;
    }
    v_state = rt::method(&v_memory, "setdefault", &[rt::k(K + 64 /* compose */).clone(), V::dict(rt::Dict::default())], &[])?;
    v_was_taste = V::Bool(rt::truthy(&rt::get(&v_state, rt::k(K + 85 /* taste */))?));
    let w178 = V::Bool(false);
    rt::set_index(&v_state, rt::k(K + 85 /* taste */), w178)?;
    v_kind = { let o179 = rt::get(&v_understood, rt::k(K + 75 /* kind */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 86 /* statement */).clone() } };
    v_words = { let o180 = rt::get(&v_understood, rt::k(K + 83 /* words */))?; if rt::truthy(&o180) { o180 } else { V::list(vec![]) } };
    v_clean = { let o181 = rt::get(&v_understood, rt::k(K + 82 /* clean */))?; if rt::truthy(&o181) { o181 } else { rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])? } };
    v_counted = self::_a_countdown_in_a_care_thread(&[v_memory.clone(), v_clean.clone(), v_text.clone(), v_understood.clone()])?;
    if rt::truthy(&v_counted) {
        return Ok(v_counted.clone());
    }
    v_after = crate::compose::fallback::_after_safety(&[v_memory.clone(), v_clean.clone(), v_understood.clone()])?;
    if rt::truthy(&v_after) {
        return Ok(v_after.clone());
    }
    let _ = rt::import_from(crate::compose::ID, "childwords")?;
    if rt::truthy(&crate::compose::childwords::asks_the_words_for_a_child(&[{ let o182 = v_text.clone(); if rt::truthy(&o182) { o182 } else { v_clean.clone() } }, v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(crate::compose::childwords::n::G_THE_WORDS_FOR_A_CHILD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    let _ = rt::import_from(crate::compose::ID, "talktime")?;
    v_at_a_time = crate::compose::talktime::answer_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_at_a_time) {
        return Ok(v_at_a_time.clone());
    }
    if rt::truthy(&crate::compose::morning_after::reads_as_a_morning_after(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(crate::compose::morning_after::n::G_A_MORNING_AFTER), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_hurt = self::_somebody_hurt(&[v_clean.clone(), v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_hurt) {
        return Ok(v_hurt.clone());
    }
    if !rt::truthy(&crate::compose::fallback::_a_care_thread_to_leave_alone(&[v_memory.clone()])?) {
        v_safety_ask = crate::compose::safetyask::reply_for(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_safety_ask) {
            return Ok(self::_choose(&[v_safety_ask.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HANDS_IT_BACK), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_options_already_up(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_HANDS_BACK), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_returned = crate::compose::fallback::reads_as_a_return(&[v_clean.clone()])?;
    if (!rt::is_none(&v_returned) && !rt::truthy(&crate::compose::fallback::_came_back(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?)) {
        if rt::truthy(&v_returned) {
            return Ok(rt::method(&self::_choose(&[rt::g(n::G_RETURNED_TO_A_THING), v_memory.clone(), v_clean.clone(), V::None])?, "format", &[], &[("thing", v_returned.clone())])?);
        }
        if !rt::truthy(&crate::compose::fallback::_a_chat_behind_it(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_RETURNED_TO_IT_FIRST), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_RETURNED_TO_IT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_drafted = crate::compose::fallback::_named_draft(&[v_memory.clone(), v_text.clone(), v_words.clone(), v_clean.clone()])?;
    if rt::truthy(&v_drafted) {
        return Ok(v_drafted.clone());
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 87 /* agreement */))?) {
        return Ok(self::_choose(&[rt::g(n::G_AGREEMENT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 88 /* tight_on_money */))?) {
        v_pool = rt::g(n::G_TIGHT_MONEY);
        if rt::truthy(&rt::get(&v_understood, rt::k(K + 89 /* amount_left */))?) {
            v_pool = V::tuple({ let mut l183: Vec<V> = Vec::new();
            for x184 in rt::iter(&v_pool)? {
            let v_line = x184;
            if !!rt::contains(&rt::lower(&v_line)?, rt::k(K + 90 /* what's left */))? { continue; }
            l183.push(v_line.clone());
            }
l183 });
        }
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::a_continuation_of_the_tight_week(&[v_memory.clone(), v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_TIGHT_MONEY_MORE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_low_day(&[v_clean.clone(), v_understood.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_LOW_DAY_REPLIES), v_memory.clone(), v_clean.clone(), v_text.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HAND_BACK), "match", &[crate::compose::fallback::_self_line(&[v_text.clone()])?], &[])?) && rt::truthy(&rt::get(&{ let o186 = v_memory.clone(); if rt::truthy(&o186) { o186 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* turns */))?)) {
        return Ok(self::_choose(&[rt::g(n::G_HOW_ARE_YOU), v_memory.clone(), v_clean.clone(), v_text.clone()])?);
    }
    v_verdict = if rt::truthy(&v_verdict) { crate::compose::fallback::_verdict_pool(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if (rt::truthy(&v_verdict) && rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?)) {
        v_verdict = V::None;
    } else {
        if (rt::truthy(&v_verdict) && rt::truthy(&crate::compose::fallback::a_happening_now(&[v_memory.clone()])?)) {
            v_verdict = V::None;
        } else {
            if (rt::truthy(&v_verdict) && rt::truthy(&crate::compose::fallback::a_loss_in_the_thread(&[v_memory.clone()])?)) {
                v_verdict = crate::compose::fallback::_the_heavy_pool(&[v_memory.clone()])?;
            }
        }
    }
    v_tried_reply = if rt::truthy(&v_verdict) { V::None } else { crate::compose::fallback::_after_advice(&[v_memory.clone(), v_clean.clone(), v_words.clone()])? };
    if rt::truthy(&v_tried_reply) {
        return Ok(v_tried_reply.clone());
    }
    v_refused = crate::compose::fallback::_a_refusal_to_answer(&[v_clean.clone(), v_memory.clone(), v_words.clone()])?;
    if rt::truthy(&v_refused) {
        return Ok(self::_choose(&[v_refused.clone(), v_memory.clone(), v_clean.clone(), { let o187 = crate::compose::fallback::the_advice(&[v_memory.clone()])?; if rt::truthy(&o187) { o187 } else { v_clean.clone() } }])?);
    }
    v_doable = crate::compose::fallback::_a_doable(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_doable) {
        return Ok(v_doable.clone());
    }
    if rt::truthy(&v_verdict) {
        return Ok(self::_choose(&[v_verdict.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_answered = if rt::isa(&v_memory, &[B::dict]) { rt::method(&rt::g(n::G_answer_reaction), "reply_for", &[v_clean.clone(), v_memory.clone()], &[])? } else { V::None };
    if rt::truthy(&v_answered) {
        return Ok(v_answered.clone());
    }
    v_reaction = crate::compose::fallback::_reaction_pool(&[v_clean.clone(), v_memory.clone()])?;
    if rt::is(&v_reaction, &rt::g(n::G_REACTION_REPEAT)) {
        v_again = if rt::isa(&v_memory, &[B::dict]) { rt::method(&rt::g(n::G_why), "said_again", &[v_clean.clone(), v_memory.clone()], &[])? } else { V::None };
        if rt::truthy(&v_again) {
            return Ok(v_again.clone());
        }
    }
    if (rt::truthy(&v_reaction) && !rt::truthy(&crate::compose::fallback::_a_care_thread_to_leave_alone(&[v_memory.clone()])?)) {
        if rt::truthy(&crate::compose::fallback::_the_person_already_said_it(&[v_memory.clone()])?) {
            v_reaction = rt::method(&rt::g(n::G_REACTIONS_SAID), "get", &[v_reaction.clone(), v_reaction.clone()], &[])?;
        }
        return Ok(self::_choose(&[v_reaction.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&v_reaction) && rt::truthy(&crate::compose::fallback::_a_care_thread_to_leave_alone(&[v_memory.clone()])?) && !rt::is(&v_reaction, &rt::g(n::G_REACTION_REPEAT))) {
        return Ok(self::_choose(&[rt::g(n::G_REACTIONS_CARE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_the_day = crate::compose::fallback::_the_day_described(&[v_clean.clone()])?;
    if (rt::truthy(&v_the_day) && !rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_a_care_thread_to_leave_alone(&[v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_the_turn_before_was_a_heavy_one(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(self::_choose(&[v_the_day.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&v_words) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(6))? && rt::truthy(&rt::method(&rt::g(n::G_FLAT_LINE), "match", &[rt::method(rt::k(K + 16 /*   */), "join", &[v_words.clone()], &[])?], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_FLAT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_view = crate::compose::fallback::_the_view_asked_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_view) {
        return Ok(v_view.clone());
    }
    v_no_words = crate::compose::fallback::_no_words(&[v_clean.clone()])?;
    if rt::truthy(&v_no_words) {
        return Ok(self::_choose(&[v_no_words.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_kind, "thanks") && rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        v_kind = rt::k(K + 74 /* question */).clone();
    }
    v_asks_for_help = crate::compose::fallback::_asks_for_help(&[rt::call(&rt::g(n::G__plain), &[v_clean.clone()], &[])?, v_understood.clone()])?;
    v_opens_with_hello = { let o189 = V::Bool(rt::eq_str(&v_kind, "statement")); if !rt::truthy(&o189) { o189 } else { { let o188 = crate::compose::fallback::_reads_as_greeting(&[v_words.clone(), v_text.clone()])?; if !rt::truthy(&o188) { o188 } else { V::Bool(!rt::truthy(&crate::compose::fallback::_reads_as_question(&[v_text.clone(), v_words.clone()])?)) } } } };
    if (rt::truthy(&v_opens_with_hello) && !rt::truthy(&v_asks_for_help) && (rt::truthy(&rt::call(&rt::g(n::G_greeting_only), &[v_words.clone()], &[])?) || rt::eq_str(&rt::get(&v_understood, rt::k(K + 61 /* intent */))?, "request"))) {
        v_kind = rt::k(K + 93 /* greeting */).clone();
    }
    if rt::eq_str(&v_kind, "empty") {
        return Ok(self::_choose(&[rt::g(n::G_EMPTY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_kind, "greeting") && !rt::truthy(&v_asks_for_help)) {
        return Ok(self::_choose(&[rt::g(n::G_GREETING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::eq_str(&v_kind, "thanks") {
        if rt::truthy(&crate::compose::fallback::_thanks_news_went_badly(&[v_clean.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_THANKS_NO_BETTER), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_bye = rt::method(&rt::g(n::G_leaving), "pool", &[v_clean.clone(), v_words.clone()], &[("memory", v_memory.clone())])?;
        if rt::truthy(&v_bye) {
            return Ok(self::_choose(&[v_bye.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_THANKS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_loved = self::_loves_people(&[v_clean.clone()])?;
    if (!rt::eq_str(&v_kind, "question") && rt::truthy(&v_loved)) {
        return Ok(self::_choose(&[if rt::gt(&v_loved, &V::Int(1))? { rt::g(n::G_A_LOVE_FOR_PEOPLE) } else { rt::g(n::G_A_LOVE_FOR_SOMEONE) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_going_on = rt::method(&rt::g(n::G_handoff), "reply_for", &[v_clean.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_going_on) {
        return Ok(v_going_on.clone());
    }
    v_restated = if rt::truthy(&rt::get(&v_memory, rt::k(K + 66 /* correction_answered */))?) { rt::k(K + 21 /*  */).clone() } else { self::_restated(&[v_understood.clone()])? };
    if rt::truthy(&v_restated) {
        v_reply = self::_answers_the_correction(&[v_restated.clone(), v_memory.clone()])?;
        if rt::truthy(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    v_corrected = rt::method(&rt::g(n::G_ack), "value_put_right", &[v_clean.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_corrected) {
        return Ok(v_corrected.clone());
    }
    v_wondered = rt::method(&rt::g(n::G_ack), "_a_condition_they_wonder_about", &[v_clean.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_wondered) {
        return Ok(v_wondered.clone());
    }
    v_plain = rt::call(&rt::g(n::G__plain), &[v_clean.clone()], &[])?;
    v_repaired = { let o190 = rt::get(&v_understood, rt::k(K + 22 /* plain */))?; if rt::truthy(&o190) { o190 } else { v_clean.clone() } };
    if rt::truthy(&crate::compose::fallback::_is_presence_check(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_PRESENT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_a_declined_plan(&[v_plain.clone(), V::Bool(false)])?) && !rt::truthy(&rt::method(&rt::g(n::G_draft), "drafter", &[v_memory.clone(), v_clean.clone()], &[])?)) {
        if rt::truthy(&crate::compose::fallback::_a_hard_week(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_DECLINED_PLAN_GENTLE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_the_turn_before_was_a_heavy_one(&[v_memory.clone(), v_plain.clone()])?) {
        } else {
            if rt::truthy(&crate::compose::fallback::_someone_else_dropped_it(&[v_plain.clone()])?) {
                return Ok(self::_choose(&[rt::g(n::G_PLAN_KNOCKED), v_memory.clone(), v_clean.clone(), V::None])?);
            } else {
                return Ok(self::_choose(&[rt::g(n::G_DECLINED_PLAN), v_memory.clone(), v_clean.clone(), V::None])?);
            }
        }
    }
    v_help_topic = crate::compose::fallback::_help_topic(&[v_clean.clone(), v_understood.clone()])?;
    if rt::truthy(&v_help_topic) {
        return Ok(self::_choose(&[v_help_topic.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_leaning = crate::compose::fallback::_a_leaning_side(&[v_plain.clone(), v_memory.clone()])?;
    if rt::truthy(&v_leaning) {
        return Ok(v_leaning.clone());
    }
    v_mine = crate::compose::fallback::_my_pick(&[v_plain.clone(), v_memory.clone()])?;
    if rt::truthy(&v_mine) {
        return Ok(v_mine.clone());
    }
    v_verdict = crate::compose::fallback::_a_verdict_on_their_plan(&[v_plain.clone(), v_memory.clone(), V::Bool(false)])?;
    if rt::truthy(&v_verdict) {
        return Ok(self::_choose(&[v_verdict.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_place_ask = crate::compose::fallback::_a_place_asked_about(&[v_plain.clone(), v_memory.clone()])?;
    if rt::truthy(&v_place_ask) {
        return Ok(self::_choose(&[v_place_ask.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_saying_ask = rt::method(&rt::g(n::G_why), "respond_to_a_saying_ask", &[v_clean.clone(), v_memory.clone(), v_understood.clone()], &[("body", crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)])?;
    if rt::truthy(&v_saying_ask) {
        return Ok(v_saying_ask.clone());
    }
    v_about = crate::compose::fallback::_about(&[v_plain.clone(), v_understood.clone()])?;
    if (rt::contains(rt::k(K + 95), &v_about)? && rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_A_QUOTED_ASK), "search", &[{ let o191 = v_clean.clone(); if rt::truthy(&o191) { o191 } else { rt::k(K + 21 /*  */).clone() } }], &[])?) && rt::truthy(&crate::compose::fallback::_the_answers_take_it(&[{ let o192 = v_clean.clone(); if rt::truthy(&o192) { o192 } else { rt::k(K + 21 /*  */).clone() } }])?)) {
        v_about = V::None;
    }
    if (rt::eq_str(&v_about, "memory") && rt::truthy(&crate::compose::fallback::_a_tally_of_its_own_day(&[v_understood.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_ABOUT_TALLY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::eq_str(&v_about, "hand") {
        return Ok(self::_choose(&[rt::g(n::G_HAND), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::contains(&rt::g(n::G_ABOUT), &v_about)? {
        return Ok(self::_choose(&[rt::index(&rt::g(n::G_ABOUT), &v_about)?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&v_about) {
        return Ok(self::_choose(&[rt::index(&rt::g(n::G_ABOUT_SELF), &v_about)?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_awkward = crate::compose::fallback::_their_own_slip(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_awkward) {
        v_said = self::_choose(&[v_awkward.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
        if rt::is_none(&v_said) {
            v_said = self::_choose(&[if rt::is(&v_awkward, &rt::g(n::G_LAUGHED_AT)) { rt::g(n::G_EMBARRASSED) } else { rt::g(n::G_LAUGHED_AT) }, v_memory.clone(), v_clean.clone(), V::None])?;
        }
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SELF_SUBJECT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SELF_BLAME_ASKS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WORDING_ASKS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RATES_A_SKILL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&crate::compose::fallback::_own_feeling(&[v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_SELF_BLAME), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_asking = { let o196 = V::Bool(rt::eq_str(&v_kind, "question")); if rt::truthy(&o196) { o196 } else { { let o195 = V::Bool(rt::eq_str(&v_kind, "statement")); if !rt::truthy(&o195) { o195 } else { { let o194 = crate::compose::fallback::_reads_as_question(&[v_text.clone(), v_words.clone()])?; if rt::truthy(&o194) { o194 } else { { let o193 = V::Bool(!rt::eq(&v_repaired, &v_clean)); if !rt::truthy(&o193) { o193 } else { crate::compose::fallback::_reads_as_a_question_when_repaired(&[v_repaired.clone()])? } } } } } } } };
    if (rt::truthy(&v_asking) && rt::truthy(&crate::compose::fallback::_thanks_then_said(&[v_clean.clone()])?)) {
        v_asking = V::Bool(false);
    }
    if (rt::truthy(&v_asking) && rt::truthy(&crate::compose::fallback::_acknowledges_alone(&[v_clean.clone()])?)) {
        v_asking = V::Bool(false);
    }
    v_action = crate::compose::fallback::_action(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_action) {
        return Ok(v_action.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WOULD_HAVE_BEEN), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_MILESTONE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_bye = rt::method(&rt::g(n::G_leaving), "pool", &[v_clean.clone(), v_words.clone()], &[("memory", v_memory.clone())])?;
    if rt::truthy(&v_bye) {
        return Ok(self::_choose(&[v_bye.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_leaving), "reads_as_a_leave_with_a_body_in_it", &[v_clean.clone(), v_words.clone()], &[])?) {
        v_bye = rt::method(&rt::g(n::G_leaving), "pool", &[v_clean.clone(), v_words.clone()], &[("unwell_blocks", V::Bool(false)), ("memory", v_memory.clone())])?;
        if rt::truthy(&v_bye) {
            return Ok(self::_choose(&[v_bye.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    v_asks_for_words = { let o198 = crate::compose::fallback::_asks_for_words(&[v_clean.clone(), v_words.clone()])?; if rt::truthy(&o198) { o198 } else { { let o197 = V::Bool(!rt::eq(&v_repaired, &v_clean)); if !rt::truthy(&o197) { o197 } else { crate::compose::fallback::_asks_for_words(&[v_repaired.clone(), v_words.clone()])? } } } };
    if (rt::truthy(&rt::method(&rt::g(n::G_WORDING_ASKS_WHO), "search", &[v_clean.clone()], &[])?) && { let mut r199 = false;
    'g199: for x200 in rt::iter(&v_words)? {
    let v_w = x200;
    if rt::contains(&rt::g(n::G_EXPERT_WORDS), &v_w)? { r199 = true; break 'g199; }
    }
r199 }) {
        v_asks_for_words = V::Bool(true);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_QUOTE_ASKS), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_QUOTE_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&v_asks_for_words) {
        if rt::truthy(&rt::method(&rt::g(n::G_TELL_HARD), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_TELL_HARD_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::contains(&v_words, rt::k(K + 98 /* card */))? {
            return Ok(self::_choose(&[rt::g(n::G_CARD_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_WORDING_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_asks_how_are_you(&[v_plain.clone(), { let o201 = rt::get(&v_understood, rt::k(K + 22 /* plain */))?; if rt::truthy(&o201) { o201 } else { rt::k(K + 21 /*  */).clone() } }])?) || rt::truthy(&rt::get(&v_understood, rt::k(K + 99 /* asks_how_i_am */))?)) {
        return Ok(self::_choose(&[rt::g(n::G_HOW_ARE_YOU), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_taste = crate::compose::fallback::_taste(&[v_plain.clone(), v_memory.clone(), v_was_taste.clone(), v_asking.clone(), v_repaired.clone()])?;
    if rt::truthy(&v_taste) {
        let w202 = V::Bool(true);
        rt::set_index(&v_state, rt::k(K + 85 /* taste */), w202)?;
        return Ok(v_taste.clone());
    }
    v_number = crate::compose::fallback::_their_contact_number(&[v_plain.clone(), v_asking.clone()])?;
    if rt::truthy(&v_number) {
        return Ok(self::_choose(&[v_number.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_a_no_from_the_bot(&[v_plain.clone()])?) {
        v_cannot = { let o203 = crate::compose::fallback::_live(&[v_plain.clone(), V::Bool(true), v_memory.clone()])?; if rt::truthy(&o203) { o203 } else { crate::compose::fallback::_the_live_thing_named(&[v_plain.clone()])? } };
        if rt::truthy(&v_cannot) {
            return Ok(self::_choose(&[v_cannot.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CANNOT_SEE_ANYTHING), "search", &[v_plain.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_CANNOT_SEE_ANYTHING_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CANNOT_READ_YOURS), "search", &[v_plain.clone()], &[])?) {
            return Ok(self::_choose(&[{ let o204 = crate::compose::fallback::_what_no_eyes_already_says(&[v_plain.clone()])?; if rt::truthy(&o204) { o204 } else { rt::g(n::G_CANNOT_YOUR_OWN) } }, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_SO_NOTHING_LIVE), "search", &[v_plain.clone()], &[])?) || (rt::truthy(&crate::compose::fallback::_the_bot_says_it_cannot(&[v_plain.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_CANNOT_ANYTHING_ASK), "search", &[v_plain.clone()], &[])?))) {
            return Ok(self::_choose(&[rt::g(n::G_CANNOT_ANYTHING), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    v_live = crate::compose::fallback::_live(&[v_plain.clone(), v_asking.clone(), v_memory.clone()])?;
    if rt::truthy(&v_live) {
        return Ok(self::_choose(&[v_live.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_loss), "found_what_was_lost", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_loss), "lost_thing_to_find", &[{ let o205 = rt::call(&rt::g(n::G_last_user), &[v_memory.clone()], &[])?; if rt::truthy(&o205) { o205 } else { rt::k(K + 21 /*  */).clone() } }], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_FOUND_IT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_loss), "locked_out", &[v_clean.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_loss), "locked_out_of_the_car", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_LOCKED_OUT_OF_THE_CAR), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_LOCKED_OUT_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_loss), "keeps_losing_thing", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_LOST_A_THING_AGAIN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_loss), "lost_thing_to_find", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_LOST_A_THING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_unseen), "reads", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::getattr(&rt::g(n::G_unseen), "LINES")?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_own = { let o206 = crate::compose::fallback::_own_feeling(&[v_clean.clone()])?; if rt::truthy(&o206) { o206 } else { if (rt::truthy(&rt::method(&rt::g(n::G_LOST_QUESTION), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_SELF), "search", &[v_clean.clone()], &[])?)) { rt::g(n::G_NO_DIRECTION_REPLY) } else { V::None } } };
    if rt::truthy(&v_own) {
        return Ok(self::_choose(&[v_own.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_routine = self::_routine_pool(&[v_clean.clone(), v_words.clone(), v_memory.clone()])?;
    if rt::truthy(&v_routine) {
        return Ok(self::_choose(&[v_routine.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_I_RATE_A_SKILL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WORDING_ASKS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WAY_OF_BEING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_ONE_SKILL_RATED), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_SELF_BLAME_ASKS), "search", &[v_clean.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G_A_SKILL_ASKED_OF_ME), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WAY_OF_BEING), "search", &[v_clean.clone()], &[])?)) {
            return Ok(self::_choose(&[rt::g(n::G_ASKED_A_RATING), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_GOODNESS_ASKED_OF_ME), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_ASKED_IF_GOOD), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    v_why_follow_up = rt::method(&rt::g(n::G_why), "respond", &[v_clean.clone(), v_memory.clone(), v_understood.clone()], &[("body", crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)])?;
    if rt::truthy(&v_why_follow_up) {
        return Ok(v_why_follow_up.clone());
    }
    v_asked = self::_act_asked_of_me(&[v_clean.clone()])?;
    if rt::truthy(&v_asked) {
        return Ok(self::_choose(&[v_asked.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_acts_for_me(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_ACTS_FOR_ME), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_ordered = self::_an_order_it_cannot_do(&[v_clean.clone()])?;
    if rt::truthy(&v_ordered) {
        return Ok(self::_choose(&[v_ordered.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&rt::call(&rt::g(n::G_reads_like_a_symptom), &[rt::lower(&v_repaired)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__LUMP), "search", &[v_repaired.clone()], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_LUMP), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_settled = rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::b(B::re_sub, &[rt::k(K + 100 /* [^a-z0-9'] */).clone(), rt::k(K + 16 /*   */).clone(), v_clean.clone()], &[])?)?, rt::k(K + 16 /*   */))?;
    if (rt::truthy(&rt::call(&rt::g(n::G_reads_like_a_symptom), &[rt::lower(&v_repaired)?], &[])?) && !rt::truthy(&crate::compose::fallback::_who_for(&[v_clean.clone(), v_settled.clone(), rt::split(&rt::method(&v_settled, "replace", &[rt::k(K + 101 /* ' */).clone(), rt::k(K + 21 /*  */).clone()], &[])?)?, V::None])?) && !(rt::eq_str(&rt::method(&rt::g(n::G_trouble), "reads_as_trouble", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?, "sore") && !rt::truthy(&rt::method(&rt::g(n::G__CAUGHT), "search", &[v_clean.clone()], &[])?)) && rt::truthy(&rt::call(&rt::g(n::G_says_it_has_lingered), &[v_repaired.clone()], &[("illness", V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ILL), "search", &[v_repaired.clone()], &[])?)))])?)) {
        return Ok(self::_choose(&[rt::g(n::G_SYMPTOM_LINGERS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::call(&rt::g(n::G_reads_like_a_symptom), &[rt::lower(&v_repaired)?], &[])?) && !rt::truthy(&crate::compose::fallback::_who_for(&[v_clean.clone(), v_settled.clone(), rt::split(&rt::method(&v_settled, "replace", &[rt::k(K + 101 /* ' */).clone(), rt::k(K + 21 /*  */).clone()], &[])?)?, V::None])?) && !(rt::eq_str(&rt::method(&rt::g(n::G_trouble), "reads_as_trouble", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?, "sore") && !rt::truthy(&rt::method(&rt::g(n::G__CAUGHT), "search", &[v_clean.clone()], &[])?))) {
        return Ok(self::_choose(&[if rt::truthy(&rt::method(&rt::g(n::G__ILL), "search", &[v_repaired.clone()], &[])?) { rt::g(n::G_SYMPTOM_COLD) } else { rt::g(n::G_SYMPTOM) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_lateness_report(&[v_clean.clone(), { let o207 = rt::get(&{ let o209 = v_understood.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 103 /* norm_text */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 21 /*  */).clone() } }])?) {
        v_pool = if (rt::contains(&v_clean, rt::k(K + 71 /* behind */))? || rt::contains(&{ let o210 = rt::get(&{ let o212 = v_understood.clone(); if rt::truthy(&o212) { o212 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 103 /* norm_text */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 21 /*  */).clone() } }, rt::k(K + 71 /* behind */))?) { rt::g(n::G_LATE_BEHIND_LINES) } else { rt::g(n::G_LATE_NOW_LINES) };
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_invited = crate::compose::fallback::_an_invitation(&[v_clean.clone()])?;
    if rt::eq_str(&v_invited, "talk") {
        return Ok(self::_choose(&[rt::g(n::G_INVITED_TO_TALK), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&v_invited) {
        return Ok(self::_choose(&[rt::g(n::G_INVITED), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_limits = { let o213 = crate::compose::fallback::the_limits_said(&[v_clean.clone()])?; if rt::truthy(&o213) { o213 } else { V::list(vec![V::tuple(vec![crate::compose::fallback::reads_as_a_narrowing(&[v_clean.clone()])?, rt::k(K + 21 /*  */).clone()])]) } };
    'l215: for x214 in rt::iter(&v_limits)? {
        let w216 = x214;
        let u216 = rt::unpack(&w216, 2)?;
        v_axis = u216[0].clone();
        v_part = u216[1].clone();
        if (!rt::truthy(&v_axis) || !rt::truthy(&crate::compose::fallback::the_answer_to_cut(&[v_memory.clone(), v_axis.clone()])?)) {
            continue 'l215;
        }
        v_bound = crate::compose::fallback::the_bound_said(&[{ let o217 = v_part.clone(); if rt::truthy(&o217) { o217 } else { v_clean.clone() } }])?;
        if rt::truthy(&v_bound) {
            return Ok(rt::method(&self::_choose(&[rt::index(&rt::g(n::G_BOUND_FOR), &v_axis)?, v_memory.clone(), v_clean.clone(), V::None])?, "format", &[], &[("bound", v_bound.clone())])?);
        }
        return Ok(self::_choose(&[rt::index(&rt::g(n::G_CUT_FOR), &v_axis)?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_refused = { let o218 = crate::compose::fallback::_a_carer_refused(&[v_clean.clone()])?; if rt::truthy(&o218) { o218 } else { crate::compose::fallback::_a_carer_refused(&[v_repaired.clone()])? } };
    if (rt::truthy(&v_refused) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?) && !(rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?))) {
        v_pool = rt::index(&{ let mut d219 = rt::Dict::default();
rt::dict_put(&mut d219, rt::k(K + 105 /* aid */).clone(), rt::g(n::G_ELDER_AID_REPLIES))?;
rt::dict_put(&mut d219, rt::k(K + 106 /* clinic */).clone(), rt::g(n::G_ELDER_CLINIC_REPLIES))?;
rt::dict_put(&mut d219, rt::k(K + 107 /* doctor */).clone(), rt::g(n::G_ELDER_DOCTOR_REPLIES))?;
rt::dict_put(&mut d219, rt::k(K + 108 /* help */).clone(), rt::g(n::G_ELDER_HELP_REPLIES))?;
V::dict(d219) }, &v_refused)?;
        v_said_before = rt::str(&{ let o220 = rt::get(&rt::index(&{ let o222 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o222) { o222 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))?, rt::k(K + 42 /* bot */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 21 /*  */).clone() } });
        if !rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said_before.clone(), V::tuple(vec![rt::g(n::G_ELDER_AID_REPLIES), rt::g(n::G_ELDER_CLINIC_REPLIES), rt::g(n::G_ELDER_DOCTOR_REPLIES), rt::g(n::G_ELDER_HELP_REPLIES)])])?) {
            return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), rt::add(&rt::add(&v_clean, rt::k(K + 16 /*   */))?, &crate::compose::fallback::_the_line_before(&[v_memory.clone()])?)?])?);
        }
    }
    v_handed = rt::method(&rt::g(n::G_no_eyes), "handed_you_something", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_handed) {
        return Ok(self::_choose(&[v_handed.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_body_lines = rt::method(&rt::g(n::G_no_eyes), "look_at_a_body_lines", &[v_clean.clone(), V::None, v_memory.clone()], &[])?;
    if rt::truthy(&v_body_lines) {
        return Ok(self::_choose(&[v_body_lines.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_cannot_see = rt::method(&rt::g(n::G_no_eyes), "cannot_see_your_thing", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_cannot_see) {
        return Ok(self::_choose(&[v_cannot_see.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_am_i_a_nuisance(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_SORRY_FOR_ASKING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&v_asking) && !rt::truthy(&self::_takes_something_back(&[v_clean.clone(), v_memory.clone()])?)) {
        if (rt::truthy(&self::reads_as_no_pleasure(&[v_clean.clone()])?) || (rt::truthy(&v_repaired) && rt::truthy(&self::reads_as_no_pleasure(&[v_repaired.clone()])?))) {
            return Ok(self::_choose(&[rt::g(n::G_PLEASURE_GONE_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_step = rt::call(&rt::g(n::G_step_when_low), &[v_clean.clone(), v_memory.clone(), rt::g(n::G_COMFORT_SAID)], &[])?;
        if rt::truthy(&v_step) {
            return Ok(v_step.clone());
        }
        if (rt::truthy(&self::reads_as_a_question_about_the_bot(&[v_clean.clone()])?) || rt::truthy(&self::reads_as_a_question_about_the_bot(&[v_repaired.clone()])?)) {
            return Ok(self::_choose(&[rt::g(n::G_ABOUT_THE_BOT_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_unknown = crate::compose::fallback::_unknown(&[v_understood.clone(), v_memory.clone(), v_clean.clone()])?;
        if (rt::truthy(&self::_a_wear_ask_about_a_day(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?) && rt::truthy(&rt::call(&rt::g(n::G_is_a_hedge), &[v_unknown.clone()], &[])?)) {
            return Ok(self::_choose(&[self::_the_wear_pool_for_the_line(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(v_unknown.clone());
    }
    v_drafted = rt::method(&rt::g(n::G_draft), "drafter", &[v_memory.clone(), v_text.clone(), v_words.clone()], &[])?;
    if rt::truthy(&v_drafted) {
        return Ok(self::_choose(&[V::list({ let mut l223: Vec<V> = Vec::new();
        for x224 in rt::iter(&rt::getattr(&rt::g(n::G_draft), "LEAD_INS")?)? {
        let v_lead = x224;
        l223.push({ let mut s225 = String::new(); rt::push_str(&mut s225, &v_lead); s225.push_str(" \""); rt::push_str(&mut s225, &v_drafted); s225.push_str("\""); V::from(s225) });
        }
l223 }), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_draft), "not_the_message", &[v_memory.clone(), v_text.clone()], &[])?) {
        return Ok(self::_choose(&[rt::getattr(&rt::g(n::G_draft), "NOT_YET")?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_pregnancy_bleeding), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
        return Ok(self::_choose(&[rt::g(n::G_PREGNANCY_BLEEDING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::a_fresh_death_and_the_words(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_THE_FIRST_HOUR_AND_A_CHILD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_sudden_loss), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
        return Ok(self::_choose(&[rt::g(n::G_SUDDEN_LOSS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_recovery), v_clean.clone(), v_repaired.clone(), V::Bool(true), V::None])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_RELIEF), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_a_clear_result), v_clean.clone(), v_repaired.clone(), V::Bool(true), V::None])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_RELIEF), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&rt::call(&rt::g(n::G_reads_as_settled), &[rt::lower(&v_clean)?], &[])?) && rt::truthy(&rt::call(&rt::g(n::G_worry_on_the_table), &[v_memory.clone()], &[])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_RELIEF), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_a_closed_door), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
        return Ok(self::_choose(&[rt::g(n::G_CLOSED_DOOR), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_came_back(&[v_clean.clone()])?) && rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_PAUSE_IN_A_SAFETY_THREAD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_came_back(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_CAME_BACK), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_the_leaving), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_the_speakers_own_plan), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&self::_a_things_state(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(self::_choose(&[if rt::truthy(&rt::call(&rt::g(n::G_reads_as_a_leaving_already_gone), &[v_clean.clone()], &[])?) { rt::g(n::G_LEFT_POOL_GONE) } else { rt::g(n::G_LEFT_POOL) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_situation = rt::method(&rt::g(n::G_circumstance), "pool", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_situation) {
        return Ok(self::_choose(&[v_situation.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_broken_into = rt::method(&rt::g(n::G_remark), "break_in_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_broken_into) {
        return Ok(v_broken_into.clone());
    }
    if (rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_bad_news), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_the_speakers_own_plan), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&rt::method(&rt::g(n::G_PLAN_IDIOM), "search", &[v_clean.clone()], &[])?) && !(rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_an_award_lost), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&crate::compose::fallback::who_settles(&[v_clean.clone(), v_memory.clone()])?))) {
        if rt::truthy(&self::_a_things_state(&[v_memory.clone(), v_clean.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_A_THING_LOOKS_SAD), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_the_leaving), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
            return Ok(self::_choose(&[if rt::truthy(&rt::call(&rt::g(n::G_reads_as_a_leaving_already_gone), &[v_clean.clone()], &[])?) { rt::g(n::G_LEFT_POOL_GONE) } else { rt::g(n::G_LEFT_POOL) }, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::eq_str(&rt::method(&rt::g(n::G_remark), "reads_as_report", &[v_clean.clone(), v_words.clone()], &[])?, "again") {
            v_again = rt::method(&rt::g(n::G_remark), "report_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
            if rt::truthy(&v_again) {
                return Ok(v_again.clone());
            }
        }
        if (!rt::truthy(&v_asking) && rt::truthy(&self::_reads(&[rt::g(crate::compose::fallback::n::G_reads_as_someone_close_is_ill), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?)) {
            return Ok(self::_choose(&[rt::g(n::G_SOMEONE_SERIOUSLY_ILL), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_pool = if rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_news_with_a_name), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) { rt::g(n::G_NAMED_NEGATIVE) } else { rt::g(n::G_NEGATIVE) };
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::truthy(&v_asking) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) && rt::truthy(&self::_reads(&[rt::getattr(&rt::g(n::G_LEAVING_A_PERSON), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&self::_reads(&[rt::getattr(&rt::g(n::G_LEFT_BEHIND), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&self::_reads(&[rt::getattr(&rt::g(n::G_NOT_LEAVING_ANYONE), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?)) {
        v_is_a_child = self::_reads(&[rt::getattr(&rt::g(n::G_A_CHILD), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?;
        v_has_happened = self::_reads(&[rt::getattr(&rt::g(n::G_THE_LEAVE_HAS_HAPPENED), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?;
        if rt::truthy(&v_has_happened) {
            v_pool = if rt::truthy(&v_is_a_child) { rt::g(n::G_A_CHILD_LEFT) } else { rt::g(n::G_SOMEONE_GONE) };
        } else {
            v_pool = self::_only_what_the_line_gives(&[if rt::truthy(&v_is_a_child) { rt::g(n::G_A_CHILD_LEAVING) } else { rt::g(n::G_SOMEONE_LEAVING) }, v_clean.clone()])?;
        }
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads(&[rt::getattr(&rt::getattr(&rt::g(n::G_ack), "COMPLAINT")?, "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
        if rt::truthy(&self::_a_things_state(&[v_memory.clone(), v_clean.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_A_THING_LOOKS_SAD), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_NEGATIVE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&self::_asks_the_bot(&[v_understood.clone()])?) && !rt::truthy(&self::_takes_something_back(&[v_clean.clone(), v_memory.clone()])?) && !rt::truthy(&self::_reads_value(&[rt::g(crate::compose::fallback::n::G__a_good_time), v_clean.clone(), v_repaired.clone(), v_memory.clone()])?) && !rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_a_win_nobody_noticed), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?) && !rt::truthy(&crate::compose::fallback::_a_good_time(&[v_clean.clone(), v_memory.clone()])?) && !(rt::truthy(&crate::compose::fallback::_reads_as_dither(&[v_clean.clone(), v_repaired.clone()])?) && rt::truthy(&crate::compose::fallback::_weighs_a_choice(&[v_clean.clone()])?)) && !rt::truthy(&crate::compose::fallback::_a_dead_end(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_the_person_they_are_stuck_on(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_acknowledges_alone(&[v_clean.clone()])?)) {
        v_tips = crate::compose::fallback::_tips(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
        if rt::truthy(&v_tips) {
            return Ok(v_tips.clone());
        }
        v_free_time = crate::compose::fallback::_the_stretch_of_time(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_free_time) {
            return Ok(v_free_time.clone());
        }
        v_lost = crate::compose::fallback::the_lost_ask_reply(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
        if rt::truthy(&v_lost) {
            return Ok(v_lost.clone());
        }
        v_pool = crate::compose::fallback::unknown_pool(&[v_clean.clone(), v_words.clone()])?;
        if rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORD)) {
            let _ = rt::import_from(crate::compose::fallback_pools::ID, "_drafting_pool")?;
            return Ok(self::_choose(&[crate::compose::fallback_pools::_drafting_pool(&[v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_routed = rt::method(&rt::g(n::G_finding_out), "for_the_ask", &[v_clean.clone(), v_repaired.clone(), v_understood.clone()], &[])?;
        if rt::truthy(&v_routed) {
            v_said = self::_choose(&[v_routed.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
        if rt::truthy(&self::_a_wear_ask_about_a_day(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?) {
            return Ok(self::_choose(&[self::_the_wear_pool_for_the_line(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_UNKNOWN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads(&[rt::g(crate::compose::fallback::n::G__is_a_tips_ask), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) {
        v_tips = crate::compose::fallback::_tips(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
        if rt::truthy(&v_tips) {
            return Ok(v_tips.clone());
        }
        return Ok(self::_choose(&[rt::g(n::G_TIPS_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_told = crate::compose::fallback::_trouble(&[v_memory.clone(), v_repaired.clone(), v_words.clone()])?;
    if rt::truthy(&v_told) {
        return Ok(v_told.clone());
    }
    if (rt::truthy(&crate::compose::fallback::asks_for_more(&[v_clean.clone(), v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?) && rt::truthy(&crate::compose::fallback::_answered_recently(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_HELP_ALREADY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_in_sudden_loss_thread(&[v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::getattr(&rt::g(n::G_loss), "AFTER_REPLIES")?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_ACKS))?) {
        if rt::truthy(&crate::compose::fallback::_a_loss_recently(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::getattr(&rt::g(n::G_loss), "AFTER_REPLIES")?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_the_last_line_was_bad_news(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::getattr(&rt::g(n::G_loss), "AFTER_REPLIES")?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_the_last_line_was_a_fault(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_ACK_AFTER_TROUBLE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_the_last_line_was_heavy(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_ACK_WARM), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_ACK), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_FORGETS_A_CLASH), "search", &[v_plain.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_DOUBLE_BOOKED), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FORGET_A_DATE), "search", &[v_plain.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_DATES_KEEP_SLIPPING), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FORGET_A_SECRET), "search", &[v_plain.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_SECRETS_KEEP_SLIPPING), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FORGETS_AGAIN), "search", &[v_plain.clone()], &[])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_KEEPS_FORGETTING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_is_rumination(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_RUMINATION_REPLIES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_mood = self::_mood(&[v_words.clone(), v_clean.clone()])?;
    v_carried = rt::method(&rt::g(n::G_trouble), "carried_on", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_carried) {
        return Ok(self::_choose(&[v_carried.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_near_miss(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_NEAR_MISS_REPLY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_clean)) {
        v_mood = self::_mood(&[rt::call(&rt::g(n::G__words), &[v_repaired.clone()], &[])?, v_repaired.clone()])?;
    }
    if (!rt::eq_str(&v_mood, "positive") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_for_a_pet), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?)) {
        if rt::truthy(&self::_reads(&[rt::g(crate::compose::badnews::n::G_reads_as_a_pet_low), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?) {
            return Ok(self::_choose(&[rt::g(n::G_PET_LOW_REPLY), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_condition = self::_reads(&[rt::g(n::G_reads_as_a_pet_condition), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?;
        return Ok(self::_choose(&[if rt::truthy(&v_condition) { rt::g(n::G_PET_CONDITION_TROUBLE) } else { rt::g(n::G_PET_TROUBLE) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "positive") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_a_carer_body), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_CARING_FOR_A_BODY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "positive") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_for_a_carer), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_CARING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_like_a_symptom), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?) && !(rt::eq_str(&rt::method(&rt::g(n::G_trouble), "reads_as_trouble", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?, "sore") && !rt::truthy(&rt::method(&rt::g(n::G__CAUGHT), "search", &[v_clean.clone()], &[])?))) {
        return Ok(self::_choose(&[if rt::truthy(&rt::method(&rt::g(n::G__ILL), "search", &[v_repaired.clone()], &[])?) { rt::g(n::G_SYMPTOM_COLD) } else { rt::g(n::G_SYMPTOM) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_a_relationship_ending(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_RELATIONSHIP_DECISION), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::a_comparison_of_standing(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_COMPARISON_OF_STANDING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && !rt::truthy(&crate::compose::limit::a_limit_on_the_answer(&[v_clean.clone()])?) && rt::truthy(&crate::compose::fallback::_something_funny(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_LAUGH), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?) && rt::truthy(&self::_the_crowd_is_ahead(&[v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_CROWD_AHEAD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_reads_value(&[rt::g(crate::compose::fallback::n::G__a_good_time), v_clean.clone(), v_repaired.clone(), v_memory.clone()])?)) {
        if rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_A_GOOD_TIME_IN_A_CARE_THREAD), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_A_GOOD_TIME), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_a_win_nobody_noticed), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?)) {
        return Ok(self::_choose(&[rt::g(n::G_WIN_IN_A_SILENCE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_reads(&[rt::g(crate::compose::goodnews::n::G_reads_as_a_win_a_cost_came_with), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?)) {
        return Ok(self::_choose(&[rt::g(n::G_WIN_AND_A_COST), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_occasion = { let o226 = rt::call(&rt::g(n::G_reads_as_an_occasion), &[rt::lower(&v_clean)?], &[])?; if rt::truthy(&o226) { o226 } else { if !rt::eq(&v_repaired, &v_clean) { rt::call(&rt::g(n::G_reads_as_an_occasion), &[rt::lower(&v_repaired)?], &[])? } else { V::None } } };
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&v_occasion)) {
        return Ok(self::_choose(&[crate::compose::fallback::_occasion_pool(&[v_occasion.clone(), v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_ahead_pool = self::_reads_value(&[rt::g(crate::compose::fallback::n::G__a_day_ahead), v_clean.clone(), v_repaired.clone(), V::None])?;
    if (!rt::eq_str(&v_mood, "negative") && !rt::is_none(&v_ahead_pool)) {
        return Ok(self::_choose(&[v_ahead_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_news_to_come), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?)) {
        v_birthday = self::_a_birthday_still_to_come(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_birthday) {
            return Ok(self::_choose(&[self::_the_birthday_said_back(&[v_birthday.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_NEWS_TO_COME), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ack), "a_limit_on_the_plan", &[v_clean.clone()], &[])?) {
        v_said_back = rt::method(&rt::g(n::G_ack), "a_limit_reply", &[v_text.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_said_back) {
            return Ok(v_said_back.clone());
        }
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_dreading(&[v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_DREAD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_wants_it_over(&[v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_WANT_IT_OVER), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_reads_value(&[rt::g(crate::compose::fallback::n::G__looking_forward), v_clean.clone(), v_repaired.clone(), V::None])?)) {
        return Ok(self::_choose(&[rt::g(n::G_NEWS_TO_COME), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&self::_reads(&[rt::g(n::G_reads_as_good_news), rt::lower(&v_clean)?, rt::lower(&v_repaired)?, V::Bool(false), V::None])?)) {
        return Ok(self::_choose(&[crate::compose::fallback::_says_only_what_they_said(&[rt::g(n::G_CONGRATS), v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_arrived = rt::method(&rt::g(n::G_goodnews), "new_thing", &[rt::lower(&v_clean)?], &[])?;
    if (rt::truthy(&v_arrived) && !rt::eq_str(&v_mood, "negative")) {
        return Ok(self::_choose(&[rt::method(&rt::g(n::G_goodnews), "new_thing_replies", &[v_arrived.clone()], &[])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_regretted = rt::method(&rt::g(n::G_remark), "regret_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone(), { let o227 = rt::get(&v_understood, rt::k(K + 22 /* plain */))?; if rt::truthy(&o227) { o227 } else { rt::k(K + 21 /*  */).clone() } }], &[])?;
    if rt::truthy(&v_regretted) {
        return Ok(v_regretted.clone());
    }
    v_idiom = rt::method(&rt::g(n::G_PLAN_IDIOM), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_idiom) {
        return Ok(self::_choose(&[if !rt::contains(&rt::method(&v_idiom, "group", &[V::Int(0)], &[])?, rt::k(K + 110 /* excit */))? { rt::g(n::G_IDIOM_SHY) } else { rt::g(n::G_IDIOM_GLAD) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_plan_reported(&[v_clean.clone(), v_mood.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_ack), "reads_as_a_trip", &[v_clean.clone()], &[])?)) {
        if rt::truthy(&crate::compose::fallback::reads_as_a_change_of_medicine(&[v_clean.clone()])?) {
            v_whole = if rt::truthy(&rt::method(&rt::g(n::G_PLAN_MEDICINE_SLOW), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_PLAN_MEDICINE_SLOW_REPLY) } else { rt::g(n::G_PLAN_MEDICINE_REPLY) };
            return Ok(self::_choose(&[v_whole.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if ({ let mut r228 = false;
        'g228: for x229 in rt::iter(&rt::g(n::G_PLAN_DONE))? {
        let v_phrase = x229;
        if rt::contains(&v_clean, &v_phrase)? { r228 = true; break 'g228; }
        }
r228 } && !rt::truthy(&rt::method(&rt::g(n::G_PLAN_NOT_YET), "search", &[v_clean.clone()], &[])?)) {
            return Ok(self::_choose(&[rt::g(n::G_PLAN_DONE_ACK), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_PLAN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_promise = crate::compose::fallback::_a_promise_that_keeps_moving(&[v_clean.clone()])?;
    if (!rt::is_none(&v_promise) && !rt::eq_str(&v_mood, "positive")) {
        return Ok(self::_choose(&[v_promise.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (!rt::eq_str(&v_mood, "positive") && rt::truthy(&crate::compose::fallback::_someone_else_minding(&[v_clean.clone(), v_words.clone(), crate::compose::fallback::_grievance_thread(&[v_memory.clone()])?])?)) {
        if rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_GRIEF_AFTER), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_GRIEVANCE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_sorry_for_asking(&[v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_SORRY_FOR_ASKING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_said = crate::compose::fallback::_thanks_then_said(&[v_clean.clone()])?;
    if rt::truthy(&crate::compose::fallback::_thanks_news_went_badly(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_THANKS_NO_BETTER), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&v_said) {
        v_said_words = rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z']+ */).clone(), v_said.clone()], &[])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_THANKS_GOOD_AGAIN), "search", &[v_said.clone()], &[])?) || (!rt::truthy(&rt::method(&rt::g(n::G_THANKS_WENT_BADLY), "search", &[v_said.clone()], &[])?) && !rt::eq_str(&self::_mood(&[v_said_words.clone(), v_said.clone()])?, "negative"))) {
            return Ok(self::_choose(&[rt::g(n::G_THANKS_THEN_SAID), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::eq_str(&v_mood, "neutral") && (rt::truthy(&crate::compose::fallback::_thanks_with_more(&[v_clean.clone()])?) || rt::truthy(&crate::compose::fallback::_acknowledges_alone(&[v_clean.clone()])?))) {
        return Ok(self::_choose(&[rt::g(n::G_THANKS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && (rt::truthy(&rt::method(&rt::g(n::G_DITHER), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DITHER), "search", &[{ let o230 = v_repaired.clone(); if rt::truthy(&o230) { o230 } else { rt::k(K + 21 /*  */).clone() } }], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G_HELP_SERVICE), "search", &[v_clean.clone()], &[])?)) {
        if (rt::contains(&v_clean, rt::k(K + 111 /* vet */))? || rt::contains(&v_clean, rt::k(K + 112 /* vets */))? || { let mut r231 = false;
        'g231: for x232 in rt::iter(&v_words)? {
        let v_word = x232;
        if (rt::contains(&rt::g(n::G_ANIMALS), &v_word)? || rt::contains(&rt::g(n::G_ANIMALS), &rt::method(&v_word, "rstrip", &[rt::k(K + 29 /* s */).clone()], &[])?)?) { r231 = true; break 'g231; }
        }
r231 }) {
            return Ok(rt::g(n::G_VET_WHO));
        }
        return Ok(self::_choose(&[rt::g(n::G_UNKNOWN_HEALTH), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::eq_str(&v_mood, "neutral") {
        v_about_a_person = crate::compose::fallback::_a_question_about_the_person(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_about_a_person) {
            return Ok(v_about_a_person.clone());
        }
    }
    v_free_time = crate::compose::fallback::_the_stretch_of_time(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_free_time) {
        return Ok(v_free_time.clone());
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_reads_as_dither(&[v_clean.clone(), v_repaired.clone()])?) && rt::truthy(&crate::compose::fallback::_weighs_a_choice(&[v_clean.clone()])?)) {
        if ((rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_HEALTH_WORDS))? && !rt::truthy(&rt::method(&rt::g(n::G_HEALTH_MODIFIER), "search", &[v_clean.clone()], &[])?)) || { let mut r233 = false;
        'g233: for x234 in rt::iter(&rt::g(n::G_CHECK_PHRASES))? {
        let v_phrase = x234;
        if rt::contains(&v_clean, &v_phrase)? { r233 = true; break 'g233; }
        }
r233 }) {
            return Ok(self::_choose(&[rt::g(n::G_UNKNOWN_HEALTH), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_DITHER_YES_NO), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_DITHER_DECIDE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_DITHER_OPEN), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_DITHER_OPEN_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_DITHER_TWO_WAY_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_run_out(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_RUN_OUT_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&crate::compose::fallback::_only_the_stuck_phrase(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_HELP_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_choose(&[rt::g(n::G_HAND), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if (rt::truthy(&crate::compose::fallback::_news_above(&[v_memory.clone(), V::Bool(false)])?) || rt::truthy(&rt::call(&rt::g(n::G__a_subject_above), &[v_memory.clone()], &[])?) || rt::truthy(&crate::compose::fallback::_a_bad_line_above(&[v_memory.clone()])?)) {
            return Ok(self::_choose(&[rt::g(n::G_STUCK_AFTER_TROUBLE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if !(rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_stuck_line), "STUCK")?, "match", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::fallback::_a_start_ask(&[v_clean.clone()])?)) {
            return Ok(self::_choose(&[rt::g(n::G_DITHER_OPEN_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::truthy(&self::_a_problem_stated(&[v_clean.clone(), v_repaired.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_HAND), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_amount = rt::method(&rt::g(n::G_quantity), "reply_for", &[v_clean.clone(), v_memory.clone()], &[])?;
    if rt::truthy(&v_amount) {
        return Ok(v_amount.clone());
    }
    v_named_after = self::_named_after_reply(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_named_after) {
        return Ok(v_named_after.clone());
    }
    if rt::eq_str(&v_mood, "neutral") {
        v_own = crate::compose::fallback::_own_feeling(&[v_clean.clone()])?;
        if rt::truthy(&v_own) {
            return Ok(self::_choose(&[v_own.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_a_knock_on_oneself(&[v_clean.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_KNOCKED), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_a_knock_into_a_thing(&[v_clean.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_WALKED_INTO_POOL), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_a_mishap(&[v_clean.clone(), v_words.clone()])?) {
            return Ok(self::_choose(&[rt::g(n::G_MISHAP_BACK), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_summons = rt::get(&v_understood, rt::k(K + 113 /* summons */))?;
        if rt::truthy(&v_summons) {
            return Ok(self::_choose(&[crate::compose::fallback::_summons_pool(&[v_summons.clone(), v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_taken = rt::method(&rt::g(n::G_remark), "interest_reply_for", &[rt::get(&v_understood, rt::k(K + 114 /* taking_up */))?, v_memory.clone()], &[])?;
        if rt::truthy(&v_taken) {
            return Ok(v_taken.clone());
        }
        v_planned = rt::method(&rt::g(n::G_remark), "reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone(), { let o235 = rt::get(&v_understood, rt::k(K + 115 /* topics */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 55).clone() } }], &[])?;
        if rt::truthy(&v_planned) {
            return Ok(v_planned.clone());
        }
        v_arranged = rt::method(&rt::g(n::G_remark), "arranged_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_arranged) {
            return Ok(v_arranged.clone());
        }
        v_pool = crate::compose::fallback::_thing_done_pool(&[v_clean.clone()])?;
        if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&v_pool)) {
            return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_reported = rt::method(&rt::g(n::G_remark), "report_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_reported) {
            return Ok(v_reported.clone());
        }
        if (!rt::truthy(&v_asking) && rt::truthy(&self::reads_as_a_flat_habit(&[v_text.clone(), v_understood.clone()])?)) {
            return Ok(self::_choose(&[rt::g(n::G_HABIT_REPLY), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_together = rt::method(&rt::g(n::G_remark), "the_two_of_them", &[v_clean.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_together) {
            return Ok(v_together.clone());
        }
        v_of_theirs = rt::method(&rt::g(n::G_remark), "their_people_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_of_theirs) {
            return Ok(v_of_theirs.clone());
        }
        v_got_ahead = self::_a_thing_got_ahead(&[v_clean.clone()])?;
        if rt::truthy(&v_got_ahead) {
            return Ok(self::_choose(&[v_got_ahead.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_going_on = rt::method(&rt::g(n::G_remark), "their_mood_going_on_reply_for", &[v_clean.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_going_on) {
            return Ok(v_going_on.clone());
        }
        v_mooded = rt::method(&rt::g(n::G_remark), "their_mood_with_you_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_mooded) {
            return Ok(v_mooded.clone());
        }
        v_wear = rt::method(&rt::g(n::G_worn), "reads_as_worn", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?;
        if rt::truthy(&v_wear) {
            return Ok(self::_choose(&[rt::method(&rt::g(n::G_worn), "pool", &[v_wear.clone()], &[])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_disliked = crate::compose::fallback::the_dislike_ask(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_disliked) {
            return Ok(v_disliked.clone());
        }
        v_said_back = rt::method(&rt::g(n::G_ack), "reply", &[v_text.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_remark), "a_want_said_back", &[v_said_back.clone(), v_clean.clone()], &[])?) {
            v_theirs = rt::method(&rt::g(n::G_remark), "dependant_want_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
            if rt::truthy(&v_theirs) {
                return Ok(v_theirs.clone());
            }
        }
        v_told = self::_a_day_told_instead_of_the_receipt(&[v_said_back.clone(), v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_told) {
            return Ok(v_told.clone());
        }
        if rt::truthy(&v_said_back) {
            return Ok(v_said_back.clone());
        }
    }
    if rt::eq_str(&v_mood, "neutral") {
        v_of_theirs = rt::method(&rt::g(n::G_remark), "their_people_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_of_theirs) {
            return Ok(v_of_theirs.clone());
        }
        if rt::truthy(&self::_the_morning_has_a_clock(&[v_clean.clone()])?) {
            v_said = self::_the_time_said(&[v_clean.clone()])?;
            return Ok(self::_choose(&[self::_the_clock_pool(&[if rt::truthy(&v_said) { rt::method(&v_said, "group", &[V::Int(1)], &[])? } else { rt::k(K + 21 /*  */).clone() }])?, v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_said_back = rt::method(&rt::g(n::G_ack), "reply", &[v_text.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_remark), "a_want_said_back", &[v_said_back.clone(), v_clean.clone()], &[])?) {
            v_theirs = rt::method(&rt::g(n::G_remark), "dependant_want_reply_for", &[v_clean.clone(), v_words.clone(), v_memory.clone()], &[])?;
            if rt::truthy(&v_theirs) {
                return Ok(v_theirs.clone());
            }
        }
        v_told = self::_a_day_told_instead_of_the_receipt(&[v_said_back.clone(), v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_told) {
            return Ok(v_told.clone());
        }
        if rt::truthy(&v_said_back) {
            return Ok(v_said_back.clone());
        }
        v_shape = rt::method(&rt::g(n::G_trouble), "reads_as_trouble", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?;
        if rt::truthy(&v_shape) {
            v_said = self::_choose(&[rt::method(&rt::g(n::G_trouble), "pool", &[v_shape.clone(), v_clean.clone(), v_memory.clone()], &[])?, v_memory.clone(), v_clean.clone(), V::None])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    if rt::eq_str(&v_mood, "negative") {
        v_shape = rt::method(&rt::g(n::G_trouble), "reads_as_trouble", &[v_clean.clone(), v_words.clone(), v_repaired.clone()], &[])?;
        if (rt::eq_str(&v_shape, "sore") && !rt::truthy(&rt::method(&rt::g(n::G__CAUGHT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FRIGHTENED), "search", &[v_clean.clone()], &[])?)) {
            v_said = self::_choose(&[rt::method(&rt::g(n::G_trouble), "pool", &[v_shape.clone(), v_clean.clone(), v_memory.clone()], &[])?, v_memory.clone(), v_clean.clone(), V::None])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    v_landed = V::None;
    if !(rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?)) {
        v_landed = crate::compose::fallback::_the_news_landed(&[v_clean.clone()])?;
    }
    if rt::eq_str(&v_landed, "bad") {
        return Ok(self::_choose(&[rt::g(n::G_LANDED_BAD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::eq_str(&v_landed, "good") {
        return Ok(self::_choose(&[crate::compose::fallback::_says_only_what_they_said(&[rt::g(n::G_CONGRATS), v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::eq_str(&v_landed, "landed") {
        return Ok(self::_choose(&[rt::g(n::G_PENDING_LANDED), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    let _ = rt::import_from(crate::compose::toknow::ID, "ask_about_what_to_look_out_for")?;
    v_answered = crate::compose::toknow::ask_about_what_to_look_out_for(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_answered) {
        return Ok(v_answered.clone());
    }
    if (rt::is_none(&v_answered) && rt::truthy(&crate::compose::fallback::_an_open_result(&[v_clean.clone()])?)) {
        if rt::truthy(&crate::compose::fallback::_a_time_in_it(&[v_clean.clone()])?) {
            v_pool = rt::g(n::G_PENDING_WAITING);
        } else {
            if rt::truthy(&crate::compose::fallback::_a_guessed_result(&[v_clean.clone()])?) {
                v_pool = rt::g(n::G_PENDING_DOUBT);
            } else {
                v_pool = rt::g(n::G_PENDING_WHEN);
            }
        }
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&v_opens_with_hello) && rt::eq_str(&v_mood, "neutral")) {
        return Ok(self::_choose(&[rt::g(n::G_GREETING), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_reads_as_a_bad_stretch(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_BAD_STRETCH_REPLIES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_says_there_is_nothing_to_wear(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_NOTHING_TO_WEAR_REPLIES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_wear_ask_about_a_day(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?) {
        return Ok(self::_choose(&[self::_the_wear_pool_for_the_line(&[v_clean.clone(), v_repaired.clone(), v_text.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && !rt::truthy(&rt::method(&rt::g(n::G__A_CORRECTION), "match", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_swap), "rewritten", &[v_clean.clone(), v_memory.clone()], &[])?)) {
        return Ok(self::_choose(&[rt::g(n::G_UNKNOWN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::call(&rt::g(n::G_verdicts_a_thing), &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_NEGATIVE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_state = self::_body_state(&[v_clean.clone()])?;
    if !rt::truthy(&v_state) {
        v_repaired = { let o236 = rt::get(&v_understood, rt::k(K + 22 /* plain */))?; if rt::truthy(&o236) { o236 } else { rt::k(K + 21 /*  */).clone() } };
        if (rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_clean)) {
            v_state = self::_body_state(&[v_repaired.clone()])?;
        }
    }
    if rt::truthy(&v_state) {
        return Ok(self::_choose(&[rt::index(&rt::g(n::G_BODY_POOLS), &v_state)?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_pool = crate::compose::fallback::_thing_done_pool(&[v_clean.clone()])?;
    if (!rt::eq_str(&v_mood, "negative") && rt::truthy(&v_pool) && !rt::truthy(&self::_a_things_state(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "negative") && rt::truthy(&self::_a_things_state(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_THING_LOOKS_SAD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BIT_PAST_IT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&crate::compose::fallback::_a_thing_they_started(&[v_memory.clone(), V::Int(3)])?) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?) && !rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)) {
        return Ok(self::_choose(&[if rt::truthy(&crate::compose::fallback::_names_their_age(&[v_clean.clone()])?) { rt::g(n::G_NOT_TOO_OLD) } else { rt::g(n::G_NOT_FIT_ENOUGH) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_leaving), "reads_as_a_leave_with_a_trouble_in_it", &[v_clean.clone(), v_words.clone()], &[])?) {
        v_bye = rt::method(&rt::g(n::G_leaving), "pool", &[v_clean.clone(), v_words.clone()], &[("trouble_blocks", V::Bool(false)), ("memory", v_memory.clone())])?;
        if rt::truthy(&v_bye) {
            return Ok(self::_choose(&[v_bye.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::truthy(&crate::compose::fallback::_a_cost_somebody_asks(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_COST_SOMEBODY_ASKS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_lost = crate::compose::fallback::the_lost_ask_reply(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
    if rt::truthy(&v_lost) {
        return Ok(v_lost.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RESULT_WENT_WRONG), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_THING_CAME_OUT_WRONG), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PLAN_THAT_FELL_THROUGH), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_PLAN_THAT_FELL_THROUGH), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_state = if (rt::truthy(&rt::method(&rt::g(n::G_RESULT_WENT_WRONG), "search", &[v_clean.clone()], &[])?) || rt::eq_str(&v_mood, "positive")) { V::None } else { self::_a_state_of_theirs(&[v_clean.clone()])? };
    if rt::truthy(&v_state) {
        return Ok(self::_choose(&[if rt::eq_str(&v_state, "then") { rt::g(n::G_A_STATE_PAST) } else { rt::g(n::G_A_STATE_NOW) }, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_bad_time_told(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_BAD_TIME_TOLD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_day_asked_without_a_cheer(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_DAY_ASKED_PLAIN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_named = self::_a_name_told_reply(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    v_suggestion = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 120 /* suggestion */))? } else { V::None };
    if (rt::truthy(&v_suggestion) && !rt::truthy(&v_asking)) {
        v_who = rt::str(&{ let o237 = rt::get(&v_suggestion, rt::k(K + 45 /* who */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 21 /*  */).clone() } });
        if rt::truthy(&v_who) {
            return Ok(self::_choose(&[V::tuple({ let mut l238: Vec<V> = Vec::new();
            for x239 in rt::iter(&rt::g(n::G_A_SUGGESTED_BY_SOMEONE))? {
            let v_line = x239;
            l238.push(rt::method(&v_line, "format", &[], &[("who", v_who.clone())])?);
            }
l238 }), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(self::_choose(&[rt::g(n::G_A_SUGGESTED), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_thing_they_regret(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_THING_THEY_REGRET), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_betrayal(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_BETRAYAL), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_care = self::_a_care_home_line(&[v_understood.clone(), v_memory.clone()])?;
    if rt::truthy(&v_care) {
        return Ok(v_care.clone());
    }
    v_wrecked = rt::method(&rt::g(n::G_finding_out), "the_wrecked_form_reply", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_wrecked) {
        v_said = self::_choose(&[v_wrecked.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    v_sum_said = self::_a_sum_with_nothing_beside_it(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_sum_said) {
        return Ok(self::_choose(&[V::list({ let mut l240: Vec<V> = Vec::new();
        for x241 in rt::iter(&rt::g(n::G_A_SUM_STATED))? {
        let v_line = x241;
        l240.push(rt::method(&v_line, "format", &[], &[("said", v_sum_said.clone())])?);
        }
l240 }), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_rest = self::_the_rest_of_the_day(&[v_clean.clone(), v_memory.clone(), v_mood.clone()])?;
    if !rt::is_none(&v_rest) {
        return Ok(self::_choose(&[v_rest.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_reported = self::_a_report_from_elsewhere(&[v_clean.clone()])?;
    if !rt::is_none(&v_reported) {
        return Ok(self::_choose(&[v_reported.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::eq_str(&v_mood, "neutral") && rt::truthy(&self::_a_small_day(&[v_clean.clone(), v_memory.clone()])?) && !rt::truthy(&self::_just_asked_about_the_day(&[v_memory.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_SMALL_DAY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SORRY_ON_ITS_OWN), "match", &[rt::strip(&{ let o242 = v_clean.clone(); if rt::truthy(&o242) { o242 } else { rt::k(K + 21 /*  */).clone() } })?], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_SORRY_ON_ITS_OWN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DISMISSAL), "match", &[rt::strip(&{ let o243 = v_clean.clone(); if rt::truthy(&o243) { o243 } else { rt::k(K + 21 /*  */).clone() } })?], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_NEVER_MIND), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_takes_something_back(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_CORRECTION_TAKEN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_positive = crate::compose::fallback::_says_only_what_they_said(&[rt::g(n::G_POSITIVE), v_clean.clone()])?;
    if rt::eq_str(&v_mood, "neutral") {
        v_one_thing = rt::method(&rt::g(n::G_onething), "pool", &[v_clean.clone(), v_understood.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_one_thing) {
            return Ok(self::_choose(&[v_one_thing.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        let _ = rt::import_from(crate::compose::ID, "limit")?;
        v_narrowed = crate::compose::limit::a_limit_the_reading_missed(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_narrowed) {
            return Ok(v_narrowed.clone());
        }
    }
    if rt::truthy(&self::reads_as_no_pleasure(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_PLEASURE_GONE_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    return Ok(self::_choose(&[rt::index(&{ let mut d244 = rt::Dict::default();
rt::dict_put(&mut d244, rt::k(K + 37 /* positive */).clone(), v_positive.clone())?;
rt::dict_put(&mut d244, rt::k(K + 33 /* negative */).clone(), rt::g(n::G_NEGATIVE))?;
rt::dict_put(&mut d244, rt::k(K + 23 /* neutral */).clone(), rt::g(n::G_NEUTRAL))?;
V::dict(d244) }, &v_mood)?, v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__reply_for: rt::Sig = rt::Sig { name: "_reply_for", params: &["text", "memory", "understood", "verdict"], positional: 4, vararg: false, kwarg: false };

/// True when the line reports that somebody close lied, cheated or hid something from them.
///
/// "i found out hes been lying" and "turns out hes been texting his ex" are the same news, and so
/// is "my husband has been lying to me", which says nothing about finding out: the reading is the
/// wrong done by a person of theirs, and everything else here - the day pool, the cheer, the
/// receipt that says it back - is a reply to another kind of line.
pub fn _a_betrayal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_wrong = V::Undef;
    let mut v_after = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o245 = v_clean.clone(); if rt::truthy(&o245) { o245 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(22))?) {
        return Ok(V::Bool(false));
    }
    v_wrong = rt::method(&rt::g(n::G_A_WRONG_PLAIN), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_wrong) {
        v_wrong = rt::method(&rt::g(n::G_A_WRONG_SAID), "search", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_wrong) {
            return Ok(V::Bool(false));
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_WRONG_AIMED), "search", &[v_text.clone()], &[])?) {
            if rt::truthy(&rt::method(&rt::g(n::G_A_WRONG_ABOUT_A_THING), "match", &[rt::slice(&v_text, &rt::method(&v_wrong, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                return Ok(V::Bool(false));
            }
            if !rt::truthy(&rt::method(&rt::g(n::G_FOUND_IT_OUT), "search", &[v_text.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        }
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_WHO_DID_IT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_wrong, "start", &[], &[])?, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FOUND_OUT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_wrong, "start", &[], &[])?, &V::None)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_after = rt::slice(&v_text, &rt::method(&v_wrong, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 121).clone(), v_after.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HARM_ON_ME), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WHO_DID_IT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_betrayal: rt::Sig = rt::Sig { name: "_a_betrayal", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line tells the bot about something the person did and is sorry for.
pub fn _a_thing_they_regret(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_job = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o246 = v_clean.clone(); if rt::truthy(&o246) { o246 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(20))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_REGRET_DOING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_REGRET), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SNAPPED_A_PHOTO), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_job = if rt::truthy(&rt::method(&rt::g(n::G_A_MISTAKE), "search", &[v_text.clone()], &[])?) { rt::method(&rt::g(n::G_THE_JOB_NAMED), "search", &[v_text.clone()], &[])? } else { V::None };
    if (rt::truthy(&v_job) && !rt::contains(&rt::g(n::G_NOT_A_JOB_BUT_A_PERSON), &rt::method(&v_job, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HARM_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_ON_ME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_thing_they_regret: rt::Sig = rt::Sig { name: "_a_thing_they_regret", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The reply to somebody living in a care home, or None.
pub fn _a_care_home_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_care = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_several = V::Undef;
    let mut v_words = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_pool = V::Undef;
    v_care = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o248 = v_understood.clone(); if rt::truthy(&o248) { o248 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 122 /* care_home */))? } else { V::None };
    if !rt::isa(&v_care, &[B::dict]) {
        return Ok(V::None);
    }
    v_pronoun = rt::str(&{ let o249 = rt::get(&v_care, rt::k(K + 44 /* pronoun */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 123 /* they */).clone() } });
    v_several = V::Bool(rt::eq_str(&v_pronoun, "they"));
    v_words = { let mut d250 = rt::Dict::default();
rt::dict_put(&mut d250, rt::k(K + 123 /* they */).clone(), v_pronoun.clone())?;
rt::dict_put(&mut d250, rt::k(K + 124 /* them */).clone(), rt::k(K + 124 /* them */).clone())?;
rt::dict_put(&mut d250, rt::k(K + 125 /* their */).clone(), rt::k(K + 125 /* their */).clone())?;
rt::dict_put(&mut d250, rt::k(K + 126 /* is */).clone(), if rt::truthy(&v_several) { rt::k(K + 127 /* are */).clone() } else { rt::k(K + 126 /* is */).clone() })?;
V::dict(d250) };
    v_shape = rt::str(&{ let o251 = rt::get(&v_care, rt::k(K + 128 /* shape */))?; if rt::truthy(&o251) { o251 } else { rt::k(K + 21 /*  */).clone() } });
    if rt::eq_str(&v_shape, "bring") {
        v_pool = rt::g(n::G_A_CARE_HOME_BRING);
    } else {
        if rt::eq_str(&v_shape, "guilt") {
            v_pool = rt::g(n::G_A_CARE_HOME_GUILT);
        } else {
            if rt::eq_str(&v_shape, "visiting") {
                v_pool = rt::g(n::G_A_CARE_HOME_VISITING);
            } else {
                if rt::eq_str(&v_shape, "moved") {
                    v_pool = rt::g(n::G_A_CARE_HOME_MOVED);
                } else {
                    v_pool = rt::g(n::G_A_CARE_HOME);
                }
            }
        }
    }
    return Ok(self::_choose(&[V::tuple({ let mut l252: Vec<V> = Vec::new();
    for x253 in rt::iter(&v_pool)? {
    let v_line = x253;
    l252.push(rt::method(&v_line, "format", &[], &{ let mut w254: Vec<(&'static str, V)> = Vec::new(); w254.extend(rt::keywords(&v_words)?); w254 })?);
    }
l252 }), v_memory.clone(), rt::str(&{ let o255 = rt::get(&v_care, rt::k(K + 45 /* who */))?; if rt::truthy(&o255) { o255 } else { rt::k(K + 21 /*  */).clone() } }), V::None])?);
}
static SIG__a_care_home_line: rt::Sig = rt::Sig { name: "_a_care_home_line", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The question about the day, where the echo is only a receipt of it.
///
/// "i saw my sister at the weekend" is the store filing the visit, and the filing said back -
/// "Noted: you saw your sister at the weekend." - is the coldest reply in this file and says
/// nothing about the visit. A pool's own line ("Your sister is called Meg - noted.") is not a
/// receipt and keeps its turn, and neither does a hire, a win or a thing bought reach here.
pub fn _a_day_told_instead_of_the_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_back = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_care = V::Undef;
    let mut v_wrecked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::truthy(&v_said_back) || !rt::truthy(&rt::method(&rt::g(n::G_ack), "reads_as_a_receipt", &[v_said_back.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_named = self::_a_name_told_reply(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    if (rt::truthy(&self::_a_small_day_shape(&[v_clean.clone()])?) && rt::truthy(&self::_a_detail_of_a_bad_day(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(self::_choose(&[rt::g(n::G_A_BAD_TIME_TOLD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_thing_they_regret(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_THING_THEY_REGRET), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_betrayal(&[v_clean.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_BETRAYAL), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_care = self::_a_care_home_line(&[rt::get(&{ let o257 = v_memory.clone(); if rt::truthy(&o257) { o257 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* understood */))?, v_memory.clone()])?;
    if rt::truthy(&v_care) {
        return Ok(v_care.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HAVE_GOT_A_THING), "search", &[{ let o258 = v_clean.clone(); if rt::truthy(&o258) { o258 } else { rt::k(K + 21 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_just_asked_about_the_day(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_bad_time_told(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_BAD_TIME_TOLD), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&self::_a_day_asked_without_a_cheer(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_DAY_ASKED_PLAIN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if !rt::truthy(&self::_a_small_day(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_wrecked = rt::method(&rt::g(n::G_finding_out), "the_wrecked_form_reply", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_wrecked) {
        v_said = self::_choose(&[v_wrecked.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    v_rest = self::_the_rest_of_the_day(&[v_clean.clone(), v_memory.clone(), rt::default(n::G__the_rest_of_the_day, 2)])?;
    if rt::truthy(&v_rest) {
        return Ok(self::_choose(&[v_rest.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    return Ok(self::_choose(&[rt::g(n::G_A_SMALL_DAY), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__a_day_told_instead_of_the_receipt: rt::Sig = rt::Sig { name: "_a_day_told_instead_of_the_receipt", params: &["said_back", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// True for a line that measures the person against other people.
///
/// A short line, no question in it, a crowd in it, a milestone in it, and the frame that makes
/// the milestone a comparison (see CROWD_ORDER). The exclusions are the crowds that are not a
/// measuring stick: one doing something to the person, one cheering their news, and one that is
/// a plan for the evening.
pub fn _the_crowd_is_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o259 = v_clean.clone(); if rt::truthy(&o259) { o259 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(16))?) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_CROWD), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_MILESTONE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_CROWD_ORDER), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CROWD_AHEAD), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_crowd_is_ahead: rt::Sig = rt::Sig { name: "_the_crowd_is_ahead", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for the rest of a day the turn before was about, or None.
///
/// The line has to be an account of the day on its own, which is the same reading the flat pool
/// takes: a subject with something asked about it, a plan or a question has had its own reply
/// higher up and never reaches here. Then the turn before decides which day it is part of - a
/// good one, so the reply adds to it instead of asking for its best bit, or a hard one, so the
/// reply carries it instead of congratulating the person on it.
pub fn _the_rest_of_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mood = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_was = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || rt::eq_str(&v_mood, "negative")) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_small_day(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l260: Vec<V> = Vec::new();
    for x261 in rt::iter(&{ let o262 = rt::get(&v_memory, rt::k(K + 41 /* turns */))?; if rt::truthy(&o262) { o262 } else { V::list(vec![]) } })? {
    let v_t = x261;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l260.push(v_t.clone());
    }
l260 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_was = crate::compose::fallback::_matchable(&[rt::str(&{ let o263 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 52 /* user */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 21 /*  */).clone() } })])?;
    if !rt::truthy(&v_was) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::fallback::_a_good_time(&[v_was.clone(), V::None])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[rt::str(&{ let o264 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 42 /* bot */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 21 /*  */).clone() } }), V::tuple(vec![rt::g(n::G_A_GOOD_TIME), rt::g(n::G_A_GOOD_TIME_IN_A_CARE_THREAD)])])?)) {
        return Ok(rt::g(n::G_A_REST_OF_A_GOOD_DAY));
    }
    if rt::truthy(&crate::compose::fallback::_in_a_pool(&[rt::str(&{ let o265 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 42 /* bot */))?; if rt::truthy(&o265) { o265 } else { rt::k(K + 21 /*  */).clone() } }), V::tuple(vec![rt::g(n::G_LOW_DAY_REPLIES)])])?) {
        return Ok(rt::g(n::G_A_REST_OF_A_HARD_DAY));
    }
    if rt::contains(&rt::g(n::G_A_HARD_DAY_MOOD), &self::_an_emotion(&[v_was.clone()])?)? {
        return Ok(rt::g(n::G_A_REST_OF_A_HARD_DAY));
    }
    return Ok(V::None);
}
static SIG__the_rest_of_the_day: rt::Sig = rt::Sig { name: "_the_rest_of_the_day", params: &["clean", "memory", "mood"], positional: 3, vararg: false, kwarg: false };

/// The emotion the understanding engine reads in a line, or None.
pub fn _an_emotion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let r266: Result<(), rt::Exc> = 't266: {
        return Ok({ let o267 = rt::tr!('t266, crate::understanding::kinds::emotion_of(&[v_clean.clone()])); if rt::truthy(&o267) { o267 } else { V::None } });
        Ok(())
    };
    if let Err(e266) = r266 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__an_emotion: rt::Sig = rt::Sig { name: "_an_emotion", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's own last line was already the question about the day.
///
/// "we had a takeaway last night" / "it was nice not cooking" was asked how it went twice, which
/// reads as not listening to the answer. The bot's last line is the test, so the second turn is
/// left to the rest of the chain.
pub fn _just_asked_about_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l268: Vec<V> = Vec::new();
    for x269 in rt::iter(&{ let o270 = rt::get(&{ let o272 = v_memory.clone(); if rt::truthy(&o272) { o272 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* turns */))?; if rt::truthy(&o270) { o270 } else { V::list(vec![]) } })? {
    let v_t = x269;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l268.push(v_t.clone());
    }
l268 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(crate::compose::fallback::_in_a_pool(&[rt::str(&{ let o273 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 42 /* bot */))?; if rt::truthy(&o273) { o273 } else { rt::k(K + 21 /*  */).clone() } }), V::tuple(vec![rt::g(n::G_A_SMALL_DAY)])])?);
}
static SIG__just_asked_about_the_day: rt::Sig = rt::Sig { name: "_just_asked_about_the_day", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the day belongs to somebody else, or to a childhood that is not this day.
///
/// One predication is enough: whoever comes first in the line is the one the day is about, so
/// "my husband cornered me" is his doing and "i told my mum" is hers, and a line that names no
/// speaker at all ("my marriage ended", "someone drove into the back of my car") is not an
/// account of the person's own day.
pub fn _a_day_of_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_who = V::Undef;
    let mut v_mine = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHILDHOOD_MEMORY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_who = rt::method(&rt::g(n::G_SOMEONE_ELSE_NAMED), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_who) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_VISIT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_mine = rt::method(&rt::g(n::G_THEIR_OWN_DOING), "search", &[v_text.clone()], &[])?;
    return Ok(V::Bool((rt::is_none(&v_mine) || rt::lt(&rt::method(&v_who, "start", &[], &[])?, &rt::method(&v_mine, "start", &[], &[])?)?)));
}
static SIG__a_day_of_someone_else: rt::Sig = rt::Sig { name: "_a_day_of_someone_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line holds a thing or a time, not only a verb and a modifier.
pub fn _a_thing_happened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_doing = V::Undef;
    let mut v_rest = V::Undef;
    v_doing = rt::method(&rt::g(n::G_PAST_DOING), "search", &[v_text.clone()], &[])?;
    v_rest = if rt::is_none(&v_doing) { v_text.clone() } else { rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_doing, "start", &[], &[])?, &V::None)?, rt::k(K + 16 /*   */))?, &rt::slice(&v_text, &rt::method(&v_doing, "end", &[], &[])?, &V::None, &V::None)?)? };
    return Ok(V::Bool(rt::truthy(&V::list({ let mut l274: Vec<V> = Vec::new();
    for x275 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x275;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_A_BARE_MODIFIER), &v_word)?) { continue; }
    l274.push(v_word.clone());
    }
l274 }))));
}
static SIG__a_thing_happened: rt::Sig = rt::Sig { name: "_a_thing_happened", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool for a place secured in something still to come, or None.
pub fn _a_thing_got_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o276 = v_clean.clone(); if rt::truthy(&o276) { o276 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_THING_GOT_AHEAD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOT_AHEAD_GONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GOT_AHEAD_NOT_A_DATE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MONTH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DATE_AHEAD), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_A_BOOKING_AHEAD_DATED));
    }
    return Ok(rt::g(n::G_A_BOOKING_AHEAD));
}
static SIG__a_thing_got_ahead: rt::Sig = rt::Sig { name: "_a_thing_got_ahead", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a statement of a problem and nothing else.
///
/// Both the line as typed and the reading's repaired text are tried, for the same reason
/// `_asks_for_help` tries both: the reader puts the words back ("i hav a problem" -> "i have a
/// problem", "ive got a problm" -> "i've got a problem"), and the patterns are written for
/// ordinary words.
pub fn _a_problem_stated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_bare = V::Undef;
    'l278: for x277 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone()]))? {
        v_line = x277;
        v_bare = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 133 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 16 /*   */).clone(), rt::lower(&rt::str(&{ let o279 = v_line.clone(); if rt::truthy(&o279) { o279 } else { rt::k(K + 21 /*  */).clone() } }))?], &[])?)?], &[])?;
        if (rt::truthy(&v_bare) && (rt::truthy(&rt::method(&rt::g(n::G_PROBLEM_STATED), "match", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_UP), "match", &[v_bare.clone()], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_problem_stated: rt::Sig = rt::Sig { name: "_a_problem_stated", params: &["clean", "repaired"], positional: 2, vararg: false, kwarg: false };

/// True when the line says there is nothing to put on, with no occasion named in the tables.
pub fn _says_there_is_nothing_to_wear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    'l281: for x280 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone(), v_text.clone()]))? {
        v_line = x280;
        v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o282 = v_line.clone(); if rt::truthy(&o282) { o282 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_NOTHING_TO_WEAR), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_there_is_nothing_to_wear: rt::Sig = rt::Sig { name: "_says_there_is_nothing_to_wear", params: &["clean", "repaired", "text"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks what to put on and has a day to put it on for.
///
/// The ask has to be part of a longer line, because the ask on its own is `_bare_pick`'s and
/// already has its pool; this is the line that says the occasion first and asks after.
///
/// All three readings are tried: `clean` is the line with the filler taken out and the ask read
/// off it, so "im going to a do at the golf club and i have no idea what to wear" arrives here
/// as the occasion alone and the ask in `understood["ask"]`, and only `text` still has both.
pub fn _a_wear_ask_about_a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    'l284: for x283 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone(), v_text.clone()]))? {
        v_line = x283;
        v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o285 = v_line.clone(); if rt::truthy(&o285) { o285 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_WEAR_ASK), "search", &[v_said.clone()], &[])?)) {
            continue 'l284;
        }
        v_rest = rt::method(&rt::g(n::G_WEAR_ASK), "sub", &[rt::k(K + 16 /*   */).clone(), v_said.clone()], &[("count", V::Int(1))])?;
        if rt::truthy(&rt::b(B::re_findall, &[rt::k(K + 134 /* [a-z']{2,} */).clone(), v_rest.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_wear_ask_about_a_day: rt::Sig = rt::Sig { name: "_a_wear_ask_about_a_day", params: &["clean", "repaired", "text"], positional: 3, vararg: false, kwarg: false };

/// The wear pool that fits the weather the line itself named, or the general one.
pub fn _the_wear_pool_for_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 16 /*   */), { let mut l286: Vec<V> = Vec::new();
    for x287 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone(), v_text.clone()]))? {
    let v_line = x287;
    l286.push(rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o288 = v_line.clone(); if rt::truthy(&o288) { o288 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?);
    }
l286 })?;
    if rt::truthy(&rt::method(&rt::g(n::G_WEATHER_WET), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_BARE_PICK_WEAR_WET));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COLD_FIGURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WEATHER_COLD), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_BARE_PICK_WEAR_COLD));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOT_FIGURE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WEATHER_HOT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WEATHER_SUN), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_BARE_PICK_WEAR_HOT));
    }
    return Ok(rt::g(n::G_WEAR_WHEN_NOTHING_ANSWERS));
}
static SIG__the_wear_pool_for_the_line: rt::Sig = rt::Sig { name: "_the_wear_pool_for_the_line", params: &["clean", "repaired", "text"], positional: 3, vararg: false, kwarg: false };

/// True for a short, flat account of a day of the person's own that went neither way.
///
/// The shape first, then what the line feels like: a day that went well has its own warm pool, and
/// a day that went badly is met rather than congratulated. This can only replace the intake form,
/// because everything with a reading of its own has already had its turn above.
pub fn _a_small_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_read = V::Undef;
    if !rt::truthy(&self::_a_small_day_shape(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o289 = v_clean.clone(); if rt::truthy(&o289) { o289 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 65 /* understood */))? } else { V::None };
    if (rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 120 /* suggestion */))?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_a_good_time(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_detail_about_what_was_said(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LOOKING_BACK), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&rt::get(&{ let o291 = rt::get(&{ let o293 = v_memory.clone(); if rt::truthy(&o293) { o293 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* understood */))?; if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 135 /* polarity */))?, &V::Int(-1)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_thing_got_ahead(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_remark), "THEIR_NAME_AGE")?, "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_remark), "THEIR_NAME")?, "match", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_day_of_someone_else(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_problem_stated(&[v_text.clone(), V::None])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_a_thing_happened(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SUBJECT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_DOING), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?) && rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(10))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_DONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_SAID), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_thing_they_regret(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SYMPTOM_PHRASE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_LINE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HURT_MYSELF), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WENT_WRONG), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_remark), "done_to_me", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_a_mishap_to_ask_about(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_DONE_WRONG), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BAD_THING_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HAND_OUT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_the_day_was_already_bad(&[v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_onething), "A_MEDS")?, "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_onething), "A_MEDS_CHANGE")?, "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_onething), "A_MEDS_MINE")?, "match", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::getattr(&rt::g(n::G_onething), "A_MEDS_SYMPTOM")?, "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_BAD_DAY_ANYWAY), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_small_day: rt::Sig = rt::Sig { name: "_a_small_day", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a clause that only adds to the line before it: "it was yesterday".
///
/// The pleasantry this stands down is the answer to a question about a day, so it is kept when
/// the bot has just asked one: "how was it, overall?" then "it was ok" is the answer, not a
/// detail. What makes the line a detail is that the answer before it was advice or sympathy -
/// the bot was talking about the ankle, not asking about the day.
pub fn _a_detail_about_what_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last_bot = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_DETAIL_OPENING), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l294: Vec<V> = Vec::new();
    for x295 in rt::iter(&{ let o296 = rt::get(&{ let o298 = v_memory.clone(); if rt::truthy(&o298) { o298 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* turns */))?; if rt::truthy(&o296) { o296 } else { V::list(vec![]) } })? {
    let v_turn = x295;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l294.push(v_turn.clone());
    }
l294 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_last_bot = rt::str(&{ let o299 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 42 /* bot */))?; if rt::truthy(&o299) { o299 } else { rt::k(K + 21 /*  */).clone() } });
    if rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_last_bot.clone(), V::tuple(vec![rt::g(n::G_A_SMALL_DAY)])])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SYMPATHY), "search", &[rt::lower(&v_last_bot)?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_before = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o300 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 52 /* user */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool({ let mut r301 = false;
    'g301: for x302 in rt::iter(&V::tuple(vec![rt::g(n::G_HARM_ANYWHERE), rt::g(n::G_NEGATIVE_LINE), rt::g(n::G_BAD_DAY_ANYWAY), rt::g(n::G_A_DAY_WENT_WRONG), rt::g(n::G__A_BODY_UNWELL)]))? {
    let v_reading = x302;
    if rt::truthy(&rt::method(&v_reading, "search", &[v_before.clone()], &[])?) { r301 = true; break 'g301; }
    }
r301 }));
}
static SIG__a_detail_about_what_was_said: rt::Sig = rt::Sig { name: "_a_detail_about_what_was_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is this line the name of a dish rather than a report of something done?
///
/// Asked of the understanding engine's own reading, not of a word list: a line it read as
/// cooking or food-and-drink is a subject the knowledge base answers, and "packed lunch for a
/// vegan" is a question about lunch however it opens.
pub fn _a_dish_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_understood = V::Undef;
    let mut v_topics = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_DISH_PARTICIPLE), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_DISH_DETERMINER), &rt::index(&v_words, &V::Int(1))?)? {
        return Ok(V::Bool(false));
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 65 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_topics = rt::b(B::set, &[{ let o303 = rt::get(&v_understood, rt::k(K + 115 /* topics */))?; if rt::truthy(&o303) { o303 } else { rt::k(K + 55).clone() } }], &[])?;
    if rt::isa(&rt::get(&v_understood, rt::k(K + 136 /* topic */))?, &[B::str]) {
        let _ = rt::method(&v_topics, "add", &[rt::index(&v_understood, rt::k(K + 136 /* topic */))?], &[])?;
    }
    return Ok(V::Bool(rt::meets(&v_topics, &rt::g(n::G_FOOD_TOPICS))?));
}
static SIG__a_dish_name: rt::Sig = rt::Sig { name: "_a_dish_name", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// A thing done said without the "i": "booked the hotel last night", "paid the deposit".
///
/// The dropped pronoun is what makes this the composer's line rather than the knowledge base's.
/// A card cannot tell "booked the hotel last night" from "how do i book a hotel" - both hold the
/// word "hotel" and the word "book" - but a past tense in the first word is a report, and the
/// whole line is then a thing done with nothing to advise. A line with its subject ("i booked the
/// hotel last night") is not this: the answers module can still tell it from the how-to, and the
/// composer only takes what nothing else can read.
pub fn _a_report_with_no_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_DONE_VERB), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HARM_ANYWHERE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r304 = false;
    'g304: for x305 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::Int(3), &V::None)?)? {
    let v_w = x305;
    if rt::contains(&rt::g(n::G_DONE_NOT_THIS), &v_w)? { r304 = true; break 'g304; }
    }
r304 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_dish_name(&[v_clean.clone(), v_words.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    if !rt::eq_str(&rt::index(&crate::compose::fallback::_thing_done_scan(&[v_clean.clone()])?, &V::Int(0))?, "done") {
        return Ok(V::Bool(false));
    }
    let r306: Result<(), rt::Exc> = 't306: {
        v_reply = rt::tr!('t306, self::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)]));
        Ok(())
    };
    if let Err(e306) = r306 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G__THING_DONE_LINES), &v_reply)?));
}
static SIG__a_report_with_no_pronoun: rt::Sig = rt::Sig { name: "_a_report_with_no_pronoun", params: &["clean", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line with its chat-speak put right, as the reading made it, or "" for none.
///
/// The reading is the arbiter's own (`memory["understood"]`) when it is this turn's, so the
/// router asks for no second reading of the line; a reading that fails claims no repair.
pub fn _repaired_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let r307: Result<(), rt::Exc> = 't307: {
        v_read = rt::tr!('t307, rt::get(&v_memory, rt::k(K + 65 /* understood */)));
        if (rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::tr!('t307, rt::get(&v_read, rt::k(K + 22 /* plain */))))) {
            return Ok(rt::str(&rt::tr!('t307, rt::index(&v_read, rt::k(K + 22 /* plain */)))));
        }
        v_read = rt::tr!('t307, rt::call(&rt::g(n::G_understand), &[v_text.clone(), v_memory.clone()], &[]));
        return Ok(rt::str(&{ let o308 = rt::tr!('t307, rt::get(&{ let o310 = v_read.clone(); if rt::truthy(&o310) { o310 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* plain */))); if rt::truthy(&o308) { o308 } else { rt::k(K + 21 /*  */).clone() } }));
        Ok(())
    };
    if let Err(e307) = r307 {
        {
            return Ok(rt::k(K + 21 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG__repaired_of: rt::Sig = rt::Sig { name: "_repaired_of", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Does the composer read this whole line, whatever any topic entry matching it says?
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o311 = v_text.clone(); if rt::truthy(&o311) { o311 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    let r312: Result<(), rt::Exc> = 't312: {
        if rt::truthy(&rt::tr!('t312, crate::compose::fallback::reads_as_a_report(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, rt::method(&rt::g(n::G_remark), "regret_reply_for", &[v_clean.clone(), rt::tr!('t312, rt::split(&v_clean)), v_memory.clone(), rt::tr!('t312, self::_repaired_of(&[v_text.clone(), v_memory.clone()]))], &[]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, self::_a_report_with_no_pronoun(&[v_clean.clone(), v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, rt::method(&rt::g(n::G_why), "takes_as_it_comes", &[v_text.clone(), v_memory.clone()], &[]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_verdict_line(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, crate::compose::safetyask::reply_for(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(!rt::truthy(&rt::tr!('t312, crate::compose::fallback::_after_safety(&[v_memory.clone(), v_clean.clone(), rt::tr!('t312, rt::get(&v_memory, rt::k(K + 65 /* understood */)))])))));
        }
        if rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_verdict_on_their_plan(&[v_clean.clone(), v_memory.clone(), V::Bool(false)]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_place_asked_about(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::tr!('t312, crate::compose::fallback::reads_as_if_i_saw(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        if (!rt::tr!('t312, rt::contains(&rt::str(&{ let o313 = v_text.clone(); if rt::truthy(&o313) { o313 } else { rt::k(K + 21 /*  */).clone() } }), rt::k(K + 0 /* ? */))) && rt::truthy(&rt::tr!('t312, rt::method(&rt::g(n::G_trouble), "answers_a_strain_question", &[v_clean.clone(), v_memory.clone()], &[])))) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_declined_plan(&[rt::tr!('t312, rt::call(&rt::g(n::G__plain), &[v_clean.clone()], &[])), V::Bool(true)]))) && (rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_hard_week(&[v_memory.clone()]))) || !rt::truthy(&rt::tr!('t312, crate::compose::fallback::_the_turn_before_was_a_heavy_one(&[v_memory.clone(), rt::tr!('t312, rt::call(&rt::g(n::G__plain), &[v_clean.clone()], &[]))])))) && !(rt::truthy(&rt::tr!('t312, crate::compose::fallback::_a_plan_on_the_table(&[v_memory.clone()]))) && !rt::truthy(&rt::tr!('t312, crate::compose::fallback::_the_line_cancels(&[rt::tr!('t312, rt::call(&rt::g(n::G__plain), &[v_clean.clone()], &[]))]))))) {
            return Ok(V::Bool(!rt::truthy(&rt::tr!('t312, crate::compose::fallback::_after_safety(&[v_memory.clone(), v_clean.clone(), rt::tr!('t312, rt::get(&v_memory, rt::k(K + 65 /* understood */)))])))));
        }
        if !rt::truthy(&rt::tr!('t312, rt::method(&rt::g(n::G_handoff), "takes_as_it_comes", &[v_text.clone(), v_memory.clone()], &[]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::truthy(&rt::tr!('t312, crate::compose::fallback::_after_safety(&[v_memory.clone(), v_clean.clone(), rt::tr!('t312, rt::get(&v_memory, rt::k(K + 65 /* understood */)))])))));
        Ok(())
    };
    if let Err(e312) = r312 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The names and the person, when the line is only a name: ("Jack and Emma", "kids", True).
///
/// The third part is whether the names are more than one, because "Jack and Emma" is they and
/// "June" is she or he: the pronoun comes from the person word the same way the name reader
/// does it, so nothing here guesses.
pub fn _a_name_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_person = V::Undef;
    let mut v_names = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_spoken = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o314 = v_clean.clone(); if rt::truthy(&o314) { o314 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 138 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 0 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_A_NAMES_TOLD), "search", &[v_said.clone()], &[])?;
    v_person = if rt::truthy(&v_match) { rt::method(&v_match, "group", &[rt::k(K + 139 /* person */).clone()], &[])? } else { rt::k(K + 21 /*  */).clone() };
    if !rt::truthy(&v_match) {
        v_match = rt::method(&rt::g(n::G_A_NAME_A_HOUSEHOLD_TAKES), "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
    }
    v_names = V::list({ let mut l315: Vec<V> = Vec::new();
    for x316 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 140 /* \\s*(?:,|and)\\s* */).clone(), rt::method(&v_match, "group", &[rt::k(K + 141 /* names */).clone()], &[])?], &[])?)? {
    let v_word = x316;
    l315.push(rt::strip(&v_word)?);
    }
l315 });
    v_kept = V::list(vec![]);
    'l318: for x317 in rt::iter(&v_names)? {
        v_word = x317;
        if (!rt::truthy(&v_word) || rt::le(&rt::b(B::set, &[rt::split(&v_word)?], &[])?, &rt::g(n::G_NOT_A_NAME_WORD))?) {
            break 'l318;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    v_names = v_kept.clone();
    if !rt::truthy(&v_names) {
        return Ok(V::None);
    }
    if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(1)) {
        v_spoken = rt::method(&rt::index(&v_names, &V::Int(0))?, "title", &[], &[])?;
    } else {
        v_spoken = rt::add(&rt::add(&rt::join(rt::k(K + 142 /* ,  */), { let mut l319: Vec<V> = Vec::new();
        for x320 in rt::iter(&rt::slice(&v_names, &V::None, &V::Int(-1), &V::None)?)? {
        let v_word = x320;
        l319.push(rt::method(&v_word, "title", &[], &[])?);
        }
l319 })?, rt::k(K + 143 /*  and  */))?, &rt::method(&rt::index(&v_names, &V::Int(-1))?, "title", &[], &[])?)?;
    }
    if (rt::truthy(&v_person) && !rt::contains(&rt::g(n::G_THE_PEOPLE), &v_person)? && !rt::contains(&v_person, rt::k(K + 144 /* - */))?) {
        v_person = rt::k(K + 21 /*  */).clone();
    }
    return Ok(V::tuple(vec![v_spoken.clone(), v_person.clone(), V::Bool(rt::gt(&V::int(rt::len(&v_names)?), &V::Int(1))?)]));
}
static SIG__a_name_told: rt::Sig = rt::Sig { name: "_a_name_told", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The reply to a name that came from somebody, or None.
pub fn _named_after_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_words = V::Undef;
    let mut v_lines = V::Undef;
    v_said = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o321 = v_clean.clone(); if rt::truthy(&o321) { o321 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_NAMED_AFTER), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_who = rt::method(&v_found, "group", &[rt::k(K + 45 /* who */).clone()], &[])?;
    if rt::contains(rt::k(K + 145), &v_who)? {
        return Ok({ let o322 = self::_choose(&[rt::g(n::G_A_NAMED_AFTER_THEM), v_memory.clone(), v_clean.clone(), V::None])?; if rt::truthy(&o322) { o322 } else { V::None } });
    }
    v_words = rt::split(&v_who)?;
    if rt::contains(&rt::g(n::G_A_POSSESSIVE_OF_MINE), &rt::index(&v_words, &V::Int(0))?)? {
        v_who = rt::add(rt::k(K + 48 /* your  */), &rt::index(&v_words, &V::Int(1))?)?;
    }
    v_lines = V::list({ let mut l323: Vec<V> = Vec::new();
    for x324 in rt::iter(&rt::g(n::G_A_NAMED_AFTER))? {
    let v_line = x324;
    l323.push(rt::method(&rt::g(n::G_remark), "fill_person", &[rt::method(&v_line, "replace", &[rt::k(K + 49 /* {who} */).clone(), v_who.clone()], &[])?, rt::index(&v_words, &V::Int(-1))?], &[])?);
    }
l323 });
    return Ok({ let o325 = self::_choose(&[v_lines.clone(), v_memory.clone(), v_clean.clone(), V::None])?; if rt::truthy(&o325) { o325 } else { V::None } });
}
static SIG__named_after_reply: rt::Sig = rt::Sig { name: "_named_after_reply", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that is only a name, said back and asked about, or None.
pub fn _a_name_told_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_told = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_person = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_lines = V::Undef;
    v_told = self::_a_name_told(&[v_clean.clone()])?;
    if !rt::truthy(&v_told) {
        return Ok(V::None);
    }
    let w326 = v_told.clone();
    let u326 = rt::unpack(&w326, 3)?;
    v_spoken = u326[0].clone();
    v_person = u326[1].clone();
    v_plural = u326[2].clone();
    if !rt::truthy(&v_person) {
        return Ok({ let o327 = self::_choose(&[V::list({ let mut l328: Vec<V> = Vec::new();
        for x329 in rt::iter(&rt::g(n::G_A_NAME_STORY))? {
        let v_line = x329;
        l328.push(rt::method(&v_line, "replace", &[rt::k(K + 146 /* {names} */).clone(), v_spoken.clone()], &[])?);
        }
l328 }), v_memory.clone(), v_clean.clone(), V::None])?; if rt::truthy(&o327) { o327 } else { V::None } });
    }
    v_lines = V::list({ let mut l330: Vec<V> = Vec::new();
    for x331 in rt::iter(&rt::g(n::G_A_NAME_TOLD))? {
    let v_line = x331;
    l330.push(rt::method(&rt::g(n::G_remark), "fill_person", &[rt::method(&v_line, "replace", &[rt::k(K + 146 /* {names} */).clone(), v_spoken.clone()], &[])?, if rt::truthy(&v_plural) { rt::k(K + 147 /* kids */).clone() } else { v_person.clone() }], &[])?);
    }
l330 });
    return Ok({ let o332 = self::_choose(&[v_lines.clone(), v_memory.clone(), v_clean.clone(), V::None])?; if rt::truthy(&o332) { o332 } else { V::None } });
}
static SIG__a_name_told_reply: rt::Sig = rt::Sig { name: "_a_name_told_reply", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// "now", "then" or None: what is true of the person rather than what they did.
///
/// A line here has the person as its subject and a word of state in it ("self employed",
/// "on a diet", "married") and no past doing of its own, so there is no day to ask about.
/// The day marker is what makes a line an account again: "work was ok today" is a day had.
pub fn _a_state_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_rest = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o333 = v_text.clone(); if rt::truthy(&o333) { o333 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SUBJECT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_STATE_NOT_A_DOING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::g(n::G_BARE_STATE), "sub", &[rt::k(K + 16 /*   */).clone(), rt::method(&rt::g(n::G_STATE_NOT_A_DOING), "sub", &[rt::k(K + 16 /*   */).clone(), v_text.clone()], &[])?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PAST_DOING), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_STATE_THEN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STATE_IN_THE_PAST), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 119 /* then */).clone());
    }
    return Ok(rt::k(K + 148 /* now */).clone());
}
static SIG__a_state_of_theirs: rt::Sig = rt::Sig { name: "_a_state_of_theirs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own line reads as a day that went badly.
pub fn _a_day_said_badly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o334 = v_text.clone(); if rt::truthy(&o334) { o334 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 138 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 0 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SAID_BADLY), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_day_said_badly: rt::Sig = rt::Sig { name: "_a_day_said_badly", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The last turn that has a reply on it, or None.
///
/// The turn being composed is already on the record with an empty bot line by the time this file
/// reads it, so `turns[-1]` is the line being answered and not the exchange before it. Every
/// reading of "the line before this one" in this file has to look for the last turn that has a
/// bot line, or it reads the wrong turn - which is how the bad-day guard came out false on the
/// very row it was written for ("sorry, bad day" then "sorry, it was the meeting").
pub fn _the_last_exchange(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l335: Vec<V> = Vec::new();
    for x336 in rt::iter(&{ let o337 = rt::get(&{ let o339 = v_memory.clone(); if rt::truthy(&o339) { o339 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* turns */))?; if rt::truthy(&o337) { o337 } else { V::list(vec![]) } })? {
    let v_t = x336;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l335.push(v_t.clone());
    }
l335 });
    'l341: for x340 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x340;
        if rt::truthy(&rt::strip(&rt::str(&{ let o342 = rt::get(&v_turn, rt::k(K + 42 /* bot */))?; if rt::truthy(&o342) { o342 } else { rt::k(K + 21 /*  */).clone() } }))?) {
            return Ok(v_turn.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_last_exchange: rt::Sig = rt::Sig { name: "_the_last_exchange", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's own last line already met a bad day.
///
/// "sorry, bad day" / "sorry, it was the meeting": the second line names what went wrong in the
/// day the bot has just answered with sympathy, and the cheer that follows it ("Good to hear.
/// What was the best bit?") reads as not having heard the first line at all. The bot's own last
/// reply is the test, so a day that has already gone badly is only read as one while it is still
/// on the table; a chat the bot has moved on from is left to the rest of the chain.
pub fn _the_day_was_already_bad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_last = V::Undef;
    v_seen = self::_the_last_exchange(&[v_memory.clone()])?;
    if rt::is_none(&v_seen) {
        return Ok(V::Bool(false));
    }
    v_last = rt::str(&{ let o343 = rt::get(&v_seen, rt::k(K + 42 /* bot */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 21 /*  */).clone() } });
    if rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_last.clone(), V::tuple(vec![rt::g(n::G_LOW_DAY_REPLIES), rt::g(n::G_NEGATIVE), rt::g(n::G_A_BAD_TIME_TOLD), rt::g(n::G_A_THING_CAME_OUT_WRONG), rt::g(n::G_A_PLAN_THAT_FELL_THROUGH), rt::g(n::G_A_DAY_ASKED_PLAIN)])])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BOT_WAS_SORRY), "search", &[rt::slice(&v_last, &V::None, &V::Int(80), &V::None)?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_day_said_badly(&[rt::get(&v_seen, rt::k(K + 52 /* user */))?])?);
}
static SIG__the_day_was_already_bad: rt::Sig = rt::Sig { name: "_the_day_was_already_bad", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this line is the detail of a day the person has already said went badly.
///
/// Narrower than `_the_day_was_already_bad` on purpose: the bot says something sympathetic after
/// a great many lines, and the cheer for a haircut after a boiler is a new day, not a detail of
/// the old one. What makes it a detail is the person's own line before it - a day read as one
/// gone badly - and the short shape of this one.
pub fn _a_detail_of_a_bad_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_seen = V::Undef;
    v_seen = self::_the_last_exchange(&[v_memory.clone()])?;
    if rt::is_none(&v_seen) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[rt::lower(&rt::str(&v_text))?], &[])?)) {
        return Ok(V::Bool(rt::truthy(&self::_a_detail_about_what_was_said(&[v_text.clone(), v_memory.clone()])?)));
    }
    return Ok(self::_a_day_said_badly(&[rt::get(&v_seen, rt::k(K + 52 /* user */))?])?);
}
static SIG__a_detail_of_a_bad_day: rt::Sig = rt::Sig { name: "_a_detail_of_a_bad_day", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True for a sum the person was given, paid, earned or refunded rather than asked to judge.
pub fn _money_came_to_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    if rt::meets(&v_words, &rt::g(n::G_MONEY_IN_NOUNS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MONEY_IN_SHAPES), "search", &[v_text.clone()], &[])?)));
}
static SIG__money_came_to_them: rt::Sig = rt::Sig { name: "_money_came_to_them", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The figure, said back the way they wrote it, for a sum of money stated with no question.
///
/// Three ways for a line to say the figure is money: a currency mark, a price word ("paid", "the
/// quote came to", "the fee"), or a price verb with a thing in front of it ("my new sofa was
/// 800"). The third is the one that needs care, because the same verb says a measurement: "it was
/// 60" names nothing, so it is not a price and the reading stands down. An amount with none of the
/// three is somebody else's money - "my nan left me 500" is a bequest, and asking what they were
/// paying before would be the wrong question about it - so that stands down too.
///
/// The direction is fenced first: money that came to the person ("my bonus was 500", "they paid me
/// 200", "my pay went up by 200") is not a price, and a friend answers a bonus or a refund as the
/// good news it is. Only money going out is a sum with nothing to judge it by.
///
/// The figure itself is read by the same code a doubt is read by (`reading._their_figure`), so a
/// year, an age and a distance are passed over here for the same reasons they are passed over
/// there. No range is looked for in the answer just given: everything with a card behind it has
/// already answered the turn above, so a sum that reaches this line is one the bot knows nothing
/// about.
pub fn _a_sum_with_nothing_beside_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v__value = V::Undef;
    let mut v__unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_money = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "reading")?;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o344 = v_clean.clone(); if rt::truthy(&o344) { o344 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if rt::truthy(&self::_money_came_to_them(&[v_text.clone(), v_words.clone()])?) {
        return Ok(V::None);
    }
    v_marked = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 149 /* [\\u00a3$\\u20ac] */).clone(), v_text.clone()], &[])?));
    v_named = V::Bool(rt::truthy(&rt::sub(&v_words, &rt::g(n::G_NO_THING_SAID))?));
    if !(rt::truthy(&v_marked) || rt::meets(&v_words, &rt::g(n::G_PRICE_NOUNS))? || (rt::truthy(&v_named) && rt::truthy(&rt::method(&rt::g(crate::compose::reading::n::G_A_PRICE_VERB), "search", &[v_text.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_found = crate::compose::reading::_their_figure(&[{ let mut d345 = rt::Dict::default();
rt::dict_put(&mut d345, rt::k(K + 41 /* turns */).clone(), V::list(vec![{ let mut d346 = rt::Dict::default();
rt::dict_put(&mut d346, rt::k(K + 52 /* user */).clone(), v_text.clone())?;
V::dict(d346) }]))?;
V::dict(d345) }, V::Int(1)])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w347 = v_found.clone();
    let u347 = rt::unpack(&w347, 4)?;
    v__value = u347[0].clone();
    v__unit = u347[1].clone();
    v_said = u347[2].clone();
    v_money = u347[3].clone();
    if (!rt::truthy(&v_money) || !rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__a_sum_with_nothing_beside_it: rt::Sig = rt::Sig { name: "_a_sum_with_nothing_beside_it", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool for a thing the person has only been told about, or None.
///
/// Read where the day pool would answer, so a line with a reading of its own never reaches it.
/// The weather half and the everything-else half are different jobs - the local forecast and the
/// loose things outside, against the body that said it and the dates one line down - so they are
/// two pools and the weather words choose.
pub fn _a_report_from_elsewhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o348 = v_clean.clone(); if rt::truthy(&o348) { o348 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_ASKING_WORD), "match", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_REPORTED_NOT_LIVED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEWS_IS_WEATHER), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_A_NEWS_OF_WEATHER));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEWS_IS_A_CHANGE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_A_NEWS_OF_SOMETHING_ELSE));
    }
    return Ok(V::None);
}
static SIG__a_report_from_elsewhere: rt::Sig = rt::Sig { name: "_a_report_from_elsewhere", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True for the shape of a short, flat account of a day of the person's own.
///
/// The shape only: a subject, a past doing, short enough to be one thing, and none of the things
/// that already have a reading above (a name, a state, a result that came out wrong, a plan that
/// fell through, a confession, a symptom, a mishap, a thing that went wrong). What the line
/// feels like is read by `_a_small_day`, so the same shape can be answered warmly when it went
/// well and met when it went badly.
pub fn _a_small_day_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o349 = v_clean.clone(); if rt::truthy(&o349) { o349 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(14))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BEING_DONE_NOW), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_NOT_A_DAY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WISH), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_ATTEMPT_AT_SOMEONE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BETRAYAL_FOUND_OUT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_day_of_someone_else(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_a_thing_happened(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SUBJECT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PAST_DOING), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_DAY_PAST), "search", &[v_text.clone()], &[])?) && rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(10))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_DONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_SAID), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_thing_they_regret(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SYMPTOM_PHRASE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_LINE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_NAMED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WENT_WRONG), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_a_mishap_to_ask_about(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BAD_THING_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HAND_OUT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NAME_IS_NOT_A_DAY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&self::_a_report_from_elsewhere(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_state_of_theirs(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RESULT_WENT_WRONG), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLAN_THAT_FELL_THROUGH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_small_day_shape: rt::Sig = rt::Sig { name: "_a_small_day_shape", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The day pool's own shape, read as a day that went badly: "we had a row last night",
/// "we had a strange day at work", "ngl ive bin knackered all week", "were gutted when it
/// happened".
///
/// With the cheer taken away from a bad feeling these were left to the floor ("I'm listening -
/// say more if it helps"), which is the line a person gets when nothing in what they said was
/// heard - and the floor is right under this one, so a small pool here is the whole of the help
/// available: one question about the day they have just told you about. The test is the reading
/// the rest of the bot already makes, in either of the two ways it makes it: the mood of the
/// whole line, or the words this file already keeps for a day gone wrong.
pub fn _a_bad_time_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    if !rt::truthy(&self::_a_small_day_shape(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o350 = v_clean.clone(); if rt::truthy(&o350) { o350 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_LINE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WENT_WRONG), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&rt::get(&{ let o352 = rt::get(&{ let o354 = v_memory.clone(); if rt::truthy(&o354) { o354 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* understood */))?; if rt::truthy(&o352) { o352 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 135 /* polarity */))?, &V::Int(-1)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_detail_of_a_bad_day(&[v_memory.clone(), v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DOING_GONE_BADLY), "search", &[v_text.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_A_THING_SKIPPED), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_MEAL_SKIPPED), "search", &[v_text.clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SAID_BADLY), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_bad_time_told: rt::Sig = rt::Sig { name: "_a_bad_time_told", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for the day pool's shape where a word in the line says the day went wrong somewhere.
///
/// Two lists, two jobs. A_DAY_SAID_BADLY is narrow because its words choose the sympathetic pool
/// (`_a_bad_time_told`). BAD_DAY_ANYWAY is deliberately wide, because it only ever took the cheer
/// away and left the line to whatever answers next - and on today's main what answers next is the
/// floor ("I'm listening - say more if it helps"), which is worse than the cheer it replaced:
/// "we had a strange day at work" went from "Good to hear. What was the best bit?" to the floor.
/// So the wide list gets a question with no presumption in it either way, which is true of a
/// strange day at work and of a fish that got gutted ("gutted" is in the list for the row it
/// usually appears in).
pub fn _a_day_asked_without_a_cheer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    if !rt::truthy(&self::_a_small_day_shape(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 16 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o355 = v_clean.clone(); if rt::truthy(&o355) { o355 } else { rt::k(K + 21 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NEGATIVE_LINE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WENT_WRONG), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_bad_time_told(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_just_asked_about_the_day(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BAD_DAY_ANYWAY), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_day_asked_without_a_cheer: rt::Sig = rt::Sig { name: "_a_day_asked_without_a_cheer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_obstacle, rt::import_from(crate::memory::ID, "obstacle")?);
    rt::gset(n::G_reject, rt::import_from(crate::memory::ID, "reject")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_swap, rt::import_from(crate::memory::ID, "swap")?);
    rt::gset(n::G_stuck_line, rt::import_from(crate::memory::ID, "stuck")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_understanding_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_GOING_BOTH_WAYS, rt::import_from(crate::understanding::body::ID, "GOING_BOTH_WAYS")?);
    rt::gset(n::G_ANSWERING_A_QUOTED_ASK, rt::import_from(crate::understanding::kinds::ID, "ANSWERING_A_QUOTED_ASK")?);
    rt::gset(n::G_greeting_only, rt::import_from(crate::understanding::kinds::ID, "greeting_only")?);
    rt::gset(n::G_the_manners_question, rt::import_from(crate::understanding::kinds::ID, "the_manners_question")?);
    rt::gset(n::G_two_ends_of_one_scale, rt::import_from(crate::understanding::kinds::ID, "two_ends_of_one_scale")?);
    rt::gset(n::G_verdicts_a_thing, rt::import_from(crate::understanding::kinds::ID, "verdicts_a_thing")?);
    rt::gset(n::G_IDIOM_PHRASES, rt::import_from(crate::understanding::topics::ID, "IDIOM_PHRASES")?);
    rt::gset(n::G_THE_PEOPLE, rt::import_from(crate::understanding::topics::ID, "THE_PEOPLE")?);
    rt::gset(n::G_is_a_machine_word, rt::import_from(crate::understanding::topics::ID, "is_a_machine_word")?);
    rt::gset(n::G_A_STEP_ASK, rt::import_from(crate::compose::ID, "A_STEP_ASK")?);
    rt::gset(n::G_DOUBT, rt::import_from(crate::compose::ID, "DOUBT")?);
    rt::gset(n::G_DOUBTED, rt::import_from(crate::compose::ID, "DOUBTED")?);
    rt::gset(n::G_LINGERED_LINE, rt::import_from(crate::compose::ID, "LINGERED_LINE")?);
    rt::gset(n::G_NEARLY, rt::import_from(crate::compose::ID, "NEARLY")?);
    rt::gset(n::G_says_it_has_lingered, rt::import_from(crate::compose::ID, "says_it_has_lingered")?);
    rt::gset(n::G_step_when_low, rt::import_from(crate::compose::ID, "step_when_low")?);
    rt::gset(n::G_turned, rt::import_from(crate::compose::ID, "turned")?);
    rt::gset(n::G_turns_round, rt::import_from(crate::compose::ID, "turns_round")?);
    rt::gset(n::G_NO_LAUGH_OR_SCARES, rt::import_from(crate::compose::limit::ID, "NO_LAUGH_OR_SCARES")?);
    rt::gset(n::G_NOTHING_THAT_LIMITS, rt::import_from(crate::compose::limit::ID, "NOTHING_THAT_LIMITS")?);
    rt::gset(n::G_a_limit_on_the_answer, rt::import_from(crate::compose::limit::ID, "a_limit_on_the_answer")?);
    rt::gset(n::G_badnews, rt::import_from(crate::compose::ID, "badnews")?);
    rt::gset(n::G_circumstance, rt::import_from(crate::compose::ID, "circumstance")?);
    rt::gset(n::G_draft, rt::import_from(crate::compose::ID, "draft")?);
    rt::gset(n::G_finding_out, rt::import_from(crate::compose::ID, "finding_out")?);
    rt::gset(n::G_goodnews, rt::import_from(crate::compose::ID, "goodnews")?);
    rt::gset(n::G_handoff, rt::import_from(crate::compose::ID, "handoff")?);
    rt::gset(n::G_harm, rt::import_from(crate::compose::ID, "harm")?);
    rt::gset(n::G_leaving, rt::import_from(crate::compose::ID, "leaving")?);
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_morning_after, rt::import_from(crate::compose::ID, "morning_after")?);
    rt::gset(n::G_no_eyes, rt::import_from(crate::compose::ID, "no_eyes")?);
    rt::gset(n::G_onething, rt::import_from(crate::compose::ID, "onething")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_prices, rt::import_from(crate::compose::ID, "prices")?);
    rt::gset(n::G_quantity, rt::import_from(crate::compose::ID, "quantity")?);
    rt::gset(n::G_answer_reaction, rt::import_from(crate::compose::ID, "reaction")?);
    rt::gset(n::G_remark, rt::import_from(crate::compose::ID, "remark")?);
    rt::gset(n::G_safetyask, rt::import_from(crate::compose::ID, "safetyask")?);
    rt::gset(n::G_trouble, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_unseen, rt::import_from(crate::compose::ID, "unseen")?);
    rt::gset(n::G_why, rt::import_from(crate::compose::ID, "why")?);
    rt::gset(n::G_worn, rt::import_from(crate::compose::ID, "worn")?);
    rt::gset(n::G_a_postcode_lookup, rt::import_from(crate::compose::postcode::ID, "a_postcode_lookup")?);
    rt::gset(n::G_reads_as_a_story, rt::import_from(crate::compose::urgent::ID, "reads_as_a_story")?);
    rt::gset(n::G_reads_as_a_closed_door, rt::import_from(crate::compose::badnews::ID, "reads_as_a_closed_door")?);
    rt::gset(n::G_reads_as_an_award_lost, rt::import_from(crate::compose::badnews::ID, "reads_as_an_award_lost")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_reads_as_heavy_news, rt::import_from(crate::compose::badnews::ID, "reads_as_heavy_news")?);
    rt::gset(n::G_reads_as_news_with_a_name, rt::import_from(crate::compose::badnews::ID, "reads_as_news_with_a_name")?);
    rt::gset(n::G_reads_as_pregnancy_bleeding, rt::import_from(crate::compose::badnews::ID, "reads_as_pregnancy_bleeding")?);
    rt::gset(n::G_reads_as_the_leaving, rt::import_from(crate::compose::badnews::ID, "reads_as_the_leaving")?);
    rt::gset(n::G_reads_as_a_leaving_already_gone, rt::import_from(crate::compose::badnews::ID, "reads_as_a_leaving_already_gone")?);
    rt::gset(n::G_reads_as_a_pet_condition, rt::import_from(crate::compose::badnews::ID, "reads_as_a_pet_condition")?);
    rt::gset(n::G_reads_as_the_speakers_own_plan, rt::import_from(crate::compose::badnews::ID, "reads_as_the_speakers_own_plan")?);
    rt::gset(n::G_reads_as_sudden_loss, rt::import_from(crate::compose::badnews::ID, "reads_as_sudden_loss")?);
    rt::gset(n::G_reads_as_a_carer_body, rt::import_from(crate::compose::badnews::ID, "reads_as_a_carer_body")?);
    rt::gset(n::G_reads_for_a_carer, rt::import_from(crate::compose::badnews::ID, "reads_for_a_carer")?);
    rt::gset(n::G_reads_for_a_pet, rt::import_from(crate::compose::badnews::ID, "reads_for_a_pet")?);
    rt::gset(n::G_reads_as_a_pet_low, rt::import_from(crate::compose::badnews::ID, "reads_as_a_pet_low")?);
    rt::gset(n::G_reads_like_a_symptom, rt::import_from(crate::compose::badnews::ID, "reads_like_a_symptom")?);
    rt::gset(n::G_reads_as_an_occasion, rt::import_from(crate::compose::goodnews::ID, "reads_as_an_occasion")?);
    rt::gset(n::G_reads_as_a_win_nobody_noticed, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_win_nobody_noticed")?);
    rt::gset(n::G_reads_as_a_win_a_cost_came_with, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_win_a_cost_came_with")?);
    rt::gset(n::G_reads_as_a_clear_result, rt::import_from(crate::compose::goodnews::ID, "reads_as_a_clear_result")?);
    rt::gset(n::G_reads_as_good_news, rt::import_from(crate::compose::goodnews::ID, "reads_as_good_news")?);
    rt::gset(n::G_reads_as_news_to_come, rt::import_from(crate::compose::goodnews::ID, "reads_as_news_to_come")?);
    rt::gset(n::G_reads_as_recovery, rt::import_from(crate::compose::goodnews::ID, "reads_as_recovery")?);
    rt::gset(n::G_reads_as_settled, rt::import_from(crate::compose::goodnews::ID, "reads_as_settled")?);
    rt::gset(n::G_worry_on_the_table, rt::import_from(crate::compose::goodnews::ID, "worry_on_the_table")?);
    rt::gset(n::G_A_CARE_HOME, rt::import_from(crate::compose::fallback_data::ID, "A_CARE_HOME")?);
    rt::gset(n::G_A_CARE_HOME_BRING, rt::import_from(crate::compose::fallback_data::ID, "A_CARE_HOME_BRING")?);
    rt::gset(n::G_A_CARE_HOME_GUILT, rt::import_from(crate::compose::fallback_data::ID, "A_CARE_HOME_GUILT")?);
    rt::gset(n::G_A_CARE_HOME_MOVED, rt::import_from(crate::compose::fallback_data::ID, "A_CARE_HOME_MOVED")?);
    rt::gset(n::G_A_CARE_HOME_VISITING, rt::import_from(crate::compose::fallback_data::ID, "A_CARE_HOME_VISITING")?);
    rt::gset(n::G_A_DISMISSAL, rt::import_from(crate::compose::fallback_data::ID, "A_DISMISSAL")?);
    rt::gset(n::G_A_FREE_TIME_ASK, rt::import_from(crate::compose::fallback_data::ID, "A_FREE_TIME_ASK")?);
    rt::gset(n::G_A_LOVE_FOR_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "A_LOVE_FOR_PEOPLE")?);
    rt::gset(n::G_A_LOVE_FOR_SOMEONE, rt::import_from(crate::compose::fallback_data::ID, "A_LOVE_FOR_SOMEONE")?);
    rt::gset(n::G_A_SORRY_ON_ITS_OWN, rt::import_from(crate::compose::fallback_data::ID, "A_SORRY_ON_ITS_OWN")?);
    rt::gset(n::G_ABOUT, rt::import_from(crate::compose::fallback_data::ID, "ABOUT")?);
    rt::gset(n::G_ABOUT_ITSELF_KINDS, rt::import_from(crate::compose::fallback_data::ID, "ABOUT_ITSELF_KINDS")?);
    rt::gset(n::G_ABOUT_SELF, rt::import_from(crate::compose::fallback_data::ID, "ABOUT_SELF")?);
    rt::gset(n::G_ABOUT_TALLY, rt::import_from(crate::compose::fallback_data::ID, "ABOUT_TALLY")?);
    rt::gset(n::G_ABOUT_THEM_BEFORE_COPULA, rt::import_from(crate::compose::fallback_data::ID, "ABOUT_THEM_BEFORE_COPULA")?);
    rt::gset(n::G_ABOUT_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ABOUT_WORDS")?);
    rt::gset(n::G_ACK, rt::import_from(crate::compose::fallback_data::ID, "ACK")?);
    rt::gset(n::G_ACKS, rt::import_from(crate::compose::fallback_data::ID, "ACKS")?);
    rt::gset(n::G_AGREEMENTS, rt::import_from(crate::compose::fallback_data::ID, "AGREEMENTS")?);
    rt::gset(n::G_ACK_AFTER_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "ACK_AFTER_TROUBLE")?);
    rt::gset(n::G_ACK_WARM, rt::import_from(crate::compose::fallback_data::ID, "ACK_WARM")?);
    rt::gset(n::G_ACTS_FOR_ME, rt::import_from(crate::compose::fallback_data::ID, "ACTS_FOR_ME")?);
    rt::gset(n::G_ADVICE_AGAIN, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_AGAIN")?);
    rt::gset(n::G_ADVICE_COOL, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_COOL")?);
    rt::gset(n::G_ADVICE_COOL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_COOL_WORDS")?);
    rt::gset(n::G_ADVICE_LENGTH, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_LENGTH")?);
    rt::gset(n::G_ADVICE_LENGTH_BARE, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_LENGTH_BARE")?);
    rt::gset(n::G_ADVICE_TIME, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_TIME")?);
    rt::gset(n::G_ADVICE_TURNS, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_TURNS")?);
    rt::gset(n::G_ADVICE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_WORDS")?);
    rt::gset(n::G_ADVICE_WORSE, rt::import_from(crate::compose::fallback_data::ID, "ADVICE_WORSE")?);
    rt::gset(n::G_AFRAID_AFTER, rt::import_from(crate::compose::fallback_data::ID, "AFRAID_AFTER")?);
    rt::gset(n::G_AFTER_RESOLVED, rt::import_from(crate::compose::fallback_data::ID, "AFTER_RESOLVED")?);
    rt::gset(n::G_AGREEMENT, rt::import_from(crate::compose::fallback_data::ID, "AGREEMENT")?);
    rt::gset(n::G_AIM_FAILING, rt::import_from(crate::compose::fallback_data::ID, "AIM_FAILING")?);
    rt::gset(n::G_AIM_HEADS, rt::import_from(crate::compose::fallback_data::ID, "AIM_HEADS")?);
    rt::gset(n::G_AIM_NEGATORS, rt::import_from(crate::compose::fallback_data::ID, "AIM_NEGATORS")?);
    rt::gset(n::G_ALIVE, rt::import_from(crate::compose::fallback_data::ID, "ALIVE")?);
    rt::gset(n::G_ANIMALS, rt::import_from(crate::compose::fallback_data::ID, "ANIMALS")?);
    rt::gset(n::G_APOLOGY_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "APOLOGY_ANSWER")?);
    rt::gset(n::G_ASKED_IF_I_SAW_LINES, rt::import_from(crate::compose::fallback_data::ID, "ASKED_IF_I_SAW_LINES")?);
    rt::gset(n::G_ASKING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ASKING_WORDS")?);
    rt::gset(n::G_ASK_ONLY, rt::import_from(crate::compose::fallback_data::ID, "ASK_ONLY")?);
    rt::gset(n::G_ASK_OUT_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "ASK_OUT_ANSWER")?);
    rt::gset(n::G_AT_IT_EXTRA, rt::import_from(crate::compose::fallback_data::ID, "AT_IT_EXTRA")?);
    rt::gset(n::G_AT_IT_NOT, rt::import_from(crate::compose::fallback_data::ID, "AT_IT_NOT")?);
    rt::gset(n::G_AXIS_MIN, rt::import_from(crate::compose::fallback_data::ID, "AXIS_MIN")?);
    rt::gset(n::G_A_BIRTHDAY_STILL_TO_COME, rt::import_from(crate::compose::fallback_data::ID, "A_BIRTHDAY_STILL_TO_COME")?);
    rt::gset(n::G_A_CHILD_LEAVING, rt::import_from(crate::compose::fallback_data::ID, "A_CHILD_LEAVING")?);
    rt::gset(n::G_A_CHILD_LEFT, rt::import_from(crate::compose::fallback_data::ID, "A_CHILD_LEFT")?);
    rt::gset(n::G_A_COST_SOMEBODY_ASKS, rt::import_from(crate::compose::fallback_data::ID, "A_COST_SOMEBODY_ASKS")?);
    rt::gset(n::G_A_DAY_AHEAD, rt::import_from(crate::compose::fallback_data::ID, "A_DAY_AHEAD")?);
    rt::gset(n::G_A_DAY_AHEAD_TENSE, rt::import_from(crate::compose::fallback_data::ID, "A_DAY_AHEAD_TENSE")?);
    rt::gset(n::G_A_DREAD, rt::import_from(crate::compose::fallback_data::ID, "A_DREAD")?);
    rt::gset(n::G_A_GOOD_TIME, rt::import_from(crate::compose::fallback_data::ID, "A_GOOD_TIME")?);
    rt::gset(n::G_A_GOOD_TIME_IN_A_CARE_THREAD, rt::import_from(crate::compose::fallback_data::ID, "A_GOOD_TIME_IN_A_CARE_THREAD")?);
    rt::gset(n::G_A_HOW_THE_TIME_WENT, rt::import_from(crate::compose::fallback_data::ID, "A_HOW_THE_TIME_WENT")?);
    rt::gset(n::G_A_JOB_ON, rt::import_from(crate::compose::fallback_data::ID, "A_JOB_ON")?);
    rt::gset(n::G_A_JOB_SOON, rt::import_from(crate::compose::fallback_data::ID, "A_JOB_SOON")?);
    rt::gset(n::G_A_LAUGH, rt::import_from(crate::compose::fallback_data::ID, "A_LAUGH")?);
    rt::gset(n::G_A_MOOD_WITH_A_CATCH, rt::import_from(crate::compose::fallback_data::ID, "A_MOOD_WITH_A_CATCH")?);
    rt::gset(n::G_A_NEWS_OF_SOMETHING_ELSE, rt::import_from(crate::compose::fallback_data::ID, "A_NEWS_OF_SOMETHING_ELSE")?);
    rt::gset(n::G_A_NEWS_OF_WEATHER, rt::import_from(crate::compose::fallback_data::ID, "A_NEWS_OF_WEATHER")?);
    rt::gset(n::G_A_PAUSE_WORD, rt::import_from(crate::compose::fallback_data::ID, "A_PAUSE_WORD")?);
    rt::gset(n::G_A_PERSON, rt::import_from(crate::compose::fallback_data::ID, "A_PERSON")?);
    rt::gset(n::G_A_PLACE_I_DONT_KNOW, rt::import_from(crate::compose::fallback_data::ID, "A_PLACE_I_DONT_KNOW")?);
    rt::gset(n::G_A_REST_OF_A_GOOD_DAY, rt::import_from(crate::compose::fallback_data::ID, "A_REST_OF_A_GOOD_DAY")?);
    rt::gset(n::G_A_REST_OF_A_HARD_DAY, rt::import_from(crate::compose::fallback_data::ID, "A_REST_OF_A_HARD_DAY")?);
    rt::gset(n::G_A_SMALL_DAY, rt::import_from(crate::compose::fallback_data::ID, "A_SMALL_DAY")?);
    rt::gset(n::G_A_SUGGESTED, rt::import_from(crate::compose::fallback_data::ID, "A_SUGGESTED")?);
    rt::gset(n::G_A_SUGGESTED_BY_SOMEONE, rt::import_from(crate::compose::fallback_data::ID, "A_SUGGESTED_BY_SOMEONE")?);
    rt::gset(n::G_A_THING_AHEAD, rt::import_from(crate::compose::fallback_data::ID, "A_THING_AHEAD")?);
    rt::gset(n::G_A_THING_BOUGHT, rt::import_from(crate::compose::fallback_data::ID, "A_THING_BOUGHT")?);
    rt::gset(n::G_A_THING_DONE, rt::import_from(crate::compose::fallback_data::ID, "A_THING_DONE")?);
    rt::gset(n::G_A_THING_GONE, rt::import_from(crate::compose::fallback_data::ID, "A_THING_GONE")?);
    rt::gset(n::G_A_THING_LOOKS_SAD, rt::import_from(crate::compose::fallback_data::ID, "A_THING_LOOKS_SAD")?);
    rt::gset(n::G_A_THING_ON, rt::import_from(crate::compose::fallback_data::ID, "A_THING_ON")?);
    rt::gset(n::G_A_THING_SEEN_TO, rt::import_from(crate::compose::fallback_data::ID, "A_THING_SEEN_TO")?);
    rt::gset(n::G_A_THING_THEY_REGRET, rt::import_from(crate::compose::fallback_data::ID, "A_THING_THEY_REGRET")?);
    rt::gset(n::G_A_BETRAYAL, rt::import_from(crate::compose::fallback_data::ID, "A_BETRAYAL")?);
    rt::gset(n::G_A_WANT_IT_OVER, rt::import_from(crate::compose::fallback_data::ID, "A_WANT_IT_OVER")?);
    rt::gset(n::G_BABY_FOOD_NAMES, rt::import_from(crate::compose::fallback_data::ID, "BABY_FOOD_NAMES")?);
    rt::gset(n::G_BABY_WHO, rt::import_from(crate::compose::fallback_data::ID, "BABY_WHO")?);
    rt::gset(n::G_BAD_STRETCH, rt::import_from(crate::compose::fallback_data::ID, "BAD_STRETCH")?);
    rt::gset(n::G_BAD_STRETCH_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "BAD_STRETCH_REPLIES")?);
    rt::gset(n::G_BARE_FOLLOW_UP_CARE_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "BARE_FOLLOW_UP_CARE_REPLIES")?);
    rt::gset(n::G_BARE_FOLLOW_UP_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "BARE_FOLLOW_UP_REPLIES")?);
    rt::gset(n::G_BARE_PICK_AFTER_NEWS, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_AFTER_NEWS")?);
    rt::gset(n::G_BARE_PICK_BRING, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_BRING")?);
    rt::gset(n::G_BARE_PICK_DO, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_DO")?);
    rt::gset(n::G_BARE_PICK_GET, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_GET")?);
    rt::gset(n::G_BARE_PICK_KIND, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_KIND")?);
    rt::gset(n::G_BARE_PICK_TAKE, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_TAKE")?);
    rt::gset(n::G_BARE_PICK_WEAR, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_WEAR")?);
    rt::gset(n::G_BARE_PICK_WEAR_COLD, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_WEAR_COLD")?);
    rt::gset(n::G_BARE_PICK_WEAR_HOT, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_WEAR_HOT")?);
    rt::gset(n::G_BARE_PICK_WEAR_WET, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_WEAR_WET")?);
    rt::gset(n::G_BARE_PICK_WHICH, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_WHICH")?);
    rt::gset(n::G_BEHIND_ON_MONEY, rt::import_from(crate::compose::fallback_data::ID, "BEHIND_ON_MONEY")?);
    rt::gset(n::G_BLACKED_OUT_SIGHT, rt::import_from(crate::compose::fallback_data::ID, "BLACKED_OUT_SIGHT")?);
    rt::gset(n::G_BODY_ALSO, rt::import_from(crate::compose::fallback_data::ID, "BODY_ALSO")?);
    rt::gset(n::G_BODY_BUNGED, rt::import_from(crate::compose::fallback_data::ID, "BODY_BUNGED")?);
    rt::gset(n::G_BODY_COLD, rt::import_from(crate::compose::fallback_data::ID, "BODY_COLD")?);
    rt::gset(n::G_BODY_HOT, rt::import_from(crate::compose::fallback_data::ID, "BODY_HOT")?);
    rt::gset(n::G_BODY_HUNGRY, rt::import_from(crate::compose::fallback_data::ID, "BODY_HUNGRY")?);
    rt::gset(n::G_BODY_LEAD, rt::import_from(crate::compose::fallback_data::ID, "BODY_LEAD")?);
    rt::gset(n::G_BODY_LIGHT_HEAD, rt::import_from(crate::compose::fallback_data::ID, "BODY_LIGHT_HEAD")?);
    rt::gset(n::G_BODY_PARTS, rt::import_from(crate::compose::fallback_data::ID, "BODY_PARTS")?);
    rt::gset(n::G_BODY_PART_QUALIFIER, rt::import_from(crate::compose::fallback_data::ID, "BODY_PART_QUALIFIER")?);
    rt::gset(n::G_BODY_PART_TAIL, rt::import_from(crate::compose::fallback_data::ID, "BODY_PART_TAIL")?);
    rt::gset(n::G_BODY_POOLS, rt::import_from(crate::compose::fallback_data::ID, "BODY_POOLS")?);
    rt::gset(n::G_BODY_QUEASY, rt::import_from(crate::compose::fallback_data::ID, "BODY_QUEASY")?);
    rt::gset(n::G_BODY_SAYS_WHY, rt::import_from(crate::compose::fallback_data::ID, "BODY_SAYS_WHY")?);
    rt::gset(n::G_BODY_SITUATION, rt::import_from(crate::compose::fallback_data::ID, "BODY_SITUATION")?);
    rt::gset(n::G_BODY_STATES, rt::import_from(crate::compose::fallback_data::ID, "BODY_STATES")?);
    rt::gset(n::G_BODY_SUBJECT, rt::import_from(crate::compose::fallback_data::ID, "BODY_SUBJECT")?);
    rt::gset(n::G_BODY_TAIL, rt::import_from(crate::compose::fallback_data::ID, "BODY_TAIL")?);
    rt::gset(n::G_BODY_THIRSTY, rt::import_from(crate::compose::fallback_data::ID, "BODY_THIRSTY")?);
    rt::gset(n::G_BODY_WORD_FOR_A_THING, rt::import_from(crate::compose::fallback_data::ID, "BODY_WORD_FOR_A_THING")?);
    rt::gset(n::G_BOUGHT_VERB, rt::import_from(crate::compose::fallback_data::ID, "BOUGHT_VERB")?);
    rt::gset(n::G_BOUND_FOR, rt::import_from(crate::compose::fallback_data::ID, "BOUND_FOR")?);
    rt::gset(n::G_BURN_AFTER, rt::import_from(crate::compose::fallback_data::ID, "BURN_AFTER")?);
    rt::gset(n::G_BURN_BLISTER, rt::import_from(crate::compose::fallback_data::ID, "BURN_BLISTER")?);
    rt::gset(n::G_BUYING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "BUYING_WORDS")?);
    rt::gset(n::G_CALL_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "CALL_ANSWER")?);
    rt::gset(n::G_CALL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "CALL_WORDS")?);
    rt::gset(n::G_CAME_BACK, rt::import_from(crate::compose::fallback_data::ID, "CAME_BACK")?);
    rt::gset(n::G_CARD_LINES, rt::import_from(crate::compose::fallback_data::ID, "CARD_LINES")?);
    rt::gset(n::G_CARD_VALIDITY, rt::import_from(crate::compose::fallback_data::ID, "CARD_VALIDITY")?);
    rt::gset(n::G_CARE_AFTER, rt::import_from(crate::compose::fallback_data::ID, "CARE_AFTER")?);
    rt::gset(n::G_CARE_AFTER_ANIMAL, rt::import_from(crate::compose::fallback_data::ID, "CARE_AFTER_ANIMAL")?);
    rt::gset(n::G_CARE_AFTER_ANIMAL_STILL, rt::import_from(crate::compose::fallback_data::ID, "CARE_AFTER_ANIMAL_STILL")?);
    rt::gset(n::G_CARE_AFTER_STILL, rt::import_from(crate::compose::fallback_data::ID, "CARE_AFTER_STILL")?);
    rt::gset(n::G_CARE_BETTER, rt::import_from(crate::compose::fallback_data::ID, "CARE_BETTER")?);
    rt::gset(n::G_CARE_HERE, rt::import_from(crate::compose::fallback_data::ID, "CARE_HERE")?);
    rt::gset(n::G_CARE_HURTS, rt::import_from(crate::compose::fallback_data::ID, "CARE_HURTS")?);
    rt::gset(n::G_CARE_INJURY, rt::import_from(crate::compose::fallback_data::ID, "CARE_INJURY")?);
    rt::gset(n::G_CARE_MODULES, rt::import_from(crate::compose::fallback_data::ID, "CARE_MODULES")?);
    rt::gset(n::G_CARE_NOT_RESOLVED, rt::import_from(crate::compose::fallback_data::ID, "CARE_NOT_RESOLVED")?);
    rt::gset(n::G_CARE_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "CARE_PHRASES")?);
    rt::gset(n::G_CARE_POINTER, rt::import_from(crate::compose::fallback_data::ID, "CARE_POINTER")?);
    rt::gset(n::G_CARE_PRONOUNS, rt::import_from(crate::compose::fallback_data::ID, "CARE_PRONOUNS")?);
    rt::gset(n::G_CARE_RESOLVED, rt::import_from(crate::compose::fallback_data::ID, "CARE_RESOLVED")?);
    rt::gset(n::G_CARE_SEEN, rt::import_from(crate::compose::fallback_data::ID, "CARE_SEEN")?);
    rt::gset(n::G_CARE_SEEN_ANIMAL, rt::import_from(crate::compose::fallback_data::ID, "CARE_SEEN_ANIMAL")?);
    rt::gset(n::G_CARE_THREAD, rt::import_from(crate::compose::fallback_data::ID, "CARE_THREAD")?);
    rt::gset(n::G_CARE_VISIT, rt::import_from(crate::compose::fallback_data::ID, "CARE_VISIT")?);
    rt::gset(n::G_CARE_VISIT_WARD, rt::import_from(crate::compose::fallback_data::ID, "CARE_VISIT_WARD")?);
    rt::gset(n::G_CARE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "CARE_WORDS")?);
    rt::gset(n::G_CARING, rt::import_from(crate::compose::fallback_data::ID, "CARING")?);
    rt::gset(n::G_CARING_FOR_A_BODY, rt::import_from(crate::compose::fallback_data::ID, "CARING_FOR_A_BODY")?);
    rt::gset(n::G_CHECK_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "CHECK_PHRASES")?);
    rt::gset(n::G_CHILD_AT_HOME, rt::import_from(crate::compose::fallback_data::ID, "CHILD_AT_HOME")?);
    rt::gset(n::G_CHILD_FAINT, rt::import_from(crate::compose::fallback_data::ID, "CHILD_FAINT")?);
    rt::gset(n::G_CHILD_FAINT_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "CHILD_FAINT_ANSWER")?);
    rt::gset(n::G_CHOICE_BETWEEN_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_BETWEEN_PEOPLE")?);
    rt::gset(n::G_CHOICE_HEALTH, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_HEALTH")?);
    rt::gset(n::G_CHOICE_LIGHT, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_LIGHT")?);
    rt::gset(n::G_CHOICE_LIGHT_PICK, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_LIGHT_PICK")?);
    rt::gset(n::G_CHOICE_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_PEOPLE")?);
    rt::gset(n::G_CHOICE_PHARMACIST, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_PHARMACIST")?);
    rt::gset(n::G_CHOICE_STAKES, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_STAKES")?);
    rt::gset(n::G_CHOICE_THERAPY, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_THERAPY")?);
    rt::gset(n::G_CHOICE_WEIGH, rt::import_from(crate::compose::fallback_data::ID, "CHOICE_WEIGH")?);
    rt::gset(n::G_CLOSED_DOOR, rt::import_from(crate::compose::fallback_data::ID, "CLOSED_DOOR")?);
    rt::gset(n::G_COMFORT_SAID, rt::import_from(crate::compose::fallback_data::ID, "COMFORT_SAID")?);
    rt::gset(n::G_COMPLAINT_WORDS, rt::import_from(crate::compose::fallback_data::ID, "COMPLAINT_WORDS")?);
    rt::gset(n::G_COMPLAIN_WHO, rt::import_from(crate::compose::fallback_data::ID, "COMPLAIN_WHO")?);
    rt::gset(n::G_CONGRATS, rt::import_from(crate::compose::fallback_data::ID, "CONGRATS")?);
    rt::gset(n::G_CONTACT_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "CONTACT_ANSWER")?);
    rt::gset(n::G_COPULA, rt::import_from(crate::compose::fallback_data::ID, "COPULA")?);
    rt::gset(n::G_CRISIS_AFTER, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_AFTER")?);
    rt::gset(n::G_CRISIS_AFTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_AFTER_THEM")?);
    rt::gset(n::G_CRISIS_BETTER, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_BETTER")?);
    rt::gset(n::G_CRISIS_BETTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_BETTER_THEM")?);
    rt::gset(n::G_CRISIS_WORDS, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_WORDS")?);
    rt::gset(n::G_CROWD, rt::import_from(crate::compose::fallback_data::ID, "CROWD")?);
    rt::gset(n::G_CUT_FOR, rt::import_from(crate::compose::fallback_data::ID, "CUT_FOR")?);
    rt::gset(n::G_DARK_THING, rt::import_from(crate::compose::fallback_data::ID, "DARK_THING")?);
    rt::gset(n::G_DATES_KEEP_SLIPPING, rt::import_from(crate::compose::fallback_data::ID, "DATES_KEEP_SLIPPING")?);
    rt::gset(n::G_DECLINED_PLAN, rt::import_from(crate::compose::fallback_data::ID, "DECLINED_PLAN")?);
    rt::gset(n::G_DECLINED_PLAN_GENTLE, rt::import_from(crate::compose::fallback_data::ID, "DECLINED_PLAN_GENTLE")?);
    rt::gset(n::G_DENTIST_WHO, rt::import_from(crate::compose::fallback_data::ID, "DENTIST_WHO")?);
    rt::gset(n::G_DETAILS_IN_A_WARM_LINE, rt::import_from(crate::compose::fallback_data::ID, "DETAILS_IN_A_WARM_LINE")?);
    rt::gset(n::G_DEVICE_WHO, rt::import_from(crate::compose::fallback_data::ID, "DEVICE_WHO")?);
    rt::gset(n::G_DISH_DETERMINER, rt::import_from(crate::compose::fallback_data::ID, "DISH_DETERMINER")?);
    rt::gset(n::G_DISH_PARTICIPLE, rt::import_from(crate::compose::fallback_data::ID, "DISH_PARTICIPLE")?);
    rt::gset(n::G_DITHER_DECIDE, rt::import_from(crate::compose::fallback_data::ID, "DITHER_DECIDE")?);
    rt::gset(n::G_DITHER_ABOUT_A_PERSON, rt::import_from(crate::compose::fallback_data::ID, "DITHER_ABOUT_A_PERSON")?);
    rt::gset(n::G_STUCK_AFTER_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "STUCK_AFTER_TROUBLE")?);
    rt::gset(n::G_RUN_OUT_LINES, rt::import_from(crate::compose::fallback_data::ID, "RUN_OUT_LINES")?);
    rt::gset(n::G_DITHER_OPEN_LINES, rt::import_from(crate::compose::fallback_data::ID, "DITHER_OPEN_LINES")?);
    rt::gset(n::G_DITHER_TWO_WAY_LINES, rt::import_from(crate::compose::fallback_data::ID, "DITHER_TWO_WAY_LINES")?);
    rt::gset(n::G_DONE_NOT_A_PERSON, rt::import_from(crate::compose::fallback_data::ID, "DONE_NOT_A_PERSON")?);
    rt::gset(n::G_DONE_NOT_THIS, rt::import_from(crate::compose::fallback_data::ID, "DONE_NOT_THIS")?);
    rt::gset(n::G_DONE_ONLY_A_THING, rt::import_from(crate::compose::fallback_data::ID, "DONE_ONLY_A_THING")?);
    rt::gset(n::G_DONE_VERB, rt::import_from(crate::compose::fallback_data::ID, "DONE_VERB")?);
    rt::gset(n::G_DOUBLE_BOOKED, rt::import_from(crate::compose::fallback_data::ID, "DOUBLE_BOOKED")?);
    rt::gset(n::G_EASING_FILLER, rt::import_from(crate::compose::fallback_data::ID, "EASING_FILLER")?);
    rt::gset(n::G_EATEN_KIND, rt::import_from(crate::compose::fallback_data::ID, "EATEN_KIND")?);
    rt::gset(n::G_EATING, rt::import_from(crate::compose::fallback_data::ID, "EATING")?);
    rt::gset(n::G_EMERGENCY_AFTER, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_AFTER")?);
    rt::gset(n::G_EMERGENCY_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_ANSWER")?);
    rt::gset(n::G_EMERGENCY_BETTER, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_BETTER")?);
    rt::gset(n::G_EMERGENCY_BETTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_BETTER_THEM")?);
    rt::gset(n::G_EMERGENCY_NOT_WORKED, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_NOT_WORKED")?);
    rt::gset(n::G_EMERGENCY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "EMERGENCY_WORDS")?);
    rt::gset(n::G_EMPTY, rt::import_from(crate::compose::fallback_data::ID, "EMPTY")?);
    rt::gset(n::G_ENDINGS, rt::import_from(crate::compose::fallback_data::ID, "ENDINGS")?);
    rt::gset(n::G_EXPERT_WORDS, rt::import_from(crate::compose::fallback_data::ID, "EXPERT_WORDS")?);
    rt::gset(n::G_FAINT_COMING_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "FAINT_COMING_ANSWER")?);
    rt::gset(n::G_FALLBACK_MODULE, rt::import_from(crate::compose::fallback_data::ID, "FALLBACK_MODULE")?);
    rt::gset(n::G_FAVOURITE_GENERAL, rt::import_from(crate::compose::fallback_data::ID, "FAVOURITE_GENERAL")?);
    rt::gset(n::G_FAVOURITE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FAVOURITE_WORDS")?);
    rt::gset(n::G_FILLERS, rt::import_from(crate::compose::fallback_data::ID, "FILLERS")?);
    rt::gset(n::G_FILLING_FOODS, rt::import_from(crate::compose::fallback_data::ID, "FILLING_FOODS")?);
    rt::gset(n::G_FILLING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FILLING_WORDS")?);
    rt::gset(n::G_FIRST_PERSON, rt::import_from(crate::compose::fallback_data::ID, "FIRST_PERSON")?);
    rt::gset(n::G_FLAT, rt::import_from(crate::compose::fallback_data::ID, "FLAT")?);
    rt::gset(n::G_FLAT_CORE, rt::import_from(crate::compose::fallback_data::ID, "FLAT_CORE")?);
    rt::gset(n::G_FLAT_LEAD, rt::import_from(crate::compose::fallback_data::ID, "FLAT_LEAD")?);
    rt::gset(n::G_FLOPPY_WAKE, rt::import_from(crate::compose::fallback_data::ID, "FLOPPY_WAKE")?);
    rt::gset(n::G_FORECAST, rt::import_from(crate::compose::fallback_data::ID, "FORECAST")?);
    rt::gset(n::G_FORECAST_AFTER_SAFETY, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_AFTER_SAFETY")?);
    rt::gset(n::G_FORECAST_A_FALL, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_A_FALL")?);
    rt::gset(n::G_FORECAST_BODY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_BODY_WORDS")?);
    rt::gset(n::G_FORECAST_HE_SHE, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_HE_SHE")?);
    rt::gset(n::G_FORECAST_ILL, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_ILL")?);
    rt::gset(n::G_FORECAST_OFF_THEIR_FOOD, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_OFF_THEIR_FOOD")?);
    rt::gset(n::G_FORECAST_PERMISSION, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_PERMISSION")?);
    rt::gset(n::G_FORECAST_PERSON, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_PERSON")?);
    rt::gset(n::G_FORECAST_PET, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_PET")?);
    rt::gset(n::G_FORECAST_PET_HARM, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_PET_HARM")?);
    rt::gset(n::G_FORECAST_POOLS, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_POOLS")?);
    rt::gset(n::G_FORECAST_RELATION, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_RELATION")?);
    rt::gset(n::G_FORECAST_SELF, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_SELF")?);
    rt::gset(n::G_FORECAST_SOMEONE_STRUGGLING, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_SOMEONE_STRUGGLING")?);
    rt::gset(n::G_FORECAST_STRUGGLE, rt::import_from(crate::compose::fallback_data::ID, "FORECAST_STRUGGLE")?);
    rt::gset(n::G_FORGETTING, rt::import_from(crate::compose::fallback_data::ID, "FORGETTING")?);
    rt::gset(n::G_FORGET_A_THING, rt::import_from(crate::compose::fallback_data::ID, "FORGET_A_THING")?);
    rt::gset(n::G_FOUND_IT, rt::import_from(crate::compose::fallback_data::ID, "FOUND_IT")?);
    rt::gset(n::G_FRAME_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FRAME_WORDS")?);
    rt::gset(n::G_FUEL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FUEL_WORDS")?);
    rt::gset(n::G_FUME_WORDS, rt::import_from(crate::compose::fallback_data::ID, "FUME_WORDS")?);
    rt::gset(n::G_GADGET_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GADGET_WORDS")?);
    rt::gset(n::G_GAS_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "GAS_ANSWER")?);
    rt::gset(n::G_GAS_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GAS_WORDS")?);
    rt::gset(n::G_GENERIC_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GENERIC_WORDS")?);
    rt::gset(n::G_GIFT_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GIFT_WORDS")?);
    rt::gset(n::G_GONE_VERB, rt::import_from(crate::compose::fallback_data::ID, "GONE_VERB")?);
    rt::gset(n::G_GOOD_TIME_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GOOD_TIME_WORDS")?);
    rt::gset(n::G_GO_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "GO_ANSWER")?);
    rt::gset(n::G_GO_TO_BE_SEEN, rt::import_from(crate::compose::fallback_data::ID, "GO_TO_BE_SEEN")?);
    rt::gset(n::G_GREETING, rt::import_from(crate::compose::fallback_data::ID, "GREETING")?);
    rt::gset(n::G_GREETING_AFTER, rt::import_from(crate::compose::fallback_data::ID, "GREETING_AFTER")?);
    rt::gset(n::G_GREETING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GREETING_WORDS")?);
    rt::gset(n::G_GRIEF_AFTER, rt::import_from(crate::compose::fallback_data::ID, "GRIEF_AFTER")?);
    rt::gset(n::G_GRIEVANCE, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE")?);
    rt::gset(n::G_GRIEVANCE_HARM, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_HARM")?);
    rt::gset(n::G_GRIEVANCE_HARM_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_HARM_PHRASES")?);
    rt::gset(n::G_GRIEVANCE_HEALTH, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_HEALTH")?);
    rt::gset(n::G_GRIEVANCE_HEALTH_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_HEALTH_PHRASES")?);
    rt::gset(n::G_GRIEVANCE_IMPACT, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_IMPACT")?);
    rt::gset(n::G_GRIEVANCE_NOT_A_THING, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_NOT_A_THING")?);
    rt::gset(n::G_GRIEVANCE_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_PEOPLE")?);
    rt::gset(n::G_GRIEVANCE_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_PHRASES")?);
    rt::gset(n::G_GRIEVANCE_PRONOUN, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_PRONOUN")?);
    rt::gset(n::G_GRIEVANCE_STRAIN, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_STRAIN")?);
    rt::gset(n::G_GRIEVANCE_STRAIN_SAID, rt::import_from(crate::compose::fallback_data::ID, "GRIEVANCE_STRAIN_SAID")?);
    rt::gset(n::G_GROWN_UP_WORDS, rt::import_from(crate::compose::fallback_data::ID, "GROWN_UP_WORDS")?);
    rt::gset(n::G_HABIT_ACT, rt::import_from(crate::compose::fallback_data::ID, "HABIT_ACT")?);
    rt::gset(n::G_HABIT_REPLY, rt::import_from(crate::compose::fallback_data::ID, "HABIT_REPLY")?);
    rt::gset(n::G_HAND, rt::import_from(crate::compose::fallback_data::ID, "HAND")?);
    rt::gset(n::G_HANDED_BACK, rt::import_from(crate::compose::fallback_data::ID, "HANDED_BACK")?);
    rt::gset(n::G_HAZARD_AFTER, rt::import_from(crate::compose::fallback_data::ID, "HAZARD_AFTER")?);
    rt::gset(n::G_HAZARD_WORDS, rt::import_from(crate::compose::fallback_data::ID, "HAZARD_WORDS")?);
    rt::gset(n::G_HEALTH_RECORD, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_RECORD")?);
    rt::gset(n::G_HEALTH_RECORD_LINES, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_RECORD_LINES")?);
    rt::gset(n::G_HEALTH_WHO, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_WHO")?);
    rt::gset(n::G_HEALTH_WORDS, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_WORDS")?);
    rt::gset(n::G_HEALTH_WORLD, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_WORLD")?);
    rt::gset(n::G_HANDS_BACK, rt::import_from(crate::compose::fallback_data::ID, "HANDS_BACK")?);
    rt::gset(n::G_HEDGE_POOL, rt::import_from(crate::compose::fallback_data::ID, "HEDGE_POOL")?);
    rt::gset(n::G_HELLO_STILL_THERE, rt::import_from(crate::compose::fallback_data::ID, "HELLO_STILL_THERE")?);
    rt::gset(n::G_HELLO_WITH_YOU, rt::import_from(crate::compose::fallback_data::ID, "HELLO_WITH_YOU")?);
    rt::gset(n::G_HELP, rt::import_from(crate::compose::fallback_data::ID, "HELP")?);
    rt::gset(n::G_HELPLINE_NOT_AN_AMBULANCE, rt::import_from(crate::compose::fallback_data::ID, "HELPLINE_NOT_AN_AMBULANCE")?);
    rt::gset(n::G_HELP_ALREADY, rt::import_from(crate::compose::fallback_data::ID, "HELP_ALREADY")?);
    rt::gset(n::G_HELP_TAIL, rt::import_from(crate::compose::fallback_data::ID, "HELP_TAIL")?);
    rt::gset(n::G_HELP_TOPIC, rt::import_from(crate::compose::fallback_data::ID, "HELP_TOPIC")?);
    rt::gset(n::G_HELP_TOPIC_ANY, rt::import_from(crate::compose::fallback_data::ID, "HELP_TOPIC_ANY")?);
    rt::gset(n::G_HOLD_AFTER, rt::import_from(crate::compose::fallback_data::ID, "HOLD_AFTER")?);
    rt::gset(n::G_HOUSE_VERB, rt::import_from(crate::compose::fallback_data::ID, "HOUSE_VERB")?);
    rt::gset(n::G_HOW_ARE_YOU, rt::import_from(crate::compose::fallback_data::ID, "HOW_ARE_YOU")?);
    rt::gset(n::G_HOW_ARE_YOU_ASKS, rt::import_from(crate::compose::fallback_data::ID, "HOW_ARE_YOU_ASKS")?);
    rt::gset(n::G_HOW_ARE_YOU_GOING_ON, rt::import_from(crate::compose::fallback_data::ID, "HOW_ARE_YOU_GOING_ON")?);
    rt::gset(n::G_HOW_ARE_YOU_GOING_ON_AFTER, rt::import_from(crate::compose::fallback_data::ID, "HOW_ARE_YOU_GOING_ON_AFTER")?);
    rt::gset(n::G_HOW_ARE_YOU_TAGS, rt::import_from(crate::compose::fallback_data::ID, "HOW_ARE_YOU_TAGS")?);
    rt::gset(n::G_HOW_TO_DECIDE_FILLER, rt::import_from(crate::compose::fallback_data::ID, "HOW_TO_DECIDE_FILLER")?);
    rt::gset(n::G_HOW_TO_DECIDE_LINES, rt::import_from(crate::compose::fallback_data::ID, "HOW_TO_DECIDE_LINES")?);
    rt::gset(n::G_HUMAN_EMPTY, rt::import_from(crate::compose::fallback_data::ID, "HUMAN_EMPTY")?);
    rt::gset(n::G_IDENTITY, rt::import_from(crate::compose::fallback_data::ID, "IDENTITY")?);
    rt::gset(n::G_IDIOM_GLAD, rt::import_from(crate::compose::fallback_data::ID, "IDIOM_GLAD")?);
    rt::gset(n::G_IDIOM_SHY, rt::import_from(crate::compose::fallback_data::ID, "IDIOM_SHY")?);
    rt::gset(n::G_ILL_AFTER, rt::import_from(crate::compose::fallback_data::ID, "ILL_AFTER")?);
    rt::gset(n::G_ILL_BEFORE, rt::import_from(crate::compose::fallback_data::ID, "ILL_BEFORE")?);
    rt::gset(n::G_ILL_SAID_OF_A_BODY, rt::import_from(crate::compose::fallback_data::ID, "ILL_SAID_OF_A_BODY")?);
    rt::gset(n::G_ILL_WILL_VERBS, rt::import_from(crate::compose::fallback_data::ID, "ILL_WILL_VERBS")?);
    rt::gset(n::G_IMPERATIVE, rt::import_from(crate::compose::fallback_data::ID, "IMPERATIVE")?);
    rt::gset(n::G_INVITED, rt::import_from(crate::compose::fallback_data::ID, "INVITED")?);
    rt::gset(n::G_INVITED_TO_TALK, rt::import_from(crate::compose::fallback_data::ID, "INVITED_TO_TALK")?);
    rt::gset(n::G_INVITE_ACTIVITY, rt::import_from(crate::compose::fallback_data::ID, "INVITE_ACTIVITY")?);
    rt::gset(n::G_INVITE_FILLER, rt::import_from(crate::compose::fallback_data::ID, "INVITE_FILLER")?);
    rt::gset(n::G_INVITE_NEVER, rt::import_from(crate::compose::fallback_data::ID, "INVITE_NEVER")?);
    rt::gset(n::G_INVITE_PRONOUN, rt::import_from(crate::compose::fallback_data::ID, "INVITE_PRONOUN")?);
    rt::gset(n::G_JUDGE_ASKS_FINE, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_ASKS_FINE")?);
    rt::gset(n::G_JUDGE_ASKS_MAD, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_ASKS_MAD")?);
    rt::gset(n::G_JUDGE_ASKS_SLIGHT, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_ASKS_SLIGHT")?);
    rt::gset(n::G_JUDGE_BARE_FACES, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_BARE_FACES")?);
    rt::gset(n::G_JUDGE_FINE, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_FINE")?);
    rt::gset(n::G_JUDGE_FINE_PLAIN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_FINE_PLAIN")?);
    rt::gset(n::G_JUDGE_LEAD, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_LEAD")?);
    rt::gset(n::G_JUDGE_NOD_WORDS, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NOD_WORDS")?);
    rt::gset(n::G_JUDGE_NOT_A_GERUND, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NOT_A_GERUND")?);
    rt::gset(n::G_JUDGE_NOT_A_VERDICT, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NOT_A_VERDICT")?);
    rt::gset(n::G_JUDGE_NOUN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NOUN")?);
    rt::gset(n::G_JUDGE_NO_PLAN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NO_PLAN")?);
    rt::gset(n::G_JUDGE_NO_PLAN_FINE, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NO_PLAN_FINE")?);
    rt::gset(n::G_JUDGE_NO_PLAN_MAD, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NO_PLAN_MAD")?);
    rt::gset(n::G_JUDGE_NO_PLAN_MIND, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_NO_PLAN_MIND")?);
    rt::gset(n::G_JUDGE_ONLY_A_PLAN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_ONLY_A_PLAN")?);
    rt::gset(n::G_JUDGE_PLAN_STOP, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_PLAN_STOP")?);
    rt::gset(n::G_JUDGE_SANE, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_SANE")?);
    rt::gset(n::G_JUDGE_SANE_PLAIN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_SANE_PLAIN")?);
    rt::gset(n::G_JUDGE_SELF_JUDGING, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_SELF_JUDGING")?);
    rt::gset(n::G_JUDGE_SOUNDS_FINE, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_SOUNDS_FINE")?);
    rt::gset(n::G_JUDGE_WISH_ANGRY, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_WISH_ANGRY")?);
    rt::gset(n::G_JUDGE_WORTH, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_WORTH")?);
    rt::gset(n::G_JUDGE_WORTH_PLAIN, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_WORTH_PLAIN")?);
    rt::gset(n::G_JUNK_CUES, rt::import_from(crate::compose::fallback_data::ID, "JUNK_CUES")?);
    rt::gset(n::G_KEEPS_FORGETTING, rt::import_from(crate::compose::fallback_data::ID, "KEEPS_FORGETTING")?);
    rt::gset(n::G_KNOCKED, rt::import_from(crate::compose::fallback_data::ID, "KNOCKED")?);
    rt::gset(n::G_KNOCKED_SPOTS, rt::import_from(crate::compose::fallback_data::ID, "KNOCKED_SPOTS")?);
    rt::gset(n::G_LANDED_BAD, rt::import_from(crate::compose::fallback_data::ID, "LANDED_BAD")?);
    rt::gset(n::G_LANGUAGE_FLUENCY, rt::import_from(crate::compose::fallback_data::ID, "LANGUAGE_FLUENCY")?);
    rt::gset(n::G_LATE_BEHIND_LINES, rt::import_from(crate::compose::fallback_data::ID, "LATE_BEHIND_LINES")?);
    rt::gset(n::G_LATE_NOW_LINES, rt::import_from(crate::compose::fallback_data::ID, "LATE_NOW_LINES")?);
    rt::gset(n::G_LAUGHING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LAUGHING_WORDS")?);
    rt::gset(n::G_LEFT_POOL, rt::import_from(crate::compose::fallback_data::ID, "LEFT_POOL")?);
    rt::gset(n::G_LEFT_POOL_GONE, rt::import_from(crate::compose::fallback_data::ID, "LEFT_POOL_GONE")?);
    rt::gset(n::G_LIVE_DELAY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_DELAY_WORDS")?);
    rt::gset(n::G_LIVE_HOURS_ASK, rt::import_from(crate::compose::fallback_data::ID, "LIVE_HOURS_ASK")?);
    rt::gset(n::G_LIVE_YES_NO_OPEN, rt::import_from(crate::compose::fallback_data::ID, "LIVE_YES_NO_OPEN")?);
    rt::gset(n::G_LIVE_INDOOR, rt::import_from(crate::compose::fallback_data::ID, "LIVE_INDOOR")?);
    rt::gset(n::G_LIVE_JOURNEY_ENDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_JOURNEY_ENDS")?);
    rt::gset(n::G_LIVE_KINDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_KINDS")?);
    rt::gset(n::G_LIVE_NEWS_REPLY, rt::import_from(crate::compose::fallback_data::ID, "LIVE_NEWS_REPLY")?);
    rt::gset(n::G_LIVE_NOT, rt::import_from(crate::compose::fallback_data::ID, "LIVE_NOT")?);
    rt::gset(n::G_LIVE_NOT_HOURS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_NOT_HOURS")?);
    rt::gset(n::G_LIVE_OPEN_CLOSE, rt::import_from(crate::compose::fallback_data::ID, "LIVE_OPEN_CLOSE")?);
    rt::gset(n::G_LIVE_PAPER_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_PAPER_WORDS")?);
    rt::gset(n::G_LIVE_ROAD_NAME, rt::import_from(crate::compose::fallback_data::ID, "LIVE_ROAD_NAME")?);
    rt::gset(n::G_LIVE_ROADS_NOT, rt::import_from(crate::compose::fallback_data::ID, "LIVE_ROADS_NOT")?);
    rt::gset(n::G_LIVE_ROAD_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_ROAD_WORDS")?);
    rt::gset(n::G_LIVE_SETTING, rt::import_from(crate::compose::fallback_data::ID, "LIVE_SETTING")?);
    rt::gset(n::G_LIVE_SKY, rt::import_from(crate::compose::fallback_data::ID, "LIVE_SKY")?);
    rt::gset(n::G_LIVE_SKY_OFF, rt::import_from(crate::compose::fallback_data::ID, "LIVE_SKY_OFF")?);
    rt::gset(n::G_LIVE_SKY_WHY, rt::import_from(crate::compose::fallback_data::ID, "LIVE_SKY_WHY")?);
    rt::gset(n::G_LIVE_SOON, rt::import_from(crate::compose::fallback_data::ID, "LIVE_SOON")?);
    rt::gset(n::G_LIVE_STRONG, rt::import_from(crate::compose::fallback_data::ID, "LIVE_STRONG")?);
    rt::gset(n::G_LIVE_TAKE_ALLOWED, rt::import_from(crate::compose::fallback_data::ID, "LIVE_TAKE_ALLOWED")?);
    rt::gset(n::G_LIVE_TAKE_ASK, rt::import_from(crate::compose::fallback_data::ID, "LIVE_TAKE_ASK")?);
    rt::gset(n::G_LIVE_TRAVEL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_TRAVEL_WORDS")?);
    rt::gset(n::G_LIVE_VENUE, rt::import_from(crate::compose::fallback_data::ID, "LIVE_VENUE")?);
    rt::gset(n::G_LIVE_VENUE_RE, rt::import_from(crate::compose::fallback_data::ID, "LIVE_VENUE_RE")?);
    rt::gset(n::G_LIVE_WEAR, rt::import_from(crate::compose::fallback_data::ID, "LIVE_WEAR")?);
    rt::gset(n::G_LIVE_WEATHER_WORDS, rt::import_from(crate::compose::fallback_data::ID, "LIVE_WEATHER_WORDS")?);
    rt::gset(n::G_LOCKED_OUT_LINES, rt::import_from(crate::compose::fallback_data::ID, "LOCKED_OUT_LINES")?);
    rt::gset(n::G_LOCKED_OUT_OF_THE_CAR, rt::import_from(crate::compose::fallback_data::ID, "LOCKED_OUT_OF_THE_CAR")?);
    rt::gset(n::G_LOST_A_THING, rt::import_from(crate::compose::fallback_data::ID, "LOST_A_THING")?);
    rt::gset(n::G_LOST_A_THING_AGAIN, rt::import_from(crate::compose::fallback_data::ID, "LOST_A_THING_AGAIN")?);
    rt::gset(n::G_LOW_DAY_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "LOW_DAY_REPLIES")?);
    rt::gset(n::G_LUMP, rt::import_from(crate::compose::fallback_data::ID, "LUMP")?);
    rt::gset(n::G_MANNERS_ONLY, rt::import_from(crate::compose::fallback_data::ID, "MANNERS_ONLY")?);
    rt::gset(n::G_MEDS_WORDS, rt::import_from(crate::compose::fallback_data::ID, "MEDS_WORDS")?);
    rt::gset(n::G_MEMORY, rt::import_from(crate::compose::fallback_data::ID, "MEMORY")?);
    rt::gset(n::G_MESS_PLACES, rt::import_from(crate::compose::fallback_data::ID, "MESS_PLACES")?);
    rt::gset(n::G_MILESTONE, rt::import_from(crate::compose::fallback_data::ID, "MILESTONE")?);
    rt::gset(n::G_MILESTONE_EVENT, rt::import_from(crate::compose::fallback_data::ID, "MILESTONE_EVENT")?);
    rt::gset(n::G_MISHAP_BACK, rt::import_from(crate::compose::fallback_data::ID, "MISHAP_BACK")?);
    rt::gset(n::G_MODEL_NAMED_WORDS, rt::import_from(crate::compose::fallback_data::ID, "MODEL_NAMED_WORDS")?);
    rt::gset(n::G_MONEY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "MONEY_WORDS")?);
    rt::gset(n::G_MOOD_AFTER, rt::import_from(crate::compose::fallback_data::ID, "MOOD_AFTER")?);
    rt::gset(n::G_MOOD_BEFORE, rt::import_from(crate::compose::fallback_data::ID, "MOOD_BEFORE")?);
    rt::gset(n::G_MOUTH_WORDS, rt::import_from(crate::compose::fallback_data::ID, "MOUTH_WORDS")?);
    rt::gset(n::G_MOVE_ON_AFTER, rt::import_from(crate::compose::fallback_data::ID, "MOVE_ON_AFTER")?);
    rt::gset(n::G_MYSELF, rt::import_from(crate::compose::fallback_data::ID, "MYSELF")?);
    rt::gset(n::G_MY_DOING, rt::import_from(crate::compose::fallback_data::ID, "MY_DOING")?);
    rt::gset(n::G_MY_OWN, rt::import_from(crate::compose::fallback_data::ID, "MY_OWN")?);
    rt::gset(n::G_MY_OWN_DAY, rt::import_from(crate::compose::fallback_data::ID, "MY_OWN_DAY")?);
    rt::gset(n::G_MY_PICK, rt::import_from(crate::compose::fallback_data::ID, "MY_PICK")?);
    rt::gset(n::G_MY_PICK_ASK, rt::import_from(crate::compose::fallback_data::ID, "MY_PICK_ASK")?);
    rt::gset(n::G_MY_PICK_NOTE, rt::import_from(crate::compose::fallback_data::ID, "MY_PICK_NOTE")?);
    rt::gset(n::G_MY_RECORDS, rt::import_from(crate::compose::fallback_data::ID, "MY_RECORDS")?);
    rt::gset(n::G_MY_WORKINGS, rt::import_from(crate::compose::fallback_data::ID, "MY_WORKINGS")?);
    rt::gset(n::G_NAMED_NEGATIVE, rt::import_from(crate::compose::fallback_data::ID, "NAMED_NEGATIVE")?);
    rt::gset(n::G_NAMED_TYPES, rt::import_from(crate::compose::fallback_data::ID, "NAMED_TYPES")?);
    rt::gset(n::G_NARROW_ANSWERED, rt::import_from(crate::compose::fallback_data::ID, "NARROW_ANSWERED")?);
    rt::gset(n::G_NARROW_SUBSTANCE, rt::import_from(crate::compose::fallback_data::ID, "NARROW_SUBSTANCE")?);
    rt::gset(n::G_NARROW_WORDS, rt::import_from(crate::compose::fallback_data::ID, "NARROW_WORDS")?);
    rt::gset(n::G_NEGATIVE, rt::import_from(crate::compose::fallback_data::ID, "NEGATIVE")?);
    rt::gset(n::G_NEGATIVE_CUES, rt::import_from(crate::compose::fallback_data::ID, "NEGATIVE_CUES")?);
    rt::gset(n::G_NEGATORS, rt::import_from(crate::compose::fallback_data::ID, "NEGATORS")?);
    rt::gset(n::G_NOTHING_AT_ALL, rt::import_from(crate::compose::fallback_data::ID, "NOTHING_AT_ALL")?);
    rt::gset(n::G_CONTRAST, rt::import_from(crate::compose::fallback_data::ID, "CONTRAST")?);
    rt::gset(n::G_NETWORK_WORDS, rt::import_from(crate::compose::fallback_data::ID, "NETWORK_WORDS")?);
    rt::gset(n::G_NEUTRAL, rt::import_from(crate::compose::fallback_data::ID, "NEUTRAL")?);
    rt::gset(n::G_NEVER_MIND, rt::import_from(crate::compose::fallback_data::ID, "NEVER_MIND")?);
    rt::gset(n::G_A_CORRECTION_TAKEN, rt::import_from(crate::compose::fallback_data::ID, "A_CORRECTION_TAKEN")?);
    rt::gset(n::G_NEWS_TO_COME, rt::import_from(crate::compose::fallback_data::ID, "NEWS_TO_COME")?);
    rt::gset(n::G_NOT_AN_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "NOT_AN_ANSWER")?);
    rt::gset(n::G_NOT_A_FORM, rt::import_from(crate::compose::fallback_data::ID, "NOT_A_FORM")?);
    rt::gset(n::G_NOT_A_NAME, rt::import_from(crate::compose::fallback_data::ID, "NOT_A_NAME")?);
    rt::gset(n::G_NOT_A_VERDICT_SUBJECT, rt::import_from(crate::compose::fallback_data::ID, "NOT_A_VERDICT_SUBJECT")?);
    rt::gset(n::G_NOT_CHOSEN, rt::import_from(crate::compose::fallback_data::ID, "NOT_CHOSEN")?);
    rt::gset(n::G_NOT_ENOUGH_REPLY, rt::import_from(crate::compose::fallback_data::ID, "NOT_ENOUGH_REPLY")?);
    rt::gset(n::G_NOT_FIT_ENOUGH, rt::import_from(crate::compose::fallback_data::ID, "NOT_FIT_ENOUGH")?);
    rt::gset(n::G_NOT_NOTED, rt::import_from(crate::compose::fallback_data::ID, "NOT_NOTED")?);
    rt::gset(n::G_NOT_PEOPLE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "NOT_PEOPLE_WORDS")?);
    rt::gset(n::G_NOT_THEIR_VERB, rt::import_from(crate::compose::fallback_data::ID, "NOT_THEIR_VERB")?);
    rt::gset(n::G_NOT_TOO_OLD, rt::import_from(crate::compose::fallback_data::ID, "NOT_TOO_OLD")?);
    rt::gset(n::G_NO_DIRECTION_REPLY, rt::import_from(crate::compose::fallback_data::ID, "NO_DIRECTION_REPLY")?);
    rt::gset(n::G_NO_MORE_OF, rt::import_from(crate::compose::fallback_data::ID, "NO_MORE_OF")?);
    rt::gset(n::G_NO_WORDS_ASKING, rt::import_from(crate::compose::fallback_data::ID, "NO_WORDS_ASKING")?);
    rt::gset(n::G_NO_WORDS_AT_THE_CARE, rt::import_from(crate::compose::fallback_data::ID, "NO_WORDS_AT_THE_CARE")?);
    rt::gset(n::G_NO_WORDS_SOMEONE, rt::import_from(crate::compose::fallback_data::ID, "NO_WORDS_SOMEONE")?);
    rt::gset(n::G_NO_WORDS_STUCK, rt::import_from(crate::compose::fallback_data::ID, "NO_WORDS_STUCK")?);
    rt::gset(n::G_OCCASION, rt::import_from(crate::compose::fallback_data::ID, "OCCASION")?);
    rt::gset(n::G_ONE_SKILL_RATED, rt::import_from(crate::compose::fallback_data::ID, "ONE_SKILL_RATED")?);
    rt::gset(n::G_ONGOING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ONGOING_WORDS")?);
    rt::gset(n::G_ONLY_FRONT, rt::import_from(crate::compose::fallback_data::ID, "ONLY_FRONT")?);
    rt::gset(n::G_OPINION_ASKS, rt::import_from(crate::compose::fallback_data::ID, "OPINION_ASKS")?);
    rt::gset(n::G_OURS, rt::import_from(crate::compose::fallback_data::ID, "OURS")?);
    rt::gset(n::G_OUTCOME_LINES, rt::import_from(crate::compose::fallback_data::ID, "OUTCOME_LINES")?);
    rt::gset(n::G_OWN_PERSON, rt::import_from(crate::compose::fallback_data::ID, "OWN_PERSON")?);
    rt::gset(n::G_OWN_PLACE, rt::import_from(crate::compose::fallback_data::ID, "OWN_PLACE")?);
    rt::gset(n::G_PARTICLE, rt::import_from(crate::compose::fallback_data::ID, "PARTICLE")?);
    rt::gset(n::G_PASSED_OUT_ANSWER, rt::import_from(crate::compose::fallback_data::ID, "PASSED_OUT_ANSWER")?);
    rt::gset(n::G_PASSED_OUT_PERSON, rt::import_from(crate::compose::fallback_data::ID, "PASSED_OUT_PERSON")?);
    rt::gset(n::G_PASSWORD_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "PASSWORD_TROUBLE")?);
    rt::gset(n::G_PAST_STATE_CUES, rt::import_from(crate::compose::fallback_data::ID, "PAST_STATE_CUES")?);
    rt::gset(n::G_PAUSE, rt::import_from(crate::compose::fallback_data::ID, "PAUSE")?);
    rt::gset(n::G_PENDING_DOUBT, rt::import_from(crate::compose::fallback_data::ID, "PENDING_DOUBT")?);
    rt::gset(n::G_PENDING_LANDED, rt::import_from(crate::compose::fallback_data::ID, "PENDING_LANDED")?);
    rt::gset(n::G_PENDING_WAITING, rt::import_from(crate::compose::fallback_data::ID, "PENDING_WAITING")?);
    rt::gset(n::G_PENDING_WHEN, rt::import_from(crate::compose::fallback_data::ID, "PENDING_WHEN")?);
    rt::gset(n::G_PERSON_WORDS, rt::import_from(crate::compose::fallback_data::ID, "PERSON_WORDS")?);
    rt::gset(n::G_PEST_WHO, rt::import_from(crate::compose::fallback_data::ID, "PEST_WHO")?);
    rt::gset(n::G_PETROL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "PETROL_WORDS")?);
    rt::gset(n::G_PET_CONDITION_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "PET_CONDITION_TROUBLE")?);
    rt::gset(n::G_PET_LOW_REPLY, rt::import_from(crate::compose::fallback_data::ID, "PET_LOW_REPLY")?);
    rt::gset(n::G_PET_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "PET_TROUBLE")?);
    rt::gset(n::G_PICKS_A_MECHANISM, rt::import_from(crate::compose::fallback_data::ID, "PICKS_A_MECHANISM")?);
    rt::gset(n::G_PICK_ONLY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "PICK_ONLY_WORDS")?);
    rt::gset(n::G_PLAIN_WORDS, rt::import_from(crate::compose::fallback_data::ID, "PLAIN_WORDS")?);
    rt::gset(n::G_PLAN, rt::import_from(crate::compose::fallback_data::ID, "PLAN")?);
    rt::gset(n::G_PLAN_DONE, rt::import_from(crate::compose::fallback_data::ID, "PLAN_DONE")?);
    rt::gset(n::G_PLAN_DONE_ACK, rt::import_from(crate::compose::fallback_data::ID, "PLAN_DONE_ACK")?);
    rt::gset(n::G_PLAN_KNOCKED, rt::import_from(crate::compose::fallback_data::ID, "PLAN_KNOCKED")?);
    rt::gset(n::G_PLASTER_IT, rt::import_from(crate::compose::fallback_data::ID, "PLASTER_IT")?);
    rt::gset(n::G_POINTING, rt::import_from(crate::compose::fallback_data::ID, "POINTING")?);
    rt::gset(n::G_POSITIVE, rt::import_from(crate::compose::fallback_data::ID, "POSITIVE")?);
    rt::gset(n::G_POSITIVE_CUES, rt::import_from(crate::compose::fallback_data::ID, "POSITIVE_CUES")?);
    rt::gset(n::G_A_WAIT_ENDING, rt::import_from(crate::compose::fallback_data::ID, "A_WAIT_ENDING")?);
    rt::gset(n::G_SOMETHING_CAME_APART, rt::import_from(crate::compose::fallback_data::ID, "SOMETHING_CAME_APART")?);
    rt::gset(n::G_PRAISE, rt::import_from(crate::compose::fallback_data::ID, "PRAISE")?);
    rt::gset(n::G_PREGNANCY_BLEEDING, rt::import_from(crate::compose::fallback_data::ID, "PREGNANCY_BLEEDING")?);
    rt::gset(n::G_PRESENCE_LEFTOVER, rt::import_from(crate::compose::fallback_data::ID, "PRESENCE_LEFTOVER")?);
    rt::gset(n::G_PRESENT, rt::import_from(crate::compose::fallback_data::ID, "PRESENT")?);
    rt::gset(n::G_PUNT, rt::import_from(crate::compose::fallback_data::ID, "PUNT")?);
    rt::gset(n::G_QUESTION_OPENERS, rt::import_from(crate::compose::fallback_data::ID, "QUESTION_OPENERS")?);
    rt::gset(n::G_QUESTION_WORDS, rt::import_from(crate::compose::fallback_data::ID, "QUESTION_WORDS")?);
    rt::gset(n::G_QUIET_MODULES, rt::import_from(crate::compose::fallback_data::ID, "QUIET_MODULES")?);
    rt::gset(n::G_QUOTE_LINES, rt::import_from(crate::compose::fallback_data::ID, "QUOTE_LINES")?);
    rt::gset(n::G_REACTIONS_CARE, rt::import_from(crate::compose::fallback_data::ID, "REACTIONS_CARE")?);
    rt::gset(n::G_REACTIONS_SAID, rt::import_from(crate::compose::fallback_data::ID, "REACTIONS_SAID")?);
    rt::gset(n::G_REACTION_DISBELIEF, rt::import_from(crate::compose::fallback_data::ID, "REACTION_DISBELIEF")?);
    rt::gset(n::G_REACTION_DISBELIEF_SAID, rt::import_from(crate::compose::fallback_data::ID, "REACTION_DISBELIEF_SAID")?);
    rt::gset(n::G_REACTION_LEAD, rt::import_from(crate::compose::fallback_data::ID, "REACTION_LEAD")?);
    rt::gset(n::G_REACTION_MISHAP, rt::import_from(crate::compose::fallback_data::ID, "REACTION_MISHAP")?);
    rt::gset(n::G_REACTION_MISHAP_SAID, rt::import_from(crate::compose::fallback_data::ID, "REACTION_MISHAP_SAID")?);
    rt::gset(n::G_REACTION_OUCH, rt::import_from(crate::compose::fallback_data::ID, "REACTION_OUCH")?);
    rt::gset(n::G_REACTION_OUCH_SAID, rt::import_from(crate::compose::fallback_data::ID, "REACTION_OUCH_SAID")?);
    rt::gset(n::G_REACTION_RELIEF, rt::import_from(crate::compose::fallback_data::ID, "REACTION_RELIEF")?);
    rt::gset(n::G_REACTION_RELIEF_SAID, rt::import_from(crate::compose::fallback_data::ID, "REACTION_RELIEF_SAID")?);
    rt::gset(n::G_REACTION_REPEAT, rt::import_from(crate::compose::fallback_data::ID, "REACTION_REPEAT")?);
    rt::gset(n::G_REACTION_REPEAT_FIRST, rt::import_from(crate::compose::fallback_data::ID, "REACTION_REPEAT_FIRST")?);
    rt::gset(n::G_REACTION_WORD, rt::import_from(crate::compose::fallback_data::ID, "REACTION_WORD")?);
    rt::gset(n::G_REACTION_WORDS, rt::import_from(crate::compose::fallback_data::ID, "REACTION_WORDS")?);
    rt::gset(n::G_REFUSED_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "REFUSED_REPLIES")?);
    rt::gset(n::G_RELATIONSHIP_DECISION, rt::import_from(crate::compose::fallback_data::ID, "RELATIONSHIP_DECISION")?);
    rt::gset(n::G_RELIEF, rt::import_from(crate::compose::fallback_data::ID, "RELIEF")?);
    rt::gset(n::G_REPAIR_RULE, rt::import_from(crate::compose::fallback_data::ID, "REPAIR_RULE")?);
    rt::gset(n::G_REPORT_FILLER, rt::import_from(crate::compose::fallback_data::ID, "REPORT_FILLER")?);
    rt::gset(n::G_REQUEST_CUES, rt::import_from(crate::compose::fallback_data::ID, "REQUEST_CUES")?);
    rt::gset(n::G_RESOLVED_AFTER, rt::import_from(crate::compose::fallback_data::ID, "RESOLVED_AFTER")?);
    rt::gset(n::G_RESOLVED_AFTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "RESOLVED_AFTER_THEM")?);
    rt::gset(n::G_RING_FOR_HELP, rt::import_from(crate::compose::fallback_data::ID, "RING_FOR_HELP")?);
    rt::gset(n::G_RING_THE_POLICE, rt::import_from(crate::compose::fallback_data::ID, "RING_THE_POLICE")?);
    rt::gset(n::G_ROUTINE, rt::import_from(crate::compose::fallback_data::ID, "ROUTINE")?);
    rt::gset(n::G_ROUTINE_NOT, rt::import_from(crate::compose::fallback_data::ID, "ROUTINE_NOT")?);
    rt::gset(n::G_ROUTINE_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "ROUTINE_PHRASES")?);
    rt::gset(n::G_ROUTINE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "ROUTINE_WORDS")?);
    rt::gset(n::G_RULED_OUT_DETERMINER, rt::import_from(crate::compose::fallback_data::ID, "RULED_OUT_DETERMINER")?);
    rt::gset(n::G_RUMINATION_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "RUMINATION_REPLIES")?);
    rt::gset(n::G_SAFETY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "SAFETY_WORDS")?);
    rt::gset(n::G_SAME_AGAIN, rt::import_from(crate::compose::fallback_data::ID, "SAME_AGAIN")?);
    rt::gset(n::G_SCHOOL_TROUBLE, rt::import_from(crate::compose::fallback_data::ID, "SCHOOL_TROUBLE")?);
    rt::gset(n::G_SCHOOL_WHO, rt::import_from(crate::compose::fallback_data::ID, "SCHOOL_WHO")?);
    rt::gset(n::G_SCHOOL_WORDS, rt::import_from(crate::compose::fallback_data::ID, "SCHOOL_WORDS")?);
    rt::gset(n::G_SECRETS_KEEP_SLIPPING, rt::import_from(crate::compose::fallback_data::ID, "SECRETS_KEEP_SLIPPING")?);
    rt::gset(n::G_SEEN_TO_VERB, rt::import_from(crate::compose::fallback_data::ID, "SEEN_TO_VERB")?);
    rt::gset(n::G_SELF_BLAME, rt::import_from(crate::compose::fallback_data::ID, "SELF_BLAME")?);
    rt::gset(n::G_SELF_EATING_WORDS, rt::import_from(crate::compose::fallback_data::ID, "SELF_EATING_WORDS")?);
    rt::gset(n::G_SELF_FILLER, rt::import_from(crate::compose::fallback_data::ID, "SELF_FILLER")?);
    rt::gset(n::G_SELF_GROUP, rt::import_from(crate::compose::fallback_data::ID, "SELF_GROUP")?);
    rt::gset(n::G_SELF_JOB, rt::import_from(crate::compose::fallback_data::ID, "SELF_JOB")?);
    rt::gset(n::G_SELF_JUDGEMENT, rt::import_from(crate::compose::fallback_data::ID, "SELF_JUDGEMENT")?);
    rt::gset(n::G_SELF_NOBODY, rt::import_from(crate::compose::fallback_data::ID, "SELF_NOBODY")?);
    rt::gset(n::G_SELF_NOUN, rt::import_from(crate::compose::fallback_data::ID, "SELF_NOUN")?);
    rt::gset(n::G_SICKNESS, rt::import_from(crate::compose::fallback_data::ID, "SICKNESS")?);
    rt::gset(n::G_SOMEBODY_HURT, rt::import_from(crate::compose::fallback_data::ID, "SOMEBODY_HURT")?);
    rt::gset(n::G_SOMEONE_ELSES_DAY, rt::import_from(crate::compose::fallback_data::ID, "SOMEONE_ELSES_DAY")?);
    rt::gset(n::G_SOMEONE_GONE, rt::import_from(crate::compose::fallback_data::ID, "SOMEONE_GONE")?);
    rt::gset(n::G_SOMEONE_LEAVING, rt::import_from(crate::compose::fallback_data::ID, "SOMEONE_LEAVING")?);
    rt::gset(n::G_SOMEONE_SERIOUSLY_ILL, rt::import_from(crate::compose::fallback_data::ID, "SOMEONE_SERIOUSLY_ILL")?);
    rt::gset(n::G_SORE_AMBIGUOUS, rt::import_from(crate::compose::fallback_data::ID, "SORE_AMBIGUOUS")?);
    rt::gset(n::G_SORE_HANDS, rt::import_from(crate::compose::fallback_data::ID, "SORE_HANDS")?);
    rt::gset(n::G_SORE_ORDINARY, rt::import_from(crate::compose::fallback_data::ID, "SORE_ORDINARY")?);
    rt::gset(n::G_SORE_SERIOUS, rt::import_from(crate::compose::fallback_data::ID, "SORE_SERIOUS")?);
    rt::gset(n::G_SORE_WORDS, rt::import_from(crate::compose::fallback_data::ID, "SORE_WORDS")?);
    rt::gset(n::G_RETURNED_TO_A_THING, rt::import_from(crate::compose::fallback_data::ID, "RETURNED_TO_A_THING")?);
    rt::gset(n::G_RETURNED_TO_IT, rt::import_from(crate::compose::fallback_data::ID, "RETURNED_TO_IT")?);
    rt::gset(n::G_RETURNED_TO_IT_FIRST, rt::import_from(crate::compose::fallback_data::ID, "RETURNED_TO_IT_FIRST")?);
    rt::gset(n::G_SORRY_FOR_ASKING, rt::import_from(crate::compose::fallback_data::ID, "SORRY_FOR_ASKING")?);
    rt::gset(n::G_SORRY_ON_ITS_OWN, rt::import_from(crate::compose::fallback_data::ID, "SORRY_ON_ITS_OWN")?);
    rt::gset(n::G_STATE_CUES, rt::import_from(crate::compose::fallback_data::ID, "STATE_CUES")?);
    rt::gset(n::G_STILL_HERE_AFTER, rt::import_from(crate::compose::fallback_data::ID, "STILL_HERE_AFTER")?);
    rt::gset(n::G_STRETCH_OF_TIME, rt::import_from(crate::compose::fallback_data::ID, "STRETCH_OF_TIME")?);
    rt::gset(n::G_SUDDEN_LOSS, rt::import_from(crate::compose::fallback_data::ID, "SUDDEN_LOSS")?);
    rt::gset(n::G_SUMMONS_RANG, rt::import_from(crate::compose::fallback_data::ID, "SUMMONS_RANG")?);
    rt::gset(n::G_SUMMONS_SEEN, rt::import_from(crate::compose::fallback_data::ID, "SUMMONS_SEEN")?);
    rt::gset(n::G_SUMMONS_WRITTEN, rt::import_from(crate::compose::fallback_data::ID, "SUMMONS_WRITTEN")?);
    rt::gset(n::G_SYMPTOM, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM")?);
    rt::gset(n::G_SYMPTOM_COLD, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM_COLD")?);
    rt::gset(n::G_SYMPTOM_WORDS, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM_WORDS")?);
    rt::gset(n::G_TAG_CONFIRM, rt::import_from(crate::compose::fallback_data::ID, "TAG_CONFIRM")?);
    rt::gset(n::G_TAG_UNSURE, rt::import_from(crate::compose::fallback_data::ID, "TAG_UNSURE")?);
    rt::gset(n::G_TASTES, rt::import_from(crate::compose::fallback_data::ID, "TASTES")?);
    rt::gset(n::G_TASTE_GENERAL, rt::import_from(crate::compose::fallback_data::ID, "TASTE_GENERAL")?);
    rt::gset(n::G_TELL_HARD_LINES, rt::import_from(crate::compose::fallback_data::ID, "TELL_HARD_LINES")?);
    rt::gset(n::G_TENANT_WHO, rt::import_from(crate::compose::fallback_data::ID, "TENANT_WHO")?);
    rt::gset(n::G_THANKS, rt::import_from(crate::compose::fallback_data::ID, "THANKS")?);
    rt::gset(n::G_THANKS_AFTER, rt::import_from(crate::compose::fallback_data::ID, "THANKS_AFTER")?);
    rt::gset(n::G_THANKS_ONLY, rt::import_from(crate::compose::fallback_data::ID, "THANKS_ONLY")?);
    rt::gset(n::G_THANKS_THEN_SAID, rt::import_from(crate::compose::fallback_data::ID, "THANKS_THEN_SAID")?);
    rt::gset(n::G_THANKS_WORDS, rt::import_from(crate::compose::fallback_data::ID, "THANKS_WORDS")?);
    rt::gset(n::G_THANK_WORDS, rt::import_from(crate::compose::fallback_data::ID, "THANK_WORDS")?);
    rt::gset(n::G_THE_FIRST_HOUR_AND_A_CHILD, rt::import_from(crate::compose::fallback_data::ID, "THE_FIRST_HOUR_AND_A_CHILD")?);
    rt::gset(n::G_THING_AFTER, rt::import_from(crate::compose::fallback_data::ID, "THING_AFTER")?);
    rt::gset(n::G_THING_STATES, rt::import_from(crate::compose::fallback_data::ID, "THING_STATES")?);
    rt::gset(n::G_THING_SUBJECT, rt::import_from(crate::compose::fallback_data::ID, "THING_SUBJECT")?);
    rt::gset(n::G_THREAD, rt::import_from(crate::compose::fallback_data::ID, "THREAD")?);
    rt::gset(n::G_THREAD_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "THREAD_PEOPLE")?);
    rt::gset(n::G_THREAD_TURNS, rt::import_from(crate::compose::fallback_data::ID, "THREAD_TURNS")?);
    rt::gset(n::G_TIGHT_MONEY, rt::import_from(crate::compose::fallback_data::ID, "TIGHT_MONEY")?);
    rt::gset(n::G_TIGHT_MONEY_MORE, rt::import_from(crate::compose::fallback_data::ID, "TIGHT_MONEY_MORE")?);
    rt::gset(n::G_TIPS_AHEAD, rt::import_from(crate::compose::fallback_data::ID, "TIPS_AHEAD")?);
    rt::gset(n::G_TIPS_CLAUSE, rt::import_from(crate::compose::fallback_data::ID, "TIPS_CLAUSE")?);
    rt::gset(n::G_TIPS_LINES, rt::import_from(crate::compose::fallback_data::ID, "TIPS_LINES")?);
    rt::gset(n::G_TIPS_OWNER, rt::import_from(crate::compose::fallback_data::ID, "TIPS_OWNER")?);
    rt::gset(n::G_TIPS_THING, rt::import_from(crate::compose::fallback_data::ID, "TIPS_THING")?);
    rt::gset(n::G_TIPS_UNIT, rt::import_from(crate::compose::fallback_data::ID, "TIPS_UNIT")?);
    rt::gset(n::G_TIPS_VERB, rt::import_from(crate::compose::fallback_data::ID, "TIPS_VERB")?);
    rt::gset(n::G_TIRED, rt::import_from(crate::compose::fallback_data::ID, "TIRED")?);
    rt::gset(n::G_TOO_MUCH, rt::import_from(crate::compose::fallback_data::ID, "TOO_MUCH")?);
    rt::gset(n::G_TOO_MUCH_PHRASES, rt::import_from(crate::compose::fallback_data::ID, "TOO_MUCH_PHRASES")?);
    rt::gset(n::G_TRADER_WORDS, rt::import_from(crate::compose::fallback_data::ID, "TRADER_WORDS")?);
    rt::gset(n::G_TRADES_WHO, rt::import_from(crate::compose::fallback_data::ID, "TRADES_WHO")?);
    rt::gset(n::G_TRADE_OFF_LEAN, rt::import_from(crate::compose::fallback_data::ID, "TRADE_OFF_LEAN")?);
    rt::gset(n::G_TREATMENT_HARM, rt::import_from(crate::compose::fallback_data::ID, "TREATMENT_HARM")?);
    rt::gset(n::G_TRIED_HELPED_ELSEWHERE, rt::import_from(crate::compose::fallback_data::ID, "TRIED_HELPED_ELSEWHERE")?);
    rt::gset(n::G_TRIED_HELPED_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "TRIED_HELPED_REPLIES")?);
    rt::gset(n::G_ELDER_AID_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "ELDER_AID_REPLIES")?);
    rt::gset(n::G_ELDER_CLINIC_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "ELDER_CLINIC_REPLIES")?);
    rt::gset(n::G_ELDER_DOCTOR_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "ELDER_DOCTOR_REPLIES")?);
    rt::gset(n::G_ELDER_HELP_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "ELDER_HELP_REPLIES")?);
    rt::gset(n::G_TRIED_IT_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "TRIED_IT_REPLIES")?);
    rt::gset(n::G_TRIED_NO_CHANGE_ELSEWHERE, rt::import_from(crate::compose::fallback_data::ID, "TRIED_NO_CHANGE_ELSEWHERE")?);
    rt::gset(n::G_TRIED_NO_CHANGE_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "TRIED_NO_CHANGE_REPLIES")?);
    rt::gset(n::G_TRIED_WORSE_ELSEWHERE, rt::import_from(crate::compose::fallback_data::ID, "TRIED_WORSE_ELSEWHERE")?);
    rt::gset(n::G_TRIED_WORSE_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "TRIED_WORSE_REPLIES")?);
    rt::gset(n::G_TROUBLE_CUES, rt::import_from(crate::compose::fallback_data::ID, "TROUBLE_CUES")?);
    rt::gset(n::G_UNKNOWN, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN")?);
    rt::gset(n::G_UNKNOWN_ABOUT_A_PET, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_ABOUT_A_PET")?);
    rt::gset(n::G_UNKNOWN_ABOUT_SOMEONE, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_ABOUT_SOMEONE")?);
    rt::gset(n::G_UNKNOWN_DECIDE, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_DECIDE")?);
    rt::gset(n::G_UNKNOWN_HEALTH, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_HEALTH")?);
    rt::gset(n::G_UNKNOWN_MONEY, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_MONEY")?);
    rt::gset(n::G_UNKNOWN_REALISTIC, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_REALISTIC")?);
    rt::gset(n::G_UNKNOWN_REALISTIC_CARE, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_REALISTIC_CARE")?);
    rt::gset(n::G_UNKNOWN_TOO_LATE, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_TOO_LATE")?);
    rt::gset(n::G_UNKNOWN_WHO, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_WHO")?);
    rt::gset(n::G_UNKNOWN_WORD, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_WORD")?);
    rt::gset(n::G_UNKNOWN_WEIRD_BARE, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_WEIRD_BARE")?);
    rt::gset(n::G_UNKNOWN_WORRY, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN_WORRY")?);
    rt::gset(n::G_VERDICT_ANNOY, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_ANNOY")?);
    rt::gset(n::G_VERDICT_BAD, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_BAD")?);
    rt::gset(n::G_VERDICT_FIRST, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_FIRST")?);
    rt::gset(n::G_VERDICT_HEAVY, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_HEAVY")?);
    rt::gset(n::G_VERDICT_LUCK, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_LUCK")?);
    rt::gset(n::G_VERDICT_NUMB, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_NUMB")?);
    rt::gset(n::G_VERDICT_QUEUE, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_QUEUE")?);
    rt::gset(n::G_VERDICT_ROUGH, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_ROUGH")?);
    rt::gset(n::G_VERDICT_SETBACK, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_SETBACK")?);
    rt::gset(n::G_VERDICT_SHAME, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_SHAME")?);
    rt::gset(n::G_VERDICT_WORD, rt::import_from(crate::compose::fallback_data::ID, "VERDICT_WORD")?);
    rt::gset(n::G_VET_WHO, rt::import_from(crate::compose::fallback_data::ID, "VET_WHO")?);
    rt::gset(n::G_VIEW_AFTER_A_DEATH, rt::import_from(crate::compose::fallback_data::ID, "VIEW_AFTER_A_DEATH")?);
    rt::gset(n::G_VIEW_ASK_LINES, rt::import_from(crate::compose::fallback_data::ID, "VIEW_ASK_LINES")?);
    rt::gset(n::G_VIEW_COMPANY, rt::import_from(crate::compose::fallback_data::ID, "VIEW_COMPANY")?);
    rt::gset(n::G_VIEW_DECIDE, rt::import_from(crate::compose::fallback_data::ID, "VIEW_DECIDE")?);
    rt::gset(n::G_VIEW_HANDBACK, rt::import_from(crate::compose::fallback_data::ID, "VIEW_HANDBACK")?);
    rt::gset(n::G_VIEW_LEAD_IN, rt::import_from(crate::compose::fallback_data::ID, "VIEW_LEAD_IN")?);
    rt::gset(n::G_VIEW_LINES, rt::import_from(crate::compose::fallback_data::ID, "VIEW_LINES")?);
    rt::gset(n::G_VIEW_MIRROR_LINES, rt::import_from(crate::compose::fallback_data::ID, "VIEW_MIRROR_LINES")?);
    rt::gset(n::G_VIEW_NO_SUBJECT, rt::import_from(crate::compose::fallback_data::ID, "VIEW_NO_SUBJECT")?);
    rt::gset(n::G_VIEW_ONLY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "VIEW_ONLY_WORDS")?);
    rt::gset(n::G_VIEW_ON_GOOD_NEWS, rt::import_from(crate::compose::fallback_data::ID, "VIEW_ON_GOOD_NEWS")?);
    rt::gset(n::G_VISIT_PRONOUNS, rt::import_from(crate::compose::fallback_data::ID, "VISIT_PRONOUNS")?);
    rt::gset(n::G_WALKED_INTO_POOL, rt::import_from(crate::compose::fallback_data::ID, "WALKED_INTO_POOL")?);
    rt::gset(n::G_WASNT_THERE, rt::import_from(crate::compose::fallback_data::ID, "WASNT_THERE")?);
    rt::gset(n::G_WHERE_SOMETHING_WRONG, rt::import_from(crate::compose::fallback_data::ID, "WHERE_SOMETHING_WRONG")?);
    rt::gset(n::G_WHOLE_LIST_AFTER, rt::import_from(crate::compose::fallback_data::ID, "WHOLE_LIST_AFTER")?);
    rt::gset(n::G_WHO_TO_ASK, rt::import_from(crate::compose::fallback_data::ID, "WHO_TO_ASK")?);
    rt::gset(n::G_WHY_AFTER_TASTE, rt::import_from(crate::compose::fallback_data::ID, "WHY_AFTER_TASTE")?);
    rt::gset(n::G_WILD_BIRDS, rt::import_from(crate::compose::fallback_data::ID, "WILD_BIRDS")?);
    rt::gset(n::G_WIN_IN_A_SILENCE, rt::import_from(crate::compose::fallback_data::ID, "WIN_IN_A_SILENCE")?);
    rt::gset(n::G_WIN_AND_A_COST, rt::import_from(crate::compose::fallback_data::ID, "WIN_AND_A_COST")?);
    rt::gset(n::G_WITH_YOU_AFTER, rt::import_from(crate::compose::fallback_data::ID, "WITH_YOU_AFTER")?);
    rt::gset(n::G_WORDING_LINES, rt::import_from(crate::compose::fallback_data::ID, "WORDING_LINES")?);
    rt::gset(n::G_WORD_ANYWHERE, rt::import_from(crate::compose::fallback_data::ID, "WORD_ANYWHERE")?);
    rt::gset(n::G_WORD_FIXES, rt::import_from(crate::compose::fallback_data::ID, "WORD_FIXES")?);
    rt::gset(n::G_WORK_ABOUT, rt::import_from(crate::compose::fallback_data::ID, "WORK_ABOUT")?);
    rt::gset(n::G_WORK_WHO, rt::import_from(crate::compose::fallback_data::ID, "WORK_WHO")?);
    rt::gset(n::G_WORRY_FILLER, rt::import_from(crate::compose::fallback_data::ID, "WORRY_FILLER")?);
    rt::gset(n::G_WORRY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "WORRY_WORDS")?);
    rt::gset(n::G_YOURS, rt::import_from(crate::compose::fallback_data::ID, "YOURS")?);
    rt::gset(n::G_YOU_SUBJECTS, rt::import_from(crate::compose::fallback_data::ID, "YOU_SUBJECTS")?);
    rt::gset(n::G__A_PERSON, rt::import_from(crate::compose::fallback_data::ID, "_A_PERSON")?);
    rt::gset(n::G__A_SOCIAL_THING, rt::import_from(crate::compose::fallback_data::ID, "_A_SOCIAL_THING")?);
    rt::gset(n::G__BOUNDED, rt::import_from(crate::compose::fallback_data::ID, "_BOUNDED")?);
    rt::gset(n::G__COPULA, rt::import_from(crate::compose::fallback_data::ID, "_COPULA")?);
    rt::gset(n::G__CREATIVE, rt::import_from(crate::compose::fallback_data::ID, "_CREATIVE")?);
    rt::gset(n::G__DAY_WORDS, rt::import_from(crate::compose::fallback_data::ID, "_DAY_WORDS")?);
    rt::gset(n::G__ECHO_FILLER, rt::import_from(crate::compose::fallback_data::ID, "_ECHO_FILLER")?);
    rt::gset(n::G__ISSUER, rt::import_from(crate::compose::fallback_data::ID, "_ISSUER")?);
    rt::gset(n::G__MONEY_NOUN, rt::import_from(crate::compose::fallback_data::ID, "_MONEY_NOUN")?);
    rt::gset(n::G__NOT_AN_OWN_THING, rt::import_from(crate::compose::fallback_data::ID, "_NOT_AN_OWN_THING")?);
    rt::gset(n::G__NO_DAY_OF_THEIR_OWN, rt::import_from(crate::compose::fallback_data::ID, "_NO_DAY_OF_THEIR_OWN")?);
    rt::gset(n::G__OPENING_QUESTIONS, rt::import_from(crate::compose::fallback_data::ID, "_OPENING_QUESTIONS")?);
    rt::gset(n::G__START_ASK, rt::import_from(crate::compose::fallback_data::ID, "_START_ASK")?);
    rt::gset(n::G__SUBJECT_AFTER_AM, rt::import_from(crate::compose::fallback_data::ID, "_SUBJECT_AFTER_AM")?);
    rt::gset(n::G__THING_DONE_LINES, rt::import_from(crate::compose::fallback_data::ID, "_THING_DONE_LINES")?);
    rt::gset(n::G__THREAD_PEOPLE, rt::import_from(crate::compose::fallback_data::ID, "_THREAD_PEOPLE")?);
    rt::gset(n::G__VERDICT_DET, rt::import_from(crate::compose::fallback_data::ID, "_VERDICT_DET")?);
    rt::gset(n::G__VERDICT_LEAD, rt::import_from(crate::compose::fallback_data::ID, "_VERDICT_LEAD")?);
    rt::gset(n::G__WAS, rt::import_from(crate::compose::fallback_data::ID, "_WAS")?);
    rt::gset(n::G__WOUND, rt::import_from(crate::compose::fallback_data::ID, "_WOUND")?);
    rt::gset(n::G_A_BAD_TIME_TOLD, rt::import_from(crate::compose::fallback_data::ID, "A_BAD_TIME_TOLD")?);
    rt::gset(n::G_A_DAY_ASKED_PLAIN, rt::import_from(crate::compose::fallback_data::ID, "A_DAY_ASKED_PLAIN")?);
    rt::gset(n::G_A_NAMED_AFTER, rt::import_from(crate::compose::fallback_data::ID, "A_NAMED_AFTER")?);
    rt::gset(n::G_A_NAMED_AFTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "A_NAMED_AFTER_THEM")?);
    rt::gset(n::G_A_NAME_STORY, rt::import_from(crate::compose::fallback_data::ID, "A_NAME_STORY")?);
    rt::gset(n::G_A_NAME_TOLD, rt::import_from(crate::compose::fallback_data::ID, "A_NAME_TOLD")?);
    rt::gset(n::G_A_PLAN_THAT_FELL_THROUGH, rt::import_from(crate::compose::fallback_data::ID, "A_PLAN_THAT_FELL_THROUGH")?);
    rt::gset(n::G_A_STATE_NOW, rt::import_from(crate::compose::fallback_data::ID, "A_STATE_NOW")?);
    rt::gset(n::G_A_STATE_PAST, rt::import_from(crate::compose::fallback_data::ID, "A_STATE_PAST")?);
    rt::gset(n::G_A_THING_CAME_OUT_WRONG, rt::import_from(crate::compose::fallback_data::ID, "A_THING_CAME_OUT_WRONG")?);
    rt::gset(n::G_ABSENCE, rt::import_from(crate::compose::fallback_data::ID, "ABSENCE")?);
    rt::gset(n::G_A_BOOKING_AHEAD, rt::import_from(crate::compose::fallback_data::ID, "A_BOOKING_AHEAD")?);
    rt::gset(n::G_A_BOOKING_AHEAD_DATED, rt::import_from(crate::compose::fallback_data::ID, "A_BOOKING_AHEAD_DATED")?);
    rt::gset(n::G_A_WAY_OF_BEING, rt::import_from(crate::compose::fallback_data::ID, "A_WAY_OF_BEING")?);
    rt::gset(n::G_BARE_PICK_LOST, rt::import_from(crate::compose::fallback_data::ID, "BARE_PICK_LOST")?);
    rt::gset(n::G_DITHER_SUBJECT, rt::import_from(crate::compose::fallback_data::ID, "DITHER_SUBJECT")?);
    rt::gset(n::G_HABIT_PROBLEM_ACT, rt::import_from(crate::compose::fallback_data::ID, "HABIT_PROBLEM_ACT")?);
    rt::gset(n::G_HEAVY_NEWS, rt::import_from(crate::compose::fallback_data::ID, "HEAVY_NEWS")?);
    rt::gset(n::G_HURT_EVENT, rt::import_from(crate::compose::fallback_data::ID, "HURT_EVENT")?);
    rt::gset(n::G_LEFT_BEHIND, rt::import_from(crate::compose::fallback_data::ID, "LEFT_BEHIND")?);
    rt::gset(n::G_NAMED_BODIES, rt::import_from(crate::compose::fallback_data::ID, "NAMED_BODIES")?);
    rt::gset(n::G_NOT_WHAT_I_SAID, rt::import_from(crate::compose::fallback_data::ID, "NOT_WHAT_I_SAID")?);
    rt::gset(n::G_NUMBER_PLACES, rt::import_from(crate::compose::fallback_data::ID, "NUMBER_PLACES")?);
    rt::gset(n::G_ONLINE_ASK, rt::import_from(crate::compose::fallback_data::ID, "ONLINE_ASK")?);
    rt::gset(n::G_PASSED_OUT, rt::import_from(crate::compose::fallback_data::ID, "PASSED_OUT")?);
    rt::gset(n::G_PASSING_OUT_A_THING, rt::import_from(crate::compose::fallback_data::ID, "PASSING_OUT_A_THING")?);
    rt::gset(n::G_PAUSE_IN_A_SAFETY_THREAD, rt::import_from(crate::compose::fallback_data::ID, "PAUSE_IN_A_SAFETY_THREAD")?);
    rt::gset(n::G_PRIVACY_ASK, rt::import_from(crate::compose::fallback_data::ID, "PRIVACY_ASK")?);
    rt::gset(n::G_PRIVACY_SHAPES, rt::import_from(crate::compose::fallback_data::ID, "PRIVACY_SHAPES")?);
    rt::gset(n::G_THE_DAY, rt::import_from(crate::compose::fallback_data::ID, "THE_DAY")?);
    rt::gset(n::G_WORDING_SOMEONE, rt::import_from(crate::compose::fallback_data::ID, "WORDING_SOMEONE")?);
    rt::gset(n::G__LANDED, rt::import_from(crate::compose::fallback_data::ID, "_LANDED")?);
    rt::gset(n::G_ABOUT, rt::import_from(crate::compose::fallback::ID, "ABOUT")?);
    rt::gset(n::G_ABOUT_SELF, rt::import_from(crate::compose::fallback::ID, "ABOUT_SELF")?);
    rt::gset(n::G_ABOUT_TALLY, rt::import_from(crate::compose::fallback::ID, "ABOUT_TALLY")?);
    rt::gset(n::G_ABOUT_WORDS, rt::import_from(crate::compose::fallback::ID, "ABOUT_WORDS")?);
    rt::gset(n::G_ACK, rt::import_from(crate::compose::fallback::ID, "ACK")?);
    rt::gset(n::G_ACKS, rt::import_from(crate::compose::fallback::ID, "ACKS")?);
    rt::gset(n::G_ACK_AFTER_TROUBLE, rt::import_from(crate::compose::fallback::ID, "ACK_AFTER_TROUBLE")?);
    rt::gset(n::G_ACK_WARM, rt::import_from(crate::compose::fallback::ID, "ACK_WARM")?);
    rt::gset(n::G_ACTS_FOR_ME, rt::import_from(crate::compose::fallback::ID, "ACTS_FOR_ME")?);
    rt::gset(n::G_AGREEMENT, rt::import_from(crate::compose::fallback::ID, "AGREEMENT")?);
    rt::gset(n::G_AIM_HEADS, rt::import_from(crate::compose::fallback::ID, "AIM_HEADS")?);
    rt::gset(n::G_ANIMALS, rt::import_from(crate::compose::fallback::ID, "ANIMALS")?);
    rt::gset(n::G_ANSWERING_A_QUOTED_ASK, rt::import_from(crate::compose::fallback::ID, "ANSWERING_A_QUOTED_ASK")?);
    rt::gset(n::G_A_BIRTHDAY_STILL_TO_COME, rt::import_from(crate::compose::fallback::ID, "A_BIRTHDAY_STILL_TO_COME")?);
    rt::gset(n::G_A_BIT_PAST_IT, rt::import_from(crate::compose::fallback::ID, "A_BIT_PAST_IT")?);
    rt::gset(n::G_A_CHILD, rt::import_from(crate::compose::fallback::ID, "A_CHILD")?);
    rt::gset(n::G_A_CHILD_LEAVING, rt::import_from(crate::compose::fallback::ID, "A_CHILD_LEAVING")?);
    rt::gset(n::G_A_CHILD_LEFT, rt::import_from(crate::compose::fallback::ID, "A_CHILD_LEFT")?);
    rt::gset(n::G_A_COMPARISON_OF_STANDING, rt::import_from(crate::compose::fallback::ID, "A_COMPARISON_OF_STANDING")?);
    rt::gset(n::G_A_COST_SOMEBODY_ASKS, rt::import_from(crate::compose::fallback::ID, "A_COST_SOMEBODY_ASKS")?);
    rt::gset(n::G_A_DISMISSAL, rt::import_from(crate::compose::fallback::ID, "A_DISMISSAL")?);
    rt::gset(n::G_A_DREAD, rt::import_from(crate::compose::fallback::ID, "A_DREAD")?);
    rt::gset(n::G_A_GOOD_TIME, rt::import_from(crate::compose::fallback::ID, "A_GOOD_TIME")?);
    rt::gset(n::G_A_GOOD_TIME_IN_A_CARE_THREAD, rt::import_from(crate::compose::fallback::ID, "A_GOOD_TIME_IN_A_CARE_THREAD")?);
    rt::gset(n::G_A_HELP_WORD, rt::import_from(crate::compose::fallback::ID, "A_HELP_WORD")?);
    rt::gset(n::G_A_LAUGH, rt::import_from(crate::compose::fallback::ID, "A_LAUGH")?);
    rt::gset(n::G_A_MOOD_WITH_A_CATCH, rt::import_from(crate::compose::fallback::ID, "A_MOOD_WITH_A_CATCH")?);
    rt::gset(n::G_A_SMALL_DAY, rt::import_from(crate::compose::fallback::ID, "A_SMALL_DAY")?);
    rt::gset(n::G_A_SORRY_ON_ITS_OWN, rt::import_from(crate::compose::fallback::ID, "A_SORRY_ON_ITS_OWN")?);
    rt::gset(n::G_A_SUGGESTED, rt::import_from(crate::compose::fallback::ID, "A_SUGGESTED")?);
    rt::gset(n::G_A_SUGGESTED_BY_SOMEONE, rt::import_from(crate::compose::fallback::ID, "A_SUGGESTED_BY_SOMEONE")?);
    rt::gset(n::G_A_THING_LOOKS_SAD, rt::import_from(crate::compose::fallback::ID, "A_THING_LOOKS_SAD")?);
    rt::gset(n::G_A_THING_THEY_REGRET, rt::import_from(crate::compose::fallback::ID, "A_THING_THEY_REGRET")?);
    rt::gset(n::G_A_WANT_IT_OVER, rt::import_from(crate::compose::fallback::ID, "A_WANT_IT_OVER")?);
    rt::gset(n::G_A_WAY_OF_BEING, rt::import_from(crate::compose::fallback::ID, "A_WAY_OF_BEING")?);
    rt::gset(n::G_BAD_STRETCH, rt::import_from(crate::compose::fallback::ID, "BAD_STRETCH")?);
    rt::gset(n::G_BAD_STRETCH_REPLIES, rt::import_from(crate::compose::fallback::ID, "BAD_STRETCH_REPLIES")?);
    rt::gset(n::G_BEHIND_ON_MONEY, rt::import_from(crate::compose::fallback::ID, "BEHIND_ON_MONEY")?);
    rt::gset(n::G_BODY_ALSO, rt::import_from(crate::compose::fallback::ID, "BODY_ALSO")?);
    rt::gset(n::G_BODY_LEAD, rt::import_from(crate::compose::fallback::ID, "BODY_LEAD")?);
    rt::gset(n::G_BODY_PART, rt::import_from(crate::compose::fallback::ID, "BODY_PART")?);
    rt::gset(n::G_BODY_PART_QUALIFIER, rt::import_from(crate::compose::fallback::ID, "BODY_PART_QUALIFIER")?);
    rt::gset(n::G_BODY_PART_TAIL, rt::import_from(crate::compose::fallback::ID, "BODY_PART_TAIL")?);
    rt::gset(n::G_BODY_POOLS, rt::import_from(crate::compose::fallback::ID, "BODY_POOLS")?);
    rt::gset(n::G_BODY_SITUATION, rt::import_from(crate::compose::fallback::ID, "BODY_SITUATION")?);
    rt::gset(n::G_BODY_STATES, rt::import_from(crate::compose::fallback::ID, "BODY_STATES")?);
    rt::gset(n::G_BODY_TAIL, rt::import_from(crate::compose::fallback::ID, "BODY_TAIL")?);
    rt::gset(n::G_BOUND_FOR, rt::import_from(crate::compose::fallback::ID, "BOUND_FOR")?);
    rt::gset(n::G_CAME_BACK, rt::import_from(crate::compose::fallback::ID, "CAME_BACK")?);
    rt::gset(n::G_CANNOT_ANYTHING, rt::import_from(crate::compose::fallback::ID, "CANNOT_ANYTHING")?);
    rt::gset(n::G_CANNOT_ANYTHING_ASK, rt::import_from(crate::compose::fallback::ID, "CANNOT_ANYTHING_ASK")?);
    rt::gset(n::G_CANNOT_READ_YOURS, rt::import_from(crate::compose::fallback::ID, "CANNOT_READ_YOURS")?);
    rt::gset(n::G_CANNOT_SEE_ANYTHING, rt::import_from(crate::compose::fallback::ID, "CANNOT_SEE_ANYTHING")?);
    rt::gset(n::G_CANNOT_SEE_ANYTHING_LINES, rt::import_from(crate::compose::fallback::ID, "CANNOT_SEE_ANYTHING_LINES")?);
    rt::gset(n::G_CANNOT_YOUR_OWN, rt::import_from(crate::compose::fallback::ID, "CANNOT_YOUR_OWN")?);
    rt::gset(n::G_CARD_LINES, rt::import_from(crate::compose::fallback::ID, "CARD_LINES")?);
    rt::gset(n::G_CARING, rt::import_from(crate::compose::fallback::ID, "CARING")?);
    rt::gset(n::G_CARING_FOR_A_BODY, rt::import_from(crate::compose::fallback::ID, "CARING_FOR_A_BODY")?);
    rt::gset(n::G_CHECK_PHRASES, rt::import_from(crate::compose::fallback::ID, "CHECK_PHRASES")?);
    rt::gset(n::G_CLOSED_DOOR, rt::import_from(crate::compose::fallback::ID, "CLOSED_DOOR")?);
    rt::gset(n::G_COMFORT_SAID, rt::import_from(crate::compose::fallback::ID, "COMFORT_SAID")?);
    rt::gset(n::G_CONGRATS, rt::import_from(crate::compose::fallback::ID, "CONGRATS")?);
    rt::gset(n::G_CROWD, rt::import_from(crate::compose::fallback::ID, "CROWD")?);
    rt::gset(n::G_CUT_FOR, rt::import_from(crate::compose::fallback::ID, "CUT_FOR")?);
    rt::gset(n::G_DATES_KEEP_SLIPPING, rt::import_from(crate::compose::fallback::ID, "DATES_KEEP_SLIPPING")?);
    rt::gset(n::G_DATE_AHEAD, rt::import_from(crate::compose::fallback::ID, "DATE_AHEAD")?);
    rt::gset(n::G_DECLINED_PLAN, rt::import_from(crate::compose::fallback::ID, "DECLINED_PLAN")?);
    rt::gset(n::G_DECLINED_PLAN_GENTLE, rt::import_from(crate::compose::fallback::ID, "DECLINED_PLAN_GENTLE")?);
    rt::gset(n::G_DISH_DETERMINER, rt::import_from(crate::compose::fallback::ID, "DISH_DETERMINER")?);
    rt::gset(n::G_DISH_PARTICIPLE, rt::import_from(crate::compose::fallback::ID, "DISH_PARTICIPLE")?);
    rt::gset(n::G_DITHER, rt::import_from(crate::compose::fallback::ID, "DITHER")?);
    rt::gset(n::G_DITHER_DECIDE, rt::import_from(crate::compose::fallback::ID, "DITHER_DECIDE")?);
    rt::gset(n::G_DITHER_OPEN, rt::import_from(crate::compose::fallback::ID, "DITHER_OPEN")?);
    rt::gset(n::G_DITHER_OPEN_LINES, rt::import_from(crate::compose::fallback::ID, "DITHER_OPEN_LINES")?);
    rt::gset(n::G_DITHER_TWO_WAY_LINES, rt::import_from(crate::compose::fallback::ID, "DITHER_TWO_WAY_LINES")?);
    rt::gset(n::G_DITHER_YES_NO, rt::import_from(crate::compose::fallback::ID, "DITHER_YES_NO")?);
    rt::gset(n::G_DONE_NOT_THIS, rt::import_from(crate::compose::fallback::ID, "DONE_NOT_THIS")?);
    rt::gset(n::G_DONE_VERB, rt::import_from(crate::compose::fallback::ID, "DONE_VERB")?);
    rt::gset(n::G_DOUBLE_BOOKED, rt::import_from(crate::compose::fallback::ID, "DOUBLE_BOOKED")?);
    rt::gset(n::G_DOUBT, rt::import_from(crate::compose::fallback::ID, "DOUBT")?);
    rt::gset(n::G_DOUBTED, rt::import_from(crate::compose::fallback::ID, "DOUBTED")?);
    rt::gset(n::G_ELDER_AID_REPLIES, rt::import_from(crate::compose::fallback::ID, "ELDER_AID_REPLIES")?);
    rt::gset(n::G_ELDER_CLINIC_REPLIES, rt::import_from(crate::compose::fallback::ID, "ELDER_CLINIC_REPLIES")?);
    rt::gset(n::G_ELDER_DOCTOR_REPLIES, rt::import_from(crate::compose::fallback::ID, "ELDER_DOCTOR_REPLIES")?);
    rt::gset(n::G_ELDER_HELP_REPLIES, rt::import_from(crate::compose::fallback::ID, "ELDER_HELP_REPLIES")?);
    rt::gset(n::G_EMBARRASSED, rt::import_from(crate::compose::fallback::ID, "EMBARRASSED")?);
    rt::gset(n::G_EMERGENCY_CALL, rt::import_from(crate::compose::fallback::ID, "EMERGENCY_CALL")?);
    rt::gset(n::G_EMPTY, rt::import_from(crate::compose::fallback::ID, "EMPTY")?);
    rt::gset(n::G_EXPERT_WORDS, rt::import_from(crate::compose::fallback::ID, "EXPERT_WORDS")?);
    rt::gset(n::G_FLAT, rt::import_from(crate::compose::fallback::ID, "FLAT")?);
    rt::gset(n::G_FLAT_LINE, rt::import_from(crate::compose::fallback::ID, "FLAT_LINE")?);
    rt::gset(n::G_FOOD_TOPICS, rt::import_from(crate::compose::fallback::ID, "FOOD_TOPICS")?);
    rt::gset(n::G_FORGETS_AGAIN, rt::import_from(crate::compose::fallback::ID, "FORGETS_AGAIN")?);
    rt::gset(n::G_FORGETS_A_CLASH, rt::import_from(crate::compose::fallback::ID, "FORGETS_A_CLASH")?);
    rt::gset(n::G_FORGET_A_DATE, rt::import_from(crate::compose::fallback::ID, "FORGET_A_DATE")?);
    rt::gset(n::G_FORGET_A_SECRET, rt::import_from(crate::compose::fallback::ID, "FORGET_A_SECRET")?);
    rt::gset(n::G_FOUND_IT, rt::import_from(crate::compose::fallback::ID, "FOUND_IT")?);
    rt::gset(n::G_FRAME_WORDS, rt::import_from(crate::compose::fallback::ID, "FRAME_WORDS")?);
    rt::gset(n::G_FRIGHTENED, rt::import_from(crate::compose::fallback::ID, "FRIGHTENED")?);
    rt::gset(n::G_GOING_BOTH_WAYS, rt::import_from(crate::compose::fallback::ID, "GOING_BOTH_WAYS")?);
    rt::gset(n::G_GREETING, rt::import_from(crate::compose::fallback::ID, "GREETING")?);
    rt::gset(n::G_GRIEF_AFTER, rt::import_from(crate::compose::fallback::ID, "GRIEF_AFTER")?);
    rt::gset(n::G_GRIEVANCE, rt::import_from(crate::compose::fallback::ID, "GRIEVANCE")?);
    rt::gset(n::G_HABIT_ACT, rt::import_from(crate::compose::fallback::ID, "HABIT_ACT")?);
    rt::gset(n::G_HABIT_PROBLEM_ACT, rt::import_from(crate::compose::fallback::ID, "HABIT_PROBLEM_ACT")?);
    rt::gset(n::G_HABIT_REPLY, rt::import_from(crate::compose::fallback::ID, "HABIT_REPLY")?);
    rt::gset(n::G_HAND, rt::import_from(crate::compose::fallback::ID, "HAND")?);
    rt::gset(n::G_HANDS_BACK, rt::import_from(crate::compose::fallback::ID, "HANDS_BACK")?);
    rt::gset(n::G_HANDS_IT_BACK, rt::import_from(crate::compose::fallback::ID, "HANDS_IT_BACK")?);
    rt::gset(n::G_HAND_BACK, rt::import_from(crate::compose::fallback::ID, "HAND_BACK")?);
    rt::gset(n::G_HARM_ANYWHERE, rt::import_from(crate::compose::fallback::ID, "HARM_ANYWHERE")?);
    rt::gset(n::G_HARM_NAMED, rt::import_from(crate::compose::fallback::ID, "HARM_NAMED")?);
    rt::gset(n::G_HARM_ON_ME, rt::import_from(crate::compose::fallback::ID, "HARM_ON_ME")?);
    rt::gset(n::G_A_HURT_MYSELF, rt::import_from(crate::compose::fallback::ID, "A_HURT_MYSELF")?);
    rt::gset(n::G_HEALTH_MODIFIER, rt::import_from(crate::compose::fallback::ID, "HEALTH_MODIFIER")?);
    rt::gset(n::G_HEALTH_WORDS, rt::import_from(crate::compose::fallback::ID, "HEALTH_WORDS")?);
    rt::gset(n::G_HELP_ALREADY, rt::import_from(crate::compose::fallback::ID, "HELP_ALREADY")?);
    rt::gset(n::G_HELP_SERVICE, rt::import_from(crate::compose::fallback::ID, "HELP_SERVICE")?);
    rt::gset(n::G_HOUSE_VERB, rt::import_from(crate::compose::fallback::ID, "HOUSE_VERB")?);
    rt::gset(n::G_HOW_ARE_YOU, rt::import_from(crate::compose::fallback::ID, "HOW_ARE_YOU")?);
    rt::gset(n::G_HURT_EVENT, rt::import_from(crate::compose::fallback::ID, "HURT_EVENT")?);
    rt::gset(n::G_IDIOM_GLAD, rt::import_from(crate::compose::fallback::ID, "IDIOM_GLAD")?);
    rt::gset(n::G_IDIOM_SHY, rt::import_from(crate::compose::fallback::ID, "IDIOM_SHY")?);
    rt::gset(n::G_IMPERATIVE, rt::import_from(crate::compose::fallback::ID, "IMPERATIVE")?);
    rt::gset(n::G_INVITED, rt::import_from(crate::compose::fallback::ID, "INVITED")?);
    rt::gset(n::G_INVITED_TO_TALK, rt::import_from(crate::compose::fallback::ID, "INVITED_TO_TALK")?);
    rt::gset(n::G_A_GOODNESS_ASKED_OF_ME, rt::import_from(crate::compose::fallback::ID, "A_GOODNESS_ASKED_OF_ME")?);
    rt::gset(n::G_A_SKILL_ASKED_OF_ME, rt::import_from(crate::compose::fallback::ID, "A_SKILL_ASKED_OF_ME")?);
    rt::gset(n::G_ASKED_A_RATING, rt::import_from(crate::compose::fallback::ID, "ASKED_A_RATING")?);
    rt::gset(n::G_ASKED_IF_GOOD, rt::import_from(crate::compose::fallback::ID, "ASKED_IF_GOOD")?);
    rt::gset(n::G_I_RATE_A_SKILL, rt::import_from(crate::compose::fallback::ID, "I_RATE_A_SKILL")?);
    rt::gset(n::G_JUNK_CUES, rt::import_from(crate::compose::fallback::ID, "JUNK_CUES")?);
    rt::gset(n::G_KEEPS_FORGETTING, rt::import_from(crate::compose::fallback::ID, "KEEPS_FORGETTING")?);
    rt::gset(n::G_KNOCKED, rt::import_from(crate::compose::fallback::ID, "KNOCKED")?);
    rt::gset(n::G_LANDED_BAD, rt::import_from(crate::compose::fallback::ID, "LANDED_BAD")?);
    rt::gset(n::G_LATE_ASKS, rt::import_from(crate::compose::fallback::ID, "LATE_ASKS")?);
    rt::gset(n::G_LATE_BEHIND_LINES, rt::import_from(crate::compose::fallback::ID, "LATE_BEHIND_LINES")?);
    rt::gset(n::G_LATE_NOT_A_TIME, rt::import_from(crate::compose::fallback::ID, "LATE_NOT_A_TIME")?);
    rt::gset(n::G_LATE_NOT_IT, rt::import_from(crate::compose::fallback::ID, "LATE_NOT_IT")?);
    rt::gset(n::G_LATE_NOW, rt::import_from(crate::compose::fallback::ID, "LATE_NOW")?);
    rt::gset(n::G_LATE_NOW_LINES, rt::import_from(crate::compose::fallback::ID, "LATE_NOW_LINES")?);
    rt::gset(n::G_LAUGHED_AT, rt::import_from(crate::compose::fallback::ID, "LAUGHED_AT")?);
    rt::gset(n::G_LEAVING_A_PERSON, rt::import_from(crate::compose::fallback::ID, "LEAVING_A_PERSON")?);
    rt::gset(n::G_LEFT_BEHIND, rt::import_from(crate::compose::fallback::ID, "LEFT_BEHIND")?);
    rt::gset(n::G_LEFT_POOL, rt::import_from(crate::compose::fallback::ID, "LEFT_POOL")?);
    rt::gset(n::G_LEFT_POOL_GONE, rt::import_from(crate::compose::fallback::ID, "LEFT_POOL_GONE")?);
    rt::gset(n::G_LOCKED_OUT_LINES, rt::import_from(crate::compose::fallback::ID, "LOCKED_OUT_LINES")?);
    rt::gset(n::G_LOCKED_OUT_OF_THE_CAR, rt::import_from(crate::compose::fallback::ID, "LOCKED_OUT_OF_THE_CAR")?);
    rt::gset(n::G_LOST_A_THING, rt::import_from(crate::compose::fallback::ID, "LOST_A_THING")?);
    rt::gset(n::G_LOST_A_THING_AGAIN, rt::import_from(crate::compose::fallback::ID, "LOST_A_THING_AGAIN")?);
    rt::gset(n::G_LOST_QUESTION, rt::import_from(crate::compose::fallback::ID, "LOST_QUESTION")?);
    rt::gset(n::G_LOW_DAY_REPLIES, rt::import_from(crate::compose::fallback::ID, "LOW_DAY_REPLIES")?);
    rt::gset(n::G_LUMP, rt::import_from(crate::compose::fallback::ID, "LUMP")?);
    rt::gset(n::G_MILESTONE, rt::import_from(crate::compose::fallback::ID, "MILESTONE")?);
    rt::gset(n::G_MISHAP_BACK, rt::import_from(crate::compose::fallback::ID, "MISHAP_BACK")?);
    rt::gset(n::G_NAMED_NEGATIVE, rt::import_from(crate::compose::fallback::ID, "NAMED_NEGATIVE")?);
    rt::gset(n::G_NEARLY, rt::import_from(crate::compose::fallback::ID, "NEARLY")?);
    rt::gset(n::G_NEGATIVE, rt::import_from(crate::compose::fallback::ID, "NEGATIVE")?);
    rt::gset(n::G_NEGATIVE_CUES, rt::import_from(crate::compose::fallback::ID, "NEGATIVE_CUES")?);
    rt::gset(n::G_NEGATIVE_LINE, rt::import_from(crate::compose::fallback::ID, "NEGATIVE_LINE")?);
    rt::gset(n::G_NEGATORS, rt::import_from(crate::compose::fallback::ID, "NEGATORS")?);
    rt::gset(n::G_NEUTRAL, rt::import_from(crate::compose::fallback::ID, "NEUTRAL")?);
    rt::gset(n::G_NEVER_MIND, rt::import_from(crate::compose::fallback::ID, "NEVER_MIND")?);
    rt::gset(n::G_NEWS_TO_COME, rt::import_from(crate::compose::fallback::ID, "NEWS_TO_COME")?);
    rt::gset(n::G_NOT_FIT_ENOUGH, rt::import_from(crate::compose::fallback::ID, "NOT_FIT_ENOUGH")?);
    rt::gset(n::G_NOT_LEAVING_ANYONE, rt::import_from(crate::compose::fallback::ID, "NOT_LEAVING_ANYONE")?);
    rt::gset(n::G_A_CORRECTION_TAKEN, rt::import_from(crate::compose::fallback::ID, "A_CORRECTION_TAKEN")?);
    rt::gset(n::G_NOT_SELF, rt::import_from(crate::compose::fallback::ID, "NOT_SELF")?);
    rt::gset(n::G_NOT_TOO_OLD, rt::import_from(crate::compose::fallback::ID, "NOT_TOO_OLD")?);
    rt::gset(n::G_NO_DIRECTION_REPLY, rt::import_from(crate::compose::fallback::ID, "NO_DIRECTION_REPLY")?);
    rt::gset(n::G_ONE_SKILL_RATED, rt::import_from(crate::compose::fallback::ID, "ONE_SKILL_RATED")?);
    rt::gset(n::G_OWN_THING, rt::import_from(crate::compose::fallback::ID, "OWN_THING")?);
    rt::gset(n::G_PAST_STATE_CUES, rt::import_from(crate::compose::fallback::ID, "PAST_STATE_CUES")?);
    rt::gset(n::G_PENDING_DOUBT, rt::import_from(crate::compose::fallback::ID, "PENDING_DOUBT")?);
    rt::gset(n::G_PENDING_LANDED, rt::import_from(crate::compose::fallback::ID, "PENDING_LANDED")?);
    rt::gset(n::G_PENDING_WAITING, rt::import_from(crate::compose::fallback::ID, "PENDING_WAITING")?);
    rt::gset(n::G_PENDING_WHEN, rt::import_from(crate::compose::fallback::ID, "PENDING_WHEN")?);
    rt::gset(n::G_PERSON_WORDS, rt::import_from(crate::compose::fallback::ID, "PERSON_WORDS")?);
    rt::gset(n::G_PET_CONDITION_TROUBLE, rt::import_from(crate::compose::fallback::ID, "PET_CONDITION_TROUBLE")?);
    rt::gset(n::G_PET_TROUBLE, rt::import_from(crate::compose::fallback::ID, "PET_TROUBLE")?);
    rt::gset(n::G_PLAN, rt::import_from(crate::compose::fallback::ID, "PLAN")?);
    rt::gset(n::G_PLAN_DONE, rt::import_from(crate::compose::fallback::ID, "PLAN_DONE")?);
    rt::gset(n::G_PLAN_DONE_ACK, rt::import_from(crate::compose::fallback::ID, "PLAN_DONE_ACK")?);
    rt::gset(n::G_reads_as_a_change_of_medicine, rt::import_from(crate::compose::fallback::ID, "reads_as_a_change_of_medicine")?);
    rt::gset(n::G_PLAN_MEDICINE_REPLY, rt::import_from(crate::compose::fallback::ID, "PLAN_MEDICINE_REPLY")?);
    rt::gset(n::G_PLAN_MEDICINE_SLOW, rt::import_from(crate::compose::fallback::ID, "PLAN_MEDICINE_SLOW")?);
    rt::gset(n::G_PLAN_MEDICINE_SLOW_REPLY, rt::import_from(crate::compose::fallback::ID, "PLAN_MEDICINE_SLOW_REPLY")?);
    rt::gset(n::G_PLAN_IDIOM, rt::import_from(crate::compose::fallback::ID, "PLAN_IDIOM")?);
    rt::gset(n::G_PLAN_KNOCKED, rt::import_from(crate::compose::fallback::ID, "PLAN_KNOCKED")?);
    rt::gset(n::G_PLAN_NOT_YET, rt::import_from(crate::compose::fallback::ID, "PLAN_NOT_YET")?);
    rt::gset(n::G_POLICE_CALL, rt::import_from(crate::compose::fallback::ID, "POLICE_CALL")?);
    rt::gset(n::G_POSITIVE, rt::import_from(crate::compose::fallback::ID, "POSITIVE")?);
    rt::gset(n::G_POSITIVE_CUES, rt::import_from(crate::compose::fallback::ID, "POSITIVE_CUES")?);
    rt::gset(n::G_PREGNANCY_BLEEDING, rt::import_from(crate::compose::fallback::ID, "PREGNANCY_BLEEDING")?);
    rt::gset(n::G_PRESENT, rt::import_from(crate::compose::fallback::ID, "PRESENT")?);
    rt::gset(n::G_PUNT, rt::import_from(crate::compose::fallback::ID, "PUNT")?);
    rt::gset(n::G_QUOTE_ASKS, rt::import_from(crate::compose::fallback::ID, "QUOTE_ASKS")?);
    rt::gset(n::G_QUOTE_LINES, rt::import_from(crate::compose::fallback::ID, "QUOTE_LINES")?);
    rt::gset(n::G_RATES_A_SKILL, rt::import_from(crate::compose::fallback::ID, "RATES_A_SKILL")?);
    rt::gset(n::G_REACTIONS_CARE, rt::import_from(crate::compose::fallback::ID, "REACTIONS_CARE")?);
    rt::gset(n::G_REACTIONS_SAID, rt::import_from(crate::compose::fallback::ID, "REACTIONS_SAID")?);
    rt::gset(n::G_REACTION_REPEAT, rt::import_from(crate::compose::fallback::ID, "REACTION_REPEAT")?);
    rt::gset(n::G_RELATIONSHIP_DECISION, rt::import_from(crate::compose::fallback::ID, "RELATIONSHIP_DECISION")?);
    rt::gset(n::G_RELIEF, rt::import_from(crate::compose::fallback::ID, "RELIEF")?);
    rt::gset(n::G_ROUTINE, rt::import_from(crate::compose::fallback::ID, "ROUTINE")?);
    rt::gset(n::G_ROUTINE_NOT, rt::import_from(crate::compose::fallback::ID, "ROUTINE_NOT")?);
    rt::gset(n::G_ROUTINE_PHRASES, rt::import_from(crate::compose::fallback::ID, "ROUTINE_PHRASES")?);
    rt::gset(n::G_ROUTINE_WORDS, rt::import_from(crate::compose::fallback::ID, "ROUTINE_WORDS")?);
    rt::gset(n::G_RUMINATION_REPLIES, rt::import_from(crate::compose::fallback::ID, "RUMINATION_REPLIES")?);
    rt::gset(n::G_RUN_OUT_LINES, rt::import_from(crate::compose::fallback::ID, "RUN_OUT_LINES")?);
    rt::gset(n::G_SECRETS_KEEP_SLIPPING, rt::import_from(crate::compose::fallback::ID, "SECRETS_KEEP_SLIPPING")?);
    rt::gset(n::G_SELF_BLAME, rt::import_from(crate::compose::fallback::ID, "SELF_BLAME")?);
    rt::gset(n::G_SELF_BLAME_ASKS, rt::import_from(crate::compose::fallback::ID, "SELF_BLAME_ASKS")?);
    rt::gset(n::G_SELF_SUBJECT, rt::import_from(crate::compose::fallback::ID, "SELF_SUBJECT")?);
    rt::gset(n::G_SOMEBODY_HURT, rt::import_from(crate::compose::fallback::ID, "SOMEBODY_HURT")?);
    rt::gset(n::G_SOMEONE_GONE, rt::import_from(crate::compose::fallback::ID, "SOMEONE_GONE")?);
    rt::gset(n::G_SOMEONE_LEAVING, rt::import_from(crate::compose::fallback::ID, "SOMEONE_LEAVING")?);
    rt::gset(n::G_SOMEONE_SERIOUSLY_ILL, rt::import_from(crate::compose::fallback::ID, "SOMEONE_SERIOUSLY_ILL")?);
    rt::gset(n::G_SORRY_FOR_ASKING, rt::import_from(crate::compose::fallback::ID, "SORRY_FOR_ASKING")?);
    rt::gset(n::G_SORRY_ON_ITS_OWN, rt::import_from(crate::compose::fallback::ID, "SORRY_ON_ITS_OWN")?);
    rt::gset(n::G_SO_NOTHING_LIVE, rt::import_from(crate::compose::fallback::ID, "SO_NOTHING_LIVE")?);
    rt::gset(n::G_STATE_CUES, rt::import_from(crate::compose::fallback::ID, "STATE_CUES")?);
    rt::gset(n::G_STRETCH_OF_TIME, rt::import_from(crate::compose::fallback::ID, "STRETCH_OF_TIME")?);
    rt::gset(n::G_STUCK_AFTER_TROUBLE, rt::import_from(crate::compose::fallback::ID, "STUCK_AFTER_TROUBLE")?);
    rt::gset(n::G_SUDDEN_LOSS, rt::import_from(crate::compose::fallback::ID, "SUDDEN_LOSS")?);
    rt::gset(n::G_SYMPTOM, rt::import_from(crate::compose::fallback::ID, "SYMPTOM")?);
    rt::gset(n::G_SYMPTOM_COLD, rt::import_from(crate::compose::fallback::ID, "SYMPTOM_COLD")?);
    rt::gset(n::G_SYMPTOM_LINGERS, rt::import_from(crate::compose::fallback::ID, "SYMPTOM_LINGERS")?);
    rt::gset(n::G_TELL_HARD, rt::import_from(crate::compose::fallback::ID, "TELL_HARD")?);
    rt::gset(n::G_TELL_HARD_LINES, rt::import_from(crate::compose::fallback::ID, "TELL_HARD_LINES")?);
    rt::gset(n::G_TELL_NOT_WORDS, rt::import_from(crate::compose::fallback::ID, "TELL_NOT_WORDS")?);
    rt::gset(n::G_THANKS, rt::import_from(crate::compose::fallback::ID, "THANKS")?);
    rt::gset(n::G_THANKS_GOOD_AGAIN, rt::import_from(crate::compose::fallback::ID, "THANKS_GOOD_AGAIN")?);
    rt::gset(n::G_THANKS_NO_BETTER, rt::import_from(crate::compose::fallback::ID, "THANKS_NO_BETTER")?);
    rt::gset(n::G_THANKS_THEN_SAID, rt::import_from(crate::compose::fallback::ID, "THANKS_THEN_SAID")?);
    rt::gset(n::G_THANKS_WENT_BADLY, rt::import_from(crate::compose::fallback::ID, "THANKS_WENT_BADLY")?);
    rt::gset(n::G_THE_FIRST_HOUR_AND_A_CHILD, rt::import_from(crate::compose::fallback::ID, "THE_FIRST_HOUR_AND_A_CHILD")?);
    rt::gset(n::G_THE_LEAVE_HAS_HAPPENED, rt::import_from(crate::compose::fallback::ID, "THE_LEAVE_HAS_HAPPENED")?);
    rt::gset(n::G_TIGHT_MONEY, rt::import_from(crate::compose::fallback::ID, "TIGHT_MONEY")?);
    rt::gset(n::G_TIGHT_MONEY_MORE, rt::import_from(crate::compose::fallback::ID, "TIGHT_MONEY_MORE")?);
    rt::gset(n::G_TIPS_LINES, rt::import_from(crate::compose::fallback::ID, "TIPS_LINES")?);
    rt::gset(n::G_TOO_MUCH, rt::import_from(crate::compose::fallback::ID, "TOO_MUCH")?);
    rt::gset(n::G_TOO_MUCH_PHRASES, rt::import_from(crate::compose::fallback::ID, "TOO_MUCH_PHRASES")?);
    rt::gset(n::G_UNKNOWN, rt::import_from(crate::compose::fallback::ID, "UNKNOWN")?);
    rt::gset(n::G_UNKNOWN_HEALTH, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_HEALTH")?);
    rt::gset(n::G_UNKNOWN_MONEY, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_MONEY")?);
    rt::gset(n::G_UNKNOWN_WORD, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_WORD")?);
    rt::gset(n::G_VET_WHO, rt::import_from(crate::compose::fallback::ID, "VET_WHO")?);
    rt::gset(n::G_WALKED_INTO_POOL, rt::import_from(crate::compose::fallback::ID, "WALKED_INTO_POOL")?);
    rt::gset(n::G_WIN_IN_A_SILENCE, rt::import_from(crate::compose::fallback::ID, "WIN_IN_A_SILENCE")?);
    rt::gset(n::G_WORDING_ASKS, rt::import_from(crate::compose::fallback::ID, "WORDING_ASKS")?);
    rt::gset(n::G_WORDING_ASKS_WHO, rt::import_from(crate::compose::fallback::ID, "WORDING_ASKS_WHO")?);
    rt::gset(n::G_WORDING_LINES, rt::import_from(crate::compose::fallback::ID, "WORDING_LINES")?);
    rt::gset(n::G_WORDING_SAYS, rt::import_from(crate::compose::fallback::ID, "WORDING_SAYS")?);
    rt::gset(n::G_WORDING_SOMEONE, rt::import_from(crate::compose::fallback::ID, "WORDING_SOMEONE")?);
    rt::gset(n::G_WORDING_TELL, rt::import_from(crate::compose::fallback::ID, "WORDING_TELL")?);
    rt::gset(n::G_WORDING_WHERE, rt::import_from(crate::compose::fallback::ID, "WORDING_WHERE")?);
    rt::gset(n::G_WOULD_HAVE_BEEN, rt::import_from(crate::compose::fallback::ID, "WOULD_HAVE_BEEN")?);
    rt::gset(n::G_YOU_SUBJECTS, rt::import_from(crate::compose::fallback::ID, "YOU_SUBJECTS")?);
    rt::gset(n::G__CAUGHT, rt::import_from(crate::compose::fallback::ID, "_CAUGHT")?);
    rt::gset(n::G__DAY_WORDS, rt::import_from(crate::compose::fallback::ID, "_DAY_WORDS")?);
    rt::gset(n::G__ILL, rt::import_from(crate::compose::fallback::ID, "_ILL")?);
    rt::gset(n::G__LUMP, rt::import_from(crate::compose::fallback::ID, "_LUMP")?);
    rt::gset(n::G__NO_DAY_OF_THEIR_OWN, rt::import_from(crate::compose::fallback::ID, "_NO_DAY_OF_THEIR_OWN")?);
    rt::gset(n::G__START_ASK, rt::import_from(crate::compose::fallback::ID, "_START_ASK")?);
    rt::gset(n::G__THING_DONE_LINES, rt::import_from(crate::compose::fallback::ID, "_THING_DONE_LINES")?);
    rt::gset(n::G__WAS, rt::import_from(crate::compose::fallback::ID, "_WAS")?);
    rt::gset(n::G__a_bad_line_above, rt::import_from(crate::compose::fallback::ID, "_a_bad_line_above")?);
    rt::gset(n::G__a_care_thread_to_leave_alone, rt::import_from(crate::compose::fallback::ID, "_a_care_thread_to_leave_alone")?);
    rt::gset(n::G__a_carer_refused, rt::import_from(crate::compose::fallback::ID, "_a_carer_refused")?);
    rt::gset(n::G__a_cost_somebody_asks, rt::import_from(crate::compose::fallback::ID, "_a_cost_somebody_asks")?);
    rt::gset(n::G__a_day_ahead, rt::import_from(crate::compose::fallback::ID, "_a_day_ahead")?);
    rt::gset(n::G__a_dead_end, rt::import_from(crate::compose::fallback::ID, "_a_dead_end")?);
    rt::gset(n::G__a_declined_plan, rt::import_from(crate::compose::fallback::ID, "_a_declined_plan")?);
    rt::gset(n::G__a_doable, rt::import_from(crate::compose::fallback::ID, "_a_doable")?);
    rt::gset(n::G__a_good_time, rt::import_from(crate::compose::fallback::ID, "_a_good_time")?);
    rt::gset(n::G__a_guessed_result, rt::import_from(crate::compose::fallback::ID, "_a_guessed_result")?);
    rt::gset(n::G__a_hard_week, rt::import_from(crate::compose::fallback::ID, "_a_hard_week")?);
    rt::gset(n::G__a_knock_into_a_thing, rt::import_from(crate::compose::fallback::ID, "_a_knock_into_a_thing")?);
    rt::gset(n::G__a_knock_on_oneself, rt::import_from(crate::compose::fallback::ID, "_a_knock_on_oneself")?);
    rt::gset(n::G__a_leaning_side, rt::import_from(crate::compose::fallback::ID, "_a_leaning_side")?);
    rt::gset(n::G__a_loss_recently, rt::import_from(crate::compose::fallback::ID, "_a_loss_recently")?);
    rt::gset(n::G__a_mishap, rt::import_from(crate::compose::fallback::ID, "_a_mishap")?);
    rt::gset(n::G__a_mishap_to_ask_about, rt::import_from(crate::compose::fallback::ID, "_a_mishap_to_ask_about")?);
    rt::gset(n::G__a_mood_word, rt::import_from(crate::compose::fallback::ID, "_a_mood_word")?);
    rt::gset(n::G__a_no_from_the_bot, rt::import_from(crate::compose::fallback::ID, "_a_no_from_the_bot")?);
    rt::gset(n::G__a_place_asked_about, rt::import_from(crate::compose::fallback::ID, "_a_place_asked_about")?);
    rt::gset(n::G__a_plan_on_the_table, rt::import_from(crate::compose::fallback::ID, "_a_plan_on_the_table")?);
    rt::gset(n::G__a_question_about_the_person, rt::import_from(crate::compose::fallback::ID, "_a_question_about_the_person")?);
    rt::gset(n::G__a_refusal_to_answer, rt::import_from(crate::compose::fallback::ID, "_a_refusal_to_answer")?);
    rt::gset(n::G__a_relationship_ending, rt::import_from(crate::compose::fallback::ID, "_a_relationship_ending")?);
    rt::gset(n::G__a_start_ask, rt::import_from(crate::compose::fallback::ID, "_a_start_ask")?);
    rt::gset(n::G__a_subject_above, rt::import_from(crate::compose::fallback::ID, "_a_subject_above")?);
    rt::gset(n::G__a_tally_of_its_own_day, rt::import_from(crate::compose::fallback::ID, "_a_tally_of_its_own_day")?);
    rt::gset(n::G__a_thing_they_started, rt::import_from(crate::compose::fallback::ID, "_a_thing_they_started")?);
    rt::gset(n::G__a_time_in_it, rt::import_from(crate::compose::fallback::ID, "_a_time_in_it")?);
    rt::gset(n::G__a_verdict_line, rt::import_from(crate::compose::fallback::ID, "_a_verdict_line")?);
    rt::gset(n::G__a_verdict_on_their_plan, rt::import_from(crate::compose::fallback::ID, "_a_verdict_on_their_plan")?);
    rt::gset(n::G__about, rt::import_from(crate::compose::fallback::ID, "_about")?);
    rt::gset(n::G__action, rt::import_from(crate::compose::fallback::ID, "_action")?);
    rt::gset(n::G__after_advice, rt::import_from(crate::compose::fallback::ID, "_after_advice")?);
    rt::gset(n::G__after_safety, rt::import_from(crate::compose::fallback::ID, "_after_safety")?);
    rt::gset(n::G__an_invitation, rt::import_from(crate::compose::fallback::ID, "_an_invitation")?);
    rt::gset(n::G__an_open_result, rt::import_from(crate::compose::fallback::ID, "_an_open_result")?);
    rt::gset(n::G__answered_recently, rt::import_from(crate::compose::fallback::ID, "_answered_recently")?);
    rt::gset(n::G__asks_for_help, rt::import_from(crate::compose::fallback::ID, "_asks_for_help")?);
    rt::gset(n::G__asks_how_are_you, rt::import_from(crate::compose::fallback::ID, "_asks_how_are_you")?);
    rt::gset(n::G__came_back, rt::import_from(crate::compose::fallback::ID, "_came_back")?);
    rt::gset(n::G__dreading, rt::import_from(crate::compose::fallback::ID, "_dreading")?);
    rt::gset(n::G__grief_thread, rt::import_from(crate::compose::fallback::ID, "_grief_thread")?);
    rt::gset(n::G__grievance_thread, rt::import_from(crate::compose::fallback::ID, "_grievance_thread")?);
    rt::gset(n::G__hedged_recently, rt::import_from(crate::compose::fallback::ID, "_hedged_recently")?);
    rt::gset(n::G__help_topic, rt::import_from(crate::compose::fallback::ID, "_help_topic")?);
    rt::gset(n::G__in_a_care_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_care_thread")?);
    rt::gset(n::G__in_a_loss_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_loss_thread")?);
    rt::gset(n::G__in_a_pool, rt::import_from(crate::compose::fallback::ID, "_in_a_pool")?);
    rt::gset(n::G__in_an_aim, rt::import_from(crate::compose::fallback::ID, "_in_an_aim")?);
    rt::gset(n::G__in_sudden_loss_thread, rt::import_from(crate::compose::fallback::ID, "_in_sudden_loss_thread")?);
    rt::gset(n::G__is_a_tips_ask, rt::import_from(crate::compose::fallback::ID, "_is_a_tips_ask")?);
    rt::gset(n::G__is_presence_check, rt::import_from(crate::compose::fallback::ID, "_is_presence_check")?);
    rt::gset(n::G__is_rumination, rt::import_from(crate::compose::fallback::ID, "_is_rumination")?);
    rt::gset(n::G__live, rt::import_from(crate::compose::fallback::ID, "_live")?);
    rt::gset(n::G__looking_forward, rt::import_from(crate::compose::fallback::ID, "_looking_forward")?);
    rt::gset(n::G__matchable, rt::import_from(crate::compose::fallback::ID, "_matchable")?);
    rt::gset(n::G__money_decision, rt::import_from(crate::compose::fallback::ID, "_money_decision")?);
    rt::gset(n::G__my_pick, rt::import_from(crate::compose::fallback::ID, "_my_pick")?);
    rt::gset(n::G__named_draft, rt::import_from(crate::compose::fallback::ID, "_named_draft")?);
    rt::gset(n::G__names_their_age, rt::import_from(crate::compose::fallback::ID, "_names_their_age")?);
    rt::gset(n::G__news_above, rt::import_from(crate::compose::fallback::ID, "_news_above")?);
    rt::gset(n::G__no_words, rt::import_from(crate::compose::fallback::ID, "_no_words")?);
    rt::gset(n::G__occasion_pool, rt::import_from(crate::compose::fallback::ID, "_occasion_pool")?);
    rt::gset(n::G__only_the_stuck_phrase, rt::import_from(crate::compose::fallback::ID, "_only_the_stuck_phrase")?);
    rt::gset(n::G__opens_a_question, rt::import_from(crate::compose::fallback::ID, "_opens_a_question")?);
    rt::gset(n::G__own_feeling, rt::import_from(crate::compose::fallback::ID, "_own_feeling")?);
    rt::gset(n::G__plain, rt::import_from(crate::compose::fallback::ID, "_plain")?);
    rt::gset(n::G__plan_reported, rt::import_from(crate::compose::fallback::ID, "_plan_reported")?);
    rt::gset(n::G__reaction_pool, rt::import_from(crate::compose::fallback::ID, "_reaction_pool")?);
    rt::gset(n::G__reads_as_a_question_when_repaired, rt::import_from(crate::compose::fallback::ID, "_reads_as_a_question_when_repaired")?);
    rt::gset(n::G__reads_as_dither, rt::import_from(crate::compose::fallback::ID, "_reads_as_dither")?);
    rt::gset(n::G__reads_as_greeting, rt::import_from(crate::compose::fallback::ID, "_reads_as_greeting")?);
    rt::gset(n::G__reads_as_illness, rt::import_from(crate::compose::fallback::ID, "_reads_as_illness")?);
    rt::gset(n::G__reads_as_question, rt::import_from(crate::compose::fallback::ID, "_reads_as_question")?);
    rt::gset(n::G__run_out, rt::import_from(crate::compose::fallback::ID, "_run_out")?);
    rt::gset(n::G__a_promise_that_keeps_moving, rt::import_from(crate::compose::fallback::ID, "_a_promise_that_keeps_moving")?);
    rt::gset(n::G__says_only_what_they_said, rt::import_from(crate::compose::fallback::ID, "_says_only_what_they_said")?);
    rt::gset(n::G__self_line, rt::import_from(crate::compose::fallback::ID, "_self_line")?);
    rt::gset(n::G__someone_else_dropped_it, rt::import_from(crate::compose::fallback::ID, "_someone_else_dropped_it")?);
    rt::gset(n::G__someone_else_minding, rt::import_from(crate::compose::fallback::ID, "_someone_else_minding")?);
    rt::gset(n::G__am_i_a_nuisance, rt::import_from(crate::compose::fallback::ID, "_am_i_a_nuisance")?);
    rt::gset(n::G__something_funny, rt::import_from(crate::compose::fallback::ID, "_something_funny")?);
    rt::gset(n::G__sorry_for_asking, rt::import_from(crate::compose::fallback::ID, "_sorry_for_asking")?);
    rt::gset(n::G__summons_pool, rt::import_from(crate::compose::fallback::ID, "_summons_pool")?);
    rt::gset(n::G__taste, rt::import_from(crate::compose::fallback::ID, "_taste")?);
    rt::gset(n::G__acknowledges_alone, rt::import_from(crate::compose::fallback::ID, "_acknowledges_alone")?);
    rt::gset(n::G__thanks_news_went_badly, rt::import_from(crate::compose::fallback::ID, "_thanks_news_went_badly")?);
    rt::gset(n::G__thanks_then_said, rt::import_from(crate::compose::fallback::ID, "_thanks_then_said")?);
    rt::gset(n::G__thanks_with_more, rt::import_from(crate::compose::fallback::ID, "_thanks_with_more")?);
    rt::gset(n::G__the_answers_take_it, rt::import_from(crate::compose::fallback::ID, "_the_answers_take_it")?);
    rt::gset(n::G__asks_for_words, rt::import_from(crate::compose::fallback::ID, "_asks_for_words")?);
    rt::gset(n::G__the_ask_for_words_behind_a_doubt, rt::import_from(crate::compose::fallback::ID, "_the_ask_for_words_behind_a_doubt")?);
    rt::gset(n::G__the_bot_says_it_cannot, rt::import_from(crate::compose::fallback::ID, "_the_bot_says_it_cannot")?);
    rt::gset(n::G__the_day_described, rt::import_from(crate::compose::fallback::ID, "_the_day_described")?);
    rt::gset(n::G__the_heavy_pool, rt::import_from(crate::compose::fallback::ID, "_the_heavy_pool")?);
    rt::gset(n::G__the_last_line_was_a_fault, rt::import_from(crate::compose::fallback::ID, "_the_last_line_was_a_fault")?);
    rt::gset(n::G__the_last_line_was_bad_news, rt::import_from(crate::compose::fallback::ID, "_the_last_line_was_bad_news")?);
    rt::gset(n::G__the_last_line_was_heavy, rt::import_from(crate::compose::fallback::ID, "_the_last_line_was_heavy")?);
    rt::gset(n::G__the_line_before, rt::import_from(crate::compose::fallback::ID, "_the_line_before")?);
    rt::gset(n::G__the_line_cancels, rt::import_from(crate::compose::fallback::ID, "_the_line_cancels")?);
    rt::gset(n::G__the_live_thing_named, rt::import_from(crate::compose::fallback::ID, "_the_live_thing_named")?);
    rt::gset(n::G__the_news_landed, rt::import_from(crate::compose::fallback::ID, "_the_news_landed")?);
    rt::gset(n::G__the_person_already_said_it, rt::import_from(crate::compose::fallback::ID, "_the_person_already_said_it")?);
    rt::gset(n::G__the_person_they_are_stuck_on, rt::import_from(crate::compose::fallback::ID, "_the_person_they_are_stuck_on")?);
    rt::gset(n::G__the_stretch_of_time, rt::import_from(crate::compose::fallback::ID, "_the_stretch_of_time")?);
    rt::gset(n::G__the_turn_before_was_a_heavy_one, rt::import_from(crate::compose::fallback::ID, "_the_turn_before_was_a_heavy_one")?);
    rt::gset(n::G__the_view_asked_for, rt::import_from(crate::compose::fallback::ID, "_the_view_asked_for")?);
    rt::gset(n::G__their_contact_number, rt::import_from(crate::compose::fallback::ID, "_their_contact_number")?);
    rt::gset(n::G__their_own_slip, rt::import_from(crate::compose::fallback::ID, "_their_own_slip")?);
    rt::gset(n::G__thing_done_pool, rt::import_from(crate::compose::fallback::ID, "_thing_done_pool")?);
    rt::gset(n::G__thing_done_scan, rt::import_from(crate::compose::fallback::ID, "_thing_done_scan")?);
    rt::gset(n::G__thread_is_about_the_body, rt::import_from(crate::compose::fallback::ID, "_thread_is_about_the_body")?);
    rt::gset(n::G__tips, rt::import_from(crate::compose::fallback::ID, "_tips")?);
    rt::gset(n::G__trouble, rt::import_from(crate::compose::fallback::ID, "_trouble")?);
    rt::gset(n::G__unknown, rt::import_from(crate::compose::fallback::ID, "_unknown")?);
    rt::gset(n::G__verdict_pool, rt::import_from(crate::compose::fallback::ID, "_verdict_pool")?);
    rt::gset(n::G__wants_it_over, rt::import_from(crate::compose::fallback::ID, "_wants_it_over")?);
    rt::gset(n::G__weighs_a_choice, rt::import_from(crate::compose::fallback::ID, "_weighs_a_choice")?);
    rt::gset(n::G__what_no_eyes_already_says, rt::import_from(crate::compose::fallback::ID, "_what_no_eyes_already_says")?);
    rt::gset(n::G__who_for, rt::import_from(crate::compose::fallback::ID, "_who_for")?);
    rt::gset(n::G__words, rt::import_from(crate::compose::fallback::ID, "_words")?);
    rt::gset(n::G_a_comparison_of_standing, rt::import_from(crate::compose::fallback::ID, "a_comparison_of_standing")?);
    rt::gset(n::G_a_continuation_of_the_tight_week, rt::import_from(crate::compose::fallback::ID, "a_continuation_of_the_tight_week")?);
    rt::gset(n::G_a_fresh_death_and_the_words, rt::import_from(crate::compose::fallback::ID, "a_fresh_death_and_the_words")?);
    rt::gset(n::G_a_happening_now, rt::import_from(crate::compose::fallback::ID, "a_happening_now")?);
    rt::gset(n::G_a_loss_in_the_thread, rt::import_from(crate::compose::fallback::ID, "a_loss_in_the_thread")?);
    rt::gset(n::G_ack, rt::import_from(crate::compose::fallback::ID, "ack")?);
    rt::gset(n::G_answer_reaction, rt::import_from(crate::compose::fallback::ID, "answer_reaction")?);
    rt::gset(n::G_asks_for_more, rt::import_from(crate::compose::fallback::ID, "asks_for_more")?);
    rt::gset(n::G_circumstance, rt::import_from(crate::compose::fallback::ID, "circumstance")?);
    rt::gset(n::G_draft, rt::import_from(crate::compose::fallback::ID, "draft")?);
    rt::gset(n::G_facts, rt::import_from(crate::compose::fallback::ID, "facts")?);
    rt::gset(n::G_finding_out, rt::import_from(crate::compose::fallback::ID, "finding_out")?);
    rt::gset(n::G_goodnews, rt::import_from(crate::compose::fallback::ID, "goodnews")?);
    rt::gset(n::G_greeting_only, rt::import_from(crate::compose::fallback::ID, "greeting_only")?);
    rt::gset(n::G_handoff, rt::import_from(crate::compose::fallback::ID, "handoff")?);
    rt::gset(n::G_in_a_safety_thread, rt::import_from(crate::compose::fallback::ID, "in_a_safety_thread")?);
    rt::gset(n::G_is_a_hedge, rt::import_from(crate::compose::fallback::ID, "is_a_hedge")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::compose::fallback::ID, "last_bot")?);
    rt::gset(n::G_last_user, rt::import_from(crate::compose::fallback::ID, "last_user")?);
    rt::gset(n::G_leaving, rt::import_from(crate::compose::fallback::ID, "leaving")?);
    rt::gset(n::G_loss, rt::import_from(crate::compose::fallback::ID, "loss")?);
    rt::gset(n::G_no_eyes, rt::import_from(crate::compose::fallback::ID, "no_eyes")?);
    rt::gset(n::G_onething, rt::import_from(crate::compose::fallback::ID, "onething")?);
    rt::gset(n::G_quantity, rt::import_from(crate::compose::fallback::ID, "quantity")?);
    rt::gset(n::G_reading, rt::import_from(crate::compose::fallback::ID, "reading")?);
    rt::gset(n::G_reads_as_a_carer_body, rt::import_from(crate::compose::fallback::ID, "reads_as_a_carer_body")?);
    rt::gset(n::G_reads_as_a_clear_result, rt::import_from(crate::compose::fallback::ID, "reads_as_a_clear_result")?);
    rt::gset(n::G_reads_as_a_closed_door, rt::import_from(crate::compose::fallback::ID, "reads_as_a_closed_door")?);
    rt::gset(n::G_reads_as_a_leaving_already_gone, rt::import_from(crate::compose::fallback::ID, "reads_as_a_leaving_already_gone")?);
    rt::gset(n::G_reads_as_a_narrowing, rt::import_from(crate::compose::fallback::ID, "reads_as_a_narrowing")?);
    rt::gset(n::G_reads_as_a_pet_condition, rt::import_from(crate::compose::fallback::ID, "reads_as_a_pet_condition")?);
    rt::gset(n::G_reads_as_a_report, rt::import_from(crate::compose::fallback::ID, "reads_as_a_report")?);
    rt::gset(n::G_reads_as_a_return, rt::import_from(crate::compose::fallback::ID, "reads_as_a_return")?);
    rt::gset(n::G__a_chat_behind_it, rt::import_from(crate::compose::fallback::ID, "_a_chat_behind_it")?);
    rt::gset(n::G_reads_as_a_win_nobody_noticed, rt::import_from(crate::compose::fallback::ID, "reads_as_a_win_nobody_noticed")?);
    rt::gset(n::G_reads_as_an_award_lost, rt::import_from(crate::compose::fallback::ID, "reads_as_an_award_lost")?);
    rt::gset(n::G_reads_as_an_occasion, rt::import_from(crate::compose::fallback::ID, "reads_as_an_occasion")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::fallback::ID, "reads_as_bad_news")?);
    rt::gset(n::G_reads_as_good_news, rt::import_from(crate::compose::fallback::ID, "reads_as_good_news")?);
    rt::gset(n::G_reads_as_if_i_saw, rt::import_from(crate::compose::fallback::ID, "reads_as_if_i_saw")?);
    rt::gset(n::G_reads_as_news_to_come, rt::import_from(crate::compose::fallback::ID, "reads_as_news_to_come")?);
    rt::gset(n::G_reads_as_news_with_a_name, rt::import_from(crate::compose::fallback::ID, "reads_as_news_with_a_name")?);
    rt::gset(n::G_reads_as_pregnancy_bleeding, rt::import_from(crate::compose::fallback::ID, "reads_as_pregnancy_bleeding")?);
    rt::gset(n::G_reads_as_recovery, rt::import_from(crate::compose::fallback::ID, "reads_as_recovery")?);
    rt::gset(n::G_reads_as_settled, rt::import_from(crate::compose::fallback::ID, "reads_as_settled")?);
    rt::gset(n::G_reads_as_someone_close_is_ill, rt::import_from(crate::compose::fallback::ID, "reads_as_someone_close_is_ill")?);
    rt::gset(n::G_reads_as_sudden_loss, rt::import_from(crate::compose::fallback::ID, "reads_as_sudden_loss")?);
    rt::gset(n::G_reads_as_the_leaving, rt::import_from(crate::compose::fallback::ID, "reads_as_the_leaving")?);
    rt::gset(n::G_reads_as_the_speakers_own_plan, rt::import_from(crate::compose::fallback::ID, "reads_as_the_speakers_own_plan")?);
    rt::gset(n::G_reads_for_a_carer, rt::import_from(crate::compose::fallback::ID, "reads_for_a_carer")?);
    rt::gset(n::G_reads_for_a_pet, rt::import_from(crate::compose::fallback::ID, "reads_for_a_pet")?);
    rt::gset(n::G_reads_like_a_symptom, rt::import_from(crate::compose::fallback::ID, "reads_like_a_symptom")?);
    rt::gset(n::G_remark, rt::import_from(crate::compose::fallback::ID, "remark")?);
    rt::gset(n::G_says_it_has_lingered, rt::import_from(crate::compose::fallback::ID, "says_it_has_lingered")?);
    rt::gset(n::G_step_when_low, rt::import_from(crate::compose::fallback::ID, "step_when_low")?);
    rt::gset(n::G_stuck_line, rt::import_from(crate::compose::fallback::ID, "stuck_line")?);
    rt::gset(n::G_swap, rt::import_from(crate::compose::fallback::ID, "swap")?);
    rt::gset(n::G_the_advice, rt::import_from(crate::compose::fallback::ID, "the_advice")?);
    rt::gset(n::G_the_answer_to_cut, rt::import_from(crate::compose::fallback::ID, "the_answer_to_cut")?);
    rt::gset(n::G_the_bound_said, rt::import_from(crate::compose::fallback::ID, "the_bound_said")?);
    rt::gset(n::G_the_dislike_ask, rt::import_from(crate::compose::fallback::ID, "the_dislike_ask")?);
    rt::gset(n::G_the_limits_said, rt::import_from(crate::compose::fallback::ID, "the_limits_said")?);
    rt::gset(n::G_the_lost_ask_reply, rt::import_from(crate::compose::fallback::ID, "the_lost_ask_reply")?);
    rt::gset(n::G_trouble, rt::import_from(crate::compose::fallback::ID, "trouble")?);
    rt::gset(n::G_turns_round, rt::import_from(crate::compose::fallback::ID, "turns_round")?);
    rt::gset(n::G_understand, rt::import_from(crate::compose::fallback::ID, "understand")?);
    rt::gset(n::G_unknown_pool, rt::import_from(crate::compose::fallback::ID, "unknown_pool")?);
    rt::gset(n::G_unseen, rt::import_from(crate::compose::fallback::ID, "unseen")?);
    rt::gset(n::G_verdicts_a_thing, rt::import_from(crate::compose::fallback::ID, "verdicts_a_thing")?);
    rt::gset(n::G_who_settles, rt::import_from(crate::compose::fallback::ID, "who_settles")?);
    rt::gset(n::G_why, rt::import_from(crate::compose::fallback::ID, "why")?);
    rt::gset(n::G_WEATHER_COLD, rt::import_from(crate::compose::fallback::ID, "WEATHER_COLD")?);
    rt::gset(n::G_WEATHER_HOT, rt::import_from(crate::compose::fallback::ID, "WEATHER_HOT")?);
    rt::gset(n::G_WEATHER_WET, rt::import_from(crate::compose::fallback::ID, "WEATHER_WET")?);
    rt::gset(n::G_worn, rt::import_from(crate::compose::fallback::ID, "worn")?);
    rt::gset(n::G_worry_on_the_table, rt::import_from(crate::compose::fallback::ID, "worry_on_the_table")?);
    rt::gset(n::G_FEEL_COPULA, rt::b(B::frozenset, &[rt::k(K + 150).clone()], &[])?);
    rt::gset(n::G__body_state, rt::def(&SIG__body_state, vec![], self::_body_state));
    rt::gset(n::G__a_part_in_a_state, rt::def(&SIG__a_part_in_a_state, vec![], self::_a_part_in_a_state));
    rt::gset(n::G__a_part_is_cold, rt::def(&SIG__a_part_is_cold, vec![], self::_a_part_is_cold));
    rt::gset(n::G__state_from, rt::def(&SIG__state_from, vec![], self::_state_from));
    rt::gset(n::G__the_state, rt::def(&SIG__the_state, vec![], self::_the_state));
    rt::gset(n::G_HABIT_STATED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 151 /* \\b(?:i|we)\\s+(?:(?:always|never)\\s+ */), &rt::g_checked(n::G_HABIT_ACT, "HABIT_ACT")?)?, rt::k(K + 152))?, &rt::g_checked(n::G_HABIT_ACT, "HABIT_ACT")?)?, rt::k(K + 153 /* |(?:tend|tends)\\s+to\\s+ */))?, &rt::g_checked(n::G_HABIT_ACT, "HABIT_ACT")?)?, rt::k(K + 154 /* |never\\s+get\\s+round\\s+to\\b */))?, rt::k(K + 155 /* )|\\b(?:im|i'?m)\\s+always\\s+ */))?, &rt::g_checked(n::G_HABIT_ACT, "HABIT_ACT")?)?, rt::k(K + 156))?, &rt::g_checked(n::G_HABIT_ACT, "HABIT_ACT")?)?, &V::Int(2))?);
    rt::gset(n::G_HABIT_NOT, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G_HABIT_MIND_IT, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G__habit_is_a_problem, rt::def(&SIG__habit_is_a_problem, vec![], self::_habit_is_a_problem));
    rt::gset(n::G_reads_as_a_flat_habit, rt::def(&SIG_reads_as_a_flat_habit, vec![V::Undef, V::None], self::reads_as_a_flat_habit));
    rt::gset(n::G__flat_habit_stated, rt::def(&SIG__flat_habit_stated, vec![], self::_flat_habit_stated));
    rt::gset(n::G_NOT_ABOUT_THEM, rt::pattern(rt::k(K + 159 /* \\bthe\\s+([\\w']+)\\s+(?:is|was|are|were|gets|looks)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G__a_claim_about_a_thing, rt::def(&SIG__a_claim_about_a_thing, vec![], self::_a_claim_about_a_thing));
    rt::gset(n::G_ACT_OPENER, rt::pattern(rt::k(K + 160), &V::Int(0))?);
    rt::gset(n::G_ACT_THING, rt::pattern(rt::k(K + 161), &V::Int(0))?);
    rt::gset(n::G_ADDRESSED, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G_BOOKING_THING, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G_A_MESSAGE_OR_A_FORM, rt::pattern(rt::k(K + 164), &V::Int(0))?);
    rt::gset(n::G_KEEP_ME_POSTED, rt::pattern(rt::k(K + 165), &V::Int(0))?);
    rt::gset(n::G_ACT_FOR_ME, rt::pattern(rt::k(K + 166), &V::Int(0))?);
    rt::gset(n::G_REMIND_ME, rt::pattern(rt::k(K + 167 /* ^(?:please\\s+|ok\\s+|okay\\s+|hi\\s+|hello\\s+)?remind me\\b */), &V::Int(0))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ACT_REPORT_TAIL, rt::pattern(rt::k(K + 168), &V::Int(0))?);
    rt::gset(n::G_ACT_CHOICE, rt::pattern(rt::k(K + 169 /* \\bor\\b */), &V::Int(0))?);
    rt::gset(n::G_ACT_OWN_STEP, rt::pattern(rt::k(K + 170 /* ^\\s*(?:it|them|that|this|those|these|one)\\b */), &V::Int(0))?);
    rt::gset(n::G_ACT_SETTING, rt::pattern(rt::k(K + 171), &V::Int(0))?);
    rt::gset(n::G_POLITE_ASK, rt::pattern(rt::k(K + 172), &V::Int(0))?);
    rt::gset(n::G_ACTS_IN_A_DIARY, rt::pattern(rt::k(K + 173), &V::Int(0))?);
    rt::gset(n::G_ACTS_ON_A_PHONE, rt::pattern(rt::k(K + 174), &V::Int(0))?);
    rt::gset(n::G_ACTS_AN_ERRAND, rt::pattern(rt::k(K + 175), &V::Int(0))?);
    rt::gset(n::G_HANDS_IT_OVER_HERE, rt::pattern(rt::k(K + 176), &V::Int(0))?);
    rt::gset(n::G_NOT_A_THING_TO_GET, rt::pattern(rt::k(K + 177), &V::Int(0))?);
    rt::gset(n::G_CAN_DO_ITSELF, rt::pattern(rt::k(K + 178), &V::Int(0))?);
    rt::gset(n::G_ACTS_ON_A_PHONE_LINES, rt::k(K + 179).clone());
    rt::gset(n::G_ACTS_AN_ERRAND_LINES, rt::k(K + 180).clone());
    rt::gset(n::G_ACTS_IN_A_DIARY_LINES, rt::k(K + 181).clone());
    rt::gset(n::G_ACTS_ON_A_CLOCK_LINES, rt::k(K + 182).clone());
    rt::gset(n::G_ACTS_ON_A_DOCUMENT_LINES, rt::k(K + 183).clone());
    rt::gset(n::G_ORDER_OPENER, rt::pattern(rt::k(K + 184), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_MESSAGE, rt::pattern(rt::k(K + 185), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_BUY, rt::pattern(rt::k(K + 186), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_RECORD, rt::pattern(rt::k(K + 187), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_CLOCK, rt::pattern(rt::k(K + 188), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_DOCUMENT, rt::pattern(rt::k(K + 189), &V::Int(0))?);
    rt::gset(n::G_ORDER_A_REPORT, rt::pattern(rt::k(K + 190), &V::Int(0))?);
    rt::gset(n::G_ORDER_NOT_A_JOB, rt::pattern(rt::k(K + 191), &V::Int(0))?);
    rt::gset(n::G__an_order_it_cannot_do, rt::def(&SIG__an_order_it_cannot_do, vec![], self::_an_order_it_cannot_do));
    rt::gset(n::G__act_asked_of_me, rt::def(&SIG__act_asked_of_me, vec![], self::_act_asked_of_me));
    rt::gset(n::G__the_store_has_the_recall, rt::def(&SIG__the_store_has_the_recall, vec![], self::_the_store_has_the_recall));
    rt::gset(n::G__acts_for_me, rt::def(&SIG__acts_for_me, vec![V::Undef, V::None], self::_acts_for_me));
    rt::gset(n::G__reads_as_a_bad_stretch, rt::def(&SIG__reads_as_a_bad_stretch, vec![], self::_reads_as_a_bad_stretch));
    rt::gset(n::G__cue_negated, rt::def(&SIG__cue_negated, vec![], self::_cue_negated));
    rt::gset(n::G__a_state_in_the_past, rt::def(&SIG__a_state_in_the_past, vec![], self::_a_state_in_the_past));
    rt::gset(n::G__the_win_is_someone_elses, rt::def(&SIG__the_win_is_someone_elses, vec![], self::_the_win_is_someone_elses));
    rt::gset(n::G_THINGS_THAT_STOP, rt::b(B::frozenset, &[rt::k(K + 192).clone()], &[])?);
    rt::gset(n::G_THINGS_THAT_STOP_AFTER_UP, rt::b(B::frozenset, &[rt::k(K + 193).clone()], &[])?);
    rt::gset(n::G_THE_WORDS_BETWEEN, rt::b(B::frozenset, &[rt::k(K + 194).clone()], &[])?);
    rt::gset(n::G_PLEASURE_WORD, rt::k(K + 195).clone());
    rt::gset(n::G_NOTHING_AND_A_PLEASURE, rt::pattern(&rt::add(&rt::add(rt::k(K + 196 /* \\bnothing\\b[^.?]{0,28}?\\b */), &rt::g_checked(n::G_PLEASURE_WORD, "PLEASURE_WORD")?)?, rt::k(K + 197 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_COMPARISON, rt::pattern(rt::k(K + 198 /* \\b(?:than|beats?|more\\s+than|as\\s+much\\s+as)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOTHING_NEGATED, rt::pattern(&rt::add(&rt::add(rt::k(K + 199), &rt::g_checked(n::G_PLEASURE_WORD, "PLEASURE_WORD")?)?, rt::k(K + 200))?, &V::Int(0))?);
    rt::gset(n::G_PLEASURE_GONE_OUT, rt::pattern(rt::k(K + 201), &V::Int(0))?);
    rt::gset(n::G_FEELING_NOTHING, rt::pattern(rt::k(K + 202), &V::Int(0))?);
    rt::gset(n::G_PLEASURE_ABOUT_ONE_THING, rt::pattern(rt::k(K + 203), &V::Int(0))?);
    rt::gset(n::G_reads_as_no_pleasure, rt::def(&SIG_reads_as_no_pleasure, vec![], self::reads_as_no_pleasure));
    rt::gset(n::G_ABOUT_THE_BOT_LINES, rt::k(K + 204).clone());
    rt::gset(n::G_ABOUT_THE_BOT, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_question_about_the_bot, rt::def(&SIG_reads_as_a_question_about_the_bot, vec![], self::reads_as_a_question_about_the_bot));
    rt::gset(n::G_PLEASURE_GONE_LINES, rt::k(K + 206).clone());
    rt::gset(n::G__a_thing_stopping_after, rt::def(&SIG__a_thing_stopping_after, vec![], self::_a_thing_stopping_after));
    rt::gset(n::G__A_HURT_DONE, rt::pattern(rt::k(K + 207), &V::Int(2))?);
    rt::gset(n::G__A_BODY_WORD, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G__A_HARM_HAD, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G__A_ILLNESS_WORD, rt::k(K + 210).clone());
    rt::gset(n::G__A_HARM_ILL, rt::pattern(&rt::add(&rt::add(rt::k(K + 211), &rt::g_checked(n::G__A_ILLNESS_WORD, "_A_ILLNESS_WORD")?)?, rt::k(K + 197 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__A_HARM_ILL_NOT, rt::pattern(rt::k(K + 212), &V::Int(2))?);
    rt::gset(n::G__A_HARM_IDIOM, rt::pattern(rt::k(K + 213), &V::Int(2))?);
    rt::gset(n::G__A_HARM_KNOCK, rt::pattern(rt::k(K + 214), &V::Int(2))?);
    rt::gset(n::G__A_OUT_OF_SOCKET, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G__A_IN_AGONY, rt::pattern(rt::k(K + 216 /* \\bin (?:absolute |sheer |real )?agony\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PART_WENT, rt::pattern(rt::k(K + 217), &V::Int(2))?);
    rt::gset(n::G__A_SOMEONE, rt::k(K + 218).clone());
    rt::gset(n::G__A_HURT_BY_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 197 /* \\b */), &rt::g_checked(n::G__A_SOMEONE, "_A_SOMEONE")?)?, rt::k(K + 219))?, &rt::g_checked(n::G__A_SOMEONE, "_A_SOMEONE")?)?, rt::k(K + 220))?, &rt::g_checked(n::G__A_SOMEONE, "_A_SOMEONE")?)?, rt::k(K + 221))?, &rt::g_checked(n::G__A_SOMEONE, "_A_SOMEONE")?)?, rt::k(K + 222))?, &V::Int(2))?);
    rt::gset(n::G__A_HURT_BY_SOMEONE_NOT, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G__A_PART_OUT, rt::pattern(rt::k(K + 224), &V::Int(2))?);
    rt::gset(n::G__A_PROGNOSIS, rt::pattern(rt::k(K + 225), &V::Int(2))?);
    rt::gset(n::G__A_PROGNOSIS_THAT_IS_NOT, rt::pattern(rt::k(K + 226), &V::Int(2))?);
    rt::gset(n::G__a_harm_said, rt::def(&SIG__a_harm_said, vec![], self::_a_harm_said));
    rt::gset(n::G__A_BREAK_THAT_IS_GOOD, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G__BREAK_WORDS, rt::b(B::frozenset, &[rt::k(K + 228).clone()], &[])?);
    rt::gset(n::G__mood, rt::def(&SIG__mood, vec![V::Undef, rt::k(K + 21 /*  */).clone()], self::_mood));
    rt::gset(n::G__no_such_thing_before, rt::def(&SIG__no_such_thing_before, vec![], self::_no_such_thing_before));
    rt::gset(n::G__mixed_seed, rt::def(&SIG__mixed_seed, vec![], self::_mixed_seed));
    rt::gset(n::G_SAYS_A_FEELING, rt::pattern(rt::k(K + 229), &V::Int(2))?);
    rt::gset(n::G_A_FEELING_IN_THE_LINE, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G__only_what_the_line_gives, rt::def(&SIG__only_what_the_line_gives, vec![], self::_only_what_the_line_gives));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![V::Undef, V::Undef, V::Undef, V::None], self::_choose));
    rt::gset(n::G__a_birthday_still_to_come, rt::def(&SIG__a_birthday_still_to_come, vec![], self::_a_birthday_still_to_come));
    rt::gset(n::G__the_birthday_said_back, rt::def(&SIG__the_birthday_said_back, vec![], self::_the_birthday_said_back));
    rt::gset(n::G__ROUTINE_NOT_SHAPE, rt::pattern(rt::k(K + 231 /* \\b\\d+\\s*-?\\s*year\\s*-?\\s*old\\b */), &V::Int(0))?);
    rt::gset(n::G__UNDERTAKING, rt::pattern(rt::k(K + 232), &V::Int(0))?);
    rt::gset(n::G__somebody_elses_day_in_thread, rt::def(&SIG__somebody_elses_day_in_thread, vec![], self::_somebody_elses_day_in_thread));
    rt::gset(n::G_A_LIST_ON_THE_TABLE, rt::pattern(rt::k(K + 233), &V::Int(0))?);
    rt::gset(n::G__the_person_named_a_list, rt::def(&SIG__the_person_named_a_list, vec![], self::_the_person_named_a_list));
    rt::gset(n::G__routine_pool, rt::def(&SIG__routine_pool, vec![V::Undef, V::Undef, V::None], self::_routine_pool));
    rt::gset(n::G__asks_the_bot, rt::def(&SIG__asks_the_bot, vec![], self::_asks_the_bot));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__reads, rt::def(&SIG__reads, vec![V::Undef, V::Undef, V::Undef, V::Bool(false), V::None], self::_reads));
    rt::gset(n::G_ASK_SHAPE, rt::pattern(rt::k(K + 234), &V::Int(0))?);
    rt::gset(n::G_FRAME_PREFIX, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G__restated, rt::def(&SIG__restated, vec![], self::_restated));
    rt::gset(n::G__answers_the_correction, rt::def(&SIG__answers_the_correction, vec![], self::_answers_the_correction));
    rt::gset(n::G_OWN_THING, rt::pattern(rt::k(K + 236), &V::Int(0))?);
    rt::gset(n::G_A_MOOD, rt::pattern(rt::k(K + 237), &V::Int(0))?);
    rt::gset(n::G_NEAR_MISS, rt::pattern(rt::k(K + 238), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_NEAR_MISS_REPLY, rt::k(K + 239).clone());
    rt::gset(n::G__a_near_miss, rt::def(&SIG__a_near_miss, vec![], self::_a_near_miss));
    rt::gset(n::G__a_things_state, rt::def(&SIG__a_things_state, vec![], self::_a_things_state));
    rt::gset(n::G__A_CORRECTION, rt::pattern(&rt::getattr(&rt::g_checked(n::G_facts, "facts")?, "CORRECTION_LEAD")?, &V::Int(2))?);
    rt::gset(n::G_TAKING_SOMETHING_BACK, rt::pattern(rt::k(K + 240), &V::Int(2))?);
    rt::gset(n::G_SAYS_A_THING, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G_THE_THING_ITSELF, rt::pattern(rt::k(K + 242 /* ^(?:the|these|those|this|that)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_AFTER_THE_OPENER, rt::pattern(rt::k(K + 243), &V::Int(2))?);
    rt::gset(n::G_THE_OPENER, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G__a_chat_to_correct, rt::def(&SIG__a_chat_to_correct, vec![], self::_a_chat_to_correct));
    rt::gset(n::G__takes_something_back, rt::def(&SIG__takes_something_back, vec![V::Undef, V::None], self::_takes_something_back));
    rt::gset(n::G__a_lateness_report, rt::def(&SIG__a_lateness_report, vec![V::Undef, rt::k(K + 21 /*  */).clone()], self::_a_lateness_report));
    rt::gset(n::G_HURT_SOMEBODY, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G_HURT_BUT_FINE, rt::pattern(rt::k(K + 246), &V::Int(0))?);
    rt::gset(n::G_HURT_FIGURE, rt::pattern(rt::k(K + 247), &V::Int(0))?);
    rt::gset(n::G_HURT_ON_THE_SPEAKER, rt::pattern(rt::k(K + 248), &V::Int(0))?);
    rt::gset(n::G_HURT_DEATH, rt::pattern(rt::k(K + 249), &V::Int(0))?);
    rt::gset(n::G__somebody_hurt, rt::def(&SIG__somebody_hurt, vec![], self::_somebody_hurt));
    rt::gset(n::G_LOW_DAY, rt::pattern(rt::k(K + 250), &V::Int(0))?);
    rt::gset(n::G_LOW_DAY_MINE, rt::pattern(rt::k(K + 251), &V::Int(0))?);
    rt::gset(n::G_LOW_DAY_NOT_MINE, rt::pattern(rt::k(K + 252), &V::Int(0))?);
    rt::gset(n::G__a_low_day, rt::def(&SIG__a_low_day, vec![], self::_a_low_day));
    rt::gset(n::G_LOVE_ONE, rt::k(K + 253).clone());
    rt::gset(n::G_LOVE_GROUP, rt::k(K + 254).clone());
    rt::gset(n::G_LOVE_PERSON, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 255 /* (?: */), &rt::g_checked(n::G_LOVE_ONE, "LOVE_ONE")?)?, rt::k(K + 256 /* | */))?, &rt::g_checked(n::G_LOVE_GROUP, "LOVE_GROUP")?)?, rt::k(K + 257 /* ) */))?);
    rt::gset(n::G_LOVE_OPENER, rt::k(K + 258).clone());
    rt::gset(n::G_LOVE_TAIL, rt::k(K + 259).clone());
    rt::gset(n::G_LOVES_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G_LOVE_OPENER, "LOVE_OPENER")?, &rt::g_checked(n::G_LOVE_ONE, "LOVE_ONE")?)?, &rt::g_checked(n::G_LOVE_TAIL, "LOVE_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_LOVES_A_GROUP, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G_LOVE_OPENER, "LOVE_OPENER")?, &rt::g_checked(n::G_LOVE_GROUP, "LOVE_GROUP")?)?, &rt::g_checked(n::G_LOVE_TAIL, "LOVE_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_LOVES_PEOPLE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LOVE_OPENER, "LOVE_OPENER")?, &rt::g_checked(n::G_LOVE_PERSON, "LOVE_PERSON")?)?, rt::k(K + 260 /* (?: (?:and|&|n) (?:my |our |the )? */))?, &rt::g_checked(n::G_LOVE_PERSON, "LOVE_PERSON")?)?, rt::k(K + 261 /* )+ */))?, &rt::g_checked(n::G_LOVE_TAIL, "LOVE_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_LOVE_START, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G_LOVE_OPENER, "LOVE_OPENER")?, &rt::g_checked(n::G_LOVE_PERSON, "LOVE_PERSON")?)?, rt::k(K + 262 /* (?:[ ,'-]+[a-z0-9][^?.!]{0,60})?[.!]*$ */))?, &V::Int(0))?);
    rt::gset(n::G__loves_people, rt::def(&SIG__loves_people, vec![], self::_loves_people));
    rt::gset(n::G__loves_someone, rt::def(&SIG__loves_someone, vec![], self::_loves_someone));
    rt::gset(n::G_A_CLOCK, rt::k(K + 263).clone());
    rt::gset(n::G_A_TIME_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 264), &rt::g_checked(n::G_A_CLOCK, "A_CLOCK")?)?, rt::k(K + 265))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_THE_DEPARTURE, rt::pattern(rt::k(K + 266), &V::Int(2))?);
    rt::gset(n::G_CLOCK_SHAPE, rt::pattern(rt::k(K + 267), &V::Int(0))?);
    rt::gset(n::G_A_LENGTH, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G_CLOCK_NOT_THIS, rt::pattern(rt::k(K + 269), &V::Int(0))?);
    rt::gset(n::G_CLOCK_ASKED, rt::pattern(rt::k(K + 270), &V::Int(0))?);
    rt::gset(n::G_CLOCK_ABOUT_THE_JOB, rt::pattern(rt::k(K + 271), &V::Int(0))?);
    rt::gset(n::G_CLOCK_SOMEONE_ELSE, rt::pattern(rt::k(K + 272), &V::Int(0))?);
    rt::gset(n::G_AT_THE_CLOCK, rt::k(K + 273).clone());
    rt::gset(n::G__the_clock_pool, rt::def(&SIG__the_clock_pool, vec![], self::_the_clock_pool));
    rt::gset(n::G__the_time_said, rt::def(&SIG__the_time_said, vec![], self::_the_time_said));
    rt::gset(n::G__the_morning_has_a_clock, rt::def(&SIG__the_morning_has_a_clock, vec![], self::_the_morning_has_a_clock));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::Undef, V::Bool(true)], self::reply_for));
    rt::gset(n::G_OPTION_ON_THE_TABLE, rt::pattern(rt::k(K + 274 /* \\b(?:or|either)\\b */), &V::Int(0))?);
    rt::gset(n::G__options_already_up, rt::def(&SIG__options_already_up, vec![], self::_options_already_up));
    rt::gset(n::G__reads_value, rt::def(&SIG__reads_value, vec![V::Undef, V::Undef, V::Undef, V::None], self::_reads_value));
    rt::gset(n::G_COUNTDOWN_ASK, rt::pattern(rt::k(K + 275), &V::Int(0))?);
    rt::gset(n::G_COUNTDOWN_TO, rt::pattern(rt::k(K + 276 /* (?<![a-z])(?:till|til|until|before|away|to go)(?![a-z]) */), &V::Int(0))?);
    rt::gset(n::G_COUNTDOWN_AFTER_CARE, rt::k(K + 277).clone());
    rt::gset(n::G_COUNTED, rt::pattern(rt::k(K + 278), &V::Int(0))?);
    rt::gset(n::G__a_countdown_in_a_care_thread, rt::def(&SIG__a_countdown_in_a_care_thread, vec![], self::_a_countdown_in_a_care_thread));
    rt::gset(n::G__reply_for, rt::def(&SIG__reply_for, vec![V::Undef, V::Undef, V::None, V::Bool(true)], self::_reply_for));
    rt::gset(n::G_A_REGRET_DOING, rt::pattern(rt::k(K + 279), &V::Int(0))?);
    rt::gset(n::G_NOT_A_REGRET, rt::pattern(rt::k(K + 280), &V::Int(0))?);
    rt::gset(n::G_SNAPPED_A_PHOTO, rt::pattern(rt::k(K + 281), &V::Int(0))?);
    rt::gset(n::G_A_MISTAKE, rt::pattern(rt::k(K + 282), &V::Int(0))?);
    rt::gset(n::G_THE_JOB_NAMED, rt::pattern(rt::k(K + 283), &V::Int(0))?);
    rt::gset(n::G_NOT_A_JOB_BUT_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 284))?], &[])?);
    rt::gset(n::G_WHO_DID_IT, rt::pattern(rt::k(K + 285), &V::Int(0))?);
    rt::gset(n::G_A_WRONG_PLAIN, rt::pattern(rt::k(K + 286), &V::Int(0))?);
    rt::gset(n::G_A_WRONG_SAID, rt::pattern(rt::k(K + 287), &V::Int(0))?);
    rt::gset(n::G_A_WRONG_AIMED, rt::pattern(rt::k(K + 288), &V::Int(0))?);
    rt::gset(n::G_A_WRONG_ABOUT_A_THING, rt::pattern(rt::k(K + 289), &V::Int(0))?);
    rt::gset(n::G_FOUND_IT_OUT, rt::pattern(rt::k(K + 290), &V::Int(0))?);
    rt::gset(n::G_FOUND_OUT, rt::pattern(rt::k(K + 291), &V::Int(0))?);
    rt::gset(n::G__a_betrayal, rt::def(&SIG__a_betrayal, vec![], self::_a_betrayal));
    rt::gset(n::G__a_thing_they_regret, rt::def(&SIG__a_thing_they_regret, vec![], self::_a_thing_they_regret));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_DAY_PAST, rt::pattern(rt::k(K + 292), &V::Int(0))?);
    rt::gset(n::G_A_DAY_SUBJECT, rt::pattern(rt::k(K + 293), &V::Int(0))?);
    rt::gset(n::G_PAST_DOING, rt::pattern(rt::k(K + 294), &V::Int(0))?);
    rt::gset(n::G_A_SYMPTOM_PHRASE, rt::pattern(rt::k(K + 295), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DAY_DONE, rt::pattern(rt::k(K + 296), &V::Int(0))?);
    rt::gset(n::G__a_care_home_line, rt::def(&SIG__a_care_home_line, vec![], self::_a_care_home_line));
    rt::gset(n::G_HAVE_GOT_A_THING, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G__a_day_told_instead_of_the_receipt, rt::def(&SIG__a_day_told_instead_of_the_receipt, vec![], self::_a_day_told_instead_of_the_receipt));
    rt::gset(n::G_A_CROWD, rt::pattern(rt::k(K + 298), &V::Int(0))?);
    rt::gset(n::G_A_MILESTONE, rt::pattern(rt::k(K + 299), &V::Int(0))?);
    rt::gset(n::G_NOT_A_CROWD_AHEAD, rt::pattern(rt::k(K + 300), &V::Int(0))?);
    rt::gset(n::G_CROWD_ORDER, rt::pattern(rt::k(K + 301), &V::Int(0))?);
    rt::gset(n::G_A_CROWD_AHEAD, rt::k(K + 302).clone());
    rt::gset(n::G__the_crowd_is_ahead, rt::def(&SIG__the_crowd_is_ahead, vec![], self::_the_crowd_is_ahead));
    rt::gset(n::G_A_HARD_DAY_MOOD, rt::k(K + 303).clone());
    rt::gset(n::G__the_rest_of_the_day, rt::def(&SIG__the_rest_of_the_day, vec![V::Undef, V::Undef, rt::k(K + 23 /* neutral */).clone()], self::_the_rest_of_the_day));
    rt::gset(n::G__an_emotion, rt::def(&SIG__an_emotion, vec![], self::_an_emotion));
    rt::gset(n::G__just_asked_about_the_day, rt::def(&SIG__just_asked_about_the_day, vec![], self::_just_asked_about_the_day));
    rt::gset(n::G__A_NEGATIVE_AUXILIARY, rt::k(K + 304).clone());
    rt::gset(n::G_NOT_A_DAY_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 305 /* \\b(?: */), &rt::g_checked(n::G__A_NEGATIVE_AUXILIARY, "_A_NEGATIVE_AUXILIARY")?)?, rt::k(K + 306 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_TELLING_OF_WRONG, rt::k(K + 307).clone());
    rt::gset(n::G_A_BETRAYAL_FOUND_OUT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 308), &rt::g_checked(n::G__A_TELLING_OF_WRONG, "_A_TELLING_OF_WRONG")?)?, rt::k(K + 309 /* )\\b|\\b(?:turns|turned) out\\b[^.!?]{0,45}\\b(?: */))?, &rt::g_checked(n::G__A_TELLING_OF_WRONG, "_A_TELLING_OF_WRONG")?)?, rt::k(K + 310))?, &V::Int(0))?);
    rt::gset(n::G__AN_ASKING, rt::k(K + 311).clone());
    rt::gset(n::G__AN_ATTEMPT_COUNT, rt::k(K + 312).clone());
    rt::gset(n::G_AN_ATTEMPT_AT_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 305 /* \\b(?: */), &rt::g_checked(n::G__AN_ASKING, "_AN_ASKING")?)?, rt::k(K + 313 /* )(?: to)?\\s+(?:him|her|them|us)\\b|\\b(?: */))?, &rt::g_checked(n::G__AN_ASKING, "_AN_ASKING")?)?, rt::k(K + 314 /* )\\b(?:\\s+\\w+){0,4}?\\s+(?: */))?, &rt::g_checked(n::G__AN_ATTEMPT_COUNT, "_AN_ATTEMPT_COUNT")?)?, rt::k(K + 306 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_SOMEONE_ELSE_NAMED, rt::pattern(rt::k(K + 315), &V::Int(0))?);
    rt::gset(n::G_A_CHILDHOOD_MEMORY, rt::pattern(rt::k(K + 316), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_DOING, rt::pattern(rt::k(K + 317 /* \\b(?:i|im|i'm|ive|i've|we|we're|weve|we've)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_VISIT, rt::pattern(rt::k(K + 318), &V::Int(0))?);
    rt::gset(n::G__a_day_of_someone_else, rt::def(&SIG__a_day_of_someone_else, vec![], self::_a_day_of_someone_else));
    rt::gset(n::G_A_BARE_MODIFIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 319))?], &[])?);
    rt::gset(n::G__a_thing_happened, rt::def(&SIG__a_thing_happened, vec![], self::_a_thing_happened));
    rt::gset(n::G_A_THING_GOT_AHEAD, rt::pattern(rt::k(K + 320), &V::Int(0))?);
    rt::gset(n::G_GOT_AHEAD_GONE, rt::pattern(rt::k(K + 321), &V::Int(2))?);
    rt::gset(n::G_A_MONTH, rt::pattern(rt::k(K + 322), &V::Int(2))?);
    rt::gset(n::G_GOT_AHEAD_NOT_A_DATE, rt::pattern(rt::k(K + 323), &V::Int(2))?);
    rt::gset(n::G__a_thing_got_ahead, rt::def(&SIG__a_thing_got_ahead, vec![], self::_a_thing_got_ahead));
    rt::gset(n::G_PROBLEM_STATED, rt::pattern(rt::k(K + 324), &V::Int(0))?);
    rt::gset(n::G_SOMETHING_UP, rt::pattern(rt::k(K + 325), &V::Int(0))?);
    rt::gset(n::G__a_problem_stated, rt::def(&SIG__a_problem_stated, vec![V::Undef, V::None], self::_a_problem_stated));
    rt::gset(n::G_WEAR_ASK, rt::pattern(rt::k(K + 326), &V::Int(2))?);
    rt::gset(n::G_WEAR_WHEN_NOTHING_ANSWERS, rt::k(K + 327).clone());
    rt::gset(n::G_NOTHING_TO_WEAR, rt::pattern(rt::k(K + 328), &V::Int(2))?);
    rt::gset(n::G_NOTHING_TO_WEAR_REPLIES, rt::k(K + 329).clone());
    rt::gset(n::G__says_there_is_nothing_to_wear, rt::def(&SIG__says_there_is_nothing_to_wear, vec![V::Undef, V::None, V::None], self::_says_there_is_nothing_to_wear));
    rt::gset(n::G__a_wear_ask_about_a_day, rt::def(&SIG__a_wear_ask_about_a_day, vec![V::Undef, V::None, V::None], self::_a_wear_ask_about_a_day));
    rt::gset(n::G_HOT_FIGURE, rt::pattern(rt::k(K + 330), &V::Int(2))?);
    rt::gset(n::G_WEATHER_SUN, rt::pattern(rt::k(K + 331), &V::Int(2))?);
    rt::gset(n::G_COLD_FIGURE, rt::pattern(rt::k(K + 332), &V::Int(2))?);
    rt::gset(n::G__the_wear_pool_for_the_line, rt::def(&SIG__the_wear_pool_for_the_line, vec![V::Undef, V::None, V::None], self::_the_wear_pool_for_the_line));
    rt::gset(n::G__a_small_day, rt::def(&SIG__a_small_day, vec![V::Undef, V::None], self::_a_small_day));
    rt::gset(n::G_A_BAD_THING_NAMED, rt::pattern(rt::k(K + 333), &V::Int(0))?);
    rt::gset(n::G_A_HAND_OUT, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G_A_DAY_WENT_WRONG, rt::pattern(rt::k(K + 335), &V::Int(0))?);
    rt::gset(n::G__A_SYMPATHY, rt::pattern(rt::k(K + 336 /* \\b(?:sorry|condolences|sad news|real loss)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_BODY_UNWELL, rt::pattern(rt::k(K + 337 /* \\b(?:ill|illness|unwell|poorly|sick|infection)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DETAIL_OPENING, rt::pattern(rt::k(K + 338 /* ^(?:it|that|this|there)\\s+(?:was|were|is|had|happened)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_LOOKING_BACK, rt::pattern(rt::k(K + 339), &V::Int(2))?);
    rt::gset(n::G__a_detail_about_what_was_said, rt::def(&SIG__a_detail_about_what_was_said, vec![], self::_a_detail_about_what_was_said));
    rt::gset(n::G_SOMEONE_DONE_WRONG, rt::pattern(rt::k(K + 340), &V::Int(0))?);
    rt::gset(n::G_BAD_DAY_ANYWAY, rt::pattern(rt::k(K + 341), &V::Int(0))?);
    rt::gset(n::G_FOOD_TOPICS, rt::b(B::frozenset, &[rt::k(K + 342).clone()], &[])?);
    rt::gset(n::G__a_dish_name, rt::def(&SIG__a_dish_name, vec![], self::_a_dish_name));
    rt::gset(n::G__a_report_with_no_pronoun, rt::def(&SIG__a_report_with_no_pronoun, vec![], self::_a_report_with_no_pronoun));
    rt::gset(n::G__repaired_of, rt::def(&SIG__repaired_of, vec![], self::_repaired_of));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    rt::gset(n::G_A_NAME_IS_NOT_A_DAY, rt::pattern(rt::k(K + 343 /* \\b(?:is|are|was|were)\\s+(?:called|named)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_NAMES_TOLD, rt::pattern(rt::k(K + 344), &V::Int(0))?);
    rt::gset(n::G_A_NAME_A_HOUSEHOLD_TAKES, rt::pattern(rt::k(K + 345), &V::Int(0))?);
    rt::gset(n::G_NOT_A_NAME_WORD, rt::b(B::frozenset, &[rt::k(K + 346).clone()], &[])?);
    rt::gset(n::G__a_name_told, rt::def(&SIG__a_name_told, vec![], self::_a_name_told));
    rt::gset(n::G_NAMED_AFTER, rt::pattern(rt::k(K + 347), &V::Int(0))?);
    rt::gset(n::G_A_POSSESSIVE_OF_MINE, rt::b(B::frozenset, &[rt::k(K + 348).clone()], &[])?);
    rt::gset(n::G__named_after_reply, rt::def(&SIG__named_after_reply, vec![], self::_named_after_reply));
    rt::gset(n::G__a_name_told_reply, rt::def(&SIG__a_name_told_reply, vec![], self::_a_name_told_reply));
    rt::gset(n::G_STATE_NOT_A_DOING, rt::pattern(rt::k(K + 349), &V::Int(0))?);
    rt::gset(n::G_BARE_STATE, rt::pattern(rt::k(K + 350 /* \\b(?:was|were|been|is|are|am|im|i'm|its|it's)\\b */), &V::Int(0))?);
    rt::gset(n::G_STATE_THEN, rt::pattern(rt::k(K + 351), &V::Int(0))?);
    rt::gset(n::G_STATE_IN_THE_PAST, rt::pattern(rt::k(K + 352 /* \\b(?:was|were)\\b */), &V::Int(0))?);
    rt::gset(n::G_PLAN_THAT_FELL_THROUGH, rt::pattern(rt::k(K + 353), &V::Int(0))?);
    rt::gset(n::G__a_state_of_theirs, rt::def(&SIG__a_state_of_theirs, vec![], self::_a_state_of_theirs));
    rt::gset(n::G_RESULT_WENT_WRONG, rt::pattern(rt::k(K + 354), &V::Int(0))?);
    rt::gset(n::G_BOT_WAS_SORRY, rt::pattern(rt::k(K + 355), &V::Int(2))?);
    rt::gset(n::G_A_DAY_SAID_BADLY, rt::pattern(rt::k(K + 356), &V::Int(0))?);
    rt::gset(n::G_A_DOING_GONE_BADLY, rt::pattern(rt::k(K + 357), &V::Int(0))?);
    rt::gset(n::G_A_THING_SKIPPED, rt::pattern(rt::k(K + 358), &V::Int(0))?);
    rt::gset(n::G_A_MEAL_SKIPPED, rt::pattern(rt::k(K + 359), &V::Int(0))?);
    rt::gset(n::G__a_day_said_badly, rt::def(&SIG__a_day_said_badly, vec![], self::_a_day_said_badly));
    rt::gset(n::G__the_last_exchange, rt::def(&SIG__the_last_exchange, vec![], self::_the_last_exchange));
    rt::gset(n::G__the_day_was_already_bad, rt::def(&SIG__the_day_was_already_bad, vec![], self::_the_day_was_already_bad));
    rt::gset(n::G__a_detail_of_a_bad_day, rt::def(&SIG__a_detail_of_a_bad_day, vec![V::Undef, V::None], self::_a_detail_of_a_bad_day));
    rt::gset(n::G_A_BEING_DONE_NOW, rt::pattern(rt::k(K + 360), &V::Int(2))?);
    rt::gset(n::G_A_DECISION_NOT_A_DAY, rt::pattern(rt::k(K + 361 /* \\b(?:approved|granted|confirmed)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_WISH, rt::pattern(rt::k(K + 362), &V::Int(2))?);
    rt::gset(n::G_A_SUM_STATED, rt::k(K + 363).clone());
    rt::gset(n::G_PRICE_NOUNS, rt::b(B::frozenset, &[rt::k(K + 364).clone()], &[])?);
    rt::gset(n::G_NO_THING_SAID, rt::b(B::frozenset, &[rt::k(K + 365).clone()], &[])?);
    rt::gset(n::G_MONEY_IN_NOUNS, rt::b(B::frozenset, &[rt::k(K + 366).clone()], &[])?);
    rt::gset(n::G_MONEY_IN_SHAPES, rt::pattern(rt::k(K + 367), &V::Int(2))?);
    rt::gset(n::G__money_came_to_them, rt::def(&SIG__money_came_to_them, vec![], self::_money_came_to_them));
    rt::gset(n::G__a_sum_with_nothing_beside_it, rt::def(&SIG__a_sum_with_nothing_beside_it, vec![V::Undef, V::None], self::_a_sum_with_nothing_beside_it));
    rt::gset(n::G_A_ASKING_WORD, rt::pattern(rt::k(K + 368), &V::Int(2))?);
    rt::gset(n::G_A_REPORTED_NOT_LIVED, rt::pattern(rt::k(K + 369), &V::Int(2))?);
    rt::gset(n::G_A_NEWS_IS_A_CHANGE, rt::pattern(rt::k(K + 370), &V::Int(2))?);
    rt::gset(n::G_A_NEWS_IS_WEATHER, rt::pattern(rt::k(K + 371), &V::Int(2))?);
    rt::gset(n::G__a_report_from_elsewhere, rt::def(&SIG__a_report_from_elsewhere, vec![], self::_a_report_from_elsewhere));
    rt::gset(n::G__a_small_day_shape, rt::def(&SIG__a_small_day_shape, vec![], self::_a_small_day_shape));
    rt::gset(n::G__a_bad_time_told, rt::def(&SIG__a_bad_time_told, vec![V::Undef, V::None], self::_a_bad_time_told));
    rt::gset(n::G__a_day_asked_without_a_cheer, rt::def(&SIG__a_day_asked_without_a_cheer, vec![V::Undef, V::None], self::_a_day_asked_without_a_cheer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
