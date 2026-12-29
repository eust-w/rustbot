//! Generated from `bot/knowledge/body.py` by tools/py2rs.py.
//!
//! A part of the body that hurts: the everyday ache people type as "my <part> hurts".
//!
//! People do not ask "what is a sore back", they type the complaint, so the key here is the
//! part plus the word for hurting, never the complaint on its own. Each region carries the
//! one thing that actually helps it, because "rest it and take a painkiller" is the same
//! sentence for a back and an ankle and would read as a shrug.
//!
//! The region is data: one line per part in REGIONS, the shared words for hurting in HURT,
//! and the parts this table must not answer in AVOID, so a sore chest ("ring 999"), a sore
//! throat, a sore tooth and a stomach ache keep the answers that already handle them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 135;
const K: u32 = 10708;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11077;
    pub const G_string: u32 = 11078;
    pub const G_ASK_ABOUT: u32 = 11079;
    pub const G_RING_AS_A_CALL: u32 = 11080;
    pub const G_entry: u32 = 11081;
    pub const G_OTHER_PEOPLE: u32 = 11082;
    pub const G_PERSON_NOUNS: u32 = 11083;
    pub const G_TEMPERATURE_WORDS: u32 = 11084;
    pub const G_WE_OUR_OURS: u32 = 11085;
    pub const G_POSSESSIVE_OF_A_PERSON: u32 = 11086;
    pub const G_THING_AFTER_THE_WORD: u32 = 11087;
    pub const G__WORKSHOP_NOUNS: u32 = 11088;
    pub const G__WORKSHOP: u32 = 11089;
    pub const G__the_nail_is_a_persons: u32 = 11090;
    pub const G__the_part_is_a_persons: u32 = 11091;
    pub const G_the_body_is_the_persons: u32 = 11092;
    pub const G__CANNOT_USE_IT: u32 = 11093;
    pub const G_the_part_that_keeps_grumbling: u32 = 11094;
    pub const G__THE_PERSONS_OWN_WORDS: u32 = 11095;
    pub const G__SOMEONE_ELSE: u32 = 11096;
    pub const G__WEEKS_ALONG: u32 = 11097;
    pub const G__SWELLING: u32 = 11098;
    pub const G__PREGNANCY_WORDS: u32 = 11099;
    pub const G__names_a_pregnancy: u32 = 11100;
    pub const G__dates_a_pregnancy_in_weeks: u32 = 11101;
    pub const G__a_figure_in_weeks: u32 = 11102;
    pub const G__PREGNANCY_SWELLING: u32 = 11103;
    pub const G__PREGNANCY_SWELLING_PARTS: u32 = 11104;
    pub const G__PREGNANCY_SWELLING_AVOID: u32 = 11105;
    pub const G__PREGNANCY_SWELLING_REPLY: u32 = 11106;
    pub const G_a_persons_temperature: u32 = 11107;
    pub const G_the_stomach_is_what_it_is_about: u32 = 11108;
    pub const G_HURT: u32 = 11109;
    pub const G__OTHER_PEOPLE: u32 = 11110;
    pub const G__PARTS: u32 = 11111;
    pub const G_THIRD_PARTY: u32 = 11112;
    pub const G_STANDING: u32 = 11113;
    pub const G_FALL: u32 = 11114;
    pub const G_DECIDE: u32 = 11115;
    pub const G_RED_FLAG: u32 = 11116;
    pub const G__SORE_ANYWHERE: u32 = 11117;
    pub const G_EXERCISE_DAY: u32 = 11118;
    pub const G_MEDICINE: u32 = 11119;
    pub const G__NOT_A_BODY_PART: u32 = 11120;
    pub const G_AVOID: u32 = 11121;
    pub const G_REGIONS: u32 = 11122;
    pub const G_EXTRA_AVOID: u32 = 11123;
    pub const G_JOINTS: u32 = 11124;
    pub const G_HOT_SWELLING: u32 = 11125;
    pub const G_SEE_TODAY_BACK_AND_CALF: u32 = 11126;
    pub const G_CLOT_AND_CHEST: u32 = 11127;
    pub const G_HOT_FLAGS: u32 = 11128;
    pub const G__see_today: u32 = 11129;
    pub const G_PART_ONE: u32 = 11130;
    pub const G__part_named: u32 = 11131;
    pub const G_LOWER_HALF: u32 = 11132;
    pub const G_SOMEWHERE_ELSE: u32 = 11133;
    pub const G_BACK_NAMES: u32 = 11134;
    pub const G_NUMB_ANYWHERE: u32 = 11135;
    pub const G_NUMB_LOWER: u32 = 11136;
    pub const G_SPELLED_OUT: u32 = 11137;
    pub const G_SADDLE_PARTS: u32 = 11138;
    pub const G_FLAG_WITH_IT: u32 = 11139;
    pub const G_SADDLE_CARD: u32 = 11140;
    pub const G_RED_FLAG_CARD: u32 = 11141;
    pub const G__names: u32 = 11142;
    pub const G__red_flag: u32 = 11143;
    pub const G__words: u32 = 11144;
    pub const G_RING_NOT_ON_A_FINGER: u32 = 11145;
    pub const G__dose_for_the_drug_named: u32 = 11146;
    pub const G__PIERCING_TROUBLE: u32 = 11147;
    pub const G__PIERCING_BUMP: u32 = 11148;
    pub const G__PIERCING_PIECE: u32 = 11149;
    pub const G__PIERCING_NOT_TROUBLE: u32 = 11150;
    pub const G__a_piercing_in_trouble: u32 = 11151;
    pub const G__piercing_infection: u32 = 11152;
    pub const G__a_healing_piercing_not_a_troubled_one: u32 = 11153;
    pub const G__CARTILAGE_PIERCING: u32 = 11154;
    pub const G__PIERCING_ROUTINE: u32 = 11155;
    pub const G__piercing_healing: u32 = 11156;
    pub const G_ENTRIES: u32 = 11157;
    pub const G_BACK_WENT: u32 = 11158;
    pub const G__THE_VISIT: u32 = 11159;
    pub const G__THE_QUEUE: u32 = 11160;
    pub const G__REGISTERING_A_DENTIST: u32 = 11161;
    pub const G__A_LENGTH_OF_A_VISIT: u32 = 11162;
    pub const G__A_LIST_THAT_IS_LONG: u32 = 11163;
    pub const G__A_PRACTICE_ERRAND: u32 = 11164;
    pub const G__A_BECOMING_A_DENTIST: u32 = 11165;
    pub const G__an_errand_the_dentist_card_answers: u32 = 11166;
    pub const G__A_CHECK_UP: u32 = 11167;
    pub const G__A_FILLING: u32 = 11168;
    pub const G__A_ROOT_CANAL: u32 = 11169;
    pub const G__A_HYGIENIST: u32 = 11170;
    pub const G__A_CROWN_VISIT: u32 = 11171;
    pub const G__AN_IMPLANT: u32 = 11172;
    pub const G__THE_BOOKING: u32 = 11173;
    pub const G__THE_VISIT_IN_ORDER: u32 = 11174;
    pub const G__the_lengths_of_the_visit: u32 = 11175;
    pub const G__the_dentist_errand: u32 = 11176;
    pub const G__what_can_i_take_pregnant_or_feeding: u32 = 11177;
    pub const G__DRUGS: u32 = 11178;
    pub const G__bare_words: u32 = 11179;
    pub const G_TOOTH_WORDS: u32 = 11180;
    pub const G_SEEN_ABOUT_IT: u32 = 11181;
    pub const G__book_the_appointment: u32 = 11182;
    pub const G__DECISION_ASK: u32 = 11183;
    pub const G__THE_BOOKING_WORDS: u32 = 11184;
    pub const G__A_RETURN_TO: u32 = 11185;
    pub const G__a_decision_is_not_a_booking: u32 = 11186;
    pub const G_SEA_WATER_ALARM: u32 = 11187;
    pub const G_SEA_WATER_ALARM_REPLY: u32 = 11188;
    pub const G__said_already: u32 = 11189;
    pub const G__sea_water_reply: u32 = 11190;
    pub const G_REGION_BIAS: u32 = 11191;
    pub const G_OBJECT_OWNERS: u32 = 11192;
    pub const G_THING_PARTS: u32 = 11193;
    pub const G__PERSON_OWNER: u32 = 11194;
    pub const G__DETERMINERS: u32 = 11195;
    pub const G_HURT_WORDS: u32 = 11196;
    pub const G__POSSESSIVES: u32 = 11197;
    pub const G__owner_word: u32 = 11198;
    pub const G__a_thing_owns_the_part: u32 = 11199;
    pub const G_the_part_that_hurts: u32 = 11200;
    pub const G_ASKING_ABOUT_A_PART: u32 = 11201;
    pub const G_ASKED_AGAIN: u32 = 11202;
    pub const G__BACK_VERB_BEFORE: u32 = 11203;
    pub const G__ALSO_THE_BACK: u32 = 11204;
    pub const G__BACK_IS_A_NOUN_AFTER: u32 = 11205;
    pub const G__reading_words: u32 = 11206;
    pub const G__the_back_is_a_back: u32 = 11207;
    pub const G__BACK_IS_A_RETURN: u32 = 11208;
    pub const G__BACK_THEIRS: u32 = 11209;
    pub const G__BACK_DESCRIBED: u32 = 11210;
    pub const G__BACK_TAKING_A_THING: u32 = 11211;
    pub const G__BACK_CLAUSE_JOIN: u32 = 11212;
    pub const G__a_verb_earlier_took_it: u32 = 11213;
    pub const G__the_back_is_a_back_that_is_someones: u32 = 11214;
    pub const G__the_part_is_not_a_standing_trouble: u32 = 11215;
    pub const G__a_region_guard: u32 = 11216;
    pub const G__KEPT_AWAKE: u32 = 11217;
    pub const G__A_PART_IN_THE_TABLE: u32 = 11218;
    pub const G__a_part_keeps_me_from_something: u32 = 11219;
    pub const G_BREAK_SAID: u32 = 11220;
    pub const G_A_PART_NO_KNOCK_TEST: u32 = 11221;
    pub const G__the_breaks_it_says: u32 = 11222;
    pub const G_SOFT_TISSUE: u32 = 11223;
    pub const G__A_WHILE_AGO: u32 = 11224;
    pub const G__IT_HAPPENED_TO: u32 = 11225;
    pub const G__TO_HURT_A_PART: u32 = 11226;
    pub const G__it_is_somebody_elses_part: u32 = 11227;
    pub const G_WEEKS: u32 = 11228;
    pub const G__SPORT_WORDS: u32 = 11229;
    pub const G__WEEKS_DRILL: u32 = 11230;
    pub const G__line_words: u32 = 11231;
    pub const G__how_long: u32 = 11232;
    pub const G__PREGNANT_WORDS: u32 = 11233;
    pub const G__BACK_AFTER_A_VERB: u32 = 11234;
    pub const G__BACK_BEFORE_A_PLACE: u32 = 11235;
    pub const G__BACK_HOME: u32 = 11236;
    pub const G__back_is_a_direction: u32 = 11237;
    pub const G__a_back_in_the_chat: u32 = 11238;
    pub const G__sore_weeks_reply: u32 = 11239;
    pub const G_DECIDE_ASK: u32 = 11240;
    pub const G_SEE_DOCTOR_AVOID: u32 = 11241;
    pub const G_SEE_DOCTOR_PARTS: u32 = 11242;
    pub const G_ACHE_WORDS: u32 = 11243;
    pub const G_EXERCISE_AFTER: u32 = 11244;
    pub const G__SORENESS_WORDS: u32 = 11245;
    pub const G__the_day_after_new_exercise: u32 = 11246;
    pub const G__see_doctor_reply: u32 = 11247;
    pub const G__a_part_in_a_decision_is_a_part: u32 = 11248;
    pub const G__DECISION_WORDS: u32 = 11249;
    pub const G__a_bare_decision: u32 = 11250;
    pub const G__see_doctor_decision: u32 = 11251;
    pub const G__GONE_BACK: u32 = 11252;
    pub const G__A_VERB_TOOK_THE_BACK: u32 = 11253;
    pub const G__THE_BACK_IS_THEIRS: u32 = 11254;
    pub const G__the_back_is_the_persons: u32 = 11255;
    pub const G__BAD_PART_MOVEMENT: u32 = 11256;
    pub const G__STANDING_TROUBLE: u32 = 11257;
    pub const G__BAD_PART_WORDS: u32 = 11258;
    pub const G__CARRIES_WEIGHT: u32 = 11259;
    pub const G__the_part_is_named_today: u32 = 11260;
    pub const G__REPORTED_COMPLAINT: u32 = 11261;
    pub const G__bad_part_reply: u32 = 11262;
    pub const G__PROTECT_ASK: u32 = 11263;
    pub const G__ALL_PART_WORDS: u32 = 11264;
    pub const G__PROTECT_FILLERS: u32 = 11265;
    pub const G__PROTECT_ALLOWED: u32 = 11266;
    pub const G__the_ask_names_nothing_else: u32 = 11267;
    pub const G__in_the_allow_list: u32 = 11268;
    pub const G__protect_reply: u32 = 11269;
    pub const G_KNEE_WORDS: u32 = 11270;
    pub const G__STANDING_KNEE: u32 = 11271;
    pub const G_BACK_PREGNANCY_KEEP: u32 = 11272;
    pub const G_PREGNANT: u32 = 11273;
    pub const G__FEVER_ADVICE: u32 = 11274;
    pub const G__TAKE_A_TEMPERATURE: u32 = 11275;
    pub const G__take_a_temperature: u32 = 11276;
    pub const G__fever_reply: u32 = 11277;
    pub const G__CHICKENPOX_TIMELINE: u32 = 11278;
    pub const G__chickenpox_reply: u32 = 11279;
    pub const G_NUMB_HANDS: u32 = 11280;
    pub const G_NUMB_ASK: u32 = 11281;
    pub const G_NUMB_AVOID: u32 = 11282;
    pub const G_HAND_PARTS: u32 = 11283;
    pub const G_FOOT_PARTS: u32 = 11284;
    pub const G_NUMB_FOOT: u32 = 11285;
    pub const G_NUMB_SHOE: u32 = 11286;
    pub const G_TIGHT_CHEST: u32 = 11287;
    pub const G__ARTHRITIS_TAIL: u32 = 11288;
    pub const G__ARTHRITIS_CURE: u32 = 11289;
    pub const G__arthritis_reply: u32 = 11290;
    pub const G_ANSWERS: u32 = 11291;
    pub const G_BROKEN_PARTS: u32 = 11292;
    pub const G_BROKEN_WORDS: u32 = 11293;
    pub const G_ON_YOUR_FEET: u32 = 11294;
    pub const G_IN_YOUR_HANDS: u32 = 11295;
    pub const G_AT_YOUR_SHOULDER: u32 = 11296;
    pub const G_FOUR_STEPS_REPLY: u32 = 11297;
    pub const G_IN_YOUR_HANDS_REPLY: u32 = 11298;
    pub const G_AT_YOUR_SHOULDER_REPLY: u32 = 11299;
    pub const G__broken_or_sprained: u32 = 11300;
    pub const G_MOLE_CHANGE: u32 = 11301;
    pub const G_MOLE_HAPPENING: u32 = 11302;
    pub const G__MOLE_CLEAR: u32 = 11303;
    pub const G__MOLE_CHANGED_TEXT: u32 = 11304;
    pub const G__MOLE_ORDINARY_TEXT: u32 = 11305;
    pub const G__CHECK_HOW_TO: u32 = 11306;
    pub const G__NEW_SUBJECT: u32 = 11307;
    pub const G__a_bare_followup: u32 = 11308;
    pub const G_MOLE_REMOVE: u32 = 11309;
    pub const G__MOLE_REMOVE_TEXT: u32 = 11310;
    pub const G__mole_reply: u32 = 11311;
    pub const G_PAINKILLER_NAMES: u32 = 11312;
    pub const G__NOT_THE_TABLET: u32 = 11313;
    pub const G__KIDNEY_WORDS: u32 = 11314;
    pub const G__NOT_AN_NSAID: u32 = 11315;
    pub const G__the_organ_the_painkiller_upsets: u32 = 11316;
    pub const G__WAX_FIRST_REPLY: u32 = 11317;
    pub const G__SHAVE_FIRST_REPLY: u32 = 11318;
    pub const G__WAX_WORDS: u32 = 11319;
    pub const G__hair_removal: u32 = 11320;
    pub const G__BEARD_TRIM_WORDS: u32 = 11321;
    pub const G__BLADE_WORDS: u32 = 11322;
    pub const G__SHAVE_BURN_WORDS: u32 = 11323;
    pub const G__BEARD_TRIM_REPLY: u32 = 11324;
    pub const G__STRAIGHT_SHAVE_REPLY: u32 = 11325;
    pub const G__RAZOR_BLADE_REPLY: u32 = 11326;
    pub const G__RAZOR_BURN_REPLY: u32 = 11327;
    pub const G__face_shaving: u32 = 11328;
    pub const G__HEAL_PARTS: u32 = 11329;
    pub const G__HEAL_TIME: u32 = 11330;
    pub const G__A_REST_NOT_A_BONE: u32 = 11331;
    pub const G__A_HEALING_WORD: u32 = 11332;
    pub const G__A_PART_NAMED: u32 = 11333;
    pub const G__A_JOINT_OF_MEAT: u32 = 11334;
    pub const G__not_a_break_from_work: u32 = 11335;
    pub const G__healing: u32 = 11336;
    pub const G_COMPRESS_WORDS: u32 = 11337;
    pub const G__ON_A_BODY: u32 = 11338;
    pub const G__HEAT_OR_ICE_THE_THING: u32 = 11339;
    pub const G__A_THING_THAT_IS_NOT_A_BODY: u32 = 11340;
    pub const G__NOT_ON_A_BODY: u32 = 11341;
    pub const G__a_place_you_would_ice: u32 = 11342;
    pub const G__MUSCLE_PARTS: u32 = 11343;
    pub const G__muscle_healing: u32 = 11344;
    pub const G__TAMPON_WORD: u32 = 11345;
    pub const G__NOT_A_TAMPON_LINE: u32 = 11346;
    pub const G__a_tampon_worn_too_long: u32 = 11347;
    pub const G__OFF_A_THING: u32 = 11348;
    pub const G__FALL_AVOID: u32 = 11349;
}


/// False when the nail in the line is a piece of metal, not one on a person.
///
/// Used as an entry `guard` on the rows that treat a nail as something to cut, bite or cure:
/// those rows read a how-to ("how do i ... nail ...") as a question about the habit or the
/// trimming, and the workshop nouns in the line are the reading that says otherwise. A nail
/// that was hit is not affected - that row is about the injury, not the nail.
pub fn _the_nail_is_a_persons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o2 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        v_words = { let o3 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2).clone() } };
        v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&v_words)? {
        let v_word = x5;
        l4.push(rt::str(&v_word));
        }
