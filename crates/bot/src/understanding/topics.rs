//! Generated from `bot/understanding/topics.py` by tools/py2rs.py.
//!
//! What the line is about: the topic, the things it names, and the numbers in it.
//!
//! Data first: every topic is a small vocabulary of distinctive words ("strong"), ordinary words
//! ("weak") and short phrases. A match scores 2 for a strong word, 3 for a phrase and 1 for a
//! weak word, so a distinctive word beats a generic one, and a line only gets a topic when
//! something in it really points that way. Ties go to the topic mentioned last, because people
//! end a line with what they actually want.
//!
//! Entities come from what the line names: capitalised names ("Lisbon", "Gone Girl"), the people
//! it mentions ("my daughter"), quoted titles, and the everyday things in the vocabulary above.
//! Numbers come with their unit when the line gives one ("2kg", "20 minutes", "15%").
//!
//! The understanding lane owns this file; extend a vocabulary rather than special-casing a line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 525;
const K: u32 = 75607;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 40876;
    pub const G_lexicon: u32 = 40877;
    pub const G_A_GUT_ONLY: u32 = 40878;
    pub const G_ADDRESS_WORDS: u32 = 40879;
    pub const G_VERDICT_NOUNS: u32 = 40880;
    pub const G__asks_back: u32 = 40881;
    pub const G_a_bad_verdict: u32 = 40882;
    pub const G_small_talk_only: u32 = 40883;
    pub const G_COMMON_WORDS: u32 = 40884;
    pub const G_background_positions: u32 = 40885;
    pub const G_reason_positions: u32 = 40886;
    pub const G_normalize: u32 = 40887;
    pub const G_STRONG: u32 = 40888;
    pub const G_WEAK: u32 = 40889;
    pub const G_THING_WORDS: u32 = 40890;
    pub const G_SUMS_AFTER: u32 = 40891;
    pub const G_NUMBER_WORDS: u32 = 40892;
    pub const G_SUM_MONEY: u32 = 40893;
    pub const G_EXERCISE_AFTER: u32 = 40894;
    pub const G_EXERCISE_NOUNS: u32 = 40895;
    pub const G__work_out_sums: u32 = 40896;
    pub const G_CANCELS: u32 = 40897;
    pub const G_CANCEL_AFTER: u32 = 40898;
    pub const G_PHRASES: u32 = 40899;
    pub const G_NOT_THINGS: u32 = 40900;
    pub const G_THINGS: u32 = 40901;
    pub const G_PLACES: u32 = 40902;
    pub const G_UNIT_WORDS: u32 = 40903;
    pub const G_WORD_NUMBERS: u32 = 40904;
    pub const G_FIGURE_SIZE_WORDS: u32 = 40905;
    pub const G_NUMBER_RE: u32 = 40906;
    pub const G_CLIPPED_UNIT_WORDS: u32 = 40907;
    pub const G_CLIPPED_AFTER_A_SLASH: u32 = 40908;
    pub const G_MIXED_FRACTION: u32 = 40909;
    pub const G_MIXED_JOINERS: u32 = 40910;
    pub const G__BREAKS: u32 = 40911;
    pub const G_CARRY: u32 = 40912;
    pub const G_BODY: u32 = 40913;
    pub const G_HURTS: u32 = 40914;
    pub const G_SKIN_STATES: u32 = 40915;
    pub const G_SKIN_REACH: u32 = 40916;
    pub const G_SKIN_BOOST: u32 = 40917;
    pub const G_SKIN_PARTS: u32 = 40918;
    pub const G_HEAD_WORDS: u32 = 40919;
    pub const G_HEAD_FOG: u32 = 40920;
    pub const G_HEAD_FOG_REACH: u32 = 40921;
    pub const G_HEAD_FOG_BOOST: u32 = 40922;
    pub const G__head_fog: u32 = 40923;
    pub const G__skin_state: u32 = 40924;
    pub const G_PLAYS_UP_BEFORE: u32 = 40925;
    pub const G_PLAY_UP_REACH: u32 = 40926;
    pub const G_PART_UP_BOOST: u32 = 40927;
    pub const G__a_part_plays_up: u32 = 40928;
    pub const G_HURT_BOOST: u32 = 40929;
    pub const G_CONDITION_BOOST: u32 = 40930;
    pub const G_CONDITIONS: u32 = 40931;
    pub const G_CONDITION_NEEDS_PART: u32 = 40932;
    pub const G_CONDITION_NEEDS_WORD: u32 = 40933;
    pub const G_CONDITION_OTHER_LIFE: u32 = 40934;
    pub const G_CONDITION_NOT_NEXT: u32 = 40935;
    pub const G_CONDITION_REACH: u32 = 40936;
    pub const G__named_condition: u32 = 40937;
    pub const G_UNWELL_BOOST: u32 = 40938;
    pub const G_PEOPLE_TOPICS: u32 = 40939;
    pub const G_UNWELL_SIGNS: u32 = 40940;
    pub const G_UNWELL_NOT: u32 = 40941;
    pub const G_NOUNY_SIGNS: u32 = 40942;
    pub const G_EXTRA_PEOPLE: u32 = 40943;
    pub const G__person_words: u32 = 40944;
    pub const G_SIGN_FOLLOWS: u32 = 40945;
    pub const G_HEARERS: u32 = 40946;
    pub const G_COMMS: u32 = 40947;
    pub const G_BEHAVIOUR: u32 = 40948;
    pub const G_SIGN_NOT_AFTER: u32 = 40949;
    pub const G_UNWELL_IDIOMS: u32 = 40950;
    pub const G_PETS: u32 = 40951;
    pub const G_OWNERS: u32 = 40952;
    pub const G_ANIMALS: u32 = 40953;
    pub const G_PET_BOOST: u32 = 40954;
    pub const G_COUNTRY_BOOST: u32 = 40955;
    pub const G_GIFT_WORDS: u32 = 40956;
    pub const G_GIFT_ALWAYS: u32 = 40957;
    pub const G_GIVE_VERB: u32 = 40958;
    pub const G_GIFT_WANTING: u32 = 40959;
    pub const G_GIVE_TO: u32 = 40960;
    pub const G_GIFT_OCCASION: u32 = 40961;
    pub const G_GIFT_ASKING: u32 = 40962;
    pub const G_GIVE_THING: u32 = 40963;
    pub const G_GIFT_BOOST: u32 = 40964;
    pub const G_GIFTS_OR_OCCASIONS: u32 = 40965;
    pub const G_GIVE_THINGS: u32 = 40966;
    pub const G_GIVE_DETERMINERS: u32 = 40967;
    pub const G_GIVE_RELATIVE: u32 = 40968;
    pub const G_CROP_STATES: u32 = 40969;
    pub const G_CROP_KITCHEN: u32 = 40970;
    pub const G_CROPS: u32 = 40971;
    pub const G_GROWING_PLACES: u32 = 40972;
    pub const G_CROP_BOOST: u32 = 40973;
    pub const G_TRAVEL_CUES: u32 = 40974;
    pub const G_WORLD: u32 = 40975;
    pub const G_WORLD_NOT: u32 = 40976;
    pub const G_NATURE_WORDS: u32 = 40977;
    pub const G_MECHANISM: u32 = 40978;
    pub const G_MECHANISM_HOW: u32 = 40979;
    pub const G_SCIENCE_BOOST: u32 = 40980;
    pub const G_VERB_CUES: u32 = 40981;
    pub const G_STUDY_OBJECTS: u32 = 40982;
    pub const G_DETERMINERS: u32 = 40983;
    pub const G_BODY_CUES: u32 = 40984;
    pub const G_PARTS: u32 = 40985;
    pub const G_BODY_OR_SELF: u32 = 40986;
    pub const G_CUE_CARRIERS: u32 = 40987;
    pub const G_JUDGEMENT_OF_RECORD: u32 = 40988;
    pub const G_NOT_CUT_OUT: u32 = 40989;
    pub const G_NOT_WORDS: u32 = 40990;
    pub const G_OWN_SELF: u32 = 40991;
    pub const G_OTHER_PERSON: u32 = 40992;
    pub const G_reads_as_unfit: u32 = 40993;
    pub const G_GIVING_UP: u32 = 40994;
    pub const G_GIVEN_UP_FOOD: u32 = 40995;
    pub const G_GIVING_UP_BOOST: u32 = 40996;
    pub const G__a_habit_given_up: u32 = 40997;
    pub const G_GENERIC: u32 = 40998;
    pub const G_POLYSEMOUS: u32 = 40999;
    pub const G_PORTION_WORDS: u32 = 41000;
    pub const G_PORTION_UNITS: u32 = 41001;
    pub const G_POLY_FORMS: u32 = 41002;
    pub const G_SEASONS: u32 = 41003;
    pub const G_WEATHER_BEFORE: u32 = 41004;
    pub const G_WEATHER_ITSELF: u32 = 41005;
    pub const G_SENSE_WEIGHT: u32 = 41006;
    pub const G_SENSE_REACH: u32 = 41007;
    pub const G_SENSE_NEAR: u32 = 41008;
    pub const G_MACHINE_BIN_WORDS: u32 = 41009;
    pub const G_SENSE_PAIRS: u32 = 41010;
    pub const G_the_bin_is_on_a_machine: u32 = 41011;
    pub const G_TWO_LIVES: u32 = 41012;
    pub const G_TWO_LIVES_FORMS: u32 = 41013;
    pub const G_TWO_LIVES_REACH: u32 = 41014;
    pub const G__A_STATE_VERB: u32 = 41015;
    pub const G__THE_OWNER_SETTLES: u32 = 41016;
    pub const G__POSSESSIVE: u32 = 41017;
    pub const G__NOT_THE_SUBJECT: u32 = 41018;
    pub const G_unclear_subject: u32 = 41019;
    pub const G_SENSE_ELSEWHERE: u32 = 41020;
    pub const G_TEETHING_IS_A_FAULT: u32 = 41021;
    pub const G_TEETHING_AND_A_CHILD: u32 = 41022;
    pub const G__teething_is_a_fault: u32 = 41023;
    pub const G_SENSE_ELSEWHERE_FORMS: u32 = 41024;
    pub const G_BODY_TWO_LIFE: u32 = 41025;
    pub const G_OWNING_WORDS: u32 = 41026;
    pub const G_COLD_WORDS: u32 = 41027;
    pub const G_HOT_WORDS: u32 = 41028;
    pub const G_WARMTH_WORDS: u32 = 41029;
    pub const G_WARMTH_ARE: u32 = 41030;
    pub const G_WARMTH_DEGREE: u32 = 41031;
    pub const G_WARMTH_HABITUAL: u32 = 41032;
    pub const G_WARMTH_THEN: u32 = 41033;
    pub const G_COLD_PEOPLE: u32 = 41034;
    pub const G_the_warmth_said: u32 = 41035;
    pub const G__means_something_else: u32 = 41036;
    pub const G_says_another_thing: u32 = 41037;
    pub const G_names_another_thing: u32 = 41038;
    pub const G_MACHINE_WORD_CUES: u32 = 41039;
    pub const G_MACHINE_WORD_PHRASES: u32 = 41040;
    pub const G_is_a_machine_word: u32 = 41041;
    pub const G_ASK_PHRASES: u32 = 41042;
    pub const G_ORDINARY_VERBS: u32 = 41043;
    pub const G__SENSE_TIERS: u32 = 41044;
    pub const G__forms: u32 = 41045;
    pub const G__sense_topic: u32 = 41046;
    pub const G__tiers: u32 = 41047;
    pub const G__form: u32 = 41048;
    pub const G__the_sense_the_cues_name: u32 = 41049;
    pub const G__sense_cue: u32 = 41050;
    pub const G__index: u32 = 41051;
    pub const G_CAR_NAMES: u32 = 41052;
    pub const G_TABLE: u32 = 41053;
    pub const G__takes_an_object: u32 = 41054;
    pub const G__acts_on_a_thing: u32 = 41055;
    pub const G_DEGREE_NOUNS: u32 = 41056;
    pub const G__thing_a_cue_acts_on: u32 = 41057;
    pub const G__acts_on_the_body: u32 = 41058;
    pub const G_RUN_OUT_BEFORE: u32 = 41059;
    pub const G__is_run_out: u32 = 41060;
    pub const G_WATCH_OUT_AFTER: u32 = 41061;
    pub const G_WATCHING: u32 = 41062;
    pub const G__watches_out_for: u32 = 41063;
    pub const G__says_nothing_here: u32 = 41064;
    pub const G_DRIVEN_PERSON: u32 = 41065;
    pub const G_DRIVEN_MOOD: u32 = 41066;
    pub const G_DRIVEN_TAIL: u32 = 41067;
    pub const G_DRIVEN_JOINERS: u32 = 41068;
    pub const G_DRIVES: u32 = 41069;
    pub const G_AGE_NOUNS: u32 = 41070;
    pub const G_AGE_IN_A_YEAR: u32 = 41071;
    pub const G_A_CHILD_TILL: u32 = 41072;
    pub const G_AGE_OF_A_CHILD_WORDS: u32 = 41073;
    pub const G_THE_PERSONS_OWN: u32 = 41074;
    pub const G_AGE_AFTER: u32 = 41075;
    pub const G__age_value: u32 = 41076;
    pub const G__ages_of_a_child: u32 = 41077;
    pub const G_BOOK_WORDS: u32 = 41078;
    pub const G_A_CHILD_TO_READ_FOR: u32 = 41079;
    pub const G__a_book_for_a_child: u32 = 41080;
    pub const G__drives_a_person: u32 = 41081;
    pub const G_IDIOM_PHRASES: u32 = 41082;
    pub const G__idiom_positions: u32 = 41083;
    pub const G__bad_verdict_positions: u32 = 41084;
    pub const G__drive_idiom: u32 = 41085;
    pub const G_COMPLAINT_OF: u32 = 41086;
    pub const G_COMPLAINT_OF_NEXT: u32 = 41087;
    pub const G_BODILY_OUTPUT: u32 = 41088;
    pub const G_BODILY_OUTPUT_NOUN: u32 = 41089;
    pub const G_SAMPLE_WORDS: u32 = 41090;
    pub const G_STOOL_AS_FURNITURE: u32 = 41091;
    pub const G_ONLY_A_STOOL: u32 = 41092;
    pub const G__is_a_complaint: u32 = 41093;
    pub const G_DERIVED_ENDINGS: u32 = 41094;
    pub const G_FAMILY_PAIRS: u32 = 41095;
    pub const G_FAMILY_STEM: u32 = 41096;
    pub const G_FAMILY_WORD: u32 = 41097;
    pub const G__FUNCTION_WORDS: u32 = 41098;
    pub const G__function_words: u32 = 41099;
    pub const G__family: u32 = 41100;
    pub const G__lookup: u32 = 41101;
    pub const G__is_a_portion: u32 = 41102;
    pub const G__the_weather_is_just_a_season: u32 = 41103;
    pub const G_score_topics: u32 = 41104;
    pub const G_TWO_HOMES: u32 = 41105;
    pub const G_LIVES: u32 = 41106;
    pub const G_unsure_words: u32 = 41107;
    pub const G_PLACE_OVER: u32 = 41108;
    pub const G__place_points: u32 = 41109;
    pub const G_TRAVEL_STRONG: u32 = 41110;
    pub const G_ASK_WORDS: u32 = 41111;
    pub const G_WANT_VERBS: u32 = 41112;
    pub const G_A_THING_WANTED: u32 = 41113;
    pub const G_WANTED_BEFORE_A_STOP: u32 = 41114;
    pub const G_A_PERSON_WHO_WANTS: u32 = 41115;
    pub const G__what_someone_else_wants: u32 = 41116;
    pub const G__looks_like_an_ask: u32 = 41117;
    pub const G_FRIEND_WORDS: u32 = 41118;
    pub const G_OWNED_BY: u32 = 41119;
    pub const G_FRIEND_BOOST: u32 = 41120;
    pub const G__names_a_friend_of_their_own: u32 = 41121;
    pub const G__the_persons_own_output: u32 = 41122;
    pub const G_own_output_word: u32 = 41123;
    pub const G__owns_an_animal: u32 = 41124;
    pub const G__a_crop_is_failing: u32 = 41125;
    pub const G__asks_mechanism: u32 = 41126;
    pub const G__sign_said_of_a_person: u32 = 41127;
    pub const G_NOSE_BLOCKED: u32 = 41128;
    pub const G_NOSE_BLOCKED_BOOST: u32 = 41129;
    pub const G__a_person_is_unwell: u32 = 41130;
    pub const G_MONEY_TIGHT: u32 = 41131;
    pub const G_MONEY_TIGHT_MAX: u32 = 41132;
    pub const G_BROKE_AS_SUBJECT: u32 = 41133;
    pub const G_BROKE_AS_TIME: u32 = 41134;
    pub const G_broke_at: u32 = 41135;
    pub const G_A_MONEY_WORD: u32 = 41136;
    pub const G_A_AMOUNT_NOUN: u32 = 41137;
    pub const G_A_AMOUNT_SYMBOL: u32 = 41138;
    pub const G_A_WAIT: u32 = 41139;
    pub const G_A_WAIT_TO: u32 = 41140;
    pub const G_BIG_PURSE: u32 = 41141;
    pub const G__purse_amount: u32 = 41142;
    pub const G__a_wait_follows: u32 = 41143;
    pub const G_purse_till_at: u32 = 41144;
    pub const G_tight_money_at: u32 = 41145;
    pub const G_STONE_VERBS: u32 = 41146;
    pub const G_STONE_COMPOUNDS: u32 = 41147;
    pub const G_stone_weight_at: u32 = 41148;
    pub const G_tight_on_money: u32 = 41149;
    pub const G_WORN_OUT: u32 = 41150;
    pub const G_WORN_OUT_SAID: u32 = 41151;
    pub const G_WORN_OUT_CUE: u32 = 41152;
    pub const G_WORN_OUT_LOOKBACK: u32 = 41153;
    pub const G_WORN_OUT_BOOST: u32 = 41154;
    pub const G__worn_out: u32 = 41155;
    pub const G_rank_topics: u32 = 41156;
    pub const G_gift_ask: u32 = 41157;
    pub const G__gift_ask: u32 = 41158;
    pub const G__gift_still_to_get: u32 = 41159;
    pub const G_subject_topic: u32 = 41160;
    pub const G_the_words_that_said: u32 = 41161;
    pub const G_detect_topic: u32 = 41162;
    pub const G__is_name: u32 = 41163;
    pub const G_NAME_BREAKS: u32 = 41164;
    pub const G_LEADING: u32 = 41165;
    pub const G__capitalised: u32 = 41166;
    pub const G_detect_entities: u32 = 41167;
    pub const G_PLACE_WORDS: u32 = 41168;
    pub const G_PLACE_WORDS_WITH_CUE: u32 = 41169;
    pub const G_NOT_PLACES: u32 = 41170;
    pub const G_WORK_WORDS: u32 = 41171;
    pub const G__said_as_a_place: u32 = 41172;
    pub const G_PLACE_THING: u32 = 41173;
    pub const G__placed_by_a_word: u32 = 41174;
    pub const G__has_travel_word: u32 = 41175;
    pub const G__places_a_name: u32 = 41176;
    pub const G_PLACE_HOMOGRAPHS: u32 = 41177;
    pub const G_COUNTRY_HOMOGRAPHS: u32 = 41178;
    pub const G_COUNTRY_CUES: u32 = 41179;
    pub const G_COMPARE_WORDS: u32 = 41180;
    pub const G_ARTICLES: u32 = 41181;
    pub const G__a_country_named: u32 = 41182;
    pub const G__set_in_a_place: u32 = 41183;
    pub const G__asked_as_a_country: u32 = 41184;
    pub const G_NAME_FRAMES: u32 = 41185;
    pub const G__names_a_person: u32 = 41186;
    pub const G_person_names: u32 = 41187;
    pub const G__names_a_place: u32 = 41188;
    pub const G__position: u32 = 41189;
    pub const G__thing: u32 = 41190;
    pub const G_WORD_DIGITS: u32 = 41191;
    pub const G__STEPPED_RELATIONS: u32 = 41192;
    pub const G__GRAND_RELATIONS: u32 = 41193;
    pub const G__KIN_BUILT: u32 = 41194;
    pub const G_RELATIONS: u32 = 41195;
    pub const G_PERSON_WORDS: u32 = 41196;
    pub const G_THE_PEOPLE: u32 = 41197;
    pub const G__spoken_numbers: u32 = 41198;
    pub const G_NUMBER_FILLER: u32 = 41199;
    pub const G_A_PORTION_UNITS: u32 = 41200;
    pub const G_OWNS_THE_UNIT: u32 = 41201;
    pub const G_A_PORTION_NEEDS_OF: u32 = 41202;
    pub const G__mixed_number: u32 = 41203;
    pub const G__the_figure_and_its_unit: u32 = 41204;
    pub const G_detect_numbers: u32 = 41205;
    pub const G_ONE_IS_A_THING: u32 = 41206;
    pub const G__counts_as_number: u32 = 41207;
}


/// Where "work out" is arithmetic or deciding, not the job and not the exercise.
///
/// "work out a percentage", "work out my hourly rate", "work out how much i owe" and
/// "work out if the loan is worth it" are sums, and there the word "work" is no evidence for
/// the work topic either. "work out at home", "work out three times a week" and "work out
/// more" are the exercise, and those keep both the word and the fitness phrase.
pub fn _work_out_sums(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_hits = V::Undef;
    let mut v_training = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_hits = rt::b(B::set, &[], &[])?;
    v_training = V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(&v_norm)? {
    let v_word = x2;
    if rt::contains(&rt::g(n::G_EXERCISE_NOUNS), &v_word)? { r1 = true; break 'g1; }
    }
r1 });
    'l4: for x3 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_index = u5[0].clone();
        v_word = u5[1].clone();
        if (!rt::contains(rt::k(K + 0), &v_word)? || rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))?) {
            continue 'l4;
        }
        if !rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "out") {
            continue 'l4;
        }
        v_after = rt::slice(&v_norm, &rt::add(&v_index, &V::Int(2))?, &rt::add(&v_index, &V::Int(8))?, &V::None)?;
        if (rt::ge(&V::int(rt::len(&v_after)?), &V::Int(3))? && rt::contains(&rt::g(n::G_NUMBER_WORDS), &rt::index(&v_after, &V::Int(0))?)? && rt::eq_str(&rt::index(&v_after, &V::Int(1))?, "times") && rt::contains(&rt::g(n::G_NUMBER_WORDS), &rt::index(&v_after, &V::Int(2))?)?) {
            let _ = rt::method(&v_hits, "add", &[v_index.clone()], &[])?;
            continue 'l4;
        }
        if (rt::truthy(&v_training) || { let mut r6 = false;
        'g6: for x7 in rt::iter(&rt::slice(&v_after, &V::None, &V::Int(3), &V::None)?)? {
        let v_word = x7;
        if rt::contains(&rt::g(n::G_EXERCISE_AFTER), &v_word)? { r6 = true; break 'g6; }
        }
r6 }) {
            continue 'l4;
        }
        if ({ let mut r8 = false;
        'g8: for x9 in rt::iter(&v_after)? {
        let v_word = x9;
        if (rt::contains(&rt::g(n::G_SUMS_AFTER), &v_word)? || rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_word)?) { r8 = true; break 'g8; }
        }
r8 } || { let mut r10 = false;
        'g10: for x11 in rt::iter(&v_after)? {
        let v_word = x11;
        if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { r10 = true; break 'g10; }
        }
r10 }) {
            let _ = rt::method(&v_hits, "add", &[v_index.clone()], &[])?;
        }
    }
    return Ok(v_hits.clone());
}
static SIG__work_out_sums: rt::Sig = rt::Sig { name: "_work_out_sums", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the speaker's own head, brain or mind is foggy or thick.
pub fn _head_fog(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_foggy = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_foggy = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u14 = rt::unpack(&x13, 2)?;
    let v_at = u14[0].clone();
    let v_word = u14[1].clone();
    if !rt::contains(&rt::g(n::G_HEAD_FOG), &v_word)? { continue; }
    l12.push(v_at.clone());
    }
l12 });
    if !rt::truthy(&v_foggy) {
        return Ok(V::Bool(false));
    }
    'l16: for x15 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w17 = x15;
        let u17 = rt::unpack(&w17, 2)?;
        v_at = u17[0].clone();
        v_word = u17[1].clone();
        if (rt::contains(&rt::g(n::G_HEAD_FOG), &v_word)? || !rt::contains(&rt::g(n::G_HEAD_WORDS), &v_word)?) {
            continue 'l16;
        }
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&v_foggy)? {
        let v_other = x19;
        if { let c20_0 = V::Int(0); let c20_1 = rt::sub(&v_other, &v_at)?; rt::lt(&c20_0, &c20_1)? && { let c20_2 = rt::g(n::G_HEAD_FOG_REACH); rt::le(&c20_1, &c20_2)? } } { r18 = true; break 'g18; }
        }
r18 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__head_fog: rt::Sig = rt::Sig { name: "_head_fog", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The position of a body part within `SKIN_REACH` of the state of its skin, or None.
///
/// The reach keeps a state said of something else off the body: "the cracked tile under my
/// feet" is the tile, and only a part next to the state is the skin ("my heels are cracked").
pub fn _skin_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_states = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_states = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u23 = rt::unpack(&x22, 2)?;
    let v_at = u23[0].clone();
    let v_word = u23[1].clone();
    if !(rt::contains(&rt::g(n::G_SKIN_STATES), &v_word)? && !rt::contains(&v_skip, &v_at)?) { continue; }
    l21.push(v_at.clone());
    }
l21 });
    if !rt::truthy(&v_states) {
        return Ok(V::None);
    }
    'l25: for x24 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w26 = x24;
        let u26 = rt::unpack(&w26, 2)?;
        v_at = u26[0].clone();
        v_word = u26[1].clone();
        if (!rt::contains(&rt::g(n::G_SKIN_PARTS), &v_word)? || rt::contains(&v_skip, &v_at)?) {
            continue 'l25;
        }
        if { let mut r27 = false;
        'g27: for x28 in rt::iter(&v_states)? {
        let v_state = x28;
        if rt::le(&rt::b(B::abs, &[rt::sub(&v_state, &v_at)?], &[])?, &rt::g(n::G_SKIN_REACH))? { r27 = true; break 'g27; }
        }
r27 } {
            return Ok(v_at.clone());
        }
    }
    return Ok(V::None);
}
static SIG__skin_state: rt::Sig = rt::Sig { name: "_skin_state", params: &["norm", "skip"], positional: 2, vararg: false, kwarg: false };

/// The position of a body part that is playing up, or None.
///
/// The part has to be next to the words, so "the kids are playing up" (no part) and "the
/// boiler is playing up" (a part of the house, not of a person) are not health lines.
pub fn _a_part_plays_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_ups = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_ups = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u31 = rt::unpack(&x30, 2)?;
    let v_at = u31[0].clone();
    let v_word = u31[1].clone();
    if !(rt::eq_str(&v_word, "up") && rt::truthy(&v_at) && !rt::contains(&v_skip, &v_at)? && (rt::contains(&rt::g(n::G_PLAYS_UP_BEFORE), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?)? || (rt::ge(&v_at, &V::Int(2))? && rt::contains(rt::k(K + 4), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?)? && rt::contains(&rt::g(n::G_PLAYS_UP_BEFORE), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(2))?)?)?))) { continue; }
    l29.push(v_at.clone());
    }
