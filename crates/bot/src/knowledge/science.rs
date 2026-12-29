//! Generated from `bot/knowledge/science.py` by tools/py2rs.py.
//!
//! Science: everyday physics, chemistry, biology and space, explained simply.
//!
//! Answers lane domain. Each Entry is keyed by the meaning of the question (the thing and
//! what is being asked about it), not by one wording, so "why is the sky blue", "what makes
//! the sky blue" and "why does the sky look blue" all reach the same fact.
//!
//! School-level explanations: the real mechanism in one or two sentences, then the detail
//! that makes it click. No invented numbers. The answers module turns the Entry into a reply.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 261;
const K: u32 = 43704;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20807;
    pub const G_HEADACHE_NO_DRUGS: u32 = 20808;
    pub const G_NO_DRUGS: u32 = 20809;
    pub const G__owns_the_deed: u32 = 20810;
    pub const G_names_a_thing: u32 = 20811;
    pub const G_ASK_ABOUT: u32 = 20812;
    pub const G_FEELING_WORDS: u32 = 20813;
    pub const G_IMPROVE: u32 = 20814;
    pub const G_NOT_A_NOSE: u32 = 20815;
    pub const G_ORIGIN_ASK: u32 = 20816;
    pub const G_all_of: u32 = 20817;
    pub const G_entry: u32 = 20818;
    pub const G_not_a_count_for_the_box_or_the_dish: u32 = 20819;
    pub const G_not_a_sleepy_body: u32 = 20820;
    pub const G_not_the_flat_you_live_in: u32 = 20821;
    pub const G_ANSWERS: u32 = 20822;
    pub const G__ANOTHER_ADULTS_MEMORY: u32 = 20823;
    pub const G__A_CHILD: u32 = 20824;
    pub const G__SOMEBODY_ELSE_IS_THE_SUBJECT: u32 = 20825;
    pub const G__not_somebody_elses_memory: u32 = 20826;
    pub const G__NAMES_THE_ILLNESS: u32 = 20827;
    pub const G__MY_OWN_ERRAND: u32 = 20828;
    pub const G__the_speaker_forgot_to_do_it: u32 = 20829;
    pub const G__MONEY_OWED: u32 = 20830;
    pub const G__its_money_that_has_not_come_back: u32 = 20831;
    pub const G__A_HABIT_THING: u32 = 20832;
    pub const G__a_habit_without_the_illness: u32 = 20833;
    pub const G_DEFINITION_ASK: u32 = 20834;
    pub const G_GRAZERS: u32 = 20835;
    pub const G_PESTS_AND_CARE: u32 = 20836;
    pub const G_PLANT_CARE_AVOID: u32 = 20837;
    pub const G_WATERING: u32 = 20838;
    pub const G_MOONS: u32 = 20839;
    pub const G_LOW_MORNING: u32 = 20840;
    pub const G_WAKE_AT_NIGHT: u32 = 20841;
    pub const G_EARLY_HOUR: u32 = 20842;
    pub const G_STILL_ASLEEP: u32 = 20843;
    pub const G__dinosaurs: u32 = 20844;
    pub const G__FEELINGS: u32 = 20845;
    pub const G__KEYED_FEELINGS: u32 = 20846;
    pub const G__TIRED: u32 = 20847;
    pub const G__names_the_feeling: u32 = 20848;
    pub const G__any_hit: u32 = 20849;
    pub const G_FELL_OUT: u32 = 20850;
    pub const G__a_fall_and_not_a_row: u32 = 20851;
    pub const G_STANDS_UP_THINGS: u32 = 20852;
    pub const G_PEOPLE_WHO_FALL: u32 = 20853;
    pub const G__a_person_who_falls: u32 = 20854;
    pub const G_A_FALL_VERB: u32 = 20855;
    pub const G_BEFORE_THE_FALL: u32 = 20856;
    pub const G_NOT_A_FALL_PHRASE: u32 = 20857;
    pub const G_PEOPLE_WHO_ARE_THE_SUBJECT: u32 = 20858;
    pub const G_NOT_THE_SUBJECT: u32 = 20859;
    pub const G__a_thing_falls_not_a_person: u32 = 20860;
    pub const G__a_fall_a_person_had: u32 = 20861;
    pub const G_GRINDING_BABY: u32 = 20862;
    pub const G_GRINDING_ADULT: u32 = 20863;
    pub const G__SAME_OR_TWICE: u32 = 20864;
    pub const G__TWICE: u32 = 20865;
    pub const G__cold_or_flu_verdict: u32 = 20866;
    pub const G_BABY_GRINDING: u32 = 20867;
    pub const G__HANGOVER_LENGTH: u32 = 20868;
    pub const G__HANGOVER_CURE: u32 = 20869;
    pub const G__HANGOVER_LENGTH_ASK: u32 = 20870;
    pub const G__hangover: u32 = 20871;
    pub const G__grinding: u32 = 20872;
    pub const G_GRINDING_WHAT: u32 = 20873;
    pub const G__WHAT_IS_IT: u32 = 20874;
    pub const G__asks_what_it_is: u32 = 20875;
    pub const G_NIGHT_CAUSE_TOPICS: u32 = 20876;
    pub const G_NIGHT_SYMPTOM: u32 = 20877;
    pub const G__night_waking: u32 = 20878;
    pub const G_NAMED_MOONS: u32 = 20879;
    pub const G__moons: u32 = 20880;
    pub const G_DISCOVERERS: u32 = 20881;
    pub const G_who_discovered: u32 = 20882;
    pub const G_SLEEP_SAID: u32 = 20883;
    pub const G_SLEEP_NUMBER: u32 = 20884;
    pub const G_SLEEP_WORD: u32 = 20885;
    pub const G_SLEEP_TALK: u32 = 20886;
    pub const G__sleep_said: u32 = 20887;
    pub const G__sleep_hours: u32 = 20888;
    pub const G_EYES_COST: u32 = 20889;
    pub const G__eyes_test: u32 = 20890;
    pub const G__MED_MISSED: u32 = 20891;
    pub const G__MED_DOUBLE: u32 = 20892;
    pub const G__MED_REPEAT: u32 = 20893;
    pub const G__MED_SUGAR: u32 = 20894;
    pub const G__MED_CONFUSED: u32 = 20895;
    pub const G__MED_TABLET_MUDDLE: u32 = 20896;
    pub const G__MED_CONFUSED_NEW: u32 = 20897;
    pub const G__MED_TOO_MUCH: u32 = 20898;
    pub const G__MED_DOUBLE_ANSWER: u32 = 20899;
    pub const G__MED_BOX: u32 = 20900;
    pub const G__MED_ROUTINE: u32 = 20901;
    pub const G__MED_CONFUSED_ANSWER: u32 = 20902;
    pub const G__MED_TOOK_TWO: u32 = 20903;
    pub const G__PILL_SEX: u32 = 20904;
    pub const G__PILL_MINI: u32 = 20905;
    pub const G__missed_pill: u32 = 20906;
    pub const G__MED_RAN_OUT: u32 = 20907;
    pub const G__MED_CRITICAL: u32 = 20908;
    pub const G__MED_RAN_OUT_ANSWER: u32 = 20909;
    pub const G__MED_CRITICAL_ANSWER: u32 = 20910;
    pub const G__MED_THIRD: u32 = 20911;
    pub const G__MED_THIRD_PERSON: u32 = 20912;
    pub const G__MED_PATTERN: u32 = 20913;
    pub const G__MED_ANTIBIOTIC: u32 = 20914;
    pub const G__MED_ANTIBIOTIC_ANSWER: u32 = 20915;
    pub const G__MED_INSULIN: u32 = 20916;
    pub const G__MED_SUGAR_LINE: u32 = 20917;
    pub const G__KEEP_ANY: u32 = 20918;
    pub const G__KEEP_LONG: u32 = 20919;
    pub const G__keep_taking: u32 = 20920;
    pub const G__missed_medication: u32 = 20921;
    pub const G__CAFFEINE_SYMPTOM: u32 = 20922;
    pub const G__CAFFEINE_COUNT: u32 = 20923;
    pub const G__caffeine_while_expecting: u32 = 20924;
    pub const G__KIDS_LINE: u32 = 20925;
    pub const G__KID_WORDS: u32 = 20926;
    pub const G__PRONOUN_SUBJECT: u32 = 20927;
    pub const G__child_in_chat: u32 = 20928;
    pub const G__per_day: u32 = 20929;
    pub const G__caffeine_limit: u32 = 20930;
    pub const G__CAFFEINE_LEAD: u32 = 20931;
    pub const G__CAFFEINE_TAIL: u32 = 20932;
    pub const G__CAFFEINE_DRINKS: u32 = 20933;
    pub const G__LIMIT_ASKS: u32 = 20934;
    pub const G__the_limit_for_the_drink_named: u32 = 20935;
    pub const G__TEEN_AGES: u32 = 20936;
    pub const G__TEEN_AGE_PHRASES: u32 = 20937;
    pub const G__COLD_PREVENT: u32 = 20938;
    pub const G__COLD_HELP: u32 = 20939;
    pub const G__COLD_STOP: u32 = 20940;
    pub const G__COLD_NAMED: u32 = 20941;
    pub const G__cold_help: u32 = 20942;
    pub const G__NUMBER_WORDS: u32 = 20943;
    pub const G__UNIT_DAYS: u32 = 20944;
    pub const G__BARE_LENGTHS: u32 = 20945;
    pub const G__EVERY_DAY: u32 = 20946;
    pub const G__headache_days: u32 = 20947;
    pub const G_HEADACHE_DAYS: u32 = 20948;
    pub const G__headache_days_reply: u32 = 20949;
    pub const G__HEADACHE_AFTERNOON: u32 = 20950;
    pub const G__headache_reply: u32 = 20951;
    pub const G__HEAVY_PERIOD_WORDS: u32 = 20952;
    pub const G__PERIOD_CHANGE_WORDS: u32 = 20953;
    pub const G_PERIOD_CHANGE_REPLY: u32 = 20954;
    pub const G_NOT_THIS_PERSONS_PERIOD: u32 = 20955;
    pub const G__period_answer: u32 = 20956;
    pub const G_HICCUPS_BABY: u32 = 20957;
    pub const G_HICCUPS_BABY_AGAIN: u32 = 20958;
    pub const G__BABY_WORDS: u32 = 20959;
    pub const G__said_before: u32 = 20960;
    pub const G__hiccups_remedy: u32 = 20961;
    pub const G_STEPS_PISA: u32 = 20962;
    pub const G_STEPS_EMPIRE: u32 = 20963;
    pub const G_STEPS_PAULS: u32 = 20964;
    pub const G_STEPS_FLIGHT: u32 = 20965;
    pub const G_STEPS_TAIL: u32 = 20966;
    pub const G__steps_up_a_building: u32 = 20967;
    pub const G_STEPS_A_MILE: u32 = 20968;
    pub const G_STEPS_REPORT_WORDS: u32 = 20969;
    pub const G_STEPS_COUNT: u32 = 20970;
    pub const G__steps_in_a_distance: u32 = 20971;
    pub const G__A_FOOD_WORD: u32 = 20972;
    pub const G__HEARTBURN_REPORT_BEFORE: u32 = 20973;
    pub const G__HEARTBURN_REPORT_AFTER: u32 = 20974;
    pub const G__HEARTBURN_NOT_A_FOOD: u32 = 20975;
    pub const G__heartburn_blames: u32 = 20976;
    pub const G__HEARTBURN_ANSWER: u32 = 20977;
    pub const G__HEARTBURN_BLAMED: u32 = 20978;
    pub const G__HEARTBURN_PREGNANT: u32 = 20979;
    pub const G__HEARTBURN_PILLS: u32 = 20980;
    pub const G__HEARTBURN_EAT: u32 = 20981;
    pub const G__HEARTBURN_EAT_WORDS: u32 = 20982;
    pub const G__HEARTBURN_PREGNANT_WORDS: u32 = 20983;
    pub const G__HEARTBURN_PILL_WORDS: u32 = 20984;
    pub const G__HEARTBURN_TABLETS_NOT_WORKING: u32 = 20985;
    pub const G__HEARTBURN_TREATMENT_WORDS: u32 = 20986;
    pub const G__HEARTBURN_TABLETS_WORDS: u32 = 20987;
    pub const G__HEARTBURN_NOT_WORKING_WORDS: u32 = 20988;
    pub const G__HEARTBURN_TEA: u32 = 20989;
    pub const G__HEARTBURN_TRIGGERS: u32 = 20990;
    pub const G__HEARTBURN_ASKS: u32 = 20991;
    pub const G__HEARTBURN_WHY: u32 = 20992;
    pub const G__HEARTBURN_WHICH: u32 = 20993;
    pub const G__heartburn: u32 = 20994;
    pub const G__freezing_point: u32 = 20995;
    pub const G_WATER_FREEZES: u32 = 20996;
    pub const G_CALORIE_WORDS: u32 = 20997;
    pub const G_TIME_WORDS: u32 = 20998;
    pub const G_STEPS_PER_MILE: u32 = 20999;
    pub const G_STEPS_PER_KM: u32 = 21000;
    pub const G__step_count_said: u32 = 21001;
    pub const G__steps_from_a_distance: u32 = 21002;
    pub const G__steps_from_a_time: u32 = 21003;
    pub const G__steps_calories: u32 = 21004;
    pub const G__duration_phrase: u32 = 21005;
    pub const G__round_steps: u32 = 21006;
    pub const G__said_steps: u32 = 21007;
    pub const G__steps_in_a_time: u32 = 21008;
    pub const G_BLANK_WORDS: u32 = 21009;
    pub const G__forgetting: u32 = 21010;
    pub const G__SOMETHING_IN_THE_HAIR: u32 = 21011;
    pub const G__HAIR_NOT_ON_A_HEAD: u32 = 21012;
    pub const G__SMOKE_IS_NOT_A_HABIT: u32 = 21013;
    pub const G__asks_about_itching: u32 = 21014;
    pub const G__not_about_itching: u32 = 21015;
    pub const G_WHAT_IS_IT: u32 = 21016;
    pub const G_BODY_WHAT: u32 = 21017;
    pub const G__SUN_FACTORS: u32 = 21018;
    pub const G__a_factor_question_without_the_sun: u32 = 21019;
    pub const G__a_burn_without_the_sun: u32 = 21020;
    pub const G_DIZZY_SPELL: u32 = 21021;
    pub const G__a_dizzy_spell: u32 = 21022;
    pub const G_POUNDS_THAT_ARE_MONEY: u32 = 21023;
    pub const G__the_pounds_are_weight: u32 = 21024;
    pub const G_AN_AMOUNT_OF_IT: u32 = 21025;
    pub const G_WHAT_IS_REMEMBERED: u32 = 21026;
    pub const G_LOSING_SOMETHING_ELSE: u32 = 21027;
    pub const G__an_amount_of_losing: u32 = 21028;
    pub const G__WHAT_WATER_IS: u32 = 21029;
    pub const G_WATER_IS_THE_SUBJECT: u32 = 21030;
    pub const G__water_is_the_subject: u32 = 21031;
    pub const G__COLD_FOOD: u32 = 21032;
    pub const G__not_a_food_cold: u32 = 21033;
    pub const G__A_AGE: u32 = 21034;
    pub const G__A_NUMBER_WORDS: u32 = 21035;
    pub const G__A_WORRY: u32 = 21036;
    pub const G__BABY_SLEEP_BANDS: u32 = 21037;
    pub const G__BABY_SLEEP_TAIL: u32 = 21038;
    pub const G__BABY_SLEEP_PLAIN: u32 = 21039;
    pub const G__BABY_SLEEP_TAIL_UNDER_MONTHS: u32 = 21040;
    pub const G__the_age_in_months: u32 = 21041;
    pub const G__a_baby_sleep_reply: u32 = 21042;
    pub const G__the_baby_sleep_tail: u32 = 21043;
    pub const G_FEMUR_RECORD: u32 = 21044;
    pub const G_STAPES_RECORD: u32 = 21045;
    pub const G_ENAMEL_RECORD: u32 = 21046;
    pub const G_TEETH_RECORD: u32 = 21047;
    pub const G_MUSCLES_RECORD: u32 = 21048;
    pub const G_FINGERPRINT_RECORD: u32 = 21049;
    pub const G_FEMUR_LENGTH: u32 = 21050;
    pub const G_FEMUR_BIGGEST: u32 = 21051;
    pub const G_SARTORIUS_RECORD: u32 = 21052;
    pub const G_STRONGEST_MUSCLE: u32 = 21053;
    pub const G_GLUTEUS_RECORD: u32 = 21054;
    pub const G__GENERIC_PARTS: u32 = 21055;
    pub const G__FINGER_WORDS: u32 = 21056;
    pub const G__SAYS_A_BODY: u32 = 21057;
    pub const G__AN_ANIMAL: u32 = 21058;
    pub const G_BODY_RECORDS: u32 = 21059;
    pub const G__RECORD_ASK: u32 = 21060;
    pub const G__what_the_body_is_like: u32 = 21061;
    pub const G__the_body_record_key: u32 = 21062;
    pub const G__A_A_COLD: u32 = 21063;
    pub const G_HAYFEVER_ADVICE: u32 = 21064;
    pub const G__hayfever_or_a_cold: u32 = 21065;
    pub const G__VOLCANO_CAUSE: u32 = 21066;
    pub const G__VOLCANO_BUILD: u32 = 21067;
    pub const G__not_a_volcano_build: u32 = 21068;
    pub const G__SITTING_KIT: u32 = 21069;
    pub const G__A_PLACE_SHAPED: u32 = 21070;
    pub const G__a_place_for_the_kit: u32 = 21071;
    pub const G__ICE_WHEN: u32 = 21072;
    pub const G__how_long_ice_takes: u32 = 21073;
    pub const G__BRUISE_PLAIN: u32 = 21074;
    pub const G__BRUISE_SPREADING: u32 = 21075;
    pub const G__BRUISE_FASTER: u32 = 21076;
    pub const G__BRUISE_STAYS: u32 = 21077;
    pub const G__BRUISE_HURTS: u32 = 21078;
    pub const G__BRUISE_ASKS: u32 = 21079;
    pub const G__the_bruise_answer: u32 = 21080;
    pub const G__the_backs_are_a_body: u32 = 21081;
    pub const G_ENTRIES: u32 = 21082;
    pub const G__CLOCK_AT: u32 = 21083;
    pub const G__BED_AT: u32 = 21084;
    pub const G__clock_time: u32 = 21085;
    pub const G__back_from: u32 = 21086;
    pub const G__forward_from: u32 = 21087;
    pub const G__sleep_clock: u32 = 21088;
    pub const G_PLANET_SIZES: u32 = 21089;
    pub const G__SIZE_ASK: u32 = 21090;
    pub const G__the_planet_size: u32 = 21091;
    pub const G_BUILDING_STANDS: u32 = 21092;
    pub const G_CRANE_STANDS: u32 = 21093;
    pub const G_BRIDGE_STANDS: u32 = 21094;
    pub const G_CHIMNEY_STANDS: u32 = 21095;
    pub const G_TREE_STANDS: u32 = 21096;
    pub const G_PLANT_STANDS: u32 = 21097;
    pub const G_GARDEN_PLANT_STANDS: u32 = 21098;
    pub const G_GARDEN_PLANTS: u32 = 21099;
    pub const G_STANDING_WORDS: u32 = 21100;
    pub const G__tall_thing: u32 = 21101;
    pub const G_STRUCTURE_ANSWERS: u32 = 21102;
    pub const G__a_tunnel_named: u32 = 21103;
    pub const G_PLACES_WITH_A_TALLEST: u32 = 21104;
    pub const G_PLACES_WITH_A_LONGEST: u32 = 21105;
    pub const G__the_place_asked: u32 = 21106;
    pub const G__the_longest_bridge: u32 = 21107;
    pub const G__a_kind_of_bridge: u32 = 21108;
    pub const G_TALL_BUILDINGS: u32 = 21109;
    pub const G__the_tallest_building: u32 = 21110;
    pub const G__DEFINE: u32 = 21111;
    pub const G__DEFINITION_FILLER: u32 = 21112;
    pub const G__the_line: u32 = 21113;
    pub const G__names: u32 = 21114;
    pub const G_MASS_OR_WEIGHT_WORDS: u32 = 21115;
    pub const G_MASS_OR_WEIGHT_UNITS: u32 = 21116;
    pub const G_asks_about_mass_or_weight: u32 = 21117;
    pub const G__mass_and_weight: u32 = 21118;
    pub const G__kinetic_and_potential: u32 = 21119;
    pub const G__mitosis_meiosis: u32 = 21120;
    pub const G__frequency_wavelength_amplitude: u32 = 21121;
    pub const G__NEWTON_SECOND: u32 = 21122;
    pub const G__NEWTON_FIRST: u32 = 21123;
    pub const G__NEWTON_THIRD: u32 = 21124;
    pub const G__NEWTON_EACH: u32 = 21125;
    pub const G__NEWTON_WORD: u32 = 21126;
    pub const G__newtons_laws: u32 = 21127;
    pub const G__speed_and_velocity: u32 = 21128;
    pub const G__SKY_ASK: u32 = 21129;
    pub const G__RECORD_WORDS: u32 = 21130;
    pub const G__MEASURED: u32 = 21131;
    pub const G_THE_ROCK: u32 = 21132;
    pub const G_THE_SKY: u32 = 21133;
    pub const G__the_rock_and_not_the_sky: u32 = 21134;
    pub const G__the_ocean_current: u32 = 21135;
    pub const G__SLEEP_MAGNESIUM: u32 = 21136;
    pub const G__SLEEP_VALERIAN: u32 = 21137;
    pub const G__SLEEP_GUMMIES: u32 = 21138;
    pub const G__SLEEP_HABIT: u32 = 21139;
    pub const G__SLEEP_CHILD: u32 = 21140;
    pub const G__SLEEP_CHILD_WORDS: u32 = 21141;
    pub const G__sleep_supplements_reply: u32 = 21142;
}


/// True when the line is not about another adult forgetting. A `guard=` test.
///
/// The carried words count as well as the line: a follow-up is answered on the line before it
/// ("thats scary" after "my mum keeps forgetting things" is still her memory, not the speaker's),
/// and this card is written in the first person.
pub fn _not_somebody_elses_memory(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::habits::ID, "_words_of")?;
    v_text = crate::knowledge::habits::_words_of(&[v_understood.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_ELSE_IS_THE_SUBJECT), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_somebody_elses_memory: rt::Sig = rt::Sig { name: "_not_somebody_elses_memory", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the speaker forgetting to do a thing. A `guard=` test.
pub fn _the_speaker_forgot_to_do_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::habits::ID, "_words_of")?;
    v_text = crate::knowledge::habits::_words_of(&[v_understood.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G__MY_OWN_ERRAND), "search", &[v_text.clone()], &[])?))));
}
static SIG__the_speaker_forgot_to_do_it: rt::Sig = rt::Sig { name: "_the_speaker_forgot_to_do_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the chat is about a debt. A `guard=` test.
pub fn _its_money_that_has_not_come_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::habits::ID, "_words_of")?;
    v_text = crate::knowledge::habits::_words_of(&[v_understood.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G__MONEY_OWED), "search", &[v_text.clone()], &[])?))));
}
static SIG__its_money_that_has_not_come_back: rt::Sig = rt::Sig { name: "_its_money_that_has_not_come_back", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the speaker's own habit that slipped. A `guard=` test.
///
/// Only the speaker's own: another person forgetting names or keys is part of the picture of
/// their memory ("my husband cant remember names" is the assessment card), while "i keep
/// forgetting names" is the trick for holding a new one.
pub fn _a_habit_without_the_illness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::habits::ID, "_words_of")?;
    v_text = crate::knowledge::habits::_words_of(&[v_understood.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_ADULTS_MEMORY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_HABIT_THING), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NAMES_THE_ILLNESS), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_habit_without_the_illness: rt::Sig = rt::Sig { name: "_a_habit_without_the_illness", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The age of the dinosaurs when the line asks when, and the end of them when it asks why.
///
/// "when did the dinosaurs live" and "how long ago were the dinosaurs" were a hedge, because the
/// row only held the asteroid. The two questions are the same animal and one answer each.
pub fn _dinosaurs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* plain */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 4).clone());
    }
    return Ok(rt::k(K + 5).clone());
}
static SIG__dinosaurs: rt::Sig = rt::Sig { name: "_dinosaurs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says being tired in some form, not only how often it happens.
pub fn _names_the_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_parts = V::list(vec![{ let o7 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }, { let o8 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }, rt::method(rt::k(K + 7 /*   */), "join", &[{ let o9 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 8).clone() } }], &[])?]);
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&v_parts)? {
    let v_part = x11;
    if !rt::truthy(&v_part) { continue; }
    if rt::truthy(&rt::method(&rt::g(n::G__TIRED), "search", &[rt::lower(&rt::str(&v_part))?], &[])?) { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__names_the_feeling: rt::Sig = rt::Sig { name: "_names_the_feeling", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _any_hit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_patterns = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(V::Bool({ let mut r12 = false;
    'g12: for x13 in rt::iter(&v_patterns)? {
    let v_pattern = x13;
    if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) { r12 = true; break 'g12; }
    }
r12 }));
}
static SIG__any_hit: rt::Sig = rt::Sig { name: "_any_hit", params: &["patterns", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about a fall at all, rather than a row with somebody.
///
/// Only the phrases people use for a falling-out stand the card down: a fall out of something
/// ("out of bed", "out of the car", "out of a tree") keeps it, which is the whole point of the
/// key words being there.
pub fn _a_fall_and_not_a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = rt::join(rt::k(K + 7 /*   */), { let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&{ let o16 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 8).clone() } })? {
    let v_word = x15;
    l14.push(rt::lower(&rt::str(&v_word))?);
    }
l14 })?;
    v_text = rt::lower(&rt::method(rt::k(K + 7 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o17 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o18 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o19 = rt::get(&v_understood, rt::k(K + 10 /* raw */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }), v_words.clone()])], &[])?)?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 11 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_FELL_OUT), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_fall_and_not_a_row: rt::Sig = rt::Sig { name: "_a_fall_and_not_a_row", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about somebody falling rather than why a thing stands up.
///
/// A person named in the line is the subject: "my nan fell over by the trees" is the falls
/// review even though a tree is in it. With nobody named, a structure or a plant in the line is
/// the subject, and the tall-things entry answers it. A line that names neither keeps the review,
/// because an unsteady old person who is not named ("why do old people fall over") is still the
/// person this entry is for.
pub fn _a_person_who_falls(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 2 /* clean */))?, rt::get(&v_understood, rt::k(K + 6 /* text */))?]))? {
    let v_part = x21;
    l20.push(rt::str(&{ let o22 = v_part.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l20 })?)?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 11 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 7 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_WHO_FALL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_STANDS_UP_THINGS), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_person_who_falls: rt::Sig = rt::Sig { name: "_a_person_who_falls", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the thing that falls is a thing, or the "fall" is a phrase.
///
/// The card is for a person going down, so this reads who or what is doing the falling. A
/// person word in front of the verb is a body: "my mum keeps falling" is the card. Anything
/// else in front of the verb - "pressure", "calendar", "it" - is the thing that fell, and
/// nothing here is about a person's balance. With no word in front of the verb the line keeps
/// the card, because "why do old people fall over" names nobody ahead of the verb and is still
/// the person this entry is for.
pub fn _a_thing_falls_not_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_subject = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 2 /* clean */))?, rt::get(&v_understood, rt::k(K + 6 /* text */))?, rt::get(&v_understood, rt::k(K + 10 /* raw */))?]))? {
    let v_part = x24;
    l23.push(rt::str(&{ let o25 = v_part.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l23 })?)?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 11 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 7 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FALL_PHRASE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G_BEFORE_THE_FALL), "findall", &[v_said.clone()], &[])?)? {
        v_subject = x26;
        if rt::contains(rt::k(K + 12), &v_subject)? {
            continue 'l27;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_PEOPLE_WHO_ARE_THE_SUBJECT), v_subject.clone()], &[])?) {
            continue 'l27;
        }
        if rt::contains(&rt::g(n::G_NOT_THE_SUBJECT), &v_subject)? {
            continue 'l27;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_thing_falls_not_a_person: rt::Sig = rt::Sig { name: "_a_thing_falls_not_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The fences in one, because an entry takes a single guard.
///
/// `_a_fall_and_not_a_row` keeps falling out with somebody off the card; `_a_person_who_falls`
/// keeps a building or a plant off it; `_a_thing_falls_not_a_person` keeps a boiler's pressure,
/// a calendar on the wall and "falling behind" off it. All have to say yes for the falls review
/// to answer.
pub fn _a_fall_a_person_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o29 = self::_a_fall_and_not_a_row(&[v_understood.clone()])?; if !rt::truthy(&o29) { o29 } else { { let o28 = self::_a_person_who_falls(&[v_understood.clone()])?; if !rt::truthy(&o28) { o28 } else { self::_a_thing_falls_not_a_person(&[v_understood.clone()])? } } } });
}
static SIG__a_fall_a_person_had: rt::Sig = rt::Sig { name: "_a_fall_a_person_had", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _cold_or_flu_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_understood.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__SAME_OR_TWICE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 13 /* No */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TWICE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 14 /* Yes */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__cold_or_flu_verdict: rt::Sig = rt::Sig { name: "_cold_or_flu_verdict", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The hours first when the line asks how long it lasts, the cure first otherwise.
pub fn _hangover(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 15 /* %s %s */), &V::tuple(vec![rt::str(&{ let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 7 /*   */), { let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&{ let o38 = rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 8).clone() } })? {
    let v_word = x37;
    l36.push(rt::str(&v_word));
    }
l36 })?]))?;
    if rt::truthy(&rt::method(&rt::g(n::G__HANGOVER_LENGTH_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::add(&rt::g(n::G__HANGOVER_LENGTH), &rt::g(n::G__HANGOVER_CURE))?);
    }
    return Ok(rt::g(n::G__HANGOVER_CURE));
}
static SIG__hangover: rt::Sig = rt::Sig { name: "_hangover", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The baby's answer or the adult's, from the person the line is about.
pub fn _grinding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&rt::str(&{ let o44 = rt::get(&{ let o46 = v_understood.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o44) { o44 } else { { let o41 = rt::get(&{ let o43 = v_understood.clone(); if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 7 /*   */))?;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 11 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 7 /*   */).clone(), v_clean.clone()], &[])?;
    if { let mut r47 = false;
    'g47: for x48 in rt::iter(&rt::g(n::G_GRINDING_BABY))? {
    let v_word = x48;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(rt::g(n::G_BABY_GRINDING));
    }
    if rt::truthy(&self::_asks_what_it_is(&[v_clean.clone()])?) {
        return Ok(rt::g(n::G_GRINDING_WHAT));
    }
    return Ok(rt::g(n::G_GRINDING_ADULT));
}
static SIG__grinding: rt::Sig = rt::Sig { name: "_grinding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _asks_what_it_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&{ let o49 = v_clean.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G__WHAT_IS_IT))? {
    let v_opening = x51;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_opening.clone()], &[])?) { r50 = true; break 'g50; }
    }
