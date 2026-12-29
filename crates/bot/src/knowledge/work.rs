//! Generated from `bot/knowledge/work.py` by tools/py2rs.py.
//!
//! Work: getting a job, and the days after it.
//!
//! Keyed by the situation someone brings (a colleague taking the credit, a deadline brought
//! forward, a first day on Monday), so one entry answers the question and the vented version of
//! it. Where a script helps, the entry gives the words to say, because that is the part people
//! are actually stuck on. Nothing here needs a jurisdiction: the advice is about how to act, and
//! where rights are involved it says to check the contract or a free service rather than
//! guessing at the law.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 285;
const K: u32 = 53596;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 23006;
    pub const G_lexicon: u32 = 23007;
    pub const G_IMPROVE: u32 = 23008;
    pub const G_entry: u32 = 23009;
    pub const G_NERVES_BODY: u32 = 23010;
    pub const G_TOLD_OFF: u32 = 23011;
    pub const G_nerves_opening: u32 = 23012;
    pub const G_lookup: u32 = 23013;
    pub const G_ANSWERS: u32 = 23014;
    pub const G_NERVES: u32 = 23015;
    pub const G_GOOD_NEWS: u32 = 23016;
    pub const G_MANAGING_ASKS: u32 = 23017;
    pub const G_NOT_PAY_RAISE: u32 = 23018;
    pub const G_SAY_NO_POLITELY: u32 = 23019;
    pub const G_BREAK_WORK_CUES: u32 = 23020;
    pub const G_STATUS_TELL: u32 = 23021;
    pub const G_WORK_SUBJECT: u32 = 23022;
    pub const G_IN_LAW: u32 = 23023;
    pub const G_IN_LAW_JOB: u32 = 23024;
    pub const G_INJURY_WORDS: u32 = 23025;
    pub const G_CLAIMING_WORDS: u32 = 23026;
    pub const G__A_BODY_PART_THAT_HURTS: u32 = 23027;
    pub const G__A_THING_THAT_HAPPENED: u32 = 23028;
    pub const G__SOMEONE_ELSE: u32 = 23029;
    pub const G__MY_OWN: u32 = 23030;
    pub const G__it_is_their_own_dismissal: u32 = 23031;
    pub const G__CHOOSING_A_NAME: u32 = 23032;
    pub const G__not_choosing_a_name: u32 = 23033;
    pub const G__WRITING_A_REFERENCE: u32 = 23034;
    pub const G__writing_one_not_needing_one: u32 = 23035;
    pub const G__not_a_body_part_that_hurts: u32 = 23036;
    pub const G__it_is_about_claiming: u32 = 23037;
    pub const G__ASKING_TO_ASK: u32 = 23038;
    pub const G__the_asking_has_its_own_answer: u32 = 23039;
    pub const G_A_NAMED_WAR: u32 = 23040;
    pub const G__a_named_war: u32 = 23041;
    pub const G__said_text: u32 = 23042;
    pub const G__WHO_TO_GO_TO: u32 = 23043;
    pub const G__a_who_ask_is_a_route: u32 = 23044;
    pub const G__said: u32 = 23045;
    pub const G__CRY_WORD: u32 = 23046;
    pub const G__FIRST_PERSON: u32 = 23047;
    pub const G__ANOTHER_PERSON: u32 = 23048;
    pub const G__NOBODY_ELSE: u32 = 23049;
    pub const G__whose_tears: u32 = 23050;
    pub const G__my_own_tears: u32 = 23051;
    pub const G__someone_elses_tears: u32 = 23052;
    pub const G_VIOLENT_AT_WORK: u32 = 23053;
    pub const G__BULLY_REPLY: u32 = 23054;
    pub const G__GOING_BACK: u32 = 23055;
    pub const G__GOING_BACK_LINE: u32 = 23056;
    pub const G__GOING_BACK_WRONG: u32 = 23057;
    pub const G__GOING_BACK_DONT_WANT: u32 = 23058;
    pub const G__GOING_BACK_PREP: u32 = 23059;
    pub const G__GOING_BACK_NERVES: u32 = 23060;
    pub const G__GOING_BACK_TIRED: u32 = 23061;
    pub const G__GOING_BACK_LEAVE: u32 = 23062;
    pub const G__GOING_BACK_SICK: u32 = 23063;
    pub const G__GOING_BACK_THEIRS: u32 = 23064;
    pub const G__going_back: u32 = 23065;
    pub const G__bullying: u32 = 23066;
    pub const G_A_JOB_IN_LINE: u32 = 23067;
    pub const G_A_DRESS_CODE_IN_LINE: u32 = 23068;
    pub const G_AN_OCCASION_IN_LINE: u32 = 23069;
    pub const G_not_a_dress_code_off_the_job: u32 = 23070;
    pub const G_INTERVIEW_NERVES: u32 = 23071;
    pub const G__interview_nerves: u32 = 23072;
    pub const G_PRESENTATION_NERVES: u32 = 23073;
    pub const G_SHAPE_OF_THE_INTERVIEW: u32 = 23074;
    pub const G__presentation_nerves: u32 = 23075;
    pub const G_WHAT_HAPPENS_AT_AN_INTERVIEW: u32 = 23076;
    pub const G__interview_prep: u32 = 23077;
    pub const G_SAY_NO_FOOD: u32 = 23078;
    pub const G__say_no: u32 = 23079;
    pub const G__ANOTHER_PERSON_WORDS: u32 = 23080;
    pub const G__FIRST_DAY_ASKS: u32 = 23081;
    pub const G__first_day: u32 = 23082;
    pub const G__pay_and_hours: u32 = 23083;
    pub const G_SLEEP_TALK: u32 = 23084;
    pub const G_REVIEW_ANCHOR: u32 = 23085;
    pub const G__about_a_slip: u32 = 23086;
    pub const G__defensive_review: u32 = 23087;
    pub const G__BOSS: u32 = 23088;
    pub const G__COLLEAGUE_OPENING: u32 = 23089;
    pub const G__BOSS_REPLY: u32 = 23090;
    pub const G__PEER_REPLY: u32 = 23091;
    pub const G__difficult_colleague: u32 = 23092;
    pub const G__DAYS_WORD: u32 = 23093;
    pub const G__DAYS_A_WEEK: u32 = 23094;
    pub const G__QUOTED_DAYS: u32 = 23095;
    pub const G__weeks_figure: u32 = 23096;
    pub const G__FIVE_DAY_TEXT: u32 = 23097;
    pub const G__NOT_BODY_WEIGHT: u32 = 23098;
    pub const G__CARRY_OVER: u32 = 23099;
    pub const G__ASKS_THE_BALANCE: u32 = 23100;
    pub const G__WHERE_THE_BALANCE_IS: u32 = 23101;
    pub const G__SOMEONE_ELSES_WEEK: u32 = 23102;
    pub const G__the_week_they_said: u32 = 23103;
    pub const G__their_balance: u32 = 23104;
    pub const G__holiday_entitlement: u32 = 23105;
    pub const G__PEOPLE_AT_HOME: u32 = 23106;
    pub const G__the_smell: u32 = 23107;
    pub const G__TELL_AT_WORK: u32 = 23108;
    pub const G__TELL_AT_HOME: u32 = 23109;
    pub const G__BABY_AT_HOME: u32 = 23110;
    pub const G__QUIET_AT_WORK: u32 = 23111;
    pub const G__COLLEAGUE_WORD: u32 = 23112;
    pub const G__COLLEAGUE_A_VOICE: u32 = 23113;
    pub const G__COLLEAGUE_A_RADIO: u32 = 23114;
    pub const G__COLLEAGUE_A_NOISE: u32 = 23115;
    pub const G__COLLEAGUE_TAIL: u32 = 23116;
    pub const G__QUIET_WITH_A_COLLEAGUE: u32 = 23117;
    pub const G__QUIET_WITH_A_RADIO: u32 = 23118;
    pub const G__QUIET_WITH_NOISE: u32 = 23119;
    pub const G__PLAYING_NOISE: u32 = 23120;
    pub const G__WITH_SOMEONE_AT_WORK: u32 = 23121;
    pub const G__NOISE_WORDS: u32 = 23122;
    pub const G__a_person_and_a_noise: u32 = 23123;
    pub const G__QUIET_WITH_A_BABY: u32 = 23124;
    pub const G__quiet_hour: u32 = 23125;
    pub const G__says_it: u32 = 23126;
    pub const G__says_someone_at_work: u32 = 23127;
    pub const G__tell_about_a_smell: u32 = 23128;
    pub const G__DAYS_OFF_WORDS: u32 = 23129;
    pub const G__SHIFT_TEXT: u32 = 23130;
    pub const G_ROTA_WORDS: u32 = 23131;
    pub const G_ROTA_CHANGE_WORDS: u32 = 23132;
    pub const G_FEELING_WORDS: u32 = 23133;
    pub const G_PERMISSION_ASK: u32 = 23134;
    pub const G__SHIFT_VERDICT_TEXT: u32 = 23135;
    pub const G__LEAVE_TEXT: u32 = 23136;
    pub const G__LEAVE_WORDS: u32 = 23137;
    pub const G__TRAVEL_WORDS: u32 = 23138;
    pub const G__DAYS_OFF_TEXT: u32 = 23139;
    pub const G__shift_changed_reply: u32 = 23140;
    pub const G_STUDENT_VISA_HOURS: u32 = 23141;
    pub const G_NOT_VISA_HOURS: u32 = 23142;
    pub const G__CV_PROFILE_REPLY: u32 = 23143;
    pub const G__NOTICE_CAN_THEY: u32 = 23144;
    pub const G__NOTICE_HOW_MUCH: u32 = 23145;
    pub const G__NOTICE_GARDEN: u32 = 23146;
    pub const G__NOTICE_PAID_INSTEAD: u32 = 23147;
    pub const G__notice_reply: u32 = 23148;
    pub const G__BURNOUT_WHAT: u32 = 23149;
    pub const G__burnout_card: u32 = 23150;
    pub const G_COMPANY_CLOSING: u32 = 23151;
    pub const G__EACH_WAY_TIME: u32 = 23152;
    pub const G__a_journey_that_costs_time: u32 = 23153;
    pub const G__LOST_IN_WHAT_I_WANT: u32 = 23154;
    pub const G__SUIT: u32 = 23155;
    pub const G__THE_WORK_NAMED: u32 = 23156;
    pub const G__not_a_thing_to_wear: u32 = 23157;
    pub const G__SCHOOL_LEAVER: u32 = 23158;
    pub const G__not_the_school_leaver_question: u32 = 23159;
    pub const G__not_saying_they_are_lost_or_wearing_it: u32 = 23160;
    pub const G__not_lost_in_what_they_want: u32 = 23161;
    pub const G__WEEKEND_AT_WORK: u32 = 23162;
    pub const G__WORK_IS_THE_ADVICE: u32 = 23163;
    pub const G__the_weekend_is_a_working_one: u32 = 23164;
    pub const G__STANDING_UP_HAPPENS: u32 = 23165;
    pub const G__A_BODY_UP_WORD: u32 = 23166;
    pub const G__A_ROOM_NAMED: u32 = 23167;
    pub const G_a_body_standing: u32 = 23168;
    pub const G__MEET_VERB: u32 = 23169;
    pub const G__the_room_and_not_the_verb_meet: u32 = 23170;
    pub const G_JOB_PLACES: u32 = 23171;
    pub const G_JOB_PLACE_REPLIES: u32 = 23172;
    pub const G_JOB_PLACE_LANDMARK: u32 = 23173;
    pub const G_JOB_PLACE_AS_A_CONSTRAINT: u32 = 23174;
    pub const G__job_in_a_place: u32 = 23175;
    pub const G__not_a_named_place: u32 = 23176;
    pub const G_JOB_PLACE_WORDS: u32 = 23177;
    pub const G__A_WHAT_TO_DO_ASK: u32 = 23178;
    pub const G__asks_what_to_do: u32 = 23179;
    pub const G__WAGE_VERBS: u32 = 23180;
    pub const G__WAGE_NOUNS: u32 = 23181;
    pub const G__WAGE_MISSING: u32 = 23182;
    pub const G__UNPAID_WAGE_PHRASES: u32 = 23183;
    pub const G_ENTRIES: u32 = 23184;
    pub const G__ONE_OFF_STALL: u32 = 23185;
    pub const G__SELL_FOOD_REPLY: u32 = 23186;
    pub const G__sell_food_from_home: u32 = 23187;
    pub const G_WORK_ADDITIONS: u32 = 23188;
    pub const G__JOB_WORDS: u32 = 23189;
    pub const G__HOURS_WORDS: u32 = 23190;
    pub const G__WORK_WORDS: u32 = 23191;
    pub const G_WORK_DEFINITION_ASKS: u32 = 23192;
    pub const G__work_word: u32 = 23193;
    pub const G_DAY_TABLE: u32 = 23194;
    pub const G_DAY_ALIASES: u32 = 23195;
    pub const G_DAY_WORDS: u32 = 23196;
    pub const G_DAY_JOB_WORDS: u32 = 23197;
    pub const G__name: u32 = 23198;
    pub const G__alias: u32 = 23199;
    pub const G__job_named: u32 = 23200;
    pub const G__ABOUT_SOMETHING: u32 = 23201;
    pub const G__job_day: u32 = 23202;
    pub const G_PAPER_ROUND_PAY: u32 = 23203;
    pub const G_PAPER_ROUND_AGE: u32 = 23204;
    pub const G_PAPER_ROUND_WHY: u32 = 23205;
    pub const G_PAPER_ROUND_WORTH: u32 = 23206;
    pub const G_PAPER_ROUND_SELF: u32 = 23207;
    pub const G_PAPER_ROUND_WORDS: u32 = 23208;
    pub const G_PAPER_ROUND_ASK: u32 = 23209;
    pub const G_PAPER_ROUND_PAY_ASK: u32 = 23210;
    pub const G_PAPER_ROUND_WORTH_ASK: u32 = 23211;
    pub const G_PAPER_ROUND_AGE_ASK: u32 = 23212;
    pub const G_PAPER_ROUND_SOMEONE: u32 = 23213;
    pub const G__paper_round: u32 = 23214;
    pub const G__a_criminal_record: u32 = 23215;
    pub const G__PASSED_OVER: u32 = 23216;
    pub const G_PAY_TABLE: u32 = 23217;
    pub const G_PAY_WORDS: u32 = 23218;
    pub const G_PAY_ALIASES: u32 = 23219;
    pub const G_PAY_JOB_WORDS: u32 = 23220;
    pub const G__PAY_ASK_IS_THEIRS: u32 = 23221;
    pub const G__pay_job_named: u32 = 23222;
    pub const G__job_pay: u32 = 23223;
}