l4 })?)?;
    }
    if !rt::contains(&v_said, rt::k(K + 5 /* nail */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__WORKSHOP), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_nail_is_a_persons: rt::Sig = rt::Sig { name: "_the_nail_is_a_persons", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the body word in the line belongs to a thing, not to the person.
///
/// A chair, a table, a shoe and a sofa have legs, backs and heels too. The reading already
/// knows which noun owns the part (`_a_thing_owns_the_part`), so every row whose key is a
/// part plus a state - a sore back, dry skin, a crack in the skin - stands aside when the
/// owner is a thing, and the repair answer for that thing gets the line instead. The test
/// is used as an entry `guard`, so it runs on every line and reads the same reading every
/// row does.
pub fn _the_part_is_a_persons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_a_thing_owns_the_part(&[v_understood.clone()])?)));
}
static SIG__the_part_is_a_persons: rt::Sig = rt::Sig { name: "_the_part_is_a_persons", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the body the line names is somebody else's.
///
/// "my dad is 70" then "hes got a bad hip" is one person's trouble told over two turns, and the
/// carer's line ("Is it worse at any time of day, or about the same all the time?") is the right
/// one for it. The reading already knows whose the state is, the way the composer's carer pool
/// does, so a row of the person's own advice stands aside when `state_owner` says "other".
///
/// A carer keeps talking about the other person after the turn that said so, and that turn has no
/// owner of its own: "my mum is 80" / "shes got a bad knee" / "she says its the weather" got the
/// mum's knee answered with the drill for the asker's own. Nobody says "she" about their own
/// body, so a third person with no first person on the line is somebody else's too.
pub fn the_body_is_the_persons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if rt::eq_str(&rt::str(&{ let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* state_owner */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }), "other") {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::g(n::G__THE_PERSONS_OWN_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::meets(&v_words, &rt::g(n::G__SOMEONE_ELSE))?));
}
static SIG_the_body_is_the_persons: rt::Sig = rt::Sig { name: "the_body_is_the_persons", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The person's own part, and one they can still use: the standing-condition rows' guard.
pub fn the_part_that_keeps_grumbling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o18 = self::the_body_is_the_persons(&[v_understood.clone()])?; if !rt::truthy(&o18) { o18 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__CANNOT_USE_IT), "search", &[rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?)) } });
}
static SIG_the_part_that_keeps_grumbling: rt::Sig = rt::Sig { name: "the_part_that_keeps_grumbling", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says, in words, that someone is pregnant.
///
/// A key group only nudges the score, it does not have to be there: without this the swelling
/// row answered every swelling with a part in it, and "my feet swell when im on them all day"
/// got the pregnancy answer.
pub fn _names_a_pregnancy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o21 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_reading, rt::k(K + 8 /* text */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G__PREGNANCY_WORDS))? {
    let v_word = x23;
    if rt::contains(&v_line, &v_word)? { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__names_a_pregnancy: rt::Sig = rt::Sig { name: "_names_a_pregnancy", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line dates a pregnancy in weeks and is about swelling.
///
/// Used as a `guard`, because a shape only nudges the score: without this the row answered
/// "my feet swell when im on them all day", which says no dates at all.
pub fn _dates_a_pregnancy_in_weeks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o26 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o26) { o26 } else { { let o25 = rt::get(&v_reading, rt::k(K + 8 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(self::_a_figure_in_weeks(&[v_line.clone()])?);
}
static SIG__dates_a_pregnancy_in_weeks: rt::Sig = rt::Sig { name: "_dates_a_pregnancy_in_weeks", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A week figure that dates a pregnancy, on a line that is about swelling.
///
/// The swelling has to be there too: "im 20 weeks and my feet hurt when i run" says how far
/// along it is and names a part, and the running answer is the one it wants.
pub fn _a_figure_in_weeks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o27 = v_words.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__WEEKS_ALONG), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SWELLING), "search", &[v_line.clone()], &[])?))));
}
static SIG__a_figure_in_weeks: rt::Sig = rt::Sig { name: "_a_figure_in_weeks", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the reading says the temperature in the line is somebody's own.
///
/// The one word "temperature" is a kitchen, an oven, a room and a wash as well as a fever,
/// and the kitchen row that teaches the meat probe is keyed on it: "my temperature is 39,
/// what should i do" and "i have a temperature of 38 what should i do" were both answered
/// with "Push the probe into the thickest part, away from bone, fat and the tin". The reading
/// has already settled which the line is (`body` is `temperature` only when the illness is the
/// speaker's own), so the rows about a thermometer in a drawer stand aside for it: this is
/// used as their `guard`, the same way `the_stomach_is_what_it_is_about` is.
///
/// Somebody else's fever reads `body` empty, because the engine keeps that key for the
/// speaker, and "she has a temperature of 39 what should i do" was the meat probe too. A
/// person named beside the word makes it somebody's own either way, and the words for a
/// person are the engine's own (`kinds.OTHER_PEOPLE`), never a list of names kept here.
pub fn a_persons_temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&{ let o30 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 2).clone() } })? {
    let v_word = x29;
    l28.push(rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
    }
l28 });
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::b(B::zip, &[v_words.clone(), rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? {
    let u33 = rt::unpack(&x32, 2)?;
    let v_one = u33[0].clone();
    let v_other = u33[1].clone();
    if (rt::contains(&rt::g(n::G_TEMPERATURE_WORDS), &v_one)? && rt::contains(&rt::g(n::G_THING_AFTER_THE_WORD), &v_other)?) { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 11 /* body */))?, "temperature") {
        return Ok(V::Bool(true));
    }
    if !{ let mut r34 = false;
    'g34: for x35 in rt::iter(&v_words)? {
    let v_word = x35;
    if rt::contains(&rt::g(n::G_TEMPERATURE_WORDS), &v_word)? { r34 = true; break 'g34; }
    }
r34 } {
        return Ok(V::Bool(false));
    }
    if { let mut r36 = false;
    'g36: for x37 in rt::iter(&v_words)? {
    let v_word = x37;
    if (rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_word)? || rt::contains(&rt::g(n::G_WE_OUR_OURS), &v_word)?) { r36 = true; break 'g36; }
    }
r36 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::b(B::zip, &[v_words.clone(), rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? {
    let u40 = rt::unpack(&x39, 2)?;
    let v_one = u40[0].clone();
    let v_other = u40[1].clone();
    if (rt::contains(&rt::g(n::G_POSSESSIVE_OF_A_PERSON), &v_one)? && rt::contains(&rt::g(n::G_TEMPERATURE_WORDS), &v_other)?) { r38 = true; break 'g38; }
    }
r38 }));
}
static SIG_a_persons_temperature: rt::Sig = rt::Sig { name: "a_persons_temperature", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the reading says the line is about the person's stomach.
///
/// Two everyday words mean a thing as well as a part of a person: a stool is a chair, and
/// green leaves keep a week in the drawer. "loose stools for 3 days" was answered with the
/// wood-glue repair, and "my poo has been green for a week" with the shelf life of salad,
/// because those rows share their words with a chair and a bag of leaves. The reading has
/// already settled which the line is, so the furniture and the salad rows stand aside for
/// it: this is used as their `guard`, the same way `_the_part_is_a_persons` is.
pub fn the_stomach_is_what_it_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_understood, &[B::dict]) && (rt::eq_str(&rt::get(&v_understood, rt::k(K + 11 /* body */))?, "stomach") || !rt::is_none(&rt::get(&v_understood, rt::k(K + 13 /* own_output */))?)))));
}
static SIG_the_stomach_is_what_it_is_about: rt::Sig = rt::Sig { name: "the_stomach_is_what_it_is_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same-day paragraph, spoken about the part the line actually named.
///
/// The paragraph was written for a back, a side and a calf. A swollen knee reached it and was
/// told about chest pain and a clot after a flight, which reads as if the bot had not heard
/// which part hurt - worse than saying nothing. So the words of the line (and of the turn it
/// leans on) pick the sentence: a joint speaks for itself, a hot one leads with the flag.
pub fn _see_today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    v_part = self::_part_named(&[v_words.clone(), v_understood.clone()])?;
    if (!rt::truthy(&v_part) || rt::contains(&rt::g(n::G_CLOT_AND_CHEST), &v_part)?) {
        return Ok(rt::g(n::G_SEE_TODAY_BACK_AND_CALF));
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_HOT_FLAGS)], &[])?)? {
        return Ok(rt::add(&rt::add(rt::k(K + 14 /* A  */), &v_part)?, rt::k(K + 15))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 16 /* A swollen  */), &v_part)?, rt::k(K + 17))?);
}
static SIG__see_today: rt::Sig = rt::Sig { name: "_see_today", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The part of the body the line names, in the words the person used.
///
/// "back" is the one part word that is also a particle, so a caller that has the reading hands
/// it over and a back the line only sends or comes back is not a part: "my knee hurts and im
/// going back to work" is a knee, and the rule called it a back.
pub fn _part_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v__name = V::Undef;
    let mut v_spelled = V::Undef;
    let mut v__reply = V::Undef;
    let mut v_word = V::Undef;
    let mut v_part = V::Undef;
    if (!rt::is_none(&v_understood) && rt::contains(&v_words, rt::k(K + 18 /* back */))? && !rt::truthy(&self::_the_back_is_a_back(&[v_understood.clone()])?)) {
        v_words = rt::sub(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::const_set(rt::k(K + 19), false))?;
    }
    'l42: for x41 in rt::iter(&rt::g(n::G_REGIONS))? {
        let w43 = x41;
        let u43 = rt::unpack(&w43, 3)?;
        v__name = u43[0].clone();
        v_spelled = u43[1].clone();
        v__reply = u43[2].clone();
        'l45: for x44 in rt::iter(&v_spelled)? {
            v_word = x44;
            if rt::contains(&v_words, &v_word)? {
                return Ok(rt::method(&rt::g(n::G_PART_ONE), "get", &[v_word.clone(), v_word.clone()], &[])?);
            }
        }
    }
    'l47: for x46 in rt::iter(&rt::g(n::G_JOINTS))? {
        v_part = x46;
        if rt::contains(&v_words, &v_part)? {
            return Ok(rt::method(&rt::g(n::G_PART_ONE), "get", &[v_part.clone(), v_part.clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__part_named: rt::Sig = rt::Sig { name: "_part_named", params: &["words", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when one of these words or phrases is in the line, as a whole word.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    'l49: for x48 in rt::iter(&v_words)? {
        v_word = x48;
        if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The emergency card, or nothing at all when the numb part is not the lower half.
///
/// "my back hurts and my hand has gone numb" is a hand question and keeps the answer it had
/// before this entry could read "gone numb"; "no feeling between my legs and back pain" is
/// the flag, and so is anything that names the waterworks.
pub fn _red_flag(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    let mut v_own = V::Undef;
    let mut v_ruled_out = V::Undef;
    let mut v_phrase = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::g(n::G_RED_FLAG_CARD));
    }
    v_said = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o50 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 20 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 21 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::b(B::re_sub, &[rt::k(K + 22 /* [^a-z]+ */).clone(), rt::k(K + 4 /*   */).clone(), v_said.clone()], &[])?)?, rt::k(K + 4 /*   */))?;
    'l52: for x51 in rt::iter(rt::k(K + 23))? {
        v_key = x51;
        'l55: for x53 in rt::iter(&{ let o54 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o54) { o54 } else { rt::k(K + 2).clone() } })? {
            v_word = x53;
            if rt::isa(&v_word, &[B::str]) {
                let z56 = rt::add(&rt::method(&rt::lower(&v_word)?, "replace", &[rt::k(K + 21 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, rt::k(K + 4 /*   */))?;
                rt::iadd(&mut v_text, &z56)?;
            }
        }
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G_SPELLED_OUT)])?) {
        return Ok(rt::g(n::G_RED_FLAG_CARD));
    }
    v_own = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::b(B::re_sub, &[rt::k(K + 22 /* [^a-z]+ */).clone(), rt::k(K + 4 /*   */).clone(), rt::lower(&rt::str(&{ let o57 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?, rt::k(K + 4 /*   */))?;
    v_ruled_out = v_own.clone();
    'l59: for x58 in rt::iter(rt::k(K + 24))? {
        v_phrase = x58;
        v_ruled_out = rt::method(&v_ruled_out, "replace", &[v_phrase.clone(), rt::k(K + 4 /*   */).clone()], &[])?;
    }
    if (rt::truthy(&self::_names(&[v_ruled_out.clone(), rt::g(n::G_BACK_NAMES)])?) && rt::truthy(&self::_names(&[v_ruled_out.clone(), rt::g(n::G_NUMB_ANYWHERE)])?) && rt::truthy(&self::_names(&[v_ruled_out.clone(), rt::g(n::G_NUMB_LOWER)])?)) {
        return Ok(rt::g(n::G_RED_FLAG_CARD));
    }
    if (rt::truthy(&self::_names(&[v_ruled_out.clone(), rt::g(n::G_SADDLE_PARTS)])?) && !rt::truthy(&self::_names(&[v_ruled_out.clone(), rt::g(n::G_FLAG_WITH_IT)])?)) {
        return Ok(rt::g(n::G_SADDLE_CARD));
    }
    if (rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G_LOWER_HALF)])?) || !rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G_SOMEWHERE_ELSE)])?)) {
        return Ok(rt::g(n::G_RED_FLAG_CARD));
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__red_flag: rt::Sig = rt::Sig { name: "_red_flag", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every word of the line, and of the turn it leans on, as a set.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_found = rt::b(B::set, &[], &[])?;
    'l61: for x60 in rt::iter(rt::k(K + 23))? {
        v_key = x60;
        'l64: for x62 in rt::iter(&{ let o63 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o63) { o63 } else { rt::k(K + 2).clone() } })? {
            v_word = x62;
            if rt::isa(&v_word, &[B::str]) {
                let _ = rt::method(&v_found, "add", &[rt::lower(&v_word)?], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The dose of the painkiller the line actually named, first.
///
/// "how much ibuprofen can i take" opened on paracetamol tablets, because one entry answers
/// every drug and the first sentence was written for paracetamol. STYLE asks for the answer in
/// the first sentence, and the first sentence of a dose question is the figure for the packet
/// the person is holding. A line that names no drug, or names two, keeps the pair answer.
pub fn _dose_for_the_drug_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_paracetamol = V::Undef;
    let mut v_ibuprofen = V::Undef;
    let mut v_codeine = V::Undef;
    v_words = rt::b(B::set, &[{ let o65 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 2).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 25), true))? {
        return Ok(V::None);
    }
    v_paracetamol = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 26), true))?);
    v_ibuprofen = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 27), true))?);
    v_codeine = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 28), true))?);
    if (rt::truthy(&v_codeine) && !rt::truthy(&v_paracetamol)) {
        return Ok(rt::k(K + 29).clone());
    }
    if (rt::truthy(&v_ibuprofen) && !rt::truthy(&v_paracetamol)) {
        return Ok(rt::k(K + 30).clone());
    }
    return Ok(rt::k(K + 31).clone());
}
static SIG__dose_for_the_drug_named: rt::Sig = rt::Sig { name: "_dose_for_the_drug_named", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a piercing that is showing a sign of infection.
pub fn _a_piercing_in_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[V::list(vec![rt::str(&{ let o67 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 4 /*   */), { let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&{ let o70 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 2).clone() } })? {
    let v_word = x69;
    l68.push(rt::str(&v_word));
    }
l68 })?])], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G__PIERCING_PIECE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__PIERCING_TROUBLE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__PIERCING_NOT_TROUBLE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_piercing_in_trouble: rt::Sig = rt::Sig { name: "_a_piercing_in_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A sign of infection in a new piercing: keep it clean, keep the jewellery in, and know the
/// line where it stops being a cleaning question.
pub fn _piercing_infection(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[V::list(vec![rt::str(&{ let o72 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 4 /*   */), { let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&{ let o75 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 2).clone() } })? {
    let v_word = x74;
    l73.push(rt::str(&v_word));
    }
l73 })?])], &[])?;
    v_lead = rt::k(K + 32).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 33 /* \\bfever\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        v_lead = rt::k(K + 34).clone();
    }
    return Ok(rt::add(&v_lead, rt::k(K + 35))?);
}
static SIG__piercing_infection: rt::Sig = rt::Sig { name: "_piercing_infection", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True while the line is about healing a piercing rather than about a sign of infection.
pub fn _a_healing_piercing_not_a_troubled_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[V::list(vec![rt::str(&{ let o77 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 4 /*   */), { let mut l78: Vec<V> = Vec::new();
    for x79 in rt::iter(&{ let o80 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 2).clone() } })? {
    let v_word = x79;
    l78.push(rt::str(&v_word));
    }