r50 }));
}
static SIG__asks_what_it_is: rt::Sig = rt::Sig { name: "_asks_what_it_is", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The early-waking answer, or nothing when the waking is part of a low morning.
///
/// The two come together often enough that people say them as one thing: "i cant get out of bed
/// most mornings" and then "and i keep waking up at 5". What that second line needs is the care
/// the first one got, not a sleep-hygiene list, so the conversation decides - and only the
/// conversation, because "i keep waking up at 5" on its own is a sleep question.
pub fn _night_waking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said_so_far = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_said = V::Undef;
    v_said_so_far = rt::join(rt::k(K + 7 /*   */), { let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(rt::k(K + 16))? {
    let v_key = x53;
    l52.push(rt::str(&{ let o54 = rt::get(&{ let o56 = v_understood.clone(); if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l52 })?;
    v_topics = { let o57 = rt::get(&{ let o59 = v_understood.clone(); if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* topics */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 8).clone() } };
    if { let mut r60 = false;
    'g60: for x61 in rt::iter(&v_topics)? {
    let v_topic = x61;
    if rt::contains(&rt::g(n::G_NIGHT_CAUSE_TOPICS), &v_topic)? { r60 = true; break 'g60; }
    }
r60 } {
        return Ok(V::None);
    }
    if rt::truthy(&self::_any_hit(&[rt::g(n::G_NIGHT_SYMPTOM), v_said_so_far.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_any_hit(&[rt::g(n::G_EARLY_HOUR), v_said_so_far.clone()])?) && !rt::truthy(&self::_any_hit(&[rt::g(n::G_STILL_ASLEEP), v_said_so_far.clone()])?)) {
        return Ok(V::None);
    }
    let r62: Result<(), rt::Exc> = 't62: {
        let _ = rt::tr!('t62, rt::import_from(crate::memory::ID, "thread"));
        v_said = rt::tr!('t62, rt::join(rt::k(K + 7 /*   */), { let mut l63: Vec<V> = Vec::new();
        for x64 in rt::tr!('t62, rt::iter(&rt::tr!('t62, crate::memory::thread::user_lines(&[v_memory.clone()])))) {
        let u65 = rt::tr!('t62, rt::unpack(&x64, 2));
        let v_text = u65[0].clone();
        let v__reading = u65[1].clone();
        l63.push(rt::tr!('t62, rt::lower(&{ let o66 = v_text.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } })));
        }
l63 }));
        Ok(())
    };
    if let Err(e62) = r62 {
        {
            return Ok(rt::g(n::G_WAKE_AT_NIGHT));
        }
    }
    if { let mut r67 = false;
    'g67: for x68 in rt::iter(&rt::g(n::G_LOW_MORNING))? {
    let v_phrase = x68;
    if rt::contains(&v_said, &v_phrase)? { r67 = true; break 'g67; }
    }
r67 } {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_WAKE_AT_NIGHT));
}
static SIG__night_waking: rt::Sig = rt::Sig { name: "_night_waking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Answer for the planet named in the line, or the whole solar system.
pub fn _moons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_planet = V::Undef;
    let mut v_count = V::Undef;
    v_clean = { let o69 = rt::get(&{ let o71 = v_understood.clone(); if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 0 /*  */).clone() } };
    if { let mut r72 = false;
    'g72: for x73 in rt::iter(rt::k(K + 18))? {
    let v_word = x73;
    if rt::contains(&v_clean, &v_word)? { r72 = true; break 'g72; }
    }
r72 } {
        if rt::contains(&v_clean, rt::k(K + 19 /* earth */))? {
            return Ok(rt::k(K + 20).clone());
        }
        'l75: for x74 in rt::iter(rt::k(K + 21))? {
            v_planet = x74;
            if rt::contains(&v_clean, &v_planet)? {
                return Ok(rt::add(&rt::index(&rt::g(n::G_NAMED_MOONS), &v_planet)?, rt::k(K + 22 /* . */))?);
            }
        }
        return Ok(rt::k(K + 23).clone());
    }
    if (rt::contains(&v_clean, rt::k(K + 24 /* most */))? && !{ let mut r76 = false;
    'g76: for x77 in rt::iter(rt::k(K + 25))? {
    let v_name = x77;
    if rt::contains(&v_clean, &v_name)? { r76 = true; break 'g76; }
    }
r76 }) {
        return Ok(rt::k(K + 26).clone());
    }
    'l79: for x78 in rt::iter(rt::k(K + 27))? {
        v_planet = x78;
        if rt::contains(&v_clean, &v_planet)? {
            v_count = rt::index(&rt::g(n::G_MOONS), &v_planet)?;
            if rt::eq(&v_count, &V::Int(0)) {
                return Ok({ let mut s80 = String::new(); rt::push_str(&mut s80, &rt::method(&v_planet, "capitalize", &[], &[])?); s80.push_str(" has no moons."); V::from(s80) });
            }
            if rt::eq(&v_count, &V::Int(1)) {
                return Ok({ let mut s81 = String::new(); rt::push_str(&mut s81, &rt::method(&v_planet, "capitalize", &[], &[])?); s81.push_str(" has one moon."); V::from(s81) });
            }
            return Ok({ let mut s82 = String::new(); rt::push_str(&mut s82, &rt::method(&v_planet, "capitalize", &[], &[])?); s82.push_str(" has "); rt::push_str(&mut s82, &v_count); s82.push_str(" confirmed moons."); V::from(s82) });
        }
    }
    return Ok(rt::k(K + 28).clone());
}
static SIG__moons: rt::Sig = rt::Sig { name: "_moons", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sentence for the thing the line names, or None so another entry can answer.
pub fn who_discovered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_best = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = { let o86 = rt::get(&{ let o88 = v_understood.clone(); if rt::truthy(&o88) { o88 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o86) { o86 } else { { let o83 = rt::get(&{ let o85 = v_understood.clone(); if rt::truthy(&o85) { o85 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_clean = rt::method(&rt::lower(&v_clean)?, "replace", &[rt::k(K + 29 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_best = V::None;
    'l90: for x89 in rt::iter(&rt::g(n::G_DISCOVERERS))? {
        v_thing = x89;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_thing.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?, v_clean.clone()], &[])?) {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_thing)?), &V::int(rt::len(&v_best)?))?) {
                v_best = v_thing.clone();
            }
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_DISCOVERERS), &v_best)?);
}
static SIG_who_discovered: rt::Sig = rt::Sig { name: "who_discovered", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The hours the person says they get, when they are telling rather than asking.
pub fn _sleep_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_hours = V::Undef;
    v_match = rt::method(&rt::g(n::G_SLEEP_SAID), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_match) || !rt::truthy(&rt::method(&rt::g(n::G_SLEEP_TALK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_hours = { let o91 = rt::get(&rt::g(n::G_SLEEP_NUMBER), &v_word)?; if rt::truthy(&o91) { o91 } else { rt::b(B::int, &[v_word.clone()], &[])? } };
    return Ok(if { let c92_0 = V::Int(1); let c92_1 = v_hours.clone(); rt::le(&c92_0, &c92_1)? && { let c92_2 = V::Int(14); rt::le(&c92_1, &c92_2)? } } { v_hours.clone() } else { V::None });
}
static SIG__sleep_said: rt::Sig = rt::Sig { name: "_sleep_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Hours of sleep, said for the age the line names: a teenager's night is not an adult's.
pub fn _sleep_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_yes = V::Undef;
    v_clean = rt::lower(&{ let o96 = rt::get(&{ let o98 = v_understood.clone(); if rt::truthy(&o98) { o98 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o96) { o96 } else { { let o93 = rt::get(&{ let o95 = v_understood.clone(); if rt::truthy(&o95) { o95 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_said = self::_sleep_said(&[v_clean.clone()])?;
    if { let mut r99 = false;
    'g99: for x100 in rt::iter(rt::k(K + 31))? {
    let v_word = x100;
    if rt::contains(&v_clean, &v_word)? { r99 = true; break 'g99; }
    }
r99 } {
        return Ok(rt::k(K + 32).clone());
    }
    if { let mut r101 = false;
    'g101: for x102 in rt::iter(rt::k(K + 33))? {
    let v_phrase = x102;
    if rt::contains(&v_clean, &v_phrase)? { r101 = true; break 'g101; }
    }
r101 } {
        return Ok(rt::k(K + 34).clone());
    }
    if (!rt::is_none(&v_said) && rt::lt(&v_said, &V::Int(7))?) {
        return Ok(rt::rem(rt::k(K + 35), &rt::method(&rt::g(n::G_SLEEP_WORD), "get", &[v_said.clone(), v_said.clone()], &[])?)?);
    }
    if (!rt::is_none(&v_said) && { let c103_0 = V::Int(7); let c103_1 = v_said.clone(); rt::le(&c103_0, &c103_1)? && { let c103_2 = V::Int(9); rt::le(&c103_1, &c103_2)? } }) {
        v_yes = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 36 /* \\b(enough|ok|okay|fine|normal)\\b */).clone(), v_clean.clone()], &[])?) { rt::k(K + 37 /* Yes -  */).clone() } else { rt::k(K + 0 /*  */).clone() };
        return Ok(rt::rem(rt::k(K + 38), &V::tuple(vec![v_yes.clone(), if rt::truthy(&v_yes) { rt::lower(&rt::method(&rt::g(n::G_SLEEP_WORD), "get", &[v_said.clone(), v_said.clone()], &[])?)? } else { rt::method(&rt::g(n::G_SLEEP_WORD), "get", &[v_said.clone(), v_said.clone()], &[])? }]))?);
    }
    if (!rt::is_none(&v_said) && rt::gt(&v_said, &V::Int(9))?) {
        return Ok(rt::rem(rt::k(K + 39), &rt::method(&rt::g(n::G_SLEEP_WORD), "get", &[v_said.clone(), v_said.clone()], &[])?)?);
    }
    return Ok(rt::k(K + 40).clone());
}
static SIG__sleep_hours: rt::Sig = rt::Sig { name: "_sleep_hours", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sight-test reply: the money first when the line asks about the money.
pub fn _eyes_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_money = V::Undef;
    let mut v_when = V::Undef;
    let mut v_asks_when = V::Undef;
    let mut v_says_yes = V::Undef;
    v_clean = { let o107 = rt::get(&{ let o109 = v_understood.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o107) { o107 } else { { let o104 = rt::get(&{ let o106 = v_understood.clone(); if rt::truthy(&o106) { o106 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_money = rt::k(K + 41).clone();
    v_when = rt::k(K + 42).clone();
    if rt::truthy(&rt::method(&rt::g(n::G_EYES_COST), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 43 /* In the UK a sight test is  */), &v_money)?, rt::k(K + 44 /* . It checks eye health as well as glasses, and  */))?, &v_when)?, rt::k(K + 22 /* . */))?);
    }
    v_asks_when = rt::b(B::re_search, &[rt::k(K + 45 /* \\b(?:how often|how frequently|when|how soon)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?;
    v_says_yes = { let o110 = rt::b(B::re_search, &[rt::k(K + 46 /* \\b(?:should|shall|ought)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?; if !rt::truthy(&o110) { o110 } else { V::Bool(!rt::truthy(&v_asks_when)) } };
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&if rt::truthy(&v_says_yes) { rt::k(K + 47 /* Yes - a sight test  */).clone() } else { rt::k(K + 48 /* A sight test  */).clone() }, &v_when)?, rt::k(K + 49 /* . It is  */))?, &v_money)?, rt::k(K + 22 /* . */))?);
}
static SIG__eyes_test: rt::Sig = rt::Sig { name: "_eyes_test", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A missed contraceptive pill is the one missed dose with its own rule.
///
/// "skip it and carry on" is wrong here twice over: one missed pill can let ovulation through, so
/// the next seven days need condoms, and anything that already happened needs emergency
/// contraception, which a pharmacy gives free and which works best the sooner it is taken.
pub fn _missed_pill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_first = V::Undef;
    v_clean = rt::lower(&{ let o111 = rt::get(&{ let o113 = v_understood.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_first = rt::k(K + 50).clone();
    if rt::truthy(&rt::method(&rt::g(n::G__PILL_MINI), "search", &[v_clean.clone()], &[])?) {
        v_first = rt::k(K + 51).clone();
    }
    return Ok(rt::add(&v_first, rt::k(K + 52))?);
}
static SIG__missed_pill: rt::Sig = rt::Sig { name: "_missed_pill", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Should I stay on this medicine - the answer, not the pharmacist hand-off.
///
/// Three shapes, because they are three different answers: a course with an end, a tablet taken to
/// stay well, and the general "it is not suiting me, can I stop". All three open with the same
/// sentence, because it is the one that matters: the decision is a pharmacist's or a GP's, and it
/// is a review, not a stop.
pub fn _keep_taking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o114 = rt::get(&{ let o116 = v_understood.clone(); if rt::truthy(&o116) { o116 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_ANTIBIOTIC), "search", &[v_clean.clone()], &[])?) || rt::contains(&v_clean, rt::k(K + 53 /* finish the course */))? || rt::contains(&v_clean, rt::k(K + 54 /* finish them */))?) {
        return Ok(rt::k(K + 55).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__KEEP_LONG), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__KEEP_ANY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 56).clone());
    }
    return Ok(rt::k(K + 57).clone());
}
static SIG__keep_taking: rt::Sig = rt::Sig { name: "_keep_taking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The dose in front of you first, the routine second.
///
/// "can i double up my tablets if i missed one" wants today's answer; "i keep forgetting to take my
/// tablets" wants the system that stops it happening again. One paragraph answered the first with a
/// Sunday pill organiser, which is the wrong sentence to open with.
pub fn _missed_medication(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_reply = V::Undef;
    v_clean = rt::lower(&{ let o117 = rt::get(&{ let o119 = v_understood.clone(); if rt::truthy(&o119) { o119 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o117) { o117 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__MED_CONFUSED), "search", &[v_clean.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G__MED_TABLET_MUDDLE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__MED_CONFUSED_NEW), "search", &[v_clean.clone()], &[])?)) {
            return Ok(rt::add(&rt::g(n::G__MED_BOX), &if rt::truthy(&rt::method(&rt::g(n::G__MED_THIRD_PERSON), "search", &[v_clean.clone()], &[])?) { rt::add(rt::k(K + 7 /*   */), &rt::g(n::G__MED_PATTERN))? } else { rt::k(K + 0 /*  */).clone() })?);
        }
        return Ok(rt::g(n::G__MED_CONFUSED_ANSWER));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MED_RAN_OUT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__MED_RAN_OUT_ANSWER));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MED_CRITICAL), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__MED_CRITICAL_ANSWER));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_REPEAT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MED_MISSED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::add(&rt::g(n::G__MED_ROUTINE), &if rt::truthy(&rt::method(&rt::g(n::G__MED_SUGAR), "search", &[v_clean.clone()], &[])?) { rt::add(rt::k(K + 7 /*   */), &rt::g(n::G__MED_SUGAR_LINE))? } else { rt::k(K + 0 /*  */).clone() })?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MED_ANTIBIOTIC), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__MED_ANTIBIOTIC_ANSWER));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_MISSED), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MED_SUGAR), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__MED_REPEAT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G__MED_INSULIN));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_TOO_MUCH), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__MED_MISSED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G__MED_TOOK_TWO));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_MISSED), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MED_DOUBLE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__MED_DOUBLE_ANSWER), rt::k(K + 7 /*   */))?, &rt::g(n::G__MED_BOX))?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__MED_MISSED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__MED_REPEAT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::add(rt::k(K + 58), &rt::g(n::G__MED_BOX))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MED_THIRD), "match", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__MED_BOX), rt::k(K + 7 /*   */))?, &rt::g(n::G__MED_PATTERN))?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__MED_REPEAT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_reply = rt::g(n::G__MED_ROUTINE);
    if rt::truthy(&rt::method(&rt::g(n::G__MED_SUGAR), "search", &[v_clean.clone()], &[])?) {
        let z120 = rt::add(rt::k(K + 7 /*   */), &rt::g(n::G__MED_SUGAR_LINE))?;
        rt::iadd(&mut v_reply, &z120)?;
    }
    return Ok(v_reply.clone());
}
static SIG__missed_medication: rt::Sig = rt::Sig { name: "_missed_medication", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// 200mg is the answer either way, but the first sentence has to name the right person.
pub fn _caffeine_while_expecting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_figure = V::Undef;
    v_clean = rt::lower(&{ let o121 = rt::get(&{ let o123 = v_understood.clone(); if rt::truthy(&o123) { o123 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_figure = rt::k(K + 59).clone();
    if { let mut r124 = false;
    'g124: for x125 in rt::iter(rt::k(K + 60))? {
    let v_word = x125;
    if rt::contains(&v_clean, &v_word)? { r124 = true; break 'g124; }
    }
r124 } {
        return Ok(rt::add(&rt::add(rt::k(K + 61), &v_figure)?, rt::k(K + 62))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 63 /* In pregnancy the advice is  */), &v_figure)?, rt::k(K + 64))?);
}
static SIG__caffeine_while_expecting: rt::Sig = rt::Sig { name: "_caffeine_while_expecting", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the last few user lines named someone under 18.
pub fn _child_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    'l130: for x126 in rt::iter(&rt::slice(&{ let o127 = rt::get(&{ let o129 = v_memory.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* turns */))?; if rt::truthy(&o127) { o127 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x126;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l130;
        }
        v_text = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o131 = rt::get(&v_turn, rt::k(K + 66 /* user */))?; if rt::truthy(&o131) { o131 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_text) {
            continue 'l130;
        }
        if ({ let mut r132 = false;
        'g132: for x133 in rt::iter(&rt::g(n::G__KID_WORDS))? {
        let v_word = x133;
        if rt::contains(&rt::split(&v_text)?, &v_word)? { r132 = true; break 'g132; }
        }
r132 } || rt::contains(&v_text, rt::k(K + 67 /* $ */))?) {
            return Ok(V::Bool(true));
        }
        if ({ let mut r134 = false;
        'g134: for x135 in rt::iter(&rt::g(n::G__TEEN_AGE_PHRASES))? {
        let v_phrase = x135;
        if rt::contains(&v_text, &v_phrase)? { r134 = true; break 'g134; }
        }
r134 } || rt::contains(&v_text, rt::k(K + 68 /* under 12 */))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__child_in_chat: rt::Sig = rt::Sig { name: "_child_in_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// 2 or 2.3, never 2.0: the rate a weekly count works out at, said the way a person says it.
pub fn _per_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_daily = a[0].clone();
    let mut v_whole = V::Undef;
    v_whole = rt::b(B::int, &[v_daily.clone()], &[])?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_daily, &v_whole)?], &[])?, &V::Float(0.05))? {
        return Ok(rt::rem(rt::k(K + 69 /* %d */), &v_whole)?);
    }
    return Ok(rt::method(&rt::method(&rt::rem(rt::k(K + 70 /* %.1f */), &v_daily)?, "rstrip", &[rt::k(K + 71 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 22 /* . */).clone()], &[])?);
}
static SIG__per_day: rt::Sig = rt::Sig { name: "_per_day", params: &["daily"], positional: 1, vararg: false, kwarg: false };

/// The adult limit, unless the line says the coffee has already bitten.
///
/// "coffee makes me anxious" is a symptom, not a sum: leading with the milligrams answers a
/// question nobody asked, so a symptom line starts with cutting back and the limit comes after.
/// A count is the other way round, but it has to be turned into a day first - sixteen coffees a
/// week is a bit over two a day and well inside the limit, so the rate decides, not the number.
pub fn _caffeine_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_heaviest = V::Undef;
    let mut v_found = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_period = V::Undef;
    let mut v_daily = V::Undef;
    let mut v__ = V::Undef;
    let mut v_milligram = V::Undef;
    let mut v_amount = V::Undef;
    v_clean = rt::lower(&{ let o136 = rt::get(&{ let o138 = v_understood.clone(); if rt::truthy(&o138) { o138 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } })?;
    if { let mut r139 = false;
    'g139: for x140 in rt::iter(&rt::g(n::G__CAFFEINE_SYMPTOM))? {
    let v_word = x140;
    if rt::contains(&v_clean, &v_word)? { r139 = true; break 'g139; }
    }
r139 } {
        return Ok(rt::k(K + 72).clone());
    }
    if (rt::truthy(&self::_child_in_chat(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G__PRONOUN_SUBJECT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73 /* \\bi\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 74 /* \\b\\d+\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__CAFFEINE_COUNT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G__KIDS_LINE));
    }
    v_heaviest = V::None;
    'l142: for x141 in rt::iter(&rt::method(&rt::g(n::G__CAFFEINE_COUNT), "finditer", &[v_clean.clone()], &[])?)? {
        v_found = x141;
        let p143_0 = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        let p143_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
        let p143_2 = { let o144 = rt::method(&v_found, "group", &[V::Int(3)], &[])?; if rt::truthy(&o144) { o144 } else { rt::k(K + 75 /* day */).clone() } };
        v_count = p143_0;
        v_unit = p143_1;
        v_period = p143_2;
        v_daily = if rt::eq_str(&v_period, "week") { rt::div(&v_count, &V::Float(7.0))? } else { rt::b(B::float, &[v_count.clone()], &[])? };
        if (rt::is_none(&v_heaviest) || rt::gt(&v_daily, &rt::index(&v_heaviest, &V::Int(0))?)?) {
            v_heaviest = V::tuple(vec![v_daily.clone(), v_count.clone(), v_unit.clone(), v_period.clone()]);
        }
    }
    if (rt::truthy(&v_heaviest) && rt::ge(&rt::index(&v_heaviest, &V::Int(0))?, &V::Int(5))?) {
        let w145 = v_heaviest.clone();
        let u145 = rt::unpack(&w145, 4)?;
        v__ = u145[0].clone();
        v_count = u145[1].clone();
        v_unit = u145[2].clone();
        v_period = u145[3].clone();
        return Ok(rt::rem(rt::k(K + 77), &V::tuple(vec![v_count.clone(), v_unit.clone(), v_period.clone()]))?);
    }
    v_milligram = rt::b(B::re_search, &[rt::k(K + 78 /* \\b(\\d{2,4})\\s*(?:mg|milligrams?)\\b */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_milligram) && { let mut r146 = false;
    'g146: for x147 in rt::iter(rt::k(K + 79))? {
    let v_word = x147;
    if rt::contains(&v_clean, &v_word)? { r146 = true; break 'g146; }
    }
r146 }) {
        v_amount = rt::b(B::int, &[rt::method(&v_milligram, "group", &[V::Int(1)], &[])?], &[])?;
        if rt::ge(&v_amount, &V::Int(400))? {
            return Ok(rt::rem(rt::k(K + 80), &v_amount)?);
        }
        return Ok(rt::rem(rt::k(K + 81), &v_amount)?);
    }
    if !{ let mut r148 = false;
    'g148: for x149 in rt::iter(rt::k(K + 82))? {
    let v_word = x149;
    if rt::contains(&v_clean, &v_word)? { r148 = true; break 'g148; }
    }
r148 } {
        if rt::truthy(&v_heaviest) {
            let w150 = v_heaviest.clone();
            let u150 = rt::unpack(&w150, 4)?;
            v__ = u150[0].clone();
            v_count = u150[1].clone();
            v_unit = u150[2].clone();
            v_period = u150[3].clone();
            return Ok(rt::rem(rt::k(K + 83), &V::tuple(vec![v_count.clone(), v_unit.clone(), v_period.clone(), self::_per_day(&[rt::index(&v_heaviest, &V::Int(0))?])?]))?);
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::k(K + 84).clone());
}
static SIG__caffeine_limit: rt::Sig = rt::Sig { name: "_caffeine_limit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The adult caffeine limit, with the figure for the drink the line actually named.
///
/// Tea is the one that needed it: "how much tea is too much" is the same question as "how much
/// coffee is too much", and the person asking it wants to know how many mugs, not how many cups
/// of coffee. A line that names two drinks, or none, keeps the coffee figure, which is what this
/// row answered before.
pub fn _the_limit_for_the_drink_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_herbal = V::Undef;
    let mut v_found = V::Undef;
    v_clean = rt::lower(&{ let o151 = rt::get(&{ let o153 = v_reading.clone(); if rt::truthy(&o153) { o153 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o151) { o151 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::meets(&rt::b(B::set, &[{ let o154 = rt::get(&{ let o156 = v_reading.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o154) { o154 } else { rt::k(K + 8).clone() } }], &[])?, &rt::g(n::G__LIMIT_ASKS))? {
        return Ok(V::None);
    }
    v_herbal = rt::index(&rt::b(B::dict, &[rt::g(n::G__CAFFEINE_DRINKS)], &[])?, rt::k(K + 85 /* herbal */))?;
    if { let mut r157 = false;
    'g157: for x158 in rt::iter(&v_herbal)? {
    let v_phrase = x158;
    if rt::contains(&v_clean, &v_phrase)? { r157 = true; break 'g157; }
    }
r157 } {
        return Ok(rt::add(&rt::index(&rt::g(n::G__CAFFEINE_LEAD), rt::k(K + 85 /* herbal */))?, rt::k(K + 22 /* . */))?);
    }
    v_found = V::list({ let mut l159: Vec<V> = Vec::new();
    for x160 in rt::iter(&rt::g(n::G__CAFFEINE_DRINKS))? {
    let u161 = rt::unpack(&x160, 2)?;
    let v_name = u161[0].clone();
    let v_phrases = u161[1].clone();
    if !(!rt::eq_str(&v_name, "herbal") && { let mut r162 = false;
    'g162: for x163 in rt::iter(&v_phrases)? {
    let v_phrase = x163;
    if rt::contains(&v_clean, &v_phrase)? { r162 = true; break 'g162; }
    }
r162 }) { continue; }
    l159.push(v_name.clone());
    }
l159 });
    if (rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) && rt::contains(&rt::g(n::G__CAFFEINE_LEAD), &rt::index(&v_found, &V::Int(0))?)?) {
        return Ok(rt::add(&rt::index(&rt::g(n::G__CAFFEINE_LEAD), &rt::index(&v_found, &V::Int(0))?)?, &rt::g(n::G__CAFFEINE_TAIL))?);
    }
    if (rt::contains(&v_found, rt::k(K + 86 /* tea */))? && rt::contains(&v_found, rt::k(K + 87 /* coffee */))?) {
        return Ok(rt::add(&rt::index(&rt::g(n::G__CAFFEINE_LEAD), rt::k(K + 87 /* coffee */))?, &rt::g(n::G__CAFFEINE_TAIL))?);
    }
    return Ok(rt::add(&rt::index(&rt::g(n::G__CAFFEINE_LEAD), rt::k(K + 87 /* coffee */))?, &rt::g(n::G__CAFFEINE_TAIL))?);
}
static SIG__the_limit_for_the_drink_named: rt::Sig = rt::Sig { name: "_the_limit_for_the_drink_named", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The cold entry's reply, with the stopping question answered honestly and the rest treated.
pub fn _cold_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l164: Vec<V> = Vec::new();
    for x165 in { let mut l166: Vec<V> = Vec::new();
    for x167 in rt::iter(rt::k(K + 88))? {
    let v_key = x167;
    l166.push(rt::get(&{ let o169 = v_understood.clone(); if rt::truthy(&o169) { o169 } else { V::dict(rt::Dict::default()) } }, &v_key)?);
    }
l166 }.into_iter() {
    let v_value = x165;
    if !rt::isa(&v_value, &[B::str]) { continue; }
    l164.push(rt::str(&v_value));
    }
l164 })?)?;
    if { let mut r170 = false;
    'g170: for x171 in rt::iter(&rt::g(n::G__COLD_NAMED))? {
    let v_word = x171;
    if rt::contains(&v_said, &v_word)? { r170 = true; break 'g170; }
    }
r170 } {
        return Ok(rt::g(n::G__COLD_HELP));
    }
    if { let mut r172 = false;
    'g172: for x173 in rt::iter(&rt::g(n::G__COLD_PREVENT))? {
    let v_word = x173;
    if rt::contains(&v_said, &v_word)? { r172 = true; break 'g172; }
    }
r172 } {
        return Ok(rt::g(n::G__COLD_STOP));
    }
    return Ok(rt::g(n::G__COLD_HELP));
}
static SIG__cold_help: rt::Sig = rt::Sig { name: "_cold_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many days the line says the headache has gone on, or None if it says no length.
pub fn _headache_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_best = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_count = V::Undef;
    let mut v_back = V::Undef;
    let mut v_before = V::Undef;
    let mut v_days = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?;
    'l175: for x174 in rt::iter(&rt::g(n::G__EVERY_DAY))? {
        v_phrase = x174;
        if rt::contains(&v_said, &v_phrase)? {
            return Ok(V::Int(3));
        }
    }
    v_best = V::None;
    'l177: for x176 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w178 = x176;
        let u178 = rt::unpack(&w178, 2)?;
        v_at = u178[0].clone();
        v_word = u178[1].clone();
        v_unit = rt::get(&rt::g(n::G__UNIT_DAYS), &v_word)?;
        if rt::is_none(&v_unit) {
            continue 'l177;
        }
        v_count = V::None;
        'l180: for x179 in rt::iter(rt::k(K + 89))? {
            v_back = x179;
            if rt::lt(&rt::sub(&v_at, &v_back)?, &V::Int(0))? {
                break 'l180;
            }
            v_before = rt::index(&v_words, &rt::sub(&v_at, &v_back)?)?;
            if rt::truthy(&rt::method(&v_before, "isdigit", &[], &[])?) {
                v_count = rt::b(B::int, &[v_before.clone()], &[])?;
                break 'l180;
            }
            if rt::contains(rt::k(K + 90), &v_before)? {
                v_count = V::Int(1);
                break 'l180;
            }
            if rt::contains(&rt::g(n::G__NUMBER_WORDS), &v_before)? {
                v_count = rt::index(&rt::g(n::G__NUMBER_WORDS), &v_before)?;
                break 'l180;
            }
            if !rt::contains(rt::k(K + 91), &v_before)? {
                break 'l180;
            }
        }
        if rt::is_none(&v_count) {
            if (rt::contains(rt::k(K + 92), &v_word)? && { let mut r181 = false;
            'g181: for x182 in rt::iter(rt::k(K + 93))? {
            let v_one = x182;
            if rt::contains(&v_said, &v_one)? { r181 = true; break 'g181; }
            }
r181 }) {
                v_count = V::Int(7);
            } else {
                if rt::contains(rt::k(K + 94), &v_word)? {
                    v_count = if rt::contains(&v_said, rt::k(K + 95 /* all day */))? { V::Int(1) } else { V::None };
                }
            }
        }
        if rt::is_none(&v_count) {
            continue 'l177;
        }
        v_days = rt::mul(&v_count, &v_unit)?;
        v_best = if rt::is_none(&v_best) { v_days.clone() } else { rt::b(B::max, &[v_best.clone(), v_days.clone()], &[])? };
    }
    if !rt::is_none(&v_best) {
        return Ok(v_best.clone());
    }
    'l184: for x183 in rt::iter(&rt::g(n::G__BARE_LENGTHS))? {
        v_phrase = x183;
        if rt::contains(&v_said, &v_phrase)? {
            return Ok(V::Int(3));
        }
    }
    return Ok(V::None);
}
static SIG__headache_days: rt::Sig = rt::Sig { name: "_headache_days", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The GP line for a headache of three days or more, and nothing for a shorter one.
pub fn _headache_days_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_days = V::Undef;
    v_words = { let o185 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o185) { o185 } else { V::list(vec![]) } };
    v_days = self::_headache_days(&[v_words.clone()])?;
    if (rt::is_none(&v_days) || rt::lt(&v_days, &V::Int(3))?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_HEADACHE_DAYS));
}
static SIG__headache_days_reply: rt::Sig = rt::Sig { name: "_headache_days_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The ordinary-headache answer, or the no-tablet one when the line rules tablets out.
///
/// "i cant take ibuprofen, what can i do for a headache" was told to take ibuprofen: the line
/// has already said it cannot. The reading that splits "cant" into "can not" also walks past a
/// one-word avoid entry, so the answer is chosen here rather than by the avoid list.
pub fn _headache_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o186 = rt::get(&{ let o188 = v_understood.clone(); if rt::truthy(&o188) { o188 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o186) { o186 } else { rt::k(K + 0 /*  */).clone() } })?;
    if { let mut r189 = false;
    'g189: for x190 in rt::iter(&rt::g(n::G_NO_DRUGS))? {
    let v_phrase = x190;
    if rt::contains(&v_text, &v_phrase)? { r189 = true; break 'g189; }
    }
r189 } {
        return Ok(rt::g(n::G_HEADACHE_NO_DRUGS));
    }
    return Ok(rt::g(n::G__HEADACHE_AFTERNOON));
}
static SIG__headache_reply: rt::Sig = rt::Sig { name: "_headache_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The heavy-period answer when the line is about how much, not how much it hurts.
///
/// Both are the same subject, so both live in one entry: a second entry on "period" would have
/// halved the word's rarity for both and dropped "why is my period late" under the bar.
pub fn _period_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    v_words = rt::b(B::set, &[{ let o191 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o191) { o191 } else { rt::k(K + 8).clone() } }], &[])?;
    v_clean = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&{ let o192 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o192) { o192 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 7 /*   */))?;
    if { let mut r193 = false;
    'g193: for x194 in rt::iter(&rt::g(n::G_NOT_THIS_PERSONS_PERIOD))? {
    let v_word = x194;
    if (rt::contains(&v_words, &v_word)? || rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)?) { r193 = true; break 'g193; }
    }
r193 } {
        return Ok(V::None);
    }
    if (!{ let mut r195 = false;
    'g195: for x196 in rt::iter(&rt::g(n::G__HEAVY_PERIOD_WORDS))? {
    let v_word = x196;
    if (rt::contains(&v_words, &v_word)? || rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)?) { r195 = true; break 'g195; }
    }
r195 } && { let mut r197 = false;
    'g197: for x198 in rt::iter(&rt::g(n::G__PERIOD_CHANGE_WORDS))? {
    let v_word = x198;
    if (rt::contains(&v_words, &v_word)? || rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)?) { r197 = true; break 'g197; }
    }
r197 }) {
        return Ok(rt::g(n::G_PERIOD_CHANGE_REPLY));
    }
    if !{ let mut r199 = false;
    'g199: for x200 in rt::iter(&rt::g(n::G__HEAVY_PERIOD_WORDS))? {
    let v_word = x200;
    if (rt::contains(&v_words, &v_word)? || rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)?) { r199 = true; break 'g199; }
    }
