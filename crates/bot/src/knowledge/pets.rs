//! Generated from `bot/knowledge/pets.py` by tools/py2rs.py.
//!
//! Pets: dogs, cats, fish and small animals, in everyday plain advice.
//!
//! The answers lane owns this domain. One Entry per question people really ask, keyed by
//! the animal and the problem, and where something could be serious it says when to ring
//! a vet rather than guess.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 241;
const K: u32 = 40666;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19784;
    pub const G_PRESENT_ASK: u32 = 19785;
    pub const G_about_them: u32 = 19786;
    pub const G_a_weight: u32 = 19787;
    pub const G_entry: u32 = 19788;
    pub const G_not_keeping_an_eye_on_it: u32 = 19789;
    pub const G_ANSWERS: u32 = 19790;
    pub const G_DOG_BREEDS: u32 = 19791;
    pub const G_CAT_BREEDS: u32 = 19792;
    pub const G_ANIMAL_NOUNS: u32 = 19793;
    pub const G__THE_CLAW_ANIMALS: u32 = 19794;
    pub const G__an_animal_did_it: u32 = 19795;
    pub const G__NEW_ANIMAL_REACTION: u32 = 19796;
    pub const G__CAT_WARNING: u32 = 19797;
    pub const G__AGE_WORDS: u32 = 19798;
    pub const G__AGE_PATTERN: u32 = 19799;
    pub const G__DOG_SENIOR_YEARS: u32 = 19800;
    pub const G__dog_age_years: u32 = 19801;
    pub const G__DOG_STIFF: u32 = 19802;
    pub const G__FISHING_SPORT: u32 = 19803;
    pub const G__FISH_CARE: u32 = 19804;
    pub const G__fish_not_the_sport: u32 = 19805;
    pub const G__dog_not_young: u32 = 19806;
    pub const G__A_MEDICINE_WORD: u32 = 19807;
    pub const G__A_WARNING_WORD: u32 = 19808;
    pub const G__A_HELD_WORD: u32 = 19809;
    pub const G__a_medicine_line: u32 = 19810;
    pub const G__HANDLING_WARNING: u32 = 19811;
    pub const G__HANDLING_WORD: u32 = 19812;
    pub const G__a_handling_growl_line: u32 = 19813;
    pub const G__a_guarding_line: u32 = 19814;
    pub const G__A_TEETH_SHOW: u32 = 19815;
    pub const G__A_LITTLE_ONE: u32 = 19816;
    pub const G__HANDS_OR_PLAY: u32 = 19817;
    pub const G__a_warning_sound_said: u32 = 19818;
    pub const G__cat_biting: u32 = 19819;
    pub const G__A_CREATURE: u32 = 19820;
    pub const G__an_eaten_creature: u32 = 19821;
    pub const G__A_FUNGUS: u32 = 19822;
    pub const G__A_FUNGUS_HAS_GONE_DOWN: u32 = 19823;
    pub const G__an_eaten_fungus: u32 = 19824;
    pub const G__PREGNANT_SELF: u32 = 19825;
    pub const G__cat_and_baby: u32 = 19826;
    pub const G_NEUTER_WHY: u32 = 19827;
    pub const G_NEUTER_AGAINST: u32 = 19828;
    pub const G_NEUTER_AGAINST_RABBIT: u32 = 19829;
    pub const G_NEUTER_NOT_WRITTEN_FOR: u32 = 19830;
    pub const G_NEUTER_SAYS_NOT: u32 = 19831;
    pub const G__neuter_why: u32 = 19832;
    pub const G_NEUTER_WHY_WORDS: u32 = 19833;
    pub const G__WEIGHING_UP: u32 = 19834;
    pub const G__FOR_THE_CAT: u32 = 19835;
    pub const G__TWO_OF_THEM: u32 = 19836;
    pub const G__kitten_kit: u32 = 19837;
    pub const G__SMALL_PET_KIT: u32 = 19838;
    pub const G__BUYING_FOR: u32 = 19839;
    pub const G__the_buying_shape: u32 = 19840;
    pub const G__GUINEA_PIG_RE: u32 = 19841;
    pub const G__RABBIT_RE: u32 = 19842;
    pub const G__HAMSTER_RE: u32 = 19843;
    pub const G__PET_NAMES: u32 = 19844;
    pub const G__the_pet_named: u32 = 19845;
    pub const G__the_small_pet: u32 = 19846;
    pub const G__CLEANING_ASK: u32 = 19847;
    pub const G__PET_CLEANING: u32 = 19848;
    pub const G__PET_SETUP: u32 = 19849;
    pub const G__small_pet_setup: u32 = 19850;
    pub const G__the_hamster_basics: u32 = 19851;
    pub const G__PET_CHECKUP: u32 = 19852;
    pub const G__the_pet_checkup: u32 = 19853;
    pub const G__PET_LITTER: u32 = 19854;
    pub const G__the_litter_routine: u32 = 19855;
    pub const G_GUMS_COLOUR: u32 = 19856;
    pub const G_GUMS_FINE: u32 = 19857;
    pub const G_GUMS_ASKING: u32 = 19858;
    pub const G_GUMS_CHANGED: u32 = 19859;
    pub const G_GUMS_BAD: u32 = 19860;
    pub const G_GUMS_RED: u32 = 19861;
    pub const G__pet_mouth: u32 = 19862;
    pub const G_ILL: u32 = 19863;
    pub const G_SICK_OR_HURT: u32 = 19864;
    pub const G_PET_OFF_MEAL: u32 = 19865;
    pub const G_PET: u32 = 19866;
    pub const G_SWITCH_WORDS: u32 = 19867;
    pub const G__a_switch_to_adult_food: u32 = 19868;
    pub const G_FEED_ASK: u32 = 19869;
    pub const G_SICK_NOW: u32 = 19870;
    pub const G_DOG_WORD: u32 = 19871;
    pub const G_NOT_DOG: u32 = 19872;
    pub const G_the_dog_feed_follow_up: u32 = 19873;
    pub const G__dog_feed: u32 = 19874;
    pub const G_SLIP_WORDS: u32 = 19875;
    pub const G_TIGHT_WORDS: u32 = 19876;
    pub const G_PULL_WORDS: u32 = 19877;
    pub const G_WARY_ONE: u32 = 19878;
    pub const G_WARY_MANY: u32 = 19879;
    pub const G__with_cause: u32 = 19880;
    pub const G__barking: u32 = 19881;
    pub const G__scared_of: u32 = 19882;
    pub const G__scared_of_plan: u32 = 19883;
    pub const G__dog_night: u32 = 19884;
    pub const G__LEAD_SUBJECTS: u32 = 19885;
    pub const G__LEAD_PHRASES: u32 = 19886;
    pub const G__on_a_lead: u32 = 19887;
    pub const G__dog_pulling: u32 = 19888;
    pub const G__WHERE_IT_LANDED: u32 = 19889;
    pub const G__litter_reply: u32 = 19890;
    pub const G_LITTER_REPLY: u32 = 19891;
    pub const G__BLOCKED: u32 = 19892;
    pub const G__TRYING: u32 = 19893;
    pub const G__LITTLE: u32 = 19894;
    pub const G__SPRAY: u32 = 19895;
    pub const G__BLOOD: u32 = 19896;
    pub const G__cat_urine: u32 = 19897;
    pub const G_NO_INFECTION_TEXT: u32 = 19898;
    pub const G__A_CLEAR_RESULT: u32 = 19899;
    pub const G__A_CAT_NAMED: u32 = 19900;
    pub const G__after_a_clear_urine_result: u32 = 19901;
    pub const G_LITTER_FINE: u32 = 19902;
    pub const G__PET_DAIRY_MILK: u32 = 19903;
    pub const G__pet_dairy: u32 = 19904;
    pub const G_PLAIN_FISH: u32 = 19905;
    pub const G_SAFE_FOODS: u32 = 19906;
    pub const G_CAUTION_FOODS: u32 = 19907;
    pub const G_PET_ANIMAL_ASK: u32 = 19908;
    pub const G_CHOCOLATE_FOODS: u32 = 19909;
    pub const G_RAISIN_FOODS: u32 = 19910;
    pub const G_CAN_EAT_ASK: u32 = 19911;
    pub const G__pet_tummy: u32 = 19912;
    pub const G_SMALL_PET_FOODS: u32 = 19913;
    pub const G_SMALL_PET_DIET: u32 = 19914;
    pub const G_SMALL_PET_ASK: u32 = 19915;
    pub const G__small_pet_kind: u32 = 19916;
    pub const G__small_pet_food: u32 = 19917;
    pub const G__pet_words: u32 = 19918;
    pub const G__IS_PANTING: u32 = 19919;
    pub const G__BREATHING_ITSELF: u32 = 19920;
    pub const G__breathing_fast: u32 = 19921;
    pub const G_OTHER_PETS: u32 = 19922;
    pub const G_ANIMALS_ILL: u32 = 19923;
    pub const G__other_pet: u32 = 19924;
    pub const G__pet_wound: u32 = 19925;
    pub const G__NEUTER_ALREADY_DONE: u32 = 19926;
    pub const G__NEUTER_NOT_DONE: u32 = 19927;
    pub const G__NEUTER_STILL_ASKED: u32 = 19928;
    pub const G__NEUTER_THE_DAY_OR_AFTER: u32 = 19929;
    pub const G__NEUTER_HOW_TO_TELL: u32 = 19930;
    pub const G__NEUTER_BEHAVIOUR: u32 = 19931;
    pub const G__NEUTER_NOT_YET: u32 = 19932;
    pub const G__NEUTER_ALSO_ABOUT: u32 = 19933;
    pub const G__the_neuter_is_done: u32 = 19934;
    pub const G__the_sex_words: u32 = 19935;
    pub const G__the_neuter_sex: u32 = 19936;
    pub const G__the_neuter_is_done_reply: u32 = 19937;
    pub const G__pet_neuter: u32 = 19938;
    pub const G_DOG_PAW_LICK_REPLY: u32 = 19939;
    pub const G_CAT_PAW_LICK_REPLY: u32 = 19940;
    pub const G__paw_licking: u32 = 19941;
    pub const G__bone_hazard: u32 = 19942;
    pub const G__raw_meat: u32 = 19943;
    pub const G__grapes: u32 = 19944;
    pub const G__can_pet_eat: u32 = 19945;
    pub const G__OTHER_PETS_DINNER: u32 = 19946;
    pub const G__DINNER_TAKEN: u32 = 19947;
    pub const G__DINNER_STOPPED: u32 = 19948;
    pub const G__DINNER_ASKED_OR_REFUSED: u32 = 19949;
    pub const G__A_PERSON_DID_IT: u32 = 19950;
    pub const G__THE_ANIMAL_IS_ILL: u32 = 19951;
    pub const G__one_pets_dinner: u32 = 19952;
    pub const G_ABOUT_A_DEATH: u32 = 19953;
    pub const G__rabbit_weather: u32 = 19954;
    pub const G__NOISY_THINGS: u32 = 19955;
    pub const G__FEAR_WORDS: u32 = 19956;
    pub const G__noise_fear: u32 = 19957;
    pub const G_PET_NAMED: u32 = 19958;
    pub const G_PERSON_NAMED: u32 = 19959;
    pub const G__pet_in_the_talk: u32 = 19960;
    pub const G__ANIMAL_IN_A_TURN: u32 = 19961;
    pub const G__ONE_ANIMAL: u32 = 19962;
    pub const G__FOOD_OR_DRINK: u32 = 19963;
    pub const G__PERSON_IN_A_TURN: u32 = 19964;
    pub const G_the_animal_follow_up_line: u32 = 19965;
    pub const G__pet_drink_more: u32 = 19966;
    pub const G__pet_salt_water: u32 = 19967;
    pub const G_SMALL_PETS: u32 = 19968;
    pub const G__pet_not_drinking: u32 = 19969;
    pub const G__pet_thirst: u32 = 19970;
    pub const G__pet_limp: u32 = 19971;
    pub const G__SMALL_PET_NAMED: u32 = 19972;
    pub const G__A_RABBIT_SAID: u32 = 19973;
    pub const G__A_GUINEA_SAID: u32 = 19974;
    pub const G__A_RODENT_SAID: u32 = 19975;
    pub const G__A_FERRET_SAID: u32 = 19976;
    pub const G__A_RODENT_OR_GUINEA: u32 = 19977;
    pub const G__small_pet_handling: u32 = 19978;
    pub const G__A_HOW_TO_HOLD: u32 = 19979;
    pub const G__A_WONT_BE_HELD: u32 = 19980;
    pub const G__A_HURT_OR_FRIGHT: u32 = 19981;
    pub const G__a_plain_hold_is_the_rodents_card: u32 = 19982;
    pub const G__PERSON_WORDS: u32 = 19983;
    pub const G__NEIGHBOUR_DOG: u32 = 19984;
    pub const G_ANIMALS_MALE: u32 = 19985;
    pub const G_ANIMALS_FEMALE: u32 = 19986;
    pub const G_PET_WOUND: u32 = 19987;
    pub const G_PET_WOUND_REPLY: u32 = 19988;
    pub const G__PET_LIFESPAN: u32 = 19989;
    pub const G__BIRD_ALSO_MEAT: u32 = 19990;
    pub const G__LIFE_SAID: u32 = 19991;
    pub const G__bird_lifespan: u32 = 19992;
    pub const G__LIFESPAN_ASK: u32 = 19993;
    pub const G__LIFESPAN_AVOID: u32 = 19994;
    pub const G__LIFESPAN_UNKNOWN: u32 = 19995;
    pub const G__not_a_weight_of_food: u32 = 19996;
    pub const G__lifespan_entries: u32 = 19997;
    pub const G__NAME_ASK: u32 = 19998;
    pub const G__CALLED_NAME: u32 = 19999;
    pub const G__A_SEASON_WORD: u32 = 20000;
    pub const G__CALLED_NOT_A_NAME: u32 = 20001;
    pub const G__DOG_RECALL_REPLY: u32 = 20002;
    pub const G__CALLED_NOT_A_NAME_AT_HOME: u32 = 20003;
    pub const G__not_a_named_cat: u32 = 20004;
    pub const G__A_CAT_IN_THE_LINE: u32 = 20005;
    pub const G__a_cat_in_the_line: u32 = 20006;
    pub const G__A_NEWBORN_WORD: u32 = 20007;
    pub const G__A_CARE_PHRASE: u32 = 20008;
    pub const G__a_litter_is_what_is_asked_about: u32 = 20009;
    pub const G__LOSS_SAID: u32 = 20010;
    pub const G__PUT_TO_SLEEP: u32 = 20011;
    pub const G_LOSS_REPLY: u32 = 20012;
    pub const G__DEAD_NOT_THE_PET: u32 = 20013;
    pub const G__PET_ATE_OR_ILL: u32 = 20014;
    pub const G__THE_PET_IS_DYING: u32 = 20015;
    pub const G_PREY_DEATH_REPLY: u32 = 20016;
    pub const G__pet_loss: u32 = 20017;
    pub const G__PREY_NAMED: u32 = 20018;
    pub const G__BRINGING_IT_IN: u32 = 20019;
    pub const G__A_BARE_DEATH: u32 = 20020;
    pub const G__THE_ANIMAL_IS_NAMED: u32 = 20021;
    pub const G__A_REPEATED_DEATH: u32 = 20022;
    pub const G__AN_ANIMAL_OF_THEIRS: u32 = 20023;
    pub const G__the_line_above: u32 = 20024;
    pub const G__a_death_the_line_does_not_name: u32 = 20025;
    pub const G__dog_recall: u32 = 20026;
    pub const G__a_name_is_being_given: u32 = 20027;
    pub const G_CAT_AND_CHILDREN: u32 = 20028;
    pub const G__CHILD_WORRY: u32 = 20029;
    pub const G__cat_and_children: u32 = 20030;
    pub const G_PET_COST_RESCUE: u32 = 20031;
    pub const G_PET_COST_BREEDER: u32 = 20032;
    pub const G_PET_COST_KITTEN: u32 = 20033;
    pub const G_PET_COST_RESCUE_LINE: u32 = 20034;
    pub const G_PET_COST_BREEDER_LINE: u32 = 20035;
    pub const G_PET_COST_KITTEN_LINE: u32 = 20036;
    pub const G_PET_COST_PUPPY_LINE: u32 = 20037;
    pub const G_PET_COST_DOG: u32 = 20038;
    pub const G_PET_COST_ONE_OR_OTHER: u32 = 20039;
    pub const G_PET_COST_COMPARE_LINE: u32 = 20040;
    pub const G_SMALL_PET_RABBIT: u32 = 20041;
    pub const G_SMALL_PET_HAMSTER: u32 = 20042;
    pub const G_SMALL_PET_GUINEA: u32 = 20043;
    pub const G_SMALL_PET_BUDGIE: u32 = 20044;
    pub const G_SMALL_PET_HORSE: u32 = 20045;
    pub const G_SMALL_PET_FISH: u32 = 20046;
    pub const G_SMALL_PET_RABBIT_LINE: u32 = 20047;
    pub const G_SMALL_PET_HAMSTER_LINE: u32 = 20048;
    pub const G_SMALL_PET_GUINEA_LINE: u32 = 20049;
    pub const G_SMALL_PET_BUDGIE_LINE: u32 = 20050;
    pub const G_SMALL_PET_HORSE_LINE: u32 = 20051;
    pub const G_SMALL_PET_FISH_LINE: u32 = 20052;
    pub const G__small_pet_cost: u32 = 20053;
    pub const G__pet_cost: u32 = 20054;
    pub const G__COAT_MAT: u32 = 20055;
    pub const G__COAT_GREASY: u32 = 20056;
    pub const G__cat_coat: u32 = 20057;
    pub const G__GOING_THIN: u32 = 20058;
    pub const G__THIN_WORDS: u32 = 20059;
    pub const G__WEIGHT_UP: u32 = 20060;
    pub const G__ASKING: u32 = 20061;
    pub const G__going_thin: u32 = 20062;
    pub const G__said: u32 = 20063;
    pub const G__PONY_FAT: u32 = 20064;
    pub const G__RABBIT_FAT: u32 = 20065;
    pub const G__RODENT_FAT: u32 = 20066;
    pub const G__small_pet_fat: u32 = 20067;
    pub const G__CAT_THIN_REPLY: u32 = 20068;
    pub const G_DOG_KG: u32 = 20069;
    pub const G_CAT_KG: u32 = 20070;
    pub const G__WEIGH_WORDS: u32 = 20071;
    pub const G__WEIGH_DIRECTION: u32 = 20072;
    pub const G__a_weigh_question: u32 = 20073;
    pub const G__the_range: u32 = 20074;
    pub const G__weigh_reply: u32 = 20075;
    pub const G__cat_weight: u32 = 20076;
    pub const G__DOG_THIN_REPLY: u32 = 20077;
    pub const G__dog_weight: u32 = 20078;
    pub const G__WAKING_AVOID: u32 = 20079;
    pub const G_BITE_NOW: u32 = 20080;
    pub const G_BITE_TEETH: u32 = 20081;
    pub const G_BITE_SKIN: u32 = 20082;
    pub const G_BITE_SOMEONE_ELSE: u32 = 20083;
    pub const G_BITE_DONE_DEED: u32 = 20084;
    pub const G_BITE_REPORT: u32 = 20085;
    pub const G_BITE_REPORT_CHILD: u32 = 20086;
    pub const G_BITE_CHILD_WORDS: u32 = 20087;
    pub const G_BITE_DOOR_WORDS: u32 = 20088;
    pub const G_BITE_OTHERS_HABIT: u32 = 20089;
    pub const G__dog_chewing: u32 = 20090;
    pub const G__dog_bite_person: u32 = 20091;
    pub const G_PLATE_LEFTOVERS_TEXT: u32 = 20092;
    pub const G_ATE_LEFTOVERS_TEXT: u32 = 20093;
    pub const G_LEFT_OVERS_EATEN: u32 = 20094;
    pub const G_LEFT_OVERS_EATEN_PHRASES: u32 = 20095;
    pub const G__SMALL_PET_ATE_LEFTOVERS: u32 = 20096;
    pub const G__SMALL_PET_DIET_OR_PLATE: u32 = 20097;
    pub const G__A_BIN: u32 = 20098;
    pub const G__A_DOG_OR_CAT: u32 = 20099;
    pub const G__the_bin_is_the_dogs_question: u32 = 20100;
    pub const G__leftovers_answer: u32 = 20101;
    pub const G_STANDS_ASIDE: u32 = 20102;
    pub const G__CAT_SICK_REPLY: u32 = 20103;
    pub const G__DOG_SICK_REPLY: u32 = 20104;
    pub const G__RABBIT_SICK_REPLY: u32 = 20105;
    pub const G__chocolate_for: u32 = 20106;
    pub const G__the_animal_that_ate: u32 = 20107;
    pub const G__the_small_animal: u32 = 20108;
    pub const G__small_animal_sick: u32 = 20109;
    pub const G__A_RABBIT: u32 = 20110;
    pub const G__A_SMALL_ANIMAL: u32 = 20111;
    pub const G__PET_SICK_AGAIN: u32 = 20112;
    pub const G__PET_SUBJECT: u32 = 20113;
    pub const G__A_PERSON: u32 = 20114;
    pub const G__NOT_A_SPEAKER: u32 = 20115;
    pub const G__A_PERSON_NAMED: u32 = 20116;
    pub const G__NOT_A_CAT_OR_DOG: u32 = 20117;
    pub const G__this_is_the_pets_talk: u32 = 20118;
    pub const G__a_word_in: u32 = 20119;
    pub const G__a_person_who_is_not_the_patient: u32 = 20120;
    pub const G__A_SPEAKER_IS_ILL: u32 = 20121;
    pub const G__WHEN_A_VET_IS_NEEDED: u32 = 20122;
    pub const G__A_VET_IS_FOR_ANIMALS: u32 = 20123;
    pub const G__the_vet_question: u32 = 20124;
    pub const G__pet_sick_again: u32 = 20125;
    pub const G__SAYING_FRAME: u32 = 20126;
    pub const G__SHOPPING_WORDS: u32 = 20127;
    pub const G__DOG_KIT_LIST: u32 = 20128;
    pub const G__DOG_KIT_NEWS: u32 = 20129;
    pub const G__PUPPY_KIT_LIST: u32 = 20130;
    pub const G__PUPPY_KIT_NEWS: u32 = 20131;
    pub const G__shopping_or_news: u32 = 20132;
    pub const G__dog_kit: u32 = 20133;
    pub const G__puppy_kit: u32 = 20134;
    pub const G__fish_tank: u32 = 20135;
    pub const G__rescue_or_baby: u32 = 20136;
    pub const G_HUMAN_TABLET_PETS: u32 = 20137;
    pub const G_SMALL_FUR: u32 = 20138;
    pub const G_SMALL_FUR_STATE: u32 = 20139;
    pub const G_BIRD_FUR: u32 = 20140;
    pub const G_BIRD_PLUCKING: u32 = 20141;
    pub const G__small_fur_loss: u32 = 20142;
    pub const G__DOG_COOL: u32 = 20143;
    pub const G__DOG_CAR_FIRST_AID: u32 = 20144;
    pub const G__DOG_CAR_RULE: u32 = 20145;
    pub const G__dog_in_a_car: u32 = 20146;
    pub const G__A_LOST_ANIMAL: u32 = 20147;
    pub const G__STOPPING_A_PET_GETTING_OUT: u32 = 20148;
    pub const G__a_lost_pet: u32 = 20149;
    pub const G__DOG_SLEEP_WORDS: u32 = 20150;
    pub const G__CAT_SLEEP_WORDS: u32 = 20151;
    pub const G__WHERE_THE_CAT_SLEEPS: u32 = 20152;
    pub const G__WHERE_THE_DOG_SLEEPS: u32 = 20153;
    pub const G__WHERE_EITHER_SLEEPS: u32 = 20154;
    pub const G__the_animal_in_the_chat: u32 = 20155;
    pub const G__where_the_pet_sleeps: u32 = 20156;
    pub const G__SMALL_ANIMAL: u32 = 20157;
    pub const G__NOT_FOOD: u32 = 20158;
    pub const G__eaten_thing_is_not_food: u32 = 20159;
    pub const G__CARE_OF_A_NEW_PET: u32 = 20160;
    pub const G__A_SHOPPING_ASK: u32 = 20161;
    pub const G__it_asks_what_to_do: u32 = 20162;
    pub const G_ENTRIES: u32 = 20163;
    pub const G_time_entries: u32 = 20164;
    pub const G_ANIMAL: u32 = 20165;
    pub const G__pet_kind: u32 = 20166;
    pub const G_BORED_ASK: u32 = 20167;
    pub const G__bored_pet: u32 = 20168;
    pub const G_NAME_ASK: u32 = 20169;
    pub const G__knows_name: u32 = 20170;
    pub const G__OFF_FOOD: u32 = 20171;
    pub const G__OFF_FOOD_ASK: u32 = 20172;
    pub const G__OFF_FOOD_RABBIT: u32 = 20173;
    pub const G__OFF_FOOD_RODENT: u32 = 20174;
    pub const G__OFF_FOOD_BIRD: u32 = 20175;
    pub const G__OFF_FOOD_REPTILE: u32 = 20176;
    pub const G__OFF_FOOD_FISH: u32 = 20177;
    pub const G__off_food_said: u32 = 20178;
    pub const G__EAT_VERB: u32 = 20179;
    pub const G__the_animal_is_eaten: u32 = 20180;
    pub const G__off_food_reply: u32 = 20181;
    pub const G__CAT_SHED: u32 = 20182;
    pub const G__CAT_NOTWASH: u32 = 20183;
    pub const G__CAT_SHED_REPLY: u32 = 20184;
    pub const G__CAT_NOTWASH_REPLY: u32 = 20185;
    pub const G__CAT_BALD_REPLY: u32 = 20186;
    pub const G__cat_hair: u32 = 20187;
    pub const G__KNEAD_ASK: u32 = 20188;
    pub const G__HEADBUTT_ASK: u32 = 20189;
    pub const G__ON_YOU_ASK: u32 = 20190;
    pub const G__KNEAD_REPLY: u32 = 20191;
    pub const G__HEADBUTT_REPLY: u32 = 20192;
    pub const G__ON_YOU_REPLY: u32 = 20193;
    pub const G__KNEAD_SAID: u32 = 20194;
    pub const G__HEAD_SAID: u32 = 20195;
    pub const G__cat_habit: u32 = 20196;
    pub const G__RABBIT_ALONE_ASK: u32 = 20197;
    pub const G__SMALL_PET_ALONE: u32 = 20198;
    pub const G__small_pet_alone: u32 = 20199;
    pub const G__HAMSTER_BARS_ASK: u32 = 20200;
    pub const G__PET_SCRATCH_ASK: u32 = 20201;
    pub const G__scratching_what: u32 = 20202;
    pub const G__PET_SCRATCHING: u32 = 20203;
    pub const G__DOG_WORDS: u32 = 20204;
    pub const G__pet_scratching: u32 = 20205;
    pub const G__item: u32 = 20206;
    pub const G__HURT_PERSON: u32 = 20207;
    pub const G__HURT_VERBS: u32 = 20208;
    pub const G__HURT_PASSIVE: u32 = 20209;
    pub const G__a_person_was_hurt: u32 = 20210;
    pub const G__HURT_WOUND: u32 = 20211;
    pub const G__HURT_OWN_HOME: u32 = 20212;
    pub const G__HURT_STRANGER: u32 = 20213;
    pub const G__HURT_ANOTHER_ANIMAL: u32 = 20214;
    pub const G__the_person_hurt: u32 = 20215;
    pub const G__SMELL_WORDS: u32 = 20216;
    pub const G__SMELL_OF_AN_ANIMAL: u32 = 20217;
    pub const G__a_smell_is_not_a_soaking: u32 = 20218;
    pub const G__THE_COAT_THE_MACHINE_IS_FULL_OF: u32 = 20219;
    pub const G__A_SOAKING: u32 = 20220;
    pub const G__AN_ANIMAL_IN_THE_WATER: u32 = 20221;
    pub const G__the_animal_got_wet: u32 = 20222;
    pub const G__a_soaking_is_not_a_smell_or_a_hair: u32 = 20223;
    pub const G__PET_RENT: u32 = 20224;
    pub const G__PET_ALLOWED: u32 = 20225;
    pub const G__PET_SHOCKED: u32 = 20226;
    pub const G__PET_CHEWED: u32 = 20227;
    pub const G__PET_LIVE: u32 = 20228;
    pub const G__pet_cable: u32 = 20229;
    pub const G__SHIVER: u32 = 20230;
    pub const G__THIN_COAT: u32 = 20231;
    pub const G__HORSE: u32 = 20232;
    pub const G__PET_FOR_SHIVER: u32 = 20233;
    pub const G__pet_shivers: u32 = 20234;
    pub const G__horse_lame: u32 = 20235;
    pub const G__horse_off_food: u32 = 20236;
    pub const G__pet_moult: u32 = 20237;
    pub const G__FLAT_FACE: u32 = 20238;
    pub const G__pet_snoring: u32 = 20239;
    pub const G__PET_BREATHING: u32 = 20240;
    pub const G__PET_ANIMAL: u32 = 20241;
    pub const G__NOT_A_PERSON_BREATHING: u32 = 20242;
    pub const G__PET_BREATHING_REPLY: u32 = 20243;
    pub const G__WHAT_IS_THE_BREATHING: u32 = 20244;
    pub const G__BEEN_ACTIVE: u32 = 20245;
    pub const G__pet_breathing: u32 = 20246;
    pub const G__SWEATING: u32 = 20247;
    pub const G__HORSE_BEEN_WORKING: u32 = 20248;
    pub const G__SWEATING_REPLY: u32 = 20249;
    pub const G__horse_sweating: u32 = 20250;
    pub const G__ANI: u32 = 20251;
    pub const G__ANI_KIND: u32 = 20252;
    pub const G__the_animal: u32 = 20253;
    pub const G__BACK_LEGS: u32 = 20254;
    pub const G__pet_back_legs: u32 = 20255;
    pub const G__WOBBLY: u32 = 20256;
    pub const G__pet_wobbly: u32 = 20257;
    pub const G__NOT_MOVING: u32 = 20258;
    pub const G__pet_not_moving: u32 = 20259;
    pub const G__DIRTY_BOTTOM: u32 = 20260;
    pub const G__pet_dirty_bottom: u32 = 20261;
    pub const G_DOG_FEED_AMOUNT_ENTRY: u32 = 20262;
}