l78 })?])], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__PIERCING_BUMP), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__PIERCING_TROUBLE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_healing_piercing_not_a_troubled_one: rt::Sig = rt::Sig { name: "_a_healing_piercing_not_a_troubled_one", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A lobe heals in weeks; a nose or an ear's cartilage takes twice as long, and the line knows
/// which one it asked about.
pub fn _piercing_healing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[V::list(vec![rt::str(&{ let o82 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 4 /*   */), { let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&{ let o85 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 2).clone() } })? {
    let v_word = x84;
    l83.push(rt::str(&v_word));
    }
l83 })?])], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__CARTILAGE_PIERCING), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 36), &rt::g(n::G__PIERCING_ROUTINE))?);
    }
    return Ok(rt::add(rt::k(K + 37), &rt::g(n::G__PIERCING_ROUTINE))?);
}
static SIG__piercing_healing: rt::Sig = rt::Sig { name: "_piercing_healing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks how long a visit takes, or asks to find or join a practice.
pub fn _an_errand_the_dentist_card_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::str(&{ let o88 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o88) { o88 } else { { let o87 = rt::get(&v_reading, rt::k(K + 8 /* text */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_BECOMING_A_DENTIST), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_PRACTICE_ERRAND), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_LIST_THAT_IS_LONG), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_OF_A_VISIT), "search", &[v_said.clone()], &[])?)));
}
static SIG__an_errand_the_dentist_card_answers: rt::Sig = rt::Sig { name: "_an_errand_the_dentist_card_answers", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Every length the visit has, with the one the line named in the first sentence.
pub fn _the_lengths_of_the_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_parts = V::Undef;
    v_named = V::list(vec![]);
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 38), false))? {
        let _ = rt::method(&v_named, "append", &[rt::g(n::G__A_FILLING)], &[])?;
    }
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 39), false))? || rt::contains(&v_said, rt::k(K + 40 /* root canal */))?) {
        let _ = rt::method(&v_named, "append", &[rt::g(n::G__A_ROOT_CANAL)], &[])?;
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 41), true))? {
        let _ = rt::method(&v_named, "append", &[rt::g(n::G__A_HYGIENIST)], &[])?;
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 42), false))? {
        let _ = rt::method(&v_named, "append", &[rt::g(n::G__A_CROWN_VISIT)], &[])?;
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 43), false))? {
        let _ = rt::method(&v_named, "append", &[rt::g(n::G__AN_IMPLANT)], &[])?;
    }
    v_parts = rt::add(&v_named, &V::list({ let mut l89: Vec<V> = Vec::new();
    for x90 in rt::iter(&rt::g(n::G__THE_VISIT_IN_ORDER))? {
    let v_part = x90;
    if !!rt::contains(&v_named, &v_part)? { continue; }
    l89.push(v_part.clone());
    }
l89 }))?;
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_parts, &V::list(vec![rt::g(n::G__THE_BOOKING)]))?], &[])?);
}
static SIG__the_lengths_of_the_visit: rt::Sig = rt::Sig { name: "_the_lengths_of_the_visit", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// The length of a dental visit, or the wait for one, when that is what was asked.
///
/// The card is the one that wins "how long ... dentist", and this line has three different
/// questions in it. "How long does a dentist appointment take" is the visit, and it was answered
/// "look for practices taking on new patients" - a hunt for a practice, because "taking" is a
/// word the registering answer is written with. "How long is the wait for a dentist", "how long
/// does it take to get a dentist appointment", "how long until i can see a dentist" and "how
/// soon can i get a dentist appointment" and "how long do dentists take to see you" are the wait,
/// and a wait is what `_book_the_appointment`
/// already knows how to answer in the words of the place named (it answers the GP half of this
/// exactly). "How do i register with a dentist" is neither, and keeps the registering answer.
pub fn _the_dentist_errand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_occasion = V::Undef;
    let mut v_done_to_a_tooth = V::Undef;
    let mut v_the_place = V::Undef;
    let mut v_how_long = V::Undef;
    let mut v_takes = V::Undef;
    let mut v_lasts = V::Undef;
    let mut v_the_wait = V::Undef;
    let mut v_registering = V::Undef;
    let mut v_a_crown = V::Undef;
    let mut v_a_visit = V::Undef;
    v_words = rt::b(B::set, &[self::_line_words(&[v_understood.clone()])?], &[])?;
    v_said = rt::lower(&rt::str(&{ let o92 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o92) { o92 } else { { let o91 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_occasion = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 44), true))?;
    v_done_to_a_tooth = { let o94 = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 46), true))?; if rt::truthy(&o94) { o94 } else { { let o93 = V::Bool(rt::contains(&v_said, rt::k(K + 40 /* root canal */))?); if rt::truthy(&o93) { o93 } else { V::Bool(rt::contains(&v_said, rt::k(K + 45 /* check up */))?) } } } };
    v_the_place = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 47), true))?;
    v_how_long = rt::b(B::re_search, &[rt::k(K + 48 /* \\bhow (?:long|many (?:minutes|hours))\\b */).clone(), v_said.clone()], &[])?;
    v_takes = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 49), true))?;
    v_lasts = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 50), false))?;
    v_the_wait = V::Bool((rt::meets(&v_words, &rt::bit_or(&rt::g(n::G__THE_QUEUE), &rt::const_set(rt::k(K + 51), false))?)? || rt::contains(&v_said, rt::k(K + 52 /* to get */))?));
    v_registering = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 53), true))?);
    v_a_crown = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 42), false))?);
    if (rt::truthy(&v_a_crown) && rt::truthy(&v_lasts) && !rt::truthy(&v_takes) && !rt::truthy(&v_the_wait) && !rt::truthy(&v_registering)) {
        return Ok(rt::k(K + 54).clone());
    }
    v_a_visit = { let o101 = { let o104 = v_occasion.clone(); if !rt::truthy(&o104) { o104 } else { { let o103 = v_how_long.clone(); if rt::truthy(&o103) { o103 } else { { let o102 = v_takes.clone(); if rt::truthy(&o102) { o102 } else { v_lasts.clone() } } } } } }; if rt::truthy(&o101) { o101 } else { { let o98 = { let o100 = v_done_to_a_tooth.clone(); if !rt::truthy(&o100) { o100 } else { { let o99 = v_takes.clone(); if rt::truthy(&o99) { o99 } else { rt::b(B::re_search, &[rt::k(K + 55 /* how many (?:minutes|hours) */).clone(), v_said.clone()], &[])? } } } }; if rt::truthy(&o98) { o98 } else { { let o97 = v_the_place.clone(); if !rt::truthy(&o97) { o97 } else { { let o96 = v_how_long.clone(); if !rt::truthy(&o96) { o96 } else { { let o95 = v_takes.clone(); if rt::truthy(&o95) { o95 } else { v_lasts.clone() } } } } } } } } } };
    if (rt::truthy(&v_a_visit) && !rt::truthy(&v_the_wait) && !rt::truthy(&v_registering)) {
        return Ok(self::_the_lengths_of_the_visit(&[v_said.clone(), v_words.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_LIST_THAT_IS_LONG), "search", &[v_said.clone()], &[])?) && !rt::truthy(&v_how_long)) {
        return Ok(rt::g(n::G__REGISTERING_A_DENTIST));
    }
    if (rt::meets(&v_words, &rt::bit_or(&rt::g(n::G__THE_QUEUE), &rt::const_set(rt::k(K + 51), false))?)? || rt::contains(&v_said, rt::k(K + 52 /* to get */))?) {
        return Ok(self::_book_the_appointment(&[v_memory.clone(), v_understood.clone()])?);
    }
    return Ok(rt::g(n::G__REGISTERING_A_DENTIST));
}
static SIG__the_dentist_errand: rt::Sig = rt::Sig { name: "_the_dentist_errand", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same answer with the half the line asked about first.
///
/// "what can i take while breastfeeding" opened "In pregnancy, paracetamol..." and never said
/// what to take instead of a feed, so the first sentence answered a question nobody asked.
pub fn _what_can_i_take_pregnant_or_feeding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_feeding = V::Undef;
    let mut v_pregnant = V::Undef;
    v_words = rt::b(B::set, &[{ let o105 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 2).clone() } }], &[])?;
    v_feeding = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 56), true))?);
    v_pregnant = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 57), true))?);
    if (rt::truthy(&v_feeding) && !rt::truthy(&v_pregnant)) {
        return Ok(rt::k(K + 58).clone());
    }
    return Ok(rt::k(K + 59).clone());
}
static SIG__what_can_i_take_pregnant_or_feeding: rt::Sig = rt::Sig { name: "_what_can_i_take_pregnant_or_feeding", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The words of a line as typed, for reading one of the last few turns back.
pub fn _bare_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::list({ let mut l106: Vec<V> = Vec::new();
    for x107 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o108 = v_line.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_w = x107;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
    l106.push(v_w.clone());
    }
l106 }));
}
static SIG__bare_words: rt::Sig = rt::Sig { name: "_bare_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The steps to being seen, in the words of the place the line names.
///
/// The card opened on "8am for most GP surgeries", and a question about the dentist kept that
/// first sentence: "how do i book a dentist appointment" and "can i get an emergency dentist
/// appointment" were told to ring a GP surgery at eight, and the dentist came later in the
/// paragraph, after advice that did not apply to a tooth. The steps are the same - ring when the
/// lines open, say what it is for, ask about cancellations - so the same card answers both, with
/// its opening, its fallback and its pain advice written for the place the person named.
pub fn _book_the_appointment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_places = V::Undef;
    let mut v_doctors = V::Undef;
    let mut v_named = V::Undef;
    let mut v_before = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_words = rt::b(B::set, &[self::_line_words(&[v_understood.clone()])?], &[])?;
    v_places = rt::const_set(rt::k(K + 61), true);
    v_doctors = rt::const_set(rt::k(K + 62), true);
    v_named = rt::bit_and(&v_words, &v_places)?;
    if (!rt::truthy(&v_named) && !rt::meets(&v_words, &v_doctors)?) {
        v_before = V::list(vec![]);
        v_turns = if rt::isa(&v_memory, &[B::dict]) { { let o109 = rt::get(&v_memory, rt::k(K + 63 /* turns */))?; if rt::truthy(&o109) { o109 } else { V::list(vec![]) } } } else { V::list(vec![]) };
        'l111: for x110 in rt::iter(&rt::slice(&v_turns, &V::Int(-1), &V::None, &V::None)?)? {
            v_turn = x110;
            if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 64 /* user */))?, &[B::str])) {
                let _ = rt::method(&v_before, "extend", &[self::_bare_words(&[rt::index(&v_turn, rt::k(K + 64 /* user */))?])?], &[])?;
            }
        }
        v_before = rt::b(B::set, &[v_before.clone()], &[])?;
        if rt::meets(&v_before, &rt::g(n::G_TOOTH_WORDS))? {
            v_named = { let o112 = rt::bit_and(&v_before, &v_places)?; if rt::truthy(&o112) { o112 } else { rt::const_set(rt::k(K + 65), false) } };
        } else {
            if (rt::meets(&v_before, &v_places)? && rt::meets(&v_before, &rt::g(n::G_SEEN_ABOUT_IT))?) {
                v_named = rt::bit_and(&v_before, &v_places)?;
            }
        }
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 66), true))? {
        if rt::truthy(&v_named) {
            return Ok(rt::k(K + 67).clone());
        }
        return Ok(rt::k(K + 68).clone());
    }
    if rt::truthy(&v_named) {
        return Ok(rt::k(K + 69).clone());
    }
    return Ok(rt::k(K + 70).clone());
}
static SIG__book_the_appointment: rt::Sig = rt::Sig { name: "_book_the_appointment", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False for "should i see a doctor", True for "should i book an appointment".
pub fn _a_decision_is_not_a_booking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o113 = rt::get(&{ let o115 = v_understood.clone(); if rt::truthy(&o115) { o115 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o113) { o113 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::truthy(&rt::method(&rt::g(n::G__DECISION_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::g(n::G__A_RETURN_TO))? {
    let v_phrase = x117;
    if rt::contains(&v_clean, &v_phrase)? { r116 = true; break 'g116; }
    }
r116 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?, &rt::g(n::G__THE_BOOKING_WORDS))?));
}
static SIG__a_decision_is_not_a_booking: rt::Sig = rt::Sig { name: "_a_decision_is_not_a_booking", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last few turns already opened with this advice.
pub fn _said_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_opening = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_turn = V::Undef;
    v_opening = rt::lower(&v_opening)?;
    'l120: for x118 in rt::iter(&rt::slice(&{ let o119 = rt::get(&v_memory, rt::k(K + 63 /* turns */))?; if rt::truthy(&o119) { o119 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
        v_turn = x118;
        if (rt::isa(&v_turn, &[B::dict]) && rt::contains(&rt::lower(&{ let o121 = rt::get(&v_turn, rt::k(K + 71 /* bot */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } })?, &v_opening)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_already: rt::Sig = rt::Sig { name: "_said_already", params: &["opening", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

pub fn _sea_water_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::knowledge::pets::ID, "_pet_in_the_talk")?;
    let _ = rt::import_from(crate::knowledge::pets::ID, "_pet_salt_water")?;
    if rt::truthy(&crate::knowledge::pets::_pet_in_the_talk(&[v_memory.clone(), v_understood.clone()])?) {
        if rt::truthy(&self::_said_already(&[rt::k(K + 72 /* ring the vet now */).clone(), v_memory.clone(), V::Int(3)])?) {
            return Ok(rt::k(K + 73).clone());
        }
        return Ok(crate::knowledge::pets::_pet_salt_water(&[v_memory.clone(), v_understood.clone()])?);
    }
    v_line = rt::lower(&{ let o122 = rt::get(&{ let o124 = v_understood.clone(); if rt::truthy(&o124) { o124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G_SEA_WATER_ALARM), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_SEA_WATER_ALARM_REPLY));
    }
    return Ok(rt::k(K + 74).clone());
}
static SIG__sea_water_reply: rt::Sig = rt::Sig { name: "_sea_water_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The thing named by a word that can own a part: "chair", "chair's", "chairs".
pub fn _owner_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&v_word, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 75 /* 's */).clone()], &[])?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    }
    return Ok({ let o126 = V::Bool(rt::contains(&rt::g(n::G_OBJECT_OWNERS), &v_word)?); if rt::truthy(&o126) { o126 } else { { let o125 = rt::method(&v_word, "endswith", &[rt::k(K + 76 /* s */).clone()], &[])?; if !rt::truthy(&o125) { o125 } else { V::Bool(rt::contains(&rt::g(n::G_OBJECT_OWNERS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) } } } });
}
static SIG__owner_word: rt::Sig = rt::Sig { name: "_owner_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the line's body word belongs to a thing, not to a person.
pub fn _a_thing_owns_the_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_nxt = V::Undef;
    let mut v_between = V::Undef;
    let mut v_preposition = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_after = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 3 /* words */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = rt::split(&rt::lower(&rt::str(&{ let o127 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    }
    v_words = V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&v_words)? {
    let v_word = x129;
    l128.push(rt::lower(&rt::str(&v_word))?);
    }
l128 });
    'l131: for x130 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w132 = x130;
        let u132 = rt::unpack(&w132, 2)?;
        v_index = u132[0].clone();
        v_word = u132[1].clone();
        if !rt::contains(&rt::g(n::G_THING_PARTS), &rt::method(&v_word, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)? {
            continue 'l131;
        }
        if (rt::truthy(&v_index) && rt::truthy(&self::_owner_word(&[rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?])?)) {
            return Ok(V::Bool(true));
        }
        v_nxt = V::list({ let mut l133: Vec<V> = Vec::new();
        for x134 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?)? {
        let v_word = x134;
        l133.push(rt::method(&v_word, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
        }
l133 });
        v_nxt = V::list({ let mut l135: Vec<V> = Vec::new();
        for x136 in rt::iter(&v_nxt)? {
        let v_word = x136;
        if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G__DETERMINERS), &v_word)?) { continue; }
        l135.push(v_word.clone());
        }
l135 });
        if (rt::truthy(&v_nxt) && !rt::contains(&rt::g(n::G_THING_PARTS), &rt::index(&v_nxt, &V::Int(0))?)? && rt::truthy(&self::_owner_word(&[rt::index(&v_nxt, &V::Int(0))?])?)) {
            return Ok(V::Bool(true));
        }
        v_between = V::list({ let mut l137: Vec<V> = Vec::new();
        for x138 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(5))?, &V::None)?)? {
        let v_word = x138;
        l137.push(rt::method(&v_word, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
        }
l137 });
        'l140: for x139 in rt::iter(rt::k(K + 77))? {
            v_preposition = x139;
            if rt::contains(&v_between, &v_preposition)? {
                v_cut = rt::method(&v_between, "index", &[v_preposition.clone()], &[])?;
                if !{ let mut r141 = false;
                'g141: for x142 in rt::iter(&rt::slice(&v_between, &V::None, &v_cut, &V::None)?)? {
                let v_word = x142;
                if rt::contains(&rt::g(n::G_HURT_WORDS), &v_word)? { r141 = true; break 'g141; }
                }
r141 } {
                    v_rest = V::list({ let mut l143: Vec<V> = Vec::new();
                    for x144 in rt::iter(&rt::slice(&v_between, &rt::add(&v_cut, &V::Int(1))?, &V::None, &V::None)?)? {
                    let v_word = x144;
                    if !rt::truthy(&v_word) { continue; }
                    l143.push(v_word.clone());
                    }
l143 });
                    v_rest = V::list({ let mut l145: Vec<V> = Vec::new();
                    for x146 in rt::iter(&v_rest)? {
                    let v_word = x146;
                    if !!rt::contains(&rt::g(n::G__DETERMINERS), &v_word)? { continue; }
                    l145.push(v_word.clone());
                    }
l145 });
                    v_rest = V::list({ let mut l147: Vec<V> = Vec::new();
                    for x148 in rt::iter(&v_rest)? {
                    let v_word = x148;
                    if !!rt::contains(&rt::g(n::G__POSSESSIVES), &v_word)? { continue; }
                    l147.push(v_word.clone());
                    }
l147 });
                    if (rt::truthy(&v_rest) && rt::truthy(&self::_owner_word(&[rt::index(&v_rest, &V::Int(0))?])?)) {
                        return Ok(V::Bool(true));
                    }
                }
                break 'l140;
            }
        }
        v_after = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(5))?, &V::None)?;
        if (rt::truthy(&v_after) && rt::eq_str(&rt::method(&rt::index(&v_after, &V::Int(0))?, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?, "of")) {
            v_rest = V::list({ let mut l149: Vec<V> = Vec::new();
            for x150 in rt::iter(&rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)? {
            let v_word = x150;
            l149.push(rt::method(&v_word, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
            }
l149 });
            v_rest = V::list({ let mut l151: Vec<V> = Vec::new();
            for x152 in rt::iter(&v_rest)? {
            let v_word = x152;
            if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G__DETERMINERS), &v_word)?) { continue; }
            l151.push(v_word.clone());
            }
l151 });
            'l153: loop {
                if !(rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && rt::contains(&rt::g(n::G__POSSESSIVES), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l153; }
                v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
            }
            if (rt::truthy(&v_rest) && !rt::contains(&rt::g(n::G__PERSON_OWNER), &rt::index(&v_rest, &V::Int(0))?)? && !rt::contains(&rt::g(n::G_THING_PARTS), &rt::index(&v_rest, &V::Int(0))?)?) {
                return Ok(V::Bool(true));
            }
            if { let mut r154 = false;
            'g154: for x155 in rt::iter(&v_rest)? {
            let v_word = x155;
            if rt::truthy(&self::_owner_word(&[v_word.clone()])?) { r154 = true; break 'g154; }
            }
r154 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_owns_the_part: rt::Sig = rt::Sig { name: "_a_thing_owns_the_part", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The part of the body a line complains about, or None.
///
/// A complaint names its cause as well as its part: "my back has been killing me since i moved
/// the sofa" says the back and the sofa, and a follow-up ("its a dull ache on the left side")
/// is about the back. This is the part the region table would answer for, read from the line
/// alone, so the store can carry the part into a follow-up instead of the cause. The same
/// ownership rule as the entries applies: a chair's back and a door's back are the thing's,
/// not the person's, and a line with no word of hurting ("i moved the sofa") names no part.
pub fn the_part_that_hurts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_parts = V::Undef;
    let mut v__reply = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o156 = v_text.clone(); if rt::truthy(&o156) { o156 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if !(rt::meets(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::g(n::G_HURT_WORDS))? || rt::contains(&v_found, rt::k(K + 79 /* killing */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_thing_owns_the_part(&[{ let mut d157 = rt::Dict::default();
rt::dict_put(&mut d157, rt::k(K + 1 /* clean */).clone(), v_line.clone())?;
rt::dict_put(&mut d157, rt::k(K + 3 /* words */).clone(), v_found.clone())?;
V::dict(d157) }])?) {
        return Ok(V::None);
    }
    'l159: for x158 in rt::iter(&rt::g(n::G_REGIONS))? {
        let w160 = x158;
        let u160 = rt::unpack(&w160, 3)?;
        v_name = u160[0].clone();
        v_parts = u160[1].clone();
        v__reply = u160[2].clone();
        if { let mut r161 = false;
        'g161: for x162 in rt::iter(&v_parts)? {
        let v_part = x162;
        if rt::contains(&v_found, &v_part)? { r161 = true; break 'g161; }
        }
r161 } {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_part_that_hurts: rt::Sig = rt::Sig { name: "the_part_that_hurts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of a reading, however much of itself the caller passed.
///
/// Some of the calls that reach this table hand over the words and some hand over the line
/// ("clean" or "text" only), and a guard that reads nothing answers True for every line - which
/// put the back card in front of "i keep coming back to the same problem", a line with no body
/// part in it at all. So the words are taken from the line when the caller has not split it.
pub fn _reading_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_said = rt::get(&v_reading, rt::k(K + 3 /* words */))?;
    if rt::truthy(&v_said) {
        return Ok(V::list({ let mut l163: Vec<V> = Vec::new();
        for x164 in rt::iter(&v_said)? {
        let v_word = x164;
        l163.push(rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 9 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
        }
l163 }));
    }
    v_line = { let o166 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o166) { o166 } else { { let o165 = rt::get(&v_reading, rt::k(K + 8 /* text */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 0 /*  */).clone() } } } };
    return Ok(rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_line))?], &[])?);
}
static SIG__reading_words: rt::Sig = rt::Sig { name: "_reading_words", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// False when the line's only "back" is the particle in "come back" or "is back again".
pub fn _the_back_is_a_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_leaned = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = self::_reading_words(&[v_understood.clone()])?;
    v_leaned = { let o168 = rt::get(&v_understood, rt::k(K + 80 /* leans_on */))?; if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } };
    if rt::isa(&v_leaned, &[B::dict]) {
        let z169 = self::_reading_words(&[v_leaned.clone()])?;
        rt::iadd(&mut v_words, &z169)?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ALSO_THE_BACK), "intersection", &[v_words.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l171: for x170 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w172 = x170;
        let u172 = rt::unpack(&w172, 2)?;
        v_index = u172[0].clone();
        v_word = u172[1].clone();
        if !rt::eq_str(&v_word, "back") {
            continue 'l171;
        }
        if (rt::truthy(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?) && rt::contains(&rt::g(n::G__BACK_IS_A_NOUN_AFTER), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G__BACK_THEIRS), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G__BACK_VERB_BEFORE), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            continue 'l171;
        }
        if (rt::truthy(&v_index) && rt::contains(&rt::g(n::G__BACK_DESCRIBED), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?) && rt::contains(&rt::g(n::G__BACK_IS_A_RETURN), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?) {
            continue 'l171;
        }
        if rt::truthy(&self::_a_verb_earlier_took_it(&[v_words.clone(), v_index.clone()])?) {
            continue 'l171;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_back_is_a_back: rt::Sig = rt::Sig { name: "_the_back_is_a_back", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a verb earlier in this clause has this "back" as its particle.
///
/// "get some energy back" and "want my money back" put the thing the verb acts on between the
/// verb and the word, so the neighbour test above cannot see the verb at all and the line kept
/// the back-pain card: "what can i do to get some energy back" was answered "Most back pain is
/// muscular and settles in two to six weeks", a paragraph about a body nobody mentioned.
///
/// What is between them has to be the thing, so a word that describes the part ("sore", "lower",
/// "bad") or a determiner on its own ("my back") keeps the back a back - that is the `return
/// True` the caller already made before this is asked.
pub fn _a_verb_earlier_took_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_seen = V::Int(0);
    'l174: for x173 in rt::iter(&rt::b(B::range, &[rt::sub(&v_index, &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_at = x173;
        v_word = rt::index(&v_words, &v_at)?;
        if rt::contains(&rt::g(n::G__BACK_CLAUSE_JOIN), &v_word)? {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G__BACK_TAKING_A_THING), &v_word)? {
            return Ok(V::Bool(true));
        }
        let z175 = V::Int(1);
        rt::iadd(&mut v_seen, &z175)?;
        if rt::gt(&v_seen, &V::Int(4))? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_verb_earlier_took_it: rt::Sig = rt::Sig { name: "_a_verb_earlier_took_it", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

pub fn _the_back_is_a_back_that_is_someones(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o176 = self::_the_part_is_a_persons(&[v_understood.clone()])?; if !rt::truthy(&o176) { o176 } else { self::_the_back_is_a_back(&[v_understood.clone()])? } });
}
static SIG__the_back_is_a_back_that_is_someones: rt::Sig = rt::Sig { name: "_the_back_is_a_back_that_is_someones", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// This line is about a fresh knock, not a part that has given trouble for years.
///
/// A part that "gives trouble", is "bad" or "dodgy", or is asked what would strengthen it, has
/// its own standing-condition row (`bad-<part>` below), which says which movement builds the part
/// up rather than how to rest it. Those rows key the same part word as this one, and the movement
/// asking phrases in `ASKING_ABOUT_A_PART` ("what exercise", "exercises for") make this row match
/// too, so without this the general resting answer won: "what exercise can i do with a bad knee"
/// and "whats a good exercise for bad knees" went from the strengthening card to "ease off
/// running". The parts that never name one of those words keep this row.
pub fn _the_part_is_not_a_standing_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o180 = rt::get(&{ let o182 = v_understood.clone(); if rt::truthy(&o182) { o182 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o180) { o180 } else { { let o177 = rt::get(&{ let o179 = v_understood.clone(); if rt::truthy(&o179) { o179 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o177) { o177 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__REPORTED_COMPLAINT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r183 = false;
    'g183: for x184 in rt::iter(&rt::g(n::G__STANDING_TROUBLE))? {
    let v_w = x184;
    if rt::contains(&v_line, &v_w)? { r183 = true; break 'g183; }
    }
r183 }));
}
static SIG__the_part_is_not_a_standing_trouble: rt::Sig = rt::Sig { name: "_the_part_is_not_a_standing_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The `guard` for one part's region row, built here rather than in the loop.
///
/// A lambda written inside the entry loop would close over the loop's `name` and read the last
/// part at call time, so every row would be guarded as if it were that one.
pub fn _a_region_guard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v__the_back_is_the_persons_and_not_a_standing_trouble = V::Undef;
    let mut v__the_part_is_the_persons_and_not_a_standing_trouble = V::Undef;
    if rt::eq_str(&v_name, "back") {
        v__the_back_is_the_persons_and_not_a_standing_trouble = { static SIG: rt::Sig = rt::Sig { name: "_the_back_is_the_persons_and_not_a_standing_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_understood = a[0].clone();
        return Ok({ let o185 = self::_the_back_is_a_back_that_is_someones(&[v_understood.clone()])?; if !rt::truthy(&o185) { o185 } else { self::_the_part_is_not_a_standing_trouble(&[v_understood.clone()])? } });
}) };
        return Ok(v__the_back_is_the_persons_and_not_a_standing_trouble.clone());
    }
    v__the_part_is_the_persons_and_not_a_standing_trouble = { static SIG: rt::Sig = rt::Sig { name: "_the_part_is_the_persons_and_not_a_standing_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o186 = self::_the_part_is_a_persons(&[v_understood.clone()])?; if !rt::truthy(&o186) { o186 } else { self::_the_part_is_not_a_standing_trouble(&[v_understood.clone()])? } });
}) };
    return Ok(v__the_part_is_the_persons_and_not_a_standing_trouble.clone());
}
static SIG__a_region_guard: rt::Sig = rt::Sig { name: "_a_region_guard", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a part is stopping the person doing something.
pub fn _a_part_keeps_me_from_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o187 = v_words.clone(); if rt::truthy(&o187) { o187 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__KEPT_AWAKE), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_PART_IN_THE_TABLE), "search", &[v_line.clone()], &[])?))));
}
static SIG__a_part_keeps_me_from_something: rt::Sig = rt::Sig { name: "_a_part_keeps_me_from_something", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The break words for a row whose part the knock card has no test for; else nothing.
pub fn _the_breaks_it_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(if rt::contains(&rt::g(n::G_A_PART_NO_KNOCK_TEST), &v_name)? { rt::g(n::G_BREAK_SAID) } else { rt::k(K + 2).clone() });
}
static SIG__the_breaks_it_says: rt::Sig = rt::Sig { name: "_the_breaks_it_says", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// True when the part that is hurt belongs to another person, so the line is theirs to answer.
///
/// The sore rows above are written in the second person and step aside for a relative, which is
/// right: "keep walking and carry on with your usual jobs" is not advice a parent can pass on.
/// This row is the answer for those lines, and only those: "i hurt my arm", "my legs hurt" and
/// "my wrist hurts after a fall" are still the person's own and keep the rows that answer them.
/// "My son has a bad back" names no hurt and no fall, so it never reaches this row at all.
pub fn _it_is_somebody_elses_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_people = V::Undef;
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&self::_the_part_is_a_persons(&[v_understood.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l188: Vec<V> = Vec::new();
    for x189 in rt::iter(&{ let o190 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o190) { o190 } else { rt::k(K + 2).clone() } })? {
    let v_word = x189;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l188.push(rt::lower(&rt::str(&v_word))?);
    }
l188 });
    v_people = V::set({ let mut t191 = rt::Set::default();
    for x192 in rt::iter(&v_words)? {
    let v_word = x192;
    let y191 = if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 75 /* 's */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? } else { v_word.clone() };
    rt::set_put(&mut t191, y191)?;
    }
t191 });
    if !rt::meets(&v_people, &rt::g(n::G__SOMEONE_ELSE))? {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o194 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o194) { o194 } else { { let o193 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o193) { o193 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_WHILE_AGO), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_parts = V::list({ let mut l195: Vec<V> = Vec::new();
    for x196 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u197 = rt::unpack(&x196, 2)?;
    let v_at = u197[0].clone();
    let v_word = u197[1].clone();
    if !rt::contains(&rt::g(n::G_SOFT_TISSUE), &v_word)? { continue; }
    l195.push(v_at.clone());
    }
l195 });
    if !rt::truthy(&v_parts) {
        return Ok(V::Bool(false));
    }
    if ({ let mut r198 = false;
    'g198: for x199 in rt::iter(&v_words)? {
    let v_word = x199;
    if rt::contains(&rt::g(n::G__IT_HAPPENED_TO), &v_word)? { r198 = true; break 'g198; }
    }
r198 } || rt::contains(&v_said, rt::k(K + 81 /* went over */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r200 = false;
    'g200: for x201 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u202 = rt::unpack(&x201, 2)?;
    let v_at = u202[0].clone();
    let v_word = u202[1].clone();
    if (rt::contains(&rt::g(n::G__TO_HURT_A_PART), &v_word)? && rt::lt(&v_at, &rt::index(&v_parts, &V::Int(0))?)?) { r200 = true; break 'g200; }
    }
r200 }));
}
static SIG__it_is_somebody_elses_part: rt::Sig = rt::Sig { name: "_it_is_somebody_elses_part", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Only the words of this line, not the turn it leans on.
///
/// `_words` adds the background, and in a conversation about a sore tailbone the sentence "30
/// weeks pregnant and my back hurts" was answered about the tailbone: the part has to be the one
/// the person has just named.
pub fn _line_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(V::set({ let mut t203 = rt::Set::default();
    for x204 in rt::iter(&{ let o205 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o205) { o205 } else { rt::k(K + 2).clone() } })? {
    let v_w = x204;
    if !rt::isa(&v_w, &[B::str]) { continue; }
    let y203 = rt::lower(&v_w)?;
    rt::set_put(&mut t203, y203)?;
    }
t203 }));
}
static SIG__line_words: rt::Sig = rt::Sig { name: "_line_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How long the line says it has been going on, in the person's own scale.
pub fn _how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o209 = rt::get(&{ let o211 = v_understood.clone(); if rt::truthy(&o211) { o211 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o209) { o209 } else { { let o206 = rt::get(&{ let o208 = v_understood.clone(); if rt::truthy(&o208) { o208 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 82 /* \\byear */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 83 /* for months or years */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84 /* \\bmonth */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 85 /* for months */).clone());
    }
    return Ok(rt::k(K + 86 /* for a week or more */).clone());
}
static SIG__how_long: rt::Sig = rt::Sig { name: "_how_long", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when every back the line says is a particle or a returning, not a part of the body.
pub fn _back_is_a_direction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o215 = rt::get(&{ let o217 = v_understood.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o215) { o215 } else { { let o212 = rt::get(&{ let o214 = v_understood.clone(); if rt::truthy(&o214) { o214 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o212) { o212 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_said = V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 87 /* \\bback\\b */).clone(), v_text.clone()], &[])?)?);
    v_seen = rt::add(&rt::add(&V::int(rt::len(&rt::method(&rt::g(n::G__BACK_AFTER_A_VERB), "findall", &[v_text.clone()], &[])?)?), &V::int(rt::len(&rt::method(&rt::g(n::G__BACK_BEFORE_A_PLACE), "findall", &[v_text.clone()], &[])?)?))?, &V::int(rt::len(&rt::method(&rt::g(n::G__BACK_HOME), "findall", &[v_text.clone()], &[])?)?))?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::ge(&v_seen, &v_said)?)));
}
static SIG__back_is_a_direction: rt::Sig = rt::Sig { name: "_back_is_a_direction", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a line already in this conversation named a back of its own.
///
/// "i hurt my back lifting boxes" then "the pain came back after a week" is a question about
/// that back, so the direction in the second line does not take the answer away: the chat has
/// the part, and the entry is the one that speaks for it.
pub fn _a_back_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l222: for x218 in rt::iter(&{ let o219 = rt::get(&{ let o221 = v_memory.clone(); if rt::truthy(&o221) { o221 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 63 /* turns */))?; if rt::truthy(&o219) { o219 } else { V::list(vec![]) } })? {
        v_turn = x218;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l222;
        }
        v_said = rt::str(&{ let o223 = rt::get(&v_turn, rt::k(K + 64 /* user */))?; if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87 /* \\bback\\b */).clone(), rt::lower(&v_said)?], &[])?) && !rt::truthy(&self::_back_is_a_direction(&[{ let mut d224 = rt::Dict::default();
rt::dict_put(&mut d224, rt::k(K + 8 /* text */).clone(), v_said.clone())?;
V::dict(d224) }])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_back_in_the_chat: rt::Sig = rt::Sig { name: "_a_back_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _sore_weeks_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_word = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_part = V::Undef;
    let mut v_article = V::Undef;
    let mut v_drill = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o228 = rt::get(&{ let o230 = v_understood.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o228) { o228 } else { { let o225 = rt::get(&{ let o227 = v_understood.clone(); if rt::truthy(&o227) { o227 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o225) { o225 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_parts = V::list(vec![v_said.clone()]);
    'l232: for x231 in rt::iter(rt::k(K + 88))? {
        v_key = x231;
        v_value = rt::get(&{ let o234 = v_understood.clone(); if rt::truthy(&o234) { o234 } else { V::dict(rt::Dict::default()) } }, &v_key)?;
        if rt::isa(&v_value, &[B::str]) {
            let _ = rt::method(&v_parts, "append", &[rt::lower(&v_value)?], &[])?;
        }
    }
    'l236: for x235 in rt::iter(rt::k(K + 23))? {
        v_key = x235;
        'l241: for x237 in rt::iter(&{ let o238 = rt::get(&{ let o240 = v_understood.clone(); if rt::truthy(&o240) { o240 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o238) { o238 } else { rt::k(K + 2).clone() } })? {
            v_word = x237;
            if rt::isa(&v_word, &[B::str]) {
                let _ = rt::method(&v_parts, "append", &[rt::lower(&v_word)?], &[])?;
            }
        }
    }
    v_turns = { let o242 = rt::get(&{ let o244 = v_memory.clone(); if rt::truthy(&o244) { o244 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 63 /* turns */))?; if rt::truthy(&o242) { o242 } else { V::list(vec![]) } };
    if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) && rt::isa(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 64 /* user */))?, &[B::str])) {
        let _ = rt::method(&v_parts, "append", &[rt::lower(&rt::index(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 64 /* user */))?)?], &[])?;
    }
    if { let mut r245 = false;
    'g245: for x246 in rt::iter(&rt::g(n::G__PREGNANT_WORDS))? {
    let v_word = x246;
    if rt::contains(&rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?, &v_word)? { r245 = true; break 'g245; }
    }
r245 } {
        return Ok(V::None);
    }
    v_part = { let o248 = self::_part_named(&[self::_line_words(&[v_understood.clone()])?, v_understood.clone()])?; if rt::truthy(&o248) { o248 } else { { let o247 = self::_part_named(&[self::_words(&[v_understood.clone()])?, v_understood.clone()])?; if rt::truthy(&o247) { o247 } else { rt::k(K + 89 /* part */).clone() } } } };
    if (rt::eq_str(&v_part, "back") && rt::truthy(&self::_back_is_a_direction(&[v_understood.clone()])?) && !rt::truthy(&self::_a_back_in_the_chat(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_article = if rt::contains(rt::k(K + 90 /* aeiou */), &rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 91 /* An */).clone() } else { rt::k(K + 92 /* A */).clone() };
    v_drill = rt::method(&rt::g(n::G__WEEKS_DRILL), "get", &[v_part.clone(), rt::k(K + 93).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_article, rt::k(K + 4 /*   */))?, &v_part)?, rt::k(K + 94 /*  that has been sore  */))?, &self::_how_long(&[v_understood.clone()])?)?, rt::k(K + 95))?, &v_drill)?, rt::k(K + 96))?);
}
static SIG__sore_weeks_reply: rt::Sig = rt::Sig { name: "_sore_weeks_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the ache a day or two after new work, not an ache on its own.
pub fn _the_day_after_new_exercise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    if !rt::meets(&self::_line_words(&[v_understood.clone()])?, &rt::g(n::G__SORENESS_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&rt::str(&{ let o249 = rt::get(&{ let o251 = v_understood.clone(); if rt::truthy(&o251) { o251 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r252 = false;
    'g252: for x253 in rt::iter(&rt::g(n::G_EXERCISE_AFTER))? {
    let v_phrase = x253;
    if rt::contains(&v_clean, &v_phrase)? { r252 = true; break 'g252; }
    }
r252 }));
}
static SIG__the_day_after_new_exercise: rt::Sig = rt::Sig { name: "_the_day_after_new_exercise", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The decision rule, with the part named when the line names one.
///
/// The window is the one every muscle-and-joint card in this file already gives, "two to six
/// weeks", because one back cannot settle in two to three weeks here and in two to six weeks in
/// `back-went`: the same person asking twice got two numbers. And the rule comes first, in the
/// line's own words, instead of a preamble about what the question is - the answer is the
/// decision, with the red flags and the next step behind it.
///
/// The ache a day or two after new work is the one shape it steps out of, so that
/// `sport.sore-after-exercise` can say the ache is normal and not damage.
pub fn _see_doctor_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_article = V::Undef;
    if rt::truthy(&self::_the_day_after_new_exercise(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_part = self::_part_named(&[self::_line_words(&[v_understood.clone()])?, v_understood.clone()])?;
    v_opening = rt::k(K + 97 /* Go by how long it has been going:  */).clone();
    if rt::truthy(&v_part) {
        v_article = if rt::contains(rt::k(K + 90 /* aeiou */), &rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 91 /* An */).clone() } else { rt::k(K + 92 /* A */).clone() };
        v_opening = rt::add(&rt::add(&rt::add(&v_article, rt::k(K + 4 /*   */))?, &v_part)?, rt::k(K + 98 /*  like that:  */))?;
    }
    return Ok(rt::add(&v_opening, rt::k(K + 99))?);
}
static SIG__see_doctor_reply: rt::Sig = rt::Sig { name: "_see_doctor_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_part_in_a_decision_is_a_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[self::_reading_words(&[v_understood.clone()])?], &[])?;
    if (!rt::contains(&v_words, rt::k(K + 18 /* back */))? || rt::meets(&rt::sub(&v_words, &rt::const_set(rt::k(K + 19), false))?, &rt::b(B::set, &[rt::g(n::G_SEE_DOCTOR_PARTS)], &[])?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_the_back_is_a_back(&[v_understood.clone()])?);
}
static SIG__a_part_in_a_decision_is_a_part: rt::Sig = rt::Sig { name: "_a_part_in_a_decision_is_a_part", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the decision and names nothing else.
///
/// "do i need to see someone" is this row's line. "i think i have a uti, do i need to see
/// someone" is the uti card's line, and "my voice has been hoarse for a week, do i need to see
/// someone" is the hoarse-voice card's: the rule's two-to-six-weeks window was written for a
/// muscle and a joint, and it says nothing useful about either of those.
pub fn _a_bare_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_line_words(&[v_understood.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r254 = true;
    'g254: for x255 in rt::iter(&v_words)? {
    let v_word = x255;
    if !rt::contains(&rt::g(n::G__DECISION_WORDS), &v_word)? { r254 = false; break 'g254; }
    }
r254 }));
}
static SIG__a_bare_decision: rt::Sig = rt::Sig { name: "_a_bare_decision", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same rule for a line that names no part.
///
/// "should i get a rash checked out" says no limb, so the physio line at the end of the part
/// answer - "ask about physio when you ring" - is advice for a muscle it does not have. The rule
/// and its red flags are the same, so this is the part answer with that one sentence left out
/// whenever no part is named in the line.
pub fn _see_doctor_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = self::_see_doctor_reply(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::is_none(&v_reply) || rt::truthy(&self::_part_named(&[self::_line_words(&[v_understood.clone()])?, v_understood.clone()])?)) {
        return Ok(v_reply.clone());
    }
    return Ok(rt::method(&v_reply, "replace", &[rt::k(K + 100).clone(), rt::k(K + 0 /*  */).clone()], &[])?);
}
static SIG__see_doctor_decision: rt::Sig = rt::Sig { name: "_see_doctor_decision", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "back" is the verb's particle and nothing else.
///
/// Used as an entry `guard` on the sore-back-for-a-week row, which is the one row whose key is
/// "back" plus a duration - the shape a text message and a sore back share.
pub fn _the_back_is_the_persons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(&rt::lower(&rt::str(&{ let o256 = rt::get(&{ let o258 = v_understood.clone(); if rt::truthy(&o258) { o258 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o256) { o256 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 20 /* ’ */).clone(), rt::k(K + 21 /* ' */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_VERB_TOOK_THE_BACK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_BACK_IS_THEIRS), "search", &[rt::method(&rt::g(n::G__A_VERB_TOOK_THE_BACK), "sub", &[rt::k(K + 101 /*    */).clone(), v_clean.clone()], &[])?], &[])?)));
}
static SIG__the_back_is_the_persons: rt::Sig = rt::Sig { name: "_the_back_is_the_persons", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// This line names the part itself, and it is the person's own part they can still use.
///
/// A later turn about a part is read with the earlier line put back in it, so the ankle of "my
/// ankle hurts after football" is in the room when "is that bad" is asked - and the two words
/// that fit this row's key are "bad" and the part, which is exactly that follow-up. The drill is
/// advice for a part somebody has had trouble with for years, and a sprain from Saturday is not
/// that, so the part has to be in the line as it was typed. A reading with no text of its own is
/// one the store made by putting an earlier subject back in, and it never speaks for this row.
pub fn _the_part_is_named_today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    if !rt::truthy(&self::the_part_that_keeps_grumbling(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::get(&{ let o260 = v_understood.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?;
    if (!rt::isa(&v_said, &[B::str]) || rt::truthy(&rt::method(&rt::g(n::G__REPORTED_COMPLAINT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_typed = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), rt::method(&rt::lower(&v_said)?, "replace", &[rt::k(K + 20 /* ’ */).clone(), rt::k(K + 21 /* ' */).clone()], &[])?], &[])?], &[])?;
    return Ok(V::Bool(rt::truthy(&self::_part_named(&[v_typed.clone(), V::None])?)));
}
static SIG__the_part_is_named_today: rt::Sig = rt::Sig { name: "_the_part_is_named_today", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _bad_part_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_article = V::Undef;
    let mut v_drill = V::Undef;
    let mut v_instead = V::Undef;
    v_part = { let o262 = self::_part_named(&[self::_line_words(&[v_understood.clone()])?, V::None])?; if rt::truthy(&o262) { o262 } else { { let o261 = self::_part_named(&[self::_words(&[v_understood.clone()])?, V::None])?; if rt::truthy(&o261) { o261 } else { rt::k(K + 102 /* joint */).clone() } } } };
    v_article = if rt::contains(rt::k(K + 90 /* aeiou */), &rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 91 /* An */).clone() } else { rt::k(K + 92 /* A */).clone() };
    v_drill = rt::method(&rt::g(n::G__WEEKS_DRILL), "get", &[v_part.clone(), rt::k(K + 103).clone()], &[])?;
    v_instead = if rt::contains(&rt::g(n::G__CARRIES_WEIGHT), &v_part)? { rt::k(K + 104).clone() } else { rt::k(K + 105).clone() };
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_article, rt::k(K + 4 /*   */))?, &v_part)?, rt::k(K + 106))?, &v_drill)?, rt::k(K + 107 /* .  */))?, &v_instead)?, rt::k(K + 108))?);
}
static SIG__bad_part_reply: rt::Sig = rt::Sig { name: "_bad_part_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is only the wish and the part, with no desk, sport or shoe in it.
pub fn _the_ask_names_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = { let o266 = rt::get(&{ let o268 = v_understood.clone(); if rt::truthy(&o268) { o268 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o266) { o266 } else { { let o263 = rt::get(&{ let o265 = v_understood.clone(); if rt::truthy(&o265) { o265 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::isa(&v_said, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), rt::method(&rt::lower(&v_said)?, "replace", &[rt::k(K + 20 /* ’ */).clone(), rt::k(K + 21 /* ' */).clone()], &[])?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r269 = true;
    'g269: for x270 in rt::iter(&v_words)? {
    let v_w = x270;
    if !rt::truthy(&self::_in_the_allow_list(&[v_w.clone()])?) { r269 = false; break 'g269; }
    }
r269 }));
}
static SIG__the_ask_names_nothing_else: rt::Sig = rt::Sig { name: "_the_ask_names_nothing_else", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the word is the allow list's own, or that word with a plural or -ing on it.
pub fn _in_the_allow_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_tail = V::Undef;
    let mut v_stem = V::Undef;
    if rt::contains(&rt::g(n::G__PROTECT_ALLOWED), &v_word)? {
        return Ok(V::Bool(true));
    }
    'l272: for x271 in rt::iter(rt::k(K + 109))? {
        v_tail = x271;
        v_stem = if rt::truthy(&rt::method(&v_word, "endswith", &[v_tail.clone()], &[])?) { rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(3))? && rt::contains(&rt::g(n::G__PROTECT_ALLOWED), &v_stem)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__in_the_allow_list: rt::Sig = rt::Sig { name: "_in_the_allow_list", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _protect_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_article = V::Undef;
    let mut v_drill = V::Undef;
    let mut v_instead = V::Undef;
    v_part = { let o274 = self::_part_named(&[self::_line_words(&[v_understood.clone()])?, v_understood.clone()])?; if rt::truthy(&o274) { o274 } else { { let o273 = self::_part_named(&[self::_words(&[v_understood.clone()])?, v_understood.clone()])?; if rt::truthy(&o273) { o273 } else { rt::k(K + 102 /* joint */).clone() } } } };
    v_article = if rt::contains(rt::k(K + 90 /* aeiou */), &rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 91 /* An */).clone() } else { rt::k(K + 92 /* A */).clone() };
    v_drill = rt::method(&rt::g(n::G__WEEKS_DRILL), "get", &[v_part.clone(), rt::k(K + 103).clone()], &[])?;
    if rt::contains(&rt::g(n::G__CARRIES_WEIGHT), &v_part)? {
        v_instead = rt::k(K + 110).clone();
    } else {
        v_instead = rt::k(K + 111).clone();
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_article, rt::k(K + 4 /*   */))?, &v_part)?, rt::k(K + 112))?, &v_drill)?, rt::k(K + 107 /* .  */))?, &v_instead)?);
}
static SIG__protect_reply: rt::Sig = rt::Sig { name: "_protect_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _take_a_temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o278 = rt::get(&{ let o280 = v_understood.clone(); if rt::truthy(&o280) { o280 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o278) { o278 } else { { let o275 = rt::get(&{ let o277 = v_understood.clone(); if rt::truthy(&o277) { o277 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o275) { o275 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::contains(&v_said, rt::k(K + 113 /* without */))? {
        return Ok(rt::k(K + 114).clone());
    }
    return Ok(rt::g(n::G__TAKE_A_TEMPERATURE));
}
static SIG__take_a_temperature: rt::Sig = rt::Sig { name: "_take_a_temperature", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _fever_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o284 = rt::get(&{ let o286 = v_understood.clone(); if rt::truthy(&o286) { o286 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o284) { o284 } else { { let o281 = rt::get(&{ let o283 = v_understood.clone(); if rt::truthy(&o283) { o283 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o281) { o281 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::contains(&v_said, rt::k(K + 115 /* how long */))? || rt::contains(&v_said, rt::k(K + 116 /* last */))? || rt::contains(&v_said, rt::k(K + 117 /* how many days */))?) {
        return Ok(rt::k(K + 118).clone());
    }
    return Ok(rt::g(n::G__FEVER_ADVICE));
}
static SIG__fever_reply: rt::Sig = rt::Sig { name: "_fever_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _chickenpox_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o290 = rt::get(&{ let o292 = v_understood.clone(); if rt::truthy(&o292) { o292 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o290) { o290 } else { { let o287 = rt::get(&{ let o289 = v_understood.clone(); if rt::truthy(&o289) { o289 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o287) { o287 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::contains(&v_said, rt::k(K + 119 /* ibuprofen */))? || rt::contains(&v_said, rt::k(K + 120 /* nurofen */))? || rt::contains(&v_said, rt::k(K + 121 /* brufen */))?) {
        return Ok(rt::k(K + 122).clone());
    }
    return Ok(rt::add(&rt::g(n::G__CHICKENPOX_TIMELINE), rt::k(K + 123))?);
}
static SIG__chickenpox_reply: rt::Sig = rt::Sig { name: "_chickenpox_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _arthritis_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o293 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o293) { o293 } else { rt::k(K + 2).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__ARTHRITIS_CURE)], &[])?)? {
        return Ok(rt::add(rt::k(K + 124), &rt::g(n::G__ARTHRITIS_TAIL))?);
    }
    return Ok(rt::add(rt::k(K + 125), &rt::g(n::G__ARTHRITIS_TAIL))?);
}
static SIG__arthritis_reply: rt::Sig = rt::Sig { name: "_arthritis_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The same check, said in the test the part can actually take.
pub fn _broken_or_sprained(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    if rt::truthy(&self::_a_thing_owns_the_part(&[{ let o295 = v_understood.clone(); if rt::truthy(&o295) { o295 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    v_words = self::_words(&[v_understood.clone()])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_IN_YOUR_HANDS)], &[])?)? {
        return Ok(rt::g(n::G_IN_YOUR_HANDS_REPLY));
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_AT_YOUR_SHOULDER)], &[])?)? {
        return Ok(rt::g(n::G_AT_YOUR_SHOULDER_REPLY));
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_ON_YOUR_FEET)], &[])?)? {
        return Ok(rt::g(n::G_FOUR_STEPS_REPLY));
    }
    return Ok(rt::g(n::G_FOUR_STEPS_REPLY));
}
static SIG__broken_or_sprained: rt::Sig = rt::Sig { name: "_broken_or_sprained", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for a short line about the thing just discussed rather than a new mole.
///
/// It has to name nothing of its own: no mole noun ("are moles normal" is its own question) and
/// no other person or new mole ("my child has a new mole").
pub fn _a_bare_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 60 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_said))?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(6))?) {
        return Ok(V::Bool(false));
    }
    if { let mut r296 = false;
    'g296: for x297 in rt::iter(rt::k(K + 126))? {
    let v_word = x297;
    if rt::contains(&v_words, &v_word)? { r296 = true; break 'g296; }
    }
r296 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r298 = false;
    'g298: for x299 in rt::iter(&rt::g(n::G__NEW_SUBJECT))? {
    let v_word = x299;
    if rt::contains(&v_words, &v_word)? { r298 = true; break 'g298; }
    }
r298 }));
}
static SIG__a_bare_followup: rt::Sig = rt::Sig { name: "_a_bare_followup", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The two-week card for a mole that is doing something, the same facts for the other one.
pub fn _mole_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    v_said_words = if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o301 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o301) { o301 } else { { let o300 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 0 /*  */).clone() } } } }) } else { rt::k(K + 0 /*  */).clone() };
    if ({ let mut r302 = false;
    'g302: for x303 in rt::iter(&rt::g(n::G_MOLE_REMOVE))? {
    let v_phrase = x303;
    if rt::contains(&rt::lower(&v_said_words)?, &v_phrase)? { r302 = true; break 'g302; }
    }
r302 } && !rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_MOLE_HAPPENING)], &[])?)?) {
        return Ok(rt::g(n::G__MOLE_REMOVE_TEXT));
    }
    v_said = if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o305 = rt::get(&v_understood, rt::k(K + 8 /* text */))?; if rt::truthy(&o305) { o305 } else { { let o304 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 0 /*  */).clone() } } } }) } else { rt::k(K + 0 /*  */).clone() };
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 127), false))? && !rt::meets(&v_words, &rt::g(n::G__MOLE_CLEAR))?) {
        return Ok(rt::g(n::G__MOLE_ORDINARY_TEXT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CHECK_HOW_TO), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__MOLE_ORDINARY_TEXT));
    }
    if (rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_MOLE_HAPPENING)], &[])?)? || rt::meets(&v_words, &rt::const_set(rt::k(K + 128), true))?) {
        return Ok(rt::g(n::G__MOLE_CHANGED_TEXT));
    }
    if (rt::truthy(&self::_a_bare_followup(&[v_said.clone()])?) && { let mut r306 = false;
    'g306: for x307 in rt::iter(&{ let o308 = rt::get(&{ let o310 = v_memory.clone(); if rt::truthy(&o310) { o310 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 63 /* turns */))?; if rt::truthy(&o308) { o308 } else { V::list(vec![]) } })? {
    let v_turn = x307;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    if rt::contains(&rt::lower(&rt::str(&{ let o311 = rt::get(&v_turn, rt::k(K + 71 /* bot */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::k(K + 129 /* get it checked by a gp */))? { r306 = true; break 'g306; }
    }
r306 }) {
        return Ok(rt::g(n::G__MOLE_CHANGED_TEXT));
    }
    return Ok(rt::g(n::G__MOLE_ORDINARY_TEXT));
}
static SIG__mole_reply: rt::Sig = rt::Sig { name: "_mole_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_organ_the_painkiller_upsets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_holds_paracetamol = V::Undef;
    let mut v_holds_nsaid = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o312 = rt::get(&{ let o314 = v_reading.clone(); if rt::truthy(&o314) { o314 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o312) { o312 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    v_holds_paracetamol = V::Bool({ let mut r315 = false;
    'g315: for x316 in rt::iter(&rt::g(n::G__NOT_AN_NSAID))? {
    let v_word = x316;
    if rt::contains(&v_line, &v_word)? { r315 = true; break 'g315; }
    }
r315 });
    v_holds_nsaid = V::Bool({ let mut r317 = false;
    'g317: for x318 in rt::iter(rt::k(K + 130))? {
    let v_word = x318;
    if rt::contains(&v_line, &v_word)? { r317 = true; break 'g317; }
    }
r317 });
    if (rt::truthy(&v_holds_paracetamol) && !rt::truthy(&v_holds_nsaid)) {
        return Ok(rt::k(K + 131).clone());
    }
    if { let mut r319 = false;
    'g319: for x320 in rt::iter(&rt::g(n::G__KIDNEY_WORDS))? {
    let v_word = x320;
    if rt::contains(&v_line, &v_word)? { r319 = true; break 'g319; }
    }
r319 } {
        return Ok(rt::k(K + 132).clone());
    }
    return Ok(rt::k(K + 133).clone());
}
static SIG__the_organ_the_painkiller_upsets: rt::Sig = rt::Sig { name: "_the_organ_the_painkiller_upsets", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Open with the half the line asked about.
///
/// STYLE wants the answer in the first sentence, and "how do i wax my legs" was opening with
/// the shave: the waxing words were there, in the middle. A line that names wax starts with the
/// wax, and a line that only names the blade or the bumps keeps the shave first.
pub fn _hair_removal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::meets(&self::_words(&[v_understood.clone()])?, &rt::g(n::G__WAX_WORDS))? {
        return Ok(rt::g(n::G__WAX_FIRST_REPLY));
    }
    return Ok(rt::g(n::G__SHAVE_FIRST_REPLY));
}
static SIG__hair_removal: rt::Sig = rt::Sig { name: "_hair_removal", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The beard, the blade, the burn or the shave, whichever the line is about.
pub fn _face_shaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    if rt::meets(&v_words, &rt::g(n::G__BLADE_WORDS))? {
        return Ok(rt::g(n::G__RAZOR_BLADE_REPLY));
    }
    if rt::meets(&v_words, &rt::g(n::G__SHAVE_BURN_WORDS))? {
        return Ok(rt::g(n::G__RAZOR_BURN_REPLY));
    }
    if rt::meets(&v_words, &rt::g(n::G__BEARD_TRIM_WORDS))? {
        return Ok(rt::g(n::G__BEARD_TRIM_REPLY));
    }
    return Ok(rt::g(n::G__STRAIGHT_SHAVE_REPLY));
}
static SIG__face_shaving: rt::Sig = rt::Sig { name: "_face_shaving", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "break" is a rest, so the healing row keeps its bones.
///
/// "how long is my break" was answered "About six weeks for most bones - six for a wrist or
/// collarbone", and so were "how long should a break be" and "how long are my breaks at work".
/// A line that names a part - a wrist, a leg, a bone, a fracture - is a bone question whatever
/// else it says, and a line that says whose break it is, with no part in it, is a rest.
pub fn _not_a_break_from_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o321 = rt::get(&{ let o323 = v_understood.clone(); if rt::truthy(&o323) { o323 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o321) { o321 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_JOINT_OF_MEAT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::set({ let mut t324 = rt::Set::default();
    for x325 in rt::iter(&{ let o326 = rt::get(&{ let o328 = v_understood.clone(); if rt::truthy(&o328) { o328 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o326) { o326 } else { rt::k(K + 2).clone() } })? {
    let v_word = x325;
    let y324 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t324, y324)?;
    }
t324 });
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__A_PART_NAMED)], &[])?)? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_HEALING_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_REST_NOT_A_BONE), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_break_from_work: rt::Sig = rt::Sig { name: "_not_a_break_from_work", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One answer, with the part's own number when the line names one.
pub fn _healing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_slow = V::Undef;
    v_words = rt::b(B::set, &[{ let o329 = rt::get(&{ let o331 = v_understood.clone(); if rt::truthy(&o331) { o331 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o329) { o329 } else { rt::k(K + 2).clone() } }], &[])?;
    v_slow = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 134), true))?;
    if rt::truthy(&v_slow) {
        return Ok(rt::k(K + 135).clone());
    }
    return Ok(rt::k(K + 136).clone());
}
static SIG__healing: rt::Sig = rt::Sig { name: "_healing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a body, an ache, or something you put on one.
///
/// A `guard` and not an `ask`: `score` lets a line that wants something past the ask list, and
/// "heat" is the boiler's word too - so the words that make it a body question have to be read
/// out of the whole line rather than listed as an ask.
///
/// The compress words are not enough on their own: "how long do frozen peas take to cook" and
/// "how long before ice freezes" both name a compress and are neither of them a body question,
/// and this row was answering both with the ice-or-heat card while the kitchen's own row for
/// frozen peas sat one match away.
pub fn _a_place_you_would_ice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o334 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o334) { o334 } else { { let o333 = rt::get(&v_reading, rt::k(K + 8 /* text */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 4 /*   */))?;
    if { let mut r335 = false;
    'g335: for x336 in rt::iter(&rt::g(n::G__NOT_ON_A_BODY))? {
    let v_word = x336;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? { r335 = true; break 'g335; }
    }
r335 } {
        return Ok(V::Bool(false));
    }
    'l338: for x337 in rt::iter(&rt::method(&rt::g(n::G__HEAT_OR_ICE_THE_THING), "findall", &[v_line.clone()], &[])?)? {
        v_thing = x337;
        if (rt::contains(&rt::g(n::G__A_THING_THAT_IS_NOT_A_BODY), &v_thing)? && !rt::contains(&rt::g(n::G_ACHE_WORDS), &v_thing)?) {
            return Ok(V::Bool(false));
        }
    }
    if { let mut r339 = false;
    'g339: for x340 in rt::iter(&rt::g(n::G__ON_A_BODY))? {
    let v_phrase = x340;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r339 = true; break 'g339; }
    }
r339 } {
        return Ok(V::Bool(true));
    }
    'l342: for x341 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_ACHE_WORDS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x341;
        if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_place_you_would_ice: rt::Sig = rt::Sig { name: "_a_place_you_would_ice", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The muscle's own numbers, with the slower end named when the line says which muscle.
///
/// A groin and a hamstring do not heal on the same timetable, so the muscle the line or the
/// thread names picks the number: "how long before i can play again", said after a groin pull,
/// is asking about the groin.
pub fn _muscle_healing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_slow = V::Undef;
    v_words = rt::bit_or(&rt::b(B::set, &[{ let o343 = rt::get(&{ let o345 = v_understood.clone(); if rt::truthy(&o345) { o345 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 2).clone() } }], &[])?, &rt::b(B::set, &[{ let o346 = rt::get(&{ let o348 = v_understood.clone(); if rt::truthy(&o348) { o348 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 137 /* background */))?; if rt::truthy(&o346) { o346 } else { rt::k(K + 2).clone() } }], &[])?)?;
    v_slow = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 138), true))?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 139), false))? {
        return Ok(rt::k(K + 140).clone());
    }
    if rt::truthy(&v_slow) {
        return Ok(rt::k(K + 141).clone());
    }
    return Ok(rt::k(K + 142).clone());
}
static SIG__muscle_healing: rt::Sig = rt::Sig { name: "_muscle_healing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about wearing a tampon, and not about getting rid of one.
///
/// "can i use a tampon while pregnant" is answered here too - the reply ends with pads rather
/// than tampons during pregnancy - so pregnancy does not stand the row down. What does stand it
/// down is a line about the bin, the loo or the wrapper: the rubbish row owns those.
pub fn _a_tampon_worn_too_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[V::list(vec![rt::str(&{ let o350 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o350) { o350 } else { rt::k(K + 0 /*  */).clone() } }), rt::join(rt::k(K + 4 /*   */), { let mut l351: Vec<V> = Vec::new();
    for x352 in rt::iter(&{ let o353 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o353) { o353 } else { rt::k(K + 2).clone() } })? {
    let v_word = x352;
    l351.push(rt::str(&v_word));
    }
l351 })?])], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__TAMPON_WORD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TAMPON_LINE), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_tampon_worn_too_long: rt::Sig = rt::Sig { name: "_a_tampon_worn_too_long", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_RING_AS_A_CALL, rt::import_from(crate::knowledge::lookup::ID, "RING_AS_A_CALL")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_OTHER_PEOPLE, rt::import_from(crate::understanding::kinds::ID, "OTHER_PEOPLE")?);
    rt::gset(n::G_PERSON_NOUNS, rt::import_from(crate::understanding::kinds::ID, "PERSON_NOUNS")?);
    rt::gset(n::G_TEMPERATURE_WORDS, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?);
    rt::gset(n::G_WE_OUR_OURS, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?);
    rt::gset(n::G_POSSESSIVE_OF_A_PERSON, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G_THING_AFTER_THE_WORD, rt::b(B::frozenset, &[rt::k(K + 146).clone()], &[])?);
    rt::gset(n::G__WORKSHOP_NOUNS, rt::k(K + 147).clone());
    rt::gset(n::G__WORKSHOP, rt::pattern(&rt::add(&rt::add(rt::k(K + 148 /* \\b(?: */), &rt::join(rt::k(K + 149 /* | */), { let mut l354: Vec<V> = Vec::new();
    for x355 in rt::iter(&rt::g_checked(n::G__WORKSHOP_NOUNS, "_WORKSHOP_NOUNS")?)? {
    let v_word = x355;
    l354.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l354 })?)?, rt::k(K + 150 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__the_nail_is_a_persons, rt::def(&SIG__the_nail_is_a_persons, vec![], self::_the_nail_is_a_persons));
    rt::gset(n::G__the_part_is_a_persons, rt::def(&SIG__the_part_is_a_persons, vec![], self::_the_part_is_a_persons));
    rt::gset(n::G_the_body_is_the_persons, rt::def(&SIG_the_body_is_the_persons, vec![], self::the_body_is_the_persons));
    rt::gset(n::G__CANNOT_USE_IT, rt::pattern(rt::k(K + 151), &V::Int(0))?);
    rt::gset(n::G_the_part_that_keeps_grumbling, rt::def(&SIG_the_part_that_keeps_grumbling, vec![], self::the_part_that_keeps_grumbling));
    rt::gset(n::G__THE_PERSONS_OWN_WORDS, rt::b(B::frozenset, &[rt::k(K + 152).clone()], &[])?);
    rt::gset(n::G__SOMEONE_ELSE, rt::b(B::frozenset, &[rt::k(K + 153).clone()], &[])?);
    rt::gset(n::G__WEEKS_ALONG, rt::pattern(rt::k(K + 154), &V::Int(0))?);
    rt::gset(n::G__SWELLING, rt::pattern(rt::k(K + 155), &V::Int(0))?);
    rt::gset(n::G__PREGNANCY_WORDS, rt::k(K + 156).clone());
    rt::gset(n::G__names_a_pregnancy, rt::def(&SIG__names_a_pregnancy, vec![], self::_names_a_pregnancy));
    rt::gset(n::G__dates_a_pregnancy_in_weeks, rt::def(&SIG__dates_a_pregnancy_in_weeks, vec![], self::_dates_a_pregnancy_in_weeks));
    rt::gset(n::G__a_figure_in_weeks, rt::def(&SIG__a_figure_in_weeks, vec![], self::_a_figure_in_weeks));
    rt::gset(n::G__PREGNANCY_SWELLING, rt::k(K + 157).clone());
    rt::gset(n::G__PREGNANCY_SWELLING_PARTS, rt::k(K + 158).clone());
    rt::gset(n::G__PREGNANCY_SWELLING_AVOID, rt::k(K + 159).clone());
    rt::gset(n::G__PREGNANCY_SWELLING_REPLY, rt::k(K + 160).clone());
    rt::gset(n::G_a_persons_temperature, rt::def(&SIG_a_persons_temperature, vec![], self::a_persons_temperature));
    rt::gset(n::G_the_stomach_is_what_it_is_about, rt::def(&SIG_the_stomach_is_what_it_is_about, vec![], self::the_stomach_is_what_it_is_about));
    rt::gset(n::G_HURT, rt::k(K + 161).clone());
    rt::gset(n::G__OTHER_PEOPLE, rt::k(K + 162).clone());
    rt::gset(n::G__PARTS, rt::k(K + 163).clone());
    rt::gset(n::G_THIRD_PARTY, rt::add(&rt::g_checked(n::G__OTHER_PEOPLE, "_OTHER_PEOPLE")?, &V::tuple({ let mut l356: Vec<V> = Vec::new();
    for x357 in rt::iter(rt::k(K + 164))? {
    let v_who = x357;
    for x358 in rt::iter(&rt::g_checked(n::G__PARTS, "_PARTS")?)? {
    let v_part = x358;
    l356.push(rt::rem(rt::k(K + 165 /* %s %s */), &V::tuple(vec![v_who.clone(), v_part.clone()]))?);
    }
    }
l356 }))?);
    rt::gset(n::G_STANDING, rt::k(K + 166).clone());
    rt::gset(n::G_FALL, rt::k(K + 167).clone());
    rt::gset(n::G_DECIDE, rt::k(K + 168).clone());
    rt::gset(n::G_RED_FLAG, rt::k(K + 169).clone());
    rt::gset(n::G__SORE_ANYWHERE, rt::k(K + 170).clone());
    rt::gset(n::G_EXERCISE_DAY, rt::k(K + 171).clone());
    rt::gset(n::G_MEDICINE, rt::k(K + 172).clone());
    rt::gset(n::G__NOT_A_BODY_PART, rt::k(K + 173).clone());
    rt::gset(n::G_AVOID, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 174), &rt::g_checked(n::G__NOT_A_BODY_PART, "_NOT_A_BODY_PART")?)?, &rt::g_checked(n::G_EXERCISE_DAY, "EXERCISE_DAY")?)?, &rt::g_checked(n::G_STANDING, "STANDING")?)?, &rt::g_checked(n::G_THIRD_PARTY, "THIRD_PARTY")?)?, &rt::g_checked(n::G_DECIDE, "DECIDE")?)?, &rt::g_checked(n::G_FALL, "FALL")?)?, &rt::g_checked(n::G_RED_FLAG, "RED_FLAG")?)?, &rt::g_checked(n::G_MEDICINE, "MEDICINE")?)?);
    rt::gset(n::G_REGIONS, rt::k(K + 175).clone());
    rt::gset(n::G_EXTRA_AVOID, { let mut d359 = rt::Dict::default();
rt::dict_put(&mut d359, rt::k(K + 176 /* wrist */).clone(), rt::k(K + 177).clone())?;
rt::dict_put(&mut d359, rt::k(K + 178 /* arm */).clone(), rt::k(K + 177).clone())?;
rt::dict_put(&mut d359, rt::k(K + 179 /* leg */).clone(), rt::k(K + 180).clone())?;
rt::dict_put(&mut d359, rt::k(K + 18 /* back */).clone(), rt::add(&V::tuple({ let mut l360: Vec<V> = Vec::new();
    for x361 in rt::iter(rt::k(K + 181))? {
    let v_whose = x361;
    for x362 in rt::iter(rt::k(K + 182))? {
    let v_part = x362;
    l360.push(rt::rem(rt::k(K + 183 /* back of %s %s */), &V::tuple(vec![v_whose.clone(), v_part.clone()]))?);
    }
    }
l360 }), rt::k(K + 184))?)?;
rt::dict_put(&mut d359, rt::k(K + 185 /* knee */).clone(), rt::k(K + 186).clone())?;
V::dict(d359) });
    rt::gset(n::G_JOINTS, rt::k(K + 187).clone());
    rt::gset(n::G_HOT_SWELLING, rt::k(K + 188).clone());
    rt::gset(n::G_SEE_TODAY_BACK_AND_CALF, rt::k(K + 189).clone());
    rt::gset(n::G_CLOT_AND_CHEST, rt::k(K + 190).clone());
    rt::gset(n::G_HOT_FLAGS, rt::k(K + 191).clone());
    rt::gset(n::G__see_today, rt::def(&SIG__see_today, vec![], self::_see_today));
    rt::gset(n::G_PART_ONE, rt::k(K + 192).clone());
    rt::gset(n::G__part_named, rt::def(&SIG__part_named, vec![V::Undef, V::None], self::_part_named));
    rt::gset(n::G_LOWER_HALF, rt::k(K + 193).clone());
    rt::gset(n::G_SOMEWHERE_ELSE, rt::k(K + 194).clone());
    rt::gset(n::G_BACK_NAMES, rt::k(K + 195).clone());
    rt::gset(n::G_NUMB_ANYWHERE, rt::k(K + 196).clone());
    rt::gset(n::G_NUMB_LOWER, rt::k(K + 197).clone());
    rt::gset(n::G_SPELLED_OUT, rt::k(K + 198).clone());
    rt::gset(n::G_SADDLE_PARTS, rt::k(K + 199).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_FLAG_WITH_IT, rt::k(K + 200).clone());
    rt::gset(n::G_SADDLE_CARD, rt::k(K + 201).clone());
    rt::gset(n::G_RED_FLAG_CARD, rt::k(K + 202).clone());
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__red_flag, rt::def(&SIG__red_flag, vec![], self::_red_flag));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_RING_NOT_ON_A_FINGER, rt::add(&rt::g_checked(n::G_RING_AS_A_CALL, "RING_AS_A_CALL")?, rt::k(K + 203))?);
    rt::gset(n::G__dose_for_the_drug_named, rt::def(&SIG__dose_for_the_drug_named, vec![], self::_dose_for_the_drug_named));
    rt::gset(n::G__PIERCING_TROUBLE, rt::pattern(rt::k(K + 204), &V::Int(2))?);
    rt::gset(n::G__PIERCING_BUMP, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G__PIERCING_PIECE, rt::pattern(rt::k(K + 206), &V::Int(2))?);
    rt::gset(n::G__PIERCING_NOT_TROUBLE, rt::pattern(rt::k(K + 207), &V::Int(2))?);
    rt::gset(n::G__a_piercing_in_trouble, rt::def(&SIG__a_piercing_in_trouble, vec![], self::_a_piercing_in_trouble));
    rt::gset(n::G__piercing_infection, rt::def(&SIG__piercing_infection, vec![], self::_piercing_infection));
    rt::gset(n::G__a_healing_piercing_not_a_troubled_one, rt::def(&SIG__a_healing_piercing_not_a_troubled_one, vec![], self::_a_healing_piercing_not_a_troubled_one));
    rt::gset(n::G__CARTILAGE_PIERCING, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G__PIERCING_ROUTINE, rt::k(K + 209).clone());
    rt::gset(n::G__piercing_healing, rt::def(&SIG__piercing_healing, vec![], self::_piercing_healing));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 210 /* body-urgent */).clone(), rt::k(K + 211).clone(), rt::g(n::G__red_flag), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::k(K + 212).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 213 /* body-see-today */).clone(), V::tuple(vec![rt::k(K + 214).clone(), rt::add(&rt::g_checked(n::G__SORE_ANYWHERE, "_SORE_ANYWHERE")?, rt::k(K + 215))?]), rt::g(n::G__see_today), rt::k(K + 216).clone(), V::Int(0), rt::k(K + 217).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 218 /* crushed-finger */).clone(), rt::k(K + 219).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 222 /* black-nail */).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), V::Int(0), rt::k(K + 226).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 227 /* limb-went-black */).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 231 /* white-spots-nails */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 235 /* dry-skin */).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 239 /* face-wash */).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 243 /* hands-wash */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 247 /* dry-scalp */).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 251 /* moisturiser */).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 255 /* oily-skin */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 259 /* skin-routine */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G_BACK_WENT, rt::k(K + 263).clone());
    rt::gset(n::G__THE_VISIT, rt::const_set(rt::k(K + 264), true));
    rt::gset(n::G__THE_QUEUE, rt::const_set(rt::k(K + 265), true));
    rt::gset(n::G__REGISTERING_A_DENTIST, rt::k(K + 266).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__A_LENGTH_OF_A_VISIT, rt::pattern(rt::k(K + 267), &V::Int(2))?);
    rt::gset(n::G__A_LIST_THAT_IS_LONG, rt::pattern(rt::k(K + 268), &V::Int(2))?);
    rt::gset(n::G__A_PRACTICE_ERRAND, rt::pattern(rt::k(K + 269), &V::Int(2))?);
    rt::gset(n::G__A_BECOMING_A_DENTIST, rt::pattern(rt::k(K + 270), &V::Int(2))?);
    rt::gset(n::G__an_errand_the_dentist_card_answers, rt::def(&SIG__an_errand_the_dentist_card_answers, vec![], self::_an_errand_the_dentist_card_answers));
    rt::gset(n::G__A_CHECK_UP, rt::k(K + 271).clone());
    rt::gset(n::G__A_FILLING, rt::k(K + 272 /* A filling takes 20 to 30 minutes. */).clone());
    rt::gset(n::G__A_ROOT_CANAL, rt::k(K + 273 /* A root canal takes 45 minutes to an hour. */).clone());
    rt::gset(n::G__A_HYGIENIST, rt::k(K + 274 /* A clean with the hygienist takes about 30 minutes. */).clone());
    rt::gset(n::G__A_CROWN_VISIT, rt::k(K + 275).clone());
    rt::gset(n::G__AN_IMPLANT, rt::k(K + 276).clone());
    rt::gset(n::G__THE_BOOKING, rt::k(K + 277).clone());
    rt::gset(n::G__THE_VISIT_IN_ORDER, V::tuple(vec![rt::g_checked(n::G__A_CHECK_UP, "_A_CHECK_UP")?, rt::g_checked(n::G__A_FILLING, "_A_FILLING")?, rt::g_checked(n::G__A_ROOT_CANAL, "_A_ROOT_CANAL")?, rt::g_checked(n::G__A_HYGIENIST, "_A_HYGIENIST")?, rt::g_checked(n::G__A_CROWN_VISIT, "_A_CROWN_VISIT")?]));
    rt::gset(n::G__the_lengths_of_the_visit, rt::def(&SIG__the_lengths_of_the_visit, vec![], self::_the_lengths_of_the_visit));
    rt::gset(n::G__the_dentist_errand, rt::def(&SIG__the_dentist_errand, vec![], self::_the_dentist_errand));
    rt::gset(n::G_ENTRIES, rt::add(&V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 278 /* back-went */).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), rt::add(&V::tuple({ let mut l363: Vec<V> = Vec::new();
    for x364 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x364;
    if !!rt::contains(&rt::g_checked(n::G_EXERCISE_DAY, "EXERCISE_DAY")?, &v_w)? { continue; }
    l363.push(v_w.clone());
    }
l363 }), rt::k(K + 281))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 282 /* ring-stuck */).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), rt::add(rt::k(K + 285), &rt::g_checked(n::G_RING_NOT_ON_A_FINGER, "RING_NOT_ON_A_FINGER")?)?, V::Int(2), rt::k(K + 286).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 287 /* piercing-healing */).clone(), rt::k(K + 288).clone(), rt::g(n::G__piercing_healing), rt::k(K + 289).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_healing_piercing_not_a_troubled_one), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 290 /* ring-stuck-blue */).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), rt::add(rt::k(K + 293), &rt::g_checked(n::G_RING_NOT_ON_A_FINGER, "RING_NOT_ON_A_FINGER")?)?, V::Int(4), rt::k(K + 286).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 294 /* register-dentist */).clone(), rt::k(K + 295).clone(), rt::g(n::G__the_dentist_errand), rt::k(K + 296).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_errand_the_dentist_card_answers), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 297 /* register-gp */).clone(), rt::k(K + 298).clone(), rt::k(K + 299).clone(), rt::k(K + 300).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]), &rt::g_checked(n::G_ENTRIES, "ENTRIES")?)?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 301 /* a-dentist-career-length */).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), rt::k(K + 304).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__what_can_i_take_pregnant_or_feeding, rt::def(&SIG__what_can_i_take_pregnant_or_feeding, vec![], self::_what_can_i_take_pregnant_or_feeding));
    rt::gset(n::G__DRUGS, rt::k(K + 305).clone());
    let mut y365 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z365 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 306 /* painkillers-pregnancy */).clone(), V::tuple(vec![rt::g_checked(n::G__DRUGS, "_DRUGS")?, rt::k(K + 307).clone()]), rt::k(K + 308).clone(), rt::k(K + 309).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 310 /* painkillers-breastfeeding */).clone(), V::tuple(vec![rt::g_checked(n::G__DRUGS, "_DRUGS")?, rt::k(K + 311).clone()]), rt::k(K + 312).clone(), rt::k(K + 313).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 314 /* what-can-i-take-pregnant-or-feeding */).clone(), rt::k(K + 315).clone(), rt::g(n::G__what_can_i_take_pregnant_or_feeding), rt::add(&rt::g_checked(n::G__DRUGS, "_DRUGS")?, rt::k(K + 316))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 317 /* painkillers-which-one */).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 321 /* painkillers-dose */).clone(), V::tuple(vec![rt::g_checked(n::G__DRUGS, "_DRUGS")?, rt::k(K + 322).clone()]), rt::g(n::G__dose_for_the_drug_named), rt::k(K + 323).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 324 /* pregnant-swollen-ankles */).clone(), V::tuple(vec![rt::g_checked(n::G__PREGNANCY_SWELLING, "_PREGNANCY_SWELLING")?, rt::g_checked(n::G__PREGNANCY_SWELLING_PARTS, "_PREGNANCY_SWELLING_PARTS")?, rt::g_checked(n::G__PREGNANCY_WORDS, "_PREGNANCY_WORDS")?]), rt::g_checked(n::G__PREGNANCY_SWELLING_REPLY, "_PREGNANCY_SWELLING_REPLY")?, rt::g_checked(n::G__PREGNANCY_SWELLING_AVOID, "_PREGNANCY_SWELLING_AVOID")?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_pregnancy), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 325 /* pregnant-swollen-ankles-in-weeks */).clone(), rt::add(&rt::g_checked(n::G__PREGNANCY_SWELLING, "_PREGNANCY_SWELLING")?, &rt::g_checked(n::G__PREGNANCY_SWELLING_PARTS, "_PREGNANCY_SWELLING_PARTS")?)?, rt::g_checked(n::G__PREGNANCY_SWELLING_REPLY, "_PREGNANCY_SWELLING_REPLY")?, rt::g_checked(n::G__PREGNANCY_SWELLING_AVOID, "_PREGNANCY_SWELLING_AVOID")?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__dates_a_pregnancy_in_weeks), V::tuple(vec![rt::g(n::G__a_figure_in_weeks)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y365, &z365)?;
    rt::gset(n::G_ENTRIES, y365);
    rt::gset(n::G__bare_words, rt::def(&SIG__bare_words, vec![], self::_bare_words));
    rt::gset(n::G_TOOTH_WORDS, rt::const_set(rt::k(K + 326), true));
    rt::gset(n::G_SEEN_ABOUT_IT, rt::const_set(rt::k(K + 327), true));
    rt::gset(n::G__book_the_appointment, rt::def(&SIG__book_the_appointment, vec![], self::_book_the_appointment));
    rt::gset(n::G__DECISION_ASK, rt::pattern(rt::k(K + 328), &V::Int(0))?);
    rt::gset(n::G__THE_BOOKING_WORDS, rt::b(B::frozenset, &[rt::k(K + 329).clone()], &[])?);
    rt::gset(n::G__A_RETURN_TO, rt::k(K + 330).clone());
    rt::gset(n::G__a_decision_is_not_a_booking, rt::def(&SIG__a_decision_is_not_a_booking, vec![], self::_a_decision_is_not_a_booking));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 331 /* book-an-appointment */).clone(), rt::k(K + 332).clone(), rt::g(n::G__book_the_appointment), rt::k(K + 333).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_decision_is_not_a_booking), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_SEA_WATER_ALARM, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G_SEA_WATER_ALARM_REPLY, rt::k(K + 335).clone());
    rt::gset(n::G__said_already, rt::def(&SIG__said_already, vec![V::Undef, V::Undef, V::Int(3)], self::_said_already));
    rt::gset(n::G__sea_water_reply, rt::def(&SIG__sea_water_reply, vec![], self::_sea_water_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 336 /* body-sea-water */).clone(), rt::k(K + 337).clone(), rt::g(n::G__sea_water_reply), rt::k(K + 338).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_REGION_BIAS, rt::k(K + 339).clone());
    let w366 = rt::k(K + 340).clone();
    rt::set_index(&rt::g_checked(n::G_EXTRA_AVOID, "EXTRA_AVOID")?, rt::k(K + 341 /* toe */), w366)?;
    rt::gset(n::G_OBJECT_OWNERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 342))?], &[])?);
    rt::gset(n::G_THING_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 343))?], &[])?);
    rt::gset(n::G__PERSON_OWNER, rt::bit_or(&rt::g_checked(n::G_PERSON_NOUNS, "PERSON_NOUNS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 344 /* my your his her their our whose */))?], &[])?)?);
    rt::gset(n::G__DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 345 /* the a an this that these those */))?], &[])?);
    rt::gset(n::G_HURT_WORDS, rt::freeze({ let mut t367 = rt::Set::default();
    for x368 in rt::iter(&rt::g_checked(n::G_HURT, "HURT")?)? {
    let v_word = x368;
    if !!rt::contains(&v_word, rt::k(K + 4 /*   */))? { continue; }
    let y367 = v_word.clone();
    rt::set_put(&mut t367, y367)?;
    }
t367 }));
    rt::gset(n::G__POSSESSIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 346 /* my your his her its their our */))?], &[])?);
    rt::gset(n::G__owner_word, rt::def(&SIG__owner_word, vec![], self::_owner_word));
    rt::gset(n::G__a_thing_owns_the_part, rt::def(&SIG__a_thing_owns_the_part, vec![], self::_a_thing_owns_the_part));
    rt::gset(n::G_the_part_that_hurts, rt::def(&SIG_the_part_that_hurts, vec![], self::the_part_that_hurts));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ASKING_ABOUT_A_PART, rt::k(K + 347).clone());
    rt::gset(n::G_ASKED_AGAIN, rt::k(K + 348).clone());
    rt::gset(n::G__BACK_VERB_BEFORE, rt::b(B::frozenset, &[rt::k(K + 349).clone()], &[])?);
    rt::gset(n::G__ALSO_THE_BACK, rt::b(B::frozenset, &[rt::k(K + 350).clone()], &[])?);
    rt::gset(n::G__BACK_IS_A_NOUN_AFTER, rt::b(B::frozenset, &[rt::k(K + 351).clone()], &[])?);
    rt::gset(n::G__reading_words, rt::def(&SIG__reading_words, vec![], self::_reading_words));
    rt::gset(n::G__the_back_is_a_back, rt::def(&SIG__the_back_is_a_back, vec![], self::_the_back_is_a_back));
    rt::gset(n::G__BACK_IS_A_RETURN, rt::b(B::frozenset, &[rt::k(K + 352).clone()], &[])?);
    rt::gset(n::G__BACK_THEIRS, rt::b(B::frozenset, &[rt::k(K + 353).clone()], &[])?);
    rt::gset(n::G__BACK_DESCRIBED, rt::b(B::frozenset, &[rt::split(rt::k(K + 354))?], &[])?);
    rt::gset(n::G__BACK_TAKING_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 355))?], &[])?);
    rt::gset(n::G__BACK_CLAUSE_JOIN, rt::b(B::frozenset, &[rt::k(K + 356).clone()], &[])?);
    rt::gset(n::G__a_verb_earlier_took_it, rt::def(&SIG__a_verb_earlier_took_it, vec![], self::_a_verb_earlier_took_it));
    rt::gset(n::G__the_back_is_a_back_that_is_someones, rt::def(&SIG__the_back_is_a_back_that_is_someones, vec![], self::_the_back_is_a_back_that_is_someones));
    rt::gset(n::G__the_part_is_not_a_standing_trouble, rt::def(&SIG__the_part_is_not_a_standing_trouble, vec![], self::_the_part_is_not_a_standing_trouble));
    rt::gset(n::G__a_region_guard, rt::def(&SIG__a_region_guard, vec![], self::_a_region_guard));
    rt::gset(n::G__KEPT_AWAKE, rt::pattern(rt::k(K + 357), &V::Int(0))?);
    rt::gset(n::G__A_PART_IN_THE_TABLE, rt::pattern(&rt::rem(rt::k(K + 358 /* \\b(?:%s)\\b */), &rt::method(rt::k(K + 149 /* | */), "join", &[rt::b(B::sorted, &[V::set({ let mut t369 = rt::Set::default();
    for x370 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u371 = rt::unpack(&x370, 3)?;
    let v__n = u371[0].clone();
    let v_parts = u371[1].clone();
    let v__r = u371[2].clone();
    for x372 in rt::iter(&v_parts)? {
    let v_p = x372;
    let y369 = rt::b(B::re_escape, &[v_p.clone()], &[])?;
    rt::set_put(&mut t369, y369)?;
    }
    }
t369 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, &V::Int(0))?);
    rt::gset(n::G__a_part_keeps_me_from_something, rt::def(&SIG__a_part_keeps_me_from_something, vec![], self::_a_part_keeps_me_from_something));
    rt::gset(n::G_BREAK_SAID, rt::k(K + 359).clone());
    rt::gset(n::G_A_PART_NO_KNOCK_TEST, rt::k(K + 360).clone());
    rt::gset(n::G__the_breaks_it_says, rt::def(&SIG__the_breaks_it_says, vec![], self::_the_breaks_it_says));
    let mut y373 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z373 = V::list({ let mut l374: Vec<V> = Vec::new();
    for x375 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u376 = rt::unpack(&x375, 3)?;
    let v_name = u376[0].clone();
    let v_parts = u376[1].clone();
    let v_reply = u376[2].clone();
    l374.push(crate::knowledge::lookup::entry(&[{ let mut s377 = String::new(); s377.push_str("sore-"); rt::push_str(&mut s377, &v_name); V::from(s377) }, V::tuple(vec![v_parts.clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_HURT, "HURT")?, &rt::g_checked(n::G_ASKING_ABOUT_A_PART, "ASKING_ABOUT_A_PART")?)?, &rt::g_checked(n::G_ASKED_AGAIN, "ASKED_AGAIN")?)?, &self::_the_breaks_it_says(&[v_name.clone()])?)?]), v_reply.clone(), rt::add(&rt::g_checked(n::G_AVOID, "AVOID")?, &rt::method(&rt::g_checked(n::G_EXTRA_AVOID, "EXTRA_AVOID")?, "get", &[v_name.clone(), rt::k(K + 2).clone()], &[])?)?, rt::method(&rt::g_checked(n::G_REGION_BIAS, "REGION_BIAS")?, "get", &[v_name.clone(), V::Int(0)], &[])?, rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_a_region_guard(&[v_name.clone()])?, V::tuple(vec![rt::g(n::G__a_part_keeps_me_from_something)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l374 });
    rt::iadd(&mut y373, &z373)?;
    rt::gset(n::G_ENTRIES, y373);
    rt::gset(n::G_SOFT_TISSUE, rt::k(K + 361).clone());
    rt::gset(n::G__SOMEONE_ELSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 362))?], &[])?);
    rt::gset(n::G__A_WHILE_AGO, rt::pattern(rt::k(K + 363), &V::Int(0))?);
    rt::gset(n::G__IT_HAPPENED_TO, rt::b(B::frozenset, &[rt::split(rt::k(K + 364))?], &[])?);
    rt::gset(n::G__TO_HURT_A_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* hurt hurting */))?], &[])?);
    rt::gset(n::G__it_is_somebody_elses_part, rt::def(&SIG__it_is_somebody_elses_part, vec![], self::_it_is_somebody_elses_part));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 366 /* hurt-limb-someone */).clone(), V::tuple(vec![rt::k(K + 367).clone(), rt::g_checked(n::G_SOFT_TISSUE, "SOFT_TISSUE")?]), rt::k(K + 368).clone(), rt::k(K + 369).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__it_is_somebody_elses_part), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_WEEKS, rt::k(K + 370).clone());
    rt::gset(n::G__SPORT_WORDS, rt::k(K + 371).clone());
    rt::gset(n::G__WEEKS_DRILL, rt::k(K + 372).clone());
    rt::gset(n::G__line_words, rt::def(&SIG__line_words, vec![], self::_line_words));
    rt::gset(n::G__how_long, rt::def(&SIG__how_long, vec![], self::_how_long));
    rt::gset(n::G__PREGNANT_WORDS, rt::k(K + 373).clone());
    rt::gset(n::G__BACK_AFTER_A_VERB, rt::pattern(rt::k(K + 374), &V::Int(0))?);
    rt::gset(n::G__BACK_BEFORE_A_PLACE, rt::pattern(rt::k(K + 375), &V::Int(0))?);
    rt::gset(n::G__BACK_HOME, rt::pattern(rt::k(K + 376), &V::Int(0))?);
    rt::gset(n::G__back_is_a_direction, rt::def(&SIG__back_is_a_direction, vec![], self::_back_is_a_direction));
    rt::gset(n::G__a_back_in_the_chat, rt::def(&SIG__a_back_in_the_chat, vec![], self::_a_back_in_the_chat));
    rt::gset(n::G__sore_weeks_reply, rt::def(&SIG__sore_weeks_reply, vec![], self::_sore_weeks_reply));
    rt::gset(n::G_DECIDE_ASK, rt::k(K + 377).clone());
    rt::gset(n::G_SEE_DOCTOR_AVOID, rt::add(rt::k(K + 378), &rt::g_checked(n::G_FALL, "FALL")?)?);
    rt::gset(n::G_SEE_DOCTOR_PARTS, rt::k(K + 379).clone());
    rt::gset(n::G_ACHE_WORDS, rt::k(K + 380).clone());
    rt::gset(n::G_EXERCISE_AFTER, rt::k(K + 381).clone());
    rt::gset(n::G__SORENESS_WORDS, rt::b(B::frozenset, &[rt::k(K + 382).clone()], &[])?);
    rt::gset(n::G__the_day_after_new_exercise, rt::def(&SIG__the_day_after_new_exercise, vec![], self::_the_day_after_new_exercise));
    rt::gset(n::G__see_doctor_reply, rt::def(&SIG__see_doctor_reply, vec![], self::_see_doctor_reply));
    rt::gset(n::G__a_part_in_a_decision_is_a_part, rt::def(&SIG__a_part_in_a_decision_is_a_part, vec![], self::_a_part_in_a_decision_is_a_part));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 383 /* see-about-a-part */).clone(), V::tuple(vec![rt::g_checked(n::G_DECIDE_ASK, "DECIDE_ASK")?, rt::g_checked(n::G_SEE_DOCTOR_PARTS, "SEE_DOCTOR_PARTS")?]), rt::g(n::G__see_doctor_reply), rt::g_checked(n::G_SEE_DOCTOR_AVOID, "SEE_DOCTOR_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_part_in_a_decision_is_a_part), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__DECISION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 384))?], &[])?);
    rt::gset(n::G__a_bare_decision, rt::def(&SIG__a_bare_decision, vec![], self::_a_bare_decision));
    rt::gset(n::G__see_doctor_decision, rt::def(&SIG__see_doctor_decision, vec![], self::_see_doctor_decision));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 385 /* see-about-it */).clone(), V::tuple(vec![rt::g_checked(n::G_DECIDE_ASK, "DECIDE_ASK")?, rt::k(K + 386).clone()]), rt::g(n::G__see_doctor_decision), rt::add(&rt::g_checked(n::G_SEE_DOCTOR_AVOID, "SEE_DOCTOR_AVOID")?, rt::k(K + 387))?, V::Int(0), rt::k(K + 388).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bare_decision), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 389 /* see-a-dentist */).clone(), V::tuple(vec![rt::g_checked(n::G_DECIDE_ASK, "DECIDE_ASK")?, rt::k(K + 390).clone()]), rt::k(K + 391).clone(), rt::k(K + 392).clone(), V::Int(0), rt::k(K + 388).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GONE_BACK, rt::k(K + 393).clone());
    rt::gset(n::G__A_VERB_TOOK_THE_BACK, rt::pattern(rt::k(K + 394), &V::Int(0))?);
    rt::gset(n::G__THE_BACK_IS_THEIRS, rt::pattern(rt::k(K + 395), &V::Int(0))?);
    rt::gset(n::G__the_back_is_the_persons, rt::def(&SIG__the_back_is_the_persons, vec![], self::_the_back_is_the_persons));
    let mut y378 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z378 = V::list({ let mut l379: Vec<V> = Vec::new();
    for x380 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u381 = rt::unpack(&x380, 3)?;
    let v_name = u381[0].clone();
    let v_parts = u381[1].clone();
    let v_reply = u381[2].clone();
    l379.push(crate::knowledge::lookup::entry(&[{ let mut s382 = String::new(); s382.push_str("sore-"); rt::push_str(&mut s382, &v_name); s382.push_str("-weeks"); V::from(s382) }, V::tuple(vec![v_parts.clone(), rt::g_checked(n::G_WEEKS, "WEEKS")?]), rt::g(n::G__sore_weeks_reply), rt::add(&rt::add(&rt::add(&V::tuple({ let mut l383: Vec<V> = Vec::new();
    for x384 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x384;
    if !!rt::contains(&rt::g_checked(n::G_STANDING, "STANDING")?, &v_w)? { continue; }
    l383.push(v_w.clone());
    }
l383 }), &rt::g_checked(n::G__GONE_BACK, "_GONE_BACK")?)?, &rt::g_checked(n::G__SPORT_WORDS, "_SPORT_WORDS")?)?, rt::k(K + 396))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), if rt::eq_str(&v_name, "back") { rt::g(n::G__the_back_is_the_persons) } else { V::None }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l379 });
    rt::iadd(&mut y378, &z378)?;
    rt::gset(n::G_ENTRIES, y378);
    rt::gset(n::G__BAD_PART_MOVEMENT, rt::k(K + 397).clone());
    rt::gset(n::G__STANDING_TROUBLE, rt::k(K + 398).clone());
    rt::gset(n::G__BAD_PART_WORDS, rt::add(&rt::g_checked(n::G__STANDING_TROUBLE, "_STANDING_TROUBLE")?, &rt::g_checked(n::G__BAD_PART_MOVEMENT, "_BAD_PART_MOVEMENT")?)?);
    rt::gset(n::G__CARRIES_WEIGHT, rt::k(K + 399).clone());
    Ok(())
}