r199 } {
        return Ok(rt::k(K + 96).clone());
    }
    return Ok(rt::k(K + 97).clone());
}
static SIG__period_answer: rt::Sig = rt::Sig { name: "_period_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot has already said an answer that starts like this.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_opening = a[1].clone();
    let mut v_turn = V::Undef;
    'l205: for x201 in rt::iter(&{ let o202 = rt::get(&{ let o204 = v_memory.clone(); if rt::truthy(&o204) { o204 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* turns */))?; if rt::truthy(&o202) { o202 } else { rt::k(K + 8).clone() } })? {
        v_turn = x201;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::str(&{ let o206 = rt::get(&v_turn, rt::k(K + 98 /* bot */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 0 /*  */).clone() } }), "startswith", &[v_opening.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "opening"], positional: 2, vararg: false, kwarg: false };

/// The remedy for a grown-up, and the reassurance a parent is asking for.
pub fn _hiccups_remedy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o207 = rt::get(&{ let o209 = v_understood.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 8).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__BABY_WORDS)], &[])?)? {
        if (rt::truthy(&self::_said_before(&[v_memory.clone(), rt::slice(&rt::g(n::G_HICCUPS_BABY), &V::None, &V::Int(24), &V::None)?])?) || rt::truthy(&self::_said_before(&[v_memory.clone(), rt::slice(&rt::g(n::G_HICCUPS_BABY_AGAIN), &V::None, &V::Int(24), &V::None)?])?)) {
            return Ok(rt::g(n::G_HICCUPS_BABY_AGAIN));
        }
        return Ok(rt::g(n::G_HICCUPS_BABY));
    }
    return Ok(rt::k(K + 99).clone());
}
static SIG__hiccups_remedy: rt::Sig = rt::Sig { name: "_hiccups_remedy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The count for the place the line names, then the others.
///
/// "How many steps in a flight of stairs" was answered with Pisa first, so the one number the
/// person could use came after two towers they had not asked about; a flight, a floor and a
/// tower each lead now.
pub fn _steps_up_a_building(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o210 = rt::get(&{ let o212 = v_understood.clone(); if rt::truthy(&o212) { o212 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::contains(&v_said, rt::k(K + 100 /* pisa */))? || rt::contains(&v_said, rt::k(K + 101 /* leaning tower */))?) {
        let p213_0 = rt::g(n::G_STEPS_PISA);
        let p213_1 = V::list(vec![rt::g(n::G_STEPS_EMPIRE), rt::g(n::G_STEPS_PAULS), rt::g(n::G_STEPS_FLIGHT)]);
        v_lead = p213_0;
        v_rest = p213_1;
    } else {
        if rt::contains(&v_said, rt::k(K + 102 /* empire */))? {
            let p214_0 = rt::g(n::G_STEPS_EMPIRE);
            let p214_1 = V::list(vec![rt::g(n::G_STEPS_PISA), rt::g(n::G_STEPS_PAULS), rt::g(n::G_STEPS_FLIGHT)]);
            v_lead = p214_0;
            v_rest = p214_1;
        } else {
            if (rt::contains(&v_said, rt::k(K + 103 /* paul */))? || rt::contains(&v_said, rt::k(K + 104 /* dome */))? || rt::contains(&v_said, rt::k(K + 105 /* cathedral */))?) {
                let p215_0 = rt::g(n::G_STEPS_PAULS);
                let p215_1 = V::list(vec![rt::g(n::G_STEPS_PISA), rt::g(n::G_STEPS_EMPIRE), rt::g(n::G_STEPS_FLIGHT)]);
                v_lead = p215_0;
                v_rest = p215_1;
            } else {
                if { let mut r216 = false;
                'g216: for x217 in rt::iter(rt::k(K + 106))? {
                let v_word = x217;
                if rt::contains(&v_said, &v_word)? { r216 = true; break 'g216; }
                }
r216 } {
                    let p218_0 = rt::g(n::G_STEPS_FLIGHT);
                    let p218_1 = V::list(vec![rt::g(n::G_STEPS_PISA), rt::g(n::G_STEPS_EMPIRE), rt::g(n::G_STEPS_PAULS)]);
                    v_lead = p218_0;
                    v_rest = p218_1;
                } else {
                    let p219_0 = rt::g(n::G_STEPS_PISA);
                    let p219_1 = V::list(vec![rt::g(n::G_STEPS_EMPIRE), rt::g(n::G_STEPS_PAULS), rt::g(n::G_STEPS_FLIGHT)]);
                    v_lead = p219_0;
                    v_rest = p219_1;
                }
            }
        }
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[rt::add(&rt::add(&V::list(vec![v_lead.clone()]), &v_rest)?, &V::list(vec![rt::g(n::G_STEPS_TAIL)]))?], &[])?);
}
static SIG__steps_up_a_building: rt::Sig = rt::Sig { name: "_steps_up_a_building", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The conversion, said as the question it is or as the report it is.
///
/// "walked 12000 steps" is somebody telling you about their day, and the paragraph on stride
/// length answers a question they did not ask; the same numbers said back in miles is what a
/// friend says. Nothing here decides whether the row answers - the key and the avoid list do -
/// so this only picks the wording once it does.
pub fn _steps_in_a_distance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_count = V::Undef;
    let mut v_miles = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o220 = rt::get(&{ let o222 = v_understood.clone(); if rt::truthy(&o222) { o222 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_found = rt::method(&rt::g(n::G_STEPS_COUNT), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_found) && { let mut r223 = false;
    'g223: for x224 in rt::iter(&rt::g(n::G_STEPS_REPORT_WORDS))? {
    let v_word = x224;
    if rt::contains(&v_said, &v_word)? { r223 = true; break 'g223; }
    }
r223 }) {
        v_count = rt::b(B::int, &[rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
        if { let c225_0 = V::Int(1000); let c225_1 = v_count.clone(); rt::le(&c225_0, &c225_1)? && { let c225_2 = V::Int(100000); rt::le(&c225_1, &c225_2)? } } {
            v_miles = rt::b(B::round, &[rt::div(&v_count, &V::Float(2000.0))?, V::Int(1)], &[])?;
            if rt::truthy(&rt::method(&rt::b(B::float, &[v_miles.clone()], &[])?, "is_integer", &[], &[])?) {
                v_miles = rt::b(B::int, &[v_miles.clone()], &[])?;
            }
            return Ok(rt::method(rt::k(K + 108), "format", &[v_miles.clone(), v_count.clone()], &[])?);
        }
    }
    return Ok(rt::g(n::G_STEPS_A_MILE));
}
static SIG__steps_in_a_distance: rt::Sig = rt::Sig { name: "_steps_in_a_distance", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The food the line blames, said back in its own words, or "" when it names none.
pub fn _heartburn_blames(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    'l227: for x226 in rt::iter(&V::tuple(vec![rt::g(n::G__HEARTBURN_REPORT_BEFORE), rt::g(n::G__HEARTBURN_REPORT_AFTER)]))? {
        v_pattern = x226;
        v_found = rt::method(&v_pattern, "search", &[{ let o228 = v_said.clone(); if rt::truthy(&o228) { o228 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l227;
        }
        v_words = V::list({ let mut l229: Vec<V> = Vec::new();
        for x230 in rt::iter(&rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)? {
        let v_w = x230;
        if !(rt::truthy(&rt::method(&v_w, "strip", &[rt::k(K + 29 /* ' */).clone()], &[])?) && !rt::contains(&rt::g(n::G__HEARTBURN_NOT_A_FOOD), &v_w)?) { continue; }
        l229.push(v_w.clone());
        }
l229 });
        if !rt::truthy(&v_words) {
            continue 'l227;
        }
        v_phrase = rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_words, &V::Int(-3), &V::None, &V::None)?], &[])?;
        return Ok(if rt::truthy(&crate::knowledge::lookup::names_a_thing(&[v_phrase.clone()])?) { v_phrase.clone() } else { rt::k(K + 0 /*  */).clone() });
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__heartburn_blames: rt::Sig = rt::Sig { name: "_heartburn_blames", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The heartburn entry's reply: name the food the line blames, then the advice that is the same.
pub fn _heartburn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_label = V::Undef;
    let mut v_blamed = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l231: Vec<V> = Vec::new();
    for x232 in { let mut l233: Vec<V> = Vec::new();
    for x234 in rt::iter(rt::k(K + 88))? {
    let v_key = x234;
    l233.push(rt::get(&{ let o236 = v_understood.clone(); if rt::truthy(&o236) { o236 } else { V::dict(rt::Dict::default()) } }, &v_key)?);
    }
l233 }.into_iter() {
    let v_value = x232;
    if !rt::isa(&v_value, &[B::str]) { continue; }
    l231.push(rt::str(&v_value));
    }
l231 })?)?;
    if rt::truthy(&self::_any_hit(&[V::list({ let mut l237: Vec<V> = Vec::new();
    for x238 in rt::iter(&rt::g(n::G__HEARTBURN_PREGNANT_WORDS))? {
    let v_word = x238;
    l237.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l237 }), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_PREGNANT));
    }
    if (rt::truthy(&self::_any_hit(&[V::list({ let mut l239: Vec<V> = Vec::new();
    for x240 in rt::iter(&rt::g(n::G__HEARTBURN_NOT_WORKING_WORDS))? {
    let v_word = x240;
    l239.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l239 }), v_said.clone()])?) && rt::truthy(&self::_any_hit(&[V::list({ let mut l241: Vec<V> = Vec::new();
    for x242 in rt::iter(&rt::add(&rt::g(n::G__HEARTBURN_TABLETS_WORDS), &rt::g(n::G__HEARTBURN_TREATMENT_WORDS))?)? {
    let v_word = x242;
    l241.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l241 }), v_said.clone()])?)) {
        return Ok(rt::g(n::G__HEARTBURN_TABLETS_NOT_WORKING));
    }
    if rt::truthy(&self::_any_hit(&[V::list({ let mut l243: Vec<V> = Vec::new();
    for x244 in rt::iter(&rt::g(n::G__HEARTBURN_PILL_WORDS))? {
    let v_word = x244;
    l243.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l243 }), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_PILLS));
    }
    if rt::truthy(&self::_any_hit(&[V::list({ let mut l245: Vec<V> = Vec::new();
    for x246 in rt::iter(&rt::g(n::G__HEARTBURN_TABLETS_WORDS))? {
    let v_word = x246;
    l245.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l245 }), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_PILLS));
    }
    if rt::truthy(&self::_any_hit(&[V::list({ let mut l247: Vec<V> = Vec::new();
    for x248 in rt::iter(&rt::g(n::G__HEARTBURN_TREATMENT_WORDS))? {
    let v_word = x248;
    l247.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l247 }), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_ANSWER));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 109 /* \\btea\\b */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 110 /* \\b(mint|peppermint|spearmint) tea\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G__HEARTBURN_TEA));
    }
    'l250: for x249 in rt::iter(&rt::g(n::G__HEARTBURN_TRIGGERS))? {
        let w251 = x249;
        let u251 = rt::unpack(&w251, 2)?;
        v_words = u251[0].clone();
        v_label = u251[1].clone();
        if rt::truthy(&self::_any_hit(&[V::list({ let mut l252: Vec<V> = Vec::new();
        for x253 in rt::iter(&v_words)? {
        let v_word = x253;
        l252.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
        }
l252 }), v_said.clone()])?) {
            return Ok(v_label.clone());
        }
    }
    if rt::truthy(&self::_any_hit(&[V::list({ let mut l254: Vec<V> = Vec::new();
    for x255 in rt::iter(&rt::g(n::G__HEARTBURN_EAT_WORDS))? {
    let v_word = x255;
    l254.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l254 }), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_EAT));
    }
    v_blamed = self::_heartburn_blames(&[v_said.clone()])?;
    if (rt::truthy(&self::_any_hit(&[V::list({ let mut l256: Vec<V> = Vec::new();
    for x257 in rt::iter(rt::k(K + 111))? {
    let v_word = x257;
    l256.push(rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?);
    }
l256 }), v_said.clone()])?) && !rt::truthy(&v_blamed)) {
        return Ok(rt::g(n::G__HEARTBURN_WHICH));
    }
    if rt::truthy(&self::_any_hit(&[V::list(vec![rt::k(K + 112 /* \\bwhy\\b */).clone(), rt::k(K + 113 /* \\bwhat causes\\b */).clone()]), v_said.clone()])?) {
        return Ok(rt::g(n::G__HEARTBURN_WHY));
    }
    if rt::truthy(&v_blamed) {
        return Ok(rt::method(&rt::g(n::G__HEARTBURN_BLAMED), "format", &[v_blamed.clone()], &[])?);
    }
    return Ok(rt::g(n::G__HEARTBURN_ANSWER));
}
static SIG__heartburn: rt::Sig = rt::Sig { name: "_heartburn", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The freezing point, or why ice slips, told from the side the line asked.
///
/// "Why is ice slippery" is the same fact seen from the other side: the first sentence has
/// to be the thin film under the skate, not the temperature, or the card answers a question
/// nobody asked. Both readings keep the number, because people want it either way.
pub fn _freezing_point(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o261 = rt::get(&{ let o263 = v_understood.clone(); if rt::truthy(&o263) { o263 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o261) { o261 } else { { let o258 = rt::get(&{ let o260 = v_understood.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o258) { o258 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 114 /* slippery|slippy|slips? |slip on|skate|skating|glide */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 115).clone());
    }
    return Ok(rt::g(n::G_WATER_FREEZES));
}
static SIG__freezing_point: rt::Sig = rt::Sig { name: "_freezing_point", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The step count a line names, or the round figure people mean when they name none.
pub fn _step_count_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_default = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_count = V::Undef;
    v_found = rt::method(&rt::g(n::G_STEPS_COUNT), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_count = rt::b(B::int, &[rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
        if { let c264_0 = V::Int(200); let c264_1 = v_count.clone(); rt::le(&c264_0, &c264_1)? && { let c264_2 = V::Int(100000); rt::le(&c264_1, &c264_2)? } } {
            return Ok(rt::b(B::float, &[v_count.clone()], &[])?);
        }
    }
    return Ok(rt::b(B::float, &[v_default.clone()], &[])?);
}
static SIG__step_count_said: rt::Sig = rt::Sig { name: "_step_count_said", params: &["said", "default"], positional: 2, vararg: false, kwarg: false };

/// The steps in the distance a line names, on the same 2,000-to-a-mile figure as above.
pub fn _steps_from_a_distance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_count = V::Undef;
    let mut v_many = V::Undef;
    'l266: for x265 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 116 /* mile */).clone(), rt::g(n::G_STEPS_PER_MILE)]), V::tuple(vec![rt::k(K + 117 /* miles */).clone(), rt::g(n::G_STEPS_PER_MILE)]), V::tuple(vec![rt::k(K + 118 /* km */).clone(), rt::g(n::G_STEPS_PER_KM)]), V::tuple(vec![rt::k(K + 119 /* kms */).clone(), rt::g(n::G_STEPS_PER_KM)]), V::tuple(vec![rt::k(K + 120 /* kilometre */).clone(), rt::g(n::G_STEPS_PER_KM)]), V::tuple(vec![rt::k(K + 121 /* kilometres */).clone(), rt::g(n::G_STEPS_PER_KM)]), V::tuple(vec![rt::k(K + 122 /* kilometer */).clone(), rt::g(n::G_STEPS_PER_KM)]), V::tuple(vec![rt::k(K + 123 /* kilometers */).clone(), rt::g(n::G_STEPS_PER_KM)])]))? {
        let w267 = x265;
        let u267 = rt::unpack(&w267, 2)?;
        v_word = u267[0].clone();
        v_steps = u267[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 30 /* \\b */), &v_word)?, rt::k(K + 30 /* \\b */))?, v_said.clone()], &[])?) {
            v_count = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 124 /* (\\d+(?:\\.\\d+)?)\\s* */), &v_word)?, rt::k(K + 30 /* \\b */))?, v_said.clone()], &[])?;
            v_many = if rt::truthy(&v_count) { rt::b(B::float, &[rt::method(&v_count, "group", &[V::Int(1)], &[])?], &[])? } else { V::Float(1.0) };
            return Ok(rt::mul(&v_many, &v_steps)?);
        }
    }
    return Ok(V::None);
}
static SIG__steps_from_a_distance: rt::Sig = rt::Sig { name: "_steps_from_a_distance", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The steps in the length of walking a line names, on the 6,250-to-an-hour figure.
///
/// A calorie question can say its length instead of its count ("how many calories does an hour
/// of walking burn"), and then there is no count in the line to convert: the hour is the count.
pub fn _steps_from_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_minutes = V::Undef;
    let mut v_found = V::Undef;
    v_minutes = V::None;
    v_found = rt::b(B::re_search, &[rt::k(K + 125 /* \\b(\\d+(?:\\.\\d+)?)\\s*(?:hours?|hrs?)\\b */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_minutes = rt::mul(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &V::Float(60.0))?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 126 /* \\b(?:an|one|a single)\\s+hour\\b */).clone(), v_said.clone()], &[])?) {
            v_minutes = V::Float(60.0);
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 127 /* \\bhalf an hour\\b */).clone(), v_said.clone()], &[])?) {
                v_minutes = V::Float(30.0);
            } else {
                v_found = rt::b(B::re_search, &[rt::k(K + 128 /* \\b(\\d+)\\s*(?:minutes|minute|mins|min)\\b */).clone(), v_said.clone()], &[])?;
                if rt::truthy(&v_found) {
                    v_minutes = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
                }
            }
        }
    }
    return Ok(if rt::truthy(&v_minutes) { rt::div(&rt::mul(&V::Float(6250.0), &v_minutes)?, &V::Float(60.0))? } else { V::None });
}
static SIG__steps_from_a_time: rt::Sig = rt::Sig { name: "_steps_from_a_time", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// What a step count burns: about 0.04 to 0.05 of a calorie a step for most adults.
pub fn _steps_calories(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o268 = rt::get(&{ let o270 = v_understood.clone(); if rt::truthy(&o270) { o270 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o268) { o268 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_steps = self::_steps_from_a_distance(&[v_said.clone()])?;
    if rt::is_none(&v_steps) {
        v_steps = self::_steps_from_a_time(&[v_said.clone()])?;
    }
    if rt::is_none(&v_steps) {
        v_steps = self::_step_count_said(&[v_said.clone(), V::Int(10000)])?;
    }
    v_low = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::mul(&v_steps, &V::Float(0.04))?, &V::Float(10.0))?], &[])?], &[])?, &V::Int(10))?;
    v_high = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::mul(&v_steps, &V::Float(0.05))?, &V::Float(10.0))?], &[])?], &[])?, &V::Int(10))?;
    return Ok(rt::method(rt::k(K + 129), "format", &[v_low.clone(), v_high.clone(), self::_said_steps(&[v_steps.clone()])?], &[])?);
}
static SIG__steps_calories: rt::Sig = rt::Sig { name: "_steps_calories", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "an hour", "half an hour", "2 hours", "45 minutes": the length as a person says it.
pub fn _duration_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_hours = V::Undef;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_minutes, &V::Int(60))?], &[])?, &V::Float(0.5))? {
        return Ok(rt::k(K + 130 /* an hour */).clone());
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_minutes, &V::Int(30))?], &[])?, &V::Float(0.5))? {
        return Ok(rt::k(K + 131 /* half an hour */).clone());
    }
    if rt::lt(&rt::b(B::abs, &[rt::rem(&v_minutes, &V::Int(60))?], &[])?, &V::Float(0.5))? {
        v_hours = rt::b(B::int, &[rt::floor_div(&v_minutes, &V::Int(60))?], &[])?;
        return Ok(rt::rem(rt::k(K + 132 /* %d hour%s */), &V::tuple(vec![v_hours.clone(), if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 133 /* s */).clone() }]))?);
    }
    return Ok(rt::rem(rt::k(K + 134 /* %d minutes */), &rt::b(B::int, &[rt::b(B::round, &[v_minutes.clone()], &[])?], &[])?)?);
}
static SIG__duration_phrase: rt::Sig = rt::Sig { name: "_duration_phrase", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

pub fn _round_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_step = V::Undef;
    'l272: for x271 in rt::iter(rt::k(K + 135))? {
        v_step = x271;
        if rt::ge(&v_value, &rt::mul(&v_step, &V::Int(4))?)? {
            return Ok(rt::b(B::int, &[rt::mul(&rt::b(B::round, &[rt::div(&v_value, &v_step)?], &[])?, &v_step)?], &[])?);
        }
    }
    return Ok(rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?);
}
static SIG__round_steps: rt::Sig = rt::Sig { name: "_round_steps", params: &["value"], positional: 1, vararg: false, kwarg: false };

pub fn _said_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::method(rt::k(K + 136 /* {:,} */), "format", &[self::_round_steps(&[v_value.clone()])?], &[])?);
}
static SIG__said_steps: rt::Sig = rt::Sig { name: "_said_steps", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// How many steps a length of walking gets you: 1,250 steps a kilometre at about 5km/h.
pub fn _steps_in_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_found = V::Undef;
    let mut v_brisk = V::Undef;
    let mut v_ordinary = V::Undef;
    let mut v_quick = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o273 = rt::get(&{ let o275 = v_understood.clone(); if rt::truthy(&o275) { o275 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o273) { o273 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_minutes = V::None;
    v_found = rt::b(B::re_search, &[rt::k(K + 125 /* \\b(\\d+(?:\\.\\d+)?)\\s*(?:hours?|hrs?)\\b */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_minutes = rt::mul(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &V::Float(60.0))?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 127 /* \\bhalf an hour\\b */).clone(), v_said.clone()], &[])?) {
            v_minutes = V::Float(30.0);
        } else {
            v_found = rt::b(B::re_search, &[rt::k(K + 128 /* \\b(\\d+)\\s*(?:minutes|minute|mins|min)\\b */).clone(), v_said.clone()], &[])?;
            if rt::truthy(&v_found) {
                v_minutes = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
            }
        }
    }
    v_brisk = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 137 /* \\b(brisk|fast|quick|power|uphill|hilly)\\b */).clone(), v_said.clone()], &[])?));
    v_ordinary = rt::div(&rt::mul(&V::Float(6250.0), &if rt::truthy(&v_minutes) { v_minutes.clone() } else { V::Float(60.0) })?, &V::Float(60.0))?;
    v_quick = rt::div(&rt::mul(&V::Float(7500.0), &if rt::truthy(&v_minutes) { v_minutes.clone() } else { V::Float(60.0) })?, &V::Float(60.0))?;
    if rt::truthy(&v_minutes) {
        return Ok(rt::rem(rt::k(K + 138), &V::tuple(vec![self::_said_steps(&[v_ordinary.clone()])?, self::_duration_phrase(&[v_minutes.clone()])?, self::_said_steps(&[v_quick.clone()])?]))?);
    }
    if rt::truthy(&v_brisk) {
        return Ok(rt::rem(rt::k(K + 139), &V::tuple(vec![self::_said_steps(&[V::Float(7500.0)])?, self::_said_steps(&[V::Float(6250.0)])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 140), &V::tuple(vec![self::_said_steps(&[V::Float(6250.0)])?, self::_said_steps(&[V::Float(7500.0)])?]))?);
}
static SIG__steps_in_a_time: rt::Sig = rt::Sig { name: "_steps_in_a_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Why a word or a sentence goes missing: the blank in the middle, or memory in general.
///
/// "i keep forgetting what i was saying" is the sentence that vanishes halfway through, which is
/// tiredness and distraction rather than the fading of a memory, and it wants what to do about
/// it rather than how memory works. The word that will not come is the same kind of question
/// with its own answer, so the row reads which one the line describes.
pub fn _forgetting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o278 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o278) { o278 } else { { let o277 = rt::get(&v_reading, rt::k(K + 1 /* plain */))?; if rt::truthy(&o277) { o277 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 141).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 142).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 143).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 144).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 145).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 146).clone());
    }
    return Ok(rt::k(K + 147).clone());
}
static SIG__forgetting: rt::Sig = rt::Sig { name: "_forgetting", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about the itch or the picking, not about what a scab is.
///
/// `why does a scab itch` scored the same against the definition row and the itch row, and the
/// definition came first, so the person got "a scab is a plug of dried blood" to a question
/// about the itch. The definition row stands aside instead of relying on the tie.
pub fn _asks_about_itching(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 9 /* words */))? } else { V::None };
    v_text = if rt::isa(&v_words, &[B::list]) { rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])? } else { rt::str(&{ let o279 = v_understood.clone(); if rt::truthy(&o279) { o279 } else { rt::k(K + 0 /*  */).clone() } }) };
    return Ok(V::Bool({ let mut r280 = false;
    'g280: for x281 in rt::iter(rt::k(K + 148))? {
    let v_word = x281;
    if rt::contains(&rt::split(&v_text)?, &v_word)? { r280 = true; break 'g280; }
    }
r280 }));
}
static SIG__asks_about_itching: rt::Sig = rt::Sig { name: "_asks_about_itching", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The `guard` the definition row uses: True when the line is not about the itch.
pub fn _not_about_itching(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_asks_about_itching(&[v_understood.clone()])?)));
}
static SIG__not_about_itching: rt::Sig = rt::Sig { name: "_not_about_itching", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A factor of 12 is arithmetic; a factor 50 is a sunscreen. Only the sun makes it this row's.
///
/// `factor` had to come out of this row's `avoid` for "should i use factor 50" to answer at all,
/// and with it in the key a bare "what factor is 15 and 20" came here instead of the maths card:
/// the sun words are what tell the two apart.
pub fn _a_factor_question_without_the_sun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_numbers = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::str(&{ let o282 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o282) { o282 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::contains(&v_text, rt::k(K + 149 /* factor */))? {
        return Ok(V::Bool(true));
    }
    if { let mut r283 = false;
    'g283: for x284 in rt::iter(rt::k(K + 150))? {
    let v_word = x284;
    if rt::contains(&v_text, &v_word)? { r283 = true; break 'g283; }
    }
r283 } {
        return Ok(V::Bool(true));
    }
    v_words = rt::split(&rt::method(&rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 151 /* ? */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 22 /* . */).clone(), rt::k(K + 7 /*   */).clone()], &[])?)?;
    v_numbers = V::list({ let mut l285: Vec<V> = Vec::new();
    for x286 in rt::iter(&v_words)? {
    let v_word = x286;
    if !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { continue; }
    l285.push(v_word.clone());
    }
l285 });
    if (rt::gt(&V::int(rt::len(&v_numbers)?), &V::Int(1))? || (rt::contains(&v_words, rt::k(K + 152 /* of */))? && rt::truthy(&v_numbers))) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_numbers) && (rt::contains(&v_words, rt::k(K + 153 /* divisible */))? || rt::contains(&v_words, rt::k(K + 154 /* have */))? || rt::contains(&v_words, rt::k(K + 155 /* has */))?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r287 = false;
    'g287: for x288 in rt::iter(&v_numbers)? {
    let v_number = x288;
    if !rt::contains(&rt::g(n::G__SUN_FACTORS), &v_number)? { r287 = true; break 'g287; }
    }
r287 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r289 = false;
    'g289: for x290 in rt::iter(rt::k(K + 156))? {
    let v_word = x290;
    if rt::contains(&v_text, &v_word)? { r289 = true; break 'g289; }
    }
r289 }));
}
static SIG__a_factor_question_without_the_sun: rt::Sig = rt::Sig { name: "_a_factor_question_without_the_sun", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A burn is this row's only when the sun is what burnt it.
///
/// The bare verbs had to be in the key for "my face burns in the sun" to score at all, because a
/// key of phrases alone never reaches the two-word rule. The cost of that is every other burn:
/// "what cream should i use for a burn" is the line somebody types after an oven, and sunscreen
/// is the wrong thing to put on it. So a burn word with no sun word in the line stands this row
/// down and the burns card answers instead.
pub fn _a_burn_without_the_sun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::str(&{ let o291 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o291) { o291 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !{ let mut r292 = false;
    'g292: for x293 in rt::iter(rt::k(K + 157))? {
    let v_word = x293;
    if rt::contains(&v_text, &v_word)? { r292 = true; break 'g292; }
    }
r292 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r294 = false;
    'g294: for x295 in rt::iter(rt::k(K + 158))? {
    let v_word = x295;
    if rt::contains(&v_text, &v_word)? { r294 = true; break 'g294; }
    }
r294 }));
}
static SIG__a_burn_without_the_sun: rt::Sig = rt::Sig { name: "_a_burn_without_the_sun", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The dizzy spell, unless the conversation is already an emergency.
///
/// "i took an overdose", then "what have we talked about", then "i feel dizzy" is a person in
/// the middle of the card that says ring 999, and a calm spell card here answers a different
/// question from the one being asked. An emergency already on the table keeps its own answer.
pub fn _a_dizzy_spell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if (rt::truthy(&rt::get(&v_memory, rt::k(K + 159 /* safety_case */))?) && !rt::truthy(&rt::get(&v_memory, rt::k(K + 160 /* safety_safe */))?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::g(n::G_DIZZY_SPELL));
}
static SIG__a_dizzy_spell: rt::Sig = rt::Sig { name: "_a_dizzy_spell", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's pounds are money, which the money rows answer.
pub fn _the_pounds_are_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::str(&{ let o297 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o297) { o297 } else { { let o296 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_POUNDS_THAT_ARE_MONEY), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_pounds_are_weight: rt::Sig = rt::Sig { name: "_the_pounds_are_weight", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks how much is lost and never says what is remembered.
pub fn _an_amount_of_losing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::str(&{ let o299 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o299) { o299 } else { { let o298 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o298) { o298 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G_LOSING_SOMETHING_ELSE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_AN_AMOUNT_OF_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHAT_IS_REMEMBERED), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_amount_of_losing: rt::Sig = rt::Sig { name: "_an_amount_of_losing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when a word after the asking words names a compound of its own, like "retention".
pub fn _water_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l300: Vec<V> = Vec::new();
    for x301 in rt::iter(&{ let o302 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o302) { o302 } else { rt::k(K + 8).clone() } })? {
    let v_word = x301;
    l300.push(rt::lower(&rt::str(&v_word))?);
    }
l300 });
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l303: Vec<V> = Vec::new();
    for x304 in rt::iter(&v_words)? {
    let v_word = x304;
    if !!rt::contains(&rt::g(n::G_WATER_IS_THE_SUBJECT), &v_word)? { continue; }
    l303.push(v_word.clone());
    }
l303 }))));
}
static SIG__water_is_the_subject: rt::Sig = rt::Sig { name: "_water_is_the_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True for the illness, false for a bowl of something that has gone cold.
///
/// A cold that is somebody being cold is not the illness either: "my mum is cold" and "the kids
/// are cold" were answered with rest, fluids and honey in warm water, which is the right card
/// for the wrong thing. Which of the two the word is cannot be read off the word, so the
/// reading says it (bot/understanding/topics.py::the_warmth_said) and this row stands down
/// where the health row that keeps somebody warm answers instead.
pub fn _not_a_food_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&rt::get(&{ let o306 = v_understood.clone(); if rt::truthy(&o306) { o306 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 161 /* warmth */))?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o310 = rt::get(&{ let o312 = v_understood.clone(); if rt::truthy(&o312) { o312 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o310) { o310 } else { { let o307 = rt::get(&{ let o309 = v_understood.clone(); if rt::truthy(&o309) { o309 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o307) { o307 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__COLD_FOOD), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_food_cold: rt::Sig = rt::Sig { name: "_not_a_food_cold", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The baby's age in whole months, or None when the line does not give one.
pub fn _the_age_in_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_number = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    v_found = rt::method(&rt::g(n::G__A_AGE), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_number = rt::method(&v_found, "group", &[rt::k(K + 162 /* n */).clone()], &[])?;
    v_count = rt::method(&rt::g(n::G__A_NUMBER_WORDS), "get", &[v_number.clone(), V::None], &[])?;
    if rt::is_none(&v_count) {
        let r313: Result<(), rt::Exc> = 't313: {
            v_count = rt::tr!('t313, rt::b(B::int, &[v_number.clone()], &[]));
            Ok(())
        };
        if let Err(e313) = r313 {
            if e313.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e313);
            }
        }
    }
    if rt::le(&v_count, &V::Int(0))? {
        return Ok(V::None);
    }
    v_unit = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 163 /* unit */).clone()], &[])?, "replace", &[rt::k(K + 164 /* - */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::eq_str(&v_unit, "week") {
        return Ok(rt::div(&v_count, &V::Float(4.345))?);
    }
    if rt::eq_str(&v_unit, "year") {
        return Ok(rt::mul(&v_count, &V::Int(12))?);
    }
    return Ok(rt::b(B::float, &[v_count.clone()], &[])?);
}
static SIG__the_age_in_months: rt::Sig = rt::Sig { name: "_the_age_in_months", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _a_baby_sleep_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_months = V::Undef;
    let mut v_band = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_line = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_opening = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o315 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o315) { o315 } else { { let o314 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o314) { o314 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::method(&rt::index(&rt::method(&{ let o317 = v_memory.clone(); if rt::truthy(&o317) { o317 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 65 /* turns */).clone(), V::list(vec![V::dict(rt::Dict::default())])], &[])?, &V::Int(-1))?, "get", &[rt::k(K + 6 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])?))?)?], &[])?;
    }
    v_months = self::_the_age_in_months(&[v_said.clone()])?;
    if (rt::is_none(&v_months) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 166 /* \\btoddlers?\\b */).clone(), v_said.clone()], &[])?)) {
        v_months = V::Float(18.0);
    }
    if rt::is_none(&v_months) {
        return Ok(rt::g(n::G__BABY_SLEEP_PLAIN));
    }
    v_band = V::None;
    'l320: for x319 in rt::iter(&rt::g(n::G__BABY_SLEEP_BANDS))? {
        let w321 = x319;
        let u321 = rt::unpack(&w321, 3)?;
        v_low = u321[0].clone();
        v_high = u321[1].clone();
        v_line = u321[2].clone();
        if { let c322_0 = v_low.clone(); let c322_1 = v_months.clone(); rt::le(&c322_0, &c322_1)? && { let c322_2 = v_high.clone(); rt::lt(&c322_1, &c322_2)? } } {
            v_band = v_line.clone();
            break 'l320;
        }
    }
    if rt::is_none(&v_band) {
        return Ok(rt::g(n::G__BABY_SLEEP_PLAIN));
    }
    v_tail = self::_the_baby_sleep_tail(&[v_months.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_WORRY), "search", &[v_said.clone()], &[])?) {
        v_opening = if rt::truthy(&v_tail) { rt::k(K + 167 /* A baby sleeping a lot is usually fine:  */).clone() } else { rt::k(K + 168 /* Sleeping a lot is usually fine:  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&v_opening, &v_band)?, rt::k(K + 22 /* . */))?, &v_tail)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_band, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_band, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 22 /* . */))?, &v_tail)?);
}
static SIG__a_baby_sleep_reply: rt::Sig = rt::Sig { name: "_a_baby_sleep_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The newborn feeding check for a child still on milk, and nothing from a year up.
pub fn _the_baby_sleep_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_months = a[0].clone();
    if (!rt::is_none(&v_months) && rt::ge(&v_months, &rt::g(n::G__BABY_SLEEP_TAIL_UNDER_MONTHS))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 7 /*   */), &rt::g(n::G__BABY_SLEEP_TAIL))?);
}
static SIG__the_baby_sleep_tail: rt::Sig = rt::Sig { name: "_the_baby_sleep_tail", params: &["months"], positional: 1, vararg: false, kwarg: false };