l29 });
    if !rt::truthy(&v_ups) {
        return Ok(V::None);
    }
    'l33: for x32 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w34 = x32;
        let u34 = rt::unpack(&w34, 2)?;
        v_at = u34[0].clone();
        v_word = u34[1].clone();
        if (!rt::contains(&rt::g(n::G_BODY), &v_word)? || rt::contains(&v_skip, &v_at)?) {
            continue 'l33;
        }
        if { let mut r35 = false;
        'g35: for x36 in rt::iter(&v_ups)? {
        let v_up = x36;
        if { let c37_0 = V::Int(0); let c37_1 = rt::sub(&v_up, &v_at)?; rt::lt(&c37_0, &c37_1)? && { let c37_2 = rt::g(n::G_PLAY_UP_REACH); rt::le(&c37_1, &c37_2)? } } { r35 = true; break 'g35; }
        }
r35 } {
            return Ok(v_at.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_part_plays_up: rt::Sig = rt::Sig { name: "_a_part_plays_up", params: &["norm", "skip"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a condition that is not, here, its other life.
///
/// The part the word is on has to be within `CONDITION_REACH` for a word in
/// `CONDITION_NEEDS_PART` ("i have a boil on my back" is health, "boil the kettle" is not),
/// and one of the other-life words has to be absent for a word in `CONDITION_OTHER_LIFE`. An
/// animal that has the condition is the animal's: "the dog is constipated" is a pet question
/// with an answer about warm beds and short walks, so the condition counts only where no
/// animal is named, unless a person is named as well ("my son has nits and so does the cat").
pub fn _named_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_skip = a[2].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_nexts = V::Undef;
    let mut v_other = V::Undef;
    let mut v_wanted = V::Undef;
    if (rt::meets(&v_words, &rt::g(n::G_PETS))? && !rt::meets(&v_words, &rt::sub(&self::_person_words(&[])?, &rt::g(n::G_PETS))?)?) {
        return Ok(V::Bool(false));
    }
    'l39: for x38 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_at = u40[0].clone();
        v_word = u40[1].clone();
        if (!rt::contains(&rt::g(n::G_CONDITIONS), &v_word)? || rt::contains(&v_skip, &v_at)?) {
            continue 'l39;
        }
        v_nexts = rt::get(&rt::g(n::G_CONDITION_NOT_NEXT), &v_word)?;
        if (rt::truthy(&v_nexts) && rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&v_nexts, &rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)?)?) {
            continue 'l39;
        }
        v_other = rt::get(&rt::g(n::G_CONDITION_OTHER_LIFE), &v_word)?;
        if (rt::truthy(&v_other) && rt::meets(&v_words, &v_other)?) {
            continue 'l39;
        }
        if (rt::contains(&rt::g(n::G_CONDITION_NEEDS_PART), &v_word)? && !{ let mut r41 = false;
        'g41: for x42 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u43 = rt::unpack(&x42, 2)?;
        let v_other_at = u43[0].clone();
        let v_other_word = u43[1].clone();
        if !!rt::contains(&v_skip, &v_other_at)? { continue; }
        if (rt::le(&rt::b(B::abs, &[rt::sub(&v_other_at, &v_at)?], &[])?, &rt::g(n::G_CONDITION_REACH))? && rt::contains(&rt::g(n::G_BODY), &v_other_word)?) { r41 = true; break 'g41; }
        }
r41 }) {
            continue 'l39;
        }
        v_wanted = rt::get(&rt::g(n::G_CONDITION_NEEDS_WORD), &v_word)?;
        if (rt::truthy(&v_wanted) && !{ let mut r44 = false;
        'g44: for x45 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u46 = rt::unpack(&x45, 2)?;
        let v_other_at = u46[0].clone();
        let v_other_word = u46[1].clone();
        if !!rt::contains(&v_skip, &v_other_at)? { continue; }
        if (rt::le(&rt::b(B::abs, &[rt::sub(&v_other_at, &v_at)?], &[])?, &rt::g(n::G_CONDITION_REACH))? && rt::contains(&v_wanted, &v_other_word)?) { r44 = true; break 'g44; }
        }
r44 }) {
            continue 'l39;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__named_condition: rt::Sig = rt::Sig { name: "_named_condition", params: &["norm", "words", "skip"], positional: 3, vararg: false, kwarg: false };

/// Every word that can name a person a symptom could be said of.
pub fn _person_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    let mut v_topic = V::Undef;
    v_words = rt::bit_or(&rt::bit_or(&rt::b(B::set, &[rt::g(n::G_RELATIONS)], &[])?, &rt::g(n::G_EXTRA_PEOPLE))?, &rt::g(n::G_PETS))?;
    'l48: for x47 in rt::iter(rt::k(K + 5))? {
        v_topic = x47;
        let z49 = rt::b(B::set, &[rt::split(&rt::index(&rt::g(n::G_STRONG), &v_topic)?)?], &[])?;
        rt::ior(&mut v_words, &z49)?;
    }
    return Ok(rt::b(B::frozenset, &[v_words.clone()], &[])?);
}
static SIG__person_words: rt::Sig = rt::Sig { name: "_person_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// Where the words say they are not cut out for something, or None.
///
/// Shared with the composer (`bot/modules/chat.py`), which answers it with the pool for a
/// judgement about themselves: the engine decides the line is about how they see themselves, and
/// the composer must not then treat it as a fact about a job.
///
/// The negative and the person are what make it a judgement: "im cut out for this" is a boast,
/// "i never cut out sugar" is a diet, and "my brother is not cut out for the army" is about him.
pub fn reads_as_unfit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_person = V::Undef;
    'l51: for x50 in rt::iter(&rt::method(&rt::g(n::G_NOT_CUT_OUT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x50;
        v_before = rt::slice(&rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, &V::Int(-6), &V::None, &V::None)?;
        if !{ let mut r52 = false;
        'g52: for x53 in rt::iter(&v_before)? {
        let v_word = x53;
        if rt::contains(&rt::g(n::G_NOT_WORDS), &v_word)? { r52 = true; break 'g52; }
        }
r52 } {
            continue 'l51;
        }
        v_person = V::list({ let mut l54: Vec<V> = Vec::new();
        for x55 in rt::iter(&v_before)? {
        let v_word = x55;
        if !(rt::contains(&rt::g(n::G_OWN_SELF), &v_word)? || rt::contains(&rt::g(n::G_OTHER_PERSON), &v_word)?) { continue; }
        l54.push(v_word.clone());
        }
l54 });
        if (!rt::truthy(&v_person) || !rt::contains(&rt::g(n::G_OWN_SELF), &rt::index(&v_person, &V::Int(-1))?)?) {
            continue 'l51;
        }
        return Ok(rt::method(&v_match, "start", &[], &[])?);
    }
    return Ok(V::None);
}
static SIG_reads_as_unfit: rt::Sig = rt::Sig { name: "reads_as_unfit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line gives up something they eat or drink, read off the whole line.
pub fn _a_habit_given_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?;
    if !{ let mut r56 = false;
    'g56: for x57 in rt::iter(&v_norm)? {
    let v_word = x57;
    if rt::contains(&rt::g(n::G_GIVEN_UP_FOOD), &v_word)? { r56 = true; break 'g56; }
    }
r56 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r58 = false;
    'g58: for x59 in rt::iter(&rt::g(n::G_GIVING_UP))? {
    let v_phrase = x59;
    if rt::contains(&v_text, &v_phrase)? { r58 = true; break 'g58; }
    }
r58 }));
}
static SIG__a_habit_given_up: rt::Sig = rt::Sig { name: "_a_habit_given_up", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence's bin is the one on a computer ("how do i empty the recycle bin on
/// my laptop"), False when it says nothing about a machine ("the bin needs emptying").
///
/// The machine words above are what settles it, and the technology topic is the same reading
/// from the other side: a line that names a laptop or a disk is about a machine whether or not
/// it uses one of these words. A line that names neither keeps the everyday bin, which is what
/// "my bin is full" and "how do i empty my bin" are.
pub fn the_bin_is_on_a_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o60 = rt::get(&{ let o62 = v_understood.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 7).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_MACHINE_BIN_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&{ let o63 = rt::get(&{ let o65 = v_understood.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* topics */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 7).clone() } }, rt::k(K + 10 /* technology */))?));
}
static SIG_the_bin_is_on_a_machine: rt::Sig = rt::Sig { name: "the_bin_is_on_a_machine", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The two-life word the line leaves unsettled, or None.
///
/// Only the first thing the line names, only when it is the subject of a state ("the bank was
/// closed", "the seal is broken"), and only when no word in the line fits one of its lives and
/// the conversation has not already settled on a subject. A line with a cue ("my bank account",
/// "the seal on the fridge door") is not unclear, and neither is a line that only passes the
/// word by ("we walked past the bank").
pub fn unclear_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_inherited = a[1].clone();
    let mut v_previous = a[2].clone();
    let mut v_content = V::Undef;
    let mut v_first = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tiers = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_content = V::list({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u68 = rt::unpack(&x67, 2)?;
    let v_at = u68[0].clone();
    let v_word = u68[1].clone();
    if !!rt::contains(&rt::g(n::G__NOT_THE_SUBJECT), &v_word)? { continue; }
    l66.push(v_at.clone());
    }
l66 });
    if !rt::truthy(&v_content) {
        return Ok(V::None);
    }
    v_first = rt::index(&v_content, &V::Int(0))?;
    v_word = rt::index(&v_norm, &v_first)?;
    v_tiers = rt::get(&rt::g(n::G_TWO_LIVES_FORMS), &v_word)?;
    if !rt::truthy(&v_tiers) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G__THE_OWNER_SETTLES), &v_word)? && rt::truthy(&v_first) && rt::contains(&rt::g(n::G__POSSESSIVE), &rt::index(&v_norm, &rt::sub(&v_first, &V::Int(1))?)?)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_inherited) && { let mut r69 = false;
    'g69: for x70 in rt::iter(&v_tiers)? {
    let u71 = rt::unpack(&x70, 2)?;
    let v__cues = u71[0].clone();
    let v_sense_topics = u71[1].clone();
    if rt::contains(&v_sense_topics, &v_inherited)? { r69 = true; break 'g69; }
    }
r69 }) {
        return Ok(V::None);
    }
    if rt::truthy(&v_previous) {
        v_before = rt::b(B::set, &[{ let o72 = rt::get(&v_previous, rt::k(K + 11 /* norm */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 7).clone() } }], &[])?;
        if { let mut r73 = false;
        'g73: for x74 in rt::iter(&v_tiers)? {
        let u75 = rt::unpack(&x74, 2)?;
        let v_cues = u75[0].clone();
        let v__sense_topics = u75[1].clone();
        if rt::meets(&v_before, &v_cues)? { r73 = true; break 'g73; }
        }
r73 } {
            return Ok(V::None);
        }
    }
    v_after = V::list({ let mut l76: Vec<V> = Vec::new();
    for x77 in rt::iter(&rt::slice(&v_content, &V::Int(1), &V::Int(9), &V::None)?)? {
    let v_at = x77;
    l76.push(rt::index(&v_norm, &v_at)?);
    }
l76 });
    if !{ let mut r78 = false;
    'g78: for x79 in rt::iter(&v_after)? {
    let v_other = x79;
    if rt::contains(&rt::g(n::G__A_STATE_VERB), &v_other)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(V::None);
    }
    if { let mut r80 = false;
    'g80: for x81 in rt::iter(&v_tiers)? {
    let u82 = rt::unpack(&x81, 2)?;
    let v_cues = u82[0].clone();
    let v__sense_topics = u82[1].clone();
    if rt::truthy(&self::_sense_cue(&[v_norm.clone(), V::list(vec![v_first.clone()]), V::tuple(vec![V::tuple(vec![rt::g(n::G_TWO_LIVES_REACH), v_cues.clone()])])])?) { r80 = true; break 'g80; }
    }
r80 } {
        return Ok(V::None);
    }
    return Ok(v_word.clone());
}
static SIG_unclear_subject: rt::Sig = rt::Sig { name: "unclear_subject", params: &["norm", "inherited", "previous"], positional: 3, vararg: false, kwarg: false };

/// True when "teething" is a new thing finding its feet, not a child cutting teeth.
pub fn _teething_is_a_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool((rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_TEETHING_IS_A_FAULT))? && !rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_TEETHING_AND_A_CHILD))?)));
}
static SIG__teething_is_a_fault: rt::Sig = rt::Sig { name: "_teething_is_a_fault", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The word for how warm somebody is, when that is what the line says: "cold", "hot", else None.
///
/// Read over the whole sentence rather than the word: a person, then is/are/feels, then the
/// warmth with no more than a degree word or two in between, then nothing but when it was. So
/// "my mum is cold" and "the kids are cold" are the warmth, and "my mum has a cold", "my mum
/// is full of cold", "my mum is cold all the time" and "my hands are cold" are all something
/// else and keep the reading they had. A habit is not this turn's question either: "my mum is
/// always cold" runs like "cold all the time" and "my dad is always hot" runs like it too. The
/// hot side answers the same question from the other end: "my nan is boiling" and "my son is
/// shivery" are a temperature to take, not a shrug.
pub fn the_warmth_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_back = V::Undef;
    let mut v_habit = V::Undef;
    let mut v_who = V::Undef;
    let mut v_person = V::Undef;
    let mut v_rest = V::Undef;
    'l84: for x83 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w85 = x83;
        let u85 = rt::unpack(&w85, 2)?;
        v_at = u85[0].clone();
        v_word = u85[1].clone();
        if !rt::contains(&rt::g(n::G_WARMTH_WORDS), &v_word)? {
            continue 'l84;
        }
        v_back = rt::sub(&v_at, &V::Int(1))?;
        v_habit = V::Bool(false);
        'l86: loop {
            if !(rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(n::G_WARMTH_DEGREE), &rt::index(&v_norm, &v_back)?)?) { break 'l86; }
            if rt::contains(&rt::g(n::G_WARMTH_HABITUAL), &rt::index(&v_norm, &v_back)?)? {
                v_habit = V::Bool(true);
            }
            let z87 = V::Int(1);
            rt::isub(&mut v_back, &z87)?;
        }
        if (rt::lt(&v_back, &V::Int(1))? || !rt::contains(&rt::g(n::G_WARMTH_ARE), &rt::index(&v_norm, &v_back)?)?) {
            continue 'l84;
        }
        if rt::truthy(&v_habit) {
            continue 'l84;
        }
        v_who = rt::index(&v_norm, &rt::sub(&v_back, &V::Int(1))?)?;
        if rt::contains(&rt::g(n::G_COLD_PEOPLE), &v_who)? {
            v_person = V::Bool(true);
        } else {
            if rt::contains(&rt::g(n::G_PERSON_WORDS), &v_who)? {
                v_person = V::Bool(true);
            } else {
                if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 12 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
                    v_person = V::Bool(true);
                } else {
                    v_person = V::Bool(false);
                }
            }
        }
        if !rt::truthy(&v_person) {
            continue 'l84;
        }
        v_rest = V::list({ let mut l88: Vec<V> = Vec::new();
        for x89 in rt::iter(&rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_word = x89;
        if !!rt::contains(&rt::g(n::G_WARMTH_THEN), &v_word)? { continue; }
        l88.push(v_word.clone());
        }
l88 });
        if (rt::truthy(&v_rest) && !rt::contains(rt::k(K + 13), &rt::index(&v_rest, &V::Int(0))?)?) {
            continue 'l84;
        }
        return Ok(v_word.clone());
    }
    return Ok(V::None);
}
static SIG_the_warmth_said: rt::Sig = rt::Sig { name: "the_warmth_said", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `position` names another thing in this line (SENSE_ELSEWHERE).
pub fn _means_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_tiers = V::Undef;
    if (rt::eq_str(&rt::index(&v_norm, &v_position)?, "teething") && rt::truthy(&self::_teething_is_a_fault(&[v_norm.clone()])?)) {
        return Ok(V::Bool(true));
    }
    v_tiers = rt::get(&rt::g(n::G_SENSE_ELSEWHERE_FORMS), &rt::index(&v_norm, &v_position)?)?;
    if !rt::truthy(&v_tiers) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_BODY_TWO_LIFE), &rt::index(&v_norm, &v_position)?)? && rt::truthy(&v_position) && rt::contains(&rt::g(n::G_OWNING_WORDS), &rt::index(&v_norm, &rt::sub(&v_position, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_sense_cue(&[v_norm.clone(), V::list(vec![v_position.clone()]), v_tiers.clone()])?);
}
static SIG__means_something_else: rt::Sig = rt::Sig { name: "_means_something_else", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// The two-life words in a line that a cue has taken to their other life, as a set.
///
/// `text` is a normalised line, so the words are split on anything that is not one.
pub fn says_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_norm = V::Undef;
    v_norm = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 15 /* [^a-z0-9]+ */).clone(), rt::lower(&rt::str(&{ let o92 = v_text.clone(); if rt::truthy(&o92) { o92 } else { rt::k(K + 16 /*  */).clone() } }))?], &[])?)? {
    let v_word = x91;
    if !rt::truthy(&v_word) { continue; }
    l90.push(v_word.clone());
    }
l90 });
    return Ok(V::set({ let mut t93 = rt::Set::default();
    for x94 in rt::iter(&self::names_another_thing(&[v_norm.clone()])?)? {
    let v_at = x94;
    let y93 = rt::index(&v_norm, &v_at)?;
    rt::set_put(&mut t93, y93)?;
    }
t93 }));
}
static SIG_says_another_thing: rt::Sig = rt::Sig { name: "says_another_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The positions in `norm` of two-life words a cue has taken to their other life.
///
/// The topics read drops these words; a table that looks for a dish by name has its own match
/// and needs the same answer, or "how do i check my breasts for lumps" keeps the chicken and
/// "a lump in my breast" does not.
pub fn names_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(rt::freeze({ let mut t95 = rt::Set::default();
    for x96 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u97 = rt::unpack(&x96, 2)?;
    let v_at = u97[0].clone();
    let v_word = u97[1].clone();
    if !(rt::contains(&rt::g(n::G_SENSE_ELSEWHERE_FORMS), &v_word)? && rt::truthy(&self::_means_something_else(&[v_norm.clone(), v_at.clone()])?)) { continue; }
    let y95 = v_at.clone();
    rt::set_put(&mut t95, y95)?;
    }
t95 }));
}
static SIG_names_another_thing: rt::Sig = rt::Sig { name: "names_another_thing", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line's "mouse" is the computer part, not the animal.
///
/// "my mouse isnt working", "i lost my mouse" and "my mouse battery is dead" are the device;
/// "we have mice in the kitchen", "my cat caught a mouse" and "my pet mouse died" are not.
/// A line with no cue at all ("my mouse") is read as the device, which is the everyday meaning.
pub fn is_a_machine_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&rt::lower(&rt::str(&{ let o98 = v_text.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 16 /*  */).clone() } }))?, "replace", &[rt::k(K + 17 /* ' */).clone(), rt::k(K + 16 /*  */).clone()], &[])?;
    v_words = rt::b(B::set, &[rt::b(B::re_split, &[rt::k(K + 18 /* [^a-z]+ */).clone(), v_said.clone()], &[])?], &[])?;
    if (!rt::contains(&v_words, rt::k(K + 19 /* mouse */))? && !rt::contains(&v_words, rt::k(K + 20 /* mice */))? && !rt::contains(&v_words, rt::k(K + 21 /* mousepad */))?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_words, rt::k(K + 20 /* mice */))? {
        return Ok(V::Bool(false));
    }
    if { let mut r99 = false;
    'g99: for x100 in rt::iter(&rt::g(n::G_MACHINE_WORD_PHRASES))? {
    let v_phrase = x100;
    if rt::contains(&v_said, &v_phrase)? { r99 = true; break 'g99; }
    }
r99 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&v_words, &rt::index(&rt::g(n::G_MACHINE_WORD_CUES), rt::k(K + 19 /* mouse */))?)?));
}
static SIG_is_a_machine_word: rt::Sig = rt::Sig { name: "is_a_machine_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a cue word beside this one names the other sense of a two-life word.
///
/// "a mole in the garden" is the lawn's, though "mole" on its own is the doctor's, and "the
/// stock market" is money though "stock" alone is the shop's. The word keeps its own weight
/// only where nothing beside it says which thing is meant.
pub fn _the_sense_the_cues_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v__topic = V::Undef;
    let mut v_tiers = V::Undef;
    'l102: for x101 in rt::iter(&rt::method(&rt::g(n::G__SENSE_TIERS), "get", &[v_word.clone(), rt::k(K + 7).clone()], &[])?)? {
        let w103 = x101;
        let u103 = rt::unpack(&w103, 2)?;
        v__topic = u103[0].clone();
        v_tiers = u103[1].clone();
        if rt::truthy(&self::_sense_cue(&[v_norm.clone(), V::list(vec![v_position.clone()]), v_tiers.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_sense_the_cues_name: rt::Sig = rt::Sig { name: "_the_sense_the_cues_name", params: &["norm", "position", "word"], positional: 3, vararg: false, kwarg: false };

/// True when a cue word sits near one of the two-life words (see SENSE_PAIRS).
pub fn _sense_cue(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_positions = a[1].clone();
    let mut v_tiers = a[2].clone();
    let mut v_cue_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_reach = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_spot = V::Undef;
    'l105: for x104 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w106 = x104;
        let u106 = rt::unpack(&w106, 2)?;
        v_cue_at = u106[0].clone();
        v_word = u106[1].clone();
        'l108: for x107 in rt::iter(&v_tiers)? {
            let w109 = x107;
            let u109 = rt::unpack(&w109, 2)?;
            v_reach = u109[0].clone();
            v_cues = u109[1].clone();
            if !rt::contains(&v_cues, &v_word)? {
                continue 'l108;
            }
            'l111: for x110 in rt::iter(&v_positions)? {
                v_spot = x110;
                if { let c112_0 = rt::sub(&v_spot, &v_reach)?; let c112_1 = v_cue_at.clone(); rt::le(&c112_0, &c112_1)? && { let c112_2 = rt::add(&v_spot, &v_reach)?; rt::le(&c112_1, &c112_2)? } } {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__sense_cue: rt::Sig = rt::Sig { name: "_sense_cue", params: &["norm", "positions", "tiers"], positional: 3, vararg: false, kwarg: false };

/// word/phrase -> [(topic, weight)], built once from the data above.
pub fn _index(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_table = V::Undef;
    let mut v_add = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_key = V::Undef;
    let mut v_ordinary = V::Undef;
    v_table = V::dict(rt::Dict::default());
    v_add = { static SIG: rt::Sig = rt::Sig { name: "add", params: &["key", "topic", "weight"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![]; let v_table = v_table.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_key = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_weight = a[2].clone();
    let mut v_entries = V::Undef;
    let mut v_index = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_points = V::Undef;
    v_entries = rt::method(&v_table, "setdefault", &[v_key.clone(), V::list(vec![])], &[])?;
    'l115: for x114 in rt::iter(&rt::b(B::enumerate, &[v_entries.clone()], &[])?)? {
        let w116 = x114;
        let u116 = rt::unpack(&w116, 2)?;
        v_index = u116[0].clone();
        let w117 = u116[1].clone();
        let u117 = rt::unpack(&w117, 2)?;
        v_seen = u117[0].clone();
        v_points = u117[1].clone();
        if rt::eq(&v_seen, &v_topic) {
            if rt::gt(&v_weight, &v_points)? {
                let w118 = V::tuple(vec![v_topic.clone(), v_weight.clone()]);
                rt::set_index(&v_entries, &v_index, w118)?;
            }
            return Ok(V::None);
        }
    }
    let _ = rt::method(&v_entries, "append", &[V::tuple(vec![v_topic.clone(), v_weight.clone()])], &[])?;
    Ok(V::None)
}) };
    'l120: for x119 in rt::iter(&rt::method(&rt::g(n::G_STRONG), "items", &[], &[])?)? {
        let w121 = x119;
        let u121 = rt::unpack(&w121, 2)?;
        v_topic = u121[0].clone();
        v_words = u121[1].clone();
        'l123: for x122 in rt::iter(&rt::split(&v_words)?)? {
            v_word = x122;
            if !rt::contains(&rt::g(n::G_GENERIC), &v_word)? {
                let _ = rt::call(&v_add.clone(), &[v_word.clone(), v_topic.clone(), V::Int(2)], &[])?;
            }
        }
    }
    'l125: for x124 in rt::iter(&rt::method(&rt::g(n::G_WEAK), "items", &[], &[])?)? {
        let w126 = x124;
        let u126 = rt::unpack(&w126, 2)?;
        v_topic = u126[0].clone();
        v_words = u126[1].clone();
        'l128: for x127 in rt::iter(&rt::split(&v_words)?)? {
            v_word = x127;
            if !rt::contains(&rt::g(n::G_GENERIC), &v_word)? {
                let _ = rt::call(&v_add.clone(), &[v_word.clone(), v_topic.clone(), V::Int(1)], &[])?;
            }
        }
    }
    'l130: for x129 in rt::iter(&rt::g(n::G_CAR_NAMES))? {
        v_name = x129;
        let _ = rt::call(&v_add.clone(), &[v_name.clone(), rt::k(K + 22 /* cars */).clone(), V::Int(2)], &[])?;
    }
    'l132: for x131 in rt::iter(&rt::method(&rt::g(n::G_PHRASES), "items", &[], &[])?)? {
        let w133 = x131;
        let u133 = rt::unpack(&w133, 2)?;
        v_topic = u133[0].clone();
        v_phrases = u133[1].clone();
        'l135: for x134 in rt::iter(&v_phrases)? {
            v_phrase = x134;
            v_key = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__BREAKS), "sub", &[rt::k(K + 6 /*   */).clone(), v_phrase.clone()], &[])?)?], &[])?;
            if (rt::truthy(&v_key) && !rt::contains(&rt::g(n::G_GENERIC), &v_key)?) {
                v_ordinary = V::Bool({ let mut r136 = true;
                'g136: for x137 in rt::iter(&rt::split(&v_key)?)? {
                let v_word = x137;
                if !rt::contains(&rt::g(n::G_ORDINARY_VERBS), &v_word)? { r136 = false; break 'g136; }
                }
r136 });
                let _ = rt::call(&v_add.clone(), &[v_key.clone(), v_topic.clone(), if (rt::contains(&rt::g(n::G_ASK_PHRASES), &v_key)? || rt::truthy(&v_ordinary)) { V::Int(1) } else { V::Int(3) }], &[])?;
            }
        }
    }
    return Ok(v_table.clone());
}
static SIG__index: rt::Sig = rt::Sig { name: "_index", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when a word at `position` is followed by a determiner and the thing it names.
pub fn _takes_an_object(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    return Ok(V::Bool((rt::lt(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)?)));
}
static SIG__takes_an_object: rt::Sig = rt::Sig { name: "_takes_an_object", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// True when a verb cue in these words is followed by the thing it acts on: "revise my cv".
/// The test runs after the cue itself, not after the whole phrase.
pub fn _acts_on_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_norm = a[2].clone();
    let mut v_start = a[3].clone();
    let mut v_offset = V::Undef;
    let mut v_word = V::Undef;
    'l139: for x138 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w140 = x138;
        let u140 = rt::unpack(&w140, 2)?;
        v_offset = u140[0].clone();
        v_word = u140[1].clone();
        if rt::contains(&rt::method(&rt::g(n::G_VERB_CUES), "get", &[v_topic.clone(), rt::k(K + 7).clone()], &[])?, &v_word)? {
            return Ok(self::_takes_an_object(&[v_norm.clone(), rt::add(&v_start, &v_offset)?])?);
        }
    }
    return Ok(V::Bool(false));
}
static SIG__acts_on_a_thing: rt::Sig = rt::Sig { name: "_acts_on_a_thing", params: &["topic", "words", "norm", "start"], positional: 4, vararg: false, kwarg: false };

/// The head noun of the thing after a cue, or "" when it names nothing: "the pan",
/// "the bottom of the pan" -> pan.
pub fn _thing_a_cue_acts_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_noun = V::Undef;
    if !rt::truthy(&self::_takes_an_object(&[v_norm.clone(), v_position.clone()])?) {
        return Ok(rt::k(K + 16 /*  */).clone());
    }
    v_index = rt::add(&v_position, &V::Int(2))?;
    v_noun = if rt::lt(&v_index, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &v_index)? } else { rt::k(K + 16 /*  */).clone() };
    if (rt::contains(&rt::g(n::G_DEGREE_NOUNS), &v_noun)? && !(rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "of"))) {
        return Ok(rt::k(K + 16 /*  */).clone());
    }
    'l141: loop {
        if !(rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "of")) { break 'l141; }
        let z142 = V::Int(2);
        rt::iadd(&mut v_index, &z142)?;
        if (rt::lt(&v_index, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_norm, &v_index)?)?) {
            let z143 = V::Int(1);
            rt::iadd(&mut v_index, &z143)?;
        }
        v_noun = if rt::lt(&v_index, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &v_index)? } else { v_noun.clone() };
    }
    return Ok(v_noun.clone());
}
static SIG__thing_a_cue_acts_on: rt::Sig = rt::Sig { name: "_thing_a_cue_acts_on", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// True when a burn or a cut at `position` is on the body, or names nothing at all.
pub fn _acts_on_the_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_after = V::Undef;
    let mut v_others = V::Undef;
    v_thing = self::_thing_a_cue_acts_on(&[v_norm.clone(), v_position.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(V::Bool(rt::contains(&rt::g(n::G_BODY_OR_SELF), &v_thing)?));
    }
    v_after = rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(2))?, &V::None)?;
    if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_BODY_OR_SELF), &rt::index(&v_after, &V::Int(0))?)? && !rt::contains(&rt::g(n::G_CUE_CARRIERS), &rt::index(&v_after, &V::Int(0))?)?) {
        v_others = V::set({ let mut t144 = rt::Set::default();
        for x145 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u146 = rt::unpack(&x145, 2)?;
        let v_index = u146[0].clone();
        let v_word = u146[1].clone();
        if !(!rt::eq(&v_index, &v_position) && !rt::contains(&rt::g(n::G_POLY_FORMS), &v_word)?) { continue; }
        for x147 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
        let u148 = rt::unpack(&x147, 2)?;
        let v_topic = u148[0].clone();
        let v_weight = u148[1].clone();
        if !(rt::ge(&v_weight, &V::Int(2))? && !rt::contains(rt::k(K + 24), &v_topic)?) { continue; }
        let y144 = v_topic.clone();
        rt::set_put(&mut t144, y144)?;
        }
        }
t144 });
        return Ok(V::Bool(!rt::truthy(&v_others)));
    }
    return Ok(V::Bool(true));
}
static SIG__acts_on_the_body: rt::Sig = rt::Sig { name: "_acts_on_the_body", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// True when the word at `position` is the `run` of "run out of" rather than a run.
pub fn _is_run_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_RUN_OUT_BEFORE), &rt::index(&v_norm, &v_position)?)? && rt::lt(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?, "out"))));
}
static SIG__is_run_out: rt::Sig = rt::Sig { name: "_is_run_out", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// True when the watching in this phrase is followed by the for or out of "watch for".
pub fn _watches_out_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_end = a[2].clone();
    return Ok({ let o151 = rt::slice(&v_words, &V::Int(-1), &V::None, &V::None)?; if !rt::truthy(&o151) { o151 } else { { let o150 = V::Bool(rt::contains(&rt::g(n::G_WATCHING), &rt::index(&v_words, &V::Int(-1))?)?); if !rt::truthy(&o150) { o150 } else { { let o149 = V::Bool(rt::lt(&v_end, &V::int(rt::len(&v_norm)?))?); if !rt::truthy(&o149) { o149 } else { V::Bool(rt::contains(&rt::g(n::G_WATCH_OUT_AFTER), &rt::index(&v_norm, &v_end)?)?) } } } } } });
}
static SIG__watches_out_for: rt::Sig = rt::Sig { name: "_watches_out_for", params: &["words", "norm", "end"], positional: 3, vararg: false, kwarg: false };

/// True when this word or phrase cannot name `topic` in this line: the same words are an
/// ordinary verb here, and the line does not say what they act on.
pub fn _says_nothing_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_norm = a[2].clone();
    let mut v_start = a[3].clone();
    let mut v_study = a[4].clone();
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&self::_watches_out_for(&[v_words.clone(), v_norm.clone(), rt::add(&v_start, &V::int(rt::len(&v_words)?))?])?) {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_topic, "family-and-parenting") && rt::contains(&rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?, rt::k(K + 26 /* health visitor */))?) {
        v_rest = rt::method(&rt::method(&rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?, "replace", &[rt::k(K + 26 /* health visitor */).clone(), rt::k(K + 6 /*   */).clone()], &[])?, "replace", &[rt::k(K + 27 /* health visitors */).clone(), rt::k(K + 6 /*   */).clone()], &[])?;
        'l153: for x152 in rt::iter(&rt::split(&v_rest)?)? {
            v_word = x152;
            if { let mut r154 = false;
            'g154: for x155 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
            let u156 = rt::unpack(&x155, 2)?;
            let v_topic_ = u156[0].clone();
            let v_weight = u156[1].clone();
            if (rt::eq_str(&v_topic_, "health") && rt::ge(&v_weight, &V::Int(2))?) { r154 = true; break 'g154; }
            }
r154 } {
                return Ok(V::Bool(true));
            }
        }
    }
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(&rt::g(n::G_BODY_CUES), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(!rt::truthy(&self::_acts_on_the_body(&[v_norm.clone(), v_start.clone()])?)));
    }
    if { let mut r157 = false;
    'g157: for x158 in rt::iter(&v_words)? {
    let v_word = x158;
    if rt::contains(&rt::method(&rt::g(n::G_VERB_CUES), "get", &[v_topic.clone(), rt::k(K + 7).clone()], &[])?, &v_word)? { r157 = true; break 'g157; }
    }
r157 } {
        return Ok({ let o159 = self::_acts_on_a_thing(&[v_topic.clone(), v_words.clone(), v_norm.clone(), v_start.clone()])?; if !rt::truthy(&o159) { o159 } else { V::Bool(!rt::truthy(&v_study)) } });
    }
    return Ok(V::Bool(false));
}
static SIG__says_nothing_here: rt::Sig = rt::Sig { name: "_says_nothing_here", params: &["topic", "words", "norm", "start", "study"], positional: 5, vararg: false, kwarg: false };