fn init_4() -> R<()> {
    let mut y385 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z385 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 400 /* bad-back */).clone(), V::tuple(vec![V::tuple({ let mut l386: Vec<V> = Vec::new();
    for x387 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u388 = rt::unpack(&x387, 3)?;
    let v__name = u388[0].clone();
    let v_parts = u388[1].clone();
    let v__r = u388[2].clone();
    if !rt::eq_str(&v__name, "back") { continue; }
    for x389 in rt::iter(&v_parts)? {
    let v_w = x389;
    l386.push(v_w.clone());
    }
    }
l386 }), rt::g_checked(n::G__BAD_PART_WORDS, "_BAD_PART_WORDS")?]), rt::k(K + 401).clone(), rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l390: Vec<V> = Vec::new();
    for x391 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x391;
    if !(!rt::contains(&rt::g_checked(n::G_STANDING, "STANDING")?, &v_w)? && !rt::contains(&rt::g_checked(n::G_EXERCISE_DAY, "EXERCISE_DAY")?, &v_w)?) { continue; }
    l390.push(v_w.clone());
    }
l390 }), &rt::g_checked(n::G__GONE_BACK, "_GONE_BACK")?)?, &rt::g_checked(n::G__SPORT_WORDS, "_SPORT_WORDS")?)?, &rt::g_checked(n::G_WEEKS, "WEEKS")?)?, rt::k(K + 402))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_back_is_the_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y385, &z385)?;
    rt::gset(n::G_ENTRIES, y385);
    rt::gset(n::G__the_part_is_named_today, rt::def(&SIG__the_part_is_named_today, vec![], self::_the_part_is_named_today));
    rt::gset(n::G__REPORTED_COMPLAINT, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G__bad_part_reply, rt::def(&SIG__bad_part_reply, vec![], self::_bad_part_reply));
    let mut y392 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z392 = V::list({ let mut l393: Vec<V> = Vec::new();
    for x394 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u395 = rt::unpack(&x394, 3)?;
    let v_name = u395[0].clone();
    let v_parts = u395[1].clone();
    let v__reply = u395[2].clone();
    if !!rt::contains(rt::k(K + 404), &v_name)? { continue; }
    l393.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 405 /* bad- */), &v_name)?, V::tuple(vec![v_parts.clone(), rt::g_checked(n::G__BAD_PART_WORDS, "_BAD_PART_WORDS")?]), rt::g(n::G__bad_part_reply), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l396: Vec<V> = Vec::new();
    for x397 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x397;
    if !(!rt::contains(&rt::g_checked(n::G_STANDING, "STANDING")?, &v_w)? && !rt::contains(&rt::g_checked(n::G_EXERCISE_DAY, "EXERCISE_DAY")?, &v_w)?) { continue; }
    l396.push(v_w.clone());
    }