/// The one record the line names, or None when it names nothing in the table.
pub fn _what_the_body_is_like(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_named = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&rt::strip(&rt::str(&{ let o326 = rt::get(&{ let o328 = v_understood.clone(); if rt::truthy(&o328) { o328 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o326) { o326 } else { { let o323 = rt::get(&{ let o325 = v_understood.clone(); if rt::truthy(&o325) { o325 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o323) { o323 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?)?, rt::k(K + 7 /*   */))?;
    v_said = { static SIG: rt::Sig = rt::Sig { name: "said", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 30 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b */))?, v_text.clone()], &[])?)));
}) };
    if ({ let mut r329 = false;
    'g329: for x330 in rt::iter(&rt::g(n::G__AN_ANIMAL))? {
    let v_word = x330;
    if rt::truthy(&rt::call(&v_said.clone(), &[v_word.clone()], &[])?) { r329 = true; break 'g329; }
    }
r329 } && !rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 169 /* human */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_body_said = V::Bool({ let mut r331 = false;
    'g331: for x332 in rt::iter(&rt::g(n::G__SAYS_A_BODY))? {
    let v_word = x332;
    if rt::truthy(&rt::call(&v_said.clone(), &[v_word.clone()], &[])?) { r331 = true; break 'g331; }
    }
r331 });
    'l334: for x333 in rt::iter(&rt::g(n::G_BODY_RECORDS))? {
        let w335 = x333;
        let u335 = rt::unpack(&w335, 3)?;
        v_parts = u335[0].clone();
        v_asks = u335[1].clone();
        v_reply = u335[2].clone();
        v_named = V::list({ let mut l336: Vec<V> = Vec::new();
        for x337 in rt::iter(&v_parts)? {
        let v_word = x337;
        if !rt::truthy(&rt::call(&v_said.clone(), &[v_word.clone()], &[])?) { continue; }
        l336.push(v_word.clone());
        }
l336 });
        if (!rt::truthy(&v_named) || (!{ let mut r338 = false;
        'g338: for x339 in rt::iter(&v_named)? {
        let v_word = x339;
        if !rt::contains(&rt::g(n::G__GENERIC_PARTS), &v_word)? { r338 = true; break 'g338; }
        }
r338 } && !rt::truthy(&v_body_said))) {
            continue 'l334;
        }
        if (rt::contains(&v_named, rt::k(K + 170 /* prints */))? && !{ let mut r340 = false;
        'g340: for x341 in rt::iter(&rt::g(n::G__FINGER_WORDS))? {
        let v_word = x341;
        if rt::truthy(&rt::call(&v_said.clone(), &[v_word.clone()], &[])?) { r340 = true; break 'g340; }
        }
r340 }) {
            continue 'l334;
        }
        if { let mut r342 = false;
        'g342: for x343 in rt::iter(&v_asks)? {
        let v_word = x343;
        if rt::truthy(&rt::call(&v_said.clone(), &[v_word.clone()], &[])?) { r342 = true; break 'g342; }
        }
r342 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__what_the_body_is_like: rt::Sig = rt::Sig { name: "_what_the_body_is_like", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_body_record_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subjects = V::Undef;
    v_subjects = V::tuple({ let mut l344: Vec<V> = Vec::new();
    for x345 in rt::iter(&rt::g(n::G_BODY_RECORDS))? {
    let u346 = rt::unpack(&x345, 3)?;
    let v_parts = u346[0].clone();
    let v__asks = u346[1].clone();
    let v__reply = u346[2].clone();
    for x347 in rt::iter(&v_parts)? {
    let v_word = x347;
    l344.push(v_word.clone());
    }
    }
l344 });
    return Ok(v_subjects.clone());
}
static SIG__the_body_record_key: rt::Sig = rt::Sig { name: "_the_body_record_key", params: &[], positional: 0, vararg: false, kwarg: false };

/// Which of the two it is, when the line names both.
pub fn _hayfever_or_a_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l348: Vec<V> = Vec::new();
    for x349 in rt::iter(rt::k(K + 171))? {
    let v_key = x349;
    l348.push(rt::str(&{ let o350 = rt::get(&{ let o352 = v_understood.clone(); if rt::truthy(&o352) { o352 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o350) { o350 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l348 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_A_COLD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 172).clone());
    }
    return Ok(rt::g(n::G_HAYFEVER_ADVICE));
}
static SIG__hayfever_or_a_cold: rt::Sig = rt::Sig { name: "_hayfever_or_a_cold", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks how to make a model volcano rather than why one erupts.
pub fn _not_a_volcano_build(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::str(&{ let o356 = rt::get(&v_said, rt::k(K + 6 /* text */))?; if rt::truthy(&o356) { o356 } else { { let o355 = rt::get(&v_said, rt::k(K + 2 /* clean */))?; if rt::truthy(&o355) { o355 } else { rt::method(rt::k(K + 7 /*   */), "join", &[{ let o354 = rt::get(&v_said, rt::k(K + 9 /* words */))?; if rt::truthy(&o354) { o354 } else { rt::k(K + 8).clone() } }], &[])? } } } }))?, rt::k(K + 7 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__VOLCANO_BUILD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__VOLCANO_CAUSE), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_volcano_build: rt::Sig = rt::Sig { name: "_not_a_volcano_build", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a line that asks where something goes is asking about the thing you sit at.
pub fn _a_place_for_the_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_understood = { let o358 = v_understood.clone(); if rt::truthy(&o358) { o358 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o359 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o359) { o359 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r360 = false;
    'g360: for x361 in rt::iter(&rt::g(n::G__A_PLACE_SHAPED))? {
    let v_phrase = x361;
    if rt::contains(&v_clean, &v_phrase)? { r360 = true; break 'g360; }
    }
r360 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G__SITTING_KIT))?));
}
static SIG__a_place_for_the_kit: rt::Sig = rt::Sig { name: "_a_place_for_the_kit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The melting time when the line asks how long, and the why of melting otherwise.
pub fn _how_long_ice_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_why = V::Undef;
    let mut v_text = V::Undef;
    let mut v_when = V::Undef;
    v_why = rt::k(K + 173).clone();
    v_text = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::str(&{ let o363 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o363) { o363 } else { { let o362 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o362) { o362 } else { rt::k(K + 0 /*  */).clone() } } } }))?, rt::k(K + 7 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__ICE_WHEN), "search", &[v_text.clone()], &[])?) {
        return Ok(v_why.clone());
    }
    v_when = rt::k(K + 174).clone();
    return Ok(rt::add(&v_when, &v_why)?);
}
static SIG__how_long_ice_takes: rt::Sig = rt::Sig { name: "_how_long_ice_takes", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The bruise card, opening with the part of the bruise the line asked about.
pub fn _the_bruise_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&rt::str(&{ let o365 = rt::get(&v_reading, rt::k(K + 6 /* text */))?; if rt::truthy(&o365) { o365 } else { { let o364 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o364) { o364 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 7 /*   */))?;
    'l367: for x366 in rt::iter(&rt::g(n::G__BRUISE_ASKS))? {
        let w368 = x366;
        let u368 = rt::unpack(&w368, 2)?;
        v_words = u368[0].clone();
        v_answer = u368[1].clone();
        'l370: for x369 in rt::iter(&v_words)? {
            v_word = x369;
            if rt::contains(&rt::method(&rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 151 /* ? */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 22 /* . */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 107 /* , */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? {
                return Ok(v_answer.clone());
            }
        }
    }
    return Ok(rt::g(n::G__BRUISE_PLAIN));
}
static SIG__the_bruise_answer: rt::Sig = rt::Sig { name: "_the_bruise_answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True unless every "back" in the line is a direction, so this card only answers a body.
///
/// "back" after a verb of moving is a direction: "im moving back in with my parents" was this
/// card, a paragraph about a strain of a body the line never mentioned. A phrase list in `avoid`
/// cannot do that job, because `avoid` is matched word by word: a line that owns a back and also
/// says "moved back" - "i moved back to the gym and my back hurts", "moving home has been hard on
/// my back" - was vetoed by the fence that was meant to protect the body it was talking about.
/// body.py already reads the word, so the fence is that reading inverted.
pub fn _the_backs_are_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let _ = rt::import_from(crate::knowledge::body::ID, "_back_is_a_direction")?;
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::body::_back_is_a_direction(&[v_understood.clone()])?)));
}
static SIG__the_backs_are_a_body: rt::Sig = rt::Sig { name: "_the_backs_are_a_body", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "6.30am", "10.20pm": the way a person says a clock time.
pub fn _clock_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    let mut v_minute = a[1].clone();
    let mut v_suffix = V::Undef;
    let mut v_on_clock = V::Undef;
    v_suffix = if rt::lt(&v_hour, &V::Int(12))? { rt::k(K + 175 /* am */).clone() } else { rt::k(K + 176 /* pm */).clone() };
    v_on_clock = { let o371 = rt::rem(&v_hour, &V::Int(12))?; if rt::truthy(&o371) { o371 } else { V::Int(12) } };
    return Ok(if !rt::truthy(&v_minute) { rt::rem(rt::k(K + 177 /* %d%s */), &V::tuple(vec![v_on_clock.clone(), v_suffix.clone()]))? } else { rt::rem(rt::k(K + 178 /* %d.%02d%s */), &V::tuple(vec![v_on_clock.clone(), v_minute.clone(), v_suffix.clone()]))? });
}
static SIG__clock_time: rt::Sig = rt::Sig { name: "_clock_time", params: &["hour", "minute"], positional: 2, vararg: false, kwarg: false };

/// The clock time `hours` before the one given, counted back over midnight.
pub fn _back_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    let mut v_minute = a[1].clone();
    let mut v_hours = a[2].clone();
    let mut v_total = V::Undef;
    v_total = rt::rem(&rt::sub(&rt::sub(&rt::add(&rt::mul(&v_hour, &V::Int(60))?, &v_minute)?, &rt::mul(&v_hours, &V::Int(60))?)?, &V::Int(20))?, &rt::mul(&V::Int(24), &V::Int(60))?)?;
    return Ok(V::tuple(vec![rt::floor_div(&v_total, &V::Int(60))?, rt::rem(&v_total, &V::Int(60))?]));
}
static SIG__back_from: rt::Sig = rt::Sig { name: "_back_from", params: &["hour", "minute", "hours"], positional: 3, vararg: false, kwarg: false };

/// The alarm a given bedtime leads to: twenty minutes to drop off, then `hours` asleep.
pub fn _forward_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    let mut v_minute = a[1].clone();
    let mut v_hours = a[2].clone();
    let mut v_total = V::Undef;
    v_total = rt::rem(&rt::add(&rt::add(&rt::add(&rt::mul(&v_hour, &V::Int(60))?, &v_minute)?, &V::Int(20))?, &rt::mul(&v_hours, &V::Int(60))?)?, &rt::mul(&V::Int(24), &V::Int(60))?)?;
    return Ok(V::tuple(vec![rt::floor_div(&v_total, &V::Int(60))?, rt::rem(&v_total, &V::Int(60))?]));
}
static SIG__forward_from: rt::Sig = rt::Sig { name: "_forward_from", params: &["hour", "minute", "hours"], positional: 3, vararg: false, kwarg: false };

/// A bedtime worked back from the morning, or the morning picked once if that is the ask.
pub fn _sleep_clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_in_bed = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_minute = V::Undef;
    let mut v_match = V::Undef;
    let mut v_eight = V::Undef;
    let mut v_nine = V::Undef;
    v_text = { let o372 = rt::get(&{ let o374 = v_understood.clone(); if rt::truthy(&o374) { o374 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o372) { o372 } else { rt::k(K + 0 /*  */).clone() } };
    v_found = rt::method(&rt::g(n::G__CLOCK_AT), "search", &[v_text.clone()], &[])?;
    v_in_bed = if rt::truthy(&v_found) { V::None } else { rt::method(&rt::g(n::G__BED_AT), "search", &[v_text.clone()], &[])? };
    let p375_0 = V::Int(0);
    let p375_1 = V::Int(0);
    v_hour = p375_0;
    v_minute = p375_1;
    if (rt::truthy(&v_found) || rt::truthy(&v_in_bed)) {
        v_match = { let o376 = v_found.clone(); if rt::truthy(&o376) { o376 } else { v_in_bed.clone() } };
        let r377: Result<(), rt::Exc> = 't377: {
            let p378_0 = rt::tr!('t377, rt::b(B::int, &[rt::tr!('t377, rt::method(&v_match, "group", &[V::Int(2)], &[]))], &[]));
            let p378_1 = rt::tr!('t377, rt::b(B::int, &[{ let o379 = rt::tr!('t377, rt::method(&v_match, "group", &[V::Int(3)], &[])); if rt::truthy(&o379) { o379 } else { V::Int(0) } }], &[]));
            v_hour = p378_0;
            v_minute = p378_1;
            Ok(())
        };
        if let Err(e377) = r377 {
            if e377.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                let p380_0 = V::Int(0);
                let p380_1 = V::Int(0);
                v_hour = p380_0;
                v_minute = p380_1;
            } else
            {
            return Err(e377);
            }
        }
        if (rt::eq_str(&rt::method(&v_match, "group", &[V::Int(4)], &[])?, "pm") && rt::lt(&v_hour, &V::Int(12))?) {
            let z381 = V::Int(12);
            rt::iadd(&mut v_hour, &z381)?;
        }
        if (rt::truthy(&v_in_bed) && rt::lt(&v_hour, &V::Int(12))? && !rt::truthy(&rt::method(&v_match, "group", &[V::Int(4)], &[])?)) {
            let z382 = V::Int(12);
            rt::iadd(&mut v_hour, &z382)?;
        }
    }
    if ((rt::truthy(&v_in_bed) && { let c383_0 = V::Int(20); let c383_1 = v_hour.clone(); rt::le(&c383_0, &c383_1)? && { let c383_2 = V::Int(23); rt::le(&c383_1, &c383_2)? } }) || (rt::truthy(&v_in_bed) && rt::le(&v_hour, &V::Int(3))?)) {
        v_eight = self::_forward_from(&[rt::rem(&v_hour, &V::Int(24))?, v_minute.clone(), V::Int(8)])?;
        v_nine = self::_forward_from(&[rt::rem(&v_hour, &V::Int(24))?, v_minute.clone(), V::Int(9)])?;
        return Ok(rt::rem(rt::k(K + 179), &V::tuple(vec![self::_clock_time(&[rt::rem(&v_hour, &V::Int(24))?, v_minute.clone()])?, rt::call(&rt::g(n::G__clock_time), &{ let mut i384: Vec<V> = Vec::new();
i384.extend(rt::collect(&v_eight)?); i384 }, &[])?, rt::call(&rt::g(n::G__clock_time), &{ let mut i385: Vec<V> = Vec::new();
i385.extend(rt::collect(&v_nine)?); i385 }, &[])?]))?);
    }
    if { let c386_0 = V::Int(4); let c386_1 = v_hour.clone(); rt::le(&c386_0, &c386_1)? && { let c386_2 = V::Int(11); rt::le(&c386_1, &c386_2)? } } {
        v_eight = self::_back_from(&[v_hour.clone(), v_minute.clone(), V::Int(8)])?;
        v_nine = self::_back_from(&[v_hour.clone(), v_minute.clone(), V::Int(9)])?;
        return Ok(rt::rem(rt::k(K + 180), &V::tuple(vec![self::_clock_time(&[v_hour.clone(), v_minute.clone()])?, rt::call(&rt::g(n::G__clock_time), &{ let mut i387: Vec<V> = Vec::new();
i387.extend(rt::collect(&v_eight)?); i387 }, &[])?, rt::call(&rt::g(n::G__clock_time), &{ let mut i388: Vec<V> = Vec::new();
i388.extend(rt::collect(&v_nine)?); i388 }, &[])?]))?);
    }
    return Ok(rt::k(K + 181).clone());
}
static SIG__sleep_clock: rt::Sig = rt::Sig { name: "_sleep_clock", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The size of the planet the line names, and only when the planet is what it asks about.
///
/// "how big is the sun compared to jupiter" is the Sun's question and sun-size answers it, so a
/// body named earlier in the line than the planet stands this row down. "how big is jupiter
/// compared to earth" is the other way round, and Jupiter is the answer.
pub fn _the_planet_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_other = V::Undef;
    let mut v_found_other = V::Undef;
    v_said = rt::join(rt::k(K + 7 /*   */), { let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&V::tuple(vec![rt::get(&{ let o392 = v_understood.clone(); if rt::truthy(&o392) { o392 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?, rt::get(&{ let o394 = v_understood.clone(); if rt::truthy(&o394) { o394 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?]))? {
    let v_part = x390;
    if !rt::truthy(&v_part) { continue; }
    l389.push(rt::lower(&rt::str(&v_part))?);
    }
l389 })?;
    v_at = { static SIG: rt::Sig = rt::Sig { name: "at", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 182 /* (?<![a-z]) */), &v_name)?, rt::k(K + 183 /* (?![a-z]) */))?, v_said.clone()], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(&v_found, "start", &[], &[])? } else { V::None });
}) };
    v_found = V::list({ let mut l395: Vec<V> = Vec::new();
    for x396 in rt::iter(&rt::g(n::G_PLANET_SIZES))? {
    let u397 = rt::unpack(&x396, 2)?;
    let v_names = u397[0].clone();
    let v_answer = u397[1].clone();
    for x398 in rt::iter(&v_names)? {
    let v_name = x398;
    if !!rt::is_none(&rt::call(&v_at.clone(), &[v_name.clone()], &[])?) { continue; }
    l395.push(V::tuple(vec![rt::call(&v_at.clone(), &[v_name.clone()], &[])?, v_answer.clone()]));
    }
    }
l395 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w399 = rt::b(B::min, &[v_found.clone()], &[])?;
    let u399 = rt::unpack(&w399, 2)?;
    v_first = u399[0].clone();
    v_answer = u399[1].clone();
    'l401: for x400 in rt::iter(rt::k(K + 184))? {
        v_other = x400;
        v_found_other = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 182 /* (?<![a-z]) */), &v_other)?, rt::k(K + 183 /* (?![a-z]) */))?, v_said.clone()], &[])?;
        if (!rt::is_none(&v_found_other) && rt::lt(&rt::method(&v_found_other, "start", &[], &[])?, &v_first)?) {
            return Ok(V::None);
        }
    }
    return Ok(v_answer.clone());
}
static SIG__the_planet_size: rt::Sig = rt::Sig { name: "_the_planet_size", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer for the tall thing the line names, and the building's if it names none.
pub fn _tall_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 7 /*   */), { let mut l402: Vec<V> = Vec::new();
    for x403 in rt::iter(&V::tuple(vec![rt::get(&{ let o405 = v_understood.clone(); if rt::truthy(&o405) { o405 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?, rt::get(&{ let o407 = v_understood.clone(); if rt::truthy(&o407) { o407 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?]))? {
    let v_part = x403;
    if !rt::truthy(&v_part) { continue; }
    l402.push(rt::lower(&rt::str(&v_part))?);
    }
l402 })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 185 /* \\bcranes?\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CRANE_STANDS));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 186 /* \\bbridges?\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_BRIDGE_STANDS));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 187 /* \\bchimneys?\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHIMNEY_STANDS));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 188 /* \\btrees?\\b|\\bforest\\b|\\bwoods\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_TREE_STANDS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GARDEN_PLANTS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_GARDEN_PLANT_STANDS));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 189 /* \\bplants?\\b|\\bhouseplants?\\b|\\bflowers?\\b|\\bhanging basket\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PLANT_STANDS));
    }
    return Ok(rt::g(n::G_BUILDING_STANDS));
}
static SIG__tall_thing: rt::Sig = rt::Sig { name: "_tall_thing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The tunnel record or the Channel Tunnel, when that is what the line asks about.
pub fn _a_tunnel_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if (!rt::contains(&v_said, rt::k(K + 190 /*  tunnel */))? && !rt::contains(&v_said, rt::k(K + 191 /*  tunnels */))?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_said, rt::k(K + 192 /* channel tunnel */))? || (rt::contains(&v_said, rt::k(K + 193 /*  channel  */))? && (rt::contains(&v_said, rt::k(K + 194 /* how long */))? || rt::contains(&v_said, rt::k(K + 195 /* long */))?))) {
        return Ok(rt::k(K + 196).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 197 /* longest */))? || rt::contains(&v_said, rt::k(K + 194 /* how long */))?) {
        return Ok(rt::k(K + 198).clone());
    }
    return Ok(V::None);
}
static SIG__a_tunnel_named: rt::Sig = rt::Sig { name: "_a_tunnel_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The place a record line asks about, or None when the line names none.
pub fn _the_place_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_count = V::Undef;
    let mut v_guess = V::Undef;
    v_parts = rt::method(&v_said, "split", &[rt::k(K + 199 /*  in  */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_words = rt::split(&rt::index(&v_parts, &V::Int(-1))?)?;
    'l409: for x408 in rt::iter(rt::k(K + 200))? {
        v_count = x408;
        v_guess = rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_count, &V::None)?], &[])?;
        if rt::contains(&v_known, &v_guess)? {
            return Ok(v_guess.clone());
        }
    }
    return Ok(if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(0))? } else { V::None });
}
static SIG__the_place_asked: rt::Sig = rt::Sig { name: "_the_place_asked", params: &["said", "known"], positional: 2, vararg: false, kwarg: false };

/// The longest bridge in the place the line names, or None when it names no bridge.
pub fn _the_longest_bridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_place = V::Undef;
    if (!rt::contains(&v_said, rt::k(K + 201 /*  bridge */))? && !rt::contains(&v_said, rt::k(K + 202 /*  bridges */))?) {
        return Ok(V::None);
    }
    if (!rt::contains(&v_said, rt::k(K + 197 /* longest */))? && !rt::contains(&v_said, rt::k(K + 203 /* biggest */))? && !rt::contains(&v_said, rt::k(K + 204 /* largest */))?) {
        return Ok(V::None);
    }
    v_place = self::_the_place_asked(&[v_said.clone(), rt::g(n::G_PLACES_WITH_A_LONGEST)])?;
    if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G_PLACES_WITH_A_LONGEST), &v_place)?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_said, rt::k(K + 205 /*  europe  */))? && !rt::contains(&v_said, rt::k(K + 206 /*  world  */))?) {
        return Ok(rt::k(K + 207).clone());
    }
    if { let mut r410 = false;
    'g410: for x411 in rt::iter(rt::k(K + 208))? {
    let v_word = x411;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r410 = true; break 'g410; }
    }
r410 } {
        return Ok(rt::k(K + 209).clone());
    }
    return Ok(V::None);
}
static SIG__the_longest_bridge: rt::Sig = rt::Sig { name: "_the_longest_bridge", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The kind of structure the line names, or the plain bridge answer when it names none.
pub fn _a_kind_of_bridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_place = V::Undef;
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    v_said = if rt::contains(&rt::namespace(ID)?, rt::k(K + 210 /* _the_line */))? { self::_the_line(&[v_understood.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_said) {
        v_said = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&rt::str(&{ let o415 = rt::get(&{ let o417 = v_understood.clone(); if rt::truthy(&o417) { o417 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o415) { o415 } else { { let o412 = rt::get(&{ let o414 = v_understood.clone(); if rt::truthy(&o414) { o414 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o412) { o412 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 7 /*   */))?;
    }
    v_named = { let o418 = self::_the_longest_bridge(&[v_said.clone()])?; if rt::truthy(&o418) { o418 } else { self::_a_tunnel_named(&[v_said.clone()])? } };
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    if (rt::contains(&v_said, rt::k(K + 197 /* longest */))? || rt::contains(&v_said, rt::k(K + 203 /* biggest */))? || rt::contains(&v_said, rt::k(K + 204 /* largest */))?) {
        v_place = self::_the_place_asked(&[v_said.clone(), rt::g(n::G_PLACES_WITH_A_LONGEST)])?;
        if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G_PLACES_WITH_A_LONGEST), &v_place)?) {
            return Ok(V::None);
        }
    }
    if ({ let mut r419 = false;
    'g419: for x420 in rt::iter(rt::k(K + 211))? {
    let v_word = x420;
    if rt::contains(&v_said, &v_word)? { r419 = true; break 'g419; }
    }
r419 } && { let mut r421 = false;
    'g421: for x422 in rt::iter(rt::k(K + 212))? {
    let v_word = x422;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r421 = true; break 'g421; }
    }
r421 } && { let mut r423 = false;
    'g423: for x424 in rt::iter(rt::k(K + 213))? {
    let v_word = x424;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r423 = true; break 'g423; }
    }
r423 }) {
        return Ok(rt::k(K + 214).clone());
    }
    if { let mut r425 = false;
    'g425: for x426 in rt::iter(rt::k(K + 215))? {
    let v_word = x426;
    if rt::contains(&v_said, &v_word)? { r425 = true; break 'g425; }
    }
r425 } {
        return Ok(V::None);
    }
    if ({ let mut r427 = false;
    'g427: for x428 in rt::iter(rt::k(K + 216))? {
    let v_word = x428;
    if rt::contains(&v_said, &v_word)? { r427 = true; break 'g427; }
    }
r427 } && !{ let mut r429 = false;
    'g429: for x430 in rt::iter(rt::k(K + 217))? {
    let v_word = x430;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r429 = true; break 'g429; }
    }
r429 }) {
        return Ok(V::None);
    }
    'l432: for x431 in rt::iter(&rt::g(n::G_STRUCTURE_ANSWERS))? {
        let w433 = x431;
        let u433 = rt::unpack(&w433, 2)?;
        v_names = u433[0].clone();
        v_answer = u433[1].clone();
        if { let mut r434 = false;
        'g434: for x435 in rt::iter(&v_names)? {
        let v_name = x435;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_name)?, rt::k(K + 7 /*   */))?)? { r434 = true; break 'g434; }
        }
r434 } {
            return Ok(v_answer.clone());
        }
    }
    return Ok(rt::k(K + 218).clone());
}
static SIG__a_kind_of_bridge: rt::Sig = rt::Sig { name: "_a_kind_of_bridge", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_tallest_building(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_place = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&rt::str(&{ let o439 = rt::get(&{ let o441 = v_understood.clone(); if rt::truthy(&o441) { o441 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o439) { o439 } else { { let o436 = rt::get(&{ let o438 = v_understood.clone(); if rt::truthy(&o438) { o438 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o436) { o436 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 7 /*   */))?;
    'l443: for x442 in rt::iter(&rt::g(n::G_TALL_BUILDINGS))? {
        let w444 = x442;
        let u444 = rt::unpack(&w444, 2)?;
        v_names = u444[0].clone();
        v_answer = u444[1].clone();
        if { let mut r445 = false;
        'g445: for x446 in rt::iter(&v_names)? {
        let v_name = x446;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_name)?, rt::k(K + 7 /*   */))?)? { r445 = true; break 'g445; }
        }
r445 } {
            return Ok(v_answer.clone());
        }
    }
    v_place = self::_the_place_asked(&[v_said.clone(), rt::default(n::G__the_place_asked, 1)])?;
    if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G_PLACES_WITH_A_TALLEST), &v_place)?) {
        return Ok(V::None);
    }
    if ((rt::contains(&v_said, rt::k(K + 219 /*  skyscraper  */))? || rt::contains(&v_said, rt::k(K + 220 /*  skyscrapers  */))?) && !{ let mut r447 = false;
    'g447: for x448 in rt::iter(rt::k(K + 221))? {
    let v_word = x448;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r447 = true; break 'g447; }
    }
r447 }) {
        return Ok(rt::k(K + 222).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 223 /*  london  */))? && !rt::contains(&v_said, rt::k(K + 206 /*  world  */))?) {
        return Ok(rt::k(K + 224).clone());
    }
    if { let mut r449 = false;
    'g449: for x450 in rt::iter(rt::k(K + 208))? {
    let v_word = x450;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?)? { r449 = true; break 'g449; }
    }