/// The number a child's age is said with, or a large value when it is not a small count.
pub fn _age_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_value = V::Undef;
    let mut v_digits = V::Undef;
    v_value = rt::get(&rt::g(n::G_WORD_NUMBERS), &v_word)?;
    if rt::is_none(&v_value) {
        v_digits = rt::method(&rt::g(n::G_WORD_DIGITS), "match", &[v_word.clone()], &[])?;
        v_value = if rt::truthy(&v_digits) { rt::b(B::float, &[rt::method(&rt::method(&v_digits, "group", &[V::Int(0)], &[])?, "replace", &[rt::k(K + 29 /* , */).clone(), rt::k(K + 30 /* . */).clone()], &[])?], &[])? } else { V::Int(99) };
    }
    return Ok(v_value.clone());
}
static SIG__age_value: rt::Sig = rt::Sig { name: "_age_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The positions of a "a 7 year old" in this line: a child, not a machine's age.
pub fn _ages_of_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_ages = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_number_at = V::Undef;
    v_ages = V::list(vec![]);
    'l161: for x160 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w162 = x160;
        let u162 = rt::unpack(&w162, 2)?;
        v_position = u162[0].clone();
        v_word = u162[1].clone();
        if (!rt::contains(&rt::g(n::G_AGE_NOUNS), &v_word)? || rt::eq(&v_position, &V::Int(0)) || rt::ge(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))?) {
            continue 'l161;
        }
        if !rt::eq_str(&rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?, "old") {
            continue 'l161;
        }
        v_number_at = rt::sub(&v_position, &V::Int(1))?;
        if rt::contains(&rt::g(n::G_AGE_AFTER), &rt::index(&v_norm, &v_number_at)?)? {
            continue 'l161;
        }
        if (rt::eq(&v_number_at, &V::Int(0)) || !rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_norm, &rt::sub(&v_number_at, &V::Int(1))?)?)?) {
            continue 'l161;
        }
        if rt::gt(&rt::div(&self::_age_value(&[rt::index(&v_norm, &v_number_at)?])?, &rt::index(&rt::g(n::G_AGE_IN_A_YEAR), &v_word)?)?, &rt::g(n::G_A_CHILD_TILL))? {
            continue 'l161;
        }
        let _ = rt::method(&v_ages, "append", &[v_number_at.clone()], &[])?;
    }
    return Ok(v_ages.clone());
}
static SIG__ages_of_a_child: rt::Sig = rt::Sig { name: "_ages_of_a_child", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The position of "book for a 10 year old" in this line, or None.
pub fn _a_book_for_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_child_ages = a[1].clone();
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_tail = V::Undef;
    'l164: for x163 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w165 = x163;
        let u165 = rt::unpack(&w165, 2)?;
        v_position = u165[0].clone();
        v_word = u165[1].clone();
        if (!rt::contains(&rt::g(n::G_BOOK_WORDS), &v_word)? || !rt::eq(&rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(2))?, &V::None)?, &V::list(vec![rt::k(K + 32 /* for */).clone()]))) {
            continue 'l164;
        }
        v_after = rt::add(&v_position, &V::Int(2))?;
        v_tail = rt::slice(&v_norm, &v_after, &rt::add(&v_after, &V::Int(5))?, &V::None)?;
        if rt::meets(&rt::b(B::set, &[v_tail.clone()], &[])?, &rt::g(n::G_A_CHILD_TO_READ_FOR))? {
            return Ok(v_position.clone());
        }
        if { let mut r166 = false;
        'g166: for x167 in rt::iter(&v_child_ages)? {
        let v_age = x167;
        if { let c168_0 = v_after.clone(); let c168_1 = v_age.clone(); rt::le(&c168_0, &c168_1)? && { let c168_2 = rt::add(&v_after, &V::Int(3))?; rt::le(&c168_1, &c168_2)? } } { r166 = true; break 'g166; }
        }
r166 } {
            return Ok(v_position.clone());
        }
        if (rt::contains(&v_tail, rt::k(K + 33 /* year */))? && (rt::contains(&v_tail, rt::k(K + 31 /* old */))? || rt::contains(&v_tail, rt::k(K + 34 /* olds */))?)) {
            return Ok(v_position.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_book_for_a_child: rt::Sig = rt::Sig { name: "_a_book_for_a_child", params: &["norm", "child_ages"], positional: 2, vararg: false, kwarg: false };

/// True for "driving me mad": a person object and then a mood, not a destination.
pub fn _drives_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_tail = V::Undef;
    if !rt::contains(&rt::g(n::G_DRIVES), &rt::index(&v_norm, &v_position)?)? {
        return Ok(V::Bool(false));
    }
    if (!rt::eq(&rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(2))?, &V::None)?, &V::list(vec![])) && !rt::contains(&rt::g(n::G_DRIVEN_PERSON), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(2))?, &V::None)?) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::slice(&v_norm, &rt::add(&v_position, &V::Int(2))?, &rt::add(&v_position, &V::Int(7))?, &V::None)?;
    return Ok(V::Bool((rt::meets(&rt::b(B::set, &[v_tail.clone()], &[])?, &rt::g(n::G_DRIVEN_MOOD))? || (rt::meets(&rt::b(B::set, &[v_tail.clone()], &[])?, &rt::g(n::G_DRIVEN_TAIL))? && rt::meets(&rt::b(B::set, &[v_tail.clone()], &[])?, &rt::g(n::G_DRIVEN_JOINERS))?))));
}
static SIG__drives_a_person: rt::Sig = rt::Sig { name: "_drives_a_person", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// The positions taken by a phrase in `IDIOM_PHRASES`, or an empty set.
///
/// Only a whole phrase counts, so `moon` on its own is still the sky, `cake` on its own is
/// still to eat, and `my feet are killing me` is still about feet.
pub fn _idiom_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_spots = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_needle = V::Undef;
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    v_spots = rt::b(B::set, &[], &[])?;
    v_joined = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 6 /*   */))?;
    'l170: for x169 in rt::iter(&rt::g(n::G_IDIOM_PHRASES))? {
        v_phrase = x169;
        v_needle = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_phrase.clone()], &[])?)?, rt::k(K + 6 /*   */))?;
        v_start = V::Int(0);
        'l171: loop {
            v_at = rt::method(&v_joined, "find", &[v_needle.clone(), v_start.clone()], &[])?;
            if rt::lt(&v_at, &V::Int(0))? {
                break 'l171;
            }
            let _ = rt::method(&v_spots, "update", &[rt::b(B::range, &[V::int(rt::len(&rt::split(&rt::slice(&v_joined, &V::None, &v_at, &V::None)?)?)?), rt::add(&V::int(rt::len(&rt::split(&rt::slice(&v_joined, &V::None, &v_at, &V::None)?)?)?), &V::int(rt::len(&v_phrase)?))?], &[])?], &[])?;
            v_start = rt::add(&v_at, &V::Int(1))?;
        }
    }
    return Ok(v_spots.clone());
}
static SIG__idiom_positions: rt::Sig = rt::Sig { name: "_idiom_positions", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The positions of a verdict on a thing: "my landlord is a joke", "the nhs is a shambles".
///
/// The noun is what the person thinks of the thing they named, and it is not the subject of the
/// line: "the nhs is a joke" is about the nhs, and read as a line about a joke it went to the
/// punchline pool. Nothing inside the verdict scores a topic or names an entity, which is what
/// makes "is a joke" a comment on the thing in front of it.
pub fn _bad_verdict_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::set({ let mut t172 = rt::Set::default();
    for x173 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_norm)?)], &[])?)? {
    let v_position = x173;
    if !rt::truthy(&crate::understanding::kinds::a_bad_verdict(&[v_norm.clone(), v_position.clone()])?) { continue; }
    let y172 = v_position.clone();
    rt::set_put(&mut t172, y172)?;
    }
t172 }));
}
static SIG__bad_verdict_positions: rt::Sig = rt::Sig { name: "_bad_verdict_positions", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The positions of a "driving me up the wall" idiom: its verb, its person and its mood.
///
/// Inside the idiom no word names a thing: `wall` is not the wall of a house and `bend` is not
/// a road, so a line made of the idiom alone (`driving me up the wall`, `shes driving me round
/// the bend`) must not be read as home-and-diy or a journey. The idiom says how the speaker
/// feels, and the topic comes from whatever the line names outside it (`the kids are driving me
/// up the wall` is still family-and-parenting).
pub fn _drive_idiom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_idiom = V::Undef;
    let mut v_position = V::Undef;
    let mut v_offset = V::Undef;
    v_idiom = rt::b(B::set, &[], &[])?;
    'l175: for x174 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_norm)?)], &[])?)? {
        v_position = x174;
        if !rt::truthy(&self::_drives_a_person(&[v_norm.clone(), v_position.clone()])?) {
            continue 'l175;
        }
        let _ = rt::method(&v_idiom, "update", &[V::tuple(vec![v_position.clone(), rt::add(&v_position, &V::Int(1))?])], &[])?;
        'l177: for x176 in rt::iter(&rt::b(B::range, &[rt::add(&v_position, &V::Int(2))?, rt::b(B::min, &[rt::add(&v_position, &V::Int(7))?, V::int(rt::len(&v_norm)?)], &[])?], &[])?)? {
            v_offset = x176;
            if (rt::contains(&rt::g(n::G_DRIVEN_MOOD), &rt::index(&v_norm, &v_offset)?)? || rt::contains(&rt::g(n::G_DRIVEN_TAIL), &rt::index(&v_norm, &v_offset)?)? || rt::contains(&rt::g(n::G_DRIVEN_JOINERS), &rt::index(&v_norm, &v_offset)?)?) {
                let _ = rt::method(&v_idiom, "add", &[v_offset.clone()], &[])?;
            }
        }
    }
    return Ok(v_idiom.clone());
}
static SIG__drive_idiom: rt::Sig = rt::Sig { name: "_drive_idiom", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `position` is "sick of"/"tired of": a complaint, not a symptom.
pub fn _is_a_complaint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    if !rt::contains(&rt::g(n::G_COMPLAINT_OF), &rt::index(&v_norm, &v_position)?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::lt(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_COMPLAINT_OF_NEXT), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)?)));
}
static SIG__is_a_complaint: rt::Sig = rt::Sig { name: "_is_a_complaint", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// The words that are only grammar: they are never another word with an ending on.
pub fn _function_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__FUNCTION_WORDS)) {
        let r178: Result<(), rt::Exc> = 't178: {
            let _ = rt::tr!('t178, rt::import_from(crate::understanding::ID, "STOPWORDS"));
            rt::gset(n::G__FUNCTION_WORDS, rt::tr!('t178, rt::b(B::frozenset, &[rt::g(crate::understanding::n::G_STOPWORDS)], &[])));
            Ok(())
        };
        if let Err(e178) = r178 {
            {
                rt::gset(n::G__FUNCTION_WORDS, rt::b(B::frozenset, &[], &[])?);
            }
        }
    }
    return Ok(rt::g(n::G__FUNCTION_WORDS));
}
static SIG__function_words: rt::Sig = rt::Sig { name: "_function_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// The table entries for another form of this word, if the list holds that form.
pub fn _family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_here = V::Undef;
    let mut v_there = V::Undef;
    'l180: for x179 in rt::iter(&rt::g(n::G_DERIVED_ENDINGS))? {
        v_ending = x179;
        if rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) {
            v_stem = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            if rt::ge(&V::int(rt::len(&v_stem)?), &rt::g(n::G_FAMILY_STEM))? {
                v_hit = { let o181 = rt::get(&rt::g(n::G_TABLE), &v_stem)?; if rt::truthy(&o181) { o181 } else { rt::get(&rt::g(n::G_TABLE), &rt::add(&v_stem, rt::k(K + 35 /* e */))?)? } };
                if rt::truthy(&v_hit) {
                    return Ok(v_hit.clone());
                }
            }
        }
        if (rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G_FAMILY_WORD))? && !rt::contains(&self::_function_words(&[])?, &v_word)?) {
            v_hit = rt::get(&rt::g(n::G_TABLE), &rt::add(&v_word, &v_ending)?)?;
            if rt::truthy(&v_hit) {
                return Ok(v_hit.clone());
            }
        }
    }
    'l183: for x182 in rt::iter(&rt::g(n::G_FAMILY_PAIRS))? {
        let w184 = x182;
        let u184 = rt::unpack(&w184, 2)?;
        v_here = u184[0].clone();
        v_there = u184[1].clone();
        if rt::truthy(&rt::method(&v_word, "endswith", &[v_here.clone()], &[])?) {
            v_hit = rt::get(&rt::g(n::G_TABLE), &rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_here)?))?, &V::None)?, &v_there)?)?;
            if rt::truthy(&v_hit) {
                return Ok(v_hit.clone());
            }
        }
        if rt::truthy(&rt::method(&v_word, "endswith", &[v_there.clone()], &[])?) {
            v_hit = rt::get(&rt::g(n::G_TABLE), &rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_there)?))?, &V::None)?, &v_here)?)?;
            if rt::truthy(&v_hit) {
                return Ok(v_hit.clone());
            }
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__family: rt::Sig = rt::Sig { name: "_family", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The table entries for a word, also trying its singular and verb stem.
pub fn _lookup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_hit = V::Undef;
    let mut v_suffix = V::Undef;
    let mut v_replacement = V::Undef;
    let mut v_family = V::Undef;
    v_hit = rt::get(&rt::g(n::G_TABLE), &v_word)?;
    if rt::truthy(&v_hit) {
        return Ok(v_hit.clone());
    }
    'l186: for x185 in rt::iter(rt::k(K + 36))? {
        let w187 = x185;
        let u187 = rt::unpack(&w187, 2)?;
        v_suffix = u187[0].clone();
        v_replacement = u187[1].clone();
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_suffix)?), &V::Int(2))?)?) {
            v_hit = rt::get(&rt::g(n::G_TABLE), &rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?, &v_replacement)?)?;
            if rt::truthy(&v_hit) {
                return Ok(v_hit.clone());
            }
        }
    }
    v_family = self::_family(&[v_word.clone()])?;
    if rt::truthy(&v_family) {
        return Ok(V::tuple({ let mut l188: Vec<V> = Vec::new();
        for x189 in rt::iter(&v_family)? {
        let u190 = rt::unpack(&x189, 2)?;
        let v_topic = u190[0].clone();
        let v_weight = u190[1].clone();
        if !!rt::eq_str(&v_topic, "about-the-bot") { continue; }
        l188.push(V::tuple(vec![v_topic.clone(), v_weight.clone()]));
        }
l188 }));
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__lookup: rt::Sig = rt::Sig { name: "_lookup", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True for "half a cabbage", "half the batter", "double the recipe".
///
/// A quantity word in front of an article is a piece of a thing the line already names, which
/// is not a sum: "ive got half a cabbage left, what can i do with it" is a cooking line. A
/// figure after it ("half of 80") is arithmetic and keeps its full weight.
pub fn _is_a_portion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_after = V::Undef;
    if !rt::contains(&rt::g(n::G_PORTION_WORDS), &rt::index(&v_norm, &v_position)?)? {
        return Ok(V::Bool(false));
    }
    v_after = rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(3))?, &V::None)?;
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(false));
    }
    if rt::contains(rt::k(K + 38), &rt::index(&v_after, &V::Int(0))?)? {
        if (rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(&rt::g(n::G_PORTION_UNITS), &rt::index(&v_after, &V::Int(1))?)?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::eq_str(&rt::index(&v_after, &V::Int(0))?, "of") && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(rt::k(K + 38), &rt::index(&v_after, &V::Int(1))?)?)));
}
static SIG__is_a_portion: rt::Sig = rt::Sig { name: "_is_a_portion", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

/// True when the only weather in the line is a season word.
///
/// A season phrase ("in the spring", "next winter") counts as the season, not as weather of its
/// own. A temperature or a sky word does not: "is it warm in the summer in spain" is still the
/// weather.
pub fn _the_weather_is_just_a_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_spots = V::Undef;
    v_spots = V::list({ let mut l191: Vec<V> = Vec::new();
    for x192 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u193 = rt::unpack(&x192, 2)?;
    let v_at = u193[0].clone();
    let v_word = u193[1].clone();
    if !rt::contains(&rt::g(n::G_SEASONS), &v_word)? { continue; }
    l191.push(v_at.clone());
    }
l191 });
    if !rt::truthy(&v_spots) {
        return Ok(V::Bool(false));
    }
    if rt::le(&rt::b(B::min, &[v_spots.clone()], &[])?, &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if { let mut r194 = false;
    'g194: for x195 in rt::iter(&v_spots)? {
    let v_at = x195;
    if !rt::truthy(&v_at) { continue; }
    if rt::contains(&rt::g(n::G_WEATHER_BEFORE), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?)? { r194 = true; break 'g194; }
    }
r194 } {
        return Ok(V::Bool(false));
    }
    if { let mut r196 = false;
    'g196: for x197 in rt::iter(&v_norm)? {
    let v_word = x197;
    if rt::contains(&rt::g(n::G_WEATHER_ITSELF), &v_word)? { r196 = true; break 'g196; }
    }
r196 } {
        return Ok(V::Bool(false));
    }
    if { let mut r198 = false;
    'g198: for x199 in rt::iter(&v_norm)? {
    let v_word = x199;
    for x200 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
    let u201 = rt::unpack(&x200, 2)?;
    let v_topic = u201[0].clone();
    let v_weight = u201[1].clone();
    if (!rt::contains(&rt::g(n::G_SEASONS), &v_word)? && rt::eq_str(&v_topic, "nature-and-weather") && rt::ge(&v_weight, &V::Int(2))?) { r198 = true; break 'g198; }
    }
    }
r198 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r202 = false;
    'g202: for x203 in rt::iter(&rt::method(&rt::g(n::G_TABLE), "items", &[], &[])?)? {
    let u204 = rt::unpack(&x203, 2)?;
    let v_key = u204[0].clone();
    let v_entries = u204[1].clone();
    if !(rt::contains(&v_key, rt::k(K + 6 /*   */))? && { let mut r205 = false;
    'g205: for x206 in rt::iter(&v_entries)? {
    let u207 = rt::unpack(&x206, 2)?;
    let v_topic = u207[0].clone();
    let v__weight = u207[1].clone();
    if rt::eq_str(&v_topic, "nature-and-weather") { r205 = true; break 'g205; }
    }
r205 }) { continue; }
    if (rt::contains(&v_text, &v_key)? && !rt::meets(&rt::b(B::set, &[rt::split(&v_key)?], &[])?, &rt::g(n::G_SEASONS))?) { r202 = true; break 'g202; }
    }
r202 }));
}
static SIG__the_weather_is_just_a_season: rt::Sig = rt::Sig { name: "_the_weather_is_just_a_season", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// [(topic, score, best weight)] for this line, best first.
///
/// The best weight is the strongest single thing that pointed at the topic: 2 or more means a
/// distinctive word or a phrase, 1 means only ordinary words (see `subject_topic`).
pub fn score_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_inherited = a[1].clone();
    let mut v_norm = V::Undef;
    let mut v_text = V::Undef;
    let mut v_sums = V::Undef;
    let mut v_study = V::Undef;
    let mut v_background = V::Undef;
    let mut v_found = V::Undef;
    let mut v_own = V::Undef;
    let mut v_note = V::Undef;
    let mut v_forms_of = V::Undef;
    let mut v_idiom = V::Undef;
    let mut v_child_ages = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_sense_topic = V::Undef;
    let mut v_tiers = V::Undef;
    let mut v_spots = V::Undef;
    let mut v_family_score = V::Undef;
    let mut v_book_at = V::Undef;
    let mut v_output_at = V::Undef;
    let mut v_stone_at = V::Undef;
    let mut v_tight_at = V::Undef;
    let mut v_named = V::Undef;
    let mut v_key = V::Undef;
    let mut v_entries = V::Undef;
    let mut v_words = V::Undef;
    let mut v_start = V::Undef;
    let mut v_text_norm = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unfit = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_after = V::Undef;
    let mut v_score = V::Undef;
    let mut v_top = V::Undef;
    let mut v_first = V::Undef;
    let mut v_ranked = V::Undef;
    v_norm = rt::index(&v_line, rt::k(K + 11 /* norm */))?;
    v_text = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::index(&v_line, rt::k(K + 40 /* norm_text */))?)?, rt::k(K + 6 /*   */))?;
    v_sums = self::_work_out_sums(&[v_norm.clone()])?;
    v_study = V::Bool(rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_STUDY_OBJECTS))?);
    v_background = crate::understanding::normalize::background_positions(&[v_norm.clone()])?;
    let p208_0 = V::dict(rt::Dict::default());
    let p208_1 = V::dict(rt::Dict::default());
    v_found = p208_0;
    v_own = p208_1;
    v_note = { static SIG: rt::Sig = rt::Sig { name: "note", params: &["topic", "weight", "position", "polysemous"], positional: 4, vararg: false, kwarg: false }; let defaults = vec![]; let v_found = v_found.clone(); let v_own = v_own.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_weight = a[1].clone();
    let mut v_position = a[2].clone();
    let mut v_polysemous = a[3].clone();
    let mut v_score = V::Undef;
    let mut v_top = V::Undef;
    let mut v_first = V::Undef;
    let w211 = rt::method(&v_found, "get", &[v_topic.clone(), V::tuple(vec![V::Int(0), V::Int(0), v_position.clone()])], &[])?;
    let u211 = rt::unpack(&w211, 3)?;
    v_score = u211[0].clone();
    v_top = u211[1].clone();
    v_first = u211[2].clone();
    let w212 = V::tuple(vec![rt::add(&v_score, &v_weight)?, rt::b(B::max, &[v_top.clone(), v_weight.clone()], &[])?, v_first.clone()]);
    rt::set_index(&v_found, &v_topic, w212)?;
    if !rt::truthy(&v_polysemous) {
        let w213 = V::Bool(true);
        rt::set_index(&v_own, &v_topic, w213)?;
    }
    Ok(V::None)
}) };
    v_forms_of = V::set({ let mut t214 = rt::Set::default();
    for x215 in rt::iter(&rt::method(&rt::g(n::G_SENSE_PAIRS), "values", &[], &[])?)? {
    let u216 = rt::unpack(&x215, 3)?;
    let v_forms = u216[0].clone();
    let v__topic = u216[1].clone();
    let v__tiers = u216[2].clone();
    for x217 in rt::iter(&v_forms)? {
    let v_form = x217;
    let y214 = v_form.clone();
    rt::set_put(&mut t214, y214)?;
    }
    }
t214 });
    v_idiom = rt::bit_or(&rt::bit_or(&self::_drive_idiom(&[v_norm.clone()])?, &self::_idiom_positions(&[v_norm.clone()])?)?, &self::_bad_verdict_positions(&[v_norm.clone()])?)?;
    v_child_ages = self::_ages_of_a_child(&[v_norm.clone()])?;
    'l219: for x218 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w220 = x218;
        let u220 = rt::unpack(&w220, 2)?;
        v_position = u220[0].clone();
        v_word = u220[1].clone();
        if (rt::contains(&v_sums, &v_position)? || rt::contains(&v_background, &v_position)? || rt::contains(&v_idiom, &v_position)?) {
            continue 'l219;
        }
        if rt::truthy(&self::_is_run_out(&[v_norm.clone(), v_position.clone()])?) {
            continue 'l219;
        }
        if rt::truthy(&self::_is_a_complaint(&[v_norm.clone(), v_position.clone()])?) {
            continue 'l219;
        }
        if (rt::contains(&rt::g(n::G_PLACES), &v_word)? && rt::truthy(&self::_names_a_person(&[v_norm.clone(), v_position.clone()])?)) {
            continue 'l219;
        }
        v_elsewhere = self::_means_something_else(&[v_norm.clone(), v_position.clone()])?;
        if (rt::contains(&rt::g(n::G_WARMTH_WORDS), &v_word)? && rt::truthy(&self::the_warmth_said(&[v_norm.clone()])?)) {
            v_elsewhere = V::Bool(true);
        }
        if (rt::contains(&v_forms_of, &v_word)? && rt::truthy(&self::_the_sense_the_cues_name(&[v_norm.clone(), v_position.clone(), v_word.clone()])?)) {
            continue 'l219;
        }
        'l222: for x221 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
            let w223 = x221;
            let u223 = rt::unpack(&w223, 2)?;
            v_topic = u223[0].clone();
            v_weight = u223[1].clone();
            if rt::truthy(&v_elsewhere) {
                continue 'l222;
            }
            if rt::truthy(&self::_says_nothing_here(&[v_topic.clone(), V::list(vec![v_word.clone()]), v_norm.clone(), v_position.clone(), v_study.clone()])?) {
                continue 'l222;
            }
            let _ = rt::call(&v_note.clone(), &[v_topic.clone(), v_weight.clone(), v_position.clone(), { let o224 = V::Bool(rt::contains(&rt::g(n::G_POLY_FORMS), &v_word)?); if rt::truthy(&o224) { o224 } else { self::_is_a_portion(&[v_norm.clone(), v_position.clone()])? } }], &[])?;
        }
    }
    'l226: for x225 in rt::iter(&rt::method(&rt::g(n::G_SENSE_PAIRS), "values", &[], &[])?)? {
        let w227 = x225;
        let u227 = rt::unpack(&w227, 3)?;
        v_forms = u227[0].clone();
        v_sense_topic = u227[1].clone();
        v_tiers = u227[2].clone();
        v_spots = V::list({ let mut l228: Vec<V> = Vec::new();
        for x229 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u230 = rt::unpack(&x229, 2)?;
        let v_at = u230[0].clone();
        let v_word = u230[1].clone();
        if !(rt::contains(&v_forms_of, &v_word)? && rt::contains(&v_forms, &v_word)?) { continue; }
        l228.push(v_at.clone());
        }
l228 });
        if (rt::truthy(&v_spots) && rt::truthy(&self::_sense_cue(&[v_norm.clone(), v_spots.clone(), v_tiers.clone()])?)) {
            let _ = rt::call(&v_note.clone(), &[v_sense_topic.clone(), rt::g(n::G_SENSE_WEIGHT), rt::index(&v_spots, &V::Int(0))?, V::Bool(false)], &[])?;
        }
    }
    v_family_score = rt::index(&rt::method(&v_found, "get", &[rt::k(K + 25 /* family-and-parenting */).clone(), rt::k(K + 41).clone()], &[])?, &V::Int(0))?;
    if (rt::truthy(&v_child_ages) && (rt::ge(&v_family_score, &V::Int(2))? || !{ let mut r231 = false;
    'g231: for x232 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u233 = rt::unpack(&x232, 2)?;
    let v_topic = u233[0].clone();
    let u234 = rt::unpack(&u233[1], 3)?;
    let v_score = u234[0].clone();
    let v__top = u234[1].clone();
    let v__first = u234[2].clone();
    if !!rt::contains(rt::k(K + 42), &v_topic)? { continue; }
    if rt::ge(&v_score, &V::Int(2))? { r231 = true; break 'g231; }
    }
r231 })) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 25 /* family-and-parenting */).clone(), V::Int(2), rt::index(&v_child_ages, &V::Int(0))?, V::Bool(false)], &[])?;
    }
    v_book_at = self::_a_book_for_a_child(&[v_norm.clone(), v_child_ages.clone()])?;
    if !rt::is_none(&v_book_at) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 43 /* entertainment */).clone(), V::Int(3), v_book_at.clone(), V::Bool(false)], &[])?;
    }
    if (rt::truthy(&v_sums) && !{ let mut r235 = false;
    'g235: for x236 in rt::iter(&rt::method(&v_found, "values", &[], &[])?)? {
    let u237 = rt::unpack(&x236, 3)?;
    let v_score = u237[0].clone();
    let v__top = u237[1].clone();
    let v__first = u237[2].clone();
    if rt::ge(&v_score, &V::Int(2))? { r235 = true; break 'g235; }
    }
r235 }) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 44 /* maths-and-numbers */).clone(), V::Int(2), rt::b(B::min, &[v_sums.clone()], &[])?, V::Bool(false)], &[])?;
    }
    v_output_at = self::_the_persons_own_output(&[v_norm.clone()])?;
    if !rt::is_none(&v_output_at) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 28 /* health */).clone(), V::Int(2), v_output_at.clone(), V::Bool(false)], &[])?;
    }
    v_stone_at = self::stone_weight_at(&[v_norm.clone()])?;
    if !rt::is_none(&v_stone_at) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 45 /* fitness */).clone(), V::Int(3), v_stone_at.clone(), V::Bool(false)], &[])?;
    }
    v_tight_at = self::tight_money_at(&[v_norm.clone(), { let o238 = rt::get(&v_line, rt::k(K + 46 /* text */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 16 /*  */).clone() } }])?;
    if (!rt::is_none(&v_tight_at) && !{ let mut r239 = false;
    'g239: for x240 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u241 = rt::unpack(&x240, 2)?;
    let v_topic = u241[0].clone();
    let u242 = rt::unpack(&u241[1], 3)?;
    let v_score = u242[0].clone();
    let v__top = u242[1].clone();
    let v__first = u242[2].clone();
    if !!rt::eq_str(&v_topic, "money") { continue; }
    if rt::ge(&v_score, &V::Int(2))? { r239 = true; break 'g239; }
    }
r239 }) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 47 /* money */).clone(), V::Int(3), v_tight_at.clone(), V::Bool(false)], &[])?;
    }
    if (rt::truthy(&v_sums) && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_SUM_MONEY))?) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 47 /* money */).clone(), V::Int(3), rt::b(B::min, &[v_sums.clone()], &[])?, V::Bool(false)], &[])?;
    }
    v_named = V::set({ let mut t243 = rt::Set::default();
    for x244 in rt::iter(&v_norm)? {
    let v_word = x244;
    if !!rt::contains(&rt::g(n::G_ADDRESS_WORDS), &v_word)? { continue; }
    for x245 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
    let u246 = rt::unpack(&x245, 2)?;
    let v_topic = u246[0].clone();
    let v_weight = u246[1].clone();
    if !(rt::ge(&v_weight, &V::Int(2))? && !rt::eq_str(&v_topic, "small-talk")) { continue; }
    let y243 = v_topic.clone();
    rt::set_put(&mut t243, y243)?;
    }
    }
t243 });
    'l248: for x247 in rt::iter(&rt::method(&rt::g(n::G_TABLE), "items", &[], &[])?)? {
        let w249 = x247;
        let u249 = rt::unpack(&w249, 2)?;
        v_key = u249[0].clone();
        v_entries = u249[1].clone();
        if (!rt::contains(&v_key, rt::k(K + 6 /*   */))? || !rt::contains(&v_text, &v_key)?) {
            continue 'l248;
        }
        v_words = rt::split(&v_key)?;
        'l251: for x250 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_norm)?), &V::int(rt::len(&v_words)?))?, &V::Int(1))?], &[])?)? {
            v_start = x250;
            if !rt::eq(&rt::slice(&v_norm, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_words)?))?, &V::None)?, &v_words) {
                continue 'l251;
            }
            if rt::contains(&v_background, &v_start)? {
                continue 'l251;
            }
            if (rt::truthy(&v_sums) && rt::eq_str(&v_key, "work out")) {
                continue 'l251;
            }
            if (rt::truthy(&v_named) && { let mut r252 = true;
            'g252: for x253 in rt::iter(&v_entries)? {
            let u254 = rt::unpack(&x253, 2)?;
            let v_topic = u254[0].clone();
            let v__weight = u254[1].clone();
            if !rt::eq_str(&v_topic, "small-talk") { r252 = false; break 'g252; }
            }
r252 }) {
                continue 'l251;
            }
            'l256: for x255 in rt::iter(&v_entries)? {
                let w257 = x255;
                let u257 = rt::unpack(&w257, 2)?;
                v_topic = u257[0].clone();
                v_weight = u257[1].clone();
                if rt::truthy(&self::_says_nothing_here(&[v_topic.clone(), v_words.clone(), v_norm.clone(), v_start.clone(), v_study.clone()])?) {
                    continue 'l256;
                }
                let _ = rt::call(&v_note.clone(), &[v_topic.clone(), v_weight.clone(), v_start.clone(), V::Bool(false)], &[])?;
            }
            break 'l251;
        }
    }
    v_text_norm = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 6 /*   */))?;
    v_match = rt::method(&rt::g(n::G_JUDGEMENT_OF_RECORD), "search", &[v_text_norm.clone()], &[])?;
    if (rt::truthy(&v_match) && !{ let mut r258 = false;
    'g258: for x259 in rt::iter(&rt::method(&v_found, "values", &[], &[])?)? {
    let u260 = rt::unpack(&x259, 3)?;
    let v_score = u260[0].clone();
    let v__top = u260[1].clone();
    let v__first = u260[2].clone();
    if rt::ge(&v_score, &V::Int(3))? { r258 = true; break 'g258; }
    }
r258 }) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 50 /* feelings */).clone(), V::Int(3), rt::method(&rt::slice(&v_text_norm, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "count", &[rt::k(K + 6 /*   */).clone()], &[])?, V::Bool(false)], &[])?;
    }
    v_unfit = self::reads_as_unfit(&[v_text_norm.clone()])?;
    if (!rt::is_none(&v_unfit) && !{ let mut r261 = false;
    'g261: for x262 in rt::iter(&rt::method(&v_found, "values", &[], &[])?)? {
    let u263 = rt::unpack(&x262, 3)?;
    let v_score = u263[0].clone();
    let v__top = u263[1].clone();
    let v__first = u263[2].clone();
    if rt::ge(&v_score, &V::Int(3))? { r261 = true; break 'g261; }
    }
r261 }) {
        let _ = rt::call(&v_note.clone(), &[rt::k(K + 50 /* feelings */).clone(), V::Int(3), rt::method(&rt::slice(&v_text_norm, &V::None, &v_unfit, &V::None)?, "count", &[rt::k(K + 6 /*   */).clone()], &[])?, V::Bool(false)], &[])?;
    }
    if (rt::truthy(&self::_the_weather_is_just_a_season(&[v_norm.clone(), v_text.clone()])?) && { let mut r264 = false;
    'g264: for x265 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u266 = rt::unpack(&x265, 2)?;
    let v_other = u266[0].clone();
    let u267 = rt::unpack(&u266[1], 3)?;
    let v_score = u267[0].clone();
    let v__top = u267[1].clone();
    let v__first = u267[2].clone();
    if (!rt::eq_str(&v_other, "nature-and-weather") && rt::ge(&v_score, &V::Int(2))?) { r264 = true; break 'g264; }
    }
r264 }) {
        let _ = rt::method(&v_own, "pop", &[rt::k(K + 39 /* nature-and-weather */).clone(), V::None], &[])?;
    }
    'l269: for x268 in rt::iter(&rt::g(n::G_CANCELS))? {
        let w270 = x268;
        let u270 = rt::unpack(&w270, 2)?;
        v_pattern = u270[0].clone();
        v_topic = u270[1].clone();
        if !rt::contains(&v_found, &v_topic)? {
            continue 'l269;
        }
        if !{ let mut r271 = false;
        'g271: for x272 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
        let u273 = rt::unpack(&x272, 2)?;
        let v_other = u273[0].clone();
        let u274 = rt::unpack(&u273[1], 3)?;
        let v_score = u274[0].clone();
        let v__top = u274[1].clone();
        let v__first = u274[2].clone();
        if (!rt::eq(&v_other, &v_topic) && rt::ge(&v_score, &V::Int(2))?) { r271 = true; break 'g271; }
        }
r271 } {
            continue 'l269;
        }
        v_match = rt::method(&v_pattern, "search", &[v_text_norm.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l269;
        }
        v_after = rt::split(&rt::strip(&rt::slice(&v_text_norm, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?)?;
        if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_CANCEL_AFTER), &rt::index(&v_after, &V::Int(0))?)? && !rt::contains(rt::k(K + 51), &rt::index(&v_after, &V::Int(0))?)?) {
            continue 'l269;
        }
        let w275 = rt::index(&v_found, &v_topic)?;
        let u275 = rt::unpack(&w275, 3)?;
        v_score = u275[0].clone();
        v_top = u275[1].clone();
        v_first = u275[2].clone();
        let w276 = V::tuple(vec![rt::b(B::max, &[V::Int(0), rt::sub(&v_score, &V::Int(2))?], &[])?, v_top.clone(), v_first.clone()]);
        rt::set_index(&v_found, &v_topic, w276)?;
    }
    v_ranked = rt::b(B::sorted, &[rt::method(&v_found, "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(V::tuple(vec![rt::index(&rt::index(&v_item, &V::Int(1))?, &V::Int(0))?, rt::index(&rt::index(&v_item, &V::Int(1))?, &V::Int(1))?, rt::neg(&rt::index(&rt::index(&v_item, &V::Int(1))?, &V::Int(2))?)?]))
}) }), ("reverse", V::Bool(true))])?;
    return Ok(V::list({ let mut l277: Vec<V> = Vec::new();
    for x278 in rt::iter(&v_ranked)? {
    let u279 = rt::unpack(&x278, 2)?;
    let v_topic = u279[0].clone();
    let u280 = rt::unpack(&u279[1], 3)?;
    let v_score = u280[0].clone();
    let v_top = u280[1].clone();
    let v__first = u280[2].clone();
    l277.push(V::tuple(vec![v_topic.clone(), if rt::truthy(&rt::get(&v_own, &v_topic)?) { v_score.clone() } else { rt::b(B::min, &[v_score.clone(), V::Int(1)], &[])? }, if rt::truthy(&rt::get(&v_own, &v_topic)?) { v_top.clone() } else { rt::b(B::min, &[v_top.clone(), V::Int(1)], &[])? }]));
    }
l277 }));
}
static SIG_score_topics: rt::Sig = rt::Sig { name: "score_topics", params: &["line", "inherited"], positional: 2, vararg: false, kwarg: false };