l396 }), &rt::g_checked(n::G__GONE_BACK, "_GONE_BACK")?)?, &V::tuple({ let mut l398: Vec<V> = Vec::new();
    for x399 in rt::iter(&rt::g_checked(n::G__SPORT_WORDS, "_SPORT_WORDS")?)? {
    let v_w = x399;
    if !!rt::contains(rt::k(K + 406), &v_w)? { continue; }
    l398.push(v_w.clone());
    }
l398 }))?, &rt::g_checked(n::G_WEEKS, "WEEKS")?)?, rt::k(K + 407))?, rt::k(K + 402))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_part_is_named_today), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l393 });
    rt::iadd(&mut y392, &z392)?;
    rt::gset(n::G_ENTRIES, y392);
    rt::gset(n::G__PROTECT_ASK, rt::k(K + 408).clone());
    rt::gset(n::G__ALL_PART_WORDS, V::tuple({ let mut l400: Vec<V> = Vec::new();
    for x401 in rt::iter(&rt::g_checked(n::G_REGIONS, "REGIONS")?)? {
    let u402 = rt::unpack(&x401, 3)?;
    let v__name = u402[0].clone();
    let v_spelled = u402[1].clone();
    let v__r = u402[2].clone();
    for x403 in rt::iter(&v_spelled)? {
    let v_w = x403;
    l400.push(v_w.clone());
    }
    }
l400 }));
    rt::gset(n::G__PROTECT_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 409))?], &[])?);
    rt::gset(n::G__PROTECT_ALLOWED, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G__PROTECT_FILLERS, "_PROTECT_FILLERS")?, &rt::b(B::set, &[rt::g_checked(n::G__ALL_PART_WORDS, "_ALL_PART_WORDS")?], &[])?)?, &V::set({ let mut t404 = rt::Set::default();
    for x405 in rt::iter(&rt::g_checked(n::G__PROTECT_ASK, "_PROTECT_ASK")?)? {
    let v_phrase = x405;
    for x406 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_w = x406;
    let y404 = v_w.clone();
    rt::set_put(&mut t404, y404)?;
    }
    }
t404 }))?);
    rt::gset(n::G__the_ask_names_nothing_else, rt::def(&SIG__the_ask_names_nothing_else, vec![], self::_the_ask_names_nothing_else));
    rt::gset(n::G__in_the_allow_list, rt::def(&SIG__in_the_allow_list, vec![], self::_in_the_allow_list));
    rt::gset(n::G__protect_reply, rt::def(&SIG__protect_reply, vec![], self::_protect_reply));
    let mut y407 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z407 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 410 /* protect-a-part */).clone(), V::tuple(vec![rt::g_checked(n::G__PROTECT_ASK, "_PROTECT_ASK")?, rt::g_checked(n::G__ALL_PART_WORDS, "_ALL_PART_WORDS")?]), rt::g(n::G__protect_reply), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_STANDING, "STANDING")?, &rt::g_checked(n::G_EXERCISE_DAY, "EXERCISE_DAY")?)?, &rt::g_checked(n::G_WEEKS, "WEEKS")?)?, &rt::g_checked(n::G__GONE_BACK, "_GONE_BACK")?)?, rt::k(K + 411))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_ask_names_nothing_else), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y407, &z407)?;
    rt::gset(n::G_ENTRIES, y407);
    rt::gset(n::G_KNEE_WORDS, rt::k(K + 412).clone());
    rt::gset(n::G__STANDING_KNEE, rt::k(K + 413).clone());
    let mut y408 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z408 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 414 /* bad-knee */).clone(), V::tuple(vec![rt::g_checked(n::G_KNEE_WORDS, "KNEE_WORDS")?, rt::g_checked(n::G__STANDING_KNEE, "_STANDING_KNEE")?]), rt::k(K + 415).clone(), rt::k(K + 416).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y408, &z408)?;
    rt::gset(n::G_ENTRIES, y408);
    rt::gset(n::G_BACK_PREGNANCY_KEEP, rt::k(K + 417).clone());
    rt::gset(n::G_PREGNANT, rt::k(K + 418).clone());
    let mut y409 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z409 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 419 /* back-pain-pregnant */).clone(), V::tuple(vec![rt::k(K + 420).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 421).clone(), rt::add(&V::tuple({ let mut l410: Vec<V> = Vec::new();
    for x411 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x411;
    if !!rt::contains(&rt::g_checked(n::G_BACK_PREGNANCY_KEEP, "BACK_PREGNANCY_KEEP")?, &v_w)? { continue; }
    l410.push(v_w.clone());
    }
l410 }), rt::k(K + 422))?, V::Int(2), rt::k(K + 423).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_back_is_a_back), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y409, &z409)?;
    rt::gset(n::G_ENTRIES, y409);
    rt::gset(n::G__FEVER_ADVICE, rt::k(K + 424).clone());
    rt::gset(n::G__TAKE_A_TEMPERATURE, rt::k(K + 425).clone());
    rt::gset(n::G__take_a_temperature, rt::def(&SIG__take_a_temperature, vec![], self::_take_a_temperature));
    rt::gset(n::G__fever_reply, rt::def(&SIG__fever_reply, vec![], self::_fever_reply));
    rt::gset(n::G__CHICKENPOX_TIMELINE, rt::k(K + 426).clone());
    rt::gset(n::G__chickenpox_reply, rt::def(&SIG__chickenpox_reply, vec![], self::_chickenpox_reply));
    let mut y412 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z412 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 427 /* fever-rest */).clone(), rt::k(K + 428).clone(), rt::g(n::G__fever_reply), rt::k(K + 429).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 430 /* take-a-temperature */).clone(), rt::k(K + 431).clone(), rt::g(n::G__take_a_temperature), rt::k(K + 432).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 433 /* chickenpox */).clone(), rt::k(K + 434).clone(), rt::g(n::G__chickenpox_reply), rt::k(K + 435).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y412, &z412)?;
    rt::gset(n::G_ENTRIES, y412);
    rt::gset(n::G_NUMB_HANDS, rt::k(K + 436).clone());
    rt::gset(n::G_NUMB_ASK, rt::k(K + 437).clone());
    rt::gset(n::G_NUMB_AVOID, rt::k(K + 438).clone());
    rt::gset(n::G_HAND_PARTS, rt::k(K + 439).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 440 /* numb-hands-night */).clone(), V::tuple(vec![rt::k(K + 441).clone(), rt::add(&rt::g_checked(n::G_HAND_PARTS, "HAND_PARTS")?, rt::k(K + 442))?]), rt::g_checked(n::G_NUMB_HANDS, "NUMB_HANDS")?, rt::g_checked(n::G_NUMB_AVOID, "NUMB_AVOID")?, V::Int(0), rt::g_checked(n::G_NUMB_ASK, "NUMB_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 443 /* dead-hand */).clone(), V::tuple(vec![rt::k(K + 444).clone(), rt::g_checked(n::G_HAND_PARTS, "HAND_PARTS")?]), rt::g_checked(n::G_NUMB_HANDS, "NUMB_HANDS")?, rt::g_checked(n::G_NUMB_AVOID, "NUMB_AVOID")?, V::Int(0), rt::g_checked(n::G_NUMB_ASK, "NUMB_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_FOOT_PARTS, rt::k(K + 445).clone());
    rt::gset(n::G_NUMB_FOOT, rt::k(K + 446).clone());
    rt::gset(n::G_NUMB_SHOE, rt::k(K + 447).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 448 /* numb-foot */).clone(), V::tuple(vec![rt::g_checked(n::G_FOOT_PARTS, "FOOT_PARTS")?, rt::k(K + 449).clone()]), rt::g_checked(n::G_NUMB_FOOT, "NUMB_FOOT")?, rt::k(K + 450).clone(), V::Int(1), rt::k(K + 451).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_TIGHT_CHEST, rt::k(K + 452).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 453 /* tight-chest */).clone(), rt::k(K + 454).clone(), rt::g_checked(n::G_TIGHT_CHEST, "TIGHT_CHEST")?, rt::k(K + 455).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 456 /* aching-joints */).clone(), V::tuple(vec![rt::k(K + 457).clone(), rt::g_checked(n::G_HURT, "HURT")?]), rt::k(K + 458).clone(), rt::add(&V::tuple({ let mut l413: Vec<V> = Vec::new();
    for x414 in rt::iter(&rt::g_checked(n::G_AVOID, "AVOID")?)? {
    let v_w = x414;
    if !!rt::contains(&rt::g_checked(n::G_STANDING, "STANDING")?, &v_w)? { continue; }
    l413.push(v_w.clone());
    }
l413 }), rt::k(K + 459))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 460 /* frozen-shoulder */).clone(), rt::k(K + 461).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ARTHRITIS_TAIL, rt::k(K + 464).clone());
    rt::gset(n::G__ARTHRITIS_CURE, rt::k(K + 465).clone());
    rt::gset(n::G__arthritis_reply, rt::def(&SIG__arthritis_reply, vec![], self::_arthritis_reply));
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 466 /* arthritis */).clone(), V::tuple(vec![rt::k(K + 467).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 468))?]), rt::g(n::G__arthritis_reply), rt::k(K + 469).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 470 /* stiff-hands-morning */).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), rt::k(K + 473).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 474 /* rheumatoid-arthritis */).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ANSWERS, rt::k(K + 477).clone());
    rt::gset(n::G_BROKEN_PARTS, rt::k(K + 478).clone());
    rt::gset(n::G_BROKEN_WORDS, rt::k(K + 479).clone());
    rt::gset(n::G_ON_YOUR_FEET, rt::k(K + 480).clone());
    rt::gset(n::G_IN_YOUR_HANDS, rt::k(K + 481).clone());
    rt::gset(n::G_AT_YOUR_SHOULDER, rt::k(K + 482).clone());
    rt::gset(n::G_FOUR_STEPS_REPLY, rt::k(K + 483).clone());
    rt::gset(n::G_IN_YOUR_HANDS_REPLY, rt::k(K + 484).clone());
    rt::gset(n::G_AT_YOUR_SHOULDER_REPLY, rt::k(K + 485).clone());
    rt::gset(n::G__broken_or_sprained, rt::def(&SIG__broken_or_sprained, vec![], self::_broken_or_sprained));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 486 /* broken-or-sprained */).clone(), V::tuple(vec![rt::g_checked(n::G_BROKEN_PARTS, "BROKEN_PARTS")?, rt::g_checked(n::G_BROKEN_WORDS, "BROKEN_WORDS")?]), rt::g(n::G__broken_or_sprained), rt::k(K + 487).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let mut y415 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z415 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 488 /* sweating */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 492 /* whiten-teeth */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 496 /* nails-grow */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_nail_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y415, &z415)?;
    rt::gset(n::G_ENTRIES, y415);
    let mut y416 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z416 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 500 /* physio-or-stretch */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y416, &z416)?;
    rt::gset(n::G_ENTRIES, y416);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 504 /* health-complaint */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_MOLE_CHANGE, rt::k(K + 508).clone());
    rt::gset(n::G_MOLE_HAPPENING, rt::k(K + 509).clone());
    rt::gset(n::G__MOLE_CLEAR, rt::b(B::frozenset, &[rt::split(rt::k(K + 510))?], &[])?);
    rt::gset(n::G__MOLE_CHANGED_TEXT, rt::k(K + 511).clone());
    rt::gset(n::G__MOLE_ORDINARY_TEXT, rt::k(K + 512).clone());
    rt::gset(n::G__CHECK_HOW_TO, rt::pattern(rt::k(K + 513), &V::Int(2))?);
    rt::gset(n::G__NEW_SUBJECT, rt::k(K + 514).clone());
    rt::gset(n::G__a_bare_followup, rt::def(&SIG__a_bare_followup, vec![], self::_a_bare_followup));
    rt::gset(n::G_MOLE_REMOVE, rt::k(K + 515).clone());
    rt::gset(n::G__MOLE_REMOVE_TEXT, rt::k(K + 516).clone());
    rt::gset(n::G__mole_reply, rt::def(&SIG__mole_reply, vec![], self::_mole_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 517 /* changing-mole */).clone(), V::tuple(vec![rt::k(K + 518).clone(), rt::add(&rt::g_checked(n::G_MOLE_CHANGE, "MOLE_CHANGE")?, &rt::g_checked(n::G_MOLE_REMOVE, "MOLE_REMOVE")?)?]), rt::g(n::G__mole_reply), rt::k(K + 519).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_PAINKILLER_NAMES, rt::k(K + 520).clone());
    rt::gset(n::G__NOT_THE_TABLET, rt::k(K + 521).clone());
    rt::gset(n::G__KIDNEY_WORDS, rt::k(K + 522).clone());
    rt::gset(n::G__NOT_AN_NSAID, rt::k(K + 523).clone());
    rt::gset(n::G__the_organ_the_painkiller_upsets, rt::def(&SIG__the_organ_the_painkiller_upsets, vec![], self::_the_organ_the_painkiller_upsets));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 524 /* painkiller-stomach */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINKILLER_NAMES, "PAINKILLER_NAMES")?, rt::k(K + 525).clone()]), rt::g(n::G__the_organ_the_painkiller_upsets), rt::add(&rt::g_checked(n::G__NOT_THE_TABLET, "_NOT_THE_TABLET")?, rt::k(K + 526))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 527 /* painkiller-and-alcohol */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINKILLER_NAMES, "PAINKILLER_NAMES")?, rt::k(K + 528).clone()]), rt::k(K + 529).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_TABLET, "_NOT_THE_TABLET")?, rt::k(K + 530))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 531 /* painkiller-how-fast */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINKILLER_NAMES, "PAINKILLER_NAMES")?, rt::k(K + 532).clone()]), rt::k(K + 533).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_TABLET, "_NOT_THE_TABLET")?, rt::k(K + 534))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 535 /* painkiller-and-the-blood */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINKILLER_NAMES, "PAINKILLER_NAMES")?, rt::k(K + 536).clone()]), rt::k(K + 537).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_TABLET, "_NOT_THE_TABLET")?, rt::k(K + 538))?, V::Int(0), rt::k(K + 539).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 540 /* painkiller-and-sleep */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINKILLER_NAMES, "PAINKILLER_NAMES")?, rt::k(K + 541).clone()]), rt::k(K + 542).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_TABLET, "_NOT_THE_TABLET")?, rt::k(K + 543))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__WAX_FIRST_REPLY, rt::k(K + 544).clone());
    rt::gset(n::G__SHAVE_FIRST_REPLY, rt::k(K + 545).clone());
    rt::gset(n::G__WAX_WORDS, rt::const_set(rt::k(K + 546), true));
    rt::gset(n::G__hair_removal, rt::def(&SIG__hair_removal, vec![], self::_hair_removal));
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G__BEARD_TRIM_WORDS, rt::const_set(rt::k(K + 547), true));
    rt::gset(n::G__BLADE_WORDS, rt::const_set(rt::k(K + 548), true));
    rt::gset(n::G__SHAVE_BURN_WORDS, rt::const_set(rt::k(K + 549), true));
    rt::gset(n::G__BEARD_TRIM_REPLY, rt::k(K + 550).clone());
    rt::gset(n::G__STRAIGHT_SHAVE_REPLY, rt::k(K + 551).clone());
    rt::gset(n::G__RAZOR_BLADE_REPLY, rt::k(K + 552).clone());
    rt::gset(n::G__RAZOR_BURN_REPLY, rt::k(K + 553).clone());
    rt::gset(n::G__face_shaving, rt::def(&SIG__face_shaving, vec![], self::_face_shaving));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 554 /* face-shaving */).clone(), rt::k(K + 555).clone(), rt::g(n::G__face_shaving), rt::k(K + 556).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 557 /* hair-removal */).clone(), rt::k(K + 558).clone(), rt::g(n::G__hair_removal), rt::k(K + 559).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HEAL_PARTS, rt::k(K + 560).clone());
    rt::gset(n::G__HEAL_TIME, rt::k(K + 561).clone());
    rt::gset(n::G__A_REST_NOT_A_BONE, rt::pattern(rt::k(K + 562), &V::Int(0))?);
    rt::gset(n::G__A_HEALING_WORD, rt::pattern(rt::k(K + 563), &V::Int(0))?);
    rt::gset(n::G__A_PART_NAMED, rt::k(K + 564).clone());
    rt::gset(n::G__A_JOINT_OF_MEAT, rt::pattern(rt::k(K + 565), &V::Int(0))?);
    rt::gset(n::G__not_a_break_from_work, rt::def(&SIG__not_a_break_from_work, vec![], self::_not_a_break_from_work));
    rt::gset(n::G__healing, rt::def(&SIG__healing, vec![], self::_healing));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 566 /* bone-healing */).clone(), V::tuple(vec![rt::g_checked(n::G__HEAL_PARTS, "_HEAL_PARTS")?, rt::g_checked(n::G__HEAL_TIME, "_HEAL_TIME")?]), rt::g(n::G__healing), rt::k(K + 567).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_break_from_work), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ACHE_WORDS, rt::b(B::frozenset, &[rt::k(K + 568).clone()], &[])?);
    rt::gset(n::G_COMPRESS_WORDS, rt::b(B::frozenset, &[rt::k(K + 569).clone()], &[])?);
    rt::gset(n::G__ON_A_BODY, rt::k(K + 570).clone());
    rt::gset(n::G__HEAT_OR_ICE_THE_THING, rt::pattern(rt::k(K + 571), &V::Int(0))?);
    rt::gset(n::G__A_THING_THAT_IS_NOT_A_BODY, rt::b(B::frozenset, &[rt::k(K + 572).clone()], &[])?);
    rt::gset(n::G__NOT_ON_A_BODY, rt::k(K + 573).clone());
    rt::gset(n::G__a_place_you_would_ice, rt::def(&SIG__a_place_you_would_ice, vec![], self::_a_place_you_would_ice));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 574 /* heat-or-ice */).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), rt::k(K + 577).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_place_you_would_ice), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MUSCLE_PARTS, rt::k(K + 578).clone());
    rt::gset(n::G__muscle_healing, rt::def(&SIG__muscle_healing, vec![], self::_muscle_healing));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 579 /* muscle-healing */).clone(), V::tuple(vec![rt::g_checked(n::G__MUSCLE_PARTS, "_MUSCLE_PARTS")?, rt::g_checked(n::G__HEAL_TIME, "_HEAL_TIME")?]), rt::g(n::G__muscle_healing), rt::k(K + 580).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 581 /* piercing-infection */).clone(), rt::k(K + 582).clone(), rt::g(n::G__piercing_infection), rt::k(K + 583).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_piercing_in_trouble), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TAMPON_WORD, rt::pattern(rt::k(K + 584 /* \\btampons?\\b */), &V::Int(0))?);
    rt::gset(n::G__NOT_A_TAMPON_LINE, rt::pattern(rt::k(K + 585), &V::Int(0))?);
    rt::gset(n::G__a_tampon_worn_too_long, rt::def(&SIG__a_tampon_worn_too_long, vec![], self::_a_tampon_worn_too_long));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 586 /* tampon-how-long */).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_tampon_worn_too_long), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_7() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 589 /* the-wait-at-a-walk-in-centre */).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), V::Int(0), rt::k(K + 593).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__OFF_A_THING, rt::k(K + 594).clone());
    rt::gset(n::G__FALL_AVOID, rt::k(K + 595).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 596 /* came-off-a-thing */).clone(), V::tuple(vec![rt::g_checked(n::G__OFF_A_THING, "_OFF_A_THING")?, rt::k(K + 597).clone()]), rt::k(K + 598).clone(), rt::g_checked(n::G__FALL_AVOID, "_FALL_AVOID")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