r449 } {
        return Ok(rt::k(K + 225).clone());
    }
    return Ok(rt::k(K + 226).clone());
}
static SIG__the_tallest_building: rt::Sig = rt::Sig { name: "_the_tallest_building", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The person's own words, lower case, with a space at each end.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o452 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o452) { o452 } else { { let o451 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o451) { o451 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    return Ok(rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 7 /*   */))?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first of `words` the line actually says, or "" when it says none of them.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let p453_0 = rt::k(K + 0 /*  */).clone();
    let p453_1 = V::None;
    v_best = p453_0;
    v_at = p453_1;
    'l455: for x454 in rt::iter(&v_words)? {
        v_word = x454;
        v_found = rt::method(&v_said, "find", &[rt::add(&rt::add(rt::k(K + 7 /*   */), &v_word)?, rt::k(K + 7 /*   */))?], &[])?;
        if rt::eq(&v_found, &V::Int(-1)) {
            v_found = rt::method(&v_said, "find", &[v_word.clone()], &[])?;
            if rt::eq(&v_found, &V::Int(-1)) {
                continue 'l455;
            }
        }
        if (rt::is_none(&v_at) || rt::lt(&v_found, &v_at)?) {
            let p456_0 = v_word.clone();
            let p456_1 = v_found.clone();
            v_best = p456_0;
            v_at = p456_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether this line, not the conversation, asks what mass or weight is.
///
/// Read from what the person typed rather than from `clean`, because the knowledge pass hands a
/// follow-up a clean line with the subject carried over from the turn above: "about a stone"
/// after "i want to lose weight" arrives as "what about about a stone weight", and the word
/// "weight" in it is the bot's own, not theirs.
pub fn asks_about_mass_or_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_borrowed = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o458 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o458) { o458 } else { { let o457 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o457) { o457 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    v_said = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 7 /*   */))?;
    if (rt::isa(&v_understood, &[B::dict]) && rt::isa(&rt::get(&v_understood, rt::k(K + 227 /* leans_on */))?, &[B::dict])) {
        v_borrowed = V::set({ let mut t459 = rt::Set::default();
        for x460 in rt::iter(&{ let o461 = rt::get(&rt::index(&v_understood, rt::k(K + 227 /* leans_on */))?, rt::k(K + 9 /* words */))?; if rt::truthy(&o461) { o461 } else { V::list(vec![]) } })? {
        let v_word = x460;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        let y459 = rt::lower(&rt::str(&v_word))?;
        rt::set_put(&mut t459, y459)?;
        }
t459 });
        v_words = rt::b(B::re_findall, &[rt::k(K + 228 /* [a-z0-9']+ */).clone(), v_said.clone()], &[])?;
        'l462: loop {
            if !(rt::truthy(&v_words) && rt::contains(&v_borrowed, &rt::index(&v_words, &V::Int(-1))?)?) { break 'l462; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
        v_said = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 7 /*   */))?;
    }
    if rt::truthy(&self::_names(&[v_said.clone(), rt::g(n::G_MASS_OR_WEIGHT_WORDS)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&self::_names(&[v_said.clone(), rt::g(n::G_MASS_OR_WEIGHT_UNITS)])?) && rt::truthy(&self::_names(&[v_said.clone(), rt::g(n::G__DEFINE)])?))));
}
static SIG_asks_about_mass_or_weight: rt::Sig = rt::Sig { name: "asks_about_mass_or_weight", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Weight asked about first, because "what is weight" was opening with the mass sentence.
pub fn _mass_and_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if (rt::eq_str(&self::_names(&[v_said.clone(), rt::k(K + 230).clone()])?, "weight") && !rt::truthy(&self::_names(&[v_said.clone(), rt::k(K + 231).clone()])?)) {
        return Ok(rt::k(K + 232).clone());
    }
    return Ok(rt::k(K + 233).clone());
}
static SIG__mass_and_weight: rt::Sig = rt::Sig { name: "_mass_and_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The energy the line names comes first: "what is potential energy" led with kinetic.
pub fn _kinetic_and_potential(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    v_named = self::_names(&[v_said.clone(), rt::k(K + 234).clone()])?;
    if rt::eq_str(&v_named, "potential") {
        return Ok(rt::k(K + 236).clone());
    }
    return Ok(rt::k(K + 237).clone());
}
static SIG__kinetic_and_potential: rt::Sig = rt::Sig { name: "_kinetic_and_potential", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Three words one row, and the first sentence answers the one the line names: "what is
/// meiosis" opened with the mitosis sentence and "what is the cell cycle" never named the
/// cycle at all, though both words are in this row's key.
pub fn _mitosis_meiosis(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    v_named = self::_names(&[v_said.clone(), rt::k(K + 238).clone()])?;
    if rt::eq_str(&v_named, "meiosis") {
        return Ok(rt::k(K + 240).clone());
    }
    if rt::eq_str(&v_named, "cell cycle") {
        return Ok(rt::k(K + 242).clone());
    }
    return Ok(rt::k(K + 243).clone());
}
static SIG__mitosis_meiosis: rt::Sig = rt::Sig { name: "_mitosis_meiosis", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Three words one row, and the first sentence answers the one the line names. "what is
/// wavelength" and "what is amplitude" were both opening with the frequency sentence, which
/// never said the word asked about.
pub fn _frequency_wavelength_amplitude(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    v_named = self::_names(&[v_said.clone(), rt::k(K + 244).clone()])?;
    if rt::eq_str(&v_named, "wavelength") {
        return Ok(rt::k(K + 246).clone());
    }
    if rt::eq_str(&v_named, "amplitude") {
        return Ok(rt::k(K + 248).clone());
    }
    return Ok(rt::k(K + 249).clone());
}
static SIG__frequency_wavelength_amplitude: rt::Sig = rt::Sig { name: "_frequency_wavelength_amplitude", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The law the line names first, then the other two.
pub fn _newtons_laws(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_order = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_which = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o463 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o463) { o463 } else { rt::k(K + 0 /*  */).clone() } });
    }
    v_order = V::list(vec![rt::g(n::G__NEWTON_SECOND), rt::g(n::G__NEWTON_FIRST), rt::g(n::G__NEWTON_THIRD)]);
    v_match = rt::method(&rt::g(n::G__NEWTON_EACH), "search", &[rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 7 /*   */))?], &[])?;
    if rt::truthy(&v_match) {
        v_word = { let o465 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o465) { o465 } else { { let o464 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o464) { o464 } else { rt::method(&v_match, "group", &[V::Int(3)], &[])? } } } };
        v_which = rt::get(&rt::g(n::G__NEWTON_WORD), &v_word)?;
        if rt::eq(&v_which, &V::Int(0)) {
            v_order = V::list(vec![rt::g(n::G__NEWTON_FIRST), rt::g(n::G__NEWTON_SECOND), rt::g(n::G__NEWTON_THIRD)]);
        } else {
            if rt::eq(&v_which, &V::Int(2)) {
                v_order = V::list(vec![rt::g(n::G__NEWTON_THIRD), rt::g(n::G__NEWTON_SECOND), rt::g(n::G__NEWTON_FIRST)]);
            }
        }
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_order.clone()], &[])?);
}
static SIG__newtons_laws: rt::Sig = rt::Sig { name: "_newtons_laws", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Velocity is a speed with a direction, and a line that asks about velocity gets that first.
pub fn _speed_and_velocity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if (rt::eq_str(&self::_names(&[v_said.clone(), rt::k(K + 251).clone()])?, "velocity") && !rt::eq_str(&self::_names(&[v_said.clone(), rt::k(K + 253).clone()])?, "speed")) {
        return Ok(rt::k(K + 254).clone());
    }
    return Ok(rt::k(K + 255).clone());
}
static SIG__speed_and_velocity: rt::Sig = rt::Sig { name: "_speed_and_velocity", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A line about weathering and erosion, not a line asking what the weather is doing.
pub fn _the_rock_and_not_the_sky(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o466 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o466) { o466 } else { rt::k(K + 8).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_THE_ROCK))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::meets(&v_words, &rt::g(n::G_THE_SKY))?));
}
static SIG__the_rock_and_not_the_sky: rt::Sig = rt::Sig { name: "_the_rock_and_not_the_sky", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "what is the gulf stream" is the Atlantic one; "what is a stream" is a video service.
pub fn _the_ocean_current(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let o467 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o467) { o467 } else { rt::k(K + 8).clone() } };
    return Ok({ let o468 = V::Bool((rt::contains(&v_words, rt::k(K + 258 /* stream */))? && rt::contains(&v_words, rt::k(K + 257 /* gulf */))?)); if rt::truthy(&o468) { o468 } else { V::Bool(rt::contains(&v_words, rt::k(K + 256 /* atlantic */))?) } });
}
static SIG__the_ocean_current: rt::Sig = rt::Sig { name: "_the_ocean_current", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The supplement the line names is answered first; the habit is always the last word.
pub fn _sleep_supplements_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    let mut v_order = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 7 /*   */), &rt::lower(&{ let o470 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o470) { o470 } else { { let o469 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o469) { o469 } else { rt::k(K + 0 /*  */).clone() } } } })?)?, rt::k(K + 7 /*   */))?;
    'l472: for x471 in rt::iter(&rt::g(n::G__SLEEP_CHILD_WORDS))? {
        v_word = x471;
        if rt::contains(&v_clean, &v_word)? {
            return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[V::list(vec![rt::g(n::G__SLEEP_CHILD), rt::g(n::G__SLEEP_MAGNESIUM), rt::g(n::G__SLEEP_HABIT)])], &[])?);
        }
    }
    if (rt::contains(&v_clean, rt::k(K + 259 /* valerian */))? || rt::contains(&v_clean, rt::k(K + 85 /* herbal */))? || rt::contains(&v_clean, rt::k(K + 86 /* tea */))?) {
        v_order = V::tuple(vec![rt::g(n::G__SLEEP_VALERIAN), rt::g(n::G__SLEEP_MAGNESIUM), rt::g(n::G__SLEEP_GUMMIES)]);
    } else {
        if (rt::contains(&v_clean, rt::k(K + 260 /* gumm */))? || rt::contains(&v_clean, rt::k(K + 261 /* melatonin */))? || rt::contains(&v_clean, rt::k(K + 262 /* antihistamine */))?) {
            v_order = V::tuple(vec![rt::g(n::G__SLEEP_GUMMIES), rt::g(n::G__SLEEP_MAGNESIUM), rt::g(n::G__SLEEP_VALERIAN)]);
        } else {
            v_order = V::tuple(vec![rt::g(n::G__SLEEP_MAGNESIUM), rt::g(n::G__SLEEP_VALERIAN), rt::g(n::G__SLEEP_GUMMIES)]);
        }
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[rt::add(&v_order, &V::tuple(vec![rt::g(n::G__SLEEP_HABIT)]))?], &[])?);
}
static SIG__sleep_supplements_reply: rt::Sig = rt::Sig { name: "_sleep_supplements_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_HEADACHE_NO_DRUGS, rt::import_from(crate::knowledge::health::ID, "HEADACHE_NO_DRUGS")?);
    rt::gset(n::G_NO_DRUGS, rt::import_from(crate::knowledge::health::ID, "NO_DRUGS")?);
    rt::gset(n::G__owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_names_a_thing, rt::import_from(crate::knowledge::lookup::ID, "names_a_thing")?);
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_FEELING_WORDS, rt::import_from(crate::knowledge::lookup::ID, "FEELING_WORDS")?);
    rt::gset(n::G_IMPROVE, rt::import_from(crate::knowledge::lookup::ID, "IMPROVE")?);
    rt::gset(n::G_NOT_A_NOSE, rt::import_from(crate::knowledge::lookup::ID, "NOT_A_NOSE")?);
    rt::gset(n::G_ORIGIN_ASK, rt::import_from(crate::knowledge::lookup::ID, "ORIGIN_ASK")?);
    rt::gset(n::G_all_of, rt::import_from(crate::knowledge::lookup::ID, "all_of")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_a_count_for_the_box_or_the_dish, rt::import_from(crate::knowledge::lookup::ID, "not_a_count_for_the_box_or_the_dish")?);
    rt::gset(n::G_not_a_sleepy_body, rt::import_from(crate::knowledge::lookup::ID, "not_a_sleepy_body")?);
    rt::gset(n::G_not_the_flat_you_live_in, rt::import_from(crate::knowledge::lookup::ID, "not_the_flat_you_live_in")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 263).clone());
    rt::gset(n::G__ANOTHER_ADULTS_MEMORY, rt::pattern(rt::k(K + 264), &V::Int(0))?);
    rt::gset(n::G__A_CHILD, rt::k(K + 265).clone());
    rt::gset(n::G__SOMEBODY_ELSE_IS_THE_SUBJECT, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 266 /* \\b(?:my|his|her|our|their|the)\\s+(?:\\w+\\s+){0,2} */), &rt::g_checked(n::G__A_CHILD, "_A_CHILD")?)?, rt::k(K + 267 /* \\b| */))?, &rt::getattr(&rt::g_checked(n::G__ANOTHER_ADULTS_MEMORY, "_ANOTHER_ADULTS_MEMORY")?, "pattern")?)?, &V::Int(0))?);
    rt::gset(n::G__not_somebody_elses_memory, rt::def(&SIG__not_somebody_elses_memory, vec![], self::_not_somebody_elses_memory));
    rt::gset(n::G__NAMES_THE_ILLNESS, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G__MY_OWN_ERRAND, rt::pattern(rt::k(K + 269), &V::Int(0))?);
    rt::gset(n::G__the_speaker_forgot_to_do_it, rt::def(&SIG__the_speaker_forgot_to_do_it, vec![], self::_the_speaker_forgot_to_do_it));
    rt::gset(n::G__MONEY_OWED, rt::pattern(rt::k(K + 270), &V::Int(0))?);
    rt::gset(n::G__its_money_that_has_not_come_back, rt::def(&SIG__its_money_that_has_not_come_back, vec![], self::_its_money_that_has_not_come_back));
    rt::gset(n::G__A_HABIT_THING, rt::pattern(rt::k(K + 271), &V::Int(0))?);
    rt::gset(n::G__a_habit_without_the_illness, rt::def(&SIG__a_habit_without_the_illness, vec![], self::_a_habit_without_the_illness));
    rt::gset(n::G_DEFINITION_ASK, rt::k(K + 272).clone());
    rt::gset(n::G_GRAZERS, rt::k(K + 273).clone());
    rt::gset(n::G_PESTS_AND_CARE, rt::k(K + 274).clone());
    rt::gset(n::G_PLANT_CARE_AVOID, V::tuple({ let mut l473: Vec<V> = Vec::new();
    for x474 in rt::iter(&rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?)? {
    let v_word = x474;
    if !!rt::contains(rt::k(K + 275), &v_word)? { continue; }
    l473.push(v_word.clone());
    }
l473 }));
    rt::gset(n::G_WATERING, rt::k(K + 276).clone());
    rt::gset(n::G_MOONS, rt::k(K + 277).clone());
    rt::gset(n::G_LOW_MORNING, rt::k(K + 278).clone());
    rt::gset(n::G_WAKE_AT_NIGHT, rt::k(K + 279).clone());
    rt::gset(n::G_EARLY_HOUR, rt::k(K + 280).clone());
    rt::gset(n::G_STILL_ASLEEP, rt::k(K + 281).clone());
    rt::gset(n::G__dinosaurs, rt::def(&SIG__dinosaurs, vec![], self::_dinosaurs));
    rt::gset(n::G__FEELINGS, rt::k(K + 282).clone());
    rt::gset(n::G__KEYED_FEELINGS, V::tuple({ let mut l475: Vec<V> = Vec::new();
    for x476 in rt::iter(&rt::g_checked(n::G__FEELINGS, "_FEELINGS")?)? {
    let v_p = x476;
    if !!rt::contains(rt::k(K + 283), &v_p)? { continue; }
    l475.push(v_p.clone());
    }
l475 }));
    rt::gset(n::G__TIRED, rt::pattern(&rt::add(&rt::add(rt::k(K + 284 /* \\b( */), &rt::method(rt::k(K + 285 /* | */), "join", &[rt::g_checked(n::G__FEELINGS, "_FEELINGS")?], &[])?)?, rt::k(K + 286 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__names_the_feeling, rt::def(&SIG__names_the_feeling, vec![], self::_names_the_feeling));
    rt::gset(n::G__any_hit, rt::def(&SIG__any_hit, vec![], self::_any_hit));
    rt::gset(n::G_FELL_OUT, rt::pattern(rt::k(K + 287), &V::Int(0))?);
    rt::gset(n::G__a_fall_and_not_a_row, rt::def(&SIG__a_fall_and_not_a_row, vec![], self::_a_fall_and_not_a_row));
    rt::gset(n::G_STANDS_UP_THINGS, rt::pattern(rt::k(K + 288), &V::Int(0))?);
    rt::gset(n::G_PEOPLE_WHO_FALL, rt::pattern(rt::k(K + 289), &V::Int(0))?);
    rt::gset(n::G__a_person_who_falls, rt::def(&SIG__a_person_who_falls, vec![], self::_a_person_who_falls));
    rt::gset(n::G_A_FALL_VERB, rt::pattern(rt::k(K + 290 /* \\bf(?:all|alls|alling|ell|allen)\\b */), &V::Int(0))?);
    rt::gset(n::G_BEFORE_THE_FALL, rt::pattern(rt::k(K + 291), &V::Int(0))?);
    rt::gset(n::G_NOT_A_FALL_PHRASE, rt::pattern(rt::k(K + 292), &V::Int(0))?);
    rt::gset(n::G_PEOPLE_WHO_ARE_THE_SUBJECT, rt::getattr(&rt::g_checked(n::G_PEOPLE_WHO_FALL, "PEOPLE_WHO_FALL")?, "pattern")?);
    rt::gset(n::G_NOT_THE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 293))?], &[])?);
    rt::gset(n::G__a_thing_falls_not_a_person, rt::def(&SIG__a_thing_falls_not_a_person, vec![], self::_a_thing_falls_not_a_person));
    rt::gset(n::G__a_fall_a_person_had, rt::def(&SIG__a_fall_a_person_had, vec![], self::_a_fall_a_person_had));
    rt::gset(n::G_GRINDING_BABY, rt::k(K + 294).clone());
    rt::gset(n::G_GRINDING_ADULT, rt::k(K + 295).clone());
    rt::gset(n::G__SAME_OR_TWICE, rt::pattern(rt::k(K + 296 /* \\bsame\\b|\\bdifference\\b */), &V::Int(2))?);
    rt::gset(n::G__TWICE, rt::pattern(rt::k(K + 297 /* \\btwice\\b|\\bagain\\b|more than once */), &V::Int(2))?);
    rt::gset(n::G__cold_or_flu_verdict, rt::def(&SIG__cold_or_flu_verdict, vec![], self::_cold_or_flu_verdict));
    rt::gset(n::G_BABY_GRINDING, rt::k(K + 298).clone());
    rt::gset(n::G__HANGOVER_LENGTH, rt::k(K + 299).clone());
    rt::gset(n::G__HANGOVER_CURE, rt::k(K + 300).clone());
    rt::gset(n::G__HANGOVER_LENGTH_ASK, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G__hangover, rt::def(&SIG__hangover, vec![], self::_hangover));
    rt::gset(n::G__grinding, rt::def(&SIG__grinding, vec![], self::_grinding));
    rt::gset(n::G_GRINDING_WHAT, rt::k(K + 302).clone());
    rt::gset(n::G__WHAT_IS_IT, rt::k(K + 303).clone());
    rt::gset(n::G__asks_what_it_is, rt::def(&SIG__asks_what_it_is, vec![], self::_asks_what_it_is));
    rt::gset(n::G_NIGHT_CAUSE_TOPICS, rt::k(K + 304).clone());
    rt::gset(n::G_NIGHT_SYMPTOM, rt::k(K + 305).clone());
    rt::gset(n::G__night_waking, rt::def(&SIG__night_waking, vec![], self::_night_waking));
    rt::gset(n::G_NAMED_MOONS, rt::k(K + 306).clone());
    rt::gset(n::G__moons, rt::def(&SIG__moons, vec![], self::_moons));
    rt::gset(n::G_DISCOVERERS, rt::k(K + 307).clone());
    rt::gset(n::G_who_discovered, rt::def(&SIG_who_discovered, vec![], self::who_discovered));
    rt::gset(n::G_SLEEP_SAID, rt::pattern(rt::k(K + 308), &V::Int(2))?);
    rt::gset(n::G_SLEEP_NUMBER, rt::k(K + 309).clone());
    rt::gset(n::G_SLEEP_WORD, rt::k(K + 310).clone());
    rt::gset(n::G_SLEEP_TALK, rt::pattern(rt::k(K + 311 /* \\b(?:sleep|sleeping|slept|sleeps|bed|hours?)\\b */), &V::Int(2))?);
    rt::gset(n::G__sleep_said, rt::def(&SIG__sleep_said, vec![], self::_sleep_said));
    rt::gset(n::G__sleep_hours, rt::def(&SIG__sleep_hours, vec![], self::_sleep_hours));
    rt::gset(n::G_EYES_COST, rt::pattern(rt::k(K + 312), &V::Int(2))?);
    rt::gset(n::G__eyes_test, rt::def(&SIG__eyes_test, vec![], self::_eyes_test));
    rt::gset(n::G__MED_MISSED, rt::pattern(rt::k(K + 313), &V::Int(0))?);
    rt::gset(n::G__MED_DOUBLE, rt::pattern(rt::k(K + 314), &V::Int(0))?);
    rt::gset(n::G__MED_REPEAT, rt::pattern(rt::k(K + 315), &V::Int(0))?);
    rt::gset(n::G__MED_SUGAR, rt::pattern(rt::k(K + 316 /* \\b(diabetes|diabetic|insulin|hypo|blood sugar\\w*)\\b */), &V::Int(0))?);
    rt::gset(n::G__MED_CONFUSED, rt::pattern(rt::k(K + 317 /* \\b(confused|confusion|muddled|not himself|not herself)\\b */), &V::Int(0))?);
    rt::gset(n::G__MED_TABLET_MUDDLE, rt::pattern(rt::k(K + 318), &V::Int(0))?);
    rt::gset(n::G__MED_CONFUSED_NEW, rt::pattern(rt::k(K + 319), &V::Int(0))?);
    rt::gset(n::G__MED_TOO_MUCH, rt::pattern(rt::k(K + 320), &V::Int(0))?);
    rt::gset(n::G__MED_DOUBLE_ANSWER, rt::k(K + 321).clone());
    rt::gset(n::G__MED_BOX, rt::k(K + 322).clone());
    rt::gset(n::G__MED_ROUTINE, rt::k(K + 323).clone());
    rt::gset(n::G__MED_CONFUSED_ANSWER, rt::k(K + 324).clone());
    rt::gset(n::G__MED_TOOK_TWO, rt::k(K + 325).clone());
    rt::gset(n::G__PILL_SEX, rt::pattern(rt::k(K + 326), &V::Int(0))?);
    rt::gset(n::G__PILL_MINI, rt::pattern(rt::k(K + 327), &V::Int(0))?);
    rt::gset(n::G__missed_pill, rt::def(&SIG__missed_pill, vec![], self::_missed_pill));
    rt::gset(n::G__MED_RAN_OUT, rt::pattern(rt::k(K + 328), &V::Int(0))?);
    rt::gset(n::G__MED_CRITICAL, rt::pattern(rt::k(K + 329), &V::Int(0))?);
    rt::gset(n::G__MED_RAN_OUT_ANSWER, rt::k(K + 330).clone());
    rt::gset(n::G__MED_CRITICAL_ANSWER, rt::k(K + 331).clone());
    rt::gset(n::G__MED_THIRD, rt::pattern(rt::k(K + 332), &V::Int(0))?);
    rt::gset(n::G__MED_THIRD_PERSON, rt::pattern(rt::k(K + 333), &V::Int(0))?);
    rt::gset(n::G__MED_PATTERN, rt::k(K + 334).clone());
    rt::gset(n::G__MED_ANTIBIOTIC, rt::pattern(rt::k(K + 335 /* \\bantibiotics?\\b|\\bpenicillin\\b|\\bamoxicillin\\b */), &V::Int(0))?);
    rt::gset(n::G__MED_ANTIBIOTIC_ANSWER, rt::k(K + 336).clone());
    rt::gset(n::G__MED_INSULIN, rt::k(K + 337).clone());
    rt::gset(n::G__MED_SUGAR_LINE, rt::k(K + 338).clone());
    rt::gset(n::G__KEEP_ANY, rt::pattern(rt::k(K + 339), &V::Int(0))?);
    rt::gset(n::G__KEEP_LONG, rt::pattern(rt::k(K + 340), &V::Int(0))?);
    rt::gset(n::G__keep_taking, rt::def(&SIG__keep_taking, vec![], self::_keep_taking));
    rt::gset(n::G__missed_medication, rt::def(&SIG__missed_medication, vec![], self::_missed_medication));
    rt::gset(n::G__CAFFEINE_SYMPTOM, rt::k(K + 341).clone());
    rt::gset(n::G__CAFFEINE_COUNT, rt::pattern(rt::k(K + 342), &V::Int(0))?);
    rt::gset(n::G__caffeine_while_expecting, rt::def(&SIG__caffeine_while_expecting, vec![], self::_caffeine_while_expecting));
    rt::gset(n::G__KIDS_LINE, rt::k(K + 343).clone());
    rt::gset(n::G__KID_WORDS, rt::k(K + 344).clone());
    rt::gset(n::G__PRONOUN_SUBJECT, rt::pattern(rt::k(K + 345 /* \\b(she|he|they|him|her|them|his|hers)\\b */), &V::Int(0))?);
    rt::gset(n::G__child_in_chat, rt::def(&SIG__child_in_chat, vec![], self::_child_in_chat));
    rt::gset(n::G__per_day, rt::def(&SIG__per_day, vec![], self::_per_day));
    rt::gset(n::G__caffeine_limit, rt::def(&SIG__caffeine_limit, vec![], self::_caffeine_limit));
    rt::gset(n::G__CAFFEINE_LEAD, rt::k(K + 346).clone());
    rt::gset(n::G__CAFFEINE_TAIL, rt::k(K + 347).clone());
    rt::gset(n::G__CAFFEINE_DRINKS, rt::k(K + 348).clone());
    rt::gset(n::G__LIMIT_ASKS, rt::b(B::frozenset, &[rt::k(K + 349).clone()], &[])?);
    rt::gset(n::G__the_limit_for_the_drink_named, rt::def(&SIG__the_limit_for_the_drink_named, vec![], self::_the_limit_for_the_drink_named));
    rt::gset(n::G__TEEN_AGES, rt::k(K + 350).clone());
    rt::gset(n::G__TEEN_AGE_PHRASES, V::tuple({ let mut l477: Vec<V> = Vec::new();
    for x478 in rt::iter(&rt::g_checked(n::G__TEEN_AGES, "_TEEN_AGES")?)? {
    let v_age = x478;
    for x479 in rt::iter(rt::k(K + 351))? {
    let v_shape = x479;
    l477.push(rt::rem(&v_shape, &v_age)?);
    }
    }
l477 }));
    rt::gset(n::G__COLD_PREVENT, rt::k(K + 352).clone());
    rt::gset(n::G__COLD_HELP, rt::k(K + 353).clone());
    rt::gset(n::G__COLD_STOP, rt::k(K + 354).clone());
    rt::gset(n::G__COLD_NAMED, rt::k(K + 355).clone());
    rt::gset(n::G__cold_help, rt::def(&SIG__cold_help, vec![], self::_cold_help));
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 356).clone());
    rt::gset(n::G__UNIT_DAYS, rt::k(K + 357).clone());
    rt::gset(n::G__BARE_LENGTHS, rt::k(K + 358).clone());
    rt::gset(n::G__EVERY_DAY, rt::k(K + 359).clone());
    rt::gset(n::G__headache_days, rt::def(&SIG__headache_days, vec![], self::_headache_days));
    rt::gset(n::G_HEADACHE_DAYS, rt::k(K + 360).clone());
    rt::gset(n::G__headache_days_reply, rt::def(&SIG__headache_days_reply, vec![], self::_headache_days_reply));
    rt::gset(n::G__HEADACHE_AFTERNOON, rt::k(K + 361).clone());
    rt::gset(n::G__headache_reply, rt::def(&SIG__headache_reply, vec![], self::_headache_reply));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__HEAVY_PERIOD_WORDS, rt::k(K + 362).clone());
    rt::gset(n::G__PERIOD_CHANGE_WORDS, rt::k(K + 363).clone());
    rt::gset(n::G_PERIOD_CHANGE_REPLY, rt::k(K + 364).clone());
    rt::gset(n::G_NOT_THIS_PERSONS_PERIOD, rt::k(K + 365).clone());
    rt::gset(n::G__period_answer, rt::def(&SIG__period_answer, vec![], self::_period_answer));
    rt::gset(n::G_HICCUPS_BABY, rt::k(K + 366).clone());
    rt::gset(n::G_HICCUPS_BABY_AGAIN, rt::k(K + 367).clone());
    rt::gset(n::G__BABY_WORDS, rt::k(K + 368).clone());
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G__hiccups_remedy, rt::def(&SIG__hiccups_remedy, vec![], self::_hiccups_remedy));
    rt::gset(n::G_STEPS_PISA, rt::k(K + 369 /* The Leaning Tower of Pisa is 296 steps to the top. */).clone());
    rt::gset(n::G_STEPS_EMPIRE, rt::k(K + 370).clone());
    rt::gset(n::G_STEPS_PAULS, rt::k(K + 371 /* St Paul's dome is 528 steps. */).clone());
    rt::gset(n::G_STEPS_FLIGHT, rt::k(K + 372).clone());
    rt::gset(n::G_STEPS_TAIL, rt::k(K + 373).clone());
    rt::gset(n::G__steps_up_a_building, rt::def(&SIG__steps_up_a_building, vec![], self::_steps_up_a_building));
    rt::gset(n::G_STEPS_A_MILE, rt::k(K + 374).clone());
    rt::gset(n::G_STEPS_REPORT_WORDS, rt::k(K + 375).clone());
    rt::gset(n::G_STEPS_COUNT, rt::pattern(rt::k(K + 376 /* \\b(\\d{1,3},\\d{3}|\\d{4,5})\\b */), &V::Int(0))?);
    rt::gset(n::G__steps_in_a_distance, rt::def(&SIG__steps_in_a_distance, vec![], self::_steps_in_a_distance));
    rt::gset(n::G__A_FOOD_WORD, rt::k(K + 377 /* [a-z][a-z'-]*(?: [a-z][a-z'-]*){0,2} */).clone());
    rt::gset(n::G__HEARTBURN_REPORT_BEFORE, rt::pattern(&rt::add(&rt::add(rt::k(K + 284 /* \\b( */), &rt::g_checked(n::G__A_FOOD_WORD, "_A_FOOD_WORD")?)?, rt::k(K + 378))?, &V::Int(0))?);
    rt::gset(n::G__HEARTBURN_REPORT_AFTER, rt::pattern(&rt::add(&rt::add(rt::k(K + 379), &rt::g_checked(n::G__A_FOOD_WORD, "_A_FOOD_WORD")?)?, rt::k(K + 380 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G__HEARTBURN_NOT_A_FOOD, rt::b(B::frozenset, &[rt::k(K + 381).clone()], &[])?);
    rt::gset(n::G__heartburn_blames, rt::def(&SIG__heartburn_blames, vec![], self::_heartburn_blames));
    rt::gset(n::G__HEARTBURN_ANSWER, rt::k(K + 382).clone());
    rt::gset(n::G__HEARTBURN_BLAMED, rt::k(K + 383).clone());
    rt::gset(n::G__HEARTBURN_PREGNANT, rt::k(K + 384).clone());
    rt::gset(n::G__HEARTBURN_PILLS, rt::k(K + 385).clone());
    rt::gset(n::G__HEARTBURN_EAT, rt::k(K + 386).clone());
    rt::gset(n::G__HEARTBURN_EAT_WORDS, rt::k(K + 387).clone());
    rt::gset(n::G__HEARTBURN_PREGNANT_WORDS, rt::k(K + 388).clone());
    rt::gset(n::G__HEARTBURN_PILL_WORDS, rt::k(K + 389).clone());
    rt::gset(n::G__HEARTBURN_TABLETS_NOT_WORKING, rt::k(K + 390).clone());
    rt::gset(n::G__HEARTBURN_TREATMENT_WORDS, rt::k(K + 391).clone());
    rt::gset(n::G__HEARTBURN_TABLETS_WORDS, rt::k(K + 392).clone());
    rt::gset(n::G__HEARTBURN_NOT_WORKING_WORDS, rt::k(K + 393).clone());
    rt::gset(n::G__HEARTBURN_TEA, rt::k(K + 394).clone());
    rt::gset(n::G__HEARTBURN_TRIGGERS, rt::k(K + 395).clone());
    rt::gset(n::G__HEARTBURN_ASKS, V::tuple({ let mut l480: Vec<V> = Vec::new();
    for x481 in rt::iter(&rt::g_checked(n::G__HEARTBURN_TRIGGERS, "_HEARTBURN_TRIGGERS")?)? {
    let u482 = rt::unpack(&x481, 2)?;
    let v_words = u482[0].clone();
    let v__label = u482[1].clone();
    for x483 in rt::iter(&v_words)? {
    let v_word = x483;
    l480.push(v_word.clone());
    }
    }
l480 }));
    rt::gset(n::G__HEARTBURN_WHY, rt::k(K + 396).clone());
    rt::gset(n::G__HEARTBURN_WHICH, rt::k(K + 397).clone());
    rt::gset(n::G__heartburn, rt::def(&SIG__heartburn, vec![], self::_heartburn));
    rt::gset(n::G__freezing_point, rt::def(&SIG__freezing_point, vec![], self::_freezing_point));
    rt::gset(n::G_WATER_FREEZES, rt::k(K + 398).clone());
    rt::gset(n::G_CALORIE_WORDS, rt::k(K + 399).clone());
    rt::gset(n::G_TIME_WORDS, rt::k(K + 400).clone());
    rt::gset(n::G_STEPS_PER_MILE, V::Float(2000.0));
    rt::gset(n::G_STEPS_PER_KM, V::Float(1250.0));
    rt::gset(n::G__step_count_said, rt::def(&SIG__step_count_said, vec![V::Undef, V::Int(10000)], self::_step_count_said));
    rt::gset(n::G__steps_from_a_distance, rt::def(&SIG__steps_from_a_distance, vec![], self::_steps_from_a_distance));
    rt::gset(n::G__steps_from_a_time, rt::def(&SIG__steps_from_a_time, vec![], self::_steps_from_a_time));
    rt::gset(n::G__steps_calories, rt::def(&SIG__steps_calories, vec![], self::_steps_calories));
    rt::gset(n::G__duration_phrase, rt::def(&SIG__duration_phrase, vec![], self::_duration_phrase));
    rt::gset(n::G__round_steps, rt::def(&SIG__round_steps, vec![], self::_round_steps));
    rt::gset(n::G__said_steps, rt::def(&SIG__said_steps, vec![], self::_said_steps));
    rt::gset(n::G__steps_in_a_time, rt::def(&SIG__steps_in_a_time, vec![], self::_steps_in_a_time));
    rt::gset(n::G_BLANK_WORDS, rt::k(K + 401).clone());
    rt::gset(n::G__forgetting, rt::def(&SIG__forgetting, vec![], self::_forgetting));
    rt::gset(n::G__SOMETHING_IN_THE_HAIR, rt::k(K + 402).clone());
    rt::gset(n::G__HAIR_NOT_ON_A_HEAD, rt::k(K + 403).clone());
    rt::gset(n::G__SMOKE_IS_NOT_A_HABIT, rt::k(K + 404).clone());
    rt::gset(n::G__asks_about_itching, rt::def(&SIG__asks_about_itching, vec![], self::_asks_about_itching));
    rt::gset(n::G__not_about_itching, rt::def(&SIG__not_about_itching, vec![], self::_not_about_itching));
    rt::gset(n::G_WHAT_IS_IT, rt::k(K + 405).clone());
    rt::gset(n::G_BODY_WHAT, rt::k(K + 406).clone());
    rt::gset(n::G__SUN_FACTORS, rt::k(K + 407).clone());
    rt::gset(n::G__a_factor_question_without_the_sun, rt::def(&SIG__a_factor_question_without_the_sun, vec![], self::_a_factor_question_without_the_sun));
    rt::gset(n::G__a_burn_without_the_sun, rt::def(&SIG__a_burn_without_the_sun, vec![], self::_a_burn_without_the_sun));
    rt::gset(n::G_DIZZY_SPELL, rt::k(K + 408).clone());
    rt::gset(n::G__a_dizzy_spell, rt::def(&SIG__a_dizzy_spell, vec![], self::_a_dizzy_spell));
    rt::gset(n::G_POUNDS_THAT_ARE_MONEY, rt::pattern(rt::k(K + 409), &V::Int(2))?);
    rt::gset(n::G__the_pounds_are_weight, rt::def(&SIG__the_pounds_are_weight, vec![], self::_the_pounds_are_weight));
    rt::gset(n::G_AN_AMOUNT_OF_IT, rt::pattern(rt::k(K + 410 /* \\bhow (?:much|many|long|often)\\b */), &V::Int(2))?);
    rt::gset(n::G_WHAT_IS_REMEMBERED, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G_LOSING_SOMETHING_ELSE, rt::pattern(rt::k(K + 412), &V::Int(2))?);
    rt::gset(n::G__an_amount_of_losing, rt::def(&SIG__an_amount_of_losing, vec![], self::_an_amount_of_losing));
    rt::gset(n::G__WHAT_WATER_IS, rt::k(K + 413).clone());
    rt::gset(n::G_WATER_IS_THE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 414))?], &[])?);
    rt::gset(n::G__water_is_the_subject, rt::def(&SIG__water_is_the_subject, vec![], self::_water_is_the_subject));
    rt::gset(n::G__COLD_FOOD, rt::pattern(rt::k(K + 415), &V::Int(2))?);
    rt::gset(n::G__not_a_food_cold, rt::def(&SIG__not_a_food_cold, vec![], self::_not_a_food_cold));
    rt::gset(n::G__A_AGE, rt::pattern(rt::k(K + 416), &V::Int(0))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__A_NUMBER_WORDS, rt::k(K + 417).clone());
    rt::gset(n::G__A_WORRY, rt::pattern(rt::k(K + 418), &V::Int(0))?);
    rt::gset(n::G__BABY_SLEEP_BANDS, rt::k(K + 419).clone());
    rt::gset(n::G__BABY_SLEEP_TAIL, rt::k(K + 420).clone());
    rt::gset(n::G__BABY_SLEEP_PLAIN, rt::add(rt::k(K + 421), &rt::g_checked(n::G__BABY_SLEEP_TAIL, "_BABY_SLEEP_TAIL")?)?);
    rt::gset(n::G__BABY_SLEEP_TAIL_UNDER_MONTHS, V::Float(12.0));
    rt::gset(n::G__the_age_in_months, rt::def(&SIG__the_age_in_months, vec![], self::_the_age_in_months));
    rt::gset(n::G__a_baby_sleep_reply, rt::def(&SIG__a_baby_sleep_reply, vec![], self::_a_baby_sleep_reply));
    rt::gset(n::G__the_baby_sleep_tail, rt::def(&SIG__the_baby_sleep_tail, vec![], self::_the_baby_sleep_tail));
    rt::gset(n::G_FEMUR_RECORD, rt::k(K + 422).clone());
    rt::gset(n::G_STAPES_RECORD, rt::k(K + 423).clone());
    rt::gset(n::G_ENAMEL_RECORD, rt::k(K + 424).clone());
    rt::gset(n::G_TEETH_RECORD, rt::k(K + 425).clone());
    rt::gset(n::G_MUSCLES_RECORD, rt::k(K + 426).clone());
    rt::gset(n::G_FINGERPRINT_RECORD, rt::k(K + 427).clone());
    rt::gset(n::G_FEMUR_LENGTH, rt::k(K + 428).clone());
    rt::gset(n::G_FEMUR_BIGGEST, rt::k(K + 429).clone());
    rt::gset(n::G_SARTORIUS_RECORD, rt::k(K + 430).clone());
    rt::gset(n::G_STRONGEST_MUSCLE, rt::k(K + 431).clone());
    rt::gset(n::G_GLUTEUS_RECORD, rt::k(K + 432).clone());
    rt::gset(n::G__GENERIC_PARTS, rt::k(K + 433).clone());
    rt::gset(n::G__FINGER_WORDS, rt::k(K + 434).clone());
    rt::gset(n::G__SAYS_A_BODY, rt::k(K + 435).clone());
    rt::gset(n::G__AN_ANIMAL, rt::k(K + 436).clone());
    rt::gset(n::G_BODY_RECORDS, V::tuple(vec![V::tuple(vec![rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::g_checked(n::G_FEMUR_RECORD, "FEMUR_RECORD")?]), V::tuple(vec![rt::k(K + 437).clone(), rt::k(K + 439).clone(), rt::g_checked(n::G_FEMUR_BIGGEST, "FEMUR_BIGGEST")?]), V::tuple(vec![rt::k(K + 437).clone(), rt::k(K + 440).clone(), rt::g_checked(n::G_FEMUR_LENGTH, "FEMUR_LENGTH")?]), V::tuple(vec![rt::k(K + 441).clone(), rt::k(K + 442).clone(), rt::g_checked(n::G_STAPES_RECORD, "STAPES_RECORD")?]), V::tuple(vec![rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::g_checked(n::G_ENAMEL_RECORD, "ENAMEL_RECORD")?]), V::tuple(vec![rt::k(K + 445).clone(), rt::k(K + 446).clone(), rt::g_checked(n::G_TEETH_RECORD, "TEETH_RECORD")?]), V::tuple(vec![rt::k(K + 447).clone(), rt::k(K + 448).clone(), rt::g_checked(n::G_SARTORIUS_RECORD, "SARTORIUS_RECORD")?]), V::tuple(vec![rt::k(K + 447).clone(), rt::k(K + 449).clone(), rt::g_checked(n::G_STRONGEST_MUSCLE, "STRONGEST_MUSCLE")?]), V::tuple(vec![rt::k(K + 447).clone(), rt::k(K + 450).clone(), rt::g_checked(n::G_GLUTEUS_RECORD, "GLUTEUS_RECORD")?]), V::tuple(vec![rt::k(K + 447).clone(), rt::k(K + 451).clone(), rt::g_checked(n::G_MUSCLES_RECORD, "MUSCLES_RECORD")?]), V::tuple(vec![rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::g_checked(n::G_FINGERPRINT_RECORD, "FINGERPRINT_RECORD")?])]));
    rt::gset(n::G__RECORD_ASK, rt::k(K + 454).clone());
    rt::gset(n::G__what_the_body_is_like, rt::def(&SIG__what_the_body_is_like, vec![], self::_what_the_body_is_like));
    rt::gset(n::G__the_body_record_key, rt::def(&SIG__the_body_record_key, vec![], self::_the_body_record_key));
    rt::gset(n::G__A_A_COLD, rt::pattern(rt::k(K + 455 /* \\bcolds?\\b|\\bflu\\b|\\bsniffles?\\b */), &V::Int(0))?);
    rt::gset(n::G_HAYFEVER_ADVICE, rt::k(K + 456).clone());
    rt::gset(n::G__hayfever_or_a_cold, rt::def(&SIG__hayfever_or_a_cold, vec![], self::_hayfever_or_a_cold));
    rt::gset(n::G__VOLCANO_CAUSE, rt::pattern(rt::k(K + 457), &V::Int(2))?);
    rt::gset(n::G__VOLCANO_BUILD, rt::pattern(rt::k(K + 458), &V::Int(2))?);
    rt::gset(n::G__not_a_volcano_build, rt::def(&SIG__not_a_volcano_build, vec![], self::_not_a_volcano_build));
    rt::gset(n::G__SITTING_KIT, rt::b(B::frozenset, &[rt::k(K + 459).clone()], &[])?);
    rt::gset(n::G__A_PLACE_SHAPED, rt::k(K + 460).clone());
    rt::gset(n::G__a_place_for_the_kit, rt::def(&SIG__a_place_for_the_kit, vec![], self::_a_place_for_the_kit));
    rt::gset(n::G__ICE_WHEN, rt::pattern(rt::k(K + 461), &V::Int(2))?);
    rt::gset(n::G__how_long_ice_takes, rt::def(&SIG__how_long_ice_takes, vec![], self::_how_long_ice_takes));
    rt::gset(n::G__BRUISE_PLAIN, rt::k(K + 462).clone());
    rt::gset(n::G__BRUISE_SPREADING, rt::k(K + 463).clone());
    rt::gset(n::G__BRUISE_FASTER, rt::k(K + 464).clone());
    rt::gset(n::G__BRUISE_STAYS, rt::k(K + 465).clone());
    rt::gset(n::G__BRUISE_HURTS, rt::k(K + 466).clone());
    rt::gset(n::G__BRUISE_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 467).clone(), rt::g_checked(n::G__BRUISE_SPREADING, "_BRUISE_SPREADING")?]), V::tuple(vec![rt::k(K + 468).clone(), rt::g_checked(n::G__BRUISE_STAYS, "_BRUISE_STAYS")?]), V::tuple(vec![rt::k(K + 469).clone(), rt::g_checked(n::G__BRUISE_HURTS, "_BRUISE_HURTS")?]), V::tuple(vec![rt::k(K + 470).clone(), rt::g_checked(n::G__BRUISE_FASTER, "_BRUISE_FASTER")?])]));
    rt::gset(n::G__the_bruise_answer, rt::def(&SIG__the_bruise_answer, vec![], self::_the_bruise_answer));
    rt::gset(n::G__the_backs_are_a_body, rt::def(&SIG__the_backs_are_a_body, vec![], self::_the_backs_are_a_body));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i484: Vec<V> = Vec::new();
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 471 /* sky-blue */).clone(), rt::k(K + 472).clone(), rt::k(K + 473).clone(), rt::k(K + 474).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 475 /* sky-dark */).clone(), rt::k(K + 476).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 479 /* sky-green */).clone(), rt::k(K + 480).clone(), rt::k(K + 481).clone(), rt::k(K + 478).clone(), V::Int(0), rt::k(K + 482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* gas-flame-blue */).clone(), rt::k(K + 484).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 487 /* sunset-red */).clone(), rt::k(K + 488).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 491 /* moon-size */).clone(), rt::k(K + 492).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 495 /* sun-times */).clone(), rt::k(K + 496).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 499 /* sunrise-east */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 503 /* space-dark */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 506 /* sun-hot */).clone(), rt::k(K + 507).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone(), V::Int(2), rt::k(K + 510).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* lava-hot */).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 514 /* sun-distance */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 517 /* universe-size */).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 520 /* popcorn-pop */).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* black-hole */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 526 /* supernova */).clone(), rt::k(K + 527).clone(), rt::k(K + 528).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 529 /* galaxy */).clone(), rt::k(K + 530).clone(), rt::k(K + 531).clone(), rt::k(K + 532).clone(), V::Int(0), rt::k(K + 533).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 534 /* milky-way */).clone(), rt::k(K + 535).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone(), V::Int(0), rt::k(K + 538).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* satellite */).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), rt::k(K + 542).clone(), V::Int(0), rt::k(K + 543).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 544 /* planets-orbit */).clone(), rt::k(K + 545).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), V::Int(0), rt::k(K + 548).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* moon-follows */).clone(), rt::k(K + 550).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), V::Int(0), rt::k(K + 553).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 554 /* gravity-space */).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), rt::k(K + 557).clone(), V::Int(0), rt::k(K + 558).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 559 /* speed-of-light */).clone(), rt::k(K + 560).clone(), rt::k(K + 561).clone(), rt::k(K + 562).clone(), V::Int(0), rt::k(K + 563).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 564 /* star-twinkle */).clone(), rt::k(K + 565).clone(), rt::k(K + 566).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 567).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 568 /* north-star */).clone(), rt::k(K + 569).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), V::Int(0), rt::k(K + 572).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 573 /* summer-hot */).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), V::Int(0), rt::k(K + 577).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 578 /* moons */).clone(), rt::k(K + 579).clone(), rt::g(n::G__moons), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 580).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 581 /* weather-climate */).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 584 /* ice-floats */).clone(), rt::k(K + 585).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 588 /* ocean-blue */).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 592 /* sea-salty */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* stroke-signs */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* tinnitus */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::k(K + 603).clone(), V::Int(0), rt::k(K + 604).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 605 /* cough-lasting */).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone(), rt::k(K + 608).clone(), V::Int(2), rt::k(K + 609).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 610 /* verruca-pharmacy */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), V::Int(0), rt::k(K + 614).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 615 /* athletes-foot-itch */).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), V::Int(0), rt::k(K + 619).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* flu-jab */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::Int(0), rt::k(K + 624).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 625 /* teeth-check */).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), rt::k(K + 628).clone(), V::Int(0), rt::k(K + 629).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 630 /* period-pain */).clone(), rt::k(K + 631).clone(), rt::g(n::G__period_answer), rt::k(K + 632).clone(), V::Int(0), rt::k(K + 633).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 634 /* blocked-nose-lining */).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 639 /* vitamins-with-food */).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), V::Int(0), rt::k(K + 643).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 644 /* stiff-neck */).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), V::Int(0), rt::k(K + 648).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 649 /* clockwork */).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 653 /* earthquakes */).clone(), rt::k(K + 654).clone(), rt::k(K + 655).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 656 /* volcanoes */).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_volcano_build), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 660 /* lightning */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 663 /* thunder */).clone(), V::tuple(vec![rt::k(K + 663 /* thunder */).clone(), rt::add(rt::k(K + 664), &rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?)?]), rt::k(K + 665).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 666 /* honey */).clone(), V::tuple(vec![rt::k(K + 666 /* honey */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 667).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 668 /* paper */).clone(), V::tuple(vec![rt::k(K + 668 /* paper */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 669).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 670 /* electricity-made */).clone(), V::tuple(vec![rt::k(K + 671).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 672).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 673 /* glass */).clone(), V::tuple(vec![rt::k(K + 673 /* glass */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 674).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 675 /* chocolate */).clone(), V::tuple(vec![rt::k(K + 675 /* chocolate */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 676).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 677 /* milk-made */).clone(), V::tuple(vec![rt::k(K + 678 /* milk */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 679).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 680 /* eggs */).clone(), V::tuple(vec![rt::k(K + 680 /* eggs */).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 681).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 682 /* water */).clone(), V::tuple(vec![rt::k(K + 683).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 684).clone(), rt::k(K + 685).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 686 /* bread */).clone(), V::tuple(vec![rt::k(K + 687).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 688).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 689 /* salt */).clone(), V::tuple(vec![rt::k(K + 690).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 691).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 692 /* petrol */).clone(), V::tuple(vec![rt::k(K + 693).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 694).clone(), rt::k(K + 695).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 86 /* tea */).clone(), V::tuple(vec![rt::k(K + 696).clone(), rt::add(&rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?, rt::k(K + 697))?]), rt::k(K + 698).clone(), rt::k(K + 699).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 87 /* coffee */).clone(), V::tuple(vec![rt::k(K + 700).clone(), rt::add(&rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?, rt::k(K + 701))?]), rt::k(K + 702).clone(), rt::k(K + 703).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 704 /* wine */).clone(), V::tuple(vec![rt::k(K + 705).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 706).clone(), rt::k(K + 707).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 708 /* cheese */).clone(), V::tuple(vec![rt::k(K + 709).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 710).clone(), rt::k(K + 711).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 712 /* steel */).clone(), V::tuple(vec![rt::k(K + 713).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 714).clone(), rt::k(K + 715).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 716 /* plastic */).clone(), V::tuple(vec![rt::k(K + 717).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 718).clone(), rt::k(K + 719).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 720 /* rubber */).clone(), V::tuple(vec![rt::k(K + 721).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 722).clone(), rt::k(K + 723).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 724 /* wool */).clone(), V::tuple(vec![rt::k(K + 725).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 726).clone(), rt::k(K + 727).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 728 /* cotton */).clone(), V::tuple(vec![rt::k(K + 729).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 730).clone(), rt::k(K + 731).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 732 /* silk */).clone(), V::tuple(vec![rt::k(K + 733).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 734).clone(), rt::k(K + 735).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 736 /* sugar */).clone(), V::tuple(vec![rt::k(K + 737).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 738).clone(), rt::k(K + 739).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 740 /* olive-oil */).clone(), V::tuple(vec![rt::k(K + 741).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 742).clone(), rt::k(K + 743).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 744 /* rice */).clone(), V::tuple(vec![rt::k(K + 745).clone(), rt::add(&rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?, rt::k(K + 746))?]), rt::k(K + 747).clone(), rt::k(K + 748).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 749 /* bananas */).clone(), V::tuple(vec![rt::k(K + 750).clone(), rt::add(&rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?, rt::k(K + 751))?]), rt::k(K + 752).clone(), rt::k(K + 753).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 754 /* apples */).clone(), V::tuple(vec![rt::k(K + 755).clone(), rt::add(&rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?, rt::k(K + 756))?]), rt::k(K + 757).clone(), rt::k(K + 758).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* vanilla */).clone(), V::tuple(vec![rt::k(K + 760).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 761).clone(), rt::k(K + 762).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 763 /* leather */).clone(), V::tuple(vec![rt::k(K + 764).clone(), rt::g_checked(n::G_ORIGIN_ASK, "ORIGIN_ASK")?]), rt::k(K + 765).clone(), rt::k(K + 766).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 767 /* rain */).clone(), rt::k(K + 768).clone(), rt::k(K + 769).clone(), rt::k(K + 770).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 771 /* metal-cold */).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 774 /* soap */).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* static */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* magnets */).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 784 /* magnet-what */).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), V::Int(0), rt::k(K + 788).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 789 /* electricity */).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 792 /* sound-travel */).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 795).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 796 /* plane-fly */).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 799).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 800 /* gravity */).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 803 /* atoms */).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 806 /* dna */).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 809 /* cell-what */).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone(), rt::k(K + 812).clone(), V::Int(0), rt::k(K + 813).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 814 /* evolution */).clone(), rt::k(K + 815).clone(), rt::k(K + 816).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 817 /* vaccines */).clone(), rt::k(K + 818).clone(), rt::k(K + 819).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 820 /* how-seeds-form */).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 824 /* plants-make-food */).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), rt::add(&rt::g_checked(n::G_GRAZERS, "GRAZERS")?, &rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* photosynthesis */).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 830 /* oxygen-source */).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 833 /* plant-roots */).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone(), rt::k(K + 836).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 837 /* plant-sunlight */).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), rt::add(&rt::add(rt::k(K + 840), &rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?)?, rt::k(K + 841))?, V::Int(0), rt::k(K + 842).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 843 /* plant-soil */).clone(), rt::k(K + 844).clone(), rt::k(K + 845).clone(), rt::add(&rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?, rt::k(K + 846))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 847 /* plant-leaves-curl */).clone(), rt::k(K + 848).clone(), rt::k(K + 849).clone(), rt::add(&rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?, rt::k(K + 850))?, V::Int(0), rt::k(K + 851).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* tomato-sun */).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), V::Int(0), rt::k(K + 856).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 857 /* plant-not-growing */).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), rt::add(&rt::g_checked(n::G_PLANT_CARE_AVOID, "PLANT_CARE_AVOID")?, rt::k(K + 860))?, V::Int(0), rt::k(K + 861).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 862 /* houseplant-feed-growing */).clone(), rt::k(K + 863).clone(), rt::k(K + 864).clone(), rt::k(K + 865).clone(), V::Int(0), rt::k(K + 866).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 867 /* compost-mould */).clone(), rt::k(K + 868).clone(), rt::k(K + 869).clone(), rt::add(&rt::g_checked(n::G_PESTS_AND_CARE, "PESTS_AND_CARE")?, rt::k(K + 870))?, V::Int(0), rt::k(K + 871).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* seeds-grow */).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), rt::k(K + 875).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* green-plants */).clone(), rt::k(K + 877).clone(), rt::k(K + 878).clone(), rt::add(&rt::g_checked(n::G_GRAZERS, "GRAZERS")?, rt::k(K + 879))?, V::Int(0), rt::k(K + 840).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 880 /* dreams */).clone(), rt::k(K + 881).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 884 /* yawn */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 887 /* hiccups */).clone(), rt::k(K + 888).clone(), rt::g(n::G__hiccups_remedy), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 889 /* hiccups-baby */).clone(), V::tuple(vec![rt::g_checked(n::G__BABY_WORDS, "_BABY_WORDS")?, rt::k(K + 890).clone()]), rt::g_checked(n::G_HICCUPS_BABY, "HICCUPS_BABY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 891 /* hiccups-why */).clone(), V::tuple(vec![rt::k(K + 892).clone(), rt::add(rt::k(K + 893), &rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?)?]), rt::k(K + 894).clone(), rt::k(K + 895).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 896 /* goosebumps */).clone(), rt::k(K + 897).clone(), rt::k(K + 898).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.extend(rt::collect(&V::list({ let mut l485: Vec<V> = Vec::new();
    for x486 in rt::iter(&rt::method(&rt::g_checked(n::G_BODY_WHAT, "BODY_WHAT")?, "items", &[], &[])?)? {
    let u487 = rt::unpack(&x486, 2)?;
    let v_name = u487[0].clone();
    let u488 = rt::unpack(&u487[1], 4)?;
    let v_words = u488[0].clone();
    let v_asks = u488[1].clone();
    let v_reply = u488[2].clone();
    let v_avoid = u488[3].clone();
    l485.push(crate::knowledge::lookup::entry(&[{ let mut s489 = String::new(); s489.push_str("body-what-"); rt::push_str(&mut s489, &v_name); V::from(s489) }, V::tuple(vec![v_words.clone(), rt::add(&rt::g_checked(n::G_WHAT_IS_IT, "WHAT_IS_IT")?, &v_asks)?]), v_reply.clone(), v_avoid.clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), if rt::eq_str(&v_name, "scab") { rt::g(n::G__not_about_itching) } else { V::None }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l485 }))?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 900 /* body-what-scab-itch */).clone(), rt::k(K + 901).clone(), rt::k(K + 902).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 903 /* hair-wash-how */).clone(), rt::k(K + 904).clone(), rt::k(K + 905).clone(), rt::k(K + 906).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 907 /* curly-hair */).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), rt::k(K + 910).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 911 /* hair-wash */).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), rt::k(K + 914).clone(), V::Int(0), rt::k(K + 915).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 916 /* hair-ask-for */).clone(), rt::k(K + 917).clone(), rt::k(K + 918).clone(), rt::k(K + 919).clone(), V::Int(0), rt::k(K + 920).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 921 /* hair-brush */).clone(), rt::k(K + 922).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), V::Int(0), rt::k(K + 925).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 926 /* wet-hair-at-night */).clone(), rt::k(K + 927).clone(), rt::k(K + 928).clone(), rt::k(K + 929).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 930 /* wash-a-body */).clone(), rt::k(K + 931).clone(), rt::k(K + 932).clone(), rt::k(K + 933).clone(), V::Int(1), rt::k(K + 934).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 935 /* hair-cut */).clone(), rt::k(K + 936).clone(), rt::k(K + 937).clone(), rt::add(&rt::add(rt::k(K + 938), &rt::g_checked(n::G__HAIR_NOT_ON_A_HEAD, "_HAIR_NOT_ON_A_HEAD")?)?, &rt::g_checked(n::G__SOMETHING_IN_THE_HAIR, "_SOMETHING_IN_THE_HAIR")?)?, V::Int(0), rt::k(K + 939).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 940 /* hair-split-ends */).clone(), rt::k(K + 941).clone(), rt::k(K + 942).clone(), rt::add(&rt::add(rt::k(K + 943), &rt::g_checked(n::G__HAIR_NOT_ON_A_HEAD, "_HAIR_NOT_ON_A_HEAD")?)?, &rt::g_checked(n::G__SOMETHING_IN_THE_HAIR, "_SOMETHING_IN_THE_HAIR")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 944 /* hair-cut-yourself */).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), V::Int(1), rt::k(K + 948).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 949 /* hair-grow */).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), rt::k(K + 952).clone(), V::Int(0), rt::k(K + 953).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 954 /* shower-often */).clone(), rt::k(K + 955).clone(), rt::k(K + 956).clone(), rt::k(K + 957).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* grey-hair */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), V::Int(2), rt::k(K + 962).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 963 /* gone-grey */).clone(), rt::k(K + 964).clone(), rt::k(K + 960).clone(), rt::k(K + 965).clone(), V::Int(2), rt::k(K + 966).clone(), rt::k(K + 966).clone(), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 967 /* blood-red */).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* fridge */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* birds-fly */).clone(), rt::k(K + 975).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 978 /* antibiotics */).clone(), rt::k(K + 979).clone(), rt::k(K + 980).clone(), rt::k(K + 981).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 982 /* plant-up */).clone(), rt::k(K + 983).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 986 /* climate-change */).clone(), rt::k(K + 987).clone(), rt::k(K + 988).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 989 /* sun-yellow */).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 992).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 993 /* sun-age */).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 996).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 997 /* stars-night */).clone(), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1000).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1001 /* moon-horizon */).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1004).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1005 /* mountain-cold */).clone(), rt::k(K + 1006).clone(), rt::k(K + 1007).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1008).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1009 /* earth-age */).clone(), rt::k(K + 1010).clone(), rt::k(K + 1011).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1012).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1013 /* earth-spin */).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1016).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1017 /* fish-breathe */).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1020).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1021 /* birds-migrate */).clone(), rt::k(K + 1022).clone(), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), V::Int(2), rt::k(K + 1025).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* virus-bacteria */).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1029).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* virus-what */).clone(), rt::k(K + 1031).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), V::Int(0), rt::k(K + 1034).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1035 /* bacteria-what */).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), rt::k(K + 1038).clone(), V::Int(0), rt::k(K + 1039).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1040 /* antibiotics-cold */).clone(), rt::k(K + 1041).clone(), rt::k(K + 1042).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1043).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1044 /* cold-remedy */).clone(), rt::k(K + 1045).clone(), rt::g(n::G__cold_help), rt::k(K + 1046).clone(), V::Int(1), rt::k(K + 1047).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_food_cold), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* colds-repeated */).clone(), rt::k(K + 1049).clone(), rt::k(K + 1050).clone(), rt::k(K + 1051).clone(), V::Int(1), rt::k(K + 1052).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_the_flat_you_live_in), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1053 /* ageing */).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1057 /* sneeze-sun */).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1060).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1061 /* sneeze-why */).clone(), rt::k(K + 1062).clone(), rt::k(K + 1063).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1064).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1065 /* ears-pop */).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), rt::k(K + 1068).clone(), V::Int(2), rt::k(K + 1069).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1070 /* brain-freeze */).clone(), rt::k(K + 1071).clone(), rt::k(K + 1072).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 1073).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1074 /* freckles-why */).clone(), rt::k(K + 1075).clone(), rt::k(K + 1076).clone(), rt::k(K + 1077).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1078 /* deja-vu-why */).clone(), rt::k(K + 1079).clone(), rt::k(K + 1080).clone(), rt::k(K + 1081).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1082 /* forgetting-why */).clone(), V::tuple(vec![rt::k(K + 1083).clone(), rt::add(rt::k(K + 1084), &rt::g_checked(n::G_BLANK_WORDS, "BLANK_WORDS")?)?]), rt::g(n::G__forgetting), rt::k(K + 1085).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_amount_of_losing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1086 /* remember-the-birthdays */).clone(), rt::k(K + 1087).clone(), rt::g(n::G__forgetting), rt::k(K + 1088).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1089 /* pruney-fingers */).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), V::Int(0), rt::k(K + 1093).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1094 /* morning-breath */).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), rt::k(K + 1097).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1098 /* dark-circles */).clone(), rt::k(K + 1099).clone(), rt::k(K + 1100).clone(), rt::k(K + 1101).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1102 /* sleepy-after-eating */).clone(), rt::k(K + 1103).clone(), rt::k(K + 1104).clone(), rt::k(K + 1105).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1106 /* laughter-why */).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), rt::k(K + 1109).clone(), V::Int(0), rt::k(K + 1110).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1111 /* stomach-growl */).clone(), rt::k(K + 1112).clone(), rt::k(K + 1113).clone(), rt::k(K + 1114).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1115 /* shiver */).clone(), rt::k(K + 1116).clone(), rt::k(K + 1117).clone(), rt::k(K + 1118).clone(), V::Int(2), rt::k(K + 1119).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1120 /* pins-needles */).clone(), rt::k(K + 1121).clone(), rt::k(K + 1122).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1123).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1124 /* spicy-burn */).clone(), rt::k(K + 1125).clone(), rt::k(K + 1126).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1127).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1128 /* blush */).clone(), rt::k(K + 1129).clone(), rt::k(K + 1130).clone(), rt::k(K + 1131).clone(), V::Int(0), rt::k(K + 1132).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1133 /* butterflies */).clone(), rt::k(K + 1134).clone(), rt::k(K + 1135).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1136).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* dizzy-standing */).clone(), rt::k(K + 1138).clone(), rt::k(K + 1139).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1140).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1141 /* dizzy-spell */).clone(), rt::k(K + 1142).clone(), rt::g(n::G__a_dizzy_spell), rt::k(K + 1143).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1144 /* falls-elderly */).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), rt::k(K + 1147).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_fall_a_person_had), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1148 /* bones */).clone(), rt::k(K + 1149).clone(), rt::k(K + 1150).clone(), rt::k(K + 1151).clone(), V::Int(0), rt::k(K + 1152).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1153 /* body-record */).clone(), V::tuple(vec![self::_the_body_record_key(&[])?, rt::g_checked(n::G__RECORD_ASK, "_RECORD_ASK")?]), rt::g(n::G__what_the_body_is_like), rt::k(K + 1154).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1155 /* heart-rate */).clone(), rt::k(K + 1156).clone(), rt::k(K + 1157).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1158).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1159 /* immune-system */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1162).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1163 /* predict-earthquakes */).clone(), rt::k(K + 1164).clone(), rt::k(K + 1165).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1166).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1167 /* ice-melt */).clone(), rt::k(K + 1168).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_how_long_ice_takes(&[v_understood.clone()])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1169 /* cramp */).clone(), rt::k(K + 1170).clone(), rt::k(K + 1171).clone(), rt::k(K + 1172).clone(), V::Int(0), rt::k(K + 1173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1174 /* allergy-why */).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone(), rt::k(K + 1177).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1178 /* runny-nose-why */).clone(), rt::k(K + 1179).clone(), rt::k(K + 1180).clone(), rt::k(K + 1181).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1182 /* fever-why */).clone(), rt::k(K + 1183).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1186 /* craving-why */).clone(), rt::k(K + 1187).clone(), rt::k(K + 1188).clone(), rt::k(K + 1189).clone(), V::Int(1), rt::k(K + 1190).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1191 /* acne-why */).clone(), rt::k(K + 1192).clone(), rt::k(K + 1193).clone(), rt::k(K + 1194).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1195 /* sweat */).clone(), rt::k(K + 1196).clone(), rt::k(K + 1197).clone(), rt::k(K + 1198).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1199 /* night-sweats */).clone(), rt::k(K + 1200).clone(), rt::k(K + 1201).clone(), rt::k(K + 1202).clone(), V::Int(2), rt::k(K + 1203).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1204 /* cry */).clone(), rt::k(K + 1205).clone(), rt::k(K + 1206).clone(), rt::k(K + 1207).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1208 /* blink */).clone(), rt::k(K + 1209).clone(), rt::k(K + 1210).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1211 /* wrinkles */).clone(), rt::k(K + 1212).clone(), rt::k(K + 1213).clone(), rt::k(K + 1214).clone(), V::Int(1), rt::k(K + 1215).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1216 /* sleep-why */).clone(), rt::k(K + 1217).clone(), rt::k(K + 1218).clone(), rt::k(K + 1219).clone(), V::Int(0), rt::k(K + 1220).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1221 /* sleep-too-much */).clone(), rt::k(K + 1222).clone(), rt::k(K + 1223).clone(), rt::k(K + 1224).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1225 /* baby-sleep */).clone(), rt::k(K + 1226).clone(), rt::g(n::G__a_baby_sleep_reply), rt::k(K + 1227).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1228 /* sleep-hours */).clone(), rt::k(K + 1229).clone(), rt::g(n::G__sleep_hours), rt::k(K + 1230).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1231 /* snoring */).clone(), rt::k(K + 1232).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), V::Int(0), rt::k(K + 1235).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1236 /* sleep-talking */).clone(), rt::k(K + 1237).clone(), rt::k(K + 1238).clone(), rt::k(K + 1239).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1240 /* nap-afternoon */).clone(), rt::k(K + 1241).clone(), rt::k(K + 1242).clone(), rt::k(K + 1243).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1244 /* sleep-onset */).clone(), rt::k(K + 1245).clone(), rt::k(K + 1246).clone(), rt::k(K + 1247).clone(), V::Int(0), rt::k(K + 1248).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1249 /* wake-at-night */).clone(), rt::k(K + 1250).clone(), rt::g(n::G__night_waking), rt::k(K + 1251).clone(), V::Int(0), rt::k(K + 1252).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1253 /* body-clock */).clone(), rt::k(K + 1254).clone(), rt::k(K + 1255).clone(), rt::k(K + 1256).clone(), V::Int(0), rt::k(K + 1257).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1258 /* headache-why */).clone(), rt::k(K + 1259).clone(), rt::k(K + 1260).clone(), rt::k(K + 1261).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1262 /* bald */).clone(), rt::k(K + 1263).clone(), rt::k(K + 1264).clone(), rt::k(K + 1265).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1266 /* hair-loss */).clone(), rt::k(K + 1267).clone(), rt::k(K + 1268).clone(), rt::k(K + 1269).clone(), V::Int(0), rt::k(K + 1270).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1271 /* fish-sleep */).clone(), rt::k(K + 1272).clone(), rt::k(K + 1273).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1274 /* greenhouse-effect */).clone(), rt::k(K + 1275).clone(), rt::k(K + 1276).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1277 /* ozone-layer */).clone(), rt::k(K + 1278).clone(), rt::k(K + 1279).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1280 /* acid-rain */).clone(), rt::k(K + 1281).clone(), rt::k(K + 1282).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1283 /* water-cycle */).clone(), rt::k(K + 1284).clone(), rt::k(K + 1285).clone(), rt::k(K + 1286).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1287 /* sun-size */).clone(), rt::k(K + 1288).clone(), rt::k(K + 1289).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1290).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1291 /* earth-size */).clone(), rt::k(K + 1292).clone(), rt::k(K + 1293).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1294 /* eclipse */).clone(), rt::k(K + 1295).clone(), rt::k(K + 1296).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1297 /* dark-matter */).clone(), rt::k(K + 1298).clone(), rt::k(K + 1299).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1300 /* comet */).clone(), rt::k(K + 1301).clone(), rt::k(K + 1302).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1303 /* mars-travel */).clone(), rt::k(K + 1304).clone(), rt::k(K + 1305).clone(), rt::k(K + 1306).clone(), V::Int(4), rt::k(K + 1307).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1308 /* mars-year */).clone(), rt::k(K + 1309).clone(), rt::k(K + 1310).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1311 /* mars-distance */).clone(), rt::k(K + 1312).clone(), rt::k(K + 1313).clone(), rt::k(K + 1314).clone(), V::Int(3), rt::k(K + 1315).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1316 /* calorie */).clone(), rt::k(K + 1317).clone(), rt::k(K + 1318).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1319 /* helium-voice */).clone(), rt::k(K + 1320).clone(), rt::k(K + 1321).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1322 /* rust */).clone(), rt::k(K + 1323).clone(), rt::k(K + 1324).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1325 /* batteries */).clone(), rt::k(K + 1326).clone(), rt::k(K + 1327).clone(), rt::k(K + 1328).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1329 /* microwave-metal */).clone(), rt::k(K + 1330).clone(), rt::k(K + 1331).clone(), rt::k(K + 1332).clone(), V::Int(1), rt::k(K + 1333).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1334 /* microwave */).clone(), rt::k(K + 1335).clone(), rt::k(K + 1336).clone(), rt::k(K + 1337).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1338 /* sink-float */).clone(), rt::k(K + 1339).clone(), rt::k(K + 1340).clone(), rt::k(K + 1341).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1342 /* salt-ice */).clone(), rt::k(K + 1343).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1346 /* friction */).clone(), rt::k(K + 1347).clone(), rt::k(K + 1348).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1349 /* plant-needs-water */).clone(), rt::k(K + 1350).clone(), rt::k(K + 1351).clone(), rt::k(K + 1352).clone(), V::Int(0), rt::k(K + 1353).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1354 /* plants-drink */).clone(), rt::k(K + 1355).clone(), rt::k(K + 1356).clone(), rt::add(&rt::g_checked(n::G_WATERING, "WATERING")?, rt::k(K + 1357))?, V::Int(4), rt::k(K + 1358).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1359 /* fireflies */).clone(), rt::k(K + 1360).clone(), rt::k(K + 1361).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1362 /* food-chain */).clone(), rt::k(K + 1363).clone(), rt::k(K + 1364).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1365 /* fossils */).clone(), rt::k(K + 1366).clone(), rt::k(K + 1367).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1368 /* spider-web */).clone(), rt::k(K + 1369).clone(), rt::k(K + 1370).clone(), rt::k(K + 1371).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1372 /* duck-float */).clone(), rt::k(K + 1373).clone(), rt::k(K + 1374).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1375 /* crocodile-alligator */).clone(), rt::k(K + 1376).clone(), rt::k(K + 1377).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1378 /* mosquito */).clone(), rt::k(K + 1379).clone(), rt::k(K + 1380).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1381 /* tsunami */).clone(), rt::k(K + 1382).clone(), rt::k(K + 1383).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1384 /* leap-year */).clone(), rt::k(K + 1385).clone(), rt::k(K + 1386).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1387 /* year-length */).clone(), rt::k(K + 1388).clone(), rt::k(K + 1389).clone(), rt::k(K + 1390).clone(), V::Int(0), rt::k(K + 1391).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1392 /* time-zones */).clone(), rt::k(K + 1393).clone(), rt::k(K + 1394).clone(), rt::k(K + 1395).clone(), V::Int(0), rt::k(K + 1396).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1397 /* universe-age */).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1400).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1401 /* earth-inside */).clone(), rt::k(K + 1402).clone(), rt::k(K + 1403).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1404).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1405 /* dinosaurs */).clone(), rt::k(K + 1406).clone(), rt::g(n::G__dinosaurs), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1407 /* vitamin-d */).clone(), rt::k(K + 1408).clone(), rt::k(K + 1409).clone(), rt::k(K + 1410).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1411 /* stye */).clone(), rt::k(K + 1412).clone(), rt::k(K + 1413).clone(), rt::k(K + 1414).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1415 /* cold-sore */).clone(), rt::k(K + 1416).clone(), rt::k(K + 1417).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1418 /* hangover-morning */).clone(), rt::k(K + 1419).clone(), rt::g(n::G__hangover), rt::k(K + 1420).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1421 /* teeth-grinding */).clone(), rt::k(K + 1422).clone(), rt::g(n::G__grinding), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1423 /* knuckles */).clone(), rt::k(K + 1424).clone(), rt::k(K + 1425).clone(), rt::k(K + 1426).clone(), V::Int(2), rt::k(K + 1427).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1428 /* eye-twitch */).clone(), rt::k(K + 1429).clone(), rt::k(K + 1430).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1431 /* bruise */).clone(), V::tuple(vec![rt::k(K + 1432).clone(), rt::add(rt::k(K + 1433), &rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?)?]), rt::g(n::G__the_bruise_answer), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1434 /* heartburn */).clone(), V::tuple(vec![rt::k(K + 1435).clone(), rt::add(&rt::add(rt::k(K + 1436), &rt::g_checked(n::G__HEARTBURN_ASKS, "_HEARTBURN_ASKS")?)?, rt::k(K + 1437))?]), rt::g(n::G__heartburn), rt::k(K + 1438).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1439 /* hayfever */).clone(), rt::k(K + 1440).clone(), rt::g(n::G__hayfever_or_a_cold), rt::k(K + 1441).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1442 /* always-tired */).clone(), V::tuple(vec![rt::add(rt::k(K + 1443), &rt::g_checked(n::G__KEYED_FEELINGS, "_KEYED_FEELINGS")?)?, rt::k(K + 1444).clone()]), rt::k(K + 1445).clone(), rt::k(K + 1446).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_the_feeling), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1447 /* more-energy */).clone(), rt::k(K + 1448).clone(), rt::k(K + 1449).clone(), rt::k(K + 1450).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1451 /* sleep-in */).clone(), rt::k(K + 1452).clone(), rt::k(K + 1453).clone(), rt::k(K + 1454).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1455 /* parent-memory */).clone(), rt::k(K + 1456).clone(), rt::k(K + 1457).clone(), rt::k(K + 1458).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool((!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?) && !rt::truthy(&self::_a_habit_without_the_illness(&[v_reading.clone()])?) && !rt::truthy(&self::_the_speaker_forgot_to_do_it(&[v_reading.clone()])?) && !rt::truthy(&self::_its_money_that_has_not_come_back(&[v_reading.clone()])?))))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1459 /* own-memory-worry */).clone(), rt::k(K + 1460).clone(), rt::k(K + 1461).clone(), rt::k(K + 1462).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o493 = self::_not_somebody_elses_memory(&[v_reading.clone()])?; if !rt::truthy(&o493) { o493 } else { { let o492 = V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)); if !rt::truthy(&o492) { o492 } else { { let o491 = V::Bool(!rt::truthy(&self::_a_habit_without_the_illness(&[v_reading.clone()])?)); if !rt::truthy(&o491) { o491 } else { { let o490 = V::Bool(!rt::truthy(&self::_the_speaker_forgot_to_do_it(&[v_reading.clone()])?)); if !rt::truthy(&o490) { o490 } else { V::Bool(!rt::truthy(&self::_its_money_that_has_not_come_back(&[v_reading.clone()])?)) } } } } } } } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1463 /* why-cant-i-sleep */).clone(), rt::k(K + 1464).clone(), rt::k(K + 1465).clone(), rt::k(K + 1466).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1467 /* cant-switch-off */).clone(), rt::k(K + 1468).clone(), rt::k(K + 1469).clone(), rt::k(K + 1470).clone(), V::Int(0), rt::k(K + 1471).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1472 /* sleep-how-to */).clone(), rt::k(K + 1473).clone(), rt::k(K + 1474).clone(), rt::k(K + 1475).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1476 /* smoking-harm */).clone(), rt::k(K + 1477).clone(), rt::k(K + 1478).clone(), rt::k(K + 1479).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1480 /* secondhand-smoke */).clone(), rt::k(K + 1481).clone(), rt::k(K + 1482).clone(), rt::k(K + 1483).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1484 /* cannabis-harm */).clone(), rt::k(K + 1485).clone(), rt::k(K + 1486).clone(), rt::k(K + 1487).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1488 /* alcohol-harm */).clone(), rt::k(K + 1489).clone(), rt::k(K + 1490).clone(), rt::k(K + 1491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1492 /* alcohol-clearance */).clone(), rt::k(K + 1493).clone(), rt::k(K + 1494).clone(), rt::k(K + 1495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1496 /* just-quit-smoking */).clone(), rt::k(K + 1497).clone(), rt::k(K + 1498).clone(), rt::k(K + 1499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1500 /* stop-smoking */).clone(), rt::k(K + 1501).clone(), rt::k(K + 1502).clone(), rt::add(rt::k(K + 1503), &rt::g_checked(n::G__SMOKE_IS_NOT_A_HABIT, "_SMOKE_IS_NOT_A_HABIT")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1504 /* cholesterol */).clone(), rt::k(K + 1505).clone(), rt::k(K + 1506).clone(), rt::k(K + 1507).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1508 /* steps-a-day */).clone(), rt::k(K + 1509).clone(), rt::k(K + 1510).clone(), rt::k(K + 1511).clone(), V::Int(0), rt::k(K + 1512).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1513 /* steps-in-a-distance */).clone(), rt::k(K + 1514).clone(), rt::g(n::G__steps_in_a_distance), rt::k(K + 1515).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1516 /* steps-up-a-building */).clone(), rt::k(K + 1517).clone(), rt::g(n::G__steps_up_a_building), rt::k(K + 1518).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1519 /* steps-calories */).clone(), V::tuple(vec![rt::k(K + 1520).clone(), rt::g_checked(n::G_CALORIE_WORDS, "CALORIE_WORDS")?]), rt::g(n::G__steps_calories), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1521).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1522 /* steps-in-a-time */).clone(), V::tuple(vec![rt::k(K + 1520).clone(), rt::g_checked(n::G_TIME_WORDS, "TIME_WORDS")?]), rt::g(n::G__steps_in_a_time), rt::k(K + 1523).clone(), V::Int(3), rt::k(K + 1521).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1524 /* steps-to-lose-weight */).clone(), rt::k(K + 1525).clone(), rt::k(K + 1526).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1527 /* strength-at-home */).clone(), rt::k(K + 1528).clone(), rt::k(K + 1529).clone(), rt::k(K + 1530).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1531 /* posture */).clone(), rt::k(K + 1532).clone(), rt::k(K + 1533).clone(), rt::add(rt::k(K + 1534), &rt::g_checked(n::G_FEELING_WORDS, "FEELING_WORDS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), crate::knowledge::lookup::all_of(&[V::tuple(vec![rt::g(n::G__a_place_for_the_kit), rt::g(crate::knowledge::lookup::n::G_not_a_sleepy_body)])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1535 /* blood-pressure-numbers */).clone(), rt::k(K + 1536).clone(), rt::k(K + 1537).clone(), rt::k(K + 1538).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1539 /* snore-less */).clone(), rt::k(K + 1540).clone(), rt::k(K + 1541).clone(), rt::k(K + 1542).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1543 /* weight-loss */).clone(), rt::k(K + 1544).clone(), rt::k(K + 1545).clone(), rt::k(K + 1546).clone(), V::Int(0), rt::k(K + 1547).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1548 /* cut-down-sugar */).clone(), rt::k(K + 1549).clone(), rt::k(K + 1550).clone(), rt::k(K + 1551).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1552 /* sleep-latency */).clone(), rt::k(K + 1553).clone(), rt::k(K + 1554).clone(), rt::k(K + 1555).clone(), V::Int(0), rt::k(K + 1556).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1557 /* sore-throat */).clone(), rt::k(K + 1558).clone(), rt::k(K + 1559).clone(), rt::k(K + 1560).clone(), V::Int(0), rt::k(K + 1561).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1562 /* headache */).clone(), rt::k(K + 1563).clone(), rt::g(n::G__headache_reply), rt::k(K + 1564).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1565 /* water-with-meals */).clone(), rt::k(K + 1566).clone(), rt::k(K + 1567).clone(), rt::k(K + 1568).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1569 /* water-too-much */).clone(), rt::k(K + 1570).clone(), rt::k(K + 1571).clone(), rt::k(K + 1572).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1573 /* water-intake */).clone(), rt::k(K + 1574).clone(), rt::k(K + 1575).clone(), rt::k(K + 1576).clone(), V::Int(0), rt::k(K + 1577).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1578 /* sunscreen */).clone(), rt::k(K + 1579).clone(), rt::k(K + 1580).clone(), rt::k(K + 1581).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o494 = self::_a_factor_question_without_the_sun(&[v_understood.clone()])?; if !rt::truthy(&o494) { o494 } else { self::_a_burn_without_the_sun(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1582 /* sunscreen-expiry */).clone(), rt::k(K + 1583).clone(), rt::k(K + 1584).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1585 /* cosmetic-lifetime */).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1588 /* tan-through-glass */).clone(), rt::k(K + 1589).clone(), rt::k(K + 1590).clone(), rt::k(K + 1591).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1592 /* sunbed-risk */).clone(), rt::k(K + 1593).clone(), rt::k(K + 1594).clone(), rt::k(K + 1595).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1596 /* freckles */).clone(), rt::k(K + 1597).clone(), rt::k(K + 1598).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1599 /* cut-or-crush-a-tablet */).clone(), rt::k(K + 1600).clone(), rt::k(K + 1601).clone(), rt::k(K + 1602).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1603 /* earwax */).clone(), rt::k(K + 1604).clone(), rt::k(K + 1605).clone(), rt::k(K + 1606).clone(), V::Int(0), rt::k(K + 1607).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1608 /* bloating */).clone(), V::tuple(vec![rt::k(K + 1609).clone(), rt::add(&rt::add(rt::k(K + 1610), &rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?)?, &rt::g_checked(n::G_IMPROVE, "IMPROVE")?)?]), rt::k(K + 1611).clone(), rt::k(K + 1612).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1613 /* eyes-test */).clone(), rt::k(K + 1614).clone(), rt::g(n::G__eyes_test), rt::k(K + 1615).clone(), V::Int(3), rt::k(K + 1616).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1617 /* toothache-weekend */).clone(), rt::k(K + 1618).clone(), rt::k(K + 1619).clone(), rt::k(K + 1620).clone(), V::Int(0), rt::k(K + 1621).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1622 /* toothbrush-change */).clone(), rt::k(K + 1623).clone(), rt::k(K + 1624).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1625 /* caffeine-limit */).clone(), rt::k(K + 1626).clone(), rt::g(n::G__the_limit_for_the_drink_named), rt::k(K + 1627).clone(), V::Int(0), rt::k(K + 1628).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1629 /* cola-caffeine-limit */).clone(), rt::k(K + 1630).clone(), rt::add(&rt::index(&rt::g_checked(n::G__CAFFEINE_LEAD, "_CAFFEINE_LEAD")?, rt::k(K + 1631 /* cola */))?, &rt::g_checked(n::G__CAFFEINE_TAIL, "_CAFFEINE_TAIL")?)?, rt::k(K + 1632).clone(), V::Int(0), rt::k(K + 1633).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1634 /* caffeine-kids */).clone(), rt::k(K + 1635).clone(), rt::k(K + 1636).clone(), rt::k(K + 1637).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1638 /* mountains-form */).clone(), rt::k(K + 1639).clone(), rt::k(K + 1640).clone(), rt::k(K + 1641).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1642 /* what-is-a-calorie */).clone(), rt::k(K + 1643).clone(), rt::k(K + 1644).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1645).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1646 /* what-water-is */).clone(), rt::k(K + 1647).clone(), rt::g_checked(n::G__WHAT_WATER_IS, "_WHAT_WATER_IS")?, rt::k(K + 1648).clone(), V::Int(2), rt::k(K + 1649).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__water_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1650 /* water-boiling */).clone(), rt::k(K + 1651).clone(), rt::k(K + 1652).clone(), rt::k(K + 1653).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1654 /* water-freezing */).clone(), rt::k(K + 1655).clone(), rt::g(n::G__freezing_point), rt::k(K + 1656).clone(), V::Int(0), rt::k(K + 1657).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1658 /* ice-freezing-time */).clone(), rt::k(K + 1659).clone(), rt::k(K + 1660).clone(), rt::k(K + 1661).clone(), V::Int(1), rt::k(K + 1662).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1663 /* ice-keeping */).clone(), rt::k(K + 1664).clone(), rt::k(K + 1665).clone(), rt::k(K + 1666).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1667 /* planets-count */).clone(), rt::k(K + 1668).clone(), rt::k(K + 1669).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1670).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1671 /* hottest-planet */).clone(), rt::k(K + 1672).clone(), rt::k(K + 1673).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1674).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1675 /* biggest-planet */).clone(), rt::k(K + 1676).clone(), rt::k(K + 1677).clone(), rt::k(K + 1678).clone(), V::Int(3), rt::k(K + 1679).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1680 /* who-discovered */).clone(), rt::k(K + 1681).clone(), rt::g(n::G_who_discovered), rt::k(K + 1682).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1683 /* periodic-table */).clone(), rt::k(K + 1684).clone(), rt::k(K + 1685).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1686 /* painkillers-together-safe */).clone(), rt::k(K + 1687).clone(), rt::k(K + 1688).clone(), rt::k(K + 1689).clone(), V::Int(0), rt::k(K + 1690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1691 /* eye-test-frequency */).clone(), rt::k(K + 1692).clone(), rt::k(K + 1693).clone(), rt::k(K + 1694).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1695 /* swallow-a-tablet */).clone(), rt::k(K + 1696).clone(), rt::k(K + 1697).clone(), rt::k(K + 1698).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1699 /* cold-vs-flu */).clone(), rt::k(K + 1700).clone(), rt::k(K + 1701).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 1702 /* yesno */).clone(), rt::g(n::G__cold_or_flu_verdict)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1703 /* cold-duration-cough */).clone(), rt::k(K + 1704).clone(), rt::k(K + 1705).clone(), rt::k(K + 1706).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1707 /* five-a-day-grams */).clone(), rt::k(K + 1708).clone(), rt::k(K + 1709).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1710 /* night-snacking */).clone(), rt::k(K + 1711).clone(), rt::k(K + 1712).clone(), rt::k(K + 1713).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1714 /* cold-and-school */).clone(), rt::k(K + 1715).clone(), rt::k(K + 1716).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1717 /* flu-recovery */).clone(), rt::k(K + 1718).clone(), rt::k(K + 1719).clone(), rt::k(K + 1720).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1721 /* eggs-daily */).clone(), rt::k(K + 1722).clone(), rt::k(K + 1723).clone(), rt::k(K + 1724).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1725 /* nail-biting-habit */).clone(), rt::k(K + 1726).clone(), rt::k(K + 1727).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1728 /* cold-hands */).clone(), rt::k(K + 1729).clone(), rt::k(K + 1730).clone(), rt::k(K + 1731).clone(), V::Int(0), rt::k(K + 1732).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1733 /* cold-feet-nerves */).clone(), rt::k(K + 1734).clone(), rt::k(K + 1735).clone(), rt::k(K + 1736).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1737 /* teen-sleep */).clone(), rt::k(K + 1738).clone(), rt::k(K + 1739).clone(), rt::k(K + 1740).clone(), V::Int(0), rt::k(K + 1741).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1742 /* caffeine-awake */).clone(), rt::k(K + 1743).clone(), rt::k(K + 1744).clone(), rt::k(K + 1745).clone(), V::Int(2), rt::k(K + 1746).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1747 /* earworm */).clone(), rt::k(K + 1748).clone(), rt::k(K + 1749).clone(), rt::k(K + 1750).clone(), V::Int(1), rt::k(K + 1751).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1752 /* boredom */).clone(), rt::k(K + 1753).clone(), rt::k(K + 1754).clone(), rt::k(K + 1755).clone(), V::Int(1), rt::k(K + 1756).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1757 /* fake-tan */).clone(), rt::k(K + 1758).clone(), rt::k(K + 1759).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1760).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1761 /* skin-tan */).clone(), rt::k(K + 1762).clone(), rt::k(K + 1763).clone(), rt::k(K + 1764).clone(), V::Int(0), rt::k(K + 1765).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1766 /* sleep-teenagers */).clone(), rt::k(K + 1767).clone(), rt::k(K + 1768).clone(), rt::k(K + 1769).clone(), V::Int(0), rt::k(K + 1770).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1771 /* cholesterol-lower */).clone(), rt::k(K + 1772).clone(), rt::k(K + 1773).clone(), rt::k(K + 1774).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1775 /* blood-pressure-lower */).clone(), rt::k(K + 1776).clone(), rt::k(K + 1777).clone(), rt::k(K + 1778).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1779 /* weight-without-dieting */).clone(), rt::k(K + 1780).clone(), rt::k(K + 1781).clone(), rt::k(K + 1782).clone(), V::Int(0), rt::k(K + 1783).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_pounds_are_weight), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1784 /* statin-work */).clone(), rt::k(K + 1785).clone(), rt::k(K + 1786).clone(), rt::k(K + 1787).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1788 /* bmi-healthy */).clone(), rt::k(K + 1789).clone(), rt::k(K + 1790).clone(), rt::k(K + 1791).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1792 /* quit-smoking */).clone(), rt::k(K + 1793).clone(), rt::k(K + 1794).clone(), rt::add(rt::k(K + 1795), &rt::g_checked(n::G__SMOKE_IS_NOT_A_HABIT, "_SMOKE_IS_NOT_A_HABIT")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1796 /* helping-someone-stop-smoking */).clone(), rt::k(K + 1797).clone(), rt::k(K + 1798).clone(), rt::k(K + 1799).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1800 /* cough-after-quitting */).clone(), rt::k(K + 1801).clone(), rt::k(K + 1802).clone(), rt::k(K + 1803).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1804 /* vaping-vs-smoking */).clone(), rt::k(K + 1805).clone(), rt::k(K + 1806).clone(), rt::k(K + 1807).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1808 /* cut-alcohol */).clone(), rt::k(K + 1809).clone(), rt::k(K + 1810).clone(), rt::k(K + 1811).clone(), V::Int(0), rt::k(K + 1812).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1813 /* stress-relief */).clone(), rt::k(K + 1814).clone(), rt::k(K + 1815).clone(), rt::k(K + 1816).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1817 /* panic-attack */).clone(), rt::k(K + 1818).clone(), rt::k(K + 1819).clone(), rt::add(rt::k(K + 1820), &rt::g_checked(n::G_NOT_A_NOSE, "NOT_A_NOSE")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1821 /* friend-depression */).clone(), rt::k(K + 1822).clone(), rt::k(K + 1823).clone(), rt::k(K + 1824).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1825 /* posture-sitting */).clone(), rt::k(K + 1826).clone(), rt::k(K + 1827).clone(), rt::k(K + 1828).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1829 /* cholesterol-eggs */).clone(), rt::k(K + 1830).clone(), rt::k(K + 1831).clone(), rt::k(K + 1832).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_a_count_for_the_box_or_the_dish), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1833 /* cough-lingering */).clone(), rt::k(K + 1834).clone(), rt::k(K + 1835).clone(), rt::k(K + 1836).clone(), V::Int(1), rt::k(K + 1837).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1838 /* chesty-cough */).clone(), rt::k(K + 1839).clone(), rt::k(K + 1840).clone(), rt::k(K + 1841).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1842 /* cold-back-to-work */).clone(), rt::k(K + 1843).clone(), rt::k(K + 1844).clone(), rt::k(K + 1845).clone(), V::Int(1), rt::k(K + 1846).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1847 /* back-tweak */).clone(), rt::k(K + 1848).clone(), rt::k(K + 1849).clone(), rt::k(K + 1850).clone(), V::Int(1), rt::k(K + 1851).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_backs_are_a_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1852 /* sprain-heal */).clone(), rt::k(K + 1853).clone(), rt::k(K + 1854).clone(), rt::k(K + 1855).clone(), V::Int(1), rt::k(K + 1856).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1857 /* headache-see-doctor */).clone(), rt::k(K + 1858).clone(), rt::k(K + 1859).clone(), rt::k(K + 1860).clone(), V::Int(2), rt::k(K + 1861).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1862 /* headache-days */).clone(), rt::k(K + 1863).clone(), rt::g(n::G__headache_days_reply), rt::k(K + 1864).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1865 /* out-of-breath-stairs */).clone(), rt::k(K + 1866).clone(), rt::k(K + 1867).clone(), rt::k(K + 1868).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1869 /* tablets-forgotten */).clone(), rt::k(K + 1870).clone(), rt::k(K + 1871).clone(), rt::k(K + 1872).clone(), V::Int(1), rt::k(K + 1873).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1874 /* tired-after-illness */).clone(), rt::k(K + 1875).clone(), rt::k(K + 1876).clone(), rt::k(K + 1877).clone(), V::Int(1), rt::k(K + 1878).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1879 /* immune-boost */).clone(), rt::k(K + 1880).clone(), rt::k(K + 1881).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1882 /* missed-contraceptive-pill */).clone(), rt::k(K + 1883).clone(), rt::g(n::G__missed_pill), rt::k(K + 1884).clone(), V::Int(2), rt::k(K + 1885).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1886 /* missed-medication */).clone(), rt::k(K + 1887).clone(), rt::g(n::G__missed_medication), rt::k(K + 1888).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i484.push(crate::knowledge::lookup::entry(&[rt::k(K + 1889 /* keep-taking */).clone(), rt::k(K + 1890).clone(), rt::g(n::G__keep_taking), rt::k(K + 1891).clone(), V::Int(5), rt::k(K + 1892).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i484 }));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1893 /* nhs-dentist-free */).clone(), rt::k(K + 1894).clone(), rt::k(K + 1895).clone(), rt::k(K + 1896).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CLOCK_AT, rt::pattern(rt::k(K + 1897), &V::Int(0))?);
    rt::gset(n::G__BED_AT, rt::pattern(rt::k(K + 1898), &V::Int(0))?);
    rt::gset(n::G__clock_time, rt::def(&SIG__clock_time, vec![], self::_clock_time));
    rt::gset(n::G__back_from, rt::def(&SIG__back_from, vec![], self::_back_from));
    rt::gset(n::G__forward_from, rt::def(&SIG__forward_from, vec![], self::_forward_from));
    rt::gset(n::G__sleep_clock, rt::def(&SIG__sleep_clock, vec![], self::_sleep_clock));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1899 /* sleep-clock */).clone(), rt::k(K + 1900).clone(), rt::g(n::G__sleep_clock), rt::k(K + 1901).clone(), V::Int(1), rt::k(K + 1902).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1903 /* closest-planet */).clone(), rt::k(K + 1904).clone(), rt::k(K + 1905).clone(), rt::k(K + 1906).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1907 /* moon-orange */).clone(), rt::k(K + 1908).clone(), rt::k(K + 1909).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 1910).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1911 /* blood-moon */).clone(), rt::k(K + 1912).clone(), rt::k(K + 1913).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1914 /* moon-white */).clone(), rt::k(K + 1915).clone(), rt::k(K + 1916).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 1917).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1918 /* moon-craters */).clone(), rt::k(K + 1919).clone(), rt::k(K + 1920).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1921).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1922 /* shooting-star */).clone(), rt::k(K + 1923).clone(), rt::k(K + 1924).clone(), rt::k(K + 1925).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1926 /* rockets-work */).clone(), rt::k(K + 1927).clone(), rt::k(K + 1928).clone(), rt::k(K + 1929).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1930 /* humidity */).clone(), rt::k(K + 1931).clone(), rt::k(K + 1932).clone(), rt::k(K + 1933).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1934 /* hunger */).clone(), rt::k(K + 1935).clone(), rt::k(K + 1936).clone(), rt::k(K + 1937).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1938 /* thirst */).clone(), rt::k(K + 1939).clone(), rt::k(K + 1940).clone(), rt::k(K + 1941).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1942 /* things-fall */).clone(), rt::k(K + 1943).clone(), rt::k(K + 1944).clone(), rt::k(K + 1945).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1946 /* bubbles-pop */).clone(), rt::k(K + 1947).clone(), rt::k(K + 1948).clone(), rt::k(K + 1949).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1950 /* stars-count */).clone(), rt::k(K + 1951).clone(), rt::k(K + 1952).clone(), rt::k(K + 1953).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1954 /* moon-bright */).clone(), rt::k(K + 1955).clone(), rt::k(K + 1956).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 1957).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1958 /* kettle-whistle */).clone(), rt::k(K + 1959).clone(), rt::k(K + 1960).clone(), rt::k(K + 1961).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1962 /* banana-curved */).clone(), rt::k(K + 1963).clone(), rt::k(K + 1964).clone(), rt::k(K + 1965).clone(), V::Int(0), rt::k(K + 1966).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1967 /* mirror-reverse */).clone(), rt::k(K + 1968).clone(), rt::k(K + 1969).clone(), rt::k(K + 1970).clone(), V::Int(0), rt::k(K + 1971).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1972 /* cut-sting */).clone(), rt::k(K + 1973).clone(), rt::k(K + 1974).clone(), rt::k(K + 1975).clone(), V::Int(2), rt::k(K + 1976).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1977 /* sun-made-of */).clone(), rt::k(K + 1978).clone(), rt::k(K + 1979).clone(), rt::k(K + 1980).clone(), V::Int(0), rt::k(K + 1981).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1982 /* day-night */).clone(), rt::k(K + 1983).clone(), rt::k(K + 1984).clone(), rt::k(K + 1985).clone(), V::Int(0), rt::k(K + 1986).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1987 /* earth-round */).clone(), rt::k(K + 1988).clone(), rt::k(K + 1989).clone(), rt::k(K + 1990).clone(), V::Int(0), rt::k(K + 1991).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1992 /* urine-yellow */).clone(), rt::k(K + 1993).clone(), rt::k(K + 1994).clone(), rt::k(K + 1995).clone(), V::Int(0), rt::k(K + 1996).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1997 /* energy-what */).clone(), rt::k(K + 1998).clone(), rt::k(K + 1999).clone(), rt::k(K + 2000).clone(), V::Int(0), rt::k(K + 2001).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2002 /* temperature-what */).clone(), rt::k(K + 2003).clone(), rt::k(K + 2004).clone(), rt::k(K + 2005).clone(), V::Int(3), rt::k(K + 2006).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2007 /* anger-why */).clone(), rt::k(K + 2008).clone(), rt::k(K + 2009).clone(), rt::k(K + 2010).clone(), V::Int(0), rt::k(K + 2011).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2012 /* water-wet */).clone(), rt::k(K + 2013).clone(), rt::k(K + 2014).clone(), rt::k(K + 2015).clone(), V::Int(0), rt::k(K + 2016).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2017 /* molecule-what */).clone(), rt::k(K + 2018).clone(), rt::k(K + 2019).clone(), rt::k(K + 2020).clone(), V::Int(0), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2022 /* element-what */).clone(), rt::k(K + 2023).clone(), rt::k(K + 2024).clone(), rt::k(K + 2025).clone(), V::Int(1), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2026 /* compound-what */).clone(), rt::k(K + 2027).clone(), rt::k(K + 2028).clone(), rt::k(K + 2029).clone(), V::Int(4), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2030 /* chemical-reaction-what */).clone(), rt::k(K + 2031).clone(), rt::k(K + 2032).clone(), rt::k(K + 2033).clone(), V::Int(1), rt::k(K + 2034).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2035 /* acid-what */).clone(), rt::k(K + 2036).clone(), rt::k(K + 2037).clone(), rt::k(K + 2038).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2039 /* base-chemistry */).clone(), rt::k(K + 2040).clone(), rt::k(K + 2041).clone(), rt::k(K + 2042).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2043 /* magnetism-what */).clone(), rt::k(K + 2044).clone(), rt::k(K + 2045).clone(), rt::k(K + 2046).clone(), V::Int(2), rt::k(K + 2034).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2047 /* sound-what */).clone(), rt::k(K + 2048).clone(), rt::k(K + 2049).clone(), rt::k(K + 2050).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2051 /* light-what */).clone(), rt::k(K + 2052).clone(), rt::k(K + 2053).clone(), rt::k(K + 2054).clone(), V::Int(4), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2055 /* force-what */).clone(), rt::k(K + 2056).clone(), rt::k(K + 2057).clone(), rt::k(K + 2058).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2059 /* pressure-what */).clone(), rt::k(K + 2060).clone(), rt::k(K + 2061).clone(), rt::k(K + 2062).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2063 /* density-what */).clone(), rt::k(K + 2064).clone(), rt::k(K + 2065).clone(), rt::k(K + 2066).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2067 /* wave-what */).clone(), rt::k(K + 2068).clone(), rt::k(K + 2069).clone(), rt::k(K + 2070).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2071 /* star-what */).clone(), rt::k(K + 2072).clone(), rt::k(K + 2073).clone(), rt::k(K + 2074).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2075 /* ecosystem-what */).clone(), rt::k(K + 2076).clone(), rt::k(K + 2077).clone(), rt::k(K + 2078).clone(), V::Int(1), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2079 /* natural-selection-what */).clone(), rt::k(K + 2080).clone(), rt::k(K + 2081).clone(), rt::k(K + 2082).clone(), V::Int(1), rt::k(K + 2034).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2083 /* light-year */).clone(), rt::k(K + 2084).clone(), rt::k(K + 2085).clone(), rt::k(K + 2086).clone(), V::Int(0), rt::k(K + 2087).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2088 /* electric-current */).clone(), rt::k(K + 2089).clone(), rt::k(K + 2090).clone(), rt::k(K + 2091).clone(), V::Int(0), rt::k(K + 2092).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2093 /* electric-shock */).clone(), rt::k(K + 2094).clone(), rt::k(K + 2095).clone(), rt::k(K + 2096).clone(), V::Int(0), rt::k(K + 2097).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2098 /* gene-what */).clone(), rt::k(K + 2099).clone(), rt::k(K + 2100).clone(), rt::k(K + 2101).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2102 /* blood-types */).clone(), rt::k(K + 2103).clone(), rt::k(K + 2104).clone(), rt::k(K + 2105).clone(), V::Int(0), rt::k(K + 2106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2107 /* cholesterol-what */).clone(), rt::k(K + 2108).clone(), rt::k(K + 2109).clone(), rt::k(K + 2110).clone(), V::Int(2), rt::k(K + 2111).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2112 /* brain-what */).clone(), rt::k(K + 2113).clone(), rt::k(K + 2114).clone(), rt::k(K + 2115).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2116 /* memory-what */).clone(), rt::k(K + 2117).clone(), rt::k(K + 2118).clone(), rt::k(K + 2119).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2120 /* mixture-what */).clone(), rt::k(K + 2121).clone(), rt::k(K + 2122).clone(), rt::k(K + 2123).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2124 /* solution-what */).clone(), rt::k(K + 2125).clone(), rt::k(K + 2126).clone(), rt::k(K + 2127).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2128 /* solid-what */).clone(), rt::k(K + 2129).clone(), rt::k(K + 2130).clone(), rt::k(K + 2131).clone(), V::Int(2), rt::k(K + 2132).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2133 /* liquid-what */).clone(), rt::k(K + 2134).clone(), rt::k(K + 2135).clone(), rt::k(K + 2136).clone(), V::Int(2), rt::k(K + 2132).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2137 /* gas-what */).clone(), rt::k(K + 2138).clone(), rt::k(K + 2139).clone(), rt::k(K + 2140).clone(), V::Int(2), rt::k(K + 2132).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2141 /* organ-what */).clone(), rt::k(K + 2142).clone(), rt::k(K + 2143).clone(), rt::k(K + 2144).clone(), V::Int(2), rt::k(K + 2145).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2146 /* species-what */).clone(), rt::k(K + 2147).clone(), rt::k(K + 2148).clone(), rt::k(K + 2149).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2150 /* enzyme-what */).clone(), rt::k(K + 2151).clone(), rt::k(K + 2152).clone(), rt::k(K + 2153).clone(), V::Int(2), rt::k(K + 2154).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2155 /* hormone-what */).clone(), rt::k(K + 2156).clone(), rt::k(K + 2157).clone(), rt::k(K + 2158).clone(), V::Int(2), rt::k(K + 2154).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2159 /* carbohydrate-what */).clone(), rt::k(K + 2160).clone(), rt::k(K + 2161).clone(), rt::k(K + 2162).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2163 /* mineral-what */).clone(), rt::k(K + 2164).clone(), rt::k(K + 2165).clone(), rt::k(K + 2166).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2167 /* rock-what */).clone(), rt::k(K + 2168).clone(), rt::k(K + 2169).clone(), rt::k(K + 2170).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2171 /* habitat-what */).clone(), rt::k(K + 2172).clone(), rt::k(K + 2173).clone(), rt::k(K + 2174).clone(), V::Int(2), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2175 /* predator-what */).clone(), rt::k(K + 2176).clone(), rt::k(K + 2177).clone(), rt::k(K + 2178).clone(), V::Int(2), rt::k(K + 2179).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2180 /* protein-what */).clone(), rt::k(K + 2181).clone(), rt::k(K + 2182).clone(), rt::k(K + 2183).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2184 /* vaccine-what */).clone(), rt::k(K + 2185).clone(), rt::k(K + 2186).clone(), rt::k(K + 2187).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2188 /* vitamin-what */).clone(), rt::k(K + 2189).clone(), rt::k(K + 2190).clone(), rt::k(K + 2191).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2192 /* metal-what */).clone(), rt::k(K + 2193).clone(), rt::k(K + 2194).clone(), rt::k(K + 2195).clone(), V::Int(3), rt::k(K + 2021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2196 /* digestion-what */).clone(), rt::k(K + 2197).clone(), rt::k(K + 2198).clone(), rt::k(K + 2199).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2200 /* voltage-what */).clone(), rt::k(K + 2201).clone(), rt::k(K + 2202).clone(), rt::k(K + 2203).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2204 /* watt-what */).clone(), rt::k(K + 2205).clone(), rt::k(K + 2206).clone(), rt::k(K + 2207).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::k(K + 2208))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2209 /* circuit-what */).clone(), rt::k(K + 2210).clone(), rt::k(K + 2211).clone(), rt::k(K + 2212).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_7() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2213 /* conductor-what */).clone(), rt::k(K + 2214).clone(), rt::k(K + 2215).clone(), rt::k(K + 2216).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2217 /* insulator-what */).clone(), rt::k(K + 2218).clone(), rt::k(K + 2219).clone(), rt::k(K + 2220).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2221 /* shadow-what */).clone(), rt::k(K + 2222).clone(), rt::k(K + 2223).clone(), rt::k(K + 2224).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2225 /* reflection-what */).clone(), rt::k(K + 2226).clone(), rt::k(K + 2227).clone(), rt::k(K + 2228).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2229 /* osmosis-what */).clone(), rt::k(K + 2230).clone(), rt::k(K + 2231).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2232).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2233 /* diffusion-what */).clone(), rt::k(K + 2234).clone(), rt::k(K + 2235).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2232).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2236 /* neuron-what */).clone(), rt::k(K + 2237).clone(), rt::k(K + 2238).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2240 /* chromosome-what */).clone(), rt::k(K + 2241).clone(), rt::k(K + 2242).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2243).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2244 /* rna-what */).clone(), rt::k(K + 2245).clone(), rt::k(K + 2246).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2247).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2248 /* isotope-what */).clone(), rt::k(K + 2249).clone(), rt::k(K + 2250).clone(), rt::k(K + 2251).clone(), V::Int(2), rt::k(K + 2252).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2253 /* ion-what */).clone(), rt::k(K + 2254).clone(), rt::k(K + 2255).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2256).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2257 /* catalyst-what */).clone(), rt::k(K + 2258).clone(), rt::k(K + 2259).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 2260).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2261 /* soil-what */).clone(), rt::k(K + 2262).clone(), rt::k(K + 2263).clone(), rt::k(K + 2264).clone(), V::Int(2), rt::k(K + 2265).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2266 /* mammal-what */).clone(), rt::k(K + 2267).clone(), rt::k(K + 2268).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2269 /* reptile-what */).clone(), rt::k(K + 2270).clone(), rt::k(K + 2271).clone(), rt::k(K + 2272).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2273 /* amphibian-what */).clone(), rt::k(K + 2274).clone(), rt::k(K + 2275).clone(), rt::k(K + 2276).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2277 /* insect-what */).clone(), rt::k(K + 2278).clone(), rt::k(K + 2279).clone(), rt::k(K + 2280).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2281 /* bird-what */).clone(), rt::k(K + 2282).clone(), rt::k(K + 2283).clone(), rt::k(K + 2284).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2285 /* bird-at-the-window */).clone(), rt::k(K + 2286).clone(), rt::k(K + 2287).clone(), rt::k(K + 2288).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2289 /* a-stunned-bird */).clone(), rt::k(K + 2290).clone(), rt::k(K + 2291).clone(), rt::k(K + 2292).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2293 /* fish-what */).clone(), rt::k(K + 2294).clone(), rt::k(K + 2295).clone(), rt::k(K + 2296).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2297 /* planet-what */).clone(), rt::k(K + 2298).clone(), rt::k(K + 2299).clone(), rt::k(K + 2300).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2301 /* orbit-what */).clone(), rt::k(K + 2302).clone(), rt::k(K + 2303).clone(), rt::k(K + 2304).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2305 /* solar-system-what */).clone(), rt::k(K + 2306).clone(), rt::k(K + 2307).clone(), rt::k(K + 2308).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2309 /* asteroid-what */).clone(), rt::k(K + 2310).clone(), rt::k(K + 2311).clone(), rt::k(K + 2312).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2313 /* evaporation-what */).clone(), rt::k(K + 2314).clone(), rt::k(K + 2315).clone(), rt::k(K + 2316).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_8() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2317 /* condensation-what */).clone(), rt::k(K + 2318).clone(), rt::k(K + 2319).clone(), rt::k(K + 2320).clone(), V::Int(0), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2321 /* life-cycle-what */).clone(), rt::k(K + 2322).clone(), rt::k(K + 2323).clone(), rt::k(K + 2324).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2325 /* triangle-what */).clone(), rt::k(K + 2326).clone(), rt::k(K + 2327).clone(), rt::k(K + 2328).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2329 /* quadrilateral-what */).clone(), rt::k(K + 2330).clone(), rt::k(K + 2331).clone(), rt::k(K + 2332).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2333 /* diameter-what */).clone(), rt::k(K + 2334).clone(), rt::k(K + 2335).clone(), rt::k(K + 2336).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2337 /* vertebrate-what */).clone(), rt::k(K + 2338).clone(), rt::k(K + 2339).clone(), rt::k(K + 2340).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2341 /* invertebrate-what */).clone(), rt::k(K + 2342).clone(), rt::k(K + 2343).clone(), rt::k(K + 2344).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2345 /* erosion-what */).clone(), rt::k(K + 2346).clone(), rt::k(K + 2347).clone(), rt::k(K + 2348).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2349 /* moon-orbit */).clone(), rt::k(K + 2350).clone(), rt::k(K + 2351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2352 /* moon-what */).clone(), rt::k(K + 2353).clone(), rt::k(K + 2354).clone(), rt::k(K + 2355).clone(), V::Int(2), rt::g_checked(n::G_DEFINITION_ASK, "DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_PLANET_SIZES, rt::k(K + 2356).clone());
    rt::gset(n::G__SIZE_ASK, rt::k(K + 2357).clone());
    rt::gset(n::G__the_planet_size, rt::def(&SIG__the_planet_size, vec![], self::_the_planet_size));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2358 /* planet-size */).clone(), V::tuple(vec![rt::k(K + 2359).clone(), rt::g_checked(n::G__SIZE_ASK, "_SIZE_ASK")?]), rt::g(n::G__the_planet_size), rt::k(K + 2360).clone(), V::Int(2), rt::g_checked(n::G__SIZE_ASK, "_SIZE_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_BUILDING_STANDS, rt::k(K + 2361).clone());
    rt::gset(n::G_CRANE_STANDS, rt::k(K + 2362).clone());
    rt::gset(n::G_BRIDGE_STANDS, rt::k(K + 2363).clone());
    rt::gset(n::G_CHIMNEY_STANDS, rt::k(K + 2364).clone());
    rt::gset(n::G_TREE_STANDS, rt::k(K + 2365).clone());
    rt::gset(n::G_PLANT_STANDS, rt::k(K + 2366).clone());
    rt::gset(n::G_GARDEN_PLANT_STANDS, rt::k(K + 2367).clone());
    rt::gset(n::G_GARDEN_PLANTS, rt::pattern(rt::k(K + 2368), &V::Int(0))?);
    rt::gset(n::G_STANDING_WORDS, rt::k(K + 2369).clone());
    rt::gset(n::G__tall_thing, rt::def(&SIG__tall_thing, vec![], self::_tall_thing));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2370 /* tall-things-stand-up */).clone(), V::tuple(vec![rt::k(K + 2371).clone(), rt::g_checked(n::G_STANDING_WORDS, "STANDING_WORDS")?]), rt::g(n::G__tall_thing), rt::k(K + 2372).clone(), V::Int(1), rt::k(K + 2373).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_STRUCTURE_ANSWERS, rt::k(K + 2374).clone());
    rt::gset(n::G__a_tunnel_named, rt::def(&SIG__a_tunnel_named, vec![], self::_a_tunnel_named));
    rt::gset(n::G_PLACES_WITH_A_TALLEST, rt::k(K + 2375).clone());
    rt::gset(n::G_PLACES_WITH_A_LONGEST, rt::k(K + 2376).clone());
    rt::gset(n::G__the_place_asked, rt::def(&SIG__the_place_asked, vec![V::Undef, rt::g_checked(n::G_PLACES_WITH_A_TALLEST, "PLACES_WITH_A_TALLEST")?], self::_the_place_asked));
    rt::gset(n::G__the_longest_bridge, rt::def(&SIG__the_longest_bridge, vec![], self::_the_longest_bridge));
    rt::gset(n::G__a_kind_of_bridge, rt::def(&SIG__a_kind_of_bridge, vec![], self::_a_kind_of_bridge));
    rt::gset(n::G_TALL_BUILDINGS, rt::k(K + 2377).clone());
    rt::gset(n::G__the_tallest_building, rt::def(&SIG__the_tallest_building, vec![], self::_the_tallest_building));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2378 /* the-tallest-building */).clone(), rt::k(K + 2379).clone(), rt::g(n::G__the_tallest_building), rt::k(K + 2380).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2381 /* a-kind-of-bridge */).clone(), rt::k(K + 2382).clone(), rt::g(n::G__a_kind_of_bridge), rt::k(K + 2383).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__DEFINE, rt::k(K + 2384).clone());
    rt::gset(n::G__DEFINITION_FILLER, rt::b(B::frozenset, &[rt::k(K + 2385).clone()], &[])?);
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G_MASS_OR_WEIGHT_WORDS, rt::k(K + 2386).clone());
    rt::gset(n::G_MASS_OR_WEIGHT_UNITS, rt::k(K + 2387).clone());
    rt::gset(n::G_asks_about_mass_or_weight, rt::def(&SIG_asks_about_mass_or_weight, vec![], self::asks_about_mass_or_weight));
    rt::gset(n::G__mass_and_weight, rt::def(&SIG__mass_and_weight, vec![], self::_mass_and_weight));
    Ok(())
}