/// True only when the line names the animal whose claw the wound came from.
pub fn _an_animal_did_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1).clone() } }], &[])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__THE_CLAW_ANIMALS))? {
    let v_word = x5;
    if rt::contains(&v_words, &{ let mut s6 = String::new(); s6.push_str(" "); rt::push_str(&mut s6, &v_word); s6.push_str(" "); V::from(s6) })? { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG__an_animal_did_it: rt::Sig = rt::Sig { name: "_an_animal_did_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The age a line states for an animal, in years, or None when it states none.
pub fn _dog_age_years(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_number = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_found = rt::method(&rt::g(n::G__AGE_PATTERN), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let p13_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p13_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
    v_raw = p13_0;
    v_unit = p13_1;
    v_number = rt::get(&rt::g(n::G__AGE_WORDS), &v_raw)?;
    if rt::is_none(&v_number) {
        let r14: Result<(), rt::Exc> = 't14: {
            v_number = rt::tr!('t14, rt::b(B::float, &[v_raw.clone()], &[]));
            Ok(())
        };
        if let Err(e14) = r14 {
            if e14.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e14);
            }
        }
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 6).clone()], &[])?) {
        return Ok(rt::div(&v_number, &V::Float(12.0))?);
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 7).clone()], &[])?) {
        return Ok(rt::div(&v_number, &V::Float(52.0))?);
    }
    return Ok(rt::b(B::float, &[v_number.clone()], &[])?);
}
static SIG__dog_age_years: rt::Sig = rt::Sig { name: "_dog_age_years", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is the sport of fishing and not a fish being kept.
///
/// "my dad loves fishing", "he is into fly fishing", "a fishing rod for his birthday" are all
/// the hobby: no fish of the person's own is named, so the aquarium rows stand down and the
/// present rows, or whatever else fits, answer instead. A line that does name a fish being kept
/// - "my goldfish is lying on the bottom", "a new fish for the tank", "the fish in my pond" -
/// keeps the row even when it also says "fishing".
///
/// The angling words are a guard and not an `avoid` because a loose form of the row's own key
/// word is skipped when the row scores its own avoid: "fishing" holds "fish", so an avoid of
/// "fishing" fences nothing off.
pub fn _fish_not_the_sport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o18) { o18 } else { { let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G__FISH_CARE))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::meets(&rt::g(n::G__FISHING_SPORT), &v_words)?));
}
static SIG__fish_not_the_sport: rt::Sig = rt::Sig { name: "_fish_not_the_sport", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says the dog is under seven, which is not an older dog.
///
/// A line with no age in it keeps the row: "my dog is old and stiff" and "my senior dog is
/// slowing down" say it in words and there is no number to disagree with.
pub fn _dog_not_young(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_years = V::Undef;
    let mut v_clean = V::Undef;
    v_years = self::_dog_age_years(&[v_understood.clone()])?;
    if (rt::is_none(&v_years) || rt::ge(&v_years, &rt::g(n::G__DOG_SENIOR_YEARS))?) {
        return Ok(V::Bool(true));
    }
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool(rt::meets(&rt::g(n::G__DOG_STIFF), &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?)?));
}
static SIG__dog_not_young: rt::Sig = rt::Sig { name: "_dog_not_young", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself names a medicine, which is what makes the pet's line the pet's.
pub fn _a_medicine_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_understood.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool(rt::meets(&rt::g(n::G__A_MEDICINE_WORD), &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?)?));
}
static SIG__a_medicine_line: rt::Sig = rt::Sig { name: "_a_medicine_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the warning and the handling, which is what this row answers.
///
/// A dog that will not be brushed, or hates the brush, is a grooming question and has the
/// grooming card. A growl or a snap while he is being handled is the warning that comes before
/// a bite, and that is the only thing this row is about. The handling word has to be there too:
/// "my dog growls at my husband" is a shy dog's question and has the shy dog's card, and the
/// matching alone was loose enough to give it the brushing answer.
pub fn _a_handling_growl_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o36 = rt::get(&{ let o38 = v_understood.clone(); if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o36) { o36 } else { { let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    return Ok(V::Bool((rt::meets(&rt::g(n::G__HANDLING_WARNING), &v_words)? && rt::meets(&rt::g(n::G__HANDLING_WORD), &v_words)?)));
}
static SIG__a_handling_growl_line: rt::Sig = rt::Sig { name: "_a_handling_growl_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about something held and a warning over it, not a growl on its own.
///
/// A dog that growls at a husband, at other dogs or at the vet is shy or reactive and has its own
/// cards: guarding needs the thing that is kept, or the hand going near it.
pub fn _a_guarding_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o42 = rt::get(&{ let o44 = v_understood.clone(); if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o42) { o42 } else { { let o39 = rt::get(&{ let o41 = v_understood.clone(); if rt::truthy(&o41) { o41 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    return Ok(V::Bool((rt::meets(&rt::g(n::G__A_WARNING_WORD), &v_words)? && rt::meets(&rt::g(n::G__A_HELD_WORD), &v_words)?)));
}
static SIG__a_guarding_line: rt::Sig = rt::Sig { name: "_a_guarding_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself has a growl, a snarl, a snap or bared teeth in it.
///
/// The `dog-warning` key's third part holds the places and the handling that set a warning off
/// ("when i touch his back", "his collar"). Those words carry the row's score on their own, which
/// put "my dog yelps when i touch his back" - a pain question with no warning in it at all - on
/// the warning card, so the sound is asked for alongside the key.
///
/// "my puppy snaps at my hands" is the mouthing card's line and not this one: a snap at a hand in
/// play is a puppy with teeth, and the answer for it is to yelp and end the game, not to see a
/// behaviourist. The puppy and the hand have to be on the line together for that.
pub fn _a_warning_sound_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o45 = rt::get(&{ let o47 = v_understood.clone(); if rt::truthy(&o47) { o47 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if (rt::meets(&v_words, &rt::g(n::G__A_LITTLE_ONE))? && rt::meets(&v_words, &rt::g(n::G__HANDS_OR_PLAY))?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::sub(&rt::g(n::G__A_WARNING_WORD), &rt::const_set(rt::k(K + 9), true))?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&v_words, rt::k(K + 10 /* teeth */))? && rt::meets(&v_words, &rt::g(n::G__A_TEETH_SHOW))?)));
}
static SIG__a_warning_sound_said: rt::Sig = rt::Sig { name: "_a_warning_sound_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _cat_biting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_warning = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o51 = rt::get(&{ let o53 = v_understood.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    v_warning = V::Bool({ let mut r54 = false;
    'g54: for x55 in rt::iter(&rt::g(n::G__CAT_WARNING))? {
    let v_word = x55;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 12 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) { r54 = true; break 'g54; }
    }
r54 });
    if !rt::truthy(&v_warning) {
        return Ok(rt::k(K + 13).clone());
    }
    return Ok(rt::k(K + 14).clone());
}
static SIG__cat_biting: rt::Sig = rt::Sig { name: "_cat_biting", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True only when the line names the creature, so "my dog ate a mushroom" is not this card.
///
/// The scorer wants two signals, and an animal plus an eating verb is already two, so the third
/// group has to be checked here: without it "my dog ate a mushroom in the garden" was told about
/// lungworm.
pub fn _an_eaten_creature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::str(&{ let o59 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o59) { o59 } else { { let o58 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    return Ok(V::Bool((rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G__A_CREATURE), "search", &[v_line.clone()], &[])?))));
}
static SIG__an_eaten_creature: rt::Sig = rt::Sig { name: "_an_eaten_creature", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only when the line names the fungus AND something has already gone down.
///
/// The key can be earned with the present tense ("can dogs eat mushrooms" holds an animal, a
/// fungus and "eat"), so the guard has to read the tense as well as the subject: a question
/// about whether mushrooms are safe for a dog is not a dog that has eaten one, and it must not
/// get "ring the vet now, before any symptoms".
pub fn _an_eaten_fungus(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::str(&{ let o63 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o63) { o63 } else { { let o62 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    return Ok(V::Bool((rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G__A_FUNGUS), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_FUNGUS_HAS_GONE_DOWN), "search", &[v_line.clone()], &[])?))));
}
static SIG__an_eaten_fungus: rt::Sig = rt::Sig { name: "_an_eaten_fungus", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _cat_and_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_expecting = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o64 = rt::get(&{ let o66 = v_understood.clone(); if rt::truthy(&o66) { o66 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    let z67 = rt::add(&rt::join(rt::k(K + 0 /*   */), { let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&rt::slice(&{ let o70 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o70) { o70 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_turn = x69;
    l68.push(rt::lower(&{ let o71 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 3 /*  */).clone() } })?);
    }
l68 })?, rt::k(K + 0 /*   */))?;
    rt::iadd(&mut v_said, &z67)?;
    v_expecting = V::Bool({ let mut r72 = false;
    'g72: for x73 in rt::iter(&rt::g(n::G__PREGNANT_SELF))? {
    let v_word = x73;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 12 /* (?![a-z0-9]) */))?, v_said.clone()], &[])?) { r72 = true; break 'g72; }
    }
r72 });
    if rt::truthy(&v_expecting) {
        return Ok(rt::k(K + 17).clone());
    }
    return Ok(rt::k(K + 18).clone());
}
static SIG__cat_and_baby: rt::Sig = rt::Sig { name: "_cat_and_baby", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The health case for neutering the animal named.
pub fn _neuter_why(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_against = V::Undef;
    let mut v_names = V::Undef;
    let mut v_text = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o77 = rt::get(&{ let o79 = v_understood.clone(); if rt::truthy(&o79) { o79 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o77) { o77 } else { { let o74 = rt::get(&{ let o76 = v_understood.clone(); if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_against = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NEUTER_SAYS_NOT), "search", &[v_said.clone()], &[])?));
    'l81: for x80 in rt::iter(&rt::g(n::G_NEUTER_WHY))? {
        let w82 = x80;
        let u82 = rt::unpack(&w82, 2)?;
        v_names = u82[0].clone();
        v_text = u82[1].clone();
        if { let mut r83 = false;
        'g83: for x84 in rt::iter(&v_names)? {
        let v_name = x84;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 19 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_said.clone()], &[])?) { r83 = true; break 'g83; }
        }
r83 } {
            if rt::truthy(&v_against) {
                if rt::eq_str(&rt::index(&v_names, &V::Int(0))?, "rabbit") {
                    return Ok(rt::g(n::G_NEUTER_AGAINST_RABBIT));
                }
                return Ok(rt::g(n::G_NEUTER_AGAINST));
            }
            return Ok(v_text.clone());
        }
    }
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::g(n::G_NEUTER_NOT_WRITTEN_FOR))? {
    let v_animal = x86;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 19 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_animal.clone()], &[])?)?, v_said.clone()], &[])?) { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(V::None);
    }
    if rt::truthy(&v_against) {
        return Ok(rt::g(n::G_NEUTER_AGAINST));
    }
    return Ok(rt::k(K + 21).clone());
}
static SIG__neuter_why: rt::Sig = rt::Sig { name: "_neuter_why", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Supplies for a new cat or kitten; "food for its age" as most of these lines say "cat".
pub fn _kitten_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_food = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o90 = rt::get(&{ let o92 = v_understood.clone(); if rt::truthy(&o92) { o92 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o90) { o90 } else { { let o87 = rt::get(&{ let o89 = v_understood.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 0 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__WEIGHING_UP), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__FOR_THE_CAT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__TWO_OF_THEM), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[{ let o93 = rt::get(&{ let o95 = v_understood.clone(); if rt::truthy(&o95) { o95 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 1).clone() } }], &[])?;
    v_food = if rt::meets(&rt::const_set(rt::k(K + 22), false), &v_words)? { rt::k(K + 23 /* kitten food */).clone() } else { rt::k(K + 24 /* food for its age */).clone() };
    return Ok({ let mut s96 = String::new(); s96.push_str("Litter tray and litter, two bowls, a scratching post, a carrier, a soft bed and "); rt::push_str(&mut s96, &v_food); s96.push_str(", plus a vet visit booked for the first week. A second litter tray and a few toys save a lot of trouble, and nothing stringy or small enough to swallow."); V::from(s96) });
}
static SIG__kitten_kit: rt::Sig = rt::Sig { name: "_kitten_kit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_buying_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BUYING_FOR), "search", &[rt::lower(&rt::str(&{ let o97 = v_text.clone(); if rt::truthy(&o97) { o97 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)));
}
static SIG__the_buying_shape: rt::Sig = rt::Sig { name: "_the_buying_shape", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The animal the line names, else the one the chat was last about, else `default`.
///
/// A new owner says "we are getting a guinea pig" and then "can i keep just one": the second
/// line names no animal at all, and answering it with the rabbit card is how the set-up answer
/// and the companion answer both went to the wrong animal. `default` is None at the call site
/// that must not guess: a dog line is not a rabbit line because a rabbit came up earlier.
pub fn _the_pet_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_default = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    v_said = V::list(vec![self::_said(&[v_understood.clone()])?]);
    if rt::isa(&v_memory, &[B::dict]) {
        let z98 = rt::slice(&V::list({ let mut l99: Vec<V> = Vec::new();
        for x100 in rt::iter(&rt::slice(&{ let o101 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o101) { o101 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        let v_turn = x100;
        l99.push(rt::lower(&rt::str(&{ let o102 = rt::get(&{ let o104 = v_turn.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* user */))?; if rt::truthy(&o102) { o102 } else { rt::k(K + 3 /*  */).clone() } }))?);
        }
l99 }), &V::None, &V::None, &V::Int(-1))?;
        rt::iadd(&mut v_said, &z98)?;
    }
    'l106: for x105 in rt::iter(&v_said)? {
        v_line = x105;
        'l108: for x107 in rt::iter(&rt::g(n::G__PET_NAMES))? {
            let w109 = x107;
            let u109 = rt::unpack(&w109, 2)?;
            v_name = u109[0].clone();
            v_pattern = u109[1].clone();
            if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(v_default.clone());
}
static SIG__the_pet_named: rt::Sig = rt::Sig { name: "_the_pet_named", params: &["memory", "understood", "default"], positional: 3, vararg: false, kwarg: false };

/// The small animal this card is about: the one named, or the one the chat was about.
pub fn _the_small_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_the_pet_named(&[v_memory.clone(), v_understood.clone(), rt::k(K + 20 /* rabbit */).clone()])?);
}
static SIG__the_small_pet: rt::Sig = rt::Sig { name: "_the_small_pet", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The set-up for the small animal the line actually names, not the one the card was written
/// for: a guinea pig is not a rabbit and is not fed like one. Cleaning is this card's other
/// question, and a list of things to buy is no answer to "how often should i clean the hutch".
pub fn _small_pet_setup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    v_animal = self::_the_small_pet(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__CLEANING_ASK), "search", &[self::_said(&[v_understood.clone()])?], &[])?) {
        return Ok(rt::index(&rt::g(n::G__PET_CLEANING), &v_animal)?);
    }
    return Ok(rt::index(&rt::g(n::G__PET_SETUP), &v_animal)?);
}
static SIG__small_pet_setup: rt::Sig = rt::Sig { name: "_small_pet_setup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The hamster card holds the same two questions, so it answers the one that was asked.
pub fn _the_hamster_basics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__CLEANING_ASK), "search", &[self::_said(&[v_understood.clone()])?], &[])?) {
        return Ok(rt::index(&rt::g(n::G__PET_CLEANING), rt::k(K + 25 /* hamster */))?);
    }
    return Ok(rt::index(&rt::g(n::G__PET_SETUP), rt::k(K + 25 /* hamster */))?);
}
static SIG__the_hamster_basics: rt::Sig = rt::Sig { name: "_the_hamster_basics", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The yearly visit, in the animal the line names: a rabbit's jabs are not a puppy's.
pub fn _the_pet_checkup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    v_animal = self::_the_pet_named(&[v_memory.clone(), v_understood.clone(), rt::k(K + 26 /* other */).clone()])?;
    return Ok(rt::method(&rt::g(n::G__PET_CHECKUP), "get", &[v_animal.clone(), rt::index(&rt::g(n::G__PET_CHECKUP), rt::k(K + 26 /* other */))?], &[])?);
}
static SIG__the_pet_checkup: rt::Sig = rt::Sig { name: "_the_pet_checkup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The tray question, in the animal the line names: a rabbit's tray is not a cat's.
pub fn _the_litter_routine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    v_animal = self::_the_pet_named(&[v_memory.clone(), v_understood.clone(), rt::k(K + 27 /* cat */).clone()])?;
    return Ok(rt::method(&rt::g(n::G__PET_LITTER), "get", &[v_animal.clone(), rt::index(&rt::g(n::G__PET_LITTER), rt::k(K + 27 /* cat */))?], &[])?);
}
static SIG__the_litter_routine: rt::Sig = rt::Sig { name: "_the_litter_routine", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The colour of the gums first, the toothbrush second.
pub fn _pet_mouth(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_about_gums = V::Undef;
    v_words = rt::b(B::set, &[{ let o110 = rt::get(&{ let o112 = v_understood.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 1).clone() } }], &[])?;
    v_said = { let o113 = rt::get(&{ let o115 = v_understood.clone(); if rt::truthy(&o115) { o115 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o113) { o113 } else { rt::k(K + 3 /*  */).clone() } };
    v_about_gums = V::Bool((rt::contains(&v_said, rt::k(K + 29 /* gums */))? || rt::contains(&v_said, rt::k(K + 30 /* gum colour */))? || rt::contains(&v_said, rt::k(K + 28 /* gum color */))?));
    if (rt::truthy(&v_about_gums) && (rt::contains(&v_words, rt::k(K + 31 /* black */))? || rt::contains(&v_words, rt::k(K + 32 /* dark */))? || rt::contains(&v_words, rt::k(K + 33 /* patch */))? || rt::contains(&v_words, rt::k(K + 34 /* patches */))?)) {
        return Ok(rt::k(K + 35).clone());
    }
    if (rt::truthy(&v_about_gums) && { let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::g(n::G_GUMS_RED))? {
    let v_word = x117;
    if rt::contains(&v_words, &v_word)? { r116 = true; break 'g116; }
    }
r116 }) {
        return Ok(rt::k(K + 36).clone());
    }
    if (rt::truthy(&v_about_gums) && { let mut r118 = false;
    'g118: for x119 in rt::iter(&rt::g(n::G_GUMS_COLOUR))? {
    let v_word = x119;
    if rt::contains(&v_words, &v_word)? { r118 = true; break 'g118; }
    }
r118 }) {
        if (({ let mut r120 = false;
        'g120: for x121 in rt::iter(&rt::g(n::G_GUMS_FINE))? {
        let v_word = x121;
        if rt::contains(&v_words, &v_word)? { r120 = true; break 'g120; }
        }
r120 } || { let mut r122 = false;
        'g122: for x123 in rt::iter(&rt::g(n::G_GUMS_ASKING))? {
        let v_word = x123;
        if rt::contains(&v_words, &v_word)? { r122 = true; break 'g122; }
        }
r122 }) && !{ let mut r124 = false;
        'g124: for x125 in rt::iter(&rt::add(&rt::g(n::G_GUMS_BAD), &rt::g(n::G_GUMS_CHANGED))?)? {
        let v_word = x125;
        if rt::contains(&v_words, &v_word)? { r124 = true; break 'g124; }
        }
r124 }) {
            return Ok(rt::k(K + 37).clone());
        }
        return Ok(rt::k(K + 38).clone());
    }
    return Ok(rt::k(K + 39).clone());
}
static SIG__pet_mouth: rt::Sig = rt::Sig { name: "_pet_mouth", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age a dog comes off puppy food, by size, and the week-long changeover.
pub fn _a_switch_to_adult_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_here = V::Undef;
    v_here = rt::lower(&{ let o126 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 3 /*  */).clone() } })?;
    return Ok(V::Bool({ let mut r127 = false;
    'g127: for x128 in rt::iter(&rt::g(n::G_SWITCH_WORDS))? {
    let v_word = x128;
    if rt::contains(&v_here, &v_word)? { r127 = true; break 'g127; }
    }
r127 }));
}
static SIG__a_switch_to_adult_food: rt::Sig = rt::Sig { name: "_a_switch_to_adult_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The dog's feeding answer for a line whose only subject is a pronoun, or "".
///
/// "my dog has been sick twice today" / "he had his dinner fine" / "what should i feed him
/// tomorrow": no line in that last turn names the dog, so the dog row's own words cannot reach
/// it. The dog is still the animal the chat is on, and this puts the question back to the dog
/// row. A rabbit or a baby more recent than the dog gets its own answer instead, so the line is
/// not turned into a dog question.
pub fn the_dog_feed_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_dog_at = V::Undef;
    let mut v_other_at = V::Undef;
    let mut v_at = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o129 = v_text.clone(); if rt::truthy(&o129) { o129 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_FEED_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SICK_NOW), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DOG_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 40 /* \\b(?:him|her|his|he|she|it)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    v_recent = V::list({ let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&rt::slice(&{ let o132 = v_turns.clone(); if rt::truthy(&o132) { o132 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x131;
    l130.push(rt::lower(&rt::str(&{ let o133 = rt::get(&{ let o135 = v_turn.clone(); if rt::truthy(&o135) { o135 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* user */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l130 });
    v_dog_at = V::Int(-1);
    v_other_at = V::Int(-1);
    'l137: for x136 in rt::iter(&rt::b(B::enumerate, &[v_recent.clone()], &[])?)? {
        let w138 = x136;
        let u138 = rt::unpack(&w138, 2)?;
        v_at = u138[0].clone();
        v_line = u138[1].clone();
        if rt::truthy(&rt::method(&rt::g(n::G_DOG_WORD), "search", &[v_line.clone()], &[])?) {
            v_dog_at = v_at.clone();
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_DOG), "search", &[v_line.clone()], &[])?) {
            v_other_at = v_at.clone();
        }
    }
    if (rt::lt(&v_dog_at, &V::Int(0))? || rt::gt(&v_other_at, &v_dog_at)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(self::_dog_feed(&[v_memory.clone(), { let mut d139 = rt::Dict::default();
rt::dict_put(&mut d139, rt::k(K + 5 /* clean */).clone(), v_said.clone())?;
rt::dict_put(&mut d139, rt::k(K + 4 /* text */).clone(), v_said.clone())?;
V::dict(d139) }])?);
}
static SIG_the_dog_feed_follow_up: rt::Sig = rt::Sig { name: "the_dog_feed_follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A portion guide, or bland food when the dog has been ill in the last few turns.
pub fn _dog_feed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    if rt::truthy(&self::_a_switch_to_adult_food(&[v_understood.clone()])?) {
        return Ok(rt::k(K + 41).clone());
    }
    v_said = V::list(vec![{ let o140 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 3 /*  */).clone() } }]);
    let z141 = V::list({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::slice(&{ let o144 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o144) { o144 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x143;
    l142.push(rt::lower(&{ let o145 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o145) { o145 } else { rt::k(K + 3 /*  */).clone() } })?);
    }
l142 });
    rt::iadd(&mut v_said, &z141)?;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    if { let mut r146 = false;
    'g146: for x147 in rt::iter(&v_said)? {
    let v_line = x147;
    for x148 in rt::iter(&rt::g(n::G_ILL))? {
    let v_word = x148;
    if (rt::contains(&v_line, &v_word)? && rt::meets(&rt::g(n::G_PET), &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?)?) { r146 = true; break 'g146; }
    }
    }
r146 } {
        return Ok(rt::k(K + 42).clone());
    }
    if (rt::contains(&v_text, rt::k(K + 43 /* puppy */))? || rt::contains(&v_text, rt::k(K + 44 /* pup */))?) {
        return Ok(rt::k(K + 45).clone());
    }
    return Ok(rt::k(K + 46).clone());
}
static SIG__dog_feed: rt::Sig = rt::Sig { name: "_dog_feed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A plan, with the cause in its opening sentence when the line asked why.
///
/// "My dog barks at the door" wants what to do about it; "why does my dog bark at the door" wants
/// the cause and gets a method with no reason. The reason is only added when the reading says a
/// reason is what was asked for, and it opens the first sentence as a clause ("... is usually the
/// alarm going off, so find ...") rather than a sentence of its own: the action is still there in
/// the first sentence, and the sentence count a follow-up answer reads back does not change.
pub fn _with_cause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_cause = a[2].clone();
    let mut v_wants = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_opening = V::Undef;
    v_wants = { let o149 = rt::get(&{ let o151 = rt::get(&{ let o153 = v_memory.clone(); if rt::truthy(&o153) { o153 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 47 /* understood */))?; if rt::truthy(&o151) { o151 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 48 /* wants */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 1).clone() } };
    if rt::isa(&v_wants, &[B::str]) {
        v_wants = V::tuple(vec![v_wants.clone()]);
    }
    if (!rt::eq_str(&v_wants, "reason") && !rt::contains(&v_wants, rt::k(K + 49 /* reason */))?) {
        return Ok(v_plan.clone());
    }
    v_reason = rt::method(&rt::strip(&v_cause)?, "rstrip", &[rt::k(K + 50 /* . */).clone()], &[])?;
    if !rt::truthy(&v_reason) {
        return Ok(v_plan.clone());
    }
    v_opening = rt::add(&rt::lower(&rt::slice(&v_plan, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_plan, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_reason, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_reason, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 51 /* , so  */))?, &v_opening)?);
}
static SIG__with_cause: rt::Sig = rt::Sig { name: "_with_cause", params: &["memory", "plan", "cause"], positional: 3, vararg: false, kwarg: false };

/// Barking: the plan, and the alarm in it when the line asked why.
pub fn _barking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_with_cause(&[v_memory.clone(), rt::k(K + 52).clone(), rt::k(K + 53 /* Barking is usually the alarm going off */).clone()])?);
}
static SIG__barking: rt::Sig = rt::Sig { name: "_barking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A dog wary of a person: the plan, and the fear in it when the line asked why.
pub fn _scared_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_with_cause(&[v_memory.clone(), self::_scared_of_plan(&[v_memory.clone(), v_understood.clone()])?, rt::k(K + 54 /* Wary dogs are usually more frightened than bold */).clone()])?);
}
static SIG__scared_of: rt::Sig = rt::Sig { name: "_scared_of", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _scared_of_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&{ let o154 = rt::get(&{ let o156 = v_understood.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o154) { o154 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?], &[])?;
    'l158: for x157 in rt::iter(&rt::g(n::G_WARY_ONE))? {
        let w159 = x157;
        let u159 = rt::unpack(&w159, 2)?;
        v_word = u159[0].clone();
        v_phrase = u159[1].clone();
        if rt::contains(&v_words, &v_word)? {
            return Ok(rt::rem(rt::k(K + 55), &V::tuple(vec![v_phrase.clone(), v_phrase.clone()]))?);
        }
    }
    'l161: for x160 in rt::iter(&rt::g(n::G_WARY_MANY))? {
        let w162 = x160;
        let u162 = rt::unpack(&w162, 2)?;
        v_word = u162[0].clone();
        v_phrase = u162[1].clone();
        if rt::contains(&v_words, &v_word)? {
            return Ok(rt::rem(rt::k(K + 56), &v_phrase)?);
        }
    }
    return Ok(rt::k(K + 57).clone());
}
static SIG__scared_of_plan: rt::Sig = rt::Sig { name: "_scared_of_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A dog up at night, answered for the dog the line describes: a puppy, an old dog, or neither.
pub fn _dog_night(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_older = V::Undef;
    v_words = rt::b(B::set, &[{ let o163 = rt::get(&{ let o165 = v_understood.clone(); if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o163) { o163 } else { rt::k(K + 1).clone() } }], &[])?;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &{ let o166 = rt::get(&{ let o168 = v_understood.clone(); if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 3 /*  */).clone() } })?, rt::k(K + 0 /*   */))?;
    v_earlier = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::join(rt::k(K + 0 /*   */), { let mut l169: Vec<V> = Vec::new();
    for x170 in rt::iter(&rt::slice(&{ let o171 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o171) { o171 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_turn = x170;
    l169.push(rt::lower(&{ let o172 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 3 /*  */).clone() } })?);
    }
l169 })?)?, rt::k(K + 0 /*   */))?;
    v_older = V::Bool((rt::meets(&rt::const_set(rt::k(K + 58), true), &v_words)? || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 59).clone(), v_clean.clone()], &[])?)));
    if (!rt::truthy(&v_older) && (rt::contains(&v_earlier, rt::k(K + 43 /* puppy */))? || rt::contains(&v_earlier, rt::k(K + 60 /*  pup  */))?)) {
        let _ = rt::method(&v_words, "add", &[rt::k(K + 43 /* puppy */).clone()], &[])?;
    }
    if (rt::meets(&rt::const_set(rt::k(K + 61), false), &v_words)? || rt::contains(&v_clean, rt::k(K + 62 /* weeks old */))? || rt::contains(&v_clean, rt::k(K + 63 /* months old */))?) {
        return Ok(rt::k(K + 64).clone());
    }
    if rt::truthy(&v_older) {
        return Ok(rt::k(K + 65).clone());
    }
    return Ok(rt::k(K + 66).clone());
}
static SIG__dog_night: rt::Sig = rt::Sig { name: "_dog_night", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about a dog on a lead, rather than a razor or a fitness plan.
pub fn _on_a_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_subject = V::Undef;
    v_understood = { let o174 = v_understood.clone(); if rt::truthy(&o174) { o174 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&{ let o175 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o175) { o175 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?;
    if !(rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G__LEAD_SUBJECTS))? || { let mut r176 = false;
    'g176: for x177 in rt::iter(&rt::g(n::G__LEAD_PHRASES))? {
    let v_phrase = x177;
    if rt::contains(&v_clean, &v_phrase)? { r176 = true; break 'g176; }
    }
r176 }) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o178 = rt::get(&v_understood, rt::k(K + 67 /* subject */))?; if rt::truthy(&o178) { o178 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_subject.clone()], &[])?], &[])?, &rt::g(n::G__LEAD_SUBJECTS))?));
}
static SIG__on_a_lead: rt::Sig = rt::Sig { name: "_on_a_lead", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _dog_pulling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    v_words = rt::b(B::set, &[rt::split(&{ let o179 = rt::get(&{ let o181 = v_understood.clone(); if rt::truthy(&o181) { o181 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r182 = false;
    'g182: for x183 in rt::iter(&rt::g(n::G_SLIP_WORDS))? {
    let v_slip = x183;
    if rt::contains(&v_clean, &v_slip)? { r182 = true; break 'g182; }
    }
r182 } {
        return Ok(rt::k(K + 68).clone());
    }
    if (rt::contains(&v_clean, rt::k(K + 69 /* collar */))? && { let mut r184 = false;
    'g184: for x185 in rt::iter(&rt::g(n::G_TIGHT_WORDS))? {
    let v_t = x185;
    if rt::contains(&v_words, &v_t)? { r184 = true; break 'g184; }
    }
r184 } && !{ let mut r186 = false;
    'g186: for x187 in rt::iter(&rt::g(n::G_PULL_WORDS))? {
    let v_p = x187;
    if rt::contains(&v_words, &v_p)? { r186 = true; break 'g186; }
    }
r186 }) {
        return Ok(rt::k(K + 70).clone());
    }
    return Ok(rt::k(K + 71).clone());
}
static SIG__dog_pulling: rt::Sig = rt::Sig { name: "_dog_pulling", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The tray answer, with the spot first when the person says where it happened.
pub fn _litter_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o191 = rt::get(&{ let o193 = v_understood.clone(); if rt::truthy(&o193) { o193 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* norm_text */))?; if rt::truthy(&o191) { o191 } else { { let o188 = rt::get(&{ let o190 = v_understood.clone(); if rt::truthy(&o190) { o190 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__WHERE_IT_LANDED), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 73).clone());
    }
    return Ok(rt::g(n::G_LITTER_REPLY));
}
static SIG__litter_reply: rt::Sig = rt::Sig { name: "_litter_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cat_urine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o197 = rt::get(&{ let o199 = v_understood.clone(); if rt::truthy(&o199) { o199 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* norm_text */))?; if rt::truthy(&o197) { o197 } else { { let o194 = rt::get(&{ let o196 = v_understood.clone(); if rt::truthy(&o196) { o196 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o194) { o194 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G__SPRAY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__BLOOD), "search", &[v_text.clone()], &[])?)) {
        if rt::truthy(&self::_the_neuter_is_done(&[v_understood.clone()])?) {
            return Ok(rt::k(K + 74).clone());
        }
        return Ok(rt::k(K + 75).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BLOCKED), "search", &[v_text.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G__TRYING), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__LITTLE), "search", &[v_text.clone()], &[])?))) {
        return Ok(rt::k(K + 76).clone());
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__cat_urine: rt::Sig = rt::Sig { name: "_cat_urine", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The vet's clear result in a cat chat, which is the behaviour answer, not a shrug.
///
/// The animal is named a turn or two back and not in the line that reports the result, so the
/// chat decides. A person's own blood test is not this card: nothing here names a cat.
pub fn _after_a_clear_urine_result(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::list(vec![rt::lower(&rt::str(&{ let o203 = rt::get(&{ let o205 = v_understood.clone(); if rt::truthy(&o205) { o205 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o203) { o203 } else { { let o200 = rt::get(&{ let o202 = v_understood.clone(); if rt::truthy(&o202) { o202 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o200) { o200 } else { rt::k(K + 3 /*  */).clone() } } } }))?]);
    let z206 = V::list({ let mut l207: Vec<V> = Vec::new();
    for x208 in rt::iter(&rt::slice(&{ let o209 = rt::get(&{ let o211 = v_memory.clone(); if rt::truthy(&o211) { o211 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* turns */))?; if rt::truthy(&o209) { o209 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x208;
    l207.push(rt::lower(&{ let o212 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o212) { o212 } else { rt::k(K + 3 /*  */).clone() } })?);
    }
l207 });
    rt::iadd(&mut v_said, &z206)?;
    if !{ let mut r213 = false;
    'g213: for x214 in rt::iter(&v_said)? {
    let v_line = x214;
    if rt::truthy(&rt::method(&rt::g(n::G__A_CAT_NAMED), "search", &[v_line.clone()], &[])?) { r213 = true; break 'g213; }
    }
r213 } {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_CLEAR_RESULT), "search", &[rt::index(&v_said, &V::Int(0))?], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_NO_INFECTION_TEXT));
}
static SIG__after_a_clear_urine_result: rt::Sig = rt::Sig { name: "_after_a_clear_urine_result", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A spoon of plain yoghurt is the dairy this row never answered.
///
/// Cheese and ice cream have their own answers and the row already stands down for them; milk,
/// cream, dairy and lactose all get the one text. Yoghurt read as the milk question and the row
/// only keys "milk", so "can i give my dog yoghurt" was the shrug.
pub fn _pet_dairy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o218 = rt::get(&{ let o220 = v_understood.clone(); if rt::truthy(&o220) { o220 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* norm_text */))?; if rt::truthy(&o218) { o218 } else { { let o215 = rt::get(&{ let o217 = v_understood.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    if (rt::contains(&v_text, rt::k(K + 78 /* yoghurt */))? || rt::contains(&v_text, rt::k(K + 79 /* yogurt */))?) {
        return Ok(rt::k(K + 80).clone());
    }
    return Ok(rt::g(n::G__PET_DAIRY_MILK));
}
static SIG__pet_dairy: rt::Sig = rt::Sig { name: "_pet_dairy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Loose stools in a cat or a rabbit, which are the two animals that must not skip a meal.
///
/// A dog can miss a meal and come to no harm, so a dog's loose poo is the dog answer
/// (`dog-vomiting`, which main has). A cat that goes a day or more without food can come down
/// with hepatic lipidosis, and a rabbit that stops eating can go into gut stasis, which kills
/// them, so both of these keep the food going instead. A reviewer of this PR caught the dog
/// wording ("skip the next meal") being given to a cat.
pub fn _pet_tummy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o221 = rt::get(&{ let o223 = v_understood.clone(); if rt::truthy(&o223) { o223 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o221) { o221 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 82).clone());
    }
    return Ok(rt::k(K + 83).clone());
}
static SIG__pet_tummy: rt::Sig = rt::Sig { name: "_pet_tummy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The small animal the line names, as the name this table is keyed by.
pub fn _small_pet_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84 /* \\b(?:gerbil|gerbils)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 85 /* gerbil */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SMALL_PET_HAMSTER), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 25 /* hamster */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SMALL_PET_GUINEA), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 86 /* guinea pig */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 88 /* bird */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 89 /* \\b(?:chinchilla|chinchillas)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 90 /* chinchilla */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 91 /* \\b(?:tortoise|tortoises|turtle|turtles)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 92 /* tortoise */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 93).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 94 /* horse */).clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__small_pet_kind: rt::Sig = rt::Sig { name: "_small_pet_kind", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the animal in the line may eat, in that animal's own terms.
///
/// One food answers one way; any other food gets the animal's list of the ones to refuse, which
/// is the answer a person asking about a hamster actually needs, and it is never the dog's list.
pub fn _small_pet_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_food = V::Undef;
    let mut v_how = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o227 = rt::get(&{ let o229 = v_understood.clone(); if rt::truthy(&o229) { o229 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o227) { o227 } else { { let o224 = rt::get(&{ let o226 = v_understood.clone(); if rt::truthy(&o226) { o226 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o224) { o224 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_kind = self::_small_pet_kind(&[v_text.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    'l232: for x230 in rt::iter(&rt::method(&rt::method(&rt::g(n::G_SMALL_PET_FOODS), "get", &[v_kind.clone(), V::dict(rt::Dict::default())], &[])?, "items", &[], &[])?)? {
        let w233 = x230;
        let u233 = rt::unpack(&w233, 2)?;
        v_food = u233[0].clone();
        v_how = u233[1].clone();
        if (rt::contains(&v_words, &v_food)? || (rt::gt(&V::int(rt::len(&v_food)?), &V::Int(3))? && rt::contains(&v_words, &rt::add(&v_food, rt::k(K + 95 /* s */))?)?)) {
            return Ok(v_how.clone());
        }
    }
    if rt::contains(rt::k(K + 96), &v_kind)? {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_SMALL_PET_DIET), &v_kind)?);
}
static SIG__small_pet_food: rt::Sig = rt::Sig { name: "_small_pet_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The animal the line names, so a cat question is answered about a cat and not about a dog.
///
/// "Can cats eat tuna" was answered "yes, and it is what a poorly dog is fed on": the food was
/// keyed, the animal was not. One word, three forms, and every reply uses them.
pub fn _pet_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pointed_at = V::Undef;
    v_text = { let o234 = rt::get(&{ let o236 = v_understood.clone(); if rt::truthy(&o236) { o236 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o234) { o234 } else { rt::k(K + 3 /*  */).clone() } };
    v_pointed_at = { let o237 = rt::get(&{ let o239 = v_understood.clone(); if rt::truthy(&o239) { o239 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 97 /* animal_in_hand */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&v_pointed_at) {
        if rt::truthy(&rt::method(&v_pointed_at, "startswith", &[rt::k(K + 98).clone()], &[])?) {
            return Ok({ let mut d240 = rt::Dict::default();
rt::dict_put(&mut d240, rt::k(K + 99 /* one */).clone(), rt::k(K + 100 /* a cat */).clone())?;
rt::dict_put(&mut d240, rt::k(K + 101 /* kind */).clone(), rt::k(K + 27 /* cat */).clone())?;
rt::dict_put(&mut d240, rt::k(K + 102 /* they */).clone(), rt::k(K + 103 /* cats */).clone())?;
V::dict(d240) });
        }
        if rt::truthy(&rt::method(&v_pointed_at, "startswith", &[rt::k(K + 104).clone()], &[])?) {
            return Ok({ let mut d241 = rt::Dict::default();
rt::dict_put(&mut d241, rt::k(K + 99 /* one */).clone(), rt::k(K + 105 /* a rabbit */).clone())?;
rt::dict_put(&mut d241, rt::k(K + 101 /* kind */).clone(), rt::k(K + 20 /* rabbit */).clone())?;
rt::dict_put(&mut d241, rt::k(K + 102 /* they */).clone(), rt::k(K + 106 /* rabbits */).clone())?;
V::dict(d241) });
        }
        if rt::truthy(&rt::method(&v_pointed_at, "startswith", &[rt::k(K + 107).clone()], &[])?) {
            return Ok({ let mut d242 = rt::Dict::default();
rt::dict_put(&mut d242, rt::k(K + 99 /* one */).clone(), rt::k(K + 108 /* a dog */).clone())?;
rt::dict_put(&mut d242, rt::k(K + 101 /* kind */).clone(), rt::k(K + 109 /* dog */).clone())?;
rt::dict_put(&mut d242, rt::k(K + 102 /* they */).clone(), rt::k(K + 110 /* dogs */).clone())?;
V::dict(d242) });
        }
        v_text = v_pointed_at.clone();
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 111 /* \\b(cat|cats|kitten|kittens)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok({ let mut d243 = rt::Dict::default();
rt::dict_put(&mut d243, rt::k(K + 99 /* one */).clone(), rt::k(K + 100 /* a cat */).clone())?;
rt::dict_put(&mut d243, rt::k(K + 101 /* kind */).clone(), rt::k(K + 27 /* cat */).clone())?;
rt::dict_put(&mut d243, rt::k(K + 102 /* they */).clone(), rt::k(K + 103 /* cats */).clone())?;
V::dict(d243) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok({ let mut d244 = rt::Dict::default();
rt::dict_put(&mut d244, rt::k(K + 99 /* one */).clone(), rt::k(K + 105 /* a rabbit */).clone())?;
rt::dict_put(&mut d244, rt::k(K + 101 /* kind */).clone(), rt::k(K + 20 /* rabbit */).clone())?;
rt::dict_put(&mut d244, rt::k(K + 102 /* they */).clone(), rt::k(K + 106 /* rabbits */).clone())?;
V::dict(d244) });
    }
    return Ok({ let mut d245 = rt::Dict::default();
rt::dict_put(&mut d245, rt::k(K + 99 /* one */).clone(), rt::k(K + 108 /* a dog */).clone())?;
rt::dict_put(&mut d245, rt::k(K + 101 /* kind */).clone(), rt::k(K + 109 /* dog */).clone())?;
rt::dict_put(&mut d245, rt::k(K + 102 /* they */).clone(), rt::k(K + 110 /* dogs */).clone())?;
V::dict(d245) });
}
static SIG__pet_words: rt::Sig = rt::Sig { name: "_pet_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Fast or laboured breathing is an emergency, for whichever animal the line named.
///
/// A panting dog is a dog cooling down - after a run, on a warm night, at a strange noise - so
/// "my dog is panting", "my dog keeps panting" and "my old dog is panting" decline this entry
/// and keep whatever answer main had. A cat that pants is a vet call, because a cat has no
/// reason to pant, and so is either animal once the line says what the breathing is doing.
pub fn _breathing_fast(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    v_text = { let o246 = rt::get(&{ let o248 = v_understood.clone(); if rt::truthy(&o248) { o248 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o246) { o246 } else { rt::k(K + 3 /*  */).clone() } };
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    if (rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "dog") && rt::truthy(&rt::method(&rt::g(n::G__IS_PANTING), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__BREATHING_ITSELF), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 112), "format", &[], &{ let mut w249: Vec<(&'static str, V)> = Vec::new(); w249.extend(rt::keywords(&v_pet)?); w249 })?);
}
static SIG__breathing_fast: rt::Sig = rt::Sig { name: "_breathing_fast", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a pet these answers are not written for.
pub fn _other_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o250 = rt::get(&{ let o252 = v_understood.clone(); if rt::truthy(&o252) { o252 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o250) { o250 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r253 = false;
    'g253: for x254 in rt::iter(&rt::g(n::G_OTHER_PETS))? {
    let v_word = x254;
    if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r253 = true; break 'g253; }
    }
r253 }));
}
static SIG__other_pet: rt::Sig = rt::Sig { name: "_other_pet", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A cut on a pet, about the animal the line named: a cat is not "him".
pub fn _pet_wound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::method(&rt::g(n::G_PET_WOUND_REPLY), "format", &[], &{ let mut w255: Vec<(&'static str, V)> = Vec::new(); w255.extend(rt::keywords(&self::_pet_words(&[v_understood.clone()])?)?); w255 })?);
}
static SIG__pet_wound: rt::Sig = rt::Sig { name: "_pet_wound", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line states the animal has already been neutered, and asks nothing.
pub fn _the_neuter_is_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    v_read = { let o257 = v_understood.clone(); if rt::truthy(&o257) { o257 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l258: Vec<V> = Vec::new();
    for x259 in rt::iter(rt::k(K + 113))? {
    let v_key = x259;
    l258.push(rt::str(&{ let o260 = rt::get(&v_read, &v_key)?; if rt::truthy(&o260) { o260 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l258 })?)?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__NEUTER_ALREADY_DONE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NEUTER_NOT_DONE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__NEUTER_STILL_ASKED), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_neuter_is_done: rt::Sig = rt::Sig { name: "_the_neuter_is_done", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line's own words, for reading the sex of the animal it is about.
pub fn _the_sex_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    v_read = { let o262 = v_understood.clone(); if rt::truthy(&o262) { o262 } else { V::dict(rt::Dict::default()) } };
    return Ok(rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l263: Vec<V> = Vec::new();
    for x264 in rt::iter(rt::k(K + 114))? {
    let v_key = x264;
    l263.push(rt::str(&{ let o265 = rt::get(&v_read, &v_key)?; if rt::truthy(&o265) { o265 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l263 })?)?);
}
static SIG__the_sex_words: rt::Sig = rt::Sig { name: "_the_sex_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the animal the line is about is male, female, or not said.
///
/// The operation word carries it as well as the pronouns: a person says a cat was spayed, not
/// castrated, and the reply used to call a spayed queen "he" and her hormones "his".
pub fn _the_neuter_sex(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = self::_the_sex_words(&[v_understood.clone()])?;
    'l268: for x266 in rt::iter(&rt::slice(&{ let o267 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o267) { o267 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x266;
        let z269 = rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o270 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o270) { o270 } else { rt::k(K + 3 /*  */).clone() } })?)?;
        rt::iadd(&mut v_said, &z269)?;
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 115).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 116 /* female */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 117 /* \\b(tom|castrat\\w*|buck|he|hes|he's|him|his|boy|male|sire)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 118 /* male */).clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_neuter_sex: rt::Sig = rt::Sig { name: "_the_neuter_sex", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What being neutered does and does not change, for the animal and the behaviour in hand.
pub fn _the_neuter_is_done_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_sex = V::Undef;
    let mut v_subj = V::Undef;
    let mut v_poss = V::Undef;
    let mut v_them = V::Undef;
    let mut v_who = V::Undef;
    let mut v_behaviour = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o271 = rt::get(&{ let o273 = v_understood.clone(); if rt::truthy(&o273) { o273 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o271) { o271 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    'l276: for x274 in rt::iter(&rt::slice(&{ let o275 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o275) { o275 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x274;
        let z277 = rt::add(&rt::lower(&{ let o278 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 3 /*  */).clone() } })?, rt::k(K + 0 /*   */))?;
        rt::iadd(&mut v_said, &z277)?;
    }
    v_animal = rt::index(&self::_the_animal(&[v_understood.clone()])?, rt::k(K + 101 /* kind */))?;
    if rt::eq_str(&v_animal, "animal") {
        'l280: for x279 in rt::iter(&rt::g(n::G__ANI_KIND))? {
            let w281 = x279;
            let u281 = rt::unpack(&w281, 2)?;
            v_kind = u281[0].clone();
            v_words = u281[1].clone();
            if { let mut r282 = false;
            'g282: for x283 in rt::iter(&v_words)? {
            let v_word = x283;
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 19 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_said.clone()], &[])?) { r282 = true; break 'g282; }
            }
r282 } {
                v_animal = v_kind.clone();
                break 'l280;
            }
        }
    }
    v_sex = self::_the_neuter_sex(&[v_memory.clone(), v_understood.clone()])?;
    v_subj = rt::method(&{ let mut d284 = rt::Dict::default();
rt::dict_put(&mut d284, rt::k(K + 116 /* female */).clone(), rt::k(K + 120 /* she */).clone())?;
rt::dict_put(&mut d284, rt::k(K + 118 /* male */).clone(), rt::k(K + 121 /* he */).clone())?;
V::dict(d284) }, "get", &[v_sex.clone(), rt::k(K + 102 /* they */).clone()], &[])?;
    v_poss = rt::method(&{ let mut d285 = rt::Dict::default();
rt::dict_put(&mut d285, rt::k(K + 116 /* female */).clone(), rt::k(K + 122 /* her */).clone())?;
rt::dict_put(&mut d285, rt::k(K + 118 /* male */).clone(), rt::k(K + 123 /* his */).clone())?;
V::dict(d285) }, "get", &[v_sex.clone(), rt::k(K + 124 /* their */).clone()], &[])?;
    v_them = rt::method(&{ let mut d286 = rt::Dict::default();
rt::dict_put(&mut d286, rt::k(K + 116 /* female */).clone(), rt::k(K + 122 /* her */).clone())?;
rt::dict_put(&mut d286, rt::k(K + 118 /* male */).clone(), rt::k(K + 125 /* him */).clone())?;
V::dict(d286) }, "get", &[v_sex.clone(), rt::k(K + 126 /* them */).clone()], &[])?;
    v_who = rt::method(&{ let mut d287 = rt::Dict::default();
rt::dict_put(&mut d287, rt::k(K + 116 /* female */).clone(), rt::k(K + 120 /* she */).clone())?;
rt::dict_put(&mut d287, rt::k(K + 118 /* male */).clone(), rt::k(K + 121 /* he */).clone())?;
V::dict(d287) }, "get", &[v_sex.clone(), rt::k(K + 127 /* the cat */).clone()], &[])?;
    v_behaviour = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NEUTER_BEHAVIOUR), "search", &[v_said.clone()], &[])?));
    if (rt::eq_str(&v_animal, "cat") && rt::truthy(&v_behaviour)) {
        return Ok(rt::rem(rt::k(K + 128), &V::tuple(vec![v_who.clone(), v_who.clone()]))?);
    }
    if rt::eq_str(&v_animal, "cat") {
        return Ok(rt::rem(rt::k(K + 129), &v_poss)?);
    }
    if (rt::eq_str(&v_animal, "dog") && rt::truthy(&v_behaviour)) {
        return Ok(rt::rem(rt::k(K + 130), &V::tuple(vec![v_them.clone(), v_them.clone()]))?);
    }
    if rt::eq_str(&v_animal, "dog") {
        return Ok(rt::k(K + 131).clone());
    }
    if rt::eq_str(&v_animal, "rabbit") {
        return Ok(rt::k(K + 132).clone());
    }
    return Ok(rt::k(K + 133).clone());
}
static SIG__the_neuter_is_done_reply: rt::Sig = rt::Sig { name: "_the_neuter_is_done_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// When to have an animal neutered, about the animal the line named.
pub fn _pet_neuter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l288: Vec<V> = Vec::new();
    for x289 in rt::iter(rt::k(K + 134))? {
    let v_key = x289;
    l288.push(rt::str(&{ let o290 = rt::get(&{ let o292 = v_understood.clone(); if rt::truthy(&o292) { o292 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o290) { o290 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l288 })?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G__NEUTER_THE_DAY_OR_AFTER), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 135 /* \\b(should|when|what age|how old)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NEUTER_HOW_TO_TELL), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 136 /* \\b(neutered|spayed|castrated|the snip|done)\\b */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NEUTER_BEHAVIOUR), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 137).clone());
    }
    if (rt::truthy(&self::_the_neuter_is_done(&[v_understood.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G__NEUTER_NOT_YET), "search", &[v_said.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G__NEUTER_ALSO_ABOUT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NEUTER_BEHAVIOUR), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(self::_the_neuter_is_done_reply(&[v_memory.clone(), v_understood.clone()])?);
    }
    v_text = { let o293 = rt::get(&{ let o295 = v_understood.clone(); if rt::truthy(&o295) { o295 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o293) { o293 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 138).clone(), v_text.clone()], &[])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 139).clone(), v_text.clone()], &[])?) {
            return Ok(rt::k(K + 140).clone());
        }
        return Ok(rt::k(K + 141).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 142).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 143).clone(), v_text.clone()], &[])?) {
        v_pet = self::_pet_words(&[v_understood.clone()])?;
        return Ok(rt::method(rt::k(K + 144), "format", &[], &{ let mut w296: Vec<(&'static str, V)> = Vec::new(); w296.extend(rt::keywords(&v_pet)?); w296 })?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 145 /* \\b(cat|cats|kitten|kittens|moggy)\\b */).clone(), v_text.clone()], &[])?) {
        if rt::eq_str(&self::_the_neuter_sex(&[v_memory.clone(), v_understood.clone()])?, "male") {
            return Ok(rt::k(K + 146).clone());
        }
        if rt::eq_str(&self::_the_neuter_sex(&[v_memory.clone(), v_understood.clone()])?, "female") {
            return Ok(rt::k(K + 147).clone());
        }
        return Ok(rt::k(K + 148).clone());
    }
    return Ok(rt::k(K + 149).clone());
}
static SIG__pet_neuter: rt::Sig = rt::Sig { name: "_pet_neuter", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same question for a dog and for a cat, in the words each owner needs.
pub fn _paw_licking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&rt::index(&self::_pet_words(&[v_understood.clone()])?, rt::k(K + 101 /* kind */))?, "cat") {
        return Ok(rt::g(n::G_CAT_PAW_LICK_REPLY));
    }
    return Ok(rt::g(n::G_DOG_PAW_LICK_REPLY));
}
static SIG__paw_licking: rt::Sig = rt::Sig { name: "_paw_licking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Cooked bone advice, about the animal the line named.
pub fn _bone_hazard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 150), "format", &[], &{ let mut w297: Vec<(&'static str, V)> = Vec::new(); w297.extend(rt::keywords(&v_pet)?); w297 })?);
}
static SIG__bone_hazard: rt::Sig = rt::Sig { name: "_bone_hazard", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Raw meat is a bacteria question, and the answer has to be about the pet in the line.
pub fn _raw_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 151), "format", &[], &{ let mut w298: Vec<(&'static str, V)> = Vec::new(); w298.extend(rt::keywords(&v_pet)?); w298 })?);
}
static SIG__raw_meat: rt::Sig = rt::Sig { name: "_raw_meat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _grapes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 152), "format", &[], &{ let mut w299: Vec<(&'static str, V)> = Vec::new(); w299.extend(rt::keywords(&v_pet)?); w299 })?);
}
static SIG__grapes: rt::Sig = rt::Sig { name: "_grapes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer for a named food: a word of caution, a yes, or a pointer to the bad list.
///
/// Every reply is one template with {one}, {kind} and {they} in it, so the animal the line
/// named is the animal the answer is about. Nothing else in the text is a brace.
pub fn _can_pet_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_named = V::Undef;
    let mut v_food = V::Undef;
    let mut v_how = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 153 /* [^a-z' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&{ let o300 = rt::get(&{ let o302 = v_understood.clone(); if rt::truthy(&o302) { o302 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    v_named = { static SIG: rt::Sig = rt::Sig { name: "named", params: &["food"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    if { let mut r303 = false;
    'g303: for x304 in rt::iter(&v_words)? {
    let v_word = x304;
    if (rt::eq(&v_word, &v_food) || (rt::gt(&V::int(rt::len(&v_food)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "startswith", &[v_food.clone()], &[])?))) { r303 = true; break 'g303; }
    }
r303 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&v_food, rt::k(K + 0 /*   */))? && rt::contains(&v_text, &v_food)?)));
}) };
    'l306: for x305 in rt::iter(&rt::method(&rt::g(n::G_CAUTION_FOODS), "items", &[], &[])?)? {
        let w307 = x305;
        let u307 = rt::unpack(&w307, 2)?;
        v_food = u307[0].clone();
        v_how = u307[1].clone();
        if rt::truthy(&rt::call(&v_named.clone(), &[v_food.clone()], &[])?) {
            return Ok(rt::method(&rt::add(rt::k(K + 154 /* Careful:  */), &v_how)?, "format", &[], &{ let mut w308: Vec<(&'static str, V)> = Vec::new(); w308.extend(rt::keywords(&v_pet)?); w308 })?);
        }
    }
    'l310: for x309 in rt::iter(&rt::method(&rt::g(n::G_SAFE_FOODS), "items", &[], &[])?)? {
        let w311 = x309;
        let u311 = rt::unpack(&w311, 2)?;
        v_food = u311[0].clone();
        v_how = u311[1].clone();
        if rt::truthy(&rt::call(&v_named.clone(), &[v_food.clone()], &[])?) {
            return Ok(rt::method(&rt::add(&rt::add(rt::k(K + 155 /* Yes:  */), &v_how)?, rt::k(K + 156))?, "format", &[], &{ let mut w312: Vec<(&'static str, V)> = Vec::new(); w312.extend(rt::keywords(&v_pet)?); w312 })?);
        }
    }
    return Ok(rt::k(K + 157).clone());
}
static SIG__can_pet_eat: rt::Sig = rt::Sig { name: "_can_pet_eat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is one animal getting at the other animal's dinner.
pub fn _one_pets_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory_or_understood = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    v_read = if !rt::is_none(&v_understood) { v_understood.clone() } else { v_memory_or_understood.clone() };
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[{ let o313 = rt::get(&{ let o315 = v_read.clone(); if rt::truthy(&o315) { o315 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o313) { o313 } else { rt::k(K + 1).clone() } }], &[])?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r316 = false;
    'g316: for x317 in rt::iter(&rt::g(n::G__OTHER_PETS_DINNER))? {
    let v_phrase = x317;
    if rt::contains(&v_words, &{ let mut s318 = String::new(); s318.push_str(" "); rt::push_str(&mut s318, &v_phrase); s318.push_str(" "); V::from(s318) })? { r316 = true; break 'g316; }
    }
r316 } {
        return Ok(V::Bool(false));
    }
    if { let mut r319 = false;
    'g319: for x320 in rt::iter(&rt::g(n::G__A_PERSON_DID_IT))? {
    let v_person = x320;
    if rt::contains(&v_words, &{ let mut s321 = String::new(); s321.push_str(" "); rt::push_str(&mut s321, &v_person); s321.push_str(" "); V::from(s321) })? { r319 = true; break 'g319; }
    }
r319 } {
        return Ok(V::Bool(false));
    }
    if { let mut r322 = false;
    'g322: for x323 in rt::iter(&rt::g(n::G__THE_ANIMAL_IS_ILL))? {
    let v_word = x323;
    if rt::contains(&v_words, &{ let mut s324 = String::new(); s324.push_str(" "); rt::push_str(&mut s324, &v_word); s324.push_str(" "); V::from(s324) })? { r322 = true; break 'g322; }
    }
r322 } {
        return Ok(V::Bool(false));
    }
    if { let mut r325 = false;
    'g325: for x326 in rt::iter(&rt::g(n::G__DINNER_STOPPED))? {
    let v_word = x326;
    if rt::contains(&v_words, &{ let mut s327 = String::new(); s327.push_str(" "); rt::push_str(&mut s327, &v_word); s327.push_str(" "); V::from(s327) })? { r325 = true; break 'g325; }
    }
r325 } {
        return Ok(V::Bool(true));
    }
    if { let mut r328 = false;
    'g328: for x329 in rt::iter(&rt::g(n::G__DINNER_ASKED_OR_REFUSED))? {
    let v_phrase = x329;
    if rt::contains(&v_words, &{ let mut s330 = String::new(); s330.push_str(" "); rt::push_str(&mut s330, &v_phrase); s330.push_str(" "); V::from(s330) })? { r328 = true; break 'g328; }
    }
r328 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r331 = false;
    'g331: for x332 in rt::iter(&rt::g(n::G__DINNER_TAKEN))? {
    let v_word = x332;
    if rt::contains(&v_words, &{ let mut s333 = String::new(); s333.push_str(" "); rt::push_str(&mut s333, &v_word); s333.push_str(" "); V::from(s333) })? { r331 = true; break 'g331; }
    }
r331 }));
}
static SIG__one_pets_dinner: rt::Sig = rt::Sig { name: "_one_pets_dinner", params: &["memory_or_understood", "understood"], positional: 2, vararg: false, kwarg: false };

/// Hot or cold: a rabbit needs different things in each, and both are asked as "keep it ...".
pub fn _rabbit_weather(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o334 = rt::get(&{ let o336 = v_understood.clone(); if rt::truthy(&o336) { o336 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o334) { o334 } else { rt::k(K + 1).clone() } }], &[])?;
    if rt::meets(&rt::const_set(rt::k(K + 158), true), &v_words)? {
        return Ok(rt::k(K + 159).clone());
    }
    return Ok(rt::k(K + 160).clone());
}
static SIG__rabbit_weather: rt::Sig = rt::Sig { name: "_rabbit_weather", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The noise answer, with the animal the line named in it.
///
/// A cat and a dog are frightened of a vacuum cleaner in much the same way, so this is one
/// template with {one} and {they} in it rather than a dog answer read out to a cat owner.
pub fn _noise_fear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 161), "format", &[], &[("one", rt::index(&v_pet, rt::k(K + 99 /* one */))?)])?);
}
static SIG__noise_fear: rt::Sig = rt::Sig { name: "_noise_fear", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the nearest turn that names anyone names a pet.
///
/// "my dog is at the beach" then "he drank sea water" is the dog, so a pet from a turn or two
/// back still counts. But "my son was at the beach" then "he drank sea water" is the son, and
/// taking any pet from the last three turns sent a person to the vet. So the nearest line that
/// names a pet or a person decides, and a pronoun decides nothing either way.
pub fn _pet_in_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![{ let o337 = rt::get(&{ let o339 = v_understood.clone(); if rt::truthy(&o339) { o339 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o337) { o337 } else { rt::k(K + 3 /*  */).clone() } }]);
    let z340 = V::list({ let mut l341: Vec<V> = Vec::new();
    for x342 in rt::iter(&rt::slice(&{ let o343 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o343) { o343 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x342;
    l341.push(rt::lower(&{ let o344 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 3 /*  */).clone() } })?);
    }
l341 });
    rt::iadd(&mut v_said, &z340)?;
    'l346: for x345 in rt::iter(&rt::b(B::reversed, &[v_said.clone()], &[])?)? {
        v_line = x345;
        if rt::truthy(&rt::method(&rt::g(n::G_PET_NAMED), "search", &[v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PERSON_NAMED), "search", &[v_line.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__pet_in_the_talk: rt::Sig = rt::Sig { name: "_pet_in_the_talk", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line with the chat's animal in place of a bare pronoun, or "".
///
/// "my dog is 8 and a bit overweight" / "can he have cheese" is the dog's question, but the
/// second line names no animal, so the pet rows cannot reach it and the cooking rows answer it
/// as an omelette. The same goes for a rabbit and a carrot, and for a cat that will not drink.
/// Only a line that asks about food or drink and whose nearest named person or animal is a pet
/// is rewritten: a person's "can he have cheese" is left to the cooking rows.
pub fn the_animal_follow_up_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_animal = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o347 = v_text.clone(); if rt::truthy(&o347) { o347 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_PET_NAMED), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__FOOD_OR_DRINK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_pronoun = rt::b(B::re_search, &[rt::k(K + 162 /* \\b(?:he|she|him|her)\\b */).clone(), v_said.clone()], &[])?;
    if rt::is_none(&v_pronoun) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    v_recent = V::list({ let mut l348: Vec<V> = Vec::new();
    for x349 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o350 = v_turns.clone(); if rt::truthy(&o350) { o350 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
    let v_turn = x349;
    l348.push(rt::lower(&rt::str(&{ let o351 = rt::get(&{ let o353 = v_turn.clone(); if rt::truthy(&o353) { o353 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* user */))?; if rt::truthy(&o351) { o351 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l348 });
    'l355: for x354 in rt::iter(&rt::add(&V::list(vec![v_said.clone()]), &v_recent)?)? {
        v_line = x354;
        v_named = rt::method(&rt::g(n::G__ANIMAL_IN_A_TURN), "search", &[v_line.clone()], &[])?;
        if !rt::is_none(&v_named) {
            v_word = rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
            v_animal = rt::method(&rt::g(n::G__ONE_ANIMAL), "get", &[v_word.clone(), rt::method(&v_word, "rstrip", &[rt::k(K + 95 /* s */).clone()], &[])?], &[])?;
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_pronoun, "start", &[], &[])?, &V::None)?, rt::k(K + 163 /* my  */))?, &v_animal)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_said, &rt::method(&v_pronoun, "end", &[], &[])?, &V::None, &V::None)?)?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__PERSON_IN_A_TURN), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG_the_animal_follow_up_line: rt::Sig = rt::Sig { name: "the_animal_follow_up_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "How do I get my cat to drink more" - the encourage-it question, which the amount answer
/// never met. Cats in particular take most of their water from food, so the tips differ.
pub fn _pet_drink_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    let mut v_text = V::Undef;
    if !rt::truthy(&self::_pet_in_the_talk(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    v_text = { let o356 = rt::get(&{ let o358 = v_understood.clone(); if rt::truthy(&o358) { o358 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o356) { o356 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 164 /* dehydrat|how do i know|drinking enough|signs?\\b */).clone(), v_text.clone()], &[])?) {
        if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "cat") {
            return Ok(rt::k(K + 165).clone());
        }
        return Ok(rt::k(K + 166).clone());
    }
    if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "cat") {
        return Ok(rt::k(K + 167).clone());
    }
    return Ok(rt::k(K + 168).clone());
}
static SIG__pet_drink_more: rt::Sig = rt::Sig { name: "_pet_drink_more", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pet that has drunk salt water needs the vet, and only a pet's line says so.
///
/// The salt is the danger, not the amount, so this answer is "ring the vet now" rather than the
/// thirst answer that tells the owner to measure the bowl. It was keyed on "sea water" and
/// "drank" with no animal anywhere, so "i drank salt water at the beach", "my son swallowed sea
/// water" and "is sea water safe to drink" were all told to ring the vet for a dog that was not
/// there. The animal has to be in the line - or in the last few turns, because "he drank sea
/// water" after "my dog is at the beach" is still the dog.
pub fn _pet_salt_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    if !rt::truthy(&self::_pet_in_the_talk(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 169), "format", &[], &{ let mut w359: Vec<(&'static str, V)> = Vec::new(); w359.extend(rt::keywords(&v_pet)?); w359 })?);
}
static SIG__pet_salt_water: rt::Sig = rt::Sig { name: "_pet_salt_water", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pet that will not drink, kept apart from one that drinks too much.
///
/// The thirst answer measured how much a pet drinks; read out to "my dog won't drink water" it
/// tells someone their worried dog is drinking too much. Not drinking is the opposite worry, and
/// the useful answer is the check list and how long to wait before ringing the vet, in the terms
/// of the animal the line names: a rabbit and a guinea pig are not small dogs, and a rabbit that
/// stops drinking is the one that cannot wait.
pub fn _pet_not_drinking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    v_text = { let o360 = rt::get(&{ let o362 = v_understood.clone(); if rt::truthy(&o362) { o362 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o360) { o360 } else { rt::k(K + 3 /*  */).clone() } };
    if !(rt::truthy(&self::_pet_in_the_talk(&[v_memory.clone(), v_understood.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_SMALL_PETS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 170).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SMALL_PETS), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 171).clone());
    }
    if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "cat") {
        return Ok(rt::k(K + 172).clone());
    }
    return Ok(rt::k(K + 173).clone());
}
static SIG__pet_not_drinking: rt::Sig = rt::Sig { name: "_pet_not_drinking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How much a pet drinks, in the numbers for the animal the line named.
///
/// A cat on wet food drinks very little and one on dry food drinks a lot, so the dog's 100ml a
/// kilo read out to a cat owner is the wrong fact about the wrong animal.
pub fn _pet_thirst(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "cat") {
        return Ok(rt::k(K + 174).clone());
    }
    return Ok(rt::k(K + 175).clone());
}
static SIG__pet_thirst: rt::Sig = rt::Sig { name: "_pet_thirst", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A limp, for the animal that has it.
///
/// "Lead walks" is the dog answer, and a cat owner read out of it cannot tell what to do with a
/// cat, so the rest is the same and the keeping-still half follows the animal.
pub fn _pet_limp(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    let mut v_rest = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__SMALL_PET_NAMED), "search", &[{ let o363 = rt::get(&{ let o365 = v_understood.clone(); if rt::truthy(&o365) { o365 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o363) { o363 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) {
        v_rest = rt::k(K + 176).clone();
    } else {
        if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "cat") {
            v_rest = rt::k(K + 177).clone();
        } else {
            if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "rabbit") {
                v_rest = rt::k(K + 178).clone();
            } else {
                v_rest = rt::k(K + 179).clone();
            }
        }
    }
    return Ok(rt::method(rt::k(K + 180), "format", &[], &[("rest", v_rest.clone())])?);
}
static SIG__pet_limp: rt::Sig = rt::Sig { name: "_pet_limp", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How this animal is picked up, said for the animal the line names.
pub fn _small_pet_handling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_more = V::Undef;
    v_text = { let o366 = rt::get(&{ let o368 = v_understood.clone(); if rt::truthy(&o368) { o368 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o366) { o366 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G__A_GUINEA_SAID), "search", &[v_text.clone()], &[])?) {
        v_lead = rt::k(K + 181).clone();
        v_more = rt::k(K + 3 /*  */).clone();
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__A_RODENT_SAID), "search", &[v_text.clone()], &[])?) {
            v_lead = rt::k(K + 182).clone();
            v_more = rt::k(K + 3 /*  */).clone();
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G__A_FERRET_SAID), "search", &[v_text.clone()], &[])?) {
                v_lead = rt::k(K + 183).clone();
                v_more = rt::k(K + 3 /*  */).clone();
            } else {
                v_lead = rt::k(K + 184).clone();
                v_more = rt::k(K + 185).clone();
            }
        }
    }
    return Ok(rt::add(&rt::add(&rt::add(&v_lead, rt::k(K + 186))?, &v_more)?, rt::k(K + 50 /* . */))?);
}
static SIG__small_pet_handling: rt::Sig = rt::Sig { name: "_small_pet_handling", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless this is a plain how-to-hold line about a small animal that is not a rabbit.
pub fn _a_plain_hold_is_the_rodents_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o369 = rt::get(&{ let o371 = v_understood.clone(); if rt::truthy(&o371) { o371 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o369) { o369 } else { rt::k(K + 3 /*  */).clone() } };
    if (rt::truthy(&rt::method(&rt::g(n::G__A_RABBIT_SAID), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_FERRET_SAID), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_RODENT_OR_GUINEA), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_HURT_OR_FRIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_HOW_TO_HOLD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_WONT_BE_HELD), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_plain_hold_is_the_rodents_card: rt::Sig = rt::Sig { name: "_a_plain_hold_is_the_rodents_card", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A bird's life for a line that says life; None (pass) for the same bird on a plate.
pub fn _bird_lifespan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_say = V::Undef;
    v_say = { static SIG: rt::Sig = rt::Sig { name: "say", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let o372 = rt::get(&{ let o374 = v_understood.clone(); if rt::truthy(&o374) { o374 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o372) { o372 } else { rt::k(K + 3 /*  */).clone() } };
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__LIFE_SAID), "search", &[rt::lower(&v_said)?], &[])?) { v_reply.clone() } else { V::None });
}) };
    return Ok(v_say.clone());
}
static SIG__bird_lifespan: rt::Sig = rt::Sig { name: "_bird_lifespan", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// False for a line that gives a weight: "how long does a 5kg chicken take".
///
/// A chicken is a bird and a dinner, and the lifespan row read its weight as a life: the
/// answer to a five kilo chicken was how long a hen lives. The storage words in
/// _LIFESPAN_AVOID do not cover this, because the line says nothing about keeping it - the
/// weight alone is what says the line is in the kitchen.
pub fn _not_a_weight_of_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_weight(&[v_understood.clone()])?)));
}
static SIG__not_a_weight_of_food: rt::Sig = rt::Sig { name: "_not_a_weight_of_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One entry per animal, so a second animal in the same conversation is a new subject.
///
/// A single entry for the whole table was answered, but the composer reads a follow-up as a
/// part of the last answer and narrows it: "how long do dogs live", then "how long does a cat
/// live" came back as "10 to 13 years." - the dog's figure, about a cat. An entry of its own
/// for each animal is what makes the line with a different animal in it answer itself.
pub fn _lifespan_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_out = V::Undef;
    v_out = V::list({ let mut l375: Vec<V> = Vec::new();
    for x376 in rt::iter(&rt::g(n::G__PET_LIFESPAN))? {
    let u377 = rt::unpack(&x376, 2)?;
    let v_names = u377[0].clone();
    let v_reply = u377[1].clone();
    l375.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 187 /* pet-lifespan- */), &rt::method(&rt::index(&v_names, &V::Int(0))?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 188 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g(n::G__LIFESPAN_ASK), v_names.clone()]), if rt::contains(&rt::g(n::G__BIRD_ALSO_MEAT), &rt::index(&v_names, &V::Int(0))?)? { self::_bird_lifespan(&[v_reply.clone()])? } else { v_reply.clone() }, rt::g(n::G__LIFESPAN_AVOID), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_weight_of_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l375 });
    let _ = rt::method(&v_out, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 189 /* pet-lifespan */).clone(), V::tuple(vec![rt::g(n::G__LIFESPAN_ASK), rt::k(K + 190).clone()]), rt::g(n::G__LIFESPAN_UNKNOWN), rt::g(n::G__LIFESPAN_AVOID), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    return Ok(v_out.clone());
}
static SIG__lifespan_entries: rt::Sig = rt::Sig { name: "_lifespan_entries", params: &[], positional: 0, vararg: false, kwarg: false };

/// False when the line is naming a cat, so the season-and-pregnancy row stands down.
pub fn _not_a_named_cat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o378 = rt::get(&{ let o380 = v_understood.clone(); if rt::truthy(&o380) { o380 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o378) { o378 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_SEASON_WORD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l382: for x381 in rt::iter(&rt::method(&rt::g(n::G__CALLED_NAME), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x381;
        if !rt::contains(&rt::g(n::G__CALLED_NOT_A_NAME_AT_HOME), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_named_cat: rt::Sig = rt::Sig { name: "_not_a_named_cat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names a cat, kittens or a litter: what the newborn row is about.
pub fn _a_cat_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o383 = rt::get(&{ let o385 = v_understood.clone(); if rt::truthy(&o385) { o385 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o383) { o383 } else { rt::k(K + 3 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G__A_CAT_IN_THE_LINE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_cat_in_the_line: rt::Sig = rt::Sig { name: "_a_cat_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a care question about one cat, which the kitten-care row answers.
pub fn _a_litter_is_what_is_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(&rt::lower(&rt::str(&{ let o386 = rt::get(&{ let o388 = v_understood.clone(); if rt::truthy(&o388) { o388 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o386) { o386 } else { rt::k(K + 3 /*  */).clone() } }))?, "replace", &[rt::k(K + 191 /* ’ */).clone(), rt::k(K + 192 /* ' */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_NEWBORN_WORD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_CARE_PHRASE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_litter_is_what_is_asked_about: rt::Sig = rt::Sig { name: "_a_litter_is_what_is_asked_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The condolence, or nothing when this line does not say a pet has died.
pub fn _pet_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o392 = rt::get(&{ let o394 = v_understood.clone(); if rt::truthy(&o394) { o394 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o392) { o392 } else { { let o389 = rt::get(&{ let o391 = v_understood.clone(); if rt::truthy(&o391) { o391 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o389) { o389 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_said) {
        return Ok(rt::g(n::G_LOSS_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DEAD_NOT_THE_PET), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PET_ATE_OR_ILL), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_PET_IS_DYING), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&self::_a_death_the_line_does_not_name(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(rt::g(n::G_PREY_DEATH_REPLY));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__LOSS_SAID), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PUT_TO_SLEEP), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_LOSS_REPLY));
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__pet_loss: rt::Sig = rt::Sig { name: "_pet_loss", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The person's own last line and the bot's answer to it, as one piece of text.
pub fn _the_line_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    'l397: for x395 in rt::iter(&rt::b(B::reversed, &[{ let o396 = v_turns.clone(); if rt::truthy(&o396) { o396 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x395;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l397;
        }
        return Ok(rt::rem(rt::k(K + 193 /* %s %s */), &V::tuple(vec![{ let o398 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o398) { o398 } else { rt::k(K + 3 /*  */).clone() } }, { let o399 = rt::get(&v_turn, rt::k(K + 194 /* bot */))?; if rt::truthy(&o399) { o399 } else { rt::k(K + 3 /*  */).clone() } }]))?);
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_line_above: rt::Sig = rt::Sig { name: "_the_line_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the death is the prey's: a bare pronoun, a named prey, or one said again.
pub fn _a_death_the_line_does_not_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_above = V::Undef;
    v_above = rt::lower(&self::_the_line_above(&[v_memory.clone()])?)?;
    if !rt::truthy(&v_above) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__PREY_NAMED), "search", &[v_above.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__BRINGING_IT_IN), "search", &[v_above.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PREY_NAMED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMAL_OF_THEIRS), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_REPEATED_DEATH), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BARE_DEATH), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__THE_ANIMAL_IS_NAMED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_death_the_line_does_not_name: rt::Sig = rt::Sig { name: "_a_death_the_line_does_not_name", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The recall routine, or nothing when the line is asking what the dog is called.
pub fn _dog_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::str(&{ let o400 = rt::get(&{ let o402 = v_understood.clone(); if rt::truthy(&o402) { o402 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o400) { o400 } else { rt::k(K + 3 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__NAME_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_named = rt::method(&rt::g(n::G__CALLED_NAME), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_named) && !rt::contains(&rt::g(n::G__CALLED_NOT_A_NAME), &rt::method(&v_named, "group", &[V::Int(1)], &[])?)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::g(n::G__DOG_RECALL_REPLY));
}
static SIG__dog_recall: rt::Sig = rt::Sig { name: "_dog_recall", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is telling the bot what the animal is called.
///
/// "calling" is the word for a cat in season, and a key phrase is matched word by word through
/// the loose forms, so "is called tom" reached "calling" on the stem "call": "i have a cat called
/// tom", "my cat is called milly" and even "what should i call my cat" were answered with the
/// nine weeks of pregnancy. A name after called or named is a naming statement and not a season,
/// which is the same reading the dog-recall answer already uses.
pub fn _a_name_is_being_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o406 = rt::get(&{ let o408 = v_understood.clone(); if rt::truthy(&o408) { o408 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o406) { o406 } else { { let o403 = rt::get(&{ let o405 = v_understood.clone(); if rt::truthy(&o405) { o405 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o403) { o403 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_SEASON_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NAME_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_named = rt::method(&rt::g(n::G__CALLED_NAME), "search", &[v_said.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_named) && !rt::contains(&rt::g(n::G__CALLED_NOT_A_NAME), &rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)));
}
static SIG__a_name_is_being_given: rt::Sig = rt::Sig { name: "_a_name_is_being_given", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The safety answer - but a plain description of a household gets a note back instead.
pub fn _cat_and_children(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l409: Vec<V> = Vec::new();
    for x410 in rt::iter(rt::k(K + 195))? {
    let v_key = x410;
    l409.push(rt::str(&{ let o411 = rt::get(&{ let o413 = v_understood.clone(); if rt::truthy(&o413) { o413 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o411) { o411 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l409 })?;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 196 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&v_said)?], &[])?)?, rt::k(K + 0 /*   */))?;
    if (rt::eq_str(&rt::get(&{ let o415 = v_understood.clone(); if rt::truthy(&o415) { o415 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 101 /* kind */))?, "statement") && !{ let mut r416 = false;
    'g416: for x417 in rt::iter(&rt::g(n::G__CHILD_WORRY))? {
    let v_word = x417;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 198 /*  %s  */), &v_word)?)? { r416 = true; break 'g416; }
    }
r416 }) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_CAT_AND_CHILDREN));
}
static SIG__cat_and_children: rt::Sig = rt::Sig { name: "_cat_and_children", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The price of the small animal the line named, since each one costs a different amount.
pub fn _small_pet_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o421 = rt::get(&{ let o423 = v_understood.clone(); if rt::truthy(&o423) { o423 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o421) { o421 } else { { let o418 = rt::get(&{ let o420 = v_understood.clone(); if rt::truthy(&o420) { o420 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o418) { o418 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    'l425: for x424 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_SMALL_PET_RABBIT), rt::g(n::G_SMALL_PET_RABBIT_LINE)]), V::tuple(vec![rt::g(n::G_SMALL_PET_HAMSTER), rt::g(n::G_SMALL_PET_HAMSTER_LINE)]), V::tuple(vec![rt::g(n::G_SMALL_PET_GUINEA), rt::g(n::G_SMALL_PET_GUINEA_LINE)]), V::tuple(vec![rt::g(n::G_SMALL_PET_BUDGIE), rt::g(n::G_SMALL_PET_BUDGIE_LINE)]), V::tuple(vec![rt::g(n::G_SMALL_PET_HORSE), rt::g(n::G_SMALL_PET_HORSE_LINE)]), V::tuple(vec![rt::g(n::G_SMALL_PET_FISH), rt::g(n::G_SMALL_PET_FISH_LINE)])]))? {
        let w426 = x424;
        let u426 = rt::unpack(&w426, 2)?;
        v_pattern = u426[0].clone();
        v_line = u426[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(V::None);
}
static SIG__small_pet_cost: rt::Sig = rt::Sig { name: "_small_pet_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What a dog or a cat costs, priced for the route the person named.
pub fn _pet_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o430 = rt::get(&{ let o432 = v_understood.clone(); if rt::truthy(&o432) { o432 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o430) { o430 } else { { let o427 = rt::get(&{ let o429 = v_understood.clone(); if rt::truthy(&o429) { o429 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o427) { o427 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_PET_COST_KITTEN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PET_COST_DOG), "search", &[v_said.clone()], &[])?)) {
        let _ = rt::import_from(crate::memory::ID, "named")?;
        v_said = rt::add(&rt::add(&v_said, rt::k(K + 0 /*   */))?, &rt::lower(&rt::str(&{ let o433 = crate::memory::named::subject_word(&[v_memory.clone()])?; if rt::truthy(&o433) { o433 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PET_COST_ONE_OR_OTHER), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PET_COST_KITTEN), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PET_COST_DOG), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_PET_COST_COMPARE_LINE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PET_COST_KITTEN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PET_COST_KITTEN_LINE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PET_COST_RESCUE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PET_COST_RESCUE_LINE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PET_COST_BREEDER), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PET_COST_BREEDER_LINE));
    }
    return Ok(rt::g(n::G_PET_COST_PUPPY_LINE));
}
static SIG__pet_cost: rt::Sig = rt::Sig { name: "_pet_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cat_coat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o437 = rt::get(&{ let o439 = v_understood.clone(); if rt::truthy(&o439) { o439 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* norm_text */))?; if rt::truthy(&o437) { o437 } else { { let o434 = rt::get(&{ let o436 = v_understood.clone(); if rt::truthy(&o436) { o436 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o434) { o434 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G__COAT_GREASY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__COAT_MAT), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 199).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COAT_MAT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 200).clone());
    }
    return Ok(rt::k(K + 201).clone());
}
static SIG__cat_coat: rt::Sig = rt::Sig { name: "_cat_coat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _going_thin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_up = V::Undef;
    let mut v_asking = V::Undef;
    v_said = V::list({ let mut l440: Vec<V> = Vec::new();
    for x441 in rt::iter(&rt::g(n::G__GOING_THIN))? {
    let v_one = x441;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, v_text.clone()], &[])?) { continue; }
    l440.push(v_one.clone());
    }
l440 });
    v_bare = V::list({ let mut l442: Vec<V> = Vec::new();
    for x443 in rt::iter(&rt::g(n::G__THIN_WORDS))? {
    let v_one = x443;
    if !(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 202 /* \\b */))?, v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 203 /*  (coat|fur|hair|skin) */))?, v_text.clone()], &[])?)) { continue; }
    l442.push(v_one.clone());
    }
l442 });
    if (!rt::truthy(&v_said) && !rt::truthy(&v_bare)) {
        return Ok(V::Bool(false));
    }
    v_up = V::list({ let mut l444: Vec<V> = Vec::new();
    for x445 in rt::iter(&rt::g(n::G__WEIGHT_UP))? {
    let v_one = x445;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, v_text.clone()], &[])?) { continue; }
    l444.push(v_one.clone());
    }
l444 });
    v_asking = V::list({ let mut l446: Vec<V> = Vec::new();
    for x447 in rt::iter(&rt::g(n::G__ASKING))? {
    let v_one = x447;
    if !rt::contains(&v_text, &v_one)? { continue; }
    l446.push(v_one.clone());
    }
l446 });
    return Ok(V::Bool(!(rt::truthy(&v_up) && rt::truthy(&v_asking))));
}
static SIG__going_thin: rt::Sig = rt::Sig { name: "_going_thin", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&{ let o451 = rt::get(&{ let o453 = v_understood.clone(); if rt::truthy(&o453) { o453 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* norm_text */))?; if rt::truthy(&o451) { o451 } else { { let o448 = rt::get(&{ let o450 = v_understood.clone(); if rt::truthy(&o450) { o450 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o448) { o448 } else { rt::k(K + 3 /*  */).clone() } } } })?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same question about an animal whose weight card is not the dog's.
pub fn _small_pet_fat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 204).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PONY_FAT));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__RABBIT_FAT));
    }
    return Ok(rt::g(n::G__RODENT_FAT));
}
static SIG__small_pet_fat: rt::Sig = rt::Sig { name: "_small_pet_fat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What should it weigh, rather than what to do about its weight.
pub fn _a_weigh_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !{ let mut r454 = false;
    'g454: for x455 in rt::iter(&rt::g(n::G__WEIGH_WORDS))? {
    let v_one = x455;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, v_text.clone()], &[])?) { r454 = true; break 'g454; }
    }
r454 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r456 = false;
    'g456: for x457 in rt::iter(&rt::g(n::G__WEIGH_DIRECTION))? {
    let v_one = x457;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, v_text.clone()], &[])?) { r456 = true; break 'g456; }
    }
r456 }));
}
static SIG__a_weigh_question: rt::Sig = rt::Sig { name: "_a_weigh_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The longest breed name the line says a word for, so "jack russell" beats "terrier".
pub fn _the_range(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_name = V::Undef;
    'l459: for x458 in rt::iter(&rt::b(B::sorted, &[v_table.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x458;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 202 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 202 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(V::tuple(vec![v_name.clone(), rt::index(&rt::index(&v_table, &v_name)?, &V::Int(0))?, rt::index(&rt::index(&v_table, &v_name)?, &V::Int(1))?]));
        }
    }
    return Ok(V::None);
}
static SIG__the_range: rt::Sig = rt::Sig { name: "_the_range", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

pub fn _weigh_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_bands = a[2].clone();
    let mut v_adult = a[3].clone();
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 205 /* \\b(kitten|kittens|puppy|pup|puppies)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 206), &v_bands)?);
    }
    v_named = self::_the_range(&[v_text.clone(), v_table.clone()])?;
    if rt::truthy(&v_named) {
        let w460 = v_named.clone();
        let u460 = rt::unpack(&w460, 3)?;
        v_name = u460[0].clone();
        v_low = u460[1].clone();
        v_high = u460[2].clone();
        return Ok(rt::rem(rt::k(K + 207), &V::tuple(vec![v_name.clone(), v_low.clone(), v_high.clone(), v_adult.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 208), &v_bands)?);
}
static SIG__weigh_reply: rt::Sig = rt::Sig { name: "_weigh_reply", params: &["text", "table", "bands", "adult"], positional: 4, vararg: false, kwarg: false };

pub fn _cat_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_a_weigh_question(&[v_text.clone()])?) {
        return Ok(self::_weigh_reply(&[v_text.clone(), rt::g(n::G_CAT_KG), rt::k(K + 209).clone(), rt::k(K + 210 /* about a year */).clone()])?);
    }
    if rt::truthy(&self::_going_thin(&[v_text.clone()])?) {
        return Ok(rt::g(n::G__CAT_THIN_REPLY));
    }
    return Ok(rt::k(K + 211).clone());
}
static SIG__cat_weight: rt::Sig = rt::Sig { name: "_cat_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _dog_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_a_weigh_question(&[v_text.clone()])?) {
        return Ok(self::_weigh_reply(&[v_text.clone(), rt::g(n::G_DOG_KG), rt::k(K + 212).clone(), rt::k(K + 213 /* a year for a small dog and eighteen months for a large one */).clone()])?);
    }
    if rt::truthy(&self::_going_thin(&[v_text.clone()])?) {
        return Ok(rt::g(n::G__DOG_THIN_REPLY));
    }
    return Ok(rt::k(K + 214).clone());
}
static SIG__dog_weight: rt::Sig = rt::Sig { name: "_dog_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Why a dog chews, which is a puppy question only while the dog is a puppy.
pub fn _dog_chewing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_has = V::Undef;
    let mut v_years = V::Undef;
    v_words = V::list({ let mut l461: Vec<V> = Vec::new();
    for x462 in rt::iter(&{ let o463 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o463) { o463 } else { rt::k(K + 1).clone() } })? {
    let v_word = x462;
    l461.push(rt::lower(&rt::str(&v_word))?);
    }
l461 });
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r464 = false;
    'g464: for x465 in rt::iter(&v_wanted)? {
    let v_want = x465;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 198 /*  %s  */), &v_want)?)? { r464 = true; break 'g464; }
    }
r464 }));
}) };
    v_years = self::_dog_age_years(&[v_understood.clone()])?;
    if !rt::is_none(&v_years) {
        if rt::lt(&v_years, &V::Float(1.0))? {
            return Ok(rt::k(K + 215).clone());
        }
        return Ok(rt::k(K + 216).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 43 /* puppy */).clone(), rt::k(K + 217 /* puppies */).clone(), rt::k(K + 44 /* pup */).clone(), rt::k(K + 218 /* pups */).clone(), rt::k(K + 219 /* teething */).clone(), rt::k(K + 10 /* teeth */).clone(), rt::k(K + 63 /* months old */).clone(), rt::k(K + 220 /* month old */).clone(), rt::k(K + 62 /* weeks old */).clone(), rt::k(K + 221 /* week old */).clone(), rt::k(K + 222 /* just got him */).clone(), rt::k(K + 223 /* just got her */).clone(), rt::k(K + 224 /* just got it */).clone(), rt::k(K + 225 /* new puppy */).clone(), rt::k(K + 226 /* young dog */).clone()], &[])?) {
        return Ok(rt::k(K + 215).clone());
    }
    return Ok(rt::k(K + 216).clone());
}
static SIG__dog_chewing: rt::Sig = rt::Sig { name: "_dog_chewing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to stop a dog biting people, at the weight the line carries.
pub fn _dog_bite_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_has = V::Undef;
    let mut v_advice = V::Undef;
    let mut v_who = V::Undef;
    let mut v_alone = V::Undef;
    v_words = V::list({ let mut l466: Vec<V> = Vec::new();
    for x467 in rt::iter(&{ let o468 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o468) { o468 } else { rt::k(K + 1).clone() } })? {
    let v_word = x467;
    l466.push(rt::lower(&rt::str(&v_word))?);
    }
l466 });
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r469 = false;
    'g469: for x470 in rt::iter(&v_wanted)? {
    let v_want = x470;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 198 /*  %s  */), &v_want)?)? { r469 = true; break 'g469; }
    }
r469 }));
}) };
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 123 /* his */).clone(), rt::k(K + 122 /* her */).clone(), rt::k(K + 227 /* its */).clone(), rt::k(K + 124 /* their */).clone()], &[])?) && rt::truthy(&rt::call(&v_has.clone(), &{ let mut i471: Vec<V> = Vec::new();
i471.extend(rt::collect(rt::k(K + 228))?); i471 }, &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 229 /* himself */).clone(), rt::k(K + 230 /* herself */).clone(), rt::k(K + 231 /* itself */).clone()], &[])?) && rt::truthy(&rt::call(&v_has.clone(), &{ let mut i472: Vec<V> = Vec::new();
i472.extend(rt::collect(rt::k(K + 232))?); i472 }, &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 233 /* fence */).clone(), rt::k(K + 234 /* fences */).clone(), rt::k(K + 235 /* lead */).clone(), rt::k(K + 236 /* leads */).clone(), rt::k(K + 237 /* sofa */).clone(), rt::k(K + 238 /* toy */).clone(), rt::k(K + 239 /* toys */).clone(), rt::k(K + 240 /* bed */).clone(), rt::k(K + 241 /* cushion */).clone(), rt::k(K + 242 /* blanket */).clone(), rt::k(K + 243 /* cage */).clone(), rt::k(K + 244 /* nappy */).clone(), rt::k(K + 245 /* slipper */).clone(), rt::k(K + 246 /* slippers */).clone(), rt::k(K + 247 /* shoe */).clone(), rt::k(K + 248 /* furniture */).clone(), rt::k(K + 249 /* wall */).clone(), rt::k(K + 250 /* stick */).clone(), rt::k(K + 251 /* sticks */).clone(), rt::k(K + 252 /* skirting */).clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i473: Vec<V> = Vec::new();
i473.extend(rt::collect(&rt::g(n::G_BITE_NOW))?); i473 }, &[])?) {
        return Ok(rt::k(K + 253).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &{ let mut i474: Vec<V> = Vec::new();
i474.extend(rt::collect(&rt::g(n::G_BITE_TEETH))?); i474 }, &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &{ let mut i475: Vec<V> = Vec::new();
i475.extend(rt::collect(&rt::g(n::G_BITE_SKIN))?); i475 }, &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &{ let mut i476: Vec<V> = Vec::new();
i476.extend(rt::collect(&rt::g(n::G_BITE_CHILD_WORDS))?); i476 }, &[])?)) {
        return Ok(rt::k(K + 254).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &{ let mut i477: Vec<V> = Vec::new();
i477.extend(rt::collect(&rt::g(n::G_BITE_CHILD_WORDS))?); i477 }, &[])?) && rt::truthy(&rt::call(&v_has.clone(), &{ let mut i478: Vec<V> = Vec::new();
i478.extend(rt::collect(&rt::g(n::G_BITE_DONE_DEED))?); i478 }, &[])?)) {
        return Ok(rt::g(n::G_BITE_REPORT_CHILD));
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &{ let mut i479: Vec<V> = Vec::new();
i479.extend(rt::collect(&rt::g(n::G_BITE_SKIN))?); i479 }, &[])?) || (rt::truthy(&rt::call(&v_has.clone(), &{ let mut i480: Vec<V> = Vec::new();
i480.extend(rt::collect(&rt::g(n::G_BITE_SOMEONE_ELSE))?); i480 }, &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &{ let mut i481: Vec<V> = Vec::new();
i481.extend(rt::collect(&rt::g(n::G_BITE_CHILD_WORDS))?); i481 }, &[])?) && rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 255 /* bit */).clone(), rt::k(K + 256 /* bitten */).clone(), rt::k(K + 257 /* nipped */).clone()], &[])?))) {
        return Ok(rt::g(n::G_BITE_REPORT));
    }
    v_advice = rt::k(K + 258).clone();
    if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i482: Vec<V> = Vec::new();