/// The words whose second life is still in play, when the line said nothing to settle it.
///
/// "my tablet has gone missing" names a thing that is a pill and a screen, and the rest of the
/// line does not say which, so the area the reader picked from it is a guess. "should i take a
/// tablet with food" says which in another word (`food` is the pill's life), and "the freezer is
/// full, how do i stock it" (`freezer` is the kitchen's). Those lines have said what they are
/// about, and nothing is in doubt.
///
/// The line is asked which of the two lives it named (LIVES), and only that. A word of neither
/// life, however well it scores for the area the line was read as, leaves the doubt standing:
/// the area came from the doubtful word in the first place.
pub fn unsure_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_in_doubt = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_topic) {
        return Ok(V::list(vec![]));
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    v_in_doubt = V::list(vec![]);
    'l282: for x281 in rt::iter(&v_words)? {
        v_word = x281;
        if !rt::contains(&rt::g(n::G_TWO_HOMES), &v_word)? {
            continue 'l282;
        }
        if { let mut r283 = false;
        'g283: for x284 in rt::iter(&rt::method(&rt::g(n::G_LIVES), "get", &[v_word.clone(), rt::k(K + 7).clone()], &[])?)? {
        let v_home = x284;
        if rt::meets(&v_words, &v_home)? { r283 = true; break 'g283; }
        }
r283 } {
            continue 'l282;
        }
        let _ = rt::method(&v_in_doubt, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::b(B::sorted, &[v_in_doubt.clone()], &[])?);
}
static SIG_unsure_words: rt::Sig = rt::Sig { name: "unsure_words", params: &["norm", "topic"], positional: 2, vararg: false, kwarg: false };

/// How much a place the line names says about what the line is about.
///
/// A place is what a line is about when the person is going there or planning something
/// there ("a weekend in Lisbon", "we are going to Rome next month"), and when they ask what
/// to do there ("museums in Rome", "restaurants in Edinburgh"). It is only the background of
/// a line about something else: "how do i get a mortgage in Birmingham" is a money question,
/// "i am a bus driver in Leeds" is a self-introduction, "my sister lives in Paris" is news
/// about a sister. So the place scores 4 with a travel word, 3 when the line asks something
/// and nothing else in it scores, and nothing otherwise.
pub fn _place_points(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_entities = a[1].clone();
    let mut v_scores = a[2].clone();
    let mut v_asks = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_others = V::Undef;
    let mut v_asked = V::Undef;
    v_words = rt::b(B::set, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_TRAVEL_STRONG))? {
        return Ok(V::Int(4));
    }
    if { let mut r285 = false;
    'g285: for x286 in rt::iter(&v_entities)? {
    let v_item = x286;
    if rt::eq_str(&rt::index(&v_item, rt::k(K + 53 /* type */))?, "person") { r285 = true; break 'g285; }
    }
r285 } {
        return Ok(V::Int(0));
    }
    v_others = V::list({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&rt::method(&v_scores, "items", &[], &[])?)? {
    let u289 = rt::unpack(&x288, 2)?;
    let v_topic = u289[0].clone();
    let v_score = u289[1].clone();
    if !!rt::contains(rt::k(K + 54), &v_topic)? { continue; }
    l287.push(v_score.clone());
    }
l287 });
    if (rt::truthy(&v_others) && rt::ge(&rt::b(B::max, &[v_others.clone()], &[])?, &rt::g(n::G_PLACE_OVER))?) {
        return Ok(V::Int(0));
    }
    v_asked = if rt::is_none(&v_asks) { self::_looks_like_an_ask(&[v_line.clone()])? } else { v_asks.clone() };
    return Ok(if rt::truthy(&v_asked) { V::Int(3) } else { V::Int(0) });
}
static SIG__place_points: rt::Sig = rt::Sig { name: "_place_points", params: &["line", "entities", "scores", "asks"], positional: 4, vararg: false, kwarg: false };

/// (topic, position) for the thing a person in the line wants, or None.
///
/// "my wife wants a takeaway" -> ("cooking-and-food", 4), "my son wants a dog" -> pets. The
/// person has to be the one wanting - the person word sits just before the verb - so "i need
/// some breathing room from my husband" is not read as something the husband wants, and the
/// thing wanted has to be written as a thing ("a takeaway", "some new bedding"), not abstractly
/// or after a preposition: "school wants 20 pounds for a trip" is a money line about a trip.
pub fn _what_someone_else_wants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_topics = V::Undef;
    'l291: for x290 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w292 = x290;
        let u292 = rt::unpack(&w292, 2)?;
        v_at = u292[0].clone();
        v_word = u292[1].clone();
        if !rt::contains(&rt::g(n::G_WANT_VERBS), &v_word)? {
            continue 'l291;
        }
        if !rt::meets(&rt::g(n::G_A_PERSON_WHO_WANTS), &rt::b(B::set, &[rt::slice(&v_norm, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(3))?], &[])?, &v_at, &V::None)?], &[])?)? {
            continue 'l291;
        }
        'l294: for x293 in rt::iter(&rt::b(B::range, &[rt::add(&v_at, &V::Int(1))?, rt::b(B::min, &[V::int(rt::len(&v_norm)?), rt::add(&v_at, &V::Int(5))?], &[])?], &[])?)? {
            v_spot = x293;
            if rt::contains(&rt::g(n::G_WANTED_BEFORE_A_STOP), &rt::index(&v_norm, &v_spot)?)? {
                break 'l294;
            }
            if !rt::contains(&rt::g(n::G_A_THING_WANTED), &rt::index(&v_norm, &v_spot)?)? {
                continue 'l294;
            }
            'l296: for x295 in rt::iter(&rt::slice(&v_norm, &rt::add(&v_spot, &V::Int(1))?, &rt::b(B::min, &[V::int(rt::len(&v_norm)?), rt::add(&v_spot, &V::Int(5))?], &[])?, &V::None)?)? {
                v_candidate = x295;
                if rt::contains(&rt::g(n::G_A_THING_WANTED), &v_candidate)? {
                    continue 'l296;
                }
                v_topics = V::list({ let mut l297: Vec<V> = Vec::new();
                for x298 in rt::iter(&self::_lookup(&[v_candidate.clone()])?)? {
                let u299 = rt::unpack(&x298, 2)?;
                let v_topic = u299[0].clone();
                let v_weight = u299[1].clone();
                if !(!rt::contains(&rt::g(n::G_PEOPLE_TOPICS), &v_topic)? && !rt::eq_str(&v_topic, "small-talk") && rt::ge(&v_weight, &V::Int(2))?) { continue; }
                l297.push(v_topic.clone());
                }
l297 });
                if rt::truthy(&v_topics) {
                    return Ok(V::tuple(vec![rt::index(&v_topics, &V::Int(0))?, rt::add(&v_spot, &V::Int(1))?]));
                }
            }
            break 'l294;
        }
    }
    return Ok(V::None);
}
static SIG__what_someone_else_wants: rt::Sig = rt::Sig { name: "_what_someone_else_wants", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Does the line ask for something? A question mark, a question word, or an imperative.
pub fn _looks_like_an_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_norm = V::Undef;
    v_text = { let o300 = rt::get(&v_line, rt::k(K + 46 /* text */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 16 /*  */).clone() } };
    v_norm = rt::index(&v_line, rt::k(K + 11 /* norm */))?;
    if (rt::contains(&v_text, rt::k(K + 55 /* ? */))? || !rt::truthy(&v_norm)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ASK_WORDS), &rt::index(&v_norm, &V::Int(0))?)?));
}
static SIG__looks_like_an_ask: rt::Sig = rt::Sig { name: "_looks_like_an_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line says "my mate", "our mates", "your bloke": a friend they claim.
pub fn _names_a_friend_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool({ let mut r301 = false;
    'g301: for x302 in rt::iter(&rt::b(B::zip, &[v_norm.clone(), rt::slice(&v_norm, &V::Int(1), &V::None, &V::None)?], &[])?)? {
    let u303 = rt::unpack(&x302, 2)?;
    let v_before = u303[0].clone();
    let v_word = u303[1].clone();
    if (rt::contains(&rt::g(n::G_FRIEND_WORDS), &v_word)? && rt::contains(&rt::g(n::G_OWNED_BY), &v_before)?) { r301 = true; break 'g301; }
    }
r301 }));
}
static SIG__names_a_friend_of_their_own: rt::Sig = rt::Sig { name: "_names_a_friend_of_their_own", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Where the line talks about what comes out of the person, or None.
///
/// "my poo has been green for a week" named no part of the body, so the only words left were
/// "green" and "a week" and it was answered with the salad-drawer advice. The words for it are
/// also the words for what an animal does and for a job to be done - "how do i get bird poo off
/// my car" is the car - so the line has to make it the person's own: said of them ("i have not
/// pooed in 3 days", "my son hasnt pooed for two days") or owned by them ("my poo", "her
/// stools"). A sample or a test is a thing being handed in, not a symptom.
pub fn _the_persons_own_output(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_person = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_BODILY_OUTPUT))? || rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_SAMPLE_WORDS))?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if (rt::meets(&v_words, &rt::g(n::G_ONLY_A_STOOL))? && !rt::meets(&v_words, &rt::sub(&rt::g(n::G_BODILY_OUTPUT), &rt::g(n::G_ONLY_A_STOOL))?)?) {
        if rt::meets(&v_words, &rt::g(n::G_STOOL_AS_FURNITURE))? {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_GUT_ONLY), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?], &[])?) {
            return Ok(V::None);
        }
    }
    if rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_ANIMALS))? {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_PETS))? {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    v_person = V::Bool(rt::meets(&v_words, &rt::sub(&rt::sub(&self::_person_words(&[])?, &rt::g(n::G_PETS))?, &rt::g(n::G_ANIMALS))?)?);
    'l305: for x304 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w306 = x304;
        let u306 = rt::unpack(&w306, 2)?;
        v_at = u306[0].clone();
        v_word = u306[1].clone();
        if !rt::contains(&rt::g(n::G_BODILY_OUTPUT), &v_word)? {
            continue 'l305;
        }
        if rt::contains(&rt::g(n::G_BODILY_OUTPUT_NOUN), &v_word)? {
            if (rt::truthy(&v_at) && rt::contains(&rt::g(n::G_OWNERS), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?)?) {
                return Ok(v_at.clone());
            }
            continue 'l305;
        }
        if (rt::truthy(&v_person) || rt::meets(&v_words, &rt::b(B::frozenset, &[rt::split(rt::k(K + 56 /* i im ive we weve */))?], &[])?)?) {
            return Ok(v_at.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_persons_own_output: rt::Sig = rt::Sig { name: "_the_persons_own_output", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The word for what comes out of the person, when the line makes it theirs, or None.
///
/// The reading carries it as `own_output` so a knowledge row that shares the word with a thing
/// - a stool is a chair, green leaves keep a week in the drawer - can stand aside for the body.
pub fn own_output_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(self::_the_persons_own_output(&[v_norm.clone()])?);
}
static SIG_own_output_word: rt::Sig = rt::Sig { name: "own_output_word", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line names an animal somebody owns ("my fish", "our rabbit").
pub fn _owns_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool({ let mut r307 = false;
    'g307: for x308 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
    let u309 = rt::unpack(&x308, 2)?;
    let v_at = u309[0].clone();
    let v_word = u309[1].clone();
    if (rt::contains(&rt::g(n::G_OWNERS), &v_word)? && rt::contains(&rt::g(n::G_ANIMALS), &rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)?)?) { r307 = true; break 'g307; }
    }
r307 }));
}
static SIG__owns_an_animal: rt::Sig = rt::Sig { name: "_owns_an_animal", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a crop of the person's own is not doing well where it grows.
///
/// The state has to be one a plant is in rather than a dish: "my tomatoes are not ripening" is
/// the plant, "my tomatoes are in the salad" is dinner. A crop kept in a kitchen, or one the
/// line cooks, is dinner whatever else it says, so the kitchen words hold the fence off.
pub fn _a_crop_is_failing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_CROP_KITCHEN))? {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?;
    if !{ let mut r310 = false;
    'g310: for x311 in rt::iter(&rt::g(n::G_CROP_STATES))? {
    let v_state = x311;
    if rt::contains(&v_text, &v_state)? { r310 = true; break 'g310; }
    }
r310 } {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_GROWING_PLACES))? {
        return Ok(V::Bool(true));
    }
    'l313: for x312 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w314 = x312;
        let u314 = rt::unpack(&w314, 2)?;
        v_at = u314[0].clone();
        v_word = u314[1].clone();
        if (rt::contains(&rt::g(n::G_OWNERS), &v_word)? && rt::contains(&rt::g(n::G_CROPS), &rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_crop_is_failing: rt::Sig = rt::Sig { name: "_a_crop_is_failing", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how the world works ("why do...", "how old is...").
pub fn _asks_mechanism(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if (!rt::truthy(&v_norm) || !rt::contains(&rt::g(n::G_MECHANISM), &rt::index(&v_norm, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_norm, &V::Int(0))?, "how") {
        return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(1))? && rt::contains(&rt::g(n::G_MECHANISM_HOW), &rt::index(&v_norm, &V::Int(1))?)?)));
    }
    return Ok(V::Bool(true));
}
static SIG__asks_mechanism: rt::Sig = rt::Sig { name: "_asks_mechanism", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when a sign word in the line is the state of the person it is said of.
///
/// A sign only counts with a person in the line to have it, and then only in the shapes that
/// make it the person's state rather than a modifier, a behaviour or an idiom.
pub fn _sign_said_of_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    let mut v_ahead = V::Undef;
    v_text = rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?;
    if { let mut r315 = false;
    'g315: for x316 in rt::iter(&rt::g(n::G_UNWELL_IDIOMS))? {
    let v_phrase = x316;
    if rt::contains(&v_text, &v_phrase)? { r315 = true; break 'g315; }
    }
r315 } {
        return Ok(V::Bool(false));
    }
    'l318: for x317 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w319 = x317;
        let u319 = rt::unpack(&w319, 2)?;
        v_at = u319[0].clone();
        v_word = u319[1].clone();
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 16 /*  */).clone() };
        v_before = if rt::truthy(&v_at) { rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 16 /*  */).clone() };
        if rt::contains(&rt::g(n::G_UNWELL_SIGNS), &v_word)? {
            if (rt::contains(&rt::g(n::G_BEHAVIOUR), &v_after)? || rt::contains(&rt::g(n::G_SIGN_NOT_AFTER), &v_after)?) {
                continue 'l318;
            }
            if (rt::contains(&rt::g(n::G_NOUNY_SIGNS), &v_word)? && rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_SIGN_FOLLOWS), &v_after)? && !rt::truthy(&rt::method(&v_after, "isdigit", &[], &[])?)) {
                continue 'l318;
            }
            if (rt::eq_str(&v_word, "broke") && !rt::meets(&v_words, &rt::g(n::G_BODY))?) {
                continue 'l318;
            }
            return Ok(V::Bool(true));
        }
        if (rt::eq_str(&v_before, "not") && rt::contains(&rt::g(n::G_UNWELL_NOT), &v_word)?) {
            if !rt::eq_str(&v_word, "responding") {
                return Ok(V::Bool(true));
            }
            'l321: for x320 in rt::iter(&rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?)? {
                v_ahead = x320;
                if rt::contains(&rt::g(n::G_COMMS), &v_ahead)? {
                    return Ok(V::Bool(false));
                }
                if rt::contains(&rt::g(n::G_HEARERS), &v_ahead)? {
                    return Ok(V::Bool(true));
                }
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__sign_said_of_a_person: rt::Sig = rt::Sig { name: "_sign_said_of_a_person", params: &["norm", "words"], positional: 2, vararg: false, kwarg: false };

/// A line that names a person and says something is wrong with them ("my baby has a fever").
pub fn _a_person_is_unwell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = a[1].clone();
    if (!rt::meets(&v_words, &rt::g(n::G_UNWELL_SIGNS))? && !(rt::contains(&v_words, rt::k(K + 59 /* not */))? && rt::meets(&v_words, &rt::g(n::G_UNWELL_NOT))?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r322 = false;
    'g322: for x323 in rt::iter(&v_norm)? {
    let v_word = x323;
    if rt::contains(&rt::g(n::G_THE_PEOPLE), &v_word)? { r322 = true; break 'g322; }
    }
r322 } {
        return Ok(V::Bool(false));
    }
    return Ok(self::_sign_said_of_a_person(&[v_norm.clone(), v_words.clone()])?);
}
static SIG__a_person_is_unwell: rt::Sig = rt::Sig { name: "_a_person_is_unwell", params: &["norm", "words"], positional: 2, vararg: false, kwarg: false };

/// Where the line says the speaker has no money with `broke`, or None.
pub fn broke_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    'l325: for x324 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w326 = x324;
        let u326 = rt::unpack(&w326, 2)?;
        v_at = u326[0].clone();
        v_word = u326[1].clone();
        if !rt::eq_str(&v_word, "broke") {
            continue 'l325;
        }
        if { let mut r327 = false;
        'g327: for x328 in rt::iter(&rt::slice(&v_norm, &V::None, &v_at, &V::None)?)? {
        let v_before = x328;
        if !rt::contains(&rt::g(n::G_BROKE_AS_SUBJECT), &v_before)? { r327 = true; break 'g327; }
        }
r327 } {
            continue 'l325;
        }
        if { let mut r329 = false;
        'g329: for x330 in rt::iter(&rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_after = x330;
        if !rt::contains(&rt::g(n::G_BROKE_AS_TIME), &v_after)? { r329 = true; break 'g329; }
        }
r329 } {
            continue 'l325;
        }
        return Ok(v_at.clone());
    }
    return Ok(V::None);
}
static SIG_broke_at: rt::Sig = rt::Sig { name: "broke_at", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// How much the line says is left, in pounds, or None when it does not say.
pub fn _purse_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_amount = V::Undef;
    let mut v_value = V::Undef;
    let mut v_before = V::Undef;
    v_amount = rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?;
    if rt::truthy(&rt::method(&rt::method(&v_amount, "replace", &[rt::k(K + 30 /* . */).clone(), rt::k(K + 16 /*  */).clone()], &[])?, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::float, &[v_amount.clone()], &[])?);
    }
    v_value = rt::get(&rt::g(n::G_WORD_NUMBERS), &v_amount)?;
    if rt::is_none(&v_value) {
        return Ok(V::None);
    }
    if (rt::contains(rt::k(K + 61), &v_amount)? && rt::ge(&v_at, &V::Int(2))?) {
        v_before = rt::get(&rt::g(n::G_WORD_NUMBERS), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(2))?)?)?;
        if !rt::is_none(&v_before) {
            return Ok(rt::mul(&v_before, &v_value)?);
        }
    }
    return Ok(v_value.clone());
}
static SIG__purse_amount: rt::Sig = rt::Sig { name: "_purse_amount", params: &["norm", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the words after an amount say when the money comes.
pub fn _a_wait_follows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_spot = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    'l332: for x331 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?], &[])?)? {
        let w333 = x331;
        let u333 = rt::unpack(&w333, 2)?;
        v_spot = u333[0].clone();
        v_word = u333[1].clone();
        if !rt::contains(&rt::g(n::G_A_WAIT), &v_word)? {
            continue 'l332;
        }
        v_rest = V::list({ let mut l334: Vec<V> = Vec::new();
        for x335 in rt::iter(&rt::slice(&v_words, &rt::add(&v_spot, &V::Int(1))?, &rt::add(&v_spot, &V::Int(3))?, &V::None)?)? {
        let v_one = x335;
        if !!rt::contains(rt::k(K + 62), &v_one)? { continue; }
        l334.push(v_one.clone());
        }
l334 });
        if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_A_WAIT_TO), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_wait_follows: rt::Sig = rt::Sig { name: "_a_wait_follows", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Where the line says what is left and when the money comes, or None.
pub fn purse_till_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    let mut v_pounds = V::Undef;
    let mut v_pence = V::Undef;
    let mut v_value = V::Undef;
    let mut v_after = V::Undef;
    'l337: for x336 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w338 = x336;
        let u338 = rt::unpack(&w338, 2)?;
        v_at = u338[0].clone();
        v_word = u338[1].clone();
        if rt::eq(&v_at, &V::Int(0)) {
            continue 'l337;
        }
        if rt::contains(&rt::g(n::G_A_AMOUNT_NOUN), &v_word)? {
            if rt::truthy(&self::_a_wait_follows(&[rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?])?) {
                return Ok(rt::sub(&v_at, &V::Int(1))?);
            }
            continue 'l337;
        }
        if !rt::contains(&rt::g(n::G_A_MONEY_WORD), &v_word)? {
            continue 'l337;
        }
        v_amount = rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?;
        if (!rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_amount)? && !rt::truthy(&rt::method(&rt::method(&v_amount, "replace", &[rt::k(K + 30 /* . */).clone(), rt::k(K + 16 /*  */).clone()], &[])?, "isdigit", &[], &[])?)) {
            continue 'l337;
        }
        if rt::ge(&{ let o339 = self::_purse_amount(&[v_norm.clone(), v_at.clone()])?; if rt::truthy(&o339) { o339 } else { V::Int(0) } }, &rt::g(n::G_BIG_PURSE))? {
            continue 'l337;
        }
        if rt::truthy(&self::_a_wait_follows(&[rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?])?) {
            return Ok(rt::sub(&v_at, &V::Int(1))?);
        }
    }
    if rt::truthy(&v_text) {
        'l341: for x340 in rt::iter(&rt::method(&rt::g(n::G_A_AMOUNT_SYMBOL), "finditer", &[rt::lower(&v_text)?], &[])?)? {
            v_match = x340;
            let p342_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
            let p342_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
            v_pounds = p342_0;
            v_pence = p342_1;
            v_value = if rt::truthy(&v_pounds) { rt::b(B::float, &[rt::method(&v_pounds, "replace", &[rt::k(K + 29 /* , */).clone(), rt::k(K + 16 /*  */).clone()], &[])?], &[])? } else { rt::div(&rt::b(B::float, &[v_pence.clone()], &[])?, &V::Float(100.0))? };
            if rt::ge(&v_value, &rt::g(n::G_BIG_PURSE))? {
                continue 'l341;
            }
            v_after = rt::b(B::re_findall, &[rt::k(K + 63 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?;
            if rt::truthy(&self::_a_wait_follows(&[v_after.clone()])?) {
                return Ok(V::Int(0));
            }
        }
    }
    return Ok(V::None);
}
static SIG_purse_till_at: rt::Sig = rt::Sig { name: "purse_till_at", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// Where the line says the money has run out, or None: "im skint till friday", "a bit short".
///
/// The phrase has to be the whole of what the line names. "im vegetarian and im skint, cheap
/// dinners" asks for dinners and is answered as the cooking ask it is, so naming another
/// subject at all leaves the tight week unsaid.
pub fn tight_money_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_joined = V::Undef;
    let mut v_at = V::Undef;
    let mut v_purse = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_weight = V::Undef;
    v_joined = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 6 /*   */))?;
    v_at = self::broke_at(&[v_norm.clone()])?;
    v_purse = self::purse_till_at(&[v_norm.clone(), v_text.clone()])?;
    if !rt::is_none(&v_purse) {
        v_at = if rt::is_none(&v_at) { v_purse.clone() } else { rt::b(B::min, &[v_at.clone(), v_purse.clone()], &[])? };
    }
    'l344: for x343 in rt::iter(&rt::g(n::G_MONEY_TIGHT))? {
        v_phrase = x343;
        v_spot = rt::method(&v_joined, "find", &[rt::add(&rt::add(rt::k(K + 6 /*   */), &v_phrase)?, rt::k(K + 6 /*   */))?], &[])?;
        if rt::lt(&v_spot, &V::Int(0))? {
            continue 'l344;
        }
        v_index = V::int(rt::len(&rt::split(&rt::slice(&v_joined, &V::None, &v_spot, &V::None)?)?)?);
        v_at = if rt::is_none(&v_at) { v_index.clone() } else { rt::b(B::min, &[v_at.clone(), v_index.clone()], &[])? };
    }
    if rt::is_none(&v_at) {
        return Ok(V::None);
    }
    'l346: for x345 in rt::iter(&v_norm)? {
        v_word = x345;
        'l348: for x347 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
            let w349 = x347;
            let u349 = rt::unpack(&w349, 2)?;
            v_topic = u349[0].clone();
            v_weight = u349[1].clone();
            if (rt::ge(&v_weight, &V::Int(2))? && !rt::contains(rt::k(K + 64), &v_topic)?) {
                return Ok(V::None);
            }
        }
    }
    return Ok(v_at.clone());
}
static SIG_tight_money_at: rt::Sig = rt::Sig { name: "tight_money_at", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// Where the line weighs something in stones, or None.
///
/// Only the verb makes it a weight, and it has to be near the stone ("i want to lose a stone",
/// "half a stone to shift before the wedding"), so a line about a wall or a fruit stone keeps
/// its own area.
pub fn stone_weight_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_spots = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_start = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_at = V::Undef;
    v_spots = V::list({ let mut l350: Vec<V> = Vec::new();
    for x351 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u352 = rt::unpack(&x351, 2)?;
    let v_at = u352[0].clone();
    let v_word = u352[1].clone();
    if !rt::contains(rt::k(K + 65), &v_word)? { continue; }
    l350.push(v_at.clone());
    }
l350 });
    if !rt::truthy(&v_spots) {
        return Ok(V::None);
    }
    v_joined = rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?;
    v_cues = V::set({ let mut t353 = rt::Set::default();
    for x354 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u355 = rt::unpack(&x354, 2)?;
    let v_at = u355[0].clone();
    let v_word = u355[1].clone();
    if !rt::contains(&rt::g(n::G_STONE_VERBS), &v_word)? { continue; }
    let y353 = v_at.clone();
    rt::set_put(&mut t353, y353)?;
    }
t353 });
    'l357: for x356 in rt::iter(&rt::g(n::G_STONE_COMPOUNDS))? {
        v_phrase = x356;
        v_start = V::Int(0);
        'l358: loop {
            v_spot = rt::method(&v_joined, "find", &[v_phrase.clone(), v_start.clone()], &[])?;
            if rt::lt(&v_spot, &V::Int(0))? {
                break 'l358;
            }
            let _ = rt::method(&v_cues, "add", &[V::int(rt::len(&rt::split(&rt::slice(&v_joined, &V::None, &v_spot, &V::None)?)?)?)], &[])?;
            v_start = rt::add(&v_spot, &V::Int(1))?;
        }
    }
    'l360: for x359 in rt::iter(&v_spots)? {
        v_at = x359;
        if { let mut r361 = false;
        'g361: for x362 in rt::iter(&v_cues)? {
        let v_cue = x362;
        if rt::le(&rt::b(B::abs, &[rt::sub(&v_at, &v_cue)?], &[])?, &V::Int(4))? { r361 = true; break 'g361; }
        }
r361 } {
            return Ok(v_at.clone());
        }
    }
    return Ok(V::None);
}
static SIG_stone_weight_at: rt::Sig = rt::Sig { name: "stone_weight_at", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the money has run out and is about nothing else.
///
/// A question is left alone - "what can i cook till payday" is a cooking ask that happens to
/// mention payday - and so is a line long enough to be about something else.
pub fn tight_on_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_text = a[2].clone();
    if (rt::eq_str(&v_kind, "question") || !rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &rt::g(n::G_MONEY_TIGHT_MAX))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::tight_money_at(&[v_norm.clone(), v_text.clone()])?)));
}
static SIG_tight_on_money: rt::Sig = rt::Sig { name: "tight_on_money", params: &["norm", "kind", "text"], positional: 3, vararg: false, kwarg: false };