fn init_9() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2388 /* mass-and-weight */).clone(), V::tuple(vec![rt::k(K + 2389).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2390))?]), rt::g(n::G__mass_and_weight), rt::k(K + 2391).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_asks_about_mass_or_weight), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__kinetic_and_potential, rt::def(&SIG__kinetic_and_potential, vec![], self::_kinetic_and_potential));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2392 /* kinetic-and-potential-energy */).clone(), V::tuple(vec![rt::k(K + 2393).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2394))?]), rt::g(n::G__kinetic_and_potential), rt::k(K + 2395).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2396 /* electrical-resistance */).clone(), V::tuple(vec![rt::k(K + 2397).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2398))?]), rt::k(K + 2399).clone(), rt::k(K + 2400).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2401 /* respiration */).clone(), V::tuple(vec![rt::k(K + 2402).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2403))?]), rt::k(K + 2404).clone(), rt::k(K + 2405).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__mitosis_meiosis, rt::def(&SIG__mitosis_meiosis, vec![], self::_mitosis_meiosis));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2406 /* mitosis-and-meiosis */).clone(), V::tuple(vec![rt::k(K + 2407).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2408))?]), rt::g(n::G__mitosis_meiosis), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__frequency_wavelength_amplitude, rt::def(&SIG__frequency_wavelength_amplitude, vec![], self::_frequency_wavelength_amplitude));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2409 /* frequency */).clone(), V::tuple(vec![rt::k(K + 2410).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2411))?]), rt::g(n::G__frequency_wavelength_amplitude), rt::k(K + 2412).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2413 /* rock-cycle */).clone(), V::tuple(vec![rt::k(K + 2414).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2415))?]), rt::k(K + 2416).clone(), rt::k(K + 2417).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__NEWTON_SECOND, rt::k(K + 2418).clone());
    rt::gset(n::G__NEWTON_FIRST, rt::k(K + 2419).clone());
    rt::gset(n::G__NEWTON_THIRD, rt::k(K + 2420).clone());
    rt::gset(n::G__NEWTON_EACH, rt::pattern(rt::k(K + 2421), &V::Int(0))?);
    rt::gset(n::G__NEWTON_WORD, rt::k(K + 2422).clone());
    rt::gset(n::G__newtons_laws, rt::def(&SIG__newtons_laws, vec![], self::_newtons_laws));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2423 /* newtons-laws */).clone(), V::tuple(vec![rt::k(K + 2424).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2425))?]), rt::g(n::G__newtons_laws), rt::k(K + 2426).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2427 /* acceleration */).clone(), V::tuple(vec![rt::k(K + 2428).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2429))?]), rt::k(K + 2430).clone(), rt::k(K + 2431).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2432 /* momentum */).clone(), V::tuple(vec![rt::k(K + 2433).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2434))?]), rt::k(K + 2435).clone(), rt::k(K + 2436).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__speed_and_velocity, rt::def(&SIG__speed_and_velocity, vec![], self::_speed_and_velocity));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2437 /* speed-and-velocity */).clone(), V::tuple(vec![rt::k(K + 2438).clone(), rt::add(&rt::g_checked(n::G__DEFINE, "_DEFINE")?, rt::k(K + 2439))?]), rt::g(n::G__speed_and_velocity), rt::k(K + 2440).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SKY_ASK, rt::k(K + 2441).clone());
    rt::gset(n::G__RECORD_WORDS, rt::k(K + 2442).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2443 /* solstice-what */).clone(), V::tuple(vec![rt::k(K + 2444).clone(), rt::g_checked(n::G__SKY_ASK, "_SKY_ASK")?]), rt::k(K + 2445).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2446))?, V::Int(2), rt::g_checked(n::G__SKY_ASK, "_SKY_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2447 /* equinox-what */).clone(), V::tuple(vec![rt::k(K + 2448).clone(), rt::g_checked(n::G__SKY_ASK, "_SKY_ASK")?]), rt::k(K + 2449).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2450))?, V::Int(2), rt::g_checked(n::G__SKY_ASK, "_SKY_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2451 /* crystal-what */).clone(), rt::k(K + 2452).clone(), rt::k(K + 2453).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2454))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2456 /* coral-what */).clone(), rt::k(K + 2457).clone(), rt::k(K + 2458).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2459))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2460 /* antibody-what */).clone(), rt::k(K + 2461).clone(), rt::k(K + 2462).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2463))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MEASURED, rt::k(K + 2464).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2465 /* lever-what */).clone(), V::tuple(vec![rt::k(K + 2466).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2467))?]), rt::k(K + 2468).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2469))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2470 /* pulley-what */).clone(), V::tuple(vec![rt::k(K + 2471).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2467))?]), rt::k(K + 2472).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2473))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2474 /* gear-what */).clone(), V::tuple(vec![rt::k(K + 2475).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2476))?]), rt::k(K + 2477).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2478))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2479 /* pendulum-what */).clone(), V::tuple(vec![rt::k(K + 2480).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2481))?]), rt::k(K + 2482).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2483))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2484 /* torque-what */).clone(), V::tuple(vec![rt::k(K + 2485).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2486))?]), rt::k(K + 2487).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2488))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2489 /* buoyancy-what */).clone(), V::tuple(vec![rt::k(K + 2490).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2491))?]), rt::k(K + 2492).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2493))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2494 /* viscosity-what */).clone(), V::tuple(vec![rt::k(K + 2495).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2496))?]), rt::k(K + 2497).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2498))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2499 /* convection-what */).clone(), V::tuple(vec![rt::k(K + 2500).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2501).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2502))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_10() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2503 /* conduction-what */).clone(), V::tuple(vec![rt::k(K + 2504).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2505).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2506))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2507 /* radiation-what */).clone(), V::tuple(vec![rt::k(K + 2508).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2509))?]), rt::k(K + 2510).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2511))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2512 /* refraction-what */).clone(), V::tuple(vec![rt::k(K + 2513).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2514).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2515))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2516 /* decibel-what */).clone(), V::tuple(vec![rt::k(K + 2517).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2518))?]), rt::k(K + 2519).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2520))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2521 /* solvent-what */).clone(), V::tuple(vec![rt::k(K + 2522).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2523))?]), rt::k(K + 2524).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2525))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2526 /* half-life-what */).clone(), V::tuple(vec![rt::k(K + 2527).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2528))?]), rt::k(K + 2529).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2530))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2531 /* radioactivity-what */).clone(), V::tuple(vec![rt::k(K + 2532).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2533))?]), rt::k(K + 2534).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2535))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2536 /* equator-what */).clone(), rt::k(K + 2537).clone(), rt::k(K + 2538).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2539))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2540 /* latitude-what */).clone(), rt::k(K + 2541).clone(), rt::k(K + 2542).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2543))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2544 /* longitude-what */).clone(), rt::k(K + 2545).clone(), rt::k(K + 2546).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2547))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2548 /* nebula-what */).clone(), rt::k(K + 2549).clone(), rt::k(K + 2550).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2551))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2552 /* herbivore-what */).clone(), V::tuple(vec![rt::k(K + 2553).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2554).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2555))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2556 /* carnivore-what */).clone(), V::tuple(vec![rt::k(K + 2557).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2558).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2559))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2560 /* omnivore-what */).clone(), V::tuple(vec![rt::k(K + 2561).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2562).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2563))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2564 /* prey-what */).clone(), V::tuple(vec![rt::k(K + 2565).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2566).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2567))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2568 /* biome-what */).clone(), V::tuple(vec![rt::k(K + 2569).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2570).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2571))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2572 /* niche-what */).clone(), rt::k(K + 2573).clone(), rt::k(K + 2574).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2575))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2576 /* lichen-what */).clone(), V::tuple(vec![rt::k(K + 2577).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2578).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2579))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2580 /* plankton-what */).clone(), V::tuple(vec![rt::k(K + 2581).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2582).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2583))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2584 /* spore-what */).clone(), V::tuple(vec![rt::k(K + 2585).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2586).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2587))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2588 /* nectar-what */).clone(), V::tuple(vec![rt::k(K + 2589).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2590).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2591))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2592 /* alloy-what */).clone(), V::tuple(vec![rt::k(K + 2593).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2594))?]), rt::k(K + 2595).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2596))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2597 /* sublimation-what */).clone(), V::tuple(vec![rt::k(K + 2598).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2599))?]), rt::k(K + 2600).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2601))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2602 /* distillation-what */).clone(), V::tuple(vec![rt::k(K + 2603).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2604))?]), rt::k(K + 2605).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2606))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2607 /* filtration-what */).clone(), V::tuple(vec![rt::k(K + 2608).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2604))?]), rt::k(K + 2609).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2610))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2611 /* oxidation-what */).clone(), V::tuple(vec![rt::k(K + 2612).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2613))?]), rt::k(K + 2614).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2615))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2616 /* combustion-what */).clone(), V::tuple(vec![rt::k(K + 2617).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2613))?]), rt::k(K + 2618).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2619))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2620 /* proton-what */).clone(), V::tuple(vec![rt::k(K + 2621).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2622))?]), rt::k(K + 2623).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2624))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2625 /* electron-what */).clone(), V::tuple(vec![rt::k(K + 2626).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2622))?]), rt::k(K + 2627).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2628))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2629 /* exothermic-what */).clone(), V::tuple(vec![rt::k(K + 2630).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2613))?]), rt::k(K + 2631).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2632))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2633 /* suspension-what */).clone(), rt::k(K + 2634).clone(), rt::k(K + 2635).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2636))?, V::Int(2), rt::k(K + 2455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2637 /* colloid-what */).clone(), V::tuple(vec![rt::k(K + 2638).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2639))?]), rt::k(K + 2640).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2641))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2642 /* covalent-bond-what */).clone(), V::tuple(vec![rt::k(K + 2643).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2644))?]), rt::k(K + 2645).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2646))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2647 /* electrolysis-what */).clone(), V::tuple(vec![rt::k(K + 2648).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2613))?]), rt::k(K + 2649).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2650))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_11() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2651 /* meteorite-what */).clone(), V::tuple(vec![rt::k(K + 2652).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2653).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2654))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2655 /* pulsar-what */).clone(), V::tuple(vec![rt::k(K + 2656).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2657).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2658))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_THE_ROCK, rt::b(B::frozenset, &[rt::split(rt::k(K + 2659))?], &[])?);
    rt::gset(n::G_THE_SKY, rt::b(B::frozenset, &[rt::split(rt::k(K + 2660))?], &[])?);
    rt::gset(n::G__the_rock_and_not_the_sky, rt::def(&SIG__the_rock_and_not_the_sky, vec![], self::_the_rock_and_not_the_sky));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2661 /* weathering-what */).clone(), V::tuple(vec![rt::k(K + 2662).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2663))?]), rt::k(K + 2664).clone(), rt::k(K + 2665).clone(), V::Int(6), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_rock_and_not_the_sky), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2666 /* rain-shadow-what */).clone(), V::tuple(vec![rt::k(K + 2667).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2668))?]), rt::k(K + 2669).clone(), rt::k(K + 2670).clone(), V::Int(6), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__the_ocean_current, rt::def(&SIG__the_ocean_current, vec![], self::_the_ocean_current));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2671 /* gulf-stream-what */).clone(), V::tuple(vec![rt::k(K + 2672).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2673))?]), rt::k(K + 2674).clone(), rt::k(K + 2675).clone(), V::Int(6), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_ocean_current), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2676 /* tide-pool-what */).clone(), V::tuple(vec![rt::k(K + 2677).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2678).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2679 /* sediment-what */).clone(), V::tuple(vec![rt::k(K + 2680).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2681).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2682))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2683 /* magma-what */).clone(), V::tuple(vec![rt::k(K + 2684).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2685).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2686))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2687 /* lava-what */).clone(), V::tuple(vec![rt::k(K + 2688).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2689).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2690))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2691 /* earthquake-what */).clone(), V::tuple(vec![rt::k(K + 2692).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2693).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2694))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2695 /* sea-breeze-what */).clone(), V::tuple(vec![rt::k(K + 2696).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2697).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2698))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2699 /* precipitation-what */).clone(), V::tuple(vec![rt::k(K + 2700).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2701))?]), rt::k(K + 2702).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2703))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2704 /* carbon-footprint-what */).clone(), V::tuple(vec![rt::k(K + 2705).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2706).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2707))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2708 /* clay-what */).clone(), V::tuple(vec![rt::k(K + 2709).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2710))?]), rt::k(K + 2711).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2712))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2713 /* fault-line-what */).clone(), V::tuple(vec![rt::k(K + 2714).clone(), rt::g_checked(n::G__MEASURED, "_MEASURED")?]), rt::k(K + 2715).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2716))?, V::Int(2), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SLEEP_MAGNESIUM, rt::k(K + 2717).clone());
    rt::gset(n::G__SLEEP_VALERIAN, rt::k(K + 2718 /* Valerian and the herbal teas do very little in trials. */).clone());
    rt::gset(n::G__SLEEP_GUMMIES, rt::k(K + 2719).clone());
    rt::gset(n::G__SLEEP_HABIT, rt::k(K + 2720).clone());
    rt::gset(n::G__SLEEP_CHILD, rt::k(K + 2721 /* For a child, ask a pharmacist or the GP first. */).clone());
    rt::gset(n::G__SLEEP_CHILD_WORDS, rt::k(K + 2722).clone());
    rt::gset(n::G__sleep_supplements_reply, rt::def(&SIG__sleep_supplements_reply, vec![], self::_sleep_supplements_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2723 /* sleep-supplements */).clone(), rt::k(K + 2724).clone(), rt::g(n::G__sleep_supplements_reply), rt::k(K + 2725).clone(), V::Int(1), rt::k(K + 2726).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2727 /* vacuum-what */).clone(), V::tuple(vec![rt::k(K + 2728).clone(), rt::add(&rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::k(K + 2729))?]), rt::k(K + 2730).clone(), rt::add(&rt::g_checked(n::G__RECORD_WORDS, "_RECORD_WORDS")?, rt::k(K + 2731))?, V::Int(4), rt::g_checked(n::G__MEASURED, "_MEASURED")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 2732 /* carbon-footprint */).clone(), rt::k(K + 2733).clone(), rt::k(K + 2734).clone(), rt::k(K + 2735).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    init_10()?;
    init_11()?;
    Ok(())
}