/// True when the person is asking about their own sacking, not telling us someone else's.
///
/// The bare event words are the subject now, so "my husband was sacked from his job" reached the
/// interview answer; that line is news about a husband and belongs with the comfort card. A line
/// that says "me" or "my job" as well is the person's own, so "my boss sacked me" still counts.
pub fn _it_is_their_own_dismissal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4).clone(), v_said.clone()], &[])?)));
}
static SIG__it_is_their_own_dismissal: rt::Sig = rt::Sig { name: "_it_is_their_own_dismissal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is choosing who to name, which is the who-to-ask card's question.
///
/// The check card reads the bare noun, so "i have no experience what can i use as a reference"
/// reached it and got told the questions a reference check asks - an answer to a question
/// nobody asked, from a person with no manager to name. The words that say "which name do I
/// put down" stand the check card down; "no experience" and "first job" are no longer part of
/// its key, because they belong to the person choosing, not to the check.
pub fn _not_choosing_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__CHOOSING_A_NAME), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_choosing_a_name: rt::Sig = rt::Sig { name: "_not_choosing_a_name", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is somebody writing a reference, not somebody needing one.
///
/// Three questions share the noun. "Who should I use as a reference" is the person job-hunting
/// (the references entry), "will they check my references" is what happens afterwards (the
/// reference-check entry), and "how do I write a reference letter" is the manager's half (this
/// entry). A line only reaches this card when it says the letter is being written or given:
/// "do i need a reference for a first job" and "do i have to give a reference for a leaver"
/// were both answered with how to word one, because the bare noun plus a stray word was enough.
pub fn _writing_one_not_needing_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(self::_said(&[{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::g(n::G__WRITING_A_REFERENCE)])?);
}
static SIG__writing_one_not_needing_one: rt::Sig = rt::Sig { name: "_writing_one_not_needing_one", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a part of the body hurting, so the body cards answer it.
///
/// The health-and-safety entry keeps every line about something that happened at work - a slip,
/// a fall, an injury, a hazard to report - and stands down when the line is only a part that
/// hurts, because "my back hurts at work" is the back question with a place in it.
pub fn _not_a_body_part_that_hurts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o18) { o18 } else { { let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BODY_PART_THAT_HURTS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_THING_THAT_HAPPENED), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_body_part_that_hurts: rt::Sig = rt::Sig { name: "_not_a_body_part_that_hurts", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line holds a ticket but no money coming back.
pub fn _it_is_about_claiming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(self::_said(&[{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::g(n::G_CLAIMING_WORDS)])?);
}
static SIG__it_is_about_claiming: rt::Sig = rt::Sig { name: "_it_is_about_claiming", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about how to ask for the arrangement, which the wording row owns.
pub fn _the_asking_has_its_own_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKING_TO_ASK), "search", &[self::_said_text(&[{ let o24 = v_understood.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }])?], &[])?)));
}
static SIG__the_asking_has_its_own_answer: rt::Sig = rt::Sig { name: "_the_asking_has_its_own_answer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line names a war, which is nobody's clash with a colleague.
pub fn _a_named_war(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_WAR), "search", &[self::_said_text(&[{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }])?], &[])?)));
}
static SIG__a_named_war: rt::Sig = rt::Sig { name: "_a_named_war", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as the person typed it, for the replies that say their own word back.
pub fn _said_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::str(&{ let o28 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } } } }));
}
static SIG__said_text: rt::Sig = rt::Sig { name: "_said_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is asking which person or office to approach.
pub fn _a_who_ask_is_a_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__WHO_TO_GO_TO), "search", &[rt::lower(&self::_said_text(&[v_understood.clone()])?)?], &[])?)));
}
static SIG__a_who_ask_is_a_route: rt::Sig = rt::Sig { name: "_a_who_ask_is_a_route", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line uses one of these words or phrases (whole words, case-blind).
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_phrase = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o30 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o29 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 5 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?;
    'l32: for x31 in rt::iter(&v_phrases)? {
        v_phrase = x31;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 7 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood", "phrases"], positional: 2, vararg: false, kwarg: false };

/// 'mine' when the person writing is crying, 'theirs' when it is someone else, else None.
pub fn _whose_tears(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_said = V::Undef;
    let mut v_near = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l35: for x34 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_words)?)], &[])?)? {
        v_i = x34;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &v_i, &rt::add(&v_i, &V::Int(2))?, &V::None)?], &[])?;
        if !(rt::truthy(&rt::method(&rt::g(n::G__CRY_WORD), "fullmatch", &[rt::index(&v_words, &v_i)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__CRY_WORD), "fullmatch", &[v_said.clone()], &[])?)) {
            continue 'l35;
        }
        v_near = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &V::Int(4))?], &[])?, &v_i, &V::None)?], &[])?;
        if (rt::truthy(&v_i) && rt::contains(rt::k(K + 9), &rt::index(&v_words, &rt::sub(&v_i, &V::Int(1))?)?)?) {
            return Ok(rt::k(K + 10 /* mine */).clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G__NOBODY_ELSE), "search", &[v_near.clone()], &[])?) {
            return Ok(rt::k(K + 10 /* mine */).clone());
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__FIRST_PERSON), "search", &[v_near.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_PERSON), "search", &[v_near.clone()], &[])?)) {
            return Ok(rt::k(K + 10 /* mine */).clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_PERSON), "search", &[v_near.clone()], &[])?) {
            return Ok(rt::k(K + 11 /* theirs */).clone());
        }
    }
    return Ok(V::None);
}
static SIG__whose_tears: rt::Sig = rt::Sig { name: "_whose_tears", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// False on the lines where someone else is the one crying.
pub fn _my_own_tears(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::eq_str(&self::_whose_tears(&[self::_said_text(&[{ let o37 = v_understood.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }])?])?, "theirs")));
}
static SIG__my_own_tears: rt::Sig = rt::Sig { name: "_my_own_tears", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False on the lines where the person writing is the one crying.
pub fn _someone_elses_tears(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::eq_str(&self::_whose_tears(&[self::_said_text(&[{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }])?])?, "mine")));
}
static SIG__someone_elses_tears: rt::Sig = rt::Sig { name: "_someone_elses_tears", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which return this is: somebody else's, from leave with a baby, from being signed off, the
/// tiredness, or the nerves.
pub fn _going_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 12).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_WRONG));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 13).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_THEIRS));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 14).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_LEAVE));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 15).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_SICK));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 16).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_DONT_WANT));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 17).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_TIRED));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 18).clone()])?) {
        return Ok(rt::g(n::G__GOING_BACK_NERVES));
    }
    return Ok(rt::g(n::G__GOING_BACK_PREP));
}
static SIG__going_back: rt::Sig = rt::Sig { name: "_going_back", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bullying answer, with the police signpost in front when the line names violence.
pub fn _bullying(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_VIOLENT_AT_WORK)])?) {
        return Ok(rt::add(rt::k(K + 19), &rt::g(n::G__BULLY_REPLY))?);
    }
    return Ok(rt::g(n::G__BULLY_REPLY));
}
static SIG__bullying: rt::Sig = rt::Sig { name: "_bullying", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line names a dress code or an occasion and no job.
pub fn not_a_dress_code_off_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_A_JOB_IN_LINE)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&self::_said(&[v_understood.clone(), rt::add(&rt::g(n::G_A_DRESS_CODE_IN_LINE), &rt::g(n::G_AN_OCCASION_IN_LINE))?])?)));
}
static SIG_not_a_dress_code_off_the_job: rt::Sig = rt::Sig { name: "not_a_dress_code_off_the_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The nerves answer, with the body named first when the line is a symptom.
pub fn _interview_nerves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_NERVES_BODY)])?) {
        return Ok(rt::add(&rt::add(&crate::knowledge::wording::nerves_opening(&[self::_said_text(&[v_understood.clone()])?, rt::k(K + 20 /* before an interview */).clone(), rt::k(K + 21).clone()])?, rt::k(K + 22))?, &rt::g(n::G_INTERVIEW_NERVES))?);
    }
    return Ok(rt::g(n::G_INTERVIEW_NERVES));
}
static SIG__interview_nerves: rt::Sig = rt::Sig { name: "_interview_nerves", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The presentation answer, with the body named first when the line is a symptom.
pub fn _presentation_nerves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_NERVES_BODY)])?) {
        return Ok(rt::add(&rt::add(&rt::add(&crate::knowledge::wording::nerves_opening(&[self::_said_text(&[v_understood.clone()])?, rt::k(K + 23 /* before a talk */).clone(), rt::k(K + 24 /* adrenaline, and it drops once you are a minute in */).clone()])?, rt::k(K + 25 /* . Eat something plain first, then  */))?, &rt::lower(&rt::index(&rt::g(n::G_PRESENTATION_NERVES), &V::Int(0))?)?)?, &rt::slice(&rt::g(n::G_PRESENTATION_NERVES), &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::g(n::G_PRESENTATION_NERVES));
}
static SIG__presentation_nerves: rt::Sig = rt::Sig { name: "_presentation_nerves", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _interview_prep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::k(K + 26).clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_SHAPE_OF_THE_INTERVIEW)])?) {
        return Ok(rt::g(n::G_WHAT_HAPPENS_AT_AN_INTERVIEW));
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_NERVES)])?) {
        return Ok(rt::add(rt::k(K + 27), &v_reply)?);
    }
    return Ok(v_reply.clone());
}
static SIG__interview_prep: rt::Sig = rt::Sig { name: "_interview_prep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Main's one-sentence refusal, and the table version where the line names food or drink.
pub fn _say_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o41 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o41) { o41 } else { { let o40 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if { let mut r42 = false;
    'g42: for x43 in rt::iter(&rt::g(n::G_SAY_NO_FOOD))? {
    let v_word = x43;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 28 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 28 /* \\b */))?, v_text.clone()], &[])?) { r42 = true; break 'g42; }
    }
r42 } {
        return Ok(rt::k(K + 29).clone());
    }
    return Ok(rt::g(n::G_SAY_NO_POLITELY));
}
static SIG__say_no: rt::Sig = rt::Sig { name: "_say_no", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _first_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    if (rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_NERVES)])?) && rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G__ANOTHER_PERSON_WORDS)])?) && !rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G__FIRST_DAY_ASKS)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 30).clone()])?) {
        return Ok(rt::k(K + 31).clone());
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 32).clone()])?) {
        v_reply = rt::k(K + 33).clone();
        if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_GOOD_NEWS)])?) {
            return Ok(rt::add(rt::k(K + 34 /* Congratulations.  */), &v_reply)?);
        }
        return Ok(v_reply.clone());
    }
    v_reply = rt::k(K + 35).clone();
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_GOOD_NEWS)])?) {
        return Ok(rt::add(rt::k(K + 36), &v_reply)?);
    }
    return Ok(v_reply.clone());
}
static SIG__first_day: rt::Sig = rt::Sig { name: "_first_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which rule the line is about: overtime pay, the 48-hour week, breaks, zero hours, unpaid
/// leave, or a change to your hours. The words in the line pick the branch, so one entry answers
/// the whole family of questions people ask about their hours and their pay.
pub fn _pay_and_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    if (rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 37).clone()])?) && rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 38).clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 39).clone()])?) {
        return Ok(rt::k(K + 40).clone());
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 41).clone()])?) {
        return Ok(rt::k(K + 42).clone());
    }
    if (rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_BREAK_WORK_CUES)])?) && rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 43).clone()])?)) {
        return Ok(rt::k(K + 44).clone());
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 45).clone()])?) {
        return Ok(rt::k(K + 46).clone());
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 47).clone()])?) {
        return Ok(rt::k(K + 48).clone());
    }
    if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 49).clone()])?) {
        if rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 50).clone()])?) {
            return Ok(rt::k(K + 51).clone());
        }
        return Ok(rt::k(K + 52).clone());
    }
    if (rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 37).clone()])?) && rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 38).clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_WORK_SUBJECT)])?) {
        return Ok(V::None);
    }
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o45 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o45) { o45 } else { { let o44 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 5 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), v_line.clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53 /* \\b(?:when|if|every time)\\b[^.?!]*\\bbreak(?:s|ing)?\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\bbreak(?:s|ing)?\\s+down\\b */).clone(), v_line.clone()], &[])?) && !rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 55).clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_INJURY_WORDS)])?) && !rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_BREAK_WORK_CUES)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_IN_LAW), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_said(&[v_understood.clone(), rt::g(n::G_IN_LAW_JOB)])?)) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 56).clone());
}
static SIG__pay_and_hours: rt::Sig = rt::Sig { name: "_pay_and_hours", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _about_a_slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_said(&[{ let mut d46 = rt::Dict::default();
rt::dict_put(&mut d46, rt::k(K + 3 /* clean */).clone(), v_text.clone())?;
V::dict(d46) }, rt::g(n::G_REVIEW_ANCHOR)])?);
}
static SIG__about_a_slip: rt::Sig = rt::Sig { name: "_about_a_slip", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _defensive_review(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    v_line = { let o48 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o47 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_turns = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&{ let o51 = rt::get(&v_memory, rt::k(K + 57 /* turns */))?; if rt::truthy(&o51) { o51 } else { V::list(vec![]) } })? {
    let v_t = x50;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l49.push(v_t.clone());
    }
l49 });
    v_earlier = rt::join(rt::k(K + 0 /*   */), { let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_t = x53;
    l52.push({ let o54 = rt::get(&v_t, rt::k(K + 58 /* user */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 1 /*  */).clone() } });
    }
l52 })?;
    if (!rt::truthy(&self::_about_a_slip(&[v_line.clone()])?) && !rt::truthy(&self::_about_a_slip(&[v_earlier.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 59).clone());
}
static SIG__defensive_review: rt::Sig = rt::Sig { name: "_defensive_review", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The colleague answer, and the boss version without the public question and the manager.
pub fn _difficult_colleague(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__BOSS), "search", &[v_text.clone()], &[])?) { rt::g(n::G__BOSS_REPLY) } else { rt::g(n::G__PEER_REPLY) });
}
static SIG__difficult_colleague: rt::Sig = rt::Sig { name: "_difficult_colleague", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// 5.6 weeks of a working week, as a reader would say it ("22.4", not "22.40").
pub fn _weeks_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    let mut v_shown = V::Undef;
    v_shown = { let mut s58 = String::new(); rt::push_format(&mut s58, &rt::mul(&V::Float(5.6), &v_days)?, &{ let mut s59 = String::new(); s59.push_str(".1f"); V::from(s59) })?; V::from(s58) };
    return Ok(if rt::truthy(&rt::method(&v_shown, "endswith", &[rt::k(K + 60 /* .0 */).clone()], &[])?) { rt::slice(&v_shown, &V::None, &V::Int(-2), &V::None)? } else { v_shown.clone() });
}
static SIG__weeks_figure: rt::Sig = rt::Sig { name: "_weeks_figure", params: &["days"], positional: 1, vararg: false, kwarg: false };