i482.extend(rt::collect(&rt::g(n::G_BITE_OTHERS_HABIT))?); i482 }, &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i483: Vec<V> = Vec::new();
i483.extend(rt::collect(&rt::g(n::G_BITE_CHILD_WORDS))?); i483 }, &[])?) {
            let p484_0 = rt::k(K + 259 /* the children */).clone();
            let p484_1 = rt::k(K + 260 /* , and never leave them alone together */).clone();
            v_who = p484_0;
            v_alone = p484_1;
        } else {
            if rt::truthy(&rt::call(&v_has.clone(), &{ let mut i485: Vec<V> = Vec::new();
i485.extend(rt::collect(&rt::g(n::G_BITE_DOOR_WORDS))?); i485 }, &[])?) {
                let p486_0 = rt::k(K + 261 /* anyone coming to the door */).clone();
                let p486_1 = rt::k(K + 3 /*  */).clone();
                v_who = p486_0;
                v_alone = p486_1;
            } else {
                let p487_0 = rt::k(K + 262 /* visitors */).clone();
                let p487_1 = rt::k(K + 3 /*  */).clone();
                v_who = p487_0;
                v_alone = p487_1;
            }
        }
        let z488 = rt::rem(rt::k(K + 263), &V::tuple(vec![v_who.clone(), v_alone.clone()]))?;
        rt::iadd(&mut v_advice, &z488)?;
    }
    return Ok(v_advice.clone());
}
static SIG__dog_bite_person: rt::Sig = rt::Sig { name: "_dog_bite_person", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_bin_is_the_dogs_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o489 = rt::get(&{ let o491 = v_understood.clone(); if rt::truthy(&o491) { o491 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o489) { o489 } else { rt::k(K + 3 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_BIN), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_DOG_OR_CAT), "search", &[v_text.clone()], &[])?))));
}
static SIG__the_bin_is_the_dogs_question: rt::Sig = rt::Sig { name: "_the_bin_is_the_dogs_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The plate answer, or the what-to-do-now answer when the animal has already eaten.
pub fn _leftovers_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_eaten = V::Undef;
    let mut v_kind = V::Undef;
    v_pet = self::_pet_words(&[v_understood.clone()])?;
    v_text = rt::lower(&{ let o492 = rt::get(&{ let o494 = v_understood.clone(); if rt::truthy(&o494) { o494 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o492) { o492 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    v_eaten = V::Bool((rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_LEFT_OVERS_EATEN)], &[])?)? || { let mut r497 = false;
    'g497: for x498 in rt::iter(&rt::g(n::G_LEFT_OVERS_EATEN_PHRASES))? {
    let v_phrase = x498;
    if rt::contains(&v_text, &v_phrase)? { r497 = true; break 'g497; }
    }
r497 }));
    v_kind = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 264 /* \\b(?:rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_text.clone()], &[])?) { rt::k(K + 20 /* rabbit */).clone() } else { self::_small_pet_kind(&[v_text.clone()])? };
    if rt::contains(&rt::g(n::G__SMALL_PET_ATE_LEFTOVERS), &v_kind)? {
        if !rt::truthy(&v_eaten) {
            return Ok(rt::index(&rt::g(n::G__SMALL_PET_DIET_OR_PLATE), &v_kind)?);
        }
        return Ok(rt::index(&rt::g(n::G__SMALL_PET_ATE_LEFTOVERS), &v_kind)?);
    }
    if !rt::truthy(&v_eaten) {
        return Ok(rt::g(n::G_PLATE_LEFTOVERS_TEXT));
    }
    return Ok(rt::method(&rt::g(n::G_ATE_LEFTOVERS_TEXT), "format", &[], &[("kind", rt::index(&v_pet, rt::k(K + 101 /* kind */))?), ("they", rt::index(&v_pet, rt::k(K + 102 /* they */))?)])?);
}
static SIG__leftovers_answer: rt::Sig = rt::Sig { name: "_leftovers_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn STANDS_ASIDE(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::get(&{ let o500 = v_understood.clone(); if rt::truthy(&o500) { o500 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 265 /* routine */))?)));
}
static SIG_STANDS_ASIDE: rt::Sig = rt::Sig { name: "STANDS_ASIDE", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The poison card for the animal that ate it.
///
/// "My cat ate chocolate" was answered "chocolate is poisonous to dogs ... ring your vet with the
/// dog's weight": true, and about the wrong animal. The advice is the same and the animal is not.
pub fn _chocolate_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    if rt::eq_str(&v_animal, "cat") {
        return Ok(rt::k(K + 266).clone());
    }
    if (rt::truthy(&v_animal) && !rt::eq_str(&v_animal, "dog")) {
        return Ok(rt::add(&rt::add(rt::k(K + 267 /* Yes, chocolate is poisonous to  */), &v_animal)?, rt::k(K + 268))?);
    }
    return Ok(rt::k(K + 269).clone());
}
static SIG__chocolate_for: rt::Sig = rt::Sig { name: "_chocolate_for", params: &["animal"], positional: 1, vararg: false, kwarg: false };

