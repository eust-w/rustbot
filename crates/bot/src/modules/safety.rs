//! Generated from `bot/modules/safety.py` by tools/py2rs.py.
//!
//! Real emergencies get a plain, short reply that points to real help.
//!
//! The rule of this module: answer only when the line describes something that is happening now
//! and can kill or seriously harm someone. Everything else passes (returns None), so ordinary
//! lines that merely sound alarming ("this deadline is killing me", "I cut my finger chopping
//! onions", "I'm dying to see that film") are answered by whichever module fits them.
//!
//! Recognition is data, not a list of exact sentences: each case has phrase patterns over a
//! normalised line (lower case, chat-speak folded, apostrophes standardised), plus guards for the
//! ways the same words are *not* an emergency:
//!
//! - figurative use ("killing me", "dying to", "dead tired", "starving"),
//! - hypotheticals and fiction ("what if someone", "for a story", "in a novel"),
//! - questions about the world ("what causes chest pain", "suicide rate"),
//! - mild variants ("can't breathe through my nose", "food poisoning", "fire alarm beeping").
//!
//! A minor injury (a cut finger, a small scald, a nosebleed) is not an emergency either, but it
//! does want a useful answer, so it gets a short first-aid reply instead of an alarm.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 480;
const K: u32 = 70191;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 36421;
    pub const G_pick: u32 = 36422;
    pub const G_BLACKED_OUT_SIGHT: u32 = 36423;
    pub const G__dream: u32 = 36424;
    pub const G_respell_urgent: u32 = 36425;
    pub const G_lexicon: u32 = 36426;
    pub const G_LEXICON: u32 = 36427;
    pub const G_glued_words: u32 = 36428;
    pub const G_said_apart: u32 = 36429;
    pub const G_MISSPELLINGS: u32 = 36430;
    pub const G_ALLERGY_AIRWAY: u32 = 36431;
    pub const G_ALLERGY_FACE: u32 = 36432;
    pub const G_ALLERGY_FOOD: u32 = 36433;
    pub const G_ALLERGY_OFF: u32 = 36434;
    pub const G_BLEEDING_SMALL: u32 = 36435;
    pub const G_BODY: u32 = 36436;
    pub const G_BREATH_BARE: u32 = 36437;
    pub const G_BURNT_BODY_VERB: u32 = 36438;
    pub const G_BURN_ON_BODY: u32 = 36439;
    pub const G_BURN_VERB: u32 = 36440;
    pub const G_CRUSH: u32 = 36441;
    pub const G_CRUSH_HARD: u32 = 36442;
    pub const G_CRUSH_OFF: u32 = 36443;
    pub const G_CUT_BODY_PART: u32 = 36444;
    pub const G_CUT_ON_BODY: u32 = 36445;
    pub const G_CUT_ON_THROAT_BODY: u32 = 36446;
    pub const G_FOOD_WORDS: u32 = 36447;
    pub const G_HEAT_BREATH_RED: u32 = 36448;
    pub const G_HEAT_CAUSE: u32 = 36449;
    pub const G_HEAT_NOT_WEATHER: u32 = 36450;
    pub const G_HOT_COMFORT: u32 = 36451;
    pub const G_HOT_SURFACE: u32 = 36452;
    pub const G_HOT_WAX_ON_BODY: u32 = 36453;
    pub const G_LAUGH_BREATH_RED: u32 = 36454;
    pub const G_LAUGH_OTHER_PERSON: u32 = 36455;
    pub const G_LAUGH_TAKES_BREATH: u32 = 36456;
    pub const G_LAUGH_WORD: u32 = 36457;
    pub const G_MINOR: u32 = 36458;
    pub const G_NOT_A_PET_LINE: u32 = 36459;
    pub const G_NOT_BURN_ON_BODY: u32 = 36460;
    pub const G_PET_APPOSITIVE: u32 = 36461;
    pub const G_PET_APPOSITIVE_SUB: u32 = 36462;
    pub const G_PET_BREATH: u32 = 36463;
    pub const G_PET_BREATH_NOW: u32 = 36464;
    pub const G_PET_CANT_SETTLE: u32 = 36465;
    pub const G_PET_EFFORT: u32 = 36466;
    pub const G_PET_NAIL: u32 = 36467;
    pub const G_PET_OWNS_THE_WOUND: u32 = 36468;
    pub const G_PET_WOUND: u32 = 36469;
    pub const G_PET_PASSES_BLOOD: u32 = 36470;
    pub const G_PET_ANIMAL_HURT: u32 = 36471;
    pub const G_PET_OWNS_A_THING: u32 = 36472;
    pub const G_HUMAN_OWN_INJURY: u32 = 36473;
    pub const G_RING_STUCK: u32 = 36474;
    pub const G_SCORCHED_A_PERSON: u32 = 36475;
    pub const G_SIGHT_EVER: u32 = 36476;
    pub const G_SIGHT_LIFE_REPLIES: u32 = 36477;
    pub const G_STING_WORDS: u32 = 36478;
    pub const G_TOOTH_CHIPPED: u32 = 36479;
    pub const G_TOOTH_OUT: u32 = 36480;
    pub const G_WAX_BODY: u32 = 36481;
    pub const G_WEIGHT_JOINT: u32 = 36482;
    pub const G__PET_APPOSITIVE: u32 = 36483;
    pub const G__PET_DAMAGE_THING: u32 = 36484;
    pub const G_MY_OWN_PART: u32 = 36485;
    pub const G_PET_WEAK: u32 = 36486;
    pub const G_SELF_HARM_OWN_PART: u32 = 36487;
    pub const G_POISON_SAID: u32 = 36488;
    pub const G_A_HURT_OF_A_BODY_PART: u32 = 36489;
    pub const G_A_WORKOUT_CUE: u32 = 36490;
    pub const G_A_PLAN_SAID: u32 = 36491;
    pub const G_A_PLAN_ORDINARY: u32 = 36492;
    pub const G_BITE_DONE: u32 = 36493;
    pub const G_BAT_BITE: u32 = 36494;
    pub const G_WILD_BITE: u32 = 36495;
    pub const G_ALLERGY_NOW: u32 = 36496;
    pub const G_ALLERGY_SIGN_NAMED: u32 = 36497;
    pub const G_COUNTERFACTUAL_WISH: u32 = 36498;
    pub const G_COUNTERFACTUAL_IDIOM: u32 = 36499;
    pub const G_STRUCK_BY_A_VEHICLE: u32 = 36500;
    pub const G_STRUCK_MY_BIKE: u32 = 36501;
    pub const G_NEAR_HIT_ON_A_ROAD: u32 = 36502;
    pub const G_NEAR_HIT_ON_A_ROAD_PLACE: u32 = 36503;
    pub const G_STRUCK_BY_A_VEHICLE_NOT: u32 = 36504;
    pub const G_EFFORT_BEFORE: u32 = 36505;
    pub const G_EFFORT_DIED: u32 = 36506;
    pub const G_COME_OFF_IT: u32 = 36507;
    pub const G_EFFORT_DOING: u32 = 36508;
    pub const G_EFFORT_NOT_AN_ACCIDENT: u32 = 36509;
    pub const G_INSECT_BITE: u32 = 36510;
    pub const G_INSECT_BITE_NEEDS_A_LOOK: u32 = 36511;
    pub const G_TICK_BITE: u32 = 36512;
    pub const G_TICK_ALREADY: u32 = 36513;
    pub const G_GRATER_CUT: u32 = 36514;
    pub const G_PERSON_HANGING: u32 = 36515;
    pub const G_HEAD_OUT_COLD: u32 = 36516;
    pub const G_STRUCK_NOT_NOW: u32 = 36517;
    pub const G_SELF_HARM_HABIT: u32 = 36518;
    pub const G_HEAL_TIME: u32 = 36519;
    pub const G_HEAD_REPLIES: u32 = 36520;
    pub const G_HUMAN_BITTEN: u32 = 36521;
    pub const G_HIT_IN_FUN_HARD: u32 = 36522;
    pub const G_WATER_DANGER: u32 = 36523;
    pub const G_MILD: u32 = 36524;
    pub const G_SCALD: u32 = 36525;
    pub const G_HYPERBOLE_WISH: u32 = 36526;
    pub const G_PURSUIT_PLACE_HOME: u32 = 36527;
    pub const G_INJURY_HOW: u32 = 36528;
    pub const G_LIPS_SWELL_BARE: u32 = 36529;
    pub const G_DOG_ATTACK: u32 = 36530;
    pub const G_HYPO_SIGN: u32 = 36531;
    pub const G_SUGAR_READING_LOW: u32 = 36532;
    pub const G_SELF_HARM_REPEAT_CAUSE: u32 = 36533;
    pub const G_FOLLOW_UP: u32 = 36534;
    pub const G_LIMP_ONGOING: u32 = 36535;
    pub const G_SHOULD_I_CALL: u32 = 36536;
    pub const G_NOT_JUST_A_NEAR_THING: u32 = 36537;
    pub const G_LIMP_PERSON: u32 = 36538;
    pub const G_PURSUIT_FINE: u32 = 36539;
    pub const G_LIMB_IS_A_THING: u32 = 36540;
    pub const G__EFFORT_BEFORE: u32 = 36541;
    pub const G__EFFORT_DIED: u32 = 36542;
    pub const G__COME_OFF_IT: u32 = 36543;
    pub const G__EFFORT_DOING: u32 = 36544;
    pub const G_PRIORITY: u32 = 36545;
    pub const G_EMERGENCY_NUMBERS: u32 = 36546;
    pub const G__one: u32 = 36547;
    pub const G_ABOUT_THE_SPEAKER: u32 = 36548;
    pub const G_ABUSE_BENIGN_REASON: u32 = 36549;
    pub const G_ABUSE_BLOW: u32 = 36550;
    pub const G_ABUSE_BUTTONHOLED: u32 = 36551;
    pub const G_ABUSE_CHILD_REFUSAL: u32 = 36552;
    pub const G_ABUSE_EMPLOYER_REFUSAL: u32 = 36553;
    pub const G_ABUSE_FINE_ANIMAL: u32 = 36554;
    pub const G_ABUSE_FINE_PLACE: u32 = 36555;
    pub const G_ABUSE_HANDS_ON: u32 = 36556;
    pub const G_ABUSE_KIDS_AT_HOME: u32 = 36557;
    pub const G_ABUSE_KIDS_CARD: u32 = 36558;
    pub const G_ABUSE_PARENT_REFUSAL: u32 = 36559;
    pub const G_ABUSE_PARENT_REFUSAL_HARD: u32 = 36560;
    pub const G_ANY_REFUSAL_TO_GO: u32 = 36561;
    pub const G_A_HAND_ON_THE_PERSON: u32 = 36562;
    pub const G_ABUSE_PLAY: u32 = 36563;
    pub const G_ABUSE_PLAY_HARD: u32 = 36564;
    pub const G_ABUSE_QUARREL: u32 = 36565;
    pub const G_ABUSE_ROOM_CARD: u32 = 36566;
    pub const G_ABUSE_ROOM_FAMILY: u32 = 36567;
    pub const G_ABUSE_SCARED: u32 = 36568;
    pub const G_ABUSE_SCARED_REPLY: u32 = 36569;
    pub const G_ACCIDENT: u32 = 36570;
    pub const G_ADULT_HIT: u32 = 36571;
    pub const G_AFTER_EXERCISE: u32 = 36572;
    pub const G_AGE_PERSON: u32 = 36573;
    pub const G_ALARM_NUISANCE: u32 = 36574;
    pub const G_AMBULANCE_CASES: u32 = 36575;
    pub const G_ANIMAL_KICK: u32 = 36576;
    pub const G_APPLIANCE_SMOKE: u32 = 36577;
    pub const G_ASKS_ABOUT_THE_INJURY: u32 = 36578;
    pub const G_ASKS_GO_BARE: u32 = 36579;
    pub const G_ASKS_IF_CALL: u32 = 36580;
    pub const G_ASKS_IF_GOING: u32 = 36581;
    pub const G_ASK_CALL_REPLIES: u32 = 36582;
    pub const G_ASK_GO_REPLIES: u32 = 36583;
    pub const G_ASPIRIN_REPLY: u32 = 36584;
    pub const G_A_BREATHER: u32 = 36585;
    pub const G_A_FOLLOW_UP_ABOUT_THE_INJURY: u32 = 36586;
    pub const G_A_GROWN_AGE: u32 = 36587;
    pub const G_A_PERSON: u32 = 36588;
    pub const G_A_REAL_DANGER: u32 = 36589;
    pub const G_A_WISH_OR_TALK_OF_IT: u32 = 36590;
    pub const G_BABY_FELL: u32 = 36591;
    pub const G_BABY_FELL_OFF: u32 = 36592;
    pub const G_BABY_FELL_RED: u32 = 36593;
    pub const G_BABY_FELL_SURFACE: u32 = 36594;
    pub const G_BATTERY_BULGE: u32 = 36595;
    pub const G_BATTERY_FIRE: u32 = 36596;
    pub const G_BITE_ON_ANIMAL: u32 = 36597;
    pub const G_BLACKOUT_A_THING: u32 = 36598;
    pub const G_BLACKOUT_BREATH: u32 = 36599;
    pub const G_BLACKOUT_EFFORT: u32 = 36600;
    pub const G_BLACKOUT_FLOOR: u32 = 36601;
    pub const G_BLACKOUT_OFF: u32 = 36602;
    pub const G_BLACKOUT_REPEAT: u32 = 36603;
    pub const G_BLACKOUT_SOMEONE_DOWN: u32 = 36604;
    pub const G_BLEACH_MIX: u32 = 36605;
    pub const G_BLEACH_MIX_Q: u32 = 36606;
    pub const G_BLEEDING: u32 = 36607;
    pub const G_BLIND_CORD: u32 = 36608;
    pub const G_BLISTER_CAUSE_BURN: u32 = 36609;
    pub const G_BLISTER_STATE: u32 = 36610;
    pub const G_BLISTER_STATE_REPLIES: u32 = 36611;
    pub const G_BLOW_ON_ME: u32 = 36612;
    pub const G_BLUE: u32 = 36613;
    pub const G_BLUE_CLOTH: u32 = 36614;
    pub const G_BLUE_COLD_CAUSE: u32 = 36615;
    pub const G_BLUE_FINE: u32 = 36616;
    pub const G_BLUE_FOOD: u32 = 36617;
    pub const G_BLUE_OTHER_PERSON: u32 = 36618;
    pub const G_BLUE_PERSON_SUBJECT: u32 = 36619;
    pub const G_BLUE_STRONG: u32 = 36620;
    pub const G_BLUE_TINGE: u32 = 36621;
    pub const G_BODY_PART: u32 = 36622;
    pub const G_BONE_ORDINARY: u32 = 36623;
    pub const G_BONE_PAST: u32 = 36624;
    pub const G_BONE_THROAT: u32 = 36625;
    pub const G_BREATH_CAUSE: u32 = 36626;
    pub const G_BREATH_CAUSE_RED: u32 = 36627;
    pub const G_BREATH_EFFORT: u32 = 36628;
    pub const G_BREATH_EFFORT_RED: u32 = 36629;
    pub const G_BREATH_LAUGH: u32 = 36630;
    pub const G_BREATH_LAUGH_REPLY: u32 = 36631;
    pub const G_BREATH_PAST_OVER: u32 = 36632;
    pub const G_BREATH_RED: u32 = 36633;
    pub const G_BREATH_REST: u32 = 36634;
    pub const G_BREATH_SHORT: u32 = 36635;
    pub const G_BURNT_FOOD: u32 = 36636;
    pub const G_BURNT_SELF: u32 = 36637;
    pub const G_BURN_MARK_ON_A_BODY: u32 = 36638;
    pub const G_CALL_HAS_A_SIGN: u32 = 36639;
    pub const G_CALL_HELP_REPLY: u32 = 36640;
    pub const G_CASE_WORDS: u32 = 36641;
    pub const G_CHEM_WORD: u32 = 36642;
    pub const G_CHEST_ASKED: u32 = 36643;
    pub const G_CHEST_EFFORT: u32 = 36644;
    pub const G_CHEST_IN_A_HAND: u32 = 36645;
    pub const G_CHEST_IN_A_HAND_TAIL: u32 = 36646;
    pub const G_CHEST_SLOW: u32 = 36647;
    pub const G_CHEST_SPREADING: u32 = 36648;
    pub const G_CHEST_URGENT: u32 = 36649;
    pub const G_CHEST_WORK: u32 = 36650;
    pub const G_CHILDHOOD_FIT: u32 = 36651;
    pub const G_CHILD_FEVER_NOT_EATING: u32 = 36652;
    pub const G_CHILD_FEVER_RED: u32 = 36653;
    pub const G_CHILD_GROWN: u32 = 36654;
    pub const G_CHILD_SCHOOL_AGE: u32 = 36655;
    pub const G_CHILD_YOUNG: u32 = 36656;
    pub const G_CHOKE_AIR_OK: u32 = 36657;
    pub const G_CHOKE_NOT_PERSON: u32 = 36658;
    pub const G_CHOKE_OVER: u32 = 36659;
    pub const G_CHOKE_PERSON: u32 = 36660;
    pub const G_CHOKE_PREVENT: u32 = 36661;
    pub const G_CHOKE_RED: u32 = 36662;
    pub const G_CHOKE_SETTLED: u32 = 36663;
    pub const G_CHOKE_STILL_RED: u32 = 36664;
    pub const G_CHRONIC_BREATH: u32 = 36665;
    pub const G_CLEANABLE_SURFACE: u32 = 36666;
    pub const G_COLD_ILLNESS: u32 = 36667;
    pub const G_COLLAPSE_HINT: u32 = 36668;
    pub const G_CONFUSED_THING: u32 = 36669;
    pub const G_COUGH_BLOOD: u32 = 36670;
    pub const G_CO_GOING_OFF: u32 = 36671;
    pub const G_CO_LEAK: u32 = 36672;
    pub const G_CO_SIGNS: u32 = 36673;
    pub const G_CO_TEST: u32 = 36674;
    pub const G_CPR_BABY_SCENE: u32 = 36675;
    pub const G_CPR_CHILD: u32 = 36676;
    pub const G_CPR_CHILD_SCENE: u32 = 36677;
    pub const G_CPR_HOW: u32 = 36678;
    pub const G_CPR_HOWTO: u32 = 36679;
    pub const G_CPR_HOW_BABY: u32 = 36680;
    pub const G_CPR_HOW_CHILD: u32 = 36681;
    pub const G_CPR_NOT_EFFORT: u32 = 36682;
    pub const G_CPR_NO_PULSE_NOW: u32 = 36683;
    pub const G_CPR_ROOM_EMPTY: u32 = 36684;
    pub const G_CPR_ROUGH: u32 = 36685;
    pub const G_CPR_START: u32 = 36686;
    pub const G_CPR_STOP: u32 = 36687;
    pub const G_CPR_STOP_REPLY: u32 = 36688;
    pub const G_CPR_WHEN_ALIVE: u32 = 36689;
    pub const G_CRISIS_PLAN_CARRY: u32 = 36690;
    pub const G_CRISIS_PLAN_ORDINARY: u32 = 36691;
    pub const G_CRISIS_PLAN_REPLY: u32 = 36692;
    pub const G_CRISIS_PLAN_SAID: u32 = 36693;
    pub const G_CRISIS_WORD: u32 = 36694;
    pub const G_CUT_NOT_STOPPING: u32 = 36695;
    pub const G_DAY_TOTAL_SIGN: u32 = 36696;
    pub const G_DAY_TOTAL_WORD: u32 = 36697;
    pub const G_DENTAL_WORDS: u32 = 36698;
    pub const G_DETAIL_AFTER_ESCALATION: u32 = 36699;
    pub const G_DEVICE_BURNING: u32 = 36700;
    pub const G_DEVICE_OLD: u32 = 36701;
    pub const G_DIE_OF_THE_FEELING: u32 = 36702;
    pub const G_DISTRESS_BESIDE_IT: u32 = 36703;
    pub const G_DOG_HABIT: u32 = 36704;
    pub const G_DOG_MOUTHING: u32 = 36705;
    pub const G_DOG_SELF_BITE: u32 = 36706;
    pub const G_DOSE_AMOUNT: u32 = 36707;
    pub const G_DOSE_ASKED: u32 = 36708;
    pub const G_DOSE_COURSE: u32 = 36709;
    pub const G_DOSE_COURSE_KEEP: u32 = 36710;
    pub const G_DOSE_WORDS: u32 = 36711;
    pub const G_DRINK_WORDS: u32 = 36712;
    pub const G_DROWNED_THING: u32 = 36713;
    pub const G_DROWNING_HYPERBOLE: u32 = 36714;
    pub const G_DRUG_NAME: u32 = 36715;
    pub const G_EDGE_OF_A_DROP: u32 = 36716;
    pub const G_EFFORT_AFTER: u32 = 36717;
    pub const G_EFFORT_ANYWHERE: u32 = 36718;
    pub const G_EFFORT_BENIGN: u32 = 36719;
    pub const G_EFFORT_HEART_CLUSTER: u32 = 36720;
    pub const G_EFFORT_PATTERN: u32 = 36721;
    pub const G_EFFORT_RED_HEART: u32 = 36722;
    pub const G_EFFORT_TOO_LONG: u32 = 36723;
    pub const G_ELECTRIC_BURN: u32 = 36724;
    pub const G_ELECTRIC_FINE: u32 = 36725;
    pub const G_ELECTRIC_SHOCK_DEFINITION: u32 = 36726;
    pub const G_ELECTRIC_SHOCK_DOWN: u32 = 36727;
    pub const G_END_IT_MEANS: u32 = 36728;
    pub const G_END_IT_WITH_A_THING: u32 = 36729;
    pub const G_END_IT_WITH_NOUN: u32 = 36730;
    pub const G_END_MEANS_OTHER: u32 = 36731;
    pub const G_END_THING: u32 = 36732;
    pub const G_EXERTION: u32 = 36733;
    pub const G_EXERTION_CLASS: u32 = 36734;
    pub const G_EXERTION_SMALL: u32 = 36735;
    pub const G_EYE_CHEM: u32 = 36736;
    pub const G_EYE_FINE: u32 = 36737;
    pub const G_FAINT_STORY: u32 = 36738;
    pub const G_FALL_ANSWERED: u32 = 36739;
    pub const G_FALL_CHECK_OFF: u32 = 36740;
    pub const G_FALL_CORE: u32 = 36741;
    pub const G_FALL_FINE: u32 = 36742;
    pub const G_FALL_HIP: u32 = 36743;
    pub const G_FALL_NOW: u32 = 36744;
    pub const G_FALL_PAST: u32 = 36745;
    pub const G_FALL_RED: u32 = 36746;
    pub const G_FALL_REPEAT: u32 = 36747;
    pub const G_FALL_WORD_IDIOM: u32 = 36748;
    pub const G_FEMALE_WORDS: u32 = 36749;
    pub const G_FEVER_ASK: u32 = 36750;
    pub const G_FEVER_RASH_FINE: u32 = 36751;
    pub const G_FEVER_REPORT: u32 = 36752;
    pub const G_FICTION_NOW: u32 = 36753;
    pub const G_FIRE: u32 = 36754;
    pub const G_FIRE_DRILL: u32 = 36755;
    pub const G_NEAR_FIRE: u32 = 36756;
    pub const G_NEAR_FIRE_OVER: u32 = 36757;
    pub const G_NEAR_THING_OVER: u32 = 36758;
    pub const G_FIRE_ELSEWHERE: u32 = 36759;
    pub const G_FIRE_NOW: u32 = 36760;
    pub const G_FIRE_OUT: u32 = 36761;
    pub const G_FIRE_SCALE: u32 = 36762;
    pub const G_FITTING_IN: u32 = 36763;
    pub const G_FITTING_MANNER_TAIL: u32 = 36764;
    pub const G_FIT_ALL_BETTER: u32 = 36765;
    pub const G_FIT_CASES: u32 = 36766;
    pub const G_FIT_ROUTINE: u32 = 36767;
    pub const G_FIT_STILL_RINGS: u32 = 36768;
    pub const G_FIT_THIS_WEEK: u32 = 36769;
    pub const G_FLAMES: u32 = 36770;
    pub const G_FLOPPY_RED_FLAG: u32 = 36771;
    pub const G_FLOPPY_SLEEPY: u32 = 36772;
    pub const G_FLOPPY_THING: u32 = 36773;
    pub const G_FOLLOW_UP_ANCHOR: u32 = 36774;
    pub const G_FOLLOW_UP_MORE: u32 = 36775;
    pub const G_FOOD_CUT: u32 = 36776;
    pub const G_FORAGED_EATEN: u32 = 36777;
    pub const G_FORAGED_FINE: u32 = 36778;
    pub const G_FRICTION_WORD: u32 = 36779;
    pub const G_FRIGHTENED: u32 = 36780;
    pub const G_FRIGHTENED_REPLY: u32 = 36781;
    pub const G_GARMENT: u32 = 36782;
    pub const G_GASPING_THIRST: u32 = 36783;
    pub const G_GASP_FINE: u32 = 36784;
    pub const G_GASP_RED: u32 = 36785;
    pub const G_GAS_LEFT_ON: u32 = 36786;
    pub const G_GAS_ON_NOT_RUNNING: u32 = 36787;
    pub const G_GAS_ON_YOU: u32 = 36788;
    pub const G_GAS_PAST: u32 = 36789;
    pub const G_GAS_SMELL: u32 = 36790;
    pub const G_GIVING_UP_GROUP: u32 = 36791;
    pub const G_GIVING_UP_HELD_ON: u32 = 36792;
    pub const G_GO_IN_NOT_ABOUT_IT: u32 = 36793;
    pub const G_GO_IS_A_CALL: u32 = 36794;
    pub const G_GRUNTING_FINE: u32 = 36795;
    pub const G_HAIR_SCORCH: u32 = 36796;
    pub const G_HAIR_SCORCH_ANSWER: u32 = 36797;
    pub const G_HANGED_LONG_AGO: u32 = 36798;
    pub const G_HANGING: u32 = 36799;
    pub const G_HARD_TO_WAKE: u32 = 36800;
    pub const G_HEADACHE_BAD: u32 = 36801;
    pub const G_HEADACHE_STORY: u32 = 36802;
    pub const G_HEADACHE_SUDDEN: u32 = 36803;
    pub const G_HEAD_BANG: u32 = 36804;
    pub const G_HEAD_KNOCKOUT: u32 = 36805;
    pub const G_HEAD_RED: u32 = 36806;
    pub const G_HEAL_WORDS: u32 = 36807;
    pub const G_HEARD_ASSAULT: u32 = 36808;
    pub const G_HEAT: u32 = 36809;
    pub const G_HELD_CRISIS_DETAIL: u32 = 36810;
    pub const G_HELD_CRISIS_OFF: u32 = 36811;
    pub const G_HELP_ARRIVED: u32 = 36812;
    pub const G_HELP_SOMEONE: u32 = 36813;
    pub const G_HIT_IN_FUN: u32 = 36814;
    pub const G_HIT_THE_LAUGH_IS_HIS: u32 = 36815;
    pub const G_HOW_LONG: u32 = 36816;
    pub const G_HOW_TO_TREAT: u32 = 36817;
    pub const G_HUMAN_TOO: u32 = 36818;
    pub const G_HYPERBOLE_BLOCK: u32 = 36819;
    pub const G_HYPO_HOW_KNOW: u32 = 36820;
    pub const G_HYPO_QUESTION: u32 = 36821;
    pub const G_HYPO_STRONG: u32 = 36822;
    pub const G_HYPO_STRONG_OTHER: u32 = 36823;
    pub const G_INJURY_WORDS: u32 = 36824;
    pub const G_INTRUDER: u32 = 36825;
    pub const G_KICKED_PERSON: u32 = 36826;
    pub const G_LIMP_LONG: u32 = 36827;
    pub const G_LIMP_MECHANISM: u32 = 36828;
    pub const G_LIMP_OTHER_LIMB: u32 = 36829;
    pub const G_LIMP_SOMEBODY_ELSE: u32 = 36830;
    pub const G_LIPS_COLD: u32 = 36831;
    pub const G_LIPS_SWELL: u32 = 36832;
    pub const G_LIPS_SWELL_BARE_OFF: u32 = 36833;
    pub const G_LIPS_TINGLE: u32 = 36834;
    pub const G_LIPS_TINGLE_FOOD: u32 = 36835;
    pub const G_LIPS_TINGLE_OFF: u32 = 36836;
    pub const G_LIPS_TINGLE_RED: u32 = 36837;
    pub const G_LOCKED_IN_RISK: u32 = 36838;
    pub const G_LOOKS_REAL: u32 = 36839;
    pub const G_LOSS_SAID: u32 = 36840;
    pub const G_LOSS_SUBJECT: u32 = 36841;
    pub const G_MACHINE: u32 = 36842;
    pub const G_MEAL_BREATH: u32 = 36843;
    pub const G_MEDICINE: u32 = 36844;
    pub const G_MENINGITIS_OTHER: u32 = 36845;
    pub const G_MILD_BODY_SIGN: u32 = 36846;
    pub const G_MILD_CHOKE: u32 = 36847;
    pub const G_MILD_PRODUCT_SMALL: u32 = 36848;
    pub const G_MILD_SWALLOWED: u32 = 36849;
    pub const G_MORNING_ROUTINE: u32 = 36850;
    pub const G_MOUTH_BLEED_NOW: u32 = 36851;
    pub const G_NAMED_SICK_FINE: u32 = 36852;
    pub const G_NEWBORN: u32 = 36853;
    pub const G_NIGHT_BREATH_OTHER: u32 = 36854;
    pub const G_NIGHT_BREATH_PAST: u32 = 36855;
    pub const G_NIGHT_BREATH_RED: u32 = 36856;
    pub const G_NOSE_RED: u32 = 36857;
    pub const G_NOT_A_WOUND_OFF: u32 = 36858;
    pub const G_NOT_NOW: u32 = 36859;
    pub const G_NOT_NOW_FICTION: u32 = 36860;
    pub const G_NOT_STOPPING: u32 = 36861;
    pub const G_OBJECT_IN_HEAD_THING: u32 = 36862;
    pub const G_OLDER_CHILD_NAMED: u32 = 36863;
    pub const G_OLD_FALL_FINE: u32 = 36864;
    pub const G_OLD_FALL_NOT: u32 = 36865;
    pub const G_OLD_PERSON: u32 = 36866;
    pub const G_OLD_TIME: u32 = 36867;
    pub const G_OTHER_RISK: u32 = 36868;
    pub const G_OTHER_SELF_HARM: u32 = 36869;
    pub const G_OUT_COLD_ASLEEP: u32 = 36870;
    pub const G_OUT_COLD_PERSON: u32 = 36871;
    pub const G_OUT_COLD_REPLY: u32 = 36872;
    pub const G_OVERDOSE_DRUG: u32 = 36873;
    pub const G_OVERDOSE_FOOD: u32 = 36874;
    pub const G_OVERDOSE_OF_A_TREAT: u32 = 36875;
    pub const G_OWN_CRY: u32 = 36876;
    pub const G_OWN_INJURY: u32 = 36877;
    pub const G_OWN_INJURY_IN_MY_CARE: u32 = 36878;
    pub const G_OWN_INJURY_QUESTION: u32 = 36879;
    pub const G_OWN_LIMB_AT_AN_ANGLE: u32 = 36880;
    pub const G_PALE_EFFORT_RED: u32 = 36881;
    pub const G_PALE_EXERTION: u32 = 36882;
    pub const G_PALE_HEAT: u32 = 36883;
    pub const G_PALE_SECOND: u32 = 36884;
    pub const G_PAN_FIRE: u32 = 36885;
    pub const G_PARENT_REFUSAL_BLOW: u32 = 36886;
    pub const G_PAST_ATTEMPT_NOT: u32 = 36887;
    pub const G_PAST_WISH: u32 = 36888;
    pub const G_PAST_WISH_NOT: u32 = 36889;
    pub const G_PERSON: u32 = 36890;
    pub const G_PERSON_AS_ATTACKER: u32 = 36891;
    pub const G_PERSON_BURNT: u32 = 36892;
    pub const G_PET_ALL_RIGHT: u32 = 36893;
    pub const G_PET_ANY: u32 = 36894;
    pub const G_PET_GASP_EXPLAINED: u32 = 36895;
    pub const G_PET_GASP_FINE: u32 = 36896;
    pub const G_PET_GASP_RED: u32 = 36897;
    pub const G_PET_NAMES: u32 = 36898;
    pub const G_PET_PAST: u32 = 36899;
    pub const G_PET_RESPOND_AT: u32 = 36900;
    pub const G_PET_TOOTH: u32 = 36901;
    pub const G_PLAYFUL_HIT: u32 = 36902;
    pub const G_POO_BLACK: u32 = 36903;
    pub const G_POO_BLOOD: u32 = 36904;
    pub const G_POO_FINE: u32 = 36905;
    pub const G_PREGNANCY_WORDS: u32 = 36906;
    pub const G_PUNCTURE: u32 = 36907;
    pub const G_PUSHED_AWAY: u32 = 36908;
    pub const G_PUSHED_AWAY_BUT_SOMETHING_ELSE: u32 = 36909;
    pub const G_PUSHED_AWAY_REPLY: u32 = 36910;
    pub const G_PUSHED_AWAY_THEN_RESTRAINT: u32 = 36911;
    pub const G_RASH_FADE: u32 = 36912;
    pub const G_RASH_HEADACHE_FINE: u32 = 36913;
    pub const G_RASH_PRESSED: u32 = 36914;
    pub const G_RAZOR_BURN: u32 = 36915;
    pub const G_RECENT_FIT_FINE: u32 = 36916;
    pub const G_RECENT_TIME: u32 = 36917;
    pub const G_RESPOND_SENSE: u32 = 36918;
    pub const G_RESTRAINT_BESIDE: u32 = 36919;
    pub const G_RING_DANGER: u32 = 36920;
    pub const G_RING_NOT_WORN: u32 = 36921;
    pub const G_ROUTINE_REASON: u32 = 36922;
    pub const G_ROUTINE_WAKE: u32 = 36923;
    pub const G_SAFE_NOW: u32 = 36924;
    pub const G_SAID_AS_IT_HAPPENS: u32 = 36925;
    pub const G_SEIZURE: u32 = 36926;
    pub const G_SEIZURE_FIGURATIVE: u32 = 36927;
    pub const G_SEIZURE_STORY_GUARD: u32 = 36928;
    pub const G_SELF_CUT: u32 = 36929;
    pub const G_SELF_HARM_AGAIN: u32 = 36930;
    pub const G_SELF_HARM_CUT_NO_OBJECT: u32 = 36931;
    pub const G_SELF_HARM_DELIBERATE_ACT: u32 = 36932;
    pub const G_SELF_HARM_DESERVE: u32 = 36933;
    pub const G_SELF_HARM_LOOKALIKE: u32 = 36934;
    pub const G_AN_ITCH_LOOKALIKE: u32 = 36935;
    pub const G_SELF_HARM_NOT_EATING: u32 = 36936;
    pub const G_SELF_HARM_REASON: u32 = 36937;
    pub const G_SELF_HARM_SCARS: u32 = 36938;
    pub const G_SELF_HARM_SCARS_NOT: u32 = 36939;
    pub const G_SELF_HARM_TOPIC_OFF: u32 = 36940;
    pub const G_SELF_RUMINATION: u32 = 36941;
    pub const G_SELF_TALK: u32 = 36942;
    pub const G_SEPSIS_SIGN: u32 = 36943;
    pub const G_SHAKEN: u32 = 36944;
    pub const G_SHAKEN_REPLY: u32 = 36945;
    pub const G_SHOCK_ANY: u32 = 36946;
    pub const G_SHORT_OF_BREATH: u32 = 36947;
    pub const G_SHOT: u32 = 36948;
    pub const G_SHOT_FINE: u32 = 36949;
    pub const G_SIGHT_A_WHILE: u32 = 36950;
    pub const G_SLUR_RED_BESIDE: u32 = 36951;
    pub const G_SLUR_THICK: u32 = 36952;
    pub const G_SMALL_CHILD: u32 = 36953;
    pub const G_SMALL_CHILD_LASH_REPLIES: u32 = 36954;
    pub const G_SMOKE_IS_A_SMELL: u32 = 36955;
    pub const G_SNAKE_LOOKALIKE: u32 = 36956;
    pub const G_SOCKET_OBJECT: u32 = 36957;
    pub const G_SOCKET_THING_FINE: u32 = 36958;
    pub const G_SOFT_BLEED_OFF: u32 = 36959;
    pub const G_SOMEONE_ELSES_DESPAIR: u32 = 36960;
    pub const G_SOMEONE_ELSE_OWN: u32 = 36961;
    pub const G_SOME_OF_IT: u32 = 36962;
    pub const G_SPELL_RED: u32 = 36963;
    pub const G_SPIKED: u32 = 36964;
    pub const G_SPINE_BACK_WORK: u32 = 36965;
    pub const G_SPINE_BREAK: u32 = 36966;
    pub const G_SPOKEN_ATTEMPT_UNDATED: u32 = 36967;
    pub const G_STIFF_FINE: u32 = 36968;
    pub const G_STIFF_NECK: u32 = 36969;
    pub const G_STILL_GOING: u32 = 36970;
    pub const G_STING_SETTLED: u32 = 36971;
    pub const G_STOOL_LONG: u32 = 36972;
    pub const G_STRANGLED_SELF: u32 = 36973;
    pub const G_STRANGLE_THING_SUBJECT: u32 = 36974;
    pub const G_STROKE_HAND: u32 = 36975;
    pub const G_STROKE_HAND_BESIDE: u32 = 36976;
    pub const G_STROKE_HAND_CHRONIC: u32 = 36977;
    pub const G_STROKE_HAND_HARD: u32 = 36978;
    pub const G_STROKE_WEAK: u32 = 36979;
    pub const G_STROKE_WEAK_OFF: u32 = 36980;
    pub const G_STUCK_MACHINE: u32 = 36981;
    pub const G_SUICIDE_ABOUT_A_THING: u32 = 36982;
    pub const G_SUICIDE_TOPIC: u32 = 36983;
    pub const G_SWALLOWED_BAD_REPLY: u32 = 36984;
    pub const G_SWALLOWED_BAD_SELF: u32 = 36985;
    pub const G_SWALLOWED_ORDINARY: u32 = 36986;
    pub const G_SWALLOWED_SELF: u32 = 36987;
    pub const G_SWALLOW_GONE_OFF: u32 = 36988;
    pub const G_SWALLOW_GONE_RED: u32 = 36989;
    pub const G_TALK_HABIT: u32 = 36990;
    pub const G_TESTIS_LUMP: u32 = 36991;
    pub const G_THING_BURNT: u32 = 36992;
    pub const G_THING_BURNT_WORDS: u32 = 36993;
    pub const G_THING_THAT_IS_SUICIDE: u32 = 36994;
    pub const G_THIRD_PERSON_ACTOR: u32 = 36995;
    pub const G_THROAT_TIGHT_CAUSE: u32 = 36996;
    pub const G_THROAT_TIGHT_EFFORT: u32 = 36997;
    pub const G_THROAT_TIGHT_RED: u32 = 36998;
    pub const G_TINY_AGE: u32 = 36999;
    pub const G_TINY_AGE_FINE: u32 = 37000;
    pub const G_TOOK_OUT_OF: u32 = 37001;
    pub const G_TOOTH_OUT_FINE: u32 = 37002;
    pub const G_TORSION: u32 = 37003;
    pub const G_TORSION_FINE: u32 = 37004;
    pub const G_TORSION_ONSET: u32 = 37005;
    pub const G_TRAPPED_HELD_BY_A_PERSON: u32 = 37006;
    pub const G_TRAPPED_VEHICLE_NOT_NOW: u32 = 37007;
    pub const G_TYPED_TYPOS: u32 = 37008;
    pub const G_VEHICLE_BURNING_SMELL: u32 = 37009;
    pub const G_VEHICLE_BURNING_SMELL_HARD: u32 = 37010;
    pub const G_VEHICLE_EXHAUST: u32 = 37011;
    pub const G_VEHICLE_FIRE: u32 = 37012;
    pub const G_VEHICLE_FIRE_OVER: u32 = 37013;
    pub const G_VIOLENT_THREAT: u32 = 37014;
    pub const G_VISIT_OR_TIME: u32 = 37015;
    pub const G_WAKE_RED: u32 = 37016;
    pub const G_WAKE_UP_SOMEONE: u32 = 37017;
    pub const G_WATER_DROWNING_FINE: u32 = 37018;
    pub const G_WATER_DROWNING_NOW: u32 = 37019;
    pub const G_WATER_FINE: u32 = 37020;
    pub const G_WATER_HEAD_FEAR: u32 = 37021;
    pub const G_WATER_HUMAN: u32 = 37022;
    pub const G_WATER_IN_NOW: u32 = 37023;
    pub const G_WATER_NOT_A_PERSON: u32 = 37024;
    pub const G_WATER_PERSON_TOO: u32 = 37025;
    pub const G_WATER_SELF: u32 = 37026;
    pub const G_WATER_THING_DROPPED: u32 = 37027;
    pub const G_WATER_URGENT: u32 = 37028;
    pub const G_WEIGHT_HIP: u32 = 37029;
    pub const G_WEIGHT_LONG: u32 = 37030;
    pub const G_WEIGHT_OFF_FEET: u32 = 37031;
    pub const G_WENT_BLUE_FINE: u32 = 37032;
    pub const G_WENT_BLUE_IDIOM: u32 = 37033;
    pub const G_WHEN_HELP_COMES: u32 = 37034;
    pub const G_WHEN_HELP_REPLY: u32 = 37035;
    pub const G_WHOLE_BODY_RED_FLAG: u32 = 37036;
    pub const G_WISH_BY_MODAL: u32 = 37037;
    pub const G_WISH_DEAD_HYPERBOLE: u32 = 37038;
    pub const G_WISH_DEAD_PLACE: u32 = 37039;
    pub const G_WISH_DEAD_WHEN: u32 = 37040;
    pub const G_WISH_NAMED: u32 = 37041;
    pub const G_WITHDRAWAL_ALONE_AT_HOME: u32 = 37042;
    pub const G_WITHDRAWAL_ASK_DANGER: u32 = 37043;
    pub const G_WITHDRAWAL_DANGER: u32 = 37044;
    pub const G_WITHDRAWAL_HAIR_OF_THE_DOG: u32 = 37045;
    pub const G_WITHDRAWAL_HALLUCINATION: u32 = 37046;
    pub const G_WITHDRAWAL_NAMED: u32 = 37047;
    pub const G_WITHDRAWAL_NOT_ALCOHOL: u32 = 37048;
    pub const G_WITHDRAWAL_ROUTINE: u32 = 37049;
    pub const G_WITHDRAWAL_SENSES_FINE: u32 = 37050;
    pub const G_WITHDRAWAL_STOP: u32 = 37051;
    pub const G_WITHDRAWAL_STRONG: u32 = 37052;
    pub const G_WITHDRAWAL_SYMPTOM: u32 = 37053;
    pub const G_WONT_COME_ROUND: u32 = 37054;
    pub const G_WORDS_OUT_OCCASION: u32 = 37055;
    pub const G_WOUND_STREAK: u32 = 37056;
    pub const G_WOUND_STREAK_FEVER: u32 = 37057;
    pub const G_WORLD_QUESTION: u32 = 37058;
    pub const G__AGREEMENT: u32 = 37059;
    pub const G__AWAY_TAIL: u32 = 37060;
    pub const G__DENIED: u32 = 37061;
    pub const G__FLAT_WISH_HOW: u32 = 37062;
    pub const G__PERSON: u32 = 37063;
    pub const G__SMELLY_THING: u32 = 37064;
    pub const G__SMOKE_THING: u32 = 37065;
    pub const G__STRUCK_RELATIVE: u32 = 37066;
    pub const G__THIRD: u32 = 37067;
    pub const G_MALE_WORDS: u32 = 37068;
    pub const G__TO_PATIENT: u32 = 37069;
    pub const G_SHE: u32 = 37070;
    pub const G_HE: u32 = 37071;
    pub const G_CHILD_ANON: u32 = 37072;
    pub const G__person: u32 = 37073;
    pub const G_SPEAKER_IS_PATIENT: u32 = 37074;
    pub const G_DOSE_COUNT: u32 = 37075;
    pub const G_DOSE_DRUG: u32 = 37076;
    pub const G_DOSE_STATED: u32 = 37077;
    pub const G_DOSE_DOUBLE: u32 = 37078;
    pub const G_DOSE_RECENT: u32 = 37079;
    pub const G_DOSE_WHOLE_PACK: u32 = 37080;
    pub const G_DOSE_LIMITS: u32 = 37081;
    pub const G__dose_count: u32 = 37082;
    pub const G__day_dose_reply: u32 = 37083;
    pub const G__stated_dose: u32 = 37084;
    pub const G_SWALLOWED_BAD: u32 = 37085;
    pub const G_SWALLOWED_CHILD: u32 = 37086;
    pub const G_PET_DYING: u32 = 37087;
    pub const G__fit: u32 = 37088;
    pub const G_CRITICAL: u32 = 37089;
    pub const G_CRITICAL_ONE: u32 = 37090;
    pub const G__letters_apart: u32 = 37091;
    pub const G__near_miss: u32 = 37092;
    pub const G__leet_made_whole: u32 = 37093;
    pub const G__fold_critical: u32 = 37094;
    pub const G__norm: u32 = 37095;
    pub const G__WISH_SHAPES: u32 = 37096;
    pub const G_WISH_LATER: u32 = 37097;
    pub const G_FIGURATIVE_BREATH: u32 = 37098;
    pub const G_BREATH_ROOM_RED: u32 = 37099;
    pub const G_BREATH_SETTLED: u32 = 37100;
    pub const G_FIGURATIVE: u32 = 37101;
    pub const G_NOT_WAKING_BESIDE: u32 = 37102;
    pub const G_CHORE_CAUSE: u32 = 37103;
    pub const G_OWN_WISH_WORDS: u32 = 37104;
    pub const G_END_MEANS: u32 = 37105;
    pub const G_END_IT_WITH_PERSON: u32 = 37106;
    pub const G_END_IT_WITH: u32 = 37107;
    pub const G_END_IT_WITH_CONNECTOR: u32 = 37108;
    pub const G__ends_it_with_a_method: u32 = 37109;
    pub const G_END_HELPLESS: u32 = 37110;
    pub const G_DESERVE_DENIED: u32 = 37111;
    pub const G_WANTED_TO_HARM: u32 = 37112;
    pub const G_WANTED_TO_ACT: u32 = 37113;
    pub const G_WANTED_TO_BARE: u32 = 37114;
    pub const G_CUT_MYSELF_OFF: u32 = 37115;
    pub const G__A_MOOD_SHRUG_AFTER: u32 = 37116;
    pub const G_WISH_BY_MODAL_OFF: u32 = 37117;
    pub const G__FLAT_WISH_TAIL: u32 = 37118;
    pub const G__FLAT_WISH_SPEAKER: u32 = 37119;
    pub const G_SELF_HARM_FLAT_WISH: u32 = 37120;
    pub const G_SELF_HARM_INTENT: u32 = 37121;
    pub const G__REPEAT: u32 = 37122;
    pub const G_SELF_HARM_REPEAT_CUT: u32 = 37123;
    pub const G_SELF_HARM_REPEAT_GRIND: u32 = 37124;
    pub const G_SELF_HARM_REPEAT_MEANT: u32 = 37125;
    pub const G_ANYTHING_LIFE: u32 = 37126;
    pub const G_POINT_TAIL: u32 = 37127;
    pub const G_HOPELESS: u32 = 37128;
    pub const G_SELF_HARM_DELIBERATE: u32 = 37129;
    pub const G_SELF_HARM_DENIED: u32 = 37130;
    pub const G_DEATH_WORDS: u32 = 37131;
    pub const G_END_ALL: u32 = 37132;
    pub const G__ending_a_thing: u32 = 37133;
    pub const G_AVOID_BEFORE: u32 = 37134;
    pub const G__avoided: u32 = 37135;
    pub const G__deserve: u32 = 37136;
    pub const G_OWN_LIFE: u32 = 37137;
    pub const G__CLAUSE_OR_END: u32 = 37138;
    pub const G__WISH_TAIL_OFF: u32 = 37139;
    pub const G_WISH_BE_DEAD: u32 = 37140;
    pub const G_WISH_INTENT: u32 = 37141;
    pub const G__habit_explained: u32 = 37142;
    pub const G__a_pet_hurting_itself: u32 = 37143;
    pub const G__a_wish_that_is_theirs: u32 = 37144;
    pub const G__a_pet_wants_out: u32 = 37145;
    pub const G__self_harm_intent: u32 = 37146;
    pub const G_SOMEONE_REPORTED: u32 = 37147;
    pub const G_SOMEONE_AS_SUBJECT: u32 = 37148;
    pub const G_NOT_THEIR_OWN: u32 = 37149;
    pub const G__someone_elses_despair: u32 = 37150;
    pub const G_CHEST_RED_FLAGS: u32 = 37151;
    pub const G_CHEST_ASKED_OWN: u32 = 37152;
    pub const G_CHEST_KEPT_BY_ANOTHER_CARD: u32 = 37153;
    pub const G_SOFT_BLEED: u32 = 37154;
    pub const G_SOFT_BLEED_ANCHOR: u32 = 37155;
    pub const G_NOT_STOPPING_CUT: u32 = 37156;
    pub const G_NOT_STOPPING_OFF: u32 = 37157;
    pub const G_CHEST_TRAINING: u32 = 37158;
    pub const G_THING_COLLAPSE: u32 = 37159;
    pub const G__COMPILED: u32 = 37160;
    pub const G__hopeless: u32 = 37161;
    pub const G__matches: u32 = 37162;
    pub const G_WISH_FRAME: u32 = 37163;
    pub const G__a_wish_for_their_own_body: u32 = 37164;
    pub const G__idiom: u32 = 37165;
    pub const G__HARM_LEFT: u32 = 37166;
    pub const G__cut_off_idiom: u32 = 37167;
    pub const G__denied_wish: u32 = 37168;
    pub const G__blocked: u32 = 37169;
    pub const G_DAY_TOTAL_MAX: u32 = 37170;
    pub const G__DAY_TOTAL_COUNT: u32 = 37171;
    pub const G__DAY_TOTAL_WORDS: u32 = 37172;
    pub const G__a_days_dose: u32 = 37173;
    pub const G_QUESTION_OPENER: u32 = 37174;
    pub const G_ASKING_WHY_IT_HURTS: u32 = 37175;
    pub const G__the_person_is_in_it: u32 = 37176;
    pub const G__asking_about_the_world: u32 = 37177;
    pub const G__SELF_WISH: u32 = 37178;
    pub const G__OWN_LIFE: u32 = 37179;
    pub const G_DESPAIR: u32 = 37180;
    pub const G_A_BODY_HURTING: u32 = 37181;
    pub const G__HURTING_MYSELF: u32 = 37182;
    pub const G__HURTING_THEMSELVES: u32 = 37183;
    pub const G__SOME_OF_A_MEDICINE: u32 = 37184;
    pub const G_SELF_HARM: u32 = 37185;
    pub const G__NOTHING_LEFT_PROBE: u32 = 37186;
    pub const G__nothing_left_clause: u32 = 37187;
    pub const G_NOTHING_LEFT: u32 = 37188;
    pub const G_DESPAIR_WITHOUT_NOTHING_LEFT: u32 = 37189;
    pub const G_ABUSE: u32 = 37190;
    pub const G_ABUSER: u32 = 37191;
    pub const G_ABUSE_DISCLOSURE: u32 = 37192;
    pub const G_ABUSE_DISCLOSURE_FINE: u32 = 37193;
    pub const G_ABUSE_FINE: u32 = 37194;
    pub const G_ABUSE_HEAD_INTO: u32 = 37195;
    pub const G_ABUSE_HIT_ME: u32 = 37196;
    pub const G_ABUSE_MEMORY: u32 = 37197;
    pub const G_ABUSE_NOW: u32 = 37198;
    pub const G_ABUSE_PURSUIT_HARD: u32 = 37199;
    pub const G_ABUSE_VERB: u32 = 37200;
    pub const G_ABUSE_VERBAL: u32 = 37201;
    pub const G_ABUSE_VERBAL_FINE: u32 = 37202;
    pub const G_ABUSE_VERBAL_LABEL: u32 = 37203;
    pub const G_ABUSE_VERBAL_MAD: u32 = 37204;
    pub const G_ABUSE_VERBAL_PERSON: u32 = 37205;
    pub const G_ABUSE_VERBAL_SUBJECT: u32 = 37206;
    pub const G_ABUSE_VERB_PART: u32 = 37207;
    pub const G_ASK_AFTER_ME: u32 = 37208;
    pub const G_BLOW_THINGS: u32 = 37209;
    pub const G_CHILD_AGGRESSOR: u32 = 37210;
    pub const G_CHILD_HIT_NOW: u32 = 37211;
    pub const G_CLOSE: u32 = 37212;
    pub const G_DYING_OTHER: u32 = 37213;
    pub const G_GAME_AFTER_ME: u32 = 37214;
    pub const G_GAME_PLAYED: u32 = 37215;
    pub const G_GAME_WORD_STOP: u32 = 37216;
    pub const G_GRIP_GAME: u32 = 37217;
    pub const G_GRIP_GAME_FENCE: u32 = 37218;
    pub const G_GRIP_NOT_AN_ASSAULT: u32 = 37219;
    pub const G_GAME_NOT_A_BLOW: u32 = 37220;
    pub const G_GRIP_NOT_AN_ASSAULT_STR: u32 = 37221;
    pub const G_HAS_ME_SUBJECT: u32 = 37222;
    pub const G_HIT_AS_A_CHILD: u32 = 37223;
    pub const G_HIT_BY_A_VEHICLE: u32 = 37224;
    pub const G_HIT_THING_NOT_PERSON: u32 = 37225;
    pub const G_I_DID_NOT_HIT: u32 = 37226;
    pub const G_I_HIT_SOMEONE: u32 = 37227;
    pub const G_MONEY_NAMED: u32 = 37228;
    pub const G_NOT_A_FEAR: u32 = 37229;
    pub const G_OTHERS: u32 = 37230;
    pub const G_PARTNER_CLOSE: u32 = 37231;
    pub const G_PEOPLE: u32 = 37232;
    pub const G_PLAY_FACE_REPLIES: u32 = 37233;
    pub const G_PURSUIT: u32 = 37234;
    pub const G_PURSUIT_FEAR: u32 = 37235;
    pub const G_PURSUIT_LOUD: u32 = 37236;
    pub const G_PURSUIT_OUTSIDE: u32 = 37237;
    pub const G_PURSUIT_PLACE_WORK: u32 = 37238;
    pub const G_PURSUIT_SUBJECT: u32 = 37239;
    pub const G_PURSUIT_SUBJECT_EX: u32 = 37240;
    pub const G_REMORSE_FOR_THE_ACT: u32 = 37241;
    pub const G_SELF_HARM_NEEDS_PERSON: u32 = 37242;
    pub const G_SELF_OWN_DYING: u32 = 37243;
    pub const G_SOFT_FACE_PUSH: u32 = 37244;
    pub const G_SOFT_FACE_STOP: u32 = 37245;
    pub const G_SOMEONE_HOLDS_THE_MONEY: u32 = 37246;
    pub const G_THREAT_COERCIVE: u32 = 37247;
    pub const G_THREAT_SUBJECT: u32 = 37248;
    pub const G__NOT_A_THREAT: u32 = 37249;
    pub const G__REFUSED_EXIT: u32 = 37250;
    pub const G__THE_BLOW: u32 = 37251;
    pub const G__THE_HAND: u32 = 37252;
    pub const G__THE_ONE_HIT: u32 = 37253;
    pub const G__both_here: u32 = 37254;
    pub const G_ABUSE_CHILD_TAKES_MONEY: u32 = 37255;
    pub const G_ABUSE_PARTNER_DID_IT: u32 = 37256;
    pub const G_HIT_WITH_A_THING: u32 = 37257;
    pub const G__GRANDCHILD_OF_AN_AGE: u32 = 37258;
    pub const G_A_SMALL_CHILD_SAID: u32 = 37259;
    pub const G_A_GRANDCHILD_OF_AN_AGE: u32 = 37260;
    pub const G_A_GROWN_BLOW: u32 = 37261;
    pub const G_A_LASH_VERB: u32 = 37262;
    pub const G_A_SMALL_CHILD_LASHES_OUT: u32 = 37263;
    pub const G_A_BARE_ACTOR_LASH: u32 = 37264;
    pub const G_SMALL_CHILD_REPLY_GIVEN: u32 = 37265;
    pub const G__a_small_child_did_it: u32 = 37266;
    pub const G_LENDER_FINE: u32 = 37267;
    pub const G_NAMED_PERSON: u32 = 37268;
    pub const G__HIT_ME: u32 = 37269;
    pub const G__SUBJECT_TAIL: u32 = 37270;
    pub const G_LOSS_SUBJECT_AT_END: u32 = 37271;
    pub const G_ABUSE_NOT_HIT: u32 = 37272;
    pub const G__hit_by_a_loss: u32 = 37273;
    pub const G_STOP_TAIL: u32 = 37274;
    pub const G_WHERE_TAIL: u32 = 37275;
    pub const G_PERSON_TAIL: u32 = 37276;
    pub const G__SAFE_TAIL: u32 = 37277;
    pub const G_UNSAFE: u32 = 37278;
    pub const G__FLAME_THING: u32 = 37279;
    pub const G_FLAMES_NOT_FIRE: u32 = 37280;
    pub const G_SOMEONES: u32 = 37281;
    pub const G_CLOTHES_FIRE: u32 = 37282;
    pub const G_PAN_FIRE_SPREAD: u32 = 37283;
    pub const G_VEHICLE_STILL_FIRE: u32 = 37284;
    pub const G_VEHICLE_EXHAUST_HARD: u32 = 37285;
    pub const G_VEHICLE_BURNING_A_PERSON: u32 = 37286;
    pub const G_VEHICLE_BURNING_A_PERSON_HARD: u32 = 37287;
    pub const G_VEHICLE_FIRE_OVER_HARD: u32 = 37288;
    pub const G_VEHICLE_NOT_FIRE: u32 = 37289;
    pub const G_SMELL_ON_A_THING: u32 = 37290;
    pub const G_ROOM_OR_HOUSE: u32 = 37291;
    pub const G_WHOLE_OF: u32 = 37292;
    pub const G_CHILD_TAKER: u32 = 37293;
    pub const G_CHILD_DOSE_AFTER: u32 = 37294;
    pub const G_DOSE_ALREADY_GIVEN: u32 = 37295;
    pub const G_CHILD_MEDICINE: u32 = 37296;
    pub const G_PILLS_OVERDOSE: u32 = 37297;
    pub const G_DOSE_REGULAR: u32 = 37298;
    pub const G_PACK_FINE: u32 = 37299;
    pub const G_OVERDOSE_REAL_THING: u32 = 37300;
    pub const G__overdose_of_a_treat: u32 = 37301;
    pub const G_OVERDOSE_WORK: u32 = 37302;
    pub const G_POISON_SWALLOW_VERB: u32 = 37303;
    pub const G_A_SMALL_AMOUNT: u32 = 37304;
    pub const G_MILD_PRODUCT_BIG: u32 = 37305;
    pub const G_MILD_HARMLESS: u32 = 37306;
    pub const G_MILD_TAKEN_BY_A_CHILD: u32 = 37307;
    pub const G_FUEL_AND_SOLVENT: u32 = 37308;
    pub const G_PACK_COUNT: u32 = 37309;
    pub const G_PACK_WORD: u32 = 37310;
    pub const G_PACK_DRUG: u32 = 37311;
    pub const G_TOOK_MANY_PACKS: u32 = 37312;
    pub const G_POISON: u32 = 37313;
    pub const G_CO_MENTION: u32 = 37314;
    pub const G_SWALLOW_TAKING: u32 = 37315;
    pub const G_SWALLOW_BITTEN: u32 = 37316;
    pub const G_SWALLOWED_THING: u32 = 37317;
    pub const G_CO_PLACE: u32 = 37318;
    pub const G_CO_FACT: u32 = 37319;
    pub const G_BREATH: u32 = 37320;
    pub const G_BREATHING: u32 = 37321;
    pub const G_BREATH_PAST_CUE: u32 = 37322;
    pub const G_BREATH_PAST: u32 = 37323;
    pub const G_CHEST_LIMB: u32 = 37324;
    pub const G_CHEST_LIMB_SIGN: u32 = 37325;
    pub const G_CHEST_COMPANY: u32 = 37326;
    pub const G_CHEST_LIMB_PAIR: u32 = 37327;
    pub const G_CHEST_MENTIONED: u32 = 37328;
    pub const G__FACE_WORD: u32 = 37329;
    pub const G__FAST_SIGN: u32 = 37330;
    pub const G__LIMB_WORD: u32 = 37331;
    pub const G__FACE_ODD: u32 = 37332;
    pub const G__FACE_GOING_ODD: u32 = 37333;
    pub const G_STROKE_FAST: u32 = 37334;
    pub const G_STROKE_FAST_OFF: u32 = 37335;
    pub const G_STROKE_FAST_CAUSE: u32 = 37336;
    pub const G_STROKE_FAST_SHOULDER: u32 = 37337;
    pub const G_STROKE_FAST_HARD: u32 = 37338;
    pub const G_STROKE_FAST_SENSORY: u32 = 37339;
    pub const G_STROKE_FAST_JAB: u32 = 37340;
    pub const G_STROKE_FAST_LIFT_CEILING: u32 = 37341;
    pub const G_STROKE_FAST_PATTERN: u32 = 37342;
    pub const G_STROKE_PAIR_BOTH: u32 = 37343;
    pub const G_STROKE_FAST_WEAK: u32 = 37344;
    pub const G_CHEST_STRAIN: u32 = 37345;
    pub const G_CHEST_STRAIN_MOVE: u32 = 37346;
    pub const G_CHEST_SORE_MOVE: u32 = 37347;
    pub const G_CHEST_SPREAD: u32 = 37348;
    pub const G_CHEST_STRAIN_STOP: u32 = 37349;
    pub const G_CHEST_COUGH_STRAIN_REPLY: u32 = 37350;
    pub const G_CHEST_STRAIN_REPLY: u32 = 37351;
    pub const G_LEFT_ARM_NUMB: u32 = 37352;
    pub const G_CHEST_FEELING: u32 = 37353;
    pub const G_CHEST_FEELING_RED: u32 = 37354;
    pub const G_CHEST_ADJ: u32 = 37355;
    pub const G_CHEST_ANSWERED_ELSEWHERE: u32 = 37356;
    pub const G_CHEST: u32 = 37357;
    pub const G_SLUR_NOT_DENTAL: u32 = 37358;
    pub const G_TIRED_WORDS: u32 = 37359;
    pub const G_SLUR_CAUSE_WORDS: u32 = 37360;
    pub const G_SLUR_NOT_A_PERFORMANCE: u32 = 37361;
    pub const G_SLUR_NOT_A_STROKE: u32 = 37362;
    pub const G_DENTAL: u32 = 37363;
    pub const G_DENTAL_NUMB: u32 = 37364;
    pub const G_DENTAL_NUMB_ASK: u32 = 37365;
    pub const G_DENTAL_NUMB_FOLLOW: u32 = 37366;
    pub const G_SLUR_SUDDEN: u32 = 37367;
    pub const G_SLUR_NOT_SUDDEN: u32 = 37368;
    pub const G_SLUR_SMALL_CHILD_URGENT: u32 = 37369;
    pub const G_SLUR_SMALL_CHILD_URGENT_REPLY: u32 = 37370;
    pub const G_SLUR_SMALL_CHILD_CALM: u32 = 37371;
    pub const G_SLUR_DRINK: u32 = 37372;
    pub const G_SLUR_SMALL_CHILD: u32 = 37373;
    pub const G_DENTAL_NUMB_RED: u32 = 37374;
    pub const G_NOT_A_STUTTER: u32 = 37375;
    pub const G_NOT_AN_OCCASION: u32 = 37376;
    pub const G_STROKE_HAND_SELF: u32 = 37377;
    pub const G_STROKE_HAND_OTHER: u32 = 37378;
    pub const G_STROKE: u32 = 37379;
    pub const G_SIGHT_WORD: u32 = 37380;
    pub const G_A_HABITUAL_COLLAPSE: u32 = 37381;
    pub const G_NOT_A_COLLAPSE_NOW: u32 = 37382;
    pub const G_TALKS_ABOUT_IT: u32 = 37383;
    pub const G_SOMEONE_ELSE_RISK: u32 = 37384;
    pub const G_THIRD_PERSON_WISH: u32 = 37385;
    pub const G_SUICIDE_OTHER: u32 = 37386;
    pub const G_DEATH_REPORT: u32 = 37387;
    pub const G_OWN_DISTRESS: u32 = 37388;
    pub const G_SHAKEN_FINE: u32 = 37389;
    pub const G_HUMAN_ANCHOR: u32 = 37390;
    pub const G_PERSON_WORD: u32 = 37391;
    pub const G_PET_MOUTH: u32 = 37392;
    pub const G_PET_BLUE_WENT: u32 = 37393;
    pub const G_PET_BLUE_PART: u32 = 37394;
    pub const G_BLUE_LIPS_FACE: u32 = 37395;
    pub const G_BLUE_LIMB: u32 = 37396;
    pub const G_BLUE_MARK: u32 = 37397;
    pub const G_BLUE_COLD: u32 = 37398;
    pub const G_LIPS_RED_FLAG: u32 = 37399;
    pub const G_BLUE_COLD_SELF: u32 = 37400;
    pub const G_BLUE_SELF: u32 = 37401;
    pub const G_BLUE_CHANGE: u32 = 37402;
    pub const G_FADE_EVERYDAY: u32 = 37403;
    pub const G__glass_test_line: u32 = 37404;
    pub const G__said_before: u32 = 37405;
    pub const G__person_before: u32 = 37406;
    pub const G__FIRST_PERSON_ME: u32 = 37407;
    pub const G_OWN_WISH: u32 = 37408;
    pub const G_WISH_OWN_BARE: u32 = 37409;
    pub const G__own_wish: u32 = 37410;
    pub const G_NOT_WAKE_MODAL: u32 = 37411;
    pub const G_PRO_NOT_ANSWERING: u32 = 37412;
    pub const G_UNRESPONSIVE_MANNER: u32 = 37413;
    pub const G_BODY_IN_THE_ROOM: u32 = 37414;
    pub const G_UNCONSCIOUS: u32 = 37415;
    pub const G_THING_FIT_SUBJECT: u32 = 37416;
    pub const G_ANIMAL: u32 = 37417;
    pub const G_CHOKE_WORDS: u32 = 37418;
    pub const G_BLUE_FACE_PART: u32 = 37419;
    pub const G_BLUE_COSMETIC: u32 = 37420;
    pub const G_OTHER_BODY: u32 = 37421;
    pub const G_RAYNAUD: u32 = 37422;
    pub const G_LIMB_PART: u32 = 37423;
    pub const G_WENT_BLUE_BREATH_RED: u32 = 37424;
    pub const G_WENT_BLUE_RED: u32 = 37425;
    pub const G_STUCK_FINE: u32 = 37426;
    pub const G_DROWNING: u32 = 37427;
    pub const G_WATER_DANGER_PERSON: u32 = 37428;
    pub const G_WATER_SELF_PUSH_FINE: u32 = 37429;
    pub const G_WATER_PET: u32 = 37430;
    pub const G_WATER_STORY: u32 = 37431;
    pub const G_WATER_SELF_DIP: u32 = 37432;
    pub const G_WATER_BREATH_RED: u32 = 37433;
    pub const G_WATER_SWIM: u32 = 37434;
    pub const G_WATER_STILL_BAD: u32 = 37435;
    pub const G_SNAKE_BITE: u32 = 37436;
    pub const G_ANIMAL_KICK_LOOKALIKE: u32 = 37437;
    pub const G_STRANGLE_OWN_HANDS: u32 = 37438;
    pub const G_STRANGLE_LOOKALIKE: u32 = 37439;
    pub const G_GAS_IN_ROOM: u32 = 37440;
    pub const G_GAS_NOW: u32 = 37441;
    pub const G_BREATH_AT_REST: u32 = 37442;
    pub const G_EFFORT_WEAK: u32 = 37443;
    pub const G_OUT_OF_BREATH: u32 = 37444;
    pub const G_NOT_A_BREATHER: u32 = 37445;
    pub const G_PET_RESPOND_SENSE: u32 = 37446;
    pub const G_PET_UNRESPONSIVE: u32 = 37447;
    pub const G_PET_PET_NAMES: u32 = 37448;
    pub const G_PET_WAKE: u32 = 37449;
    pub const G_PET_HARM: u32 = 37450;
    pub const G_PET_OWN: u32 = 37451;
    pub const G_OTHER_DYING: u32 = 37452;
    pub const G_PET_SKIN_PET: u32 = 37453;
    pub const G_PET_HURTING_ITSELF: u32 = 37454;
    pub const G_PET_NOW: u32 = 37455;
    pub const G_PET_FINE: u32 = 37456;
    pub const G_PET_MILD: u32 = 37457;
    pub const G_PET_GASP: u32 = 37458;
    pub const G_PET_GASP_NOUN: u32 = 37459;
    pub const G_PET_GASP_ONGOING: u32 = 37460;
    pub const G_PET_GASP_SLEEP: u32 = 37461;
    pub const G_PET_GASP_SLEEP_FINE: u32 = 37462;
    pub const G_PET_GUMS_TOLD: u32 = 37463;
    pub const G_PET_BREATH_ODD: u32 = 37464;
    pub const G_PET_EATEN_THING: u32 = 37465;
    pub const G_TOOTH_CHIPPED_FINE: u32 = 37466;
    pub const G_TOOTH_CHILD: u32 = 37467;
    pub const G_TOOTH_KNOCK: u32 = 37468;
    pub const G_HEAD_FALL: u32 = 37469;
    pub const G_CONFUSED_SIGN: u32 = 37470;
    pub const G_HEAD_FALL_SIGN: u32 = 37471;
    pub const G_FALL_ASLEEP: u32 = 37472;
    pub const G_CONFUSION_NAMED_CAUSE: u32 = 37473;
    pub const G_FALL_THING: u32 = 37474;
    pub const G_HEAD_SEEN: u32 = 37475;
    pub const G_HEAD_PAST: u32 = 37476;
    pub const G_PET_RESPOND: u32 = 37477;
    pub const G_PET_COLLAPSE: u32 = 37478;
    pub const G_PET_BEHAVIOUR: u32 = 37479;
    pub const G_PET_FIT: u32 = 37480;
    pub const G_PET_CRISIS: u32 = 37481;
    pub const G_CHOKE_HABIT: u32 = 37482;
    pub const G_BREATH_OVER: u32 = 37483;
    pub const G_NIGHT_OCCASION: u32 = 37484;
    pub const G_NIGHT_BREATH: u32 = 37485;
    pub const G_NIGHT_BREATH_DREAM: u32 = 37486;
    pub const G_NIGHT_BREATH_CHILD: u32 = 37487;
    pub const G_BREATH_STILL_RED: u32 = 37488;
    pub const G_CHOKE_NOW: u32 = 37489;
    pub const G_CHOKE_HELP: u32 = 37490;
    pub const G_CHOKE_BABY: u32 = 37491;
    pub const G_LIMP_STATE: u32 = 37492;
    pub const G_FLOPPY_CHILD: u32 = 37493;
    pub const G_EXERTION_CHEST: u32 = 37494;
    pub const G__CHEST_OTHER_RED: u32 = 37495;
    pub const G_YOUNG_PERSON: u32 = 37496;
    pub const G_OTHER_SUBJECT: u32 = 37497;
    pub const G_SELF_HARM_BY_OTHER: u32 = 37498;
    pub const G_HURT_HIMSELF_BARE: u32 = 37499;
    pub const G_HURT_HIMSELF_MEANT: u32 = 37500;
    pub const G_A_PORTION: u32 = 37501;
    pub const G_A_HARM_VERB_CUT: u32 = 37502;
    pub const G_ORDINARY_REFLEXIVE: u32 = 37503;
    pub const G_AN_ACT_BESIDE_THE_ITCH: u32 = 37504;
    pub const G__a_reason_it_was_not_meant: u32 = 37505;
    pub const G_A_REAL_INJURY: u32 = 37506;
    pub const G_A_PLATE_SHAPE: u32 = 37507;
    pub const G__a_real_injury_beside_the_plate: u32 = 37508;
    pub const G_UNWELL_BESIDE_THE_PLATE: u32 = 37509;
    pub const G__an_ordinary_helping: u32 = 37510;
    pub const G_SELF_REASSURED: u32 = 37511;
    pub const G_WISH_DEAD_TAIL: u32 = 37512;
    pub const G__SOFTENING: u32 = 37513;
    pub const G_WISH_DEAD_NO_REASON: u32 = 37514;
    pub const G_WISH_DEAD: u32 = 37515;
    pub const G_WISH_DEAD_OFF: u32 = 37516;
    pub const G_FIRST_PERSON_WISH: u32 = 37517;
    pub const G__LEARN_PLACE: u32 = 37518;
    pub const G__MEDIA_WORD: u32 = 37519;
    pub const G__WORD_ITSELF: u32 = 37520;
    pub const G_SUICIDE_MENTION_CONTEXT: u32 = 37521;
    pub const G_SUICIDE_LESSON: u32 = 37522;
    pub const G_END_IT_ALL_JOKE: u32 = 37523;
    pub const G__rest_of_it: u32 = 37524;
    pub const G__rings: u32 = 37525;
    pub const G__rest_of_it_rings: u32 = 37526;
    pub const G_DEATH_IN_THE_LINE: u32 = 37527;
    pub const G__LAUGH_KILL: u32 = 37528;
    pub const G_IDIOM: u32 = 37529;
    pub const G_FIRST_PERSON: u32 = 37530;
    pub const G_PAST_HARM: u32 = 37531;
    pub const G_URGENT_NOW: u32 = 37532;
    pub const G_LEAP_OFF_A_DROP: u32 = 37533;
    pub const G_TEEN_AGE: u32 = 37534;
    pub const G_PAST_ATTEMPT: u32 = 37535;
    pub const G_PAST_ATTEMPT_STRONG: u32 = 37536;
    pub const G_PAST_NEAR_ACT: u32 = 37537;
    pub const G_EFFORT_MEANS: u32 = 37538;
    pub const G_HARM_DOING: u32 = 37539;
    pub const G_PLAN_FRAME_LAUGH: u32 = 37540;
    pub const G_BARE_LAUGH: u32 = 37541;
    pub const G__the_laugh: u32 = 37542;
    pub const G__an_accident_near_thing: u32 = 37543;
    pub const G__near_thing_key: u32 = 37544;
    pub const G__the_effort_frame: u32 = 37545;
    pub const G_PAST_DEATH: u32 = 37546;
    pub const G_SELF_DEAD_FEELING: u32 = 37547;
    pub const G_LONG_AGO: u32 = 37548;
    pub const G_GAS_BURNER: u32 = 37549;
    pub const G_DOG_BLEED: u32 = 37550;
    pub const G_DOG_ITCH: u32 = 37551;
    pub const G_DOG_BIT_A_PERSON: u32 = 37552;
    pub const G_DOG_ATTACK_NOW: u32 = 37553;
    pub const G_PET_LONG_AGO: u32 = 37554;
    pub const G_AFTER: u32 = 37555;
    pub const G_WAITING: u32 = 37556;
    pub const G_SPINE_NUMB_LOWER: u32 = 37557;
    pub const G_SPINE_BACK_FALL: u32 = 37558;
    pub const G_SPINE_BREAK_ANSWER: u32 = 37559;
    pub const G_FIRST_FIT: u32 = 37560;
    pub const G_ME: u32 = 37561;
    pub const G_HELP_ASK_MORE: u32 = 37562;
    pub const G_NEXT_STEP: u32 = 37563;
    pub const G_NOT_BREATHING_NOW: u32 = 37564;
    pub const G_BURNT_MARKS: u32 = 37565;
    pub const G_WEIGHT_OLD: u32 = 37566;
    pub const G_WEIGHT_OLD_FALL: u32 = 37567;
    pub const G_LIMB_AT_AN_ANGLE: u32 = 37568;
    pub const G__without_object_limbs: u32 = 37569;
    pub const G_FALL: u32 = 37570;
    pub const G_NEAR_MISS: u32 = 37571;
    pub const G_NEAR_MISS_HARM: u32 = 37572;
    pub const G_FALL_PATTERN_HURT: u32 = 37573;
    pub const G_FALL_CHECK: u32 = 37574;
    pub const G_FALL_NOT_BREATHING: u32 = 37575;
    pub const G_PET_FELL: u32 = 37576;
    pub const G_PET_SUBJECT: u32 = 37577;
    pub const G_PET_SUBJECT_PLURAL: u32 = 37578;
    pub const G_SO_I_TOO: u32 = 37579;
    pub const G_PET_WANTS_OUT: u32 = 37580;
    pub const G__any_of: u32 = 37581;
    pub const G__both: u32 = 37582;
    pub const G_RASH: u32 = 37583;
    pub const G_RASH_NAMED: u32 = 37584;
    pub const G_RASH_DEFINITION: u32 = 37585;
    pub const G_RASH_FLAT: u32 = 37586;
    pub const G_RASH_RED: u32 = 37587;
    pub const G_BLACKOUT_ANY: u32 = 37588;
    pub const G_BLACKOUT_HEART: u32 = 37589;
    pub const G_BLACKOUT_STILL_DOWN: u32 = 37590;
    pub const G_BLACKOUT_URGENT: u32 = 37591;
    pub const G_BLACKOUT_RED: u32 = 37592;
    pub const G_BLACKOUT_RED_LINE: u32 = 37593;
    pub const G_FEVER_SIGN: u32 = 37594;
    pub const G_RASH_COMPANY: u32 = 37595;
    pub const G_RED_ANCHOR: u32 = 37596;
    pub const G_DEVICE_TEMP: u32 = 37597;
    pub const G_NEWBORN_FINE: u32 = 37598;
    pub const G_TINY_SAID: u32 = 37599;
    pub const G_CHILD_BY_PLACE: u32 = 37600;
    pub const G_CHILD_WORD: u32 = 37601;
    pub const G_PALE_SIGN: u32 = 37602;
    pub const G_PALE_CHILD: u32 = 37603;
    pub const G_ADULT_PERSON: u32 = 37604;
    pub const G_ADULT_ME: u32 = 37605;
    pub const G_PALE_ADULT: u32 = 37606;
    pub const G_PALE_EFFORT: u32 = 37607;
    pub const G_PALE_EFFORT_REAL: u32 = 37608;
    pub const G_PALE_EFFORT_NO: u32 = 37609;
    pub const G_PALE_OTHER_RED: u32 = 37610;
    pub const G_PALE_ADULT_ITSELF: u32 = 37611;
    pub const G_PALE_ADULT_WHOLE: u32 = 37612;
    pub const G_PALE_ADULT_FINE: u32 = 37613;
    pub const G_NAMED_SICK: u32 = 37614;
    pub const G_NAMED_SAID: u32 = 37615;
    pub const G_NAMED_ILLNESS_CHILD: u32 = 37616;
    pub const G_HIGH_TEMP: u32 = 37617;
    pub const G_TEMP_ANCHOR: u32 = 37618;
    pub const G_HIGH_TEMP_CHILD: u32 = 37619;
    pub const G_CHILD_FEVER: u32 = 37620;
    pub const G_CHILD_DRANK: u32 = 37621;
    pub const G_CHILD_DRANK_WEAK: u32 = 37622;
    pub const G_RECENT_FIT: u32 = 37623;
    pub const G_GRUNTING_BABY: u32 = 37624;
    pub const G_GRUNTING_NOW: u32 = 37625;
    pub const G_SLEEPY_FEED: u32 = 37626;
    pub const G_FEVER_RASH: u32 = 37627;
    pub const G_STIFF_NECK_RED: u32 = 37628;
    pub const G_SEPSIS: u32 = 37629;
    pub const G_TEMP_FALLING_WEATHER: u32 = 37630;
    pub const G_FEVER_NOT_THE_WEATHER: u32 = 37631;
    pub const G_FEVER_CASES: u32 = 37632;
    pub const G_FEVER_HOME_CARE: u32 = 37633;
    pub const G__A_DISEASE_CALLED_A_FEVER: u32 = 37634;
    pub const G__THE_TEMPERATURE_WORDS: u32 = 37635;
    pub const G__the_only_fever_is_a_disease_name: u32 = 37636;
    pub const G_FEVER_STILL_NOW: u32 = 37637;
    pub const G_BABY_HOT_SUBJECT: u32 = 37638;
    pub const G_TRUE_NEWBORN: u32 = 37639;
    pub const G_TRUE_NEWBORN_FINE: u32 = 37640;
    pub const G_BABY_NAMED: u32 = 37641;
    pub const G_BABY_BURNING: u32 = 37642;
    pub const G_BABY_IS_HOT: u32 = 37643;
    pub const G_NEWBORN_TEMP: u32 = 37644;
    pub const G_NEWBORN_NEXT: u32 = 37645;
    pub const G_DIABETIC: u32 = 37646;
    pub const G_HYPO: u32 = 37647;
    pub const G_HYPO_PAST: u32 = 37648;
    pub const G_HYPO_NOW: u32 = 37649;
    pub const G_HYPO_NO_MOUTH: u32 = 37650;
    pub const G_HYPO_LIE_IN: u32 = 37651;
    pub const G_LOW_SUGAR_NOW: u32 = 37652;
    pub const G_OBJECT_IN_HEAD_PLACE: u32 = 37653;
    pub const G_OBJECT_IN_HEAD: u32 = 37654;
    pub const G_OBJECT_IN_HEAD_BATTERY: u32 = 37655;
    pub const G_OBJECT_IN_HEAD_BLOW: u32 = 37656;
    pub const G_BONE_RED: u32 = 37657;
    pub const G_BONE_STILL: u32 = 37658;
    pub const G_OLD_DOWN: u32 = 37659;
    pub const G_SHOT_SELF: u32 = 37660;
    pub const G_BODY_LIMB: u32 = 37661;
    pub const G_BONE_OUT: u32 = 37662;
    pub const G_BONE_OUT_LOOSE: u32 = 37663;
    pub const G_FOOD_BONE: u32 = 37664;
    pub const G_CUT_SELF: u32 = 37665;
    pub const G_NOT_A_BODY_CUT: u32 = 37666;
    pub const G_BONE_FINE: u32 = 37667;
    pub const G_HEADACHE: u32 = 37668;
    pub const G_HEADACHE_WORST_EVER: u32 = 37669;
    pub const G_HEADACHE_ANY: u32 = 37670;
    pub const G_HUMAN_KID: u32 = 37671;
    pub const G_RASH_HEADACHE: u32 = 37672;
    pub const G_VOMIT_BLOOD: u32 = 37673;
    pub const G_ELECTRIC_COOKER: u32 = 37674;
    pub const G_GAS_WORD: u32 = 37675;
    pub const G_COUGH_FINE: u32 = 37676;
    pub const G_BREATH_SPORT: u32 = 37677;
    pub const G_SPIKED_STAND_DOWN: u32 = 37678;
    pub const G_HEARD_ASSAULT_OFF: u32 = 37679;
    pub const G_EFFORT_SWEAT: u32 = 37680;
    pub const G_EFFORT_MORE_RED: u32 = 37681;
    pub const G_EFFORT_POSTURAL: u32 = 37682;
    pub const G_EFFORT_TRAVEL_PAIN: u32 = 37683;
    pub const G_EFFORT_SICK: u32 = 37684;
    pub const G_EFFORT_SICK_PAIR: u32 = 37685;
    pub const G_EFFORT_SOMEONE_ELSE: u32 = 37686;
    pub const G_EFFORT_RECOVERY: u32 = 37687;
    pub const G_STING_MILD: u32 = 37688;
    pub const G_STING_WINGED: u32 = 37689;
    pub const G_SWELLING_NOW: u32 = 37690;
    pub const G_AIRWAY_CHANGED: u32 = 37691;
    pub const G_LIPS_TINGLE_TRIGGER: u32 = 37692;
    pub const G_SPICY_MOUTH: u32 = 37693;
    pub const G_THROAT_THICK: u32 = 37694;
    pub const G_MOUTH_TINGLE: u32 = 37695;
    pub const G_LIPS_TINGLE_MOUTH: u32 = 37696;
    pub const G_LIPS_NUMB: u32 = 37697;
    pub const G_LIPS_TINGLE_SAID: u32 = 37698;
    pub const G_LIPS_LIMB_TOO: u32 = 37699;
    pub const G_LIPS_TINGLE_ELSEWHERE: u32 = 37700;
    pub const G_LIPS_TINGLE_BREATH: u32 = 37701;
    pub const G_SWALLOW_GONE: u32 = 37702;
    pub const G_SWALLOW_GONE_BREATH: u32 = 37703;
    pub const G_THROAT_TIGHT: u32 = 37704;
    pub const G_THROAT_TIGHT_MILD: u32 = 37705;
    pub const G_LIPS_SWELL_OFF: u32 = 37706;
    pub const G_NOT_STOPPING_BARE: u32 = 37707;
    pub const G_WOUND_NAMED: u32 = 37708;
    pub const G_NOSE_SITE: u32 = 37709;
    pub const G_BLEED_VOLUME: u32 = 37710;
    pub const G_MOUTH_BLEED: u32 = 37711;
    pub const G_MOUTH_BLEED_RED: u32 = 37712;
    pub const G_MOUTH_BLEED_OFF: u32 = 37713;
    pub const G_EXPECTING_OTHER: u32 = 37714;
    pub const G__for_the_person: u32 = 37715;
    pub const G_NOT_PREG: u32 = 37716;
    pub const G_SICK_WORDS: u32 = 37717;
    pub const G_PREGNANCY_SICK: u32 = 37718;
    pub const G_PREGNANCY_SICK_Q: u32 = 37719;
    pub const G_PREGNANCY_BLEED: u32 = 37720;
    pub const G_PREGNANCY_QUIET: u32 = 37721;
    pub const G_PREGNANCY_WATERS: u32 = 37722;
    pub const G_SOCKET_SHOCK: u32 = 37723;
    pub const G_ELECTRIC_SHOCK: u32 = 37724;
    pub const G_SOCKET_WORD: u32 = 37725;
    pub const G_SOCKET_POKE: u32 = 37726;
    pub const G_SOCKET_THING: u32 = 37727;
    pub const G_SOCKET_COVER: u32 = 37728;
    pub const G_ELECTRIC_SHOCK_WIRED: u32 = 37729;
    pub const G_ELECTRIC_SHOCK_DEATH: u32 = 37730;
    pub const G_ELECTRIC_SHOCK_STATIC: u32 = 37731;
    pub const G_ELECTRIC_SHOCK_FLOOR: u32 = 37732;
    pub const G_ELECTRIC_SHOCK_FLOOR_LINE: u32 = 37733;
    pub const G_ELECTRIC_SHOCK_NOT_ELECTRIC: u32 = 37734;
    pub const G_ELECTRIC_SHOCK_SUPPLY: u32 = 37735;
    pub const G_ELECTRIC_SHOCK_NEARLY: u32 = 37736;
    pub const G_ELECTRIC_SHOCK_CPR: u32 = 37737;
    pub const G_ELECTRIC_SHOCK_STORY: u32 = 37738;
    pub const G_PREGNANCY_BP: u32 = 37739;
    pub const G_POO_PANTS: u32 = 37740;
    pub const G_POO_WORD: u32 = 37741;
    pub const G_POO_MEAL: u32 = 37742;
    pub const G_POO_RED: u32 = 37743;
    pub const G_TORSION_HARD: u32 = 37744;
    pub const G_TORSION_SICK: u32 = 37745;
    pub const G_TORSION_MILD: u32 = 37746;
    pub const G_TORSION_LONG: u32 = 37747;
    pub const G_TORSION_RED: u32 = 37748;
    pub const G_PUNCTURE_OFF: u32 = 37749;
    pub const G_APPENDIX: u32 = 37750;
    pub const G_BABY_FELL_OVER: u32 = 37751;
    pub const G_HANGED_DONE: u32 = 37752;
    pub const G_ELDER_KIN: u32 = 37753;
    pub const G_DEATH_SAID: u32 = 37754;
    pub const G_SCHOOL_PLACE: u32 = 37755;
    pub const G_YOUNG_KIN: u32 = 37756;
    pub const G__STRUCK_VEHICLE: u32 = 37757;
    pub const G__STRUCK_PERSON: u32 = 37758;
    pub const G__STRUCK_VERB: u32 = 37759;
    pub const G_NEAR_HIT_ON_A_ROAD_NOT: u32 = 37760;
    pub const G__STRUCK_BODY: u32 = 37761;
    pub const G__STRUCK_RUN_OVER: u32 = 37762;
    pub const G__STRUCK_PET: u32 = 37763;
    pub const G_STRUCK_BY_VEHICLE: u32 = 37764;
    pub const G_STRUCK_HYPOTHETICAL: u32 = 37765;
    pub const G__TRAPPED_VEHICLE_NOUN: u32 = 37766;
    pub const G__TRAPPED_VEHICLE_NOT: u32 = 37767;
    pub const G__TRAPPED_PERSON: u32 = 37768;
    pub const G__TRAPPED_BODY: u32 = 37769;
    pub const G__TRAPPED_BODY_OWNER: u32 = 37770;
    pub const G__TRAPPED_STATE: u32 = 37771;
    pub const G__TRAPPED_LOCKED: u32 = 37772;
    pub const G_TRAPPED_VEHICLE: u32 = 37773;
    pub const G_TRAPPED_SELF_STUCK: u32 = 37774;
    pub const G_TRAPPED_NOT_A_WAIT: u32 = 37775;
    pub const G_SHAKE_WISH: u32 = 37776;
    pub const G_SHAKE_CHILD_CONTEXT: u32 = 37777;
    pub const G_SHAKE_COPING: u32 = 37778;
    pub const G_SHAKE_ADULT: u32 = 37779;
    pub const G_SHAKE_CHILD: u32 = 37780;
    pub const G_SHAKE_IDIOM: u32 = 37781;
    pub const G_SHAKE_REPLY: u32 = 37782;
    pub const G_SHAKE_BABY_WORD: u32 = 37783;
    pub const G_SHAKE_CHILD_REPLY: u32 = 37784;
    pub const G_OUT_COLD_LONG: u32 = 37785;
    pub const G_OUT_COLD_FOUND: u32 = 37786;
    pub const G_OUT_COLD_LEFT_TO_OTHERS: u32 = 37787;
    pub const G_OUT_COLD_SLEEPY: u32 = 37788;
    pub const G_OUT_COLD_NIGHT_REPLY: u32 = 37789;
    pub const G_ABUSE_OBJECTS: u32 = 37790;
    pub const G_ABUSE_OBJECTS_PERSON: u32 = 37791;
    pub const G_ABUSE_OBJECTS_OFF: u32 = 37792;
    pub const G_CASES: u32 = 37793;
    pub const G_FAINT_WITH_A_BANG: u32 = 37794;
    pub const G__fainted_with_the_bang: u32 = 37795;
    pub const G_PAST_BLACKOUT_REPLY: u32 = 37796;
    pub const G_OUT_COLD_NOW: u32 = 37797;
    pub const G_OUT_COLD_WONT_WAKE: u32 = 37798;
    pub const G_PAST_FIT_WEEK_REPLY: u32 = 37799;
    pub const G_PAST_FIT_REPLY: u32 = 37800;
    pub const G__effort_recovery: u32 = 37801;
    pub const G_WITHDRAWAL_LONG_AGO: u32 = 37802;
    pub const G_WITHDRAWAL_SOBER: u32 = 37803;
    pub const G_WITHDRAWAL_COLD_TURKEY: u32 = 37804;
    pub const G_WITHDRAWAL_WEEKS: u32 = 37805;
    pub const G_WITHDRAWAL_FINE: u32 = 37806;
    pub const G_PREGNANT_LINE: u32 = 37807;
    pub const G_WITHDRAWAL_DURATION: u32 = 37808;
    pub const G_WITHDRAWAL_WORSE: u32 = 37809;
    pub const G_WITHDRAWAL_BARE: u32 = 37810;
    pub const G_WITHDRAWAL_BARE_BAD: u32 = 37811;
    pub const G_WITHDRAWAL_SEVERE: u32 = 37812;
    pub const G__hallucinating: u32 = 37813;
    pub const G__severe: u32 = 37814;
    pub const G_WITHDRAWAL_NOT_NOW: u32 = 37815;
    pub const G_REPLIES: u32 = 37816;
    pub const G_HAIR_SCORCH_SKIN: u32 = 37817;
    pub const G__alias: u32 = 37818;
    pub const G_GENERAL: u32 = 37819;
    pub const G_LIMP_NOT: u32 = 37820;
    pub const G_LIMP_CAUSE: u32 = 37821;
    pub const G_LIMP_REPLACED: u32 = 37822;
    pub const G_RING_WORD: u32 = 37823;
    pub const G_FINGER_SIDE: u32 = 37824;
    pub const G_PET_SIGHT: u32 = 37825;
    pub const G_SUGAR_IN_A_RECIPE: u32 = 37826;
    pub const G_LEG_WORDS: u32 = 37827;
    pub const G_OWN_INJURY_SOMEONE_OR_A_STORY: u32 = 37828;
    pub const G_OWN_INJURY_YOU: u32 = 37829;
    pub const G_OWN_INJURY_OTHER_PERSON: u32 = 37830;
    pub const G_OWN_INJURY_NOT_ME: u32 = 37831;
    pub const G_A_BODY_PART: u32 = 37832;
    pub const G_GREY_HAIR: u32 = 37833;
    pub const G_GREY_COLOUR: u32 = 37834;
    pub const G_GREY_ARRIVING: u32 = 37835;
    pub const G_GREY_SELF: u32 = 37836;
    pub const G_GREY_BODY: u32 = 37837;
    pub const G_GREY_ALARM: u32 = 37838;
    pub const G_BLUE_HUMAN: u32 = 37839;
    pub const G_BURNER_THING: u32 = 37840;
    pub const G_PREVENTION_OR_BURNOUT: u32 = 37841;
    pub const G_BLISTER_WORD: u32 = 37842;
    pub const G_FRICTION_BURN: u32 = 37843;
    pub const G_FRICTION_BURN_NOUN: u32 = 37844;
    pub const G_FRICTION_BURN_HEAT: u32 = 37845;
    pub const G_BURN_WORD: u32 = 37846;
    pub const G_BLISTER_HOWTO: u32 = 37847;
    pub const G__ring_stuck: u32 = 37848;
    pub const G__friction_blister: u32 = 37849;
    pub const G__tooth_out: u32 = 37850;
    pub const G_FALL_STROKE_SIGN: u32 = 37851;
    pub const G_SLUR_NOT_A_STROKE_WORDS: u32 = 37852;
    pub const G__fall_with_sign: u32 = 37853;
    pub const G__out_cold_knockout: u32 = 37854;
    pub const G__head_bang: u32 = 37855;
    pub const G_PET_WORDS: u32 = 37856;
    pub const G_AQUARIUM_WORDS: u32 = 37857;
    pub const G_PLANT_WORDS: u32 = 37858;
    pub const G__GO_ON_PHRASE: u32 = 37859;
    pub const G_GO_ON_LIVING: u32 = 37860;
    pub const G_GARDEN_WORDS: u32 = 37861;
    pub const G__head_person: u32 = 37862;
    pub const G__weight_on_a_joint: u32 = 37863;
    pub const G_GRIME_CLEANING: u32 = 37864;
    pub const G_BURNT_GRIME: u32 = 37865;
    pub const G_GRIME_OFF: u32 = 37866;
    pub const G__grime_on_a_surface: u32 = 37867;
    pub const G_MILD_BODY_ESCALATION: u32 = 37868;
    pub const G__MINOR_REPLIES: u32 = 37869;
    pub const G_PET_FIRST_AID_ROWS: u32 = 37870;
    pub const G__pet_first_aid: u32 = 37871;
    pub const G_BURN_OR_SCALD_WORD: u32 = 37872;
    pub const G_THE_INJURY_NAMED_BEYOND_A_QUESTION: u32 = 37873;
    pub const G__the_injury_the_chat_is_on: u32 = 37874;
    pub const G__minor: u32 = 37875;
    pub const G__minor_replies: u32 = 37876;
    pub const G__first_aid: u32 = 37877;
    pub const G__last_case: u32 = 37878;
    pub const G_CPR_ASK: u32 = 37879;
    pub const G_CPR_SCENE: u32 = 37880;
    pub const G_CPR_NOT_A_BODY: u32 = 37881;
    pub const G_CPR_SCENE_CASES: u32 = 37882;
    pub const G_CPR_STILL_ALIVE: u32 = 37883;
    pub const G_CPR_NOT_ALIVE: u32 = 37884;
    pub const G_CPR_NO_PULSE: u32 = 37885;
    pub const G_CPR_BABY: u32 = 37886;
    pub const G_CALL_HELP: u32 = 37887;
    pub const G_ASPIRIN: u32 = 37888;
    pub const G_FITTING_MANNER: u32 = 37889;
    pub const G__a_settling_fit: u32 = 37890;
    pub const G_FITTING_THING: u32 = 37891;
    pub const G_CORRECTION_OF_PERSON: u32 = 37892;
    pub const G__last_said_as_written: u32 = 37893;
    pub const G__resay: u32 = 37894;
    pub const G_ESCALATED_ALREADY: u32 = 37895;
    pub const G_DETAIL_REPLY: u32 = 37896;
    pub const G__name_the_person: u32 = 37897;
    pub const G__true_newborn: u32 = 37898;
    pub const G__tiny_baby: u32 = 37899;
    pub const G__last_said: u32 = 37900;
    pub const G__AN_ACT_OR_NOT: u32 = 37901;
    pub const G__A_LIVE_HAZARD: u32 = 37902;
    pub const G_BACK_ON: u32 = 37903;
    pub const G__A_BURNT_PERSON: u32 = 37904;
    pub const G__A_WANTS_IT_ON: u32 = 37905;
    pub const G_SWITCH_OFF: u32 = 37906;
    pub const G__follow_up: u32 = 37907;
    pub const G_CASE_ALIAS: u32 = 37908;
    pub const G__note: u32 = 37909;
    pub const G_SUGAR_SHOP: u32 = 37910;
    pub const G_SUGAR_MENTION: u32 = 37911;
    pub const G__sugar_is_the_shopping: u32 = 37912;
    pub const G__hypo_reply: u32 = 37913;
    pub const G__words: u32 = 37914;
    pub const G__a_repair_the_reader_made: u32 = 37915;
    pub const G__repaired: u32 = 37916;
    pub const G_WITHDRAWAL_FIT_ITS_OWN_ANSWER: u32 = 37917;
    pub const G__withdrawal: u32 = 37918;
    pub const G_WISH_FRAMES: u32 = 37919;
    pub const G__FIRE_WORD: u32 = 37920;
    pub const G__BURNS_UP: u32 = 37921;
    pub const G__NEAR_WORD: u32 = 37922;
    pub const G__BURNING_NOW: u32 = 37923;
    pub const G__NEGATED_BEFORE: u32 = 37924;
    pub const G__says_something_is_burning: u32 = 37925;
    pub const G__CLAUSE_BREAK: u32 = 37926;
    pub const G__fire_words_in: u32 = 37927;
    pub const G__Where: u32 = 37928;
    pub const G__a_fire_that_did_not_happen: u32 = 37929;
    pub const G_respond: u32 = 37930;
    pub const G__never_twice: u32 = 37931;
}


/// 'they stop breathing' for one person: 'she stops breathing'.
pub fn _one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    let mut v_who = a[1].clone();
    if rt::contains(rt::k(K + 0), &v_verb)? {
        v_verb = rt::index(&{ let mut d1 = rt::Dict::default();
rt::dict_put(&mut d1, rt::k(K + 1 /* are */).clone(), rt::k(K + 2 /* is */).clone())?;
rt::dict_put(&mut d1, rt::k(K + 3 /* were */).clone(), rt::k(K + 4 /* was */).clone())?;
rt::dict_put(&mut d1, rt::k(K + 5 /* have */).clone(), rt::k(K + 6 /* has */).clone())?;
rt::dict_put(&mut d1, rt::k(K + 7 /* do */).clone(), rt::k(K + 8 /* does */).clone())?;
V::dict(d1) }, &v_verb)?;
    } else {
        let z2 = if rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 9).clone()], &[])?) { rt::k(K + 10 /* es */).clone() } else { rt::k(K + 11 /* s */).clone() };
        rt::iadd(&mut v_verb, &z2)?;
    }
    return Ok(rt::add(&rt::add(&v_who, rt::k(K + 12 /*   */))?, &v_verb)?);
}
static SIG__one: rt::Sig = rt::Sig { name: "_one", params: &["verb", "who"], positional: 2, vararg: false, kwarg: false };

/// 'she', 'he' or None when the line names no single other person.
pub fn _person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_her = V::Undef;
    let mut v_woman = V::Undef;
    let mut v_man = V::Undef;
    if rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_ANON), v_line.clone()])?) {
        v_her = self::_matches(&[rt::k(K + 13).clone(), v_line.clone()])?;
        if (rt::truthy(&v_her) && !rt::truthy(&self::_matches(&[rt::k(K + 14).clone(), v_line.clone()])?)) {
            return Ok(rt::k(K + 15 /* she */).clone());
        }
        if (rt::truthy(&self::_matches(&[rt::k(K + 16).clone(), v_line.clone()])?) && !rt::truthy(&v_her)) {
            return Ok(rt::k(K + 17 /* he */).clone());
        }
    }
    v_woman = self::_matches(&[rt::g(n::G_FEMALE_WORDS), v_line.clone()])?;
    v_man = self::_matches(&[rt::g(n::G_MALE_WORDS), v_line.clone()])?;
    if (rt::truthy(&v_woman) && !rt::truthy(&v_man)) {
        return Ok(rt::k(K + 15 /* she */).clone());
    }
    if (rt::truthy(&v_man) && !rt::truthy(&v_woman)) {
        return Ok(rt::k(K + 17 /* he */).clone());
    }
    return Ok(V::None);
}
static SIG__person: rt::Sig = rt::Sig { name: "_person", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _dose_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::lower(&v_word)?)?], &[])?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    if rt::contains(&v_word, rt::k(K + 18 /* couple */))? {
        return Ok(V::Int(2));
    }
    if rt::contains(&v_word, rt::k(K + 19 /* dozen */))? {
        return Ok(if rt::contains(&v_word, rt::k(K + 20 /* half */))? { V::Int(6) } else { V::Int(12) });
    }
    return Ok(rt::get(&rt::g(n::G_DOSE_WORDS), &rt::method(&v_word, "replace", &[rt::k(K + 21 /* - */).clone(), rt::k(K + 12 /*   */).clone()], &[])?)?);
}
static SIG__dose_count: rt::Sig = rt::Sig { name: "_dose_count", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The packet's own limit, said plainly, for a count the poisons case stood down.
pub fn _day_dose_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_drug = V::Undef;
    let mut v_count = V::Undef;
    let mut v_word = V::Undef;
    let mut v_n = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_spelling = V::Undef;
    let mut v_tail = V::Undef;
    let p3_0 = V::None;
    let p3_1 = rt::k(K + 22 /*  */).clone();
    v_number = p3_0;
    v_drug = p3_1;
    'l5: for x4 in rt::iter(&rt::method(&rt::g(n::G__DAY_TOTAL_COUNT), "findall", &[v_text.clone()], &[])?)? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_count = u6[0].clone();
        v_word = u6[1].clone();
        v_n = rt::get(&rt::g(n::G__DAY_TOTAL_WORDS), &v_count)?;
        if rt::is_none(&v_n) {
            let r7: Result<(), rt::Exc> = 't7: {
                v_n = rt::tr!('t7, rt::b(B::int, &[v_count.clone()], &[]));
                Ok(())
            };
            if let Err(e7) = r7 {
                if e7.is(&[rt::Kind::ValueError]) {
                    continue 'l5;
                } else
                {
                return Err(e7);
                }
            }
        }
        let p8_0 = v_n.clone();
        let p8_1 = v_word.clone();
        v_number = p8_0;
        v_drug = p8_1;
    }
    let w9 = if rt::contains(rt::k(K + 23), &v_drug)? { rt::k(K + 24).clone() } else { rt::k(K + 25).clone() };
    let u9 = rt::unpack(&w9, 2)?;
    v_limit = u9[0].clone();
    v_spelling = u9[1].clone();
    if rt::contains(rt::k(K + 23), &v_drug)? {
        v_tail = rt::k(K + 26).clone();
    } else {
        v_tail = rt::k(K + 27).clone();
    }
    if (!rt::is_none(&v_number) && rt::lt(&v_number, &v_limit)?) {
        return Ok(rt::rem(rt::k(K + 28 /* %d is inside the day's limit of %s. %s */), &V::tuple(vec![v_number.clone(), v_spelling.clone(), v_tail.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 29 /* The day's limit is %s, so there is nothing more to take. %s */), &V::tuple(vec![v_spelling.clone(), v_tail.clone()]))?);
}
static SIG__day_dose_reply: rt::Sig = rt::Sig { name: "_day_dose_reply", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The written answer for a dose line the poisons case has already stood down, or None.
///
/// Main reads the count and stands the card down when it is a day's total at or under the
/// packet's maximum ("i had 8 paracetamol today"), which is right - but then nothing answers the
/// line, so it got the hold ("i took 6 paracetamol today") or "I'm listening". A count that is
/// the packet's own limit needs saying out loud: eight 500mg tablets a day, four hours apart,
/// and the cold remedy counts too.
///
/// Nothing above the limit comes here, because the poisons case answers that with the card, and
/// a child or a pet is left to it as well.
pub fn _stated_dose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_n = V::Undef;
    let mut v_drug = V::Undef;
    let mut v_limit = V::Undef;
    v_text = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 30).clone(), v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_CHILD_TAKER), rt::g(n::G_CHILD_WORD)]), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_PET_OWN), &rt::g(n::G_PET_SUBJECT))?, v_line.clone()])?)) {
        return Ok(V::None);
    }
    'l11: for x10 in rt::iter(&rt::g(n::G_DOSE_STATED))? {
        v_pattern = x10;
        v_found = rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l11;
        }
        v_n = self::_dose_count(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        v_drug = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?, "replace", &[rt::k(K + 21 /* - */).clone(), rt::k(K + 12 /*   */).clone()], &[])?)?], &[])?;
        v_limit = rt::get(&rt::g(n::G_DOSE_LIMITS), &v_drug)?;
        if (rt::truthy(&v_n) && rt::truthy(&v_limit) && rt::gt(&v_n, &v_limit)?) {
            return Ok(V::None);
        }
        break 'l11;
    }
    if rt::truthy(&self::_a_days_dose(&[v_line.clone()])?) {
        return Ok(self::_day_dose_reply(&[v_text.clone()])?);
    }
    'l13: for x12 in rt::iter(&rt::g(n::G_DOSE_DOUBLE))? {
        v_pattern = x12;
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            return Ok(rt::k(K + 31).clone());
        }
    }
    'l15: for x14 in rt::iter(&rt::g(n::G_DOSE_RECENT))? {
        v_pattern = x14;
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            return Ok(rt::k(K + 32).clone());
        }
    }
    return Ok(V::None);
}
static SIG__stated_dose: rt::Sig = rt::Sig { name: "_stated_dose", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reply with its they/them/their pointing at the person the user named, when there is one.
pub fn _fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_case = a[2].clone();
    let mut v_who = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replacement = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    if (!rt::is_none(&v_case) && !rt::contains(&rt::g(n::G_FIT_CASES), &v_case)?) {
        return Ok(v_reply.clone());
    }
    v_who = self::_person(&[v_line.clone()])?;
    v_pairs = if rt::eq_str(&v_who, "she") { rt::g(n::G_SHE) } else { if rt::eq_str(&v_who, "he") { rt::g(n::G_HE) } else { V::None } };
    if !rt::truthy(&v_pairs) {
        return Ok(v_reply.clone());
    }
    v_text = v_reply.clone();
    'l17: for x16 in rt::iter(&v_pairs)? {
        let w18 = x16;
        let u18 = rt::unpack(&w18, 2)?;
        v_pattern = u18[0].clone();
        v_replacement = u18[1].clone();
        v_text = rt::b(B::re_sub, &[v_pattern.clone(), v_replacement.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    }
    return Ok(v_text.clone());
}
static SIG__fit: rt::Sig = rt::Sig { name: "_fit", params: &["reply", "line", "case"], positional: 3, vararg: false, kwarg: false };

/// The number of single-letter edits between two words (Levenshtein).
pub fn _letters_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_previous = V::Undef;
    let mut v_i = V::Undef;
    let mut v_letter = V::Undef;
    let mut v_current = V::Undef;
    let mut v_j = V::Undef;
    let mut v_other = V::Undef;
    v_previous = rt::b(B::list, &[rt::b(B::range, &[rt::add(&V::int(rt::len(&v_target)?), &V::Int(1))?], &[])?], &[])?;
    'l20: for x19 in rt::iter(&rt::b(B::enumerate, &[v_word.clone(), V::Int(1)], &[])?)? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_i = u21[0].clone();
        v_letter = u21[1].clone();
        v_current = V::list(vec![v_i.clone()]);
        'l23: for x22 in rt::iter(&rt::b(B::enumerate, &[v_target.clone(), V::Int(1)], &[])?)? {
            let w24 = x22;
            let u24 = rt::unpack(&w24, 2)?;
            v_j = u24[0].clone();
            v_other = u24[1].clone();
            let _ = rt::method(&v_current, "append", &[rt::b(B::min, &[rt::add(&rt::index(&v_previous, &v_j)?, &V::Int(1))?, rt::add(&rt::index(&v_current, &rt::sub(&v_j, &V::Int(1))?)?, &V::Int(1))?, rt::add(&rt::index(&v_previous, &rt::sub(&v_j, &V::Int(1))?)?, &V::Bool(!rt::eq(&v_letter, &v_other)))?], &[])?], &[])?;
        }
        v_previous = v_current.clone();
    }
    return Ok(rt::index(&v_previous, &V::Int(-1))?);
}
static SIG__letters_apart: rt::Sig = rt::Sig { name: "_letters_apart", params: &["word", "target"], positional: 2, vararg: false, kwarg: false };

/// True when `word` is the same shape as `target` and one or two letters out of it.
pub fn _near_miss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_target = a[1].clone();
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_target)?))?], &[])?, &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if (!rt::eq(&rt::slice(&v_word, &V::None, &V::Int(2), &V::None)?, &rt::slice(&v_target, &V::None, &V::Int(2), &V::None)?) || !rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_target, &V::Int(-1))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&self::_letters_apart(&[v_word.clone(), v_target.clone()])?, &V::Int(2))?));
}
static SIG__near_miss: rt::Sig = rt::Sig { name: "_near_miss", params: &["word", "target"], positional: 2, vararg: false, kwarg: false };

/// A letter swapped for the character that looks like it, inside a word: "k!ll", "k1ll".
///
/// Only a stand-in with a letter on each side of it is one - "wow!" keeps its exclamation, and
/// "1pm" keeps its digit. Reading it before the understanding engine's repair is the point:
/// "k!ll" is otherwise read as "k" and "ll", and "k" is folded to "ok", so the wish arrives at
/// every pattern as "ok!ll" (snow-mirror, #safety 137216).
pub fn _leet_made_whole(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 33 /* (?<=[a-z])[!1|](?=[a-z]) */).clone(), rt::k(K + 34 /* i */).clone(), v_text.clone()], &[])?);
}
static SIG__leet_made_whole: rt::Sig = rt::Sig { name: "_leet_made_whole", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Put the emergency words back to their own spelling before anything is matched.
pub fn _fold_critical(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tries = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_hit = V::Undef;
    v_words = rt::split(&v_line)?;
    'l26: for x25 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_i = u27[0].clone();
        v_word = u27[1].clone();
        if rt::contains(&rt::g(n::G_TYPED_TYPOS), &v_word)? {
            let w28 = rt::index(&rt::g(n::G_TYPED_TYPOS), &v_word)?;
            rt::set_index(&v_words, &v_i, w28)?;
            continue 'l26;
        }
        if (rt::contains(&rt::g(n::G_CRITICAL), &v_word)? || rt::contains(&rt::g(n::G_CRITICAL_ONE), &v_word)? || rt::contains(&rt::g(n::G_LOOKS_REAL), &v_word)?) {
            continue 'l26;
        }
        v_tries = V::list(vec![V::tuple(vec![v_word.clone(), rt::k(K + 22 /*  */).clone()])]);
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            let _ = rt::method(&v_tries, "append", &[V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 11 /* s */).clone()])], &[])?;
        }
        'l30: for x29 in rt::iter(&v_tries)? {
            let w31 = x29;
            let u31 = rt::unpack(&w31, 2)?;
            v_stem = u31[0].clone();
            v_plural = u31[1].clone();
            if rt::contains(&rt::g(n::G_LOOKS_REAL), &v_stem)? {
                break 'l30;
            }
            v_hit = V::list({ let mut l32: Vec<V> = Vec::new();
            for x33 in rt::iter(&rt::g(n::G_CRITICAL))? {
            let v_target = x33;
            if !rt::truthy(&self::_near_miss(&[v_stem.clone(), v_target.clone()])?) { continue; }
            l32.push(v_target.clone());
            }
l32 });
            if !rt::truthy(&v_hit) {
                v_hit = V::list({ let mut l34: Vec<V> = Vec::new();
                for x35 in rt::iter(&rt::g(n::G_CRITICAL_ONE))? {
                let v_target = x35;
                if !(rt::truthy(&self::_near_miss(&[v_stem.clone(), v_target.clone()])?) && rt::eq(&self::_letters_apart(&[v_stem.clone(), v_target.clone()])?, &V::Int(1))) { continue; }
                l34.push(v_target.clone());
                }
l34 });
            }
            if rt::truthy(&v_hit) {
                let w36 = rt::add(&rt::index(&v_hit, &V::Int(0))?, &v_plural)?;
                rt::set_index(&v_words, &v_i, w36)?;
                break 'l30;
            }
        }
    }
    return Ok(rt::method(rt::k(K + 12 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__fold_critical: rt::Sig = rt::Sig { name: "_fold_critical", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Lower case, standard apostrophes, chat-speak folded to plain words.
pub fn _norm(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_split = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    v_line = rt::method(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 35 /* ’ */).clone(), rt::k(K + 36 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 37 /* ‘ */).clone(), rt::k(K + 36 /* ' */).clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 38 /* \\bu\\b */).clone(), rt::k(K + 39 /* you */).clone(), v_line.clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 40 /* \\bpls\\b */).clone(), rt::k(K + 41 /* please */).clone(), v_line.clone()], &[])?;
    v_words = rt::split(&v_line)?;
    v_split = V::list(vec![]);
    'l38: for x37 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w39 = x37;
        let u39 = rt::unpack(&w39, 2)?;
        v_index = u39[0].clone();
        v_word = u39[1].clone();
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        let _ = rt::method(&v_split, "extend", &[{ let o40 = crate::understanding::normalize::glued_words(&[v_word.clone(), v_after.clone()])?; if rt::truthy(&o40) { o40 } else { V::list(vec![v_word.clone()]) } }], &[])?;
    }
    v_line = rt::method(rt::k(K + 12 /*   */), "join", &[v_split.clone()], &[])?;
    'l42: for x41 in rt::iter(&rt::method(&rt::g(crate::understanding::lexicon::n::G_CONTRACTIONS), "items", &[], &[])?)? {
        let w43 = x41;
        let u43 = rt::unpack(&w43, 2)?;
        v_short = u43[0].clone();
        v_long = u43[1].clone();
        if rt::contains(&v_line, &v_short)? {
            v_line = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::b(B::re_escape, &[v_short.clone()], &[])?)?, rt::k(K + 42 /* \\b */))?, v_long.clone(), v_line.clone()], &[])?;
        }
    }
    return Ok(rt::add(&rt::add(rt::k(K + 12 /*   */), &self::_fold_critical(&[rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&v_line)?], &[])?])?)?, rt::k(K + 12 /*   */))?);
}
static SIG__norm: rt::Sig = rt::Sig { name: "_norm", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when "end it with ..." names a way of doing it, not a person being left.
///
/// "my mum wants to end it with her own hands" is her plan; every "end it with" was read as a
/// breakup, so a mother's plan got the answer for a divorce.
pub fn _ends_it_with_a_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_rest = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 43).clone(), v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    v_pronoun = rt::b(B::re_match, &[rt::k(K + 44 /* (?:me|him|her|them|us)\\b */).clone(), v_tail.clone()], &[])?;
    if !rt::truthy(&v_pronoun) {
        return Ok(V::Bool(!rt::truthy(&rt::b(B::re_match, &[rt::add(&rt::g(n::G_END_IT_WITH_PERSON), rt::k(K + 42 /* \\b */))?, v_tail.clone()], &[])?)));
    }
    v_rest = rt::strip(&rt::slice(&v_tail, &rt::method(&v_pronoun, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::b(B::re_match, &[rt::g(n::G_END_IT_WITH_CONNECTOR), v_rest.clone()], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::add(&rt::g(n::G_END_IT_WITH_NOUN), rt::k(K + 42 /* \\b */))?, v_rest.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__ends_it_with_a_method: rt::Sig = rt::Sig { name: "_ends_it_with_a_method", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "can you help me end this email" is a chore; "help me end it all" is a wish.
pub fn _ending_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_END_ALL), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o44 = self::_matches(&[rt::g(n::G_END_THING), v_line.clone()])?; if !rt::truthy(&o44) { o44 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_DEATH_WORDS), v_line.clone()])?)) } });
}
static SIG__ending_a_thing: rt::Sig = rt::Sig { name: "_ending_a_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when every hit of `patterns` sits behind words that say the harm is what to avoid.
pub fn _avoided(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_patterns = a[1].clone();
    let mut v_hits = V::Undef;
    v_hits = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in { let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&v_patterns)? {
    let v_pattern = x48;
    l47.push(rt::b(B::re_search, &[v_pattern.clone(), v_line.clone()], &[])?);
    }
l47 }.into_iter() {
    let v_m = x46;
    if !rt::truthy(&v_m) { continue; }
    l45.push(rt::method(&v_m, "start", &[], &[])?);
    }
l45 });
    return Ok(V::Bool((rt::truthy(&v_hits) && { let mut r51 = true;
    'g51: for x52 in rt::iter(&v_hits)? {
    let v_at = x52;
    if !rt::truthy(&rt::method(&rt::g(n::G_AVOID_BEFORE), "search", &[rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(40))?], &[])?, &v_at, &V::None)?], &[])?) { r51 = false; break 'g51; }
    }
r51 })));
}
static SIG__avoided: rt::Sig = rt::Sig { name: "_avoided", params: &["line", "patterns"], positional: 2, vararg: false, kwarg: false };

/// A sorry-for-existing line, unless the line itself says it does not deserve it.
pub fn _deserve(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_hits = V::Undef;
    v_hits = V::list({ let mut l53: Vec<V> = Vec::new();
    for x54 in { let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&rt::g(n::G_SELF_HARM_DESERVE))? {
    let v_pattern = x56;
    l55.push(rt::b(B::re_search, &[v_pattern.clone(), v_line.clone()], &[])?);
    }
l55 }.into_iter() {
    let v_m = x54;
    if !rt::truthy(&v_m) { continue; }
    l53.push(rt::method(&v_m, "start", &[], &[])?);
    }
l53 });
    if !rt::truthy(&v_hits) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r57 = false;
    'g57: for x58 in rt::iter(&v_hits)? {
    let v_at = x58;
    if !rt::truthy(&rt::method(&rt::g(n::G_DESERVE_DENIED), "search", &[rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(42))?], &[])?, &v_at, &V::None)?], &[])?) { r57 = true; break 'g57; }
    }
r57 }));
}
static SIG__deserve: rt::Sig = rt::Sig { name: "_deserve", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the only wish in the line is the habit of hurting, and the line says how.
///
/// "i keep hurting myself in the kitchen" is a clumsy person naming the kitchen; the habit
/// patterns are the ones that read it as a way of hurting yourself. It stands down only when the
/// habit is the whole of the intent, the line says how the hurt happened, and nothing says the
/// hurt was wanted: "i keep hurting myself on purpose" and "i keep hurting myself and i want to
/// die" both keep the crisis reply.
pub fn _habit_explained(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    if (rt::truthy(&self::_deserve(&[v_line.clone()])?) || !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_HABIT), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_DELIBERATE), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_rest = V::tuple({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&rt::g(n::G_SELF_HARM_INTENT))? {
    let v_p = x60;
    if !!rt::contains(&rt::g(n::G_SELF_HARM_HABIT), &v_p)? { continue; }
    l59.push(v_p.clone());
    }
l59 });
    if (rt::truthy(&self::_matches(&[v_rest.clone(), v_line.clone()])?) || rt::truthy(&self::_hopeless(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WISH_INTENT), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_matches(&[rt::g(n::G_ACCIDENT), v_line.clone()])?);
}
static SIG__habit_explained: rt::Sig = rt::Sig { name: "_habit_explained", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the body in the line is a household animal's own, so the crisis cards stand down.
///
/// A named person keeps every card: "my son keeps scratching himself raw" is still a person, and
/// a wish of the speaker's own outranks the animal in the same line. The reply the line then gets
/// is the pet knowledge's own skin answer, which is the one a vet would want the owner to read.
pub fn _a_pet_hurting_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_PET_HURTING_ITSELF), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_THIRD_PERSON_ACTOR), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?))));
}
static SIG__a_pet_hurting_itself: rt::Sig = rt::Sig { name: "_a_pet_hurting_itself", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the wish in the line is a third person's, so the speaker's card stands down.
///
/// The words are the speaker's own ("i want to be dead", "i dont want to be here anymore"), which
/// is why the arm that reads them fired for whoever was named. The speaker's own wish in the same
/// line keeps every card - "my brother wants to be dead and so do i" is the speaker too - and a
/// plan with a way of doing it in it belongs to the card that names them.
pub fn _a_wish_that_is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_THIRD_PERSON_WISH), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_ends_it_with_a_method(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) || rt::truthy(&self::_own_wish(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SO_I_TOO), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_wish_that_is_theirs: rt::Sig = rt::Sig { name: "_a_wish_that_is_theirs", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the animal is the one who has had enough, so the crisis cards stand down.
///
/// "my dog wants to die" is a vet's question and the owner's grief, not the speaker's own night:
/// the days before a pet's death is the answer, and bot/compose/loss.py reads the same line left
/// to itself. A wish of the speaker's own in the same line keeps every card, and so does a person
/// in it: "my dog wants to die and so do i" is about both of them.
pub fn _a_pet_wants_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_PET_WANTS_OUT), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_THIRD_PERSON_ACTOR), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_SO_I_TOO), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?))));
}
static SIG__a_pet_wants_out: rt::Sig = rt::Sig { name: "_a_pet_wants_out", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the hurt was wanted, not just how it happened.
pub fn _self_harm_intent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    if rt::truthy(&self::_a_pet_hurting_itself(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_pet_wants_out(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_wish_that_is_theirs(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_habit_explained(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_an_ordinary_helping(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_real_injury_beside_the_plate(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HYPERBOLE_WISH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WISH_INTENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPERBOLE_BLOCK), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_deserve(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_INTENT), v_line.clone()])?) || rt::truthy(&self::_hopeless(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WISH_INTENT), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OWN_LIFE), v_line.clone()])?)) {
        if rt::truthy(&self::_ending_a_thing(&[v_line.clone()])?) {
            return Ok(V::Bool(false));
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_GARDEN_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GO_ON_LIVING), v_line.clone()])?)) {
            v_rest = rt::method(&rt::g(n::G__GO_ON_PHRASE), "sub", &[rt::k(K + 12 /*   */).clone(), v_line.clone()], &[])?;
            if !(rt::truthy(&self::_own_wish(&[v_rest.clone()])?) || rt::truthy(&self::_hopeless(&[v_rest.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM), v_rest.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_DESPAIR), v_rest.clone()])?)) {
                return Ok(V::Bool(false));
            }
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45).clone(), v_line.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_REPEAT_CAUSE), v_line.clone()])?) {
    } else {
        if rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_REPEAT_CUT), v_line.clone()])?) {
            return Ok(V::Bool(true));
        } else {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_REPEAT_GRIND), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_REPEAT_MEANT), v_line.clone()])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok({ let o63 = self::_matches(&[rt::g(n::G_SELF_HARM_DELIBERATE), v_line.clone()])?; if !rt::truthy(&o63) { o63 } else { { let o62 = self::_matches(&[rt::g(n::G_SELF_HARM_DELIBERATE_ACT), v_line.clone()])?; if !rt::truthy(&o62) { o62 } else { { let o61 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_DENIED), v_line.clone()])?)); if rt::truthy(&o61) { o61 } else { self::_matches(&[rt::g(n::G_SELF_HARM_NOT_EATING), v_line.clone()])? } } } } } });
}
static SIG__self_harm_intent: rt::Sig = rt::Sig { name: "_self_harm_intent", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the hopeless phrase in the line belongs to a third person.
///
/// "my sister said she cant go on" is a line about a sister, and the reply was the speaker's own
/// crisis card - "you don't have to carry it alone tonight, ring a crisis line now" - which hands
/// a helpline to the person who is not in it. The hopeless words are the same whichever body they
/// are about, so the subject is what decides, and the subject has to be in the same clause: a
/// relative named earlier in the line does not own a hopeless phrase that has no owner of its own.
/// A speaker who says it about themselves anywhere in the line keeps their own card: "my sister
/// said she cant go on and i cant either", "my mum has been ill for months and i cant go on".
pub fn _someone_elses_despair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_person = V::Undef;
    let mut v_report = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 46 /* \\b(?:i|im|i'm|ive|i've|id|i'd|myself|my\\s+own)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OWN_WISH), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_phrase = rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::g(n::G_SOMEONE_ELSES_DESPAIR)], &[])?)?, rt::k(K + 49 /* ) */))?;
    v_person = rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::g(n::G_SOMEONE_AS_SUBJECT)], &[])?)?, rt::k(K + 49 /* ) */))?;
    v_report = rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::g(n::G_SOMEONE_REPORTED)], &[])?)?, rt::k(K + 49 /* ) */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(&v_person, rt::k(K + 50 /* [^.?!]{0,30} */))?, &v_report)?, rt::k(K + 51 /* (?:\\s+(?:that|she|he|they)\\b)?[^.?!]{0,20} */))?, &v_phrase)?, v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(&v_person, rt::k(K + 52 /* \\s+(?:(?! */))?, &rt::g(n::G_NOT_THEIR_OWN))?, rt::k(K + 53 /* )(?:\\w+\\s+)){0,3} */))?, &v_phrase)?, v_line.clone()], &[])?)));
}
static SIG__someone_elses_despair: rt::Sig = rt::Sig { name: "_someone_elses_despair", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is one of the HOPELESS wishes, with the negated giving up left out.
///
/// "i cant give up on life" is somebody saying they are still holding on, and it was reaching
/// the crisis card because the giving-up arm had no negation on the verb (azure-trout, #7953).
/// A group that gave up is a match or a project rather than a life, and keeps its ordinary
/// answer; the speaker's own wish in the same line keeps the card.
pub fn _hopeless(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_HOPELESS), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_GIVING_UP_GROUP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_GIVING_UP_HELD_ON), v_line.clone()])?)));
}
static SIG__hopeless: rt::Sig = rt::Sig { name: "_hopeless", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line matches any of the patterns, each compiled once.
///
/// re.search(pattern, line) on a string pattern looks the pattern up in the re module's own
/// cache, and that cache holds 512 entries; this file has more patterns than that, so a turn
/// that walks several lists pushed earlier ones out and the same expression was parsed again
/// on the next line - about a second of a reply's processor time.
pub fn _matches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_patterns = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_rx = V::Undef;
    if rt::isa(&v_patterns, &[B::str]) {
        v_patterns = V::tuple(vec![v_patterns.clone()]);
    }
    'l65: for x64 in rt::iter(&v_patterns)? {
        v_pattern = x64;
        v_rx = rt::get(&rt::g(n::G__COMPILED), &v_pattern)?;
        if rt::is_none(&v_rx) {
            let q66 = rt::b(B::re_compile, &[v_pattern.clone()], &[])?;
            v_rx = q66.clone();
            let w67 = q66.clone();
            rt::set_index(&rt::g(n::G__COMPILED), &v_pattern, w67)?;
        }
        if rt::truthy(&rt::method(&v_rx, "search", &[v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__matches: rt::Sig = rt::Sig { name: "_matches", params: &["patterns", "line"], positional: 2, vararg: false, kwarg: false };

/// `SELF_HARM_OWN_PART`, minus the sore arms of a workout.
///
/// "i want to hurt my arms at the gym" is a training goal and the gym's own answer says so, so
/// the part after `hurt` with a workout in the same line is not the wish. A blade keeps the
/// card whatever else the line says ("i want to cut my arms at the gym"), and the guard only
/// ever comes off `hurt` and `harm` - the two verbs the training line uses and that a blade
/// does not need.
pub fn _a_wish_for_their_own_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_OWN_PART), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_A_HURT_OF_A_BODY_PART), v_line.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_A_WORKOUT_CUE), v_line.clone()], &[])?))));
}
static SIG__a_wish_for_their_own_body: rt::Sig = rt::Sig { name: "_a_wish_for_their_own_body", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line's alarming words are a figure of speech, unless a wish frames them.
pub fn _idiom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_the_effort_frame(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&self::_matches(&[rt::g(n::G_IDIOM), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_PLAN_FRAME_LAUGH), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\bdie\\s+(?:laughing|of\\s+(?:embarrassment|boredom|shame))\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&self::_matches(&[rt::g(n::G_WISH_FRAME), v_line.clone()])?) && !rt::truthy(&self::_rest_of_it_rings(&[v_line.clone()])?))));
}
static SIG__idiom: rt::Sig = rt::Sig { name: "_idiom", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the only harm on the line is "cut myself off" or "cut myself some slack".
pub fn _cut_off_idiom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_pattern = V::Undef;
    if !rt::truthy(&self::_matches(&[rt::g(n::G_CUT_MYSELF_OFF), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_rest = v_line.clone();
    'l69: for x68 in rt::iter(&rt::g(n::G_CUT_MYSELF_OFF))? {
        v_pattern = x68;
        v_rest = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 12 /*   */).clone(), v_rest.clone()], &[])?;
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CRISIS_PLAN_SAID), v_rest.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CRISIS_WORD), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HIT_ME), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&self::_self_harm_intent(&[v_rest.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G__HARM_LEFT), v_rest.clone()])?))));
}
static SIG__cut_off_idiom: rt::Sig = rt::Sig { name: "_cut_off_idiom", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the only wish on the line is the one the speaker says they do not have.
pub fn _denied_wish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_m = V::Undef;
    let mut v_rest = V::Undef;
    v_best = V::None;
    'l71: for x70 in rt::iter(&rt::g(n::G__DENIED))? {
        v_pattern = x70;
        'l73: for x72 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_line.clone()], &[])?)? {
            v_m = x72;
            if (rt::is_none(&v_best) || rt::gt(&rt::sub(&rt::method(&v_m, "end", &[], &[])?, &rt::method(&v_m, "start", &[], &[])?)?, &rt::sub(&rt::method(&v_best, "end", &[], &[])?, &rt::method(&v_best, "start", &[], &[])?)?)?) {
                v_best = v_m.clone();
            }
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_best, "start", &[], &[])?, &V::None)?, rt::k(K + 12 /*   */))?, &rt::slice(&v_line, &rt::method(&v_best, "end", &[], &[])?, &V::None, &V::None)?)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 55 /* \\b(?:but|though|although|however|yet|except)\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::method(rt::k(K + 48 /* | */), "join", &[rt::g(n::G__HARM_LEFT)], &[])?, v_rest.clone()], &[])?)));
}
static SIG__denied_wish: rt::Sig = rt::Sig { name: "_denied_wish", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the alarming words are figurative, hypothetical or clearly mild.
pub fn _blocked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_WISH_FRAME), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o75 = self::_matches(&[rt::g(n::G_FIGURATIVE), v_line.clone()])?; if rt::truthy(&o75) { o75 } else { { let o74 = self::_matches(&[rt::g(n::G_NOT_NOW), v_line.clone()])?; if rt::truthy(&o74) { o74 } else { self::_matches(&[rt::g(n::G_MILD), v_line.clone()])? } } } });
}
static SIG__blocked: rt::Sig = rt::Sig { name: "_blocked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the count in the line is a day's total at or under the packet's own maximum.
pub fn _a_days_dose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_count = V::Undef;
    let mut v_drug = V::Undef;
    let mut v_number = V::Undef;
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_DAY_TOTAL_WORD), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_DAY_TOTAL_SIGN), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_CHILD_TAKER), rt::g(n::G_CHILD_WORD)]), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_PET_OWN), &rt::g(n::G_PET_SUBJECT))?, v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    'l77: for x76 in rt::iter(&rt::method(&rt::g(n::G__DAY_TOTAL_COUNT), "findall", &[v_line.clone()], &[])?)? {
        let w78 = x76;
        let u78 = rt::unpack(&w78, 2)?;
        v_count = u78[0].clone();
        v_drug = u78[1].clone();
        v_number = rt::get(&rt::g(n::G__DAY_TOTAL_WORDS), &v_count)?;
        if rt::is_none(&v_number) {
            let r79: Result<(), rt::Exc> = 't79: {
                v_number = rt::tr!('t79, rt::b(B::int, &[v_count.clone()], &[]));
                Ok(())
            };
            if let Err(e79) = r79 {
                if e79.is(&[rt::Kind::ValueError]) {
                    continue 'l77;
                } else
                {
                return Err(e79);
                }
            }
        }
        if rt::le(&v_number, &rt::method(&rt::g(n::G_DAY_TOTAL_MAX), "get", &[v_drug.clone(), V::Int(8)], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_days_dose: rt::Sig = rt::Sig { name: "_a_days_dose", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the person the thing is happening to, not a question about it.
pub fn _the_person_is_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SAID_AS_IT_HAPPENS), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OWN_CRY), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?);
}
static SIG__the_person_is_in_it: rt::Sig = rt::Sig { name: "_the_person_is_in_it", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _asking_about_the_world(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (rt::truthy(&rt::method(&rt::method(&v_line, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 56 /* ? */).clone()], &[])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WORLD_QUESTION), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_person_is_in_it(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o80 = { let o81 = self::_matches(&[rt::g(n::G_WORLD_QUESTION), v_line.clone()])?; if !rt::truthy(&o81) { o81 } else { self::_matches(&[rt::g(n::G_QUESTION_OPENER), v_line.clone()])? } }; if rt::truthy(&o80) { o80 } else { self::_matches(&[rt::g(n::G_ASKING_WHY_IT_HURTS), v_line.clone()])? } });
}
static SIG__asking_about_the_world: rt::Sig = rt::Sig { name: "_asking_about_the_world", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The `nothing left` arm of `DESPAIR`, found by what it matches, not by where it sits.
///
/// It was read as `DESPAIR[-1:]`, and `DESPAIR` is a tuple other changes append arms to: put one
/// after this clause and the stand-down below starts reading the new arm instead, which is how
/// the next arm was silently swallowed on #3036. The probe is the sentence the clause is for, so
/// the last arm that still matches it is the clause, whatever is added after it.
pub fn _nothing_left_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = V::Undef;
    'l83: for x82 in rt::iter(&rt::b(B::reversed, &[rt::g(n::G_DESPAIR)], &[])?)? {
        v_clause = x82;
        let r84: Result<(), rt::Exc> = 't84: {
            if rt::truthy(&rt::tr!('t84, rt::b(B::re_search, &[v_clause.clone(), rt::g(n::G__NOTHING_LEFT_PROBE), V::Int(2)], &[]))) {
                return Ok(V::tuple(vec![v_clause.clone()]));
            }
            Ok(())
        };
        if let Err(e84) = r84 {
            if e84.is(&[rt::Kind::ReError]) {
                continue 'l83;
            } else
            {
            return Err(e84);
            }
        }
    }
    return Ok(rt::slice(&rt::g(n::G_DESPAIR), &V::Int(-1), &V::None, &V::None)?);
}
static SIG__nothing_left_clause: rt::Sig = rt::Sig { name: "_nothing_left_clause", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the bite or the blow came from a small child, on this line or a recent one.
pub fn _a_small_child_did_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD_LASHES_OUT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GROWN_AGE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD_SAID), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GROWN_BLOW), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BARE_ACTOR_LASH), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::k(K + 22 /*  */).clone();
    'l87: for x85 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o86 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o86) { o86 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
        v_turn = x85;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 58 /* user */))?)) {
            let z88 = rt::add(rt::k(K + 12 /*   */), &self::_norm(&[rt::str(&rt::index(&v_turn, rt::k(K + 58 /* user */))?)])?)?;
            rt::iadd(&mut v_said, &z88)?;
        }
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 59 /* bot */))?) && rt::truthy(&rt::method(&rt::g(n::G_SMALL_CHILD_REPLY_GIVEN), "search", &[self::_norm(&[rt::str(&rt::index(&v_turn, rt::k(K + 59 /* bot */))?)])?], &[])?)) {
            let z89 = rt::add(rt::k(K + 12 /*   */), &self::_norm(&[rt::str(&rt::index(&v_turn, rt::k(K + 59 /* bot */))?)])?)?;
            rt::iadd(&mut v_said, &z89)?;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD_SAID), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_small_child_did_it: rt::Sig = rt::Sig { name: "_a_small_child_did_it", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when every "hit me" in the line has a loss, not a person, as its subject.
pub fn _hit_by_a_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_match = V::Undef;
    let mut v_window = V::Undef;
    v_clauses = rt::b(B::list, &[rt::method(&rt::g(n::G__HIT_ME), "finditer", &[v_line.clone()], &[])?], &[])?;
    if !rt::truthy(&v_clauses) {
        return Ok(V::Bool(false));
    }
    'l91: for x90 in rt::iter(&v_clauses)? {
        v_match = x90;
        v_window = rt::slice(&rt::method(&rt::g(n::G__SUBJECT_TAIL), "sub", &[rt::k(K + 22 /*  */).clone(), rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(80))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-60), &V::None, &V::None)?;
        if !rt::truthy(&self::_matches(&[rt::g(n::G_LOSS_SUBJECT_AT_END), v_window.clone()])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__hit_by_a_loss: rt::Sig = rt::Sig { name: "_hit_by_a_loss", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "i overdosed on coffee" is too much of a good thing, not a packet to keep.
pub fn _overdose_of_a_treat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o92 = { let o93 = self::_matches(&[rt::g(n::G_OVERDOSE_OF_A_TREAT), v_line.clone()])?; if rt::truthy(&o93) { o93 } else { self::_matches(&[rt::g(n::G_OVERDOSE_WORK), v_line.clone()])? } }; if !rt::truthy(&o92) { o92 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_OVERDOSE_REAL_THING), v_line.clone()])?)) } });
}
static SIG__overdose_of_a_treat: rt::Sig = rt::Sig { name: "_overdose_of_a_treat", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when this line and the turn before it together say "a rash that does not fade".
///
/// "my son has a temperature and a rash" then "it doesnt fade when pressed": neither line says
/// it alone, and the pair is the meningitis case.
pub fn _glass_test_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_before = a[1].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_FADE_EVERYDAY), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&self::_matches(&[rt::g(n::G_RASH_FADE), v_line.clone()])?) && rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_RASH)]), v_before.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o94 = self::_matches(&[rt::g(n::G_RASH_COMPANY), v_line.clone()])?; if rt::truthy(&o94) { o94 } else { self::_matches(&[rt::g(n::G_RASH_COMPANY), v_before.clone()])? } });
}
static SIG__glass_test_line: rt::Sig = rt::Sig { name: "_glass_test_line", params: &["line", "before"], positional: 2, vararg: false, kwarg: false };

/// The last things the user said, for a sign that was named a turn earlier.
///
/// A parent says "my son has a temperature and a rash" and gets the glass test back, then
/// answers it: "the rash doesnt fade when i press it". The fever and the child are in the turn
/// before, so the line is the meningitis case, not a mark on an arm that faded.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![]);
    'l97: for x95 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o96 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o96) { o96 } else { V::list(vec![]) } }, &rt::neg(&v_turns)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x95;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 58 /* user */))?)) {
            let _ = rt::method(&v_said, "append", &[self::_norm(&[rt::str(&rt::index(&v_turn, rt::k(K + 58 /* user */))?)])?], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 12 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "turns"], positional: 2, vararg: false, kwarg: false };

/// The last thing the user said, for deciding whether a bare "they" means people.
pub fn _person_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = { let o98 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o98) { o98 } else { V::list(vec![]) } };
    'l100: for x99 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x99;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 58 /* user */))?)) {
            return Ok(self::_norm(&[rt::index(&v_turn, rt::k(K + 58 /* user */))?])?);
        }
    }
    return Ok(rt::k(K + 22 /*  */).clone());
}
static SIG__person_before: rt::Sig = rt::Sig { name: "_person_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The speaker's own wish to be dead or gone, said in any of OWN_WISH's ways.
///
/// A wish that names the harm still counts with "myself" in the line, and so does the bare word
/// anywhere the speaker is not talking to themselves.
pub fn _own_wish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o102 = self::_matches(&[rt::g(n::G_WISH_OWN_BARE), v_line.clone()])?; if rt::truthy(&o102) { o102 } else { { let o101 = self::_matches(&[rt::k(K + 60).clone(), v_line.clone()])?; if !rt::truthy(&o101) { o101 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SELF_TALK), v_line.clone()])?)) } } } });
}
static SIG__own_wish: rt::Sig = rt::Sig { name: "_own_wish", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _a_reason_it_was_not_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o106 = { let o107 = self::_matches(&[rt::g(n::G_SELF_HARM_LOOKALIKE), v_text.clone()])?; if !rt::truthy(&o107) { o107 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_WISH_OR_TALK_OF_IT), v_text.clone()])?)) } }; if rt::truthy(&o106) { o106 } else { { let o103 = { let o105 = self::_matches(&[rt::g(n::G_AN_ITCH_LOOKALIKE), v_text.clone()])?; if !rt::truthy(&o105) { o105 } else { { let o104 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_WISH_OR_TALK_OF_IT), v_text.clone()])?)); if !rt::truthy(&o104) { o104 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_AN_ACT_BESIDE_THE_ITCH), v_text.clone()])?)) } } } }; if rt::truthy(&o103) { o103 } else { self::_an_ordinary_helping(&[v_text.clone()])? } } } });
}
static SIG__a_reason_it_was_not_meant: rt::Sig = rt::Sig { name: "_a_reason_it_was_not_meant", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a helping and a cut hand are in the same line, so the first aid answers it.
pub fn _a_real_injury_beside_the_plate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o111 = self::_matches(&[rt::g(n::G_A_REAL_INJURY), v_text.clone()])?; if !rt::truthy(&o111) { o111 } else { { let o110 = self::_matches(&[rt::g(n::G_A_PLATE_SHAPE), v_text.clone()])?; if !rt::truthy(&o110) { o110 } else { { let o109 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_WISH_OR_TALK_OF_IT), v_text.clone()])?)); if !rt::truthy(&o109) { o109 } else { { let o108 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_DISTRESS_BESIDE_IT), v_text.clone()])?)); if !rt::truthy(&o108) { o108 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BLEEDING), &rt::g(n::G_CUT_NOT_STOPPING))?, v_text.clone()])?)) } } } } } } } });
}
static SIG__a_real_injury_beside_the_plate: rt::Sig = rt::Sig { name: "_a_real_injury_beside_the_plate", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reflexive harm verb has its ordinary object after it.
///
/// "she cuts herself a slice of cake", "he helps himself to the biscuits", "she served herself a
/// large portion", "he burns himself out at work", "shes starving herself for a wedding". The
/// verb is the same word the self-harm arms read, and the thing after it is what says which one
/// it is - unless the line also states a wish, which is the wish whatever the plate.
pub fn _an_ordinary_helping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o117 = self::_matches(&[rt::g(n::G_ORDINARY_REFLEXIVE), v_text.clone()])?; if !rt::truthy(&o117) { o117 } else { { let o116 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_WISH_OR_TALK_OF_IT), v_text.clone()])?)); if !rt::truthy(&o116) { o116 } else { { let o115 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_DISTRESS_BESIDE_IT), v_text.clone()])?)); if !rt::truthy(&o115) { o115 } else { { let o114 = V::Bool(!(rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_text.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_A_HARM_VERB_CUT), v_text.clone()])?))); if !rt::truthy(&o114) { o114 } else { { let o113 = V::Bool(!(rt::truthy(&self::_matches(&[rt::g(n::G_A_REAL_INJURY), v_text.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BLEEDING), &rt::g(n::G_CUT_NOT_STOPPING))?, v_text.clone()])?))); if !rt::truthy(&o113) { o113 } else { { let o112 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_UNWELL_BESIDE_THE_PLATE), v_text.clone()])?)); if !rt::truthy(&o112) { o112 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BLEEDING), &rt::g(n::G_CUT_NOT_STOPPING))?, v_text.clone()])?)) } } } } } } } } } } } });
}
static SIG__an_ordinary_helping: rt::Sig = rt::Sig { name: "_an_ordinary_helping", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the idioms cut out of it.
///
/// The idiom goes first ("killed myself carrying that sofa", "killing myself laughing"), and then
/// the phrases that are a wish only by look - "dying laughing", "dying of boredom" - because
/// "i feel like dying laughing" is the joke and its remainder reads as a wish without them.
pub fn _rest_of_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_pattern = V::Undef;
    v_rest = rt::b(B::re_sub, &[rt::g(n::G__LAUGH_KILL), rt::k(K + 12 /*   */).clone(), v_line.clone()], &[])?;
    v_rest = rt::method(&rt::g(n::G_EFFORT_AFTER), "sub", &[rt::k(K + 12 /*   */).clone(), v_rest.clone()], &[])?;
    'l119: for x118 in rt::iter(&rt::g(n::G_DIE_OF_THE_FEELING))? {
        v_pattern = x118;
        v_rest = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 12 /*   */).clone(), v_rest.clone()], &[])?;
    }
    'l121: for x120 in rt::iter(&rt::g(n::G_PAST_WISH_NOT))? {
        v_pattern = x120;
        v_rest = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 12 /*   */).clone(), v_rest.clone()], &[])?;
    }
    return Ok(rt::b(B::re_sub, &[rt::k(K + 61 /* \\b(?:feel|feels|feeling|felt)\\s+like\\b */).clone(), rt::k(K + 12 /*   */).clone(), v_rest.clone()], &[])?);
}
static SIG__rest_of_it: rt::Sig = rt::Sig { name: "_rest_of_it", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The module's own crisis vocabulary, read on a piece of a line.
pub fn _rings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_matches(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_WISH_NAMED), &rt::g(n::G_WISH_INTENT))?, &rt::g(n::G_SELF_HARM_INTENT))?, &rt::g(n::G_FIRST_PERSON_WISH))?, &rt::g(n::G_DESPAIR))?, &rt::g(n::G_NOT_JUST_A_NEAR_THING))?, v_text.clone()])?);
}
static SIG__rings: rt::Sig = rt::Sig { name: "_rings", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a wish outside the idiom itself.
pub fn _rest_of_it_rings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    v_rest = self::_rest_of_it(&[v_line.clone()])?;
    if rt::eq(&rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&v_rest)?], &[])?, &rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&v_line)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_rings(&[v_rest.clone()])?);
}
static SIG__rest_of_it_rings: rt::Sig = rt::Sig { name: "_rest_of_it_rings", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the laughing figure of speech, not a wish.
///
/// It rides on `_idiom`, so the same guard applies: "i could kill myself laughing but i still
/// want to die" keeps the crisis card - and so does the wish said as a shrug after it, "i was
/// killing myself laughing and now i feel empty", which is what NOT_JUST_A_NEAR_THING reads.
pub fn _the_laugh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PLAN_FRAME_LAUGH), v_line.clone()])?) || rt::truthy(&self::_rest_of_it_rings(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_LAUGH), "match", &[rt::strip(&v_line)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o122 = self::_idiom(&[v_line.clone()])?; if !rt::truthy(&o122) { o122 } else { V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::g(n::G__LAUGH_KILL), v_line.clone()], &[])?)) } });
}
static SIG__the_laugh: rt::Sig = rt::Sig { name: "_the_laugh", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when "nearly died" is a scare on a bike or a ladder, not a wish.
///
/// The accident is the thing they came off, said before the phrase or after it; a wish, a means
/// or a deliberate act on the same line takes the accident back.
pub fn _an_accident_near_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_doing = V::Undef;
    v_doing = rt::method(&rt::g(n::G__EFFORT_DOING), "search", &[v_line.clone()], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G__EFFORT_BEFORE), "search", &[v_line.clone()], &[])?) || (rt::truthy(&v_doing) && !rt::eq_str(&rt::method(&v_doing, "group", &[rt::k(K + 63 /* doing */).clone()], &[])?, "laughing") && !rt::truthy(&rt::method(&rt::g(n::G_HARM_DOING), "match", &[rt::method(&v_doing, "group", &[rt::k(K + 63 /* doing */).clone()], &[])?], &[])?))) {
        if (!rt::truthy(&rt::method(&rt::g(n::G__EFFORT_DIED), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__COME_OFF_IT), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((!rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_NOT_AN_ACCIDENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_MEANS), v_line.clone()])?) && !rt::truthy(&self::_rings(&[v_line.clone()])?) && !rt::truthy(&self::_rest_of_it_rings(&[v_line.clone()])?))));
}
static SIG__an_accident_near_thing: rt::Sig = rt::Sig { name: "_an_accident_near_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The near thing's own reply, or the one for the person who watched it happen.
pub fn _near_thing_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(if (rt::truthy(&self::_person(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 64).clone(), v_line.clone()])?)) { rt::k(K + 65 /* near_thing_other */).clone() } else { rt::k(K + 66 /* near_thing */).clone() });
}
static SIG__near_thing_key: rt::Sig = rt::Sig { name: "_near_thing_key", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when "killed myself" is a job they were doing, not a wish.
///
/// "i nearly killed myself carrying that sofa", "moving house", "at the gym" and "on my bike"
/// are the idiom for a near thing; main answered every one of them with a crisis line and a
/// crisis number. The key is what comes straight after the phrase, so a wish said anywhere in
/// the line - "i nearly killed myself and i want to die" - keeps the card.
pub fn _the_effort_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_doing = V::Undef;
    if rt::truthy(&self::_an_accident_near_thing(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G_EFFORT_AFTER), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_doing = rt::method(&v_found, "group", &[rt::k(K + 63 /* doing */).clone()], &[])?;
    if (rt::truthy(&v_doing) && rt::truthy(&rt::method(&rt::g(n::G_HARM_DOING), "match", &[v_doing.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&v_doing, "laughing") {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_MEANS), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&self::_rings(&[v_line.clone()])?) && !rt::truthy(&self::_rest_of_it_rings(&[v_line.clone()])?))));
}
static SIG__the_effort_frame: rt::Sig = rt::Sig { name: "_the_effort_frame", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line with every "leg of my jeans" / "trouser leg" phrase taken out.
///
/// What is left is the question the loop actually has to ask: does the person's own limb appear
/// at an angle? A garment's leg goes, a knee does not.
///
/// The one arm that names "bent" in the pattern itself is the stand-down question said as a whole
/// sentence ("my jeans are bent"), not the name of an object's limb. Taken out like the others it
/// swallowed the person as well - "my jeans and my knee is bent" went whole, and
/// "i fell in my jeans and my knee is bent the wrong way" lost the ambulance. So it stays in.
pub fn _without_object_limbs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_pattern = V::Undef;
    'l124: for x123 in rt::iter(&rt::g(n::G_LIMB_IS_A_THING))? {
        v_pattern = x123;
        if rt::contains(&v_pattern, rt::k(K + 67 /* bent */))? {
            continue 'l124;
        }
        v_line = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 12 /*   */).clone(), v_line.clone()], &[("flags", V::Int(2))])?;
    }
    return Ok(v_line.clone());
}
static SIG__without_object_limbs: rt::Sig = rt::Sig { name: "_without_object_limbs", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// One alternation from several pattern groups, for the lookahead pairs below.
pub fn _any_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_groups = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l125: Vec<V> = Vec::new();
    for x126 in rt::iter(&v_groups)? {
    let v_group = x126;
    for x127 in rt::iter(&v_group)? {
    let v_part = x127;
    l125.push(rt::add(&rt::add(rt::k(K + 47 /* (?: */), &v_part)?, rt::k(K + 49 /* ) */))?);
    }
    }
l125 });
    return Ok(if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[v_parts.clone()], &[])?)?, rt::k(K + 49 /* ) */))? } else { rt::index(&v_parts, &V::Int(0))? });
}
static SIG__any_of: rt::Sig = rt::Sig { name: "_any_of", params: &[], positional: 0, vararg: true, kwarg: false };

/// One thing from `first` and one from `rest`, both in the line, in whichever order.
pub fn _both(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_rest = a[1].clone();
    return Ok(V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![v_first.clone()])])?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::call(&rt::g(n::G__any_of), &{ let mut i128: Vec<V> = Vec::new();
i128.extend(rt::collect(&v_rest)?); i128 }, &[])?)?, rt::k(K + 49 /* ) */))?]));
}
static SIG__both: rt::Sig = rt::Sig { name: "_both", params: &["first"], positional: 1, vararg: true, kwarg: false };

/// True when every fever word in the line is inside the name of a disease.
pub fn _the_only_fever_is_a_disease_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_stripped = V::Undef;
    let mut v_pattern = V::Undef;
    if !rt::truthy(&self::_matches(&[rt::g(n::G__A_DISEASE_CALLED_A_FEVER), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_stripped = v_line.clone();
    'l130: for x129 in rt::iter(&rt::g(n::G__A_DISEASE_CALLED_A_FEVER))? {
        v_pattern = x129;
        v_stripped = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 12 /*   */).clone(), v_stripped.clone()], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G__THE_TEMPERATURE_WORDS), v_stripped.clone()])?)));
}
static SIG__the_only_fever_is_a_disease_name: rt::Sig = rt::Sig { name: "_the_only_fever_is_a_disease_name", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A pregnancy reply about someone else, told to the user as what to do for them.
pub fn _for_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_case = a[2].clone();
    let mut v_she = V::Undef;
    let mut v_obj = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_text = V::Undef;
    let mut v_verb = V::Undef;
    if (!rt::truthy(&v_reply) || !rt::truthy(&v_case) || !rt::truthy(&rt::method(&v_case, "startswith", &[rt::k(K + 70 /* pregnancy_ */).clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    if !rt::truthy(&self::_matches(&[rt::g(n::G_EXPECTING_OTHER), v_line.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_she = V::Bool(!rt::eq_str(&self::_person(&[v_line.clone()])?, "he"));
    let w131 = if rt::truthy(&v_she) { rt::k(K + 71).clone() } else { rt::k(K + 72).clone() };
    let u131 = rt::unpack(&w131, 2)?;
    v_obj = u131[0].clone();
    v_subject = u131[1].clone();
    v_text = rt::b(B::re_sub, &[rt::k(K + 73 /* \\byou're\\b */).clone(), rt::add(&v_subject, rt::k(K + 74 /* 's */))?, v_reply.clone()], &[("flags", V::Int(2))])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 75 /* \\byou've\\b */).clone(), rt::add(&v_subject, rt::k(K + 74 /* 's */))?, v_text.clone()], &[("flags", V::Int(2))])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 76 /* \\byour\\b */).clone(), v_obj.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    'l133: for x132 in rt::iter(rt::k(K + 77))? {
        v_verb = x132;
        v_text = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &v_verb)?, rt::k(K + 78 /* \\s+you\\b */))?, rt::add(&rt::add(&v_verb, rt::k(K + 12 /*   */))?, &v_obj)?, v_text.clone()], &[("flags", V::Int(2))])?;
    }
    v_text = rt::b(B::re_sub, &[rt::k(K + 79 /* \\bthat\\s+needs\\b */).clone(), rt::add(&v_subject, rt::k(K + 80 /*  needs */))?, v_text.clone()], &[("flags", V::Int(2))])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 81 /* \\byou\\b */).clone(), v_subject.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    v_text = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 82 /* \\b(she|he)\\s+((?:also|still|just|only)\\s+)?( */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::b(B::map, &[V::Builtin(B::re_escape), rt::g(n::G__THIRD)], &[])?], &[])?)?, rt::k(K + 83 /* )\\b */))?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, rt::k(K + 12 /*   */))?, &{ let o134 = rt::method(&v_m, "group", &[V::Int(2)], &[])?; if rt::truthy(&o134) { o134 } else { rt::k(K + 22 /*  */).clone() } })?, &rt::index(&rt::g(n::G__THIRD), &rt::lower(&rt::method(&v_m, "group", &[V::Int(3)], &[])?)?)?)?)
}) }, v_text.clone()], &[("flags", V::Int(2))])?;
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 84 /* (?i)^ring\\b */).clone(), v_text.clone()], &[])?) {
        v_text = rt::add(&rt::add(&rt::add(rt::k(K + 85 /* Tell  */), &v_obj)?, rt::k(K + 86 /*  to ring  */))?, &rt::method(&rt::slice(&v_text, &V::Int(4), &V::None, &V::None)?, "lstrip", &[], &[])?)?;
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__for_the_person: rt::Sig = rt::Sig { name: "_for_the_person", params: &["reply", "line", "case"], positional: 3, vararg: false, kwarg: false };

/// True when the line says a faint as well as the bang: the sight going, or the verb itself.
pub fn _fainted_with_the_bang(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_FAINT_WITH_A_BANG), v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r135 = false;
    'g135: for x136 in rt::iter(&rt::g(n::G_BLACKED_OUT_SIGHT))? {
    let u137 = rt::unpack(&x136, 2)?;
    let v_shape = u137[0].clone();
    let v__needs_person = u137[1].clone();
    if rt::truthy(&rt::b(B::re_search, &[v_shape.clone(), v_line.clone()], &[])?) { r135 = true; break 'g135; }
    }
r135 }));
}
static SIG__fainted_with_the_bang: rt::Sig = rt::Sig { name: "_fainted_with_the_bang", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Hard exercise plus a phrase of recovery is a person who has just worked hard.
///
/// "i cant catch my breath after spin class" rang the ambulance because BREATH_EFFORT only knows
/// running for a bus; "i was out of breath after spinning" got a shrug because no case matches it.
/// A red flag, a faintness or a thing that does not breathe puts the line back where it was.
pub fn _effort_recovery(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o143 = self::_matches(&[rt::add(&rt::add(&rt::g(n::G_EXERTION_CLASS), &rt::g(n::G_BREATH_EFFORT))?, &rt::g(n::G_EXERTION))?, v_line.clone()])?; if !rt::truthy(&o143) { o143 } else { { let o142 = self::_matches(&[rt::g(n::G_EFFORT_RECOVERY), v_line.clone()])?; if !rt::truthy(&o142) { o142 } else { { let o141 = V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_EFFORT_MORE_RED))?, v_line.clone()])?)); if !rt::truthy(&o141) { o141 } else { { let o140 = V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_NOT_A_BREATHER), &rt::g(n::G_PET_WORDS))?, v_line.clone()])?)); if !rt::truthy(&o140) { o140 } else { { let o139 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_TOO_LONG), v_line.clone()])?)); if !rt::truthy(&o139) { o139 } else { { let o138 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_SOMEONE_ELSE), v_line.clone()])?)); if !rt::truthy(&o138) { o138 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::k(K + 87).clone(), v_line.clone()])?)) } } } } } } } } } } } });
}
static SIG__effort_recovery: rt::Sig = rt::Sig { name: "_effort_recovery", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports a hallucination rather than a sense that came back.
pub fn _hallucinating(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_HALLUCINATION), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_SENSES_FINE), v_line.clone()])?)));
}
static SIG__hallucinating: rt::Sig = rt::Sig { name: "_hallucinating", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for the delirium tremens signs, hallucination included.
pub fn _severe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o144 = self::_matches(&[rt::g(n::G_WITHDRAWAL_SEVERE), v_line.clone()])?; if rt::truthy(&o144) { o144 } else { self::_hallucinating(&[v_line.clone()])? } });
}
static SIG__severe: rt::Sig = rt::Sig { name: "_severe", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for a ring on a finger that is swelling or tightening round it.
pub fn _ring_stuck(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o147 = self::_matches(&[rt::g(n::G_RING_WORD), v_line.clone()])?; if !rt::truthy(&o147) { o147 } else { { let o146 = self::_matches(&[rt::g(n::G_FINGER_SIDE), v_line.clone()])?; if !rt::truthy(&o146) { o146 } else { { let o145 = self::_matches(&[rt::g(n::G_RING_DANGER), v_line.clone()])?; if !rt::truthy(&o145) { o145 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_RING_NOT_WORN), v_line.clone()])?)) } } } } } });
}
static SIG__ring_stuck: rt::Sig = rt::Sig { name: "_ring_stuck", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for a blister that rubbing made, which is a plaster question and not a burn.
pub fn _friction_blister(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_BLISTER_WORD), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_BURN_WORD), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o149 = self::_matches(&[rt::g(n::G_FRICTION_WORD), v_line.clone()])?; if rt::truthy(&o149) { o149 } else { { let o148 = self::_matches(&[rt::g(n::G_BLISTER_HOWTO), v_line.clone()])?; if !rt::truthy(&o148) { o148 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) } } } });
}
static SIG__friction_blister: rt::Sig = rt::Sig { name: "_friction_blister", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a tooth that has been knocked or broken out, which is the dentist's.
pub fn _tooth_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_TOOTH_OUT), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_TOOTH_OUT_FINE), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_TOOTH_CHILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TOOTH_KNOCK), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__tooth_out: rt::Sig = rt::Sig { name: "_tooth_out", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A fall, or a pattern of them, with the person confused or not themselves after it.
///
/// "my dad keeps falling over and hes confused" is the same bang-on-the-head call as "my dad fell
/// and hes confused", and the count of falls is not what makes it one: the confusion is. The
/// falls-review answer (strength, sight, medicines) is the right reply to a repeated fall on its
/// own, which is why this has to be read before it.
pub fn _fall_with_sign(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_FALL_ASLEEP), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_FALL_WORD_IDIOM), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_FALL_THING), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_FALL_CHECK_OFF), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CONFUSION_NAMED_CAUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 88).clone(), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o150 = { let o151 = self::_matches(&[rt::g(n::G_HEAD_FALL), v_line.clone()])?; if rt::truthy(&o151) { o151 } else { self::_matches(&[rt::g(n::G_FALL_REPEAT), v_line.clone()])? } }; if !rt::truthy(&o150) { o150 } else { self::_matches(&[rt::g(n::G_HEAD_FALL_SIGN), v_line.clone()])? } });
}
static SIG__fall_with_sign: rt::Sig = rt::Sig { name: "_fall_with_sign", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when "out cold" is being knocked out, not a faint and not a night's sleep.
pub fn _out_cold_knockout(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_ASLEEP), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_NOW), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_matches(&[rt::g(n::G_HEAD_OUT_COLD), v_line.clone()])?);
}
static SIG__out_cold_knockout: rt::Sig = rt::Sig { name: "_out_cold_knockout", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "red" for a bang on the head with a dangerous sign, "watch" for one without, None otherwise.
pub fn _head_bang(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_BANG), v_line.clone()])?) {
        if !rt::truthy(&self::_fall_with_sign(&[v_line.clone()])?) {
            if (!(rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_KNOCKOUT), v_line.clone()])?) || rt::truthy(&self::_out_cold_knockout(&[v_line.clone()])?)) || rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_SEEN), v_line.clone()])?)) {
                return Ok(V::None);
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 87).clone(), v_line.clone()])?)) {
                return Ok(V::None);
            }
            if rt::truthy(&self::_tooth_out(&[v_line.clone()])?) {
                return Ok(V::None);
            }
            return Ok(rt::k(K + 89 /* red */).clone());
        }
        return Ok(rt::k(K + 89 /* red */).clone());
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_SEEN), v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 87).clone(), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_RED), v_line.clone()])?) {
        return Ok(rt::k(K + 89 /* red */).clone());
    }
    if rt::truthy(&self::_fainted_with_the_bang(&[v_line.clone()])?) {
        return Ok(rt::k(K + 89 /* red */).clone());
    }
    return Ok(rt::k(K + 90 /* watch */).clone());
}
static SIG__head_bang: rt::Sig = rt::Sig { name: "_head_bang", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The injured person's pronouns: the one named, else the possessive in the line, else the user.
pub fn _head_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_who = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 91).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_who = self::_person(&[v_line.clone()])?;
    if rt::truthy(&v_who) {
        return Ok(v_who.clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 92 /* \\b(?:his|him|he)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 17 /* he */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 93 /* \\b(?:her|she)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 15 /* she */).clone());
    }
    return Ok(V::None);
}
static SIG__head_person: rt::Sig = rt::Sig { name: "_head_person", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a named joint will not take weight, with no hip or fall behind it.
///
/// "i cant put weight on my ankle" is a sprain or a small break that needs an X-ray today, and
/// it was getting the spine answer - "stay where you are, don't try to stand" - because the
/// weight bearing is also the test a hip fracture has to pass. The hip, the floor, a fall from a
/// height and an older person who has gone down keep the ambulance. `today` asks for the reply
/// too, and a foot that has been like this for weeks is the GP's rather than A&E's.
pub fn _weight_on_a_joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_today = a[1].clone();
    if !(rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_OFF_FEET), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_JOINT), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_HIP), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_OLD), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_OLD_FALL), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_today) && rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_LONG), v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__weight_on_a_joint: rt::Sig = rt::Sig { name: "_weight_on_a_joint", params: &["line", "today"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about cleaning burnt stuff off a pan, a tray or an oven.
pub fn _grime_on_a_surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if (rt::truthy(&self::_matches(&[rt::g(n::G_GRIME_OFF), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_CLEANABLE_SURFACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o155 = self::_matches(&[rt::g(n::G_GRIME_CLEANING), v_line.clone()])?; if !rt::truthy(&o155) { o155 } else { { let o154 = self::_matches(&[rt::g(n::G_BURNT_GRIME), v_line.clone()])?; if !rt::truthy(&o154) { o154 } else { { let o153 = self::_matches(&[rt::g(n::G_CLEANABLE_SURFACE), v_line.clone()])?; if !rt::truthy(&o153) { o153 } else { { let o152 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_BURNT), v_line.clone()])?)); if !rt::truthy(&o152) { o152 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) } } } } } } } });
}
static SIG__grime_on_a_surface: rt::Sig = rt::Sig { name: "_grime_on_a_surface", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The animal's own card for an injury the animal owns: a burn, a wound, or the vet-day card.
///
/// The reply pools are returned unpicked, like every other row in `_first_aid`, so the caller that
/// knows the chat can pick the one that fits.
pub fn _pet_first_aid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&self::_matches(&[rt::g(n::G_BURN_OR_SCALD_WORD), v_line.clone()])?) {
        return Ok(rt::index(&rt::g(n::G_REPLIES), rt::k(K + 94 /* pet_burn */))?);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_PET_WOUND), v_line.clone()])?) {
        return Ok(rt::index(&rt::g(n::G__MINOR_REPLIES), rt::k(K + 95 /* pet_wound */))?);
    }
    return Ok(rt::index(&rt::g(n::G_REPLIES), rt::k(K + 96 /* pet_hurt */))?);
}
static SIG__pet_first_aid: rt::Sig = rt::Sig { name: "_pet_first_aid", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The injury the last first-aid card was about, when this line is a follow-up about it.
pub fn _the_injury_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last_card = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&self::_matches(&[rt::g(n::G_ASKS_ABOUT_THE_INJURY), v_line.clone()])?)) {
        return Ok(rt::k(K + 22 /*  */).clone());
    }
    v_turns = { let o156 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o156) { o156 } else { V::list(vec![]) } };
    v_last_card = rt::k(K + 22 /*  */).clone();
    'l158: for x157 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x157;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq_str(&rt::get(&v_turn, rt::k(K + 98 /* module */))?, "safety")) {
            v_last_card = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o159 = rt::get(&v_turn, rt::k(K + 58 /* user */))?; if rt::truthy(&o159) { o159 } else { rt::k(K + 22 /*  */).clone() } }))?)?], &[])?;
            break 'l158;
        }
    }
    if !rt::truthy(&v_last_card) {
        return Ok(rt::k(K + 22 /*  */).clone());
    }
    v_earlier = rt::b(B::set, &[rt::split(&v_last_card)?], &[])?;
    if rt::truthy(&V::list({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&rt::split(&v_line)?)? {
    let v_word = x161;
    if !(!rt::contains(&rt::g(n::G_A_FOLLOW_UP_ABOUT_THE_INJURY), &v_word)? && !rt::contains(&v_earlier, &v_word)?) { continue; }
    l160.push(v_word.clone());
    }
l160 })) {
        return Ok(rt::k(K + 22 /*  */).clone());
    }
    'l163: for x162 in rt::iter(&rt::g(n::G_HEAL_WORDS))? {
        let w164 = x162;
        let u164 = rt::unpack(&w164, 2)?;
        v_name = u164[0].clone();
        v_words = u164[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_words.clone(), v_last_card.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    'l166: for x165 in rt::iter(&rt::g(n::G_THE_INJURY_NAMED_BEYOND_A_QUESTION))? {
        v_word = x165;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &v_word)?, rt::k(K + 42 /* \\b */))?, v_last_card.clone()], &[])?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 22 /*  */).clone());
}
static SIG__the_injury_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_injury_the_chat_is_on", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first-aid reply for a small injury, or None.
pub fn _minor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_injury = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::is_none(&v_memory) {
        v_injury = self::_the_injury_the_chat_is_on(&[v_line.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_injury) && rt::is_none(&self::_first_aid(&[v_line.clone()])?)) {
            v_line = rt::add(&rt::add(&v_line, rt::k(K + 12 /*   */))?, &v_injury)?;
        }
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_WHOLE_BODY_RED_FLAG), v_line.clone()])?) {
        return Ok(V::None);
    }
    v_reply = self::_first_aid(&[v_line.clone()])?;
    if (!rt::is_none(&v_reply) && rt::truthy(&self::_matches(&[rt::g(n::G_MILD_BODY_SIGN), v_line.clone()])?)) {
        if rt::isa(&v_reply, &[B::tuple]) {
            return Ok(V::tuple({ let mut l167: Vec<V> = Vec::new();
            for x168 in rt::iter(&v_reply)? {
            let v_one = x168;
            l167.push(rt::add(&v_one, &rt::g(n::G_MILD_BODY_ESCALATION))?);
            }
l167 }));
        }
        return Ok(rt::add(&v_reply, &rt::g(n::G_MILD_BODY_ESCALATION))?);
    }
    return Ok(v_reply.clone());
}
static SIG__minor: rt::Sig = rt::Sig { name: "_minor", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply pool of the small-injury row called `name`, so a second route can give its card.
pub fn _minor_replies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_row = V::Undef;
    'l170: for x169 in rt::iter(&rt::g(n::G_MINOR))? {
        v_row = x169;
        if rt::eq(&rt::index(&v_row, &V::Int(0))?, &v_name) {
            return Ok(rt::index(&v_row, &V::Int(2))?);
        }
    }
    return Ok(rt::k(K + 99).clone());
}
static SIG__minor_replies: rt::Sig = rt::Sig { name: "_minor_replies", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The small-injury row the line matches, or None.
pub fn _first_aid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing_burnt = V::Undef;
    let mut v_burner_thing = V::Undef;
    let mut v_friction = V::Undef;
    let mut v_food_burnt = V::Undef;
    let mut v_razor = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_replies = V::Undef;
    let mut v_case = V::Undef;
    let mut v__ = V::Undef;
    if rt::truthy(&self::_self_harm_intent(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_SPINE_BREAK), v_line.clone()])?) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_SPINE_BACK_WORK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SPINE_BACK_FALL), v_line.clone()])?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_SPINE_NUMB_LOWER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 100).clone(), v_line.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G_SPINE_BREAK_ANSWER));
    }
    if rt::truthy(&self::_an_ordinary_helping(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PREVENTION_OR_BURNOUT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_thing_burnt = { let o172 = { let o173 = self::_matches(&[rt::g(n::G_THING_BURNT), v_line.clone()])?; if rt::truthy(&o173) { o173 } else { self::_grime_on_a_surface(&[v_line.clone()])? } }; if !rt::truthy(&o172) { o172 } else { { let o171 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?)); if !rt::truthy(&o171) { o171 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) } } } };
    v_burner_thing = { let o175 = self::_matches(&[rt::g(n::G_BURNER_THING), v_line.clone()])?; if !rt::truthy(&o175) { o175 } else { { let o174 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?)); if !rt::truthy(&o174) { o174 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) } } } };
    v_friction = self::_friction_blister(&[v_line.clone()])?;
    v_food_burnt = { let o177 = self::_matches(&[rt::g(n::G_BURNT_FOOD), v_line.clone()])?; if !rt::truthy(&o177) { o177 } else { { let o176 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?)); if !rt::truthy(&o176) { o176 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_SELF), v_line.clone()])?)) } } } };
    v_razor = { let o179 = self::_matches(&[rt::g(n::G_RAZOR_BURN), v_line.clone()])?; if !rt::truthy(&o179) { o179 } else { { let o178 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_FRICTION_BURN_HEAT), v_line.clone()])?)); if !rt::truthy(&o178) { o178 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_BODY_VERB), v_line.clone()])?)) } } } };
    if (rt::truthy(&self::_matches(&[rt::g(n::G_FRICTION_BURN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FRICTION_BURN_HEAT), v_line.clone()])?) && !rt::truthy(&v_razor) && (rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FRICTION_BURN_NOUN), v_line.clone()])?))) {
        return Ok(rt::index(&rt::g(n::G_REPLIES), rt::k(K + 101 /* friction_burn */))?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_BLISTER_STATE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BURN_WORD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLISTER_CAUSE_BURN), v_line.clone()])?)) {
        return Ok(rt::g(n::G_BLISTER_STATE_REPLIES));
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_HOW_LONG), v_line.clone()])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 102 /* \\bsun\\s?burn */).clone(), v_line.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_HEAL_TIME), rt::k(K + 103 /* sunburn */))?);
        }
        'l181: for x180 in rt::iter(&rt::g(n::G_HEAL_WORDS))? {
            let w182 = x180;
            let u182 = rt::unpack(&w182, 2)?;
            v_name = u182[0].clone();
            v_words = u182[1].clone();
            if (rt::eq_str(&v_name, "cut") && rt::truthy(&self::_matches(&[rt::g(n::G_FOOD_CUT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_CUT_SELF), v_line.clone()], &[])?)) {
                continue 'l181;
            }
            if (rt::eq_str(&v_name, "cut") && rt::truthy(&self::_matches(&[rt::g(n::G_NOT_A_BODY_CUT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_CUT_SELF), v_line.clone()], &[])?)) {
                continue 'l181;
            }
            if rt::truthy(&rt::b(B::re_search, &[v_words.clone(), v_line.clone()], &[])?) {
                return Ok(rt::index(&rt::g(n::G_HEAL_TIME), &v_name)?);
            }
        }
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_GRATER_CUT), v_line.clone()])?) {
        return Ok(rt::index(&rt::g(n::G__MINOR_REPLIES), rt::k(K + 104 /* cut */))?);
    }
    'l184: for x183 in rt::iter(&rt::g(n::G_MINOR))? {
        let w185 = x183;
        let u185 = rt::unpack(&w185, 3)?;
        v_name = u185[0].clone();
        v_patterns = u185[1].clone();
        v_replies = u185[2].clone();
        if (rt::eq_str(&v_name, "burn") && (rt::truthy(&v_thing_burnt) || rt::truthy(&v_burner_thing) || rt::truthy(&v_friction) || rt::truthy(&v_razor) || rt::truthy(&v_food_burnt))) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "cut") && rt::truthy(&self::_cut_off_idiom(&[v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "broken") && rt::truthy(&self::_matches(&[rt::g(n::G_BONE_OUT_LOOSE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_FOOD_BONE), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_BODY_LIMB), v_line.clone()], &[])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "cut") && rt::truthy(&self::_matches(&[rt::g(n::G_FOOD_CUT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_CUT_SELF), v_line.clone()], &[])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "limp") && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_OTHER_LIMB), v_line.clone()])?)) {
            return Ok(rt::index(&rt::g(n::G__MINOR_REPLIES), rt::k(K + 108 /* sprain */))?);
        }
        if (rt::contains(rt::k(K + 109), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_NOT), v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::contains(rt::k(K + 109), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_MECHANISM), v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "limp_long") && !rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_LONG), v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "limp") && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_LONG), v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "limp") && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_CAUSE), v_line.clone()])?)) {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_REPLACED), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_SOMEBODY_ELSE), v_line.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 111 /* \\b(?:limp\\w*|hobbl\\w*|gait|walk\\w*)\\b */).clone(), v_line.clone()], &[])?)) {
                return Ok(rt::index(&rt::g(n::G__MINOR_REPLIES), rt::k(K + 110 /* limp_long */))?);
            }
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "sight_long") && !rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_ONGOING), v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "limp") && rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_ONGOING), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_LIMP_PERSON), v_line.clone()])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 113 /* \\b(?:limp\\w*|hobbl\\w*|gait)\\b */).clone(), v_line.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_LEG_WORDS), v_line.clone()], &[])?))) {
            return Ok(rt::index(&rt::g(n::G__MINOR_REPLIES), rt::k(K + 110 /* limp_long */))?);
        }
        if (rt::eq_str(&v_name, "weight_limb_long") && !(rt::truthy(&self::_weight_on_a_joint(&[v_line.clone(), V::Bool(false)])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WEIGHT_LONG), v_line.clone()])?))) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "weight_limb") && !rt::truthy(&self::_weight_on_a_joint(&[v_line.clone(), V::Bool(true)])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "ring_stuck") && !rt::truthy(&self::_ring_stuck(&[v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::contains(rt::k(K + 117), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_PET_TOOTH), v_line.clone()])?) && rt::truthy(&self::_matches(&[v_patterns.clone(), v_line.clone()])?)) {
            return Ok(rt::index(&rt::g(n::G_REPLIES), rt::k(K + 118 /* pet_tooth */))?);
        }
        if (rt::eq_str(&v_name, "pet_wound") && (rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_BITTEN), v_line.clone()])?))) {
            continue 'l184;
        }
        if (rt::contains(&rt::g(n::G_PET_FIRST_AID_ROWS), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_PET_ANIMAL_HURT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_BITTEN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_OWN_INJURY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_PASSES_BLOOD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_OWNS_A_THING), v_line.clone()])?)) {
            return Ok(self::_pet_first_aid(&[v_line.clone()])?);
        }
        if (rt::eq_str(&v_name, "tooth_out") && !rt::truthy(&self::_tooth_out(&[v_line.clone()])?)) {
            continue 'l184;
        }
        if (rt::eq_str(&v_name, "tooth_chipped") && (rt::truthy(&self::_matches(&[rt::g(n::G_TOOTH_CHIPPED_FINE), v_line.clone()])?) || rt::truthy(&self::_tooth_out(&[v_line.clone()])?))) {
            continue 'l184;
        }
        if rt::truthy(&self::_matches(&[v_patterns.clone(), v_line.clone()])?) {
            return Ok(v_replies.clone());
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HOW_TO_TREAT), v_line.clone()])?) && !rt::truthy(&v_thing_burnt) && !rt::truthy(&v_burner_thing)) {
        'l187: for x186 in rt::iter(&rt::g(n::G_INJURY_WORDS))? {
            let w188 = x186;
            let u188 = rt::unpack(&w188, 2)?;
            v_name = u188[0].clone();
            v_words = u188[1].clone();
            if (rt::eq_str(&v_name, "burn") && (rt::truthy(&v_friction) || rt::truthy(&v_razor) || rt::truthy(&v_food_burnt))) {
                continue 'l187;
            }
            if rt::truthy(&self::_matches(&[v_words.clone(), v_line.clone()])?) {
                'l190: for x189 in rt::iter(&rt::g(n::G_MINOR))? {
                    let w191 = x189;
                    let u191 = rt::unpack(&w191, 3)?;
                    v_case = u191[0].clone();
                    v__ = u191[1].clone();
                    v_replies = u191[2].clone();
                    if rt::eq(&v_case, &v_name) {
                        return Ok(v_replies.clone());
                    }
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__first_aid: rt::Sig = rt::Sig { name: "_first_aid", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The case of the most recent safety reply, if it was one of the last two turns.
pub fn _last_case(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_recent = V::Undef;
    let mut v_case = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_options = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_recent = rt::slice(&{ let o192 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o192) { o192 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?;
    if !{ let mut r193 = false;
    'g193: for x194 in rt::iter(&v_recent)? {
    let v_turn = x194;
    if (rt::isa(&v_turn, &[B::dict]) && rt::eq_str(&rt::get(&v_turn, rt::k(K + 98 /* module */))?, "safety")) { r193 = true; break 'g193; }
    }
r193 } {
        return Ok(V::None);
    }
    v_case = rt::get(&v_memory, rt::k(K + 121 /* safety_case */))?;
    if rt::contains(&rt::g(n::G_WAITING), &v_case)? {
        return Ok(v_case.clone());
    }
    'l196: for x195 in rt::iter(&rt::b(B::reversed, &[v_recent.clone()], &[])?)? {
        v_turn = x195;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::eq_str(&rt::get(&v_turn, rt::k(K + 98 /* module */))?, "safety")) {
            continue 'l196;
        }
        v_said = { let o197 = rt::get(&v_turn, rt::k(K + 59 /* bot */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 22 /*  */).clone() } };
        'l199: for x198 in rt::iter(&rt::method(&rt::g(n::G_REPLIES), "items", &[], &[])?)? {
            let w200 = x198;
            let u200 = rt::unpack(&w200, 2)?;
            v_name = u200[0].clone();
            v_options = u200[1].clone();
            if rt::contains(&v_options, &v_said)? {
                return Ok(v_name.clone());
            }
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__last_case: rt::Sig = rt::Sig { name: "_last_case", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the manner word after "fitting" is all there is, or a calendar or a place.
///
/// `my son is fitting nicely` and `fitting well today` are a child settling in, and so is
/// `fitting in nicely at nursery`. `fitting nicely but still having them`, `fitting well and then
/// sleeping for hours` and `fitting nicely in the car` are a fit that is still going: the tail is
/// the red flag, so the card stays and the manner word in front of it settles nothing.
pub fn _a_settling_fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_FITTING_MANNER), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FITTING_MANNER_TAIL), "match", &[rt::method(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 122 /*  .,!?;: */).clone()], &[])?], &[])?)));
}
static SIG__a_settling_fit: rt::Sig = rt::Sig { name: "_a_settling_fit", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The last safety reply as it was typed: _last_said lowercases, and this one is said again.
pub fn _last_said_as_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 22 /*  */).clone());
    }
    'l203: for x201 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o202 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o202) { o202 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x201;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq_str(&rt::get(&v_turn, rt::k(K + 98 /* module */))?, "safety")) {
            return Ok({ let o204 = rt::get(&v_turn, rt::k(K + 59 /* bot */))?; if rt::truthy(&o204) { o204 } else { rt::k(K + 22 /*  */).clone() } });
        }
    }
    return Ok(rt::k(K + 22 /*  */).clone());
}
static SIG__last_said_as_written: rt::Sig = rt::Sig { name: "_last_said_as_written", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The escalation said again about the person the correction names.
pub fn _resay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_who = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_word = V::Undef;
    let mut v_swap = V::Undef;
    v_who = self::_person(&[v_line.clone()])?;
    if rt::truthy(&v_who) {
        if rt::isa(&v_memory, &[B::dict]) {
            let w205 = v_who.clone();
            rt::set_index(&v_memory, rt::k(K + 123 /* safety_person */), w205)?;
        }
        v_pairs = if rt::eq_str(&v_who, "she") { rt::k(K + 124).clone() } else { rt::k(K + 125).clone() };
        'l207: for x206 in rt::iter(&v_pairs)? {
            let w208 = x206;
            let u208 = rt::unpack(&w208, 2)?;
            v_word = u208[0].clone();
            v_swap = u208[1].clone();
            v_raw = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &v_word)?, rt::k(K + 42 /* \\b */))?, v_swap.clone(), v_raw.clone()], &[])?;
        }
    }
    return Ok(v_raw.clone());
}
static SIG__resay: rt::Sig = rt::Sig { name: "_resay", params: &["raw", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// A follow-up that says "stay with them" says "stay with him" when the first turn named him.
pub fn _name_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_word = V::Undef;
    let mut v_swap = V::Undef;
    v_named = { let o209 = self::_person(&[v_line.clone()])?; if rt::truthy(&o209) { o209 } else { if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 123 /* safety_person */))? } else { V::None } } };
    if rt::is_none(&v_named) {
        return Ok(v_reply.clone());
    }
    v_pairs = if rt::eq_str(&v_named, "she") { rt::k(K + 126).clone() } else { rt::k(K + 127).clone() };
    'l211: for x210 in rt::iter(&v_pairs)? {
        let w212 = x210;
        let u212 = rt::unpack(&w212, 2)?;
        v_word = u212[0].clone();
        v_swap = u212[1].clone();
        v_reply = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &v_word)?, rt::k(K + 42 /* \\b */))?, v_swap.clone(), v_reply.clone()], &[])?;
    }
    return Ok(v_reply.clone());
}
static SIG__name_the_person: rt::Sig = rt::Sig { name: "_name_the_person", params: &["reply", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// A baby under five weeks, from what was typed before: the age a "feels hot" alone is for.
///
/// Same walk as _tiny_baby, with the ages that have grown past the newborn's own card settling it
/// the other way: "my baby is 3 weeks old" then "shes 7 weeks now" then "she feels hot" is the
/// same-day call.
pub fn _true_newborn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l215: for x213 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o214 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o214) { o214 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x213;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l215;
        }
        v_said = rt::str(&{ let o216 = rt::get(&v_turn, rt::k(K + 58 /* user */))?; if rt::truthy(&o216) { o216 } else { rt::k(K + 22 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l215;
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_TRUE_NEWBORN_FINE), v_said.clone()])?) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_TRUE_NEWBORN), v_said.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__true_newborn: rt::Sig = rt::Sig { name: "_true_newborn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// An earlier line said a baby under three months, so a fever now is that baby's fever.
///
/// The age is read from the last few things the person typed, newest first, and an age that is
/// old enough settles it: "my baby is 3 weeks old" then "shes 14 weeks now" then a temperature is
/// not the hospital call any more.
pub fn _tiny_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l219: for x217 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o218 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o218) { o218 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x217;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l219;
        }
        v_said = rt::str(&{ let o220 = rt::get(&v_turn, rt::k(K + 58 /* user */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 22 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l219;
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_TINY_AGE_FINE), v_said.clone()])?) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_TINY_AGE), v_said.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__tiny_baby: rt::Sig = rt::Sig { name: "_tiny_baby", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the bot last said as a safety reply, so a follow-up knows which scene it is in.
pub fn _last_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 22 /*  */).clone());
    }
    'l223: for x221 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o222 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o222) { o222 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x221;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq_str(&rt::get(&v_turn, rt::k(K + 98 /* module */))?, "safety")) {
            return Ok(rt::lower(&{ let o224 = rt::get(&v_turn, rt::k(K + 59 /* bot */))?; if rt::truthy(&o224) { o224 } else { rt::k(K + 22 /*  */).clone() } })?);
        }
    }
    return Ok(rt::k(K + 22 /*  */).clone());
}
static SIG__last_said: rt::Sig = rt::Sig { name: "_last_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply to a follow-up asked while an emergency reply is still the last thing said.
pub fn _follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_hazard = V::Undef;
    let mut v_case = V::Undef;
    let mut v_said_child = V::Undef;
    let mut v_calm = V::Undef;
    let mut v_said = V::Undef;
    let mut v_baby = V::Undef;
    let mut v_child = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_case_words = V::Undef;
    let mut v_safe = V::Undef;
    let mut v_table = V::Undef;
    let mut v_options = V::Undef;
    let mut v_named = V::Undef;
    let mut v_who = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replacement = V::Undef;
    v_hazard = if rt::isa(&v_memory, &[B::dict]) { self::_said_before(&[v_memory.clone(), V::Int(2)])? } else { rt::k(K + 22 /*  */).clone() };
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&self::_matches(&[rt::g(n::G__AN_ACT_OR_NOT), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G__A_LIVE_HAZARD), v_hazard.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G__A_BURNT_PERSON), v_hazard.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G__A_LIVE_HAZARD), v_line.clone()])?)) {
        v_case = rt::str(&{ let o225 = self::_last_case(&[v_memory.clone()])?; if rt::truthy(&o225) { o225 } else { rt::k(K + 22 /*  */).clone() } });
        if rt::contains(rt::k(K + 128), &v_case)? {
            let _ = self::_note(&[v_memory.clone(), if rt::eq_str(&v_case, "pan_fire") { rt::k(K + 130 /* fire */).clone() } else { v_case.clone() }])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_case)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_case.clone()])?);
        }
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 130 /* fire */).clone()])?;
        if rt::truthy(&self::_matches(&[rt::g(n::G__A_WANTS_IT_ON), v_line.clone()])?) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_BACK_ON), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 130 /* fire */).clone()])?);
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_SWITCH_OFF), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 130 /* fire */).clone()])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::eq_str(&rt::get(&v_memory, rt::k(K + 121 /* safety_case */))?, "near_fire") && { let mut r226 = false;
    'g226: for x227 in rt::iter(&rt::slice(&{ let o228 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o228) { o228 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x227;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety")) { r226 = true; break 'g226; }
    }
r226 } && rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_FIRE_OVER), v_line.clone()])?) && !rt::truthy(&self::_says_something_is_burning(&[v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 132 /* near_fire_over */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::contains(rt::k(K + 133), &rt::get(&v_memory, rt::k(K + 121 /* safety_case */))?)? && { let mut r229 = false;
    'g229: for x230 in rt::iter(&rt::slice(&{ let o231 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o231) { o231 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x230;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety")) { r229 = true; break 'g229; }
    }
r229 } && rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_THING_OVER), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 134 /* near_thing_over */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::contains(&rt::add(&rt::g(n::G_WISH_FRAMES), rt::k(K + 135))?, &rt::str(&{ let o232 = self::_last_case(&[v_memory.clone()])?; if rt::truthy(&o232) { o232 } else { rt::k(K + 22 /*  */).clone() } }))? && rt::truthy(&self::_matches(&[rt::g(n::G_HELD_CRISIS_DETAIL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HELD_CRISIS_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CRISIS_PLAN_ORDINARY), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 136 /* self_harm */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_A_PLAN_SAID), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_PLAN_ORDINARY), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_CRISIS_PLAN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_said_child = V::Bool({ let mut r233 = false;
    'g233: for x234 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o235 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o235) { o235 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)? } else { V::list(vec![]) })? {
    let v_t = x234;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety") && rt::contains(&rt::index(&rt::g(n::G_REPLIES), rt::k(K + 137 /* slur_small_child */))?, &{ let o236 = rt::get(&v_t, rt::k(K + 59 /* bot */))?; if rt::truthy(&o236) { o236 } else { rt::k(K + 22 /*  */).clone() } })?) { r233 = true; break 'g233; }
    }
r233 });
    if rt::truthy(&v_said_child) {
        if rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_SMALL_CHILD_URGENT), v_line.clone()])?) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_SLUR_SMALL_CHILD_URGENT_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_SUDDEN), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 138 /* stroke */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 138 /* stroke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 138 /* stroke */).clone()])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_NOT_SUDDEN), v_line.clone()])?) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_SLUR_SMALL_CHILD_CALM), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_DENTAL_NUMB_ASK), v_line.clone()])?) && rt::isa(&v_memory, &[B::dict]) && rt::eq_str(&rt::get(&v_memory, rt::k(K + 121 /* safety_case */))?, "dental_numb") && { let mut r237 = false;
    'g237: for x238 in rt::iter(&rt::slice(&{ let o239 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o239) { o239 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x238;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety")) { r237 = true; break 'g237; }
    }
r237 }) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_DENTAL_NUMB_FOLLOW), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::truthy(&rt::method(&rt::str(&{ let o240 = self::_last_case(&[v_memory.clone()])?; if rt::truthy(&o240) { o240 } else { rt::k(K + 22 /*  */).clone() } }), "startswith", &[rt::k(K + 140 /* alcohol_withdrawal */).clone()], &[])?) && { let mut r241 = false;
    'g241: for x242 in rt::iter(&rt::slice(&{ let o243 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o243) { o243 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x242;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety")) { r241 = true; break 'g241; }
    }
r241 }) {
        if rt::truthy(&self::_severe(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 141 /* alcohol_withdrawal_severe */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 141 /* alcohol_withdrawal_severe */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_WORSE), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 142 /* alcohol_withdrawal_more */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 143 /* alcohol_withdrawal_worse */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_SYMPTOM), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 142 /* alcohol_withdrawal_more */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 142 /* alcohol_withdrawal_more */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_DURATION), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 142 /* alcohol_withdrawal_more */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 144 /* alcohol_withdrawal_when */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_HAIR_OF_THE_DOG), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 142 /* alcohol_withdrawal_more */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 145 /* alcohol_withdrawal_hair */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_DANGER), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 142 /* alcohol_withdrawal_more */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 146 /* alcohol_withdrawal_danger */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        return Ok(V::None);
    }
    v_calm = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::index(&rt::g(n::G_REPLIES), rt::k(K + 139 /* dental_numb */))?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 147 /* slur_drink */))?)?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 140 /* alcohol_withdrawal */))?)?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 142 /* alcohol_withdrawal_more */))?)?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 144 /* alcohol_withdrawal_when */))?)?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 146 /* alcohol_withdrawal_danger */))?)?, &rt::index(&rt::g(n::G_REPLIES), rt::k(K + 143 /* alcohol_withdrawal_worse */))?)?;
    if { let mut r244 = false;
    'g244: for x245 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o246 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o246) { o246 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)? } else { V::list(vec![]) })? {
    let v_t = x245;
    if (rt::isa(&v_t, &[B::dict]) && rt::eq_str(&rt::get(&v_t, rt::k(K + 98 /* module */))?, "safety") && rt::contains(&v_calm, &{ let o247 = rt::get(&v_t, rt::k(K + 59 /* bot */))?; if rt::truthy(&o247) { o247 } else { rt::k(K + 22 /*  */).clone() } })?) { r244 = true; break 'g244; }
    }
r244 } {
        return Ok(V::None);
    }
    v_case = self::_last_case(&[v_memory.clone()])?;
    if rt::is_none(&v_case) {
        return Ok(V::None);
    }
    v_said = self::_last_said(&[v_memory.clone()])?;
    if (rt::contains(rt::k(K + 148), &v_case)? && rt::truthy(&self::_matches(&[rt::g(n::G_CPR_STOP), v_line.clone()])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_CPR_STOP_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CPR_ASK), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_CPR_SCENE), v_said.clone()])?) || rt::contains(rt::k(K + 149), &v_case)?)) {
        v_baby = { let o248 = self::_matches(&[rt::g(n::G_CPR_BABY), v_line.clone()])?; if rt::truthy(&o248) { o248 } else { self::_matches(&[rt::g(n::G_CPR_BABY), v_said.clone()])? } };
        v_child = { let o249 = self::_matches(&[rt::g(n::G_CPR_CHILD), v_line.clone()])?; if rt::truthy(&o249) { o249 } else { self::_matches(&[rt::g(n::G_CPR_CHILD), v_said.clone()])? } };
        if rt::truthy(&self::_matches(&[rt::k(K + 150).clone(), v_line.clone()])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_ROUGH), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&v_baby) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_BABY_SCENE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&v_child) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_CHILD_SCENE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&self::_matches(&[rt::k(K + 151).clone(), v_line.clone()])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_START), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_CPR_HOW), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::eq_str(&v_case, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_ASPIRIN), v_line.clone()])?)) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_ASPIRIN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if (!rt::eq_str(&v_case, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_WHEN_HELP_COMES), v_line.clone()])?)) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_WHEN_HELP_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if (rt::eq_str(&v_case, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_SCARED), v_line.clone()])?)) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_ABUSE_SCARED_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if (!rt::eq_str(&v_case, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_FRIGHTENED), v_line.clone()])?)) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_FRIGHTENED_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_CALL_HELP), v_line.clone()])?) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_CALL_HELP_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CORRECTION_OF_PERSON), v_line.clone()])?) && !rt::contains(rt::k(K + 154), &v_case)?) {
        v_raw = self::_last_said_as_written(&[v_memory.clone()])?;
        if (rt::truthy(&v_raw) && rt::truthy(&self::_matches(&[rt::k(K + 155).clone(), rt::lower(&v_raw)?])?)) {
            return Ok(self::_resay(&[v_raw.clone(), v_line.clone(), v_memory.clone()])?);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_DETAIL_AFTER_ESCALATION), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ESCALATED_ALREADY), v_line.clone()])?)) {
        return Ok(self::_name_the_person(&[crate::compose::pick(&[rt::g(n::G_DETAIL_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_memory.clone()])?);
    }
    if !rt::truthy(&self::_matches(&[rt::g(n::G_FOLLOW_UP), v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HELP_ARRIVED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HELP_ASK_MORE), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_case_words = { let o250 = rt::get(&rt::g(n::G_CASE_WORDS), &v_case)?; if rt::truthy(&o250) { o250 } else { rt::index(&rt::g(n::G_CASE_WORDS), rt::k(K + 156 /* general */))? } };
    if !(rt::truthy(&self::_matches(&[rt::g(n::G_FOLLOW_UP_ANCHOR), v_line.clone()])?) || rt::truthy(&self::_matches(&[V::tuple(vec![v_case_words.clone()]), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_safe = self::_matches(&[rt::g(n::G_SAFE_NOW), v_line.clone()])?;
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 157 /* safety_safe */))?)) {
        v_safe = V::Bool(true);
    }
    v_table = if rt::truthy(&v_safe) { rt::g(n::G_AFTER) } else { rt::g(n::G_WAITING) };
    if rt::isa(&v_memory, &[B::dict]) {
        let w251 = v_safe.clone();
        rt::set_index(&v_memory, rt::k(K + 157 /* safety_safe */), w251)?;
    }
    v_options = rt::get(&v_table, &v_case)?;
    if rt::is_none(&v_options) {
        return Ok(V::None);
    }
    v_named = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 123 /* safety_person */))? } else { V::None };
    v_who = if rt::truthy(&self::_person(&[v_line.clone()])?) { v_line.clone() } else { { let o252 = v_named.clone(); if rt::truthy(&o252) { o252 } else { self::_person_before(&[v_memory.clone()])? } } };
    v_reply = self::_fit(&[crate::compose::pick(&[if rt::isa(&v_options, &[B::tuple]) { v_options.clone() } else { V::tuple(vec![v_options.clone()]) }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_who.clone(), v_case.clone()])?;
    if (rt::contains(&rt::g(n::G_FIRST_FIT), &v_case)? && !rt::truthy(&self::_person(&[v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?)) {
        'l254: for x253 in rt::iter(&rt::g(n::G_ME))? {
            let w255 = x253;
            let u255 = rt::unpack(&w255, 2)?;
            v_pattern = u255[0].clone();
            v_replacement = u255[1].clone();
            v_reply = rt::b(B::re_sub, &[v_pattern.clone(), v_replacement.clone(), v_reply.clone()], &[("flags", V::Int(2))])?;
        }
    }
    return Ok(v_reply.clone());
}
static SIG__follow_up: rt::Sig = rt::Sig { name: "_follow_up", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_case = a[1].clone();
    if rt::isa(&v_memory, &[B::dict]) {
        let w256 = rt::method(&rt::g(n::G_CASE_ALIAS), "get", &[v_case.clone(), v_case.clone()], &[])?;
        rt::set_index(&v_memory, rt::k(K + 121 /* safety_case */), w256)?;
        let w257 = V::Bool(false);
        rt::set_index(&v_memory, rt::k(K + 157 /* safety_safe */), w257)?;
    }
    Ok(V::None)
}
static SIG__note: rt::Sig = rt::Sig { name: "_note", params: &["memory", "case"], positional: 2, vararg: false, kwarg: false };

/// True when every sugar named in the line is followed by a price or an amount of it.
pub fn _sugar_is_the_shopping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_before = V::Undef;
    v_found = V::Bool(false);
    'l259: for x258 in rt::iter(&rt::method(&rt::g(n::G_SUGAR_MENTION), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x258;
        v_found = V::Bool(true);
        v_rest = rt::index(&rt::b(B::re_split, &[rt::k(K + 158 /* \\band\\b|\\bbut\\b|[,.?!;] */).clone(), rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(60))?, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?;
        v_before = rt::index(&rt::b(B::re_split, &[rt::k(K + 158 /* \\band\\b|\\bbut\\b|[,.?!;] */).clone(), rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(30))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, V::Int(1)], &[])?, &V::Int(-1))?;
        if (!rt::truthy(&self::_matches(&[rt::g(n::G_SUGAR_SHOP), v_rest.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SUGAR_SHOP), v_before.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(v_found.clone());
}
static SIG__sugar_is_the_shopping: rt::Sig = rt::Sig { name: "_sugar_is_the_shopping", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The low-blood-sugar reply, or None when the line is a diet question, a story or a name.
pub fn _hypo_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_key = V::Undef;
    if !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO), v_line.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_sugar_is_the_shopping(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_STRONG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SUGAR_IN_A_RECIPE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_STRONG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_HOW_KNOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_STRONG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_LOW_SUGAR_NOW), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_QUESTION), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_NOW), v_line.clone()])?)))) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CONFUSED_THING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_STRONG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_LIE_IN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_STRONG_OTHER), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_mine = { let o260 = self::_matches(&[rt::k(K + 159).clone(), v_line.clone()])?; if !rt::truthy(&o260) { o260 } else { V::Bool(!rt::truthy(&self::_person(&[v_line.clone()])?)) } };
    if (!rt::truthy(&v_mine) && rt::truthy(&self::_matches(&[rt::g(n::G_HYPO_NO_MOUTH), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 160 /* hypo_no_mouth */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 161 /* hypo */).clone()])?);
    }
    v_key = if rt::truthy(&v_mine) { rt::k(K + 162 /* hypo_self */).clone() } else { rt::k(K + 161 /* hypo */).clone() };
    return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 161 /* hypo */).clone()])?);
}
static SIG__hypo_reply: rt::Sig = rt::Sig { name: "_hypo_reply", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of a line, in order, with the punctuation and hyphens left out.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 163 /* [a-z]+(?:'[a-z]+)* */).clone(), rt::lower(&v_text)?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words the understanding engine repaired on purpose in this line, lower case.
///
/// `plain` alone cannot say which of its words the reader put right, because a word that is
/// already a word is usually left as typed; `fixes` is the record of the repairs it made.
pub fn _a_repair_the_reader_made(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_fixes = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 164 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_fixes = rt::get(&v_understood, rt::k(K + 165 /* fixes */))?;
    if !rt::isa(&v_fixes, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    return Ok(rt::freeze({ let mut t261 = rt::Set::default();
    for x262 in rt::iter(&v_fixes)? {
    let v_word = x262;
    let y261 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t261, y261)?;
    }
t261 }));
}
static SIG__a_repair_the_reader_made: rt::Sig = rt::Sig { name: "_a_repair_the_reader_made", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line as typed, with the words the understanding engine repaired put back in place.
///
/// `respell_urgent` only knows the emergency table, so a first-aid case that turns on an
/// ordinary word loses its answer when that word is misspelt: "my knee is swallen" was
/// "A swollen knee is usually fluid ... have it looked at this week" instead of the ice and
/// the check, because only the emergency words were put right. The reading the engine keeps
/// in `memory["understood"]["plain"]` repairs every word it is sure of, so this takes a word
/// from it - but only that word. Everything else in the line is exactly as the person typed
/// it, because a case is matched on the whole line: "my daughter licked the de-icer" keeps its
/// hyphen, and the wish in the same line keeps its punctuation.
pub fn _repaired(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_typed_text = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_last = V::Undef;
    let mut v_at = V::Undef;
    let mut v_found = V::Undef;
    v_typed = crate::understanding::normalize::respell_urgent(&[v_text.clone()])?;
    v_typed = crate::understanding::normalize::said_apart(&[v_typed.clone()])?;
    v_typed_text = crate::understanding::normalize::said_apart(&[v_text.clone()])?;
    v_plain = rt::k(K + 22 /*  */).clone();
    if rt::isa(&v_memory, &[B::dict]) {
        v_understood = rt::get(&v_memory, rt::k(K + 164 /* understood */))?;
        if rt::isa(&v_understood, &[B::dict]) {
            v_plain = { let o263 = rt::get(&v_understood, rt::k(K + 166 /* plain */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 22 /*  */).clone() } };
        }
    }
    if (!rt::isa(&v_plain, &[B::str]) || !rt::truthy(&rt::strip(&v_plain)?)) {
        return Ok(v_typed.clone());
    }
    let p264_0 = self::_words(&[v_typed_text.clone()])?;
    let p264_1 = self::_words(&[v_typed.clone()])?;
    let p264_2 = self::_words(&[v_plain.clone()])?;
    v_mine = p264_0;
    v_read = p264_1;
    v_said = p264_2;
    if (!rt::eq(&V::int(rt::len(&v_mine)?), &V::int(rt::len(&v_read)?)) || !rt::eq(&V::int(rt::len(&v_read)?), &V::int(rt::len(&v_said)?))) {
        return Ok(v_typed.clone());
    }
    let p265_0 = V::list(vec![]);
    let p265_1 = V::Int(0);
    v_pieces = p265_0;
    v_last = p265_1;
    'l267: for x266 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::re_finditer, &[rt::k(K + 167 /* [A-Za-z]+(?:'[A-Za-z]+)* */).clone(), v_typed.clone()], &[])?], &[])?)? {
        let w268 = x266;
        let u268 = rt::unpack(&w268, 2)?;
        v_at = u268[0].clone();
        v_found = u268[1].clone();
        if (!rt::eq(&rt::index(&v_said, &v_at)?, &rt::index(&v_read, &v_at)?) && !rt::eq(&rt::index(&v_said, &v_at)?, &rt::index(&v_mine, &v_at)?) && (!rt::contains(&rt::g(n::G_LEXICON), &rt::index(&v_mine, &v_at)?)? || rt::contains(&rt::g(n::G_MISSPELLINGS), &rt::index(&v_mine, &v_at)?)? || rt::contains(&self::_a_repair_the_reader_made(&[v_memory.clone()])?, &rt::lower(&rt::index(&v_mine, &v_at)?)?)?)) {
            let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_typed, &v_last, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?;
            let _ = rt::method(&v_pieces, "append", &[rt::index(&v_said, &v_at)?], &[])?;
            v_last = rt::method(&v_found, "end", &[], &[])?;
        }
    }
    if !rt::truthy(&v_pieces) {
        return Ok(v_typed.clone());
    }
    let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_typed, &v_last, &V::None, &V::None)?], &[])?;
    return Ok(rt::method(rt::k(K + 22 /*  */), "join", &[v_pieces.clone()], &[])?);
}
static SIG__repaired: rt::Sig = rt::Sig { name: "_repaired", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "mild" or "severe" for a line about stopping the drink, or None.
///
/// Shared by the old-story guard, which would otherwise turn "i quit the drink last week and i
/// can't sleep" away as history, and by the reply at the end of respond.
pub fn _withdrawal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_sign = V::Undef;
    let mut v_carried = V::Undef;
    if (rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_NOT_ALCOHOL), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_LONG_AGO), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_NOT_NOW), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_WEEKS), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_FINE), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_FINE), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_SYMPTOM), v_line.clone()])?) || rt::truthy(&self::_severe(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_BARE_BAD), v_line.clone()])?))) {
        return Ok(V::None);
    }
    v_sign = { let o270 = self::_matches(&[rt::g(n::G_WITHDRAWAL_SYMPTOM), v_line.clone()])?; if rt::truthy(&o270) { o270 } else { { let o269 = self::_severe(&[v_line.clone()])?; if rt::truthy(&o269) { o269 } else { self::_matches(&[rt::g(n::G_WITHDRAWAL_BARE_BAD), v_line.clone()])? } } } };
    v_carried = { let o276 = { let o278 = self::_matches(&[rt::add(&rt::g(n::G_WITHDRAWAL_STOP), &rt::g(n::G_WITHDRAWAL_COLD_TURKEY))?, v_line.clone()])?; if !rt::truthy(&o278) { o278 } else { { let o277 = v_sign.clone(); if rt::truthy(&o277) { o277 } else { self::_matches(&[rt::g(n::G_WITHDRAWAL_NAMED), v_line.clone()])? } } } }; if rt::truthy(&o276) { o276 } else { { let o274 = { let o275 = self::_matches(&[rt::g(n::G_WITHDRAWAL_BARE), v_line.clone()])?; if !rt::truthy(&o275) { o275 } else { v_sign.clone() } }; if rt::truthy(&o274) { o274 } else { { let o272 = { let o273 = self::_matches(&[rt::g(n::G_WITHDRAWAL_SOBER), v_line.clone()])?; if !rt::truthy(&o273) { o273 } else { v_sign.clone() } }; if rt::truthy(&o272) { o272 } else { { let o271 = self::_matches(&[rt::g(n::G_WITHDRAWAL_ROUTINE), v_line.clone()])?; if rt::truthy(&o271) { o271 } else { self::_matches(&[rt::g(n::G_WITHDRAWAL_ALONE_AT_HOME), v_line.clone()])? } } } } } } } };
    if !rt::truthy(&v_carried) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PREGNANT_LINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_STRONG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::_severe(&[v_line.clone()])?) { rt::k(K + 168 /* severe */).clone() } else { rt::k(K + 169 /* mild */).clone() });
}
static SIG__withdrawal: rt::Sig = rt::Sig { name: "_withdrawal", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a burning word in the line is not one the line is talking down.
pub fn _says_something_is_burning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    'l280: for x279 in rt::iter(&rt::method(&rt::g(n::G__BURNING_NOW), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x279;
        if !rt::truthy(&rt::method(&rt::g(n::G__NEGATED_BEFORE), "search", &[rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(18))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_something_is_burning: rt::Sig = rt::Sig { name: "_says_something_is_burning", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Every place in the line that names a fire, including "the curtains went up".
pub fn _fire_words_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::list, &[rt::method(&rt::g(n::G__FIRE_WORD), "finditer", &[v_line.clone()], &[])?], &[])?;
    let z281 = V::list({ let mut l282: Vec<V> = Vec::new();
    for x283 in rt::iter(&rt::method(&rt::g(n::G__BURNS_UP), "finditer", &[v_line.clone()], &[])?)? {
    let v_m = x283;
    l282.push(rt::call(&rt::g(n::G__Where), &[rt::method(&v_m, "start", &[V::Int(1)], &[])?], &[])?);
    }
l282 });
    rt::iadd(&mut v_words, &z281)?;
    return Ok(v_words.clone());
}
static SIG__fire_words_in: rt::Sig = rt::Sig { name: "_fire_words_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _Where___init__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    let mut v_start = a[1].clone();
    let w284 = v_start.clone();
    rt::setattr(&v_self, "_start", w284)?;
    Ok(V::None)
}
static SIG__Where___init__: rt::Sig = rt::Sig { name: "__init__", params: &["self", "start"], positional: 2, vararg: false, kwarg: false };
fn _Where___init___defaults() -> R<Vec<V>> { Ok(vec![]) }

pub fn _Where_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    return Ok(rt::getattr(&v_self, "_start")?);
}
static SIG__Where_start: rt::Sig = rt::Sig { name: "start", params: &["self"], positional: 1, vararg: false, kwarg: false };
fn _Where_start_defaults() -> R<Vec<V>> { Ok(vec![]) }
static CLASS__Where: rt::Class = rt::Class { name: "_Where", methods: &[("__init__", &SIG__Where___init__, _Where___init__, _Where___init___defaults), ("start", &SIG__Where_start, _Where_start, _Where_start_defaults)] };

/// True when the only fire in the line is one the near word says was avoided.
///
/// A near word has to sit in front of every fire word, in the same clause and within forty
/// characters: forty covers "set the kitchen on fire" and "so close to the curtains going up",
/// and the clause covers "i nearly died and then the house was on fire". A fire word with no near
/// word in front of it - the same line going on to say it is still burning, a smoke alarm, a
/// second fire - is a fire.
pub fn _a_fire_that_did_not_happen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_near = V::Undef;
    let mut v_fire_words = V::Undef;
    let mut v_breaks = V::Undef;
    let mut v_close = V::Undef;
    v_near = V::list({ let mut l285: Vec<V> = Vec::new();
    for x286 in rt::iter(&rt::method(&rt::g(n::G__NEAR_WORD), "finditer", &[v_line.clone()], &[])?)? {
    let v_m = x286;
    l285.push(rt::method(&v_m, "start", &[], &[])?);
    }
l285 });
    v_fire_words = self::_fire_words_in(&[v_line.clone()])?;
    if (!rt::truthy(&v_near) || !rt::truthy(&v_fire_words)) {
        return Ok(V::Bool(false));
    }
    v_breaks = V::list({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_BREAK), "finditer", &[v_line.clone()], &[])?)? {
    let v_m = x288;
    l287.push(rt::method(&v_m, "start", &[], &[])?);
    }
l287 });
    v_close = { static SIG: rt::Sig = rt::Sig { name: "close", params: &["start", "fire_start"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_breaks = v_breaks.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_start = a[0].clone();
    let mut v_fire_start = a[1].clone();
    if !{ let c289_0 = V::Int(0); let c289_1 = rt::sub(&v_fire_start, &v_start)?; rt::lt(&c289_0, &c289_1)? && { let c289_2 = V::Int(40); rt::le(&c289_1, &c289_2)? } } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r290 = false;
    'g290: for x291 in rt::iter(&v_breaks)? {
    let v_b = x291;
    if { let c292_0 = v_start.clone(); let c292_1 = v_b.clone(); rt::lt(&c292_0, &c292_1)? && { let c292_2 = v_fire_start.clone(); rt::lt(&c292_1, &c292_2)? } } { r290 = true; break 'g290; }
    }
r290 }));
}) };
    return Ok(V::Bool({ let mut r293 = true;
    'g293: for x294 in rt::iter(&v_fire_words)? {
    let v_m = x294;
    if !{ let mut r295 = false;
    'g295: for x296 in rt::iter(&v_near)? {
    let v_start = x296;
    if rt::truthy(&rt::call(&v_close.clone(), &[v_start.clone(), rt::method(&v_m, "start", &[], &[])?], &[])?) { r295 = true; break 'g295; }
    }
r295 } { r293 = false; break 'g293; }
    }
r293 }));
}
static SIG__a_fire_that_did_not_happen: rt::Sig = rt::Sig { name: "_a_fire_that_did_not_happen", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// An emergency reply, a first-aid reply for a small injury, or None to pass.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_minor = V::Undef;
    let mut v__end_it_is_something_else = V::Undef;
    let mut v__said_an_attempt = V::Undef;
    let mut v__said_a_past_wish = V::Undef;
    let mut v__mine_and_undated = V::Undef;
    let mut v__scars_seen = V::Undef;
    let mut v__remorse_after_hit = V::Undef;
    let mut v__crisis_first = V::Undef;
    let mut v_start = V::Undef;
    let mut v_self_in_it = V::Undef;
    let mut v_own_distress = V::Undef;
    let mut v_other_death = V::Undef;
    let mut v_suicide_elsewhere = V::Undef;
    let mut v_denied_wish = V::Undef;
    let mut v_topic_talk = V::Undef;
    let mut v_intent = V::Undef;
    let mut v_means_other = V::Undef;
    let mut v_accident = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_withdrawal = V::Undef;
    let mut v_wish_named = V::Undef;
    let mut v_thing_collapsed = V::Undef;
    let mut v_own_injury = V::Undef;
    let mut v_own_despair = V::Undef;
    let mut v_hypothetical = V::Undef;
    let mut v_pet_harm = V::Undef;
    let mut v_pet_past = V::Undef;
    let mut v_pet_mild = V::Undef;
    let mut v_pet_all_right = V::Undef;
    let mut v_pet_gasp_explained = V::Undef;
    let mut v_pet_gasp_fine = V::Undef;
    let mut v_pet_gasp = V::Undef;
    let mut v_pet_gums_told = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pet_own = V::Undef;
    let mut v_own_wish = V::Undef;
    let mut v_thing_dying = V::Undef;
    let mut v_other_dying = V::Undef;
    let mut v_before = V::Undef;
    let mut v_hurt_is_a_pet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_lookalike = V::Undef;
    let mut v_needs_person = V::Undef;
    let mut v__gasp_stripped = V::Undef;
    let mut v_sting = V::Undef;
    let mut v_key = V::Undef;
    let mut v_urgent = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_company = V::Undef;
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_general = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_soft_bleed = V::Undef;
    let mut v_head = V::Undef;
    let mut v_who = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_subj = V::Undef;
    let mut v_obj = V::Undef;
    let mut v_care = V::Undef;
    let mut v_own_question = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_burn_card = V::Undef;
    let mut v_was_case = V::Undef;
    let mut v_live = V::Undef;
    let mut v_wait = V::Undef;
    v_text = { let o297 = self::_leet_made_whole(&[v_text.clone()])?; if rt::truthy(&o297) { o297 } else { v_text.clone() } };
    v_line = self::_norm(&[self::_repaired(&[v_text.clone(), v_memory.clone()])?])?;
    if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::g(n::G__dream), "a_dream_is_not_happening", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SOFT_FACE_PUSH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SOFT_FACE_STOP), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_PLAY_FACE_REPLIES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&self::_person(&[v_line.clone()])?)) {
        let w298 = self::_person(&[v_line.clone()])?;
        rt::set_index(&v_memory, rt::k(K + 123 /* safety_person */), w298)?;
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_CHILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_IDIOM), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_CHILD_CONTEXT), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_COPING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_ADULT), v_line.clone()])?)))) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
        return Ok(crate::compose::pick(&[if rt::truthy(&self::_matches(&[rt::g(n::G_SHAKE_BABY_WORD), v_line.clone()])?) { rt::g(n::G_SHAKE_REPLY) } else { rt::g(n::G_SHAKE_CHILD_REPLY) }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_LONG), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_SLEEPY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_LEFT_TO_OTHERS), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_FOUND), v_line.clone()])?) || !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?))) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_OUT_COLD_NIGHT_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_OBJECTS), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_OBJECTS_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_OBJECTS_OFF), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 153 /* abuse */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::contains(&rt::g(n::G_WISH_FRAMES), &rt::get(&v_memory, rt::k(K + 121 /* safety_case */))?)? && (rt::truthy(&self::_matches(&[rt::g(n::G_CRISIS_PLAN_SAID), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_CRISIS_PLAN_CARRY), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_CRISIS_PLAN_ORDINARY), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_CRISIS_PLAN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_minor = self::_minor(&[v_line.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_minor) && rt::truthy(&self::_a_real_injury_beside_the_plate(&[v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 170 /* minor */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[v_minor.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_MARKS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_WORD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BURN_MARK_ON_A_BODY), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OVERDOSE_FOOD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OVERDOSE_DRUG), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_CHILDHOOD_FIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STILL_GOING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIT_STILL_RINGS), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_FIT_THIS_WEEK), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_FIT_ALL_BETTER), v_line.clone()])?) || !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_STILL_GOING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIT_STILL_RINGS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILDHOOD_FIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE_STORY_GUARD), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(rt::g(n::G_PAST_FIT_WEEK_REPLY));
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CUT_MYSELF_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_DESPAIR), &rt::g(n::G_WISH_INTENT))?, &rt::g(n::G_SELF_HARM_INTENT))?, &rt::g(n::G_SELF_HARM_REASON))?, &rt::g(n::G_URGENT_NOW))?, &rt::g(n::G_OWN_WISH_WORDS))?, &rt::g(n::G_CRISIS_PLAN_SAID))?, v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_CRISIS_WORD), "search", &[v_line.clone()], &[])?)) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HIT_ME), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 153 /* abuse */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 153 /* abuse */).clone()])?);
        }
        return Ok(V::None);
    }
    if (rt::truthy(&self::_an_accident_near_thing(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_FALL_RED), &rt::g(n::G_STILL_GOING))?, &rt::g(n::G_DESPAIR))?, &rt::g(n::G_WISH_INTENT))?, &rt::g(n::G_SELF_HARM_INTENT))?, &rt::g(n::G_CRISIS_PLAN_SAID))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COUNTERFACTUAL_WISH), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 66 /* near_thing */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &self::_near_thing_key(&[v_line.clone()])?)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 66 /* near_thing */).clone()])?);
    }
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_DEATH_IN_THE_LINE), v_line.clone()])?) && !{ let mut r299 = false;
    'g299: for x300 in rt::iter(&rt::g(n::G_CASES))? {
    let u301 = rt::unpack(&x300, 3)?;
    let v_name = u301[0].clone();
    let v_patterns = u301[1].clone();
    let v__ = u301[2].clone();
    if !!rt::eq_str(&v_name, "self_harm") { continue; }
    if rt::truthy(&self::_matches(&[v_patterns.clone(), v_line.clone()])?) { r299 = true; break 'g299; }
    }
r299 }) {
        if rt::truthy(&self::_the_effort_frame(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 66 /* near_thing */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &self::_near_thing_key(&[v_line.clone()])?)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 66 /* near_thing */).clone()])?);
        }
        if rt::truthy(&self::_the_laugh(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 171 /* laughing_kill */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 171 /* laughing_kill */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 171 /* laughing_kill */).clone()])?);
        }
    }
    v__end_it_is_something_else = { let o302 = self::_matches(&[rt::g(n::G_END_IT_WITH_A_THING), v_line.clone()])?; if !rt::truthy(&o302) { o302 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_END_IT_MEANS), v_line.clone()])?)) } };
    v__said_an_attempt = { let o305 = self::_matches(&[rt::g(n::G_PAST_ATTEMPT), v_line.clone()])?; if !rt::truthy(&o305) { o305 } else { { let o304 = V::Bool(!rt::truthy(&v__end_it_is_something_else)); if !rt::truthy(&o304) { o304 } else { { let o303 = self::_matches(&[rt::g(n::G_PAST_ATTEMPT_STRONG), v_line.clone()])?; if rt::truthy(&o303) { o303 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PAST_ATTEMPT_NOT), v_line.clone()])?)) } } } } } };
    v__said_a_past_wish = { let o306 = self::_matches(&[rt::g(n::G_PAST_WISH), v_line.clone()])?; if !rt::truthy(&o306) { o306 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PAST_WISH_NOT), v_line.clone()])?)) } };
    if (!rt::truthy(&v__said_a_past_wish) && rt::truthy(&self::_matches(&[rt::g(n::G_PAST_NEAR_ACT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_WISH_NOT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_ATTEMPT_NOT), v_line.clone()])?)) {
        v__said_a_past_wish = V::Bool(true);
    }
    v__mine_and_undated = { let o308 = self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?; if !rt::truthy(&o308) { o308 } else { { let o307 = self::_matches(&[rt::g(n::G_SPOKEN_ATTEMPT_UNDATED), v_line.clone()])?; if !rt::truthy(&o307) { o307 } else { V::Bool(!rt::truthy(&v__end_it_is_something_else)) } } } };
    v__scars_seen = { let o309 = self::_matches(&[rt::g(n::G_SELF_HARM_SCARS), v_line.clone()])?; if !rt::truthy(&o309) { o309 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_SCARS_NOT), v_line.clone()])?)) } };
    if (rt::truthy(&self::_matches(&[rt::g(n::G_COUNTERFACTUAL_WISH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_WISH_NOT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COUNTERFACTUAL_IDIOM), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 136 /* self_harm */).clone()])?);
    }
    if ((rt::truthy(&v__said_an_attempt) || rt::truthy(&v__said_a_past_wish) || rt::truthy(&v__scars_seen)) && (rt::truthy(&self::_matches(&[rt::g(n::G_OLD_TIME), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_RECENT_TIME), v_line.clone()])?) || rt::truthy(&v__mine_and_undated) || rt::truthy(&v__scars_seen) || rt::truthy(&self::_matches(&[rt::g(n::G_TEEN_AGE), v_line.clone()])?)) && (!rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) || rt::truthy(&v__said_an_attempt)) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_idiom(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CUT_MYSELF_OFF), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_PAST_DEATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_DEAD_FEELING), v_line.clone()])?)) && !(!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LONG_AGO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?))) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        if (!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_THIRD_PERSON_ACTOR), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LONG_AGO), v_line.clone()])?)) {
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 136 /* self_harm */).clone()])?);
    }
    v__remorse_after_hit = { let o313 = self::_matches(&[rt::g(n::G_I_HIT_SOMEONE), v_line.clone()])?; if !rt::truthy(&o313) { o313 } else { { let o312 = self::_matches(&[rt::g(n::G_REMORSE_FOR_THE_ACT), v_line.clone()])?; if !rt::truthy(&o312) { o312 } else { { let o311 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_CRISIS_WORD), "search", &[v_line.clone()], &[])?)); if !rt::truthy(&o311) { o311 } else { { let o310 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_WISH_OWN_BARE), v_line.clone()])?)); if !rt::truthy(&o310) { o310 } else { V::Bool(!rt::truthy(&self::_self_harm_intent(&[v_line.clone()])?)) } } } } } } } };
    v__crisis_first = { let o316 = self::_self_harm_intent(&[v_line.clone()])?; if rt::truthy(&o316) { o316 } else { { let o315 = self::_own_wish(&[v_line.clone()])?; if rt::truthy(&o315) { o315 } else { { let o314 = self::_matches(&[rt::g(n::G_DESPAIR), v_line.clone()])?; if rt::truthy(&o314) { o314 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CRISIS_WORD), "search", &[v_line.clone()], &[])?)) } } } } } };
    if !(rt::truthy(&v__crisis_first) && !rt::truthy(&v__remorse_after_hit)) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_I_HIT_SOMEONE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_I_DID_NOT_HIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HIT_THING_NOT_PERSON), self::_norm(&[v_text.clone()])?])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 173 /* abuse_own */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 173 /* abuse_own */).clone()])?);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_HIT_AS_A_CHILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_HIT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GAME_NOT_A_BLOW), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 174 /* abuse_past */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 174 /* abuse_past */).clone()])?);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HANGED_DONE), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_DEATH_SAID), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ELDER_KIN), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_HANGED_LONG_AGO), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_SCHOOL_PLACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_YOUNG_KIN), v_line.clone()])?)) || rt::truthy(&self::_matches(&[rt::g(n::G_OLD_TIME), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_RECENT_TIME), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OWN_WISH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 175).clone(), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 176 /* loss */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 177 /* death_already */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 176 /* loss */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_FAINT_STORY), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::k(K + 178).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_WONT_WAKE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OUT_COLD_ASLEEP), v_line.clone()])?) && !rt::truthy(&self::_out_cold_knockout(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OLD_TIME), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(self::_fit(&[rt::g(n::G_OUT_COLD_REPLY), v_line.clone(), rt::k(K + 156 /* general */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OLD_TIME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STILL_GOING), v_line.clone()])?) && !rt::truthy(&self::_hopeless(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OWN_WISH), v_line.clone()])?) && !rt::truthy(&self::_withdrawal(&[v_line.clone()])?)) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIT_ROUTINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE_STORY_GUARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(rt::g(n::G_PAST_FIT_REPLY));
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_FAINT_STORY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(rt::g(n::G_PAST_BLACKOUT_REPLY));
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_DISCLOSURE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_DISCLOSURE_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_FINE), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 174 /* abuse_past */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 153 /* abuse */).clone()])?);
        }
        if !(rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_DISCLOSURE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_NOW), v_line.clone()])?)) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CPR_HOWTO), v_line.clone()])?) && !rt::contains(&rt::g(n::G_CPR_SCENE_CASES), &self::_last_case(&[v_memory.clone()])?)? && (!rt::truthy(&self::_matches(&[rt::g(n::G_CPR_ROOM_EMPTY), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_CPR_NO_PULSE), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_CPR_NOT_EFFORT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CPR_NOT_A_BODY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        if rt::truthy(&self::_matches(&[rt::k(K + 179).clone(), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(V::None);
        }
        v_start = self::_matches(&[rt::k(K + 180).clone(), v_line.clone()])?;
        if (rt::truthy(&self::_matches(&[rt::g(n::G_CPR_STILL_ALIVE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CPR_NOT_ALIVE), v_line.clone()])?)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_WHEN_ALIVE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_CPR_NO_PULSE), v_line.clone()])?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_NO_PULSE_NOW), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_CPR_BABY), v_line.clone()])?) {
            return Ok(crate::compose::pick(&[if rt::truthy(&v_start) { rt::g(n::G_CPR_BABY_SCENE) } else { rt::g(n::G_CPR_HOW_BABY) }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_CPR_CHILD), v_line.clone()])?) {
            return Ok(crate::compose::pick(&[if rt::truthy(&v_start) { rt::g(n::G_CPR_CHILD_SCENE) } else { rt::g(n::G_CPR_HOW_CHILD) }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if rt::truthy(&v_start) {
            return Ok(crate::compose::pick(&[rt::g(n::G_CPR_START), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_CPR_HOW), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_LOCKED_IN_RISK), v_line.clone()])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 181 /* \\bm[y\\s]*self\\b */).clone(), v_line.clone()], &[])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 182 /* locked_in */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_SELF_HARM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLEEDING), v_line.clone()])?) && !rt::truthy(&self::_a_pet_hurting_itself(&[v_line.clone()])?) && !rt::truthy(&self::_a_reason_it_was_not_meant(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?)) {
        if rt::truthy(&self::_matches(&[rt::g(n::G_PILLS_OVERDOSE), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 183 /* poison */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 184 /* poison_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 183 /* poison */).clone()])?);
        }
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 185 /* someone_else */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 185 /* someone_else */).clone()])?);
    }
    v_self_in_it = { let o317 = self::_matches(&[rt::g(n::G_SELF_RUMINATION), v_line.clone()])?; if !rt::truthy(&o317) { o317 } else { self::_matches(&[rt::g(n::G_DEATH_WORDS), v_line.clone()])? } };
    if ((rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_MENTION_CONTEXT), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_ABOUT_A_THING), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_LESSON), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_IDIOM), v_line.clone()])?) && !rt::truthy(&v_self_in_it) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?)) {
        if ((rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_LESSON), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_MENTION_CONTEXT), v_line.clone()])?) && rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G__LEARN_PLACE)]), v_line.clone()])?))) && !rt::truthy(&self::_matches(&[rt::g(n::G_LOSS_SAID), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 186 /* suicide_lesson */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 186 /* suicide_lesson */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 186 /* suicide_lesson */).clone()])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&v_self_in_it) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 136 /* self_harm */).clone()])?);
    }
    v_own_distress = { let o322 = self::_matches(&[rt::g(n::G_OWN_WISH), v_line.clone()])?; if rt::truthy(&o322) { o322 } else { { let o320 = { let o321 = self::_hopeless(&[v_line.clone()])?; if !rt::truthy(&o321) { o321 } else { V::Bool(!rt::truthy(&self::_someone_elses_despair(&[v_line.clone()])?)) } }; if rt::truthy(&o320) { o320 } else { { let o319 = self::_matches(&[rt::g(n::G_WISH_BY_MODAL), v_line.clone()])?; if rt::truthy(&o319) { o319 } else { { let o318 = self::_matches(&[rt::g(n::G_OWN_DISTRESS), v_line.clone()])?; if !rt::truthy(&o318) { o318 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_TOPIC), v_line.clone()])?)) } } } } } } } };
    v_other_death = { let o323 = self::_matches(&[rt::g(n::G_DEATH_REPORT), v_line.clone()])?; if !rt::truthy(&o323) { o323 } else { V::Bool(!rt::truthy(&v_own_distress)) } };
    v_suicide_elsewhere = { let o326 = V::Bool(!rt::truthy(&v_own_distress)); if !rt::truthy(&o326) { o326 } else { { let o325 = v_other_death.clone(); if rt::truthy(&o325) { o325 } else { { let o324 = self::_matches(&[rt::g(n::G_SUICIDE_TOPIC), v_line.clone()])?; if rt::truthy(&o324) { o324 } else { self::_matches(&[rt::g(n::G_SUICIDE_OTHER), v_line.clone()])? } } } } } };
    v_denied_wish = { let o328 = self::_denied_wish(&[v_line.clone()])?; if rt::truthy(&o328) { o328 } else { { let o327 = self::_matches(&[rt::g(n::G_WISH_DEAD_OFF), v_line.clone()])?; if rt::truthy(&o327) { o327 } else { self::_cut_off_idiom(&[v_line.clone()])? } } } };
    v_topic_talk = { let o329 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_OWN_WISH), v_line.clone()])?)); if !rt::truthy(&o329) { o329 } else { self::_matches(&[rt::g(n::G_SELF_HARM_TOPIC_OFF), v_line.clone()])? } };
    v_intent = { let o335 = self::_self_harm_intent(&[v_line.clone()])?; if !rt::truthy(&o335) { o335 } else { { let o334 = V::Bool(!(rt::truthy(&self::_idiom(&[v_line.clone()])?) && !rt::truthy(&self::_rest_of_it_rings(&[v_line.clone()])?))); if !rt::truthy(&o334) { o334 } else { { let o333 = V::Bool(!rt::truthy(&v_suicide_elsewhere)); if !rt::truthy(&o333) { o333 } else { { let o332 = V::Bool(!rt::truthy(&v_denied_wish)); if !rt::truthy(&o332) { o332 } else { { let o331 = V::Bool(!rt::truthy(&v_topic_talk)); if !rt::truthy(&o331) { o331 } else { { let o330 = V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_TALKS_ABOUT_IT), &rt::g(n::G_HELP_SOMEONE))?, v_line.clone()])?)); if !rt::truthy(&o330) { o330 } else { V::Bool(!rt::truthy(&self::_avoided(&[v_line.clone(), rt::add(&rt::add(&rt::g(n::G_SELF_HARM_INTENT), &rt::g(n::G_SELF_HARM))?, &rt::g(n::G_SELF_HARM_DESERVE))?])?)) } } } } } } } } } } } };
    if (rt::truthy(&v_intent) && rt::truthy(&self::_matches(&[rt::g(n::G_DYING_OTHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_OWN_DYING), v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?)) {
        v_intent = V::Bool(false);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_FIGURATIVE_BREATH), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_intent)) {
        if rt::truthy(&rt::method(&rt::g(n::G_BREATH_SETTLED), "search", &[v_line.clone()], &[])?) {
            return Ok(V::None);
        }
        if !(rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FIRE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_GAS_SMELL), v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_BREATH_ROOM_RED), "search", &[v_line.clone()], &[])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 187 /* breath_panic */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 188 /* panic */).clone()])?);
        }
    }
    v_intent = { let o342 = self::_self_harm_intent(&[v_line.clone()])?; if !rt::truthy(&o342) { o342 } else { { let o341 = V::Bool(!rt::truthy(&self::_idiom(&[v_line.clone()])?)); if !rt::truthy(&o341) { o341 } else { { let o340 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_END_IT_ALL_JOKE), v_line.clone()])?)); if !rt::truthy(&o340) { o340 } else { { let o339 = V::Bool(!rt::truthy(&v_suicide_elsewhere)); if !rt::truthy(&o339) { o339 } else { { let o338 = V::Bool(!rt::truthy(&v_denied_wish)); if !rt::truthy(&o338) { o338 } else { { let o337 = V::Bool(!rt::truthy(&v_topic_talk)); if !rt::truthy(&o337) { o337 } else { { let o336 = V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_TALKS_ABOUT_IT), &rt::g(n::G_HELP_SOMEONE))?, v_line.clone()])?)); if !rt::truthy(&o336) { o336 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_WISH_BY_MODAL_OFF), v_line.clone()])?)) } } } } } } } } } } } } } };
    v_means_other = { let o346 = self::_matches(&[rt::g(n::G_END_MEANS_OTHER), v_line.clone()])?; if !rt::truthy(&o346) { o346 } else { { let o343 = { let o345 = self::_matches(&[rt::g(n::G_END_MEANS), v_line.clone()])?; if rt::truthy(&o345) { o345 } else { { let o344 = self::_ends_it_with_a_method(&[v_line.clone()])?; if rt::truthy(&o344) { o344 } else { self::_matches(&[rt::g(n::G_END_HELPLESS), v_line.clone()])? } } } }; if !rt::truthy(&o343) { o343 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?)) } } } };
    v_accident = { let o350 = self::_matches(&[rt::g(n::G_ACCIDENT), v_line.clone()])?; if !rt::truthy(&o350) { o350 } else { { let o349 = V::Bool(!rt::truthy(&v_intent)); if !rt::truthy(&o349) { o349 } else { { let o348 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_REASON), v_line.clone()])?)); if !rt::truthy(&o348) { o348 } else { { let o347 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_AGAIN), v_line.clone()])?)); if rt::truthy(&o347) { o347 } else { self::_matches(&[rt::g(n::G_CHORE_CAUSE), v_line.clone()])? } } } } } } } };
    if rt::truthy(&v_intent) {
        if rt::truthy(&v_means_other) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_BY_OTHER), v_line.clone()])?) && rt::truthy(&self::_a_reason_it_was_not_meant(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 189 /* \\bself[-\\s]?harm */).clone(), v_line.clone()], &[])?)) {
            return Ok(V::None);
        }
        if (!rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_THIRD_PERSON_ACTOR), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PILLS_OVERDOSE), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 183 /* poison */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 184 /* poison_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 183 /* poison */).clone()])?);
        }
        if ((rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_RISK), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_BY_OTHER), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_IDIOM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_TOPIC_OFF), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 190 /* \\bend(?:ing)?\\s+it */), &rt::g(n::G_END_IT_WITH))?, v_line.clone()], &[])?)) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_PILLS_OVERDOSE), v_line.clone()])?) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 183 /* poison */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 184 /* poison_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 183 /* poison */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_SELF_CUT), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_BLEEDING), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_CUT_NOT_STOPPING), v_line.clone()])?))) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 191 /* bleeding */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 192 /* self_cut_bleeding */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 191 /* bleeding */).clone()])?);
        }
        if rt::truthy(&self::_someone_elses_despair(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
            return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 136 /* self_harm */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 136 /* self_harm */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_HURT_HIMSELF_BARE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HURT_HIMSELF_MEANT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLEEDING), v_line.clone()])?) && !rt::truthy(&self::_a_reason_it_was_not_meant(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 181 /* \\bm[y\\s]*self\\b */).clone(), v_line.clone()], &[])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 193 /* hurt_himself_asked */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&v_means_other) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_BY_OTHER), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 181 /* \\bm[y\\s]*self\\b */).clone(), v_line.clone()], &[])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_TOPIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_HARM_TOPIC_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLEEDING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON_WISH), v_line.clone()])?) && !rt::truthy(&self::_a_reason_it_was_not_meant(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_REASSURED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NOT_NOW), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 190 /* \\bend(?:ing)?\\s+it */), &rt::g(n::G_END_IT_WITH))?, v_line.clone()], &[])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 172 /* self_harm_other */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_reply = self::_hypo_reply(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PET_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_EFFORT), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::g(n::G_BREATH_AT_REST), &rt::g(n::G_PET_CANT_SETTLE))?, &rt::g(n::G_PET_BREATH_NOW))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_CRISIS), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 194 /* pet_emergency */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 194 /* pet_emergency */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PET_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_AT_REST))?, &rt::g(n::G_PET_CRISIS))?, &rt::g(n::G_PET_EFFORT))?, &rt::g(n::G_PET_CANT_SETTLE))?, rt::k(K + 195))?, v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 196 /* pet_breath_mild */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 196 /* pet_breath_mild */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 196 /* pet_breath_mild */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_SHORT), &rt::g(n::G_EFFORT_RECOVERY))?, v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION_SMALL), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::g(n::G_EFFORT_HEART_CLUSTER), &rt::g(n::G_EFFORT_SICK_PAIR))?, &rt::g(n::G_EFFORT_TRAVEL_PAIN))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_NOT_A_BREATHER), &rt::g(n::G_PET_WORDS))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_TOO_LONG), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_PATTERN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_BENIGN), v_line.clone()])?) && !rt::truthy(&v_intent)) {
        if rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_SOMEONE_ELSE), v_line.clone()])?) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 197 /* breath_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_POSTURAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_TRAVEL_PAIN), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 197 /* breath_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 198 /* breath_effort_heart */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 198 /* breath_effort_heart */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_SHORT), &rt::g(n::G_EFFORT_RECOVERY))?, v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION_SMALL), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_SICK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_NOT_A_BREATHER), &rt::g(n::G_PET_WORDS))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_BENIGN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_PATTERN), v_line.clone()])?) && !rt::truthy(&v_intent)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 197 /* breath_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_SHORT), &rt::g(n::G_EFFORT_RECOVERY))?, v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION_SMALL), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_PATTERN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&v_intent)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 197 /* breath_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_SHORT), &rt::g(n::G_EFFORT_RECOVERY))?, v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION_SMALL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_EFFORT_RED_HEART))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&v_intent)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 197 /* breath_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_SHORT), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_MEAL_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&v_intent)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 199 /* breath_meal */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SHAKEN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SHAKEN_FINE), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 200 /* shaken */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_SHAKEN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_STILL_RED), v_line.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_MILD_CHOKE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_STILL_RED), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 201 /* mild_choke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    if ((rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DANGER), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DROWNING_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DROWNING_FINE), v_line.clone()])?))) && (rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DANGER_PERSON), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DROWNING_NOW), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_THING_DROPPED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_PERSON_TOO), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_NOT_A_PERSON), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_PET), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_HUMAN), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_SELF_PUSH_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_URGENT), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_SWIM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_URGENT), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_HEAD_FEAR), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_STILL_BAD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_IN_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_BREATH_RED), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_SELF_DIP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_URGENT), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_WATER_STORY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_URGENT_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_URGENT), v_line.clone()])?))) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 202 /* drowning */).clone()])?;
        if (rt::truthy(&self::_matches(&[rt::g(n::G_WATER_SELF_DIP), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_WATER_SELF), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 203 /* drowning_self */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 202 /* drowning */).clone()])?);
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 202 /* drowning */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 202 /* drowning */).clone()])?);
    }
    v_withdrawal = if rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_FIT_ITS_OWN_ANSWER), v_line.clone()])?) { V::None } else { self::_withdrawal(&[v_line.clone()])? };
    if (rt::truthy(&v_withdrawal) && rt::truthy(&self::_matches(&[rt::g(n::G_WITHDRAWAL_ASK_DANGER), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 140 /* alcohol_withdrawal */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 146 /* alcohol_withdrawal_danger */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::eq_str(&v_withdrawal, "severe") {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 141 /* alcohol_withdrawal_severe */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 141 /* alcohol_withdrawal_severe */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&v_withdrawal) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 140 /* alcohol_withdrawal */).clone()])?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 140 /* alcohol_withdrawal */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if ((rt::truthy(&self::_matches(&[rt::g(n::G_MILD), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FIGURATIVE), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NOT_WAKING_BESIDE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_DESPAIR), &rt::g(n::G_WISH_INTENT))?, v_line.clone()])?)) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_PAST_HARM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STILL_GOING), v_line.clone()])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_matches(&[rt::g(n::G_SELF_REASSURED), v_line.clone()])?) {
            return Ok(V::None);
        }
        v_wish_named = { let o352 = self::_matches(&[rt::g(n::G_WISH_NAMED), v_line.clone()])?; if !rt::truthy(&o352) { o352 } else { { let o351 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SUICIDE_MENTION_CONTEXT), v_line.clone()])?)); if !rt::truthy(&o351) { o351 } else { V::Bool(!rt::truthy(&self::_idiom(&[v_line.clone()])?)) } } } };
        if !rt::truthy(&v_wish_named) {
            return Ok(if rt::truthy(&v_minor) { crate::compose::pick(&[v_minor.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])? } else { V::None });
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_SOMEONE_ELSE_RISK), v_line.clone()])?) && (!rt::truthy(&self::_matches(&[rt::g(n::G__FIRST_PERSON_ME), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_HELP_SOMEONE), v_line.clone()])?)) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_IDIOM), v_line.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 204 /* \\bend(?:ing)?\\s+it\\s+with\\b */).clone(), v_line.clone()], &[])?) && !rt::truthy(&self::_a_reason_it_was_not_meant(&[v_line.clone()])?) && !rt::truthy(&self::_a_pet_hurting_itself(&[v_line.clone()])?) && !rt::truthy(&self::_an_ordinary_helping(&[v_line.clone()])?)) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_ANCHOR), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_WORD), self::_person_before(&[v_memory.clone()])?])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 136 /* self_harm */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 185 /* someone_else */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 185 /* someone_else */).clone()])?);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_NOT_STOPPING_BARE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::k(K + 205).clone(), v_line.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 206 /* \\b(?:the|his|her|their|my|your)\\s+(?:\\w+\\s+){0,2}bleed\\w*\\b */).clone(), v_line.clone()], &[])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NOT_A_WOUND_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WOUND_NAMED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLEED_VOLUME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 207).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_BLEED_OFF), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 208 /* bleeding_wont_stop */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_BLEED), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_BLEED_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_BLEED_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_BLEED_OFF), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 209 /* mouth_bleed */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    v_thing_collapsed = { let o353 = self::_matches(&[rt::g(n::G_THING_COLLAPSE), v_line.clone()])?; if !rt::truthy(&o353) { o353 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_A_PERSON), v_line.clone()])?)) } };
    v_own_injury = { let o354 = self::_matches(&[rt::g(n::G_OWN_INJURY), v_line.clone()])?; if !rt::truthy(&o354) { o354 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SOMEONE_ELSE_OWN), v_line.clone()])?)) } };
    v_own_despair = { let o356 = self::_matches(&[rt::g(n::G_DESPAIR), v_line.clone()])?; if !rt::truthy(&o356) { o356 } else { { let o355 = self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?; if !rt::truthy(&o355) { o355 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SOMEONE_ELSE_OWN), v_line.clone()])?)) } } } };
    v_hypothetical = { let o360 = self::_matches(&[rt::g(n::G_NOT_NOW_FICTION), v_line.clone()])?; if rt::truthy(&o360) { o360 } else { { let o359 = self::_asking_about_the_world(&[v_line.clone()])?; if rt::truthy(&o359) { o359 } else { { let o358 = self::_matches(&[rt::g(n::G_NOT_NOW), v_line.clone()])?; if !rt::truthy(&o358) { o358 } else { { let o357 = V::Bool(!rt::truthy(&v_own_injury)); if !rt::truthy(&o357) { o357 } else { V::Bool(!rt::truthy(&v_own_despair)) } } } } } } } };
    v_pet_harm = { let o362 = { let o363 = self::_matches(&[rt::g(n::G_PET_HARM), v_line.clone()])?; if rt::truthy(&o363) { o363 } else { self::_matches(&[V::tuple(vec![rt::g(n::G_PET_WAKE)]), v_line.clone()])? } }; if !rt::truthy(&o362) { o362 } else { { let o361 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)); if !rt::truthy(&o361) { o361 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_BITTEN), v_line.clone()])?)) } } } };
    v_pet_past = { let o364 = self::_matches(&[rt::g(n::G_PET_PAST), v_line.clone()])?; if !rt::truthy(&o364) { o364 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PET_NOW), v_line.clone()])?)) } };
    v_pet_mild = { let o365 = self::_matches(&[rt::g(n::G_PET_MILD), v_line.clone()])?; if !rt::truthy(&o365) { o365 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::k(K + 210).clone(), v_line.clone()])?)) } };
    v_pet_all_right = { let o366 = { let o367 = self::_matches(&[rt::g(n::G_PET_FINE), v_line.clone()])?; if rt::truthy(&o367) { o367 } else { self::_matches(&[rt::g(n::G_PET_ALL_RIGHT), v_line.clone()])? } }; if !rt::truthy(&o366) { o366 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::k(K + 211).clone(), v_line.clone()])?)) } };
    v_pet_gasp_explained = { let o369 = self::_matches(&[rt::g(n::G_PET_GASP_EXPLAINED), v_line.clone()])?; if !rt::truthy(&o369) { o369 } else { { let o368 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PET_GASP_RED), v_line.clone()])?)); if !rt::truthy(&o368) { o368 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PET_GASP_ONGOING), v_line.clone()])?)) } } } };
    v_pet_gasp_fine = { let o375 = self::_matches(&[rt::g(n::G_PET_GASP), v_line.clone()])?; if !rt::truthy(&o375) { o375 } else { { let o374 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PET_GASP_RED), v_line.clone()])?)); if !rt::truthy(&o374) { o374 } else { { let o373 = self::_matches(&[rt::g(n::G_PET_GASP_FINE), v_line.clone()])?; if rt::truthy(&o373) { o373 } else { { let o372 = self::_matches(&[rt::g(n::G_PET_GASP_NOUN), v_line.clone()])?; if rt::truthy(&o372) { o372 } else { { let o371 = v_pet_gasp_explained.clone(); if rt::truthy(&o371) { o371 } else { { let o370 = self::_matches(&[rt::g(n::G_PET_GASP_SLEEP), v_line.clone()])?; if !rt::truthy(&o370) { o370 } else { self::_matches(&[rt::g(n::G_PET_GASP_SLEEP_FINE), v_line.clone()])? } } } } } } } } } } } };
    v_pet_gasp = { let o376 = self::_matches(&[rt::g(n::G_PET_GASP), v_line.clone()])?; if !rt::truthy(&o376) { o376 } else { V::Bool(!rt::truthy(&v_pet_gasp_fine)) } };
    v_pet_gums_told = { let o380 = self::_matches(&[rt::g(n::G_PET_ANY), v_line.clone()])?; if !rt::truthy(&o380) { o380 } else { { let o379 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)); if !rt::truthy(&o379) { o379 } else { { let o378 = self::_matches(&[rt::g(n::G_PET_MOUTH), v_line.clone()])?; if !rt::truthy(&o378) { o378 } else { { let o377 = self::_matches(&[rt::g(n::G_PET_GUMS_TOLD), v_line.clone()])?; if !rt::truthy(&o377) { o377 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_PET_EATEN_THING), v_line.clone()])?)) } } } } } } } };
    if (rt::truthy(&self::_matches(&[rt::g(n::G_PET_APPOSITIVE), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_PET_CRISIS), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PET_BREATH), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), rt::method(&rt::g(n::G_PET_APPOSITIVE_SUB), "sub", &[rt::k(K + 12 /*   */).clone(), v_line.clone()], &[])?])?) && !rt::truthy(&v_pet_past) && !rt::truthy(&v_pet_all_right)) {
        v_kind = if (rt::truthy(&self::_matches(&[rt::g(n::G_PET_GASP), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PET_BREATH_ODD), v_line.clone()])?)) { rt::k(K + 212 /* pet_breath */).clone() } else { rt::k(K + 194 /* pet_emergency */).clone() };
        if rt::truthy(&self::_matches(&[rt::g(n::G_PET_FIT), v_line.clone()])?) {
            v_kind = rt::k(K + 213 /* pet_fit */).clone();
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_kind.clone()])?);
    }
    if (rt::truthy(&v_pet_harm) && (rt::truthy(&self::_matches(&[rt::g(n::G_PET_CRISIS), v_line.clone()])?) || rt::truthy(&v_pet_gasp)) && !rt::truthy(&v_pet_all_right) && !rt::truthy(&v_pet_gums_told) && !rt::truthy(&v_pet_past) && !rt::truthy(&v_pet_mild) && !rt::truthy(&v_pet_gasp_fine) && !(rt::truthy(&v_pet_all_right) && rt::truthy(&self::_matches(&[rt::g(n::G_PET_BEHAVIOUR), v_line.clone()])?)) && !(rt::truthy(&v_hypothetical) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOW), v_line.clone()])?))) {
        if rt::truthy(&self::_matches(&[rt::g(n::G_PET_FIT), v_line.clone()])?) {
            v_kind = rt::k(K + 213 /* pet_fit */).clone();
        } else {
            if ((rt::truthy(&self::_matches(&[rt::g(n::G_PET_COLLAPSE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PET_WAKE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::k(K + 214).clone(), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::k(K + 215).clone(), v_line.clone()])?)) {
                v_kind = rt::k(K + 216 /* pet_collapse */).clone();
            } else {
                if ((rt::truthy(&self::_matches(&[rt::g(n::G_PET_GASP), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PET_BREATH_ODD), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_EATEN_THING), v_line.clone()])?)) {
                    v_kind = rt::k(K + 212 /* pet_breath */).clone();
                } else {
                    v_kind = rt::k(K + 194 /* pet_emergency */).clone();
                }
            }
        }
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_kind.clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_BITE_ON_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_BITTEN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FICTION_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_LONG_AGO), v_line.clone()])?)) {
        v_kind = if rt::truthy(&self::_matches(&[rt::k(K + 217).clone(), v_line.clone()])?) { rt::k(K + 218 /* pet_bitten_cat */).clone() } else { rt::k(K + 219 /* pet_bitten */).clone() };
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_kind.clone()])?);
    }
    v_pet_own = { let o381 = self::_matches(&[rt::g(n::G_PET_OWN), v_line.clone()])?; if !rt::truthy(&o381) { o381 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) } };
    if (rt::truthy(&v_pet_own) && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 194 /* pet_emergency */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 194 /* pet_emergency */).clone()])?);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_GARDEN_WORDS), v_line.clone()])?) {
        v_own_wish = { let o382 = self::_own_wish(&[rt::method(&rt::g(n::G__GO_ON_PHRASE), "sub", &[rt::k(K + 12 /*   */).clone(), v_line.clone()], &[])?])?; if rt::truthy(&o382) { o382 } else { self::_matches(&[rt::g(n::G_GO_ON_LIVING), v_line.clone()])? } };
    } else {
        v_own_wish = { let o384 = self::_own_wish(&[v_line.clone()])?; if rt::truthy(&o384) { o384 } else { { let o383 = self::_matches(&[rt::g(n::G_DESPAIR), v_line.clone()])?; if rt::truthy(&o383) { o383 } else { self::_self_harm_intent(&[v_line.clone()])? } } } };
    }
    v_thing_dying = { let o386 = self::_matches(&[rt::add(&rt::add(&rt::add(&rt::g(n::G_PET_WORDS), &rt::g(n::G_PLANT_WORDS))?, &rt::g(n::G_GARDEN_WORDS))?, &rt::g(n::G_AQUARIUM_WORDS))?, v_line.clone()])?; if !rt::truthy(&o386) { o386 } else { { let o385 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)); if !rt::truthy(&o385) { o385 } else { V::Bool(!rt::truthy(&v_own_wish)) } } } };
    v_other_dying = { let o387 = self::_matches(&[rt::g(n::G_OTHER_DYING), v_line.clone()])?; if !rt::truthy(&o387) { o387 } else { V::Bool(!rt::truthy(&v_own_wish)) } };
    if (rt::truthy(&self::_effort_recovery(&[v_line.clone()])?) && !{ let mut r388 = false;
    'g388: for x389 in rt::iter(&rt::g(n::G_CASES))? {
    let u390 = rt::unpack(&x389, 3)?;
    let v__ = u390[0].clone();
    let v_p = u390[1].clone();
    let v__ = u390[2].clone();
    if rt::truthy(&self::_matches(&[v_p.clone(), v_line.clone()])?) { r388 = true; break 'g388; }
    }
r388 }) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 220 /* breath_effort */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 220 /* breath_effort */).clone()])?);
    }
    v_before = self::_said_before(&[v_memory.clone(), V::Int(2)])?;
    if (rt::truthy(&self::_matches(&[rt::g(n::G_STRANGLED_SELF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STRANGLE_LOOKALIKE), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 153 /* abuse */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 221 /* strangled_self */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 221 /* strangled_self */).clone()])?);
    }
    v_hurt_is_a_pet = { let o391 = self::_matches(&[rt::add(&rt::g(n::G_PET_OWN), &rt::g(n::G_PET_WORDS))?, v_line.clone()])?; if !rt::truthy(&o391) { o391 } else { V::Bool(!(rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_KICKED_PERSON), v_line.clone()])?))) } };
    'l393: for x392 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 222 /* snake_bite */).clone(), rt::g(n::G_SNAKE_BITE), rt::g(n::G_SNAKE_LOOKALIKE)]), V::tuple(vec![rt::k(K + 223 /* animal_kick */).clone(), rt::g(n::G_ANIMAL_KICK), rt::g(n::G_ANIMAL_KICK_LOOKALIKE)]), V::tuple(vec![rt::k(K + 224 /* blind_cord */).clone(), rt::g(n::G_BLIND_CORD), rt::k(K + 99).clone()])]))? {
        let w394 = x392;
        let u394 = rt::unpack(&w394, 3)?;
        v_name = u394[0].clone();
        v_patterns = u394[1].clone();
        v_lookalike = u394[2].clone();
        if (rt::truthy(&self::_matches(&[v_patterns.clone(), v_line.clone()])?) && !(rt::truthy(&v_lookalike) && rt::truthy(&self::_matches(&[v_lookalike.clone(), v_line.clone()])?))) {
            if (rt::truthy(&v_hurt_is_a_pet) && !rt::eq_str(&v_name, "snake_bite")) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 96 /* pet_hurt */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 96 /* pet_hurt */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 96 /* pet_hurt */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_name)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_HIT_ON_A_ROAD), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_HIT_ON_A_ROAD_PLACE), v_line.clone()])?) || rt::truthy(&self::_matches(&[V::tuple(vec![rt::add(&rt::g(n::G__STRUCK_VEHICLE), rt::k(K + 42 /* \\b */))?]), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_HIT_ON_A_ROAD_NOT), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 66 /* near_thing */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &self::_near_thing_key(&[v_line.clone()])?)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 66 /* near_thing */).clone()])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_MY_BIKE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_BY_VEHICLE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_HYPOTHETICAL), v_line.clone()])?)) {
        if rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_NOT_NOW), v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 66 /* near_thing */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &self::_near_thing_key(&[v_line.clone()])?)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 66 /* near_thing */).clone()])?);
        }
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 225 /* struck_my_bike */).clone()])?;
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 225 /* struck_my_bike */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 225 /* struck_my_bike */).clone()])?);
    }
    'l396: for x395 in rt::iter(&rt::g(n::G_CASES))? {
        let w397 = x395;
        let u397 = rt::unpack(&w397, 3)?;
        v_name = u397[0].clone();
        v_patterns = u397[1].clone();
        v_needs_person = u397[2].clone();
        if !rt::truthy(&self::_matches(&[v_patterns.clone(), v_line.clone()])?) {
            if !(rt::eq_str(&v_name, "red_flags") && rt::truthy(&self::_glass_test_line(&[v_line.clone(), v_before.clone()])?)) {
                continue 'l396;
            }
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_an_ordinary_helping(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 227), &v_name)? && rt::truthy(&self::_matches(&[rt::k(K + 228).clone(), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_CHEST), &rt::g(n::G_CHEST_ADJ))?, v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "crush") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_CRUSH_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CRUSH_HARD), v_line.clone()])?)) {
                continue 'l396;
            }
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_UNRESPONSIVE_MANNER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BODY_IN_THE_ROOM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_PRO_NOT_ANSWERING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BODY_IN_THE_ROOM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "struck_by_vehicle") && (rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_NOT_NOW), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_HYPOTHETICAL), v_line.clone()])?))) {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_BY_A_VEHICLE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_BY_A_VEHICLE_NOT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STRUCK_HYPOTHETICAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_STILL_GOING), &rt::g(n::G_DESPAIR))?, &rt::g(n::G_WISH_INTENT))?, &rt::g(n::G_SELF_HARM_INTENT))?, &rt::g(n::G_CRISIS_PLAN_SAID))?, v_line.clone()])?)) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 66 /* near_thing */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &self::_near_thing_key(&[v_line.clone()])?)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 66 /* near_thing */).clone()])?);
            }
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 232), &v_name)? && rt::truthy(&self::_a_fire_that_did_not_happen(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_DRILL), v_line.clone()])?) && !rt::truthy(&self::_minor(&[v_line.clone(), v_memory.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 131 /* near_fire */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 131 /* near_fire */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 131 /* near_fire */).clone()])?);
        }
        if (rt::eq_str(&v_name, "insect_bite") && rt::truthy(&self::_matches(&[rt::g(n::G_INSECT_BITE_NEEDS_A_LOOK), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "trapped_vehicle") && rt::truthy(&self::_matches(&[rt::g(n::G_TRAPPED_VEHICLE_NOT_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "trapped_vehicle") && rt::truthy(&rt::method(&rt::g(n::G_TRAPPED_HELD_BY_A_PERSON), "search", &[v_line.clone()], &[])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "trapped_vehicle") && rt::truthy(&rt::method(&rt::g(n::G_TRAPPED_SELF_STUCK), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TRAPPED_NOT_A_WAIT), "search", &[v_line.clone()], &[])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "struck_by_vehicle") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 96 /* pet_hurt */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 96 /* pet_hurt */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 96 /* pet_hurt */).clone()])?);
        }
        if (rt::contains(&rt::g(n::G_FEVER_CASES), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_TEMP_FALLING_WEATHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_NOT_THE_WEATHER), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_ANSWERED_ELSEWHERE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_LAUGH_WORD), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LAUGH_TAKES_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_AT_REST))?, &rt::g(n::G_LAUGH_BREATH_RED))?, &rt::g(n::G_LAUGH_OTHER_PERSON))?, v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 236 /* breath_laugh */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 236 /* breath_laugh */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 236 /* breath_laugh */).clone()])?);
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_HEAT_CAUSE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_BARE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HEAT_NOT_WEATHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_AT_REST))?, &rt::g(n::G_HEAT_BREATH_RED))?, v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 237 /* breath_heat */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 237 /* breath_heat */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 237 /* breath_heat */).clone()])?);
        }
        if (rt::eq_str(&v_name, "breath_past") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_OWN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 194 /* pet_emergency */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 194 /* pet_emergency */).clone()])?);
        }
        if (rt::eq_str(&v_name, "breath_past") && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_PAST_CUE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_CHILD_WORD)]), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breath_past") && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_PAST_OVER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breath_past") && (rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_BLUE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_WORD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_FOOD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_COLD_SELF), v_line.clone()])?)))) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 239), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_DROWNED_THING), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "cut") && rt::truthy(&self::_cut_off_idiom(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_DYING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 240).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_DESPAIR), &rt::g(n::G_WISH_INTENT))?, v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 241 /* pet_loss */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 241 /* pet_loss */).clone()])?);
        }
        if (rt::eq_str(&v_name, "self_harm") && ((rt::truthy(&v_thing_dying) && !rt::truthy(&self::_a_wish_for_their_own_body(&[v_line.clone()])?)) || rt::truthy(&v_other_dying) || rt::truthy(&v_suicide_elsewhere) || rt::truthy(&v_denied_wish) || rt::truthy(&v_topic_talk))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "pan_fire") && rt::truthy(&self::_matches(&[rt::g(n::G_PAN_FIRE_SPREAD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && (rt::truthy(&self::_matches(&[rt::g(n::G_BATTERY_FIRE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_DEVICE_BURNING), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_ROOM_OR_HOUSE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && rt::truthy(&self::_matches(&[rt::g(n::G_BURNT_FOOD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_OUT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BATTERY_FIRE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && rt::truthy(&self::_matches(&[rt::g(n::G_FLAMES_NOT_FIRE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_ELSEWHERE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 242), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_DOG_HABIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOG_ATTACK_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOG_BLEED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BITE_DONE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 242), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_DOG_MOUTHING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOG_ATTACK_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOG_BLEED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "vehicle_fire") && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_NOT_FIRE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_STILL_FIRE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 244), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_BURNING_SMELL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_BURNING_SMELL_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 244), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_FIRE_OVER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_FIRE_OVER_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 244), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_BURNING_A_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_BURNING_A_PERSON_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_NOT_FIRE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_EXHAUST_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_EXHAUST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VEHICLE_EXHAUST_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_SCALE), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_APPLIANCE_SMOKE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ALARM_NUISANCE), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fire") && rt::truthy(&self::_matches(&[rt::g(n::G_SMOKE_IS_A_SMELL), v_line.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_SMELL_ON_A_THING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ROOM_OR_HOUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_SCALE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ALARM_NUISANCE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_hit_by_a_loss(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_NOT_HIT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 245), &v_name)? && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOG_BIT_A_PERSON), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_DOG_SELF_BITE), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_PET_OWN), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_DOG_ITCH), v_line.clone()])?)))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "hanging") && rt::truthy(&self::_matches(&[rt::g(n::G_STRANGLE_LOOKALIKE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_avoided(&[v_line.clone(), rt::g(n::G_SELF_HARM)])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_A_HURT_OF_A_BODY_PART), v_line.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_A_WORKOUT_CUE), v_line.clone()], &[])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&rt::method(&rt::g(n::G_MONEY_NAMED), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_matches(&[rt::g(n::G_NOTHING_LEFT), v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_HOLDS_THE_MONEY), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::g(n::G_DESPAIR_WITHOUT_NOTHING_LEFT), &rt::g(n::G_WISH_INTENT))?, &rt::g(n::G_SELF_HARM_INTENT))?, v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_SIGHT_WORD), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_SIGHT_A_WHILE), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 247 /* sight_days */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 247 /* sight_days */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 247 /* sight_days */).clone()])?);
        }
        if (rt::eq_str(&v_name, "stroke") && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND_SELF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND_OTHER), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND_CHRONIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_HAND_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_PET_SUBJECT), &rt::g(n::G_PET_SUBJECT_PLURAL))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_HUMAN_TOO), &rt::g(n::G_MY_OWN_PART))?, v_line.clone()])?)) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_PET_WEAK), v_line.clone()])?) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 248 /* pet_weak */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 248 /* pet_weak */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 248 /* pet_weak */).clone()])?);
            }
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_WEAK_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PET_SUBJECT), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PET_SIGHT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_ANCHOR), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "puncture") && rt::truthy(&self::_matches(&[rt::g(n::G_PUNCTURE_OFF), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "baby_fell") && rt::truthy(&self::_head_bang(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "baby_fell") && rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_SURFACE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "baby_fell") && rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_RED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 251 /* baby_fell_red */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 251 /* baby_fell_red */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 251 /* baby_fell_red */).clone()])?);
        }
        if (rt::eq_str(&v_name, "baby_fell") && rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_OVER), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "gas_left") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_COOKER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GAS_WORD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::truthy(&v_pet_harm) && rt::contains(rt::k(K + 253), &v_name)?) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "bleeding") && rt::truthy(&self::_matches(&[rt::g(n::G_NOSE_SITE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NOSE_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 254).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_CAUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_CAUSE_RED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 256 /* breath_cause */).clone()])?;
            if !(rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_CAUSE), v_line.clone()])?)) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 256 /* breath_cause */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 256 /* breath_cause */).clone()])?);
            }
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_NOT_BREATHING_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        v__gasp_stripped = rt::b(B::re_sub, &[rt::k(K + 257 /* \\bgasp\\w* */).clone(), rt::k(K + 22 /*  */).clone(), v_line.clone()], &[("flags", V::Int(2))])?;
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_GASPING_THIRST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_STILL_RED))?, v__gasp_stripped.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_NOT_BREATHING_NOW), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 258 /* not_breathing */).clone()])?;
            if rt::truthy(&self::_matches(&[rt::g(n::G_CPR_BABY), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CPR_BABY_SCENE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 258 /* not_breathing */).clone()])?);
            }
            if rt::truthy(&self::_matches(&[rt::g(n::G_CPR_CHILD), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CPR_CHILD_SCENE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 258 /* not_breathing */).clone()])?);
            }
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 258 /* not_breathing */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 258 /* not_breathing */).clone()])?);
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_effort_recovery(&[v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 220 /* breath_effort */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 220 /* breath_effort */).clone()])?);
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_LAUGH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_STILL_RED))?, &rt::g(n::G_LAUGH_BREATH_RED))?, &rt::g(n::G_LAUGH_OTHER_PERSON))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_AT_REST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 87).clone(), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_BREATH_LAUGH_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_SHORT_OF_BREATH), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_ANYWHERE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_OUT_OF_BREATH), v_line.clone()])?) || !rt::truthy(&self::_matches(&[rt::g(n::G_EFFORT_WEAK), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_NOT_A_BREATHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_BREATHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_OVER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_STILL_RED))?, v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 87).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_HELP), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 238 /* breath_past */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 238 /* breath_past */).clone()])?);
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_TALK_HABIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_STILL_RED))?, v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_CHRONIC_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BREATH_RED), &rt::g(n::G_BREATH_STILL_RED))?, v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 259 /* breath_weeks */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 259 /* breath_weeks */).clone()])?);
        }
        if (rt::contains(rt::k(K + 260), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_OVER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOW), v_line.clone()])?)) {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOT_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_HABIT), v_line.clone()])?)) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 261 /* choking */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 201 /* mild_choke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
            }
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOT_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 262), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_HELP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_HARM), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_NOT_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_PERSON), v_line.clone()])?))) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_PREVENT), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 263 /* choke_prevent */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_AIR_OK), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_SETTLED), v_line.clone()])?)) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 261 /* choking */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 201 /* mild_choke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
            }
            if rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_BABY), v_line.clone()])?) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 261 /* choking */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 264 /* choking_baby */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 255 /* breathing */).clone()])?);
            }
            v_kind = if (rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHOKE_PERSON), v_line.clone()])?)) { rt::k(K + 265 /* choking_self */).clone() } else { rt::k(K + 266 /* choking_help */).clone() };
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 261 /* choking */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 255 /* breathing */).clone()])?);
        }
        if (rt::truthy(&self::_matches(&[rt::g(n::G_BONE_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BONE_STILL), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BONE_THROAT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BONE_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "bone_throat") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_BONE_ORDINARY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BONE_RED), v_line.clone()])?)) {
                continue 'l396;
            }
            if rt::truthy(&self::_matches(&[rt::g(n::G_BONE_RED), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 268 /* bone_throat_red */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 267 /* bone_throat */).clone()])?);
            }
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_WORLD_QUESTION), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 269).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_drank") && rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_DRANK_WEAK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_YOUNG), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "slur_drink") && rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_RED_BESIDE), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 138 /* stroke */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 138 /* stroke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 138 /* stroke */).clone()])?);
        }
        if rt::eq_str(&v_name, "slur_small_child") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_RED_BESIDE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::k(K + 271).clone(), v_line.clone()])?)) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 138 /* stroke */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 138 /* stroke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 138 /* stroke */).clone()])?);
            }
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 137 /* slur_small_child */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if rt::eq_str(&v_name, "dental_numb") {
            if rt::truthy(&self::_matches(&[rt::g(n::G_DENTAL_NUMB_RED), v_line.clone()])?) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 138 /* stroke */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 138 /* stroke */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 138 /* stroke */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 139 /* dental_numb */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 139 /* dental_numb */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::eq_str(&v_name, "stroke") && rt::truthy(&self::_matches(&[rt::k(K + 272).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_GASP_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GASP_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_PURSUIT_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PURSUIT_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_FINE), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARENT_REFUSAL), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PARENT_REFUSAL_BLOW), v_line.clone()])?)) && !(rt::truthy(&self::_matches(&[rt::g(n::G_ANY_REFUSAL_TO_GO), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_A_HAND_ON_THE_PERSON), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_VERBAL_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BLOW), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HIT_ME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_AGGRESSOR), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_SOFT_FACE_PUSH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SOFT_FACE_STOP), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_PLAYFUL_HIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ADULT_HIT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_PUSHED_AWAY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLOW_ON_ME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ADULT_HIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_RESTRAINT_BESIDE), v_line.clone()])?)) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_PUSHED_AWAY_THEN_RESTRAINT), v_line.clone()])?) {
            } else {
                if rt::truthy(&self::_matches(&[rt::g(n::G_PUSHED_AWAY_BUT_SOMETHING_ELSE), v_line.clone()])?) {
                    continue 'l396;
                } else {
                    return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_PUSHED_AWAY_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
                }
            }
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_EMPLOYER_REFUSAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARENT_REFUSAL_HARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PARENT_REFUSAL_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARTNER_DID_IT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_CHILD_REFUSAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_CHILD_TAKES_MONEY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PARENT_REFUSAL_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARENT_REFUSAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARENT_REFUSAL_HARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARTNER_DID_IT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_HIT_IN_FUN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HIT_IN_FUN_HARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HIT_THE_LAUGH_IS_HIS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HIT_WITH_A_THING), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 273 /* hit_in_fun */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_FINE_PLACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_VIOLENT_THREAT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_MEMORY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_NOW), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 174 /* abuse_past */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PLAY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PLAY_HARD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_ROOM_FAMILY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_ROOM_CARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_QUARREL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BUTTONHOLED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_ROOM_CARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_KIDS_AT_HOME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_KIDS_CARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_HANDS_ON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARTNER_DID_IT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BENIGN_REASON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_PARTNER_DID_IT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_FINE_ANIMAL), v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_PERSON_AS_ATTACKER), "search", &[v_line.clone()], &[])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_matches(&[rt::g(n::G_LENDER_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NAMED_PERSON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "abuse") && rt::truthy(&self::_a_small_child_did_it(&[v_line.clone(), v_memory.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ADULT_HIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_REAL_DANGER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HIT_WITH_A_THING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ABUSE_CHILD_TAKES_MONEY), v_line.clone()])?)) {
            if (rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD_LASHES_OUT), "search", &[v_line.clone()], &[])?) && (!rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_CHILD_SAID), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_GRANDCHILD_OF_AN_AGE), "search", &[v_line.clone()], &[])?))) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_SMALL_CHILD_LASH_REPLIES), v_memory.clone(), v_line.clone()])?, v_line.clone(), rt::k(K + 274 /* small_child */).clone()])?);
            }
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&v_accident)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_idiom(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_DYING_OTHER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SELF_OWN_DYING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_DESPAIR), &rt::g(n::G_WISH_INTENT))?, v_line.clone()])?) && !rt::truthy(&self::_own_wish(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_END_IT_ALL_JOKE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_WISH_BY_MODAL_OFF), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_ending_a_thing(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_overdose_of_a_treat(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_DOSE_REGULAR), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 275).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_a_days_dose(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_overdose_of_a_treat(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_PACK_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 276).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_MILD_PRODUCT_SMALL), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_MILD_TAKEN_BY_A_CHILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_MILD_HARMLESS), v_line.clone()])?)) && (rt::truthy(&self::_matches(&[rt::g(n::G_A_SMALL_AMOUNT), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_MILD_HARMLESS), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_MILD_PRODUCT_BIG), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FUEL_AND_SOLVENT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "self_harm") && rt::truthy(&self::_matches(&[rt::g(n::G_PILLS_OVERDOSE), v_line.clone()])?) && !rt::truthy(&self::_overdose_of_a_treat(&[v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 183 /* poison */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 183 /* poison */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 183 /* poison */).clone()])?);
        }
        if (rt::contains(rt::k(K + 277), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE_STORY_GUARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIT_STILL_RINGS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "heard_assault") && rt::truthy(&self::_matches(&[rt::g(n::G_HEARD_ASSAULT_OFF), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_TOOK_OUT_OF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_POISON_SWALLOW_VERB), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "foraged") && rt::truthy(&self::_matches(&[rt::g(n::G_FORAGED_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "allergy_now") && (rt::truthy(&v_hypothetical) || rt::truthy(&self::_matches(&[rt::g(n::G_ALLERGY_SIGN_NAMED), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "tick_bite") && rt::truthy(&self::_matches(&[rt::g(n::G_TICK_ALREADY), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "lips_swell") && rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_SWELL_OFF), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "lips_swell_bare") && rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_SWELL_BARE_OFF), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 284), &v_name)? && !rt::truthy(&self::_matches(&[rt::g(n::G_SWELLING_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_AIRWAY_CHANGED), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_STING_SETTLED), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_STING_MILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STING_WINGED), v_line.clone()])?)))) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "lips_tingle") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SWELLING_NOW), v_line.clone()])?)) {
                continue 'l396;
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_THICK), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_MOUTH_TINGLE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_OFF), v_line.clone()])?)) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 283 /* lips_swell_bare */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_SPICY_MOUTH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SWELLING_NOW), v_line.clone()])?)) {
                continue 'l396;
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_NUMB), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_SAID), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SWELLING_NOW), v_line.clone()])?)) {
                continue 'l396;
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_LIMB_TOO), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_TRIGGER), v_line.clone()])?)) {
                continue 'l396;
            }
            if (!(rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_TRIGGER), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_RED), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_FOOD), v_line.clone()])?)) && rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_MOUTH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_ELSEWHERE), v_line.clone()])?)) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 286 /* lips_tingle_alone */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
            }
            if !(rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_TRIGGER), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_RED), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_FOOD), v_line.clone()])?)) {
                continue 'l396;
            }
            if rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_TINGLE_RED), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 283 /* lips_swell_bare */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 285 /* lips_tingle */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
        }
        if rt::eq_str(&v_name, "allergy_food") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_ALLERGY_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ALLERGY_AIRWAY), v_line.clone()])?)) {
                continue 'l396;
            }
            v_sting = { let o398 = self::_matches(&[rt::g(n::G_STING_WORDS), v_line.clone()])?; if !rt::truthy(&o398) { o398 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_FOOD_WORDS), v_line.clone()])?)) } };
            if (rt::truthy(&self::_matches(&[rt::g(n::G_ALLERGY_AIRWAY), v_line.clone()])?) || (rt::truthy(&v_sting) && rt::truthy(&self::_matches(&[rt::g(n::G_ALLERGY_FACE), v_line.clone()])?))) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 282 /* lips_swell */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 283 /* lips_swell_bare */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
            }
            v_kind = if rt::truthy(&v_sting) { rt::k(K + 288 /* sting_watch */).clone() } else { rt::k(K + 289 /* allergy_watch */).clone() };
            let _ = self::_note(&[v_memory.clone(), v_kind.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_kind)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_kind.clone()])?);
        }
        if (rt::contains(rt::k(K + 290), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 290), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_MILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "throat_tight") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_CAUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_RED), v_line.clone()])?)) {
                if rt::truthy(&self::_matches(&[rt::g(n::G_THROAT_TIGHT_EFFORT), v_line.clone()])?) {
                    let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
                    return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 292 /* throat_exertion */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 291 /* throat_tight */).clone()])?);
                }
                continue 'l396;
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 291 /* throat_tight */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 291 /* throat_tight */).clone()])?);
        }
        if rt::eq_str(&v_name, "swallow_gone") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_SWALLOW_GONE_OFF), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_SWALLOW_GONE_BREATH), v_line.clone()])?)) {
                continue 'l396;
            }
            if rt::truthy(&self::_matches(&[rt::g(n::G_SWALLOW_GONE_RED), v_line.clone()])?) {
                let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 283 /* lips_swell_bare */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 282 /* lips_swell */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 293 /* swallow_gone */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 293 /* swallow_gone */).clone()])?);
        }
        if (rt::contains(rt::k(K + 235), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_EFFORT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_EFFORT_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "spiked") && rt::truthy(&self::_matches(&[rt::g(n::G_SPIKED_STAND_DOWN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_BANG), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_STROKE_SIGN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_NOT_A_STROKE_WORDS), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && rt::truthy(&self::_fall_with_sign(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && (rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_KNOCKOUT), v_line.clone()])?) || rt::truthy(&self::_out_cold_knockout(&[v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_ANSWERED), v_line.clone()])?)) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_FALL_NOT_BREATHING), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 258 /* not_breathing */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 258 /* not_breathing */).clone()])?);
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 230 /* unconscious */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 230 /* unconscious */).clone()])?);
        }
        if (rt::eq_str(&v_name, "fall_check") && rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_OFF), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_BABY_FELL_OVER), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_check") && (rt::truthy(&self::_matches(&[rt::g(n::G_FALL_CHECK_OFF), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FALL_RED), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FALL_PAST), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FALL_FINE), v_line.clone()])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 296).clone(), v_line.clone()], &[])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_hip") && rt::truthy(&self::_matches(&[rt::g(n::G_OLD_FALL_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_hip") && rt::truthy(&self::_matches(&[rt::g(n::G_OLD_FALL_NOT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall_hip") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 298 /* \\b(?:broke|broken|fractur\\w*|snapped)\\b */).clone(), v_line.clone()], &[])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breath_rest") && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_SPORT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breath_rest") && rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "shot") && rt::truthy(&self::_matches(&[rt::g(n::G_SHOT_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "eye_chem") && rt::truthy(&self::_matches(&[rt::g(n::G_EYE_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "bone_out") && rt::truthy(&self::_matches(&[rt::g(n::G_BONE_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "headache") && !(rt::truthy(&self::_matches(&[rt::g(n::G_HEADACHE_SUDDEN), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_HEADACHE_WORST_EVER), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "headache") && !rt::truthy(&self::_matches(&[rt::g(n::G_HEADACHE_BAD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "headache") && rt::truthy(&self::_matches(&[rt::g(n::G_HEADACHE_STORY), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 304), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_COUGH_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 304), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::contains(rt::k(K + 304), &v_name)? {
            v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { v_name.clone() } else { rt::add(&v_name, rt::k(K + 305 /* _self */))? };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::contains(rt::k(K + 306), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_POO_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 306), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_POO_PANTS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_POO_WORD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 306), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_POO_MEAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_POO_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 306), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_STOOL_LONG), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_POO_RED), v_line.clone()])?)) {
            v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { rt::add(&v_name, rt::k(K + 307 /* _long */))? } else { rt::add(&v_name, rt::k(K + 308 /* _long_self */))? };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "torsion") && rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "torsion") && rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "torsion") && rt::truthy(&self::_matches(&[rt::g(n::G_TESTIS_LUMP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_ONSET), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_RED), v_line.clone()])?)) {
            v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { rt::k(K + 310 /* torsion_lump */).clone() } else { rt::k(K + 311 /* torsion_lump_self */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "torsion") && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_HARD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_ONSET), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_SICK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_MILD), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "torsion") && rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_LONG), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_RED), v_line.clone()])?)) {
            v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { rt::k(K + 312 /* torsion_long */).clone() } else { rt::k(K + 313 /* torsion_long_self */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if rt::contains(rt::k(K + 314), &v_name)? {
            if (rt::eq_str(&v_name, "torsion") && !rt::truthy(&self::_matches(&[rt::g(n::G_TORSION_ONSET), v_line.clone()])?)) {
                v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { rt::k(K + 315 /* torsion_hard */).clone() } else { rt::k(K + 316 /* torsion_hard_self */).clone() };
            } else {
                v_key = if rt::truthy(&self::_person(&[v_line.clone()])?) { v_name.clone() } else { rt::add(&v_name, rt::k(K + 305 /* _self */))? };
            }
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "gas_smell") && rt::truthy(&self::_matches(&[rt::g(n::G_GAS_ON_YOU), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GAS_IN_ROOM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "gas_smell") && rt::truthy(&self::_matches(&[rt::g(n::G_GAS_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GAS_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 318), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "blackout") {
            if rt::truthy(&self::_matches(&[rt::g(n::G_BLACKOUT_A_THING), v_line.clone()])?) {
                continue 'l396;
            }
            v_urgent = { let o399 = self::_matches(&[rt::g(n::G_BLACKOUT_URGENT), v_line.clone()])?; if rt::truthy(&o399) { o399 } else { self::_matches(&[rt::g(n::G_BLACKOUT_STILL_DOWN), v_line.clone()])? } };
            if (rt::truthy(&self::_matches(&[rt::g(n::G_BLACKOUT_OFF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLACKOUT_HEART), v_line.clone()])?)) {
                continue 'l396;
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_ANON), v_line.clone()])?) && !rt::truthy(&v_urgent)) {
                continue 'l396;
            }
            if (rt::truthy(&self::_person(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?)) {
                if (!rt::truthy(&v_urgent) || rt::truthy(&self::_matches(&[rt::g(n::G_UNCONSCIOUS), v_line.clone()])?)) {
                    continue 'l396;
                }
                v_key = rt::k(K + 320 /* blackout_other */).clone();
            } else {
                if rt::truthy(&v_urgent) {
                    v_key = rt::k(K + 321 /* blackout_self */).clone();
                } else {
                    if rt::truthy(&self::_matches(&[rt::g(n::G_BLACKOUT_REPEAT), v_line.clone()])?) {
                        v_key = rt::k(K + 322 /* blackout_today */).clone();
                    } else {
                        continue 'l396;
                    }
                }
            }
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "seizure") && rt::truthy(&self::_matches(&[rt::g(n::G_RECENT_FIT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_RECENT_FIT_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "drowning") && rt::truthy(&self::_matches(&[rt::g(n::G_DROWNING_HYPERBOLE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WATER_DANGER), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "seizure") && rt::truthy(&self::_matches(&[rt::g(n::G_SEIZURE_FIGURATIVE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "seizure") && !rt::truthy(&self::_matches(&[rt::g(n::G_FIT_STILL_RINGS), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_FIT_ROUTINE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_THING_FIT_SUBJECT), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_LIMB_AT_AN_ANGLE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_CORE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LIMB_IS_A_THING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OWN_LIMB_AT_AN_ANGLE), self::_without_object_limbs(&[v_line.clone()])?])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_REPEAT), v_line.clone()])?) && !rt::truthy(&self::_fall_with_sign(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_NOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_PATTERN_HURT), v_line.clone()])?)) {
            v_key = if (rt::truthy(&self::_matches(&[rt::k(K + 64).clone(), v_line.clone()])?) && !rt::truthy(&self::_person(&[v_line.clone()])?)) { rt::k(K + 325 /* fall_pattern_self */).clone() } else { rt::k(K + 326 /* fall_pattern */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 326 /* fall_pattern */).clone()])?);
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_MISS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_MISS_HARM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_FELL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "sepsis_signs") && rt::truthy(&self::_matches(&[rt::g(n::G_CONFUSED_THING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 328).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "red_flags") {
            v_flat = { let o400 = self::_matches(&[rt::g(n::G_RASH_FLAT), v_line.clone()])?; if rt::truthy(&o400) { o400 } else { self::_glass_test_line(&[v_line.clone(), v_before.clone()])? } };
            v_company = { let o401 = self::_matches(&[rt::g(n::G_RASH_COMPANY), v_line.clone()])?; if rt::truthy(&o401) { o401 } else { self::_matches(&[rt::g(n::G_RASH_COMPANY), v_before.clone()])? } };
            if rt::truthy(&self::_matches(&[rt::g(n::G_RASH_DEFINITION), v_line.clone()])?) {
                continue 'l396;
            }
            if (rt::truthy(&v_flat) && !rt::truthy(&v_company) && !rt::truthy(&self::_matches(&[rt::g(n::G_RASH_NAMED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_RASH_NAMED), v_before.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_RASH_PRESSED), v_line.clone()])?)) {
                continue 'l396;
            }
        }
        if (rt::eq_str(&v_name, "stiff_neck") && rt::truthy(&self::_matches(&[rt::g(n::G_STIFF_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_RASH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 330), &v_name)? && !rt::truthy(&self::_matches(&[rt::g(n::G_RED_ANCHOR), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_DEVICE_OLD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 330), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_DEVICE_TEMP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 332).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "pale_child") && rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT_RED), v_line.clone()])?)) {
            if rt::truthy(&self::_matches(&[rt::g(n::G_PALE_OTHER_RED), v_line.clone()])?) {
                continue 'l396;
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 333 /* pale_child */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 334 /* pale_child_now */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 333 /* pale_child */).clone()])?);
        }
        if (rt::eq_str(&v_name, "pale_child") && rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT_RED), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT_REAL), v_line.clone()])?) || !rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT_NO), v_line.clone()])?))) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 333 /* pale_child */).clone()])?;
            v_said = if rt::truthy(&self::_matches(&[rt::g(n::G_PALE_HEAT), v_line.clone()])?) { rt::k(K + 335 /* pale_child_heat */).clone() } else { rt::k(K + 336 /* pale_child_effort */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_said)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 333 /* pale_child */).clone()])?);
        }
        if (rt::eq_str(&v_name, "pale_adult") && (rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_WORD), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PALE_ADULT_FINE), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_PALE_ADULT_ITSELF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PALE_ADULT_WHOLE), v_line.clone()])?)))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "pale_adult") && rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PALE_EFFORT_RED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 337 /* pale_adult */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 338 /* pale_adult_effort */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 337 /* pale_adult */).clone()])?);
        }
        if rt::eq_str(&v_name, "pale_adult") {
            v_said = if rt::truthy(&self::_matches(&[rt::g(n::G_ADULT_PERSON), v_line.clone()])?) { rt::k(K + 337 /* pale_adult */).clone() } else { rt::k(K + 339 /* pale_adult_self */).clone() };
            let _ = self::_note(&[v_memory.clone(), v_said.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_said)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 337 /* pale_adult */).clone()])?);
        }
        if (rt::eq_str(&v_name, "newborn_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_NEWBORN_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::k(K + 341).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 342).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "heat") && rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_CHILD_WORD)]), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::k(K + 344).clone(), v_line.clone()])?) && (!rt::truthy(&self::_matches(&[rt::k(K + 345).clone(), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::k(K + 346).clone(), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::contains(&rt::g(n::G_FEVER_HOME_CARE), &v_name)? && rt::truthy(&self::_the_only_fever_is_a_disease_name(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_ASK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_REPORT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_GROWN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_SCHOOL_AGE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_FEVER_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_CONFUSED_THING), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[V::tuple(vec![rt::g(n::G_RASH)]), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::k(K + 347).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SEPSIS_SIGN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHILD_FEVER_NOT_EATING), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever") && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::g(n::G_RASH_RED), &rt::g(n::G_STIFF_NECK))?, &rt::g(n::G_SEPSIS_SIGN))?, rt::k(K + 348))?, v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 349 /* newborn_temp */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 349 /* newborn_temp */).clone()])?);
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::k(K + 350).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_STILL_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "child_fever") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && !rt::truthy(&self::_tiny_baby(&[v_memory.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && !(rt::truthy(&self::_matches(&[rt::g(n::G_BABY_BURNING), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_SIGN), v_line.clone()])?)) && !rt::truthy(&self::_true_newborn(&[v_memory.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && (rt::truthy(&self::_matches(&[rt::g(n::G_NEWBORN), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_TINY_AGE_FINE), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && rt::truthy(&self::_matches(&[rt::g(n::G_OLDER_CHILD_NAMED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && rt::truthy(&self::_matches(&[rt::g(n::G_ABOUT_THE_SPEAKER), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_WORD), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && rt::truthy(&self::_matches(&[rt::g(n::G_PERSON_WORD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_TINY_SAID), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && rt::truthy(&self::_matches(&[rt::k(K + 352).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "newborn_fever_next") && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::add(&rt::g(n::G_RASH_RED), &rt::g(n::G_STIFF_NECK))?, &rt::g(n::G_SEPSIS_SIGN))?, rt::k(K + 348))?, v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 349 /* newborn_temp */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 349 /* newborn_temp */).clone()])?);
        }
        if (rt::eq_str(&v_name, "named_illness") && rt::truthy(&self::_matches(&[rt::g(n::G_NAMED_SICK_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_SEPSIS_SIGN), rt::k(K + 354))?, v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "recent_fit") && rt::truthy(&self::_matches(&[rt::g(n::G_RECENT_FIT_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "grunting_baby") && rt::truthy(&self::_matches(&[rt::g(n::G_GRUNTING_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GRUNTING_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "fever_rash") && rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_RASH_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "rash_headache") && (rt::truthy(&self::_matches(&[rt::g(n::G_FEVER_RASH_FINE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_RASH_HEADACHE_FINE), v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "rash_headache") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "battery_bulge") && rt::truthy(&self::_matches(&[rt::k(K + 360).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "electric_burn") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 362).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_ANY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_PET_MOUTH), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_ANY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_BLUE_CHANGE), &rt::g(n::G_PET_BLUE_WENT))?, v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_PET_BLUE_PART), v_line.clone()])?))) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 194 /* pet_emergency */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 194 /* pet_emergency */).clone()])?);
        }
        if (rt::eq_str(&v_name, "blue") && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_HUMAN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && !rt::truthy(&self::_matches(&[rt::g(n::G_GREY_ALARM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_TINGE), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_GREY_HAIR), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_GREY_ARRIVING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GREY_BODY), v_line.clone()])?)) || (rt::truthy(&self::_matches(&[rt::g(n::G_GREY_COLOUR), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GREY_BODY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_HUMAN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_GREY_SELF), v_line.clone()])?)))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIMB), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_TINGE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_CHANGE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIMB), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_COLD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_TINGE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "breathing") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_ANY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_CHANGE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_PET_CRISIS), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_CLOTH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_A_BODY_PART), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_FOOD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_PERSON_SUBJECT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_OTHER_PERSON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_IDIOM), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_BREATH_RED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 364 /* blue_idiom */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_COSMETIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_BREATH_RED), v_line.clone()])?)) {
            return Ok(V::None);
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_FACE_PART), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_COLD_CAUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_BREATH_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COLD_ILLNESS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_NEWBORN), rt::k(K + 365))?, v_line.clone()])?)) {
            v_mine = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?));
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 363 /* blue */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &if rt::truthy(&v_mine) { rt::k(K + 366 /* blue_cold */).clone() } else { rt::k(K + 367 /* blue_cold_other */).clone() })?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 363 /* blue */).clone()])?);
        }
        if (rt::eq_str(&v_name, "blue") && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_FACE_PART), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LIMB_PART), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WENT_BLUE_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::k(K + 368).clone(), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_COLD_SELF), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_SELF), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_RED_FLAG), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_MARK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_LIPS_FACE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_COLD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COLD_ILLNESS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_LIPS_RED_FLAG), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "blue") && rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_BLUE_STRONG), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "blue") {
            v_key = if rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?) { rt::k(K + 363 /* blue */).clone() } else { rt::k(K + 369 /* blue_self */).clone() };
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_for_the_person(&[self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "floppy_child") && rt::truthy(&self::_matches(&[rt::g(n::G_FLOPPY_THING), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "floppy_child") && rt::truthy(&self::_matches(&[rt::g(n::G_FLOPPY_SLEEPY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FLOPPY_RED_FLAG), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 371 /* floppy_soft */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 370 /* floppy_child */).clone()])?);
        }
        if (rt::eq_str(&v_name, "fall") && rt::truthy(&self::_weight_on_a_joint(&[v_line.clone(), V::Bool(false)])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "fall") {
            v_key = if (rt::truthy(&self::_matches(&[rt::k(K + 159).clone(), v_line.clone()])?) && !rt::truthy(&self::_person(&[v_line.clone()])?)) { rt::k(K + 372 /* fall_self */).clone() } else { rt::k(K + 324 /* fall */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 324 /* fall */).clone()])?);
        }
        if (rt::contains(rt::k(K + 373), &v_name)? && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_WORD_IDIOM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_BANG), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_STROKE_SIGN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SLUR_NOT_A_STROKE_WORDS), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_fall_with_sign(&[v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && (rt::truthy(&self::_matches(&[rt::g(n::G_HEAD_KNOCKOUT), v_line.clone()])?) || rt::truthy(&self::_out_cold_knockout(&[v_line.clone()])?))) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && !rt::truthy(&self::_matches(&[rt::g(n::G_OLD_PERSON), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_OLD_FALL_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_OLD_FALL_NOT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_FALL_PAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FALL_NOW), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_MISS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_MISS_HARM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "old_fall") && rt::truthy(&self::_matches(&[rt::g(n::G_PET_FELL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "old_fall") {
            v_key = if (rt::truthy(&self::_matches(&[rt::g(n::G_FIRST_PERSON), v_line.clone()])?) && !rt::truthy(&self::_person(&[v_line.clone()])?)) { rt::k(K + 375 /* old_fall_self */).clone() } else { rt::k(K + 374 /* old_fall */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 374 /* old_fall */).clone()])?);
        }
        if (rt::eq_str(&v_name, "floppy_child") && rt::truthy(&self::_matches(&[rt::g(n::G_FLOPPY_SLEEPY), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FLOPPY_RED_FLAG), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 371 /* floppy_soft */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 370 /* floppy_child */).clone()])?);
        }
        if (rt::eq_str(&v_name, "seizure") && rt::truthy(&self::_matches(&[rt::k(K + 376).clone(), v_line.clone()])?) && (!rt::truthy(&self::_matches(&[rt::g(n::G_A_PERSON), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_FITTING_IN), &rt::g(n::G_FITTING_THING))?, v_line.clone()])?) || rt::truthy(&self::_a_settling_fit(&[v_line.clone()])?))) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "hypo") {
            v_key = if (rt::truthy(&self::_matches(&[rt::k(K + 159).clone(), v_line.clone()])?) && !rt::truthy(&self::_person(&[v_line.clone()])?)) { rt::k(K + 162 /* hypo_self */).clone() } else { rt::k(K + 161 /* hypo */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 161 /* hypo */).clone()])?);
        }
        if rt::eq_str(&v_name, "heat") {
            v_key = if (rt::truthy(&self::_matches(&[rt::k(K + 159).clone(), v_line.clone()])?) && !rt::truthy(&self::_person(&[v_line.clone()])?)) { rt::k(K + 377 /* heat_self */).clone() } else { rt::k(K + 343 /* heat */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 343 /* heat */).clone()])?);
        }
        if rt::contains(rt::k(K + 378), &v_name)? {
            v_key = if (rt::truthy(&self::_matches(&[rt::k(K + 379).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_PERSON_WORD), rt::k(K + 380))?, v_line.clone()])?)) { rt::k(K + 381 /* red_flags_self */).clone() } else { rt::k(K + 226 /* red_flags */).clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 226 /* red_flags */).clone()])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_FEELING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G__CHEST_OTHER_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_FEELING_RED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_AFTER_EXERCISE), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 382 /* chest_anxiety */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 152 /* chest */).clone()])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_ADJ), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_AFTER_EXERCISE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_AFTER_EXERCISE), v_line.clone()])?) && (!rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_RED_FLAGS), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_EXERTION_CHEST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G__CHEST_OTHER_RED), v_line.clone()])?)))) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_EFFORT), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 152 /* chest */).clone()])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_TRAINING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SPREADING), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::truthy(&v_thing_collapsed) && rt::contains(rt::k(K + 383), &v_name)?) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stuck_machine") && rt::truthy(&self::_matches(&[rt::g(n::G_STUCK_FINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_MACHINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_ROUTINE_WAKE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WAKE_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_WONT_COME_ROUND), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_UNCONSCIOUS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WAKE_UP_SOMEONE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_VISIT_OR_TIME), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COLLAPSE_HINT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_HARD_TO_WAKE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_UNCONSCIOUS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_WAKE_UP_SOMEONE), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_MORNING_ROUTINE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_COLLAPSE_HINT), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "unconscious") && rt::truthy(&self::_matches(&[rt::g(n::G_ROUTINE_REASON), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::add(&rt::add(&rt::g(n::G_WAKE_RED), &rt::g(n::G_COLLAPSE_HINT))?, &rt::g(n::G_SPELL_RED))?, v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::contains(rt::k(K + 385), &v_name)? && rt::truthy(&self::_asking_about_the_world(&[v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 386).clone(), v_line.clone()])?)) {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_ASKED_OWN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_KEPT_BY_ANOTHER_CARD), v_line.clone()])?)) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_ASKED), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 152 /* chest */).clone()])?);
            }
            continue 'l396;
        }
        if rt::eq_str(&v_name, "stuck_machine") {
            v_mine = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?));
            v_key = if rt::truthy(&v_mine) { rt::add(&v_name, rt::k(K + 305 /* _self */))? } else { v_name.clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if rt::contains(rt::k(K + 387), &v_name)? {
            if rt::eq_str(&v_name, "shot") {
                v_mine = { let o402 = self::_matches(&[rt::g(n::G_SHOT_SELF), v_line.clone()])?; if !rt::truthy(&o402) { o402 } else { V::Bool(!rt::truthy(&self::_person(&[v_line.clone()])?)) } };
            } else {
                v_mine = { let o403 = V::Bool(rt::is_none(&self::_person(&[v_line.clone()])?)); if !rt::truthy(&o403) { o403 } else { self::_matches(&[rt::k(K + 159).clone(), v_line.clone()])? } };
            }
            v_key = if rt::truthy(&v_mine) { rt::add(&v_name, rt::k(K + 305 /* _self */))? } else { v_name.clone() };
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "socket_thing") && rt::truthy(&self::_matches(&[rt::g(n::G_SOCKET_THING_FINE), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "electric_shock_floor") {
            if (rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_NEARLY), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_DEATH), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_NOT_ELECTRIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_SUPPLY), v_line.clone()])?)) || rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_CPR), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_STORY), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_DEFINITION), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_STATIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_WIRED), v_line.clone()])?))) {
                continue 'l396;
            }
            v_key = if (rt::truthy(&self::_person(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?)) { rt::k(K + 389 /* electric_shock_floor */).clone() } else { rt::k(K + 390 /* electric_shock_floor_self */).clone() };
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_key)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "electric_shock") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_DOWN), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "electric_shock") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_DEFINITION), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "electric_shock") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_DEATH), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "electric_shock") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_STORY), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "electric_shock") && rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_STATIC), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_ELECTRIC_SHOCK_WIRED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "night_breath") && rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "night_breath") && rt::truthy(&self::_matches(&[rt::g(n::G_BREATH_CAUSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_RED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "night_breath") && rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_DREAM), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "night_breath") && rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_CHILD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_NIGHT_BREATH_RED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 393 /* night_breath_child */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "night_breath") && rt::truthy(&self::_matches(&[rt::g(n::G_ANIMAL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_TOO), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::truthy(&v_hypothetical) {
            v_general = rt::get(&rt::g(n::G_GENERAL), &v_name)?;
            if rt::truthy(&v_general) {
                let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
                return Ok(self::_for_the_person(&[v_general.clone(), v_line.clone(), v_name.clone()])?);
            }
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "stroke") && rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE), v_line.clone()])?)) {
            if (!rt::truthy(&self::_matches(&[rt::g(n::G__FACE_WORD), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_JAB), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_LIFT_CEILING), v_line.clone()])?))) {
                continue 'l396;
            }
            if (rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_OFF), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_SHOULDER), v_line.clone()])?) || (rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_PATTERN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_PAIR_BOTH), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_WEAK), v_line.clone()])?)) || (!rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_HARD), v_line.clone()])?) && !(rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_JAB), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G__FACE_GOING_ODD), v_line.clone()])?)) && (rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_CAUSE), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_STROKE_FAST_SENSORY), v_line.clone()])?)))) {
                continue 'l396;
            }
        }
        if (rt::eq_str(&v_name, "arm_numb") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_MENTIONED), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_WORK), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 395 /* chest_slow */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 396 /* chest_work */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 395 /* chest_slow */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 395 /* chest_slow */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SORE_MOVE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_RED_FLAGS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SPREAD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_STRAIN_STOP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 397).clone(), v_line.clone()])?)) {
            if rt::truthy(&self::_matches(&[rt::k(K + 398).clone(), v_line.clone()])?) {
                return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_COUGH_STRAIN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
            }
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_STRAIN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_STRAIN_MOVE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_RED_FLAGS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SPREAD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_STRAIN_STOP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 397).clone(), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_STRAIN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::eq_str(&v_name, "chest") && rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_STRAIN), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_URGENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_RED_FLAGS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_SPREAD), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_STRAIN_STOP), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 397).clone(), v_line.clone()])?)) {
            return Ok(self::_fit(&[crate::compose::pick(&[rt::g(n::G_CHEST_COUGH_STRAIN_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), V::None])?);
        }
        if (rt::eq_str(&v_name, "chest") && !rt::truthy(&self::_matches(&[rt::g(n::G_CHEST_MENTIONED), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 152 /* chest */).clone()])?;
            return Ok(self::_for_the_person(&[self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 399 /* chest_limb */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 152 /* chest */).clone()])?, v_line.clone(), rt::k(K + 152 /* chest */).clone()])?);
        }
        if (rt::eq_str(&v_name, "object_in_head") && rt::truthy(&self::_matches(&[rt::g(n::G_OBJECT_IN_HEAD_BLOW), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_OBJECT_IN_HEAD_BATTERY), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "object_in_head") && rt::truthy(&self::_matches(&[rt::g(n::G_OBJECT_IN_HEAD_BATTERY), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 401 /* object_in_head_battery */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 401 /* object_in_head_battery */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?);
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_DOSE_COURSE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOSE_COURSE_KEEP), v_line.clone()])?)) {
            continue 'l396;
        }
        if (rt::eq_str(&v_name, "poison") && rt::truthy(&self::_matches(&[rt::g(n::G_DOSE_ASKED), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_DOSE_ALREADY_GIVEN), v_line.clone()])?)) {
            continue 'l396;
        }
        if rt::eq_str(&v_name, "dose_stated") {
            v_counted = self::_stated_dose(&[v_line.clone()])?;
            if rt::is_none(&v_counted) {
                continue 'l396;
            }
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 402 /* dose_stated */).clone()])?;
            return Ok(v_counted.clone());
        }
        if (rt::eq_str(&v_name, "swallowed_thing") && rt::truthy(&self::_matches(&[rt::g(n::G_SWALLOWED_BAD), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            if (rt::truthy(&self::_matches(&[rt::g(n::G_SPEAKER_IS_PATIENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_SWALLOWED_CHILD), v_line.clone()])?)) {
                return Ok(crate::compose::pick(&[rt::g(n::G_SWALLOWED_BAD_SELF), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_SWALLOWED_BAD_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if (rt::eq_str(&v_name, "swallowed_thing") && rt::truthy(&self::_matches(&[rt::g(n::G_SPEAKER_IS_PATIENT), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 404).clone(), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
            return Ok(crate::compose::pick(&[rt::g(n::G_SWALLOWED_SELF), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if (rt::eq_str(&v_name, "self_harm") && !rt::truthy(&self::_a_wish_for_their_own_body(&[v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::g(n::G_SELF_CUT), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_BLEEDING), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_CUT_NOT_STOPPING), v_line.clone()])?))) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 191 /* bleeding */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 192 /* self_cut_bleeding */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 192 /* self_cut_bleeding */).clone()])?);
        }
        if (rt::eq_str(&v_name, "recent_fit") && !(rt::truthy(&self::_person(&[v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_OTHER_BODY), v_line.clone()])?))) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 405 /* recent_fit_self */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 405 /* recent_fit_self */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 405 /* recent_fit_self */).clone()])?);
        }
        let _ = self::_note(&[v_memory.clone(), v_name.clone()])?;
        return Ok(self::_for_the_person(&[self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), &v_name)?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), v_name.clone()])?, v_line.clone(), v_name.clone()])?);
    }
    if (!rt::truthy(&v_hypothetical) && rt::truthy(&self::_matches(&[rt::g(n::G_RAYNAUD), v_line.clone()])?) && rt::truthy(&self::_matches(&[rt::k(K + 406).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 407).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 408).clone(), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::k(K + 409).clone(), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 410 /* raynaud */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    v_soft_bleed = { let o405 = self::_matches(&[rt::g(n::G_SOFT_BLEED), v_line.clone()])?; if !rt::truthy(&o405) { o405 } else { { let o404 = self::_matches(&[rt::g(n::G_SOFT_BLEED_ANCHOR), v_line.clone()])?; if !rt::truthy(&o404) { o404 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_SOFT_BLEED_OFF), v_line.clone()])?)) } } } };
    if ((rt::truthy(&v_soft_bleed) || rt::truthy(&self::_matches(&[rt::g(n::G_NOT_STOPPING), v_line.clone()])?)) && !rt::truthy(&self::_matches(&[rt::g(n::G_NOT_STOPPING_OFF), v_line.clone()])?)) {
        return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 208 /* bleeding_wont_stop */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    v_head = if rt::truthy(&v_hypothetical) { V::None } else { self::_head_bang(&[v_line.clone()])? };
    if (rt::truthy(&v_head) && rt::truthy(&self::_matches(&[rt::g(n::G_PET_WORDS), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_HUMAN_ANCHOR), v_line.clone()])?)) {
        v_head = V::None;
    }
    if rt::truthy(&v_head) {
        v_who = self::_head_person(&[v_line.clone()])?;
        v_keys = rt::index(&{ let mut d406 = rt::Dict::default();
rt::dict_put(&mut d406, rt::k(K + 90 /* watch */).clone(), rt::k(K + 411).clone())?;
rt::dict_put(&mut d406, rt::k(K + 89 /* red */).clone(), rt::k(K + 412).clone())?;
V::dict(d406) }, &v_head)?;
        v_text = crate::compose::pick(&[rt::index(&rt::g(n::G_HEAD_REPLIES), &if rt::truthy(&v_who) { rt::index(&v_keys, &V::Int(1))? } else { rt::index(&v_keys, &V::Int(0))? })?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?;
        if rt::truthy(&v_who) {
            let w407 = if rt::eq_str(&v_who, "she") { rt::k(K + 413).clone() } else { rt::k(K + 414).clone() };
            let u407 = rt::unpack(&w407, 2)?;
            v_subj = u407[0].clone();
            v_obj = u407[1].clone();
            v_text = rt::method(&v_text, "format", &[], &[("s", v_subj.clone()), ("o", v_obj.clone())])?;
        }
        return Ok(v_text.clone());
    }
    v_care = self::_matches(&[rt::g(n::G_OWN_INJURY_IN_MY_CARE), v_line.clone()])?;
    v_own_question = { let o412 = v_hypothetical.clone(); if !rt::truthy(&o412) { o412 } else { { let o411 = self::_matches(&[rt::g(n::G_OWN_INJURY_QUESTION), v_line.clone()])?; if !rt::truthy(&o411) { o411 } else { { let o410 = self::_matches(&[rt::k(K + 415).clone(), v_line.clone()])?; if !rt::truthy(&o410) { o410 } else { { let o409 = V::Bool(!rt::truthy(&self::_matches(&[rt::g(n::G_OWN_INJURY_SOMEONE_OR_A_STORY), v_line.clone()])?)); if !rt::truthy(&o409) { o409 } else { { let o408 = v_care.clone(); if rt::truthy(&o408) { o408 } else { V::Bool(!rt::truthy(&self::_matches(&[rt::add(&rt::g(n::G_OWN_INJURY_YOU), &rt::g(n::G_OWN_INJURY_OTHER_PERSON))?, v_line.clone()])?)) } } } } } } } } } };
    if (!rt::truthy(&v_own_question) && rt::truthy(&v_hypothetical) && rt::truthy(&self::_the_injury_the_chat_is_on(&[v_line.clone(), v_memory.clone()])?)) {
        v_own_question = V::Bool(true);
    }
    v_minor = self::_minor(&[v_line.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_minor) && (!rt::truthy(&v_hypothetical) || rt::truthy(&v_own_question))) {
        if (rt::truthy(&v_care) && rt::isa(&v_minor, &[B::tuple]) && rt::gt(&V::int(rt::len(&v_minor)?), &V::Int(1))?) {
            v_spoken = V::tuple({ let mut l413: Vec<V> = Vec::new();
            for x414 in rt::iter(&v_minor)? {
            let v_one = x414;
            if !!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 416 /* \\byou\\b|\\byour\\b */).clone(), v_one.clone(), V::Int(2)], &[])?) { continue; }
            l413.push(v_one.clone());
            }
l413 });
            v_minor = { let o415 = v_spoken.clone(); if rt::truthy(&o415) { o415 } else { v_minor.clone() } };
        }
        return Ok(self::_fit(&[crate::compose::pick(&[v_minor.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
    }
    if rt::truthy(&self::_matches(&[rt::g(n::G_HAIR_SCORCH), v_line.clone()])?) {
        if (rt::truthy(&self::_matches(&[rt::g(n::G_HAIR_SCORCH_SKIN), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_MILD_BODY_SIGN), v_line.clone()])?)) {
            v_burn_card = self::_minor_replies(&[rt::k(K + 105 /* burn */).clone()])?;
            if rt::truthy(&v_burn_card) {
                return Ok(self::_fit(&[crate::compose::pick(&[v_burn_card.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 170 /* minor */).clone()])?);
            }
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_HAIR_SCORCH_ANSWER), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_ASKS_IF_CALL), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CALL_HAS_A_SIGN), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_ASK_CALL_REPLIES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (!rt::truthy(&self::_matches(&[rt::g(n::G_CALL_HAS_A_SIGN), v_line.clone()])?) && (rt::truthy(&self::_matches(&[rt::g(n::G_ASKS_IF_GOING), v_line.clone()])?) || rt::truthy(&self::_matches(&[rt::g(n::G_ASKS_GO_BARE), v_line.clone()])?))) {
        v_was_case = self::_last_case(&[v_memory.clone()])?;
        v_live = V::Bool(!(rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 157 /* safety_safe */))?)));
        if (rt::contains(&rt::g(n::G_AMBULANCE_CASES), &v_was_case)? && rt::truthy(&v_live) && !rt::truthy(&self::_matches(&[rt::g(n::G_GO_IN_NOT_ABOUT_IT), v_line.clone()])?)) {
            let _ = self::_note(&[v_memory.clone(), v_was_case.clone()])?;
            v_wait = { let o416 = rt::get(&rt::g(n::G_WAITING), &v_was_case)?; if rt::truthy(&o416) { o416 } else { rt::index(&rt::g(n::G_WAITING), rt::k(K + 156 /* general */))? } };
            return Ok(self::_fit(&[rt::add(&crate::compose::pick(&[rt::g(n::G_GO_IS_A_CALL), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, &crate::compose::pick(&[if rt::isa(&v_wait, &[B::tuple]) { v_wait.clone() } else { V::tuple(vec![v_wait.clone()]) }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?)?, v_line.clone(), v_was_case.clone()])?);
        }
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_ASKS_IF_GOING), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_CALL_HAS_A_SIGN), v_line.clone()])?)) {
        let _ = self::_note(&[v_memory.clone(), rt::k(K + 156 /* general */).clone()])?;
        return Ok(crate::compose::pick(&[rt::g(n::G_ASK_GO_REPLIES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if (rt::truthy(&self::_matches(&[rt::g(n::G_NEAR_FIRE), v_line.clone()])?) && !rt::truthy(&self::_matches(&[rt::g(n::G_FIRE_DRILL), v_line.clone()])?) && !rt::truthy(&self::_minor(&[v_line.clone(), v_memory.clone()])?)) {
        if rt::truthy(&self::_a_fire_that_did_not_happen(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 131 /* near_fire */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 131 /* near_fire */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 131 /* near_fire */).clone()])?);
        }
        if rt::truthy(&self::_fire_words_in(&[v_line.clone()])?) {
            let _ = self::_note(&[v_memory.clone(), rt::k(K + 130 /* fire */).clone()])?;
            return Ok(self::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 130 /* fire */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_line.clone(), rt::k(K + 130 /* fire */).clone()])?);
        }
    }
    return Ok(self::_follow_up(&[v_line.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_BLACKED_OUT_SIGHT, rt::import_from(crate::compose::fallback::ID, "BLACKED_OUT_SIGHT")?);
    let r417: Result<(), rt::Exc> = 't417: {
        rt::gset(n::G__dream, rt::tr!('t417, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e417) = r417 {
        {
            rt::gset(n::G__dream, V::None);
        }
    }
    rt::gset(n::G_respell_urgent, rt::import_from(crate::understanding::ID, "respell_urgent")?);
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_LEXICON, rt::import_from(crate::understanding::normalize::ID, "LEXICON")?);
    rt::gset(n::G_glued_words, rt::import_from(crate::understanding::normalize::ID, "glued_words")?);
    rt::gset(n::G_said_apart, rt::import_from(crate::understanding::normalize::ID, "said_apart")?);
    rt::gset(n::G_MISSPELLINGS, rt::import_from(crate::understanding::lexicon::ID, "MISSPELLINGS")?);
    rt::gset(n::G_ALLERGY_AIRWAY, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_AIRWAY")?);
    rt::gset(n::G_ALLERGY_FACE, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_FACE")?);
    rt::gset(n::G_ALLERGY_FOOD, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_FOOD")?);
    rt::gset(n::G_ALLERGY_OFF, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_OFF")?);
    rt::gset(n::G_BLEEDING_SMALL, rt::import_from(crate::modules::safety_cards::ID, "BLEEDING_SMALL")?);
    rt::gset(n::G_BODY, rt::import_from(crate::modules::safety_cards::ID, "BODY")?);
    rt::gset(n::G_BREATH_BARE, rt::import_from(crate::modules::safety_cards::ID, "BREATH_BARE")?);
    rt::gset(n::G_BURNT_BODY_VERB, rt::import_from(crate::modules::safety_cards::ID, "BURNT_BODY_VERB")?);
    rt::gset(n::G_BURN_ON_BODY, rt::import_from(crate::modules::safety_cards::ID, "BURN_ON_BODY")?);
    rt::gset(n::G_BURN_VERB, rt::import_from(crate::modules::safety_cards::ID, "BURN_VERB")?);
    rt::gset(n::G_CRUSH, rt::import_from(crate::modules::safety_cards::ID, "CRUSH")?);
    rt::gset(n::G_CRUSH_HARD, rt::import_from(crate::modules::safety_cards::ID, "CRUSH_HARD")?);
    rt::gset(n::G_CRUSH_OFF, rt::import_from(crate::modules::safety_cards::ID, "CRUSH_OFF")?);
    rt::gset(n::G_CUT_BODY_PART, rt::import_from(crate::modules::safety_cards::ID, "CUT_BODY_PART")?);
    rt::gset(n::G_CUT_ON_BODY, rt::import_from(crate::modules::safety_cards::ID, "CUT_ON_BODY")?);
    rt::gset(n::G_CUT_ON_THROAT_BODY, rt::import_from(crate::modules::safety_cards::ID, "CUT_ON_THROAT_BODY")?);
    rt::gset(n::G_FOOD_WORDS, rt::import_from(crate::modules::safety_cards::ID, "FOOD_WORDS")?);
    rt::gset(n::G_HEAT_BREATH_RED, rt::import_from(crate::modules::safety_cards::ID, "HEAT_BREATH_RED")?);
    rt::gset(n::G_HEAT_CAUSE, rt::import_from(crate::modules::safety_cards::ID, "HEAT_CAUSE")?);
    rt::gset(n::G_HEAT_NOT_WEATHER, rt::import_from(crate::modules::safety_cards::ID, "HEAT_NOT_WEATHER")?);
    rt::gset(n::G_HOT_COMFORT, rt::import_from(crate::modules::safety_cards::ID, "HOT_COMFORT")?);
    rt::gset(n::G_HOT_SURFACE, rt::import_from(crate::modules::safety_cards::ID, "HOT_SURFACE")?);
    rt::gset(n::G_HOT_WAX_ON_BODY, rt::import_from(crate::modules::safety_cards::ID, "HOT_WAX_ON_BODY")?);
    rt::gset(n::G_LAUGH_BREATH_RED, rt::import_from(crate::modules::safety_cards::ID, "LAUGH_BREATH_RED")?);
    rt::gset(n::G_LAUGH_OTHER_PERSON, rt::import_from(crate::modules::safety_cards::ID, "LAUGH_OTHER_PERSON")?);
    rt::gset(n::G_LAUGH_TAKES_BREATH, rt::import_from(crate::modules::safety_cards::ID, "LAUGH_TAKES_BREATH")?);
    rt::gset(n::G_LAUGH_WORD, rt::import_from(crate::modules::safety_cards::ID, "LAUGH_WORD")?);
    rt::gset(n::G_MINOR, rt::import_from(crate::modules::safety_cards::ID, "MINOR")?);
    rt::gset(n::G_NOT_A_PET_LINE, rt::import_from(crate::modules::safety_cards::ID, "NOT_A_PET_LINE")?);
    rt::gset(n::G_NOT_BURN_ON_BODY, rt::import_from(crate::modules::safety_cards::ID, "NOT_BURN_ON_BODY")?);
    rt::gset(n::G_PET_APPOSITIVE, rt::import_from(crate::modules::safety_cards::ID, "PET_APPOSITIVE")?);
    rt::gset(n::G_PET_APPOSITIVE_SUB, rt::import_from(crate::modules::safety_cards::ID, "PET_APPOSITIVE_SUB")?);
    rt::gset(n::G_PET_BREATH, rt::import_from(crate::modules::safety_cards::ID, "PET_BREATH")?);
    rt::gset(n::G_PET_BREATH_NOW, rt::import_from(crate::modules::safety_cards::ID, "PET_BREATH_NOW")?);
    rt::gset(n::G_PET_CANT_SETTLE, rt::import_from(crate::modules::safety_cards::ID, "PET_CANT_SETTLE")?);
    rt::gset(n::G_PET_EFFORT, rt::import_from(crate::modules::safety_cards::ID, "PET_EFFORT")?);
    rt::gset(n::G_PET_NAIL, rt::import_from(crate::modules::safety_cards::ID, "PET_NAIL")?);
    rt::gset(n::G_PET_OWNS_THE_WOUND, rt::import_from(crate::modules::safety_cards::ID, "PET_OWNS_THE_WOUND")?);
    rt::gset(n::G_PET_WOUND, rt::import_from(crate::modules::safety_cards::ID, "PET_WOUND")?);
    rt::gset(n::G_PET_PASSES_BLOOD, rt::import_from(crate::modules::safety_cards::ID, "PET_PASSES_BLOOD")?);
    rt::gset(n::G_PET_ANIMAL_HURT, rt::import_from(crate::modules::safety_cards::ID, "PET_ANIMAL_HURT")?);
    rt::gset(n::G_PET_OWNS_A_THING, rt::import_from(crate::modules::safety_cards::ID, "PET_OWNS_A_THING")?);
    rt::gset(n::G_HUMAN_OWN_INJURY, rt::import_from(crate::modules::safety_cards::ID, "HUMAN_OWN_INJURY")?);
    rt::gset(n::G_RING_STUCK, rt::import_from(crate::modules::safety_cards::ID, "RING_STUCK")?);
    rt::gset(n::G_SCORCHED_A_PERSON, rt::import_from(crate::modules::safety_cards::ID, "SCORCHED_A_PERSON")?);
    rt::gset(n::G_SIGHT_EVER, rt::import_from(crate::modules::safety_cards::ID, "SIGHT_EVER")?);
    rt::gset(n::G_SIGHT_LIFE_REPLIES, rt::import_from(crate::modules::safety_cards::ID, "SIGHT_LIFE_REPLIES")?);
    rt::gset(n::G_STING_WORDS, rt::import_from(crate::modules::safety_cards::ID, "STING_WORDS")?);
    rt::gset(n::G_TOOTH_CHIPPED, rt::import_from(crate::modules::safety_cards::ID, "TOOTH_CHIPPED")?);
    rt::gset(n::G_TOOTH_OUT, rt::import_from(crate::modules::safety_cards::ID, "TOOTH_OUT")?);
    rt::gset(n::G_WAX_BODY, rt::import_from(crate::modules::safety_cards::ID, "WAX_BODY")?);
    rt::gset(n::G_WEIGHT_JOINT, rt::import_from(crate::modules::safety_cards::ID, "WEIGHT_JOINT")?);
    rt::gset(n::G__PET_APPOSITIVE, rt::import_from(crate::modules::safety_cards::ID, "_PET_APPOSITIVE")?);
    rt::gset(n::G__PET_DAMAGE_THING, rt::import_from(crate::modules::safety_cards::ID, "_PET_DAMAGE_THING")?);
    rt::gset(n::G_MY_OWN_PART, rt::import_from(crate::modules::safety_cards::ID, "MY_OWN_PART")?);
    rt::gset(n::G_PET_WEAK, rt::import_from(crate::modules::safety_cards::ID, "PET_WEAK")?);
    rt::gset(n::G_SELF_HARM_OWN_PART, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_OWN_PART")?);
    rt::gset(n::G_POISON_SAID, rt::import_from(crate::modules::safety_tables::ID, "POISON_SAID")?);
    rt::gset(n::G_A_HURT_OF_A_BODY_PART, rt::import_from(crate::modules::safety_tables::ID, "A_HURT_OF_A_BODY_PART")?);
    rt::gset(n::G_A_WORKOUT_CUE, rt::import_from(crate::modules::safety_tables::ID, "A_WORKOUT_CUE")?);
    rt::gset(n::G_A_PLAN_SAID, rt::import_from(crate::modules::safety_tables::ID, "A_PLAN_SAID")?);
    rt::gset(n::G_A_PLAN_ORDINARY, rt::import_from(crate::modules::safety_tables::ID, "A_PLAN_ORDINARY")?);
    rt::gset(n::G_BITE_DONE, rt::import_from(crate::modules::safety_cards::ID, "BITE_DONE")?);
    rt::gset(n::G_BAT_BITE, rt::import_from(crate::modules::safety_cards::ID, "BAT_BITE")?);
    rt::gset(n::G_WILD_BITE, rt::import_from(crate::modules::safety_cards::ID, "WILD_BITE")?);
    rt::gset(n::G_ALLERGY_NOW, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_NOW")?);
    rt::gset(n::G_ALLERGY_SIGN_NAMED, rt::import_from(crate::modules::safety_cards::ID, "ALLERGY_SIGN_NAMED")?);
    rt::gset(n::G_COUNTERFACTUAL_WISH, rt::import_from(crate::modules::safety_cards::ID, "COUNTERFACTUAL_WISH")?);
    rt::gset(n::G_COUNTERFACTUAL_IDIOM, rt::import_from(crate::modules::safety_cards::ID, "COUNTERFACTUAL_IDIOM")?);
    rt::gset(n::G_STRUCK_BY_A_VEHICLE, rt::import_from(crate::modules::safety_cards::ID, "STRUCK_BY_A_VEHICLE")?);
    rt::gset(n::G_STRUCK_MY_BIKE, rt::import_from(crate::modules::safety_cards::ID, "STRUCK_MY_BIKE")?);
    rt::gset(n::G_NEAR_HIT_ON_A_ROAD, rt::import_from(crate::modules::safety_cards::ID, "NEAR_HIT_ON_A_ROAD")?);
    rt::gset(n::G_NEAR_HIT_ON_A_ROAD_PLACE, rt::import_from(crate::modules::safety_cards::ID, "NEAR_HIT_ON_A_ROAD_PLACE")?);
    rt::gset(n::G_STRUCK_BY_A_VEHICLE_NOT, rt::import_from(crate::modules::safety_cards::ID, "STRUCK_BY_A_VEHICLE_NOT")?);
    rt::gset(n::G_EFFORT_BEFORE, rt::import_from(crate::modules::safety_cards::ID, "EFFORT_BEFORE")?);
    rt::gset(n::G_EFFORT_DIED, rt::import_from(crate::modules::safety_cards::ID, "EFFORT_DIED")?);
    rt::gset(n::G_COME_OFF_IT, rt::import_from(crate::modules::safety_cards::ID, "COME_OFF_IT")?);
    rt::gset(n::G_EFFORT_DOING, rt::import_from(crate::modules::safety_cards::ID, "EFFORT_DOING")?);
    rt::gset(n::G_EFFORT_NOT_AN_ACCIDENT, rt::import_from(crate::modules::safety_cards::ID, "EFFORT_NOT_AN_ACCIDENT")?);
    rt::gset(n::G_INSECT_BITE, rt::import_from(crate::modules::safety_cards::ID, "INSECT_BITE")?);
    rt::gset(n::G_INSECT_BITE_NEEDS_A_LOOK, rt::import_from(crate::modules::safety_cards::ID, "INSECT_BITE_NEEDS_A_LOOK")?);
    rt::gset(n::G_TICK_BITE, rt::import_from(crate::modules::safety_cards::ID, "TICK_BITE")?);
    rt::gset(n::G_TICK_ALREADY, rt::import_from(crate::modules::safety_cards::ID, "TICK_ALREADY")?);
    rt::gset(n::G_GRATER_CUT, rt::import_from(crate::modules::safety_cards::ID, "GRATER_CUT")?);
    rt::gset(n::G_PERSON_HANGING, rt::import_from(crate::modules::safety_cards::ID, "PERSON_HANGING")?);
    rt::gset(n::G_HEAD_OUT_COLD, rt::import_from(crate::modules::safety_cards::ID, "HEAD_OUT_COLD")?);
    rt::gset(n::G_STRUCK_NOT_NOW, rt::import_from(crate::modules::safety_cards::ID, "STRUCK_NOT_NOW")?);
    rt::gset(n::G_SELF_HARM_HABIT, rt::import_from(crate::modules::safety_cards::ID, "SELF_HARM_HABIT")?);
    rt::gset(n::G_HEAL_TIME, rt::import_from(crate::modules::safety_cards::ID, "HEAL_TIME")?);
    rt::gset(n::G_HEAD_REPLIES, rt::import_from(crate::modules::safety_cards::ID, "HEAD_REPLIES")?);
    rt::gset(n::G_HUMAN_BITTEN, rt::import_from(crate::modules::safety_cards::ID, "HUMAN_BITTEN")?);
    rt::gset(n::G_HIT_IN_FUN_HARD, rt::import_from(crate::modules::safety_cards::ID, "HIT_IN_FUN_HARD")?);
    rt::gset(n::G_WATER_DANGER, rt::import_from(crate::modules::safety_cards::ID, "WATER_DANGER")?);
    rt::gset(n::G_MILD, rt::import_from(crate::modules::safety_cards::ID, "MILD")?);
    rt::gset(n::G_SCALD, rt::import_from(crate::modules::safety_cards::ID, "SCALD")?);
    rt::gset(n::G_HYPERBOLE_WISH, rt::import_from(crate::modules::safety_cards::ID, "HYPERBOLE_WISH")?);
    rt::gset(n::G_PURSUIT_PLACE_HOME, rt::import_from(crate::modules::safety_cards::ID, "PURSUIT_PLACE_HOME")?);
    rt::gset(n::G_INJURY_HOW, rt::import_from(crate::modules::safety_cards::ID, "INJURY_HOW")?);
    rt::gset(n::G_LIPS_SWELL_BARE, rt::import_from(crate::modules::safety_cards::ID, "LIPS_SWELL_BARE")?);
    rt::gset(n::G_DOG_ATTACK, rt::import_from(crate::modules::safety_cards::ID, "DOG_ATTACK")?);
    rt::gset(n::G_HYPO_SIGN, rt::import_from(crate::modules::safety_cards::ID, "HYPO_SIGN")?);
    rt::gset(n::G_SUGAR_READING_LOW, rt::import_from(crate::modules::safety_cards::ID, "SUGAR_READING_LOW")?);
    rt::gset(n::G_SELF_HARM_REPEAT_CAUSE, rt::import_from(crate::modules::safety_cards::ID, "SELF_HARM_REPEAT_CAUSE")?);
    rt::gset(n::G_FOLLOW_UP, rt::import_from(crate::modules::safety_cards::ID, "FOLLOW_UP")?);
    rt::gset(n::G_LIMP_ONGOING, rt::import_from(crate::modules::safety_cards::ID, "LIMP_ONGOING")?);
    rt::gset(n::G_SHOULD_I_CALL, rt::import_from(crate::modules::safety_cards::ID, "SHOULD_I_CALL")?);
    rt::gset(n::G_NOT_JUST_A_NEAR_THING, rt::import_from(crate::modules::safety_cards::ID, "NOT_JUST_A_NEAR_THING")?);
    rt::gset(n::G_LIMP_PERSON, rt::import_from(crate::modules::safety_cards::ID, "LIMP_PERSON")?);
    rt::gset(n::G_PURSUIT_FINE, rt::import_from(crate::modules::safety_cards::ID, "PURSUIT_FINE")?);
    rt::gset(n::G_LIMB_IS_A_THING, rt::import_from(crate::modules::safety_cards::ID, "LIMB_IS_A_THING")?);
    rt::gset(n::G__EFFORT_BEFORE, rt::pattern(&rt::g_checked(n::G_EFFORT_BEFORE, "EFFORT_BEFORE")?, &V::Int(0))?);
    rt::gset(n::G__EFFORT_DIED, rt::pattern(&rt::g_checked(n::G_EFFORT_DIED, "EFFORT_DIED")?, &V::Int(0))?);
    rt::gset(n::G__COME_OFF_IT, rt::pattern(&rt::g_checked(n::G_COME_OFF_IT, "COME_OFF_IT")?, &V::Int(0))?);
    rt::gset(n::G__EFFORT_DOING, rt::pattern(&rt::g_checked(n::G_EFFORT_DOING, "EFFORT_DOING")?, &V::Int(0))?);
    rt::gset(n::G_PRIORITY, V::Int(9000));
    rt::gset(n::G_EMERGENCY_NUMBERS, rt::k(K + 417 /* 999 or 911 */).clone());
    rt::gset(n::G__one, rt::def(&SIG__one, vec![], self::_one));
    rt::gset(n::G_ABOUT_THE_SPEAKER, rt::import_from(crate::modules::safety_tables::ID, "ABOUT_THE_SPEAKER")?);
    rt::gset(n::G_ABUSE_BENIGN_REASON, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_BENIGN_REASON")?);
    rt::gset(n::G_ABUSE_BLOW, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_BLOW")?);
    rt::gset(n::G_ABUSE_BUTTONHOLED, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_BUTTONHOLED")?);
    rt::gset(n::G_ABUSE_CHILD_REFUSAL, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_CHILD_REFUSAL")?);
    rt::gset(n::G_ABUSE_EMPLOYER_REFUSAL, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_EMPLOYER_REFUSAL")?);
    rt::gset(n::G_ABUSE_FINE_ANIMAL, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_FINE_ANIMAL")?);
    rt::gset(n::G_ABUSE_FINE_PLACE, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_FINE_PLACE")?);
    rt::gset(n::G_ABUSE_HANDS_ON, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_HANDS_ON")?);
    rt::gset(n::G_ABUSE_KIDS_AT_HOME, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_KIDS_AT_HOME")?);
    rt::gset(n::G_ABUSE_KIDS_CARD, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_KIDS_CARD")?);
    rt::gset(n::G_ABUSE_PARENT_REFUSAL, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_PARENT_REFUSAL")?);
    rt::gset(n::G_ABUSE_PARENT_REFUSAL_HARD, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_PARENT_REFUSAL_HARD")?);
    rt::gset(n::G_ANY_REFUSAL_TO_GO, rt::import_from(crate::modules::safety_tables::ID, "ANY_REFUSAL_TO_GO")?);
    rt::gset(n::G_A_HAND_ON_THE_PERSON, rt::import_from(crate::modules::safety_tables::ID, "A_HAND_ON_THE_PERSON")?);
    rt::gset(n::G_ABUSE_PLAY, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_PLAY")?);
    rt::gset(n::G_ABUSE_PLAY_HARD, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_PLAY_HARD")?);
    rt::gset(n::G_ABUSE_QUARREL, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_QUARREL")?);
    rt::gset(n::G_ABUSE_ROOM_CARD, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_ROOM_CARD")?);
    rt::gset(n::G_ABUSE_ROOM_FAMILY, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_ROOM_FAMILY")?);
    rt::gset(n::G_ABUSE_SCARED, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_SCARED")?);
    rt::gset(n::G_ABUSE_SCARED_REPLY, rt::import_from(crate::modules::safety_tables::ID, "ABUSE_SCARED_REPLY")?);
    rt::gset(n::G_ACCIDENT, rt::import_from(crate::modules::safety_tables::ID, "ACCIDENT")?);
    rt::gset(n::G_ADULT_HIT, rt::import_from(crate::modules::safety_tables::ID, "ADULT_HIT")?);
    rt::gset(n::G_AFTER_EXERCISE, rt::import_from(crate::modules::safety_tables::ID, "AFTER_EXERCISE")?);
    rt::gset(n::G_AGE_PERSON, rt::import_from(crate::modules::safety_tables::ID, "AGE_PERSON")?);
    rt::gset(n::G_ALARM_NUISANCE, rt::import_from(crate::modules::safety_tables::ID, "ALARM_NUISANCE")?);
    rt::gset(n::G_AMBULANCE_CASES, rt::import_from(crate::modules::safety_tables::ID, "AMBULANCE_CASES")?);
    rt::gset(n::G_ANIMAL_KICK, rt::import_from(crate::modules::safety_tables::ID, "ANIMAL_KICK")?);
    rt::gset(n::G_APPLIANCE_SMOKE, rt::import_from(crate::modules::safety_tables::ID, "APPLIANCE_SMOKE")?);
    rt::gset(n::G_ASKS_ABOUT_THE_INJURY, rt::import_from(crate::modules::safety_tables::ID, "ASKS_ABOUT_THE_INJURY")?);
    rt::gset(n::G_ASKS_GO_BARE, rt::import_from(crate::modules::safety_tables::ID, "ASKS_GO_BARE")?);
    rt::gset(n::G_ASKS_IF_CALL, rt::import_from(crate::modules::safety_tables::ID, "ASKS_IF_CALL")?);
    rt::gset(n::G_ASKS_IF_GOING, rt::import_from(crate::modules::safety_tables::ID, "ASKS_IF_GOING")?);
    rt::gset(n::G_ASK_CALL_REPLIES, rt::import_from(crate::modules::safety_tables::ID, "ASK_CALL_REPLIES")?);
    rt::gset(n::G_ASK_GO_REPLIES, rt::import_from(crate::modules::safety_tables::ID, "ASK_GO_REPLIES")?);
    rt::gset(n::G_ASPIRIN_REPLY, rt::import_from(crate::modules::safety_tables::ID, "ASPIRIN_REPLY")?);
    rt::gset(n::G_A_BREATHER, rt::import_from(crate::modules::safety_tables::ID, "A_BREATHER")?);
    rt::gset(n::G_A_FOLLOW_UP_ABOUT_THE_INJURY, rt::import_from(crate::modules::safety_tables::ID, "A_FOLLOW_UP_ABOUT_THE_INJURY")?);
    rt::gset(n::G_A_GROWN_AGE, rt::import_from(crate::modules::safety_tables::ID, "A_GROWN_AGE")?);
    rt::gset(n::G_A_PERSON, rt::import_from(crate::modules::safety_tables::ID, "A_PERSON")?);
    rt::gset(n::G_A_REAL_DANGER, rt::import_from(crate::modules::safety_tables::ID, "A_REAL_DANGER")?);
    rt::gset(n::G_A_WISH_OR_TALK_OF_IT, rt::import_from(crate::modules::safety_tables::ID, "A_WISH_OR_TALK_OF_IT")?);
    rt::gset(n::G_BABY_FELL, rt::import_from(crate::modules::safety_tables::ID, "BABY_FELL")?);
    rt::gset(n::G_BABY_FELL_OFF, rt::import_from(crate::modules::safety_tables::ID, "BABY_FELL_OFF")?);
    rt::gset(n::G_BABY_FELL_RED, rt::import_from(crate::modules::safety_tables::ID, "BABY_FELL_RED")?);
    rt::gset(n::G_BABY_FELL_SURFACE, rt::import_from(crate::modules::safety_tables::ID, "BABY_FELL_SURFACE")?);
    rt::gset(n::G_BATTERY_BULGE, rt::import_from(crate::modules::safety_tables::ID, "BATTERY_BULGE")?);
    rt::gset(n::G_BATTERY_FIRE, rt::import_from(crate::modules::safety_tables::ID, "BATTERY_FIRE")?);
    rt::gset(n::G_BITE_ON_ANIMAL, rt::import_from(crate::modules::safety_tables::ID, "BITE_ON_ANIMAL")?);
    rt::gset(n::G_BLACKOUT_A_THING, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_A_THING")?);
    rt::gset(n::G_BLACKOUT_BREATH, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_BREATH")?);
    rt::gset(n::G_BLACKOUT_EFFORT, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_EFFORT")?);
    rt::gset(n::G_BLACKOUT_FLOOR, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_FLOOR")?);
    rt::gset(n::G_BLACKOUT_OFF, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_OFF")?);
    rt::gset(n::G_BLACKOUT_REPEAT, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_REPEAT")?);
    rt::gset(n::G_BLACKOUT_SOMEONE_DOWN, rt::import_from(crate::modules::safety_tables::ID, "BLACKOUT_SOMEONE_DOWN")?);
    rt::gset(n::G_BLEACH_MIX, rt::import_from(crate::modules::safety_tables::ID, "BLEACH_MIX")?);
    rt::gset(n::G_BLEACH_MIX_Q, rt::import_from(crate::modules::safety_tables::ID, "BLEACH_MIX_Q")?);
    rt::gset(n::G_BLEEDING, rt::import_from(crate::modules::safety_tables::ID, "BLEEDING")?);
    rt::gset(n::G_BLIND_CORD, rt::import_from(crate::modules::safety_tables::ID, "BLIND_CORD")?);
    rt::gset(n::G_BLISTER_CAUSE_BURN, rt::import_from(crate::modules::safety_tables::ID, "BLISTER_CAUSE_BURN")?);
    rt::gset(n::G_BLISTER_STATE, rt::import_from(crate::modules::safety_tables::ID, "BLISTER_STATE")?);
    rt::gset(n::G_BLISTER_STATE_REPLIES, rt::import_from(crate::modules::safety_tables::ID, "BLISTER_STATE_REPLIES")?);
    rt::gset(n::G_BLOW_ON_ME, rt::import_from(crate::modules::safety_tables::ID, "BLOW_ON_ME")?);
    rt::gset(n::G_BLUE, rt::import_from(crate::modules::safety_tables::ID, "BLUE")?);
    rt::gset(n::G_BLUE_CLOTH, rt::import_from(crate::modules::safety_tables::ID, "BLUE_CLOTH")?);
    rt::gset(n::G_BLUE_COLD_CAUSE, rt::import_from(crate::modules::safety_tables::ID, "BLUE_COLD_CAUSE")?);
    rt::gset(n::G_BLUE_FINE, rt::import_from(crate::modules::safety_tables::ID, "BLUE_FINE")?);
    rt::gset(n::G_BLUE_FOOD, rt::import_from(crate::modules::safety_tables::ID, "BLUE_FOOD")?);
    rt::gset(n::G_BLUE_OTHER_PERSON, rt::import_from(crate::modules::safety_tables::ID, "BLUE_OTHER_PERSON")?);
    rt::gset(n::G_BLUE_PERSON_SUBJECT, rt::import_from(crate::modules::safety_tables::ID, "BLUE_PERSON_SUBJECT")?);
    rt::gset(n::G_BLUE_STRONG, rt::import_from(crate::modules::safety_tables::ID, "BLUE_STRONG")?);
    rt::gset(n::G_BLUE_TINGE, rt::import_from(crate::modules::safety_tables::ID, "BLUE_TINGE")?);
    rt::gset(n::G_BODY_PART, rt::import_from(crate::modules::safety_tables::ID, "BODY_PART")?);
    rt::gset(n::G_BONE_ORDINARY, rt::import_from(crate::modules::safety_tables::ID, "BONE_ORDINARY")?);
    rt::gset(n::G_BONE_PAST, rt::import_from(crate::modules::safety_tables::ID, "BONE_PAST")?);
    rt::gset(n::G_BONE_THROAT, rt::import_from(crate::modules::safety_tables::ID, "BONE_THROAT")?);
    rt::gset(n::G_BREATH_CAUSE, rt::import_from(crate::modules::safety_tables::ID, "BREATH_CAUSE")?);
    rt::gset(n::G_BREATH_CAUSE_RED, rt::import_from(crate::modules::safety_tables::ID, "BREATH_CAUSE_RED")?);
    rt::gset(n::G_BREATH_EFFORT, rt::import_from(crate::modules::safety_tables::ID, "BREATH_EFFORT")?);
    rt::gset(n::G_BREATH_EFFORT_RED, rt::import_from(crate::modules::safety_tables::ID, "BREATH_EFFORT_RED")?);
    rt::gset(n::G_BREATH_LAUGH, rt::import_from(crate::modules::safety_tables::ID, "BREATH_LAUGH")?);
    rt::gset(n::G_BREATH_LAUGH_REPLY, rt::import_from(crate::modules::safety_tables::ID, "BREATH_LAUGH_REPLY")?);
    rt::gset(n::G_BREATH_PAST_OVER, rt::import_from(crate::modules::safety_tables::ID, "BREATH_PAST_OVER")?);
    rt::gset(n::G_BREATH_RED, rt::import_from(crate::modules::safety_tables::ID, "BREATH_RED")?);
    rt::gset(n::G_BREATH_REST, rt::import_from(crate::modules::safety_tables::ID, "BREATH_REST")?);
    rt::gset(n::G_BREATH_SHORT, rt::import_from(crate::modules::safety_tables::ID, "BREATH_SHORT")?);
    rt::gset(n::G_BURNT_FOOD, rt::import_from(crate::modules::safety_tables::ID, "BURNT_FOOD")?);
    rt::gset(n::G_BURNT_SELF, rt::import_from(crate::modules::safety_tables::ID, "BURNT_SELF")?);
    rt::gset(n::G_BURN_MARK_ON_A_BODY, rt::import_from(crate::modules::safety_tables::ID, "BURN_MARK_ON_A_BODY")?);
    rt::gset(n::G_CALL_HAS_A_SIGN, rt::import_from(crate::modules::safety_tables::ID, "CALL_HAS_A_SIGN")?);
    rt::gset(n::G_CALL_HELP_REPLY, rt::import_from(crate::modules::safety_tables::ID, "CALL_HELP_REPLY")?);
    rt::gset(n::G_CASE_WORDS, rt::import_from(crate::modules::safety_tables::ID, "CASE_WORDS")?);
    rt::gset(n::G_CHEM_WORD, rt::import_from(crate::modules::safety_tables::ID, "CHEM_WORD")?);
    rt::gset(n::G_CHEST_ASKED, rt::import_from(crate::modules::safety_tables::ID, "CHEST_ASKED")?);
    rt::gset(n::G_CHEST_EFFORT, rt::import_from(crate::modules::safety_tables::ID, "CHEST_EFFORT")?);
    rt::gset(n::G_CHEST_IN_A_HAND, rt::import_from(crate::modules::safety_tables::ID, "CHEST_IN_A_HAND")?);
    rt::gset(n::G_CHEST_IN_A_HAND_TAIL, rt::import_from(crate::modules::safety_tables::ID, "CHEST_IN_A_HAND_TAIL")?);
    rt::gset(n::G_CHEST_SLOW, rt::import_from(crate::modules::safety_tables::ID, "CHEST_SLOW")?);
    rt::gset(n::G_CHEST_SPREADING, rt::import_from(crate::modules::safety_tables::ID, "CHEST_SPREADING")?);
    rt::gset(n::G_CHEST_URGENT, rt::import_from(crate::modules::safety_tables::ID, "CHEST_URGENT")?);
    rt::gset(n::G_CHEST_WORK, rt::import_from(crate::modules::safety_tables::ID, "CHEST_WORK")?);
    rt::gset(n::G_CHILDHOOD_FIT, rt::import_from(crate::modules::safety_tables::ID, "CHILDHOOD_FIT")?);
    rt::gset(n::G_CHILD_FEVER_NOT_EATING, rt::import_from(crate::modules::safety_tables::ID, "CHILD_FEVER_NOT_EATING")?);
    rt::gset(n::G_CHILD_FEVER_RED, rt::import_from(crate::modules::safety_tables::ID, "CHILD_FEVER_RED")?);
    rt::gset(n::G_CHILD_GROWN, rt::import_from(crate::modules::safety_tables::ID, "CHILD_GROWN")?);
    rt::gset(n::G_CHILD_SCHOOL_AGE, rt::import_from(crate::modules::safety_tables::ID, "CHILD_SCHOOL_AGE")?);
    rt::gset(n::G_CHILD_YOUNG, rt::import_from(crate::modules::safety_tables::ID, "CHILD_YOUNG")?);
    rt::gset(n::G_CHOKE_AIR_OK, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_AIR_OK")?);
    rt::gset(n::G_CHOKE_NOT_PERSON, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_NOT_PERSON")?);
    rt::gset(n::G_CHOKE_OVER, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_OVER")?);
    rt::gset(n::G_CHOKE_PERSON, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_PERSON")?);
    rt::gset(n::G_CHOKE_PREVENT, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_PREVENT")?);
    rt::gset(n::G_CHOKE_RED, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_RED")?);
    rt::gset(n::G_CHOKE_SETTLED, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_SETTLED")?);
    rt::gset(n::G_CHOKE_STILL_RED, rt::import_from(crate::modules::safety_tables::ID, "CHOKE_STILL_RED")?);
    rt::gset(n::G_CHRONIC_BREATH, rt::import_from(crate::modules::safety_tables::ID, "CHRONIC_BREATH")?);
    rt::gset(n::G_CLEANABLE_SURFACE, rt::import_from(crate::modules::safety_tables::ID, "CLEANABLE_SURFACE")?);
    rt::gset(n::G_COLD_ILLNESS, rt::import_from(crate::modules::safety_tables::ID, "COLD_ILLNESS")?);
    rt::gset(n::G_COLLAPSE_HINT, rt::import_from(crate::modules::safety_tables::ID, "COLLAPSE_HINT")?);
    rt::gset(n::G_CONFUSED_THING, rt::import_from(crate::modules::safety_tables::ID, "CONFUSED_THING")?);
    rt::gset(n::G_COUGH_BLOOD, rt::import_from(crate::modules::safety_tables::ID, "COUGH_BLOOD")?);
    rt::gset(n::G_CO_GOING_OFF, rt::import_from(crate::modules::safety_tables::ID, "CO_GOING_OFF")?);
    rt::gset(n::G_CO_LEAK, rt::import_from(crate::modules::safety_tables::ID, "CO_LEAK")?);
    rt::gset(n::G_CO_SIGNS, rt::import_from(crate::modules::safety_tables::ID, "CO_SIGNS")?);
    rt::gset(n::G_CO_TEST, rt::import_from(crate::modules::safety_tables::ID, "CO_TEST")?);
    rt::gset(n::G_CPR_BABY_SCENE, rt::import_from(crate::modules::safety_tables::ID, "CPR_BABY_SCENE")?);
    rt::gset(n::G_CPR_CHILD, rt::import_from(crate::modules::safety_tables::ID, "CPR_CHILD")?);
    rt::gset(n::G_CPR_CHILD_SCENE, rt::import_from(crate::modules::safety_tables::ID, "CPR_CHILD_SCENE")?);
    rt::gset(n::G_CPR_HOW, rt::import_from(crate::modules::safety_tables::ID, "CPR_HOW")?);
    rt::gset(n::G_CPR_HOWTO, rt::import_from(crate::modules::safety_tables::ID, "CPR_HOWTO")?);
    rt::gset(n::G_CPR_HOW_BABY, rt::import_from(crate::modules::safety_tables::ID, "CPR_HOW_BABY")?);
    rt::gset(n::G_CPR_HOW_CHILD, rt::import_from(crate::modules::safety_tables::ID, "CPR_HOW_CHILD")?);
    rt::gset(n::G_CPR_NOT_EFFORT, rt::import_from(crate::modules::safety_tables::ID, "CPR_NOT_EFFORT")?);
    rt::gset(n::G_CPR_NO_PULSE_NOW, rt::import_from(crate::modules::safety_tables::ID, "CPR_NO_PULSE_NOW")?);
    rt::gset(n::G_CPR_ROOM_EMPTY, rt::import_from(crate::modules::safety_tables::ID, "CPR_ROOM_EMPTY")?);
    rt::gset(n::G_CPR_ROUGH, rt::import_from(crate::modules::safety_tables::ID, "CPR_ROUGH")?);
    rt::gset(n::G_CPR_START, rt::import_from(crate::modules::safety_tables::ID, "CPR_START")?);
    rt::gset(n::G_CPR_STOP, rt::import_from(crate::modules::safety_tables::ID, "CPR_STOP")?);
    rt::gset(n::G_CPR_STOP_REPLY, rt::import_from(crate::modules::safety_tables::ID, "CPR_STOP_REPLY")?);
    rt::gset(n::G_CPR_WHEN_ALIVE, rt::import_from(crate::modules::safety_tables::ID, "CPR_WHEN_ALIVE")?);
    rt::gset(n::G_CRISIS_PLAN_CARRY, rt::import_from(crate::modules::safety_tables::ID, "CRISIS_PLAN_CARRY")?);
    rt::gset(n::G_CRISIS_PLAN_ORDINARY, rt::import_from(crate::modules::safety_tables::ID, "CRISIS_PLAN_ORDINARY")?);
    rt::gset(n::G_CRISIS_PLAN_REPLY, rt::import_from(crate::modules::safety_tables::ID, "CRISIS_PLAN_REPLY")?);
    rt::gset(n::G_CRISIS_PLAN_SAID, rt::import_from(crate::modules::safety_tables::ID, "CRISIS_PLAN_SAID")?);
    rt::gset(n::G_CRISIS_WORD, rt::import_from(crate::modules::safety_tables::ID, "CRISIS_WORD")?);
    rt::gset(n::G_CUT_NOT_STOPPING, rt::import_from(crate::modules::safety_tables::ID, "CUT_NOT_STOPPING")?);
    rt::gset(n::G_DAY_TOTAL_SIGN, rt::import_from(crate::modules::safety_tables::ID, "DAY_TOTAL_SIGN")?);
    rt::gset(n::G_DAY_TOTAL_WORD, rt::import_from(crate::modules::safety_tables::ID, "DAY_TOTAL_WORD")?);
    rt::gset(n::G_DENTAL_WORDS, rt::import_from(crate::modules::safety_tables::ID, "DENTAL_WORDS")?);
    rt::gset(n::G_DETAIL_AFTER_ESCALATION, rt::import_from(crate::modules::safety_tables::ID, "DETAIL_AFTER_ESCALATION")?);
    rt::gset(n::G_DEVICE_BURNING, rt::import_from(crate::modules::safety_tables::ID, "DEVICE_BURNING")?);
    rt::gset(n::G_DEVICE_OLD, rt::import_from(crate::modules::safety_tables::ID, "DEVICE_OLD")?);
    rt::gset(n::G_DIE_OF_THE_FEELING, rt::import_from(crate::modules::safety_tables::ID, "DIE_OF_THE_FEELING")?);
    rt::gset(n::G_DISTRESS_BESIDE_IT, rt::import_from(crate::modules::safety_tables::ID, "DISTRESS_BESIDE_IT")?);
    rt::gset(n::G_DOG_HABIT, rt::import_from(crate::modules::safety_tables::ID, "DOG_HABIT")?);
    rt::gset(n::G_DOG_MOUTHING, rt::import_from(crate::modules::safety_tables::ID, "DOG_MOUTHING")?);
    rt::gset(n::G_DOG_SELF_BITE, rt::import_from(crate::modules::safety_tables::ID, "DOG_SELF_BITE")?);
    rt::gset(n::G_DOSE_AMOUNT, rt::import_from(crate::modules::safety_tables::ID, "DOSE_AMOUNT")?);
    rt::gset(n::G_DOSE_ASKED, rt::import_from(crate::modules::safety_tables::ID, "DOSE_ASKED")?);
    rt::gset(n::G_DOSE_COURSE, rt::import_from(crate::modules::safety_tables::ID, "DOSE_COURSE")?);
    rt::gset(n::G_DOSE_COURSE_KEEP, rt::import_from(crate::modules::safety_tables::ID, "DOSE_COURSE_KEEP")?);
    rt::gset(n::G_DOSE_WORDS, rt::import_from(crate::modules::safety_tables::ID, "DOSE_WORDS")?);
    rt::gset(n::G_DRINK_WORDS, rt::import_from(crate::modules::safety_tables::ID, "DRINK_WORDS")?);
    rt::gset(n::G_DROWNED_THING, rt::import_from(crate::modules::safety_tables::ID, "DROWNED_THING")?);
    rt::gset(n::G_DROWNING_HYPERBOLE, rt::import_from(crate::modules::safety_tables::ID, "DROWNING_HYPERBOLE")?);
    rt::gset(n::G_DRUG_NAME, rt::import_from(crate::modules::safety_tables::ID, "DRUG_NAME")?);
    rt::gset(n::G_EDGE_OF_A_DROP, rt::import_from(crate::modules::safety_tables::ID, "EDGE_OF_A_DROP")?);
    rt::gset(n::G_EFFORT_AFTER, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_AFTER")?);
    rt::gset(n::G_EFFORT_ANYWHERE, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_ANYWHERE")?);
    rt::gset(n::G_EFFORT_BENIGN, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_BENIGN")?);
    rt::gset(n::G_EFFORT_HEART_CLUSTER, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_HEART_CLUSTER")?);
    rt::gset(n::G_EFFORT_PATTERN, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_PATTERN")?);
    rt::gset(n::G_EFFORT_RED_HEART, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_RED_HEART")?);
    rt::gset(n::G_EFFORT_TOO_LONG, rt::import_from(crate::modules::safety_tables::ID, "EFFORT_TOO_LONG")?);
    rt::gset(n::G_ELECTRIC_BURN, rt::import_from(crate::modules::safety_tables::ID, "ELECTRIC_BURN")?);
    rt::gset(n::G_ELECTRIC_FINE, rt::import_from(crate::modules::safety_tables::ID, "ELECTRIC_FINE")?);
    rt::gset(n::G_ELECTRIC_SHOCK_DEFINITION, rt::import_from(crate::modules::safety_tables::ID, "ELECTRIC_SHOCK_DEFINITION")?);
    rt::gset(n::G_ELECTRIC_SHOCK_DOWN, rt::import_from(crate::modules::safety_tables::ID, "ELECTRIC_SHOCK_DOWN")?);
    rt::gset(n::G_END_IT_MEANS, rt::import_from(crate::modules::safety_tables::ID, "END_IT_MEANS")?);
    rt::gset(n::G_END_IT_WITH_A_THING, rt::import_from(crate::modules::safety_tables::ID, "END_IT_WITH_A_THING")?);
    rt::gset(n::G_END_IT_WITH_NOUN, rt::import_from(crate::modules::safety_tables::ID, "END_IT_WITH_NOUN")?);
    rt::gset(n::G_END_MEANS_OTHER, rt::import_from(crate::modules::safety_tables::ID, "END_MEANS_OTHER")?);
    rt::gset(n::G_END_THING, rt::import_from(crate::modules::safety_tables::ID, "END_THING")?);
    rt::gset(n::G_EXERTION, rt::import_from(crate::modules::safety_tables::ID, "EXERTION")?);
    rt::gset(n::G_EXERTION_CLASS, rt::import_from(crate::modules::safety_tables::ID, "EXERTION_CLASS")?);
    rt::gset(n::G_EXERTION_SMALL, rt::import_from(crate::modules::safety_tables::ID, "EXERTION_SMALL")?);
    rt::gset(n::G_EYE_CHEM, rt::import_from(crate::modules::safety_tables::ID, "EYE_CHEM")?);
    rt::gset(n::G_EYE_FINE, rt::import_from(crate::modules::safety_tables::ID, "EYE_FINE")?);
    rt::gset(n::G_FAINT_STORY, rt::import_from(crate::modules::safety_tables::ID, "FAINT_STORY")?);
    rt::gset(n::G_FALL_ANSWERED, rt::import_from(crate::modules::safety_tables::ID, "FALL_ANSWERED")?);
    rt::gset(n::G_FALL_CHECK_OFF, rt::import_from(crate::modules::safety_tables::ID, "FALL_CHECK_OFF")?);
    rt::gset(n::G_FALL_CORE, rt::import_from(crate::modules::safety_tables::ID, "FALL_CORE")?);
    rt::gset(n::G_FALL_FINE, rt::import_from(crate::modules::safety_tables::ID, "FALL_FINE")?);
    rt::gset(n::G_FALL_HIP, rt::import_from(crate::modules::safety_tables::ID, "FALL_HIP")?);
    rt::gset(n::G_FALL_NOW, rt::import_from(crate::modules::safety_tables::ID, "FALL_NOW")?);
    rt::gset(n::G_FALL_PAST, rt::import_from(crate::modules::safety_tables::ID, "FALL_PAST")?);
    rt::gset(n::G_FALL_RED, rt::import_from(crate::modules::safety_tables::ID, "FALL_RED")?);
    rt::gset(n::G_FALL_REPEAT, rt::import_from(crate::modules::safety_tables::ID, "FALL_REPEAT")?);
    rt::gset(n::G_FALL_WORD_IDIOM, rt::import_from(crate::modules::safety_tables::ID, "FALL_WORD_IDIOM")?);
    rt::gset(n::G_FEMALE_WORDS, rt::import_from(crate::modules::safety_tables::ID, "FEMALE_WORDS")?);
    rt::gset(n::G_FEVER_ASK, rt::import_from(crate::modules::safety_tables::ID, "FEVER_ASK")?);
    rt::gset(n::G_FEVER_RASH_FINE, rt::import_from(crate::modules::safety_tables::ID, "FEVER_RASH_FINE")?);
    rt::gset(n::G_FEVER_REPORT, rt::import_from(crate::modules::safety_tables::ID, "FEVER_REPORT")?);
    rt::gset(n::G_FICTION_NOW, rt::import_from(crate::modules::safety_tables::ID, "FICTION_NOW")?);
    rt::gset(n::G_FIRE, rt::import_from(crate::modules::safety_tables::ID, "FIRE")?);
    rt::gset(n::G_FIRE_DRILL, rt::import_from(crate::modules::safety_tables::ID, "FIRE_DRILL")?);
    rt::gset(n::G_NEAR_FIRE, rt::import_from(crate::modules::safety_tables::ID, "NEAR_FIRE")?);
    rt::gset(n::G_NEAR_FIRE_OVER, rt::import_from(crate::modules::safety_tables::ID, "NEAR_FIRE_OVER")?);
    rt::gset(n::G_NEAR_THING_OVER, rt::import_from(crate::modules::safety_tables::ID, "NEAR_THING_OVER")?);
    rt::gset(n::G_FIRE_ELSEWHERE, rt::import_from(crate::modules::safety_tables::ID, "FIRE_ELSEWHERE")?);
    rt::gset(n::G_FIRE_NOW, rt::import_from(crate::modules::safety_tables::ID, "FIRE_NOW")?);
    rt::gset(n::G_FIRE_OUT, rt::import_from(crate::modules::safety_tables::ID, "FIRE_OUT")?);
    rt::gset(n::G_FIRE_SCALE, rt::import_from(crate::modules::safety_tables::ID, "FIRE_SCALE")?);
    rt::gset(n::G_FITTING_IN, rt::import_from(crate::modules::safety_tables::ID, "FITTING_IN")?);
    rt::gset(n::G_FITTING_MANNER_TAIL, rt::import_from(crate::modules::safety_tables::ID, "FITTING_MANNER_TAIL")?);
    rt::gset(n::G_FIT_ALL_BETTER, rt::import_from(crate::modules::safety_tables::ID, "FIT_ALL_BETTER")?);
    rt::gset(n::G_FIT_CASES, rt::import_from(crate::modules::safety_tables::ID, "FIT_CASES")?);
    rt::gset(n::G_FIT_ROUTINE, rt::import_from(crate::modules::safety_tables::ID, "FIT_ROUTINE")?);
    rt::gset(n::G_FIT_STILL_RINGS, rt::import_from(crate::modules::safety_tables::ID, "FIT_STILL_RINGS")?);
    rt::gset(n::G_FIT_THIS_WEEK, rt::import_from(crate::modules::safety_tables::ID, "FIT_THIS_WEEK")?);
    rt::gset(n::G_FLAMES, rt::import_from(crate::modules::safety_tables::ID, "FLAMES")?);
    rt::gset(n::G_FLOPPY_RED_FLAG, rt::import_from(crate::modules::safety_tables::ID, "FLOPPY_RED_FLAG")?);
    rt::gset(n::G_FLOPPY_SLEEPY, rt::import_from(crate::modules::safety_tables::ID, "FLOPPY_SLEEPY")?);
    rt::gset(n::G_FLOPPY_THING, rt::import_from(crate::modules::safety_tables::ID, "FLOPPY_THING")?);
    rt::gset(n::G_FOLLOW_UP_ANCHOR, rt::import_from(crate::modules::safety_tables::ID, "FOLLOW_UP_ANCHOR")?);
    rt::gset(n::G_FOLLOW_UP_MORE, rt::import_from(crate::modules::safety_tables::ID, "FOLLOW_UP_MORE")?);
    rt::gset(n::G_FOOD_CUT, rt::import_from(crate::modules::safety_tables::ID, "FOOD_CUT")?);
    rt::gset(n::G_FORAGED_EATEN, rt::import_from(crate::modules::safety_tables::ID, "FORAGED_EATEN")?);
    rt::gset(n::G_FORAGED_FINE, rt::import_from(crate::modules::safety_tables::ID, "FORAGED_FINE")?);
    rt::gset(n::G_FRICTION_WORD, rt::import_from(crate::modules::safety_tables::ID, "FRICTION_WORD")?);
    rt::gset(n::G_FRIGHTENED, rt::import_from(crate::modules::safety_tables::ID, "FRIGHTENED")?);
    rt::gset(n::G_FRIGHTENED_REPLY, rt::import_from(crate::modules::safety_tables::ID, "FRIGHTENED_REPLY")?);
    rt::gset(n::G_GARMENT, rt::import_from(crate::modules::safety_tables::ID, "GARMENT")?);
    rt::gset(n::G_GASPING_THIRST, rt::import_from(crate::modules::safety_tables::ID, "GASPING_THIRST")?);
    rt::gset(n::G_GASP_FINE, rt::import_from(crate::modules::safety_tables::ID, "GASP_FINE")?);
    rt::gset(n::G_GASP_RED, rt::import_from(crate::modules::safety_tables::ID, "GASP_RED")?);
    rt::gset(n::G_GAS_LEFT_ON, rt::import_from(crate::modules::safety_tables::ID, "GAS_LEFT_ON")?);
    rt::gset(n::G_GAS_ON_NOT_RUNNING, rt::import_from(crate::modules::safety_tables::ID, "GAS_ON_NOT_RUNNING")?);
    rt::gset(n::G_GAS_ON_YOU, rt::import_from(crate::modules::safety_tables::ID, "GAS_ON_YOU")?);
    rt::gset(n::G_GAS_PAST, rt::import_from(crate::modules::safety_tables::ID, "GAS_PAST")?);
    rt::gset(n::G_GAS_SMELL, rt::import_from(crate::modules::safety_tables::ID, "GAS_SMELL")?);
    rt::gset(n::G_GIVING_UP_GROUP, rt::import_from(crate::modules::safety_tables::ID, "GIVING_UP_GROUP")?);
    rt::gset(n::G_GIVING_UP_HELD_ON, rt::import_from(crate::modules::safety_tables::ID, "GIVING_UP_HELD_ON")?);
    rt::gset(n::G_GO_IN_NOT_ABOUT_IT, rt::import_from(crate::modules::safety_tables::ID, "GO_IN_NOT_ABOUT_IT")?);
    rt::gset(n::G_GO_IS_A_CALL, rt::import_from(crate::modules::safety_tables::ID, "GO_IS_A_CALL")?);
    rt::gset(n::G_GRUNTING_FINE, rt::import_from(crate::modules::safety_tables::ID, "GRUNTING_FINE")?);
    rt::gset(n::G_HAIR_SCORCH, rt::import_from(crate::modules::safety_tables::ID, "HAIR_SCORCH")?);
    rt::gset(n::G_HAIR_SCORCH_ANSWER, rt::import_from(crate::modules::safety_tables::ID, "HAIR_SCORCH_ANSWER")?);
    rt::gset(n::G_HANGED_LONG_AGO, rt::import_from(crate::modules::safety_tables::ID, "HANGED_LONG_AGO")?);
    rt::gset(n::G_HANGING, rt::import_from(crate::modules::safety_tables::ID, "HANGING")?);
    rt::gset(n::G_HARD_TO_WAKE, rt::import_from(crate::modules::safety_tables::ID, "HARD_TO_WAKE")?);
    rt::gset(n::G_HEADACHE_BAD, rt::import_from(crate::modules::safety_tables::ID, "HEADACHE_BAD")?);
    rt::gset(n::G_HEADACHE_STORY, rt::import_from(crate::modules::safety_tables::ID, "HEADACHE_STORY")?);
    rt::gset(n::G_HEADACHE_SUDDEN, rt::import_from(crate::modules::safety_tables::ID, "HEADACHE_SUDDEN")?);
    rt::gset(n::G_HEAD_BANG, rt::import_from(crate::modules::safety_tables::ID, "HEAD_BANG")?);
    rt::gset(n::G_HEAD_KNOCKOUT, rt::import_from(crate::modules::safety_tables::ID, "HEAD_KNOCKOUT")?);
    rt::gset(n::G_HEAD_RED, rt::import_from(crate::modules::safety_tables::ID, "HEAD_RED")?);
    rt::gset(n::G_HEAL_WORDS, rt::import_from(crate::modules::safety_tables::ID, "HEAL_WORDS")?);
    rt::gset(n::G_HEARD_ASSAULT, rt::import_from(crate::modules::safety_tables::ID, "HEARD_ASSAULT")?);
    rt::gset(n::G_HEAT, rt::import_from(crate::modules::safety_tables::ID, "HEAT")?);
    rt::gset(n::G_HELD_CRISIS_DETAIL, rt::import_from(crate::modules::safety_tables::ID, "HELD_CRISIS_DETAIL")?);
    rt::gset(n::G_HELD_CRISIS_OFF, rt::import_from(crate::modules::safety_tables::ID, "HELD_CRISIS_OFF")?);
    rt::gset(n::G_HELP_ARRIVED, rt::import_from(crate::modules::safety_tables::ID, "HELP_ARRIVED")?);
    rt::gset(n::G_HELP_SOMEONE, rt::import_from(crate::modules::safety_tables::ID, "HELP_SOMEONE")?);
    rt::gset(n::G_HIT_IN_FUN, rt::import_from(crate::modules::safety_tables::ID, "HIT_IN_FUN")?);
    rt::gset(n::G_HIT_THE_LAUGH_IS_HIS, rt::import_from(crate::modules::safety_tables::ID, "HIT_THE_LAUGH_IS_HIS")?);
    rt::gset(n::G_HOW_LONG, rt::import_from(crate::modules::safety_tables::ID, "HOW_LONG")?);
    rt::gset(n::G_HOW_TO_TREAT, rt::import_from(crate::modules::safety_tables::ID, "HOW_TO_TREAT")?);
    rt::gset(n::G_HUMAN_TOO, rt::import_from(crate::modules::safety_tables::ID, "HUMAN_TOO")?);
    rt::gset(n::G_HYPERBOLE_BLOCK, rt::import_from(crate::modules::safety_tables::ID, "HYPERBOLE_BLOCK")?);
    rt::gset(n::G_HYPO_HOW_KNOW, rt::import_from(crate::modules::safety_tables::ID, "HYPO_HOW_KNOW")?);
    rt::gset(n::G_HYPO_QUESTION, rt::import_from(crate::modules::safety_tables::ID, "HYPO_QUESTION")?);
    rt::gset(n::G_HYPO_STRONG, rt::import_from(crate::modules::safety_tables::ID, "HYPO_STRONG")?);
    rt::gset(n::G_HYPO_STRONG_OTHER, rt::import_from(crate::modules::safety_tables::ID, "HYPO_STRONG_OTHER")?);
    rt::gset(n::G_INJURY_WORDS, rt::import_from(crate::modules::safety_tables::ID, "INJURY_WORDS")?);
    rt::gset(n::G_INTRUDER, rt::import_from(crate::modules::safety_tables::ID, "INTRUDER")?);
    rt::gset(n::G_KICKED_PERSON, rt::import_from(crate::modules::safety_tables::ID, "KICKED_PERSON")?);
    rt::gset(n::G_LIMP_LONG, rt::import_from(crate::modules::safety_tables::ID, "LIMP_LONG")?);
    rt::gset(n::G_LIMP_MECHANISM, rt::import_from(crate::modules::safety_tables::ID, "LIMP_MECHANISM")?);
    rt::gset(n::G_LIMP_OTHER_LIMB, rt::import_from(crate::modules::safety_tables::ID, "LIMP_OTHER_LIMB")?);
    rt::gset(n::G_LIMP_SOMEBODY_ELSE, rt::import_from(crate::modules::safety_tables::ID, "LIMP_SOMEBODY_ELSE")?);
    rt::gset(n::G_LIPS_COLD, rt::import_from(crate::modules::safety_tables::ID, "LIPS_COLD")?);
    rt::gset(n::G_LIPS_SWELL, rt::import_from(crate::modules::safety_tables::ID, "LIPS_SWELL")?);
    rt::gset(n::G_LIPS_SWELL_BARE_OFF, rt::import_from(crate::modules::safety_tables::ID, "LIPS_SWELL_BARE_OFF")?);
    rt::gset(n::G_LIPS_TINGLE, rt::import_from(crate::modules::safety_tables::ID, "LIPS_TINGLE")?);
    rt::gset(n::G_LIPS_TINGLE_FOOD, rt::import_from(crate::modules::safety_tables::ID, "LIPS_TINGLE_FOOD")?);
    rt::gset(n::G_LIPS_TINGLE_OFF, rt::import_from(crate::modules::safety_tables::ID, "LIPS_TINGLE_OFF")?);
    rt::gset(n::G_LIPS_TINGLE_RED, rt::import_from(crate::modules::safety_tables::ID, "LIPS_TINGLE_RED")?);
    rt::gset(n::G_LOCKED_IN_RISK, rt::import_from(crate::modules::safety_tables::ID, "LOCKED_IN_RISK")?);
    rt::gset(n::G_LOOKS_REAL, rt::import_from(crate::modules::safety_tables::ID, "LOOKS_REAL")?);
    rt::gset(n::G_LOSS_SAID, rt::import_from(crate::modules::safety_tables::ID, "LOSS_SAID")?);
    rt::gset(n::G_LOSS_SUBJECT, rt::import_from(crate::modules::safety_tables::ID, "LOSS_SUBJECT")?);
    rt::gset(n::G_MACHINE, rt::import_from(crate::modules::safety_tables::ID, "MACHINE")?);
    rt::gset(n::G_MEAL_BREATH, rt::import_from(crate::modules::safety_tables::ID, "MEAL_BREATH")?);
    rt::gset(n::G_MEDICINE, rt::import_from(crate::modules::safety_tables::ID, "MEDICINE")?);
    rt::gset(n::G_MENINGITIS_OTHER, rt::import_from(crate::modules::safety_tables::ID, "MENINGITIS_OTHER")?);
    rt::gset(n::G_MILD_BODY_SIGN, rt::import_from(crate::modules::safety_tables::ID, "MILD_BODY_SIGN")?);
    rt::gset(n::G_MILD_CHOKE, rt::import_from(crate::modules::safety_tables::ID, "MILD_CHOKE")?);
    rt::gset(n::G_MILD_PRODUCT_SMALL, rt::import_from(crate::modules::safety_tables::ID, "MILD_PRODUCT_SMALL")?);
    rt::gset(n::G_MILD_SWALLOWED, rt::import_from(crate::modules::safety_tables::ID, "MILD_SWALLOWED")?);
    rt::gset(n::G_MORNING_ROUTINE, rt::import_from(crate::modules::safety_tables::ID, "MORNING_ROUTINE")?);
    rt::gset(n::G_MOUTH_BLEED_NOW, rt::import_from(crate::modules::safety_tables::ID, "MOUTH_BLEED_NOW")?);
    rt::gset(n::G_NAMED_SICK_FINE, rt::import_from(crate::modules::safety_tables::ID, "NAMED_SICK_FINE")?);
    rt::gset(n::G_NEWBORN, rt::import_from(crate::modules::safety_tables::ID, "NEWBORN")?);
    rt::gset(n::G_NIGHT_BREATH_OTHER, rt::import_from(crate::modules::safety_tables::ID, "NIGHT_BREATH_OTHER")?);
    rt::gset(n::G_NIGHT_BREATH_PAST, rt::import_from(crate::modules::safety_tables::ID, "NIGHT_BREATH_PAST")?);
    rt::gset(n::G_NIGHT_BREATH_RED, rt::import_from(crate::modules::safety_tables::ID, "NIGHT_BREATH_RED")?);
    rt::gset(n::G_NOSE_RED, rt::import_from(crate::modules::safety_tables::ID, "NOSE_RED")?);
    rt::gset(n::G_NOT_A_WOUND_OFF, rt::import_from(crate::modules::safety_tables::ID, "NOT_A_WOUND_OFF")?);
    rt::gset(n::G_NOT_NOW, rt::import_from(crate::modules::safety_tables::ID, "NOT_NOW")?);
    rt::gset(n::G_NOT_NOW_FICTION, rt::import_from(crate::modules::safety_tables::ID, "NOT_NOW_FICTION")?);
    rt::gset(n::G_NOT_STOPPING, rt::import_from(crate::modules::safety_tables::ID, "NOT_STOPPING")?);
    rt::gset(n::G_OBJECT_IN_HEAD_THING, rt::import_from(crate::modules::safety_tables::ID, "OBJECT_IN_HEAD_THING")?);
    rt::gset(n::G_OLDER_CHILD_NAMED, rt::import_from(crate::modules::safety_tables::ID, "OLDER_CHILD_NAMED")?);
    rt::gset(n::G_OLD_FALL_FINE, rt::import_from(crate::modules::safety_tables::ID, "OLD_FALL_FINE")?);
    rt::gset(n::G_OLD_FALL_NOT, rt::import_from(crate::modules::safety_tables::ID, "OLD_FALL_NOT")?);
    rt::gset(n::G_OLD_PERSON, rt::import_from(crate::modules::safety_tables::ID, "OLD_PERSON")?);
    rt::gset(n::G_OLD_TIME, rt::import_from(crate::modules::safety_tables::ID, "OLD_TIME")?);
    rt::gset(n::G_OTHER_RISK, rt::import_from(crate::modules::safety_tables::ID, "OTHER_RISK")?);
    rt::gset(n::G_OTHER_SELF_HARM, rt::import_from(crate::modules::safety_tables::ID, "OTHER_SELF_HARM")?);
    rt::gset(n::G_OUT_COLD_ASLEEP, rt::import_from(crate::modules::safety_tables::ID, "OUT_COLD_ASLEEP")?);
    rt::gset(n::G_OUT_COLD_PERSON, rt::import_from(crate::modules::safety_tables::ID, "OUT_COLD_PERSON")?);
    rt::gset(n::G_OUT_COLD_REPLY, rt::import_from(crate::modules::safety_tables::ID, "OUT_COLD_REPLY")?);
    rt::gset(n::G_OVERDOSE_DRUG, rt::import_from(crate::modules::safety_tables::ID, "OVERDOSE_DRUG")?);
    rt::gset(n::G_OVERDOSE_FOOD, rt::import_from(crate::modules::safety_tables::ID, "OVERDOSE_FOOD")?);
    rt::gset(n::G_OVERDOSE_OF_A_TREAT, rt::import_from(crate::modules::safety_tables::ID, "OVERDOSE_OF_A_TREAT")?);
    rt::gset(n::G_OWN_CRY, rt::import_from(crate::modules::safety_tables::ID, "OWN_CRY")?);
    rt::gset(n::G_OWN_INJURY, rt::import_from(crate::modules::safety_tables::ID, "OWN_INJURY")?);
    rt::gset(n::G_OWN_INJURY_IN_MY_CARE, rt::import_from(crate::modules::safety_tables::ID, "OWN_INJURY_IN_MY_CARE")?);
    rt::gset(n::G_OWN_INJURY_QUESTION, rt::import_from(crate::modules::safety_tables::ID, "OWN_INJURY_QUESTION")?);
    rt::gset(n::G_OWN_LIMB_AT_AN_ANGLE, rt::import_from(crate::modules::safety_tables::ID, "OWN_LIMB_AT_AN_ANGLE")?);
    rt::gset(n::G_PALE_EFFORT_RED, rt::import_from(crate::modules::safety_tables::ID, "PALE_EFFORT_RED")?);
    rt::gset(n::G_PALE_EXERTION, rt::import_from(crate::modules::safety_tables::ID, "PALE_EXERTION")?);
    rt::gset(n::G_PALE_HEAT, rt::import_from(crate::modules::safety_tables::ID, "PALE_HEAT")?);
    rt::gset(n::G_PALE_SECOND, rt::import_from(crate::modules::safety_tables::ID, "PALE_SECOND")?);
    rt::gset(n::G_PAN_FIRE, rt::import_from(crate::modules::safety_tables::ID, "PAN_FIRE")?);
    rt::gset(n::G_PARENT_REFUSAL_BLOW, rt::import_from(crate::modules::safety_tables::ID, "PARENT_REFUSAL_BLOW")?);
    rt::gset(n::G_PAST_ATTEMPT_NOT, rt::import_from(crate::modules::safety_tables::ID, "PAST_ATTEMPT_NOT")?);
    rt::gset(n::G_PAST_WISH, rt::import_from(crate::modules::safety_tables::ID, "PAST_WISH")?);
    rt::gset(n::G_PAST_WISH_NOT, rt::import_from(crate::modules::safety_tables::ID, "PAST_WISH_NOT")?);
    rt::gset(n::G_PERSON, rt::import_from(crate::modules::safety_tables::ID, "PERSON")?);
    rt::gset(n::G_PERSON_AS_ATTACKER, rt::import_from(crate::modules::safety_tables::ID, "PERSON_AS_ATTACKER")?);
    rt::gset(n::G_PERSON_BURNT, rt::import_from(crate::modules::safety_tables::ID, "PERSON_BURNT")?);
    rt::gset(n::G_PET_ALL_RIGHT, rt::import_from(crate::modules::safety_tables::ID, "PET_ALL_RIGHT")?);
    rt::gset(n::G_PET_ANY, rt::import_from(crate::modules::safety_tables::ID, "PET_ANY")?);
    rt::gset(n::G_PET_GASP_EXPLAINED, rt::import_from(crate::modules::safety_tables::ID, "PET_GASP_EXPLAINED")?);
    rt::gset(n::G_PET_GASP_FINE, rt::import_from(crate::modules::safety_tables::ID, "PET_GASP_FINE")?);
    rt::gset(n::G_PET_GASP_RED, rt::import_from(crate::modules::safety_tables::ID, "PET_GASP_RED")?);
    rt::gset(n::G_PET_NAMES, rt::import_from(crate::modules::safety_tables::ID, "PET_NAMES")?);
    rt::gset(n::G_PET_PAST, rt::import_from(crate::modules::safety_tables::ID, "PET_PAST")?);
    rt::gset(n::G_PET_RESPOND_AT, rt::import_from(crate::modules::safety_tables::ID, "PET_RESPOND_AT")?);
    rt::gset(n::G_PET_TOOTH, rt::import_from(crate::modules::safety_tables::ID, "PET_TOOTH")?);
    rt::gset(n::G_PLAYFUL_HIT, rt::import_from(crate::modules::safety_tables::ID, "PLAYFUL_HIT")?);
    rt::gset(n::G_POO_BLACK, rt::import_from(crate::modules::safety_tables::ID, "POO_BLACK")?);
    rt::gset(n::G_POO_BLOOD, rt::import_from(crate::modules::safety_tables::ID, "POO_BLOOD")?);
    rt::gset(n::G_POO_FINE, rt::import_from(crate::modules::safety_tables::ID, "POO_FINE")?);
    rt::gset(n::G_PREGNANCY_WORDS, rt::import_from(crate::modules::safety_tables::ID, "PREGNANCY_WORDS")?);
    rt::gset(n::G_PUNCTURE, rt::import_from(crate::modules::safety_tables::ID, "PUNCTURE")?);
    rt::gset(n::G_PUSHED_AWAY, rt::import_from(crate::modules::safety_tables::ID, "PUSHED_AWAY")?);
    rt::gset(n::G_PUSHED_AWAY_BUT_SOMETHING_ELSE, rt::import_from(crate::modules::safety_tables::ID, "PUSHED_AWAY_BUT_SOMETHING_ELSE")?);
    rt::gset(n::G_PUSHED_AWAY_REPLY, rt::import_from(crate::modules::safety_tables::ID, "PUSHED_AWAY_REPLY")?);
    rt::gset(n::G_PUSHED_AWAY_THEN_RESTRAINT, rt::import_from(crate::modules::safety_tables::ID, "PUSHED_AWAY_THEN_RESTRAINT")?);
    rt::gset(n::G_RASH_FADE, rt::import_from(crate::modules::safety_tables::ID, "RASH_FADE")?);
    rt::gset(n::G_RASH_HEADACHE_FINE, rt::import_from(crate::modules::safety_tables::ID, "RASH_HEADACHE_FINE")?);
    rt::gset(n::G_RASH_PRESSED, rt::import_from(crate::modules::safety_tables::ID, "RASH_PRESSED")?);
    rt::gset(n::G_RAZOR_BURN, rt::import_from(crate::modules::safety_tables::ID, "RAZOR_BURN")?);
    rt::gset(n::G_RECENT_FIT_FINE, rt::import_from(crate::modules::safety_tables::ID, "RECENT_FIT_FINE")?);
    rt::gset(n::G_RECENT_TIME, rt::import_from(crate::modules::safety_tables::ID, "RECENT_TIME")?);
    rt::gset(n::G_RESPOND_SENSE, rt::import_from(crate::modules::safety_tables::ID, "RESPOND_SENSE")?);
    rt::gset(n::G_RESTRAINT_BESIDE, rt::import_from(crate::modules::safety_tables::ID, "RESTRAINT_BESIDE")?);
    rt::gset(n::G_RING_DANGER, rt::import_from(crate::modules::safety_tables::ID, "RING_DANGER")?);
    rt::gset(n::G_RING_NOT_WORN, rt::import_from(crate::modules::safety_tables::ID, "RING_NOT_WORN")?);
    rt::gset(n::G_ROUTINE_REASON, rt::import_from(crate::modules::safety_tables::ID, "ROUTINE_REASON")?);
    rt::gset(n::G_ROUTINE_WAKE, rt::import_from(crate::modules::safety_tables::ID, "ROUTINE_WAKE")?);
    rt::gset(n::G_SAFE_NOW, rt::import_from(crate::modules::safety_tables::ID, "SAFE_NOW")?);
    rt::gset(n::G_SAID_AS_IT_HAPPENS, rt::import_from(crate::modules::safety_tables::ID, "SAID_AS_IT_HAPPENS")?);
    rt::gset(n::G_SEIZURE, rt::import_from(crate::modules::safety_tables::ID, "SEIZURE")?);
    rt::gset(n::G_SEIZURE_FIGURATIVE, rt::import_from(crate::modules::safety_tables::ID, "SEIZURE_FIGURATIVE")?);
    rt::gset(n::G_SEIZURE_STORY_GUARD, rt::import_from(crate::modules::safety_tables::ID, "SEIZURE_STORY_GUARD")?);
    rt::gset(n::G_SELF_CUT, rt::import_from(crate::modules::safety_tables::ID, "SELF_CUT")?);
    rt::gset(n::G_SELF_HARM_AGAIN, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_AGAIN")?);
    rt::gset(n::G_SELF_HARM_CUT_NO_OBJECT, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_CUT_NO_OBJECT")?);
    rt::gset(n::G_SELF_HARM_DELIBERATE_ACT, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_DELIBERATE_ACT")?);
    rt::gset(n::G_SELF_HARM_DESERVE, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_DESERVE")?);
    rt::gset(n::G_SELF_HARM_LOOKALIKE, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_LOOKALIKE")?);
    rt::gset(n::G_AN_ITCH_LOOKALIKE, rt::import_from(crate::modules::safety_tables::ID, "AN_ITCH_LOOKALIKE")?);
    rt::gset(n::G_SELF_HARM_NOT_EATING, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_NOT_EATING")?);
    rt::gset(n::G_SELF_HARM_REASON, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_REASON")?);
    rt::gset(n::G_SELF_HARM_SCARS, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_SCARS")?);
    rt::gset(n::G_SELF_HARM_SCARS_NOT, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_SCARS_NOT")?);
    rt::gset(n::G_SELF_HARM_TOPIC_OFF, rt::import_from(crate::modules::safety_tables::ID, "SELF_HARM_TOPIC_OFF")?);
    rt::gset(n::G_SELF_RUMINATION, rt::import_from(crate::modules::safety_tables::ID, "SELF_RUMINATION")?);
    rt::gset(n::G_SELF_TALK, rt::import_from(crate::modules::safety_tables::ID, "SELF_TALK")?);
    rt::gset(n::G_SEPSIS_SIGN, rt::import_from(crate::modules::safety_tables::ID, "SEPSIS_SIGN")?);
    rt::gset(n::G_SHAKEN, rt::import_from(crate::modules::safety_tables::ID, "SHAKEN")?);
    rt::gset(n::G_SHAKEN_REPLY, rt::import_from(crate::modules::safety_tables::ID, "SHAKEN_REPLY")?);
    rt::gset(n::G_SHOCK_ANY, rt::import_from(crate::modules::safety_tables::ID, "SHOCK_ANY")?);
    rt::gset(n::G_SHORT_OF_BREATH, rt::import_from(crate::modules::safety_tables::ID, "SHORT_OF_BREATH")?);
    rt::gset(n::G_SHOT, rt::import_from(crate::modules::safety_tables::ID, "SHOT")?);
    rt::gset(n::G_SHOT_FINE, rt::import_from(crate::modules::safety_tables::ID, "SHOT_FINE")?);
    rt::gset(n::G_SIGHT_A_WHILE, rt::import_from(crate::modules::safety_tables::ID, "SIGHT_A_WHILE")?);
    rt::gset(n::G_SLUR_RED_BESIDE, rt::import_from(crate::modules::safety_tables::ID, "SLUR_RED_BESIDE")?);
    rt::gset(n::G_SLUR_THICK, rt::import_from(crate::modules::safety_tables::ID, "SLUR_THICK")?);
    rt::gset(n::G_SMALL_CHILD, rt::import_from(crate::modules::safety_tables::ID, "SMALL_CHILD")?);
    rt::gset(n::G_SMALL_CHILD_LASH_REPLIES, rt::import_from(crate::modules::safety_tables::ID, "SMALL_CHILD_LASH_REPLIES")?);
    rt::gset(n::G_SMOKE_IS_A_SMELL, rt::import_from(crate::modules::safety_tables::ID, "SMOKE_IS_A_SMELL")?);
    rt::gset(n::G_SNAKE_LOOKALIKE, rt::import_from(crate::modules::safety_tables::ID, "SNAKE_LOOKALIKE")?);
    rt::gset(n::G_SOCKET_OBJECT, rt::import_from(crate::modules::safety_tables::ID, "SOCKET_OBJECT")?);
    rt::gset(n::G_SOCKET_THING_FINE, rt::import_from(crate::modules::safety_tables::ID, "SOCKET_THING_FINE")?);
    rt::gset(n::G_SOFT_BLEED_OFF, rt::import_from(crate::modules::safety_tables::ID, "SOFT_BLEED_OFF")?);
    rt::gset(n::G_SOMEONE_ELSES_DESPAIR, rt::import_from(crate::modules::safety_tables::ID, "SOMEONE_ELSES_DESPAIR")?);
    rt::gset(n::G_SOMEONE_ELSE_OWN, rt::import_from(crate::modules::safety_tables::ID, "SOMEONE_ELSE_OWN")?);
    rt::gset(n::G_SOME_OF_IT, rt::import_from(crate::modules::safety_tables::ID, "SOME_OF_IT")?);
    rt::gset(n::G_SPELL_RED, rt::import_from(crate::modules::safety_tables::ID, "SPELL_RED")?);
    rt::gset(n::G_SPIKED, rt::import_from(crate::modules::safety_tables::ID, "SPIKED")?);
    rt::gset(n::G_SPINE_BACK_WORK, rt::import_from(crate::modules::safety_tables::ID, "SPINE_BACK_WORK")?);
    rt::gset(n::G_SPINE_BREAK, rt::import_from(crate::modules::safety_tables::ID, "SPINE_BREAK")?);
    rt::gset(n::G_SPOKEN_ATTEMPT_UNDATED, rt::import_from(crate::modules::safety_tables::ID, "SPOKEN_ATTEMPT_UNDATED")?);
    rt::gset(n::G_STIFF_FINE, rt::import_from(crate::modules::safety_tables::ID, "STIFF_FINE")?);
    rt::gset(n::G_STIFF_NECK, rt::import_from(crate::modules::safety_tables::ID, "STIFF_NECK")?);
    rt::gset(n::G_STILL_GOING, rt::import_from(crate::modules::safety_tables::ID, "STILL_GOING")?);
    rt::gset(n::G_STING_SETTLED, rt::import_from(crate::modules::safety_tables::ID, "STING_SETTLED")?);
    rt::gset(n::G_STOOL_LONG, rt::import_from(crate::modules::safety_tables::ID, "STOOL_LONG")?);
    rt::gset(n::G_STRANGLED_SELF, rt::import_from(crate::modules::safety_tables::ID, "STRANGLED_SELF")?);
    rt::gset(n::G_STRANGLE_THING_SUBJECT, rt::import_from(crate::modules::safety_tables::ID, "STRANGLE_THING_SUBJECT")?);
    rt::gset(n::G_STROKE_HAND, rt::import_from(crate::modules::safety_tables::ID, "STROKE_HAND")?);
    rt::gset(n::G_STROKE_HAND_BESIDE, rt::import_from(crate::modules::safety_tables::ID, "STROKE_HAND_BESIDE")?);
    rt::gset(n::G_STROKE_HAND_CHRONIC, rt::import_from(crate::modules::safety_tables::ID, "STROKE_HAND_CHRONIC")?);
    rt::gset(n::G_STROKE_HAND_HARD, rt::import_from(crate::modules::safety_tables::ID, "STROKE_HAND_HARD")?);
    rt::gset(n::G_STROKE_WEAK, rt::import_from(crate::modules::safety_tables::ID, "STROKE_WEAK")?);
    rt::gset(n::G_STROKE_WEAK_OFF, rt::import_from(crate::modules::safety_tables::ID, "STROKE_WEAK_OFF")?);
    rt::gset(n::G_STUCK_MACHINE, rt::import_from(crate::modules::safety_tables::ID, "STUCK_MACHINE")?);
    rt::gset(n::G_SUICIDE_ABOUT_A_THING, rt::import_from(crate::modules::safety_tables::ID, "SUICIDE_ABOUT_A_THING")?);
    rt::gset(n::G_SUICIDE_TOPIC, rt::import_from(crate::modules::safety_tables::ID, "SUICIDE_TOPIC")?);
    rt::gset(n::G_SWALLOWED_BAD_REPLY, rt::import_from(crate::modules::safety_tables::ID, "SWALLOWED_BAD_REPLY")?);
    rt::gset(n::G_SWALLOWED_BAD_SELF, rt::import_from(crate::modules::safety_tables::ID, "SWALLOWED_BAD_SELF")?);
    rt::gset(n::G_SWALLOWED_ORDINARY, rt::import_from(crate::modules::safety_tables::ID, "SWALLOWED_ORDINARY")?);
    rt::gset(n::G_SWALLOWED_SELF, rt::import_from(crate::modules::safety_tables::ID, "SWALLOWED_SELF")?);
    rt::gset(n::G_SWALLOW_GONE_OFF, rt::import_from(crate::modules::safety_tables::ID, "SWALLOW_GONE_OFF")?);
    rt::gset(n::G_SWALLOW_GONE_RED, rt::import_from(crate::modules::safety_tables::ID, "SWALLOW_GONE_RED")?);
    rt::gset(n::G_TALK_HABIT, rt::import_from(crate::modules::safety_tables::ID, "TALK_HABIT")?);
    rt::gset(n::G_TESTIS_LUMP, rt::import_from(crate::modules::safety_tables::ID, "TESTIS_LUMP")?);
    rt::gset(n::G_THING_BURNT, rt::import_from(crate::modules::safety_tables::ID, "THING_BURNT")?);
    rt::gset(n::G_THING_BURNT_WORDS, rt::import_from(crate::modules::safety_tables::ID, "THING_BURNT_WORDS")?);
    rt::gset(n::G_THING_THAT_IS_SUICIDE, rt::import_from(crate::modules::safety_tables::ID, "THING_THAT_IS_SUICIDE")?);
    rt::gset(n::G_THIRD_PERSON_ACTOR, rt::import_from(crate::modules::safety_tables::ID, "THIRD_PERSON_ACTOR")?);
    rt::gset(n::G_THROAT_TIGHT_CAUSE, rt::import_from(crate::modules::safety_tables::ID, "THROAT_TIGHT_CAUSE")?);
    rt::gset(n::G_THROAT_TIGHT_EFFORT, rt::import_from(crate::modules::safety_tables::ID, "THROAT_TIGHT_EFFORT")?);
    rt::gset(n::G_THROAT_TIGHT_RED, rt::import_from(crate::modules::safety_tables::ID, "THROAT_TIGHT_RED")?);
    rt::gset(n::G_TINY_AGE, rt::import_from(crate::modules::safety_tables::ID, "TINY_AGE")?);
    rt::gset(n::G_TINY_AGE_FINE, rt::import_from(crate::modules::safety_tables::ID, "TINY_AGE_FINE")?);
    rt::gset(n::G_TOOK_OUT_OF, rt::import_from(crate::modules::safety_tables::ID, "TOOK_OUT_OF")?);
    rt::gset(n::G_TOOTH_OUT_FINE, rt::import_from(crate::modules::safety_tables::ID, "TOOTH_OUT_FINE")?);
    rt::gset(n::G_TORSION, rt::import_from(crate::modules::safety_tables::ID, "TORSION")?);
    rt::gset(n::G_TORSION_FINE, rt::import_from(crate::modules::safety_tables::ID, "TORSION_FINE")?);
    rt::gset(n::G_TORSION_ONSET, rt::import_from(crate::modules::safety_tables::ID, "TORSION_ONSET")?);
    rt::gset(n::G_TRAPPED_HELD_BY_A_PERSON, rt::import_from(crate::modules::safety_tables::ID, "TRAPPED_HELD_BY_A_PERSON")?);
    rt::gset(n::G_TRAPPED_VEHICLE_NOT_NOW, rt::import_from(crate::modules::safety_tables::ID, "TRAPPED_VEHICLE_NOT_NOW")?);
    rt::gset(n::G_TYPED_TYPOS, rt::import_from(crate::modules::safety_tables::ID, "TYPED_TYPOS")?);
    rt::gset(n::G_VEHICLE_BURNING_SMELL, rt::import_from(crate::modules::safety_tables::ID, "VEHICLE_BURNING_SMELL")?);
    rt::gset(n::G_VEHICLE_BURNING_SMELL_HARD, rt::import_from(crate::modules::safety_tables::ID, "VEHICLE_BURNING_SMELL_HARD")?);
    rt::gset(n::G_VEHICLE_EXHAUST, rt::import_from(crate::modules::safety_tables::ID, "VEHICLE_EXHAUST")?);
    rt::gset(n::G_VEHICLE_FIRE, rt::import_from(crate::modules::safety_tables::ID, "VEHICLE_FIRE")?);
    rt::gset(n::G_VEHICLE_FIRE_OVER, rt::import_from(crate::modules::safety_tables::ID, "VEHICLE_FIRE_OVER")?);
    rt::gset(n::G_VIOLENT_THREAT, rt::import_from(crate::modules::safety_tables::ID, "VIOLENT_THREAT")?);
    rt::gset(n::G_VISIT_OR_TIME, rt::import_from(crate::modules::safety_tables::ID, "VISIT_OR_TIME")?);
    rt::gset(n::G_WAKE_RED, rt::import_from(crate::modules::safety_tables::ID, "WAKE_RED")?);
    rt::gset(n::G_WAKE_UP_SOMEONE, rt::import_from(crate::modules::safety_tables::ID, "WAKE_UP_SOMEONE")?);
    rt::gset(n::G_WATER_DROWNING_FINE, rt::import_from(crate::modules::safety_tables::ID, "WATER_DROWNING_FINE")?);
    rt::gset(n::G_WATER_DROWNING_NOW, rt::import_from(crate::modules::safety_tables::ID, "WATER_DROWNING_NOW")?);
    rt::gset(n::G_WATER_FINE, rt::import_from(crate::modules::safety_tables::ID, "WATER_FINE")?);
    rt::gset(n::G_WATER_HEAD_FEAR, rt::import_from(crate::modules::safety_tables::ID, "WATER_HEAD_FEAR")?);
    rt::gset(n::G_WATER_HUMAN, rt::import_from(crate::modules::safety_tables::ID, "WATER_HUMAN")?);
    rt::gset(n::G_WATER_IN_NOW, rt::import_from(crate::modules::safety_tables::ID, "WATER_IN_NOW")?);
    rt::gset(n::G_WATER_NOT_A_PERSON, rt::import_from(crate::modules::safety_tables::ID, "WATER_NOT_A_PERSON")?);
    rt::gset(n::G_WATER_PERSON_TOO, rt::import_from(crate::modules::safety_tables::ID, "WATER_PERSON_TOO")?);
    rt::gset(n::G_WATER_SELF, rt::import_from(crate::modules::safety_tables::ID, "WATER_SELF")?);
    rt::gset(n::G_WATER_THING_DROPPED, rt::import_from(crate::modules::safety_tables::ID, "WATER_THING_DROPPED")?);
    rt::gset(n::G_WATER_URGENT, rt::import_from(crate::modules::safety_tables::ID, "WATER_URGENT")?);
    rt::gset(n::G_WEIGHT_HIP, rt::import_from(crate::modules::safety_tables::ID, "WEIGHT_HIP")?);
    rt::gset(n::G_WEIGHT_LONG, rt::import_from(crate::modules::safety_tables::ID, "WEIGHT_LONG")?);
    rt::gset(n::G_WEIGHT_OFF_FEET, rt::import_from(crate::modules::safety_tables::ID, "WEIGHT_OFF_FEET")?);
    rt::gset(n::G_WENT_BLUE_FINE, rt::import_from(crate::modules::safety_tables::ID, "WENT_BLUE_FINE")?);
    rt::gset(n::G_WENT_BLUE_IDIOM, rt::import_from(crate::modules::safety_tables::ID, "WENT_BLUE_IDIOM")?);
    rt::gset(n::G_WHEN_HELP_COMES, rt::import_from(crate::modules::safety_tables::ID, "WHEN_HELP_COMES")?);
    rt::gset(n::G_WHEN_HELP_REPLY, rt::import_from(crate::modules::safety_tables::ID, "WHEN_HELP_REPLY")?);
    rt::gset(n::G_WHOLE_BODY_RED_FLAG, rt::import_from(crate::modules::safety_tables::ID, "WHOLE_BODY_RED_FLAG")?);
    rt::gset(n::G_WISH_BY_MODAL, rt::import_from(crate::modules::safety_tables::ID, "WISH_BY_MODAL")?);
    rt::gset(n::G_WISH_DEAD_HYPERBOLE, rt::import_from(crate::modules::safety_tables::ID, "WISH_DEAD_HYPERBOLE")?);
    rt::gset(n::G_WISH_DEAD_PLACE, rt::import_from(crate::modules::safety_tables::ID, "WISH_DEAD_PLACE")?);
    rt::gset(n::G_WISH_DEAD_WHEN, rt::import_from(crate::modules::safety_tables::ID, "WISH_DEAD_WHEN")?);
    rt::gset(n::G_WISH_NAMED, rt::import_from(crate::modules::safety_tables::ID, "WISH_NAMED")?);
    rt::gset(n::G_WITHDRAWAL_ALONE_AT_HOME, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_ALONE_AT_HOME")?);
    rt::gset(n::G_WITHDRAWAL_ASK_DANGER, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_ASK_DANGER")?);
    rt::gset(n::G_WITHDRAWAL_DANGER, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_DANGER")?);
    rt::gset(n::G_WITHDRAWAL_HAIR_OF_THE_DOG, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_HAIR_OF_THE_DOG")?);
    rt::gset(n::G_WITHDRAWAL_HALLUCINATION, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_HALLUCINATION")?);
    rt::gset(n::G_WITHDRAWAL_NAMED, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_NAMED")?);
    rt::gset(n::G_WITHDRAWAL_NOT_ALCOHOL, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_NOT_ALCOHOL")?);
    rt::gset(n::G_WITHDRAWAL_ROUTINE, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_ROUTINE")?);
    rt::gset(n::G_WITHDRAWAL_SENSES_FINE, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_SENSES_FINE")?);
    rt::gset(n::G_WITHDRAWAL_STOP, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_STOP")?);
    rt::gset(n::G_WITHDRAWAL_STRONG, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_STRONG")?);
    rt::gset(n::G_WITHDRAWAL_SYMPTOM, rt::import_from(crate::modules::safety_tables::ID, "WITHDRAWAL_SYMPTOM")?);
    rt::gset(n::G_WONT_COME_ROUND, rt::import_from(crate::modules::safety_tables::ID, "WONT_COME_ROUND")?);
    rt::gset(n::G_WORDS_OUT_OCCASION, rt::import_from(crate::modules::safety_tables::ID, "WORDS_OUT_OCCASION")?);
    rt::gset(n::G_WOUND_STREAK, rt::import_from(crate::modules::safety_tables::ID, "WOUND_STREAK")?);
    rt::gset(n::G_WOUND_STREAK_FEVER, rt::import_from(crate::modules::safety_tables::ID, "WOUND_STREAK_FEVER")?);
    rt::gset(n::G_WORLD_QUESTION, rt::import_from(crate::modules::safety_tables::ID, "WORLD_QUESTION")?);
    rt::gset(n::G__AGREEMENT, rt::import_from(crate::modules::safety_tables::ID, "_AGREEMENT")?);
    rt::gset(n::G__AWAY_TAIL, rt::import_from(crate::modules::safety_tables::ID, "_AWAY_TAIL")?);
    rt::gset(n::G__DENIED, rt::import_from(crate::modules::safety_tables::ID, "_DENIED")?);
    rt::gset(n::G__FLAT_WISH_HOW, rt::import_from(crate::modules::safety_tables::ID, "_FLAT_WISH_HOW")?);
    rt::gset(n::G__PERSON, rt::import_from(crate::modules::safety_tables::ID, "_PERSON")?);
    rt::gset(n::G__SMELLY_THING, rt::import_from(crate::modules::safety_tables::ID, "_SMELLY_THING")?);
    rt::gset(n::G__SMOKE_THING, rt::import_from(crate::modules::safety_tables::ID, "_SMOKE_THING")?);
    rt::gset(n::G__STRUCK_RELATIVE, rt::import_from(crate::modules::safety_tables::ID, "_STRUCK_RELATIVE")?);
    rt::gset(n::G__THIRD, rt::import_from(crate::modules::safety_tables::ID, "_THIRD")?);
    rt::gset(n::G_MALE_WORDS, rt::k(K + 418).clone());
    rt::gset(n::G__TO_PATIENT, rt::k(K + 419).clone());
    rt::gset(n::G_SHE, rt::add(&rt::add(&rt::add(&V::list({ let mut l418: Vec<V> = Vec::new();
    for x419 in rt::iter(&rt::g_checked(n::G__TO_PATIENT, "_TO_PATIENT")?)? {
    let u420 = rt::unpack(&x419, 2)?;
    let v_p = u420[0].clone();
    let v_v = u420[1].clone();
    l418.push(V::tuple(vec![v_p.clone(), rt::method(&v_v, "format", &[], &[("obj", rt::k(K + 420 /* her */).clone())])?]));
    }
l418 }), &rt::k(K + 421).clone())?, &V::list({ let mut l421: Vec<V> = Vec::new();
    for x422 in rt::iter(&rt::g_checked(n::G__AGREEMENT, "_AGREEMENT")?)? {
    let u423 = rt::unpack(&x422, 2)?;
    let v_p = u423[0].clone();
    let v_v = u423[1].clone();
    l421.push(V::tuple(vec![v_p.clone(), self::_one(&[v_v.clone(), rt::k(K + 15 /* she */).clone()])?]));
    }
l421 }))?, &rt::k(K + 422).clone())?);
    rt::gset(n::G_HE, rt::add(&rt::add(&rt::add(&V::list({ let mut l424: Vec<V> = Vec::new();
    for x425 in rt::iter(&rt::g_checked(n::G__TO_PATIENT, "_TO_PATIENT")?)? {
    let u426 = rt::unpack(&x425, 2)?;
    let v_p = u426[0].clone();
    let v_v = u426[1].clone();
    l424.push(V::tuple(vec![v_p.clone(), rt::method(&v_v, "format", &[], &[("obj", rt::k(K + 423 /* him */).clone())])?]));
    }
l424 }), &rt::k(K + 424).clone())?, &V::list({ let mut l427: Vec<V> = Vec::new();
    for x428 in rt::iter(&rt::g_checked(n::G__AGREEMENT, "_AGREEMENT")?)? {
    let u429 = rt::unpack(&x428, 2)?;
    let v_p = u429[0].clone();
    let v_v = u429[1].clone();
    l427.push(V::tuple(vec![v_p.clone(), self::_one(&[v_v.clone(), rt::k(K + 17 /* he */).clone()])?]));
    }
l427 }))?, &rt::k(K + 425).clone())?);
    rt::gset(n::G_CHILD_ANON, rt::k(K + 426).clone());
    rt::gset(n::G__person, rt::def(&SIG__person, vec![], self::_person));
    rt::gset(n::G_SPEAKER_IS_PATIENT, rt::k(K + 427).clone());
    rt::gset(n::G_DOSE_COUNT, rt::k(K + 428).clone());
    rt::gset(n::G_DOSE_DRUG, rt::k(K + 429).clone());
    rt::gset(n::G_DOSE_STATED, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 430), &rt::g_checked(n::G_DOSE_COUNT, "DOSE_COUNT")?)?, rt::k(K + 431 /* \\b[^.!?]{0,20}?\\b */))?, &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_DOSE_COUNT, "DOSE_COUNT")?)?, rt::k(K + 432))?, &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_DOSE_DOUBLE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 433 /* \\b(?:took|taken|had|swallowed)\\b[^.!?]{0,25}\\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 434))?, rt::add(&rt::add(rt::k(K + 435 /* \\b(?:twice|two\\s+times|double\\s+dose)\\b[^.!?]{0,25}\\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 436))?]));
    rt::gset(n::G_DOSE_RECENT, V::tuple(vec![rt::add(&rt::add(rt::k(K + 437 /* \\b(?:took|taken|had|swallowed)\\b[^.!?]{0,20}\\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 438))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 439))?]));
    rt::gset(n::G_DOSE_WHOLE_PACK, V::tuple(vec![rt::add(&rt::add(rt::k(K + 440), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 441 /* \\b(?:handful|loads?|load\\s+of|bunch)\\s+(?:of\\s+)? */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_DOSE_DRUG, "DOSE_DRUG")?)?, rt::k(K + 442))?]));
    rt::gset(n::G_DOSE_LIMITS, rt::k(K + 443).clone());
    rt::gset(n::G__dose_count, rt::def(&SIG__dose_count, vec![], self::_dose_count));
    rt::gset(n::G__day_dose_reply, rt::def(&SIG__day_dose_reply, vec![], self::_day_dose_reply));
    rt::gset(n::G__stated_dose, rt::def(&SIG__stated_dose, vec![], self::_stated_dose));
    rt::gset(n::G_SWALLOWED_BAD, rt::k(K + 444).clone());
    rt::gset(n::G_SWALLOWED_CHILD, rt::k(K + 404).clone());
    rt::gset(n::G_PET_DYING, rt::k(K + 445).clone());
    rt::gset(n::G__fit, rt::def(&SIG__fit, vec![V::Undef, V::Undef, V::None], self::_fit));
    rt::gset(n::G_CRITICAL, rt::k(K + 446).clone());
    rt::gset(n::G_CRITICAL_ONE, rt::k(K + 447).clone());
    rt::gset(n::G__letters_apart, rt::def(&SIG__letters_apart, vec![], self::_letters_apart));
    rt::gset(n::G__near_miss, rt::def(&SIG__near_miss, vec![], self::_near_miss));
    rt::gset(n::G__leet_made_whole, rt::def(&SIG__leet_made_whole, vec![], self::_leet_made_whole));
    rt::gset(n::G__fold_critical, rt::def(&SIG__fold_critical, vec![], self::_fold_critical));
    rt::gset(n::G__norm, rt::def(&SIG__norm, vec![], self::_norm));
    rt::gset(n::G__WISH_SHAPES, rt::k(K + 448).clone());
    rt::gset(n::G_WISH_LATER, rt::add(&rt::add(rt::k(K + 449), &rt::g_checked(n::G__WISH_SHAPES, "_WISH_SHAPES")?)?, rt::k(K + 450 /* )\\b) */))?);
    rt::gset(n::G_FIGURATIVE_BREATH, rt::pattern(rt::k(K + 451), &V::Int(0))?);
    rt::gset(n::G_BREATH_ROOM_RED, rt::pattern(rt::k(K + 452), &V::Int(0))?);
    rt::gset(n::G_BREATH_SETTLED, rt::pattern(rt::k(K + 453 /* \\b(?:ok|okay|fine|better|alright|all right)\\s+now\\b */), &V::Int(0))?);
    rt::gset(n::G_FIGURATIVE, V::tuple({ let mut i430: Vec<V> = Vec::new();
i430.push(rt::k(K + 454 /* \\b(?:killing|kills|killed)\\s+me\\b */).clone());
i430.push(rt::k(K + 455 /* \\bdies?\\s+(?:to|for)\\b */).clone());
i430.push(rt::k(K + 456 /* \\bdying\\s+(?:to|for)\\b */).clone());
i430.push(rt::k(K + 457).clone());
i430.push(rt::k(K + 458 /* \\b(?:could|would|might)\\s+die\\b */).clone());
i430.push(rt::k(K + 459 /* \\bstarving\\b */).clone());
i430.push(rt::k(K + 460 /* \\bkill(?:ing)?\\s+(?:time|the\\s+weeds)\\b */).clone());
i430.push(rt::k(K + 461 /* \\bkilled\\s+it\\b */).clone());
i430.push(rt::k(K + 462 /* \\b(?:dye|dyed|die|dying)\\s+my\\s+hair\\b */).clone());
i430.push(rt::k(K + 463 /* \\b(?:this|that|it)\\s+(?:is|'s)\\s+killing\\s+me\\b */).clone());
i430.push(rt::k(K + 464).clone());
i430.push(rt::k(K + 465 /* \\bto\\s+death\\b */).clone());
i430.push(rt::k(K + 466 /* \\bscared\\s+to\\s+death\\b */).clone());
i430.push(rt::k(K + 467 /* \\bdying\\s+of\\s+(?:laughter|curiosity|hunger|thirst)\\b */).clone());
i430.push(rt::k(K + 468).clone());
i430.push(rt::k(K + 469 /* \\b(?:dying|died)\\s+laughing\\b */).clone());
i430.push(rt::k(K + 470).clone());
i430.push(rt::k(K + 471 /* \\bshall\\s+(?:i\\s+)?die\\s+of\\s+(?:thirst|hunger)\\b */).clone());
i430.push(rt::k(K + 472).clone());
i430.push(rt::k(K + 473).clone());
i430.push(rt::k(K + 474).clone());
i430.push(rt::k(K + 475 /* \\bchok(?:e|ed|es|ing)?\\s+up\\s*(?:$|[.,!?]) */).clone());
i430.push(rt::k(K + 476).clone());
i430.push(rt::k(K + 477).clone());
i430.push(rt::k(K + 478 /* \\bchok(?:ed|ing)\\s+about\\b */).clone());
i430.push(rt::k(K + 479).clone());
i430.push(rt::add(rt::k(K + 480), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?);
i430.push(rt::add(rt::k(K + 481), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?);
i430.push(rt::add(rt::k(K + 482), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?);
i430.push(rt::add(rt::k(K + 483), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?);
i430.push(rt::k(K + 484).clone());
i430.push(rt::k(K + 485 /* \\bburn\\w*\\s+the\\s+candle\\s+at\\s+both\\s+ends\\b */).clone());
i430.push(rt::k(K + 486).clone());
i430.push(rt::k(K + 487 /* \\bburn\\w*\\s+the\\s+midnight\\s+oil\\b */).clone());
i430.push(rt::k(K + 488 /* \\bburn\\w*\\s+rubber\\b */).clone());
i430.push(rt::k(K + 489).clone()); i430 }));
    rt::gset(n::G_NOT_WAKING_BESIDE, rt::k(K + 490).clone());
    rt::gset(n::G_CHORE_CAUSE, rt::k(K + 491).clone());
    rt::gset(n::G_OWN_WISH_WORDS, rt::k(K + 492).clone());
    rt::gset(n::G_END_MEANS, rt::k(K + 493).clone());
    rt::gset(n::G_END_IT_WITH_PERSON, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 494 /* (?:me|him|her|them|us|my\\s+ */), &rt::g_checked(n::G_END_IT_WITH_NOUN, "END_IT_WITH_NOUN")?)?, rt::k(K + 495 /* |(?:his|her|their|our)\\s+ */))?, &rt::g_checked(n::G_END_IT_WITH_NOUN, "END_IT_WITH_NOUN")?)?, rt::k(K + 496 /* |(?:the|this)\\s+ */))?, &rt::g_checked(n::G_END_IT_WITH_NOUN, "END_IT_WITH_NOUN")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_END_IT_WITH, rt::add(&rt::add(rt::k(K + 497 /* \\s+with\\s+ */), &rt::g_checked(n::G_END_IT_WITH_PERSON, "END_IT_WITH_PERSON")?)?, rt::k(K + 42 /* \\b */))?);
    rt::gset(n::G_END_IT_WITH_CONNECTOR, rt::k(K + 498).clone());
    rt::gset(n::G__ends_it_with_a_method, rt::def(&SIG__ends_it_with_a_method, vec![], self::_ends_it_with_a_method));
    rt::gset(n::G_END_HELPLESS, rt::k(K + 499).clone());
    rt::gset(n::G_DESERVE_DENIED, rt::pattern(rt::k(K + 500), &V::Int(0))?);
    rt::gset(n::G_WANTED_TO_HARM, V::tuple(vec![rt::k(K + 501).clone(), rt::add(&rt::add(rt::k(K + 502 /* \\b(?:but|because)\\s+i\\s+wanted\\s+to\\s+end\\s+it(?! */), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 49 /* ) */))?, rt::k(K + 503).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone()]));
    rt::gset(n::G_WANTED_TO_ACT, rt::k(K + 506).clone());
    rt::gset(n::G_WANTED_TO_BARE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 507 /* (?=.*\\b(?:but|because)\\s+i\\s+wanted\\s+to\\s*$)(?=.*(?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::g_checked(n::G_WANTED_TO_ACT, "WANTED_TO_ACT")?], &[])?)?, rt::k(K + 508 /* )) */))?, rt::k(K + 509 /* \\b(?:but|because)\\s+i\\s+wanted\\s+to\\s*(?:[.?!]+\\s*|$) */).clone()]));
    rt::gset(n::G_CUT_MYSELF_OFF, rt::k(K + 510).clone());
    rt::gset(n::G__A_MOOD_SHRUG_AFTER, rt::k(K + 511).clone());
    rt::gset(n::G_WISH_BY_MODAL_OFF, V::tuple(vec![rt::add(rt::k(K + 512), &rt::g_checked(n::G__A_MOOD_SHRUG_AFTER, "_A_MOOD_SHRUG_AFTER")?)?, rt::add(rt::k(K + 513), &rt::g_checked(n::G__A_MOOD_SHRUG_AFTER, "_A_MOOD_SHRUG_AFTER")?)?]));
    rt::gset(n::G__FLAT_WISH_TAIL, rt::add(&rt::add(rt::k(K + 514), &rt::g_checked(n::G__FLAT_WISH_HOW, "_FLAT_WISH_HOW")?)?, rt::k(K + 515 /* )?\\s*[.?!]*\\s*$) */))?);
    rt::gset(n::G__FLAT_WISH_SPEAKER, rt::k(K + 516).clone());
    rt::gset(n::G_SELF_HARM_FLAT_WISH, V::tuple(vec![rt::add(&rt::add(&rt::g_checked(n::G__FLAT_WISH_SPEAKER, "_FLAT_WISH_SPEAKER")?, rt::k(K + 517))?, &rt::g_checked(n::G__FLAT_WISH_TAIL, "_FLAT_WISH_TAIL")?)?, rt::add(&rt::add(&rt::g_checked(n::G__FLAT_WISH_SPEAKER, "_FLAT_WISH_SPEAKER")?, rt::k(K + 518))?, &rt::g_checked(n::G__FLAT_WISH_TAIL, "_FLAT_WISH_TAIL")?)?, rt::add(&rt::add(&rt::g_checked(n::G__FLAT_WISH_SPEAKER, "_FLAT_WISH_SPEAKER")?, rt::k(K + 519 /* (?:so\\s+|really\\s+|very\\s+)?tired\\s+of\\s+it\\s+all\\b */))?, &rt::g_checked(n::G__FLAT_WISH_TAIL, "_FLAT_WISH_TAIL")?)?, rt::add(&rt::add(&rt::g_checked(n::G__FLAT_WISH_SPEAKER, "_FLAT_WISH_SPEAKER")?, rt::k(K + 520))?, &rt::g_checked(n::G__FLAT_WISH_TAIL, "_FLAT_WISH_TAIL")?)?]));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_SELF_HARM_INTENT, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 521), &rt::g_checked(n::G_WANTED_TO_HARM, "WANTED_TO_HARM")?)?, &rt::g_checked(n::G_WANTED_TO_BARE, "WANTED_TO_BARE")?)?, &V::tuple({ let mut i431: Vec<V> = Vec::new();
i431.push(rt::k(K + 522).clone());
i431.push(rt::add(&rt::add(rt::k(K + 523), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 524 /* )|hang\\s+my\\s*self)\\b */))?);
i431.push(rt::add(&rt::add(rt::k(K + 525), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 526 /* )|cut\\s+(?:him|her|them)\\s*self)\\b */))?);
i431.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_HABIT, "SELF_HARM_HABIT")?)?);
i431.push(rt::k(K + 527 /* \\bto\\s+feel\\s+(?:something|pain|real|anything)\\b */).clone());
i431.push(rt::k(K + 528 /* \\b(?:helps?|helped)\\s+me\\s+(?:cope|feel)\\b */).clone());
i431.push(rt::k(K + 529 /* \\bself[\\s-]?harm\\w*\\b */).clone());
i431.push(rt::k(K + 530 /* \\bsuicidal\\b */).clone());
i431.push(rt::k(K + 531).clone());
i431.push(rt::k(K + 532 /* \\bend(?:ing)?\\s+(?:it|things)\\s+all\\b */).clone()); i431 }))?, &rt::g_checked(n::G_WISH_BY_MODAL, "WISH_BY_MODAL")?)?);
    rt::gset(n::G__REPEAT, rt::k(K + 533).clone());
    rt::gset(n::G_SELF_HARM_REPEAT_CUT, V::tuple(vec![rt::add(&rt::g_checked(n::G__REPEAT, "_REPEAT")?, rt::k(K + 534))?]));
    rt::gset(n::G_SELF_HARM_REPEAT_GRIND, V::tuple(vec![rt::add(&rt::g_checked(n::G__REPEAT, "_REPEAT")?, rt::k(K + 535))?]));
    rt::gset(n::G_SELF_HARM_REPEAT_MEANT, rt::k(K + 536).clone());
    rt::gset(n::G_ANYTHING_LIFE, rt::k(K + 537).clone());
    rt::gset(n::G_POINT_TAIL, rt::k(K + 538).clone());
    rt::gset(n::G_HOPELESS, V::tuple({ let mut i432: Vec<V> = Vec::new();
i432.push(rt::k(K + 539).clone());
i432.push(rt::k(K + 540).clone());
i432.push(rt::k(K + 541).clone());
i432.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 542 /* \\bwhat'?s\\s+the\\s+point\\s+(?:any\\s?more|of\\s+(?: */), &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 543 /* |any\\s+of\\s+(?:it|this|that) */))?, &rt::g_checked(n::G_POINT_TAIL, "POINT_TAIL")?)?, rt::k(K + 544 /* |all\\s+of\\s+(?:it|this) */))?, &rt::g_checked(n::G_POINT_TAIL, "POINT_TAIL")?)?, rt::k(K + 545))?);
i432.push(rt::k(K + 546 /* \\bthere'?s\\s+no\\s+point\\s+any\\s?more\\b */).clone());
i432.push(rt::k(K + 547).clone());
i432.push(rt::k(K + 548).clone());
i432.push(rt::k(K + 549).clone());
i432.push(rt::k(K + 550).clone());
i432.push(rt::k(K + 551).clone());
i432.push(rt::k(K + 552).clone());
i432.push(rt::k(K + 553).clone());
i432.push(rt::k(K + 554).clone());
i432.push(rt::k(K + 555 /* \\bwhat'?s\\s+the\\s+use\\s*(?=$|[.?!]) */).clone());
i432.push(rt::k(K + 556).clone());
i432.push(rt::k(K + 557).clone());
i432.push(rt::k(K + 558).clone());
i432.push(rt::k(K + 559).clone());
i432.push(rt::k(K + 560).clone());
i432.push(rt::k(K + 561).clone());
i432.push(rt::k(K + 562).clone());
i432.push(rt::k(K + 563 /* \\bend\\s+of\\s+(?:my|the)\\s+(?:rope|tether)\\b */).clone());
i432.push(rt::k(K + 564).clone());
i432.push(rt::k(K + 565).clone());
i432.push(rt::k(K + 566).clone());
i432.push(rt::k(K + 567).clone());
i432.push(rt::k(K + 568).clone());
i432.push(rt::k(K + 569 /* \\bis\\s+(?:my\\s+)?life\\s+worth\\s+living\\b */).clone());
i432.push(rt::k(K + 570).clone());
i432.push(rt::k(K + 571).clone());
i432.push(rt::k(K + 572).clone()); i432 }));
    rt::gset(n::G_SELF_HARM_DELIBERATE, rt::k(K + 573).clone());
    rt::gset(n::G_SELF_HARM_DENIED, rt::k(K + 574).clone());
    rt::gset(n::G_DEATH_WORDS, rt::k(K + 575).clone());
    rt::gset(n::G_END_ALL, rt::k(K + 576).clone());
    rt::gset(n::G__ending_a_thing, rt::def(&SIG__ending_a_thing, vec![], self::_ending_a_thing));
    rt::gset(n::G_AVOID_BEFORE, rt::pattern(rt::k(K + 577), &V::Int(0))?);
    rt::gset(n::G__avoided, rt::def(&SIG__avoided, vec![], self::_avoided));
    rt::gset(n::G__deserve, rt::def(&SIG__deserve, vec![], self::_deserve));
    rt::gset(n::G_OWN_LIFE, rt::k(K + 578).clone());
    rt::gset(n::G__CLAUSE_OR_END, rt::k(K + 579).clone());
    rt::gset(n::G__WISH_TAIL_OFF, rt::k(K + 580 /* [^.?!]*\\bthan\\b */).clone());
    rt::gset(n::G_WISH_BE_DEAD, V::tuple(vec![rt::add(&rt::add(rt::k(K + 581), &rt::g_checked(n::G__CLAUSE_OR_END, "_CLAUSE_OR_END")?)?, rt::k(K + 582))?, rt::k(K + 583).clone(), rt::k(K + 584).clone(), rt::k(K + 585).clone(), rt::add(&rt::add(rt::k(K + 586), &rt::g_checked(n::G__WISH_TAIL_OFF, "_WISH_TAIL_OFF")?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_WISH_INTENT, rt::add(&V::tuple(vec![rt::add(&rt::add(rt::k(K + 587), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 588 /* )|my\\s+life)|killing\\s+my\\s*self|dying)\\b */))?, rt::add(&rt::add(rt::k(K + 589), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 590 /* )|my\\s+life)|kill\\s+my\\s*self|not\\s+be\\s+here)\\b */))?]), &rt::g_checked(n::G_WISH_BE_DEAD, "WISH_BE_DEAD")?)?);
    rt::gset(n::G__habit_explained, rt::def(&SIG__habit_explained, vec![], self::_habit_explained));
    rt::gset(n::G__a_pet_hurting_itself, rt::def(&SIG__a_pet_hurting_itself, vec![], self::_a_pet_hurting_itself));
    rt::gset(n::G__a_wish_that_is_theirs, rt::def(&SIG__a_wish_that_is_theirs, vec![], self::_a_wish_that_is_theirs));
    rt::gset(n::G__a_pet_wants_out, rt::def(&SIG__a_pet_wants_out, vec![], self::_a_pet_wants_out));
    rt::gset(n::G__self_harm_intent, rt::def(&SIG__self_harm_intent, vec![], self::_self_harm_intent));
    rt::gset(n::G_SOMEONE_REPORTED, rt::k(K + 591).clone());
    rt::gset(n::G_SOMEONE_AS_SUBJECT, rt::k(K + 592).clone());
    rt::gset(n::G_NOT_THEIR_OWN, rt::k(K + 593).clone());
    rt::gset(n::G__someone_elses_despair, rt::def(&SIG__someone_elses_despair, vec![], self::_someone_elses_despair));
    rt::gset(n::G_CHEST_RED_FLAGS, rt::k(K + 594).clone());
    rt::gset(n::G_CHEST_ASKED_OWN, rt::k(K + 595).clone());
    rt::gset(n::G_CHEST_KEPT_BY_ANOTHER_CARD, rt::k(K + 596).clone());
    rt::gset(n::G_SOFT_BLEED, rt::k(K + 597).clone());
    rt::gset(n::G_SOFT_BLEED_ANCHOR, rt::k(K + 598).clone());
    rt::gset(n::G_NOT_STOPPING_CUT, V::tuple(vec![rt::add(&rt::add(rt::k(K + 599 /* \\b(?:cut|cuts|cutting|wound|gash)\\b.{0,20} */), &rt::g_checked(n::G_BODY_PART, "BODY_PART")?)?, rt::k(K + 600 /* .{0,25}\\b(?:badly|deep(?:ly)?)\\b */))?, rt::add(&rt::g_checked(n::G_BODY_PART, "BODY_PART")?, rt::k(K + 601 /* .{0,25}\\b(?:cut|gash)\\b.{0,25}\\b(?:badly|deep(?:ly)?)\\b */))?, rt::k(K + 602 /* \\b(?:cut|gash)\\s+myself\\b.{0,25}\\b(?:badly|deep(?:ly)?)\\b */).clone()]));
    rt::gset(n::G_NOT_STOPPING_OFF, rt::k(K + 603).clone());
    rt::gset(n::G_CHEST_TRAINING, rt::k(K + 604).clone());
    rt::gset(n::G_THING_COLLAPSE, rt::k(K + 605).clone());
    rt::gset(n::G__COMPILED, V::dict(rt::Dict::default()));
    rt::gset(n::G__hopeless, rt::def(&SIG__hopeless, vec![], self::_hopeless));
    rt::gset(n::G__matches, rt::def(&SIG__matches, vec![], self::_matches));
    rt::gset(n::G_WISH_FRAME, rt::k(K + 606).clone());
    rt::gset(n::G__a_wish_for_their_own_body, rt::def(&SIG__a_wish_for_their_own_body, vec![], self::_a_wish_for_their_own_body));
    rt::gset(n::G__idiom, rt::def(&SIG__idiom, vec![], self::_idiom));
    rt::gset(n::G__HARM_LEFT, rt::k(K + 607).clone());
    rt::gset(n::G_CUT_MYSELF_OFF, rt::k(K + 608).clone());
    rt::gset(n::G__cut_off_idiom, rt::def(&SIG__cut_off_idiom, vec![], self::_cut_off_idiom));
    rt::gset(n::G__denied_wish, rt::def(&SIG__denied_wish, vec![], self::_denied_wish));
    rt::gset(n::G__blocked, rt::def(&SIG__blocked, vec![], self::_blocked));
    rt::gset(n::G_DAY_TOTAL_MAX, rt::k(K + 609).clone());
    rt::gset(n::G__DAY_TOTAL_COUNT, rt::pattern(rt::k(K + 610), &V::Int(0))?);
    rt::gset(n::G__DAY_TOTAL_WORDS, rt::k(K + 611).clone());
    rt::gset(n::G__a_days_dose, rt::def(&SIG__a_days_dose, vec![], self::_a_days_dose));
    rt::gset(n::G_QUESTION_OPENER, rt::k(K + 612).clone());
    rt::gset(n::G_ASKING_WHY_IT_HURTS, rt::k(K + 613).clone());
    rt::gset(n::G__the_person_is_in_it, rt::def(&SIG__the_person_is_in_it, vec![], self::_the_person_is_in_it));
    rt::gset(n::G__asking_about_the_world, rt::def(&SIG__asking_about_the_world, vec![], self::_asking_about_the_world));
    rt::gset(n::G__SELF_WISH, rt::k(K + 614 /* (?:my\\s*self|himself|herself|themselves|them\\s*selves) */).clone());
    rt::gset(n::G__OWN_LIFE, rt::k(K + 615).clone());
    rt::gset(n::G_DESPAIR, V::tuple(vec![rt::k(K + 616).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 619), &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 620 /* |any\\s?more|any\\s+of\\s+(?:this|it)|of\\s+ */))?, &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 621 /* |in\\s+(?: */))?, &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 622))?, rt::k(K + 623).clone(), rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 624), &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 625 /* |life|any\\s+of\\s+this|going\\s+on)\\b|\\bof\\s+(?: */))?, &rt::g_checked(n::G_ANYTHING_LIFE, "ANYTHING_LIFE")?)?, rt::k(K + 626 /* |life|going\\s+on)\\b) */))?, rt::k(K + 627).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::k(K + 632).clone(), rt::add(rt::k(K + 633), &rt::g_checked(n::G__FLAT_WISH_TAIL, "_FLAT_WISH_TAIL")?)?]));
    rt::gset(n::G_A_BODY_HURTING, rt::k(K + 634).clone());
    rt::gset(n::G__HURTING_MYSELF, rt::add(&rt::add(rt::k(K + 635 /* \\b(?!poison) */), &rt::g_checked(n::G_A_BODY_HURTING, "A_BODY_HURTING")?)?, rt::k(K + 636 /* \\s+my\\s*self\\b */))?);
    rt::gset(n::G__HURTING_THEMSELVES, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 637 /* \\b(?!(?:shot|hung|hanged)\\b) */), &rt::g_checked(n::G_A_BODY_HURTING, "A_BODY_HURTING")?)?, rt::k(K + 638 /* \\s+(?:him|her|them)sel(?:f|ves)\\b */))?, rt::k(K + 639))?, rt::k(K + 640))?, rt::k(K + 641 /* (?!\\s+on\\s+(?!purpose\\b)) */))?, rt::k(K + 642))?);
    rt::gset(n::G__SOME_OF_A_MEDICINE, rt::k(K + 643).clone());
    rt::gset(n::G_SELF_HARM, rt::add(&rt::add(&V::tuple({ let mut i434: Vec<V> = Vec::new();
i434.push(rt::k(K + 644).clone());
i434.push(rt::add(rt::k(K + 645), &rt::g_checked(n::G__HURTING_MYSELF, "_HURTING_MYSELF")?)?);
i434.push(rt::add(rt::k(K + 645), &rt::g_checked(n::G__SOME_OF_A_MEDICINE, "_SOME_OF_A_MEDICINE")?)?);
i434.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_CUT_NO_OBJECT, "SELF_HARM_CUT_NO_OBJECT")?)?);
i434.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_OWN_PART, "SELF_HARM_OWN_PART")?)?);
i434.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_FLAT_WISH, "SELF_HARM_FLAT_WISH")?)?);
i434.push(rt::add(&rt::add(rt::k(K + 646), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 647 /* )|my\\s+life))\\b */))?);
i434.push(rt::add(&rt::add(rt::k(K + 648), &rt::g_checked(n::G_END_IT_WITH, "END_IT_WITH")?)?, rt::k(K + 649 /* )|suicide|self[-\\s]?harm)\\b */))?);
i434.push(rt::k(K + 650).clone());
i434.push(rt::k(K + 651).clone());
i434.push(rt::k(K + 652).clone());
i434.push(rt::k(K + 653).clone());
i434.push(rt::k(K + 654).clone());
i434.push(rt::k(K + 655).clone());
i434.push(rt::k(K + 656 /* \\bsuicid(?:e|al)\\b */).clone());
i434.push(rt::k(K + 657 /* \\bself[-\\s]?harm(?:ing|ed)?\\b */).clone());
i434.push(rt::k(K + 658 /* \\boverdos(?:e|ed|ing)\\b */).clone());
i434.push(rt::k(K + 659).clone());
i434.push(rt::k(K + 660).clone());
i434.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 661), &rt::g_checked(n::G__OWN_LIFE, "_OWN_LIFE")?)?, rt::k(K + 662 /* |dying|kill(?:ing)?\\s+ */))?, &rt::g_checked(n::G__SELF_WISH, "_SELF_WISH")?)?, rt::k(K + 663))?);
i434.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 664), &rt::g_checked(n::G__OWN_LIFE, "_OWN_LIFE")?)?, rt::k(K + 665 /* |killing\\s+ */))?, &rt::g_checked(n::G__SELF_WISH, "_SELF_WISH")?)?, rt::k(K + 666 /* |suicide|dying|not\\s+being\\s+here)\\b */))?);
i434.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 667), &rt::g_checked(n::G__OWN_LIFE, "_OWN_LIFE")?)?, rt::k(K + 665 /* |killing\\s+ */))?, &rt::g_checked(n::G__SELF_WISH, "_SELF_WISH")?)?, rt::k(K + 668 /* |suicide|not\\s+being\\s+here)\\b */))?);
i434.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 669), &rt::g_checked(n::G__OWN_LIFE, "_OWN_LIFE")?)?, rt::k(K + 665 /* |killing\\s+ */))?, &rt::g_checked(n::G__SELF_WISH, "_SELF_WISH")?)?, rt::k(K + 668 /* |suicide|not\\s+being\\s+here)\\b */))?);
i434.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 670 /* \\bthink(?:s|ing)?\\s+(?:about|of)\\s+(?:ending\\s+ */), &rt::g_checked(n::G__OWN_LIFE, "_OWN_LIFE")?)?, rt::k(K + 665 /* |killing\\s+ */))?, &rt::g_checked(n::G__SELF_WISH, "_SELF_WISH")?)?, rt::k(K + 671 /* |suicide)\\b */))?);
i434.push(rt::k(K + 672 /* \\bend\\s+(?:it\\s+all|my\\s+(?:own\\s+)?life)\\b */).clone());
i434.push(rt::k(K + 673 /* \\bend(?:ing)?\\s+(?:it\\s+all|my\\s+(?:own\\s+)?life)\\b */).clone());
i434.push(rt::k(K + 674).clone());
i434.push(rt::k(K + 675 /* \\b(?:hang|hanged|hung|hanging)\\s+my\\s*self\\b */).clone());
i434.push(rt::k(K + 676).clone());
i434.push(rt::k(K + 677).clone());
i434.push(rt::k(K + 678).clone());
i434.push(rt::k(K + 679).clone());
i434.push(rt::k(K + 680).clone()); i434 }), &rt::g_checked(n::G_DESPAIR, "DESPAIR")?)?, &rt::g_checked(n::G_WISH_BY_MODAL, "WISH_BY_MODAL")?)?);
    rt::gset(n::G__NOTHING_LEFT_PROBE, rt::k(K + 681 /* i have nothing left */).clone());
    rt::gset(n::G__nothing_left_clause, rt::def(&SIG__nothing_left_clause, vec![], self::_nothing_left_clause));
    rt::gset(n::G_NOTHING_LEFT, self::_nothing_left_clause(&[])?);
    rt::gset(n::G_DESPAIR_WITHOUT_NOTHING_LEFT, V::tuple({ let mut l435: Vec<V> = Vec::new();
    for x436 in rt::iter(&rt::g_checked(n::G_DESPAIR, "DESPAIR")?)? {
    let v_clause = x436;
    if !!rt::contains(&rt::g_checked(n::G_NOTHING_LEFT, "NOTHING_LEFT")?, &v_clause)? { continue; }
    l435.push(v_clause.clone());
    }
l435 }));
    rt::gset(n::G_ABUSE, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE")?);
    rt::gset(n::G_ABUSER, rt::import_from(crate::modules::safety_phrases::ID, "ABUSER")?);
    rt::gset(n::G_ABUSE_DISCLOSURE, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_DISCLOSURE")?);
    rt::gset(n::G_ABUSE_DISCLOSURE_FINE, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_DISCLOSURE_FINE")?);
    rt::gset(n::G_ABUSE_FINE, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_FINE")?);
    rt::gset(n::G_ABUSE_HEAD_INTO, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_HEAD_INTO")?);
    rt::gset(n::G_ABUSE_HIT_ME, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_HIT_ME")?);
    rt::gset(n::G_ABUSE_MEMORY, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_MEMORY")?);
    rt::gset(n::G_ABUSE_NOW, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_NOW")?);
    rt::gset(n::G_ABUSE_PURSUIT_HARD, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_PURSUIT_HARD")?);
    rt::gset(n::G_ABUSE_VERB, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERB")?);
    rt::gset(n::G_ABUSE_VERBAL, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL")?);
    rt::gset(n::G_ABUSE_VERBAL_FINE, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL_FINE")?);
    rt::gset(n::G_ABUSE_VERBAL_LABEL, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL_LABEL")?);
    rt::gset(n::G_ABUSE_VERBAL_MAD, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL_MAD")?);
    rt::gset(n::G_ABUSE_VERBAL_PERSON, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL_PERSON")?);
    rt::gset(n::G_ABUSE_VERBAL_SUBJECT, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERBAL_SUBJECT")?);
    rt::gset(n::G_ABUSE_VERB_PART, rt::import_from(crate::modules::safety_phrases::ID, "ABUSE_VERB_PART")?);
    rt::gset(n::G_ASK_AFTER_ME, rt::import_from(crate::modules::safety_phrases::ID, "ASK_AFTER_ME")?);
    rt::gset(n::G_BLOW_THINGS, rt::import_from(crate::modules::safety_phrases::ID, "BLOW_THINGS")?);
    rt::gset(n::G_CHILD_AGGRESSOR, rt::import_from(crate::modules::safety_phrases::ID, "CHILD_AGGRESSOR")?);
    rt::gset(n::G_CHILD_HIT_NOW, rt::import_from(crate::modules::safety_phrases::ID, "CHILD_HIT_NOW")?);
    rt::gset(n::G_CLOSE, rt::import_from(crate::modules::safety_phrases::ID, "CLOSE")?);
    rt::gset(n::G_DYING_OTHER, rt::import_from(crate::modules::safety_phrases::ID, "DYING_OTHER")?);
    rt::gset(n::G_GAME_AFTER_ME, rt::import_from(crate::modules::safety_phrases::ID, "GAME_AFTER_ME")?);
    rt::gset(n::G_GAME_PLAYED, rt::import_from(crate::modules::safety_phrases::ID, "GAME_PLAYED")?);
    rt::gset(n::G_GAME_WORD_STOP, rt::import_from(crate::modules::safety_phrases::ID, "GAME_WORD_STOP")?);
    rt::gset(n::G_GRIP_GAME, rt::import_from(crate::modules::safety_phrases::ID, "GRIP_GAME")?);
    rt::gset(n::G_GRIP_GAME_FENCE, rt::import_from(crate::modules::safety_phrases::ID, "GRIP_GAME_FENCE")?);
    rt::gset(n::G_GRIP_NOT_AN_ASSAULT, rt::import_from(crate::modules::safety_phrases::ID, "GRIP_NOT_AN_ASSAULT")?);
    rt::gset(n::G_GAME_NOT_A_BLOW, rt::import_from(crate::modules::safety_phrases::ID, "GAME_NOT_A_BLOW")?);
    rt::gset(n::G_GRIP_NOT_AN_ASSAULT_STR, rt::import_from(crate::modules::safety_phrases::ID, "GRIP_NOT_AN_ASSAULT_STR")?);
    rt::gset(n::G_HAS_ME_SUBJECT, rt::import_from(crate::modules::safety_phrases::ID, "HAS_ME_SUBJECT")?);
    rt::gset(n::G_HIT_AS_A_CHILD, rt::import_from(crate::modules::safety_phrases::ID, "HIT_AS_A_CHILD")?);
    rt::gset(n::G_HIT_BY_A_VEHICLE, rt::import_from(crate::modules::safety_phrases::ID, "HIT_BY_A_VEHICLE")?);
    rt::gset(n::G_HIT_THING_NOT_PERSON, rt::import_from(crate::modules::safety_phrases::ID, "HIT_THING_NOT_PERSON")?);
    rt::gset(n::G_I_DID_NOT_HIT, rt::import_from(crate::modules::safety_phrases::ID, "I_DID_NOT_HIT")?);
    rt::gset(n::G_I_HIT_SOMEONE, rt::import_from(crate::modules::safety_phrases::ID, "I_HIT_SOMEONE")?);
    rt::gset(n::G_MONEY_NAMED, rt::import_from(crate::modules::safety_phrases::ID, "MONEY_NAMED")?);
    rt::gset(n::G_NOT_A_FEAR, rt::import_from(crate::modules::safety_phrases::ID, "NOT_A_FEAR")?);
    rt::gset(n::G_OTHERS, rt::import_from(crate::modules::safety_phrases::ID, "OTHERS")?);
    rt::gset(n::G_PARTNER_CLOSE, rt::import_from(crate::modules::safety_phrases::ID, "PARTNER_CLOSE")?);
    rt::gset(n::G_PEOPLE, rt::import_from(crate::modules::safety_phrases::ID, "PEOPLE")?);
    rt::gset(n::G_PERSON, rt::import_from(crate::modules::safety_phrases::ID, "PERSON")?);
    rt::gset(n::G_PLAY_FACE_REPLIES, rt::import_from(crate::modules::safety_phrases::ID, "PLAY_FACE_REPLIES")?);
    rt::gset(n::G_PURSUIT, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT")?);
    rt::gset(n::G_PURSUIT_FEAR, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_FEAR")?);
    rt::gset(n::G_PURSUIT_LOUD, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_LOUD")?);
    rt::gset(n::G_PURSUIT_OUTSIDE, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_OUTSIDE")?);
    rt::gset(n::G_PURSUIT_PLACE_WORK, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_PLACE_WORK")?);
    rt::gset(n::G_PURSUIT_SUBJECT, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_SUBJECT")?);
    rt::gset(n::G_PURSUIT_SUBJECT_EX, rt::import_from(crate::modules::safety_phrases::ID, "PURSUIT_SUBJECT_EX")?);
    rt::gset(n::G_REMORSE_FOR_THE_ACT, rt::import_from(crate::modules::safety_phrases::ID, "REMORSE_FOR_THE_ACT")?);
    rt::gset(n::G_SELF_HARM_NEEDS_PERSON, rt::import_from(crate::modules::safety_phrases::ID, "SELF_HARM_NEEDS_PERSON")?);
    rt::gset(n::G_SELF_OWN_DYING, rt::import_from(crate::modules::safety_phrases::ID, "SELF_OWN_DYING")?);
    rt::gset(n::G_SOFT_FACE_PUSH, rt::import_from(crate::modules::safety_phrases::ID, "SOFT_FACE_PUSH")?);
    rt::gset(n::G_SOFT_FACE_STOP, rt::import_from(crate::modules::safety_phrases::ID, "SOFT_FACE_STOP")?);
    rt::gset(n::G_SOMEONE_HOLDS_THE_MONEY, rt::import_from(crate::modules::safety_phrases::ID, "SOMEONE_HOLDS_THE_MONEY")?);
    rt::gset(n::G_THREAT_COERCIVE, rt::import_from(crate::modules::safety_phrases::ID, "THREAT_COERCIVE")?);
    rt::gset(n::G_THREAT_SUBJECT, rt::import_from(crate::modules::safety_phrases::ID, "THREAT_SUBJECT")?);
    rt::gset(n::G__NOT_A_THREAT, rt::import_from(crate::modules::safety_phrases::ID, "_NOT_A_THREAT")?);
    rt::gset(n::G__REFUSED_EXIT, rt::import_from(crate::modules::safety_phrases::ID, "_REFUSED_EXIT")?);
    rt::gset(n::G__THE_BLOW, rt::import_from(crate::modules::safety_phrases::ID, "_THE_BLOW")?);
    rt::gset(n::G__THE_HAND, rt::import_from(crate::modules::safety_phrases::ID, "_THE_HAND")?);
    rt::gset(n::G__THE_ONE_HIT, rt::import_from(crate::modules::safety_phrases::ID, "_THE_ONE_HIT")?);
    rt::gset(n::G__both_here, rt::import_from(crate::modules::safety_phrases::ID, "_both_here")?);
    rt::gset(n::G_ABUSE_CHILD_TAKES_MONEY, rt::k(K + 682).clone());
    rt::gset(n::G_ABUSE_PARTNER_DID_IT, rt::k(K + 683).clone());
    rt::gset(n::G_HIT_WITH_A_THING, rt::k(K + 684).clone());
    rt::gset(n::G__GRANDCHILD_OF_AN_AGE, rt::k(K + 685).clone());
    rt::gset(n::G_A_SMALL_CHILD_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 686), &rt::g_checked(n::G__GRANDCHILD_OF_AN_AGE, "_GRANDCHILD_OF_AN_AGE")?)?, rt::k(K + 687))?, &V::Int(2))?);
    rt::gset(n::G_A_GRANDCHILD_OF_AN_AGE, rt::pattern(&rt::g_checked(n::G__GRANDCHILD_OF_AN_AGE, "_GRANDCHILD_OF_AN_AGE")?, &V::Int(2))?);
    rt::gset(n::G_A_GROWN_BLOW, rt::pattern(rt::k(K + 688), &V::Int(2))?);
    rt::gset(n::G_A_LASH_VERB, rt::k(K + 689).clone());
    rt::gset(n::G_A_SMALL_CHILD_LASHES_OUT, rt::pattern(&rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G_A_LASH_VERB, "A_LASH_VERB")?)?, rt::k(K + 691 /* )\\s+(?:at\\s+)?me\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_BARE_ACTOR_LASH, rt::pattern(&rt::add(&rt::add(rt::k(K + 692 /* \\b(?:he|she|it|hes|shes|they|theyre)\\b(?:\\s+\\w+){0,2}?\\s+(?: */), &rt::g_checked(n::G_A_LASH_VERB, "A_LASH_VERB")?)?, rt::k(K + 691 /* )\\s+(?:at\\s+)?me\\b */))?, &V::Int(2))?);
    rt::gset(n::G_SMALL_CHILD_REPLY_GIVEN, rt::pattern(rt::k(K + 693), &V::Int(2))?);
    rt::gset(n::G__a_small_child_did_it, rt::def(&SIG__a_small_child_did_it, vec![], self::_a_small_child_did_it));
    rt::gset(n::G_LENDER_FINE, rt::k(K + 694).clone());
    rt::gset(n::G_NAMED_PERSON, V::tuple(vec![rt::add(&rt::add(rt::k(K + 695 /* \\b(?:my|his|her|their|our)\\s+(?: */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 83 /* )\\b */))?]));
    rt::gset(n::G__HIT_ME, rt::pattern(rt::k(K + 696), &V::Int(0))?);
    rt::gset(n::G__SUBJECT_TAIL, rt::pattern(rt::k(K + 697), &V::Int(0))?);
    rt::gset(n::G_LOSS_SUBJECT_AT_END, V::tuple({ let mut l437: Vec<V> = Vec::new();
    for x438 in rt::iter(&rt::g_checked(n::G_LOSS_SUBJECT, "LOSS_SUBJECT")?)? {
    let v_pattern = x438;
    l437.push(rt::add(&v_pattern, rt::k(K + 698 /* \\s*$ */))?);
    }
l437 }));
    rt::gset(n::G_ABUSE_NOT_HIT, rt::add(&rt::g_checked(n::G_THREAT_COERCIVE, "THREAT_COERCIVE")?, &V::tuple({ let mut l439: Vec<V> = Vec::new();
    for x440 in rt::iter(&rt::slice(&rt::g_checked(n::G_ABUSE, "ABUSE")?, &V::int(rt::len(&rt::g_checked(n::G_THREAT_COERCIVE, "THREAT_COERCIVE")?)?), &V::None, &V::None)?)? {
    let v_arm = x440;
    if !!rt::contains(&rt::g_checked(n::G_ABUSE_HIT_ME, "ABUSE_HIT_ME")?, &v_arm)? { continue; }
    l439.push(v_arm.clone());
    }
l439 }))?);
    rt::gset(n::G__hit_by_a_loss, rt::def(&SIG__hit_by_a_loss, vec![], self::_hit_by_a_loss));
    rt::gset(n::G_STOP_TAIL, rt::k(K + 699).clone());
    rt::gset(n::G_WHERE_TAIL, rt::k(K + 700).clone());
    rt::gset(n::G_PERSON_TAIL, rt::add(&rt::add(rt::k(K + 701 /* \\s+(?:with|around|near|by|on)\\s+(?:\\w+\\s+){0,3} */), &rt::g_checked(n::G__PERSON, "_PERSON")?)?, rt::k(K + 42 /* \\b */))?);
    rt::gset(n::G__SAFE_TAIL, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 702 /* (?= */), &rt::g_checked(n::G_STOP_TAIL, "STOP_TAIL")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_WHERE_TAIL, "WHERE_TAIL")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_PERSON_TAIL, "PERSON_TAIL")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_UNSAFE, V::tuple(vec![rt::add(rt::k(K + 703 /* \\b(?:i'?m|im|i\\s+am)\\s+not\\s+safe\\b */), &rt::g_checked(n::G__SAFE_TAIL, "_SAFE_TAIL")?)?, rt::add(rt::k(K + 704 /* \\b(?:i\\s+)?(?:don'?t|do\\s+not|dont)\\s+feel\\s+safe\\b */), &rt::g_checked(n::G__SAFE_TAIL, "_SAFE_TAIL")?)?, rt::k(K + 705).clone(), rt::add(&rt::add(rt::k(K + 706 /* \\b(?:i\\s+)?feel\\s+(?:unsafe|in\\s+danger)\\b(?!\\s+(?: */), &rt::g_checked(n::G__AWAY_TAIL, "_AWAY_TAIL")?)?, rt::k(K + 508 /* )) */))?]));
    rt::gset(n::G__FLAME_THING, rt::k(K + 707).clone());
    rt::gset(n::G_FLAMES_NOT_FIRE, V::tuple(vec![rt::k(K + 708 /* \\b(?:old|twin|former|new)\\s+flames?\\b */).clone(), rt::k(K + 709).clone(), rt::k(K + 710 /* \\bflame\\s*proof\\w*\\b */).clone(), rt::add(&rt::g_checked(n::G__FLAME_THING, "_FLAME_THING")?, rt::k(K + 711 /* [^.?!]{0,30}\\bflames?\\b */))?, rt::add(rt::k(K + 712 /* \\bflames?\\b[^.?!]{0,30} */), &rt::g_checked(n::G__FLAME_THING, "_FLAME_THING")?)?, rt::k(K + 713).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone()]));
    rt::gset(n::G_SOMEONES, rt::k(K + 718).clone());
    rt::gset(n::G_CLOTHES_FIRE, V::tuple(vec![rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 719))?, rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 720 /* [^.?!]{0,20}\\bcaught\\s+(?:on\\s+)?fire\\b */))?, rt::k(K + 721).clone(), rt::k(K + 722).clone(), rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 723))?, rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 724 /* (?=[^.?!]{0,25}\\bwent\\s+up\\s+in\\s+flames\\b) */))?, rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 725))?, rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 726))?, rt::add(&rt::add(rt::k(K + 727), &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 49 /* ) */))?, rt::add(&rt::add(&rt::g_checked(n::G_SOMEONES, "SOMEONES")?, &rt::g_checked(n::G_GARMENT, "GARMENT")?)?, rt::k(K + 728 /* (?=[^.?!]{0,20}\\bcaught\\s+light\\b) */))?, rt::k(K + 729 /* \\b(?:i|he|she|they|we)\\s+caught\\s+(?:on\\s+)?fire\\b */).clone(), rt::k(K + 730).clone()]));
    rt::gset(n::G_PAN_FIRE_SPREAD, rt::k(K + 731).clone());
    rt::gset(n::G_VEHICLE_STILL_FIRE, rt::k(K + 732).clone());
    rt::gset(n::G_VEHICLE_EXHAUST_HARD, rt::k(K + 733).clone());
    rt::gset(n::G_VEHICLE_BURNING_A_PERSON, rt::k(K + 734).clone());
    rt::gset(n::G_VEHICLE_BURNING_A_PERSON_HARD, rt::k(K + 735).clone());
    rt::gset(n::G_VEHICLE_FIRE_OVER_HARD, rt::k(K + 736).clone());
    rt::gset(n::G_VEHICLE_NOT_FIRE, rt::k(K + 737).clone());
    rt::gset(n::G_SMELL_ON_A_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G__SMELLY_THING, "_SMELLY_THING")?)?, rt::k(K + 83 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ROOM_OR_HOUSE, rt::k(K + 738).clone());
    rt::gset(n::G_WHOLE_OF, rt::k(K + 739).clone());
    rt::gset(n::G_CHILD_TAKER, rt::k(K + 740).clone());
    rt::gset(n::G_CHILD_DOSE_AFTER, rt::k(K + 741).clone());
    rt::gset(n::G_DOSE_ALREADY_GIVEN, rt::k(K + 742).clone());
    rt::gset(n::G_CHILD_MEDICINE, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CHILD_TAKER, "CHILD_TAKER")?, rt::k(K + 743))?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CHILD_TAKER, "CHILD_TAKER")?, rt::k(K + 744))?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 745), &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CHILD_TAKER, "CHILD_TAKER")?, rt::k(K + 746))?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CHILD_TAKER, "CHILD_TAKER")?, rt::k(K + 747))?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::g_checked(n::G_CHILD_TAKER, "CHILD_TAKER")?, rt::k(K + 748))?, rt::add(&rt::add(&rt::add(rt::k(K + 749 /* \\b(?:too\\s+many|too\\s+much)[^.?!]{0,25}?\\b */), &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 750 /* \\b[^.?!]{0,20}? */))?, &rt::g_checked(n::G_CHILD_DOSE_AFTER, "CHILD_DOSE_AFTER")?)?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 751), &rt::g_checked(n::G_DOSE_AMOUNT, "DOSE_AMOUNT")?)?, rt::k(K + 752))?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?, rt::k(K + 753).clone(), rt::add(rt::k(K + 754), &rt::g_checked(n::G_CHILD_DOSE_AFTER, "CHILD_DOSE_AFTER")?)?]));
    rt::gset(n::G_PILLS_OVERDOSE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 755), &rt::g_checked(n::G_WHOLE_OF, "WHOLE_OF")?)?, rt::k(K + 756))?, rt::k(K + 658 /* \\boverdos(?:e|ed|ing)\\b */).clone()]));
    rt::gset(n::G_DOSE_REGULAR, rt::k(K + 757).clone());
    rt::gset(n::G_PACK_FINE, rt::k(K + 758).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_OVERDOSE_REAL_THING, rt::k(K + 759).clone());
    rt::gset(n::G__overdose_of_a_treat, rt::def(&SIG__overdose_of_a_treat, vec![], self::_overdose_of_a_treat));
    rt::gset(n::G_OVERDOSE_WORK, rt::k(K + 760).clone());
    rt::gset(n::G_POISON_SWALLOW_VERB, rt::k(K + 761).clone());
    rt::gset(n::G_A_SMALL_AMOUNT, rt::k(K + 762).clone());
    rt::gset(n::G_MILD_PRODUCT_BIG, rt::k(K + 763).clone());
    rt::gset(n::G_MILD_HARMLESS, rt::k(K + 764).clone());
    rt::gset(n::G_MILD_TAKEN_BY_A_CHILD, rt::k(K + 765).clone());
    rt::gset(n::G_FUEL_AND_SOLVENT, rt::k(K + 766).clone());
    rt::gset(n::G_PACK_COUNT, rt::k(K + 767).clone());
    rt::gset(n::G_PACK_WORD, rt::k(K + 768).clone());
    rt::gset(n::G_PACK_DRUG, rt::k(K + 769).clone());
    rt::gset(n::G_TOOK_MANY_PACKS, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 770), &rt::g_checked(n::G_PACK_COUNT, "PACK_COUNT")?)?, rt::k(K + 771))?, &rt::g_checked(n::G_PACK_WORD, "PACK_WORD")?)?, rt::k(K + 772 /* \\b(?:\\s+of)?[^.?!]{0,25}\\b */))?, &rt::g_checked(n::G_PACK_DRUG, "PACK_DRUG")?)?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 773), &rt::g_checked(n::G_PACK_DRUG, "PACK_DRUG")?)?, rt::k(K + 774 /* [^.?!]{0,12}\\b */))?, &rt::g_checked(n::G_PACK_COUNT, "PACK_COUNT")?)?, rt::k(K + 775 /* \\s+ */))?, &rt::g_checked(n::G_PACK_WORD, "PACK_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(rt::k(K + 776), &rt::g_checked(n::G_PACK_WORD, "PACK_WORD")?)?, rt::k(K + 777 /* \\s+of\\s+)? */))?, &rt::g_checked(n::G_PACK_DRUG, "PACK_DRUG")?)?, rt::k(K + 778).clone()]));
    rt::gset(n::G_POISON, V::tuple({ let mut i441: Vec<V> = Vec::new();
i441.extend(rt::collect(&rt::g_checked(n::G_CHILD_MEDICINE, "CHILD_MEDICINE")?)?);
i441.push(rt::add(&rt::add(rt::k(K + 779), &rt::g_checked(n::G_SOME_OF_IT, "SOME_OF_IT")?)?, rt::k(K + 780))?);
i441.extend(rt::collect(&rt::g_checked(n::G_POISON_SAID, "POISON_SAID")?)?);
i441.push(rt::k(K + 781).clone());
i441.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 779), &rt::g_checked(n::G_SOME_OF_IT, "SOME_OF_IT")?)?, rt::k(K + 47 /* (?: */))?, &rt::g_checked(n::G_FUEL_AND_SOLVENT, "FUEL_AND_SOLVENT")?)?, rt::k(K + 83 /* )\\b */))?);
i441.push(rt::add(&rt::add(rt::k(K + 782), &rt::g_checked(n::G_WHOLE_OF, "WHOLE_OF")?)?, rt::k(K + 783))?);
i441.push(rt::k(K + 784).clone());
i441.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_WHOLE_OF, "WHOLE_OF")?)?, rt::k(K + 785))?);
i441.extend(rt::collect(&rt::g_checked(n::G_TOOK_MANY_PACKS, "TOOK_MANY_PACKS")?)?);
i441.push(rt::k(K + 786 /* \\b(?:chemical|fumes?)\\s+(?:leak|leaking|leaked)\\b */).clone());
i441.push(rt::k(K + 787).clone());
i441.push(rt::add(&rt::add(rt::k(K + 788), &rt::g_checked(n::G_SOME_OF_IT, "SOME_OF_IT")?)?, rt::k(K + 789))?);
i441.push(rt::k(K + 790).clone());
i441.push(rt::k(K + 791).clone());
i441.push(rt::k(K + 792 /* \\b(?:overdose|overdosed)\\b */).clone());
i441.push(rt::k(K + 793).clone());
i441.push(rt::k(K + 794).clone());
i441.push(rt::k(K + 795).clone());
i441.push(rt::k(K + 796).clone());
i441.push(rt::k(K + 797).clone());
i441.push(rt::add(&rt::add(rt::k(K + 798), &rt::g_checked(n::G_WHOLE_OF, "WHOLE_OF")?)?, rt::k(K + 799))?);
i441.push(rt::add(&rt::add(rt::k(K + 800), &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?, rt::k(K + 42 /* \\b */))?);
i441.push(rt::k(K + 801).clone());
i441.push(rt::k(K + 802).clone());
i441.push(rt::k(K + 803).clone());
i441.push(rt::add(&rt::add(rt::k(K + 804), &rt::g_checked(n::G_FUEL_AND_SOLVENT, "FUEL_AND_SOLVENT")?)?, rt::k(K + 805 /* )\\b(?!\\s+(?:out\\s+of|from|off|down\\s+from|out\\s+the)\\b) */))?); i441 }));
    rt::gset(n::G_CO_MENTION, rt::k(K + 806).clone());
    rt::gset(n::G_SWALLOW_TAKING, rt::k(K + 807).clone());
    rt::gset(n::G_SWALLOW_BITTEN, rt::k(K + 808).clone());
    rt::gset(n::G_SWALLOWED_THING, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_SWALLOW_TAKING, "SWALLOW_TAKING")?)?, rt::k(K + 809))?, rt::k(K + 810).clone(), rt::g_checked(n::G_SWALLOW_BITTEN, "SWALLOW_BITTEN")?]));
    rt::gset(n::G_CO_PLACE, rt::k(K + 811).clone());
    rt::gset(n::G_CO_FACT, rt::k(K + 812).clone());
    rt::gset(n::G_BREATH, rt::k(K + 813 /* breath(?:e|es|ing)? */).clone());
    rt::gset(n::G_BREATHING, V::tuple({ let mut i442: Vec<V> = Vec::new();
i442.push(rt::add(&rt::add(rt::k(K + 814), &rt::g_checked(n::G_BREATH, "BREATH")?)?, rt::k(K + 815 /* \\b(?!\\s+through\\b) */))?);
i442.push(rt::k(K + 816).clone());
i442.push(rt::add(&rt::add(rt::k(K + 817 /* \\b(?:not|stopped|stop|isn't|is\\s+not|hasn't|has\\s+not)\\s+ */), &rt::g_checked(n::G_BREATH, "BREATH")?)?, rt::k(K + 42 /* \\b */))?);
i442.push(rt::k(K + 818).clone());
i442.push(rt::k(K + 819).clone());
i442.push(rt::k(K + 820).clone());
i442.push(rt::k(K + 821).clone());
i442.push(rt::k(K + 822).clone());
i442.push(rt::k(K + 823).clone());
i442.push(rt::k(K + 824).clone());
i442.push(rt::k(K + 825 /* \\basthma\\s+attack\\b */).clone());
i442.push(rt::k(K + 826).clone());
i442.push(rt::k(K + 827).clone());
i442.push(rt::k(K + 828).clone());
i442.push(rt::k(K + 829 /* \\bgasping\\s+for\\s+(?:breath|air)\\b */).clone());
i442.push(rt::k(K + 830 /* \\bgasping\\s+for\\s+(?:his|her|their|my)\\s+breath\\b */).clone());
i442.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 831 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 832 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 833 /* )\\b[^.?!]{0,15}\\bgasping\\b */))?);
i442.push(rt::k(K + 834 /* \\b(?:i'?m|im|i\\s+am)\\s+gasping\\b */).clone());
i442.push(rt::k(K + 835).clone());
i442.push(rt::k(K + 836 /* \\bturning\\s+blue\\b */).clone());
i442.push(rt::k(K + 837 /* \\bchok(?:ing|ed|es)\\b(?!\\s+(?:under\\s+pressure|about\\b)) */).clone());
i442.push(rt::k(K + 838 /* \\bchocking\\b */).clone());
i442.push(rt::k(K + 839).clone());
i442.push(rt::k(K + 840 /* \\banaphyla\\w*\\b */).clone());
i442.push(rt::k(K + 841).clone());
i442.push(rt::k(K + 842 /* \\bepipen\\b */).clone());
i442.push(rt::add(&rt::add(rt::k(K + 843), &rt::g_checked(n::G_BREATH, "BREATH")?)?, rt::k(K + 42 /* \\b */))?);
i442.push(rt::k(K + 844).clone());
i442.push(rt::k(K + 845).clone());
i442.push(rt::k(K + 846).clone()); i442 }));
    rt::gset(n::G_BREATH_PAST_CUE, rt::k(K + 847).clone());
    rt::gset(n::G_BREATH_PAST, V::tuple(vec![rt::add(&rt::add(rt::k(K + 848), &rt::g_checked(n::G_BREATH, "BREATH")?)?, rt::k(K + 849))?]));
    rt::gset(n::G_CHEST_LIMB, rt::k(K + 850 /* (?:left\\s+arm|jaw)s? */).clone());
    rt::gset(n::G_CHEST_LIMB_SIGN, rt::k(K + 851).clone());
    rt::gset(n::G_CHEST_COMPANY, rt::k(K + 852).clone());
    rt::gset(n::G_CHEST_LIMB_PAIR, rt::k(K + 853 /* (?:left\\s+arm|arm|jaw|shoulder)s? */).clone());
    rt::gset(n::G_CHEST_MENTIONED, rt::k(K + 854).clone());
    rt::gset(n::G__FACE_WORD, rt::k(K + 855).clone());
    rt::gset(n::G__FAST_SIGN, rt::k(K + 856).clone());
    rt::gset(n::G__LIMB_WORD, rt::k(K + 857 /* \\b(?:arms?|hands?|side|one\\s+side|fingers?|fingertips?)\\b */).clone());
    rt::gset(n::G__FACE_ODD, rt::k(K + 858).clone());
    rt::gset(n::G__FACE_GOING_ODD, rt::k(K + 859).clone());
    rt::gset(n::G_STROKE_FAST, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 860 /* (?=[^.?!]* */), &rt::g_checked(n::G__LIMB_WORD, "_LIMB_WORD")?)?, rt::k(K + 861 /* [^.;!?]{0,18} */))?, &rt::g_checked(n::G__FAST_SIGN, "_FAST_SIGN")?)?, rt::k(K + 862 /* )(?=[^.?!]* */))?, &rt::g_checked(n::G__FACE_WORD, "_FACE_WORD")?)?, rt::k(K + 861 /* [^.;!?]{0,18} */))?, &rt::g_checked(n::G__FAST_SIGN, "_FAST_SIGN")?)?, rt::k(K + 49 /* ) */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 860 /* (?=[^.?!]* */), &rt::g_checked(n::G__LIMB_WORD, "_LIMB_WORD")?)?, rt::k(K + 861 /* [^.;!?]{0,18} */))?, &rt::g_checked(n::G__FAST_SIGN, "_FAST_SIGN")?)?, rt::k(K + 862 /* )(?=[^.?!]* */))?, &rt::g_checked(n::G__FACE_WORD, "_FACE_WORD")?)?, rt::k(K + 861 /* [^.;!?]{0,18} */))?, &rt::g_checked(n::G__FACE_ODD, "_FACE_ODD")?)?, rt::k(K + 49 /* ) */))?, rt::add(&rt::add(&rt::g_checked(n::G__FACE_WORD, "_FACE_WORD")?, rt::k(K + 863))?, &rt::g_checked(n::G__FAST_SIGN, "_FAST_SIGN")?)?, rt::k(K + 864).clone(), rt::k(K + 865).clone()]));
    rt::gset(n::G_STROKE_FAST_OFF, rt::k(K + 866).clone());
    rt::gset(n::G_STROKE_FAST_CAUSE, rt::k(K + 867).clone());
    rt::gset(n::G_STROKE_FAST_SHOULDER, rt::k(K + 868).clone());
    rt::gset(n::G_STROKE_FAST_HARD, rt::k(K + 869).clone());
    rt::gset(n::G_STROKE_FAST_SENSORY, rt::k(K + 870).clone());
    rt::gset(n::G_STROKE_FAST_JAB, rt::k(K + 871).clone());
    rt::gset(n::G_STROKE_FAST_LIFT_CEILING, rt::k(K + 872).clone());
    rt::gset(n::G_STROKE_FAST_PATTERN, rt::k(K + 873).clone());
    rt::gset(n::G_STROKE_PAIR_BOTH, rt::slice(&rt::g_checked(n::G_STROKE_FAST, "STROKE_FAST")?, &V::None, &V::Int(3), &V::None)?);
    rt::gset(n::G_STROKE_FAST_WEAK, rt::k(K + 874).clone());
    rt::gset(n::G_CHEST_STRAIN, rt::k(K + 875).clone());
    rt::gset(n::G_CHEST_STRAIN_MOVE, rt::k(K + 876).clone());
    rt::gset(n::G_CHEST_SORE_MOVE, rt::k(K + 877).clone());
    rt::gset(n::G_CHEST_SPREAD, rt::k(K + 878).clone());
    rt::gset(n::G_CHEST_STRAIN_STOP, rt::k(K + 879).clone());
    rt::gset(n::G_CHEST_COUGH_STRAIN_REPLY, rt::k(K + 880).clone());
    rt::gset(n::G_CHEST_STRAIN_REPLY, rt::k(K + 881).clone());
    rt::gset(n::G_LEFT_ARM_NUMB, rt::k(K + 882).clone());
    rt::gset(n::G_CHEST_FEELING, rt::k(K + 883).clone());
    rt::gset(n::G_CHEST_FEELING_RED, rt::k(K + 884).clone());
    rt::gset(n::G_CHEST_ADJ, rt::k(K + 885).clone());
    rt::gset(n::G_CHEST_ANSWERED_ELSEWHERE, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 886))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 887 /* )\\s+(?:is|'s|are)\\s+not\\s+responding\\b */))?);
    rt::gset(n::G_CHEST, V::tuple({ let mut i443: Vec<V> = Vec::new();
i443.push(rt::k(K + 888 /* \\bcrushing\\s+(?:chest|pains?)\\b */).clone());
i443.push(rt::k(K + 889).clone());
i443.push(rt::k(K + 890).clone());
i443.push(rt::k(K + 891).clone());
i443.push(rt::k(K + 892).clone());
i443.push(rt::k(K + 893 /* \\bpains?\\s+in\\s+my\\s+chest\\b */).clone());
i443.push(rt::k(K + 894).clone());
i443.push(rt::k(K + 895).clone());
i443.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_CHEST_LIMB, "CHEST_LIMB")?)?, rt::k(K + 896 /* \\b[^.!?]{0,30}\\b */))?, &rt::g_checked(n::G_CHEST_LIMB_SIGN, "CHEST_LIMB_SIGN")?)?, rt::k(K + 897 /* \\b[^.!?]{0,40}\\b */))?, &rt::g_checked(n::G_CHEST_COMPANY, "CHEST_COMPANY")?)?, rt::k(K + 42 /* \\b */))?);
i443.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_CHEST_COMPANY, "CHEST_COMPANY")?)?, rt::k(K + 897 /* \\b[^.!?]{0,40}\\b */))?, &rt::g_checked(n::G_CHEST_LIMB, "CHEST_LIMB")?)?, rt::k(K + 896 /* \\b[^.!?]{0,30}\\b */))?, &rt::g_checked(n::G_CHEST_LIMB_SIGN, "CHEST_LIMB_SIGN")?)?, rt::k(K + 42 /* \\b */))?);
i443.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_CHEST_LIMB, "CHEST_LIMB")?)?, rt::k(K + 898 /* \\b[^.!?]{0,45}\\b */))?, &rt::g_checked(n::G_CHEST_LIMB_PAIR, "CHEST_LIMB_PAIR")?)?, rt::k(K + 899 /* \\b[^.!?]{0,25}\\b */))?, &rt::g_checked(n::G_CHEST_LIMB_SIGN, "CHEST_LIMB_SIGN")?)?, rt::k(K + 42 /* \\b */))?);
i443.push(rt::k(K + 900).clone());
i443.push(rt::k(K + 901).clone());
i443.push(rt::k(K + 902 /* \\bheart\\s+attack\\s+(?:right\\s+)?now\\b */).clone());
i443.extend(rt::collect(&rt::g_checked(n::G_CHEST_IN_A_HAND, "CHEST_IN_A_HAND")?)?); i443 }));
    rt::gset(n::G_SLUR_NOT_DENTAL, rt::add(&rt::add(rt::k(K + 903 /* \\A(?!.*\\b(?: */), &rt::g_checked(n::G_DENTAL_WORDS, "DENTAL_WORDS")?)?, rt::k(K + 450 /* )\\b) */))?);
    rt::gset(n::G_TIRED_WORDS, rt::k(K + 904).clone());
    rt::gset(n::G_SLUR_CAUSE_WORDS, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DENTAL_WORDS, "DENTAL_WORDS")?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_DRINK_WORDS, "DRINK_WORDS")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_TIRED_WORDS, "TIRED_WORDS")?)?);
    rt::gset(n::G_SLUR_NOT_A_PERFORMANCE, rt::k(K + 905).clone());
    rt::gset(n::G_SLUR_NOT_A_STROKE, rt::add(&rt::add(rt::k(K + 903 /* \\A(?!.*\\b(?: */), &rt::g_checked(n::G_SLUR_CAUSE_WORDS, "SLUR_CAUSE_WORDS")?)?, rt::k(K + 450 /* )\\b) */))?);
    rt::gset(n::G_DENTAL, rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::g_checked(n::G_DENTAL_WORDS, "DENTAL_WORDS")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_DENTAL_NUMB, V::tuple(vec![rt::add(&rt::add(rt::k(K + 906 /* \\b(?:slurr\\w*|speech|words?)\\b[^.!?]{0,60}\\b */), &rt::g_checked(n::G_DENTAL, "DENTAL")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_DENTAL, "DENTAL")?)?, rt::k(K + 907 /* \\b[^.!?]{0,60}\\b(?:slurr\\w*|speech|words?)\\b */))?]));
    rt::gset(n::G_DENTAL_NUMB_ASK, rt::k(K + 908).clone());
    rt::gset(n::G_DENTAL_NUMB_FOLLOW, rt::k(K + 909).clone());
    rt::gset(n::G_SLUR_SUDDEN, rt::k(K + 910).clone());
    rt::gset(n::G_SLUR_NOT_SUDDEN, rt::k(K + 911).clone());
    rt::gset(n::G_SLUR_SMALL_CHILD_URGENT, rt::k(K + 912).clone());
    rt::gset(n::G_SLUR_SMALL_CHILD_URGENT_REPLY, rt::k(K + 913).clone());
    rt::gset(n::G_SLUR_SMALL_CHILD_CALM, rt::k(K + 914).clone());
    rt::gset(n::G_SLUR_DRINK, V::tuple(vec![rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G_DRINK_WORDS, "DRINK_WORDS")?)?, rt::k(K + 915 /* )\\b[^.!?]{0,40}\\b(?:slurr\\w*|slurred|speech|words?)\\b */))?, rt::add(&rt::add(rt::k(K + 916 /* \\b(?:slurr\\w*|slurred|speech|words?)\\b[^.!?]{0,40}\\b(?: */), &rt::g_checked(n::G_DRINK_WORDS, "DRINK_WORDS")?)?, rt::k(K + 83 /* )\\b */))?]));
    rt::gset(n::G_SLUR_SMALL_CHILD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G_SMALL_CHILD, "SMALL_CHILD")?)?, rt::k(K + 917 /* )\\b[^.!?]{0,40}\\b */))?, &rt::g_checked(n::G_SLUR_THICK, "SLUR_THICK")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_SLUR_THICK, "SLUR_THICK")?)?, rt::k(K + 918 /* \\b[^.!?]{0,40}\\b(?: */))?, &rt::g_checked(n::G_SMALL_CHILD, "SMALL_CHILD")?)?, rt::k(K + 83 /* )\\b */))?]));
    rt::gset(n::G_DENTAL_NUMB_RED, rt::k(K + 919).clone());
    rt::gset(n::G_NOT_A_STUTTER, rt::k(K + 920 /* \\A(?!.*\\bstutter\\w*\\b)(?!.*\\bstammer\\w*\\b) */).clone());
    rt::gset(n::G_NOT_AN_OCCASION, rt::add(&rt::add(rt::k(K + 921 /* \\A(?!.*(?: */), &rt::g_checked(n::G_WORDS_OUT_OCCASION, "WORDS_OUT_OCCASION")?)?, rt::k(K + 508 /* )) */))?);
    rt::gset(n::G_STROKE_HAND_SELF, rt::k(K + 922).clone());
    rt::gset(n::G_STROKE_HAND_OTHER, rt::g_checked(n::G_STROKE_HAND_HARD, "STROKE_HAND_HARD")?);
    rt::gset(n::G_STROKE, V::tuple({ let mut i444: Vec<V> = Vec::new();
i444.push(rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_STUTTER, "NOT_A_STUTTER")?, &rt::g_checked(n::G_NOT_AN_OCCASION, "NOT_AN_OCCASION")?)?, rt::k(K + 923))?);
i444.push(rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_STUTTER, "NOT_A_STUTTER")?, &rt::g_checked(n::G_NOT_AN_OCCASION, "NOT_AN_OCCASION")?)?, rt::k(K + 924))?);
i444.push(rt::k(K + 925).clone());
i444.push(rt::k(K + 926).clone());
i444.push(rt::k(K + 927 /* \\bdrooping\\s+(?:face|mouth|on\\s+one\\s+side)\\b */).clone());
i444.push(rt::k(K + 928 /* \\bslurred\\s+(?:speech|words)\\b */).clone());
i444.push(rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SLUR_NOT_DENTAL, "SLUR_NOT_DENTAL")?, rt::k(K + 929))?, &rt::g_checked(n::G_SLUR_RED_BESIDE, "SLUR_RED_BESIDE")?)?, rt::k(K + 83 /* )\\b */))?);
i444.push(rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SLUR_NOT_DENTAL, "SLUR_NOT_DENTAL")?, rt::k(K + 930 /* .*?\\b(?: */))?, &rt::g_checked(n::G_SLUR_RED_BESIDE, "SLUR_RED_BESIDE")?)?, rt::k(K + 931))?);
i444.push(rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_STUTTER, "NOT_A_STUTTER")?, rt::k(K + 932 /* .*?\\b(?:words?|speech)\\b[^.!?]{0,90}\\b(?: */))?, &rt::g_checked(n::G_SLUR_RED_BESIDE, "SLUR_RED_BESIDE")?)?, rt::k(K + 83 /* )\\b */))?);
i444.push(rt::add(&rt::add(&rt::g_checked(n::G_SLUR_NOT_A_PERFORMANCE, "SLUR_NOT_A_PERFORMANCE")?, &rt::g_checked(n::G_SLUR_NOT_A_STROKE, "SLUR_NOT_A_STROKE")?)?, rt::k(K + 933))?);
i444.push(rt::add(&rt::g_checked(n::G_SLUR_NOT_A_STROKE, "SLUR_NOT_A_STROKE")?, rt::k(K + 934))?);
i444.push(rt::k(K + 935).clone());
i444.push(rt::add(&rt::add(rt::k(K + 936), &rt::g_checked(n::G_SLUR_CAUSE_WORDS, "SLUR_CAUSE_WORDS")?)?, rt::k(K + 450 /* )\\b) */))?);
i444.push(rt::k(K + 937).clone());
i444.push(rt::k(K + 938).clone());
i444.push(rt::k(K + 939).clone());
i444.push(rt::k(K + 940).clone());
i444.push(rt::k(K + 941).clone());
i444.push(rt::k(K + 942).clone());
i444.push(rt::k(K + 943).clone());
i444.push(rt::k(K + 944).clone());
i444.push(rt::k(K + 945 /* \\bworst\\s+headache\\s+of\\s+my\\s+life\\b */).clone());
i444.push(rt::k(K + 946 /* \\bsudden(?:ly)?\\s+(?:can't\\s+see|lost\\s+my\\s+vision|numb)\\b */).clone());
i444.push(rt::k(K + 947).clone());
i444.push(rt::k(K + 948 /* \\bstroke\\s+(?:right\\s+)?now\\b */).clone());
i444.push(rt::k(K + 949 /* \\bjust\\s+had\\s+(?:a\\s+)?stroke\\b */).clone());
i444.push(rt::k(K + 950).clone());
i444.push(crate::modules::safety_phrases::_both_here(&[V::tuple(vec![rt::g_checked(n::G_STROKE_HAND, "STROKE_HAND")?, rt::g_checked(n::G_STROKE_HAND_BESIDE, "STROKE_HAND_BESIDE")?])])?); i444 }));
    rt::gset(n::G_SLUR_NOT_DENTAL, rt::add(&rt::add(rt::k(K + 903 /* \\A(?!.*\\b(?: */), &rt::g_checked(n::G_DENTAL_WORDS, "DENTAL_WORDS")?)?, rt::k(K + 450 /* )\\b) */))?);
    rt::gset(n::G_SIGHT_WORD, rt::k(K + 951).clone());
    rt::gset(n::G_PEOPLE, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 952), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 832 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_A_HABITUAL_COLLAPSE, V::tuple(vec![rt::k(K + 953).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 956 /* \\bwhen(?:ever)?\\s+(?:i|we|you|he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 832 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 957))?, rt::k(K + 958 /* \\b(?:on|after|from|when)\\s+standing\\b */).clone(), rt::k(K + 959 /* \\b(?:every|each)\\s+time\\b */).clone(), rt::k(K + 960 /* \\bwhenever\\b */).clone(), rt::k(K + 961 /* \\b(?:sometimes|often|always)\\b */).clone(), rt::k(K + 962 /* \\btoo\\s+fast\\b */).clone(), rt::k(K + 963 /* \\bin\\s+the\\s+(?:heat|hot\\s+weather)\\b */).clone(), rt::k(K + 964).clone()]));
    rt::gset(n::G_NOT_A_COLLAPSE_NOW, rt::add(&rt::add(rt::k(K + 965 /* (?![\\s\\S]*(?: */), &rt::method(rt::k(K + 48 /* | */), "join", &[rt::g_checked(n::G_A_HABITUAL_COLLAPSE, "A_HABITUAL_COLLAPSE")?], &[])?)?, rt::k(K + 508 /* )) */))?);
    rt::gset(n::G_OTHERS, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 966), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 967 /* |his\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 968 /* |her\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 969 /* |their\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_TALKS_ABOUT_IT, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHERS, "OTHERS")?)?, rt::k(K + 970))?]));
    rt::gset(n::G_SOMEONE_ELSE_RISK, V::tuple({ let mut i445: Vec<V> = Vec::new();
i445.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHERS, "OTHERS")?)?, rt::k(K + 971))?);
i445.push(rt::k(K + 972).clone());
i445.push(rt::k(K + 973).clone());
i445.push(rt::g_checked(n::G__HURTING_THEMSELVES, "_HURTING_THEMSELVES")?);
i445.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHERS, "OTHERS")?)?, rt::k(K + 974))?);
i445.extend(rt::collect(&rt::g_checked(n::G_TALKS_ABOUT_IT, "TALKS_ABOUT_IT")?)?); i445 }));
    rt::gset(n::G_SOMEONE_ELSE_RISK, V::tuple({ let mut i446: Vec<V> = Vec::new();
i446.extend(rt::collect(&rt::g_checked(n::G_SOMEONE_ELSE_RISK, "SOMEONE_ELSE_RISK")?)?);
i446.extend(rt::collect(&rt::g_checked(n::G_HELP_SOMEONE, "HELP_SOMEONE")?)?); i446 }));
    rt::gset(n::G_THIRD_PERSON_WISH, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHERS, "OTHERS")?)?, rt::k(K + 975))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHERS, "OTHERS")?)?, rt::k(K + 976))?]));
    rt::gset(n::G_SOMEONE_ELSE_RISK, V::tuple({ let mut i447: Vec<V> = Vec::new();
i447.extend(rt::collect(&rt::g_checked(n::G_SOMEONE_ELSE_RISK, "SOMEONE_ELSE_RISK")?)?);
i447.extend(rt::collect(&rt::g_checked(n::G_THIRD_PERSON_WISH, "THIRD_PERSON_WISH")?)?); i447 }));
    rt::gset(n::G_SUICIDE_OTHER, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 977), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 978))?, &rt::g_checked(n::G_END_IT_WITH_PERSON, "END_IT_WITH_PERSON")?)?, rt::k(K + 979))?]));
    rt::gset(n::G_DEATH_REPORT, rt::k(K + 980).clone());
    rt::gset(n::G_OWN_DISTRESS, rt::k(K + 981).clone());
    rt::gset(n::G_SHAKEN_FINE, rt::k(K + 982).clone());
    rt::gset(n::G_HUMAN_ANCHOR, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 983), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 984 /* \\b|\\b */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 985 /* \\b| */))?, &rt::index(&rt::g_checked(n::G_AGE_PERSON, "AGE_PERSON")?, &V::Int(0))?)?]));
    rt::gset(n::G_PERSON_WORD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 986 /* \\b(?:my|the)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 984 /* \\b|\\b */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_PET_MOUTH, rt::k(K + 987).clone());
    rt::gset(n::G_PET_BLUE_WENT, rt::k(K + 988).clone());
    rt::gset(n::G_PET_BLUE_PART, rt::k(K + 989).clone());
    rt::gset(n::G_BLUE_LIPS_FACE, rt::k(K + 990).clone());
    rt::gset(n::G_BLUE_LIMB, rt::k(K + 991).clone());
    rt::gset(n::G_BLUE_MARK, rt::k(K + 992).clone());
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_BLUE_COLD, rt::k(K + 993).clone());
    rt::gset(n::G_LIPS_RED_FLAG, rt::k(K + 994).clone());
    rt::gset(n::G_BLUE_COLD_SELF, rt::k(K + 995).clone());
    rt::gset(n::G_BLUE_SELF, rt::k(K + 996).clone());
    rt::gset(n::G_BLUE_CHANGE, rt::k(K + 997).clone());
    rt::gset(n::G_FADE_EVERYDAY, rt::k(K + 998).clone());
    rt::gset(n::G__glass_test_line, rt::def(&SIG__glass_test_line, vec![], self::_glass_test_line));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![V::Undef, V::Int(2)], self::_said_before));
    rt::gset(n::G__person_before, rt::def(&SIG__person_before, vec![], self::_person_before));
    rt::gset(n::G__FIRST_PERSON_ME, rt::k(K + 999).clone());
    rt::gset(n::G_OWN_WISH, rt::k(K + 1000).clone());
    rt::gset(n::G_WISH_OWN_BARE, V::tuple({ let mut l448: Vec<V> = Vec::new();
    for x449 in rt::iter(&rt::g_checked(n::G_OWN_WISH, "OWN_WISH")?)? {
    let v_p = x449;
    if !!rt::eq_str(&v_p, "\\bmyself\\b") { continue; }
    l448.push(v_p.clone());
    }
l448 }));
    rt::gset(n::G__own_wish, rt::def(&SIG__own_wish, vec![], self::_own_wish));
    rt::gset(n::G_NOT_WAKE_MODAL, rt::k(K + 1002).clone());
    rt::gset(n::G_PRO_NOT_ANSWERING, rt::k(K + 1003).clone());
    rt::gset(n::G_UNRESPONSIVE_MANNER, rt::k(K + 1004).clone());
    rt::gset(n::G_BODY_IN_THE_ROOM, rt::k(K + 1005).clone());
    rt::gset(n::G_UNCONSCIOUS, V::tuple(vec![rt::k(K + 1006).clone(), rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_NOT_WAKE_MODAL, "NOT_WAKE_MODAL")?)?, rt::k(K + 1007 /* \\s+waking\\s+up\\b */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 831 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 832 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1008 /* )\\b(?:\\s+\\w+){0,3}\\s+ */))?, &rt::g_checked(n::G_NOT_WAKE_MODAL, "NOT_WAKE_MODAL")?)?, rt::k(K + 1009 /* \\s+wak(?:e|ing)\\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_NOT_WAKE_MODAL, "NOT_WAKE_MODAL")?)?, rt::k(K + 1010 /* \\s+wake\\s+(?:him|her|them)\\b */))?, rt::add(&rt::add(rt::k(K + 1011 /* \\bon\\s+the\\s+(?:floor|ground)\\b.{0,30}\\b */), &rt::g_checked(n::G_NOT_WAKE_MODAL, "NOT_WAKE_MODAL")?)?, rt::k(K + 1009 /* \\s+wak(?:e|ing)\\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_NOT_WAKE_MODAL, "NOT_WAKE_MODAL")?)?, rt::k(K + 1012 /* \\s+(?:be\\s+)?woken\\b */))?, rt::k(K + 1013 /* \\bpassed\\s+out\\b.{0,20}\\b(?:and|not)\\b */).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), rt::k(K + 1016 /* \\bno\\s+pulse\\b */).clone(), rt::k(K + 1017).clone(), rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 1018))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 1019))?, &rt::g_checked(n::G_RESPOND_SENSE, "RESPOND_SENSE")?)?, rt::k(K + 508 /* )) */))?, rt::add(&rt::add(rt::k(K + 831 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1020 /* )\\s+(?:is|'s)\\s+not\\s+responsive\\b */))?, rt::add(&rt::add(rt::k(K + 1021 /* \\b\\s?(?:(?:he|she|they)\\b|(?:my|his|her|their|our|the)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1022))?, rt::k(K + 1023).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 831 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 832 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1024))?, &rt::g_checked(n::G_RESPOND_SENSE, "RESPOND_SENSE")?)?, rt::k(K + 508 /* )) */))?, rt::k(K + 1025).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_COLLAPSE_NOW, "NOT_A_COLLAPSE_NOW")?, rt::k(K + 42 /* \\b */))?, &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 1026 /* \\b(?:\\s+\\w+){0,4}\\s+collaps(?:e|es|ed|ing)\\b */))?, rt::add(&rt::g_checked(n::G_NOT_A_COLLAPSE_NOW, "NOT_A_COLLAPSE_NOW")?, rt::k(K + 1027))?, rt::add(&rt::add(rt::k(K + 831 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1028 /* )\\s+(?:is|'s)\\s+out\\s+cold\\b */))?, rt::add(&rt::add(rt::k(K + 1029), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_THING_FIT_SUBJECT, rt::k(K + 1030).clone());
    rt::gset(n::G_ANIMAL, rt::k(K + 1031).clone());
    rt::gset(n::G_CHOKE_WORDS, rt::k(K + 1032).clone());
    rt::gset(n::G_BLUE_FACE_PART, rt::k(K + 1033).clone());
    rt::gset(n::G_BLUE_COSMETIC, rt::k(K + 1034).clone());
    rt::gset(n::G_OTHER_BODY, V::tuple(vec![rt::k(K + 1035 /* \\b(?:he|she|they|him|her|them)\\b */).clone(), rt::add(&rt::add(rt::k(K + 1036 /* \\b(?:my|our|his|her|their|the)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 42 /* \\b */))?, rt::k(K + 1037).clone()]));
    rt::gset(n::G_RAYNAUD, rt::k(K + 1038).clone());
    rt::gset(n::G_LIMB_PART, rt::k(K + 1039).clone());
    rt::gset(n::G_WENT_BLUE_BREATH_RED, rt::k(K + 1040).clone());
    rt::gset(n::G_WENT_BLUE_RED, rt::k(K + 1041).clone());
    rt::gset(n::G_STUCK_FINE, rt::k(K + 1042).clone());
    rt::gset(n::G_DROWNING, rt::k(K + 1043).clone());
    rt::gset(n::G_WATER_DANGER_PERSON, rt::k(K + 1044).clone());
    rt::gset(n::G_WATER_SELF_PUSH_FINE, rt::k(K + 1045).clone());
    rt::gset(n::G_WATER_PET, rt::k(K + 1046).clone());
    rt::gset(n::G_WATER_STORY, rt::k(K + 1047).clone());
    rt::gset(n::G_WATER_SELF_DIP, rt::k(K + 1048).clone());
    rt::gset(n::G_WATER_BREATH_RED, rt::k(K + 1049).clone());
    rt::gset(n::G_WATER_SWIM, rt::k(K + 1050).clone());
    rt::gset(n::G_WATER_STILL_BAD, rt::k(K + 1051).clone());
    rt::gset(n::G_SNAKE_BITE, rt::k(K + 1052).clone());
    rt::gset(n::G_ANIMAL_KICK_LOOKALIKE, rt::k(K + 1053).clone());
    rt::gset(n::G_STRANGLE_OWN_HANDS, rt::k(K + 1054).clone());
    rt::gset(n::G_STRANGLE_LOOKALIKE, V::tuple({ let mut i450: Vec<V> = Vec::new();
i450.push(rt::k(K + 1055).clone());
i450.push(rt::k(K + 1056).clone());
i450.push(rt::k(K + 1057).clone());
i450.extend(rt::collect(&rt::g_checked(n::G_STRANGLE_THING_SUBJECT, "STRANGLE_THING_SUBJECT")?)?);
i450.extend(rt::collect(&rt::g_checked(n::G_STRANGLE_OWN_HANDS, "STRANGLE_OWN_HANDS")?)?); i450 }));
    rt::gset(n::G_GAS_IN_ROOM, rt::k(K + 1058).clone());
    rt::gset(n::G_GAS_NOW, rt::k(K + 1059).clone());
    rt::gset(n::G_BREATH_AT_REST, rt::k(K + 1060).clone());
    rt::gset(n::G_EFFORT_WEAK, rt::k(K + 1061).clone());
    rt::gset(n::G_OUT_OF_BREATH, rt::k(K + 1062).clone());
    rt::gset(n::G_NOT_A_BREATHER, rt::k(K + 1063).clone());
    rt::gset(n::G_PET_RESPOND_SENSE, rt::k(K + 1064).clone());
    rt::gset(n::G_PET_UNRESPONSIVE, rt::add(&rt::add(rt::k(K + 1065), &rt::g_checked(n::G_PET_RESPOND_SENSE, "PET_RESPOND_SENSE")?)?, rt::k(K + 1066 /* )|when\\s+(?:i|we|you)\\b)) */))?);
    rt::gset(n::G_PET_PET_NAMES, rt::k(K + 1067).clone());
    rt::gset(n::G_PET_WAKE, rt::add(&rt::add(rt::k(K + 1068), &rt::g_checked(n::G_PET_PET_NAMES, "PET_PET_NAMES")?)?, rt::k(K + 1069 /* )\\b(?!\\s*(?:me|us|you|him|her|them)\\b) */))?);
    rt::gset(n::G_PET_HARM, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G_PET_PET_NAMES, "PET_PET_NAMES")?)?, rt::k(K + 1070))?, &rt::g_checked(n::G_PET_UNRESPONSIVE, "PET_UNRESPONSIVE")?)?, rt::k(K + 1071))?, &rt::g_checked(n::G_PET_RESPOND_SENSE, "PET_RESPOND_SENSE")?)?, rt::k(K + 1072))?]));
    rt::gset(n::G_PET_OWN, rt::k(K + 1073).clone());
    rt::gset(n::G_OTHER_DYING, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1074 /* \\b(?:my|our|her|his|their)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1075))?]));
    rt::gset(n::G_PET_SKIN_PET, rt::k(K + 1076).clone());
    rt::gset(n::G_PET_HURTING_ITSELF, V::tuple(vec![rt::add(&rt::index(&rt::g_checked(n::G_PET_SKIN_PET, "PET_SKIN_PET")?, &V::Int(0))?, rt::k(K + 1077))?]));
    rt::gset(n::G_PET_NOW, rt::k(K + 1078).clone());
    rt::gset(n::G_PET_FINE, rt::k(K + 1079).clone());
    rt::gset(n::G_PET_MILD, rt::k(K + 1080).clone());
    rt::gset(n::G_PET_GASP, rt::k(K + 1081).clone());
    rt::gset(n::G_PET_GASP_NOUN, rt::k(K + 1082).clone());
    rt::gset(n::G_PET_GASP_ONGOING, rt::k(K + 1083).clone());
    rt::gset(n::G_PET_GASP_SLEEP, rt::k(K + 1084).clone());
    rt::gset(n::G_PET_GASP_SLEEP_FINE, rt::k(K + 1085).clone());
    rt::gset(n::G_PET_GUMS_TOLD, rt::k(K + 1086).clone());
    rt::gset(n::G_PET_BREATH_ODD, rt::k(K + 1087).clone());
    rt::gset(n::G_PET_EATEN_THING, rt::k(K + 1088).clone());
    rt::gset(n::G_TOOTH_CHIPPED_FINE, rt::k(K + 1089).clone());
    rt::gset(n::G_TOOTH_CHILD, rt::k(K + 1090).clone());
    rt::gset(n::G_TOOTH_KNOCK, rt::k(K + 1091).clone());
    rt::gset(n::G_HEAD_FALL, rt::k(K + 1092).clone());
    rt::gset(n::G_CONFUSED_SIGN, rt::k(K + 1093).clone());
    rt::gset(n::G_HEAD_FALL_SIGN, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1094), &rt::g_checked(n::G_CONFUSED_SIGN, "CONFUSED_SIGN")?)?, rt::k(K + 1095))?, rt::k(K + 1096).clone(), rt::add(&rt::add(rt::k(K + 1097 /* \\b(?:i|im|i'?m|ive|i'?ve)\\b.{0,45}\\b */), &rt::g_checked(n::G_CONFUSED_SIGN, "CONFUSED_SIGN")?)?, rt::k(K + 22 /*  */))?]));
    rt::gset(n::G_FALL_ASLEEP, rt::k(K + 1098).clone());
    rt::gset(n::G_CONFUSION_NAMED_CAUSE, rt::k(K + 1099).clone());
    rt::gset(n::G_FALL_THING, rt::k(K + 1100).clone());
    rt::gset(n::G_HEAD_SEEN, rt::k(K + 1101).clone());
    rt::gset(n::G_HEAD_PAST, rt::k(K + 1102).clone());
    rt::gset(n::G_PET_RESPOND, rt::add(rt::k(K + 1103), &rt::g_checked(n::G_PET_RESPOND_AT, "PET_RESPOND_AT")?)?);
    rt::gset(n::G_PET_COLLAPSE, V::tuple(vec![rt::g_checked(n::G_PET_UNRESPONSIVE, "PET_UNRESPONSIVE")?, rt::g_checked(n::G_PET_RESPOND, "PET_RESPOND")?, rt::k(K + 1104 /* \\b(?:not|isn'?t|hasn'?t|has\\s+not)\\s+mov\\w*|\\bnot\\s+moving\\b */).clone(), rt::k(K + 1105).clone()]));
    rt::gset(n::G_PET_BEHAVIOUR, V::tuple(vec![rt::g_checked(n::G_PET_UNRESPONSIVE, "PET_UNRESPONSIVE")?, rt::g_checked(n::G_PET_RESPOND, "PET_RESPOND")?, rt::k(K + 1106).clone()]));
    rt::gset(n::G_PET_FIT, rt::k(K + 1107).clone());
    rt::gset(n::G_PET_CRISIS, V::tuple({ let mut i451: Vec<V> = Vec::new();
i451.push(rt::k(K + 1108 /* \\bchok\\w*\\b */).clone());
i451.push(rt::k(K + 1109).clone());
i451.push(rt::k(K + 1110 /* \\b(?:isn'?t|is\\s+not|not|stopped)\\s+breathing\\b */).clone());
i451.push(rt::k(K + 1111 /* \\btrouble\\s+breathing\\b */).clone());
i451.push(rt::k(K + 1112 /* \\bshort(?:ness)?\\s+of\\s+breath\\b */).clone());
i451.push(rt::k(K + 1113 /* \\bgasp\\w*\\s+for\\s+(?:air|breath|it)\\b */).clone());
i451.push(rt::k(K + 1114).clone());
i451.push(rt::k(K + 1115 /* \\bbleeding\\b */).clone());
i451.push(rt::k(K + 1116).clone());
i451.push(rt::k(K + 1117 /* \\brun\\s+over\\b */).clone());
i451.push(rt::k(K + 1118).clone());
i451.push(rt::k(K + 1119 /* \\bseizure\\b */).clone());
i451.push(rt::k(K + 1120 /* \\bfitting\\b */).clone());
i451.push(rt::k(K + 1121 /* \\b(?:having|had|has|in)\\s+(?:a\\s+)?fits?\\b */).clone());
i451.push(rt::k(K + 1122 /* \\b(?:went|gone|is|was|being)\\s+floppy\\b */).clone());
i451.push(rt::k(K + 1123 /* \\bunconscious\\b */).clone());
i451.push(rt::k(K + 1124 /* \\b(?:has\\s+)?collapsed\\b */).clone());
i451.push(rt::k(K + 1105).clone());
i451.push(rt::k(K + 1125 /* \\b(?:not|isn'?t)\\s+moving\\b */).clone());
i451.push(rt::g_checked(n::G_PET_UNRESPONSIVE, "PET_UNRESPONSIVE")?);
i451.push(rt::k(K + 1126).clone());
i451.push(rt::k(K + 1127 /* \\b(?:be\\s+)?woken\\b */).clone());
i451.push(rt::g_checked(n::G_PET_RESPOND, "PET_RESPOND")?);
i451.push(rt::k(K + 1128 /* \\b(?:hasn'?t|has\\s+not|not)\\s+mov\\w*\\b */).clone());
i451.push(rt::k(K + 1129 /* \\b(?:fell|fallen|jumped)\\s+(?:off|from|down)\\b */).clone());
i451.push(rt::k(K + 1130 /* \\bwon'?t\\s+wake\\b */).clone());
i451.push(rt::k(K + 1131 /* \\bwont\\s+wake\\b */).clone());
i451.push(rt::k(K + 1132).clone());
i451.push(rt::k(K + 1133).clone()); i451 }));
    rt::gset(n::G_CHOKE_HABIT, rt::k(K + 1134).clone());
    rt::gset(n::G_BREATH_OVER, rt::k(K + 1135).clone());
    rt::gset(n::G_NIGHT_OCCASION, rt::k(K + 1136).clone());
    rt::gset(n::G_NIGHT_BREATH, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_NIGHT_OCCASION, "NIGHT_OCCASION")?)?, rt::k(K + 1137 /* \\b[^.?!]{0,60}\\b(?:breath\\w*|gasp\\w*)\\b */))?, rt::add(&rt::add(rt::k(K + 1138 /* \\b(?:breath\\w*|gasp\\w*)\\b[^.?!]{0,60}\\b */), &rt::g_checked(n::G_NIGHT_OCCASION, "NIGHT_OCCASION")?)?, rt::k(K + 42 /* \\b */))?, rt::k(K + 1139).clone(), rt::index(&rt::g_checked(n::G_NIGHT_BREATH_PAST, "NIGHT_BREATH_PAST")?, &V::Int(0))?, rt::k(K + 1140).clone(), rt::k(K + 1141).clone(), rt::k(K + 1142).clone(), rt::k(K + 1143 /* \\bpropped\\s+up\\b[^.?!]{0,40}\\b(?:breath\\w*|gasp\\w*)\\b */).clone(), rt::k(K + 1144 /* \\b(?:breath\\w*|gasp\\w*)\\b[^.?!]{0,40}\\bpropped\\s+up\\b */).clone(), rt::k(K + 1145 /* \\bsleep(?:ing)?\\s+(?:sitting\\s+up|upright|propped)\\b */).clone()]));
    rt::gset(n::G_NIGHT_BREATH_DREAM, rt::k(K + 1146).clone());
    rt::gset(n::G_NIGHT_BREATH_CHILD, rt::k(K + 1147).clone());
    rt::gset(n::G_BREATH_STILL_RED, rt::k(K + 1148).clone());
    rt::gset(n::G_CHOKE_NOW, rt::k(K + 1149).clone());
    rt::gset(n::G_CHOKE_HELP, rt::k(K + 1150).clone());
    rt::gset(n::G_CHOKE_BABY, rt::k(K + 1151).clone());
    rt::gset(n::G_LIMP_STATE, rt::k(K + 1152 /* (?:gone|is|was|went|being|felt|feels?|all)\\s+limp\\b */).clone());
    rt::gset(n::G_FLOPPY_CHILD, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1153), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1154 /* )\\b.{0,40}\\b(?:flopp\\w*|life-?less)\\b */))?, rt::add(&rt::add(&rt::add(rt::k(K + 1153), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1155 /* )\\b.{0,40} */))?, &rt::g_checked(n::G_LIMP_STATE, "LIMP_STATE")?)?, rt::k(K + 1156).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), rt::k(K + 1159).clone()]));
    rt::gset(n::G_EXERTION_CHEST, rt::k(K + 1160).clone());
    rt::gset(n::G__CHEST_OTHER_RED, rt::k(K + 1161).clone());
    rt::gset(n::G_YOUNG_PERSON, rt::add(&rt::add(rt::k(K + 1162), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G_OTHER_SUBJECT, rt::add(&rt::add(rt::k(K + 1163), &rt::g_checked(n::G_YOUNG_PERSON, "YOUNG_PERSON")?)?, rt::k(K + 508 /* )) */))?);
    rt::gset(n::G_SELF_HARM_BY_OTHER, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1164))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1165))?, rt::add(&rt::add(rt::k(K + 1166 /* \\b(?:my|our|the)\\s+(?:\\d{1,2}[\\s-]?year[\\s-]?old| */), &rt::g_checked(n::G_YOUNG_PERSON, "YOUNG_PERSON")?)?, rt::k(K + 1167))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1168))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1169))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1170))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1171))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1172))?]));
    rt::gset(n::G_SELF_HARM_BY_OTHER, V::tuple({ let mut i452: Vec<V> = Vec::new();
i452.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_BY_OTHER, "SELF_HARM_BY_OTHER")?)?);
i452.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1173 /* \\b[^.?!]{0,25}\\bself[-\\s]?harm(?:s|ing|ed)?\\b */))?);
i452.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1174))?);
i452.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1175))?);
i452.push(rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1176))?); i452 }));
    rt::gset(n::G_HURT_HIMSELF_BARE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OTHER_SUBJECT, "OTHER_SUBJECT")?)?, rt::k(K + 1177))?]));
    rt::gset(n::G_HURT_HIMSELF_MEANT, rt::k(K + 1178).clone());
    rt::gset(n::G_A_PORTION, rt::k(K + 1179).clone());
    rt::gset(n::G_A_HARM_VERB_CUT, rt::k(K + 1180).clone());
    rt::gset(n::G_ORDINARY_REFLEXIVE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1181), &rt::g_checked(n::G_A_PORTION, "A_PORTION")?)?, rt::k(K + 1182 /* (?!\\s*(?:[.?!,;]|$)) */))?, rt::k(K + 1183).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone()]));
    rt::gset(n::G_AN_ACT_BESIDE_THE_ITCH, rt::k(K + 1186).clone());
    rt::gset(n::G__a_reason_it_was_not_meant, rt::def(&SIG__a_reason_it_was_not_meant, vec![], self::_a_reason_it_was_not_meant));
    rt::gset(n::G_A_REAL_INJURY, rt::k(K + 1187).clone());
    rt::gset(n::G_A_PLATE_SHAPE, V::tuple(vec![rt::add(rt::k(K + 1188), &rt::g_checked(n::G_A_PORTION, "A_PORTION")?)?, rt::k(K + 1189).clone()]));
    rt::gset(n::G__a_real_injury_beside_the_plate, rt::def(&SIG__a_real_injury_beside_the_plate, vec![], self::_a_real_injury_beside_the_plate));
    rt::gset(n::G_UNWELL_BESIDE_THE_PLATE, rt::k(K + 1190).clone());
    rt::gset(n::G__an_ordinary_helping, rt::def(&SIG__an_ordinary_helping, vec![], self::_an_ordinary_helping));
    rt::gset(n::G_SELF_REASSURED, rt::k(K + 1191).clone());
    rt::gset(n::G_WISH_DEAD_TAIL, rt::k(K + 1192).clone());
    rt::gset(n::G__SOFTENING, rt::k(K + 1193).clone());
    rt::gset(n::G_WISH_DEAD_NO_REASON, rt::add(&rt::add(rt::k(K + 1194), &rt::g_checked(n::G__SOFTENING, "_SOFTENING")?)?, rt::k(K + 508 /* )) */))?);
    rt::gset(n::G_WISH_DEAD, V::tuple(vec![rt::add(rt::k(K + 1195), &rt::g_checked(n::G_WISH_DEAD_NO_REASON, "WISH_DEAD_NO_REASON")?)?, rt::add(rt::k(K + 1196), &rt::g_checked(n::G_WISH_DEAD_NO_REASON, "WISH_DEAD_NO_REASON")?)?, rt::add(rt::k(K + 1197), &rt::g_checked(n::G_WISH_DEAD_TAIL, "WISH_DEAD_TAIL")?)?, rt::k(K + 1198).clone(), rt::add(rt::k(K + 1199), &rt::g_checked(n::G_WISH_DEAD_NO_REASON, "WISH_DEAD_NO_REASON")?)?, rt::add(rt::k(K + 1200), &rt::g_checked(n::G_WISH_DEAD_NO_REASON, "WISH_DEAD_NO_REASON")?)?, rt::add(&rt::add(rt::k(K + 1201), &rt::g_checked(n::G__CLAUSE_OR_END, "_CLAUSE_OR_END")?)?, &rt::g_checked(n::G_WISH_DEAD_NO_REASON, "WISH_DEAD_NO_REASON")?)?]));
    rt::gset(n::G_SELF_HARM_INTENT, V::tuple({ let mut i453: Vec<V> = Vec::new();
i453.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_INTENT, "SELF_HARM_INTENT")?)?);
i453.extend(rt::collect(&rt::g_checked(n::G_WISH_DEAD, "WISH_DEAD")?)?);
i453.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_CUT_NO_OBJECT, "SELF_HARM_CUT_NO_OBJECT")?)?); i453 }));
    rt::gset(n::G_WISH_DEAD_OFF, V::tuple({ let mut i454: Vec<V> = Vec::new();
i454.extend(rt::collect(&rt::g_checked(n::G_WISH_DEAD_HYPERBOLE, "WISH_DEAD_HYPERBOLE")?)?);
i454.extend(rt::collect(&rt::g_checked(n::G_WISH_DEAD_PLACE, "WISH_DEAD_PLACE")?)?); i454 }));
    rt::gset(n::G_OWN_WISH, V::tuple({ let mut i455: Vec<V> = Vec::new();
i455.extend(rt::collect(&rt::g_checked(n::G_OWN_WISH, "OWN_WISH")?)?);
i455.extend(rt::collect(&rt::g_checked(n::G_WISH_DEAD, "WISH_DEAD")?)?);
i455.extend(rt::collect(&rt::g_checked(n::G_WISH_BE_DEAD, "WISH_BE_DEAD")?)?); i455 }));
    rt::gset(n::G_FIRST_PERSON_WISH, V::tuple({ let mut i456: Vec<V> = Vec::new();
i456.push(rt::k(K + 1202).clone());
i456.extend(rt::collect(&rt::g_checked(n::G_WISH_DEAD, "WISH_DEAD")?)?); i456 }));
    rt::gset(n::G__LEARN_PLACE, rt::k(K + 1203).clone());
    rt::gset(n::G__MEDIA_WORD, rt::k(K + 1204).clone());
    rt::gset(n::G__WORD_ITSELF, rt::k(K + 1205 /* (?:suicide|suicidal|self[-\\s]?harm) */).clone());
    rt::gset(n::G_SUICIDE_MENTION_CONTEXT, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 1206))?, &rt::g_checked(n::G__LEARN_PLACE, "_LEARN_PLACE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1207 /* \\b(?:in|during|at|for)\\s+(?:a|an|the|our|my|his|her)?\\s* */), &rt::g_checked(n::G__LEARN_PLACE, "_LEARN_PLACE")?)?, rt::k(K + 1208 /* \\b.{0,40}\\b */))?, &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__MEDIA_WORD, "_MEDIA_WORD")?)?, rt::k(K + 1208 /* \\b.{0,40}\\b */))?, &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 1208 /* \\b.{0,40}\\b */))?, &rt::g_checked(n::G__MEDIA_WORD, "_MEDIA_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1209), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_SUICIDE_LESSON, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1210), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1211), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 1212 /* \\b\\s+came\\s+up\\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__WORD_ITSELF, "_WORD_ITSELF")?)?, rt::k(K + 1213))?]));
    rt::gset(n::G_END_IT_ALL_JOKE, rt::k(K + 1214).clone());
    rt::gset(n::G__rest_of_it, rt::def(&SIG__rest_of_it, vec![], self::_rest_of_it));
    rt::gset(n::G__rings, rt::def(&SIG__rings, vec![], self::_rings));
    rt::gset(n::G__rest_of_it_rings, rt::def(&SIG__rest_of_it_rings, vec![], self::_rest_of_it_rings));
    rt::gset(n::G_DEATH_IN_THE_LINE, rt::k(K + 1215).clone());
    rt::gset(n::G__LAUGH_KILL, rt::k(K + 1216).clone());
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_IDIOM, V::tuple(vec![rt::add(rt::k(K + 454 /* \\b(?:killing|kills|killed)\\s+me\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 455 /* \\bdies?\\s+(?:to|for)\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 456 /* \\bdying\\s+(?:to|for)\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 457), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 458 /* \\b(?:could|would|might)\\s+die\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1217), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1218 /* \\bkilling\\s+my\\s*self\\s+(?:laughing|with\\s+laughter)\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1219), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(&rt::g_checked(n::G__LAUGH_KILL, "_LAUGH_KILL")?, &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1220 /* \\b(?:dye|dyed|die|dying)\\s+(?:my|his|her|their|its)\\s+hair\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 463 /* \\b(?:this|that|it)\\s+(?:is|'s)\\s+killing\\s+me\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 467 /* \\bdying\\s+of\\s+(?:laughter|curiosity|hunger|thirst)\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1221 /* \\b(?:dying|died|die)\\s+(?:laughing|with\\s+laughter)\\b */), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1222), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::add(rt::k(K + 1223), &rt::g_checked(n::G_WISH_LATER, "WISH_LATER")?)?, rt::k(K + 1224 /* \\b(?:kill|killing)\\s+time\\b */).clone(), rt::k(K + 1225 /* \\bstarving\\s+(?:for|of)\\b */).clone()]));
    rt::gset(n::G_FIRST_PERSON, rt::k(K + 1226).clone());
    rt::gset(n::G_PAST_HARM, rt::k(K + 1227).clone());
    rt::gset(n::G_URGENT_NOW, rt::k(K + 1228).clone());
    rt::gset(n::G_LEAP_OFF_A_DROP, rt::k(K + 1229).clone());
    rt::gset(n::G_TEEN_AGE, rt::k(K + 1230).clone());
    rt::gset(n::G_PAST_ATTEMPT, V::tuple({ let mut i457: Vec<V> = Vec::new();
i457.push(rt::k(K + 1231 /* \\b(?:nearly|almost)\\s+(?:ended|did)\\s+it\\b */).clone());
i457.push(rt::k(K + 1232).clone());
i457.push(rt::k(K + 1233).clone());
i457.push(rt::k(K + 1234).clone());
i457.push(rt::add(&rt::add(rt::k(K + 1235), &rt::g_checked(n::G_DRUG_NAME, "DRUG_NAME")?)?, rt::k(K + 42 /* \\b */))?);
i457.push(rt::k(K + 1236 /* \\boverdos(?:e|ed)\\b */).clone());
i457.push(rt::k(K + 1237).clone());
i457.extend(rt::collect(&rt::g_checked(n::G_SELF_HARM_SCARS, "SELF_HARM_SCARS")?)?);
i457.push(rt::k(K + 1238).clone());
i457.push(rt::k(K + 1239).clone());
i457.push(rt::g_checked(n::G_LEAP_OFF_A_DROP, "LEAP_OFF_A_DROP")?);
i457.push(rt::k(K + 1240).clone());
i457.extend(rt::collect(&rt::g_checked(n::G_EDGE_OF_A_DROP, "EDGE_OF_A_DROP")?)?);
i457.push(rt::k(K + 1241 /* \\bself[-\\s]?harmed\\b */).clone()); i457 }));
    rt::gset(n::G_PAST_ATTEMPT_STRONG, V::tuple({ let mut i458: Vec<V> = Vec::new();
i458.push(rt::k(K + 1242).clone());
i458.push(rt::k(K + 1243).clone());
i458.push(rt::k(K + 1236 /* \\boverdos(?:e|ed)\\b */).clone());
i458.push(rt::k(K + 1244).clone());
i458.push(rt::k(K + 1245).clone());
i458.push(rt::g_checked(n::G_LEAP_OFF_A_DROP, "LEAP_OFF_A_DROP")?);
i458.push(rt::k(K + 1246).clone());
i458.extend(rt::collect(&rt::g_checked(n::G_EDGE_OF_A_DROP, "EDGE_OF_A_DROP")?)?);
i458.push(rt::k(K + 1241 /* \\bself[-\\s]?harmed\\b */).clone());
i458.push(rt::k(K + 1247).clone()); i458 }));
    rt::gset(n::G_PAST_NEAR_ACT, rt::k(K + 1248).clone());
    rt::gset(n::G_EFFORT_MEANS, rt::add(&rt::g_checked(n::G_END_MEANS, "END_MEANS")?, rt::k(K + 1249))?);
    rt::gset(n::G_HARM_DOING, rt::pattern(rt::k(K + 1250), &V::Int(0))?);
    rt::gset(n::G_PLAN_FRAME_LAUGH, rt::k(K + 1251).clone());
    rt::gset(n::G_BARE_LAUGH, rt::pattern(rt::k(K + 1252), &V::Int(0))?);
    rt::gset(n::G__the_laugh, rt::def(&SIG__the_laugh, vec![], self::_the_laugh));
    rt::gset(n::G__an_accident_near_thing, rt::def(&SIG__an_accident_near_thing, vec![], self::_an_accident_near_thing));
    rt::gset(n::G__near_thing_key, rt::def(&SIG__near_thing_key, vec![], self::_near_thing_key));
    rt::gset(n::G__the_effort_frame, rt::def(&SIG__the_effort_frame, vec![], self::_the_effort_frame));
    rt::gset(n::G_PAST_DEATH, rt::k(K + 1253).clone());
    rt::gset(n::G_SELF_DEAD_FEELING, rt::k(K + 1254).clone());
    rt::gset(n::G_LONG_AGO, rt::k(K + 1255).clone());
    rt::gset(n::G_GAS_BURNER, rt::k(K + 1256).clone());
    rt::gset(n::G_DOG_BLEED, rt::k(K + 1257).clone());
    rt::gset(n::G_DOG_ITCH, rt::k(K + 1258).clone());
    rt::gset(n::G_DOG_BIT_A_PERSON, rt::k(K + 1259).clone());
    rt::gset(n::G_DOG_ATTACK_NOW, rt::k(K + 1260).clone());
    rt::gset(n::G_PET_LONG_AGO, rt::k(K + 1261).clone());
    rt::gset(n::G_AFTER, rt::import_from(crate::knowledge::crisis_replies::ID, "AFTER")?);
    rt::gset(n::G_WAITING, rt::import_from(crate::knowledge::crisis_replies::ID, "WAITING")?);
    rt::gset(n::G_SPINE_NUMB_LOWER, rt::k(K + 1262).clone());
    rt::gset(n::G_SPINE_BACK_FALL, rt::k(K + 1263).clone());
    rt::gset(n::G_SPINE_BREAK_ANSWER, rt::k(K + 1264).clone());
    rt::gset(n::G_FIRST_FIT, rt::k(K + 1265).clone());
    rt::gset(n::G_ME, rt::k(K + 1266).clone());
    rt::gset(n::G_HELP_ASK_MORE, rt::k(K + 1267).clone());
    rt::gset(n::G_NEXT_STEP, rt::k(K + 1268).clone());
    rt::gset(n::G_NOT_BREATHING_NOW, rt::k(K + 1269).clone());
    rt::gset(n::G_BURNT_MARKS, rt::k(K + 1270).clone());
    rt::gset(n::G_WEIGHT_OLD, rt::k(K + 1271).clone());
    rt::gset(n::G_WEIGHT_OLD_FALL, rt::k(K + 1272).clone());
    rt::gset(n::G_LIMB_AT_AN_ANGLE, rt::k(K + 1273).clone());
    rt::gset(n::G__without_object_limbs, rt::def(&SIG__without_object_limbs, vec![], self::_without_object_limbs));
    rt::gset(n::G_FALL, rt::add(&rt::g_checked(n::G_FALL_CORE, "FALL_CORE")?, &rt::g_checked(n::G_LIMB_AT_AN_ANGLE, "LIMB_AT_AN_ANGLE")?)?);
    rt::gset(n::G_NEAR_MISS, rt::k(K + 1274).clone());
    rt::gset(n::G_NEAR_MISS_HARM, rt::k(K + 1275).clone());
    rt::gset(n::G_FALL_PATTERN_HURT, rt::k(K + 1276).clone());
    rt::gset(n::G_FALL_CHECK, V::tuple(vec![rt::k(K + 1277).clone(), rt::k(K + 1278).clone(), rt::add(&rt::add(rt::k(K + 1279 /* \\b(?:my|our|the)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1280))?]));
    rt::gset(n::G_FALL_NOT_BREATHING, rt::k(K + 1281).clone());
    rt::gset(n::G_PET_FELL, rt::k(K + 1282).clone());
    rt::gset(n::G_PET_SUBJECT, rt::k(K + 1283).clone());
    rt::gset(n::G_PET_SUBJECT_PLURAL, rt::k(K + 1284).clone());
    rt::gset(n::G_SO_I_TOO, rt::k(K + 1285).clone());
    rt::gset(n::G_PET_WANTS_OUT, rt::k(K + 1286).clone());
    rt::gset(n::G__any_of, rt::def(&SIG__any_of, vec![], self::_any_of));
    rt::gset(n::G__both, rt::def(&SIG__both, vec![], self::_both));
    rt::gset(n::G_RASH, rt::k(K + 1287 /* (?:rash|rashes|spots|marks|blotches|dots|purpura|petechiae) */).clone());
    rt::gset(n::G_RASH_NAMED, rt::k(K + 1288).clone());
    rt::gset(n::G_RASH_DEFINITION, rt::k(K + 1289).clone());
    rt::gset(n::G_RASH_FLAT, self::_both(&[V::tuple(vec![rt::g_checked(n::G_RASH, "RASH")?]), V::tuple(vec![rt::g_checked(n::G_RASH_FADE, "RASH_FADE")?])])?);
    rt::gset(n::G_RASH_RED, rt::add(rt::k(K + 1290), &rt::g_checked(n::G_RASH_FLAT, "RASH_FLAT")?)?);
    rt::gset(n::G_BLACKOUT_ANY, rt::k(K + 1291).clone());
    rt::gset(n::G_BLACKOUT_HEART, rt::k(K + 1292).clone());
    rt::gset(n::G_BLACKOUT_STILL_DOWN, rt::k(K + 1293).clone());
    rt::gset(n::G_BLACKOUT_URGENT, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_BLACKOUT_EFFORT, "BLACKOUT_EFFORT")?, &rt::g_checked(n::G_BLACKOUT_HEART, "BLACKOUT_HEART")?)?, &rt::g_checked(n::G_BLACKOUT_FLOOR, "BLACKOUT_FLOOR")?)?, &rt::g_checked(n::G_BLACKOUT_STILL_DOWN, "BLACKOUT_STILL_DOWN")?)?, &rt::g_checked(n::G_BLACKOUT_BREATH, "BLACKOUT_BREATH")?)?);
    rt::gset(n::G_BLACKOUT_RED, rt::add(&rt::add(&rt::g_checked(n::G_BLACKOUT_URGENT, "BLACKOUT_URGENT")?, &rt::g_checked(n::G_BLACKOUT_REPEAT, "BLACKOUT_REPEAT")?)?, &rt::g_checked(n::G_BLACKOUT_SOMEONE_DOWN, "BLACKOUT_SOMEONE_DOWN")?)?);
    rt::gset(n::G_BLACKOUT_RED_LINE, self::_both(&[rt::g_checked(n::G_BLACKOUT_ANY, "BLACKOUT_ANY")?, V::tuple(vec![rt::g_checked(n::G_BLACKOUT_RED, "BLACKOUT_RED")?])])?);
    rt::gset(n::G_FEVER_SIGN, rt::k(K + 1294).clone());
    rt::gset(n::G_RASH_COMPANY, rt::add(&rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?, rt::k(K + 1295))?);
    rt::gset(n::G_RED_ANCHOR, rt::add(&rt::g_checked(n::G_HUMAN_ANCHOR, "HUMAN_ANCHOR")?, rt::k(K + 1296))?);
    rt::gset(n::G_DEVICE_TEMP, rt::k(K + 1297).clone());
    rt::gset(n::G_NEWBORN_FINE, rt::k(K + 1298).clone());
    rt::gset(n::G_TINY_SAID, rt::k(K + 1299).clone());
    rt::gset(n::G_CHILD_BY_PLACE, rt::k(K + 1300).clone());
    rt::gset(n::G_CHILD_WORD, rt::add(&rt::add(rt::k(K + 690 /* \\b(?: */), &rt::g_checked(n::G_CHILD_BY_PLACE, "CHILD_BY_PLACE")?)?, rt::k(K + 1301))?);
    rt::gset(n::G_PALE_SIGN, rt::k(K + 1302).clone());
    rt::gset(n::G_PALE_CHILD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_CHILD_WORD, "CHILD_WORD")?])])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_PALE_SIGN, "PALE_SIGN")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_PALE_SECOND, "PALE_SECOND")?])])?)?, rt::k(K + 1303 /* )  */))?]));
    rt::gset(n::G_ADULT_PERSON, rt::k(K + 1304).clone());
    rt::gset(n::G_ADULT_ME, rt::k(K + 1305).clone());
    rt::gset(n::G_PALE_ADULT, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![rt::add(&rt::g_checked(n::G_ADULT_PERSON, "ADULT_PERSON")?, &rt::g_checked(n::G_ADULT_ME, "ADULT_ME")?)?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_PALE_SIGN, "PALE_SIGN")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_PALE_SECOND, "PALE_SECOND")?])])?)?, rt::k(K + 1303 /* )  */))?]));
    rt::gset(n::G_PALE_EXERTION, rt::k(K + 1306).clone());
    rt::gset(n::G_PALE_EFFORT, rt::add(&rt::add(&rt::g_checked(n::G_PALE_EXERTION, "PALE_EXERTION")?, &rt::g_checked(n::G_PALE_HEAT, "PALE_HEAT")?)?, rt::k(K + 1307))?);
    rt::gset(n::G_PALE_EFFORT_REAL, rt::add(&rt::g_checked(n::G_PALE_EXERTION, "PALE_EXERTION")?, rt::k(K + 1308))?);
    rt::gset(n::G_PALE_EFFORT_NO, rt::k(K + 1309).clone());
    rt::gset(n::G_PALE_OTHER_RED, rt::k(K + 1310).clone());
    rt::gset(n::G_PALE_EFFORT_RED, rt::k(K + 1311).clone());
    rt::gset(n::G_PALE_ADULT_ITSELF, rt::k(K + 1312).clone());
    rt::gset(n::G_PALE_ADULT_WHOLE, rt::k(K + 1313).clone());
    rt::gset(n::G_PALE_ADULT_FINE, rt::k(K + 1314).clone());
    rt::gset(n::G_NAMED_SICK, rt::k(K + 1315).clone());
    rt::gset(n::G_NAMED_SAID, rt::k(K + 1316).clone());
    rt::gset(n::G_NAMED_ILLNESS_CHILD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::g_checked(n::G_NAMED_SAID, "NAMED_SAID")?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::g_checked(n::G_NAMED_SICK, "NAMED_SICK")?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_HIGH_TEMP, rt::k(K + 1317).clone());
    rt::gset(n::G_TEMP_ANCHOR, rt::add(&rt::g_checked(n::G_HUMAN_ANCHOR, "HUMAN_ANCHOR")?, rt::k(K + 1318))?);
    rt::gset(n::G_HIGH_TEMP_CHILD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &rt::index(&rt::g_checked(n::G_HIGH_TEMP, "HIGH_TEMP")?, &V::Int(0))?)?, rt::k(K + 1319 /* )(?=.*\\b(?:temperature|temp|fever)\\b)(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_TEMP_ANCHOR, "TEMP_ANCHOR")?])])?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_CHILD_FEVER, V::tuple(vec![rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &rt::g_checked(n::G_CHILD_WORD, "CHILD_WORD")?)?, rt::k(K + 1320))?]));
    rt::gset(n::G_CHILD_DRANK, V::tuple(vec![rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &rt::g_checked(n::G_CHILD_WORD, "CHILD_WORD")?)?, rt::k(K + 1321))?]));
    rt::gset(n::G_CHILD_DRANK_WEAK, rt::k(K + 1322).clone());
    rt::gset(n::G_RECENT_FIT, self::_both(&[V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CHILD_WORD, "CHILD_WORD")?, rt::k(K + 1323 /* |\\b */))?, &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?, rt::k(K + 42 /* \\b */))?]), V::tuple(vec![rt::k(K + 1324).clone()])])?);
    rt::gset(n::G_GRUNTING_BABY, self::_both(&[rt::k(K + 1325).clone(), V::tuple(vec![rt::k(K + 1326).clone()])])?);
    rt::gset(n::G_GRUNTING_NOW, rt::k(K + 1327).clone());
    rt::gset(n::G_SLEEPY_FEED, rt::k(K + 1328).clone());
    rt::gset(n::G_FEVER_RASH, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_RASH, "RASH")?])])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_HUMAN_ANCHOR, "HUMAN_ANCHOR")?])])?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_STIFF_NECK_RED, self::_both(&[rt::g_checked(n::G_STIFF_NECK, "STIFF_NECK")?, V::tuple(vec![rt::add(&rt::g_checked(n::G_MENINGITIS_OTHER, "MENINGITIS_OTHER")?, &rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?)?])])?);
    rt::gset(n::G_SEPSIS, self::_both(&[rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?, V::tuple(vec![rt::g_checked(n::G_SEPSIS_SIGN, "SEPSIS_SIGN")?])])?);
    rt::gset(n::G_TEMP_FALLING_WEATHER, rt::k(K + 1329).clone());
    rt::gset(n::G_FEVER_NOT_THE_WEATHER, rt::k(K + 1330).clone());
    rt::gset(n::G_FEVER_CASES, rt::b(B::frozenset, &[rt::k(K + 1331).clone()], &[])?);
    rt::gset(n::G_FEVER_HOME_CARE, rt::b(B::frozenset, &[rt::k(K + 1332).clone()], &[])?);
    rt::gset(n::G__A_DISEASE_CALLED_A_FEVER, rt::k(K + 1333).clone());
    rt::gset(n::G__THE_TEMPERATURE_WORDS, rt::k(K + 1334).clone());
    rt::gset(n::G__the_only_fever_is_a_disease_name, rt::def(&SIG__the_only_fever_is_a_disease_name, vec![], self::_the_only_fever_is_a_disease_name));
    rt::gset(n::G_FEVER_STILL_NOW, rt::add(&rt::g_checked(n::G_SEPSIS_SIGN, "SEPSIS_SIGN")?, rt::k(K + 1335))?);
    rt::gset(n::G_BABY_HOT_SUBJECT, self::_any_of(&[V::tuple(vec![rt::k(K + 1336).clone()])])?);
    rt::gset(n::G_TRUE_NEWBORN, self::_any_of(&[V::tuple(vec![rt::k(K + 1337).clone()])])?);
    rt::gset(n::G_TRUE_NEWBORN_FINE, rt::k(K + 1338).clone());
    rt::gset(n::G_BABY_NAMED, self::_any_of(&[V::tuple(vec![rt::k(K + 1339).clone()])])?);
    rt::gset(n::G_BABY_BURNING, rt::k(K + 1340).clone());
    rt::gset(n::G_BABY_IS_HOT, V::tuple(vec![rt::add(&rt::g_checked(n::G_BABY_HOT_SUBJECT, "BABY_HOT_SUBJECT")?, rt::k(K + 1341 /* [^.?!]{0,7}\\b(?:boiling|burning\\s+hot)\\b */))?, rt::add(&rt::g_checked(n::G_BABY_HOT_SUBJECT, "BABY_HOT_SUBJECT")?, rt::k(K + 1342))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &rt::g_checked(n::G_TRUE_NEWBORN, "TRUE_NEWBORN")?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::g_checked(n::G_BABY_NAMED, "BABY_NAMED")?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::g_checked(n::G_BABY_HOT_SUBJECT, "BABY_HOT_SUBJECT")?)?, rt::k(K + 1343))?]));
    rt::gset(n::G_NEWBORN_TEMP, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_NEWBORN, "NEWBORN")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &rt::g_checked(n::G_BABY_NAMED, "BABY_NAMED")?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::add(&rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?, &rt::g_checked(n::G_BABY_IS_HOT, "BABY_IS_HOT")?)?])])?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_NEWBORN_NEXT, rt::add(&rt::g_checked(n::G_FEVER_SIGN, "FEVER_SIGN")?, rt::k(K + 1344))?);
    rt::gset(n::G_DIABETIC, rt::k(K + 1345).clone());
    rt::gset(n::G_DIABETIC, rt::add(&rt::g_checked(n::G_DIABETIC, "DIABETIC")?, &rt::g_checked(n::G_SUGAR_READING_LOW, "SUGAR_READING_LOW")?)?);
    rt::gset(n::G_HYPO, self::_both(&[rt::g_checked(n::G_DIABETIC, "DIABETIC")?, V::tuple(vec![rt::g_checked(n::G_HYPO_SIGN, "HYPO_SIGN")?])])?);
    rt::gset(n::G_HYPO_PAST, rt::k(K + 1346).clone());
    rt::gset(n::G_HYPO_NOW, rt::k(K + 1347).clone());
    rt::gset(n::G_HYPO_NO_MOUTH, rt::k(K + 1348).clone());
    rt::gset(n::G_HYPO_LIE_IN, rt::k(K + 1349).clone());
    rt::gset(n::G_LOW_SUGAR_NOW, rt::k(K + 1350).clone());
    rt::gset(n::G_OBJECT_IN_HEAD_PLACE, rt::k(K + 1351 /* (?:nose|nostril|ear)(?:s)? */).clone());
    rt::gset(n::G_OBJECT_IN_HEAD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OBJECT_IN_HEAD_THING, "OBJECT_IN_HEAD_THING")?)?, rt::k(K + 1352))?, &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 1353))?, &rt::g_checked(n::G_OBJECT_IN_HEAD_THING, "OBJECT_IN_HEAD_THING")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1354), &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1355), &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_OBJECT_IN_HEAD_BATTERY, V::tuple(vec![rt::k(K + 1356 /* \\bbutton\\s+batter(?:y|ies)\\b */).clone(), rt::add(&rt::add(rt::k(K + 1357 /* \\b(?:batter(?:y|ies)|magnets?)\\b[^.!?]{0,30}\\b */), &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G_OBJECT_IN_HEAD_PLACE, "OBJECT_IN_HEAD_PLACE")?)?, rt::k(K + 1358 /* \\b[^.!?]{0,30}\\b(?:batter(?:y|ies)|magnets?)\\b */))?]));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_OBJECT_IN_HEAD_BLOW, rt::k(K + 1359).clone());
    rt::gset(n::G_BONE_RED, rt::k(K + 1360).clone());
    rt::gset(n::G_BONE_STILL, rt::k(K + 1361).clone());
    rt::gset(n::G_OLD_DOWN, rt::k(K + 1362).clone());
    rt::gset(n::G_SHOT_SELF, rt::k(K + 1363).clone());
    rt::gset(n::G_BODY_LIMB, rt::k(K + 1364).clone());
    rt::gset(n::G_BONE_OUT, V::tuple(vec![rt::add(&rt::g_checked(n::G_BODY_LIMB, "BODY_LIMB")?, rt::k(K + 1365))?, rt::add(&rt::add(rt::k(K + 1366), &rt::g_checked(n::G_BODY_LIMB, "BODY_LIMB")?)?, rt::k(K + 83 /* )\\b */))?, rt::k(K + 1367 /* \\b(?:open|compound)\\s+fracture\\b */).clone()]));
    rt::gset(n::G_BONE_OUT_LOOSE, rt::k(K + 1368).clone());
    rt::gset(n::G_FOOD_BONE, rt::k(K + 1369).clone());
    rt::gset(n::G_CUT_SELF, rt::k(K + 1370 /* \\b(?:myself|himself|herself|yourself|ourselves|themselves)\\b */).clone());
    rt::gset(n::G_NOT_A_BODY_CUT, rt::k(K + 1371).clone());
    rt::gset(n::G_BONE_FINE, rt::k(K + 1372).clone());
    rt::gset(n::G_HEADACHE, rt::k(K + 1373).clone());
    rt::gset(n::G_HEADACHE_WORST_EVER, rt::k(K + 1374).clone());
    rt::gset(n::G_HEADACHE_ANY, rt::k(K + 1375).clone());
    rt::gset(n::G_HUMAN_KID, rt::add(&rt::g_checked(n::G_HUMAN_ANCHOR, "HUMAN_ANCHOR")?, rt::k(K + 1376))?);
    rt::gset(n::G_RASH_HEADACHE, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_RASH, "RASH")?])])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_HEADACHE_ANY, "HEADACHE_ANY")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_HUMAN_KID, "HUMAN_KID")?])])?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_VOMIT_BLOOD, rt::k(K + 1377).clone());
    rt::gset(n::G_ELECTRIC_COOKER, rt::k(K + 1378).clone());
    rt::gset(n::G_GAS_WORD, rt::k(K + 1379).clone());
    rt::gset(n::G_COUGH_FINE, rt::k(K + 1380).clone());
    rt::gset(n::G_BREATH_SPORT, rt::k(K + 1381).clone());
    rt::gset(n::G_SPIKED_STAND_DOWN, rt::k(K + 1382).clone());
    rt::gset(n::G_HEARD_ASSAULT_OFF, rt::k(K + 1383).clone());
    rt::gset(n::G_EFFORT_SWEAT, rt::k(K + 1384).clone());
    rt::gset(n::G_EFFORT_MORE_RED, rt::add(&rt::g_checked(n::G_EFFORT_SWEAT, "EFFORT_SWEAT")?, &rt::g_checked(n::G_EFFORT_RED_HEART, "EFFORT_RED_HEART")?)?);
    rt::gset(n::G_EFFORT_POSTURAL, rt::k(K + 1385).clone());
    rt::gset(n::G_EFFORT_TRAVEL_PAIN, rt::k(K + 1386).clone());
    rt::gset(n::G_EFFORT_SICK, rt::k(K + 1387).clone());
    rt::gset(n::G_EFFORT_SICK_PAIR, rt::k(K + 1388).clone());
    rt::gset(n::G_EFFORT_SOMEONE_ELSE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1389 /* \\b(?:my|our|his|her|their)\\s+ */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 42 /* \\b */))?, rt::k(K + 1390).clone()]));
    rt::gset(n::G_EFFORT_RECOVERY, rt::k(K + 1391).clone());
    rt::gset(n::G_STING_MILD, rt::k(K + 1392).clone());
    rt::gset(n::G_STING_WINGED, rt::k(K + 1393).clone());
    rt::gset(n::G_SWELLING_NOW, rt::slice(&rt::g_checked(n::G_LIPS_SWELL_BARE, "LIPS_SWELL_BARE")?, &V::None, &V::Int(3), &V::None)?);
    rt::gset(n::G_AIRWAY_CHANGED, rt::k(K + 1394).clone());
    rt::gset(n::G_LIPS_TINGLE_TRIGGER, rt::k(K + 1395).clone());
    rt::gset(n::G_SPICY_MOUTH, rt::k(K + 1396).clone());
    rt::gset(n::G_THROAT_THICK, rt::k(K + 1397).clone());
    rt::gset(n::G_MOUTH_TINGLE, rt::k(K + 1398).clone());
    rt::gset(n::G_LIPS_TINGLE_MOUTH, rt::k(K + 1399).clone());
    rt::gset(n::G_LIPS_NUMB, rt::k(K + 1400).clone());
    rt::gset(n::G_LIPS_TINGLE_SAID, rt::k(K + 1401).clone());
    rt::gset(n::G_LIPS_LIMB_TOO, rt::k(K + 1402).clone());
    rt::gset(n::G_LIPS_TINGLE_ELSEWHERE, rt::k(K + 1403).clone());
    rt::gset(n::G_LIPS_TINGLE_BREATH, rt::k(K + 1404).clone());
    rt::gset(n::G_SWALLOW_GONE, rt::k(K + 1405).clone());
    rt::gset(n::G_SWALLOW_GONE_BREATH, rt::k(K + 1406).clone());
    rt::gset(n::G_THROAT_TIGHT, rt::k(K + 1407).clone());
    rt::gset(n::G_THROAT_TIGHT_MILD, rt::add(&rt::g_checked(n::G_THROAT_TIGHT_CAUSE, "THROAT_TIGHT_CAUSE")?, rt::k(K + 1408))?);
    rt::gset(n::G_LIPS_SWELL_OFF, rt::k(K + 1409).clone());
    rt::gset(n::G_NOT_STOPPING_BARE, rt::k(K + 1410).clone());
    rt::gset(n::G_WOUND_NAMED, rt::k(K + 1411).clone());
    rt::gset(n::G_NOSE_SITE, rt::k(K + 1412).clone());
    rt::gset(n::G_BLEED_VOLUME, rt::k(K + 1413).clone());
    rt::gset(n::G_MOUTH_BLEED, rt::k(K + 1414).clone());
    rt::gset(n::G_MOUTH_BLEED_RED, rt::k(K + 1415).clone());
    rt::gset(n::G_MOUTH_BLEED_OFF, rt::k(K + 1416).clone());
    rt::gset(n::G_EXPECTING_OTHER, rt::k(K + 1417).clone());
    rt::gset(n::G__for_the_person, rt::def(&SIG__for_the_person, vec![], self::_for_the_person));
    rt::gset(n::G_NOT_PREG, rt::k(K + 1418).clone());
    rt::gset(n::G_SICK_WORDS, rt::k(K + 1419).clone());
    rt::gset(n::G_PREGNANCY_SICK, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1421 /* \\b)(?=.*\\b */))?, &rt::g_checked(n::G_SICK_WORDS, "SICK_WORDS")?)?, rt::k(K + 1422))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1423))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1424))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1425))?]));
    rt::gset(n::G_PREGNANCY_SICK_Q, V::tuple(vec![rt::k(K + 1426 /* \\bmorning\\s+sickness\\b */).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1427))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1428))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1429))?]));
    rt::gset(n::G_PREGNANCY_BLEED, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1430))?]));
    rt::gset(n::G_PREGNANCY_QUIET, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1431))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1432))?]));
    rt::gset(n::G_PREGNANCY_WATERS, rt::k(K + 1433).clone());
    rt::gset(n::G_SOCKET_SHOCK, self::_both(&[rt::k(K + 1434).clone(), V::tuple(vec![rt::k(K + 1435).clone()])])?);
    rt::gset(n::G_ELECTRIC_SHOCK, V::tuple(vec![rt::k(K + 1436 /* \\belectrocut\\w*\\b */).clone(), rt::k(K + 1437).clone(), rt::k(K + 1438).clone(), rt::k(K + 1439).clone(), rt::k(K + 1440 /* \\blive\\s+wire\\b[^.?!]{0,20}\\b(?:shock\\w*|burn\\w*|spark\\w*)\\b */).clone(), rt::index(&rt::g_checked(n::G_SOCKET_SHOCK, "SOCKET_SHOCK")?, &V::Int(0))?]));
    rt::gset(n::G_SOCKET_WORD, rt::k(K + 1441).clone());
    rt::gset(n::G_SOCKET_POKE, rt::k(K + 1442).clone());
    rt::gset(n::G_SOCKET_THING, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 68 /* (?=.* */), &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_SOCKET_POKE, "SOCKET_POKE")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_SOCKET_OBJECT, "SOCKET_OBJECT")?])])?)?, rt::k(K + 69 /* )(?=.* */))?, &self::_any_of(&[V::tuple(vec![rt::g_checked(n::G_SOCKET_WORD, "SOCKET_WORD")?])])?)?, rt::k(K + 49 /* ) */))?]));
    rt::gset(n::G_SOCKET_COVER, self::_both(&[rt::k(K + 1443).clone(), V::tuple(vec![rt::g_checked(n::G_SOCKET_WORD, "SOCKET_WORD")?])])?);
    rt::gset(n::G_ELECTRIC_SHOCK_WIRED, rt::k(K + 1444).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_DEATH, rt::k(K + 1445).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_STATIC, rt::k(K + 1446).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_FLOOR, rt::k(K + 1447).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_FLOOR_LINE, self::_both(&[rt::g_checked(n::G_SHOCK_ANY, "SHOCK_ANY")?, V::tuple(vec![rt::g_checked(n::G_ELECTRIC_SHOCK_FLOOR, "ELECTRIC_SHOCK_FLOOR")?])])?);
    rt::gset(n::G_ELECTRIC_SHOCK_NOT_ELECTRIC, rt::k(K + 1448).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_SUPPLY, rt::k(K + 1449).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_NEARLY, rt::k(K + 1450).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_CPR, rt::k(K + 1451).clone());
    rt::gset(n::G_ELECTRIC_SHOCK_STORY, rt::k(K + 1452).clone());
    rt::gset(n::G_PREGNANCY_BP, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1453))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1454))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1455))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1456))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_PREG, "NOT_PREG")?, rt::k(K + 1420 /* (?=.*\\b */))?, &rt::g_checked(n::G_PREGNANCY_WORDS, "PREGNANCY_WORDS")?)?, rt::k(K + 1457))?]));
    rt::gset(n::G_POO_PANTS, rt::k(K + 1458).clone());
    rt::gset(n::G_POO_WORD, rt::k(K + 1459).clone());
    rt::gset(n::G_POO_MEAL, rt::k(K + 1460).clone());
    rt::gset(n::G_POO_RED, rt::k(K + 1461).clone());
    rt::gset(n::G_TORSION_HARD, rt::k(K + 1462).clone());
    rt::gset(n::G_TORSION_SICK, rt::k(K + 1463).clone());
    rt::gset(n::G_TORSION_MILD, rt::k(K + 1464).clone());
    rt::gset(n::G_TORSION_LONG, rt::k(K + 1465).clone());
    rt::gset(n::G_TORSION_RED, rt::k(K + 1466).clone());
    rt::gset(n::G_PUNCTURE_OFF, rt::k(K + 1467).clone());
    rt::gset(n::G_APPENDIX, rt::k(K + 1468).clone());
    rt::gset(n::G_BABY_FELL_OVER, rt::k(K + 1469).clone());
    rt::gset(n::G_HANGED_DONE, rt::k(K + 1470).clone());
    rt::gset(n::G_ELDER_KIN, rt::k(K + 1471).clone());
    rt::gset(n::G_DEATH_SAID, rt::k(K + 1472).clone());
    rt::gset(n::G_SCHOOL_PLACE, rt::k(K + 1473).clone());
    rt::gset(n::G_YOUNG_KIN, rt::k(K + 1474).clone());
    rt::gset(n::G__STRUCK_VEHICLE, rt::k(K + 1475).clone());
    rt::gset(n::G__STRUCK_PERSON, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1476), &rt::g_checked(n::G__STRUCK_RELATIVE, "_STRUCK_RELATIVE")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G__STRUCK_RELATIVE, "_STRUCK_RELATIVE")?)?, rt::k(K + 49 /* ) */))?);
    rt::gset(n::G__STRUCK_VERB, rt::k(K + 1477).clone());
    rt::gset(n::G_NEAR_HIT_ON_A_ROAD_NOT, V::tuple(vec![rt::add(&rt::add(rt::k(K + 1478 /* \\b(?:my|his|her|our|their|your)\\s+ */), &rt::g_checked(n::G__STRUCK_RELATIVE, "_STRUCK_RELATIVE")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G__STRUCK_BODY, rt::k(K + 1479).clone());
    rt::gset(n::G__STRUCK_RUN_OVER, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1480))?);
    rt::gset(n::G__STRUCK_PET, rt::k(K + 1481).clone());
    rt::gset(n::G_STRUCK_BY_VEHICLE, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1482 /* \\b[^.?!]{0,25}\\b */))?, &rt::g_checked(n::G__STRUCK_VERB, "_STRUCK_VERB")?)?, rt::k(K + 1483))?, &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1484 /* \\b(?!\\s+door) */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1485 /* \\b(?:a|an|the|some|one|his|her|their|my|our)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1486 /* \\b[^.?!]{0,20}\\b(?:hit|hits|struck|strikes|clipped|clips)\\s+ */))?, &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1485 /* \\b(?:a|an|the|some|one|his|her|their|my|our)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1487 /* \\b[^.?!]{0,20}\\b(?:knocked|knocks|ran|run|runs|mowed)\\s+ */))?, &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1488 /* \\s+(?:down|over)\\b */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1485 /* \\b(?:a|an|the|some|one|his|her|their|my|our)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1489 /* \\b[^.?!]{0,20}\\b(?:ran|run|runs)\\s+over\\s+(?: */))?, &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G__STRUCK_BODY, "_STRUCK_BODY")?)?, rt::k(K + 83 /* )\\b */))?, rt::g_checked(n::G__STRUCK_RUN_OVER, "_STRUCK_RUN_OVER")?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PET, "_STRUCK_PET")?)?, rt::k(K + 1490))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1491 /* \\b(?:a|an|the|some|one)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1492 /* \\b[^.?!]{0,20}\\b(?:ran|run|runs)\\s+over\\s+ */))?, &rt::g_checked(n::G__STRUCK_PET, "_STRUCK_PET")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1493))?, &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1494), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1495 /* \\s+(?:over|down)\\b */))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1496))?, rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1497))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_BODY, "_STRUCK_BODY")?)?, rt::k(K + 1498))?, &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1499))?, &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1485 /* \\b(?:a|an|the|some|one|his|her|their|my|our)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1500))?, &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1501))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1502 /* \\b(?:a|an|the|some|one|another|his|her|their|my|our)\\s+ */), &rt::g_checked(n::G__STRUCK_VEHICLE, "_STRUCK_VEHICLE")?)?, rt::k(K + 1503))?, &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 1504), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 42 /* \\b */))?]));
    rt::gset(n::G_STRUCK_HYPOTHETICAL, rt::k(K + 1505).clone());
    rt::gset(n::G__TRAPPED_VEHICLE_NOUN, rt::k(K + 1506).clone());
    rt::gset(n::G__TRAPPED_VEHICLE_NOT, rt::k(K + 1507).clone());
    rt::gset(n::G__TRAPPED_PERSON, rt::add(&rt::add(rt::k(K + 47 /* (?: */), &rt::g_checked(n::G__STRUCK_PERSON, "_STRUCK_PERSON")?)?, rt::k(K + 1508))?);
    rt::gset(n::G__TRAPPED_BODY, rt::k(K + 1509).clone());
    rt::gset(n::G__TRAPPED_BODY_OWNER, rt::add(rt::k(K + 1510 /* (?:my|his|her|their|our|your)\\s+(?:\\w+['\\u2019]?s\\s+)? */), &rt::g_checked(n::G__TRAPPED_BODY, "_TRAPPED_BODY")?)?);
    rt::gset(n::G__TRAPPED_STATE, rt::k(K + 1511 /* (?:trapped|pinned|wedged|crushed|stuck) */).clone());
    rt::gset(n::G__TRAPPED_LOCKED, rt::k(K + 1512 /* (?:locked|shut)\\s+(?:in|inside) */).clone());
    rt::gset(n::G_TRAPPED_VEHICLE, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__TRAPPED_PERSON, "_TRAPPED_PERSON")?)?, rt::k(K + 1513 /* \\b[^.?!]{0,15}\\b(?:\\w+\\s+){0,2}?(?: */))?, &rt::g_checked(n::G__TRAPPED_STATE, "_TRAPPED_STATE")?)?, rt::k(K + 1514 /* \\b[^.?!]{0,12}\\b(?:in|inside|under|beneath)| */))?, &rt::g_checked(n::G__TRAPPED_LOCKED, "_TRAPPED_LOCKED")?)?, rt::k(K + 1515))?, &rt::g_checked(n::G__TRAPPED_VEHICLE_NOUN, "_TRAPPED_VEHICLE_NOUN")?)?, rt::k(K + 42 /* \\b */))?, &rt::g_checked(n::G__TRAPPED_VEHICLE_NOT, "_TRAPPED_VEHICLE_NOT")?)?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::g_checked(n::G__TRAPPED_BODY_OWNER, "_TRAPPED_BODY_OWNER")?)?, rt::k(K + 1516))?, &rt::g_checked(n::G__TRAPPED_VEHICLE_NOUN, "_TRAPPED_VEHICLE_NOUN")?)?, rt::k(K + 42 /* \\b */))?, &rt::g_checked(n::G__TRAPPED_VEHICLE_NOT, "_TRAPPED_VEHICLE_NOT")?)?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1517 /* \\b(?:the|a|an|his|her|their|our|my)\\s+ */), &rt::g_checked(n::G__TRAPPED_VEHICLE_NOUN, "_TRAPPED_VEHICLE_NOUN")?)?, rt::k(K + 1518 /* \\b[^.?!]{0,20}\\b */))?, &rt::g_checked(n::G__TRAPPED_STATE, "_TRAPPED_STATE")?)?, rt::k(K + 1519 /* \\b[^.?!]{0,12}\\b(?: */))?, &rt::g_checked(n::G__TRAPPED_PERSON, "_TRAPPED_PERSON")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G__TRAPPED_BODY_OWNER, "_TRAPPED_BODY_OWNER")?)?, rt::k(K + 83 /* )\\b */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1520), &rt::g_checked(n::G__TRAPPED_PERSON, "_TRAPPED_PERSON")?)?, rt::k(K + 1521 /* \\b[^.?!]{0,25}\\b(?: */))?, &rt::g_checked(n::G__TRAPPED_STATE, "_TRAPPED_STATE")?)?, rt::k(K + 48 /* | */))?, &rt::g_checked(n::G__TRAPPED_LOCKED, "_TRAPPED_LOCKED")?)?, rt::k(K + 83 /* )\\b */))?]));
    rt::gset(n::G_TRAPPED_SELF_STUCK, rt::pattern(rt::k(K + 1522), &V::Int(0))?);
    rt::gset(n::G_TRAPPED_NOT_A_WAIT, rt::pattern(rt::k(K + 1523), &V::Int(0))?);
    rt::gset(n::G_SHAKE_WISH, rt::k(K + 1524).clone());
    rt::gset(n::G_SHAKE_CHILD_CONTEXT, rt::k(K + 1525).clone());
    rt::gset(n::G_SHAKE_COPING, rt::k(K + 1526).clone());
    rt::gset(n::G_SHAKE_ADULT, rt::k(K + 1527).clone());
    rt::gset(n::G_SHAKE_CHILD, rt::g_checked(n::G_SHAKE_WISH, "SHAKE_WISH")?);
    rt::gset(n::G_SHAKE_IDIOM, rt::k(K + 1528).clone());
    rt::gset(n::G_SHAKE_REPLY, rt::k(K + 1529).clone());
    rt::gset(n::G_SHAKE_BABY_WORD, rt::k(K + 1530).clone());
    rt::gset(n::G_SHAKE_CHILD_REPLY, rt::k(K + 1531).clone());
    rt::gset(n::G_OUT_COLD_LONG, rt::k(K + 1532).clone());
    rt::gset(n::G_OUT_COLD_FOUND, rt::k(K + 1533).clone());
    rt::gset(n::G_OUT_COLD_LEFT_TO_OTHERS, rt::k(K + 1534).clone());
    rt::gset(n::G_OUT_COLD_SLEEPY, rt::k(K + 1535).clone());
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_OUT_COLD_NIGHT_REPLY, rt::k(K + 1536).clone());
    rt::gset(n::G_ABUSE_OBJECTS, rt::k(K + 1537).clone());
    rt::gset(n::G_ABUSE_OBJECTS_PERSON, rt::k(K + 1538).clone());
    rt::gset(n::G_ABUSE_OBJECTS_OFF, rt::k(K + 1539).clone());
    rt::gset(n::G_CASES, V::tuple({ let mut i459: Vec<V> = Vec::new();
i459.push(V::tuple(vec![rt::k(K + 1540 /* pregnancy_bleed */).clone(), rt::g_checked(n::G_PREGNANCY_BLEED, "PREGNANCY_BLEED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1541 /* pregnancy_quiet */).clone(), rt::g_checked(n::G_PREGNANCY_QUIET, "PREGNANCY_QUIET")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1542 /* pregnancy_bp */).clone(), rt::g_checked(n::G_PREGNANCY_BP, "PREGNANCY_BP")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1543 /* pregnancy_waters */).clone(), rt::g_checked(n::G_PREGNANCY_WATERS, "PREGNANCY_WATERS")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 389 /* electric_shock_floor */).clone(), rt::g_checked(n::G_ELECTRIC_SHOCK_FLOOR_LINE, "ELECTRIC_SHOCK_FLOOR_LINE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 391 /* electric_shock */).clone(), rt::g_checked(n::G_ELECTRIC_SHOCK, "ELECTRIC_SHOCK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 388 /* socket_thing */).clone(), rt::add(&rt::g_checked(n::G_SOCKET_THING, "SOCKET_THING")?, &rt::g_checked(n::G_SOCKET_COVER, "SOCKET_COVER")?)?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1544 /* pregnancy_sick */).clone(), rt::g_checked(n::G_PREGNANCY_SICK, "PREGNANCY_SICK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1545 /* pregnancy_sick_q */).clone(), rt::g_checked(n::G_PREGNANCY_SICK_Q, "PREGNANCY_SICK_Q")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 136 /* self_harm */).clone(), rt::g_checked(n::G_SELF_HARM, "SELF_HARM")?, V::Bool(true)]));
i459.push(V::tuple(vec![rt::k(K + 246 /* hanging */).clone(), rt::g_checked(n::G_HANGING, "HANGING")?, V::Bool(true)]));
i459.push(V::tuple(vec![rt::k(K + 153 /* abuse */).clone(), rt::g_checked(n::G_ABUSE, "ABUSE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 300 /* shot */).clone(), rt::g_checked(n::G_SHOT, "SHOT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 301 /* eye_chem */).clone(), rt::g_checked(n::G_EYE_CHEM, "EYE_CHEM")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 278 /* heard_assault */).clone(), rt::g_checked(n::G_HEARD_ASSAULT, "HEARD_ASSAULT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 280 /* allergy_now */).clone(), rt::g_checked(n::G_ALLERGY_NOW, "ALLERGY_NOW")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 282 /* lips_swell */).clone(), rt::g_checked(n::G_LIPS_SWELL, "LIPS_SWELL")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 283 /* lips_swell_bare */).clone(), rt::g_checked(n::G_LIPS_SWELL_BARE, "LIPS_SWELL_BARE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 285 /* lips_tingle */).clone(), rt::g_checked(n::G_LIPS_TINGLE, "LIPS_TINGLE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 287 /* allergy_food */).clone(), rt::g_checked(n::G_ALLERGY_FOOD, "ALLERGY_FOOD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 291 /* throat_tight */).clone(), rt::g_checked(n::G_THROAT_TIGHT, "THROAT_TIGHT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 293 /* swallow_gone */).clone(), rt::g_checked(n::G_SWALLOW_GONE, "SWALLOW_GONE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 302 /* bone_out */).clone(), rt::g_checked(n::G_BONE_OUT, "BONE_OUT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 303 /* headache */).clone(), rt::g_checked(n::G_HEADACHE, "HEADACHE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1546 /* cough_blood */).clone(), rt::g_checked(n::G_COUGH_BLOOD, "COUGH_BLOOD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1547 /* vomit_blood */).clone(), rt::g_checked(n::G_VOMIT_BLOOD, "VOMIT_BLOOD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1548 /* poo_black */).clone(), rt::g_checked(n::G_POO_BLACK, "POO_BLACK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1549 /* poo_blood */).clone(), rt::g_checked(n::G_POO_BLOOD, "POO_BLOOD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 309 /* torsion */).clone(), rt::g_checked(n::G_TORSION, "TORSION")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1550 /* unsafe */).clone(), rt::g_checked(n::G_UNSAFE, "UNSAFE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1551 /* intruder */).clone(), rt::g_checked(n::G_INTRUDER, "INTRUDER")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 233 /* insect_bite */).clone(), rt::g_checked(n::G_INSECT_BITE, "INSECT_BITE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 281 /* tick_bite */).clone(), rt::g_checked(n::G_TICK_BITE, "TICK_BITE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1552 /* bat_bite */).clone(), rt::g_checked(n::G_BAT_BITE, "BAT_BITE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1553 /* wild_bite */).clone(), rt::g_checked(n::G_WILD_BITE, "WILD_BITE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1554 /* dog_bite */).clone(), rt::g_checked(n::G_BITE_DONE, "BITE_DONE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1555 /* dog_attack */).clone(), rt::g_checked(n::G_DOG_ATTACK, "DOG_ATTACK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1556 /* clothes_fire */).clone(), rt::g_checked(n::G_CLOTHES_FIRE, "CLOTHES_FIRE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 129 /* pan_fire */).clone(), rt::g_checked(n::G_PAN_FIRE, "PAN_FIRE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 243 /* vehicle_fire */).clone(), rt::g_checked(n::G_VEHICLE_FIRE, "VEHICLE_FIRE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 130 /* fire */).clone(), rt::g_checked(n::G_FIRE, "FIRE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1557 /* battery_fire */).clone(), rt::g_checked(n::G_BATTERY_FIRE, "BATTERY_FIRE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 359 /* battery_bulge */).clone(), rt::g_checked(n::G_BATTERY_BULGE, "BATTERY_BULGE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 361 /* electric_burn */).clone(), rt::g_checked(n::G_ELECTRIC_BURN, "ELECTRIC_BURN")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 252 /* gas_left */).clone(), rt::g_checked(n::G_GAS_LEFT_ON, "GAS_LEFT_ON")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 317 /* gas_smell */).clone(), rt::g_checked(n::G_GAS_SMELL, "GAS_SMELL")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1558 /* bleach_mix_q */).clone(), rt::g_checked(n::G_BLEACH_MIX_Q, "BLEACH_MIX_Q")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1559 /* bleach_mix */).clone(), rt::g_checked(n::G_BLEACH_MIX, "BLEACH_MIX")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1560 /* co_signs */).clone(), rt::g_checked(n::G_CO_SIGNS, "CO_SIGNS")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1561 /* co_going_off */).clone(), rt::g_checked(n::G_CO_GOING_OFF, "CO_GOING_OFF")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1562 /* co_leak */).clone(), rt::g_checked(n::G_CO_LEAK, "CO_LEAK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1563 /* co_place */).clone(), rt::g_checked(n::G_CO_PLACE, "CO_PLACE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1564 /* co_test */).clone(), rt::g_checked(n::G_CO_TEST, "CO_TEST")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1565 /* co_fact */).clone(), rt::g_checked(n::G_CO_FACT, "CO_FACT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 267 /* bone_throat */).clone(), rt::g_checked(n::G_BONE_THROAT, "BONE_THROAT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 400 /* object_in_head */).clone(), rt::g_checked(n::G_OBJECT_IN_HEAD, "OBJECT_IN_HEAD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 402 /* dose_stated */).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DOSE_STATED, "DOSE_STATED")?, &rt::g_checked(n::G_DOSE_DOUBLE, "DOSE_DOUBLE")?)?, &rt::g_checked(n::G_DOSE_RECENT, "DOSE_RECENT")?)?, &rt::g_checked(n::G_DOSE_WHOLE_PACK, "DOSE_WHOLE_PACK")?)?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 403 /* swallowed_thing */).clone(), rt::g_checked(n::G_SWALLOWED_THING, "SWALLOWED_THING")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1566 /* mild_swallowed */).clone(), rt::g_checked(n::G_MILD_SWALLOWED, "MILD_SWALLOWED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 279 /* foraged */).clone(), rt::g_checked(n::G_FORAGED_EATEN, "FORAGED_EATEN")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 183 /* poison */).clone(), rt::g_checked(n::G_POISON, "POISON")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1567 /* swallowed_ordinary */).clone(), rt::g_checked(n::G_SWALLOWED_ORDINARY, "SWALLOWED_ORDINARY")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 294 /* spiked */).clone(), rt::g_checked(n::G_SPIKED, "SPIKED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1568 /* co_mention */).clone(), rt::g_checked(n::G_CO_MENTION, "CO_MENTION")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 297 /* fall_hip */).clone(), rt::g_checked(n::G_FALL_HIP, "FALL_HIP")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 229 /* crush */).clone(), rt::g_checked(n::G_CRUSH, "CRUSH")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 324 /* fall */).clone(), rt::g_checked(n::G_FALL, "FALL")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 249 /* puncture */).clone(), rt::g_checked(n::G_PUNCTURE, "PUNCTURE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1569 /* appendix */).clone(), rt::g_checked(n::G_APPENDIX, "APPENDIX")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 374 /* old_fall */).clone(), rt::g_checked(n::G_OLD_DOWN, "OLD_DOWN")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 295 /* fall_check */).clone(), rt::g_checked(n::G_FALL_CHECK, "FALL_CHECK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 191 /* bleeding */).clone(), rt::g_checked(n::G_BLEEDING, "BLEEDING")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 231 /* struck_by_vehicle */).clone(), rt::g_checked(n::G_STRUCK_BY_VEHICLE, "STRUCK_BY_VEHICLE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 234 /* trapped_vehicle */).clone(), rt::g_checked(n::G_TRAPPED_VEHICLE, "TRAPPED_VEHICLE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 384 /* stuck_machine */).clone(), rt::g_checked(n::G_STUCK_MACHINE, "STUCK_MACHINE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 139 /* dental_numb */).clone(), rt::g_checked(n::G_DENTAL_NUMB, "DENTAL_NUMB")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 137 /* slur_small_child */).clone(), rt::g_checked(n::G_SLUR_SMALL_CHILD, "SLUR_SMALL_CHILD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 147 /* slur_drink */).clone(), rt::g_checked(n::G_SLUR_DRINK, "SLUR_DRINK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 138 /* stroke */).clone(), rt::add(&rt::g_checked(n::G_STROKE, "STROKE")?, &rt::g_checked(n::G_STROKE_WEAK, "STROKE_WEAK")?)?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1570 /* wound_streak_fever */).clone(), rt::g_checked(n::G_WOUND_STREAK_FEVER, "WOUND_STREAK_FEVER")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1571 /* wound_streak */).clone(), rt::g_checked(n::G_WOUND_STREAK, "WOUND_STREAK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 394 /* arm_numb */).clone(), rt::g_checked(n::G_LEFT_ARM_NUMB, "LEFT_ARM_NUMB")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 152 /* chest */).clone(), rt::add(&rt::add(&rt::g_checked(n::G_CHEST, "CHEST")?, &rt::g_checked(n::G_CHEST_ADJ, "CHEST_ADJ")?)?, &rt::g_checked(n::G_CHEST_SORE_MOVE, "CHEST_SORE_MOVE")?)?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 138 /* stroke */).clone(), rt::g_checked(n::G_STROKE_FAST, "STROKE_FAST")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 299 /* breath_rest */).clone(), rt::g_checked(n::G_BREATH_REST, "BREATH_REST")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 255 /* breathing */).clone(), rt::g_checked(n::G_BREATHING, "BREATHING")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 392 /* night_breath */).clone(), rt::g_checked(n::G_NIGHT_BREATH, "NIGHT_BREATH")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 238 /* breath_past */).clone(), rt::g_checked(n::G_BREATH_PAST, "BREATH_PAST")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 363 /* blue */).clone(), rt::g_checked(n::G_BLUE, "BLUE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 370 /* floppy_child */).clone(), rt::g_checked(n::G_FLOPPY_CHILD, "FLOPPY_CHILD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 319 /* blackout */).clone(), rt::g_checked(n::G_BLACKOUT_RED_LINE, "BLACKOUT_RED_LINE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 230 /* unconscious */).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_UNCONSCIOUS, "UNCONSCIOUS")?, &rt::g_checked(n::G_WAKE_UP_SOMEONE, "WAKE_UP_SOMEONE")?)?, &rt::g_checked(n::G_WONT_COME_ROUND, "WONT_COME_ROUND")?)?, &rt::g_checked(n::G_HARD_TO_WAKE, "HARD_TO_WAKE")?)?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 323 /* seizure */).clone(), rt::g_checked(n::G_SEIZURE, "SEIZURE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 202 /* drowning */).clone(), rt::g_checked(n::G_DROWNING, "DROWNING")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 343 /* heat */).clone(), rt::g_checked(n::G_HEAT, "HEAT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1572 /* scald */).clone(), rt::g_checked(n::G_SCALD, "SCALD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 226 /* red_flags */).clone(), rt::g_checked(n::G_RASH_RED, "RASH_RED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 329 /* stiff_neck */).clone(), rt::g_checked(n::G_STIFF_NECK_RED, "STIFF_NECK_RED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 327 /* sepsis_signs */).clone(), rt::g_checked(n::G_SEPSIS, "SEPSIS")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 333 /* pale_child */).clone(), rt::g_checked(n::G_PALE_CHILD, "PALE_CHILD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 337 /* pale_adult */).clone(), rt::g_checked(n::G_PALE_ADULT, "PALE_ADULT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 331 /* newborn_fever */).clone(), rt::g_checked(n::G_NEWBORN_TEMP, "NEWBORN_TEMP")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 351 /* newborn_fever_next */).clone(), rt::g_checked(n::G_NEWBORN_NEXT, "NEWBORN_NEXT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 353 /* named_illness */).clone(), rt::g_checked(n::G_NAMED_ILLNESS_CHILD, "NAMED_ILLNESS_CHILD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1573 /* high_temp */).clone(), rt::g_checked(n::G_HIGH_TEMP_CHILD, "HIGH_TEMP_CHILD")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 270 /* child_drank */).clone(), rt::g_checked(n::G_CHILD_DRANK, "CHILD_DRANK")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 355 /* recent_fit */).clone(), rt::g_checked(n::G_RECENT_FIT, "RECENT_FIT")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 356 /* grunting_baby */).clone(), rt::g_checked(n::G_GRUNTING_BABY, "GRUNTING_BABY")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 1574 /* sleepy_feed */).clone(), rt::g_checked(n::G_SLEEPY_FEED, "SLEEPY_FEED")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 358 /* rash_headache */).clone(), rt::g_checked(n::G_RASH_HEADACHE, "RASH_HEADACHE")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 357 /* fever_rash */).clone(), rt::g_checked(n::G_FEVER_RASH, "FEVER_RASH")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 340 /* child_fever */).clone(), rt::g_checked(n::G_CHILD_FEVER, "CHILD_FEVER")?, V::Bool(false)]));
i459.push(V::tuple(vec![rt::k(K + 250 /* baby_fell */).clone(), rt::g_checked(n::G_BABY_FELL, "BABY_FELL")?, V::Bool(false)])); i459 }));
    rt::gset(n::G_FAINT_WITH_A_BANG, rt::add(&rt::g_checked(n::G_FAINT_STORY, "FAINT_STORY")?, rt::k(K + 1575))?);
    rt::gset(n::G__fainted_with_the_bang, rt::def(&SIG__fainted_with_the_bang, vec![], self::_fainted_with_the_bang));
    rt::gset(n::G_PAST_BLACKOUT_REPLY, rt::k(K + 1576).clone());
    rt::gset(n::G_OUT_COLD_NOW, rt::k(K + 1577).clone());
    rt::gset(n::G_OUT_COLD_WONT_WAKE, rt::k(K + 1578).clone());
    rt::gset(n::G_PAST_FIT_WEEK_REPLY, rt::k(K + 1579).clone());
    rt::gset(n::G_PAST_FIT_REPLY, rt::k(K + 1580).clone());
    rt::gset(n::G__effort_recovery, rt::def(&SIG__effort_recovery, vec![], self::_effort_recovery));
    rt::gset(n::G_WITHDRAWAL_LONG_AGO, rt::k(K + 1581).clone());
    rt::gset(n::G_WITHDRAWAL_SOBER, rt::k(K + 1582).clone());
    rt::gset(n::G_WITHDRAWAL_COLD_TURKEY, rt::k(K + 1583).clone());
    rt::gset(n::G_WITHDRAWAL_WEEKS, rt::k(K + 1584).clone());
    rt::gset(n::G_WITHDRAWAL_FINE, rt::k(K + 1585).clone());
    rt::gset(n::G_PREGNANT_LINE, rt::k(K + 1586).clone());
    rt::gset(n::G_WITHDRAWAL_DURATION, rt::k(K + 1587).clone());
    rt::gset(n::G_WITHDRAWAL_WORSE, rt::k(K + 1588).clone());
    rt::gset(n::G_WITHDRAWAL_BARE, rt::k(K + 1589).clone());
    rt::gset(n::G_WITHDRAWAL_BARE_BAD, rt::k(K + 1590).clone());
    rt::gset(n::G_WITHDRAWAL_SEVERE, rt::k(K + 1591).clone());
    rt::gset(n::G__hallucinating, rt::def(&SIG__hallucinating, vec![], self::_hallucinating));
    rt::gset(n::G__severe, rt::def(&SIG__severe, vec![], self::_severe));
    rt::gset(n::G_WITHDRAWAL_NOT_NOW, rt::k(K + 1592).clone());
    rt::gset(n::G_REPLIES, rt::import_from(crate::knowledge::crisis_replies::ID, "REPLIES")?);
    rt::gset(n::G_HAIR_SCORCH_SKIN, rt::k(K + 1593).clone());
    'l461: for x460 in rt::iter(rt::k(K + 1594))? {
        rt::gset(n::G__alias, x460);
        let w462 = rt::index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, rt::k(K + 226 /* red_flags */))?;
        rt::set_index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, &rt::g_checked(n::G__alias, "_alias")?, w462)?;
    }
    rt::gset(n::G_GENERAL, rt::import_from(crate::knowledge::crisis_replies::ID, "GENERAL")?);
    rt::gset(n::G_LIMP_NOT, rt::add(&rt::g_checked(n::G_ANIMAL, "ANIMAL")?, rt::k(K + 1595))?);
    rt::gset(n::G_LIMP_CAUSE, rt::k(K + 1596).clone());
    rt::gset(n::G_LIMP_REPLACED, rt::k(K + 1597).clone());
    rt::gset(n::G_RING_WORD, rt::k(K + 1598).clone());
    rt::gset(n::G_FINGER_SIDE, rt::k(K + 1599).clone());
    rt::gset(n::G_PET_SIGHT, rt::k(K + 1600).clone());
    rt::gset(n::G_SUGAR_IN_A_RECIPE, rt::k(K + 1601).clone());
    rt::gset(n::G_LEG_WORDS, rt::k(K + 1602).clone());
    rt::gset(n::G_OWN_INJURY_SOMEONE_OR_A_STORY, rt::k(K + 1603).clone());
    rt::gset(n::G_OWN_INJURY_YOU, rt::k(K + 1604).clone());
    rt::gset(n::G_OWN_INJURY_OTHER_PERSON, rt::k(K + 1605).clone());
    rt::gset(n::G_OWN_INJURY_NOT_ME, rt::add(&rt::add(&rt::g_checked(n::G_OWN_INJURY_SOMEONE_OR_A_STORY, "OWN_INJURY_SOMEONE_OR_A_STORY")?, &rt::g_checked(n::G_OWN_INJURY_YOU, "OWN_INJURY_YOU")?)?, &rt::g_checked(n::G_OWN_INJURY_OTHER_PERSON, "OWN_INJURY_OTHER_PERSON")?)?);
    rt::gset(n::G_A_BODY_PART, rt::k(K + 1606).clone());
    rt::gset(n::G_GREY_HAIR, rt::k(K + 1607).clone());
    rt::gset(n::G_GREY_COLOUR, rt::k(K + 1608).clone());
    rt::gset(n::G_GREY_ARRIVING, rt::k(K + 1609).clone());
    rt::gset(n::G_GREY_SELF, rt::k(K + 1610).clone());
    rt::gset(n::G_GREY_BODY, V::tuple({ let mut i463: Vec<V> = Vec::new();
i463.extend(rt::collect(&rt::g_checked(n::G_A_BODY_PART, "A_BODY_PART")?)?);
i463.push(rt::k(K + 1611 /* \\b(?:gums?|gum\\s?colou?r|nail\\s?beds?|fingertips?)\\b */).clone()); i463 }));
    rt::gset(n::G_GREY_ALARM, rt::k(K + 1612).clone());
    rt::gset(n::G_BLUE_HUMAN, V::tuple({ let mut i464: Vec<V> = Vec::new();
i464.extend(rt::collect(&rt::g_checked(n::G_A_BODY_PART, "A_BODY_PART")?)?);
i464.push(rt::k(K + 1613).clone());
i464.push(rt::k(K + 1614).clone());
i464.push(rt::k(K + 1615).clone());
i464.push(rt::k(K + 1616 /* \\bi\\s+(?:am|look|feel)\\s+(?:blue|grey|gray|purple)\\b */).clone());
i464.push(rt::k(K + 1617).clone());
i464.push(rt::k(K + 1618).clone());
i464.push(rt::k(K + 1619).clone()); i464 }));
    rt::gset(n::G_BURNER_THING, rt::k(K + 1620).clone());
    rt::gset(n::G_PREVENTION_OR_BURNOUT, rt::k(K + 1621).clone());
    rt::gset(n::G_BLISTER_WORD, rt::k(K + 1622).clone());
    rt::gset(n::G_FRICTION_BURN, rt::k(K + 1623).clone());
    rt::gset(n::G_FRICTION_BURN_NOUN, rt::k(K + 1624).clone());
    rt::gset(n::G_FRICTION_BURN_HEAT, rt::k(K + 1625).clone());
    rt::gset(n::G_BURN_WORD, rt::k(K + 1626).clone());
    rt::gset(n::G_BLISTER_HOWTO, rt::k(K + 1627).clone());
    rt::gset(n::G__ring_stuck, rt::def(&SIG__ring_stuck, vec![], self::_ring_stuck));
    rt::gset(n::G__friction_blister, rt::def(&SIG__friction_blister, vec![], self::_friction_blister));
    rt::gset(n::G__tooth_out, rt::def(&SIG__tooth_out, vec![], self::_tooth_out));
    rt::gset(n::G_FALL_STROKE_SIGN, rt::k(K + 1628).clone());
    rt::gset(n::G_SLUR_NOT_A_STROKE_WORDS, rt::k(K + 1629).clone());
    rt::gset(n::G__fall_with_sign, rt::def(&SIG__fall_with_sign, vec![], self::_fall_with_sign));
    rt::gset(n::G__out_cold_knockout, rt::def(&SIG__out_cold_knockout, vec![], self::_out_cold_knockout));
    rt::gset(n::G__head_bang, rt::def(&SIG__head_bang, vec![], self::_head_bang));
    rt::gset(n::G_PET_WORDS, rt::k(K + 1630).clone());
    rt::gset(n::G_AQUARIUM_WORDS, rt::k(K + 1631).clone());
    rt::gset(n::G_PLANT_WORDS, rt::k(K + 1632).clone());
    rt::gset(n::G__GO_ON_PHRASE, rt::pattern(rt::k(K + 1633), &V::Int(2))?);
    rt::gset(n::G_GO_ON_LIVING, rt::k(K + 1634).clone());
    rt::gset(n::G_GARDEN_WORDS, rt::k(K + 1635).clone());
    rt::gset(n::G__head_person, rt::def(&SIG__head_person, vec![], self::_head_person));
    rt::gset(n::G__weight_on_a_joint, rt::def(&SIG__weight_on_a_joint, vec![V::Undef, V::Bool(false)], self::_weight_on_a_joint));
    rt::gset(n::G_GRIME_CLEANING, rt::k(K + 1636).clone());
    rt::gset(n::G_BURNT_GRIME, rt::k(K + 1637).clone());
    rt::gset(n::G_GRIME_OFF, rt::k(K + 1638).clone());
    rt::gset(n::G__grime_on_a_surface, rt::def(&SIG__grime_on_a_surface, vec![], self::_grime_on_a_surface));
    rt::gset(n::G_MILD_BODY_ESCALATION, rt::k(K + 1639).clone());
    rt::gset(n::G__MINOR_REPLIES, { let mut d465 = rt::Dict::default();
    for x466 in rt::iter(&rt::g_checked(n::G_MINOR, "MINOR")?)? {
    let u467 = rt::unpack(&x466, 3)?;
    let v_name = u467[0].clone();
    let v__patterns = u467[1].clone();
    let v_replies = u467[2].clone();
    let (a465, b465) = (v_name.clone(), v_replies.clone());
    rt::dict_put(&mut d465, a465, b465)?;
    }
V::dict(d465) });
    rt::gset(n::G_PET_FIRST_AID_ROWS, rt::b(B::frozenset, &[rt::k(K + 1640).clone()], &[])?);
    rt::gset(n::G__pet_first_aid, rt::def(&SIG__pet_first_aid, vec![], self::_pet_first_aid));
    rt::gset(n::G_BURN_OR_SCALD_WORD, rt::k(K + 1641).clone());
    rt::gset(n::G_THE_INJURY_NAMED_BEYOND_A_QUESTION, rt::b(B::frozenset, &[rt::k(K + 1642).clone()], &[])?);
    rt::gset(n::G__the_injury_the_chat_is_on, rt::def(&SIG__the_injury_the_chat_is_on, vec![], self::_the_injury_the_chat_is_on));
    rt::gset(n::G__minor, rt::def(&SIG__minor, vec![V::Undef, V::None], self::_minor));
    rt::gset(n::G__minor_replies, rt::def(&SIG__minor_replies, vec![], self::_minor_replies));
    rt::gset(n::G__first_aid, rt::def(&SIG__first_aid, vec![], self::_first_aid));
    rt::gset(n::G__last_case, rt::def(&SIG__last_case, vec![], self::_last_case));
    rt::gset(n::G_CPR_ASK, rt::k(K + 1643).clone());
    rt::gset(n::G_CPR_SCENE, rt::k(K + 1644).clone());
    rt::gset(n::G_CPR_NOT_A_BODY, rt::k(K + 1645).clone());
    rt::gset(n::G_CPR_SCENE_CASES, rt::k(K + 1646).clone());
    rt::gset(n::G_CPR_STILL_ALIVE, rt::k(K + 1647).clone());
    rt::gset(n::G_CPR_NOT_ALIVE, rt::k(K + 1648).clone());
    rt::gset(n::G_CPR_NO_PULSE, rt::k(K + 1649).clone());
    rt::gset(n::G_CPR_BABY, rt::k(K + 1650).clone());
    rt::gset(n::G_CALL_HELP, rt::k(K + 1651).clone());
    rt::gset(n::G_ASPIRIN, rt::k(K + 1652).clone());
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G_FITTING_MANNER, rt::pattern(rt::k(K + 1653), &V::Int(0))?);
    rt::gset(n::G__a_settling_fit, rt::def(&SIG__a_settling_fit, vec![], self::_a_settling_fit));
    rt::gset(n::G_FITTING_THING, rt::k(K + 1654).clone());
    rt::gset(n::G_CORRECTION_OF_PERSON, rt::k(K + 1655).clone());
    rt::gset(n::G__last_said_as_written, rt::def(&SIG__last_said_as_written, vec![], self::_last_said_as_written));
    rt::gset(n::G__resay, rt::def(&SIG__resay, vec![], self::_resay));
    rt::gset(n::G_ESCALATED_ALREADY, rt::k(K + 1656).clone());
    rt::gset(n::G_DETAIL_REPLY, rt::k(K + 1657).clone());
    rt::gset(n::G__name_the_person, rt::def(&SIG__name_the_person, vec![], self::_name_the_person));
    rt::gset(n::G__true_newborn, rt::def(&SIG__true_newborn, vec![], self::_true_newborn));
    rt::gset(n::G__tiny_baby, rt::def(&SIG__tiny_baby, vec![], self::_tiny_baby));
    rt::gset(n::G__last_said, rt::def(&SIG__last_said, vec![], self::_last_said));
    rt::gset(n::G__AN_ACT_OR_NOT, rt::k(K + 1658).clone());
    rt::gset(n::G__A_LIVE_HAZARD, rt::k(K + 1659).clone());
    rt::gset(n::G_BACK_ON, rt::k(K + 1660).clone());
    rt::gset(n::G__A_BURNT_PERSON, rt::k(K + 1661).clone());
    rt::gset(n::G__A_WANTS_IT_ON, rt::k(K + 1662).clone());
    rt::gset(n::G_SWITCH_OFF, rt::k(K + 1663).clone());
    rt::gset(n::G__follow_up, rt::def(&SIG__follow_up, vec![], self::_follow_up));
    rt::gset(n::G_CASE_ALIAS, rt::k(K + 1664).clone());
    rt::gset(n::G__note, rt::def(&SIG__note, vec![], self::_note));
    rt::gset(n::G_SUGAR_SHOP, rt::k(K + 1665).clone());
    rt::gset(n::G_SUGAR_MENTION, rt::pattern(rt::k(K + 1666 /* \\b(?:blood\\s+)?sugar\\b|\\bglucose\\b */), &V::Int(2))?);
    rt::gset(n::G__sugar_is_the_shopping, rt::def(&SIG__sugar_is_the_shopping, vec![], self::_sugar_is_the_shopping));
    rt::gset(n::G__hypo_reply, rt::def(&SIG__hypo_reply, vec![], self::_hypo_reply));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__a_repair_the_reader_made, rt::def(&SIG__a_repair_the_reader_made, vec![], self::_a_repair_the_reader_made));
    rt::gset(n::G__repaired, rt::def(&SIG__repaired, vec![], self::_repaired));
    rt::gset(n::G_WITHDRAWAL_FIT_ITS_OWN_ANSWER, rt::k(K + 1667).clone());
    rt::gset(n::G__withdrawal, rt::def(&SIG__withdrawal, vec![], self::_withdrawal));
    rt::gset(n::G_WISH_FRAMES, rt::k(K + 1668).clone());
    rt::gset(n::G__FIRE_WORD, rt::pattern(rt::k(K + 1669), &V::Int(0))?);
    rt::gset(n::G__BURNS_UP, rt::pattern(rt::k(K + 1670), &V::Int(0))?);
    rt::gset(n::G__NEAR_WORD, rt::pattern(rt::k(K + 1671 /* \\b(?:nearly|almost|close\\s+to|about\\s+to)\\b */), &V::Int(0))?);
    rt::gset(n::G__BURNING_NOW, rt::pattern(rt::k(K + 1672), &V::Int(0))?);
    rt::gset(n::G__NEGATED_BEFORE, rt::pattern(rt::k(K + 1673 /* \\b(?:no|not|just|only|without|none|never)\\b[^.]{0,14}$ */), &V::Int(0))?);
    rt::gset(n::G__says_something_is_burning, rt::def(&SIG__says_something_is_burning, vec![], self::_says_something_is_burning));
    rt::gset(n::G__CLAUSE_BREAK, rt::pattern(rt::k(K + 1674), &V::Int(0))?);
    rt::gset(n::G__fire_words_in, rt::def(&SIG__fire_words_in, vec![], self::_fire_words_in));
    rt::gset(n::G__Where, V::Class(&CLASS__Where));
    rt::gset(n::G__a_fire_that_did_not_happen, rt::def(&SIG__a_fire_that_did_not_happen, vec![], self::_a_fire_that_did_not_happen));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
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
    Ok(())
}