/// True when the line says the person is worn out, in the words people use for it.
///
/// The cue is the person: "im shattered" is the tiredness and "the shed window is shattered"
/// is not, so the word has to come within three words of "im", "am" or "feel". "Wiped", "done"
/// and "worn" only count inside their phrase, because "im done with that" is not tiredness.
pub fn _worn_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_back = V::Undef;
    if !rt::truthy(&v_norm) {
        return Ok(V::Bool(false));
    }
    'l364: for x363 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w365 = x363;
        let u365 = rt::unpack(&w365, 2)?;
        v_at = u365[0].clone();
        v_word = u365[1].clone();
        if (rt::contains(&rt::g(n::G_WORN_OUT), &v_word)? && { let mut r366 = false;
        'g366: for x367 in rt::iter(&rt::slice(&v_norm, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &rt::g(n::G_WORN_OUT_LOOKBACK))?], &[])?, &v_at, &V::None)?)? {
        let v_item = x367;
        if rt::contains(&rt::g(n::G_WORN_OUT_CUE), &v_item)? { r366 = true; break 'g366; }
        }
r366 }) {
            return Ok(V::Bool(true));
        }
    }
    v_joined = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 6 /*   */))?;
    'l369: for x368 in rt::iter(&rt::g(n::G_WORN_OUT_SAID))? {
        v_phrase = x368;
        v_spot = rt::method(&v_joined, "find", &[rt::add(&rt::add(rt::k(K + 6 /*   */), &v_phrase)?, rt::k(K + 6 /*   */))?], &[])?;
        if rt::lt(&v_spot, &V::Int(0))? {
            continue 'l369;
        }
        v_back = rt::slice(&rt::split(&rt::slice(&v_joined, &V::None, &v_spot, &V::None)?)?, &rt::neg(&rt::g(n::G_WORN_OUT_LOOKBACK))?, &V::None, &V::None)?;
        if { let mut r370 = false;
        'g370: for x371 in rt::iter(&v_back)? {
        let v_item = x371;
        if rt::contains(&rt::g(n::G_WORN_OUT_CUE), &v_item)? { r370 = true; break 'g370; }
        }
r370 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__worn_out: rt::Sig = rt::Sig { name: "_worn_out", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// [(topic, score)] for this line, best first, with what the line names taken into
/// account: a place plus a travel cue, a pet that is the subject, a percentage.
pub fn rank_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_inherited = a[1].clone();
    let mut v_entities = a[2].clone();
    let mut v_asks = a[3].clone();
    let mut v_found = V::Undef;
    let mut v_boost = V::Undef;
    let mut v_words = V::Undef;
    let mut v_points = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_warmth = V::Undef;
    let mut v_sign_words = V::Undef;
    let mut v_animals = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_at = V::Undef;
    let mut v_number = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_scores = V::Undef;
    let mut v_ranked = V::Undef;
    v_found = { let mut d372 = rt::Dict::default();
    for x373 in rt::iter(&self::score_topics(&[v_line.clone(), V::None])?)? {
    let u374 = rt::unpack(&x373, 3)?;
    let v_topic = u374[0].clone();
    let v_score = u374[1].clone();
    let v_top = u374[2].clone();
    let (a372, b372) = (v_topic.clone(), V::list(vec![v_score.clone(), v_top.clone()]));
    rt::dict_put(&mut d372, a372, b372)?;
    }
V::dict(d372) };
    v_boost = { static SIG: rt::Sig = rt::Sig { name: "boost", params: &["topic", "points"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_found = v_found.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_points = a[1].clone();
    let mut v_entry = V::Undef;
    v_entry = rt::method(&v_found, "setdefault", &[v_topic.clone(), V::list(vec![V::Int(0), V::Int(0)])], &[])?;
    let mut y375 = rt::index(&v_entry, &V::Int(0))?;
    let z375 = v_points.clone();
    rt::iadd(&mut y375, &z375)?;
    let w376 = y375;
    rt::set_index(&v_entry, &V::Int(0), w376)?;
    let w377 = rt::b(B::max, &[rt::index(&v_entry, &V::Int(1))?, v_points.clone()], &[])?;
    rt::set_index(&v_entry, &V::Int(1), w377)?;
    Ok(V::None)
}) };
    v_words = rt::b(B::set, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?;
    if (rt::truthy(&v_entities) && { let mut r378 = false;
    'g378: for x379 in rt::iter(&v_entities)? {
    let v_item = x379;
    if rt::eq_str(&rt::index(&v_item, rt::k(K + 53 /* type */))?, "place") { r378 = true; break 'g378; }
    }
r378 }) {
        v_points = self::_place_points(&[v_line.clone(), v_entities.clone(), { let mut d380 = rt::Dict::default();
        for x381 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
        let u382 = rt::unpack(&x381, 2)?;
        let v_topic = u382[0].clone();
        let u383 = rt::unpack(&u382[1], 2)?;
        let v_score = u383[0].clone();
        let v__top = u383[1].clone();
        let (a380, b380) = (v_topic.clone(), v_score.clone());
        rt::dict_put(&mut d380, a380, b380)?;
        }
V::dict(d380) }, v_asks.clone()])?;
        if rt::truthy(&v_points) {
            let _ = rt::call(&v_boost.clone(), &[rt::k(K + 68 /* geography-and-travel */).clone(), v_points.clone()], &[])?;
        }
    }
    if (rt::truthy(&v_entities) && { let mut r384 = false;
    'g384: for x385 in rt::iter(&v_entities)? {
    let v_item = x385;
    if rt::truthy(&self::_a_country_named(&[v_item.clone()])?) { r384 = true; break 'g384; }
    }
r384 }) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 68 /* geography-and-travel */).clone(), rt::g(n::G_COUNTRY_BOOST)], &[])?;
    }
    if (rt::truthy(&v_entities) && { let mut r386 = false;
    'g386: for x387 in rt::iter(&v_entities)? {
    let v_item = x387;
    if rt::contains(&rt::g(n::G_PETS), &rt::index(&rt::split(&rt::lower(&rt::index(&v_item, rt::k(K + 46 /* text */))?)?)?, &V::Int(-1))?)? { r386 = true; break 'g386; }
    }
r386 }) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 69 /* pets */).clone(), rt::g(n::G_PET_BOOST)], &[])?;
    }
    v_words = rt::b(B::set, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?;
    v_reason = crate::understanding::normalize::reason_positions(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?;
    if (rt::meets(&V::set({ let mut t388 = rt::Set::default();
    for x389 in rt::iter(&rt::b(B::enumerate, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?)? {
    let u390 = rt::unpack(&x389, 2)?;
    let v_position = u390[0].clone();
    let v_word = u390[1].clone();
    if !!rt::contains(&v_reason, &v_position)? { continue; }
    let y388 = v_word.clone();
    rt::set_put(&mut t388, y388)?;
    }
t388 }), &rt::g(n::G_BODY))? && rt::meets(&V::set({ let mut t391 = rt::Set::default();
    for x392 in rt::iter(&rt::b(B::enumerate, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?)? {
    let u393 = rt::unpack(&x392, 2)?;
    let v_position = u393[0].clone();
    let v_word = u393[1].clone();
    if !!rt::contains(&v_reason, &v_position)? { continue; }
    let y391 = v_word.clone();
    rt::set_put(&mut t391, y391)?;
    }
t391 }), &rt::g(n::G_HURTS))?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_HURT_BOOST)], &[])?;
    }
    if rt::truthy(&self::_head_fog(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_HEAD_FOG_BOOST)], &[])?;
    }
    if (!rt::is_none(&self::_skin_state(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_reason.clone()])?) && !{ let mut r394 = false;
    'g394: for x395 in rt::iter(&rt::g(n::G_PEOPLE_TOPICS))? {
    let v_topic = x395;
    if rt::ge(&rt::index(&rt::method(&v_found, "get", &[v_topic.clone(), V::list(vec![V::Int(0)])], &[])?, &V::Int(0))?, &V::Int(2))? { r394 = true; break 'g394; }
    }
r394 }) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_SKIN_BOOST)], &[])?;
    }
    if rt::truthy(&self::_named_condition(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_words.clone(), v_reason.clone()])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_CONDITION_BOOST)], &[])?;
    }
    if !rt::is_none(&self::_a_part_plays_up(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_reason.clone()])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_PART_UP_BOOST)], &[])?;
    }
    v_warmth = self::the_warmth_said(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?;
    v_sign_words = if rt::truthy(&v_warmth) { V::list({ let mut l396: Vec<V> = Vec::new();
    for x397 in rt::iter(&rt::index(&v_line, rt::k(K + 11 /* norm */))?)? {
    let v_word = x397;
    if !!rt::eq(&v_word, &v_warmth) { continue; }
    l396.push(v_word.clone());
    }
l396 }) } else { rt::index(&v_line, rt::k(K + 11 /* norm */))? };
    if rt::truthy(&self::_a_person_is_unwell(&[v_sign_words.clone(), rt::b(B::set, &[v_sign_words.clone()], &[])?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_UNWELL_BOOST)], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOSE_BLOCKED), "search", &[rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?)?, rt::k(K + 6 /*   */))?], &[])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 28 /* health */).clone(), rt::g(n::G_NOSE_BLOCKED_BOOST)], &[])?;
    }
    v_animals = self::_owns_an_animal(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?;
    if rt::truthy(&v_animals) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 69 /* pets */).clone(), rt::g(n::G_PET_BOOST)], &[])?;
    }
    if rt::truthy(&self::_names_a_friend_of_their_own(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 70 /* friends-and-relationships */).clone(), rt::g(n::G_FRIEND_BOOST)], &[])?;
    }
    v_wanted = self::_what_someone_else_wants(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?;
    if (!rt::is_none(&v_wanted) && { let mut r398 = false;
    'g398: for x399 in rt::iter(&rt::g(n::G_PEOPLE_TOPICS))? {
    let v_topic = x399;
    if rt::ge(&rt::index(&rt::method(&v_found, "get", &[v_topic.clone(), V::list(vec![V::Int(0)])], &[])?, &V::Int(0))?, &V::Int(2))? { r398 = true; break 'g398; }
    }
r398 }) {
        let w400 = v_wanted.clone();
        let u400 = rt::unpack(&w400, 2)?;
        v_topic = u400[0].clone();
        v_at = u400[1].clone();
        let _ = rt::call(&v_boost.clone(), &[v_topic.clone(), rt::add(&rt::b(B::max, &[rt::index(&rt::method(&v_found, "get", &[v_topic.clone(), V::list(vec![V::Int(0)])], &[])?, &V::Int(0))?, V::Int(2)], &[])?, &V::Int(1))?], &[])?;
    }
    if rt::truthy(&self::_a_crop_is_failing(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 71 /* garden-and-plants */).clone(), rt::g(n::G_CROP_BOOST)], &[])?;
    }
    if rt::truthy(&self::_a_habit_given_up(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 72 /* food-and-drink */).clone(), rt::g(n::G_GIVING_UP_BOOST)], &[])?;
    }
    if (rt::truthy(&self::_worn_out(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) && !rt::truthy(&crate::understanding::kinds::_asks_back(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?)) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 73 /* sleep */).clone(), rt::g(n::G_WORN_OUT_BOOST)], &[])?;
    }
    if (rt::meets(&v_words, &rt::g(n::G_WORLD))? && !rt::meets(&v_words, &rt::g(n::G_WORLD_NOT))? && !rt::meets(&v_words, &rt::g(n::G_NATURE_WORDS))? && !rt::meets(&v_words, &rt::g(n::G_HURTS))? && !rt::truthy(&v_animals) && rt::truthy(&self::_asks_mechanism(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?)) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 74 /* science */).clone(), rt::g(n::G_SCIENCE_BOOST)], &[])?;
    }
    'l402: for x401 in rt::iter(&self::detect_numbers(&[v_line.clone()])?)? {
        v_number = x401;
        if rt::eq_str(&rt::index(&v_number, rt::k(K + 76 /* unit */))?, "percent") {
            let _ = rt::call(&v_boost.clone(), &[rt::k(K + 44 /* maths-and-numbers */).clone(), V::Int(3)], &[])?;
        }
    }
    if rt::truthy(&self::_gift_ask(&[v_words.clone(), rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        let _ = rt::call(&v_boost.clone(), &[rt::k(K + 77 /* shopping */).clone(), rt::g(n::G_GIFT_BOOST)], &[])?;
    }
    if (rt::ge(&rt::index(&rt::method(&v_found, "get", &[rt::k(K + 28 /* health */).clone(), V::list(vec![V::Int(0)])], &[])?, &V::Int(0))?, &V::Int(3))? && rt::le(&V::set({ let mut t403 = rt::Set::default();
    for x404 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u405 = rt::unpack(&x404, 2)?;
    let v_topic = u405[0].clone();
    let v_entry = u405[1].clone();
    if !rt::ge(&rt::index(&v_entry, &V::Int(0))?, &V::Int(2))? { continue; }
    let y403 = v_topic.clone();
    rt::set_put(&mut t403, y403)?;
    }
t403 }), &rt::const_set(rt::k(K + 24), false))?) {
        let _ = rt::method(&v_found, "pop", &[rt::k(K + 48 /* small-talk */).clone(), V::None], &[])?;
    }
    if rt::truthy(&v_inherited) {
        'l407: for x406 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
            let w408 = x406;
            let u408 = rt::unpack(&w408, 2)?;
            v_topic = u408[0].clone();
            v_entry = u408[1].clone();
            if (!rt::eq(&v_topic, &v_inherited) && rt::lt(&rt::index(&v_entry, &V::Int(1))?, &V::Int(2))?) {
                let mut y409 = rt::index(&v_entry, &V::Int(0))?;
                let z409 = V::Int(1);
                rt::isub(&mut y409, &z409)?;
                let w410 = y409;
                rt::set_index(&v_entry, &V::Int(0), w410)?;
            }
        }
        let _ = rt::call(&v_boost.clone(), &[v_inherited.clone(), rt::g(n::G_CARRY)], &[])?;
    }
    v_scores = { let mut d411 = rt::Dict::default();
    for x412 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u413 = rt::unpack(&x412, 2)?;
    let v_topic = u413[0].clone();
    let u414 = rt::unpack(&u413[1], 2)?;
    let v_score = u414[0].clone();
    let v__top = u414[1].clone();
    let (a411, b411) = (v_topic.clone(), v_score.clone());
    rt::dict_put(&mut d411, a411, b411)?;
    }
V::dict(d411) };
    if rt::truthy(&self::_the_weather_is_just_a_season(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::index(&v_line, rt::k(K + 40 /* norm_text */))?)?, rt::k(K + 6 /*   */))?])?) {
        v_entry = rt::get(&v_scores, rt::k(K + 39 /* nature-and-weather */))?;
        if (!rt::is_none(&v_entry) && { let mut r415 = false;
        'g415: for x416 in rt::iter(&rt::method(&v_scores, "items", &[], &[])?)? {
        let u417 = rt::unpack(&x416, 2)?;
        let v_other = u417[0].clone();
        let v_score = u417[1].clone();
        if (!rt::eq_str(&v_other, "nature-and-weather") && rt::ge(&v_score, &V::Int(2))?) { r415 = true; break 'g415; }
        }
r415 }) {
            let w418 = rt::b(B::min, &[v_entry.clone(), V::Int(1)], &[])?;
            rt::set_index(&v_scores, rt::k(K + 39 /* nature-and-weather */), w418)?;
        }
    }
    v_ranked = V::list({ let mut l419: Vec<V> = Vec::new();
    for x420 in rt::iter(&rt::method(&v_scores, "items", &[], &[])?)? {
    let u421 = rt::unpack(&x420, 2)?;
    let v_topic = u421[0].clone();
    let v_score = u421[1].clone();
    if !rt::ge(&v_score, &V::Int(2))? { continue; }
    l419.push(V::tuple(vec![v_topic.clone(), v_score.clone()]));
    }
l419 });
    let _ = rt::method(&v_ranked, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_inherited = v_inherited.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(V::tuple(vec![rt::index(&v_item, &V::Int(1))?, V::Bool(rt::eq(&rt::index(&v_item, &V::Int(0))?, &v_inherited))]))
}) }), ("reverse", V::Bool(true))])?;
    return Ok(v_ranked.clone());
}
static SIG_rank_topics: rt::Sig = rt::Sig { name: "rank_topics", params: &["line", "inherited", "entities", "asks"], positional: 4, vararg: false, kwarg: false };

/// True when this reading asks what to give someone. Public: the answer entry asks too.
pub fn gift_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_norm = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_norm = rt::get(&v_understood, rt::k(K + 11 /* norm */))?;
    if (!rt::isa(&v_norm, &[B::list, B::tuple]) || !rt::truthy(&v_norm)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_gift_ask(&[rt::b(B::set, &[v_norm.clone()], &[])?, rt::b(B::list, &[v_norm.clone()], &[])?])?);
}
static SIG_gift_ask: rt::Sig = rt::Sig { name: "gift_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to give someone.
///
/// A gift word needs one other sign of a gift ("a present for", "an anniversary gift"), and
/// a plain "get" needs a person to give to and then nothing that turns it into another
/// errand: "get her" is a present, "get her to eat", "get her a taxi", "get him tested" and
/// "get him for his cough" are not. What follows the person decides - the end of the line, or
/// "something", a present word, or an occasion ("for christmas", "for her birthday").
pub fn _gift_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_index = V::Undef;
    let mut v_one = V::Undef;
    if rt::meets(&v_words, &rt::g(n::G_GIFT_ALWAYS))? {
        return Ok(V::Bool(true));
    }
    if (rt::meets(&v_words, &rt::g(n::G_GIFT_WORDS))? && (rt::meets(&v_words, &rt::g(n::G_GIFT_ASKING))? || rt::meets(&v_words, &rt::g(n::G_GIVE_VERB))? || rt::meets(&v_words, &rt::g(n::G_GIFT_OCCASION))? || rt::contains(&v_words, rt::k(K + 32 /* for */))?)) {
        return Ok(V::Bool(true));
    }
    if (rt::meets(&v_words, &rt::g(n::G_GIFT_WANTING))? && rt::truthy(&self::_gift_still_to_get(&[v_words.clone(), v_norm.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if !(rt::meets(&v_words, &rt::g(n::G_GIFT_ASKING))? || rt::meets(&v_words, &rt::g(n::G_GIFT_OCCASION))?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_GIFT_OCCASION))? {
        'l423: for x422 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
            let w424 = x422;
            let u424 = rt::unpack(&w424, 2)?;
            v_position = u424[0].clone();
            v_word = u424[1].clone();
            if (rt::contains(&rt::g(n::G_GIVE_TO), &v_word)? && rt::meets(&rt::b(B::set, &[rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(3))?, &V::None)?], &[])?, &rt::g(n::G_GIVE_THINGS))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    'l426: for x425 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w427 = x425;
        let u427 = rt::unpack(&w427, 2)?;
        v_position = u427[0].clone();
        v_word = u427[1].clone();
        if !rt::contains(&rt::g(n::G_GIVE_VERB), &v_word)? {
            continue 'l426;
        }
        v_rest = rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &V::None, &V::None)?;
        if !rt::truthy(&v_rest) {
            continue 'l426;
        }
        v_head = rt::index(&v_rest, &V::Int(0))?;
        if (rt::contains(&rt::g(n::G_GIVE_THING), &v_head)? || rt::contains(&rt::g(n::G_GIFT_WORDS), &v_head)? || rt::contains(&rt::g(n::G_GIFT_OCCASION), &v_head)?) {
            return Ok(V::Bool(true));
        }
        v_tail = v_rest.clone();
        let mut else429 = true;
        'l429: for x428 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_rest, &V::None, &V::Int(2), &V::None)?], &[])?)? {
            let w430 = x428;
            let u430 = rt::unpack(&w430, 2)?;
            v_index = u430[0].clone();
            v_one = u430[1].clone();
            if (rt::contains(&rt::g(n::G_GIVE_TO), &v_one)? || (rt::contains(&rt::g(n::G_GIVE_DETERMINERS), &v_one)? && rt::truthy(&rt::slice(&v_rest, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?) && rt::contains(&rt::g(n::G_GIVE_TO), &rt::index(&v_rest, &rt::add(&v_index, &V::Int(1))?)?)?)) {
                v_tail = if rt::contains(&rt::g(n::G_GIVE_TO), &v_one)? { rt::slice(&v_rest, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)? } else { rt::slice(&v_rest, &rt::add(&v_index, &V::Int(2))?, &V::None, &V::None)? };
                else429 = false;
                break 'l429;
            }
        }
        if else429 {
            continue 'l426;
        }
        if (!rt::truthy(&v_tail) || rt::contains(&rt::g(n::G_GIVE_RELATIVE), &rt::index(&v_tail, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&V::list({ let mut l431: Vec<V> = Vec::new();
        for x432 in rt::iter(&rt::slice(&v_tail, &V::None, &V::Int(3), &V::None)?)? {
        let v_one = x432;
        if !rt::contains(&rt::g(n::G_GIFTS_OR_OCCASIONS), &v_one)? { continue; }
        l431.push(v_one.clone());
        }
l431 })) {
            return Ok(V::Bool(true));
        }
        if (rt::eq_str(&rt::index(&v_tail, &V::Int(0))?, "for") && { let mut r433 = false;
        'g433: for x434 in rt::iter(&rt::slice(&v_tail, &V::Int(1), &V::Int(4), &V::None)?)? {
        let v_one = x434;
        for x435 in rt::iter(&v_one)? {
        let v_ch = x435;
        if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r433 = true; break 'g433; }
        }
        }
r433 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__gift_ask: rt::Sig = rt::Sig { name: "_gift_ask", params: &["words", "norm"], positional: 2, vararg: false, kwarg: false };

/// True when the line says a present is still not got: the person and the thing, no question.
///
/// "i still havent got her anything", "still need to get my mum something", "i havent bought
/// my sister her present yet", "nothing for him yet". The giving verb is the same one a gift
/// question uses, so the shape is the same - a person to give to and then the thing given -
/// and what makes it a gift line rather than an errand is that the thing is still owed: a
/// want word somewhere in the line, and "anything" or "nothing" as the thing.
/// "get her a taxi", "get him tested" and "get the kids to bed" name no thing given.
pub fn _gift_still_to_get(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_index = V::Undef;
    let mut v_one = V::Undef;
    let mut v_tail = V::Undef;
    if (rt::meets(&v_words, &rt::g(n::G_GIVE_TO))? && rt::contains(&v_words, rt::k(K + 32 /* for */))? && rt::meets(&v_words, &rt::const_set(rt::k(K + 78), false))?) {
        return Ok(V::Bool(true));
    }
    'l437: for x436 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w438 = x436;
        let u438 = rt::unpack(&w438, 2)?;
        v_position = u438[0].clone();
        v_word = u438[1].clone();
        if !rt::contains(&rt::g(n::G_GIVE_VERB), &v_word)? {
            continue 'l437;
        }
        v_rest = rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &V::None, &V::None)?;
        let mut else440 = true;
        'l440: for x439 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_rest, &V::None, &V::Int(2), &V::None)?], &[])?)? {
            let w441 = x439;
            let u441 = rt::unpack(&w441, 2)?;
            v_index = u441[0].clone();
            v_one = u441[1].clone();
            if rt::contains(&rt::g(n::G_GIVE_TO), &v_one)? {
                v_tail = rt::slice(&v_rest, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?;
                else440 = false;
                break 'l440;
            }
            if (rt::contains(&rt::g(n::G_GIVE_DETERMINERS), &v_one)? && rt::truthy(&rt::slice(&v_rest, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?) && rt::contains(&rt::g(n::G_GIVE_TO), &rt::index(&v_rest, &rt::add(&v_index, &V::Int(1))?)?)?) {
                v_tail = rt::slice(&v_rest, &rt::add(&v_index, &V::Int(2))?, &V::None, &V::None)?;
                else440 = false;
                break 'l440;
            }
        }
        if else440 {
            continue 'l437;
        }
        if !rt::truthy(&rt::bound(&v_tail, "tail")?) {
            continue 'l437;
        }
        if (rt::contains(&rt::g(n::G_GIVE_THING), &rt::index(&rt::bound(&v_tail, "tail")?, &V::Int(0))?)? || rt::contains(&rt::g(n::G_GIFT_WORDS), &rt::index(&rt::bound(&v_tail, "tail")?, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::bound(&v_tail, "tail")?, rt::k(K + 32 /* for */))? && rt::meets(&v_words, &rt::const_set(rt::k(K + 78), false))?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&V::list({ let mut l442: Vec<V> = Vec::new();
        for x443 in rt::iter(&rt::slice(&rt::bound(&v_tail, "tail")?, &V::None, &V::Int(3), &V::None)?)? {
        let v_one = x443;
        if !rt::contains(&rt::g(n::G_GIFT_OCCASION), &v_one)? { continue; }
        l442.push(v_one.clone());
        }
l442 })) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__gift_still_to_get: rt::Sig = rt::Sig { name: "_gift_still_to_get", params: &["words", "norm"], positional: 2, vararg: false, kwarg: false };

/// The topic this line names with a distinctive word or a phrase, or None.
///
/// Ordinary words alone ("year", "old", "think") do not make a subject: a line built from
/// them is a follow-up on whatever the conversation is already about, so this is what a
/// caller asks before treating the line as a new subject.
pub fn subject_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_entities = a[1].clone();
    let mut v_topic = V::Undef;
    let mut v__score = V::Undef;
    let mut v_top = V::Undef;
    'l445: for x444 in rt::iter(&self::score_topics(&[v_line.clone(), V::None])?)? {
        let w446 = x444;
        let u446 = rt::unpack(&w446, 3)?;
        v_topic = u446[0].clone();
        v__score = u446[1].clone();
        v_top = u446[2].clone();
        if rt::ge(&v_top, &V::Int(2))? {
            return Ok(v_topic.clone());
        }
    }
    return Ok(V::None);
}
static SIG_subject_topic: rt::Sig = rt::Sig { name: "subject_topic", params: &["line", "entities"], positional: 2, vararg: false, kwarg: false };

/// [(word, weight)] for what in the line points at `topic`, strongest first.
///
/// A phrase counts as the phrase (`hot dog`, `work out`) and not as its words, because the
/// phrase is what says which sense a word is being used in: "hot dog" is a food, while `dog`
/// on its own is the animal. Understanding publishes this so a reader can see how much of the
/// sentence backs a topic before it answers from it (`understood["topic_from"]`).
pub fn the_words_that_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_entities = a[2].clone();
    let mut v_norm = V::Undef;
    let mut v_found = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_key = V::Undef;
    let mut v_name = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::isa(&v_topic, &[B::str]) || !rt::truthy(&v_topic)) {
        return Ok(V::list(vec![]));
    }
    v_norm = rt::b(B::list, &[{ let o447 = rt::get(&v_line, rt::k(K + 11 /* norm */))?; if rt::truthy(&o447) { o447 } else { rt::k(K + 7).clone() } }], &[])?;
    let p448_0 = V::list(vec![]);
    let p448_1 = rt::b(B::set, &[], &[])?;
    v_found = p448_0;
    v_covered = p448_1;
    'l450: for x449 in rt::iter(&rt::b(B::range, &[V::Int(2), V::Int(5)], &[])?)? {
        v_size = x449;
        'l452: for x451 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_norm)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x451;
            v_key = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_norm, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?;
            'l454: for x453 in rt::iter(&rt::method(&rt::g(n::G_TABLE), "get", &[v_key.clone(), rt::k(K + 7).clone()], &[])?)? {
                let w455 = x453;
                let u455 = rt::unpack(&w455, 2)?;
                v_name = u455[0].clone();
                v_weight = u455[1].clone();
                if rt::eq(&v_name, &v_topic) {
                    let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_key.clone(), v_weight.clone()])], &[])?;
                    let _ = rt::method(&v_covered, "update", &[rt::slice(&v_norm, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?;
                }
            }
        }
    }
    'l457: for x456 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w458 = x456;
        let u458 = rt::unpack(&w458, 2)?;
        v_position = u458[0].clone();
        v_word = u458[1].clone();
        if rt::contains(&v_covered, &v_word)? {
            continue 'l457;
        }
        'l460: for x459 in rt::iter(&self::_lookup(&[v_word.clone()])?)? {
            let w461 = x459;
            let u461 = rt::unpack(&w461, 2)?;
            v_name = u461[0].clone();
            v_weight = u461[1].clone();
            if rt::eq(&v_name, &v_topic) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_word.clone(), v_weight.clone()])], &[])?;
            }
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&rt::index(&v_item, &V::Int(1))?)?, rt::index(&v_item, &V::Int(0))?]))
}) })])?;
    return Ok(v_found.clone());
}
static SIG_the_words_that_said: rt::Sig = rt::Sig { name: "the_words_that_said", params: &["line", "topic", "entities"], positional: 3, vararg: false, kwarg: false };