/// The animal named in the line, as "cat", "dog", "rabbit" and so on, or None.
pub fn _the_animal_that_ate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    let mut v_animal = V::Undef;
    v_words = V::list({ let mut l501: Vec<V> = Vec::new();
    for x502 in rt::iter(&{ let o503 = rt::get(&{ let o505 = v_understood.clone(); if rt::truthy(&o505) { o505 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o503) { o503 } else { rt::k(K + 1).clone() } })? {
    let v_word = x502;
    l501.push(rt::lower(&rt::str(&v_word))?);
    }
l501 });
    v_text = { let o509 = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?; if rt::truthy(&o509) { o509 } else { rt::lower(&rt::str(&{ let o506 = rt::get(&{ let o508 = v_understood.clone(); if rt::truthy(&o508) { o508 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o506) { o506 } else { rt::k(K + 3 /*  */).clone() } }))? } };
    'l511: for x510 in rt::iter(rt::k(K + 270))? {
        let w512 = x510;
        let u512 = rt::unpack(&w512, 2)?;
        v_word = u512[0].clone();
        v_animal = u512[1].clone();
        if (rt::contains(&rt::split(&v_text)?, &v_word)? || rt::contains(&rt::add(&rt::add(rt::k(K + 0 /*   */), &v_text)?, rt::k(K + 0 /*   */))?, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)?) {
            return Ok(v_animal.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_animal_that_ate: rt::Sig = rt::Sig { name: "_the_animal_that_ate", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The small animal named in `text`, as the person would say it, or None.
pub fn _the_small_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_at = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o513 = v_text.clone(); if rt::truthy(&o513) { o513 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    let p514_0 = V::None;
    let p514_1 = V::None;
    v_best = p514_0;
    v_best_at = p514_1;
    'l516: for x515 in rt::iter(&rt::g(n::G__A_SMALL_ANIMAL))? {
        let w517 = x515;
        let u517 = rt::unpack(&w517, 2)?;
        v_word = u517[0].clone();
        v_noun = u517[1].clone();
        v_at = rt::method(&v_said, "find", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?], &[])?;
        if rt::lt(&v_at, &V::Int(0))? {
            continue 'l516;
        }
        if (rt::is_none(&v_best_at) || rt::lt(&v_at, &v_best_at)?) {
            let p518_0 = v_noun.clone();
            let p518_1 = v_at.clone();
            v_best = p518_0;
            v_best_at = p518_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_small_animal: rt::Sig = rt::Sig { name: "_the_small_animal", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The card for a small animal that keeps being sick.
///
/// Something that small is flat and dehydrated within a day, and the cause is nearly always one
/// of four things, so the answer says what to do while the phone is ringing rather than "see a
/// vet". A rat in a house is a pest; a rat in a cage is a pet, and this is the pet's card.
pub fn _small_animal_sick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    return Ok(rt::add(&rt::add(rt::k(K + 271 /* A  */), &v_animal)?, rt::k(K + 272))?);
}
static SIG__small_animal_sick: rt::Sig = rt::Sig { name: "_small_animal_sick", params: &["animal"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is being read as the pets talk, or names an animal itself.
///
/// The row can read the line alone or the turns before it, so the person's follow-up is the
/// danger: "my mum is ill" then "she keeps being sick after eating" is the same words as the
/// cat's follow-up and the sick person's question, and a reply that only says "not mine" at
/// the last moment hands the turn to the chat module and loses the answer that was coming
/// ("How long has that been going on with your mum?"). The reading of the line says which talk
/// this is - the cat's follow-up is read as pets and the person's as health - so the row is
/// only offered for the pets one, and for a line that names the animal in its own words.
pub fn _this_is_the_pets_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_said = V::Undef;
    v_reading = { let o520 = v_understood.clone(); if rt::truthy(&o520) { o520 } else { V::dict(rt::Dict::default()) } };
    v_topics = { let o521 = rt::get(&v_reading, rt::k(K + 273 /* topics */))?; if rt::truthy(&o521) { o521 } else { rt::k(K + 1).clone() } };
    if rt::isa(&v_topics, &[B::str]) {
        v_topics = V::tuple(vec![v_topics.clone()]);
    }
    if (rt::contains(&v_topics, rt::k(K + 274 /* pets */))? || rt::eq_str(&rt::get(&v_reading, rt::k(K + 275 /* topic */))?, "pets")) {
        return Ok(V::Bool(true));
    }
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o522 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o522) { o522 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?], &[])?], &[])?;
    return Ok(V::Bool(rt::meets(&v_said, &rt::b(B::set, &[rt::g(n::G__PET_SUBJECT)], &[])?)?));
}
static SIG__this_is_the_pets_talk: rt::Sig = rt::Sig { name: "_this_is_the_pets_talk", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether one of `words` is in `text` as a whole word.
pub fn _a_word_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::add(&rt::add(rt::k(K + 0 /*   */), &v_text)?, rt::k(K + 0 /*   */))?], &[])?], &[])?;
    return Ok(V::Bool(rt::meets(&v_found, &rt::b(B::set, &[v_words.clone()], &[])?)?));
}
static SIG__a_word_in: rt::Sig = rt::Sig { name: "_a_word_in", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a person and no animal, so the vet is not who is being asked.
///
/// "my mum is ill do i need the vet" and "should i take my friend to the vets" are a person who
/// needs a doctor, and the vet-decision card answered both with what to do about an animal. The
/// animal words are read too: "should i take my son's dog to the vet" names a person and the
/// patient is the dog, so that line keeps the vet answer.
pub fn _a_person_who_is_not_the_patient(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o526 = rt::get(&{ let o528 = v_understood.clone(); if rt::truthy(&o528) { o528 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o526) { o526 } else { { let o523 = rt::get(&{ let o525 = v_understood.clone(); if rt::truthy(&o525) { o525 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o523) { o523 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    if (rt::truthy(&self::_a_word_in(&[v_said.clone(), rt::g(n::G__PET_SUBJECT)])?) || rt::truthy(&self::_the_small_animal(&[v_said.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_word_in(&[v_said.clone(), rt::g(n::G__A_PERSON_NAMED)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r529 = false;
    'g529: for x530 in rt::iter(&rt::g(n::G__A_SPEAKER_IS_ILL))? {
    let v_phrase = x530;
    if rt::contains(&v_said, &v_phrase)? { r529 = true; break 'g529; }
    }
r529 }));
}
static SIG__a_person_who_is_not_the_patient: rt::Sig = rt::Sig { name: "_a_person_who_is_not_the_patient", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The vet decision for an animal, and the doctor for a person with no animal in the line.
pub fn _the_vet_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_a_person_who_is_not_the_patient(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G__A_VET_IS_FOR_ANIMALS));
    }
    return Ok(rt::g(n::G__WHEN_A_VET_IS_NEEDED));
}
static SIG__the_vet_question: rt::Sig = rt::Sig { name: "_the_vet_question", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The cat or dog card for an animal that keeps being sick, or None for anybody else.
///
/// The line alone can say whose it is - "my cat keeps being sick after eating" - and then the
/// animal is in it. More often it cannot: "she keeps being sick after eating" is asked straight
/// after "my cat is sick", so the animal is read from the turns just before. Only a cat or a dog
/// is spoken for: a rabbit that keeps being sick needs a rabbit's answer and a person needs the
/// person's, and both are left to the rows that have one.
pub fn _pet_sick_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_here = V::Undef;
    let mut v_cat_here = V::Undef;
    let mut v_dog_here = V::Undef;
    let mut v_rabbit_here = V::Undef;
    let mut v_small_here = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_cat_named = V::Undef;
    let mut v_dog_named = V::Undef;
    let mut v_small_earlier = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o534 = rt::get(&{ let o536 = v_understood.clone(); if rt::truthy(&o536) { o536 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o534) { o534 } else { { let o531 = rt::get(&{ let o533 = v_understood.clone(); if rt::truthy(&o533) { o533 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o531) { o531 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    v_here = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::add(&rt::add(rt::k(K + 0 /*   */), &v_clean)?, rt::k(K + 0 /*   */))?], &[])?], &[])?;
    v_cat_here = V::Bool(rt::meets(&v_here, &rt::const_set(rt::k(K + 276), true))?);
    v_dog_here = V::Bool(rt::meets(&v_here, &rt::const_set(rt::k(K + 277), true))?);
    v_rabbit_here = V::Bool(rt::meets(&v_here, &rt::b(B::set, &[rt::g(n::G__A_RABBIT)], &[])?)?);
    v_small_here = self::_the_small_animal(&[v_clean.clone()])?;
    if (rt::truthy(&v_small_here) && !(rt::truthy(&v_cat_here) || rt::truthy(&v_dog_here) || rt::truthy(&v_rabbit_here))) {
        return Ok(self::_small_animal_sick(&[v_small_here.clone()])?);
    }
    if (rt::truthy(&v_rabbit_here) && !(rt::truthy(&v_cat_here) || rt::truthy(&v_dog_here))) {
        return Ok(rt::g(n::G__RABBIT_SICK_REPLY));
    }
    if (rt::truthy(&v_cat_here) || rt::truthy(&v_dog_here)) {
        return Ok(if (rt::truthy(&v_cat_here) && !rt::truthy(&v_dog_here)) { rt::g(n::G__CAT_SICK_REPLY) } else { rt::g(n::G__DOG_SICK_REPLY) });
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_earlier = rt::k(K + 3 /*  */).clone();
    'l539: for x537 in rt::iter(&rt::slice(&{ let o538 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o538) { o538 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x537;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l539;
        }
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o540 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o540) { o540 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_said) && !rt::eq(&v_said, &v_clean)) {
            let z541 = rt::add(rt::k(K + 0 /*   */), &v_said)?;
            rt::iadd(&mut v_earlier, &z541)?;
        }
    }
    if !rt::truthy(&rt::strip(&v_earlier)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::g(n::G__A_PERSON)])?) && !rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::g(n::G__PET_SUBJECT)])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::g(n::G__PET_SUBJECT)])?) || rt::truthy(&self::_the_small_animal(&[v_earlier.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::g(n::G__NOT_A_CAT_OR_DOG)])?) && !rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::k(K + 278).clone()])?)) {
        return Ok(V::None);
    }
    v_cat_named = self::_a_word_in(&[v_earlier.clone(), rt::k(K + 276).clone()])?;
    v_dog_named = self::_a_word_in(&[v_earlier.clone(), rt::k(K + 277).clone()])?;
    if (rt::truthy(&self::_a_word_in(&[v_earlier.clone(), rt::g(n::G__A_RABBIT)])?) && !(rt::truthy(&v_cat_named) || rt::truthy(&v_dog_named))) {
        return Ok(rt::g(n::G__RABBIT_SICK_REPLY));
    }
    if !(rt::truthy(&v_cat_named) || rt::truthy(&v_dog_named)) {
        v_small_earlier = self::_the_small_animal(&[v_earlier.clone()])?;
        if rt::truthy(&v_small_earlier) {
            return Ok(self::_small_animal_sick(&[v_small_earlier.clone()])?);
        }
    }
    if (rt::truthy(&v_cat_named) && !rt::truthy(&v_dog_named)) {
        return Ok(rt::g(n::G__CAT_SICK_REPLY));
    }
    if (rt::truthy(&v_dog_named) && !rt::truthy(&v_cat_named)) {
        return Ok(rt::g(n::G__DOG_SICK_REPLY));
    }
    return Ok(rt::add(&rt::g(n::G__CAT_SICK_REPLY), rt::k(K + 279 /*  The same goes for a dog that keeps being sick. */))?);
}
static SIG__pet_sick_again: rt::Sig = rt::Sig { name: "_pet_sick_again", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the question to buy, False when it is the news that one is coming.
pub fn _shopping_or_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o542 = rt::get(&{ let o544 = v_understood.clone(); if rt::truthy(&o544) { o544 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o542) { o542 } else { rt::k(K + 1).clone() } }], &[])?;
    return Ok(V::Bool({ let mut r545 = false;
    'g545: for x546 in rt::iter(&rt::g(n::G__SHOPPING_WORDS))? {
    let v_word = x546;
    if rt::contains(&v_words, &v_word)? { r545 = true; break 'g545; }
    }
r545 }));
}
static SIG__shopping_or_news: rt::Sig = rt::Sig { name: "_shopping_or_news", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _dog_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(if rt::truthy(&self::_shopping_or_news(&[v_understood.clone()])?) { rt::g(n::G__DOG_KIT_LIST) } else { rt::g(n::G__DOG_KIT_NEWS) });
}
static SIG__dog_kit: rt::Sig = rt::Sig { name: "_dog_kit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _puppy_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(if rt::truthy(&self::_shopping_or_news(&[v_understood.clone()])?) { rt::g(n::G__PUPPY_KIT_LIST) } else { rt::g(n::G__PUPPY_KIT_NEWS) });
}
static SIG__puppy_kit: rt::Sig = rt::Sig { name: "_puppy_kit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The weekly water change, or the impeller when the filter is the thing making the noise.
pub fn _fish_tank(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o547 = rt::get(&{ let o549 = v_understood.clone(); if rt::truthy(&o549) { o549 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o547) { o547 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    if { let mut r550 = false;
    'g550: for x551 in rt::iter(rt::k(K + 280))? {
    let v_word = x551;
    if rt::contains(&v_line, &v_word)? { r550 = true; break 'g550; }
    }
r550 } {
        return Ok(rt::k(K + 281).clone());
    }
    return Ok(rt::k(K + 282).clone());
}
static SIG__fish_tank: rt::Sig = rt::Sig { name: "_fish_tank", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The rescue-versus-baby pick, in the animal the line names.
///
/// A cat question and a dog question get the same advice in different words, so the animal is
/// read off the line rather than being fixed in the reply: "should i get a rescue cat or a
/// kitten" was answered with the scent-before-sight paragraph for a second cat.
pub fn _rescue_or_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&{ let o552 = rt::get(&{ let o554 = v_understood.clone(); if rt::truthy(&o554) { o554 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o552) { o552 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 283), true))? {
        return Ok(rt::k(K + 284).clone());
    }
    return Ok(rt::k(K + 285).clone());
}
static SIG__rescue_or_baby: rt::Sig = rt::Sig { name: "_rescue_or_baby", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A bald or itchy patch on a small animal, answered for the animal the line names.
pub fn _small_fur_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o555 = rt::get(&{ let o557 = v_understood.clone(); if rt::truthy(&o557) { o557 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o555) { o555 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SMALL_FUR), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BIRD_FUR), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BIRD_PLUCKING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 264 /* \\b(?:rabbit|rabbits|bunny|bunnies)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 286).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 287 /* \\b(?:guinea ?pigs?)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 288).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 289 /* \\b(?:hamsters?)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 290).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 291 /* \\b(?:gerbils?|chinchillas?|degus?|rats?|mice|mouse)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 292).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 293 /* \\b(?:budgies?|budgerigars?|cockatiels?|canar(?:y|ies))\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 294).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 295 /* \\b(?:horses?|pony|ponies)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 296).clone());
    }
    return Ok(rt::k(K + 297).clone());
}
static SIG__small_fur_loss: rt::Sig = rt::Sig { name: "_small_fur_loss", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// First aid for a dog already in a hot car, the rule for one that might be left there.
pub fn _dog_in_a_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o561 = rt::get(&{ let o563 = v_reading.clone(); if rt::truthy(&o563) { o563 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o561) { o561 } else { { let o558 = rt::get(&{ let o560 = v_reading.clone(); if rt::truthy(&o560) { o560 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o558) { o558 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if { let mut r564 = false;
    'g564: for x565 in rt::iter(&rt::g(n::G__DOG_COOL))? {
    let v_phrase = x565;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? { r564 = true; break 'g564; }
    }
r564 } {
        return Ok(rt::g(n::G__DOG_CAR_FIRST_AID));
    }
    return Ok(rt::g(n::G__DOG_CAR_RULE));
}
static SIG__dog_in_a_car: rt::Sig = rt::Sig { name: "_dog_in_a_car", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The lost-pet routine, said about the animal the line named.
///
/// "my cat is missing" answered about a dog is the kind of thing that makes a bot useless, and
/// the same advice holds for a cat, so only the noun changes.
pub fn _a_lost_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_noun = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_text = V::Undef;
    v_noun = rt::k(K + 298 /* pet */).clone();
    if rt::truthy(&rt::method(&rt::g(n::G__STOPPING_A_PET_GETTING_OUT), "search", &[rt::lower(&rt::str(&{ let o566 = rt::get(&{ let o568 = v_understood.clone(); if rt::truthy(&o568) { o568 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o566) { o566 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l569: Vec<V> = Vec::new();
    for x570 in rt::iter(&{ let o571 = rt::get(&{ let o573 = v_understood.clone(); if rt::truthy(&o573) { o573 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o571) { o571 } else { rt::k(K + 1).clone() } })? {
    let v_w = x570;
    l569.push(rt::str(&v_w));
    }
l569 })?)?)?, rt::k(K + 0 /*   */))?;
    let mut else575 = true;
    'l575: for x574 in rt::iter(&rt::g(n::G__A_LOST_ANIMAL))? {
        v_word = x574;
        if rt::contains(&v_words, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? {
            v_noun = if rt::contains(rt::k(K + 299), &v_word)? { rt::k(K + 27 /* cat */).clone() } else { v_word.clone() };
            else575 = false;
            break 'l575;
        }
    }
    if else575 {
        v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o576 = rt::get(&{ let o578 = v_understood.clone(); if rt::truthy(&o578) { o578 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o576) { o576 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
        'l580: for x579 in rt::iter(&rt::g(n::G__A_LOST_ANIMAL))? {
            v_word = x579;
            if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? {
                v_noun = if rt::contains(rt::k(K + 299), &v_word)? { rt::k(K + 27 /* cat */).clone() } else { v_word.clone() };
                break 'l580;
            }
        }
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 300), &v_noun)?, rt::k(K + 301))?, &v_noun)?, rt::k(K + 302))?);
}
static SIG__a_lost_pet: rt::Sig = rt::Sig { name: "_a_lost_pet", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "dog", "cat" or None for the animal the line - or the chat it carries on - is about.
pub fn _the_animal_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_dogs = V::Undef;
    let mut v_cats = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_heard = V::Undef;
    v_said = V::set({ let mut t581 = rt::Set::default();
    for x582 in rt::iter(&{ let o583 = rt::get(&{ let o585 = v_understood.clone(); if rt::truthy(&o585) { o585 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o583) { o583 } else { rt::k(K + 1).clone() } })? {
    let v_word = x582;
    let y581 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t581, y581)?;
    }
t581 });
    let p586_0 = V::Bool(rt::meets(&v_said, &rt::g(n::G__DOG_SLEEP_WORDS))?);
    let p586_1 = V::Bool(rt::meets(&v_said, &rt::g(n::G__CAT_SLEEP_WORDS))?);
    v_dogs = p586_0;
    v_cats = p586_1;
    if !rt::eq(&v_dogs, &v_cats) {
        return Ok(if rt::truthy(&v_dogs) { rt::k(K + 109 /* dog */).clone() } else { rt::k(K + 27 /* cat */).clone() });
    }
    if (rt::truthy(&v_dogs) && rt::truthy(&v_cats)) {
        return Ok(V::None);
    }
    let r587: Result<(), rt::Exc> = 't587: {
        let _ = rt::tr!('t587, rt::import_from(crate::memory::ID, "topics"));
        v_earlier = rt::tr!('t587, rt::join(rt::k(K + 0 /*   */), { let mut l588: Vec<V> = Vec::new();
        for x589 in rt::tr!('t587, rt::iter(&rt::tr!('t587, crate::memory::topics::context(&[v_memory.clone(), V::Int(2)])))) {
        let v_text = x589;
        l588.push(rt::tr!('t587, rt::lower(&rt::str(&v_text))));
        }
l588 }));
        Ok(())
    };
    if let Err(e587) = r587 {
        {
            return Ok(V::None);
        }
    }
    v_heard = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), v_earlier.clone()], &[])?], &[])?;
    let p590_0 = V::Bool(rt::meets(&v_heard, &rt::g(n::G__DOG_SLEEP_WORDS))?);
    let p590_1 = V::Bool(rt::meets(&v_heard, &rt::g(n::G__CAT_SLEEP_WORDS))?);
    v_dogs = p590_0;
    v_cats = p590_1;
    if !rt::eq(&v_dogs, &v_cats) {
        return Ok(if rt::truthy(&v_dogs) { rt::k(K + 109 /* dog */).clone() } else { rt::k(K + 27 /* cat */).clone() });
    }
    return Ok(V::None);
}
static SIG__the_animal_in_the_chat: rt::Sig = rt::Sig { name: "_the_animal_in_the_chat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sleeping place of the animal the person has.
pub fn _where_the_pet_sleeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    v_animal = self::_the_animal_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    if rt::eq_str(&v_animal, "dog") {
        return Ok(rt::g(n::G__WHERE_THE_DOG_SLEEPS));
    }
    if rt::eq_str(&v_animal, "cat") {
        return Ok(rt::g(n::G__WHERE_THE_CAT_SLEEPS));
    }
    return Ok(rt::g(n::G__WHERE_EITHER_SLEEPS));
}
static SIG__where_the_pet_sleeps: rt::Sig = rt::Sig { name: "_where_the_pet_sleeps", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False only for a small animal whose mouthful was something other than food.
pub fn _eaten_thing_is_not_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o594 = rt::get(&{ let o596 = v_understood.clone(); if rt::truthy(&o596) { o596 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o594) { o594 } else { { let o591 = rt::get(&{ let o593 = v_understood.clone(); if rt::truthy(&o593) { o593 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o591) { o591 } else { rt::k(K + 3 /*  */).clone() } } } };
    if !rt::truthy(&rt::method(&rt::g(n::G__SMALL_ANIMAL), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NOT_FOOD), "search", &[v_text.clone()], &[])?)));
}
static SIG__eaten_thing_is_not_food: rt::Sig = rt::Sig { name: "_eaten_thing_is_not_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line that only says what happened, or that leans on the turn before.
///
/// The question has to be in this line: "how old is he" after "we got a kitten" is a follow-up
/// about the age, and reading the kitten off the turn before made the care card answer it.
pub fn _it_asks_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&rt::get(&{ let o598 = v_understood.clone(); if rt::truthy(&o598) { o598 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 303 /* leans_on */))?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o602 = rt::get(&{ let o604 = v_understood.clone(); if rt::truthy(&o604) { o604 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o602) { o602 } else { { let o599 = rt::get(&{ let o601 = v_understood.clone(); if rt::truthy(&o601) { o601 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o599) { o599 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_said = rt::method(&v_said, "replace", &[rt::k(K + 191 /* ’ */).clone(), rt::k(K + 192 /* ' */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__CARE_OF_A_NEW_PET), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SHOPPING_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::get(&{ let o606 = v_understood.clone(); if rt::truthy(&o606) { o606 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 304 /* asks */))?)));
}
static SIG__it_asks_what_to_do: rt::Sig = rt::Sig { name: "_it_asks_what_to_do", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which animal this line is about: the one it names, otherwise the one the chat is on.
///
/// "my cat is bored" then "what toys should i get" is a question about that cat, and the follow-up
/// names no animal of its own, so the animal is read off the chat: `_pet_words` falls back to a dog
/// when the line names none, and the person got "A dog is bored because the day is short on
/// sniffing" about a cat. Nothing in memory to go on leaves the old reading alone.
pub fn _pet_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_one = V::Undef;
    let mut v_animal = V::Undef;
    v_text = { let o607 = rt::get(&{ let o609 = v_understood.clone(); if rt::truthy(&o609) { o609 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o607) { o607 } else { rt::k(K + 3 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_ANIMAL), v_text.clone()], &[])?) {
        return Ok(rt::index(&self::_pet_words(&[v_understood.clone()])?, rt::k(K + 101 /* kind */))?);
    }
    v_pets = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o611 = rt::get(&v_memory, rt::k(K + 16 /* user */))?; if rt::truthy(&o611) { o611 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 274 /* pets */))? } else { V::None };
    'l614: for x612 in rt::iter(&{ let o613 = v_pets.clone(); if rt::truthy(&o613) { o613 } else { V::list(vec![]) } })? {
        v_one = x612;
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o615 = rt::get(&{ let o617 = v_one.clone(); if rt::truthy(&o617) { o617 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 119 /* animal */))?; if rt::truthy(&o615) { o615 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
        if rt::contains(rt::k(K + 305), &v_animal)? {
            return Ok(v_animal.clone());
        }
    }
    return Ok(rt::index(&self::_pet_words(&[v_understood.clone()])?, rt::k(K + 101 /* kind */))?);
}
static SIG__pet_kind: rt::Sig = rt::Sig { name: "_pet_kind", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to do about a bored pet, in the animal's own terms.
pub fn _bored_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_kind = V::Undef;
    if rt::truthy(&self::_other_pet(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_kind = self::_pet_kind(&[v_memory.clone(), v_understood.clone()])?;
    if rt::eq_str(&v_kind, "cat") {
        return Ok(rt::k(K + 306).clone());
    }
    if rt::eq_str(&v_kind, "rabbit") {
        return Ok(rt::k(K + 307).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 308 /* \\b(work|working|left|alone|out)\\b */).clone(), { let o618 = rt::get(&{ let o620 = v_understood.clone(); if rt::truthy(&o620) { o620 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o618) { o618 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) {
        return Ok(rt::k(K + 309).clone());
    }
    return Ok(rt::k(K + 310).clone());
}
static SIG__bored_pet: rt::Sig = rt::Sig { name: "_bored_pet", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether a pet knows its name: a dog learns the word, and a cat does too, but answers less.
pub fn _knows_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_kind = V::Undef;
    if rt::truthy(&self::_other_pet(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_kind = self::_pet_kind(&[v_memory.clone(), v_understood.clone()])?;
    if rt::eq_str(&v_kind, "cat") {
        return Ok(rt::k(K + 311).clone());
    }
    if rt::eq_str(&v_kind, "rabbit") {
        return Ok(rt::k(K + 312).clone());
    }
    return Ok(rt::k(K + 313).clone());
}
static SIG__knows_name: rt::Sig = rt::Sig { name: "_knows_name", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _off_food_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r621 = false;
    'g621: for x622 in rt::iter(&v_words)? {
    let v_word = x622;
    if rt::contains(&v_line, &v_word)? { r621 = true; break 'g621; }
    }
r621 }));
}
static SIG__off_food_said: rt::Sig = rt::Sig { name: "_off_food_said", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the animal in the line is what someone eats, rather than the one off its food.
///
/// "my son doesnt eat fish" is a fact about the son's diet, and the fish answer - test the water,
/// it is nearly always ammonia - is about a different line altogether. "my fish isnt eating" and
/// "the fish in my tank wont eat" keep it, because there the animal is in front of the verb.
pub fn _the_animal_is_eaten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_verb = V::Undef;
    let mut v_first = V::Undef;
    v_verb = rt::method(&rt::g(n::G__EAT_VERB), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_verb) {
        return Ok(V::Bool(false));
    }
    v_first = rt::b(B::min, &[rt::generator({ let mut l623: Vec<V> = Vec::new();
    for x624 in rt::iter(&rt::g(n::G__OFF_FOOD))? {
    let v_word = x624;
    if !rt::contains(&v_line, &v_word)? { continue; }
    l623.push(rt::method(&v_line, "find", &[v_word.clone()], &[])?);
    }
l623 })], &[("default", V::Int(-1))])?;
    return Ok(V::Bool(rt::gt(&v_first, &rt::method(&v_verb, "start", &[], &[])?)?));
}
static SIG__the_animal_is_eaten: rt::Sig = rt::Sig { name: "_the_animal_is_eaten", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _off_food_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o626 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o626) { o626 } else { { let o625 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o625) { o625 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if rt::truthy(&self::_the_animal_is_eaten(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_off_food_said(&[v_line.clone(), rt::g(n::G__OFF_FOOD_FISH)])?) {
        return Ok(rt::k(K + 314).clone());
    }
    if rt::truthy(&self::_off_food_said(&[v_line.clone(), rt::g(n::G__OFF_FOOD_REPTILE)])?) {
        return Ok(rt::k(K + 315).clone());
    }
    if rt::truthy(&self::_off_food_said(&[v_line.clone(), rt::g(n::G__OFF_FOOD_BIRD)])?) {
        return Ok(rt::k(K + 316).clone());
    }
    if rt::truthy(&self::_off_food_said(&[v_line.clone(), rt::g(n::G__OFF_FOOD_RODENT)])?) {
        return Ok(rt::k(K + 317).clone());
    }
    if rt::truthy(&self::_off_food_said(&[v_line.clone(), rt::g(n::G__OFF_FOOD_RABBIT)])?) {
        return Ok(rt::k(K + 318).clone());
    }
    return Ok(rt::k(K + 319).clone());
}
static SIG__off_food_reply: rt::Sig = rt::Sig { name: "_off_food_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cat_hair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o627 = rt::get(&{ let o629 = v_understood.clone(); if rt::truthy(&o629) { o629 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o627) { o627 } else { rt::k(K + 3 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__CAT_NOTWASH), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__CAT_NOTWASH_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CAT_SHED), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__CAT_SHED_REPLY));
    }
    return Ok(rt::g(n::G__CAT_BALD_REPLY));
}
static SIG__cat_hair: rt::Sig = rt::Sig { name: "_cat_hair", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cat_habit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o630 = rt::get(&{ let o632 = v_understood.clone(); if rt::truthy(&o632) { o632 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o630) { o630 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__KNEAD_SAID), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__KNEAD_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HEAD_SAID), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__HEADBUTT_REPLY));
    }
    return Ok(rt::g(n::G__ON_YOU_REPLY));
}
static SIG__cat_habit: rt::Sig = rt::Sig { name: "_cat_habit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The companion answer, in the animal the line names or the chat was last about.
pub fn _small_pet_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::index(&rt::g(n::G__SMALL_PET_ALONE), &self::_the_small_pet(&[v_memory.clone(), v_understood.clone()])?)?);
}
static SIG__small_pet_alone: rt::Sig = rt::Sig { name: "_small_pet_alone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The thing being scratched: "door", "floor", "furniture" or "skin", else "".
pub fn _scratching_what(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_what = V::Undef;
    let mut v_key = V::Undef;
    v_words = V::list({ let mut l633: Vec<V> = Vec::new();
    for x634 in rt::iter(&{ let o635 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o635) { o635 } else { rt::k(K + 1).clone() } })? {
    let v_word = x634;
    l633.push(rt::lower(&rt::str(&v_word))?);
    }
l633 });
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    'l637: for x636 in rt::iter(rt::k(K + 320))? {
        let w638 = x636;
        let u638 = rt::unpack(&w638, 2)?;
        v_keys = u638[0].clone();
        v_what = u638[1].clone();
        'l640: for x639 in rt::iter(&v_keys)? {
            v_key = x639;
            if (rt::contains(&v_words, &v_key)? || rt::contains(&v_text, &v_key)?) {
                return Ok(v_what.clone());
            }
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__scratching_what: rt::Sig = rt::Sig { name: "_scratching_what", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _pet_scratching(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_what = V::Undef;
    let mut v_words = V::Undef;
    v_what = self::_scratching_what(&[v_understood.clone()])?;
    v_words = V::list({ let mut l641: Vec<V> = Vec::new();
    for x642 in rt::iter(&{ let o643 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o643) { o643 } else { rt::k(K + 1).clone() } })? {
    let v_word = x642;
    l641.push(rt::lower(&rt::str(&v_word))?);
    }
l641 });
    if (rt::eq_str(&v_what, "furniture") && { let mut r644 = false;
    'g644: for x645 in rt::iter(&v_words)? {
    let v_word = x645;
    if rt::contains(&rt::g(n::G__DOG_WORDS), &v_word)? { r644 = true; break 'g644; }
    }
r644 }) {
        return Ok(rt::index(&rt::g(n::G__PET_SCRATCHING), rt::k(K + 321 /* furniture-dog */))?);
    }
    return Ok(rt::index(&rt::g(n::G__PET_SCRATCHING), &v_what)?);
}
static SIG__pet_scratching: rt::Sig = rt::Sig { name: "_pet_scratching", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a person other than the speaker is the one bitten, scratched or stung.
pub fn _a_person_was_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l646: Vec<V> = Vec::new();
    for x647 in rt::iter(&{ let o648 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o648) { o648 } else { rt::k(K + 1).clone() } })? {
    let v_word = x647;
    l646.push(rt::lower(&rt::str(&v_word))?);
    }
l646 });
    'l650: for x649 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w651 = x649;
        let u651 = rt::unpack(&w651, 2)?;
        v_at = u651[0].clone();
        v_word = u651[1].clone();
        if rt::contains(&rt::g(n::G__HURT_VERBS), &v_word)? {
            if { let mut r652 = false;
            'g652: for x653 in rt::iter(&rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(5))?, &V::None)?)? {
            let v_near = x653;
            if rt::contains(&rt::g(n::G__HURT_PERSON), &v_near)? { r652 = true; break 'g652; }
            }
r652 } {
                return Ok(V::Bool(true));
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HURT_PASSIVE), "search", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 0 /*   */))?], &[])?) {
        return Ok(V::Bool({ let mut r654 = false;
        'g654: for x655 in rt::iter(&v_words)? {
        let v_word = x655;
        if rt::contains(&rt::g(n::G__HURT_PERSON), &v_word)? { r654 = true; break 'g654; }
        }
r654 }));
    }
    return Ok(V::Bool(false));
}
static SIG__a_person_was_hurt: rt::Sig = rt::Sig { name: "_a_person_was_hurt", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The wound care, and then the half that belongs to the person who was hurt.
pub fn _the_person_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t656 = rt::Set::default();
    for x657 in rt::iter(&{ let o658 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o658) { o658 } else { rt::k(K + 1).clone() } })? {
    let v_word = x657;
    let y656 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t656, y656)?;
    }
t656 });
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_BITE_CHILD_WORDS)], &[])?)? {
        if rt::meets(&v_words, &rt::g(n::G__DOG_WORDS))? {
            return Ok(rt::add(&rt::g(n::G__HURT_WOUND), &rt::g(n::G_BITE_REPORT_CHILD))?);
        }
        return Ok(rt::add(&rt::g(n::G__HURT_WOUND), &rt::g(n::G__HURT_ANOTHER_ANIMAL))?);
    }
    if rt::meets(&v_words, &rt::g(n::G__DOG_WORDS))? {
        if rt::meets(&v_words, &rt::g(n::G__HURT_STRANGER))? {
            return Ok(rt::add(&rt::g(n::G__HURT_WOUND), &rt::g(n::G_BITE_REPORT))?);
        }
        return Ok(rt::add(&rt::g(n::G__HURT_WOUND), &rt::g(n::G__HURT_OWN_HOME))?);
    }
    return Ok(rt::add(&rt::g(n::G__HURT_WOUND), &rt::g(n::G__HURT_ANOTHER_ANIMAL))?);
}
static SIG__the_person_hurt: rt::Sig = rt::Sig { name: "_the_person_hurt", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "it smells like a wet dog" describes a smell, so no animal has been in the water.
pub fn _a_smell_is_not_a_soaking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SMELL_OF_AN_ANIMAL), "search", &[self::_said(&[v_understood.clone()])?], &[])?)));
}
static SIG__a_smell_is_not_a_soaking: rt::Sig = rt::Sig { name: "_a_smell_is_not_a_soaking", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_animal_got_wet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMAL_IN_THE_WATER), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SOAKING), "search", &[v_said.clone()], &[])?))));
}
static SIG__the_animal_got_wet: rt::Sig = rt::Sig { name: "_the_animal_got_wet", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a smell of an animal, or a coat the machine is full of.
///
/// The two faults share a shape: an animal and a place with water in it, and the card about
/// drying a soaked pet. The smell is about what something smells of (`_a_smell_is_not_a_soaking`).
/// The hair is about the cleaning: a machine, a drum or a filter full of dog hair has not had a
/// dog in it, and the answer is the hair card, not the drying one. A line with a wet or a fall
/// in it keeps the row, so "my cat fell in the sink and smells of soap" still gets the drying.
pub fn _a_soaking_is_not_a_smell_or_a_hair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__SMELL_OF_AN_ANIMAL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__THE_COAT_THE_MACHINE_IS_FULL_OF), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_SOAKING), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_soaking_is_not_a_smell_or_a_hair: rt::Sig = rt::Sig { name: "_a_soaking_is_not_a_smell_or_a_hair", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The cable card, with the after-a-bite half in front when the bite has already happened.
pub fn _pet_cable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_shocked = V::Undef;
    let mut v_bitten_live = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 196 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o659 = rt::get(&{ let o661 = v_understood.clone(); if rt::truthy(&o661) { o661 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o659) { o659 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_shocked = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PET_SHOCKED), "search", &[v_text.clone()], &[])?));
    v_bitten_live = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PET_CHEWED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__PET_LIVE), "search", &[v_text.clone()], &[])?)));
    if (rt::truthy(&v_shocked) || rt::truthy(&v_bitten_live)) {
        return Ok(rt::k(K + 322).clone());
    }
    return Ok(rt::k(K + 323).clone());
}
static SIG__pet_cable: rt::Sig = rt::Sig { name: "_pet_cable", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pet_shivers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o662 = rt::get(&{ let o664 = v_understood.clone(); if rt::truthy(&o664) { o664 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o662) { o662 } else { rt::k(K + 3 /*  */).clone() } })?;
    if rt::truthy(&self::_a_word_in(&[v_text.clone(), rt::g(n::G__HORSE)])?) {
        return Ok(rt::k(K + 324).clone());
    }
    if rt::truthy(&self::_a_word_in(&[v_text.clone(), rt::g(n::G__THIN_COAT)])?) {
        return Ok(rt::k(K + 325).clone());
    }
    return Ok(rt::k(K + 326).clone());
}
static SIG__pet_shivers: rt::Sig = rt::Sig { name: "_pet_shivers", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _horse_lame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_foot = V::Undef;
    v_text = rt::lower(&{ let o665 = rt::get(&{ let o667 = v_understood.clone(); if rt::truthy(&o667) { o667 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o665) { o665 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_foot = self::_a_word_in(&[v_text.clone(), rt::k(K + 327).clone()])?;
    if rt::truthy(&v_foot) {
        return Ok(rt::k(K + 328).clone());
    }
    return Ok(rt::k(K + 329).clone());
}
static SIG__horse_lame: rt::Sig = rt::Sig { name: "_horse_lame", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _horse_off_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_eating = V::Undef;
    v_text = rt::lower(&{ let o668 = rt::get(&{ let o670 = v_understood.clone(); if rt::truthy(&o670) { o670 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o668) { o668 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_eating = self::_a_word_in(&[v_text.clone(), rt::k(K + 330).clone()])?;
    if rt::truthy(&v_eating) {
        return Ok(rt::k(K + 331).clone());
    }
    return Ok(rt::k(K + 332).clone());
}
static SIG__horse_off_food: rt::Sig = rt::Sig { name: "_horse_off_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _pet_moult(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o671 = rt::get(&{ let o673 = v_understood.clone(); if rt::truthy(&o673) { o673 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o671) { o671 } else { rt::k(K + 3 /*  */).clone() } })?;
    if rt::truthy(&self::_a_word_in(&[v_text.clone(), rt::k(K + 333).clone()])?) {
        return Ok(rt::k(K + 334).clone());
    }
    return Ok(rt::k(K + 335).clone());
}
static SIG__pet_moult: rt::Sig = rt::Sig { name: "_pet_moult", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _pet_snoring(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o674 = rt::get(&{ let o676 = v_understood.clone(); if rt::truthy(&o676) { o676 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o674) { o674 } else { rt::k(K + 3 /*  */).clone() } })?;
    if rt::truthy(&self::_a_word_in(&[v_text.clone(), rt::g(n::G__FLAT_FACE)])?) {
        return Ok(rt::k(K + 336).clone());
    }
    return Ok(rt::k(K + 337).clone());
}
static SIG__pet_snoring: rt::Sig = rt::Sig { name: "_pet_snoring", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The breathing row, or None for a person's own breath.
pub fn _pet_breathing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o677 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o677) { o677 } else { rt::k(K + 3 /*  */).clone() } })?;
    if { let mut r678 = false;
    'g678: for x679 in rt::iter(&rt::g(n::G__NOT_A_PERSON_BREATHING))? {
    let v_w = x679;
    if rt::contains(&v_text, &v_w)? { r678 = true; break 'g678; }
    }
r678 } {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_word_in(&[v_text.clone(), rt::g(n::G__PET_ANIMAL)])?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_text, rt::k(K + 338 /* asthma */))? || rt::contains(&v_text, rt::k(K + 339 /* inhaler */))?) {
        return Ok(V::None);
    }
    if { let mut r680 = false;
    'g680: for x681 in rt::iter(&rt::g(n::G__BEEN_ACTIVE))? {
    let v_w = x681;
    if rt::contains(&v_text, &v_w)? { r680 = true; break 'g680; }
    }
r680 } {
        return Ok(rt::index(&rt::g(n::G__PET_BREATHING_REPLY), &V::Int(1))?);
    }
    return Ok(rt::index(&rt::g(n::G__PET_BREATHING_REPLY), &V::Int(0))?);
}
static SIG__pet_breathing: rt::Sig = rt::Sig { name: "_pet_breathing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _horse_sweating(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o682 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o682) { o682 } else { rt::k(K + 3 /*  */).clone() } })?;
    if !{ let mut r683 = false;
    'g683: for x684 in rt::iter(&rt::g(n::G__HORSE))? {
    let v_w = x684;
    if rt::contains(&v_text, &v_w)? { r683 = true; break 'g683; }
    }
r683 } {
        return Ok(V::None);
    }
    if { let mut r685 = false;
    'g685: for x686 in rt::iter(&rt::g(n::G__HORSE_BEEN_WORKING))? {
    let v_p = x686;
    if rt::contains(&v_text, &v_p)? { r685 = true; break 'g685; }
    }
r685 } {
        return Ok(rt::index(&rt::g(n::G__SWEATING_REPLY), &V::Int(1))?);
    }
    return Ok(rt::index(&rt::g(n::G__SWEATING_REPLY), &V::Int(0))?);
}
static SIG__horse_sweating: rt::Sig = rt::Sig { name: "_horse_sweating", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The animal the line names, as {one, they, kind}, or the dog these answers default to.
pub fn _the_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pointed_at = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o687 = rt::get(&{ let o689 = v_understood.clone(); if rt::truthy(&o689) { o689 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o687) { o687 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    v_pointed_at = rt::lower(&rt::str(&{ let o690 = rt::get(&{ let o692 = v_understood.clone(); if rt::truthy(&o692) { o692 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 97 /* animal_in_hand */))?; if rt::truthy(&o690) { o690 } else { rt::k(K + 3 /*  */).clone() } }))?;
    'l694: for x693 in rt::iter(&rt::g(n::G__ANI_KIND))? {
        let w695 = x693;
        let u695 = rt::unpack(&w695, 2)?;
        v_kind = u695[0].clone();
        v_words = u695[1].clone();
        'l697: for x696 in rt::iter(&v_words)? {
            v_word = x696;
            if (rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || (rt::truthy(&v_pointed_at) && rt::truthy(&rt::method(&v_pointed_at, "startswith", &[v_word.clone()], &[])?))) {
                if rt::eq_str(&v_kind, "guinea pig") {
                    return Ok({ let mut d698 = rt::Dict::default();
rt::dict_put(&mut d698, rt::k(K + 99 /* one */).clone(), rt::k(K + 340 /* a guinea pig */).clone())?;
rt::dict_put(&mut d698, rt::k(K + 341 /* One */).clone(), rt::k(K + 342 /* A guinea pig */).clone())?;
rt::dict_put(&mut d698, rt::k(K + 102 /* they */).clone(), rt::k(K + 343 /* guinea pigs */).clone())?;
rt::dict_put(&mut d698, rt::k(K + 126 /* them */).clone(), rt::k(K + 344 /* it */).clone())?;
rt::dict_put(&mut d698, rt::k(K + 101 /* kind */).clone(), v_kind.clone())?;
V::dict(d698) });
                }
                if rt::eq_str(&v_kind, "horse") {
                    return Ok({ let mut d699 = rt::Dict::default();
rt::dict_put(&mut d699, rt::k(K + 99 /* one */).clone(), rt::k(K + 345 /* a horse */).clone())?;
rt::dict_put(&mut d699, rt::k(K + 341 /* One */).clone(), rt::k(K + 346 /* A horse */).clone())?;
rt::dict_put(&mut d699, rt::k(K + 102 /* they */).clone(), rt::k(K + 347 /* horses */).clone())?;
rt::dict_put(&mut d699, rt::k(K + 126 /* them */).clone(), rt::k(K + 344 /* it */).clone())?;
rt::dict_put(&mut d699, rt::k(K + 101 /* kind */).clone(), v_kind.clone())?;
V::dict(d699) });
                }
                return Ok({ let mut d700 = rt::Dict::default();
rt::dict_put(&mut d700, rt::k(K + 99 /* one */).clone(), rt::add(rt::k(K + 348 /* a  */), &v_kind)?)?;
rt::dict_put(&mut d700, rt::k(K + 341 /* One */).clone(), rt::add(rt::k(K + 271 /* A  */), &v_kind)?)?;
rt::dict_put(&mut d700, rt::k(K + 102 /* they */).clone(), rt::add(&v_kind, rt::k(K + 95 /* s */))?)?;
rt::dict_put(&mut d700, rt::k(K + 126 /* them */).clone(), rt::k(K + 344 /* it */).clone())?;
rt::dict_put(&mut d700, rt::k(K + 101 /* kind */).clone(), v_kind.clone())?;
V::dict(d700) });
            }
        }
    }
    return Ok({ let mut d701 = rt::Dict::default();
rt::dict_put(&mut d701, rt::k(K + 99 /* one */).clone(), rt::k(K + 349 /* an animal */).clone())?;
rt::dict_put(&mut d701, rt::k(K + 341 /* One */).clone(), rt::k(K + 350 /* An animal */).clone())?;
rt::dict_put(&mut d701, rt::k(K + 102 /* they */).clone(), rt::k(K + 351 /* animals */).clone())?;
rt::dict_put(&mut d701, rt::k(K + 126 /* them */).clone(), rt::k(K + 344 /* it */).clone())?;
rt::dict_put(&mut d701, rt::k(K + 101 /* kind */).clone(), rt::k(K + 119 /* animal */).clone())?;
V::dict(d701) });
}
static SIG__the_animal: rt::Sig = rt::Sig { name: "_the_animal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _pet_back_legs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_the_animal(&[v_understood.clone()])?;
    if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "horse") {
        return Ok(rt::k(K + 352).clone());
    }
    return Ok(rt::method(rt::k(K + 353), "format", &[], &{ let mut w702: Vec<(&'static str, V)> = Vec::new(); w702.extend(rt::keywords(&v_pet)?); w702 })?);
}
static SIG__pet_back_legs: rt::Sig = rt::Sig { name: "_pet_back_legs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pet_wobbly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_the_animal(&[v_understood.clone()])?;
    if rt::eq_str(&rt::index(&v_pet, rt::k(K + 101 /* kind */))?, "horse") {
        return Ok(rt::method(rt::k(K + 354), "format", &[], &{ let mut w703: Vec<(&'static str, V)> = Vec::new(); w703.extend(rt::keywords(&v_pet)?); w703 })?);
    }
    return Ok(rt::method(rt::k(K + 355), "format", &[], &{ let mut w704: Vec<(&'static str, V)> = Vec::new(); w704.extend(rt::keywords(&v_pet)?); w704 })?);
}
static SIG__pet_wobbly: rt::Sig = rt::Sig { name: "_pet_wobbly", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pet_not_moving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_pet = V::Undef;
    v_pet = self::_the_animal(&[v_understood.clone()])?;
    return Ok(rt::method(rt::k(K + 356), "format", &[], &{ let mut w705: Vec<(&'static str, V)> = Vec::new(); w705.extend(rt::keywords(&v_pet)?); w705 })?);
}
static SIG__pet_not_moving: rt::Sig = rt::Sig { name: "_pet_not_moving", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pet_dirty_bottom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 357).clone());
}
static SIG__pet_dirty_bottom: rt::Sig = rt::Sig { name: "_pet_dirty_bottom", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRESENT_ASK, rt::import_from(crate::knowledge::lookup::ID, "PRESENT_ASK")?);
    rt::gset(n::G_about_them, rt::import_from(crate::knowledge::lookup::ID, "about_them")?);
    rt::gset(n::G_a_weight, rt::import_from(crate::knowledge::lookup::ID, "a_weight")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_keeping_an_eye_on_it, rt::import_from(crate::knowledge::lookup::ID, "not_keeping_an_eye_on_it")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 358).clone());
    rt::gset(n::G_DOG_BREEDS, rt::k(K + 359).clone());
    rt::gset(n::G_CAT_BREEDS, rt::k(K + 360).clone());
    rt::gset(n::G_ANIMAL_NOUNS, rt::add(&rt::add(rt::k(K + 361), &rt::g_checked(n::G_DOG_BREEDS, "DOG_BREEDS")?)?, &rt::g_checked(n::G_CAT_BREEDS, "CAT_BREEDS")?)?);
    rt::gset(n::G__THE_CLAW_ANIMALS, rt::freeze({ let mut t706 = rt::Set::default();
    for x707 in rt::iter(&rt::g_checked(n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?)? {
    let v_word = x707;
    if !!rt::contains(rt::k(K + 362), &v_word)? { continue; }
    let y706 = v_word.clone();
    rt::set_put(&mut t706, y706)?;
    }
t706 }));
    rt::gset(n::G__an_animal_did_it, rt::def(&SIG__an_animal_did_it, vec![], self::_an_animal_did_it));
    rt::gset(n::G__NEW_ANIMAL_REACTION, rt::k(K + 363).clone());
    rt::gset(n::G__CAT_WARNING, rt::k(K + 364).clone());
    rt::gset(n::G__AGE_WORDS, rt::k(K + 365).clone());
    rt::gset(n::G__AGE_PATTERN, rt::pattern(rt::k(K + 366), &V::Int(0))?);
    rt::gset(n::G__DOG_SENIOR_YEARS, V::Int(7));
    rt::gset(n::G__dog_age_years, rt::def(&SIG__dog_age_years, vec![], self::_dog_age_years));
    rt::gset(n::G__DOG_STIFF, rt::b(B::frozenset, &[rt::k(K + 367).clone()], &[])?);
    rt::gset(n::G__FISHING_SPORT, rt::b(B::frozenset, &[rt::k(K + 368).clone()], &[])?);
    rt::gset(n::G__FISH_CARE, rt::b(B::frozenset, &[rt::k(K + 369).clone()], &[])?);
    rt::gset(n::G__fish_not_the_sport, rt::def(&SIG__fish_not_the_sport, vec![], self::_fish_not_the_sport));
    rt::gset(n::G__dog_not_young, rt::def(&SIG__dog_not_young, vec![], self::_dog_not_young));
    rt::gset(n::G__A_MEDICINE_WORD, rt::b(B::frozenset, &[rt::k(K + 370).clone()], &[])?);
    rt::gset(n::G__A_WARNING_WORD, rt::b(B::frozenset, &[rt::k(K + 371).clone()], &[])?);
    rt::gset(n::G__A_HELD_WORD, rt::b(B::frozenset, &[rt::k(K + 372).clone()], &[])?);
    rt::gset(n::G__a_medicine_line, rt::def(&SIG__a_medicine_line, vec![], self::_a_medicine_line));
    rt::gset(n::G__HANDLING_WARNING, rt::b(B::frozenset, &[rt::k(K + 373).clone()], &[])?);
    rt::gset(n::G__HANDLING_WORD, rt::b(B::frozenset, &[rt::k(K + 374).clone()], &[])?);
    rt::gset(n::G__a_handling_growl_line, rt::def(&SIG__a_handling_growl_line, vec![], self::_a_handling_growl_line));
    rt::gset(n::G__a_guarding_line, rt::def(&SIG__a_guarding_line, vec![], self::_a_guarding_line));
    rt::gset(n::G__A_TEETH_SHOW, rt::b(B::frozenset, &[rt::k(K + 375).clone()], &[])?);
    rt::gset(n::G__A_LITTLE_ONE, rt::b(B::frozenset, &[rt::k(K + 376).clone()], &[])?);
    rt::gset(n::G__HANDS_OR_PLAY, rt::b(B::frozenset, &[rt::k(K + 377).clone()], &[])?);
    rt::gset(n::G__a_warning_sound_said, rt::def(&SIG__a_warning_sound_said, vec![], self::_a_warning_sound_said));
    rt::gset(n::G__cat_biting, rt::def(&SIG__cat_biting, vec![], self::_cat_biting));
    rt::gset(n::G__A_CREATURE, rt::pattern(rt::k(K + 378), &V::Int(0))?);
    rt::gset(n::G__an_eaten_creature, rt::def(&SIG__an_eaten_creature, vec![], self::_an_eaten_creature));
    rt::gset(n::G__A_FUNGUS, rt::pattern(rt::k(K + 379), &V::Int(0))?);
    rt::gset(n::G__A_FUNGUS_HAS_GONE_DOWN, rt::pattern(rt::k(K + 380), &V::Int(0))?);
    rt::gset(n::G__an_eaten_fungus, rt::def(&SIG__an_eaten_fungus, vec![], self::_an_eaten_fungus));
    rt::gset(n::G__PREGNANT_SELF, rt::k(K + 381).clone());
    rt::gset(n::G__cat_and_baby, rt::def(&SIG__cat_and_baby, vec![], self::_cat_and_baby));
    rt::gset(n::G_NEUTER_WHY, rt::k(K + 382).clone());
    rt::gset(n::G_NEUTER_AGAINST, rt::k(K + 383).clone());
    rt::gset(n::G_NEUTER_AGAINST_RABBIT, rt::k(K + 384).clone());
    rt::gset(n::G_NEUTER_NOT_WRITTEN_FOR, rt::k(K + 385).clone());
    rt::gset(n::G_NEUTER_SAYS_NOT, rt::pattern(rt::k(K + 386), &V::Int(0))?);
    rt::gset(n::G__neuter_why, rt::def(&SIG__neuter_why, vec![], self::_neuter_why));
    rt::gset(n::G_NEUTER_WHY_WORDS, rt::k(K + 387).clone());
    rt::gset(n::G__WEIGHING_UP, rt::pattern(rt::k(K + 388), &V::Int(0))?);
    rt::gset(n::G__FOR_THE_CAT, rt::pattern(rt::k(K + 389), &V::Int(0))?);
    rt::gset(n::G__TWO_OF_THEM, rt::pattern(rt::k(K + 390 /* \\btwo (?:cats|kittens)\\b|\\bpair of (?:cats|kittens)\\b */), &V::Int(2))?);
    rt::gset(n::G__kitten_kit, rt::def(&SIG__kitten_kit, vec![], self::_kitten_kit));
    rt::gset(n::G__SMALL_PET_KIT, rt::k(K + 391).clone());
    let w708 = rt::k(K + 392).clone();
    rt::set_index(&rt::g_checked(n::G__SMALL_PET_KIT, "_SMALL_PET_KIT")?, rt::k(K + 20 /* rabbit */), w708)?;
    rt::gset(n::G__BUYING_FOR, rt::pattern(rt::k(K + 393), &V::Int(0))?);
    rt::gset(n::G__the_buying_shape, rt::def(&SIG__the_buying_shape, vec![], self::_the_buying_shape));
    rt::gset(n::G__GUINEA_PIG_RE, rt::pattern(rt::k(K + 394 /* \\b(guinea ?pigs?|guineas?|cav(?:y|ies))\\b */), &V::Int(0))?);
    rt::gset(n::G__RABBIT_RE, rt::pattern(rt::k(K + 395 /* \\b(rabbits?|bunn(?:y|ies))\\b */), &V::Int(0))?);
    rt::gset(n::G__HAMSTER_RE, rt::pattern(rt::k(K + 396 /* \\b(hamsters?|syrian|dwarf hamster)\\b */), &V::Int(0))?);
    rt::gset(n::G__PET_NAMES, V::tuple(vec![V::tuple(vec![rt::k(K + 86 /* guinea pig */).clone(), rt::g_checked(n::G__GUINEA_PIG_RE, "_GUINEA_PIG_RE")?]), V::tuple(vec![rt::k(K + 20 /* rabbit */).clone(), rt::g_checked(n::G__RABBIT_RE, "_RABBIT_RE")?]), V::tuple(vec![rt::k(K + 25 /* hamster */).clone(), rt::g_checked(n::G__HAMSTER_RE, "_HAMSTER_RE")?]), V::tuple(vec![rt::k(K + 92 /* tortoise */).clone(), rt::pattern(rt::k(K + 397 /* \\b(tortoises?|tort|terrapins?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 88 /* bird */).clone(), rt::pattern(rt::k(K + 398), &V::Int(0))?]), V::tuple(vec![rt::k(K + 399 /* fish */).clone(), rt::pattern(rt::k(K + 400 /* \\b(goldfish|fish|koi|betta|gupp(?:y|ies))\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 27 /* cat */).clone(), rt::pattern(rt::k(K + 401 /* \\b(cats?|kittens?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 109 /* dog */).clone(), rt::pattern(rt::k(K + 402 /* \\b(dogs?|pupp(?:y|ies))\\b */), &V::Int(0))?])]));
    rt::gset(n::G__the_pet_named, rt::def(&SIG__the_pet_named, vec![V::Undef, V::Undef, V::None], self::_the_pet_named));
    rt::gset(n::G__the_small_pet, rt::def(&SIG__the_small_pet, vec![], self::_the_small_pet));
    rt::gset(n::G__CLEANING_ASK, rt::pattern(rt::k(K + 403), &V::Int(0))?);
    rt::gset(n::G__PET_CLEANING, rt::k(K + 404).clone());
    rt::gset(n::G__PET_SETUP, rt::b(B::dict, &[rt::g_checked(n::G__SMALL_PET_KIT, "_SMALL_PET_KIT")?], &[])?);
    let w709 = rt::k(K + 405).clone();
    rt::set_index(&rt::g_checked(n::G__PET_SETUP, "_PET_SETUP")?, rt::k(K + 25 /* hamster */), w709)?;
    rt::gset(n::G__small_pet_setup, rt::def(&SIG__small_pet_setup, vec![], self::_small_pet_setup));
    rt::gset(n::G__the_hamster_basics, rt::def(&SIG__the_hamster_basics, vec![], self::_the_hamster_basics));
    rt::gset(n::G__PET_CHECKUP, rt::k(K + 406).clone());
    rt::gset(n::G__the_pet_checkup, rt::def(&SIG__the_pet_checkup, vec![], self::_the_pet_checkup));
    rt::gset(n::G__PET_LITTER, rt::k(K + 407).clone());
    rt::gset(n::G__the_litter_routine, rt::def(&SIG__the_litter_routine, vec![], self::_the_litter_routine));
    rt::gset(n::G_GUMS_COLOUR, rt::k(K + 408).clone());
    rt::gset(n::G_GUMS_FINE, rt::k(K + 409).clone());
    rt::gset(n::G_GUMS_ASKING, rt::k(K + 410).clone());
    rt::gset(n::G_GUMS_CHANGED, rt::k(K + 411).clone());
    rt::gset(n::G_GUMS_BAD, rt::k(K + 412).clone());
    rt::gset(n::G_GUMS_RED, rt::k(K + 413).clone());
    rt::gset(n::G__pet_mouth, rt::def(&SIG__pet_mouth, vec![], self::_pet_mouth));
    rt::gset(n::G_ILL, rt::k(K + 414).clone());
    rt::gset(n::G_SICK_OR_HURT, rt::k(K + 415).clone());
    rt::gset(n::G_PET_OFF_MEAL, rt::k(K + 416).clone());
    rt::gset(n::G_PET, rt::const_set(rt::k(K + 417), true));
    rt::gset(n::G_SWITCH_WORDS, rt::k(K + 418).clone());
    rt::gset(n::G__a_switch_to_adult_food, rt::def(&SIG__a_switch_to_adult_food, vec![], self::_a_switch_to_adult_food));
    rt::gset(n::G_FEED_ASK, rt::pattern(rt::k(K + 419), &V::Int(0))?);
    rt::gset(n::G_SICK_NOW, rt::pattern(rt::k(K + 420), &V::Int(0))?);
    rt::gset(n::G_DOG_WORD, rt::pattern(rt::k(K + 421 /* \\b(?:dog|dogs|puppy|puppies|pup|pups|bitch|doggy)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_DOG, rt::pattern(rt::k(K + 422), &V::Int(0))?);
    rt::gset(n::G_the_dog_feed_follow_up, rt::def(&SIG_the_dog_feed_follow_up, vec![], self::the_dog_feed_follow_up));
    rt::gset(n::G__dog_feed, rt::def(&SIG__dog_feed, vec![], self::_dog_feed));
    rt::gset(n::G_SLIP_WORDS, rt::k(K + 423).clone());
    rt::gset(n::G_TIGHT_WORDS, rt::k(K + 424).clone());
    rt::gset(n::G_PULL_WORDS, rt::k(K + 425).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_WARY_ONE, rt::k(K + 426).clone());
    rt::gset(n::G_WARY_MANY, rt::k(K + 427).clone());
    rt::gset(n::G__with_cause, rt::def(&SIG__with_cause, vec![], self::_with_cause));
    rt::gset(n::G__barking, rt::def(&SIG__barking, vec![], self::_barking));
    rt::gset(n::G__scared_of, rt::def(&SIG__scared_of, vec![], self::_scared_of));
    rt::gset(n::G__scared_of_plan, rt::def(&SIG__scared_of_plan, vec![], self::_scared_of_plan));
    rt::gset(n::G__dog_night, rt::def(&SIG__dog_night, vec![], self::_dog_night));
    rt::gset(n::G__LEAD_SUBJECTS, rt::b(B::frozenset, &[rt::k(K + 428).clone()], &[])?);
    rt::gset(n::G__LEAD_PHRASES, rt::k(K + 429).clone());
    rt::gset(n::G__on_a_lead, rt::def(&SIG__on_a_lead, vec![], self::_on_a_lead));
    rt::gset(n::G__dog_pulling, rt::def(&SIG__dog_pulling, vec![], self::_dog_pulling));
    rt::gset(n::G__WHERE_IT_LANDED, rt::pattern(rt::k(K + 430), &V::Int(0))?);
    rt::gset(n::G__litter_reply, rt::def(&SIG__litter_reply, vec![], self::_litter_reply));
    rt::gset(n::G_LITTER_REPLY, rt::k(K + 431).clone());
    rt::gset(n::G__BLOCKED, rt::pattern(rt::k(K + 432), &V::Int(0))?);
    rt::gset(n::G__TRYING, rt::pattern(rt::k(K + 433 /* \\b(straining?|trying|keeps? trying|in and out|crying)\\b */), &V::Int(0))?);
    rt::gset(n::G__LITTLE, rt::pattern(rt::k(K + 434 /* \\b(little|nothing|barely|drops?|only a drop|no urine|dry)\\b */), &V::Int(0))?);
    rt::gset(n::G__SPRAY, rt::pattern(rt::k(K + 435 /* \\b(spray|sprays|sprayed|spraying|marking|marks)\\b */), &V::Int(0))?);
    rt::gset(n::G__BLOOD, rt::pattern(rt::k(K + 436), &V::Int(0))?);
    rt::gset(n::G__cat_urine, rt::def(&SIG__cat_urine, vec![], self::_cat_urine));
    rt::gset(n::G_NO_INFECTION_TEXT, rt::k(K + 437).clone());
    rt::gset(n::G__A_CLEAR_RESULT, rt::pattern(rt::k(K + 438), &V::Int(2))?);
    rt::gset(n::G__A_CAT_NAMED, rt::pattern(rt::k(K + 439 /* \\b(cat|cats|kitten|kittens|tom|tomcat|queen|litter)\\b */), &V::Int(2))?);
    rt::gset(n::G__after_a_clear_urine_result, rt::def(&SIG__after_a_clear_urine_result, vec![], self::_after_a_clear_urine_result));
    rt::gset(n::G_LITTER_FINE, rt::k(K + 440).clone());
    rt::gset(n::G__PET_DAIRY_MILK, rt::k(K + 441).clone());
    rt::gset(n::G__pet_dairy, rt::def(&SIG__pet_dairy, vec![], self::_pet_dairy));
    rt::gset(n::G_PLAIN_FISH, rt::k(K + 442).clone());
    rt::gset(n::G_SAFE_FOODS, { let mut d710 = rt::Dict::default();
rt::dict_put(&mut d710, rt::k(K + 443 /* banana */).clone(), rt::k(K + 444 /* a few slices of banana are fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 445 /* apple */).clone(), rt::k(K + 446 /* apple is fine in slices, without the core and pips */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 447 /* carrot */).clone(), rt::k(K + 448 /* carrots are good, raw or cooked */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 449 /* rice */).clone(), rt::k(K + 450).clone())?;
rt::dict_put(&mut d710, rt::k(K + 451 /* chicken */).clone(), rt::k(K + 452 /* plain cooked chicken is fine, with no bones and no skin */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 453 /* peanut */).clone(), rt::k(K + 454 /* peanut butter is fine if the jar has no xylitol in it */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 455 /* egg */).clone(), rt::k(K + 456 /* a cooked egg is fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 457 /* tuna */).clone(), rt::k(K + 458 /* a little tinned tuna in spring water is fine, not the brine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 459 /* blueberr */).clone(), rt::k(K + 460 /* blueberries are fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 461 /* bread */).clone(), rt::k(K + 462 /* a bit of plain bread is fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 463 /* cucumber */).clone(), rt::k(K + 464 /* cucumber is fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 465 /* pumpkin */).clone(), rt::k(K + 466 /* plain cooked pumpkin is fine */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 467 /* watermelon */).clone(), rt::k(K + 468 /* watermelon is fine, without the rind and pips */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 469 /* prawn */).clone(), rt::k(K + 470 /* a prawn or two is fine, cooked and plain */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 471 /* turkey */).clone(), rt::k(K + 472 /* plain cooked turkey is fine, with no skin and no bones */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 473 /* salmon */).clone(), rt::k(K + 474 /* cooked salmon is fine, with no bones; raw salmon is not */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 399 /* fish */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 475 /* cod */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 476 /* haddock */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 477 /* hake */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 478 /* pollock */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 479 /* plaice */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 480 /* tilapia */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 481 /* whitebait */).clone(), rt::g_checked(n::G_PLAIN_FISH, "PLAIN_FISH")?)?;
rt::dict_put(&mut d710, rt::k(K + 482 /* cheese */).clone(), rt::k(K + 483).clone())?;
rt::dict_put(&mut d710, rt::k(K + 484 /* toast */).clone(), rt::k(K + 485).clone())?;
rt::dict_put(&mut d710, rt::k(K + 78 /* yoghurt */).clone(), rt::k(K + 486).clone())?;
rt::dict_put(&mut d710, rt::k(K + 487 /* popcorn */).clone(), rt::k(K + 488).clone())?;
rt::dict_put(&mut d710, rt::k(K + 489 /* pasta */).clone(), rt::k(K + 490 /* plain cooked pasta is fine in a small amount */).clone())?;
rt::dict_put(&mut d710, rt::k(K + 491 /* porridge */).clone(), rt::k(K + 492 /* plain porridge oats, cooked in water, are fine */).clone())?;
V::dict(d710) });
    rt::gset(n::G_CAUTION_FOODS, rt::k(K + 493).clone());
    rt::gset(n::G_PET_ANIMAL_ASK, rt::k(K + 494).clone());
    rt::gset(n::G_CHOCOLATE_FOODS, rt::k(K + 495).clone());
    rt::gset(n::G_RAISIN_FOODS, rt::k(K + 496).clone());
    rt::gset(n::G_CAN_EAT_ASK, rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_SAFE_FOODS, "SAFE_FOODS")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_CAUTION_FOODS, "CAUTION_FOODS")?], &[])?)?, rt::k(K + 497))?);
    rt::gset(n::G__pet_tummy, rt::def(&SIG__pet_tummy, vec![], self::_pet_tummy));
    rt::gset(n::G_SMALL_PET_FOODS, rt::k(K + 498).clone());
    rt::gset(n::G_SMALL_PET_DIET, rt::k(K + 499).clone());
    let w713 = { let mut d711 = rt::Dict::default();
    for x712 in rt::iter(rt::k(K + 500))? {
    let v_food = x712;
    let (a711, b711) = (v_food.clone(), rt::index(&rt::g_checked(n::G_SMALL_PET_DIET, "SMALL_PET_DIET")?, rt::k(K + 92 /* tortoise */))?);
    rt::dict_put(&mut d711, a711, b711)?;
    }
V::dict(d711) };
    rt::set_index(&rt::g_checked(n::G_SMALL_PET_FOODS, "SMALL_PET_FOODS")?, rt::k(K + 92 /* tortoise */), w713)?;
    let w714 = rt::k(K + 501).clone();
    rt::set_index(&rt::g_checked(n::G_SMALL_PET_FOODS, "SMALL_PET_FOODS")?, rt::k(K + 94 /* horse */), w714)?;
    rt::gset(n::G_SMALL_PET_ASK, rt::k(K + 502).clone());
    rt::gset(n::G__small_pet_kind, rt::def(&SIG__small_pet_kind, vec![], self::_small_pet_kind));
    rt::gset(n::G__small_pet_food, rt::def(&SIG__small_pet_food, vec![], self::_small_pet_food));
    rt::gset(n::G__pet_words, rt::def(&SIG__pet_words, vec![], self::_pet_words));
    rt::gset(n::G__IS_PANTING, rt::pattern(rt::k(K + 503 /* \\b(pant|pants|panted|panting)\\b */), &V::Int(0))?);
    rt::gset(n::G__BREATHING_ITSELF, rt::pattern(rt::k(K + 504), &V::Int(0))?);
    rt::gset(n::G__breathing_fast, rt::def(&SIG__breathing_fast, vec![], self::_breathing_fast));
    rt::gset(n::G_OTHER_PETS, rt::k(K + 505).clone());
    rt::gset(n::G_ANIMALS_ILL, rt::k(K + 506).clone());
    rt::gset(n::G__other_pet, rt::def(&SIG__other_pet, vec![], self::_other_pet));
    rt::gset(n::G__pet_wound, rt::def(&SIG__pet_wound, vec![], self::_pet_wound));
    rt::gset(n::G__NEUTER_ALREADY_DONE, rt::pattern(rt::k(K + 507), &V::Int(0))?);
    rt::gset(n::G__NEUTER_NOT_DONE, rt::pattern(rt::k(K + 508), &V::Int(0))?);
    rt::gset(n::G__NEUTER_STILL_ASKED, rt::pattern(rt::k(K + 509), &V::Int(0))?);
    rt::gset(n::G__NEUTER_THE_DAY_OR_AFTER, rt::pattern(rt::k(K + 510), &V::Int(0))?);
    rt::gset(n::G__NEUTER_HOW_TO_TELL, rt::pattern(rt::k(K + 511), &V::Int(0))?);
    rt::gset(n::G__NEUTER_BEHAVIOUR, rt::pattern(rt::k(K + 512), &V::Int(0))?);
    rt::gset(n::G__NEUTER_NOT_YET, rt::pattern(rt::k(K + 513), &V::Int(0))?);
    rt::gset(n::G__NEUTER_ALSO_ABOUT, rt::pattern(rt::k(K + 514), &V::Int(0))?);
    rt::gset(n::G__the_neuter_is_done, rt::def(&SIG__the_neuter_is_done, vec![], self::_the_neuter_is_done));
    rt::gset(n::G__the_sex_words, rt::def(&SIG__the_sex_words, vec![], self::_the_sex_words));
    rt::gset(n::G__the_neuter_sex, rt::def(&SIG__the_neuter_sex, vec![], self::_the_neuter_sex));
    rt::gset(n::G__the_neuter_is_done_reply, rt::def(&SIG__the_neuter_is_done_reply, vec![], self::_the_neuter_is_done_reply));
    rt::gset(n::G__pet_neuter, rt::def(&SIG__pet_neuter, vec![], self::_pet_neuter));
    rt::gset(n::G_DOG_PAW_LICK_REPLY, rt::k(K + 515).clone());
    rt::gset(n::G_CAT_PAW_LICK_REPLY, rt::k(K + 516).clone());
    rt::gset(n::G__paw_licking, rt::def(&SIG__paw_licking, vec![], self::_paw_licking));
    rt::gset(n::G__bone_hazard, rt::def(&SIG__bone_hazard, vec![], self::_bone_hazard));
    rt::gset(n::G__raw_meat, rt::def(&SIG__raw_meat, vec![], self::_raw_meat));
    rt::gset(n::G__grapes, rt::def(&SIG__grapes, vec![], self::_grapes));
    rt::gset(n::G__can_pet_eat, rt::def(&SIG__can_pet_eat, vec![], self::_can_pet_eat));
    rt::gset(n::G__OTHER_PETS_DINNER, rt::k(K + 517).clone());
    rt::gset(n::G__DINNER_TAKEN, rt::k(K + 518).clone());
    rt::gset(n::G__DINNER_STOPPED, rt::k(K + 519).clone());
    rt::gset(n::G__DINNER_ASKED_OR_REFUSED, rt::k(K + 520).clone());
    rt::gset(n::G__A_PERSON_DID_IT, rt::k(K + 521).clone());
    rt::gset(n::G__THE_ANIMAL_IS_ILL, rt::k(K + 522).clone());
    rt::gset(n::G__one_pets_dinner, rt::def(&SIG__one_pets_dinner, vec![V::Undef, V::None], self::_one_pets_dinner));
    rt::gset(n::G_ABOUT_A_DEATH, rt::k(K + 523).clone());
    rt::gset(n::G__rabbit_weather, rt::def(&SIG__rabbit_weather, vec![], self::_rabbit_weather));
    rt::gset(n::G__NOISY_THINGS, rt::k(K + 524).clone());
    rt::gset(n::G__FEAR_WORDS, rt::k(K + 525).clone());
    rt::gset(n::G__noise_fear, rt::def(&SIG__noise_fear, vec![], self::_noise_fear));
    rt::gset(n::G_PET_NAMED, rt::pattern(rt::k(K + 526), &V::Int(0))?);
    rt::gset(n::G_PERSON_NAMED, rt::pattern(rt::k(K + 527), &V::Int(0))?);
    rt::gset(n::G__pet_in_the_talk, rt::def(&SIG__pet_in_the_talk, vec![], self::_pet_in_the_talk));
    rt::gset(n::G__ANIMAL_IN_A_TURN, rt::pattern(rt::k(K + 528), &V::Int(2))?);
    rt::gset(n::G__ONE_ANIMAL, rt::k(K + 529).clone());
    rt::gset(n::G__FOOD_OR_DRINK, rt::pattern(rt::k(K + 530), &V::Int(2))?);
    rt::gset(n::G__PERSON_IN_A_TURN, rt::pattern(rt::k(K + 531), &V::Int(0))?);
    rt::gset(n::G_the_animal_follow_up_line, rt::def(&SIG_the_animal_follow_up_line, vec![], self::the_animal_follow_up_line));
    rt::gset(n::G__pet_drink_more, rt::def(&SIG__pet_drink_more, vec![], self::_pet_drink_more));
    rt::gset(n::G__pet_salt_water, rt::def(&SIG__pet_salt_water, vec![], self::_pet_salt_water));
    rt::gset(n::G_SMALL_PETS, rt::pattern(rt::k(K + 532), &V::Int(0))?);
    rt::gset(n::G__pet_not_drinking, rt::def(&SIG__pet_not_drinking, vec![], self::_pet_not_drinking));
    rt::gset(n::G__pet_thirst, rt::def(&SIG__pet_thirst, vec![], self::_pet_thirst));
    rt::gset(n::G__pet_limp, rt::def(&SIG__pet_limp, vec![], self::_pet_limp));
    rt::gset(n::G__SMALL_PET_NAMED, rt::pattern(rt::k(K + 533), &V::Int(0))?);
    rt::gset(n::G__A_RABBIT_SAID, rt::pattern(rt::k(K + 81 /* \\b(rabbit|rabbits|bunny|bunnies)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_GUINEA_SAID, rt::pattern(rt::k(K + 534 /* \\b(guinea|guinea pigs?|cavy|cavies)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_RODENT_SAID, rt::pattern(rt::k(K + 535), &V::Int(0))?);
    rt::gset(n::G__A_FERRET_SAID, rt::pattern(rt::k(K + 536 /* \\b(ferret|ferrets)\\b */), &V::Int(0))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__A_RODENT_OR_GUINEA, rt::pattern(rt::k(K + 537), &V::Int(0))?);
    rt::gset(n::G__small_pet_handling, rt::def(&SIG__small_pet_handling, vec![], self::_small_pet_handling));
    rt::gset(n::G__A_HOW_TO_HOLD, rt::pattern(rt::k(K + 538), &V::Int(2))?);
    rt::gset(n::G__A_WONT_BE_HELD, rt::pattern(rt::k(K + 539), &V::Int(2))?);
    rt::gset(n::G__A_HURT_OR_FRIGHT, rt::pattern(rt::k(K + 540), &V::Int(2))?);
    rt::gset(n::G__a_plain_hold_is_the_rodents_card, rt::def(&SIG__a_plain_hold_is_the_rodents_card, vec![], self::_a_plain_hold_is_the_rodents_card));
    rt::gset(n::G__PERSON_WORDS, rt::k(K + 541).clone());
    rt::gset(n::G__NEIGHBOUR_DOG, rt::k(K + 542).clone());
    rt::gset(n::G_ANIMALS_MALE, rt::k(K + 543).clone());
    rt::gset(n::G_ANIMALS_FEMALE, rt::k(K + 544).clone());
    rt::gset(n::G_PET_WOUND, rt::k(K + 545).clone());
    rt::gset(n::G_PET_WOUND_REPLY, rt::k(K + 546).clone());
    rt::gset(n::G__PET_LIFESPAN, rt::k(K + 547).clone());
    rt::gset(n::G__BIRD_ALSO_MEAT, rt::k(K + 548).clone());
    rt::gset(n::G__LIFE_SAID, rt::pattern(rt::k(K + 549), &V::Int(0))?);
    rt::gset(n::G__bird_lifespan, rt::def(&SIG__bird_lifespan, vec![], self::_bird_lifespan));
    rt::gset(n::G__LIFESPAN_ASK, rt::k(K + 550).clone());
    rt::gset(n::G__LIFESPAN_AVOID, rt::k(K + 551).clone());
    rt::gset(n::G__LIFESPAN_UNKNOWN, rt::k(K + 552).clone());
    rt::gset(n::G__not_a_weight_of_food, rt::def(&SIG__not_a_weight_of_food, vec![], self::_not_a_weight_of_food));
    rt::gset(n::G__lifespan_entries, rt::def(&SIG__lifespan_entries, vec![], self::_lifespan_entries));
    rt::gset(n::G__NAME_ASK, rt::pattern(rt::k(K + 553), &V::Int(0))?);
    rt::gset(n::G__CALLED_NAME, rt::pattern(rt::k(K + 554), &V::Int(0))?);
    rt::gset(n::G__A_SEASON_WORD, rt::pattern(rt::k(K + 555), &V::Int(0))?);
    rt::gset(n::G__CALLED_NOT_A_NAME, rt::b(B::frozenset, &[rt::k(K + 556).clone()], &[])?);
    rt::gset(n::G__DOG_RECALL_REPLY, rt::k(K + 557).clone());
    rt::gset(n::G__CALLED_NOT_A_NAME_AT_HOME, rt::bit_or(&rt::g_checked(n::G__CALLED_NOT_A_NAME, "_CALLED_NOT_A_NAME")?, &rt::b(B::frozenset, &[rt::k(K + 558).clone()], &[])?)?);
    rt::gset(n::G__not_a_named_cat, rt::def(&SIG__not_a_named_cat, vec![], self::_not_a_named_cat));
    rt::gset(n::G__A_CAT_IN_THE_LINE, rt::pattern(rt::k(K + 559), &V::Int(0))?);
    rt::gset(n::G__a_cat_in_the_line, rt::def(&SIG__a_cat_in_the_line, vec![], self::_a_cat_in_the_line));
    rt::gset(n::G__A_NEWBORN_WORD, rt::pattern(rt::k(K + 560), &V::Int(0))?);
    rt::gset(n::G__A_CARE_PHRASE, rt::pattern(rt::k(K + 561 /* \\b(?:look after|looking after|care for|caring for)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_litter_is_what_is_asked_about, rt::def(&SIG__a_litter_is_what_is_asked_about, vec![], self::_a_litter_is_what_is_asked_about));
    rt::gset(n::G__LOSS_SAID, rt::pattern(rt::k(K + 562), &V::Int(0))?);
    rt::gset(n::G__PUT_TO_SLEEP, rt::pattern(rt::k(K + 563 /* \\bput(?:ting|s)?\\b(?:\\W+\\w+){0,4}\\W+(?:down|to sleep)\\b */), &V::Int(0))?);
    rt::gset(n::G_LOSS_REPLY, rt::k(K + 564).clone());
    rt::gset(n::G__DEAD_NOT_THE_PET, rt::pattern(rt::k(K + 565), &V::Int(0))?);
    rt::gset(n::G__PET_ATE_OR_ILL, rt::pattern(rt::k(K + 566), &V::Int(0))?);
    rt::gset(n::G__THE_PET_IS_DYING, rt::pattern(rt::k(K + 567), &V::Int(0))?);
    rt::gset(n::G_PREY_DEATH_REPLY, rt::k(K + 568).clone());
    rt::gset(n::G__pet_loss, rt::def(&SIG__pet_loss, vec![], self::_pet_loss));
    rt::gset(n::G__PREY_NAMED, rt::pattern(rt::k(K + 569), &V::Int(0))?);
    rt::gset(n::G__BRINGING_IT_IN, rt::pattern(rt::k(K + 570), &V::Int(0))?);
    rt::gset(n::G__A_BARE_DEATH, rt::pattern(rt::k(K + 571), &V::Int(0))?);
    rt::gset(n::G__THE_ANIMAL_IS_NAMED, rt::pattern(rt::k(K + 572), &V::Int(0))?);
    rt::gset(n::G__A_REPEATED_DEATH, rt::pattern(rt::k(K + 573), &V::Int(0))?);
    rt::gset(n::G__AN_ANIMAL_OF_THEIRS, rt::pattern(rt::k(K + 574), &V::Int(0))?);
    rt::gset(n::G__the_line_above, rt::def(&SIG__the_line_above, vec![], self::_the_line_above));
    rt::gset(n::G__a_death_the_line_does_not_name, rt::def(&SIG__a_death_the_line_does_not_name, vec![], self::_a_death_the_line_does_not_name));
    rt::gset(n::G__dog_recall, rt::def(&SIG__dog_recall, vec![], self::_dog_recall));
    rt::gset(n::G__a_name_is_being_given, rt::def(&SIG__a_name_is_being_given, vec![], self::_a_name_is_being_given));
    rt::gset(n::G_CAT_AND_CHILDREN, rt::k(K + 575).clone());
    rt::gset(n::G__CHILD_WORRY, rt::k(K + 576).clone());
    rt::gset(n::G__cat_and_children, rt::def(&SIG__cat_and_children, vec![], self::_cat_and_children));
    rt::gset(n::G_PET_COST_RESCUE, rt::pattern(rt::k(K + 577), &V::Int(0))?);
    rt::gset(n::G_PET_COST_BREEDER, rt::pattern(rt::k(K + 578), &V::Int(0))?);
    rt::gset(n::G_PET_COST_KITTEN, rt::pattern(rt::k(K + 579 /* \\b(?:kitten|kittens|cat|cats)\\b */), &V::Int(0))?);
    rt::gset(n::G_PET_COST_RESCUE_LINE, rt::k(K + 580).clone());
    rt::gset(n::G_PET_COST_BREEDER_LINE, rt::k(K + 581).clone());
    rt::gset(n::G_PET_COST_KITTEN_LINE, rt::k(K + 582).clone());
    rt::gset(n::G_PET_COST_PUPPY_LINE, rt::k(K + 583).clone());
    rt::gset(n::G_PET_COST_DOG, rt::pattern(rt::k(K + 584 /* \\b(?:dog|dogs|puppy|puppies|pup)\\b */), &V::Int(0))?);
    rt::gset(n::G_PET_COST_ONE_OR_OTHER, rt::pattern(rt::k(K + 585), &V::Int(0))?);
    rt::gset(n::G_PET_COST_COMPARE_LINE, rt::k(K + 586).clone());
    rt::gset(n::G_SMALL_PET_RABBIT, rt::pattern(rt::k(K + 264 /* \\b(?:rabbit|rabbits|bunny|bunnies)\\b */), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_HAMSTER, rt::pattern(rt::k(K + 587 /* \\b(?:hamster|hamsters|gerbil|gerbils)\\b */), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_GUINEA, rt::pattern(rt::k(K + 588 /* \\b(?:guinea pig|guinea pigs|guineapig|guineapigs)\\b */), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_BUDGIE, rt::pattern(rt::k(K + 589 /* \\b(?:budgie|budgies|budgerigar|parakeet|cockatiel|canary)\\b */), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_HORSE, rt::pattern(rt::k(K + 590 /* \\b(?:horse|horses|pony|ponies)\\b */), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_FISH, rt::pattern(rt::k(K + 591), &V::Int(0))?);
    rt::gset(n::G_SMALL_PET_RABBIT_LINE, rt::k(K + 592).clone());
    rt::gset(n::G_SMALL_PET_HAMSTER_LINE, rt::k(K + 593).clone());
    rt::gset(n::G_SMALL_PET_GUINEA_LINE, rt::k(K + 594).clone());
    rt::gset(n::G_SMALL_PET_BUDGIE_LINE, rt::k(K + 595).clone());
    rt::gset(n::G_SMALL_PET_HORSE_LINE, rt::k(K + 596).clone());
    rt::gset(n::G_SMALL_PET_FISH_LINE, rt::k(K + 597).clone());
    rt::gset(n::G__small_pet_cost, rt::def(&SIG__small_pet_cost, vec![], self::_small_pet_cost));
    rt::gset(n::G__pet_cost, rt::def(&SIG__pet_cost, vec![], self::_pet_cost));
    rt::gset(n::G__COAT_MAT, rt::pattern(rt::k(K + 598), &V::Int(0))?);
    rt::gset(n::G__COAT_GREASY, rt::pattern(rt::k(K + 599 /* \\b(greasy|grease|oily|oily coat|stud tail)\\b */), &V::Int(0))?);
    rt::gset(n::G__cat_coat, rt::def(&SIG__cat_coat, vec![], self::_cat_coat));
    rt::gset(n::G__GOING_THIN, rt::k(K + 600).clone());
    rt::gset(n::G__THIN_WORDS, rt::k(K + 601).clone());
    rt::gset(n::G__WEIGHT_UP, rt::k(K + 602).clone());
    rt::gset(n::G__ASKING, rt::k(K + 603).clone());
    rt::gset(n::G__going_thin, rt::def(&SIG__going_thin, vec![], self::_going_thin));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__PONY_FAT, rt::k(K + 604).clone());
    rt::gset(n::G__RABBIT_FAT, rt::k(K + 605).clone());
    rt::gset(n::G__RODENT_FAT, rt::k(K + 606).clone());
    rt::gset(n::G__small_pet_fat, rt::def(&SIG__small_pet_fat, vec![], self::_small_pet_fat));
    rt::gset(n::G__CAT_THIN_REPLY, rt::k(K + 607).clone());
    rt::gset(n::G_DOG_KG, rt::k(K + 608).clone());
    rt::gset(n::G_CAT_KG, rt::k(K + 609).clone());
    rt::gset(n::G__WEIGH_WORDS, rt::k(K + 610).clone());
    rt::gset(n::G__WEIGH_DIRECTION, rt::k(K + 611).clone());
    rt::gset(n::G__a_weigh_question, rt::def(&SIG__a_weigh_question, vec![], self::_a_weigh_question));
    rt::gset(n::G__the_range, rt::def(&SIG__the_range, vec![], self::_the_range));
    rt::gset(n::G__weigh_reply, rt::def(&SIG__weigh_reply, vec![], self::_weigh_reply));
    rt::gset(n::G__cat_weight, rt::def(&SIG__cat_weight, vec![], self::_cat_weight));
    rt::gset(n::G__DOG_THIN_REPLY, rt::k(K + 612).clone());
    rt::gset(n::G__dog_weight, rt::def(&SIG__dog_weight, vec![], self::_dog_weight));
    rt::gset(n::G__WAKING_AVOID, rt::k(K + 613).clone());
    rt::gset(n::G_BITE_NOW, rt::k(K + 614).clone());
    rt::gset(n::G_BITE_TEETH, rt::k(K + 615).clone());
    rt::gset(n::G_BITE_SKIN, rt::k(K + 616).clone());
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_BITE_SOMEONE_ELSE, rt::k(K + 617).clone());
    rt::gset(n::G_BITE_DONE_DEED, rt::k(K + 618).clone());
    rt::gset(n::G_BITE_REPORT, rt::k(K + 619).clone());
    rt::gset(n::G_BITE_REPORT_CHILD, rt::k(K + 620).clone());
    rt::gset(n::G_BITE_CHILD_WORDS, rt::k(K + 621).clone());
    rt::gset(n::G_BITE_DOOR_WORDS, rt::k(K + 622).clone());
    rt::gset(n::G_BITE_OTHERS_HABIT, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_BITE_SOMEONE_ELSE, "BITE_SOMEONE_ELSE")?, &rt::g_checked(n::G_BITE_CHILD_WORDS, "BITE_CHILD_WORDS")?)?, &rt::g_checked(n::G_BITE_DOOR_WORDS, "BITE_DOOR_WORDS")?)?, rt::k(K + 623))?);
    rt::gset(n::G__dog_chewing, rt::def(&SIG__dog_chewing, vec![], self::_dog_chewing));
    rt::gset(n::G__dog_bite_person, rt::def(&SIG__dog_bite_person, vec![], self::_dog_bite_person));
    rt::gset(n::G_PLATE_LEFTOVERS_TEXT, rt::k(K + 624).clone());
    rt::gset(n::G_ATE_LEFTOVERS_TEXT, rt::k(K + 625).clone());
    rt::gset(n::G_LEFT_OVERS_EATEN, rt::k(K + 626).clone());
    rt::gset(n::G_LEFT_OVERS_EATEN_PHRASES, rt::k(K + 627).clone());
    rt::gset(n::G__SMALL_PET_ATE_LEFTOVERS, rt::k(K + 628).clone());
    rt::gset(n::G__SMALL_PET_DIET_OR_PLATE, rt::b(B::dict, &[rt::g_checked(n::G_SMALL_PET_DIET, "SMALL_PET_DIET")?], &[])?);
    let w715 = rt::k(K + 629).clone();
    rt::set_index(&rt::g_checked(n::G__SMALL_PET_DIET_OR_PLATE, "_SMALL_PET_DIET_OR_PLATE")?, rt::k(K + 20 /* rabbit */), w715)?;
    rt::gset(n::G__A_BIN, rt::pattern(rt::k(K + 630 /* \\b(?:bin|bins|rubbish|trash|landfill|compost)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DOG_OR_CAT, rt::pattern(rt::k(K + 631 /* \\b(?:dog|dogs|puppy|pup|pups|cat|cats|kitten|kittens)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_bin_is_the_dogs_question, rt::def(&SIG__the_bin_is_the_dogs_question, vec![], self::_the_bin_is_the_dogs_question));
    rt::gset(n::G__leftovers_answer, rt::def(&SIG__leftovers_answer, vec![], self::_leftovers_answer));
    rt::gset(n::G_STANDS_ASIDE, rt::def(&SIG_STANDS_ASIDE, vec![], self::STANDS_ASIDE));
    rt::gset(n::G__CAT_SICK_REPLY, rt::k(K + 632).clone());
    rt::gset(n::G__DOG_SICK_REPLY, rt::k(K + 633).clone());
    rt::gset(n::G__RABBIT_SICK_REPLY, rt::k(K + 634).clone());
    rt::gset(n::G__chocolate_for, rt::def(&SIG__chocolate_for, vec![], self::_chocolate_for));
    rt::gset(n::G__the_animal_that_ate, rt::def(&SIG__the_animal_that_ate, vec![], self::_the_animal_that_ate));
    rt::gset(n::G__the_small_animal, rt::def(&SIG__the_small_animal, vec![], self::_the_small_animal));
    rt::gset(n::G__small_animal_sick, rt::def(&SIG__small_animal_sick, vec![], self::_small_animal_sick));
    rt::gset(n::G__A_RABBIT, rt::k(K + 333).clone());
    rt::gset(n::G__A_SMALL_ANIMAL, rt::k(K + 635).clone());
    rt::gset(n::G__PET_SICK_AGAIN, rt::k(K + 636).clone());
    rt::gset(n::G__PET_SUBJECT, rt::k(K + 637).clone());
    rt::gset(n::G__A_PERSON, rt::k(K + 638).clone());
    rt::gset(n::G__NOT_A_SPEAKER, rt::k(K + 639).clone());
    rt::gset(n::G__A_PERSON_NAMED, rt::add(&V::tuple({ let mut l716: Vec<V> = Vec::new();
    for x717 in rt::iter(&rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)? {
    let v_word = x717;
    if !!rt::contains(&rt::g_checked(n::G__NOT_A_SPEAKER, "_NOT_A_SPEAKER")?, &v_word)? { continue; }
    l716.push(v_word.clone());
    }
l716 }), rt::k(K + 640))?);
    rt::gset(n::G__NOT_A_CAT_OR_DOG, rt::k(K + 641).clone());
    rt::gset(n::G__this_is_the_pets_talk, rt::def(&SIG__this_is_the_pets_talk, vec![], self::_this_is_the_pets_talk));
    rt::gset(n::G__a_word_in, rt::def(&SIG__a_word_in, vec![], self::_a_word_in));
    rt::gset(n::G__a_person_who_is_not_the_patient, rt::def(&SIG__a_person_who_is_not_the_patient, vec![], self::_a_person_who_is_not_the_patient));
    rt::gset(n::G__A_SPEAKER_IS_ILL, rt::k(K + 642).clone());
    rt::gset(n::G__WHEN_A_VET_IS_NEEDED, rt::k(K + 643).clone());
    rt::gset(n::G__A_VET_IS_FOR_ANIMALS, rt::k(K + 644).clone());
    rt::gset(n::G__the_vet_question, rt::def(&SIG__the_vet_question, vec![], self::_the_vet_question));
    rt::gset(n::G__pet_sick_again, rt::def(&SIG__pet_sick_again, vec![], self::_pet_sick_again));
    rt::gset(n::G__SAYING_FRAME, rt::k(K + 645).clone());
    rt::gset(n::G__SHOPPING_WORDS, rt::k(K + 646).clone());
    rt::gset(n::G__DOG_KIT_LIST, rt::k(K + 647).clone());
    rt::gset(n::G__DOG_KIT_NEWS, rt::k(K + 648).clone());
    rt::gset(n::G__PUPPY_KIT_LIST, rt::k(K + 649).clone());
    rt::gset(n::G__PUPPY_KIT_NEWS, rt::k(K + 650).clone());
    rt::gset(n::G__shopping_or_news, rt::def(&SIG__shopping_or_news, vec![], self::_shopping_or_news));
    rt::gset(n::G__dog_kit, rt::def(&SIG__dog_kit, vec![], self::_dog_kit));
    rt::gset(n::G__puppy_kit, rt::def(&SIG__puppy_kit, vec![], self::_puppy_kit));
    rt::gset(n::G__fish_tank, rt::def(&SIG__fish_tank, vec![], self::_fish_tank));
    rt::gset(n::G__rescue_or_baby, rt::def(&SIG__rescue_or_baby, vec![], self::_rescue_or_baby));
    rt::gset(n::G_HUMAN_TABLET_PETS, rt::k(K + 651).clone());
    rt::gset(n::G_SMALL_FUR, rt::pattern(rt::k(K + 652), &V::Int(0))?);
    rt::gset(n::G_SMALL_FUR_STATE, rt::pattern(rt::k(K + 653), &V::Int(0))?);
    rt::gset(n::G_BIRD_FUR, rt::pattern(rt::k(K + 654), &V::Int(0))?);
    rt::gset(n::G_BIRD_PLUCKING, rt::pattern(rt::k(K + 655), &V::Int(0))?);
    rt::gset(n::G__small_fur_loss, rt::def(&SIG__small_fur_loss, vec![], self::_small_fur_loss));
    rt::gset(n::G__DOG_COOL, rt::k(K + 656).clone());
    rt::gset(n::G__DOG_CAR_FIRST_AID, rt::k(K + 657).clone());
    rt::gset(n::G__DOG_CAR_RULE, rt::k(K + 658).clone());
    rt::gset(n::G__dog_in_a_car, rt::def(&SIG__dog_in_a_car, vec![], self::_dog_in_a_car));
    rt::gset(n::G__A_LOST_ANIMAL, rt::k(K + 659).clone());
    rt::gset(n::G__STOPPING_A_PET_GETTING_OUT, rt::pattern(rt::k(K + 660), &V::Int(0))?);
    rt::gset(n::G__a_lost_pet, rt::def(&SIG__a_lost_pet, vec![], self::_a_lost_pet));
    rt::gset(n::G__DOG_SLEEP_WORDS, rt::b(B::frozenset, &[rt::add(rt::k(K + 661), &rt::g_checked(n::G_DOG_BREEDS, "DOG_BREEDS")?)?], &[])?);
    rt::gset(n::G__CAT_SLEEP_WORDS, rt::b(B::frozenset, &[rt::add(rt::k(K + 276), &rt::g_checked(n::G_CAT_BREEDS, "CAT_BREEDS")?)?], &[])?);
    rt::gset(n::G__WHERE_THE_CAT_SLEEPS, rt::k(K + 662).clone());
    rt::gset(n::G__WHERE_THE_DOG_SLEEPS, rt::k(K + 663).clone());
    rt::gset(n::G__WHERE_EITHER_SLEEPS, rt::add(&rt::add(&rt::g_checked(n::G__WHERE_THE_CAT_SLEEPS, "_WHERE_THE_CAT_SLEEPS")?, rt::k(K + 0 /*   */))?, &rt::g_checked(n::G__WHERE_THE_DOG_SLEEPS, "_WHERE_THE_DOG_SLEEPS")?)?);
    rt::gset(n::G__the_animal_in_the_chat, rt::def(&SIG__the_animal_in_the_chat, vec![], self::_the_animal_in_the_chat));
    rt::gset(n::G__where_the_pet_sleeps, rt::def(&SIG__where_the_pet_sleeps, vec![], self::_where_the_pet_sleeps));
    rt::gset(n::G__SMALL_ANIMAL, rt::pattern(rt::k(K + 664), &V::Int(0))?);
    rt::gset(n::G__NOT_FOOD, rt::pattern(rt::k(K + 665), &V::Int(0))?);
    rt::gset(n::G__eaten_thing_is_not_food, rt::def(&SIG__eaten_thing_is_not_food, vec![], self::_eaten_thing_is_not_food));
    rt::gset(n::G__CARE_OF_A_NEW_PET, rt::pattern(rt::k(K + 666), &V::Int(0))?);
    rt::gset(n::G__A_SHOPPING_ASK, rt::pattern(rt::k(K + 667), &V::Int(2))?);
    rt::gset(n::G__it_asks_what_to_do, rt::def(&SIG__it_asks_what_to_do, vec![], self::_it_asks_what_to_do));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i718: Vec<V> = Vec::new();
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 668 /* small-pet-fur-loss */).clone(), rt::k(K + 669).clone(), rt::g(n::G__small_fur_loss), rt::k(K + 670).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 671 /* pet-loss */).clone(), rt::k(K + 672).clone(), rt::g(n::G__pet_loss), rt::k(K + 673).clone(), V::Int(2), rt::k(K + 674).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 675 /* pet-low */).clone(), rt::k(K + 676).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 679 /* kitten-kit */).clone(), rt::k(K + 680).clone(), rt::g(n::G__kitten_kit), rt::add(rt::k(K + 681), &rt::g_checked(n::G_PRESENT_ASK, "PRESENT_ASK")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 682 /* pet-painkillers */).clone(), V::tuple(vec![rt::k(K + 683).clone(), rt::add(rt::k(K + 684), &rt::g_checked(n::G_HUMAN_TABLET_PETS, "HUMAN_TABLET_PETS")?)?]), rt::k(K + 685).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::add(rt::k(K + 686), &rt::g_checked(n::G_HUMAN_TABLET_PETS, "HUMAN_TABLET_PETS")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 687 /* dog-onion */).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 691 /* dog-xylitol */).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), V::Int(1), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* dog-alcohol */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), V::Int(0), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* dog-peanut-butter */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 702 /* dog-macadamia */).clone(), rt::k(K + 703).clone(), rt::k(K + 704).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 705).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 706 /* dog-antidepressants */).clone(), rt::k(K + 707).clone(), rt::k(K + 708).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 705).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* cat-lily */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 712).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 713 /* poinsettia */).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 716).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 717 /* pet-unresponsive */).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 721 /* dog-chocolate */).clone(), V::tuple(vec![rt::g_checked(n::G_CHOCOLATE_FOODS, "CHOCOLATE_FOODS")?, rt::k(K + 722).clone()]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_chocolate_for(&[self::_the_animal_that_ate(&[v_understood.clone()])?])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 723 /* dog-ate-bone */).clone(), rt::k(K + 724).clone(), rt::g(n::G__bone_hazard), rt::k(K + 725).clone(), V::Int(1), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 726 /* dog-leftovers */).clone(), rt::k(K + 727).clone(), rt::g(n::G__leftovers_answer), rt::add(&rt::add(rt::k(K + 728), &rt::b(B::tuple, &[rt::g_checked(n::G_SAFE_FOODS, "SAFE_FOODS")?], &[])?)?, &rt::b(B::tuple, &[rt::g_checked(n::G_CAUTION_FOODS, "CAUTION_FOODS")?], &[])?)?, V::Int(2), rt::k(K + 729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_bin_is_the_dogs_question(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 730 /* dog-grapes */).clone(), V::tuple(vec![rt::add(rt::k(K + 731), &rt::g_checked(n::G_RAISIN_FOODS, "RAISIN_FOODS")?)?, rt::k(K + 732).clone()]), rt::g(n::G__grapes), rt::k(K + 733).clone(), V::Int(1), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 734 /* dog-pudding */).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), V::Int(2), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 738 /* dog-raw-meat */).clone(), rt::k(K + 739).clone(), rt::g(n::G__raw_meat), rt::k(K + 740).clone(), V::Int(1), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 741 /* dog-pulling */).clone(), rt::k(K + 742).clone(), rt::g(n::G__dog_pulling), rt::k(K + 743).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__on_a_lead), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 744 /* dog-lead-buy */).clone(), rt::k(K + 745).clone(), rt::k(K + 746).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 747 /* pet-limp */).clone(), rt::k(K + 748).clone(), rt::g(n::G__pet_limp), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 749 /* pet-lump */).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 753 /* pet-fleas */).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), rt::k(K + 756).clone(), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* pet-thirst */).clone(), rt::k(K + 758).clone(), rt::g(n::G__pet_thirst), rt::k(K + 759).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 760 /* pet-drink-more */).clone(), rt::k(K + 761).clone(), rt::g(n::G__pet_drink_more), rt::k(K + 762).clone(), V::Int(1), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 763 /* pet-salt-water */).clone(), rt::k(K + 764).clone(), rt::g(n::G__pet_salt_water), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 765 /* pet-not-drinking */).clone(), rt::k(K + 766).clone(), rt::g(n::G__pet_not_drinking), rt::k(K + 767).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 768 /* dog-bark */).clone(), rt::k(K + 769).clone(), rt::g(n::G__barking), rt::add(rt::k(K + 770), &rt::g_checked(n::G__PERSON_WORDS, "_PERSON_WORDS")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 771 /* cat-alone */).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 774), &rt::g_checked(n::G_SICK_OR_HURT, "SICK_OR_HURT")?)?, rt::k(K + 775))?, rt::k(K + 776))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* dog-work-all-day */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* cat-work-long-hours */).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), V::Int(1), rt::k(K + 785).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 786 /* pet-small-heat */).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 790 /* neuter-why */).clone(), V::tuple(vec![rt::k(K + 791).clone(), rt::g_checked(n::G_NEUTER_WHY_WORDS, "NEUTER_WHY_WORDS")?]), rt::g(n::G__neuter_why), rt::k(K + 792).clone(), V::Int(2), rt::add(&rt::g_checked(n::G_NEUTER_WHY_WORDS, "NEUTER_WHY_WORDS")?, rt::k(K + 793))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 794 /* pet-teeth */).clone(), rt::k(K + 795).clone(), rt::g(n::G__pet_mouth), rt::k(K + 796).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 797 /* pet-toothache */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 798).clone()]), rt::k(K + 799).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 800 /* pet-eye */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 801).clone()]), rt::k(K + 802).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 803).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_keeping_an_eye_on_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 804 /* pet-going-blind */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 805).clone()]), rt::k(K + 806).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 807 /* pet-gums */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 808).clone()]), rt::k(K + 809).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::k(K + 810).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 811 /* cat-dog-intro */).clone(), rt::k(K + 812).clone(), rt::k(K + 813).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 276).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 814 /* pet-noises */).clone(), V::tuple(vec![rt::g_checked(n::G__NOISY_THINGS, "_NOISY_THINGS")?, rt::g_checked(n::G__FEAR_WORDS, "_FEAR_WORDS")?]), rt::g(n::G__noise_fear), rt::k(K + 815).clone(), V::Int(1), rt::k(K + 816).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 817 /* dog-scared-men */).clone(), rt::k(K + 818).clone(), rt::g(n::G__scared_of), rt::k(K + 819).clone(), V::Int(0), rt::k(K + 541).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 820 /* dog-alone */).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), rt::add(rt::k(K + 823), &rt::g_checked(n::G_SICK_OR_HURT, "SICK_OR_HURT")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 824 /* dog-in-the-car */).clone(), rt::k(K + 825).clone(), rt::g(n::G__dog_in_a_car), rt::k(K + 826).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* dog-chewing */).clone(), rt::k(K + 828).clone(), rt::g(n::G__dog_chewing), rt::k(K + 829).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 830 /* dog-bite-person */).clone(), rt::k(K + 831).clone(), rt::g(n::G__dog_bite_person), rt::k(K + 832).clone(), V::Int(2), rt::k(K + 833).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 834 /* pet-wound */).clone(), V::tuple(vec![rt::k(K + 835).clone(), rt::g_checked(n::G_PET_WOUND, "PET_WOUND")?]), rt::g(n::G__pet_wound), rt::k(K + 836).clone(), V::Int(2), rt::k(K + 837).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 838 /* dog-scooting */).clone(), rt::k(K + 839).clone(), rt::k(K + 840).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 841 /* dog-back-legs */).clone(), rt::k(K + 842).clone(), rt::k(K + 843).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 844 /* dog-sit */).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* dog-recall */).clone(), rt::k(K + 849).clone(), rt::g(n::G__dog_recall), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 850 /* dog-jumping */).clone(), rt::k(K + 851).clone(), rt::k(K + 852).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 853 /* dog-gets-out */).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 857 /* pet-fear-unnamed */).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), rt::add(&rt::g_checked(n::G__NOISY_THINGS, "_NOISY_THINGS")?, rt::k(K + 860))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 861 /* dog-begging */).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), rt::k(K + 864).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 865 /* pet-dairy */).clone(), rt::k(K + 866).clone(), rt::g(n::G__pet_dairy), rt::k(K + 867).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 868 /* dog-walks */).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), rt::k(K + 871).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* cat-and-children */).clone(), rt::k(K + 873).clone(), rt::g(n::G__cat_and_children), rt::k(K + 874).clone(), V::Int(2), rt::k(K + 875).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* cat-biting */).clone(), rt::k(K + 877).clone(), rt::g(n::G__cat_biting), rt::add(rt::k(K + 878), &rt::g_checked(n::G__SAYING_FRAME, "_SAYING_FRAME")?)?, V::Int(1), rt::k(K + 879).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 880 /* cat-and-baby */).clone(), rt::k(K + 881).clone(), rt::g(n::G__cat_and_baby), rt::k(K + 882).clone(), V::Int(1), rt::k(K + 883).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 884 /* dog-scavenge */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), V::Int(1), rt::k(K + 888).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 889 /* telling-a-dog-off */).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 893 /* dog-for-a-flat */).clone(), rt::k(K + 894).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone(), V::Int(0), rt::k(K + 897).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 898 /* cat-for-a-flat */).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone(), rt::k(K + 901).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 902 /* dog-toilet-training */).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone(), rt::k(K + 905).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 906 /* dog-house-training-timeline */).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 910 /* puppy-excitement-wee */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 914 /* dog-feed-amount */).clone(), rt::k(K + 915).clone(), rt::g(n::G__dog_feed), rt::k(K + 916).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_one_pets_dinner(&[v_understood.clone(), V::None])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 917 /* dog-itch */).clone(), rt::k(K + 918).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 921 /* pet-worms */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 922).clone()]), rt::k(K + 923).clone(), rt::k(K + 924).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 925 /* pet-ticks */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 926).clone()]), rt::k(K + 927).clone(), rt::k(K + 928).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 929 /* rabbit-claws */).clone(), rt::k(K + 930).clone(), rt::k(K + 931).clone(), rt::k(K + 932).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 933 /* cat-claws */).clone(), rt::k(K + 934).clone(), rt::k(K + 935).clone(), rt::k(K + 936).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 937 /* pet-breathing-fast */).clone(), rt::k(K + 938).clone(), rt::g(n::G__breathing_fast), rt::k(K + 939).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 940 /* dog-vomiting */).clone(), rt::k(K + 941).clone(), rt::g_checked(n::G__DOG_SICK_REPLY, "_DOG_SICK_REPLY")?, rt::k(K + 942).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 943 /* cat-car-sick */).clone(), rt::k(K + 944).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), V::Int(3), rt::k(K + 947).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 948 /* dog-car-sick */).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), V::Int(3), rt::k(K + 952).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 953 /* dog-night-cough */).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), rt::add(rt::k(K + 956), &rt::g_checked(n::G__NEIGHBOUR_DOG, "_NEIGHBOUR_DOG")?)?, V::Int(0), rt::k(K + 957).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* dog-doorbell */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* dog-eating-grass */).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 965 /* dog-friendly-places */).clone(), rt::k(K + 966).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 969 /* dog-beach */).clone(), rt::k(K + 970).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), V::Int(1), rt::k(K + 973).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* dog-not-eating */).clone(), V::tuple(vec![rt::k(K + 975).clone(), rt::add(rt::k(K + 976), &rt::g_checked(n::G_PET_OFF_MEAL, "PET_OFF_MEAL")?)?]), rt::k(K + 977).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_one_pets_dinner(&[v_understood.clone(), V::None])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 978 /* cat-not-eating */).clone(), V::tuple(vec![rt::k(K + 27 /* cat */).clone(), rt::add(rt::k(K + 979), &rt::g_checked(n::G_PET_OFF_MEAL, "PET_OFF_MEAL")?)?]), rt::k(K + 980).clone(), rt::k(K + 981).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_one_pets_dinner(&[v_understood.clone(), V::None])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 982 /* cat-eating-grass */).clone(), rt::k(K + 983).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 986 /* cat-eating-plants */).clone(), rt::k(K + 987).clone(), rt::k(K + 988).clone(), rt::k(K + 989).clone(), V::Int(1), rt::k(K + 990).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 991 /* cat-chews-things */).clone(), rt::k(K + 992).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 995 /* cat-hiding */).clone(), rt::k(K + 996).clone(), rt::k(K + 997).clone(), rt::k(K + 998).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 999 /* cat-overstimulated */).clone(), rt::k(K + 1000).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1003 /* cat-handling */).clone(), rt::k(K + 1004).clone(), rt::k(K + 1005).clone(), rt::k(K + 1006).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1007 /* cat-carrier */).clone(), rt::k(K + 1008).clone(), rt::k(K + 1009).clone(), rt::k(K + 1010).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1011 /* cat-brushing-hate */).clone(), rt::k(K + 1012).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1015 /* cat-affection */).clone(), rt::k(K + 1016).clone(), rt::k(K + 1017).clone(), rt::k(K + 1018).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1019 /* cat-scratching */).clone(), rt::k(K + 1020).clone(), rt::k(K + 1021).clone(), rt::add(rt::k(K + 1022), &rt::g_checked(n::G__SAYING_FRAME, "_SAYING_FRAME")?)?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1023 /* cat-scratch-wound */).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone(), rt::k(K + 1026).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_animal_did_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1027 /* cat-litter */).clone(), rt::k(K + 1028).clone(), rt::g(n::G__litter_reply), rt::add(rt::k(K + 1029), &rt::g_checked(n::G_LITTER_FINE, "LITTER_FINE")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* cat-urine */).clone(), rt::k(K + 1031).clone(), rt::g(n::G__cat_urine), rt::k(K + 1032).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1033 /* after-a-clear-urine-result */).clone(), rt::k(K + 1034).clone(), rt::g(n::G__after_a_clear_urine_result), rt::k(K + 1035).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1036 /* litter-tray-place */).clone(), rt::k(K + 1037).clone(), rt::k(K + 1038).clone(), rt::k(K + 1039).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1040 /* cat-pregnant */).clone(), rt::k(K + 1041).clone(), rt::k(K + 1042).clone(), rt::k(K + 1043).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o719 = self::_not_a_named_cat(&[v_understood.clone()])?; if !rt::truthy(&o719) { o719 } else { V::Bool(!rt::truthy(&self::_a_name_is_being_given(&[v_understood.clone()])?)) } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1044 /* cat-kittens-new */).clone(), rt::k(K + 1045).clone(), rt::k(K + 1046).clone(), rt::k(K + 1047).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o720 = self::_a_cat_in_the_line(&[v_understood.clone()])?; if !rt::truthy(&o720) { o720 } else { self::_a_litter_is_what_is_asked_about(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* cat-constipated */).clone(), rt::k(K + 1049).clone(), rt::k(K + 1050).clone(), rt::k(K + 1051).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1052 /* cat-hairball */).clone(), rt::k(K + 1053).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1056 /* cat-brings-prey */).clone(), rt::k(K + 1057).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1060 /* dog-brings-prey */).clone(), rt::k(K + 1061).clone(), rt::k(K + 1062).clone(), rt::k(K + 1063).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1064 /* cat-tired */).clone(), rt::k(K + 1065).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1068 /* dog-tired */).clone(), rt::k(K + 1069).clone(), rt::k(K + 1070).clone(), rt::k(K + 1071).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1072 /* puppy-vaccinations */).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), rt::k(K + 1075).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1076 /* dog-booster */).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1080 /* kitten-outside */).clone(), rt::k(K + 1081).clone(), rt::k(K + 1082).clone(), rt::k(K + 1083).clone(), V::Int(0), rt::k(K + 1084).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1085 /* cat-bed-place */).clone(), rt::k(K + 1086).clone(), rt::g(n::G__where_the_pet_sleeps), rt::k(K + 1087).clone(), V::Int(0), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1089 /* dog-on-the-furniture */).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1093 /* small-pet-handling */).clone(), rt::k(K + 1094).clone(), rt::g(n::G__small_pet_handling), rt::k(K + 1095).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_plain_hold_is_the_rodents_card), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1096 /* small-pet-biting */).clone(), rt::k(K + 1097).clone(), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1100 /* litter-smell */).clone(), rt::k(K + 1101).clone(), rt::g_checked(n::G_LITTER_REPLY, "LITTER_REPLY")?, rt::g_checked(n::G_LITTER_FINE, "LITTER_FINE")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1102 /* cat-sick */).clone(), rt::k(K + 1103).clone(), rt::g_checked(n::G__CAT_SICK_REPLY, "_CAT_SICK_REPLY")?, rt::k(K + 1104).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1105 /* pet-ill */).clone(), V::tuple(vec![rt::g_checked(n::G_ANIMALS_ILL, "ANIMALS_ILL")?, rt::k(K + 1106).clone()]), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1109 /* cat-second-cat */).clone(), rt::k(K + 1110).clone(), rt::k(K + 1111).clone(), rt::k(K + 1112).clone(), V::Int(1), rt::add(rt::k(K + 1113), &rt::g_checked(n::G__NEW_ANIMAL_REACTION, "_NEW_ANIMAL_REACTION")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1114 /* cat-company */).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), rt::k(K + 1117).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1118 /* cat-instead */).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), rt::k(K + 1121).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1122 /* cat-fighting */).clone(), rt::k(K + 1123).clone(), rt::k(K + 1124).clone(), rt::k(K + 1125).clone(), V::Int(1), rt::k(K + 1126).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1127 /* cat-other-house */).clone(), rt::k(K + 1128).clone(), rt::k(K + 1129).clone(), rt::k(K + 1130).clone(), V::Int(2), rt::k(K + 1131).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1132 /* cat-arthritis */).clone(), rt::k(K + 1133).clone(), rt::k(K + 1134).clone(), rt::k(K + 1135).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1136 /* cat-cough */).clone(), rt::k(K + 1137).clone(), rt::k(K + 1138).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1139 /* cat-night */).clone(), rt::k(K + 1140).clone(), rt::k(K + 1141).clone(), rt::k(K + 1142).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1143 /* cat-door */).clone(), rt::k(K + 1144).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), V::Int(3), rt::k(K + 1147).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1148 /* dog-pacing */).clone(), rt::k(K + 1149).clone(), rt::k(K + 1150).clone(), rt::k(K + 1151).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1152 /* dog-night */).clone(), rt::k(K + 1153).clone(), rt::g(n::G__dog_night), rt::k(K + 1154).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1155 /* dog-rescue-settle */).clone(), rt::k(K + 1156).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1159 /* cat-panting */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), rt::k(K + 1162).clone(), V::Int(2), rt::k(K + 1163).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1164 /* pet-hot */).clone(), rt::k(K + 1165).clone(), rt::k(K + 1166).clone(), rt::k(K + 1167).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1168 /* dog-thirsty */).clone(), rt::k(K + 1169).clone(), rt::k(K + 1170).clone(), rt::k(K + 1171).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1172 /* cat-water */).clone(), rt::k(K + 1173).clone(), rt::k(K + 1174).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1175 /* pet-water-fresh */).clone(), V::tuple(vec![rt::k(K + 1176).clone(), rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?]), rt::k(K + 1177).clone(), rt::k(K + 1178).clone(), V::Int(2), rt::k(K + 1179).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1180 /* pet-water-bowl */).clone(), rt::k(K + 1181).clone(), rt::k(K + 1182).clone(), rt::k(K + 1183).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1184 /* cat-pushes-things */).clone(), rt::k(K + 1185).clone(), crate::knowledge::lookup::about_them(&[rt::k(K + 1186).clone(), rt::g_checked(n::G_ANIMALS_MALE, "ANIMALS_MALE")?, rt::g_checked(n::G_ANIMALS_FEMALE, "ANIMALS_FEMALE")?])?, rt::add(&rt::add(rt::k(K + 1187), &rt::g_checked(n::G_SICK_OR_HURT, "SICK_OR_HURT")?)?, rt::k(K + 1188))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1189 /* cat-purring */).clone(), rt::k(K + 1190).clone(), rt::k(K + 1191).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1192).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1193 /* older-cat-checks */).clone(), rt::k(K + 1194).clone(), rt::k(K + 1195).clone(), rt::k(K + 1196).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1197 /* fish-tank */).clone(), rt::k(K + 1198).clone(), rt::g(n::G__fish_tank), rt::k(K + 1199).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1200 /* fish-feed */).clone(), rt::k(K + 1201).clone(), rt::k(K + 1202).clone(), rt::k(K + 1203).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__fish_not_the_sport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1204 /* fish-tank-cycle */).clone(), rt::k(K + 1205).clone(), rt::k(K + 1206).clone(), rt::k(K + 1207).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1208 /* fish-sick */).clone(), rt::k(K + 1209).clone(), rt::k(K + 1210).clone(), rt::k(K + 1211).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__fish_not_the_sport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1212 /* fish-whitespot */).clone(), rt::k(K + 1213).clone(), rt::k(K + 1214).clone(), rt::k(K + 1215).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__fish_not_the_sport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1216 /* fish-new */).clone(), rt::k(K + 1217).clone(), rt::k(K + 1218).clone(), rt::add(rt::k(K + 1219), &rt::g_checked(n::G_PRESENT_ASK, "PRESENT_ASK")?)?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__fish_not_the_sport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1220 /* fish-tank-small */).clone(), rt::k(K + 1221).clone(), rt::k(K + 1222).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1223 /* cat-feed-amount */).clone(), rt::k(K + 1224).clone(), rt::k(K + 1225).clone(), rt::k(K + 1226).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1227 /* new-kitten */).clone(), rt::k(K + 1228).clone(), rt::k(K + 1229).clone(), rt::k(K + 1230).clone(), V::Int(1), rt::k(K + 1231).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__it_asks_what_to_do), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1232 /* kitten-feeding */).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), rt::k(K + 1235).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1236 /* pet-hay */).clone(), rt::k(K + 1237).clone(), rt::k(K + 1238).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1240 /* dog-sick-food */).clone(), rt::k(K + 1241).clone(), rt::k(K + 1242).clone(), rt::k(K + 1243).clone(), V::Int(5), rt::k(K + 661).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1244 /* rabbit-teeth */).clone(), rt::k(K + 1245).clone(), rt::k(K + 1246).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1247 /* rabbit-chews-things */).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), rt::k(K + 1250).clone(), V::Int(2), rt::k(K + 1251).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1252 /* rabbit-hutch */).clone(), rt::k(K + 1253).clone(), rt::g(n::G__small_pet_setup), rt::add(&rt::g_checked(n::G_ABOUT_A_DEATH, "ABOUT_A_DEATH")?, rt::k(K + 1254))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__the_buying_shape)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1255 /* hamster-basics */).clone(), rt::k(K + 1256).clone(), rt::g(n::G__the_hamster_basics), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1257 /* guinea-pig-basics */).clone(), rt::k(K + 1258).clone(), rt::g(n::G__small_pet_setup), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1259 /* pet-rehome */).clone(), rt::k(K + 1260).clone(), rt::k(K + 1261).clone(), rt::k(K + 1262).clone(), V::Int(2), rt::k(K + 1263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1264 /* dog-heat */).clone(), rt::k(K + 1265).clone(), rt::k(K + 1266).clone(), rt::k(K + 1267).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1268 /* dog-handling-growl */).clone(), rt::k(K + 1269).clone(), rt::k(K + 1270).clone(), rt::k(K + 1271).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_handling_growl_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1272 /* dog-grooming */).clone(), rt::k(K + 1273).clone(), rt::k(K + 1274).clone(), rt::k(K + 1275).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1276 /* dog-nails */).clone(), rt::k(K + 1277).clone(), rt::k(K + 1278).clone(), rt::k(K + 1279).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1280 /* dog-bathing */).clone(), rt::k(K + 1281).clone(), rt::k(K + 1282).clone(), rt::k(K + 1283).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1284 /* pet-cold */).clone(), rt::k(K + 1285).clone(), rt::k(K + 1286).clone(), rt::k(K + 1287).clone(), V::Int(2), rt::k(K + 1288).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1289 /* pet-ear */).clone(), rt::k(K + 1290).clone(), rt::k(K + 1291).clone(), rt::k(K + 1292).clone(), V::Int(1), rt::k(K + 1293).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1294 /* dog-winter */).clone(), rt::k(K + 1295).clone(), rt::k(K + 1296).clone(), rt::k(K + 1297).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1298 /* litter-tray-routine */).clone(), rt::k(K + 1299).clone(), rt::g(n::G__the_litter_routine), rt::k(K + 1300).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1301 /* rabbit-weather */).clone(), rt::k(K + 1302).clone(), rt::g(n::G__rabbit_weather), rt::k(K + 1303).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1304 /* cat-pain */).clone(), rt::k(K + 1305).clone(), rt::k(K + 1306).clone(), rt::k(K + 1307).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1308 /* cat-bathing */).clone(), rt::k(K + 1309).clone(), rt::k(K + 1310).clone(), rt::k(K + 1311).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1312 /* dog-pain */).clone(), rt::k(K + 1313).clone(), rt::k(K + 1314).clone(), rt::k(K + 1311).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1315 /* pet-insurance */).clone(), rt::k(K + 1316).clone(), rt::k(K + 1317).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1318 /* pet-when-to-see-a-vet */).clone(), rt::k(K + 1319).clone(), rt::g(n::G__the_vet_question), rt::k(K + 1320).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1321 /* pet-vet */).clone(), rt::k(K + 1322).clone(), rt::k(K + 1323).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1324 /* pet-holiday */).clone(), rt::k(K + 1325).clone(), rt::k(K + 1326).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1327 /* pet-ate-some */).clone(), rt::k(K + 1328).clone(), rt::k(K + 1329).clone(), rt::k(K + 1330).clone(), V::Int(1), rt::k(K + 1331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__eaten_thing_is_not_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1332 /* pet-dont-induce */).clone(), rt::k(K + 1333).clone(), rt::k(K + 1334).clone(), rt::k(K + 1335).clone(), V::Int(1), rt::k(K + 1336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1337 /* pet-can-eat */).clone(), rt::k(K + 1338).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_can_pet_eat(&[v_understood.clone()])?)
}) }, rt::k(K + 1339).clone(), V::Int(2), rt::g_checked(n::G_CAN_EAT_ASK, "CAN_EAT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_one_pets_dinner(&[v_understood.clone(), V::None])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1340 /* one-pets-dinner */).clone(), V::tuple(vec![rt::k(K + 1341).clone(), rt::add(rt::k(K + 1342), &rt::g_checked(n::G__DINNER_TAKEN, "_DINNER_TAKEN")?)?]), rt::k(K + 1343).clone(), rt::k(K + 1344).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__one_pets_dinner), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1345 /* small-pet-food */).clone(), rt::k(K + 1346).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_small_pet_food(&[v_understood.clone()])?)
}) }, rt::k(K + 1347).clone(), V::Int(2), rt::g_checked(n::G_SMALL_PET_ASK, "SMALL_PET_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1348 /* rabbit-food */).clone(), rt::k(K + 1349).clone(), rt::k(K + 1350).clone(), rt::k(K + 1351).clone(), V::Int(0), rt::k(K + 333).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1352 /* dog-eats-fast */).clone(), rt::k(K + 1353).clone(), rt::k(K + 1354).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1355 /* dog-always-hungry */).clone(), rt::k(K + 1356).clone(), rt::k(K + 1357).clone(), rt::k(K + 1358).clone(), V::Int(4), rt::k(K + 1359).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1360 /* cat-always-hungry */).clone(), rt::k(K + 1361).clone(), rt::k(K + 1362).clone(), rt::k(K + 1363).clone(), V::Int(4), rt::k(K + 1364).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1365 /* horse-always-hungry */).clone(), rt::k(K + 1366).clone(), rt::k(K + 1367).clone(), rt::k(K + 1368).clone(), V::Int(4), rt::k(K + 1369).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1370 /* guinea-pig-always-hungry */).clone(), rt::k(K + 1371).clone(), rt::k(K + 1372).clone(), rt::k(K + 1373).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1374 /* pet-name */).clone(), rt::k(K + 1375).clone(), rt::k(K + 1376).clone(), rt::k(K + 1377).clone(), V::Int(1), rt::k(K + 1378).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.extend(rt::collect(&self::_lifespan_entries(&[])?)?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1379 /* dog-ageing-worry */).clone(), rt::k(K + 1380).clone(), rt::k(K + 1381).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1382 /* dog-crate */).clone(), rt::k(K + 1383).clone(), rt::k(K + 1384).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1385 /* dog-dig */).clone(), rt::k(K + 1386).clone(), rt::k(K + 1387).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1388).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1389 /* dog-early-waking */).clone(), rt::k(K + 1390).clone(), rt::k(K + 1391).clone(), rt::k(K + 1392).clone(), V::Int(3), rt::k(K + 1393).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1394 /* dog-ears */).clone(), rt::k(K + 1395).clone(), rt::k(K + 1396).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1397 /* dog-eats-poo */).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1400 /* dog-hair-loss */).clone(), rt::k(K + 1401).clone(), rt::k(K + 1402).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1403).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1404 /* dog-harness */).clone(), rt::k(K + 1405).clone(), rt::k(K + 1406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1407 /* dog-mouthing */).clone(), rt::k(K + 1408).clone(), rt::k(K + 254).clone(), rt::k(K + 1409).clone(), V::Int(2), rt::k(K + 1410).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1411 /* rescue-or-baby */).clone(), rt::k(K + 1412).clone(), rt::g(n::G__rescue_or_baby), rt::k(K + 1413).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1414 /* rescue-cat-good-idea */).clone(), rt::k(K + 1415).clone(), rt::k(K + 1416).clone(), rt::k(K + 1417).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1418 /* dog-paw-licking */).clone(), rt::k(K + 1419).clone(), rt::g(n::G__paw_licking), rt::k(K + 1420).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1421 /* dog-pulling-dog */).clone(), rt::k(K + 1422).clone(), rt::g(n::G__dog_pulling), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1423 /* dog-scared-dogs */).clone(), rt::k(K + 1424).clone(), rt::k(K + 1425).clone(), rt::k(K + 1426).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1427 /* dog-ate-a-creature */).clone(), rt::k(K + 1428).clone(), rt::k(K + 1429).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_eaten_creature), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1430 /* dog-ate-a-mushroom */).clone(), rt::k(K + 1431).clone(), rt::k(K + 1432).clone(), rt::k(K + 1433).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_eaten_fungus), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1434 /* dog-scavenging */).clone(), rt::k(K + 1435).clone(), rt::k(K + 1436).clone(), rt::k(K + 1437).clone(), V::Int(0), rt::k(K + 1438).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1439 /* dog-senior */).clone(), rt::k(K + 1440).clone(), rt::k(K + 1441).clone(), rt::k(K + 1442).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__dog_not_young), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1443 /* dog-should-we */).clone(), rt::k(K + 1444).clone(), rt::k(K + 1445).clone(), rt::k(K + 1446).clone(), V::Int(0), rt::k(K + 1447).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1448 /* dog-swallowed */).clone(), rt::k(K + 1449).clone(), rt::k(K + 1450).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1451 /* pet-medicine */).clone(), rt::k(K + 1452).clone(), rt::k(K + 1453).clone(), rt::k(K + 1454).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_medicine_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1455 /* dog-guarding */).clone(), rt::k(K + 1456).clone(), rt::k(K + 1457).clone(), rt::k(K + 1458).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_guarding_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1459 /* dog-warning */).clone(), rt::k(K + 1460).clone(), rt::k(K + 1461).clone(), rt::k(K + 1462).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_warning_sound_said), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1463 /* dog-vet-visit */).clone(), rt::k(K + 1464).clone(), rt::k(K + 1465).clone(), rt::k(K + 1466).clone(), V::Int(0), rt::k(K + 1467).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1468 /* pet-lost-now */).clone(), rt::k(K + 1469).clone(), rt::g(n::G__a_lost_pet), rt::k(K + 1470).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1471 /* cat-vet-visit */).clone(), rt::k(K + 1472).clone(), rt::k(K + 1473).clone(), rt::k(K + 1474).clone(), V::Int(2), rt::k(K + 1475).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1476 /* pet-checkup */).clone(), V::tuple(vec![rt::g_checked(n::G_PET_ANIMAL_ASK, "PET_ANIMAL_ASK")?, rt::k(K + 1477).clone()]), rt::g(n::G__the_pet_checkup), rt::k(K + 1478).clone(), V::Int(3), rt::k(K + 1479).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1480 /* dog-walk-cold */).clone(), rt::k(K + 1481).clone(), rt::k(K + 1482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1483 /* dog-weight */).clone(), rt::k(K + 1484).clone(), rt::g(n::G__dog_weight), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1485 /* pet-cough */).clone(), rt::k(K + 1486).clone(), rt::k(K + 1487).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1488 /* dog-kit */).clone(), rt::k(K + 1489).clone(), rt::g(n::G__dog_kit), rt::k(K + 1490).clone(), V::Int(0), rt::k(K + 1491).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1492 /* new-puppy */).clone(), rt::k(K + 1493).clone(), rt::k(K + 1494).clone(), rt::k(K + 1495).clone(), V::Int(0), rt::k(K + 1496).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1497 /* puppy-kit */).clone(), rt::k(K + 1498).clone(), rt::g(n::G__puppy_kit), rt::add(rt::k(K + 1499), &rt::g_checked(n::G_PRESENT_ASK, "PRESENT_ASK")?)?, V::Int(0), rt::k(K + 1500).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1501 /* dog-settling */).clone(), rt::k(K + 1502).clone(), rt::k(K + 1503).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1504 /* puppy-exercise */).clone(), rt::k(K + 1505).clone(), rt::k(K + 1506).clone(), rt::k(K + 1507).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1508 /* pet-cost */).clone(), rt::k(K + 1509).clone(), rt::g(n::G__pet_cost), rt::k(K + 1510).clone(), V::Int(2), rt::k(K + 1511).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1512 /* small-pet-cost */).clone(), rt::k(K + 1513).clone(), rt::g(n::G__small_pet_cost), rt::k(K + 1514).clone(), V::Int(1), rt::k(K + 1515).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1516 /* dog-introduce */).clone(), rt::k(K + 1517).clone(), rt::k(K + 1518).clone(), rt::k(K + 1519).clone(), V::Int(2), rt::add(rt::k(K + 1520), &rt::g_checked(n::G__NEW_ANIMAL_REACTION, "_NEW_ANIMAL_REACTION")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1521 /* puppy-night-when */).clone(), rt::k(K + 1522).clone(), rt::k(K + 1523).clone(), rt::k(K + 1524).clone(), V::Int(2), rt::k(K + 1525).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1526 /* pet-neuter-when */).clone(), rt::k(K + 1527).clone(), rt::k(K + 1528).clone(), rt::k(K + 1529).clone(), V::Int(2), rt::k(K + 1530).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1531 /* cat-matted-fur */).clone(), rt::k(K + 1532).clone(), rt::g(n::G__cat_coat), rt::k(K + 1533).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1534 /* cat-off-counters */).clone(), rt::k(K + 1535).clone(), rt::k(K + 1536).clone(), rt::k(K + 1537).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1538 /* dog-kept-out-of-a-room */).clone(), rt::k(K + 1539).clone(), rt::k(K + 1540).clone(), rt::k(K + 1541).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i718.push(crate::knowledge::lookup::entry(&[rt::k(K + 1542 /* pet-bed-clean */).clone(), rt::k(K + 1543).clone(), rt::k(K + 1544).clone(), rt::k(K + 1545).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i718 }));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_time_entries, rt::import_from(crate::knowledge::costs::ID, "time_entries")?);
    let mut y721 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z721 = crate::knowledge::costs::time_entries(&[V::tuple(vec![rt::k(K + 1546 /* vet */).clone()])])?;
    rt::iadd(&mut y721, &z721)?;
    rt::gset(n::G_ENTRIES, y721);
    rt::gset(n::G_ANIMAL, rt::k(K + 1547).clone());
    rt::gset(n::G__pet_kind, rt::def(&SIG__pet_kind, vec![], self::_pet_kind));
    rt::gset(n::G_BORED_ASK, rt::k(K + 1548).clone());
    rt::gset(n::G__bored_pet, rt::def(&SIG__bored_pet, vec![], self::_bored_pet));
    rt::gset(n::G_NAME_ASK, rt::k(K + 1549).clone());
    rt::gset(n::G__knows_name, rt::def(&SIG__knows_name, vec![], self::_knows_name));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1550 /* pet-bored */).clone(), V::tuple(vec![rt::k(K + 1551).clone(), rt::g_checked(n::G_BORED_ASK, "BORED_ASK")?]), rt::g(n::G__bored_pet), rt::k(K + 1552).clone(), V::Int(2), rt::g_checked(n::G_BORED_ASK, "BORED_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1553 /* pet-knows-name */).clone(), V::tuple(vec![rt::k(K + 1554).clone(), rt::g_checked(n::G_NAME_ASK, "NAME_ASK")?]), rt::g(n::G__knows_name), rt::k(K + 1555).clone(), V::Int(2), rt::g_checked(n::G_NAME_ASK, "NAME_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__OFF_FOOD, rt::k(K + 1556).clone());
    rt::gset(n::G__OFF_FOOD_ASK, rt::k(K + 1557).clone());
    rt::gset(n::G__OFF_FOOD_RABBIT, rt::k(K + 1558).clone());
    rt::gset(n::G__OFF_FOOD_RODENT, rt::k(K + 1559).clone());
    rt::gset(n::G__OFF_FOOD_BIRD, rt::k(K + 1560).clone());
    rt::gset(n::G__OFF_FOOD_REPTILE, rt::k(K + 1561).clone());
    rt::gset(n::G__OFF_FOOD_FISH, rt::k(K + 1562).clone());
    rt::gset(n::G__off_food_said, rt::def(&SIG__off_food_said, vec![], self::_off_food_said));
    rt::gset(n::G__EAT_VERB, rt::pattern(rt::k(K + 1563 /* \\b(?:eat|eats|eating|ate|eaten|fed|feeding|feed)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_animal_is_eaten, rt::def(&SIG__the_animal_is_eaten, vec![], self::_the_animal_is_eaten));
    rt::gset(n::G__off_food_reply, rt::def(&SIG__off_food_reply, vec![], self::_off_food_reply));
    rt::gset(n::G__CAT_SHED, rt::pattern(rt::k(K + 1564), &V::Int(0))?);
    rt::gset(n::G__CAT_NOTWASH, rt::pattern(rt::k(K + 1565), &V::Int(0))?);
    rt::gset(n::G__CAT_SHED_REPLY, rt::k(K + 1566).clone());
    rt::gset(n::G__CAT_NOTWASH_REPLY, rt::k(K + 1567).clone());
    rt::gset(n::G__CAT_BALD_REPLY, rt::k(K + 1568).clone());
    rt::gset(n::G__cat_hair, rt::def(&SIG__cat_hair, vec![], self::_cat_hair));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1569 /* pet-off-food */).clone(), V::tuple(vec![rt::g_checked(n::G__OFF_FOOD, "_OFF_FOOD")?, rt::g_checked(n::G__OFF_FOOD_ASK, "_OFF_FOOD_ASK")?]), rt::g(n::G__off_food_reply), rt::k(K + 1570).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1571 /* cat-weight-loss */).clone(), rt::k(K + 1572).clone(), rt::g(n::G__cat_weight), rt::add(&rt::g_checked(n::G__WAKING_AVOID, "_WAKING_AVOID")?, rt::k(K + 1573))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1574 /* fish-at-top */).clone(), rt::k(K + 1575).clone(), rt::k(K + 1576).clone(), rt::k(K + 1577).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1578 /* cat-weight */).clone(), rt::k(K + 1579).clone(), rt::g(n::G__cat_weight), rt::add(rt::k(K + 1580), &rt::g_checked(n::G__WAKING_AVOID, "_WAKING_AVOID")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = V::tuple(vec![rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1581 /* cat-hair-loss */).clone(), rt::k(K + 1582).clone(), rt::g(n::G__cat_hair), rt::k(K + 1583).clone(), V::Int(0), rt::k(K + 1584).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?]);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1585 /* pet-dandruff */).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), rt::k(K + 1588).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__KNEAD_ASK, rt::k(K + 1589).clone());
    rt::gset(n::G__HEADBUTT_ASK, rt::k(K + 1590).clone());
    rt::gset(n::G__ON_YOU_ASK, rt::k(K + 1591).clone());
    rt::gset(n::G__KNEAD_REPLY, rt::k(K + 1592).clone());
    rt::gset(n::G__HEADBUTT_REPLY, rt::k(K + 1593).clone());
    rt::gset(n::G__ON_YOU_REPLY, rt::k(K + 1594).clone());
    rt::gset(n::G__KNEAD_SAID, rt::pattern(rt::k(K + 1595 /* \\bknead\\w*|\\bbiscuits\\b|\\bpummel\\w*|\\bpatting my\\b */), &V::Int(0))?);
    rt::gset(n::G__HEAD_SAID, rt::pattern(rt::k(K + 1596), &V::Int(0))?);
    rt::gset(n::G__cat_habit, rt::def(&SIG__cat_habit, vec![], self::_cat_habit));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1597 /* cat-habit */).clone(), V::tuple(vec![rt::k(K + 1598).clone(), rt::add(&rt::add(&rt::g_checked(n::G__KNEAD_ASK, "_KNEAD_ASK")?, &rt::g_checked(n::G__HEADBUTT_ASK, "_HEADBUTT_ASK")?)?, &rt::g_checked(n::G__ON_YOU_ASK, "_ON_YOU_ASK")?)?]), rt::g(n::G__cat_habit), rt::k(K + 1599).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__RABBIT_ALONE_ASK, rt::k(K + 1600).clone());
    rt::gset(n::G__SMALL_PET_ALONE, rt::k(K + 1601).clone());
    rt::gset(n::G__small_pet_alone, rt::def(&SIG__small_pet_alone, vec![], self::_small_pet_alone));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1602 /* small-pet-alone */).clone(), V::tuple(vec![rt::k(K + 1603).clone(), rt::g_checked(n::G__RABBIT_ALONE_ASK, "_RABBIT_ALONE_ASK")?]), rt::g(n::G__small_pet_alone), rt::k(K + 1604).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HAMSTER_BARS_ASK, rt::k(K + 1605).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1606 /* hamster-bars */).clone(), V::tuple(vec![rt::k(K + 1607).clone(), rt::g_checked(n::G__HAMSTER_BARS_ASK, "_HAMSTER_BARS_ASK")?]), rt::k(K + 1608).clone(), rt::k(K + 1609).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1610 /* cat-on-my-bed */).clone(), rt::k(K + 1611).clone(), rt::k(K + 1612).clone(), rt::k(K + 1613).clone(), V::Int(1), rt::k(K + 1614).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1615 /* dog-follows-me */).clone(), rt::k(K + 1616).clone(), rt::k(K + 1617).clone(), rt::k(K + 1618).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1619 /* dog-stares-at-me */).clone(), rt::k(K + 1620).clone(), rt::k(K + 1621).clone(), rt::k(K + 1622).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1623 /* dog-rolls-in-poo */).clone(), rt::k(K + 1624).clone(), rt::k(K + 1625).clone(), rt::k(K + 1626).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1627 /* dog-licks-me */).clone(), rt::k(K + 1628).clone(), rt::k(K + 1629).clone(), rt::k(K + 1630).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1631 /* pet-tummy */).clone(), rt::k(K + 1632).clone(), rt::g(n::G__pet_tummy), rt::k(K + 1633).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1634 /* dog-weight-loss */).clone(), V::tuple(vec![rt::add(rt::k(K + 1635), &rt::g_checked(n::G_DOG_BREEDS, "DOG_BREEDS")?)?, rt::k(K + 1636).clone()]), rt::k(K + 1637).clone(), rt::k(K + 1638).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1639 /* small-pet-overweight */).clone(), rt::k(K + 1640).clone(), rt::g(n::G__small_pet_fat), rt::k(K + 1641).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1642 /* dog-overweight */).clone(), V::tuple(vec![rt::add(rt::k(K + 1635), &rt::g_checked(n::G_DOG_BREEDS, "DOG_BREEDS")?)?, rt::k(K + 1643).clone()]), rt::k(K + 1644).clone(), rt::k(K + 1645).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1646 /* dog-paws-clean */).clone(), rt::k(K + 1647).clone(), rt::k(K + 1648).clone(), rt::k(K + 1649).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1650 /* cat-exercise */).clone(), rt::k(K + 1651).clone(), rt::k(K + 1652).clone(), rt::k(K + 1653).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1654 /* hamster-escaped */).clone(), rt::k(K + 1655).clone(), rt::k(K + 1656).clone(), rt::k(K + 1657).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1658 /* pet-neuter */).clone(), rt::k(K + 1659).clone(), rt::g(n::G__pet_neuter), rt::k(K + 1660).clone(), V::Int(2), rt::k(K + 1661).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1662 /* dog-bloat */).clone(), rt::k(K + 1663).clone(), rt::k(K + 1664).clone(), rt::k(K + 1665).clone(), V::Int(2), rt::k(K + 1666).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1667 /* looking-after-a-dog */).clone(), rt::k(K + 1668).clone(), rt::k(K + 1669).clone(), rt::k(K + 1670).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1671 /* looking-after-a-cat */).clone(), rt::k(K + 1672).clone(), rt::k(K + 1673).clone(), rt::k(K + 1674).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    rt::gset(n::G__PET_SCRATCH_ASK, rt::k(K + 1675).clone());
    rt::gset(n::G__scratching_what, rt::def(&SIG__scratching_what, vec![], self::_scratching_what));
    rt::gset(n::G__PET_SCRATCHING, rt::k(K + 1676).clone());
    rt::gset(n::G__DOG_WORDS, rt::k(K + 1677).clone());
    rt::gset(n::G__pet_scratching, rt::def(&SIG__pet_scratching, vec![], self::_pet_scratching));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1678 /* pet-scratching */).clone(), V::tuple(vec![rt::k(K + 1679).clone(), rt::add(&rt::g_checked(n::G__PET_SCRATCH_ASK, "_PET_SCRATCH_ASK")?, rt::k(K + 1680))?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_pet_scratching(&[v_understood.clone()])?)
}) }, rt::add(rt::k(K + 1681), &rt::g_checked(n::G__SAYING_FRAME, "_SAYING_FRAME")?)?, V::Int(3), rt::g_checked(n::G__PET_SCRATCH_ASK, "_PET_SCRATCH_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    'l723: for x722 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__item, x722);
        if rt::eq_str(&rt::getattr(&rt::g_checked(n::G__item, "_item")?, "id")?, "cat-scratching") {
            let w724 = rt::add(&rt::getattr(&rt::g_checked(n::G__item, "_item")?, "avoid")?, rt::k(K + 1682))?;
            rt::setattr(&rt::g_checked(n::G__item, "_item")?, "avoid", w724)?;
        }
    }
    Ok(())
}