/// The days a week the person said in the last few turns, or None.
pub fn _the_week_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_around = V::Undef;
    v_turns = { let o60 = rt::get(&{ let o62 = v_memory.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 57 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } };
    'l64: for x63 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x63;
        v_said = rt::lower(&rt::str(&{ let o65 = rt::get(&v_turn, rt::k(K + 58 /* user */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } }))?;
        v_found = rt::method(&rt::g(n::G__DAYS_A_WEEK), "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l64;
        }
        v_around = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_found, "end", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSES_WEEK), "search", &[v_around.clone()], &[])?) {
            continue 'l64;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 61 /* \\bi\\b|\\bim\\b|\\bi'm\\b */).clone(), v_around.clone()], &[])?) {
            return Ok(rt::method(&v_found, "group", &[V::Int(1)], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_week_they_said: rt::Sig = rt::Sig { name: "_the_week_they_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The allowance, and where the person's own balance is - with their week when it is known.
pub fn _their_balance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_worked = V::Undef;
    let mut v_days = V::Undef;
    v_worked = rt::k(K + 62 /* Part-time is the same in proportion. */).clone();
    if rt::truthy(&v_said) {
        v_days = rt::b(B::float, &[rt::method(&rt::g(n::G__DAYS_WORD), "get", &[v_said.clone(), v_said.clone()], &[])?], &[])?;
        if !rt::eq(&v_days, &V::Int(5)) {
            v_worked = { let mut s66 = String::new(); s66.push_str("Part-time is the same in proportion - "); rt::push_str(&mut s66, &v_said); s66.push_str(" days a week is "); rt::push_str(&mut s66, &self::_weeks_figure(&[v_days.clone()])?); s66.push_str(" days."); V::from(s66) };
        }
    }
    return Ok(rt::add(&{ let mut s67 = String::new(); s67.push_str("Full-time you get 5.6 weeks of paid holiday a year, which is 28 days with the bank holidays counted inside it. "); rt::push_str(&mut s67, &v_worked); s67.push_str(" "); V::from(s67) }, &rt::g(n::G__WHERE_THE_BALANCE_IS))?);
}
static SIG__their_balance: rt::Sig = rt::Sig { name: "_their_balance", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The statutory answer, with the pro-rata figure worked out for the days they work.
///
/// The paragraph below answers the five-day question and gives four days a week as its example.
/// Someone who says three days, four days or 4.5, in digits or in words, gets their own figure
/// in the same words instead of somebody else's; five days is the full-time week the paragraph
/// already states, so it is not said twice. A number quoted as their own allowance ("is 20 days holiday legal") is a
/// different question again: it is a comparison with the 28-day minimum, so it gets the verdict
/// first. Everyone else gets the paragraph unchanged.
pub fn _holiday_entitlement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_own_line = V::Undef;
    let mut v_part_time = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_verdict = V::Undef;
    v_line = rt::lower(&{ let o69 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o69) { o69 } else { { let o68 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__CARRY_OVER), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 63).clone());
    }
    v_own_line = rt::lower(&rt::str(&{ let o70 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_part_time = rt::method(&rt::g(n::G__DAYS_A_WEEK), "search", &[v_own_line.clone()], &[])?;
    if (rt::truthy(&v_part_time) && rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSES_WEEK), "search", &[rt::slice(&v_own_line, &V::None, &rt::method(&v_part_time, "end", &[], &[])?, &V::None)?], &[])?)) {
        v_part_time = V::None;
    }
    v_said = if rt::truthy(&v_part_time) { rt::method(&v_part_time, "group", &[V::Int(1)], &[])? } else { self::_the_week_they_said(&[v_memory.clone()])? };
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_BALANCE), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_their_balance(&[v_said.clone()])?);
    }
    if rt::truthy(&v_said) {
        v_days = rt::b(B::float, &[rt::method(&rt::g(n::G__DAYS_WORD), "get", &[v_said.clone(), v_said.clone()], &[])?], &[])?;
        if rt::eq(&v_days, &V::Int(5)) {
            return Ok(rt::g(n::G__FIVE_DAY_TEXT));
        }
        return Ok({ let mut s71 = String::new(); s71.push_str("In the UK it is 5.6 weeks of paid holiday a year, which is 28 days if you work five days a week - so "); rt::push_str(&mut s71, &v_said); s71.push_str(" days a week is "); rt::push_str(&mut s71, &self::_weeks_figure(&[v_days.clone()])?); s71.push_str(" days - and bank holidays can be counted in that. Part-time staff get the same in proportion. Agency, zero-hours and casual workers build it up too. Your contract can give more than that, never less, so check it; if holiday is refused or unpaid, ACAS is free and takes it from there."); V::from(s71) });
    }
    v_quoted = rt::method(&rt::g(n::G__QUOTED_DAYS), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_quoted) {
        v_days = rt::b(B::int, &[rt::method(&v_quoted, "group", &[V::Int(1)], &[])?], &[])?;
        if rt::ge(&v_days, &V::Int(28))? {
            v_verdict = { let mut s72 = String::new(); rt::push_str(&mut s72, &v_days); s72.push_str(" days is above the 28-day minimum, so there is nothing short there"); V::from(s72) };
        } else {
            v_verdict = { let mut s73 = String::new(); rt::push_str(&mut s73, &v_days); s73.push_str(" days is below the 28 days a full-time job has to get"); V::from(s73) };
        }
        return Ok(rt::add(&v_verdict, rt::k(K + 64))?);
    }
    return Ok(rt::g(n::G__FIVE_DAY_TEXT));
}
static SIG__holiday_entitlement: rt::Sig = rt::Sig { name: "_holiday_entitlement", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The two clauses for the named smell: the office one and the one for home.
pub fn _the_smell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 65 /* \\bsmok|cigarette|cigar|vap(?:e|ing) */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 66).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 67 /* \\bbreath\\b|bad breath|halitosis|garlic|onion */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 68).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* \\bfeet\\b|\\bfoot\\b|\\bshoes\\b|trainers|socks|\\bsweaty feet\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 70).clone());
    }
    return Ok(rt::k(K + 71).clone());
}
static SIG__the_smell: rt::Sig = rt::Sig { name: "_the_smell", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the row may answer: a room line always, a person line only when it names noise.
pub fn _a_person_and_a_noise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o74 = rt::get(&{ let o76 = v_understood.clone(); if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 1 /*  */).clone() } })?;
    if !rt::truthy(&self::_says_someone_at_work(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r77 = false;
    'g77: for x78 in rt::iter(&rt::g(n::G__NOISE_WORDS))? {
    let v_word = x78;
    if rt::truthy(&self::_says_it(&[v_clean.clone(), v_word.clone()])?) { r77 = true; break 'g77; }
    }
r77 }));
}
static SIG__a_person_and_a_noise: rt::Sig = rt::Sig { name: "_a_person_and_a_noise", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The office answer, the colleague answer, or the one for a baby in the house.
pub fn _quiet_hour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    v_clean = rt::lower(&{ let o79 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l81: for x80 in rt::iter(&rt::g(n::G__BABY_AT_HOME))? {
        v_word = x80;
        if rt::truthy(&self::_says_it(&[v_clean.clone(), v_word.clone()])?) {
            return Ok(rt::g(n::G__QUIET_WITH_A_BABY));
        }
    }
    if rt::truthy(&self::_says_someone_at_work(&[v_clean.clone()])?) {
        if { let mut r82 = false;
        'g82: for x83 in rt::iter(&rt::g(n::G__PLAYING_NOISE))? {
        let v_word = x83;
        if rt::truthy(&self::_says_it(&[v_clean.clone(), v_word.clone()])?) { r82 = true; break 'g82; }
        }
r82 } {
            return Ok(rt::g(n::G__QUIET_WITH_A_RADIO));
        }
        if { let mut r84 = false;
        'g84: for x85 in rt::iter(rt::k(K + 72))? {
        let v_word = x85;
        if rt::truthy(&self::_says_it(&[v_clean.clone(), v_word.clone()])?) { r84 = true; break 'g84; }
        }
r84 } {
            return Ok(rt::g(n::G__QUIET_WITH_A_COLLEAGUE));
        }
        return Ok(rt::g(n::G__QUIET_WITH_NOISE));
    }
    return Ok(rt::g(n::G__QUIET_AT_WORK));
}
static SIG__quiet_hour: rt::Sig = rt::Sig { name: "_quiet_hour", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line holds `word` as a whole word.
pub fn _says_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 7 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?)));
}
static SIG__says_it: rt::Sig = rt::Sig { name: "_says_it", params: &["clean", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the noise is a person at work, not the room or the house.
pub fn _says_someone_at_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::g(n::G__WITH_SOMEONE_AT_WORK))? {
    let v_word = x87;
    if rt::truthy(&self::_says_it(&[v_clean.clone(), v_word.clone()])?) { r86 = true; break 'g86; }
    }
r86 }));
}
static SIG__says_someone_at_work: rt::Sig = rt::Sig { name: "_says_someone_at_work", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The office script, or the one for someone you live with, naming the smell in the line.
pub fn _tell_about_a_smell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_at_work = V::Undef;
    let mut v_at_home = V::Undef;
    let mut v_person = V::Undef;
    v_clean = rt::lower(&{ let o88 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } })?;
    let w89 = self::_the_smell(&[v_clean.clone()])?;
    let u89 = rt::unpack(&w89, 2)?;
    v_at_work = u89[0].clone();
    v_at_home = u89[1].clone();
    'l91: for x90 in rt::iter(&rt::g(n::G__PEOPLE_AT_HOME))? {
        v_person = x90;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_person.clone()], &[])?)?, rt::k(K + 7 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            return Ok(rt::rem(&rt::g(n::G__TELL_AT_HOME), &v_at_home)?);
        }
    }
    return Ok(rt::rem(&rt::g(n::G__TELL_AT_WORK), &v_at_work)?);
}
static SIG__tell_about_a_smell: rt::Sig = rt::Sig { name: "_tell_about_a_smell", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A rota moved on you, or the days off themselves cancelled: the same entry, different advice,
/// because "they keep cancelling my days off" is about the hours being taken, not about notice.
pub fn _shift_changed_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_names_it = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o92 = rt::get(&{ let o94 = v_understood.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_said = rt::lower(&rt::str(&{ let o95 = rt::get(&{ let o97 = v_understood.clone(); if rt::truthy(&o97) { o97 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o95) { o95 } else { v_text.clone() } }))?;
    v_names_it = { let o99 = self::_said(&[{ let mut d100 = rt::Dict::default();
rt::dict_put(&mut d100, rt::k(K + 3 /* clean */).clone(), v_said.clone())?;
V::dict(d100) }, rt::g(n::G_ROTA_WORDS)])?; if rt::truthy(&o99) { o99 } else { self::_said(&[{ let mut d98 = rt::Dict::default();
rt::dict_put(&mut d98, rt::k(K + 3 /* clean */).clone(), v_said.clone())?;
V::dict(d98) }, rt::g(n::G_ROTA_CHANGE_WORDS)])? } };
    if (!rt::truthy(&v_names_it) && rt::truthy(&self::_said(&[{ let mut d101 = rt::Dict::default();
rt::dict_put(&mut d101, rt::k(K + 3 /* clean */).clone(), v_said.clone())?;
V::dict(d101) }, rt::g(n::G_FEELING_WORDS)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said(&[{ let mut d102 = rt::Dict::default();
rt::dict_put(&mut d102, rt::k(K + 3 /* clean */).clone(), v_text.clone())?;
V::dict(d102) }, rt::g(n::G__DAYS_OFF_WORDS)])?) {
        return Ok(rt::g(n::G__DAYS_OFF_TEXT));
    }
    if rt::truthy(&self::_said(&[{ let mut d103 = rt::Dict::default();
rt::dict_put(&mut d103, rt::k(K + 3 /* clean */).clone(), v_text.clone())?;
V::dict(d103) }, rt::g(n::G__LEAVE_WORDS)])?) {
        if rt::truthy(&self::_said(&[{ let mut d104 = rt::Dict::default();
rt::dict_put(&mut d104, rt::k(K + 3 /* clean */).clone(), v_text.clone())?;
V::dict(d104) }, rt::g(n::G__TRAVEL_WORDS)])?) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G__LEAVE_TEXT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__SHIFT_VERDICT_TEXT));
    }
    return Ok(rt::g(n::G__SHIFT_TEXT));
}
static SIG__shift_changed_reply: rt::Sig = rt::Sig { name: "_shift_changed_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The notice card, opened with the answer the line actually asked for.
pub fn _notice_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_opening = V::Undef;
    v_line = rt::lower(&{ let o106 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o106) { o106 } else { { let o105 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOTICE_GARDEN), "search", &[v_line.clone()], &[])?) {
        v_opening = rt::k(K + 73).clone();
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__NOTICE_PAID_INSTEAD), "search", &[v_line.clone()], &[])?) {
            v_opening = rt::k(K + 74).clone();
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G__NOTICE_CAN_THEY), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NOTICE_HOW_MUCH), "search", &[v_line.clone()], &[])?)) {
                v_opening = rt::k(K + 75).clone();
            } else {
                v_opening = rt::k(K + 76).clone();
            }
        }
    }
    return Ok(rt::add(&v_opening, rt::k(K + 77))?);
}
static SIG__notice_reply: rt::Sig = rt::Sig { name: "_notice_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The burnout advice, or what burnout is when that is what was asked.
pub fn _burnout_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_advice = V::Undef;
    v_clean = rt::lower(&rt::strip(&{ let o107 = rt::get(&{ let o109 = v_understood.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } })?)?;
    v_advice = rt::k(K + 78).clone();
    if rt::truthy(&rt::method(&rt::g(n::G__BURNOUT_WHAT), "match", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 79), &v_advice)?);
    }
    return Ok(v_advice.clone());
}
static SIG__burnout_card: rt::Sig = rt::Sig { name: "_burnout_card", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when "each way" is a distance or a price with no time in the line.
pub fn _a_journey_that_costs_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::truthy(&self::_said(&[v_understood.clone(), rt::k(K + 80).clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_said(&[v_understood.clone(), rt::g(n::G__EACH_WAY_TIME)])?);
}
static SIG__a_journey_that_costs_time: rt::Sig = rt::Sig { name: "_a_journey_that_costs_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks what would suit without naming any work at all.
pub fn _not_a_thing_to_wear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o112 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o112) { o112 } else { { let o111 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__SUIT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_WORK_NAMED), "search", &[v_line.clone()], &[])?)));
}
static SIG__not_a_thing_to_wear: rt::Sig = rt::Sig { name: "_not_a_thing_to_wear", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the person names an age still at school or just out of it.
pub fn _not_the_school_leaver_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o115 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o115) { o115 } else { { let o114 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SCHOOL_LEAVER), "search", &[v_line.clone()], &[])?)));
}
static SIG__not_the_school_leaver_question: rt::Sig = rt::Sig { name: "_not_the_school_leaver_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row's guards: the lament, the thing to wear, and the school leaver's first job.
pub fn _not_saying_they_are_lost_or_wearing_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o117 = self::_not_lost_in_what_they_want(&[v_understood.clone()])?; if !rt::truthy(&o117) { o117 } else { { let o116 = self::_not_a_thing_to_wear(&[v_understood.clone()])?; if !rt::truthy(&o116) { o116 } else { self::_not_the_school_leaver_question(&[v_understood.clone()])? } } } });
}
static SIG__not_saying_they_are_lost_or_wearing_it: rt::Sig = rt::Sig { name: "_not_saying_they_are_lost_or_wearing_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is the person saying they do not know what they want.
pub fn _not_lost_in_what_they_want(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o120 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o120) { o120 } else { { let o119 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__LOST_IN_WHAT_I_WANT), "search", &[v_line.clone()], &[])?)));
}
static SIG__not_lost_in_what_they_want: rt::Sig = rt::Sig { name: "_not_lost_in_what_they_want", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line with a weekend in it is about a job (so the rota answer is the answer).
pub fn _the_weekend_is_a_working_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__WORK_IS_THE_ADVICE), "search", &[rt::lower(&self::_said_text(&[v_understood.clone()])?)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_said(&[v_understood.clone(), rt::g(n::G__WEEKEND_AT_WORK)])?);
}
static SIG__the_weekend_is_a_working_one: rt::Sig = rt::Sig { name: "_the_weekend_is_a_working_one", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "stand up" is a body going upright, in a line with no room in it.
pub fn a_body_standing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o122 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o122) { o122 } else { { let o121 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o123 = rt::get(&v_understood, rt::k(K + 82 /* words */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 81).clone() } }], &[])?;
    }
    v_said = rt::str(&v_said);
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G__A_ROOM_NAMED), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__STANDING_UP_HAPPENS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BODY_UP_WORD), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 83 /* \\bstand(?:s|ing)?\\s+up\\b|\\bgetting up\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_a_body_standing: rt::Sig = rt::Sig { name: "a_body_standing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The speaking-up row's guard: a body standing is not the room, and meeting people is not one.
///
/// False when "meet" is the verb about people and the line names no room ("how do i meet new
/// people", "how do i meet someone"). A line that names the room - "in a meeting", "in
/// meetings", "on a team call", "at work" - keeps the row, and so does every line without the
/// verb at all.
pub fn _the_room_and_not_the_verb_meet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&self::a_body_standing(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o127 = rt::get(&{ let o129 = v_understood.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o127) { o127 } else { { let o124 = rt::get(&{ let o126 = v_understood.clone(); if rt::truthy(&o126) { o126 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o124) { o124 } else { rt::k(K + 1 /*  */).clone() } } } });
    if (!rt::truthy(&v_said) && rt::isa(&v_understood, &[B::dict])) {
        v_said = rt::join(rt::k(K + 0 /*   */), { let mut l130: Vec<V> = Vec::new();
        for x131 in rt::iter(&{ let o132 = rt::get(&v_understood, rt::k(K + 82 /* words */))?; if rt::truthy(&o132) { o132 } else { rt::k(K + 81).clone() } })? {
        let v_one = x131;
        l130.push(rt::str(&v_one));
        }
l130 })?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__MEET_VERB), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_ROOM_NAMED), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_room_and_not_the_verb_meet: rt::Sig = rt::Sig { name: "_the_room_and_not_the_verb_meet", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The way into a named workplace, or None when the line names no place this knows.
pub fn _job_in_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o134 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o134) { o134 } else { { let o133 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 5 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?;
    'l136: for x135 in rt::iter(&rt::g(n::G_JOB_PLACES))? {
        let w137 = x135;
        let u137 = rt::unpack(&w137, 2)?;
        v_place = u137[0].clone();
        v_words = u137[1].clone();
        'l139: for x138 in rt::iter(&v_words)? {
            v_word = x138;
            v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 7 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?;
            if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::g(n::G_JOB_PLACE_LANDMARK), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_JOB_PLACE_AS_A_CONSTRAINT), "search", &[v_clean.clone()], &[])?)) {
                return Ok(rt::index(&rt::g(n::G_JOB_PLACE_REPLIES), &v_place)?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__job_in_a_place: rt::Sig = rt::Sig { name: "_job_in_a_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The job-hunt plan stands down when the line asks the way into a named workplace.
///
/// A word in the plan's avoid list cannot do this job: every place word here - school, hospital,
/// council, nursery, cafe, hotel, supermarket, retail - is also an ordinary word, and a bare one
/// of them stood the plan down on "how do i get a job near my kids school" and left the line on
/// a chores card. The guard asks the place row itself whether it has an answer.
pub fn _not_a_named_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::is_none(&self::_job_in_a_place(&[V::None, v_understood.clone()])?)));
}
static SIG__not_a_named_place: rt::Sig = rt::Sig { name: "_not_a_named_place", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _asks_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_WHAT_TO_DO_ASK), "search", &[v_clean.clone()], &[])?)));
}
static SIG__asks_what_to_do: rt::Sig = rt::Sig { name: "_asks_what_to_do", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The kitchen register, or the one-off stall when the line names one.
pub fn _sell_food_from_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o140 = rt::get(&{ let o142 = v_understood.clone(); if rt::truthy(&o142) { o142 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__ONE_OFF_STALL), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 84).clone());
    }
    return Ok(rt::g(n::G__SELL_FOOD_REPLY));
}
static SIG__sell_food_from_home: rt::Sig = rt::Sig { name: "_sell_food_from_home", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _work_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_avoid = V::Undef;
    v_text = { let o143 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o143) { o143 } else { rt::k(K + 1 /*  */).clone() } };
    v_words = { let o144 = rt::get(&v_understood, rt::k(K + 82 /* words */))?; if rt::truthy(&o144) { o144 } else { V::list(vec![]) } };
    'l146: for x145 in rt::iter(&rt::g(n::G__WORK_WORDS))? {
        let w147 = x145;
        let u147 = rt::unpack(&w147, 3)?;
        v_keys = u147[0].clone();
        v_reply = u147[1].clone();
        v_avoid = u147[2].clone();
        if !{ let mut r148 = false;
        'g148: for x149 in rt::iter(&v_keys)? {
        let v_key = x149;
        if (rt::contains(&v_text, &v_key)? || rt::contains(&v_words, &v_key)?) { r148 = true; break 'g148; }
        }
r148 } {
            continue 'l146;
        }
        if { let mut r150 = false;
        'g150: for x151 in rt::iter(&v_avoid)? {
        let v_word = x151;
        if (rt::contains(&v_text, &v_word)? || rt::contains(&v_words, &v_word)?) { r150 = true; break 'g150; }
        }
r150 } {
            continue 'l146;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__work_word: rt::Sig = rt::Sig { name: "_work_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The job the line names, and where in the line it is named.
pub fn _job_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_hit = V::Undef;
    v_best = V::None;
    v_pairs = rt::b(B::list, &[rt::g(n::G_DAY_ALIASES)], &[])?;
    'l153: for x152 in rt::iter(&rt::g(n::G_DAY_TABLE))? {
        v_key = x152;
        let _ = rt::method(&v_pairs, "append", &[V::tuple(vec![v_key.clone(), v_key.clone()])], &[])?;
        let _ = rt::method(&v_pairs, "append", &[V::tuple(vec![rt::add(&v_key, rt::k(K + 85 /* s */))?, v_key.clone()])], &[])?;
    }
    'l155: for x154 in rt::iter(&v_pairs)? {
        let w156 = x154;
        let u156 = rt::unpack(&w156, 2)?;
        v_word = u156[0].clone();
        v_name = u156[1].clone();
        if !rt::truthy(&v_name) {
            continue 'l155;
        }
        v_hit = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 28 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 28 /* \\b */))?, v_line.clone()], &[])?;
        if (rt::truthy(&v_hit) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_word)?), &rt::index(&v_best, &V::Int(0))?)?)) {
            v_best = V::tuple(vec![V::int(rt::len(&v_word)?), v_name.clone(), rt::method(&v_hit, "start", &[], &[])?]);
        }
    }
    return Ok(if rt::truthy(&v_best) { V::tuple(vec![rt::index(&v_best, &V::Int(1))?, rt::index(&v_best, &V::Int(2))?]) } else { rt::k(K + 86).clone() });
}
static SIG__job_named: rt::Sig = rt::Sig { name: "_job_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _job_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_where = V::Undef;
    let mut v_opens = V::Undef;
    v_line = rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o160 = rt::get(&{ let o162 = v_understood.clone(); if rt::truthy(&o162) { o162 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o160) { o160 } else { { let o157 = rt::get(&{ let o159 = v_understood.clone(); if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o157) { o157 } else { rt::k(K + 1 /*  */).clone() } } } })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__ABOUT_SOMETHING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    let w163 = self::_job_named(&[v_line.clone()])?;
    let u163 = rt::unpack(&w163, 2)?;
    v_name = u163[0].clone();
    v_where = u163[1].clone();
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87 /* \\b(?:what|how) (?:do|does|should|can|shall|could) (?:i|we)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_opens = V::list({ let mut l164: Vec<V> = Vec::new();
    for x165 in rt::iter(&rt::g(n::G_DAY_WORDS))? {
    let v_word = x165;
    if !rt::contains(&v_line, &v_word)? { continue; }
    l164.push(rt::method(&v_line, "find", &[v_word.clone()], &[])?);
    }
l164 });
    if (!rt::truthy(&v_opens) || rt::gt(&rt::b(B::min, &[v_opens.clone()], &[])?, &v_where)?) {
        return Ok(V::None);
    }
    return Ok(rt::get(&rt::g(n::G_DAY_TABLE), &v_name)?);
}
static SIG__job_day: rt::Sig = rt::Sig { name: "_job_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The money, the age and the rules, or the advice, whichever the line is asking for.
pub fn _paper_round(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o169 = rt::get(&{ let o171 = v_understood.clone(); if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o169) { o169 } else { { let o166 = rt::get(&{ let o168 = v_understood.clone(); if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_PAPER_ROUND_PAY_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PAPER_ROUND_PAY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PAPER_ROUND_WORTH_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PAPER_ROUND_WORTH));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PAPER_ROUND_AGE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PAPER_ROUND_AGE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PAPER_ROUND_SOMEONE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_PAPER_ROUND_WHY));
    }
    return Ok(rt::g(n::G_PAPER_ROUND_SELF));
}
static SIG__paper_round: rt::Sig = rt::Sig { name: "_paper_round", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The record and the job: what you declare, and when it stops counting.
pub fn _a_criminal_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o175 = rt::get(&{ let o177 = v_reading.clone(); if rt::truthy(&o177) { o177 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 88 /* norm_text */))?; if rt::truthy(&o175) { o175 } else { { let o172 = rt::get(&{ let o174 = v_reading.clone(); if rt::truthy(&o174) { o174 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if (rt::contains(&v_said, rt::k(K + 89 /* dbs */))? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 90).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 91).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 92 /* \\bgo(?:es)? on (?:my|your) record\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 93).clone());
    }
    return Ok(rt::k(K + 94).clone());
}
static SIG__a_criminal_record: rt::Sig = rt::Sig { name: "_a_criminal_record", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The job a line names for a pay question, longest name first.
pub fn _pay_job_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_alias = V::Undef;
    let mut v_name = V::Undef;
    let mut v_at = V::Undef;
    let mut v__where = V::Undef;
    v_best = V::None;
    'l179: for x178 in rt::iter(&rt::g(n::G_PAY_ALIASES))? {
        let w180 = x178;
        let u180 = rt::unpack(&w180, 2)?;
        v_alias = u180[0].clone();
        v_name = u180[1].clone();
        v_at = rt::method(&v_line, "find", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_alias)?, rt::k(K + 0 /*   */))?], &[])?;
        if (rt::ge(&v_at, &V::Int(0))? && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_alias)?), &rt::index(&v_best, &V::Int(0))?)?)) {
            v_best = V::tuple(vec![V::int(rt::len(&v_alias)?), v_name.clone()]);
        }
    }
    if rt::truthy(&v_best) {
        return Ok(rt::index(&v_best, &V::Int(1))?);
    }
    let w181 = self::_job_named(&[v_line.clone()])?;
    let u181 = rt::unpack(&w181, 2)?;
    v_name = u181[0].clone();
    v__where = u181[1].clone();
    return Ok(v_name.clone());
}
static SIG__pay_job_named: rt::Sig = rt::Sig { name: "_pay_job_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _job_pay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o185 = rt::get(&{ let o187 = v_understood.clone(); if rt::truthy(&o187) { o187 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o185) { o185 } else { { let o182 = rt::get(&{ let o184 = v_understood.clone(); if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 1 /*  */).clone() } } } })?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__PAY_ASK_IS_THEIRS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::get(&rt::g(n::G_PAY_TABLE), &self::_pay_job_named(&[v_line.clone()])?)?);
}
static SIG__job_pay: rt::Sig = rt::Sig { name: "_job_pay", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_IMPROVE, rt::import_from(crate::knowledge::lookup::ID, "IMPROVE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_NERVES_BODY, rt::import_from(crate::knowledge::wording::ID, "NERVES_BODY")?);
    rt::gset(n::G_TOLD_OFF, rt::import_from(crate::knowledge::wording::ID, "TOLD_OFF")?);
    rt::gset(n::G_nerves_opening, rt::import_from(crate::knowledge::wording::ID, "nerves_opening")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 95).clone());
    rt::gset(n::G_NERVES, rt::k(K + 96).clone());
    rt::gset(n::G_GOOD_NEWS, rt::k(K + 97).clone());
    rt::gset(n::G_MANAGING_ASKS, rt::k(K + 98).clone());
    rt::gset(n::G_NOT_PAY_RAISE, rt::k(K + 99).clone());
    rt::gset(n::G_SAY_NO_POLITELY, rt::k(K + 100).clone());
    rt::gset(n::G_BREAK_WORK_CUES, rt::k(K + 101).clone());
    rt::gset(n::G_STATUS_TELL, rt::k(K + 102).clone());
    rt::gset(n::G_WORK_SUBJECT, rt::k(K + 103).clone());
    rt::gset(n::G_IN_LAW, rt::pattern(rt::k(K + 104 /* \\bin\\s*-?\\s*laws?\\b */), &V::Int(0))?);
    rt::gset(n::G_IN_LAW_JOB, rt::k(K + 105).clone());
    rt::gset(n::G_INJURY_WORDS, rt::k(K + 106).clone());
    rt::gset(n::G_CLAIMING_WORDS, rt::k(K + 107).clone());
    rt::gset(n::G__A_BODY_PART_THAT_HURTS, rt::pattern(&rt::add(&rt::add(rt::k(K + 108), &rt::method(rt::k(K + 109 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 110))?, &V::Int(0))?);
    rt::gset(n::G__A_THING_THAT_HAPPENED, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G__SOMEONE_ELSE, rt::pattern(rt::k(K + 112), &V::Int(0))?);
    rt::gset(n::G__MY_OWN, rt::pattern(rt::k(K + 113 /* (?<![a-z0-9])(me|my|i|i'm|im|ive|i've|myself)(?![a-z0-9]) */), &V::Int(0))?);
    rt::gset(n::G__it_is_their_own_dismissal, rt::def(&SIG__it_is_their_own_dismissal, vec![], self::_it_is_their_own_dismissal));
    rt::gset(n::G__CHOOSING_A_NAME, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__not_choosing_a_name, rt::def(&SIG__not_choosing_a_name, vec![], self::_not_choosing_a_name));
    rt::gset(n::G__WRITING_A_REFERENCE, rt::k(K + 115).clone());
    rt::gset(n::G__writing_one_not_needing_one, rt::def(&SIG__writing_one_not_needing_one, vec![], self::_writing_one_not_needing_one));
    rt::gset(n::G__not_a_body_part_that_hurts, rt::def(&SIG__not_a_body_part_that_hurts, vec![], self::_not_a_body_part_that_hurts));
    rt::gset(n::G__it_is_about_claiming, rt::def(&SIG__it_is_about_claiming, vec![], self::_it_is_about_claiming));
    rt::gset(n::G__ASKING_TO_ASK, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G__the_asking_has_its_own_answer, rt::def(&SIG__the_asking_has_its_own_answer, vec![], self::_the_asking_has_its_own_answer));
    rt::gset(n::G_A_NAMED_WAR, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G__a_named_war, rt::def(&SIG__a_named_war, vec![], self::_a_named_war));
    rt::gset(n::G__said_text, rt::def(&SIG__said_text, vec![], self::_said_text));
    rt::gset(n::G__WHO_TO_GO_TO, rt::pattern(rt::k(K + 118), &V::Int(0))?);
    rt::gset(n::G__a_who_ask_is_a_route, rt::def(&SIG__a_who_ask_is_a_route, vec![], self::_a_who_ask_is_a_route));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__CRY_WORD, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G__FIRST_PERSON, rt::pattern(rt::k(K + 120 /* \\b(?:i|im|i'm|ive|i've|me|my|myself)\\b */), &V::Int(2))?);
    rt::gset(n::G__ANOTHER_PERSON, rt::pattern(rt::k(K + 121), &V::Int(2))?);
    rt::gset(n::G__NOBODY_ELSE, rt::pattern(rt::k(K + 122 /* \\b(?:no ?one|nobody)\\b */), &V::Int(2))?);
    rt::gset(n::G__whose_tears, rt::def(&SIG__whose_tears, vec![], self::_whose_tears));
    rt::gset(n::G__my_own_tears, rt::def(&SIG__my_own_tears, vec![], self::_my_own_tears));
    rt::gset(n::G__someone_elses_tears, rt::def(&SIG__someone_elses_tears, vec![], self::_someone_elses_tears));
    rt::gset(n::G_VIOLENT_AT_WORK, rt::k(K + 123).clone());
    rt::gset(n::G__BULLY_REPLY, rt::k(K + 124).clone());
    rt::gset(n::G__GOING_BACK, rt::k(K + 125).clone());
    rt::gset(n::G__GOING_BACK_LINE, rt::k(K + 126).clone());
    rt::gset(n::G__GOING_BACK_WRONG, rt::k(K + 127).clone());
    rt::gset(n::G__GOING_BACK_DONT_WANT, rt::k(K + 128).clone());
    rt::gset(n::G__GOING_BACK_PREP, rt::k(K + 129).clone());
    rt::gset(n::G__GOING_BACK_NERVES, rt::add(rt::k(K + 130), &rt::g_checked(n::G__GOING_BACK_PREP, "_GOING_BACK_PREP")?)?);
    rt::gset(n::G__GOING_BACK_TIRED, rt::k(K + 131).clone());
    rt::gset(n::G__GOING_BACK_LEAVE, rt::k(K + 132).clone());
    rt::gset(n::G__GOING_BACK_SICK, rt::k(K + 133).clone());
    rt::gset(n::G__GOING_BACK_THEIRS, rt::k(K + 134).clone());
    rt::gset(n::G__going_back, rt::def(&SIG__going_back, vec![], self::_going_back));
    rt::gset(n::G__bullying, rt::def(&SIG__bullying, vec![], self::_bullying));
    rt::gset(n::G_A_JOB_IN_LINE, rt::k(K + 135).clone());
    rt::gset(n::G_A_DRESS_CODE_IN_LINE, rt::k(K + 136).clone());
    rt::gset(n::G_AN_OCCASION_IN_LINE, rt::k(K + 137).clone());
    rt::gset(n::G_not_a_dress_code_off_the_job, rt::def(&SIG_not_a_dress_code_off_the_job, vec![], self::not_a_dress_code_off_the_job));
    rt::gset(n::G_INTERVIEW_NERVES, rt::k(K + 138).clone());
    rt::gset(n::G__interview_nerves, rt::def(&SIG__interview_nerves, vec![], self::_interview_nerves));
    rt::gset(n::G_PRESENTATION_NERVES, rt::k(K + 139).clone());
    rt::gset(n::G_SHAPE_OF_THE_INTERVIEW, rt::k(K + 140).clone());
    rt::gset(n::G__presentation_nerves, rt::def(&SIG__presentation_nerves, vec![], self::_presentation_nerves));
    rt::gset(n::G_WHAT_HAPPENS_AT_AN_INTERVIEW, rt::k(K + 141).clone());
    rt::gset(n::G__interview_prep, rt::def(&SIG__interview_prep, vec![], self::_interview_prep));
    rt::gset(n::G_SAY_NO_FOOD, rt::k(K + 142).clone());
    rt::gset(n::G__say_no, rt::def(&SIG__say_no, vec![], self::_say_no));
    rt::gset(n::G__ANOTHER_PERSON_WORDS, rt::k(K + 143).clone());
    rt::gset(n::G__FIRST_DAY_ASKS, rt::k(K + 144).clone());
    rt::gset(n::G__first_day, rt::def(&SIG__first_day, vec![], self::_first_day));
    rt::gset(n::G__pay_and_hours, rt::def(&SIG__pay_and_hours, vec![], self::_pay_and_hours));
    rt::gset(n::G_SLEEP_TALK, rt::k(K + 145).clone());
    rt::gset(n::G_REVIEW_ANCHOR, rt::k(K + 146).clone());
    rt::gset(n::G__about_a_slip, rt::def(&SIG__about_a_slip, vec![], self::_about_a_slip));
    rt::gset(n::G__defensive_review, rt::def(&SIG__defensive_review, vec![], self::_defensive_review));
    rt::gset(n::G__BOSS, rt::pattern(rt::k(K + 147), &V::Int(2))?);
    rt::gset(n::G__COLLEAGUE_OPENING, rt::k(K + 148).clone());
    rt::gset(n::G__BOSS_REPLY, rt::add(&rt::g_checked(n::G__COLLEAGUE_OPENING, "_COLLEAGUE_OPENING")?, rt::k(K + 149))?);
    rt::gset(n::G__PEER_REPLY, rt::add(&rt::g_checked(n::G__COLLEAGUE_OPENING, "_COLLEAGUE_OPENING")?, rt::k(K + 150))?);
    rt::gset(n::G__difficult_colleague, rt::def(&SIG__difficult_colleague, vec![], self::_difficult_colleague));
    rt::gset(n::G__DAYS_WORD, rt::k(K + 151).clone());
    rt::gset(n::G__DAYS_A_WEEK, rt::pattern(rt::k(K + 152), &V::Int(0))?);
    rt::gset(n::G__QUOTED_DAYS, rt::pattern(rt::k(K + 153 /* \\b(\\d{1,2})\\s*days?\\b */), &V::Int(0))?);
    rt::gset(n::G__weeks_figure, rt::def(&SIG__weeks_figure, vec![], self::_weeks_figure));
    rt::gset(n::G__FIVE_DAY_TEXT, rt::k(K + 154).clone());
    rt::gset(n::G__NOT_BODY_WEIGHT, rt::k(K + 155).clone());
    rt::gset(n::G__CARRY_OVER, rt::pattern(&{ let mut s188 = String::new(); s188.push_str("\\bcarry|carried|carrying|roll(?:ed)? over|use it or lose|\\bsaved\\b|\\bsaved up\\b|left over|leftover|from last year|from the year before|\\blose\\b"); rt::push_str(&mut s188, &rt::g_checked(n::G__NOT_BODY_WEIGHT, "_NOT_BODY_WEIGHT")?); s188.push_str("|\\blost\\b"); rt::push_str(&mut s188, &rt::g_checked(n::G__NOT_BODY_WEIGHT, "_NOT_BODY_WEIGHT")?); s188.push_str("|forfeit|unused|\\binto (?:january|february|march|april|may|june|july|august|september|october|november|december|next year|the next year|next month)\\b|\\btake it into the next\\b"); V::from(s188) }, &V::Int(2))?);
    rt::gset(n::G__ASKS_THE_BALANCE, rt::pattern(rt::k(K + 156 /* \\b(?:left|remaining|balance)\\b|\\bstill\\s+have\\b */), &V::Int(0))?);
    rt::gset(n::G__WHERE_THE_BALANCE_IS, rt::k(K + 157).clone());
    rt::gset(n::G__SOMEONE_ELSES_WEEK, rt::pattern(rt::k(K + 158), &V::Int(0))?);
    rt::gset(n::G__the_week_they_said, rt::def(&SIG__the_week_they_said, vec![], self::_the_week_they_said));
    rt::gset(n::G__their_balance, rt::def(&SIG__their_balance, vec![V::None], self::_their_balance));
    rt::gset(n::G__holiday_entitlement, rt::def(&SIG__holiday_entitlement, vec![], self::_holiday_entitlement));
    rt::gset(n::G__PEOPLE_AT_HOME, rt::k(K + 159).clone());
    rt::gset(n::G__the_smell, rt::def(&SIG__the_smell, vec![], self::_the_smell));
    rt::gset(n::G__TELL_AT_WORK, rt::k(K + 160).clone());
    rt::gset(n::G__TELL_AT_HOME, rt::k(K + 161).clone());
    rt::gset(n::G__BABY_AT_HOME, rt::k(K + 162).clone());
    rt::gset(n::G__QUIET_AT_WORK, rt::k(K + 163).clone());
    rt::gset(n::G__COLLEAGUE_WORD, rt::k(K + 164).clone());
    rt::gset(n::G__COLLEAGUE_A_VOICE, rt::k(K + 165).clone());
    rt::gset(n::G__COLLEAGUE_A_RADIO, rt::k(K + 166).clone());
    rt::gset(n::G__COLLEAGUE_A_NOISE, rt::k(K + 167).clone());
    rt::gset(n::G__COLLEAGUE_TAIL, rt::k(K + 168).clone());
    rt::gset(n::G__QUIET_WITH_A_COLLEAGUE, rt::add(&rt::add(&rt::g_checked(n::G__COLLEAGUE_WORD, "_COLLEAGUE_WORD")?, &rt::g_checked(n::G__COLLEAGUE_A_VOICE, "_COLLEAGUE_A_VOICE")?)?, &rt::g_checked(n::G__COLLEAGUE_TAIL, "_COLLEAGUE_TAIL")?)?);
    rt::gset(n::G__QUIET_WITH_A_RADIO, rt::add(&rt::add(&rt::g_checked(n::G__COLLEAGUE_WORD, "_COLLEAGUE_WORD")?, &rt::g_checked(n::G__COLLEAGUE_A_RADIO, "_COLLEAGUE_A_RADIO")?)?, &rt::g_checked(n::G__COLLEAGUE_TAIL, "_COLLEAGUE_TAIL")?)?);
    rt::gset(n::G__QUIET_WITH_NOISE, rt::add(&rt::add(&rt::g_checked(n::G__COLLEAGUE_WORD, "_COLLEAGUE_WORD")?, &rt::g_checked(n::G__COLLEAGUE_A_NOISE, "_COLLEAGUE_A_NOISE")?)?, &rt::g_checked(n::G__COLLEAGUE_TAIL, "_COLLEAGUE_TAIL")?)?);
    rt::gset(n::G__PLAYING_NOISE, rt::k(K + 169).clone());
    rt::gset(n::G__WITH_SOMEONE_AT_WORK, rt::k(K + 170).clone());
    rt::gset(n::G__NOISE_WORDS, rt::k(K + 171).clone());
    rt::gset(n::G__a_person_and_a_noise, rt::def(&SIG__a_person_and_a_noise, vec![], self::_a_person_and_a_noise));
    rt::gset(n::G__QUIET_WITH_A_BABY, rt::k(K + 172).clone());
    rt::gset(n::G__quiet_hour, rt::def(&SIG__quiet_hour, vec![], self::_quiet_hour));
    rt::gset(n::G__says_it, rt::def(&SIG__says_it, vec![], self::_says_it));
    rt::gset(n::G__says_someone_at_work, rt::def(&SIG__says_someone_at_work, vec![], self::_says_someone_at_work));
    rt::gset(n::G__tell_about_a_smell, rt::def(&SIG__tell_about_a_smell, vec![], self::_tell_about_a_smell));
    rt::gset(n::G__DAYS_OFF_WORDS, rt::k(K + 173).clone());
    rt::gset(n::G__SHIFT_TEXT, rt::k(K + 174).clone());
    rt::gset(n::G_ROTA_WORDS, rt::k(K + 175).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ROTA_CHANGE_WORDS, rt::k(K + 176).clone());
    rt::gset(n::G_FEELING_WORDS, rt::k(K + 177).clone());
    rt::gset(n::G_PERMISSION_ASK, rt::pattern(rt::k(K + 178), &V::Int(0))?);
    rt::gset(n::G__SHIFT_VERDICT_TEXT, rt::k(K + 179).clone());
    rt::gset(n::G__LEAVE_TEXT, rt::k(K + 180).clone());
    rt::gset(n::G__LEAVE_WORDS, rt::k(K + 181).clone());
    rt::gset(n::G__TRAVEL_WORDS, rt::k(K + 182).clone());
    rt::gset(n::G__DAYS_OFF_TEXT, rt::k(K + 183).clone());
    rt::gset(n::G__shift_changed_reply, rt::def(&SIG__shift_changed_reply, vec![], self::_shift_changed_reply));
    rt::gset(n::G_STUDENT_VISA_HOURS, rt::k(K + 184).clone());
    rt::gset(n::G_NOT_VISA_HOURS, rt::k(K + 185).clone());
    rt::gset(n::G__CV_PROFILE_REPLY, rt::k(K + 186).clone());
    rt::gset(n::G__NOTICE_CAN_THEY, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G__NOTICE_HOW_MUCH, rt::pattern(rt::k(K + 188 /* \\bhow (?:much|long|many)\\b */), &V::Int(2))?);
    rt::gset(n::G__NOTICE_GARDEN, rt::pattern(rt::k(K + 189 /* \\bgarden(?:ing)? leave\\b */), &V::Int(2))?);
    rt::gset(n::G__NOTICE_PAID_INSTEAD, rt::pattern(rt::k(K + 190), &V::Int(2))?);
    rt::gset(n::G__notice_reply, rt::def(&SIG__notice_reply, vec![], self::_notice_reply));
    rt::gset(n::G__BURNOUT_WHAT, rt::pattern(rt::k(K + 191), &V::Int(0))?);
    rt::gset(n::G__burnout_card, rt::def(&SIG__burnout_card, vec![], self::_burnout_card));
    rt::gset(n::G_COMPANY_CLOSING, rt::k(K + 192).clone());
    rt::gset(n::G__EACH_WAY_TIME, rt::k(K + 193).clone());
    rt::gset(n::G__a_journey_that_costs_time, rt::def(&SIG__a_journey_that_costs_time, vec![], self::_a_journey_that_costs_time));
    rt::gset(n::G__LOST_IN_WHAT_I_WANT, rt::pattern(rt::k(K + 194), &V::Int(0))?);
    rt::gset(n::G__SUIT, rt::pattern(rt::k(K + 195 /* \\b(?:suit|suits|suiting|suitable)\\b */), &V::Int(0))?);
    rt::gset(n::G__THE_WORK_NAMED, rt::pattern(rt::k(K + 196), &V::Int(0))?);
    rt::gset(n::G__not_a_thing_to_wear, rt::def(&SIG__not_a_thing_to_wear, vec![], self::_not_a_thing_to_wear));
    rt::gset(n::G__SCHOOL_LEAVER, rt::pattern(rt::k(K + 197), &V::Int(0))?);
    rt::gset(n::G__not_the_school_leaver_question, rt::def(&SIG__not_the_school_leaver_question, vec![], self::_not_the_school_leaver_question));
    rt::gset(n::G__not_saying_they_are_lost_or_wearing_it, rt::def(&SIG__not_saying_they_are_lost_or_wearing_it, vec![], self::_not_saying_they_are_lost_or_wearing_it));
    rt::gset(n::G__not_lost_in_what_they_want, rt::def(&SIG__not_lost_in_what_they_want, vec![], self::_not_lost_in_what_they_want));
    rt::gset(n::G__WEEKEND_AT_WORK, rt::k(K + 198).clone());
    rt::gset(n::G__WORK_IS_THE_ADVICE, rt::pattern(rt::k(K + 199), &V::Int(0))?);
    rt::gset(n::G__the_weekend_is_a_working_one, rt::def(&SIG__the_weekend_is_a_working_one, vec![], self::_the_weekend_is_a_working_one));
    rt::gset(n::G__STANDING_UP_HAPPENS, rt::pattern(rt::k(K + 200), &V::Int(2))?);
    rt::gset(n::G__A_BODY_UP_WORD, rt::pattern(rt::k(K + 201), &V::Int(2))?);
    rt::gset(n::G__A_ROOM_NAMED, rt::pattern(rt::k(K + 202), &V::Int(2))?);
    rt::gset(n::G_a_body_standing, rt::def(&SIG_a_body_standing, vec![], self::a_body_standing));
    rt::gset(n::G__MEET_VERB, rt::pattern(rt::k(K + 203 /* \\bmeet\\b */), &V::Int(2))?);
    rt::gset(n::G__the_room_and_not_the_verb_meet, rt::def(&SIG__the_room_and_not_the_verb_meet, vec![], self::_the_room_and_not_the_verb_meet));
    rt::gset(n::G_JOB_PLACES, rt::k(K + 204).clone());
    rt::gset(n::G_JOB_PLACE_REPLIES, rt::k(K + 205).clone());
    rt::gset(n::G_JOB_PLACE_LANDMARK, rt::pattern(rt::k(K + 206), &V::Int(0))?);
    rt::gset(n::G_JOB_PLACE_AS_A_CONSTRAINT, rt::pattern(rt::k(K + 207), &V::Int(0))?);
    rt::gset(n::G__job_in_a_place, rt::def(&SIG__job_in_a_place, vec![], self::_job_in_a_place));
    rt::gset(n::G__not_a_named_place, rt::def(&SIG__not_a_named_place, vec![], self::_not_a_named_place));
    rt::gset(n::G_JOB_PLACE_WORDS, V::tuple({ let mut l189: Vec<V> = Vec::new();
    for x190 in rt::iter(&rt::g_checked(n::G_JOB_PLACES, "JOB_PLACES")?)? {
    let u191 = rt::unpack(&x190, 2)?;
    let v__place = u191[0].clone();
    let v_words = u191[1].clone();
    for x192 in rt::iter(&v_words)? {
    let v_word = x192;
    l189.push(v_word.clone());
    }
    }
l189 }));
    rt::gset(n::G__A_WHAT_TO_DO_ASK, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G__asks_what_to_do, rt::def(&SIG__asks_what_to_do, vec![], self::_asks_what_to_do));
    rt::gset(n::G__WAGE_VERBS, rt::k(K + 209).clone());
    rt::gset(n::G__WAGE_NOUNS, rt::k(K + 210).clone());
    rt::gset(n::G__WAGE_MISSING, rt::k(K + 211).clone());
    rt::gset(n::G__UNPAID_WAGE_PHRASES, rt::b(B::tuple, &[rt::add(&V::list({ let mut l193: Vec<V> = Vec::new();
    for x194 in rt::iter(&rt::g_checked(n::G__WAGE_VERBS, "_WAGE_VERBS")?)? {
    let v_verb = x194;
    for x195 in rt::iter(&rt::g_checked(n::G__WAGE_NOUNS, "_WAGE_NOUNS")?)? {
    let v_noun = x195;
    l193.push(rt::rem(rt::k(K + 212 /* %s %s */), &V::tuple(vec![v_verb.clone(), v_noun.clone()]))?);
    }
    }
l193 }), &V::list({ let mut l196: Vec<V> = Vec::new();
    for x197 in rt::iter(&rt::g_checked(n::G__WAGE_NOUNS, "_WAGE_NOUNS")?)? {
    let v_noun = x197;
    for x198 in rt::iter(&rt::g_checked(n::G__WAGE_MISSING, "_WAGE_MISSING")?)? {
    let v_tail = x198;
    l196.push(rt::rem(rt::k(K + 212 /* %s %s */), &V::tuple(vec![v_noun.clone(), v_tail.clone()]))?);
    }
    }
l196 }))?], &[])?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i199: Vec<V> = Vec::new();
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 213 /* late-filing */).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 217 /* underpaid-vs-newstarter */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), rt::k(K + 220).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 221 /* nothing-to-do-at-work */).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* boring-jobs */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 229 /* job-teaches-nothing */).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 233 /* no-training-on-a-task */).clone(), rt::k(K + 234).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* teaching-someone-at-work */).clone(), V::tuple(vec![rt::k(K + 238).clone(), rt::g_checked(n::G_MANAGING_ASKS, "MANAGING_ASKS")?]), rt::k(K + 239).clone(), rt::k(K + 240).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 241 /* priorities-keep-changing */).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), rt::k(K + 244).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 245 /* boss-is-leaving */).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* sabbatical */).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 253 /* wfh-permanent */).clone(), rt::k(K + 254).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 257 /* fired-for-being-off-sick */).clone(), rt::k(K + 258).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* badge-bio */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* bullying-at-work */).clone(), rt::k(K + 265).clone(), rt::g(n::G__bullying), rt::k(K + 266).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* burnout */).clone(), rt::k(K + 268).clone(), rt::g(n::G__burnout_card), rt::k(K + 269).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* colleague-lazy */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* two-people-who-clash */).clone(), V::tuple(vec![rt::k(K + 275).clone(), rt::g_checked(n::G_MANAGING_ASKS, "MANAGING_ASKS")?]), rt::k(K + 276).clone(), rt::k(K + 277).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_named_war), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 278 /* the-team-is-burnt-out */).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), rt::k(K + 281).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 282 /* the-team-has-gone-quiet */).clone(), V::tuple(vec![rt::k(K + 283).clone(), rt::g_checked(n::G_MANAGING_ASKS, "MANAGING_ASKS")?]), rt::k(K + 284).clone(), rt::k(K + 285).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 286 /* let-someone-go */).clone(), V::tuple(vec![rt::k(K + 287).clone(), rt::g_checked(n::G_MANAGING_ASKS, "MANAGING_ASKS")?]), rt::k(K + 288).clone(), rt::k(K + 289).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 290 /* cover-for-colleague */).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), rt::k(K + 293).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 294 /* crying-at-work */).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__my_own_tears), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 298 /* defensive-talk */).clone(), rt::k(K + 299).clone(), rt::g(n::G__defensive_review), rt::k(K + 300).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 301 /* hiring-bias */).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 304 /* micromanage */).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 308 /* office-days */).clone(), rt::k(K + 309).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 312 /* commute-long */).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_journey_that_costs_time), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 316 /* commute-cheaper */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 320 /* own-a-mistake */).clone(), rt::k(K + 321).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 324 /* national-insurance-number */).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* payslip-short */).clone(), rt::k(K + 329).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* promotion-blocked */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* review-bad-year */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 340 /* takes-credit-and-blame */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 344 /* tell-boss-leaving */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* the-notice-that-has-gone-in-is-news */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* written-warning */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 356 /* cv-first-job */).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 359 /* cv-basics */).clone(), rt::k(K + 360).clone(), rt::k(K + 361).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 362 /* cv-length */).clone(), rt::k(K + 363).clone(), rt::k(K + 364).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* cv-gaps */).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 369 /* cv-profile */).clone(), rt::k(K + 370).clone(), rt::g_checked(n::G__CV_PROFILE_REPLY, "_CV_PROFILE_REPLY")?, rt::k(K + 371).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* cv-personal-statement */).clone(), rt::k(K + 373).clone(), rt::g_checked(n::G__CV_PROFILE_REPLY, "_CV_PROFILE_REPLY")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 374 /* going-back-to-work */).clone(), V::tuple(vec![rt::g_checked(n::G__GOING_BACK, "_GOING_BACK")?, rt::g_checked(n::G__GOING_BACK_LINE, "_GOING_BACK_LINE")?]), rt::g(n::G__going_back), rt::k(K + 375).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* caring-as-experience */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::k(K + 379).clone(), V::Int(2), rt::k(K + 380).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 381 /* cover-letter */).clone(), rt::k(K + 382).clone(), rt::k(K + 383).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 384 /* garden-leave */).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* applications-no-replies */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* references */).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* reference-check */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_choosing_a_name), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* reference-obliged */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* write-a-reference */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__writing_one_not_needing_one), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* job-search-plan */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_named_place), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* job-in-a-place */).clone(), V::tuple(vec![rt::g_checked(n::G_JOB_PLACE_WORDS, "JOB_PLACE_WORDS")?, rt::k(K + 412).clone()]), rt::g(n::G__job_in_a_place), rt::k(K + 413).clone(), V::Int(0), rt::k(K + 414).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 415 /* career-change */).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 418 /* wrong-job */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_saying_they_are_lost_or_wearing_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 422 /* interview-prep */).clone(), V::tuple(vec![rt::k(K + 423).clone(), rt::add(rt::k(K + 424), &rt::g_checked(n::G_IMPROVE, "IMPROVE")?)?]), rt::g(n::G__interview_prep), rt::k(K + 425).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* interview-take */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 430 /* phone-interview */).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), V::Int(1), rt::k(K + 434).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 435 /* interview-tell-me-about-yourself */).clone(), rt::k(K + 436).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 439 /* interview-weakness */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* interview-strengths */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), V::Int(0), rt::k(K + 446).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 447 /* interview-a-time-when */).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* interview-why-hire-you */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 454 /* interview-why-you-left */).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__it_is_their_own_dismissal), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* interview-why-this-job */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 461 /* interview-five-years */).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 465 /* interview-current-role */).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), rt::k(K + 468).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 469 /* interview-nerves */).clone(), V::tuple(vec![V::tuple({ let mut i200: Vec<V> = Vec::new();
i200.push(rt::k(K + 470 /* nervous */).clone());
i200.push(rt::k(K + 471 /* nerves */).clone());
i200.push(rt::k(K + 472 /* panic */).clone());
i200.push(rt::k(K + 473 /* terrified */).clone());
i200.push(rt::k(K + 474 /* anxious */).clone());
i200.extend(rt::collect(&rt::g_checked(n::G_NERVES_BODY, "NERVES_BODY")?)?); i200 }), rt::k(K + 475).clone()]), rt::g(n::G__interview_nerves), rt::k(K + 476).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* interview-documents */).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), rt::k(K + 480).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 481 /* interview-day-basics */).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 484 /* interview-hands */).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* interview-notes */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* interview-second-round */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* interview-questions-to-ask */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 499 /* interview-thank-you */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 502 /* interview-salary */).clone(), rt::k(K + 503).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), V::Int(0), rt::k(K + 506).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 507 /* salary-not-given */).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), V::Int(0), rt::k(K + 511).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 512 /* interrupted-at-work */).clone(), rt::k(K + 513).clone(), rt::k(K + 514).clone(), rt::k(K + 515).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 516 /* imposter-feeling */).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 520 /* overpaid-at-work */).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), rt::k(K + 523).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 524 /* unhappy-at-work */).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), rt::k(K + 527).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 528 /* say-no-politely */).clone(), rt::k(K + 529).clone(), rt::g(n::G__say_no), rt::k(K + 530).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* masters-or-job */).clone(), rt::k(K + 532).clone(), rt::k(K + 533).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 534 /* first-day */).clone(), rt::k(K + 535).clone(), rt::g(n::G__first_day), rt::k(K + 536).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 537 /* probation */).clone(), rt::k(K + 538).clone(), rt::k(K + 539).clone(), rt::k(K + 540).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 541 /* resigning */).clone(), rt::k(K + 542).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 545 /* someone-close-quitting */).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), V::Int(0), rt::k(K + 549).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 550 /* work-home-boundaries */).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), rt::k(K + 553).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 554 /* telling-home-about-the-job */).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), rt::k(K + 557).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 558 /* notice-period */).clone(), rt::k(K + 559).clone(), rt::g(n::G__notice_reply), rt::k(K + 560).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* redundancy */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* hours-cut */).clone(), rt::k(K + 566).clone(), rt::k(K + 567).clone(), rt::k(K + 568).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 569 /* boss-too-much */).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 573 /* boss-silent */).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 577 /* shifts-changed */).clone(), V::tuple(vec![rt::g_checked(n::G_ROTA_WORDS, "ROTA_WORDS")?, rt::g_checked(n::G_ROTA_CHANGE_WORDS, "ROTA_CHANGE_WORDS")?]), rt::g(n::G__shift_changed_reply), rt::k(K + 578).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 579 /* colleague-credit */).clone(), rt::k(K + 580).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 583 /* difficult-colleague */).clone(), rt::k(K + 584).clone(), rt::g(n::G__difficult_colleague), rt::k(K + 585).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 586 /* deadline-push */).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 589 /* one-to-one-keeps-moving */).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 593 /* appraisal-prep */).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* promotion-case */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* raise-evidence */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 603 /* ask-for-raise */).clone(), rt::k(K + 604).clone(), rt::k(K + 605).clone(), rt::add(&rt::g_checked(n::G_NOT_PAY_RAISE, "NOT_PAY_RAISE")?, rt::k(K + 606))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 607 /* a-no-to-the-request */).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 611 /* raise-letter */).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), rt::add(&rt::g_checked(n::G_NOT_PAY_RAISE, "NOT_PAY_RAISE")?, rt::k(K + 614))?, V::Int(3), rt::k(K + 615).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 616 /* expenses */).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__it_is_about_claiming), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* raise-with-boss */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::add(&rt::g_checked(n::G_NOT_PAY_RAISE, "NOT_PAY_RAISE")?, rt::k(K + 623))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* calling-in-sick */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(0), rt::k(K + 628).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 629 /* sick-day-when-not-sick */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::k(K + 632).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 633 /* sick-pay */).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* holiday-request */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), rt::k(K + 640).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 641 /* leave-plan */).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), rt::k(K + 644).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 645 /* flexible-hours */).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 649 /* flexible-right */).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 653 /* wfh-focus */).clone(), rt::k(K + 654).clone(), rt::k(K + 655).clone(), rt::k(K + 656).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 657 /* wfh-lonely */).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), rt::k(K + 660).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 661 /* health-safety-report */).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), rt::k(K + 664).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_body_part_that_hurts), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 665 /* presentation-nerves */).clone(), V::tuple(vec![rt::k(K + 666).clone(), V::tuple({ let mut i201: Vec<V> = Vec::new();
i201.push(rt::k(K + 470 /* nervous */).clone());
i201.push(rt::k(K + 667 /* scared */).clone());
i201.push(rt::k(K + 668 /* thirty seconds */).clone());
i201.push(rt::k(K + 669 /* start */).clone());
i201.push(rt::k(K + 670 /* tips */).clone());
i201.push(rt::k(K + 473 /* terrified */).clone());
i201.push(rt::k(K + 671 /* shaking */).clone());
i201.push(rt::k(K + 672 /* dread */).clone());
i201.push(rt::k(K + 673 /* first */).clone());
i201.push(rt::k(K + 674 /* give */).clone());
i201.push(rt::k(K + 675 /* asked me */).clone());
i201.push(rt::k(K + 676 /* calm */).clone());
i201.push(rt::k(K + 677 /* calm down */).clone());
i201.push(rt::k(K + 678 /* relax */).clone());
i201.push(rt::k(K + 679 /* settle */).clone());
i201.push(rt::k(K + 680 /* settle my */).clone());
i201.push(rt::k(K + 681 /* hold my nerve */).clone());
i201.push(rt::k(K + 682 /* steady */).clone());
i201.push(rt::k(K + 683 /* stop shaking */).clone());
i201.push(rt::k(K + 684 /* keep calm */).clone());
i201.push(rt::k(K + 685 /* interview */).clone());
i201.push(rt::k(K + 686 /* job interview */).clone());
i201.push(rt::k(K + 687 /* interviewer */).clone());
i201.push(rt::k(K + 688 /* task */).clone());
i201.push(rt::k(K + 689 /* assessment */).clone());
i201.extend(rt::collect(&rt::g_checked(n::G_NERVES_BODY, "NERVES_BODY")?)?); i201 })]), rt::g(n::G__presentation_nerves), rt::k(K + 690).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 691 /* take-feedback */).clone(), V::tuple(vec![rt::add(rt::k(K + 692), &rt::g_checked(n::G_TOLD_OFF, "TOLD_OFF")?)?, rt::k(K + 693).clone()]), rt::k(K + 694).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* dress-for-work */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_dress_code_off_the_job), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 698 /* networking */).clone(), rt::k(K + 699).clone(), rt::k(K + 700).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 701 /* employment-status */).clone(), V::tuple(vec![rt::g_checked(n::G_STATUS_TELL, "STATUS_TELL")?, rt::k(K + 702).clone()]), rt::k(K + 703).clone(), rt::k(K + 704).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 705 /* pay-and-hours */).clone(), rt::k(K + 706).clone(), rt::g(n::G__pay_and_hours), rt::k(K + 707).clone(), V::Int(0), rt::k(K + 708).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* overtime-say-no */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 713 /* weekend-working */).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_weekend_is_a_working_one), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 717 /* ask-more-hours */).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 720 /* focus-with-meetings */).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), rt::k(K + 723).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 724 /* difficult-customer */).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), rt::k(K + 727).clone(), V::Int(0), rt::k(K + 728).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 729 /* wfh-switch-off */).clone(), rt::k(K + 730).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 733 /* called-on-a-day-off */).clone(), rt::k(K + 734).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 737 /* manager-hovering */).clone(), rt::k(K + 738).clone(), rt::k(K + 739).clone(), rt::k(K + 740).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 741 /* promoted-no-raise */).clone(), rt::k(K + 742).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 745 /* two-job-offers */).clone(), rt::k(K + 746).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__asks_what_to_do)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 749 /* job-affecting-mental-health */).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 753 /* dreading-work-tomorrow */).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), rt::k(K + 756).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* train-a-new-starter */).clone(), rt::k(K + 758).clone(), rt::k(K + 759).clone(), rt::k(K + 760).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 761 /* holiday-during-notice */).clone(), rt::k(K + 762).clone(), rt::k(K + 763).clone(), rt::k(K + 764).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 765 /* pregnancy-at-work */).clone(), rt::k(K + 766).clone(), rt::k(K + 767).clone(), rt::k(K + 768).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 769 /* maternity-pay */).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 773 /* paternity-leave */).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* shared-parental-leave */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* maternity-leave */).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 785 /* holiday-pay */).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 789 /* holiday-entitlement */).clone(), rt::k(K + 790).clone(), rt::g(n::G__holiday_entitlement), rt::k(K + 791).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_saving_for_a_trip), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 792 /* job-rejection */).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 795 /* say-no-work */).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 798 /* boss-wants-chat */).clone(), rt::k(K + 799).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 802 /* unfair-projects */).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 805 /* one-to-one */).clone(), rt::k(K + 806).clone(), rt::k(K + 807).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 808 /* email-tone */).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 812 /* meetings */).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* prioritise-work */).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), rt::k(K + 818).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 819 /* learn-at-work */).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 823 /* course-funded */).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 826).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* boss-ignores */).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 831 /* chase-application */).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), V::Int(1), rt::k(K + 835).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 836 /* flexible-work */).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 840 /* bank-holidays */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), rt::k(K + 843).clone(), V::Int(2), rt::k(K + 844).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 845 /* presentation-work */).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), rt::k(K + 848).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_who_ask_is_a_route), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 849 /* speak-up-meetings */).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), rt::k(K + 852).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_room_and_not_the_verb_meet), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 853 /* meeting-goes-wrong */).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 857 /* work-small-talk */).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), rt::k(K + 860).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 861 /* told-boss-new-job */).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), rt::k(K + 864).clone(), V::Int(1), rt::k(K + 865).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 866 /* unpaid-wages */).clone(), V::tuple(vec![rt::add(rt::k(K + 867), &rt::g_checked(n::G__UNPAID_WAGE_PHRASES, "_UNPAID_WAGE_PHRASES")?)?, rt::k(K + 868).clone()]), rt::k(K + 869).clone(), rt::k(K + 870).clone(), V::Int(2), rt::k(K + 871).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* pay-rise-or-holiday */).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), rt::k(K + 875).clone(), V::Int(0), rt::k(K + 876).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 877 /* graduate-salary */).clone(), rt::k(K + 878).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 881 /* more-holiday */).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 885 /* redundancy-pay */).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), rt::k(K + 888).clone(), V::Int(1), rt::k(K + 889).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 890 /* redundancy-pay-tax */).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::k(K + 893).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 894 /* redundancy-if-you-quit */).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 897).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 898 /* redundancy-while-off-sick */).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 901).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i199.push(crate::knowledge::lookup::entry(&[rt::k(K + 902 /* second-job */).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone(), rt::k(K + 905).clone(), V::Int(1), rt::k(K + 906).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i199 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__ONE_OFF_STALL, rt::pattern(rt::k(K + 907), &V::Int(0))?);
    rt::gset(n::G__SELL_FOOD_REPLY, rt::k(K + 908).clone());
    rt::gset(n::G__sell_food_from_home, rt::def(&SIG__sell_food_from_home, vec![], self::_sell_food_from_home));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 909 /* sell-food-from-home */).clone(), rt::k(K + 910).clone(), rt::g(n::G__sell_food_from_home), rt::k(K + 911).clone(), V::Int(3), rt::k(K + 912).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_WORK_ADDITIONS, V::tuple({ let mut i202: Vec<V> = Vec::new();
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 913 /* disagree-with-boss */).clone(), rt::k(K + 914).clone(), rt::k(K + 915).clone(), rt::k(K + 916).clone(), V::Int(0), rt::k(K + 917).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* sound-defensive */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::k(K + 921).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 922 /* late-for-work */).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), rt::k(K + 925).clone(), V::Int(0), rt::k(K + 926).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 927 /* handover */).clone(), rt::k(K + 928).clone(), rt::k(K + 929).clone(), rt::k(K + 930).clone(), V::Int(0), rt::k(K + 931).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 932 /* working-abroad */).clone(), rt::k(K + 933).clone(), rt::k(K + 934).clone(), rt::k(K + 935).clone(), V::Int(0), rt::k(K + 936).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 937 /* counter-offer */).clone(), rt::k(K + 938).clone(), rt::k(K + 939).clone(), rt::k(K + 940).clone(), V::Int(1), rt::k(K + 941).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 942 /* new-job-friends */).clone(), rt::k(K + 943).clone(), rt::k(K + 944).clone(), rt::k(K + 945).clone(), V::Int(0), rt::k(K + 946).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 947 /* say-no-to-a-client */).clone(), rt::k(K + 948).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), V::Int(0), rt::k(K + 951).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 952 /* shift-patterns */).clone(), rt::k(K + 953).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), V::Int(0), rt::k(K + 956).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 957 /* quit-or-stay */).clone(), rt::k(K + 958).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), V::Int(0), rt::k(K + 961).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* draining-boss */).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 966 /* hate-my-job */).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), V::Int(0), rt::k(K + 970).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 971 /* missed-deadline */).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), rt::k(K + 974).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 975 /* too-much-work */).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), rt::k(K + 978).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 979 /* tell-boss-stressed */).clone(), rt::k(K + 980).clone(), rt::k(K + 981).clone(), rt::k(K + 982).clone(), V::Int(2), rt::k(K + 983).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 984 /* transfer-request */).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), rt::k(K + 987).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* restructure-job */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 991 /* someone-crying */).clone(), rt::k(K + 992).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__someone_elses_tears), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 995 /* passive-aggressive */).clone(), rt::k(K + 996).clone(), rt::k(K + 997).clone(), rt::k(K + 998).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 999 /* work-record */).clone(), rt::k(K + 1000).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1003 /* shift-swap */).clone(), rt::k(K + 1004).clone(), rt::k(K + 1005).clone(), rt::k(K + 1006).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1007 /* noisy-office */).clone(), V::tuple(vec![rt::k(K + 1008).clone(), rt::add(rt::k(K + 1009), &rt::g_checked(n::G__NOISE_WORDS, "_NOISE_WORDS")?)?]), rt::g(n::G__quiet_hour), rt::k(K + 1010).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_person_and_a_noise), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1011 /* colleague-smell */).clone(), rt::k(K + 1012).clone(), rt::g(n::G__tell_about_a_smell), rt::k(K + 1013).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1014 /* colleague-late */).clone(), rt::k(K + 1015).clone(), rt::k(K + 1016).clone(), rt::k(K + 1017).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1018 /* raising-your-prices */).clone(), rt::k(K + 1019).clone(), rt::k(K + 1020).clone(), rt::k(K + 1021).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1022 /* move-team */).clone(), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* takeover */).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* teaching-assistant */).clone(), rt::k(K + 1031).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1034 /* drop-a-level */).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i202.push(crate::knowledge::lookup::entry(&[rt::k(K + 1038 /* assessment-centre */).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone(), rt::k(K + 1041).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i202 }));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &rt::b(B::list, &[rt::g_checked(n::G_WORK_ADDITIONS, "WORK_ADDITIONS")?], &[])?)?);
    let mut y203 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z203 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1042 /* job-advert-wording */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), rt::k(K + 1045).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1046 /* snacks-at-work */).clone(), rt::k(K + 1047).clone(), rt::k(K + 1048).clone(), rt::k(K + 1049).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1050 /* track-hours */).clone(), rt::k(K + 1051).clone(), rt::k(K + 1052).clone(), rt::k(K + 1053).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1054 /* decline-meeting */).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), rt::k(K + 1057).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1058 /* cancel-own-meeting */).clone(), rt::k(K + 1059).clone(), rt::k(K + 1060).clone(), rt::k(K + 1061).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1062 /* bad-interview */).clone(), rt::k(K + 1063).clone(), rt::k(K + 1064).clone(), rt::k(K + 1065).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1066 /* student-visa-hours */).clone(), rt::k(K + 1067).clone(), rt::g_checked(n::G_STUDENT_VISA_HOURS, "STUDENT_VISA_HOURS")?, rt::g_checked(n::G_NOT_VISA_HOURS, "NOT_VISA_HOURS")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1068 /* student-work-hours */).clone(), rt::k(K + 1069).clone(), rt::g_checked(n::G_STUDENT_VISA_HOURS, "STUDENT_VISA_HOURS")?, rt::add(&rt::g_checked(n::G_NOT_VISA_HOURS, "NOT_VISA_HOURS")?, rt::k(K + 1070))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1071 /* fired-without-warning */).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1075 /* confirmation-statement */).clone(), rt::k(K + 1076).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1079 /* directors-loan */).clone(), rt::k(K + 1080).clone(), rt::k(K + 1081).clone(), rt::k(K + 1082).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1083 /* closing-a-company */).clone(), rt::k(K + 1084).clone(), rt::g_checked(n::G_COMPANY_CLOSING, "COMPANY_CLOSING")?, rt::k(K + 1085).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1086 /* nerves-before-a-meeting */).clone(), rt::k(K + 1087).clone(), rt::k(K + 1088).clone(), rt::k(K + 1089).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1090 /* pay-deductions */).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), rt::k(K + 1093).clone(), V::Int(2), rt::k(K + 1094).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y203, &z203)?;
    rt::gset(n::G_ENTRIES, y203);
    rt::gset(n::G__JOB_WORDS, rt::k(K + 1095).clone());
    rt::gset(n::G__HOURS_WORDS, rt::k(K + 1096).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1097 /* hours-in-a-job */).clone(), V::tuple(vec![rt::g_checked(n::G__JOB_WORDS, "_JOB_WORDS")?, rt::g_checked(n::G__HOURS_WORDS, "_HOURS_WORDS")?]), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__WORK_WORDS, rt::k(K + 1100).clone());
    rt::gset(n::G_WORK_DEFINITION_ASKS, rt::k(K + 1101).clone());
    rt::gset(n::G__work_word, rt::def(&SIG__work_word, vec![], self::_work_word));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1102 /* work-word */).clone(), V::tuple(vec![V::tuple({ let mut l204: Vec<V> = Vec::new();
    for x205 in rt::iter(&rt::g_checked(n::G__WORK_WORDS, "_WORK_WORDS")?)? {
    let u206 = rt::unpack(&x205, 3)?;
    let v_keys = u206[0].clone();
    let v__ = u206[1].clone();
    let v__ = u206[2].clone();
    for x207 in rt::iter(&v_keys)? {
    let v_key = x207;
    l204.push(v_key.clone());
    }
    }
l204 }), rt::g_checked(n::G_WORK_DEFINITION_ASKS, "WORK_DEFINITION_ASKS")?]), rt::g(n::G__work_word), rt::k(K + 1103).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_DAY_TABLE, rt::k(K + 1104).clone());
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_DAY_ALIASES, rt::k(K + 1105).clone());
    rt::gset(n::G_DAY_WORDS, rt::k(K + 1106).clone());
    rt::gset(n::G_DAY_JOB_WORDS, rt::b(B::set, &[rt::g_checked(n::G__JOB_WORDS, "_JOB_WORDS")?], &[])?);
    'l209: for x208 in rt::iter(&rt::g_checked(n::G_DAY_TABLE, "DAY_TABLE")?)? {
        rt::gset(n::G__name, x208);
        let _ = rt::method(&rt::g_checked(n::G_DAY_JOB_WORDS, "DAY_JOB_WORDS")?, "add", &[rt::g_checked(n::G__name, "_name")?], &[])?;
        let _ = rt::method(&rt::g_checked(n::G_DAY_JOB_WORDS, "DAY_JOB_WORDS")?, "add", &[rt::add(&rt::g_checked(n::G__name, "_name")?, rt::k(K + 85 /* s */))?], &[])?;
    }
    'l211: for x210 in rt::iter(&rt::g_checked(n::G_DAY_ALIASES, "DAY_ALIASES")?)? {
        let w212 = x210;
        let u212 = rt::unpack(&w212, 2)?;
        rt::gset(n::G__alias, u212[0].clone());
        rt::gset(n::G__name, u212[1].clone());
        if rt::truthy(&rt::g_checked(n::G__name, "_name")?) {
            let _ = rt::method(&rt::g_checked(n::G_DAY_JOB_WORDS, "DAY_JOB_WORDS")?, "add", &[rt::g_checked(n::G__alias, "_alias")?], &[])?;
        }
    }
    rt::gset(n::G__job_named, rt::def(&SIG__job_named, vec![], self::_job_named));
    rt::gset(n::G__ABOUT_SOMETHING, rt::pattern(rt::k(K + 1107 /* \\b(my|our)\\b| about | with a | with my  */), &V::Int(0))?);
    rt::gset(n::G__job_day, rt::def(&SIG__job_day, vec![], self::_job_day));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1108 /* what-a-job-is-like */).clone(), V::tuple(vec![rt::g_checked(n::G_DAY_WORDS, "DAY_WORDS")?, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_DAY_JOB_WORDS, "DAY_JOB_WORDS")?], &[])?], &[])?]), rt::g(n::G__job_day), rt::k(K + 1109).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_PAPER_ROUND_PAY, rt::k(K + 1110).clone());
    rt::gset(n::G_PAPER_ROUND_AGE, rt::k(K + 1111).clone());
    rt::gset(n::G_PAPER_ROUND_WHY, rt::k(K + 1112).clone());
    rt::gset(n::G_PAPER_ROUND_WORTH, rt::k(K + 1113).clone());
    rt::gset(n::G_PAPER_ROUND_SELF, rt::k(K + 1114).clone());
    rt::gset(n::G_PAPER_ROUND_WORDS, rt::k(K + 1115).clone());
    rt::gset(n::G_PAPER_ROUND_ASK, rt::k(K + 1116).clone());
    rt::gset(n::G_PAPER_ROUND_PAY_ASK, rt::pattern(rt::k(K + 1117), &V::Int(0))?);
    rt::gset(n::G_PAPER_ROUND_WORTH_ASK, rt::pattern(rt::k(K + 1118), &V::Int(0))?);
    rt::gset(n::G_PAPER_ROUND_AGE_ASK, rt::pattern(rt::k(K + 1119), &V::Int(0))?);
    rt::gset(n::G_PAPER_ROUND_SOMEONE, rt::pattern(rt::k(K + 1120), &V::Int(0))?);
    rt::gset(n::G__paper_round, rt::def(&SIG__paper_round, vec![], self::_paper_round));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1121 /* a-paper-round */).clone(), V::tuple(vec![rt::g_checked(n::G_PAPER_ROUND_WORDS, "PAPER_ROUND_WORDS")?, rt::g_checked(n::G_PAPER_ROUND_ASK, "PAPER_ROUND_ASK")?]), rt::g(n::G__paper_round), rt::k(K + 1122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__a_criminal_record, rt::def(&SIG__a_criminal_record, vec![], self::_a_criminal_record));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1123 /* a-criminal-record-and-a-job */).clone(), rt::k(K + 1124).clone(), rt::g(n::G__a_criminal_record), rt::k(K + 1125).clone(), V::Int(2), rt::k(K + 1126).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PASSED_OVER, rt::k(K + 1127).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1128 /* passed-over-for-promotion */).clone(), V::tuple(vec![rt::k(K + 1129).clone(), rt::g_checked(n::G__PASSED_OVER, "_PASSED_OVER")?]), rt::k(K + 1130).clone(), rt::k(K + 1131).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_PAY_TABLE, rt::k(K + 1132).clone());
    rt::gset(n::G_PAY_WORDS, rt::k(K + 1133).clone());
    rt::gset(n::G_PAY_ALIASES, rt::k(K + 1134).clone());
    rt::gset(n::G_PAY_JOB_WORDS, rt::b(B::set, &[], &[])?);
    'l214: for x213 in rt::iter(&rt::g_checked(n::G_PAY_TABLE, "PAY_TABLE")?)? {
        rt::gset(n::G__name, x213);
        let _ = rt::method(&rt::g_checked(n::G_PAY_JOB_WORDS, "PAY_JOB_WORDS")?, "add", &[rt::g_checked(n::G__name, "_name")?], &[])?;
        let _ = rt::method(&rt::g_checked(n::G_PAY_JOB_WORDS, "PAY_JOB_WORDS")?, "add", &[rt::add(&rt::g_checked(n::G__name, "_name")?, rt::k(K + 85 /* s */))?], &[])?;
    }
    'l216: for x215 in rt::iter(&rt::g_checked(n::G_DAY_ALIASES, "DAY_ALIASES")?)? {
        let w217 = x215;
        let u217 = rt::unpack(&w217, 2)?;
        rt::gset(n::G__alias, u217[0].clone());
        rt::gset(n::G__name, u217[1].clone());
        if (rt::contains(&rt::g_checked(n::G_PAY_TABLE, "PAY_TABLE")?, &rt::g_checked(n::G__name, "_name")?)? && !rt::contains(rt::k(K + 1135), &rt::g_checked(n::G__alias, "_alias")?)?) {
            let _ = rt::method(&rt::g_checked(n::G_PAY_JOB_WORDS, "PAY_JOB_WORDS")?, "add", &[rt::g_checked(n::G__alias, "_alias")?], &[])?;
        }
    }
    'l219: for x218 in rt::iter(&rt::g_checked(n::G_PAY_ALIASES, "PAY_ALIASES")?)? {
        let w220 = x218;
        let u220 = rt::unpack(&w220, 2)?;
        rt::gset(n::G__alias, u220[0].clone());
        rt::gset(n::G__name, u220[1].clone());
        if rt::contains(&rt::g_checked(n::G_PAY_TABLE, "PAY_TABLE")?, &rt::g_checked(n::G__name, "_name")?)? {
            let _ = rt::method(&rt::g_checked(n::G_PAY_JOB_WORDS, "PAY_JOB_WORDS")?, "add", &[rt::g_checked(n::G__alias, "_alias")?], &[])?;
        }
    }
    rt::gset(n::G__PAY_ASK_IS_THEIRS, rt::pattern(rt::k(K + 1136), &V::Int(0))?);
    rt::gset(n::G__pay_job_named, rt::def(&SIG__pay_job_named, vec![], self::_pay_job_named));
    rt::gset(n::G__job_pay, rt::def(&SIG__job_pay, vec![], self::_job_pay));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* what-a-job-pays */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_PAY_JOB_WORDS, "PAY_JOB_WORDS")?], &[])?], &[])?, rt::g_checked(n::G_PAY_WORDS, "PAY_WORDS")?]), rt::g(n::G__job_pay), rt::k(K + 1138).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1139 /* promoted-and-hate-it */).clone(), rt::k(K + 1140).clone(), rt::k(K + 1141).clone(), rt::k(K + 1142).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1143 /* protected-characteristic */).clone(), rt::k(K + 1144).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    Ok(())
}