/// The topic the line is about (or inherited when it adds nothing), plus its score.
pub fn detect_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_inherited = a[1].clone();
    let mut v_entities = a[2].clone();
    let mut v_asks = a[3].clone();
    let mut v_ranked = V::Undef;
    v_ranked = self::rank_topics(&[v_line.clone(), v_inherited.clone(), v_entities.clone(), v_asks.clone()])?;
    if rt::truthy(&v_ranked) {
        return Ok(rt::index(&v_ranked, &V::Int(0))?);
    }
    return Ok(if rt::truthy(&v_inherited) { V::tuple(vec![v_inherited.clone(), V::Int(0)]) } else { rt::k(K + 79).clone() });
}
static SIG_detect_topic: rt::Sig = rt::Sig { name: "detect_topic", params: &["line", "inherited", "entities", "asks"], positional: 4, vararg: false, kwarg: false };

/// A capitalised word is a name when it is not just an ordinary word in capitals.
///
/// "She's 12." and "It's about the booking system" only start with a capital because they
/// start the sentence: an ordinary word that happens to be written short ("she's", "don't",
/// "it's") is no more a name than "the" is.
pub fn _is_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_lower = V::Undef;
    let mut v_stem = V::Undef;
    v_lower = rt::lower(&v_word)?;
    if (rt::contains(&rt::g(n::G_COMMON_WORDS), &v_lower)? && !rt::eq_str(&v_lower, "i")) {
        return Ok(V::Bool(false));
    }
    v_stem = rt::index(&rt::method(&v_lower, "split", &[rt::k(K + 17 /* ' */).clone()], &[])?, &V::Int(0))?;
    if (!rt::eq(&v_stem, &v_lower) && (rt::contains(&rt::g(crate::understanding::lexicon::n::G_CORE_WORDS), &v_stem)? || (rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 81 /* n */).clone()], &[])?) && rt::contains(&rt::g(crate::understanding::lexicon::n::G_CORE_WORDS), &rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?)?))) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_lower)? || rt::eq_str(&v_lower, "i"))));
}
static SIG__is_name: rt::Sig = rt::Sig { name: "_is_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Runs of capitalised words that read as names: the people and things a line mentions.
///
/// A name can carry an ordinary word written with a capital: "Eiffel Tower" and "Niagara
/// Falls" are one name, and the knowledge base knows the whole phrase. Only the run that
/// starts with the name is kept, so an article in front of it ("the Eiffel Tower") and a
/// sentence after it ("the Eiffel Tower is tall") do not become part of the name.
pub fn _capitalised(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_runs = V::Undef;
    let mut v_current = V::Undef;
    let mut v_token = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_names = V::Undef;
    let mut v_run = V::Undef;
    let mut v_start = V::Undef;
    let mut v_part = V::Undef;
    let mut v_word = V::Undef;
    let p462_0 = V::list(vec![]);
    let p462_1 = V::list(vec![]);
    v_runs = p462_0;
    v_current = p462_1;
    'l464: for x463 in rt::iter(&rt::split(&v_text)?)? {
        v_token = x463;
        v_bare = rt::method(&v_token, "strip", &[rt::k(K + 82 /* .,!?;:\"'()[] */).clone()], &[])?;
        if (rt::truthy(&rt::method(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&rt::method(&rt::method(&rt::method(&v_bare, "replace", &[rt::k(K + 83 /* - */).clone(), rt::k(K + 16 /*  */).clone()], &[])?, "replace", &[rt::k(K + 17 /* ' */).clone(), rt::k(K + 16 /*  */).clone()], &[])?, "isalpha", &[], &[])?)) {
            let _ = rt::method(&v_current, "append", &[v_bare.clone()], &[])?;
        } else {
            if rt::truthy(&v_current) {
                let _ = rt::method(&v_runs, "append", &[v_current.clone()], &[])?;
                v_current = V::list(vec![]);
            }
        }
    }
    if rt::truthy(&v_current) {
        let _ = rt::method(&v_runs, "append", &[v_current.clone()], &[])?;
    }
    v_names = V::list(vec![]);
    'l466: for x465 in rt::iter(&v_runs)? {
        v_run = x465;
        if rt::eq(&V::int(rt::len(&v_run)?), &V::Int(1)) {
            if rt::truthy(&self::_is_name(&[rt::index(&v_run, &V::Int(0))?])?) {
                let _ = rt::method(&v_names, "append", &[rt::index(&v_run, &V::Int(0))?], &[])?;
            }
            continue 'l466;
        }
        if (rt::contains(&rt::g(n::G_ARTICLES), &rt::lower(&rt::index(&v_run, &V::Int(0))?)?)? || rt::contains(&rt::g(n::G_LEADING), &rt::lower(&rt::index(&v_run, &V::Int(0))?)?)?) {
            v_run = rt::slice(&v_run, &V::Int(1), &V::None, &V::None)?;
        }
        if !rt::truthy(&v_run) {
            continue 'l466;
        }
        v_start = 'n467: {         for x468 in rt::iter(&rt::b(B::enumerate, &[v_run.clone()], &[])?)? {
        let u469 = rt::unpack(&x468, 2)?;
        let v_at = u469[0].clone();
        let v_word = u469[1].clone();
        if !(rt::truthy(&self::_is_name(&[v_word.clone()])?) || rt::contains(&rt::g(n::G_PLACES), &rt::lower(&v_word)?)?) { continue; }
        break 'n467 v_at.clone();
        }
V::None };
        if rt::is_none(&v_start) {
            continue 'l466;
        }
        v_part = V::list(vec![]);
        'l471: for x470 in rt::iter(&rt::slice(&v_run, &v_start, &V::None, &V::None)?)? {
            v_word = x470;
            if rt::contains(&rt::g(n::G_NAME_BREAKS), &rt::lower(&v_word)?)? {
                break 'l471;
            }
            let _ = rt::method(&v_part, "append", &[v_word.clone()], &[])?;
        }
        if rt::truthy(&v_part) {
            let _ = rt::method(&v_names, "append", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_part.clone()], &[])?], &[])?;
        }
    }
    return Ok(v_names.clone());
}
static SIG__capitalised: rt::Sig = rt::Sig { name: "_capitalised", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The things the line names: people, places, titles and everyday objects.
pub fn detect_entities(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_entities = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_add = V::Undef;
    let mut v_match = V::Undef;
    let mut v_person = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    let mut v_run = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_verdicts = V::Undef;
    let mut v_index = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_thing = V::Undef;
    v_text = if rt::is_none(&v_text) { rt::index(&v_line, rt::k(K + 46 /* text */))? } else { v_text.clone() };
    if rt::truthy(&crate::understanding::kinds::small_talk_only(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?) {
        return Ok(V::list(vec![]));
    }
    let p472_0 = V::list(vec![]);
    let p472_1 = rt::b(B::set, &[], &[])?;
    v_entities = p472_0;
    v_seen = p472_1;
    v_add = { static SIG: rt::Sig = rt::Sig { name: "add", params: &["name", "kind", "at"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![V::Undef, V::Undef, V::None]; let v_entities = v_entities.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_at = a[2].clone();
    let mut v_key = V::Undef;
    v_key = rt::lower(&v_name)?;
    if (rt::truthy(&v_key) && !rt::contains(&v_seen, &v_key)? && rt::gt(&V::int(rt::len(&v_key)?), &V::Int(1))?) {
        let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
        let _ = rt::method(&v_entities, "append", &[{ let mut d473 = rt::Dict::default();
rt::dict_put(&mut d473, rt::k(K + 46 /* text */).clone(), rt::strip(&v_name)?)?;
rt::dict_put(&mut d473, rt::k(K + 53 /* type */).clone(), v_kind.clone())?;
rt::dict_put(&mut d473, rt::k(K + 84 /* at */).clone(), if rt::is_none(&v_at) { self::_position(&[v_line.clone(), v_key.clone()])? } else { v_at.clone() })?;
V::dict(d473) }], &[])?;
    }
    Ok(V::None)
}) };
    'l475: for x474 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 85 /* \\*([^*]{2,60})\\*|\\\"([^\\\"]{2,60})\\\" */).clone(), v_text.clone()], &[])?)? {
        v_match = x474;
        let _ = rt::call(&v_add.clone(), &[{ let o476 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o476) { o476 } else { rt::method(&v_match, "group", &[V::Int(2)], &[])? } }, rt::k(K + 86 /* title */).clone()], &[])?;
    }
    'l478: for x477 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 87 /* \\bmy ([a-z]+(?:\\s+[a-z]+)?) */).clone(), rt::index(&v_line, rt::k(K + 88 /* clean */))?], &[])?)? {
        v_person = x477;
        v_word = rt::index(&rt::split(&rt::method(&v_person, "group", &[V::Int(1)], &[])?)?, &V::Int(0))?;
        if rt::contains(&rt::g(n::G_RELATIONS), &v_word)? {
            let _ = rt::call(&v_add.clone(), &[rt::add(rt::k(K + 89 /* my  */), &v_word)?, rt::k(K + 52 /* person */).clone()], &[])?;
            let _ = rt::method(&v_seen, "add", &[v_word.clone()], &[])?;
        }
    }
    'l480: for x479 in rt::iter(&self::_ages_of_a_child(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?)? {
        v_at = x479;
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(3))?, &V::int(rt::len(&rt::index(&v_line, rt::k(K + 11 /* norm */))?)?))? { rt::index(&rt::index(&v_line, rt::k(K + 11 /* norm */))?, &rt::add(&v_at, &V::Int(3))?)? } else { rt::k(K + 16 /*  */).clone() };
        if !rt::contains(&rt::g(n::G_THE_PERSONS_OWN), &rt::index(&rt::index(&v_line, rt::k(K + 11 /* norm */))?, &rt::sub(&v_at, &V::Int(1))?)?)? {
            continue 'l480;
        }
        if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_AGE_OF_A_CHILD_WORDS), &v_after)? && (rt::contains(&rt::g(n::G_PETS), &v_after)? || rt::truthy(&self::_thing(&[v_after.clone()])?))) {
            continue 'l480;
        }
        let _ = rt::call(&v_add.clone(), &[rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&rt::index(&v_line, rt::k(K + 11 /* norm */))?, &rt::sub(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(3))?, &V::None)?], &[])?, rt::k(K + 52 /* person */).clone()], &[("at", rt::sub(&v_at, &V::Int(1))?)])?;
    }
    'l482: for x481 in rt::iter(&self::_capitalised(&[v_text.clone()])?)? {
        v_run = x481;
        if rt::contains(rt::k(K + 90), &rt::lower(&v_run)?)? {
            continue 'l482;
        }
        v_first_word = rt::index(&rt::split(&rt::lower(&v_run)?)?, &V::Int(0))?;
        v_kind = if (rt::contains(&rt::g(n::G_PLACES), &rt::lower(&v_run)?)? || rt::contains(&rt::g(n::G_PLACES), &v_first_word)?) { rt::k(K + 67 /* place */).clone() } else { rt::k(K + 91 /* name */).clone() };
        if (rt::eq_str(&v_kind, "name") && rt::truthy(&self::_said_as_a_place(&[v_run.clone(), rt::index(&v_line, rt::k(K + 11 /* norm */))?])?)) {
            v_kind = rt::k(K + 67 /* place */).clone();
        }
        let _ = rt::call(&v_add.clone(), &[v_run.clone(), v_kind.clone()], &[])?;
    }
    v_verdicts = self::_bad_verdict_positions(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?])?;
    'l484: for x483 in rt::iter(&rt::b(B::enumerate, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?)? {
        let w485 = x483;
        let u485 = rt::unpack(&w485, 2)?;
        v_index = u485[0].clone();
        v_word = u485[1].clone();
        if rt::contains(&v_verdicts, &v_index)? {
            continue 'l484;
        }
        v_asked = self::_asked_as_a_country(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_index.clone()])?;
        if (rt::contains(&rt::g(n::G_PLACES), &v_word)? && rt::truthy(&self::_names_a_person(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_index.clone()])?)) {
            continue 'l484;
        }
        if (rt::contains(&rt::g(n::G_PLACES), &v_word)? && (rt::truthy(&self::_names_a_place(&[v_word.clone(), v_text.clone(), v_asked.clone()])?) || rt::truthy(&self::_placed_by_a_word(&[rt::index(&v_line, rt::k(K + 11 /* norm */))?, v_index.clone()])?))) {
            let _ = rt::call(&v_add.clone(), &[v_word.clone(), rt::k(K + 67 /* place */).clone()], &[])?;
            continue 'l484;
        }
        if rt::contains(&rt::g(n::G_RELATIONS), &v_word)? {
            if (rt::truthy(&v_index) && !rt::contains(&rt::split(&rt::index(&v_line, rt::k(K + 88 /* clean */))?)?, &v_word)? && rt::contains(&rt::g(n::G_OWNERS), &rt::index(&rt::index(&v_line, rt::k(K + 11 /* norm */))?, &rt::sub(&v_index, &V::Int(1))?)?)?) {
                let _ = rt::call(&v_add.clone(), &[rt::add(&rt::add(&rt::index(&rt::index(&v_line, rt::k(K + 11 /* norm */))?, &rt::sub(&v_index, &V::Int(1))?)?, rt::k(K + 6 /*   */))?, &v_word)?, rt::k(K + 52 /* person */).clone()], &[("at", rt::sub(&v_index, &V::Int(1))?)])?;
                let _ = rt::method(&v_seen, "add", &[v_word.clone()], &[])?;
                continue 'l484;
            }
            let _ = rt::call(&v_add.clone(), &[v_word.clone(), rt::k(K + 52 /* person */).clone()], &[])?;
            continue 'l484;
        }
        v_thing = self::_thing(&[v_word.clone()])?;
        if rt::truthy(&v_thing) {
            let _ = rt::call(&v_add.clone(), &[v_thing.clone(), rt::k(K + 92 /* thing */).clone()], &[])?;
        }
    }
    let _ = rt::method(&v_entities, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["entity"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_entity = a[0].clone();
    Ok(rt::index(&v_entity, rt::k(K + 84 /* at */))?)
}) })])?;
    return Ok(v_entities.clone());
}
static SIG_detect_entities: rt::Sig = rt::Sig { name: "detect_entities", params: &["line", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the line puts the name where a place goes ("in Ljubljana", "to Osaka").
pub fn _said_as_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_run = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_first = rt::method(&rt::lower(&rt::index(&rt::split(&v_run)?, &V::Int(0))?)?, "strip", &[rt::k(K + 82 /* .,!?;:\"'()[] */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_NOT_PLACES), &v_first)? {
        return Ok(V::Bool(false));
    }
    'l487: for x486 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w488 = x486;
        let u488 = rt::unpack(&w488, 2)?;
        v_index = u488[0].clone();
        v_word = u488[1].clone();
        if !rt::eq(&v_word, &v_first) {
            continue 'l487;
        }
        if rt::truthy(&self::_places_a_name(&[v_norm.clone(), v_index.clone()])?) {
            return Ok(V::Bool(true));
        }
        if (rt::ge(&v_index, &V::Int(2))? && rt::contains(&rt::g(n::G_PLACE_THING), &rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)?)? && rt::contains(&rt::g(n::G_PLACE_WORDS), &rt::index(&v_norm, &rt::sub(&v_index, &V::Int(2))?)?)?) {
            if (rt::eq_str(&rt::index(&v_norm, &rt::sub(&v_index, &V::Int(2))?)?, "at") && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_WORK_WORDS))?) {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG__said_as_a_place: rt::Sig = rt::Sig { name: "_said_as_a_place", params: &["run", "norm"], positional: 2, vararg: false, kwarg: false };

/// True when the word sits right after a place word ("in rome"), not after an article.
pub fn _placed_by_a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    return Ok(self::_places_a_name(&[v_norm.clone(), v_index.clone()])?);
}
static SIG__placed_by_a_word: rt::Sig = rt::Sig { name: "_placed_by_a_word", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// Does the line carry a word that is about going somewhere ("flights", "visit", "trip")?
pub fn _has_travel_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_TRAVEL_CUES))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r489 = false;
    'g489: for x490 in rt::iter(&v_words)? {
    let v_word = x490;
    if !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 12 /* s */).clone()], &[])?) { continue; }
    if rt::contains(&rt::g(n::G_TRAVEL_CUES), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)? { r489 = true; break 'g489; }
    }
r489 }));
}
static SIG__has_travel_word: rt::Sig = rt::Sig { name: "_has_travel_word", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Does the word at index sit where a place goes, so the word before it places the line?
///
/// "in rome", "at the airport in Lisbon" place a line on their own. "to" does not: it points
/// at a person just as often ("i said to Sarah"), so it needs a travel word in the line.
/// "at" with a work word around it names a workplace ("she works at Google"), not a place.
pub fn _places_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_before = V::Undef;
    if (rt::lt(&v_index, &V::Int(1))? || rt::ge(&v_index, &V::int(rt::len(&v_norm)?))?) {
        return Ok(V::Bool(false));
    }
    v_before = rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)?;
    if rt::contains(&rt::g(n::G_PLACE_WORDS_WITH_CUE), &v_before)? {
        return Ok(self::_has_travel_word(&[v_norm.clone()])?);
    }
    if !rt::contains(&rt::g(n::G_PLACE_WORDS), &v_before)? {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&v_before, "at") && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_WORK_WORDS))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__places_a_name: rt::Sig = rt::Sig { name: "_places_a_name", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// Is this a place the sentence has said is the country, though the word is also a thing?
///
/// The entity is typed by the place rules - a capital letter, a place word in front, a word only
/// a country takes, "in europe" after it - so a place whose last word is also an everyday thing
/// is the country here, and the everyday thing is not what the line is about.
pub fn _a_country_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entity = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::isa(&v_entity, &[B::dict]) || !rt::eq_str(&rt::get(&v_entity, rt::k(K + 53 /* type */))?, "place")) {
        return Ok(V::Bool(false));
    }
    v_text = { let o491 = rt::get(&v_entity, rt::k(K + 46 /* text */))?; if rt::truthy(&o491) { o491 } else { rt::k(K + 16 /*  */).clone() } };
    v_words = rt::split(&rt::lower(&v_text)?)?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_PLACE_HOMOGRAPHS), &rt::index(&v_words, &V::Int(-1))?)?)));
}
static SIG__a_country_named: rt::Sig = rt::Sig { name: "_a_country_named", params: &["entity"], positional: 1, vararg: false, kwarg: false };

/// Is the word at index said to be somewhere, the way a country is? "is turkey in europe",
/// "is china in asia", "china is bigger than india". A place named after it with "in" between
/// ("turkey in europe") or a comparison with another place says the word is the country, not
/// the bird or the cup: nothing is said to be "in europe" except a place.
pub fn _set_in_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_near = V::Undef;
    let mut v_between = V::Undef;
    if (rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "in") && rt::contains(&rt::g(n::G_PLACES), &rt::index(&v_norm, &rt::add(&v_index, &V::Int(2))?)?)? && !rt::contains(&rt::g(n::G_PLACE_HOMOGRAPHS), &rt::index(&v_norm, &rt::add(&v_index, &V::Int(2))?)?)?) {
        return Ok(V::Bool(true));
    }
    'l493: for x492 in rt::iter(&rt::b(B::range, &[rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(3))?], &[])?, rt::b(B::min, &[V::int(rt::len(&v_norm)?), rt::add(&v_index, &V::Int(4))?], &[])?], &[])?)? {
        v_near = x492;
        if (!rt::eq(&v_near, &v_index) && rt::contains(&rt::g(n::G_PLACES), &rt::index(&v_norm, &v_near)?)? && !rt::contains(&rt::g(n::G_PLACE_HOMOGRAPHS), &rt::index(&v_norm, &v_near)?)?) {
            v_between = rt::slice(&v_norm, &rt::b(B::min, &[v_index.clone(), v_near.clone()], &[])?, &rt::b(B::max, &[v_index.clone(), v_near.clone()], &[])?, &V::None)?;
            if { let mut r494 = false;
            'g494: for x495 in rt::iter(&v_between)? {
            let v_word = x495;
            if rt::contains(&rt::g(n::G_COMPARE_WORDS), &v_word)? { r494 = true; break 'g494; }
            }
r494 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__set_in_a_place: rt::Sig = rt::Sig { name: "_set_in_a_place", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// Is the line about the country, not about the thing the country is also called?
///
/// "is turkey hot in june" and "how safe is turkey" ask about the country; "the turkey is
/// still frozen" does not, and the words only a country takes ("weather", "visa", "currency")
/// are how it is asked without a capital letter.
pub fn _asked_as_a_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_near = V::Undef;
    let mut v_between = V::Undef;
    if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G_ARTICLES), &rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)?)?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_COUNTRY_CUES))? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_set_in_a_place(&[v_norm.clone(), v_index.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l497: for x496 in rt::iter(&rt::b(B::range, &[rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, rt::b(B::min, &[V::int(rt::len(&v_norm)?), rt::add(&v_index, &V::Int(3))?], &[])?], &[])?)? {
        v_near = x496;
        if (!rt::eq(&v_near, &v_index) && rt::contains(&rt::g(n::G_PLACES), &rt::index(&v_norm, &v_near)?)? && !rt::contains(&rt::g(n::G_PLACE_HOMOGRAPHS), &rt::index(&v_norm, &v_near)?)?) {
            v_between = rt::slice(&v_norm, &rt::b(B::min, &[v_index.clone(), v_near.clone()], &[])?, &rt::b(B::max, &[v_index.clone(), v_near.clone()], &[])?, &V::None)?;
            if { let mut r498 = false;
            'g498: for x499 in rt::iter(&v_between)? {
            let v_word = x499;
            if rt::contains(&rt::g(n::G_COMPARE_WORDS), &v_word)? { r498 = true; break 'g498; }
            }
r498 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asked_as_a_country: rt::Sig = rt::Sig { name: "_asked_as_a_country", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// Is the word at index somebody's name in this line, though the vocabulary knows it as a
/// place?
pub fn _names_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_before = V::Undef;
    v_before = if rt::truthy(&v_index) { rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 16 /*  */).clone() };
    if (rt::contains(&rt::g(n::G_PERSON_WORDS), &v_before)? || rt::contains(&rt::g(n::G_NAME_FRAMES), &v_before)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::lt(&rt::add(&v_index, &V::Int(3))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "is") && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(2))?)?, "my") && rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::index(&v_norm, &rt::add(&v_index, &V::Int(3))?)?)?)));
}
static SIG__names_a_person: rt::Sig = rt::Sig { name: "_names_a_person", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// The place words this line uses as somebody's name, in the order said.
///
/// "my mate paris is visiting" is a friend, not the city: the knowledge base must not read the
/// word as the place the line is about. Kept as its own list so the memory lane can still see
/// the name, and every domain gets the same answer to "is this a place here".
pub fn person_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_norm = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_names = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_norm = rt::index(&v_line, rt::k(K + 11 /* norm */))?;
    let p500_0 = rt::b(B::set, &[], &[])?;
    let p500_1 = V::list(vec![]);
    v_seen = p500_0;
    v_names = p500_1;
    'l502: for x501 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w503 = x501;
        let u503 = rt::unpack(&w503, 2)?;
        v_index = u503[0].clone();
        v_word = u503[1].clone();
        if (rt::contains(&rt::g(n::G_PLACES), &v_word)? && !rt::contains(&v_seen, &v_word)? && rt::truthy(&self::_names_a_person(&[v_norm.clone(), v_index.clone()])?)) {
            let _ = rt::method(&v_seen, "add", &[v_word.clone()], &[])?;
            let _ = rt::method(&v_names, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_names.clone());
}
static SIG_person_names: rt::Sig = rt::Sig { name: "person_names", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Some place names are also ordinary words ("bath", "reading", "turkey"): those only name
/// a place when the line writes them as one, or asks about the country.
pub fn _names_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_asked = a[2].clone();
    if !rt::contains(&rt::g(n::G_PLACE_HOMOGRAPHS), &v_word)? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_asked) && rt::contains(&rt::g(n::G_COUNTRY_HOMOGRAPHS), &v_word)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::rem(rt::k(K + 96 /* \\b%s\\b */), &rt::method(&v_word, "capitalize", &[], &[])?)?, v_text.clone()], &[])?)));
}
static SIG__names_a_place: rt::Sig = rt::Sig { name: "_names_a_place", params: &["word", "text", "asked"], positional: 3, vararg: false, kwarg: false };

/// Where in the line the first mention appears, so entities read in the order said.
pub fn _position(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_first = rt::index(&rt::split(&v_name)?, &V::Int(0))?;
    'l505: for x504 in rt::iter(&rt::b(B::enumerate, &[rt::index(&v_line, rt::k(K + 11 /* norm */))?], &[])?)? {
        let w506 = x504;
        let u506 = rt::unpack(&w506, 2)?;
        v_index = u506[0].clone();
        v_word = u506[1].clone();
        if (rt::eq(&v_word, &v_first) || rt::truthy(&rt::method(&v_word, "startswith", &[v_first.clone()], &[])?)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::int(rt::len(&rt::index(&v_line, rt::k(K + 11 /* norm */))?)?));
}
static SIG__position: rt::Sig = rt::Sig { name: "_position", params: &["line", "name"], positional: 2, vararg: false, kwarg: false };

/// The everyday thing a word names, singular, or None.
///
/// A short word is looked up before it is turned away. The length check below is there for the
/// plural endings - "as" is not "a" and "is" is not "i" - but it was also throwing away every
/// three-letter thing `THINGS` holds, so "egg", "pot", "pan", "tap", "cup", "car", "job" and
/// fifty-odd more named nothing at all. A line with no thing of its own ("how long do i boil an
/// egg") is then read as a follow-up on whatever came before it, and the mince from the turn
/// ago answered the question about eggs.
pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_candidate = V::Undef;
    if rt::contains(&rt::g(n::G_THINGS), &v_word)? {
        return Ok(v_word.clone());
    }
    if rt::le(&V::int(rt::len(&v_word)?), &V::Int(3))? {
        return Ok(V::None);
    }
    'l508: for x507 in rt::iter(&V::tuple(vec![rt::method(&v_word, "rstrip", &[rt::k(K + 12 /* s */).clone()], &[])?, if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 97 /* es */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? } else { V::None }, if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 98 /* ies */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)? } else { V::None }]))? {
        v_candidate = x507;
        if (rt::truthy(&v_candidate) && rt::contains(&rt::g(n::G_THINGS), &v_candidate)?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The values the normalised line still says, so a digit read as a word can be dropped.
///
/// "4 the kids" reads as "for the kids": the line has no four in it any more, so listing one
/// would have a module do arithmetic on a number the person never said.
pub fn _spoken_numbers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_values = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    let mut v_digits = V::Undef;
    v_values = rt::b(B::set, &[], &[])?;
    'l510: for x509 in rt::iter(&v_norm)? {
        v_word = x509;
        v_value = rt::get(&rt::g(n::G_WORD_NUMBERS), &v_word)?;
        if !rt::is_none(&v_value) {
            let _ = rt::method(&v_values, "add", &[v_value.clone()], &[])?;
            continue 'l510;
        }
        v_digits = rt::method(&rt::g(n::G_WORD_DIGITS), "match", &[v_word.clone()], &[])?;
        if rt::truthy(&v_digits) {
            let r511: Result<(), rt::Exc> = 't511: {
                v_value = rt::tr!('t511, rt::b(B::float, &[rt::tr!('t511, rt::method(&rt::tr!('t511, rt::method(&v_digits, "group", &[V::Int(0)], &[])), "replace", &[rt::k(K + 29 /* , */).clone(), rt::k(K + 30 /* . */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e511) = r511 {
                if e511.is(&[rt::Kind::ValueError]) {
                    continue 'l510;
                } else
                {
                return Err(e511);
                }
            }
            let _ = rt::method(&v_values, "add", &[if rt::truthy(&rt::method(&v_value, "is_integer", &[], &[])?) { rt::b(B::int, &[v_value.clone()], &[])? } else { v_value.clone() }], &[])?;
        }
    }
    return Ok(v_values.clone());
}
static SIG__spoken_numbers: rt::Sig = rt::Sig { name: "_spoken_numbers", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// A count with a half after it: "one and a half kilos" is 1.5, not a half.
///
/// Read as two numbers it is worse than as none at all - a recipe told "half a kilo" of
/// potatoes it was told one and a half kilos of. So the "and a half" is folded into the count in
/// front of it, and the words it used are returned so the half is not counted twice.
pub fn _mixed_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_value = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_step = V::Undef;
    let mut v_fraction = V::Undef;
    v_words = rt::b(B::tuple, &[rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(4))?, &V::None)?], &[])?;
    if (!rt::truthy(&v_words) || !rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "and")) {
        return Ok(V::tuple(vec![v_value.clone(), rt::k(K + 7).clone()]));
    }
    v_step = if rt::contains(rt::k(K + 100), &rt::slice(&v_words, &V::Int(1), &V::Int(2), &V::None)?)? { V::Int(2) } else { V::Int(1) };
    v_fraction = if rt::gt(&V::int(rt::len(&v_words)?), &v_step)? { rt::index(&v_words, &v_step)? } else { V::None };
    if !rt::contains(rt::k(K + 101), &v_fraction)? {
        return Ok(V::tuple(vec![v_value.clone(), rt::k(K + 7).clone()]));
    }
    return Ok(V::tuple(vec![rt::add(&v_value, &if rt::eq_str(&v_fraction, "half") { V::Float(0.5) } else { V::Float(0.25) })?, rt::b(B::tuple, &[rt::b(B::range, &[rt::add(&v_position, &V::Int(1))?, rt::add(&rt::add(&rt::add(&v_position, &V::Int(1))?, &v_step)?, &V::Int(1))?], &[])?], &[])?]));
}
static SIG__mixed_number: rt::Sig = rt::Sig { name: "_mixed_number", params: &["norm", "position", "value"], positional: 3, vararg: false, kwarg: false };