fn init_7() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1683 /* animal-scratch */).clone(), rt::k(K + 1684).clone(), rt::k(K + 1685).clone(), rt::add(rt::k(K + 1686), &rt::g_checked(n::G__SAYING_FRAME, "_SAYING_FRAME")?)?, V::Int(4), rt::k(K + 1687).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HURT_PERSON, rt::b(B::frozenset, &[rt::k(K + 1688).clone()], &[])?);
    rt::gset(n::G__HURT_VERBS, rt::b(B::frozenset, &[rt::k(K + 1689).clone()], &[])?);
    rt::gset(n::G__HURT_PASSIVE, rt::pattern(rt::k(K + 1690), &V::Int(0))?);
    rt::gset(n::G__a_person_was_hurt, rt::def(&SIG__a_person_was_hurt, vec![], self::_a_person_was_hurt));
    rt::gset(n::G__HURT_WOUND, rt::k(K + 1691).clone());
    rt::gset(n::G__HURT_OWN_HOME, rt::k(K + 1692).clone());
    rt::gset(n::G__HURT_STRANGER, rt::b(B::frozenset, &[rt::k(K + 1693).clone()], &[])?);
    rt::gset(n::G__HURT_ANOTHER_ANIMAL, rt::k(K + 1694).clone());
    rt::gset(n::G__DOG_WORDS, rt::b(B::frozenset, &[rt::k(K + 277).clone()], &[])?);
    rt::gset(n::G__the_person_hurt, rt::def(&SIG__the_person_hurt, vec![], self::_the_person_hurt));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1695 /* animal-hurt-a-person */).clone(), rt::k(K + 1696).clone(), rt::g(n::G__the_person_hurt), rt::k(K + 1697).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_person_was_hurt), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1698 /* rabbit-thump */).clone(), rt::k(K + 1699).clone(), rt::k(K + 1700).clone(), rt::k(K + 1701).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1702 /* bird-noise */).clone(), rt::k(K + 1703).clone(), rt::k(K + 1704).clone(), rt::k(K + 1705).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1706 /* parrot-plucks */).clone(), rt::k(K + 1707).clone(), rt::k(K + 1708).clone(), rt::k(K + 1709).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1710 /* pet-fell-in-water */).clone(), rt::k(K + 1711).clone(), rt::k(K + 1712).clone(), rt::k(K + 1713).clone(), V::Int(2), rt::k(K + 1714).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SMELL_WORDS, rt::k(K + 1715).clone());
    rt::gset(n::G__SMELL_OF_AN_ANIMAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 1716 /* \\b(?: */), &rt::method(rt::k(K + 1717 /* | */), "join", &[rt::g_checked(n::G__SMELL_WORDS, "_SMELL_WORDS")?], &[])?)?, rt::k(K + 1718))?, &V::Int(0))?);
    rt::gset(n::G__a_smell_is_not_a_soaking, rt::def(&SIG__a_smell_is_not_a_soaking, vec![], self::_a_smell_is_not_a_soaking));
    rt::gset(n::G__THE_COAT_THE_MACHINE_IS_FULL_OF, rt::pattern(rt::k(K + 1719), &V::Int(0))?);
    rt::gset(n::G__A_SOAKING, rt::pattern(rt::k(K + 1720), &V::Int(0))?);
    rt::gset(n::G__AN_ANIMAL_IN_THE_WATER, rt::pattern(rt::k(K + 1721), &V::Int(0))?);
    rt::gset(n::G__the_animal_got_wet, rt::def(&SIG__the_animal_got_wet, vec![], self::_the_animal_got_wet));
    rt::gset(n::G__a_soaking_is_not_a_smell_or_a_hair, rt::def(&SIG__a_soaking_is_not_a_smell_or_a_hair, vec![], self::_a_soaking_is_not_a_smell_or_a_hair));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1722 /* pet-soaked */).clone(), rt::k(K + 1723).clone(), rt::k(K + 1724).clone(), rt::k(K + 1725).clone(), V::Int(2), rt::k(K + 1726).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { let o725 = rt::g(n::G__a_soaking_is_not_a_smell_or_a_hair); if !rt::truthy(&o725) { o725 } else { rt::g(n::G__the_animal_got_wet) } }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1727 /* pet-sick-again */).clone(), rt::g_checked(n::G__PET_SICK_AGAIN, "_PET_SICK_AGAIN")?, rt::g(n::G__pet_sick_again), rt::add(&rt::add(rt::k(K + 1728), &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, &rt::g_checked(n::G__NOT_A_CAT_OR_DOG, "_NOT_A_CAT_OR_DOG")?)?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__this_is_the_pets_talk), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PET_RENT, rt::k(K + 1729).clone());
    rt::gset(n::G__PET_ALLOWED, rt::k(K + 1730).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1731 /* pets-in-a-rented-home */).clone(), V::tuple(vec![rt::g_checked(n::G__PET_RENT, "_PET_RENT")?, rt::g_checked(n::G__PET_ALLOWED, "_PET_ALLOWED")?]), rt::k(K + 1732).clone(), rt::k(K + 1733).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1734 /* guinea-pig-ate-bread */).clone(), rt::k(K + 1735).clone(), rt::k(K + 1736).clone(), rt::k(K + 1737).clone(), V::Int(3), rt::k(K + 1738).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PET_SHOCKED, rt::pattern(rt::k(K + 1739), &V::Int(0))?);
    rt::gset(n::G__PET_CHEWED, rt::pattern(rt::k(K + 1740 /* \\b(chewed|bitten|bit|ate|eaten|gnawed|nibbled|through)\\b */), &V::Int(0))?);
    rt::gset(n::G__PET_LIVE, rt::pattern(rt::k(K + 1741 /* \\b(live|plugged in|plugged|switched on|mains|socket)\\b */), &V::Int(0))?);
    rt::gset(n::G__pet_cable, rt::def(&SIG__pet_cable, vec![], self::_pet_cable));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1742 /* pet-chews-cables */).clone(), rt::k(K + 1743).clone(), rt::g(n::G__pet_cable), rt::k(K + 1744).clone(), V::Int(2), rt::k(K + 1745).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1746 /* dog-raw-diet */).clone(), rt::k(K + 1747).clone(), rt::k(K + 1748).clone(), rt::k(K + 1749).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SHIVER, rt::k(K + 1750).clone());
    rt::gset(n::G__THIN_COAT, rt::k(K + 1751).clone());
    rt::gset(n::G__HORSE, rt::k(K + 1752).clone());
    rt::gset(n::G__PET_FOR_SHIVER, rt::k(K + 1753).clone());
    rt::gset(n::G__pet_shivers, rt::def(&SIG__pet_shivers, vec![], self::_pet_shivers));
    rt::gset(n::G__horse_lame, rt::def(&SIG__horse_lame, vec![], self::_horse_lame));
    rt::gset(n::G__horse_off_food, rt::def(&SIG__horse_off_food, vec![], self::_horse_off_food));
    rt::gset(n::G__pet_moult, rt::def(&SIG__pet_moult, vec![], self::_pet_moult));
    Ok(())
}

fn init_8() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1754 /* pet-shivering */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::g_checked(n::G__PET_FOR_SHIVER, "_PET_FOR_SHIVER")?, &rt::g_checked(n::G__HORSE, "_HORSE")?)?, &rt::g_checked(n::G__THIN_COAT, "_THIN_COAT")?)?, rt::g_checked(n::G__SHIVER, "_SHIVER")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_pet_shivers(&[v_understood.clone()])?)
}) }, rt::k(K + 1755).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1756 /* horse-lame */).clone(), V::tuple(vec![rt::g_checked(n::G__HORSE, "_HORSE")?, rt::k(K + 1757).clone()]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_horse_lame(&[v_understood.clone()])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1758 /* horse-off-food */).clone(), V::tuple(vec![rt::g_checked(n::G__HORSE, "_HORSE")?, rt::k(K + 1759).clone()]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_horse_off_food(&[v_understood.clone()])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FLAT_FACE, rt::k(K + 1760).clone());
    rt::gset(n::G__pet_snoring, rt::def(&SIG__pet_snoring, vec![], self::_pet_snoring));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1761 /* pet-snoring */).clone(), V::tuple(vec![rt::add(rt::k(K + 1762), &rt::g_checked(n::G__FLAT_FACE, "_FLAT_FACE")?)?, rt::k(K + 1763).clone()]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_pet_snoring(&[v_understood.clone()])?)
}) }, rt::k(K + 1764).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1765 /* pet-moult */).clone(), rt::k(K + 1766).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_pet_moult(&[v_understood.clone()])?)
}) }, rt::k(K + 1767).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PET_BREATHING, rt::k(K + 1768).clone());
    rt::gset(n::G__PET_ANIMAL, rt::k(K + 1769).clone());
    rt::gset(n::G__NOT_A_PERSON_BREATHING, rt::k(K + 1770).clone());
    rt::gset(n::G__PET_BREATHING_REPLY, rt::k(K + 1771).clone());
    rt::gset(n::G__WHAT_IS_THE_BREATHING, rt::k(K + 1772).clone());
    rt::gset(n::G__BEEN_ACTIVE, rt::k(K + 1773).clone());
    rt::gset(n::G__pet_breathing, rt::def(&SIG__pet_breathing, vec![], self::_pet_breathing));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1774 /* pet-breathing */).clone(), V::tuple(vec![rt::g_checked(n::G__PET_BREATHING, "_PET_BREATHING")?, rt::g_checked(n::G__PET_ANIMAL, "_PET_ANIMAL")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_pet_breathing(&[v_understood.clone()])?)
}) }, rt::add(&rt::g_checked(n::G__NOT_A_PERSON_BREATHING, "_NOT_A_PERSON_BREATHING")?, rt::k(K + 1775))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HORSE, rt::k(K + 1776).clone());
    rt::gset(n::G__SWEATING, rt::k(K + 1777).clone());
    rt::gset(n::G__HORSE_BEEN_WORKING, rt::k(K + 1778).clone());
    rt::gset(n::G__SWEATING_REPLY, rt::k(K + 1779).clone());
    rt::gset(n::G__horse_sweating, rt::def(&SIG__horse_sweating, vec![], self::_horse_sweating));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1780 /* horse-sweating */).clone(), V::tuple(vec![rt::g_checked(n::G__SWEATING, "_SWEATING")?, rt::g_checked(n::G__HORSE, "_HORSE")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_horse_sweating(&[v_understood.clone()])?)
}) }, rt::k(K + 1781).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ANI, rt::k(K + 1782).clone());
    rt::gset(n::G__ANI_KIND, rt::k(K + 1783).clone());
    rt::gset(n::G__the_animal, rt::def(&SIG__the_animal, vec![], self::_the_animal));
    rt::gset(n::G__BACK_LEGS, rt::k(K + 1784).clone());
    rt::gset(n::G__pet_back_legs, rt::def(&SIG__pet_back_legs, vec![], self::_pet_back_legs));
    rt::gset(n::G__WOBBLY, rt::k(K + 1785).clone());
    rt::gset(n::G__pet_wobbly, rt::def(&SIG__pet_wobbly, vec![], self::_pet_wobbly));
    rt::gset(n::G__NOT_MOVING, rt::k(K + 1786).clone());
    rt::gset(n::G__pet_not_moving, rt::def(&SIG__pet_not_moving, vec![], self::_pet_not_moving));
    rt::gset(n::G__DIRTY_BOTTOM, rt::k(K + 1787).clone());
    rt::gset(n::G__pet_dirty_bottom, rt::def(&SIG__pet_dirty_bottom, vec![], self::_pet_dirty_bottom));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1788 /* pet-back-legs */).clone(), V::tuple(vec![rt::g_checked(n::G__BACK_LEGS, "_BACK_LEGS")?, rt::g_checked(n::G__ANI, "_ANI")?]), rt::g(n::G__pet_back_legs), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1789 /* pet-wobbly */).clone(), V::tuple(vec![rt::g_checked(n::G__WOBBLY, "_WOBBLY")?, rt::g_checked(n::G__ANI, "_ANI")?]), rt::g(n::G__pet_wobbly), rt::k(K + 1790).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1791 /* pet-not-moving */).clone(), V::tuple(vec![rt::g_checked(n::G__NOT_MOVING, "_NOT_MOVING")?, rt::g_checked(n::G__ANI, "_ANI")?]), rt::g(n::G__pet_not_moving), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1792 /* pet-dirty-bottom */).clone(), V::tuple(vec![rt::g_checked(n::G__DIRTY_BOTTOM, "_DIRTY_BOTTOM")?, rt::k(K + 1793).clone()]), rt::g(n::G__pet_dirty_bottom), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_DOG_FEED_AMOUNT_ENTRY, 'n726: {     for x727 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
    let v__entry = x727;
    if !rt::eq_str(&rt::getattr(&v__entry, "id")?, "dog-feed-amount") { continue; }
    break 'n726 v__entry.clone();
    }
rt::exhausted()? });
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
    Ok(())
}