/// The figure as it is said back, with the unit only when the word is a unit.
///
/// The unit group of NUMBER_RE takes any word at all, which the unit table then reads: most
/// words are not units and are dropped there, but the text kept them, so a figure said with a
/// reason or a preposition was stored as "75 because", "34 and", "2000 on", "5 for". The text is
/// what a reply says back ("You said 75 because."), and it is also what a later value is read
/// out of, so the word that follows belongs in it only when it is a measure of the figure.
pub fn _the_figure_and_its_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_digits = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_raw = a[2].clone();
    let mut v_gap = V::Undef;
    if !rt::truthy(&v_unit) {
        return Ok(v_digits.clone());
    }
    if rt::eq_str(&v_unit, "%") {
        return Ok(rt::add(&v_digits, rt::k(K + 103 /* % */))?);
    }
    if (rt::contains(&rt::g(n::G_UNIT_WORDS), &v_unit)? || rt::contains(&rt::g(n::G_CLIPPED_UNIT_WORDS), &v_unit)? || rt::contains(&rt::g(n::G_FIGURE_SIZE_WORDS), &v_unit)?) {
        v_gap = if rt::truthy(&rt::method(&rt::slice(&rt::str(&v_raw), &V::int(rt::len(&v_digits)?), &rt::add(&V::int(rt::len(&v_digits)?), &V::Int(1))?, &V::None)?, "isspace", &[], &[])?) { rt::k(K + 6 /*   */).clone() } else { rt::k(K + 16 /*  */).clone() };
        return Ok(rt::add(&rt::add(&v_digits, &v_gap)?, &v_unit)?);
    }
    return Ok(v_digits.clone());
}
static SIG__the_figure_and_its_unit: rt::Sig = rt::Sig { name: "_the_figure_and_its_unit", params: &["digits", "unit", "raw"], positional: 3, vararg: false, kwarg: false };

/// Numbers in the line with their unit, so a module can use "2kg" or "20 minutes".
pub fn detect_numbers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_merged = V::Undef;
    let mut v_norm = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    let mut v_canonical = V::Undef;
    let mut v_clipped = V::Undef;
    let mut v_key = V::Undef;
    let mut v_position = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_step = V::Undef;
    let mut v_after_word = V::Undef;
    let p512_0 = V::list(vec![]);
    let p512_1 = rt::b(B::set, &[], &[])?;
    let p512_2 = V::list(vec![]);
    let p512_3 = rt::b(B::set, &[], &[])?;
    v_out = p512_0;
    v_seen = p512_1;
    v_typed = p512_2;
    v_merged = p512_3;
    v_norm = rt::index(&v_line, rt::k(K + 11 /* norm */))?;
    v_spoken = self::_spoken_numbers(&[v_norm.clone()])?;
    'l514: for x513 in rt::iter(&rt::method(&rt::g(n::G_NUMBER_RE), "finditer", &[rt::index(&v_line, rt::k(K + 88 /* clean */))?], &[])?)? {
        v_match = x513;
        v_raw = rt::strip(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
        let p515_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        let p515_1 = rt::lower(&{ let o516 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o516) { o516 } else { rt::k(K + 16 /*  */).clone() } })?;
        v_digits = p515_0;
        v_unit = p515_1;
        let r517: Result<(), rt::Exc> = 't517: {
            v_value = rt::tr!('t517, rt::b(B::float, &[rt::tr!('t517, rt::method(&v_digits, "replace", &[rt::k(K + 29 /* , */).clone(), rt::k(K + 30 /* . */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e517) = r517 {
            if e517.is(&[rt::Kind::ValueError]) {
                continue 'l514;
            } else
            {
            return Err(e517);
            }
        }
        if rt::truthy(&rt::method(&v_value, "is_integer", &[], &[])?) {
            v_value = rt::b(B::int, &[v_value.clone()], &[])?;
        }
        if !rt::contains(&v_spoken, &v_value)? {
            continue 'l514;
        }
        if (rt::contains(&rt::g(n::G_MIXED_JOINERS), &v_unit)? && rt::truthy(&rt::method(&rt::g(n::G_MIXED_FRACTION), "match", &[rt::index(&v_line, rt::k(K + 88 /* clean */))?, rt::method(&v_match, "end", &[], &[])?], &[])?)) {
            continue 'l514;
        }
        v_canonical = { let o518 = rt::get(&rt::g(n::G_UNIT_WORDS), &v_unit)?; if rt::truthy(&o518) { o518 } else { rt::get(&rt::g(n::G_UNIT_WORDS), &rt::method(&v_unit, "rstrip", &[rt::k(K + 12 /* s */).clone()], &[])?)? } };
        if rt::is_none(&v_canonical) {
            v_canonical = rt::get(&rt::g(n::G_CLIPPED_UNIT_WORDS), &v_unit)?;
        }
        if (rt::is_none(&v_canonical) && !rt::truthy(&v_unit)) {
            v_clipped = rt::method(&rt::g(n::G_CLIPPED_AFTER_A_SLASH), "match", &[rt::index(&v_line, rt::k(K + 88 /* clean */))?, rt::method(&v_match, "end", &[], &[])?], &[])?;
            if rt::truthy(&v_clipped) {
                v_canonical = rt::method(&rt::g(n::G_CLIPPED_UNIT_WORDS), "get", &[rt::lower(&rt::strip(&rt::method(&v_clipped, "group", &[V::Int(0)], &[])?)?)?, rt::k(K + 104 /* years */).clone()], &[])?;
            }
        }
        let _ = rt::method(&v_typed, "append", &[V::tuple(vec![rt::method(&rt::slice(&rt::index(&v_line, rt::k(K + 88 /* clean */))?, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "count", &[rt::k(K + 6 /*   */).clone()], &[])?, v_value.clone()])], &[])?;
        v_key = V::tuple(vec![v_value.clone(), v_canonical.clone()]);
        if !rt::contains(&v_seen, &v_key)? {
            let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
            let _ = rt::method(&v_out, "append", &[{ let mut d519 = rt::Dict::default();
rt::dict_put(&mut d519, rt::k(K + 105 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d519, rt::k(K + 76 /* unit */).clone(), v_canonical.clone())?;
rt::dict_put(&mut d519, rt::k(K + 46 /* text */).clone(), self::_the_figure_and_its_unit(&[v_digits.clone(), v_unit.clone(), v_raw.clone()])?)?;
V::dict(d519) }], &[])?;
        }
    }
    'l521: for x520 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w522 = x520;
        let u522 = rt::unpack(&w522, 2)?;
        v_position = u522[0].clone();
        v_word = u522[1].clone();
        if rt::contains(rt::k(K + 106), &v_word)? {
            if (rt::lt(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_A_PORTION_UNITS), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)?) {
                v_before = if rt::truthy(&v_position) { rt::index(&v_norm, &rt::sub(&v_position, &V::Int(1))?)? } else { rt::k(K + 16 /*  */).clone() };
                v_after = if rt::lt(&rt::add(&v_position, &V::Int(2))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_position, &V::Int(2))?)? } else { rt::k(K + 16 /*  */).clone() };
                v_unit = rt::get(&rt::g(n::G_UNIT_WORDS), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)?;
                if (rt::contains(&rt::g(n::G_A_PORTION_NEEDS_OF), &rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?)? && !rt::eq_str(&v_after, "of")) {
                    continue 'l521;
                }
                v_key = V::tuple(vec![V::Int(1), v_unit.clone()]);
                if (!rt::contains(&rt::g(n::G_OWNS_THE_UNIT), &v_before)? && rt::truthy(&v_unit) && !rt::contains(&v_seen, &v_key)?) {
                    let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
                    let _ = rt::method(&v_out, "append", &[{ let mut d523 = rt::Dict::default();
rt::dict_put(&mut d523, rt::k(K + 105 /* value */).clone(), V::Int(1))?;
rt::dict_put(&mut d523, rt::k(K + 76 /* unit */).clone(), v_unit.clone())?;
rt::dict_put(&mut d523, rt::k(K + 46 /* text */).clone(), rt::rem(rt::k(K + 107 /* %s %s */), &V::tuple(vec![v_word.clone(), rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)?]))?)?;
V::dict(d523) }], &[])?;
                }
            }
            continue 'l521;
        }
        v_value = rt::get(&rt::g(n::G_WORD_NUMBERS), &v_word)?;
        if (rt::is_none(&v_value) || rt::truthy(&self::_counts_as_number(&[v_norm.clone(), v_position.clone()])?)) {
            continue 'l521;
        }
        if rt::contains(&v_merged, &v_position)? {
            continue 'l521;
        }
        if { let mut r524 = false;
        'g524: for x525 in rt::iter(&v_typed)? {
        let u526 = rt::unpack(&x525, 2)?;
        let v_at = u526[0].clone();
        let v_got = u526[1].clone();
        if (rt::eq(&v_got, &v_value) && rt::le(&rt::b(B::abs, &[rt::sub(&v_at, &v_position)?], &[])?, &V::Int(1))?) { r524 = true; break 'g524; }
        }
r524 } {
            continue 'l521;
        }
        let w527 = self::_mixed_number(&[v_norm.clone(), v_position.clone(), v_value.clone()])?;
        let u527 = rt::unpack(&w527, 2)?;
        v_value = u527[0].clone();
        v_folded = u527[1].clone();
        let _ = rt::method(&v_merged, "update", &[v_folded.clone()], &[])?;
        v_unit = V::None;
        v_step = rt::add(&V::Int(1), &V::int(rt::len(&v_folded)?))?;
        'l528: loop {
            if !(rt::lt(&rt::add(&v_position, &v_step)?, &V::int(rt::len(&v_norm)?))? && rt::le(&v_step, &V::Int(5))?) { break 'l528; }
            v_after_word = rt::index(&v_norm, &rt::add(&v_position, &v_step)?)?;
            if rt::contains(&rt::g(n::G_UNIT_WORDS), &v_after_word)? {
                v_unit = rt::index(&rt::g(n::G_UNIT_WORDS), &v_after_word)?;
                break 'l528;
            }
            if !rt::contains(&rt::g(n::G_NUMBER_FILLER), &v_after_word)? {
                break 'l528;
            }
            let z529 = V::Int(1);
            rt::iadd(&mut v_step, &z529)?;
        }
        v_key = V::tuple(vec![v_value.clone(), v_unit.clone(), v_word.clone()]);
        if !rt::contains(&v_seen, &v_key)? {
            let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
            let _ = rt::method(&v_out, "append", &[{ let mut d530 = rt::Dict::default();
rt::dict_put(&mut d530, rt::k(K + 105 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d530, rt::k(K + 76 /* unit */).clone(), v_unit.clone())?;
rt::dict_put(&mut d530, rt::k(K + 46 /* text */).clone(), v_word.clone())?;
V::dict(d530) }], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG_detect_numbers: rt::Sig = rt::Sig { name: "detect_numbers", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the word there is not being used as a count ("one" mostly is not).
pub fn _counts_as_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_word = rt::index(&v_norm, &v_position)?;
    if !rt::eq_str(&v_word, "one") {
        return Ok(V::Bool(false));
    }
    v_following = rt::b(B::tuple, &[rt::slice(&v_norm, &rt::add(&v_position, &V::Int(1))?, &rt::add(&v_position, &V::Int(4))?, &V::None)?], &[])?;
    if (rt::contains(rt::k(K + 109), &rt::slice(&v_following, &V::None, &V::Int(3), &V::None)?)? || rt::contains(rt::k(K + 110), &rt::slice(&v_following, &V::None, &V::Int(2), &V::None)?)?) {
        return Ok(V::Bool(false));
    }
    v_before = if rt::truthy(&v_position) { rt::index(&v_norm, &rt::sub(&v_position, &V::Int(1))?)? } else { V::None };
    v_after = if rt::lt(&rt::add(&v_position, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_position, &V::Int(1))?)? } else { V::None };
    if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_UNIT_WORDS), &v_after)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::is_none(&v_before) || rt::contains(&rt::g(n::G_ONE_IS_A_THING), &v_before)? || rt::is_none(&v_after))));
}
static SIG__counts_as_number: rt::Sig = rt::Sig { name: "_counts_as_number", params: &["norm", "position"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_A_GUT_ONLY, rt::import_from(crate::understanding::body::ID, "A_GUT_ONLY")?);
    rt::gset(n::G_ADDRESS_WORDS, rt::import_from(crate::understanding::kinds::ID, "ADDRESS_WORDS")?);
    rt::gset(n::G_VERDICT_NOUNS, rt::import_from(crate::understanding::kinds::ID, "VERDICT_NOUNS")?);
    rt::gset(n::G__asks_back, rt::import_from(crate::understanding::kinds::ID, "_asks_back")?);
    rt::gset(n::G_a_bad_verdict, rt::import_from(crate::understanding::kinds::ID, "a_bad_verdict")?);
    rt::gset(n::G_small_talk_only, rt::import_from(crate::understanding::kinds::ID, "small_talk_only")?);
    rt::gset(n::G_COMMON_WORDS, rt::import_from(crate::understanding::normalize::ID, "LEXICON")?);
    rt::gset(n::G_background_positions, rt::import_from(crate::understanding::normalize::ID, "background_positions")?);
    rt::gset(n::G_reason_positions, rt::import_from(crate::understanding::normalize::ID, "reason_positions")?);
    rt::gset(n::G_normalize, rt::import_from(crate::understanding::ID, "normalize")?);
    rt::gset(n::G_STRONG, rt::k(K + 111).clone());
    let mut y531 = rt::index(&rt::g_checked(n::G_STRONG, "STRONG")?, rt::k(K + 112 /* home-and-diy */))?;
    let z531 = rt::k(K + 113).clone();
    rt::iadd(&mut y531, &z531)?;
    let w532 = y531;
    rt::set_index(&rt::g_checked(n::G_STRONG, "STRONG")?, rt::k(K + 112 /* home-and-diy */), w532)?;
    rt::gset(n::G_WEAK, rt::k(K + 114).clone());
    rt::gset(n::G_THING_WORDS, rt::freeze({ let mut t533 = rt::Set::default();
    for x534 in rt::iter(&rt::add(&rt::b(B::list, &[rt::method(&rt::g_checked(n::G_STRONG, "STRONG")?, "values", &[], &[])?], &[])?, &rt::b(B::list, &[rt::method(&rt::g_checked(n::G_WEAK, "WEAK")?, "values", &[], &[])?], &[])?)?)? {
    let v_words = x534;
    for x535 in rt::iter(&rt::split(&v_words)?)? {
    let v_word = x535;
    let y533 = v_word.clone();
    rt::set_put(&mut t533, y533)?;
    }
    }
t533 }));
    let _ = crate::understanding::normalize::learn_thing_words(&[rt::g_checked(n::G_THING_WORDS, "THING_WORDS")?])?;
    rt::gset(n::G_SUMS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 115))?], &[])?);
    rt::gset(n::G_NUMBER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 116))?], &[])?);
    rt::gset(n::G_SUM_MONEY, rt::b(B::frozenset, &[rt::split(rt::k(K + 117))?], &[])?);
    rt::gset(n::G_EXERCISE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 118))?], &[])?);
    rt::gset(n::G_EXERCISE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 119))?], &[])?);
    rt::gset(n::G__work_out_sums, rt::def(&SIG__work_out_sums, vec![], self::_work_out_sums));
    rt::gset(n::G_CANCELS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 120), &V::Int(0))?, rt::k(K + 121 /* work */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 122 /* \\bhow (?:it|they|this|that|these|those) works?\\b */), &V::Int(0))?, rt::k(K + 121 /* work */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 123), &V::Int(0))?, rt::k(K + 121 /* work */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 124 /* \\bwhat makes (?:[a-z]+ ){0,3}?work\\b */), &V::Int(0))?, rt::k(K + 121 /* work */).clone()])]));
    rt::gset(n::G_CANCEL_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 125))?], &[])?);
    rt::gset(n::G_PHRASES, rt::k(K + 126).clone());
    rt::gset(n::G_NOT_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 127))?], &[])?);
    rt::gset(n::G_THINGS, rt::freeze({ let mut t536 = rt::Set::default();
    for x537 in rt::iter(&rt::method(&rt::g_checked(n::G_STRONG, "STRONG")?, "values", &[], &[])?)? {
    let v_words = x537;
    for x538 in rt::iter(&rt::split(&v_words)?)? {
    let v_word = x538;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && !rt::contains(&rt::g_checked(n::G_NOT_THINGS, "NOT_THINGS")?, &v_word)?) { continue; }
    let y536 = v_word.clone();
    rt::set_put(&mut t536, y536)?;
    }
    }
t536 }));
    rt::gset(n::G_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 128))?], &[])?);
    rt::gset(n::G_UNIT_WORDS, rt::k(K + 129).clone());
    rt::gset(n::G_WORD_NUMBERS, rt::k(K + 130).clone());
    rt::gset(n::G_FIGURE_SIZE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 131 /* k ks grand thousand million millionaire billion bn mil mths */))?], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NUMBER_RE, rt::pattern(rt::k(K + 132 /* (\\d+(?:[.,]\\d+)?)\\s*(%|[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_CLIPPED_UNIT_WORDS, rt::k(K + 133).clone());
    rt::gset(n::G_CLIPPED_AFTER_A_SLASH, rt::pattern(rt::k(K + 134 /* \\s*(?:y/o|y\\.o\\.?|yo)\\b */), &V::Int(0))?);
    rt::gset(n::G_MIXED_FRACTION, rt::pattern(rt::k(K + 135 /* \\s+(?:(?:and|n)\\s+)?(?:(?:a|an)\\s+)?(?:half|quarter)s?\\b */), &V::Int(0))?);
    rt::gset(n::G_MIXED_JOINERS, rt::b(B::frozenset, &[rt::k(K + 136).clone()], &[])?);
    rt::gset(n::G__BREAKS, rt::pattern(rt::k(K + 137 /* [^a-z0-9' ]+ */), &V::Int(0))?);
    rt::gset(n::G_CARRY, V::Int(2));
    rt::gset(n::G_BODY, rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?);
    rt::gset(n::G_HURTS, rt::g_checked(crate::understanding::lexicon::n::G_PAIN_WORDS, "PAIN_WORDS")?);
    rt::gset(n::G_SKIN_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 138))?], &[])?);
    rt::gset(n::G_SKIN_REACH, V::Int(3));
    rt::gset(n::G_SKIN_BOOST, V::Int(4));
    rt::gset(n::G_SKIN_PARTS, rt::bit_or(&rt::g_checked(n::G_BODY, "BODY")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 139 /* face cheeks cheek knuckles knuckle lips lip mouth heels */))?], &[])?)?);
    rt::gset(n::G_HEAD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 140 /* head brain mind thoughts thinking concentration memory */))?], &[])?);
    rt::gset(n::G_HEAD_FOG, rt::b(B::frozenset, &[rt::split(rt::k(K + 141 /* fog foggy cloudy misty muzzy woolly wooly fuzzy thick */))?], &[])?);
    rt::gset(n::G_HEAD_FOG_REACH, V::Int(4));
    rt::gset(n::G_HEAD_FOG_BOOST, V::Int(6));
    rt::gset(n::G__head_fog, rt::def(&SIG__head_fog, vec![], self::_head_fog));
    rt::gset(n::G__skin_state, rt::def(&SIG__skin_state, vec![], self::_skin_state));
    rt::gset(n::G_PLAYS_UP_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 142 /* playing playin plays play played acting acts acted\n     */))?], &[])?);
    rt::gset(n::G_PLAY_UP_REACH, V::Int(3));
    rt::gset(n::G_PART_UP_BOOST, V::Int(4));
    rt::gset(n::G__a_part_plays_up, rt::def(&SIG__a_part_plays_up, vec![], self::_a_part_plays_up));
    rt::gset(n::G_HURT_BOOST, V::Int(5));
    rt::gset(n::G_CONDITION_BOOST, V::Int(4));
    rt::gset(n::G_CONDITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 143))?], &[])?);
    rt::gset(n::G_CONDITION_NEEDS_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 144 /* boil boils lump lumps spot spots cyst cysts */))?], &[])?);
    rt::gset(n::G_CONDITION_NEEDS_WORD, { let mut d539 = rt::Dict::default();
rt::dict_put(&mut d539, rt::k(K + 145 /* filling */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 146))?], &[])?)?;
rt::dict_put(&mut d539, rt::k(K + 147 /* fillings */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 146))?], &[])?)?;
V::dict(d539) });
    rt::gset(n::G_CONDITION_OTHER_LIFE, { let mut d540 = rt::Dict::default();
rt::dict_put(&mut d540, rt::k(K + 148 /* thrush */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 149 /* garden lawn bird birds nest hedge tree trees feeder */))?], &[])?)?;
rt::dict_put(&mut d540, rt::k(K + 150 /* shingles */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 151))?], &[])?)?;
V::dict(d540) });
    rt::gset(n::G_CONDITION_NOT_NEXT, { let mut d541 = rt::Dict::default();
rt::dict_put(&mut d541, rt::k(K + 152 /* piles */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 23 /* of */))?], &[])?)?;
V::dict(d541) });
    rt::gset(n::G_CONDITION_REACH, V::Int(3));
    rt::gset(n::G__named_condition, rt::def(&SIG__named_condition, vec![], self::_named_condition));
    rt::gset(n::G_UNWELL_BOOST, V::Int(3));
    rt::gset(n::G_PEOPLE_TOPICS, rt::k(K + 153).clone());
    rt::gset(n::G_UNWELL_SIGNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 154))?], &[])?);
    rt::gset(n::G_UNWELL_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 155 /* feeding drinking eating responding waking weeing */))?], &[])?);
    rt::gset(n::G_NOUNY_SIGNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 156))?], &[])?);
    rt::gset(n::G_EXTRA_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 157))?], &[])?);
    rt::gset(n::G__person_words, rt::def(&SIG__person_words, vec![], self::_person_words));
    rt::gset(n::G_SIGN_FOLLOWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 158))?], &[])?);
    rt::gset(n::G_HEARERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 159))?], &[])?);
    rt::gset(n::G_COMMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 160))?], &[])?);
    rt::gset(n::G_BEHAVIOUR, rt::b(B::frozenset, &[rt::split(rt::k(K + 161))?], &[])?);
    rt::gset(n::G_SIGN_NOT_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 162))?], &[])?);
    rt::gset(n::G_UNWELL_IDIOMS, rt::k(K + 163).clone());
    rt::gset(n::G_PETS, rt::b(B::frozenset, &[rt::split(rt::k(K + 164))?], &[])?);
    rt::gset(n::G_OWNERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 165 /* my our his her their */))?], &[])?);
    rt::gset(n::G_ANIMALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 166))?], &[])?);
    rt::gset(n::G_PET_BOOST, V::Int(3));
    rt::gset(n::G_COUNTRY_BOOST, V::Int(6));
    rt::gset(n::G_GIFT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 167 /* gift gifts present presents */))?], &[])?);
    rt::gset(n::G_GIFT_ALWAYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 168 /* gifts presents */))?], &[])?);
    rt::gset(n::G_GIVE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 169 /* get gets got gotten getting buy buys buying bought pick wrap */))?], &[])?);
    rt::gset(n::G_GIFT_WANTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 170))?], &[])?);
    rt::gset(n::G_GIVE_TO, rt::b(B::frozenset, &[rt::split(rt::k(K + 171))?], &[])?);
    rt::gset(n::G_GIFT_OCCASION, rt::b(B::frozenset, &[rt::split(rt::k(K + 172))?], &[])?);
    rt::gset(n::G_GIFT_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 173))?], &[])?);
    rt::gset(n::G_GIVE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 174 /* something anything ideas idea nothing */))?], &[])?);
    rt::gset(n::G_GIFT_BOOST, V::Int(5));
    rt::gset(n::G_GIFTS_OR_OCCASIONS, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_GIVE_THING, "GIVE_THING")?, &rt::g_checked(n::G_GIFT_WORDS, "GIFT_WORDS")?)?, &rt::g_checked(n::G_GIFT_OCCASION, "GIFT_OCCASION")?)?);
    rt::gset(n::G_GIVE_THINGS, rt::bit_or(&rt::g_checked(n::G_GIVE_THING, "GIVE_THING")?, &rt::g_checked(n::G_GIFT_WORDS, "GIFT_WORDS")?)?);
    rt::gset(n::G_GIVE_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 175 /* my your his their our the a an some */))?], &[])?);
    rt::gset(n::G_GIVE_RELATIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 176 /* who whos that */))?], &[])?);
    rt::gset(n::G_CROP_STATES, rt::k(K + 177).clone());
    rt::gset(n::G_CROP_KITCHEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 178))?], &[])?);
    rt::gset(n::G_CROPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 179))?], &[])?);
    rt::gset(n::G_GROWING_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 180))?], &[])?);
    rt::gset(n::G_CROP_BOOST, V::Int(3));
    rt::gset(n::G_TRAVEL_CUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 181))?], &[])?);
    rt::gset(n::G_WORLD, rt::b(B::frozenset, &[rt::split(rt::k(K + 182))?], &[])?);
    let mut y542 = rt::g_checked(n::G_WORLD, "WORLD")?;
    let z542 = rt::sub(&rt::g_checked(n::G_BODY, "BODY")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 183 /* back hand hands arm arms leg legs foot feet chest */))?], &[])?)?;
    rt::ior(&mut y542, &z542)?;
    rt::gset(n::G_WORLD, y542);
    rt::gset(n::G_WORLD_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 184 /* maker machine tray cube bin bucket box cream lolly lollies */))?], &[])?);
    rt::gset(n::G_NATURE_WORDS, rt::b(B::frozenset, &[rt::split(&rt::index(&rt::g_checked(n::G_STRONG, "STRONG")?, rt::k(K + 39 /* nature-and-weather */))?)?], &[])?);
    rt::gset(n::G_MECHANISM, rt::k(K + 185).clone());
    rt::gset(n::G_MECHANISM_HOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 186 /* old many long far hot cold big deep fast wide */))?], &[])?);
    rt::gset(n::G_SCIENCE_BOOST, V::Int(2));
    rt::gset(n::G_VERB_CUES, { let mut d543 = rt::Dict::default();
rt::dict_put(&mut d543, rt::k(K + 187 /* school-and-study */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 188 /* revise revising revision */))?], &[])?)?;
V::dict(d543) });
    rt::gset(n::G_STUDY_OBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 189))?], &[])?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 190))?], &[])?);
    rt::gset(n::G_BODY_CUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 191))?], &[])?);
    rt::gset(n::G_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 192))?], &[])?);
    rt::gset(n::G_BODY_OR_SELF, rt::bit_or(&rt::g_checked(n::G_BODY, "BODY")?, &rt::g_checked(n::G_PARTS, "PARTS")?)?);
    rt::gset(n::G_CUE_CARRIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 193))?], &[])?);
    rt::gset(n::G_JUDGEMENT_OF_RECORD, rt::pattern(rt::k(K + 194), &V::Int(0))?);
    rt::gset(n::G_NOT_CUT_OUT, rt::pattern(rt::k(K + 195 /* \\b(?:cut out|made) (?:for|to be)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 196))?], &[])?);
    rt::gset(n::G_OWN_SELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 197 /* i im i'm me myself */))?], &[])?);
    rt::gset(n::G_OTHER_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 198))?], &[])?);
    rt::gset(n::G_reads_as_unfit, rt::def(&SIG_reads_as_unfit, vec![], self::reads_as_unfit));
    rt::gset(n::G_GIVING_UP, rt::k(K + 199).clone());
    rt::gset(n::G_GIVEN_UP_FOOD, rt::bit_or(&rt::b(B::frozenset, &[rt::split(&rt::index(&rt::g_checked(n::G_STRONG, "STRONG")?, rt::k(K + 72 /* food-and-drink */))?)?], &[])?, &rt::freeze({ let mut t544 = rt::Set::default();
    for x545 in rt::iter(&rt::split(&rt::index(&rt::g_checked(n::G_STRONG, "STRONG")?, rt::k(K + 200 /* cooking */))?)?)? {
    let v_word = x545;
    if !rt::contains(rt::k(K + 201), &v_word)? { continue; }
    let y544 = v_word.clone();
    rt::set_put(&mut t544, y544)?;
    }
t544 }))?);
    rt::gset(n::G_GIVING_UP_BOOST, V::Int(3));
    rt::gset(n::G__a_habit_given_up, rt::def(&SIG__a_habit_given_up, vec![], self::_a_habit_given_up));
    rt::gset(n::G_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 202))?], &[])?);
    rt::gset(n::G_POLYSEMOUS, rt::b(B::frozenset, &[rt::split(rt::k(K + 203))?], &[])?);
    rt::gset(n::G_PORTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 204 /* half double triple */))?], &[])?);
    rt::gset(n::G_PORTION_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 205))?], &[])?);
    rt::gset(n::G_POLY_FORMS, rt::bit_or(&rt::g_checked(n::G_POLYSEMOUS, "POLYSEMOUS")?, &rt::freeze({ let mut t546 = rt::Set::default();
    for x547 in rt::iter(&rt::g_checked(n::G_POLYSEMOUS, "POLYSEMOUS")?)? {
    let v_word = x547;
    let y546 = rt::add(&v_word, rt::k(K + 12 /* s */))?;
    rt::set_put(&mut t546, y546)?;
    }
t546 }))?);
    rt::gset(n::G_SEASONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 206 /* spring summer autumn winter */))?], &[])?);
    rt::gset(n::G_WEATHER_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 207))?], &[])?);
    rt::gset(n::G_WEATHER_ITSELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 208))?], &[])?);
    rt::gset(n::G_SENSE_WEIGHT, V::Int(6));
    rt::gset(n::G_SENSE_REACH, V::Int(3));
    rt::gset(n::G_SENSE_NEAR, V::Int(2));
    rt::gset(n::G_MACHINE_BIN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 209))?], &[])?);
    rt::gset(n::G_SENSE_PAIRS, { let mut d548 = rt::Dict::default();
rt::dict_put(&mut d548, rt::k(K + 210 /* train */).clone(), V::tuple(vec![rt::k(K + 211).clone(), rt::k(K + 68 /* geography-and-travel */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 212))?], &[])?]), V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 213 /* cancelled cancel delayed delay */))?], &[])?]), V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 214))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 215 /* run */).clone(), V::tuple(vec![rt::k(K + 216).clone(), rt::k(K + 68 /* geography-and-travel */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 217))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 218 /* chippy */).clone(), V::tuple(vec![rt::k(K + 219).clone(), rt::k(K + 112 /* home-and-diy */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 220))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 221 /* mole */).clone(), V::tuple(vec![rt::k(K + 222).clone(), rt::k(K + 71 /* garden-and-plants */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 223))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 224 /* root */).clone(), V::tuple(vec![rt::k(K + 225).clone(), rt::k(K + 71 /* garden-and-plants */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 226))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 227 /* root-canal */).clone(), V::tuple(vec![rt::k(K + 225).clone(), rt::k(K + 28 /* health */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 228))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 229 /* root-maths */).clone(), V::tuple(vec![rt::k(K + 225).clone(), rt::k(K + 44 /* maths-and-numbers */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 230))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 231 /* root-access */).clone(), V::tuple(vec![rt::k(K + 225).clone(), rt::k(K + 10 /* technology */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 232))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 233 /* stock */).clone(), V::tuple(vec![rt::k(K + 234).clone(), rt::k(K + 47 /* money */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 235))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 236 /* stock-pot */).clone(), V::tuple(vec![rt::k(K + 234).clone(), rt::k(K + 200 /* cooking */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 237))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 238 /* match */).clone(), V::tuple(vec![rt::k(K + 239).clone(), rt::k(K + 112 /* home-and-diy */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 240))?], &[])?]), V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 241 /* light lights lit strike struck */))?], &[])?])])]))?;
rt::dict_put(&mut d548, rt::k(K + 242 /* bin */).clone(), V::tuple(vec![rt::k(K + 243).clone(), rt::k(K + 10 /* technology */).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::g_checked(n::G_MACHINE_BIN_WORDS, "MACHINE_BIN_WORDS")?])])]))?;
V::dict(d548) });
    rt::gset(n::G_the_bin_is_on_a_machine, rt::def(&SIG_the_bin_is_on_a_machine, vec![], self::the_bin_is_on_a_machine));
    rt::gset(n::G_TWO_LIVES, { let mut d549 = rt::Dict::default();
rt::dict_put(&mut d549, rt::k(K + 244 /* bank */).clone(), V::tuple(vec![rt::k(K + 245).clone(), V::tuple(vec![V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 246))?], &[])?, rt::b(B::frozenset, &[rt::k(K + 247).clone()], &[])?]), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 248))?], &[])?, rt::b(B::frozenset, &[rt::k(K + 249).clone()], &[])?])])]))?;
rt::dict_put(&mut d549, rt::k(K + 250 /* seal */).clone(), V::tuple(vec![rt::k(K + 251).clone(), V::tuple(vec![V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 252))?], &[])?, rt::b(B::frozenset, &[rt::k(K + 253).clone()], &[])?]), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 254))?], &[])?, rt::b(B::frozenset, &[rt::k(K + 255).clone()], &[])?])])]))?;
V::dict(d549) });
    rt::gset(n::G_TWO_LIVES_FORMS, { let mut d550 = rt::Dict::default();
    for x551 in rt::iter(&rt::method(&rt::g_checked(n::G_TWO_LIVES, "TWO_LIVES")?, "values", &[], &[])?)? {
    let u552 = rt::unpack(&x551, 2)?;
    let v__forms = u552[0].clone();
    let v_tiers = u552[1].clone();
    for x553 in rt::iter(&v__forms)? {
    let v_form = x553;
    let (a550, b550) = (v_form.clone(), v_tiers.clone());
    rt::dict_put(&mut d550, a550, b550)?;
    }
    }
V::dict(d550) });
    rt::gset(n::G_TWO_LIVES_REACH, V::Int(99));
    rt::gset(n::G__A_STATE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 256))?], &[])?);
    rt::gset(n::G__THE_OWNER_SETTLES, rt::b(B::frozenset, &[rt::k(K + 257).clone()], &[])?);
    rt::gset(n::G__POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 258 /* my our your his her their */))?], &[])?);
    rt::gset(n::G__NOT_THE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 259))?], &[])?);
    rt::gset(n::G_unclear_subject, rt::def(&SIG_unclear_subject, vec![V::Undef, V::None, V::None], self::unclear_subject));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_SENSE_ELSEWHERE, { let mut d554 = rt::Dict::default();
rt::dict_put(&mut d554, rt::k(K + 260 /* pie */).clone(), V::tuple(vec![rt::k(K + 261).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 262 /* chart charts graph graphs diagram diagrams */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 263 /* jam */).clone(), V::tuple(vec![rt::k(K + 264).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 265 /* traffic queued stuck pickle spot trouble bind work */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 266 /* chips */).clone(), V::tuple(vec![rt::k(K + 267).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 268 /* down poker casino betting stack stacks */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 269 /* yeast */).clone(), V::tuple(vec![rt::k(K + 270).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 271 /* infection infections thrush */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 272 /* nails */).clone(), V::tuple(vec![rt::k(K + 273).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 274))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 275 /* breast */).clone(), V::tuple(vec![rt::k(K + 276).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 277))?], &[])?]), V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 278 /* milk feeding breastfeeding fed */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 279 /* spam */).clone(), V::tuple(vec![rt::k(K + 280).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 281 /* post letter letters envelope envelopes doormat junk pile */))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 282 /* thighs */).clone(), V::tuple(vec![rt::k(K + 283).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_NEAR, "SENSE_NEAR")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 284))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 285 /* icing */).clone(), V::tuple(vec![rt::k(K + 286).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 287))?], &[])?])])]))?;
rt::dict_put(&mut d554, rt::k(K + 288 /* fibre */).clone(), V::tuple(vec![rt::k(K + 289).clone(), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_SENSE_REACH, "SENSE_REACH")?, rt::b(B::frozenset, &[rt::split(rt::k(K + 290))?], &[])?])])]))?;
V::dict(d554) });
    rt::gset(n::G_TEETHING_IS_A_FAULT, rt::b(B::frozenset, &[rt::split(rt::k(K + 291))?], &[])?);
    rt::gset(n::G_TEETHING_AND_A_CHILD, rt::b(B::frozenset, &[rt::split(rt::k(K + 292))?], &[])?);
    rt::gset(n::G__teething_is_a_fault, rt::def(&SIG__teething_is_a_fault, vec![], self::_teething_is_a_fault));
    rt::gset(n::G_SENSE_ELSEWHERE_FORMS, { let mut d555 = rt::Dict::default();
    for x556 in rt::iter(&rt::method(&rt::g_checked(n::G_SENSE_ELSEWHERE, "SENSE_ELSEWHERE")?, "values", &[], &[])?)? {
    let u557 = rt::unpack(&x556, 2)?;
    let v__forms = u557[0].clone();
    let v_tiers = u557[1].clone();
    for x558 in rt::iter(&v__forms)? {
    let v_form = x558;
    let (a555, b555) = (v_form.clone(), v_tiers.clone());
    rt::dict_put(&mut d555, a555, b555)?;
    }
    }
V::dict(d555) });
    rt::gset(n::G_BODY_TWO_LIFE, rt::b(B::frozenset, &[rt::split(rt::k(K + 293 /* breast breasts thigh thighs */))?], &[])?);
    rt::gset(n::G_OWNING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 294 /* my her his their your our */))?], &[])?);
    rt::gset(n::G_COLD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 295 /* cold freezing frozen chilled */))?], &[])?);
    rt::gset(n::G_HOT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 296))?], &[])?);
    rt::gset(n::G_WARMTH_WORDS, rt::bit_or(&rt::g_checked(n::G_COLD_WORDS, "COLD_WORDS")?, &rt::g_checked(n::G_HOT_WORDS, "HOT_WORDS")?)?);
    rt::gset(n::G_WARMTH_ARE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 297 /* is are was were am feeling getting being */))?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 298 /* feel feels felt */))?], &[])?)?);
    rt::gset(n::G_WARMTH_DEGREE, rt::b(B::frozenset, &[rt::split(rt::k(K + 299))?], &[])?);
    rt::gset(n::G_WARMTH_HABITUAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 300 /* always still */))?], &[])?);
    rt::gset(n::G_WARMTH_THEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 301 /* now today tonight again too still here outside lately */))?], &[])?);
    rt::gset(n::G_COLD_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 302))?], &[])?);
    rt::gset(n::G_the_warmth_said, rt::def(&SIG_the_warmth_said, vec![], self::the_warmth_said));
    rt::gset(n::G__means_something_else, rt::def(&SIG__means_something_else, vec![], self::_means_something_else));
    rt::gset(n::G_says_another_thing, rt::def(&SIG_says_another_thing, vec![], self::says_another_thing));
    rt::gset(n::G_names_another_thing, rt::def(&SIG_names_another_thing, vec![], self::names_another_thing));
    rt::gset(n::G_MACHINE_WORD_CUES, { let mut d559 = rt::Dict::default();
rt::dict_put(&mut d559, rt::k(K + 19 /* mouse */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 303))?], &[])?)?;
V::dict(d559) });
    rt::gset(n::G_MACHINE_WORD_PHRASES, rt::k(K + 304).clone());
    rt::gset(n::G_is_a_machine_word, rt::def(&SIG_is_a_machine_word, vec![], self::is_a_machine_word));
    rt::gset(n::G_ASK_PHRASES, rt::b(B::frozenset, &[rt::k(K + 305).clone()], &[])?);
    rt::gset(n::G_ORDINARY_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 306))?], &[])?);
    rt::gset(n::G__SENSE_TIERS, V::dict(rt::Dict::default()));
    'l562: for x561 in rt::iter(&rt::method(&rt::g_checked(n::G_SENSE_PAIRS, "SENSE_PAIRS")?, "values", &[], &[])?)? {
        let w563 = x561;
        let u563 = rt::unpack(&w563, 3)?;
        rt::gset(n::G__forms, u563[0].clone());
        rt::gset(n::G__sense_topic, u563[1].clone());
        rt::gset(n::G__tiers, u563[2].clone());
        'l565: for x564 in rt::iter(&rt::g_checked(n::G__forms, "_forms")?)? {
            rt::gset(n::G__form, x564);
            let _ = rt::method(&rt::method(&rt::g_checked(n::G__SENSE_TIERS, "_SENSE_TIERS")?, "setdefault", &[rt::g_checked(n::G__form, "_form")?, V::list(vec![])], &[])?, "append", &[V::tuple(vec![rt::g_checked(n::G__sense_topic, "_sense_topic")?, rt::g_checked(n::G__tiers, "_tiers")?])], &[])?;
        }
    }
    rt::gset(n::G__the_sense_the_cues_name, rt::def(&SIG__the_sense_the_cues_name, vec![], self::_the_sense_the_cues_name));
    rt::gset(n::G__sense_cue, rt::def(&SIG__sense_cue, vec![], self::_sense_cue));
    rt::gset(n::G__index, rt::def(&SIG__index, vec![], self::_index));
    rt::gset(n::G_CAR_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 307))?], &[])?);
    rt::gset(n::G_TABLE, self::_index(&[])?);
    rt::gset(n::G__takes_an_object, rt::def(&SIG__takes_an_object, vec![], self::_takes_an_object));
    rt::gset(n::G__acts_on_a_thing, rt::def(&SIG__acts_on_a_thing, vec![], self::_acts_on_a_thing));
    rt::gset(n::G_DEGREE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 308 /* lot lots bit little much few couple plenty */))?], &[])?);
    rt::gset(n::G__thing_a_cue_acts_on, rt::def(&SIG__thing_a_cue_acts_on, vec![], self::_thing_a_cue_acts_on));
    rt::gset(n::G__acts_on_the_body, rt::def(&SIG__acts_on_the_body, vec![], self::_acts_on_the_body));
    rt::gset(n::G_RUN_OUT_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 309 /* run runs running ran */))?], &[])?);
    rt::gset(n::G__is_run_out, rt::def(&SIG__is_run_out, vec![], self::_is_run_out));
    rt::gset(n::G_WATCH_OUT_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 310 /* for out */))?], &[])?);
    rt::gset(n::G_WATCHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 311 /* watch watches watching watched */))?], &[])?);
    rt::gset(n::G__watches_out_for, rt::def(&SIG__watches_out_for, vec![], self::_watches_out_for));
    rt::gset(n::G__says_nothing_here, rt::def(&SIG__says_nothing_here, vec![], self::_says_nothing_here));
    rt::gset(n::G_DRIVEN_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 312 /* me us him her them you u everyone everybody */))?], &[])?);
    rt::gset(n::G_DRIVEN_MOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G_DRIVEN_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 314 /* wall walls bend */))?], &[])?);
    rt::gset(n::G_DRIVEN_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 315 /* up round around over */))?], &[])?);
    rt::gset(n::G_DRIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 316 /* drive drives driving drove driven */))?], &[])?);
    rt::gset(n::G_AGE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 317 /* year years yr yrs month months mth mths week weeks wk wks */))?], &[])?);
    rt::gset(n::G_AGE_IN_A_YEAR, rt::k(K + 318).clone());
    rt::gset(n::G_A_CHILD_TILL, V::Int(19));
    rt::gset(n::G_AGE_OF_A_CHILD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 319))?], &[])?);
    rt::gset(n::G_THE_PERSONS_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 165 /* my our his her their */))?], &[])?);
    rt::gset(n::G_AGE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 320))?], &[])?);
    rt::gset(n::G__age_value, rt::def(&SIG__age_value, vec![], self::_age_value));
    rt::gset(n::G__ages_of_a_child, rt::def(&SIG__ages_of_a_child, vec![], self::_ages_of_a_child));
    rt::gset(n::G_BOOK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 321 /* book books novel novels */))?], &[])?);
    rt::gset(n::G_A_CHILD_TO_READ_FOR, rt::b(B::frozenset, &[rt::split(rt::k(K + 322))?], &[])?);
    rt::gset(n::G__a_book_for_a_child, rt::def(&SIG__a_book_for_a_child, vec![], self::_a_book_for_a_child));
    rt::gset(n::G__drives_a_person, rt::def(&SIG__drives_a_person, vec![], self::_drives_a_person));
    rt::gset(n::G_IDIOM_PHRASES, rt::k(K + 323).clone());
    rt::gset(n::G__idiom_positions, rt::def(&SIG__idiom_positions, vec![], self::_idiom_positions));
    rt::gset(n::G__bad_verdict_positions, rt::def(&SIG__bad_verdict_positions, vec![], self::_bad_verdict_positions));
    rt::gset(n::G__drive_idiom, rt::def(&SIG__drive_idiom, vec![], self::_drive_idiom));
    rt::gset(n::G_COMPLAINT_OF, rt::b(B::frozenset, &[rt::split(rt::k(K + 324 /* sick tired bored weary */))?], &[])?);
    rt::gset(n::G_COMPLAINT_OF_NEXT, rt::b(B::frozenset, &[rt::split(rt::k(K + 325 /* of with about */))?], &[])?);
    rt::gset(n::G_BODILY_OUTPUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 326))?], &[])?);
    rt::gset(n::G_BODILY_OUTPUT_NOUN, rt::sub(&rt::g_checked(n::G_BODILY_OUTPUT, "BODILY_OUTPUT")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 327 /* pooed pooped pooing pooping */))?], &[])?)?);
    rt::gset(n::G_SAMPLE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 328))?], &[])?);
    rt::gset(n::G_STOOL_AS_FURNITURE, rt::b(B::frozenset, &[rt::split(rt::k(K + 329))?], &[])?);
    rt::gset(n::G_ONLY_A_STOOL, rt::b(B::frozenset, &[rt::split(rt::k(K + 330 /* stool stools */))?], &[])?);
    rt::gset(n::G__is_a_complaint, rt::def(&SIG__is_a_complaint, vec![], self::_is_a_complaint));
    rt::gset(n::G_DERIVED_ENDINGS, rt::k(K + 331).clone());
    rt::gset(n::G_FAMILY_PAIRS, rt::k(K + 332).clone());
    rt::gset(n::G_FAMILY_STEM, V::Int(5));
    rt::gset(n::G_FAMILY_WORD, V::Int(5));
    rt::gset(n::G__FUNCTION_WORDS, V::None);
    rt::gset(n::G__function_words, rt::def(&SIG__function_words, vec![], self::_function_words));
    rt::gset(n::G__family, rt::def(&SIG__family, vec![], self::_family));
    rt::gset(n::G__lookup, rt::def(&SIG__lookup, vec![], self::_lookup));
    rt::gset(n::G__is_a_portion, rt::def(&SIG__is_a_portion, vec![], self::_is_a_portion));
    rt::gset(n::G__the_weather_is_just_a_season, rt::def(&SIG__the_weather_is_just_a_season, vec![], self::_the_weather_is_just_a_season));
    rt::gset(n::G_score_topics, rt::def(&SIG_score_topics, vec![V::Undef, V::None], self::score_topics));
    rt::gset(n::G_TWO_HOMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 333))?], &[])?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_LIVES, { let mut d566 = rt::Dict::default();
rt::dict_put(&mut d566, rt::k(K + 334 /* tablet */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 335))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 336))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 233 /* stock */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 337))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 338))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 339 /* fish */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 340))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 341))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 342 /* draughts */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 343))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 344))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 345 /* tomato */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 346))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 347))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 348 /* basil */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 349))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 350))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 351 /* virus */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 352))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 353))?], &[])?]))?;
rt::dict_put(&mut d566, rt::k(K + 354 /* team */).clone(), V::tuple(vec![rt::b(B::frozenset, &[rt::split(rt::k(K + 355))?], &[])?, rt::b(B::frozenset, &[rt::split(rt::k(K + 356))?], &[])?]))?;
V::dict(d566) });
    let w567 = rt::index(&rt::g_checked(n::G_LIVES, "LIVES")?, rt::k(K + 345 /* tomato */))?;
    rt::set_index(&rt::g_checked(n::G_LIVES, "LIVES")?, rt::k(K + 357 /* tomatoes */), w567)?;
    rt::gset(n::G_unsure_words, rt::def(&SIG_unsure_words, vec![], self::unsure_words));
    rt::gset(n::G_PLACE_OVER, V::Int(2));
    rt::gset(n::G__place_points, rt::def(&SIG__place_points, vec![V::Undef, V::Undef, V::Undef, V::None], self::_place_points));
    rt::gset(n::G_TRAVEL_STRONG, rt::b(B::frozenset, &[rt::split(rt::k(K + 358))?], &[])?);
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 359))?], &[])?);
    rt::gset(n::G_WANT_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 360))?], &[])?);
    rt::gset(n::G_A_THING_WANTED, rt::b(B::frozenset, &[rt::split(rt::k(K + 361 /* a an the some another new more */))?], &[])?);
    rt::gset(n::G_WANTED_BEFORE_A_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 362))?], &[])?);
    rt::gset(n::G_A_PERSON_WHO_WANTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 363))?], &[])?);
    rt::gset(n::G__what_someone_else_wants, rt::def(&SIG__what_someone_else_wants, vec![], self::_what_someone_else_wants));
    rt::gset(n::G__looks_like_an_ask, rt::def(&SIG__looks_like_an_ask, vec![], self::_looks_like_an_ask));
    rt::gset(n::G_FRIEND_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 364))?], &[])?);
    rt::gset(n::G_OWNED_BY, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* my your his her our their me */))?], &[])?);
    rt::gset(n::G_FRIEND_BOOST, V::Int(1));
    rt::gset(n::G__names_a_friend_of_their_own, rt::def(&SIG__names_a_friend_of_their_own, vec![], self::_names_a_friend_of_their_own));
    rt::gset(n::G__the_persons_own_output, rt::def(&SIG__the_persons_own_output, vec![], self::_the_persons_own_output));
    rt::gset(n::G_own_output_word, rt::def(&SIG_own_output_word, vec![], self::own_output_word));
    rt::gset(n::G__owns_an_animal, rt::def(&SIG__owns_an_animal, vec![], self::_owns_an_animal));
    rt::gset(n::G__a_crop_is_failing, rt::def(&SIG__a_crop_is_failing, vec![], self::_a_crop_is_failing));
    rt::gset(n::G__asks_mechanism, rt::def(&SIG__asks_mechanism, vec![], self::_asks_mechanism));
    rt::gset(n::G__sign_said_of_a_person, rt::def(&SIG__sign_said_of_a_person, vec![], self::_sign_said_of_a_person));
    rt::gset(n::G_NOSE_BLOCKED, rt::pattern(rt::k(K + 366), &V::Int(0))?);
    rt::gset(n::G_NOSE_BLOCKED_BOOST, V::Int(6));
    rt::gset(n::G__a_person_is_unwell, rt::def(&SIG__a_person_is_unwell, vec![], self::_a_person_is_unwell));
    rt::gset(n::G_MONEY_TIGHT, rt::k(K + 367).clone());
    rt::gset(n::G_MONEY_TIGHT_MAX, V::Int(10));
    rt::gset(n::G_BROKE_AS_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 368))?], &[])?);
    rt::gset(n::G_BROKE_AS_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 369))?], &[])?);
    rt::gset(n::G_broke_at, rt::def(&SIG_broke_at, vec![], self::broke_at));
    rt::gset(n::G_A_MONEY_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 370 /* quid pound pounds tenner tenners fiver fivers bucks */))?], &[])?);
    rt::gset(n::G_A_AMOUNT_NOUN, rt::k(K + 371).clone());
    rt::gset(n::G_A_AMOUNT_SYMBOL, rt::pattern(rt::k(K + 372 /* £\\s*(\\d+(?:[.,]\\d+)?)|(?<![\\w.])(\\d{1,4})\\s*p\\b */), &V::Int(0))?);
    rt::gset(n::G_A_WAIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 373 /* till until til */))?], &[])?);
    rt::gset(n::G_A_WAIT_TO, rt::b(B::frozenset, &[rt::split(rt::k(K + 374))?], &[])?);
    rt::gset(n::G_BIG_PURSE, V::Int(500));
    rt::gset(n::G__purse_amount, rt::def(&SIG__purse_amount, vec![], self::_purse_amount));
    rt::gset(n::G__a_wait_follows, rt::def(&SIG__a_wait_follows, vec![], self::_a_wait_follows));
    rt::gset(n::G_purse_till_at, rt::def(&SIG_purse_till_at, vec![V::Undef, rt::k(K + 16 /*  */).clone()], self::purse_till_at));
    rt::gset(n::G_tight_money_at, rt::def(&SIG_tight_money_at, vec![V::Undef, rt::k(K + 16 /*  */).clone()], self::tight_money_at));
    rt::gset(n::G_STONE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 375))?], &[])?);
    rt::gset(n::G_STONE_COMPOUNDS, rt::k(K + 376).clone());
    rt::gset(n::G_stone_weight_at, rt::def(&SIG_stone_weight_at, vec![], self::stone_weight_at));
    rt::gset(n::G_tight_on_money, rt::def(&SIG_tight_on_money, vec![V::Undef, V::None, rt::k(K + 16 /*  */).clone()], self::tight_on_money));
    rt::gset(n::G_WORN_OUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 377))?], &[])?);
    rt::gset(n::G_WORN_OUT_SAID, rt::k(K + 378).clone());
    rt::gset(n::G_WORN_OUT_CUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 379 /* im am feel feeling */))?], &[])?);
    rt::gset(n::G_WORN_OUT_LOOKBACK, V::Int(3));
    rt::gset(n::G_WORN_OUT_BOOST, V::Int(4));
    rt::gset(n::G__worn_out, rt::def(&SIG__worn_out, vec![], self::_worn_out));
    rt::gset(n::G_rank_topics, rt::def(&SIG_rank_topics, vec![V::Undef, V::None, V::None, V::None], self::rank_topics));
    rt::gset(n::G_gift_ask, rt::def(&SIG_gift_ask, vec![], self::gift_ask));
    rt::gset(n::G__gift_ask, rt::def(&SIG__gift_ask, vec![], self::_gift_ask));
    rt::gset(n::G__gift_still_to_get, rt::def(&SIG__gift_still_to_get, vec![], self::_gift_still_to_get));
    rt::gset(n::G_subject_topic, rt::def(&SIG_subject_topic, vec![V::Undef, V::None], self::subject_topic));
    rt::gset(n::G_the_words_that_said, rt::def(&SIG_the_words_that_said, vec![V::Undef, V::Undef, V::None], self::the_words_that_said));
    rt::gset(n::G_detect_topic, rt::def(&SIG_detect_topic, vec![V::Undef, V::None, V::None, V::None], self::detect_topic));
    rt::gset(n::G__is_name, rt::def(&SIG__is_name, vec![], self::_is_name));
    rt::gset(n::G_NAME_BREAKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 380))?], &[])?);
    rt::gset(n::G_LEADING, rt::b(B::frozenset, &[rt::split(rt::k(K + 381))?], &[])?);
    rt::gset(n::G__capitalised, rt::def(&SIG__capitalised, vec![], self::_capitalised));
    rt::gset(n::G_detect_entities, rt::def(&SIG_detect_entities, vec![V::Undef, V::None], self::detect_entities));
    rt::gset(n::G_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 382))?], &[])?);
    rt::gset(n::G_PLACE_WORDS_WITH_CUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 383 /* to towards toward */))?], &[])?);
    rt::gset(n::G_NOT_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 384))?], &[])?);
    rt::gset(n::G_WORK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 385))?], &[])?);
    rt::gset(n::G__said_as_a_place, rt::def(&SIG__said_as_a_place, vec![], self::_said_as_a_place));
    rt::gset(n::G_PLACE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 386))?], &[])?);
    rt::gset(n::G__placed_by_a_word, rt::def(&SIG__placed_by_a_word, vec![], self::_placed_by_a_word));
    rt::gset(n::G__has_travel_word, rt::def(&SIG__has_travel_word, vec![], self::_has_travel_word));
    rt::gset(n::G__places_a_name, rt::def(&SIG__places_a_name, vec![], self::_places_a_name));
    rt::gset(n::G_PLACE_HOMOGRAPHS, rt::b(B::frozenset, &[rt::split(rt::k(K + 387 /* turkey china brazil bath reading new */))?], &[])?);
    rt::gset(n::G_COUNTRY_HOMOGRAPHS, rt::b(B::frozenset, &[rt::split(rt::k(K + 388 /* turkey china brazil */))?], &[])?);
    rt::gset(n::G_COUNTRY_CUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 389))?], &[])?);
    rt::gset(n::G_COMPARE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 390 /* or and vs versus compared than */))?], &[])?);
    rt::gset(n::G_ARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 391))?], &[])?);
    rt::gset(n::G__a_country_named, rt::def(&SIG__a_country_named, vec![], self::_a_country_named));
    rt::gset(n::G__set_in_a_place, rt::def(&SIG__set_in_a_place, vec![], self::_set_in_a_place));
    rt::gset(n::G__asked_as_a_country, rt::def(&SIG__asked_as_a_country, vec![], self::_asked_as_a_country));
    rt::gset(n::G_NAME_FRAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 392 /* called named call calls */))?], &[])?);
    rt::gset(n::G__names_a_person, rt::def(&SIG__names_a_person, vec![], self::_names_a_person));
    rt::gset(n::G_person_names, rt::def(&SIG_person_names, vec![], self::person_names));
    rt::gset(n::G__names_a_place, rt::def(&SIG__names_a_place, vec![V::Undef, V::Undef, V::Bool(false)], self::_names_a_place));
    rt::gset(n::G__position, rt::def(&SIG__position, vec![], self::_position));
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G_WORD_DIGITS, rt::pattern(rt::k(K + 393 /* [0-9]+(?:[.,][0-9]+)? */), &V::Int(0))?);
    rt::gset(n::G__STEPPED_RELATIONS, rt::k(K + 394).clone());
    rt::gset(n::G__GRAND_RELATIONS, rt::k(K + 395).clone());
    rt::gset(n::G__KIN_BUILT, rt::b(B::tuple, &[rt::add(&V::list({ let mut l568: Vec<V> = Vec::new();
    for x569 in rt::iter(&rt::g_checked(n::G__STEPPED_RELATIONS, "_STEPPED_RELATIONS")?)? {
    let v_word = x569;
    l568.push(rt::add(rt::k(K + 396 /* step */), &v_word)?);
    }
l568 }), &V::list({ let mut l570: Vec<V> = Vec::new();
    for x571 in rt::iter(&rt::g_checked(n::G__GRAND_RELATIONS, "_GRAND_RELATIONS")?)? {
    let v_word = x571;
    l570.push(rt::add(rt::k(K + 397 /* grand */), &v_word)?);
    }
l570 }))?], &[])?);
    rt::gset(n::G_RELATIONS, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 398))?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G__KIN_BUILT, "_KIN_BUILT")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 399).clone()], &[])?)?);
    rt::gset(n::G_PERSON_WORDS, rt::bit_or(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 400))?], &[])?)?);
    rt::gset(n::G_THE_PEOPLE, self::_person_words(&[])?);
    rt::gset(n::G__spoken_numbers, rt::def(&SIG__spoken_numbers, vec![], self::_spoken_numbers));
    rt::gset(n::G_NUMBER_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 401 /* a an of */))?], &[])?);
    rt::gset(n::G_A_PORTION_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 402))?], &[])?);
    rt::gset(n::G_OWNS_THE_UNIT, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_WORD_NUMBERS, "WORD_NUMBERS")?], &[])?, &rt::const_set(rt::k(K + 403), true))?);
    rt::gset(n::G_A_PORTION_NEEDS_OF, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 404), true)], &[])?);
    rt::gset(n::G__mixed_number, rt::def(&SIG__mixed_number, vec![], self::_mixed_number));
    rt::gset(n::G__the_figure_and_its_unit, rt::def(&SIG__the_figure_and_its_unit, vec![V::Undef, V::Undef, rt::k(K + 16 /*  */).clone()], self::_the_figure_and_its_unit));
    rt::gset(n::G_detect_numbers, rt::def(&SIG_detect_numbers, vec![], self::detect_numbers));
    rt::gset(n::G_ONE_IS_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 405))?], &[])?);
    rt::gset(n::G__counts_as_number, rt::def(&SIG__counts_as_number, vec![], self::_counts_as_number));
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
