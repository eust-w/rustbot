//! Generated from `bot/knowledge/money.py` by tools/py2rs.py.
//!
//! Money: saving, borrowing, bills, housing and tax, in everyday plain advice.
//!
//! The answers lane owns this domain. One Entry per question people really ask ("how do I
//! save on a small salary", "should I overpay the mortgage", "what is a standing charge"),
//! keyed by the money thing and what they want to know about it, not by wording. The advice is
//! the ordinary, careful version: the first thing to check, what usually helps, and when the
//! right answer is "get free advice" (StepChange, Citizens Advice) rather than a guess.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 223;
const K: u32 = 37431;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 19009;
    pub const G_math: u32 = 19010;
    pub const G_re: u32 = 19011;
    pub const G_owns_the_deed: u32 = 19012;
    pub const G_history: u32 = 19013;
    pub const G_extract: u32 = 19014;
    pub const G__a_hotel_room_or_no_home: u32 = 19015;
    pub const G__crowd: u32 = 19016;
    pub const G__countries_said: u32 = 19017;
    pub const G__tipping: u32 = 19018;
    pub const G_a_price_is_judged: u32 = 19019;
    pub const G_entry: u32 = 19020;
    pub const G_APP_ACCOUNT_WORDS: u32 = 19021;
    pub const G_PAID_SERVICES: u32 = 19022;
    pub const G__SURVEY_ADVICE: u32 = 19023;
    pub const G__THE_SURVEY_ITSELF: u32 = 19024;
    pub const G__WHAT_IT_IS: u32 = 19025;
    pub const G__WHICH_OR_HOW_MUCH: u32 = 19026;
    pub const G__the_survey: u32 = 19027;
    pub const G_ANSWERS: u32 = 19028;
    pub const G__SOMETHING_TO_CARRY: u32 = 19029;
    pub const G__ASKS_WHAT_THE_WORD_MEANS: u32 = 19030;
    pub const G__not_a_customs_line: u32 = 19031;
    pub const G__a_first_meeting: u32 = 19032;
    pub const G__A_JUDGEMENT_WORD: u32 = 19033;
    pub const G__A_TABLE_WORD: u32 = 19034;
    pub const G__HOME_IN_THE_LINE: u32 = 19035;
    pub const G__a_manners_question_not_a_home_split: u32 = 19036;
    pub const G__PERSONAL_ALLOWANCE: u32 = 19037;
    pub const G__BASIC_BAND: u32 = 19038;
    pub const G__TAX_BANDS: u32 = 19039;
    pub const G__TAX_TOP: u32 = 19040;
    pub const G__NI_MAIN_TO: u32 = 19041;
    pub const G__SALARY_NUMBER: u32 = 19042;
    pub const G__salary_in: u32 = 19043;
    pub const G__income_tax_and_ni: u32 = 19044;
    pub const G__MY_PAY: u32 = 19045;
    pub const G__a_salary_they_said_before: u32 = 19046;
    pub const G__take_home: u32 = 19047;
    pub const G__BODY: u32 = 19048;
    pub const G__A_THE_HOUSEHOLD: u32 = 19049;
    pub const G__a_week_asked: u32 = 19050;
    pub const G__a_month_asked: u32 = 19051;
    pub const G__food_bill: u32 = 19052;
    pub const G__habit_plan: u32 = 19053;
    pub const G__isa: u32 = 19054;
    pub const G__over_spending: u32 = 19055;
    pub const G__late_leg: u32 = 19056;
    pub const G__car_running_cost: u32 = 19057;
    pub const G__A_CAR_OR_A_DEAL: u32 = 19058;
    pub const G__a_car_or_a_deal: u32 = 19059;
    pub const G__A_PAYMENT_GONE_WRONG: u32 = 19060;
    pub const G__A_FIGURE_FOR_A_PLAN: u32 = 19061;
    pub const G__A_PLANNING_TO_MOVE: u32 = 19062;
    pub const G__a_figure_for_a_plan_is_not_a_debt: u32 = 19063;
    pub const G__a_plan_and_no_trouble: u32 = 19064;
    pub const G__A_CHILDS_POT: u32 = 19065;
    pub const G__pension_for_someone: u32 = 19066;
    pub const G__pension: u32 = 19067;
    pub const G__OWING: u32 = 19068;
    pub const G__they_owe: u32 = 19069;
    pub const G__MONEY: u32 = 19070;
    pub const G__A_PERSON: u32 = 19071;
    pub const G__AGE_FRAME: u32 = 19072;
    pub const G__MONEY_AFTER: u32 = 19073;
    pub const G__AGE_AFTER: u32 = 19074;
    pub const G__an_age: u32 = 19075;
    pub const G__sums_in: u32 = 19076;
    pub const G_GOING_OUT: u32 = 19077;
    pub const G_GOING_IN: u32 = 19078;
    pub const G__clause_about: u32 = 19079;
    pub const G__UNIT_WORD: u32 = 19080;
    pub const G_BETWEEN_THE_SUM_AND_THE_RATE: u32 = 19081;
    pub const G__per_month: u32 = 19082;
    pub const G__said_a_month: u32 = 19083;
    pub const G__target: u32 = 19084;
    pub const G__rate_words: u32 = 19085;
    pub const G__months: u32 = 19086;
    pub const G__a_month_in_words: u32 = 19087;
    pub const G__how_long: u32 = 19088;
    pub const G_CONSOLIDATE: u32 = 19089;
    pub const G__pay_off: u32 = 19090;
    pub const G__card_months: u32 = 19091;
    pub const G_HOW_LONG: u32 = 19092;
    pub const G__card_payoff: u32 = 19093;
    pub const G__sum_and_unit: u32 = 19094;
    pub const G_INCOME_BEFORE: u32 = 19095;
    pub const G_INCOME_AFTER: u32 = 19096;
    pub const G_INCOME_ON_K: u32 = 19097;
    pub const G_PRICE_NEAR: u32 = 19098;
    pub const G__sum_amount: u32 = 19099;
    pub const G__is_income: u32 = 19100;
    pub const G__income_target: u32 = 19101;
    pub const G__price_target: u32 = 19102;
    pub const G__house_deposit: u32 = 19103;
    pub const G__SDLT: u32 = 19104;
    pub const G__LBTT: u32 = 19105;
    pub const G__LTT: u32 = 19106;
    pub const G__SLBTT_FIRST_NIL: u32 = 19107;
    pub const G__duty: u32 = 19108;
    pub const G__price_named: u32 = 19109;
    pub const G__stamp_duty: u32 = 19110;
    pub const G__duty_said: u32 = 19111;
    pub const G__english_duty: u32 = 19112;
    pub const G__scottish_duty: u32 = 19113;
    pub const G__welsh_duty: u32 = 19114;
    pub const G__mortgage_afford: u32 = 19115;
    pub const G_ASKS_A_LENGTH: u32 = 19116;
    pub const G_SMALL_GOAL_MONTHS: u32 = 19117;
    pub const G_MONTHS_IN_WORDS: u32 = 19118;
    pub const G__small_goal_rates: u32 = 19119;
    pub const G_RATES_PEOPLE_SAVE_AT: u32 = 19120;
    pub const G_SMALLEST_GOAL: u32 = 19121;
    pub const G__rates_already_given: u32 = 19122;
    pub const G__DURATION: u32 = 19123;
    pub const G__DURATION_WORDS: u32 = 19124;
    pub const G__IN_A_YEAR: u32 = 19125;
    pub const G__rate_for_a_time: u32 = 19126;
    pub const G__rate_over_time: u32 = 19127;
    pub const G_length_in_words: u32 = 19128;
    pub const G__working_out: u32 = 19129;
    pub const G__time_to_save: u32 = 19130;
    pub const G_AIM_FOR: u32 = 19131;
    pub const G__goal_from_user: u32 = 19132;
    pub const G__MONTHS: u32 = 19133;
    pub const G__named_month: u32 = 19134;
    pub const G__month_in: u32 = 19135;
    pub const G__save_goal: u32 = 19136;
    pub const G__MONEY_SUBJECT: u32 = 19137;
    pub const G__put_by: u32 = 19138;
    pub const G__share_of_pay: u32 = 19139;
    pub const G__NUMBER_WORDS: u32 = 19140;
    pub const G__COUNT_WORDS: u32 = 19141;
    pub const G__GOING_RATE: u32 = 19142;
    pub const G__number: u32 = 19143;
    pub const G__pounds: u32 = 19144;
    pub const G__A_MONTH_NAMED: u32 = 19145;
    pub const G__A_SUM_NAMED: u32 = 19146;
    pub const G__A_THING_TO_COVER: u32 = 19147;
    pub const G__a_month_and_no_sum: u32 = 19148;
    pub const G_MAKE_IT_LAST: u32 = 19149;
    pub const G_MONEY_TO_COVER: u32 = 19150;
    pub const G__A_SPEND_ON_A_THING: u32 = 19151;
    pub const G__A_FOOD_WORD: u32 = 19152;
    pub const G__AN_OCCASION_OR_A_TREAT: u32 = 19153;
    pub const G__A_BIRTHDAY: u32 = 19154;
    pub const G__A_THIN_WEEK: u32 = 19155;
    pub const G__A_BIRTHDAY_WITH_LITTLE: u32 = 19156;
    pub const G__GIFT_BUDGET: u32 = 19157;
    pub const G__A_CHILD: u32 = 19158;
    pub const G__a_gift_budget: u32 = 19159;
    pub const G__ASKS_FOR_SOMETHING_TO_DO: u32 = 19160;
    pub const G_NOT_SPENT_ON_FOOD: u32 = 19161;
    pub const G_ANOTHER_CURRENCY: u32 = 19162;
    pub const G__ASKS_WHAT_TO_COOK: u32 = 19163;
    pub const G__SAYS_NOTHING_AT_ALL: u32 = 19164;
    pub const G__A_TRIP: u32 = 19165;
    pub const G__A_STATED_BUDGET: u32 = 19166;
    pub const G__ASKS_THE_PRICE: u32 = 19167;
    pub const G__ASKS_HOW_LONG: u32 = 19168;
    pub const G__NO_MONEY: u32 = 19169;
    pub const G__CHEAP_DINNERS: u32 = 19170;
    pub const G__A_RECEIPT_QUESTION: u32 = 19171;
    pub const G__a_receipt_question: u32 = 19172;
    pub const G__CHEAP_WEEK: u32 = 19173;
    pub const G__THE_FIGURE: u32 = 19174;
    pub const G__WORD_FIGURES: u32 = 19175;
    pub const G__SPANS: u32 = 19176;
    pub const G__DEADLINES: u32 = 19177;
    pub const G__WEEKDAYS: u32 = 19178;
    pub const G__A_MEAL: u32 = 19179;
    pub const G__A_HEADCOUNT: u32 = 19180;
    pub const G__HEAD_WORDS: u32 = 19181;
    pub const G__a_headcount_in: u32 = 19182;
    pub const G__money_to_last: u32 = 19183;
    pub const G__habit_cost: u32 = 19184;
    pub const G__comma: u32 = 19185;
    pub const G__DISH_COST_PORTION: u32 = 19186;
    pub const G__DISH_COST_WHOLE: u32 = 19187;
    pub const G__the_dish_named: u32 = 19188;
    pub const G__money: u32 = 19189;
    pub const G__dish_to_cook_cost: u32 = 19190;
    pub const G__goal_already_named: u32 = 19191;
    pub const G__rent_deposit: u32 = 19192;
    pub const G__A_GIFT_OR_A_PARTY: u32 = 19193;
    pub const G__not_a_gift: u32 = 19194;
    pub const G__retirement: u32 = 19195;
    pub const G__pension_choice: u32 = 19196;
    pub const G__budget_split: u32 = 19197;
    pub const G_PAY_OFF: u32 = 19198;
    pub const G_OR_SAVE: u32 = 19199;
    pub const G_MONEY_ALREADY_ON_A_CARD: u32 = 19200;
    pub const G_SPENT_UP: u32 = 19201;
    pub const G__DEBT_DUE: u32 = 19202;
    pub const G__A_DEBT: u32 = 19203;
    pub const G__A_DEBT_IS_DUE: u32 = 19204;
    pub const G__NO_SAVINGS: u32 = 19205;
    pub const G__A_SAVING_RATE: u32 = 19206;
    pub const G__A_RATE_FROM_INCOME: u32 = 19207;
    pub const G__GAP_SAYINGS: u32 = 19208;
    pub const G__the_rate_row_has_a_rate: u32 = 19209;
    pub const G__NO_SAVINGS_WRAPPER: u32 = 19210;
    pub const G__savings_gap: u32 = 19211;
    pub const G__CHARGED_A_THING: u32 = 19212;
    pub const G__PAYMENT_SAID: u32 = 19213;
    pub const G__a_payment_count: u32 = 19214;
    pub const G__SERVICING_A_DEBT: u32 = 19215;
    pub const G__ASKING_FOR_AN_OVERDRAFT: u32 = 19216;
    pub const G__a_purse_in_trouble: u32 = 19217;
    pub const G__a_debt_in_trouble: u32 = 19218;
    pub const G_MISSED_MORTGAGE: u32 = 19219;
    pub const G__missed_payment: u32 = 19220;
    pub const G__PAYMENT_ALREADY_MISSED: u32 = 19221;
    pub const G__money_trouble: u32 = 19222;
    pub const G__TILL_A_DAY: u32 = 19223;
    pub const G__DAY_NAMED: u32 = 19224;
    pub const G__till_when: u32 = 19225;
    pub const G__a_pound: u32 = 19226;
    pub const G__CHEAP_FOOD: u32 = 19227;
    pub const G__TWO_OF_US: u32 = 19228;
    pub const G__A_HOUSEHOLD: u32 = 19229;
    pub const G__A_STATED_SIZE: u32 = 19230;
    pub const G__A_COUNT: u32 = 19231;
    pub const G__the_mouths: u32 = 19232;
    pub const G__the_number: u32 = 19233;
    pub const G__A_WEEK_DAY_NAMED: u32 = 19234;
    pub const G__make_it_last: u32 = 19235;
    pub const G__PENSION_SAFE: u32 = 19236;
    pub const G__PENSION_MONEY_MOVED: u32 = 19237;
    pub const G__pension_scam: u32 = 19238;
    pub const G__council_tax: u32 = 19239;
    pub const G__FOOD: u32 = 19240;
    pub const G__HOME: u32 = 19241;
    pub const G__INCOME_COMPARISON: u32 = 19242;
    pub const G_SPLIT_BILL_REPLY: u32 = 19243;
    pub const G__split_bill: u32 = 19244;
    pub const G__split_costs: u32 = 19245;
    pub const G_CREDIT_SCORE_IS: u32 = 19246;
    pub const G_CREDIT_SCORE_GOOD: u32 = 19247;
    pub const G_CREDIT_SCORE_MISSED: u32 = 19248;
    pub const G__SHARED_RIDE: u32 = 19249;
    pub const G__SHARED_FUEL: u32 = 19250;
    pub const G__SHARED_STAY: u32 = 19251;
    pub const G__SHARED_TRIP: u32 = 19252;
    pub const G__SHARED_GIFT: u32 = 19253;
    pub const G__SPLIT_ASK: u32 = 19254;
    pub const G__ASKING_IF_EXPECTED: u32 = 19255;
    pub const G__share_a_cost: u32 = 19256;
    pub const G__shares_a_cost: u32 = 19257;
    pub const G_CREDIT_SCORE_STEPS: u32 = 19258;
    pub const G_CREDIT_SCORE_UP: u32 = 19259;
    pub const G_CREDIT_SCORE_DROP: u32 = 19260;
    pub const G__credit_score: u32 = 19261;
    pub const G__DEBT_PLAN_ASKS: u32 = 19262;
    pub const G__DEBT_PLANS: u32 = 19263;
    pub const G__debt_plans: u32 = 19264;
    pub const G__WINDFALL_PLAN: u32 = 19265;
    pub const G__SMALL_SUM: u32 = 19266;
    pub const G__windfall_plan: u32 = 19267;
    pub const G__BORROW_ANSWER: u32 = 19268;
    pub const G__MONEY_IN_A_BORROW_LINE: u32 = 19269;
    pub const G__borrow_how: u32 = 19270;
    pub const G__ALREADY_BUYING: u32 = 19271;
    pub const G__STILL_SAVING: u32 = 19272;
    pub const G__FIRST_HOME_STEPS: u32 = 19273;
    pub const G__FIRST_HOME_STEPS_SAVING: u32 = 19274;
    pub const G__HOUSE_JOB_WORDS: u32 = 19275;
    pub const G__HOUSE_BUYING_WORDS: u32 = 19276;
    pub const G__not_a_job_on_the_house: u32 = 19277;
    pub const G__first_home_steps: u32 = 19278;
    pub const G__GIFT_FROM_WORK: u32 = 19279;
    pub const G__GIFT_ARRIVES: u32 = 19280;
    pub const G__the_tax_on_a_gift: u32 = 19281;
    pub const G__pip_the_benefit: u32 = 19282;
    pub const G__WHAT_INHERITANCE_TAX_IS: u32 = 19283;
    pub const G__DEBT_FIRST: u32 = 19284;
    pub const G__DEBT_THIRD: u32 = 19285;
    pub const G__DEBT_OWING: u32 = 19286;
    pub const G__DEBT_OWED: u32 = 19287;
    pub const G__DEBT_ME: u32 = 19288;
    pub const G_a_debt_that_runs_one_way: u32 = 19289;
    pub const G__THE_DEBTOR_SCRIPT: u32 = 19290;
    pub const G__THE_CHASE_SCRIPT: u32 = 19291;
    pub const G__the_debt_answer: u32 = 19292;
    pub const G__the_inheritance_tax: u32 = 19293;
    pub const G__a_claim_that_asks_for_money_first: u32 = 19294;
    pub const G__CASH_ON_HAND: u32 = 19295;
    pub const G__CASH_REFUSED: u32 = 19296;
    pub const G__no_place_named: u32 = 19297;
    pub const G__cash_or_card: u32 = 19298;
    pub const G_NOT_PAID: u32 = 19299;
    pub const G_A_SUPPLIED_THING: u32 = 19300;
    pub const G_A_SUPPLY_STOPPED: u32 = 19301;
    pub const G__a_bill_and_not_a_person: u32 = 19302;
    pub const G_PAID_AND_CUT_OFF_REPLY: u32 = 19303;
    pub const G__ENERGY_WANTS_THE_VERDICT: u32 = 19304;
    pub const G__ENERGY_VERDICT: u32 = 19305;
    pub const G__ENERGY_EXPLANATION: u32 = 19306;
    pub const G__energy_tariff: u32 = 19307;
    pub const G__NOT_THE_TAX_OFFICES_REFUND: u32 = 19308;
    pub const G__THE_TAX_OFFICE: u32 = 19309;
    pub const G__a_refund_the_tax_office_sent: u32 = 19310;
    pub const G_ENTRIES: u32 = 19311;
    pub const G__CARE_HELP_WORDS: u32 = 19312;
    pub const G__CARE_COSTS_MEANS: u32 = 19313;
    pub const G__CARE_COSTS_HELP: u32 = 19314;
    pub const G__care_costs_answer: u32 = 19315;
    pub const G__scam_steps: u32 = 19316;
    pub const G__prize_answer: u32 = 19317;
    pub const G__ABOUT_THE_WIN: u32 = 19318;
    pub const G__A_RELATIVE_TOLD_ME: u32 = 19319;
    pub const G__A_WIN: u32 = 19320;
    pub const G__A_MEDIUM: u32 = 19321;
    pub const G__A_MESSAGE_THAT_CLAIMS_A_WIN: u32 = 19322;
    pub const G__A_WIN_THEN_A_MESSAGE: u32 = 19323;
    pub const G__ASKS_FOR_SOMETHING_BACK: u32 = 19324;
    pub const G__MONEY_LEFT: u32 = 19325;
    pub const G__A_MESSAGE_THAT_CLAIMS_MONEY: u32 = 19326;
    pub const G__A_WIN_NAMED: u32 = 19327;
    pub const G__MONEY_LEFT_NAMED: u32 = 19328;
    pub const G__NEVER_ENTERED: u32 = 19329;
    pub const G__MONEY_OUT: u32 = 19330;
    pub const G__TAX_ASKED: u32 = 19331;
    pub const G__BANK_DETAILS_ASKED: u32 = 19332;
    pub const G__A_WIN_OR_AN_INHERITANCE: u32 = 19333;
    pub const G__THE_ESTATE_BEING_WOUND_UP: u32 = 19334;
    pub const G__a_prize_and_a_bill: u32 = 19335;
    pub const G__transfer_time: u32 = 19336;
    pub const G__NOT_MEANS_TESTED: u32 = 19337;
    pub const G__ASKS_ABOUT_THE_ASSESSMENT: u32 = 19338;
    pub const G__the_assessment_sentence: u32 = 19339;
}


/// The levels when the line asks what or which or how much, the advice when it asks whether.
pub fn _the_survey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__WHAT_IT_IS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WHICH_OR_HOW_MUCH), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G__THE_SURVEY_ITSELF));
    }
    return Ok(rt::g(n::G__SURVEY_ADVICE));
}
static SIG__the_survey: rt::Sig = rt::Sig { name: "_the_survey", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Keep the pay rows off the allowance question, which wears the same words.
///
/// "how much wine can i take home from france" reaches this row on "take home" and "how", and the
/// answer it wants is the customs table in travel.py, so a line that names a thing to carry or a
/// customs word is not this row's. The same key is a figure to work out in most other lines -
/// "how much more will i take home if i get a rise" is the tax bands' question - so the money
/// words carry this row only when the line is asking what the phrase means, or names a payslip.
pub fn _not_a_customs_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o4 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G__SOMETHING_TO_CARRY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\bpayslips?\\b|\\bpay\\s+slips?\\b|\\bnet\\s+pay\\b */).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHAT_THE_WORD_MEANS), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_customs_line: rt::Sig = rt::Sig { name: "_not_a_customs_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is someone introducing themselves, so the welcome is the reply.
///
/// `hi im jess, im saving for a car` says two things: who they are, and what they are saving
/// for. The plan is a good one and the welcome is the answer ("Hi Jess - good to meet you, and
/// saving for a car sounds like a good one"), so this entry stands aside rather than opening
/// with a lecture on standing orders. It stands aside only for a plan, never for a question in
/// the same line: `hi im jess, how do i save for a car` still gets the saving answer, because
/// that is what was asked. The name comes from the memory owner's own reader, so there is no
/// second one to disagree with it.
pub fn _a_first_meeting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* kind */))?, "question") {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::get(&crate::memory::facts::extract(&[v_text.clone(), V::Bool(false)])?, rt::k(K + 6 /* name */))?)));
}
static SIG__a_first_meeting: rt::Sig = rt::Sig { name: "_a_first_meeting", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks whether splitting a table's bill is rude, and names no home.
pub fn _a_manners_question_not_a_home_split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 7).clone() } })? {
    let v_one = x8;
    l7.push(rt::str(&v_one));
    }
l7 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOME_IN_THE_LINE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_JUDGEMENT_WORD), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_TABLE_WORD), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_manners_question_not_a_home_split: rt::Sig = rt::Sig { name: "_a_manners_question_not_a_home_split", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The salary a line names, in pounds, or None when it names none.
///
/// "30k" and "30 grand" are 30,000 and "£30,000" is thirty thousand; a bare small number is
/// a percentage, an hour's pay or a month, so it is not a salary and the answer falls back to
/// the bands.
pub fn _salary_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_value = V::Undef;
    v_best = V::None;
    'l19: for x18 in rt::iter(&rt::method(&rt::g(n::G__SALARY_NUMBER), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x18;
        v_raw = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?;
        let r20: Result<(), rt::Exc> = 't20: {
            v_value = rt::tr!('t20, rt::b(B::float, &[v_raw.clone()], &[]));
            Ok(())
        };
        if let Err(e20) = r20 {
            if e20.is(&[rt::Kind::ValueError]) {
                continue 'l19;
            } else
            {
            return Err(e20);
            }
        }
        if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
            let mut y21 = v_value.clone();
            let z21 = V::Int(1000);
            y21 = rt::mul(&y21, &z21)?;
            v_value = y21;
        } else {
            if rt::lt(&v_value, &V::Int(3000))? {
                continue 'l19;
            }
        }
        if (rt::ge(&v_value, &V::Int(1000))? && (rt::is_none(&v_best) || rt::gt(&v_value, &v_best)?)) {
            v_best = v_value.clone();
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::b(B::int, &[v_best.clone()], &[])? } else { V::None });
}
static SIG__salary_in: rt::Sig = rt::Sig { name: "_salary_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (income tax, National Insurance) on a salary for one person, England and Wales.
pub fn _income_tax_and_ni(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_income = a[0].clone();
    let mut v_allowance = V::Undef;
    let mut v_taxable = V::Undef;
    let mut v_tax = V::Undef;
    let mut v_left = V::Undef;
    let mut v_width = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_part = V::Undef;
    let mut v_ni = V::Undef;
    v_allowance = rt::g(n::G__PERSONAL_ALLOWANCE);
    if rt::gt(&v_income, &V::Int(100000))? {
        v_allowance = rt::b(B::max, &[V::Float(0.0), rt::sub(&v_allowance, &rt::div(&rt::sub(&v_income, &V::Int(100000))?, &V::Float(2.0))?)?], &[])?;
    }
    v_taxable = rt::b(B::max, &[V::Float(0.0), rt::sub(&v_income, &v_allowance)?], &[])?;
    let p22_0 = V::Float(0.0);
    let p22_1 = v_taxable.clone();
    v_tax = p22_0;
    v_left = p22_1;
    'l24: for x23 in rt::iter(&rt::g(n::G__TAX_BANDS))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_width = u25[0].clone();
        v_rate = u25[1].clone();
        v_part = rt::b(B::min, &[v_left.clone(), v_width.clone()], &[])?;
        let z26 = rt::mul(&v_part, &v_rate)?;
        rt::iadd(&mut v_tax, &z26)?;
        let z27 = v_part.clone();
        rt::isub(&mut v_left, &z27)?;
        if rt::le(&v_left, &V::Int(0))? {
            break 'l24;
        }
    }
    if rt::gt(&v_left, &V::Int(0))? {
        let z28 = rt::mul(&v_left, &rt::g(n::G__TAX_TOP))?;
        rt::iadd(&mut v_tax, &z28)?;
    }
    v_ni = V::Float(0.0);
    if rt::gt(&v_income, &rt::g(n::G__PERSONAL_ALLOWANCE))? {
        let z29 = rt::mul(&rt::sub(&rt::b(B::min, &[v_income.clone(), rt::g(n::G__NI_MAIN_TO)], &[])?, &rt::g(n::G__PERSONAL_ALLOWANCE))?, &V::Float(0.08))?;
        rt::iadd(&mut v_ni, &z29)?;
    }
    if rt::gt(&v_income, &rt::g(n::G__NI_MAIN_TO))? {
        let z30 = rt::mul(&rt::sub(&v_income, &rt::g(n::G__NI_MAIN_TO))?, &V::Float(0.02))?;
        rt::iadd(&mut v_ni, &z30)?;
    }
    return Ok(V::tuple(vec![v_tax.clone(), v_ni.clone()]));
}
static SIG__income_tax_and_ni: rt::Sig = rt::Sig { name: "_income_tax_and_ni", params: &["income"], positional: 1, vararg: false, kwarg: false };

/// The salary an earlier line gave as their own pay, or 0.
///
/// "i earn 32000" then "how much tax do i pay" was answered "Tell me the salary and I'll work out
/// the take-home" - the salary was in the chat, one line up, and the ask was read as a line typed
/// on its own. A question about a figure is the same question whenever it is asked, so the pay
/// the chat already holds answers it; the newest one wins, because that is the one they stand by.
pub fn _a_salary_they_said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_income = V::Undef;
    'l32: for x31 in rt::iter(&rt::b(B::reversed, &[crate::memory::history::the_lines_before(&[v_memory.clone(), V::Int(8)])?], &[])?)? {
        v_line = x31;
        v_low = rt::lower(&v_line)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__MY_PAY), "search", &[v_low.clone()], &[])?) {
            continue 'l32;
        }
        if !{ let mut r33 = false;
        'g33: for x34 in rt::iter(&rt::method(&rt::g(n::G__SALARY_NUMBER), "finditer", &[v_low.clone()], &[])?)? {
        let v_match = x34;
        if rt::truthy(&self::_is_income(&[v_low.clone(), v_match.clone()])?) { r33 = true; break 'g33; }
        }
r33 } {
            continue 'l32;
        }
        v_income = self::_salary_in(&[v_low.clone()])?;
        if rt::truthy(&v_income) {
            return Ok(v_income.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__a_salary_they_said_before: rt::Sig = rt::Sig { name: "_a_salary_they_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What a salary leaves in the bank, band by band.
pub fn _take_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_income = V::Undef;
    let mut v_tax = V::Undef;
    let mut v_ni = V::Undef;
    let mut v_take = V::Undef;
    let mut v_bands = V::Undef;
    v_reading = { let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o38 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o38) { o38 } else { { let o37 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_income = self::_salary_in(&[v_text.clone()])?;
    if !rt::truthy(&v_income) {
        v_income = self::_a_salary_they_said_before(&[v_memory.clone()])?;
    }
    if !rt::truthy(&v_income) {
        return Ok(rt::k(K + 11).clone());
    }
    let w39 = self::_income_tax_and_ni(&[v_income.clone()])?;
    let u39 = rt::unpack(&w39, 2)?;
    v_tax = u39[0].clone();
    v_ni = u39[1].clone();
    v_take = rt::sub(&rt::sub(&v_income, &v_tax)?, &v_ni)?;
    v_bands = if (rt::gt(&v_take, &V::Int(0))? && rt::le(&v_income, &V::Int(50270))?) { rt::k(K + 12).clone() } else { rt::k(K + 13).clone() };
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(rt::k(K + 14), "format", &[v_income.clone(), v_tax.clone(), v_ni.clone(), rt::div(&v_take, &V::Float(12.0))?], &[])?, rt::k(K + 0 /*   */))?, &v_bands)?, rt::k(K + 15 /* , and National Insurance at 8 per cent on pay above £12,570. */))?);
}
static SIG__take_home: rt::Sig = rt::Sig { name: "_take_home", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A week named in the line, in the shapes people name it.
pub fn _a_week_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16).clone(), v_text.clone()], &[])?)));
}
static SIG__a_week_asked: rt::Sig = rt::Sig { name: "_a_week_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A month named in the line, in the shapes people name it.
pub fn _a_month_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17).clone(), v_text.clone()], &[])?)));
}
static SIG__a_month_asked: rt::Sig = rt::Sig { name: "_a_month_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A cost question gets the going rate first; a saving question gets the plan.
///
/// "how much does a week of food cost for one person" was answered with the cheap week of a
/// household that had run short, and "how much should i budget for food" with how to save on a
/// shop: both asked for a number. A day, a week and a month each get their own figure, and the
/// plan is the answer to "how do i spend less", which is a different question.
pub fn _food_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o43) { o43 } else { { let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_PRICE), "search", &[v_text.clone()], &[])?) && rt::truthy(&self::_a_month_asked(&[v_text.clone()])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G__A_THE_HOUSEHOLD), "search", &[v_text.clone()], &[])?) {
            return Ok(rt::k(K + 18).clone());
        }
        return Ok(rt::k(K + 19).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:per|a|each|every)\\s+day\\b|\\bdaily\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 21).clone());
    }
    if (rt::truthy(&self::_a_week_asked(&[v_text.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22 /* \\bhow do i\\b|\\bhow can i\\b|\\bhow to\\b */).clone(), v_text.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G__A_THE_HOUSEHOLD), "search", &[v_text.clone()], &[])?) {
            return Ok(rt::k(K + 23).clone());
        }
        return Ok(rt::k(K + 24).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_PRICE), "search", &[v_text.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G__A_THE_HOUSEHOLD), "search", &[v_text.clone()], &[])?) {
            return Ok(rt::k(K + 23).clone());
        }
        return Ok(rt::k(K + 25).clone());
    }
    return Ok(rt::k(K + 26).clone());
}
static SIG__food_bill: rt::Sig = rt::Sig { name: "_food_bill", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The habit answer has to lead with the thing the person named.
///
/// "How do i stop buying coffee" was opening with a planned takeaway night, which is the same
/// mismatch this entry exists to remove one level up. A coffee or a bought lunch gets the flask
/// first; anything else gets the planned night.
pub fn _habit_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_night = V::Undef;
    let mut v_flask = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_week = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o49 = rt::get(&{ let o51 = v_understood.clone(); if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o49) { o49 } else { { let o46 = rt::get(&{ let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_night = rt::k(K + 27).clone();
    v_flask = rt::k(K + 28).clone();
    v_rule = rt::k(K + 29).clone();
    v_week = rt::k(K + 30 /* A normal week measured first is what makes the total real. */).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31 /* \\bcoffee|\\bcoffees\\b|\\blunch(es)?\\b|\\bbrew\\b|\\bsandwich */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![v_flask.clone(), v_rule.clone(), v_week.clone()])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![v_night.clone(), v_rule.clone(), rt::add(&rt::add(rt::k(K + 32), &rt::lower(&rt::index(&v_week, &V::Int(0))?)?)?, &rt::slice(&v_week, &V::Int(1), &V::None, &V::None)?)?])], &[])?);
}
static SIG__habit_plan: rt::Sig = rt::Sig { name: "_habit_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A "how much can i put in" question gets the cap first; a "what is it" gets the wrapper.
///
/// Both answers are short and lead with the thing that was asked, because the ISA is easy to
/// explain at length and the length buries the one fact the person wanted.
pub fn _isa(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o55) { o55 } else { { let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 33).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 34).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 36).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37 /* \\blifetime isa\\b|\\blisa\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 38).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 39 /* \\bopen\\b|\\bget (?:an|a) isa\\b|\\bhow do i start\\b|\\bset up\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 40 /* \\bshould\\b|\\bworth\\b|\\bbetter\\b|\\bor\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 41).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\b(?:what|whats|how does|explain|mean|explanation)\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\b(?:worth|should|better|or)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 44).clone());
    }
    return Ok(rt::k(K + 45).clone());
}
static SIG__isa: rt::Sig = rt::Sig { name: "_isa", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The money question behind "i spend too much".
///
/// The line names what it is about only sometimes. A takeaway or a coffee has its own row and
/// gets there first; a line that names nothing gets the two things that work on any overspend -
/// see the month once, then a figure decided in advance instead of an evening's willpower.
pub fn _over_spending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o61 = rt::get(&{ let o63 = v_understood.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o61) { o61 } else { { let o58 = rt::get(&{ let o60 = v_understood.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 46).clone(), v_text.clone()], &[])?) {
        return Ok(self::_habit_plan(&[v_memory.clone(), v_understood.clone()])?);
    }
    return Ok(rt::k(K + 47).clone());
}
static SIG__over_spending: rt::Sig = rt::Sig { name: "_over_spending", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Who a late or cancelled journey is claimed from: the mode decides it.
///
/// The rail scheme is Delay Repay, and it is only a rail scheme: the same answer was telling
/// people to claim it from a bus company and a coach operator, where it does not exist. A flight
/// is not this answer either, and the plane words are on this entry's avoid list for it, so the
/// travel answer takes those lines.
pub fn _late_leg(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o67 = rt::get(&{ let o69 = v_understood.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o67) { o67 } else { { let o64 = rt::get(&{ let o66 = v_understood.clone(); if rt::truthy(&o66) { o66 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 49).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 50).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 51).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 52).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 54).clone());
    }
    return Ok(rt::k(K + 55).clone());
}
static SIG__late_leg: rt::Sig = rt::Sig { name: "_late_leg", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What a car costs to run, with the charging figures when the car is electric.
pub fn _car_running_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o70 = rt::get(&{ let o72 = v_understood.clone(); if rt::truthy(&o72) { o72 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } };
    if { let mut r73 = false;
    'g73: for x74 in rt::iter(rt::k(K + 56))? {
    let v_word = x74;
    if rt::contains(&v_text, &v_word)? { r73 = true; break 'g73; }
    }
r73 } {
        return Ok(rt::k(K + 57).clone());
    }
    return Ok(rt::k(K + 58).clone());
}
static SIG__car_running_cost: rt::Sig = rt::Sig { name: "_car_running_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks about paying monthly with no vehicle and no deal in it.
pub fn _a_car_or_a_deal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o78 = rt::get(&{ let o80 = v_understood.clone(); if rt::truthy(&o80) { o80 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o78) { o78 } else { { let o75 = rt::get(&{ let o77 = v_understood.clone(); if rt::truthy(&o77) { o77 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CAR_OR_A_DEAL), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_car_or_a_deal: rt::Sig = rt::Sig { name: "_a_car_or_a_deal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is working out what it can pay, which is a plan and not arrears.
///
/// "my budget is about 250 a week on rent" is somebody choosing a flat; "i cant pay my rent on
/// friday" is somebody in trouble. Both name the rent, and the arrears card had no way to tell
/// them apart, so it answered both. The test is the trouble and not the subject: with one of the
/// trouble words in the line the card answers as before, and without one a figure somebody is
/// working to, or a move they are planning, is enough to stand it aside.
pub fn _a_figure_for_a_plan_is_not_a_debt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l81: Vec<V> = Vec::new();
    for x82 in rt::iter(&{ let o83 = rt::get(&{ let o85 = v_understood.clone(); if rt::truthy(&o85) { o85 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 7).clone() } })? {
    let v_one = x82;
    l81.push(rt::str(&v_one));
    }
l81 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o89 = rt::get(&{ let o91 = v_understood.clone(); if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o89) { o89 } else { { let o86 = rt::get(&{ let o88 = v_understood.clone(); if rt::truthy(&o88) { o88 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PAYMENT_GONE_WRONG), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_FOR_A_PLAN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PLANNING_TO_MOVE), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_figure_for_a_plan_is_not_a_debt: rt::Sig = rt::Sig { name: "_a_figure_for_a_plan_is_not_a_debt", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The other half of the same read: the rent question, when nothing has gone wrong yet.
pub fn _a_plan_and_no_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_a_figure_for_a_plan_is_not_a_debt(&[v_understood.clone()])?)));
}
static SIG__a_plan_and_no_trouble: rt::Sig = rt::Sig { name: "_a_plan_and_no_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Paying into a pension that is not your own is two questions: an adult's, where the relief
/// goes to them, and a child's, which is a junior SIPP.
///
/// "can i pay into my wife's pension" was answered with the half-your-age contribution rule - a
/// confident answer to a different question - and "can i open a pension for my child" got the
/// ordinary SIPP card, which never mentions a child. The money is the same 2,880 pounds a year
/// either way; what changes is whose pot it is and when it can be touched, so the reply leads
/// with whichever of the two the line is about.
pub fn _pension_for_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o92 = rt::get(&{ let o94 = v_understood.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l95: Vec<V> = Vec::new();
        for x96 in rt::iter(&{ let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 7).clone() } })? {
        let v_one = x96;
        l95.push(rt::str(&v_one));
        }
l95 })?)?;
    }
    if { let mut r100 = false;
    'g100: for x101 in rt::iter(&rt::g(n::G__A_CHILDS_POT))? {
    let v_one = x101;
    if rt::contains(&v_text, &v_one)? { r100 = true; break 'g100; }
    }
r100 } {
        return Ok(rt::k(K + 59).clone());
    }
    return Ok(rt::k(K + 60).clone());
}
static SIG__pension_for_someone: rt::Sig = rt::Sig { name: "_pension_for_someone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pension question is one of three: is the money safe, when can I get at it, or should I
/// pay into one at all.
///
/// "can i take my pension early" was reaching the money-advice pointer, which answers nothing,
/// while the workplace answer underneath would have been the wrong subject entirely. The safety
/// questions came first, so they keep their answer word for word.
pub fn _pension(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = { let o103 = v_understood.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o108 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o108) { o108 } else { { let o107 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o107) { o107 } else { rt::join(rt::k(K + 0 /*   */), { let mut l104: Vec<V> = Vec::new();
    for x105 in rt::iter(&{ let o106 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o106) { o106 } else { V::list(vec![]) } })? {
    let v_w = x105;
    l104.push(rt::str(&v_w));
    }
l104 })? } } } }))?;
    if { let mut r109 = false;
    'g109: for x110 in rt::iter(&rt::g(n::G__PENSION_SAFE))? {
    let v_word = x110;
    if rt::contains(&v_text, &v_word)? { r109 = true; break 'g109; }
    }
r109 } {
        return Ok(rt::k(K + 61).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 62).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 63).clone());
    }
    return Ok(rt::k(K + 64).clone());
}
static SIG__pension: rt::Sig = rt::Sig { name: "_pension", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a recent line said the person asking is the one who owes the money.
///
/// "I owe my sister 200 pounds" then "she keeps asking for it back" is a follow-up where the
/// subject is money the asking person owes, so the chase-it-up answer is exactly wrong: the
/// debt has a direction, and the direction survives into the next turn.
pub fn _they_owe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_seen = V::Int(0);
    'l113: for x111 in rt::iter(&rt::b(B::reversed, &[{ let o112 = rt::get(&v_memory, rt::k(K + 65 /* turns */))?; if rt::truthy(&o112) { o112 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x111;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l113;
        }
        v_said = rt::str(&{ let o114 = rt::get(&v_turn, rt::k(K + 66 /* user */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l113;
        }
        let z115 = V::Int(1);
        rt::iadd(&mut v_seen, &z115)?;
        if rt::truthy(&rt::method(&rt::g(n::G__OWING), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::ge(&v_seen, &V::Int(3))? {
            break 'l113;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__they_owe: rt::Sig = rt::Sig { name: "_they_owe", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the figure at `match` is a person's age rather than a sum of money.
pub fn _an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_after = V::Undef;
    v_after = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(12))?, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G__MONEY_AFTER), "match", &[v_after.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__AGE_FRAME), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AGE_AFTER), "match", &[v_after.clone()], &[])?))));
}
static SIG__an_age: rt::Sig = rt::Sig { name: "_an_age", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Every sum the line names, with an age left out: (value, match) pairs.
pub fn _sums_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l118: for x116 in rt::iter(&rt::b(B::re_finditer, &[rt::g(n::G__MONEY), { let o117 = v_text.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)? {
        v_match = x116;
        if rt::truthy(&self::_an_age(&[{ let o119 = v_text.clone(); if rt::truthy(&o119) { o119 } else { rt::k(K + 1 /*  */).clone() } }, v_match.clone()])?) {
            continue 'l118;
        }
        v_value = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
            let mut y120 = v_value.clone();
            let z120 = V::Int(1000);
            y120 = rt::mul(&y120, &z120)?;
            v_value = y120;
        }
        yielded.push(V::tuple(vec![v_value.clone(), v_match.clone()]));
    }
    Ok(rt::generator(yielded))
}
static SIG__sums_in: rt::Sig = rt::Sig { name: "_sums_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The clause the figure sits in, so its direction can be read on its own.
pub fn _clause_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_joiner = V::Undef;
    let mut v_half = V::Undef;
    let mut v_piece = V::Undef;
    v_left = rt::b(B::max, &[rt::generator({ let mut l121: Vec<V> = Vec::new();
    for x122 in rt::iter(rt::k(K + 67))? {
    let v_mark = x122;
    l121.push(rt::method(&v_text, "rfind", &[v_mark.clone(), V::Int(0), v_start.clone()], &[])?);
    }
l121 })], &[])?;
    v_right = V::list({ let mut l123: Vec<V> = Vec::new();
    for x124 in { let mut l125: Vec<V> = Vec::new();
    for x126 in rt::iter(rt::k(K + 67))? {
    let v_mark = x126;
    l125.push(rt::method(&v_text, "find", &[v_mark.clone(), v_end.clone()], &[])?);
    }
l125 }.into_iter() {
    let v_at = x124;
    if !!rt::eq(&v_at, &V::Int(-1)) { continue; }
    l123.push(v_at.clone());
    }
l123 });
    v_clause = rt::lower(&rt::slice(&v_text, &rt::add(&v_left, &V::Int(1))?, &if rt::truthy(&v_right) { rt::b(B::min, &[v_right.clone()], &[])? } else { V::int(rt::len(&v_text)?) }, &V::None)?)?;
    'l128: for x127 in rt::iter(rt::k(K + 68))? {
        v_joiner = x127;
        if rt::contains(&v_clause, &v_joiner)? {
            v_half = rt::method(&v_clause, "split", &[v_joiner.clone()], &[])?;
            'l130: for x129 in rt::iter(&v_half)? {
                v_piece = x129;
                if rt::truthy(&rt::b(B::re_search, &[rt::g(n::G__MONEY), v_piece.clone()], &[])?) {
                    return Ok(v_piece.clone());
                }
            }
        }
    }
    return Ok(v_clause.clone());
}
static SIG__clause_about: rt::Sig = rt::Sig { name: "_clause_about", params: &["text", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// What the line puts aside each month, in pounds: "200 a month", "£50 a week" -> £217.
///
/// Only money going towards something counts. "I pay 800 a month rent and I want to save 5000"
/// is a rent and a goal, and answering "£5,000 at £800 a month is 7 months" was a confident wrong
/// answer to it.
pub fn _per_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(&rt::g(n::G__MONEY), &rt::g(n::G_BETWEEN_THE_SUM_AND_THE_RATE))?, rt::k(K + 69 /* \\s*(?:a|per|each|every)\\s*(month|week|fortnight|year) */))?, v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Int(0));
    }
    v_clause = self::_clause_about(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])?;
    if ({ let mut r131 = false;
    'g131: for x132 in rt::iter(&rt::g(n::G_GOING_OUT))? {
    let v_word = x132;
    if rt::contains(&v_clause, &v_word)? { r131 = true; break 'g131; }
    }
r131 } && !{ let mut r133 = false;
    'g133: for x134 in rt::iter(&rt::g(n::G_GOING_IN))? {
    let v_word = x134;
    if rt::contains(&v_clause, &v_word)? { r133 = true; break 'g133; }
    }
r133 }) {
        return Ok(V::Int(0));
    }
    return Ok(rt::b(B::int, &[rt::b(B::round, &[rt::mul(&self::_said_a_month(&[v_match.clone()])?, &rt::index(&{ let mut d135 = rt::Dict::default();
rt::dict_put(&mut d135, rt::k(K + 70 /* month */).clone(), V::Int(1))?;
rt::dict_put(&mut d135, rt::k(K + 71 /* week */).clone(), rt::div(&V::Int(52), &V::Int(12))?)?;
rt::dict_put(&mut d135, rt::k(K + 72 /* fortnight */).clone(), rt::div(&V::Int(26), &V::Int(12))?)?;
rt::dict_put(&mut d135, rt::k(K + 73 /* year */).clone(), rt::div(&V::Int(1), &V::Int(12))?)?;
V::dict(d135) }, &rt::method(&v_match, "group", &[V::Int(3)], &[])?)?)?], &[])?], &[])?);
}
static SIG__per_month: rt::Sig = rt::Sig { name: "_per_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sum the user named, in pounds, before it is turned into a month.
pub fn _said_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_amount = V::Undef;
    v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
    return Ok(if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { rt::mul(&v_amount, &V::Int(1000))? } else { v_amount.clone() });
}
static SIG__said_a_month: rt::Sig = rt::Sig { name: "_said_a_month", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The biggest sum the line names that is not the rate the line puts aside.
pub fn _target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_monthly = V::Undef;
    let mut v_best = V::Undef;
    let mut v_biggest = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    v_monthly = rt::str(&{ let o136 = self::_per_month(&[v_text.clone()])?; if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } });
    let p137_0 = V::Int(0);
    let p137_1 = V::Int(0);
    v_best = p137_0;
    v_biggest = p137_1;
    'l139: for x138 in rt::iter(&self::_sums_in(&[v_text.clone()])?)? {
        let w140 = x138;
        let u140 = rt::unpack(&w140, 2)?;
        v_amount = u140[0].clone();
        v_match = u140[1].clone();
        if rt::truthy(&self::_rate_words(&[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(24))?, &V::None)?])?) {
            continue 'l139;
        }
        if (!rt::eq(&rt::str(&rt::b(B::int, &[v_amount.clone()], &[])?), &v_monthly) && rt::gt(&v_amount, &v_biggest)?) {
            let p141_0 = v_amount.clone();
            let p141_1 = rt::b(B::int, &[v_amount.clone()], &[])?;
            v_biggest = p141_0;
            v_best = p141_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__target: rt::Sig = rt::Sig { name: "_target", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words after a figure make it a rate: "a month", "spare a week".
pub fn _rate_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::add(&rt::g(n::G_BETWEEN_THE_SUM_AND_THE_RATE), rt::k(K + 74))?, v_after.clone(), V::Int(2)], &[])?)));
}
static SIG__rate_words: rt::Sig = rt::Sig { name: "_rate_words", params: &["after"], positional: 1, vararg: false, kwarg: false };

pub fn _months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_target = a[1].clone();
    return Ok(if rt::truthy(&v_amount) { rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::neg(&v_target)?, &v_amount)?)?], &[])? } else { V::Int(0) });
}
static SIG__months: rt::Sig = rt::Sig { name: "_months", params: &["amount", "target"], positional: 2, vararg: false, kwarg: false };

/// £200 a month, or "£217 a month (£50 a week)" when the line named another unit.
pub fn _a_month_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_amount = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_monthly = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(&rt::g(n::G__MONEY), &rt::g(n::G_BETWEEN_THE_SUM_AND_THE_RATE))?, rt::k(K + 69 /* \\s*(?:a|per|each|every)\\s*(month|week|fortnight|year) */))?, v_text.clone()], &[])?;
    v_monthly = rt::rem(rt::k(K + 75 /* £%s a month */), &rt::b(B::format, &[v_amount.clone(), rt::k(K + 10 /* , */).clone()], &[])?)?;
    if (!rt::truthy(&v_match) || rt::eq_str(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "month")) {
        return Ok(v_monthly.clone());
    }
    v_said = rt::rem(rt::k(K + 76 /* £%s %s */), &V::tuple(vec![rt::b(B::format, &[rt::b(B::int, &[self::_said_a_month(&[v_match.clone()])?], &[])?, rt::k(K + 10 /* , */).clone()], &[])?, rt::method(&{ let mut d142 = rt::Dict::default();
rt::dict_put(&mut d142, rt::k(K + 72 /* fortnight */).clone(), rt::k(K + 77 /* a fortnight */).clone())?;
rt::dict_put(&mut d142, rt::k(K + 73 /* year */).clone(), rt::k(K + 78 /* a year */).clone())?;
V::dict(d142) }, "get", &[rt::method(&v_match, "group", &[V::Int(3)], &[])?, rt::k(K + 79 /* a week */).clone()], &[])?]))?;
    return Ok(rt::rem(rt::k(K + 80 /* %s (%s) */), &V::tuple(vec![v_monthly.clone(), v_said.clone()]))?);
}
static SIG__a_month_in_words: rt::Sig = rt::Sig { name: "_a_month_in_words", params: &["text", "amount"], positional: 2, vararg: false, kwarg: false };

/// A number of months as people say it: 1 month, 18 months, 2 years and 3 months.
pub fn _how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_months = a[0].clone();
    let mut v_years = V::Undef;
    let mut v_rest = V::Undef;
    let w143 = rt::b(B::divmod, &[v_months.clone(), V::Int(12)], &[])?;
    let u143 = rt::unpack(&w143, 2)?;
    v_years = u143[0].clone();
    v_rest = u143[1].clone();
    if rt::le(&v_months, &V::Int(1))? {
        return Ok(rt::k(K + 81 /* a single month at that rate */).clone());
    }
    if rt::lt(&v_months, &V::Int(24))? {
        return Ok(rt::rem(rt::k(K + 82 /* %d months */), &v_months)?);
    }
    if rt::eq(&v_rest, &V::Int(1)) {
        return Ok(rt::rem(rt::k(K + 83 /* %d months, about %d years and a month */), &V::tuple(vec![v_months.clone(), v_years.clone()]))?);
    }
    if rt::truthy(&v_rest) {
        return Ok(rt::rem(rt::k(K + 84 /* %d months, about %d years and %d months */), &V::tuple(vec![v_months.clone(), v_years.clone(), v_rest.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 85 /* %d months, %d years */), &V::tuple(vec![v_months.clone(), v_years.clone()]))?);
}
static SIG__how_long: rt::Sig = rt::Sig { name: "_how_long", params: &["months"], positional: 1, vararg: false, kwarg: false };

/// "Should I take a loan out to pay this off" and "is overpaying worth it" are two questions.
pub fn _pay_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = if rt::isa(&v_understood, &[B::dict]) { { let o145 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o145) { o145 } else { { let o144 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o144) { o144 } else { rt::k(K + 1 /*  */).clone() } } } } } else { rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_CONSOLIDATE), "search", &[{ let o146 = v_line.clone(); if rt::truthy(&o146) { o146 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(rt::k(K + 86).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87 /* \\bmortgages?\\b|\\bremortgag */).clone(), { let o147 = v_line.clone(); if rt::truthy(&o147) { o147 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
        return Ok(rt::k(K + 88).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 89 /* \\bloans?\\b|\\bfinance agreement\\b|\\bcar finance\\b */).clone(), { let o148 = v_line.clone(); if rt::truthy(&o148) { o148 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
        return Ok(rt::k(K + 90).clone());
    }
    return Ok(rt::k(K + 91).clone());
}
static SIG__pay_off: rt::Sig = rt::Sig { name: "_pay_off", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Months to clear a balance at a fixed payment, on a stated APR, by the annuity formula.
pub fn _card_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_balance = a[0].clone();
    let mut v_payment = a[1].clone();
    let mut v_apr = a[2].clone();
    let mut v_rate = V::Undef;
    v_rate = rt::div(&rt::div(&v_apr, &V::Float(100.0))?, &V::Int(12))?;
    if rt::le(&v_payment, &rt::mul(&v_balance, &v_rate)?)? {
        return Ok(V::Int(0));
    }
    return Ok(rt::add(&rt::b(B::int, &[rt::div(&rt::neg(&rt::b(B::math_log, &[rt::sub(&V::Int(1), &rt::div(&rt::mul(&v_rate, &v_balance)?, &v_payment)?)?], &[])?)?, &rt::b(B::math_log, &[rt::add(&V::Int(1), &v_rate)?], &[])?)?], &[])?, &V::Int(1))?);
}
static SIG__card_months: rt::Sig = rt::Sig { name: "_card_months", params: &["balance", "payment", "apr"], positional: 3, vararg: false, kwarg: false };

/// "How long will it take to pay off my card" wants a date, not the minimum-payment talk.
pub fn _card_payoff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_balance = V::Undef;
    let mut v_payment = V::Undef;
    let mut v_months = V::Undef;
    let mut v_floor = V::Undef;
    let mut v_slow = V::Undef;
    let mut v_quick = V::Undef;
    v_text = rt::str(&{ let o152 = rt::get(&{ let o154 = v_understood.clone(); if rt::truthy(&o154) { o154 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o152) { o152 } else { { let o149 = rt::get(&{ let o151 = v_understood.clone(); if rt::truthy(&o151) { o151 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_balance = self::_target(&[v_text.clone()])?;
    v_payment = self::_per_month(&[v_text.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG), "search", &[v_text.clone()], &[])?) && rt::truthy(&v_balance) && rt::truthy(&v_payment)) {
        v_months = self::_card_months(&[v_balance.clone(), v_payment.clone(), V::Float(20.0)])?;
        if rt::truthy(&v_months) {
            return Ok(rt::rem(rt::k(K + 92), &V::tuple(vec![rt::b(B::format, &[v_balance.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_payment.clone(), rt::k(K + 10 /* , */).clone()], &[])?, self::_how_long(&[v_months.clone()])?, rt::b(B::format, &[rt::mul(&v_payment, &v_months)?, rt::k(K + 10 /* , */).clone()], &[])?]))?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG), "search", &[v_text.clone()], &[])?) && rt::truthy(&v_balance)) {
        v_floor = rt::b(B::max, &[V::Int(25), rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_balance, &V::Float(0.025))?], &[])?], &[])?], &[])?;
        let p155_0 = self::_card_months(&[v_balance.clone(), v_floor.clone(), V::Float(20.0)])?;
        let p155_1 = self::_card_months(&[v_balance.clone(), V::Int(100), V::Float(20.0)])?;
        v_slow = p155_0;
        v_quick = p155_1;
        if (rt::truthy(&v_slow) && rt::truthy(&v_quick)) {
            return Ok(rt::rem(rt::k(K + 93), &V::tuple(vec![rt::b(B::format, &[v_balance.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_floor.clone(), rt::k(K + 10 /* , */).clone()], &[])?, self::_how_long(&[v_slow.clone()])?, rt::b(B::format, &[rt::mul(&v_floor, &v_slow)?, rt::k(K + 10 /* , */).clone()], &[])?, self::_how_long(&[v_quick.clone()])?]))?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 94).clone());
    }
    return Ok(rt::k(K + 95).clone());
}
static SIG__card_payoff: rt::Sig = rt::Sig { name: "_card_payoff", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The first sum in the line followed by one of these units: ("a year", "per year").
pub fn _sum_and_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_units = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_amount = V::Undef;
    'l157: for x156 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::g(n::G__MONEY), rt::k(K + 96 /* \\s*([^.;!?]{0,18}) */))?, v_text.clone()], &[])?)? {
        v_match = x156;
        v_tail = rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?)?;
        if { let mut r158 = false;
        'g158: for x159 in rt::iter(&v_units)? {
        let v_unit = x159;
        if rt::contains(&v_tail, &v_unit)? { r158 = true; break 'g158; }
        }
r158 } {
            v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
            return Ok(rt::b(B::int, &[if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { rt::mul(&v_amount, &V::Int(1000))? } else { v_amount.clone() }], &[])?);
        }
    }
    return Ok(V::Int(0));
}
static SIG__sum_and_unit: rt::Sig = rt::Sig { name: "_sum_and_unit", params: &["text", "units"], positional: 2, vararg: false, kwarg: false };

pub fn _sum_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_amount = V::Undef;
    v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
    return Ok(rt::b(B::int, &[if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { rt::mul(&v_amount, &V::Int(1000))? } else { v_amount.clone() }], &[])?);
}
static SIG__sum_amount: rt::Sig = rt::Sig { name: "_sum_amount", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// True when the line gives this sum as pay rather than as the price of anything.
pub fn _is_income(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_clause = V::Undef;
    v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(30))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
    v_after = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(16))?, &V::None)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_INCOME_BEFORE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_INCOME_AFTER), "search", &[v_after.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_INCOME_ON_K), "search", &[v_before.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 97 /* [\\n.;,]|\\band\\b|\\bbut\\b */).clone(), v_before.clone()], &[])?, &V::Int(-1))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_PRICE_NEAR), "search", &[v_clause.clone()], &[])?)));
}
static SIG__is_income: rt::Sig = rt::Sig { name: "_is_income", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// The biggest sum the line gives as pay, or 0.
pub fn _income_target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    v_best = V::Int(0);
    'l161: for x160 in rt::iter(&self::_sums_in(&[v_text.clone()])?)? {
        let w162 = x160;
        let u162 = rt::unpack(&w162, 2)?;
        v_amount = u162[0].clone();
        v_match = u162[1].clone();
        if rt::truthy(&self::_is_income(&[v_text.clone(), v_match.clone()])?) {
            v_best = rt::b(B::max, &[v_best.clone(), v_amount.clone()], &[])?;
        }
    }
    return Ok(v_best.clone());
}
static SIG__income_target: rt::Sig = rt::Sig { name: "_income_target", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The biggest sum the line gives as a price: not a rate, and not pay.
pub fn _price_target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_monthly = V::Undef;
    let mut v_best = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    v_monthly = rt::str(&{ let o163 = self::_per_month(&[v_text.clone()])?; if rt::truthy(&o163) { o163 } else { rt::k(K + 1 /*  */).clone() } });
    v_best = V::Int(0);
    'l165: for x164 in rt::iter(&self::_sums_in(&[v_text.clone()])?)? {
        let w166 = x164;
        let u166 = rt::unpack(&w166, 2)?;
        v_amount = u166[0].clone();
        v_match = u166[1].clone();
        if rt::truthy(&self::_is_income(&[v_text.clone(), v_match.clone()])?) {
            continue 'l165;
        }
        if rt::truthy(&self::_rate_words(&[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(24))?, &V::None)?])?) {
            continue 'l165;
        }
        if (!rt::eq(&rt::str(&v_amount), &v_monthly) && rt::gt(&v_amount, &v_best)?) {
            v_best = v_amount.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__price_target: rt::Sig = rt::Sig { name: "_price_target", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "How big a deposit on a 300,000 house" wants 10% of that price, not of 200,000.
pub fn _house_deposit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_price = V::Undef;
    let mut v_pay = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_text = rt::str(&{ let o170 = rt::get(&{ let o172 = v_understood.clone(); if rt::truthy(&o172) { o172 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o170) { o170 } else { { let o167 = rt::get(&{ let o169 = v_understood.clone(); if rt::truthy(&o169) { o169 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o167) { o167 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_price = self::_price_target(&[v_text.clone()])?;
    if rt::ge(&v_price, &V::Int(20000))? {
        return Ok(rt::rem(rt::k(K + 98), &V::tuple(vec![rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_price.clone()])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[rt::b(B::int, &[rt::mul(&v_price, &V::Float(0.1))?], &[])?])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[rt::b(B::int, &[rt::mul(&v_price, &V::Float(0.05))?], &[])?])?)?]))?);
    }
    if rt::ge(&v_price, &V::Int(1000))? {
        return Ok(V::None);
    }
    v_pay = self::_income_target(&[v_text.clone()])?;
    if rt::truthy(&v_pay) {
        let p173_0 = rt::b(B::int, &[rt::mul(&v_pay, &V::Int(4))?], &[])?;
        let p173_1 = rt::b(B::int, &[rt::mul(&v_pay, &V::Float(4.5))?], &[])?;
        v_low = p173_0;
        v_high = p173_1;
        return Ok(rt::rem(rt::k(K + 100), &V::tuple(vec![rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_pay.clone()])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_low.clone()])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_high.clone()])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[rt::b(B::int, &[rt::mul(&v_low, &V::Float(0.1))?], &[])?])?)?, rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[rt::b(B::int, &[rt::mul(&v_high, &V::Float(0.1))?], &[])?])?)?]))?);
    }
    return Ok(rt::k(K + 101).clone());
}
static SIG__house_deposit: rt::Sig = rt::Sig { name: "_house_deposit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The tax on a price, band by band: each rate applies only to the part inside its band.
pub fn _duty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_bands = a[1].clone();
    let mut v_total = V::Undef;
    let mut v_low = V::Undef;
    let mut v_top = V::Undef;
    let mut v_rate = V::Undef;
    v_total = V::Float(0.0);
    'l175: for x174 in rt::iter(&v_bands)? {
        let w176 = x174;
        let u176 = rt::unpack(&w176, 3)?;
        v_low = u176[0].clone();
        v_top = u176[1].clone();
        v_rate = u176[2].clone();
        if rt::is_none(&v_top) {
            v_top = v_value.clone();
        }
        let z177 = rt::mul(&rt::b(B::max, &[V::Float(0.0), rt::sub(&rt::b(B::min, &[v_value.clone(), v_top.clone()], &[])?, &v_low)?], &[])?, &v_rate)?;
        rt::iadd(&mut v_total, &z177)?;
    }
    return Ok(v_total.clone());
}
static SIG__duty: rt::Sig = rt::Sig { name: "_duty", params: &["value", "bands"], positional: 2, vararg: false, kwarg: false };

/// "2 million" and "1.5m" are prices too, and _target only reads digits.
pub fn _price_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_price = V::Undef;
    let mut v_match = V::Undef;
    let mut v_amount = V::Undef;
    v_price = self::_target(&[v_text.clone()])?;
    'l179: for x178 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 102 /* \\b(\\d+(?:\\.\\d+)?)\\s*(million|m)\\b */).clone(), v_text.clone()], &[])?)? {
        v_match = x178;
        v_amount = rt::b(B::int, &[rt::mul(&rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(1000000))?], &[])?;
        if rt::gt(&v_amount, &v_price)? {
            v_price = v_amount.clone();
        }
    }
    return Ok(v_price.clone());
}
static SIG__price_named: rt::Sig = rt::Sig { name: "_price_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A price in the line is the price: the tax on a 250,000 home is nothing, not a deposit.
///
/// Two reviewers between them found this answer wrong twice over, and both were right. It first
/// used the first-time buyer nil band as the mover nil band, so every mover figure was short;
/// then, once the bands were right, it still answered a line naming Wales' land transaction tax
/// or Scotland's LBTT with England's bill, which is a wrong tax figure said flatly - worse than
/// the shrug it replaced. So: three band tables as data, the nation taken from the line, and
/// every figure in the reply a number this code produced.
pub fn _stamp_duty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_price = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_text = rt::str(&{ let o183 = rt::get(&{ let o185 = v_understood.clone(); if rt::truthy(&o185) { o185 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o183) { o183 } else { { let o180 = rt::get(&{ let o182 = v_understood.clone(); if rt::truthy(&o182) { o182 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o180) { o180 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_price = self::_price_named(&[v_text.clone()])?;
    v_first = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 103).clone(), v_text.clone()], &[])?));
    v_second = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 104).clone(), v_text.clone()], &[])?));
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 105).clone(), v_text.clone()], &[])?) {
        return Ok(self::_scottish_duty(&[v_price.clone(), v_first.clone(), v_second.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 106).clone(), v_text.clone()], &[])?) {
        return Ok(self::_welsh_duty(&[v_price.clone(), v_first.clone(), v_second.clone()])?);
    }
    return Ok(self::_english_duty(&[v_price.clone(), v_first.clone(), v_second.clone()])?);
}
static SIG__stamp_duty: rt::Sig = rt::Sig { name: "_stamp_duty", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A tax figure: "Nothing to pay" rather than "0", and thousands separated.
pub fn _duty_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    return Ok(if rt::le(&v_amount, &V::Int(0))? { rt::k(K + 107 /* Nothing to pay */).clone() } else { rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[rt::b(B::int, &[rt::b(B::round, &[v_amount.clone()], &[])?], &[])?])?)? });
}
static SIG__duty_said: rt::Sig = rt::Sig { name: "_duty_said", params: &["amount"], positional: 1, vararg: false, kwarg: false };

/// SDLT, England and Northern Ireland, from April 2025.
pub fn _english_duty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_price = a[0].clone();
    let mut v_first = a[1].clone();
    let mut v_second = a[2].clone();
    let mut v_first_time = V::Undef;
    let mut v_priced = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_normal = V::Undef;
    let mut v_made = V::Undef;
    v_first_time = { static SIG: rt::Sig = rt::Sig { name: "first_time", params: &["value"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::gt(&v_value, &V::Int(500000))? {
        return Ok(self::_duty(&[v_value.clone(), rt::g(n::G__SDLT)])?);
    }
    return Ok(rt::mul(&rt::b(B::max, &[V::Float(0.0), rt::sub(&v_value, &V::Int(300000))?], &[])?, &V::Float(0.05))?);
}) };
    v_priced = if rt::ge(&v_price, &V::Int(20000))? { rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_price.clone()])?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::ge(&v_price, &V::Int(20000))? && rt::truthy(&v_second)) {
        v_extra = rt::mul(&v_price, &V::Float(0.05))?;
        v_normal = self::_duty(&[v_price.clone(), rt::g(n::G__SDLT)])?;
        if rt::le(&v_normal, &V::Int(0))? {
            v_made = rt::k(K + 108).clone();
        } else {
            v_made = rt::rem(rt::k(K + 109), &V::tuple(vec![self::_duty_said(&[v_normal.clone()])?, self::_duty_said(&[v_extra.clone()])?]))?;
        }
        return Ok(rt::rem(rt::k(K + 110), &V::tuple(vec![self::_duty_said(&[rt::add(&v_normal, &v_extra)?])?, v_priced.clone(), v_made.clone()]))?);
    }
    if (rt::ge(&v_price, &V::Int(20000))? && rt::truthy(&v_first)) {
        if rt::gt(&v_price, &V::Int(500000))? {
            return Ok(rt::rem(rt::k(K + 111), &V::tuple(vec![self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__SDLT)])?])?, v_priced.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 112), &V::tuple(vec![self::_duty_said(&[rt::call(&v_first_time.clone(), &[v_price.clone()], &[])?])?, v_priced.clone(), self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__SDLT)])?])?]))?);
    }
    if rt::ge(&v_price, &V::Int(20000))? {
        return Ok(rt::rem(rt::k(K + 113), &V::tuple(vec![self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__SDLT)])?])?, v_priced.clone(), self::_duty_said(&[rt::add(&self::_duty(&[v_price.clone(), rt::g(n::G__SDLT)])?, &rt::mul(&v_price, &V::Float(0.05))?)?])?]))?);
    }
    if rt::truthy(&v_second) {
        return Ok(rt::k(K + 114).clone());
    }
    return Ok(rt::k(K + 115).clone());
}
static SIG__english_duty: rt::Sig = rt::Sig { name: "_english_duty", params: &["price", "first", "second"], positional: 3, vararg: false, kwarg: false };

/// LBTT, Scotland: nil to 145,000, and the first-time relief lifts that to 175,000.
pub fn _scottish_duty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_price = a[0].clone();
    let mut v_first = a[1].clone();
    let mut v_second = a[2].clone();
    let mut v_first_time = V::Undef;
    let mut v_priced = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_normal = V::Undef;
    let mut v_made = V::Undef;
    v_first_time = { static SIG: rt::Sig = rt::Sig { name: "first_time", params: &["value"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::gt(&v_value, &rt::g(n::G__SLBTT_FIRST_NIL))? {
        return Ok(self::_duty(&[v_value.clone(), rt::g(n::G__LBTT)])?);
    }
    return Ok(V::Float(0.0));
}) };
    v_priced = if rt::ge(&v_price, &V::Int(20000))? { rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_price.clone()])?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::ge(&v_price, &V::Int(20000))? && rt::truthy(&v_second)) {
        v_extra = rt::mul(&v_price, &V::Float(0.08))?;
        v_normal = self::_duty(&[v_price.clone(), rt::g(n::G__LBTT)])?;
        if rt::le(&v_normal, &V::Int(0))? {
            v_made = rt::k(K + 116).clone();
        } else {
            v_made = rt::rem(rt::k(K + 117), &V::tuple(vec![self::_duty_said(&[v_normal.clone()])?, self::_duty_said(&[v_extra.clone()])?]))?;
        }
        return Ok(rt::rem(rt::k(K + 118), &V::tuple(vec![self::_duty_said(&[rt::add(&v_normal, &v_extra)?])?, v_priced.clone(), v_made.clone()]))?);
    }
    if (rt::ge(&v_price, &V::Int(20000))? && rt::truthy(&v_first)) {
        if rt::gt(&v_price, &rt::g(n::G__SLBTT_FIRST_NIL))? {
            return Ok(rt::rem(rt::k(K + 119), &V::tuple(vec![self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__LBTT)])?])?, v_priced.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 120), &v_priced)?);
    }
    if rt::ge(&v_price, &V::Int(20000))? {
        return Ok(rt::rem(rt::k(K + 121), &V::tuple(vec![self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__LBTT)])?])?, v_priced.clone(), self::_duty_said(&[rt::add(&self::_duty(&[v_price.clone(), rt::g(n::G__LBTT)])?, &rt::mul(&v_price, &V::Float(0.08))?)?])?]))?);
    }
    return Ok(rt::k(K + 122).clone());
}
static SIG__scottish_duty: rt::Sig = rt::Sig { name: "_scottish_duty", params: &["price", "first", "second"], positional: 3, vararg: false, kwarg: false };

/// LTT, Wales: nil to 225,000, and no first-time buyer relief at all.
pub fn _welsh_duty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_price = a[0].clone();
    let mut v_first = a[1].clone();
    let mut v_second = a[2].clone();
    let mut v_priced = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_normal = V::Undef;
    let mut v_made = V::Undef;
    v_priced = if rt::ge(&v_price, &V::Int(20000))? { rt::add(rt::k(K + 99 /* £ */), &self::_comma(&[v_price.clone()])?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::ge(&v_price, &V::Int(20000))? && rt::truthy(&v_second)) {
        v_extra = rt::mul(&v_price, &V::Float(0.05))?;
        v_normal = self::_duty(&[v_price.clone(), rt::g(n::G__LTT)])?;
        if rt::le(&v_normal, &V::Int(0))? {
            v_made = rt::k(K + 123).clone();
        } else {
            v_made = rt::rem(rt::k(K + 124 /* %s of it is the LTT bands and %s is the 5%% higher rate */), &V::tuple(vec![self::_duty_said(&[v_normal.clone()])?, self::_duty_said(&[v_extra.clone()])?]))?;
        }
        return Ok(rt::rem(rt::k(K + 125), &V::tuple(vec![self::_duty_said(&[rt::add(&v_normal, &v_extra)?])?, v_priced.clone(), v_made.clone()]))?);
    }
    if rt::ge(&v_price, &V::Int(20000))? {
        return Ok(rt::rem(rt::k(K + 126), &V::tuple(vec![self::_duty_said(&[self::_duty(&[v_price.clone(), rt::g(n::G__LTT)])?])?, v_priced.clone(), self::_duty_said(&[rt::add(&self::_duty(&[v_price.clone(), rt::g(n::G__LTT)])?, &rt::mul(&v_price, &V::Float(0.05))?)?])?]))?);
    }
    if rt::truthy(&v_second) {
        return Ok(rt::k(K + 127).clone());
    }
    return Ok(rt::k(K + 128).clone());
}
static SIG__welsh_duty: rt::Sig = rt::Sig { name: "_welsh_duty", params: &["price", "first", "second"], positional: 3, vararg: false, kwarg: false };

/// "On 32k a year, is 1,500 a month too much" wants the two limits, not what a mortgage is.
pub fn _mortgage_afford(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_income = V::Undef;
    let mut v_payment = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_cap = V::Undef;
    let mut v_loan = V::Undef;
    let mut v_support = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_monthly = V::Undef;
    let mut v_first = V::Undef;
    v_text = rt::str(&{ let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o189) { o189 } else { { let o186 = rt::get(&{ let o188 = v_understood.clone(); if rt::truthy(&o188) { o188 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o186) { o186 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_income = self::_sum_and_unit(&[v_text.clone(), rt::k(K + 129).clone()])?;
    v_payment = self::_sum_and_unit(&[v_text.clone(), rt::k(K + 130).clone()])?;
    if (!rt::truthy(&v_income) && !rt::truthy(&v_payment) && rt::contains(&v_text, rt::k(K + 131 /* afford */))?) {
        return Ok(rt::k(K + 132).clone());
    }
    if (rt::truthy(&v_income) && !rt::truthy(&v_payment)) {
        v_wanted = self::_target(&[v_text.clone()])?;
        if (rt::truthy(&v_wanted) && !rt::eq(&v_wanted, &v_income)) {
            v_cap = rt::b(B::int, &[rt::mul(&v_income, &V::Float(4.5))?], &[])?;
            if rt::gt(&v_wanted, &v_cap)? {
                return Ok(rt::rem(rt::k(K + 133), &V::tuple(vec![rt::b(B::format, &[v_income.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_cap.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_wanted.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?);
            }
            return Ok(rt::rem(rt::k(K + 134), &V::tuple(vec![rt::b(B::format, &[v_income.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_wanted.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_cap.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?);
        }
        return Ok(rt::k(K + 135).clone());
    }
    if (rt::truthy(&v_payment) && !rt::truthy(&v_income)) {
        v_loan = rt::b(B::int, &[rt::div(&rt::mul(&v_payment, &rt::sub(&V::Int(1), &rt::pow(&rt::add(&V::Int(1), &rt::div(&V::Float(0.05), &V::Int(12))?)?, &V::Int(-300))?)?)?, &rt::div(&V::Float(0.05), &V::Int(12))?)?], &[])?;
        return Ok(rt::rem(rt::k(K + 136), &V::tuple(vec![rt::b(B::format, &[v_payment.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_loan.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_payment.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[rt::mul(&v_payment, &V::Int(3))?, rt::k(K + 10 /* , */).clone()], &[])?]))?);
    }
    if (!rt::truthy(&v_income) || !rt::truthy(&v_payment)) {
        return Ok(V::None);
    }
    v_cap = rt::b(B::int, &[rt::mul(&v_income, &V::Float(4.5))?], &[])?;
    v_support = rt::b(B::int, &[rt::div(&rt::mul(&v_payment, &rt::sub(&V::Int(1), &rt::pow(&rt::add(&V::Int(1), &rt::div(&V::Float(0.05), &V::Int(12))?)?, &V::Int(-360))?)?)?, &rt::div(&V::Float(0.05), &V::Int(12))?)?], &[])?;
    v_limit = rt::b(B::min, &[v_cap.clone(), v_support.clone()], &[])?;
    v_monthly = rt::b(B::int, &[rt::div(&rt::mul(&v_limit, &rt::div(&V::Float(0.045), &V::Int(12))?)?, &rt::sub(&V::Int(1), &rt::pow(&rt::add(&V::Int(1), &rt::div(&V::Float(0.045), &V::Int(12))?)?, &V::Int(-360))?)?)?], &[])?;
    if rt::lt(&v_support, &v_cap)? {
        v_first = rt::rem(rt::k(K + 137), &V::tuple(vec![rt::b(B::format, &[v_payment.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_support.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_income.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_cap.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?;
    } else {
        v_first = rt::rem(rt::k(K + 138), &V::tuple(vec![rt::b(B::format, &[v_income.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_cap.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_payment.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_support.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?;
    }
    return Ok(rt::add(&v_first, &rt::rem(rt::k(K + 139), &V::tuple(vec![rt::b(B::format, &[v_limit.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[v_monthly.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?)?);
}
static SIG__mortgage_afford: rt::Sig = rt::Sig { name: "_mortgage_afford", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The two ways to save a sum below the smallest rate on the list, in months.
pub fn _small_goal_rates(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_months = V::Undef;
    let mut v_rate = V::Undef;
    v_found = V::list(vec![]);
    'l193: for x192 in rt::iter(&rt::g(n::G_SMALL_GOAL_MONTHS))? {
        v_months = x192;
        v_rate = rt::div(&v_named, &v_months)?;
        if (!rt::eq(&v_rate, &rt::b(B::int, &[v_rate.clone()], &[])?) || rt::lt(&v_rate, &rt::g(n::G_SMALLEST_GOAL))?) {
            continue 'l193;
        }
        if (rt::gt(&v_months, &V::Int(1))? && rt::truthy(&rt::rem(&rt::b(B::int, &[v_rate.clone()], &[])?, &V::Int(5))?)) {
            continue 'l193;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::b(B::int, &[v_rate.clone()], &[])?, v_months.clone()])], &[])?;
    }
    return Ok(rt::slice(&v_found, &V::None, &V::Int(2), &V::None)?);
}
static SIG__small_goal_rates: rt::Sig = rt::Sig { name: "_small_goal_rates", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// The sums each month this chat has already shown, read from the answers it gave.
pub fn _rates_already_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_given = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_rate = V::Undef;
    v_given = rt::b(B::set, &[], &[])?;
    'l198: for x194 in rt::iter(&{ let o195 = rt::get(&{ let o197 = v_memory.clone(); if rt::truthy(&o197) { o197 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 140 /* entry_answers */))?; if rt::truthy(&o195) { o195 } else { rt::k(K + 7).clone() } })? {
        v_record = x194;
        v_text = rt::str(&{ let o199 = rt::get(&v_record, rt::k(K + 9 /* text */))?; if rt::truthy(&o199) { o199 } else { rt::k(K + 1 /*  */).clone() } });
        'l201: for x200 in rt::iter(&rt::g(n::G_RATES_PEOPLE_SAVE_AT))? {
            v_rate = x200;
            if rt::contains(&v_text, &rt::rem(rt::k(K + 75 /* £%s a month */), &rt::b(B::format, &[v_rate.clone(), rt::k(K + 10 /* , */).clone()], &[])?)?)? {
                let _ = rt::method(&v_given, "add", &[v_rate.clone()], &[])?;
            }
        }
    }
    return Ok(v_given.clone());
}
static SIG__rates_already_given: rt::Sig = rt::Sig { name: "_rates_already_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (what is put by, how many, unit) for "50 a week for a year", or None.
///
/// Only a rate going towards savings counts, so "i pay 800 rent a month for a year" is not this
/// sum. The answer is the arithmetic the person asked for, and the working behind it.
pub fn _rate_for_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_rate = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_length = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    v_rate = rt::b(B::re_search, &[rt::add(&rt::g(n::G__MONEY), rt::k(K + 69 /* \\s*(?:a|per|each|every)\\s*(month|week|fortnight|year) */))?, v_text.clone()], &[])?;
    if !rt::truthy(&v_rate) {
        return Ok(V::None);
    }
    v_clause = self::_clause_about(&[v_text.clone(), rt::method(&v_rate, "start", &[], &[])?, rt::method(&v_rate, "end", &[], &[])?])?;
    if ({ let mut r202 = false;
    'g202: for x203 in rt::iter(&rt::g(n::G_GOING_OUT))? {
    let v_word = x203;
    if rt::contains(&v_clause, &v_word)? { r202 = true; break 'g202; }
    }
r202 } && !{ let mut r204 = false;
    'g204: for x205 in rt::iter(&rt::g(n::G_GOING_IN))? {
    let v_word = x205;
    if rt::contains(&v_clause, &v_word)? { r204 = true; break 'g204; }
    }
r204 }) {
        return Ok(V::None);
    }
    v_length = rt::method(&rt::g(n::G__DURATION), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_length) {
        return Ok(V::None);
    }
    v_count = rt::get(&rt::g(n::G__DURATION_WORDS), &rt::lower(&rt::method(&v_length, "group", &[V::Int(1)], &[])?)?)?;
    if rt::is_none(&v_count) {
        v_count = rt::b(B::int, &[rt::b(B::float, &[rt::method(&v_length, "group", &[V::Int(1)], &[])?], &[])?], &[])?;
    }
    v_unit = rt::method(&rt::lower(&rt::method(&v_length, "group", &[V::Int(2)], &[])?)?, "rstrip", &[rt::k(K + 141 /* s */).clone()], &[])?;
    if (rt::le(&v_count, &V::Int(0))? || rt::gt(&v_count, &V::Int(60))?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![self::_said_a_month(&[v_rate.clone()])?, rt::method(&v_rate, "group", &[V::Int(3)], &[])?, v_count.clone(), v_unit.clone()]));
}
static SIG__rate_for_a_time: rt::Sig = rt::Sig { name: "_rate_for_a_time", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The total a named rate reaches in a named time, or None when the line names no both.
pub fn _rate_over_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_rate_unit = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_total = V::Undef;
    let mut v_said = V::Undef;
    let mut v_length = V::Undef;
    let mut v_working = V::Undef;
    v_text = rt::str(&{ let o209 = rt::get(&{ let o211 = v_understood.clone(); if rt::truthy(&o211) { o211 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o209) { o209 } else { { let o206 = rt::get(&{ let o208 = v_understood.clone(); if rt::truthy(&o208) { o208 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_found = self::_rate_for_a_time(&[v_text.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w212 = v_found.clone();
    let u212 = rt::unpack(&w212, 4)?;
    v_amount = u212[0].clone();
    v_rate_unit = u212[1].clone();
    v_count = u212[2].clone();
    v_unit = u212[3].clone();
    v_total = rt::div(&rt::mul(&rt::mul(&v_amount, &rt::index(&rt::g(n::G__IN_A_YEAR), &v_rate_unit)?)?, &v_count)?, &rt::index(&rt::g(n::G__IN_A_YEAR), &v_unit)?)?;
    if rt::lt(&v_total, &v_amount)? {
        return Ok(V::None);
    }
    v_total = rt::b(B::int, &[rt::b(B::round, &[v_total.clone()], &[])?], &[])?;
    v_said = rt::index(&{ let mut d213 = rt::Dict::default();
rt::dict_put(&mut d213, rt::k(K + 71 /* week */).clone(), rt::k(K + 79 /* a week */).clone())?;
rt::dict_put(&mut d213, rt::k(K + 72 /* fortnight */).clone(), rt::k(K + 77 /* a fortnight */).clone())?;
rt::dict_put(&mut d213, rt::k(K + 70 /* month */).clone(), rt::k(K + 142 /* a month */).clone())?;
rt::dict_put(&mut d213, rt::k(K + 73 /* year */).clone(), rt::k(K + 78 /* a year */).clone())?;
V::dict(d213) }, &v_rate_unit)?;
    v_length = self::length_in_words(&[v_count.clone(), v_unit.clone()])?;
    v_working = self::_working_out(&[v_amount.clone(), v_rate_unit.clone(), v_count.clone(), v_unit.clone(), v_total.clone()])?;
    return Ok(rt::rem(rt::k(K + 143), &V::tuple(vec![rt::b(B::format, &[rt::b(B::int, &[v_amount.clone()], &[])?, rt::k(K + 10 /* , */).clone()], &[])?, v_said.clone(), v_length.clone(), rt::b(B::format, &[v_total.clone(), rt::k(K + 10 /* , */).clone()], &[])?, if rt::truthy(&v_working) { rt::add(rt::k(K + 0 /*   */), &v_working)? } else { rt::k(K + 1 /*  */).clone() }]))?);
}
static SIG__rate_over_time: rt::Sig = rt::Sig { name: "_rate_over_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn length_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_unit = a[1].clone();
    if rt::eq(&v_count, &V::Int(1)) {
        return Ok(rt::add(rt::k(K + 144 /* a  */), &v_unit)?);
    }
    return Ok(rt::rem(rt::k(K + 145 /* %d %ss */), &V::tuple(vec![v_count.clone(), v_unit.clone()]))?);
}
static SIG_length_in_words: rt::Sig = rt::Sig { name: "length_in_words", params: &["count", "unit"], positional: 2, vararg: false, kwarg: false };

/// The multiplication said plainly, in the unit the person used, when it is not the same.
pub fn _working_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_rate_unit = a[1].clone();
    let mut v_count = a[2].clone();
    let mut v_unit = a[3].clone();
    let mut v_total = a[4].clone();
    let mut v_in_rate_unit = V::Undef;
    v_in_rate_unit = if rt::truthy(&v_amount) { rt::div(&v_total, &v_amount)? } else { V::Int(0) };
    if (rt::lt(&rt::b(B::abs, &[rt::sub(&v_in_rate_unit, &rt::b(B::round, &[v_in_rate_unit.clone()], &[])?)?], &[])?, &V::Float(0.01))? && !rt::eq(&rt::b(B::int, &[rt::b(B::round, &[v_in_rate_unit.clone()], &[])?], &[])?, &v_count)) {
        return Ok(rt::rem(rt::k(K + 146 /* That is %d %ss at £%s each. */), &V::tuple(vec![rt::b(B::int, &[rt::b(B::round, &[v_in_rate_unit.clone()], &[])?], &[])?, v_rate_unit.clone(), rt::b(B::format, &[rt::b(B::int, &[v_amount.clone()], &[])?, rt::k(K + 10 /* , */).clone()], &[])?]))?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__working_out: rt::Sig = rt::Sig { name: "_working_out", params: &["amount", "rate_unit", "count", "unit", "total"], positional: 5, vararg: false, kwarg: false };

/// How long a goal takes at what the line puts aside: the sum people actually want.
pub fn _time_to_save(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_over_time = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_target = V::Undef;
    let mut v_named = V::Undef;
    let mut v_skip = V::Undef;
    let mut v_rates = V::Undef;
    let mut v_small = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_value = V::Undef;
    let mut v_months = V::Undef;
    let mut v_after = V::Undef;
    v_over_time = self::_rate_over_time(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_over_time) {
        return Ok(v_over_time.clone());
    }
    v_text = rt::str(&{ let o214 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o214) { o214 } else { rt::k(K + 1 /*  */).clone() } });
    v_said = rt::str(&{ let o215 = rt::get(&{ let o217 = v_understood.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 1 /*  */).clone() } });
    let p218_0 = self::_per_month(&[v_text.clone()])?;
    let p218_1 = self::_target(&[v_text.clone()])?;
    v_amount = p218_0;
    v_target = p218_1;
    if (!rt::truthy(&v_amount) || rt::le(&v_amount, &V::Int(0))?) {
        v_named = if (rt::truthy(&v_target) && rt::truthy(&self::_target(&[v_said.clone()])?)) { v_target.clone() } else { V::Int(0) };
        if (!rt::truthy(&v_named) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH), "search", &[rt::lower(&v_text)?], &[])?)) {
            v_named = self::_goal_from_user(&[v_memory.clone(), V::Int(0)])?;
        }
        if rt::gt(&v_named, &V::Int(0))? {
            v_skip = if rt::truthy(&self::_target(&[v_said.clone()])?) { rt::b(B::set, &[], &[])? } else { self::_rates_already_given(&[v_memory.clone()])? };
            v_rates = rt::slice(&V::list({ let mut l219: Vec<V> = Vec::new();
            for x220 in rt::iter(&rt::g(n::G_RATES_PEOPLE_SAVE_AT))? {
            let v_rate = x220;
            if !(rt::lt(&v_rate, &v_named)? && !rt::contains(&v_skip, &v_rate)?) { continue; }
            l219.push(v_rate.clone());
            }
l219 }), &V::None, &V::Int(3), &V::None)?;
            if (!rt::truthy(&v_rates) && rt::lt(&rt::g(n::G_SMALLEST_GOAL), &v_named)? && !rt::truthy(&v_skip)) {
                v_small = self::_small_goal_rates(&[v_named.clone()])?;
                if rt::truthy(&v_small) {
                    v_parts = V::list({ let mut l221: Vec<V> = Vec::new();
                    for x222 in rt::iter(&v_small)? {
                    let u223 = rt::unpack(&x222, 2)?;
                    let v_rate = u223[0].clone();
                    let v_months = u223[1].clone();
                    l221.push(rt::rem(rt::k(K + 147 /* %s at £%s a month */), &V::tuple(vec![rt::method(&rt::g(n::G_MONTHS_IN_WORDS), "get", &[v_months.clone(), rt::rem(rt::k(K + 82 /* %d months */), &v_months)?], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 10 /* , */).clone()], &[])?]))?);
                    }
l221 });
                    return Ok(rt::rem(rt::k(K + 148), &V::tuple(vec![rt::b(B::format, &[v_named.clone(), rt::k(K + 10 /* , */).clone()], &[])?, if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::method(rt::k(K + 149 /*  or  */), "join", &[v_parts.clone()], &[])? } else { rt::index(&v_parts, &V::Int(0))? }]))?);
                }
            }
            if rt::truthy(&v_rates) {
                v_parts = V::list({ let mut l224: Vec<V> = Vec::new();
                for x225 in rt::iter(&v_rates)? {
                let v_rate = x225;
                l224.push(rt::rem(rt::k(K + 150 /* £%s a month is %s */), &V::tuple(vec![rt::b(B::format, &[v_rate.clone(), rt::k(K + 10 /* , */).clone()], &[])?, self::_how_long(&[self::_months(&[v_rate.clone(), v_named.clone()])?])?]))?);
                }
l224 });
                return Ok(rt::rem(rt::k(K + 148), &V::tuple(vec![rt::b(B::format, &[v_named.clone(), rt::k(K + 10 /* , */).clone()], &[])?, rt::method(rt::k(K + 151 /* ,  */), "join", &[v_parts.clone()], &[])?]))?);
            }
        }
        return Ok(V::None);
    }
    if !rt::truthy(&v_target) {
        'l228: for x226 in rt::iter(&{ let o227 = rt::get(&v_understood, rt::k(K + 152 /* numbers */))?; if rt::truthy(&o227) { o227 } else { rt::k(K + 7).clone() } })? {
            v_value = x226;
            if (rt::isa(&rt::get(&v_value, rt::k(K + 153 /* value */))?, &[B::int, B::float]) && rt::gt(&rt::index(&v_value, rt::k(K + 153 /* value */))?, &v_amount)?) {
                v_target = rt::b(B::int, &[rt::index(&v_value, rt::k(K + 153 /* value */))?], &[])?;
                break 'l228;
            }
        }
    }
    if (!rt::truthy(&v_target) || rt::le(&v_target, &V::Int(0))?) {
        v_target = self::_goal_from_user(&[v_memory.clone(), v_amount.clone()])?;
    }
    if (!rt::truthy(&v_target) || rt::le(&v_target, &V::Int(0))?) {
        v_target = self::_goal_already_named(&[v_memory.clone()])?;
    }
    if (!rt::truthy(&v_target) || rt::le(&v_target, &V::Int(0))?) {
        return Ok(rt::rem(rt::k(K + 154), &V::tuple(vec![self::_a_month_in_words(&[v_text.clone(), v_amount.clone()])?, rt::b(B::format, &[rt::mul(&v_amount, &V::Int(12))?, rt::k(K + 10 /* , */).clone()], &[])?, rt::b(B::format, &[rt::mul(&v_amount, &V::Int(60))?, rt::k(K + 10 /* , */).clone()], &[])?]))?);
    }
    v_months = self::_months(&[v_amount.clone(), v_target.clone()])?;
    v_after = self::_how_long(&[v_months.clone()])?;
    return Ok(rt::rem(rt::k(K + 155), &V::tuple(vec![rt::b(B::format, &[v_target.clone(), rt::k(K + 10 /* , */).clone()], &[])?, self::_a_month_in_words(&[v_text.clone(), v_amount.clone()])?, v_after.clone()]))?);
}
static SIG__time_to_save: rt::Sig = rt::Sig { name: "_time_to_save", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The biggest sum the person themselves named lately, if it is a goal rather than a rate.
///
/// "I'm trying to save 3000 for a trip" then "I'm putting away 200 a month so far" is about the
/// 3000. Reading the sum out of the bot's own answer instead would take the £600 in its example
/// ("£600 by June is about £75 a month") as the goal and answer a question nobody asked.
///
/// A rate is not a goal either, and the words after the figure are what says which it is: "i want
/// to save 200 a month" names no goal at all, only a rate. Read as a goal it turned the next
/// line, "actually make it 100", into "£200 at £100 a month is 2 months" - the arithmetic for a
/// pot of £200 that nobody had named, made out of the rate they were trying to change.
pub fn _goal_from_user(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_amount = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_value = V::Undef;
    let mut v_match = V::Undef;
    v_seen = V::Int(0);
    'l233: for x229 in rt::iter(&rt::b(B::reversed, &[{ let o230 = rt::get(&{ let o232 = v_memory.clone(); if rt::truthy(&o232) { o232 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* turns */))?; if rt::truthy(&o230) { o230 } else { rt::k(K + 7).clone() } }], &[])?)? {
        v_turn = x229;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l233;
        }
        v_said = rt::str(&{ let o234 = rt::get(&v_turn, rt::k(K + 66 /* user */))?; if rt::truthy(&o234) { o234 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l233;
        }
        let z235 = V::Int(1);
        rt::iadd(&mut v_seen, &z235)?;
        v_best = V::Int(0);
        'l237: for x236 in rt::iter(&self::_sums_in(&[v_said.clone()])?)? {
            let w238 = x236;
            let u238 = rt::unpack(&w238, 2)?;
            v_value = u238[0].clone();
            v_match = u238[1].clone();
            if rt::truthy(&self::_rate_words(&[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(24))?, &V::None)?])?) {
                continue 'l237;
            }
            if (rt::gt(&v_value, &v_amount)? && rt::gt(&v_value, &v_best)?) {
                v_best = rt::b(B::int, &[v_value.clone()], &[])?;
            }
        }
        if rt::truthy(&v_best) {
            return Ok(v_best.clone());
        }
        if rt::ge(&v_seen, &V::Int(4))? {
            break 'l233;
        }
    }
    return Ok(V::Int(0));
}
static SIG__goal_from_user: rt::Sig = rt::Sig { name: "_goal_from_user", params: &["memory", "amount"], positional: 2, vararg: false, kwarg: false };

/// The month the person named lately as a deadline: "I want 500 saved by December".
pub fn _named_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    v_seen = V::Int(0);
    'l243: for x239 in rt::iter(&rt::b(B::reversed, &[{ let o240 = rt::get(&{ let o242 = v_memory.clone(); if rt::truthy(&o242) { o242 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* turns */))?; if rt::truthy(&o240) { o240 } else { rt::k(K + 7).clone() } }], &[])?)? {
        v_turn = x239;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l243;
        }
        v_said = rt::lower(&rt::str(&{ let o244 = rt::get(&v_turn, rt::k(K + 66 /* user */))?; if rt::truthy(&o244) { o244 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if !rt::truthy(&v_said) {
            continue 'l243;
        }
        let z245 = V::Int(1);
        rt::iadd(&mut v_seen, &z245)?;
        v_found = self::_month_in(&[v_said.clone()])?;
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
        if rt::ge(&v_seen, &V::Int(4))? {
            break 'l243;
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__named_month: rt::Sig = rt::Sig { name: "_named_month", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The deadline month this line names, or Christmas when it says Christmas.
pub fn _month_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o246 = v_text.clone(); if rt::truthy(&o246) { o246 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    'l248: for x247 in rt::iter(&rt::g(n::G__MONTHS))? {
        v_name = x247;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 156 /* \\b%s\\b */), &v_name)?, v_low.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    if (rt::contains(&v_low, rt::k(K + 157 /* christmas */))? || rt::contains(&v_low, rt::k(K + 158 /* xmas */))?) {
        return Ok(rt::k(K + 159 /* december */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__month_in: rt::Sig = rt::Sig { name: "_month_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A goal named in the line gets its own arithmetic, not an example with someone else's sum.
pub fn _save_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_worked = V::Undef;
    v_text = rt::str(&{ let o252 = rt::get(&{ let o254 = v_understood.clone(); if rt::truthy(&o254) { o254 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o252) { o252 } else { { let o249 = rt::get(&{ let o251 = v_understood.clone(); if rt::truthy(&o251) { o251 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&self::_a_first_meeting(&[v_text.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_target(&[v_text.clone()])?) || rt::truthy(&self::_per_month(&[v_text.clone()])?) || rt::truthy(&self::_goal_from_user(&[v_memory.clone(), V::Int(0)])?) || rt::truthy(&self::_goal_already_named(&[v_memory.clone()])?)) {
        v_worked = self::_time_to_save(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_worked) {
            return Ok(v_worked.clone());
        }
    }
    return Ok(rt::k(K + 160).clone());
}
static SIG__save_goal: rt::Sig = rt::Sig { name: "_save_goal", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How much to set aside each week for a target that was already named.
pub fn _put_by(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_over_time = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_month = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_today = V::Undef;
    let mut v_month_no = V::Undef;
    let mut v_year = V::Undef;
    let mut v_a_week = V::Undef;
    let mut v_worked = V::Undef;
    v_text = rt::str(&{ let o258 = rt::get(&{ let o260 = v_understood.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o258) { o258 } else { { let o255 = rt::get(&{ let o257 = v_understood.clone(); if rt::truthy(&o257) { o257 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o255) { o255 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_over_time = self::_rate_over_time(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_over_time) {
        return Ok(v_over_time.clone());
    }
    v_goal = { let o262 = self::_target(&[v_text.clone()])?; if rt::truthy(&o262) { o262 } else { { let o261 = self::_goal_from_user(&[v_memory.clone(), V::Int(0)])?; if rt::truthy(&o261) { o261 } else { self::_goal_already_named(&[v_memory.clone()])? } } } };
    v_month = { let o263 = self::_month_in(&[v_text.clone()])?; if rt::truthy(&o263) { o263 } else { self::_named_month(&[v_memory.clone()])? } };
    v_weeks = V::Int(0);
    if rt::truthy(&v_month) {
        v_today = rt::b(B::datetime_today, &[], &[])?;
        v_month_no = rt::add(&rt::method(&rt::g(n::G__MONTHS), "index", &[v_month.clone()], &[])?, &V::Int(1))?;
        v_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::le(&v_month_no, &rt::getattr(&v_today, "month")?)? { V::Int(1) } else { V::Int(0) })?;
        v_weeks = rt::neg(&rt::floor_div(&rt::neg(&rt::getattr(&rt::sub(&rt::b(B::datetime_date, &[v_year.clone(), v_month_no.clone(), V::Int(1)], &[])?, &v_today)?, "days")?)?, &V::Int(7))?)?;
    }
    if (rt::truthy(&v_goal) && rt::ge(&v_weeks, &V::Int(2))?) {
        v_a_week = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_weeks)?)?;
        return Ok(rt::rem(rt::k(K + 161), &V::tuple(vec![self::_comma(&[v_goal.clone()])?, rt::method(&v_month, "capitalize", &[], &[])?, self::_comma(&[v_a_week.clone()])?, self::_comma(&[v_weeks.clone()])?]))?);
    }
    if rt::truthy(&v_goal) {
        v_worked = self::_time_to_save(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_worked) {
            return Ok(v_worked.clone());
        }
    }
    if (rt::truthy(&self::_target(&[v_text.clone()])?) || rt::truthy(&self::_goal_from_user(&[v_memory.clone(), V::Int(0)])?) || rt::truthy(&self::_goal_already_named(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__MONEY_SUBJECT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(self::_share_of_pay(&[v_text.clone()])?);
}
static SIG__put_by: rt::Sig = rt::Sig { name: "_put_by", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "How much should i put by each week" names no total, so the answer is the share.
///
/// The line asks for a number and the honest number is the one people are told to aim at: a
/// tenth to a fifth of what comes in. Asking for the total first was the old reply, and it
/// answers a question nobody asked - they want to know where to start.
pub fn _share_of_pay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_a_week = V::Undef;
    v_a_week = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 162 /* \\b(?:a|per|each|every)\\s*week\\b|\\bweekly\\b */).clone(), v_text.clone()], &[])?));
    if rt::truthy(&v_a_week) {
        return Ok(rt::k(K + 163).clone());
    }
    return Ok(rt::k(K + 164).clone());
}
static SIG__share_of_pay: rt::Sig = rt::Sig { name: "_share_of_pay", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::str(&v_word))?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G__NUMBER_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?);
}
static SIG__number: rt::Sig = rt::Sig { name: "_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// £3.50 rather than £3.5, and £4 rather than £4.00.
pub fn _pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    return Ok(if !rt::eq(&rt::b(B::round, &[v_amount.clone(), V::Int(2)], &[])?, &rt::b(B::int, &[v_amount.clone()], &[])?) { rt::rem(rt::k(K + 165 /* £%.2f */), &v_amount)? } else { rt::rem(rt::k(K + 166 /* £%d */), &v_amount)? });
}
static SIG__pounds: rt::Sig = rt::Sig { name: "_pounds", params: &["amount"], positional: 1, vararg: false, kwarg: false };

pub fn _a_month_and_no_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::index(&v_understood, rt::k(K + 2 /* clean */))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_MONTH_NAMED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SUM_NAMED), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_THING_TO_COVER), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_month_and_no_sum: rt::Sig = rt::Sig { name: "_a_month_and_no_sum", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _a_gift_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o267 = rt::get(&{ let o269 = v_understood.clone(); if rt::truthy(&o269) { o269 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o267) { o267 } else { { let o264 = rt::get(&{ let o266 = v_understood.clone(); if rt::truthy(&o266) { o266 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BIRTHDAY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_CHILD), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_THIN_WEEK), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G__A_BIRTHDAY_WITH_LITTLE));
    }
    return Ok(rt::g(n::G__GIFT_BUDGET));
}
static SIG__a_gift_budget: rt::Sig = rt::Sig { name: "_a_gift_budget", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about the proof of purchase, which another row answers.
pub fn _a_receipt_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::rem(rt::k(K + 167 /* %s %s */), &V::tuple(vec![{ let o270 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o270) { o270 } else { rt::k(K + 1 /*  */).clone() } }, { let o271 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o271) { o271 } else { rt::k(K + 1 /*  */).clone() } }]))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_RECEIPT_QUESTION), "search", &[rt::lower(&v_said)?], &[])?)));
}
static SIG__a_receipt_question: rt::Sig = rt::Sig { name: "_a_receipt_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How many people the line says are eating, or 0 when it says nobody.
pub fn _a_headcount_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    v_found = rt::method(&rt::g(n::G__A_HEADCOUNT), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Int(0));
    }
    v_said = 'n272: {     for x273 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_group = x273;
    if !rt::truthy(&v_group) { continue; }
    break 'n272 v_group.clone();
    }
rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_said.clone()], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G__HEAD_WORDS), "get", &[v_said.clone(), V::Int(0)], &[])?);
}
static SIG__a_headcount_in: rt::Sig = rt::Sig { name: "_a_headcount_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A sum of money and a length of time: the per-day sum, then the order to buy in.
///
/// "i have 20 pound to feed us for a week" is arithmetic first - 20 over 7 days is 2.86 a day
/// - and then a shopping order, because the figure on its own tells nobody what to put in the
/// trolley. With no sum at all ("what can i make for dinner with no money") the honest answer
/// is the food bank and the meals that cost about a pound a head.
pub fn _money_to_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_days = V::Undef;
    let mut v_named = V::Undef;
    let mut v_assumed = V::Undef;
    let mut v_span = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_found = V::Undef;
    let mut v_today = V::Undef;
    let mut v_heads = V::Undef;
    let mut v_plan = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o277 = rt::get(&{ let o279 = v_understood.clone(); if rt::truthy(&o279) { o279 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o277) { o277 } else { { let o274 = rt::get(&{ let o276 = v_understood.clone(); if rt::truthy(&o276) { o276 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o274) { o274 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_PRICE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW_LONG), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NO_MONEY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_FIGURE), "search", &[v_text.clone()], &[])?) && !{ let mut r280 = false;
    'g280: for x281 in rt::iter(&rt::g(n::G__WORD_FIGURES))? {
    let u282 = rt::unpack(&x281, 2)?;
    let v_phrase = u282[0].clone();
    let v__ = u282[1].clone();
    if rt::contains(&v_text, &v_phrase)? { r280 = true; break 'g280; }
    }
r280 }) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_STATED_BUDGET), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW_LONG), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_SPEND_ON_A_THING), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_SOMETHING_TO_DO), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BIRTHDAY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_THIN_WEEK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G__A_BIRTHDAY_WITH_LITTLE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AN_OCCASION_OR_A_TREAT), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_amount = V::Int(0);
    'l284: for x283 in rt::iter(&rt::method(&rt::g(n::G__THE_FIGURE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x283;
        v_amount = rt::b(B::float, &[rt::method(&{ let o285 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o285) { o285 } else { rt::method(&v_match, "group", &[V::Int(2)], &[])? } }, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        break 'l284;
    }
    if !rt::truthy(&v_amount) {
        'l287: for x286 in rt::iter(&rt::g(n::G__WORD_FIGURES))? {
            let w288 = x286;
            let u288 = rt::unpack(&w288, 2)?;
            v_phrase = u288[0].clone();
            v_figure = u288[1].clone();
            if rt::contains(&v_text, &v_phrase)? {
                v_amount = v_figure.clone();
                break 'l287;
            }
        }
    }
    if (!rt::truthy(&v_amount) && rt::truthy(&rt::method(&rt::g(n::G__A_TRIP), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FOOD_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_days = V::Int(0);
    v_named = rt::k(K + 1 /*  */).clone();
    v_assumed = rt::k(K + 1 /*  */).clone();
    'l290: for x289 in rt::iter(&rt::g(n::G__SPANS))? {
        let w291 = x289;
        let u291 = rt::unpack(&w291, 2)?;
        v_phrase = u291[0].clone();
        v_span = u291[1].clone();
        if rt::contains(&v_text, &v_phrase)? {
            let p292_0 = v_span.clone();
            let p292_1 = v_phrase.clone();
            v_days = p292_0;
            v_named = p292_1;
            break 'l290;
        }
    }
    if !rt::truthy(&v_days) {
        'l294: for x293 in rt::iter(&rt::g(n::G__DEADLINES))? {
            let w295 = x293;
            let u295 = rt::unpack(&w295, 2)?;
            v_phrase = u295[0].clone();
            v_span = u295[1].clone();
            v_phrases = if rt::isa(&v_phrase, &[B::tuple]) { v_phrase.clone() } else { V::tuple(vec![v_phrase.clone()]) };
            v_found = 'n296: {             for x297 in rt::iter(&v_phrases)? {
            let v_word = x297;
            if !rt::contains(&v_text, &v_word)? { continue; }
            break 'n296 v_word.clone();
            }
rt::k(K + 1 /*  */).clone() };
            if rt::truthy(&v_found) {
                if rt::truthy(&v_span) {
                    let p298_0 = v_span.clone();
                    let p298_1 = v_found.clone();
                    v_days = p298_0;
                    v_named = p298_1;
                } else {
                    if rt::contains(&rt::g(n::G__WEEKDAYS), &v_found)? {
                        v_today = rt::b(B::datetime_today, &[], &[])?;
                        v_days = { let o299 = rt::rem(&rt::sub(&rt::index(&rt::g(n::G__WEEKDAYS), &v_found)?, &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?; if rt::truthy(&o299) { o299 } else { V::Int(7) } };
                        v_named = v_found.clone();
                    } else {
                        let p300_0 = V::Int(14);
                        let p300_1 = rt::k(K + 168 /* payday */).clone();
                        v_days = p300_0;
                        v_assumed = p300_1;
                    }
                }
                break 'l294;
            }
        }
    }
    v_heads = self::_a_headcount_in(&[v_text.clone()])?;
    if (!rt::truthy(&v_amount) && rt::truthy(&rt::method(&rt::g(n::G__NO_MONEY), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(rt::k(K + 169), &rt::g(n::G__CHEAP_DINNERS))?, rt::k(K + 170 /* . */))?);
    }
    if (rt::truthy(&v_amount) && rt::eq(&v_days, &V::Int(1))) {
        return Ok(rt::rem(rt::k(K + 171), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, rt::g(n::G__CHEAP_DINNERS)]))?);
    }
    if (rt::truthy(&v_amount) && rt::truthy(&v_days) && rt::eq_str(&v_assumed, "payday")) {
        return Ok(rt::rem(rt::k(K + 172 /* If payday is a fortnight off, %s is %s a day. %s */), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &v_days)?, V::Int(2)], &[])?])?, rt::g(n::G__CHEAP_WEEK)]))?);
    }
    if (rt::truthy(&v_amount) && rt::truthy(&v_days) && rt::truthy(&v_named)) {
        return Ok(rt::rem(rt::k(K + 173 /* %s over %d days is %s a day. %s */), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, v_days.clone(), self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &v_days)?, V::Int(2)], &[])?])?, rt::g(n::G__CHEAP_WEEK)]))?);
    }
    if (rt::truthy(&v_amount) && rt::truthy(&v_days)) {
        return Ok(rt::rem(rt::k(K + 174 /* %s for %d days is %s a day. %s */), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, v_days.clone(), self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &v_days)?, V::Int(2)], &[])?])?, rt::g(n::G__CHEAP_WEEK)]))?);
    }
    if (rt::truthy(&v_amount) && rt::truthy(&v_heads)) {
        return Ok(rt::rem(rt::k(K + 175), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, v_heads.clone(), self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &v_heads)?, V::Int(2)], &[])?])?, rt::g(n::G__CHEAP_DINNERS), self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &V::Int(7))?, V::Int(2)], &[])?])?]))?);
    }
    if (rt::truthy(&v_amount) && rt::truthy(&rt::method(&rt::g(n::G__A_MEAL), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::rem(rt::k(K + 176), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, rt::g(n::G__CHEAP_DINNERS)]))?);
    }
    if rt::truthy(&v_amount) {
        return Ok(rt::rem(rt::k(K + 177 /* If that has to last a week, %s is %s a day. %s */), &V::tuple(vec![self::_pounds(&[v_amount.clone()])?, self::_pounds(&[rt::b(B::round, &[rt::div(&v_amount, &V::Int(7))?, V::Int(2)], &[])?])?, rt::g(n::G__CHEAP_WEEK)]))?);
    }
    if rt::truthy(&v_days) {
        return Ok(rt::add(&rt::add(rt::k(K + 178), &rt::g(n::G__CHEAP_DINNERS))?, rt::k(K + 170 /* . */))?);
    }
    v_plan = rt::add(&rt::add(rt::k(K + 179), &rt::g(n::G__CHEAP_DINNERS))?, rt::k(K + 180))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__SAYS_NOTHING_AT_ALL), "search", &[v_text.clone()], &[])?) {
        return Ok(v_plan.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHAT_TO_COOK), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 181), &rt::g(n::G__CHEAP_WEEK))?, rt::k(K + 182))?);
    }
    return Ok(rt::add(rt::k(K + 183), &rt::g(n::G__CHEAP_DINNERS))?);
}
static SIG__money_to_last: rt::Sig = rt::Sig { name: "_money_to_last", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "What does a daily coffee cost me a year" is arithmetic, not a lecture on budgeting.
pub fn _habit_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_smoking = V::Undef;
    let mut v_price = V::Undef;
    let mut v_a_day = V::Undef;
    let mut v_monthly = V::Undef;
    let mut v_times = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_going = V::Undef;
    let mut v_year = V::Undef;
    let mut v_week = V::Undef;
    let mut v_line = V::Undef;
    let mut v_when = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o304 = rt::get(&{ let o306 = v_understood.clone(); if rt::truthy(&o306) { o306 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o304) { o304 } else { { let o301 = rt::get(&{ let o303 = v_understood.clone(); if rt::truthy(&o303) { o303 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o301) { o301 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_smoking = V::Bool({ let mut r307 = false;
    'g307: for x308 in rt::iter(rt::k(K + 184))? {
    let v_word = x308;
    if rt::contains(&v_text, &v_word)? { r307 = true; break 'g307; }
    }
r307 });
    v_price = self::_sum_and_unit(&[v_text.clone(), rt::k(K + 185).clone()])?;
    v_a_day = V::Bool(rt::truthy(&v_price));
    v_monthly = V::Int(0);
    if !rt::truthy(&v_price) {
        v_monthly = self::_sum_and_unit(&[v_text.clone(), rt::k(K + 186).clone()])?;
    }
    if !rt::truthy(&v_price) {
        v_price = self::_sum_and_unit(&[v_text.clone(), rt::k(K + 187).clone()])?;
    }
    v_times = V::Int(0);
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 188 /* \\b(\\d+| */), &rt::method(rt::k(K + 189 /* | */), "join", &[rt::g(n::G__NUMBER_WORDS)], &[])?)?, rt::k(K + 190))?, v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_times = self::_number(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 191 /* \\bonce\\s+(?:a|per|each)\\s+week\\b */).clone(), v_text.clone()], &[])?) {
            v_times = V::Int(1);
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 192 /* \\btwice\\s+(?:a|per|each)\\s+week\\b */).clone(), v_text.clone()], &[])?) {
                v_times = V::Int(2);
            }
        }
    }
    if (!rt::truthy(&v_price) && rt::truthy(&v_smoking)) {
        return Ok(rt::k(K + 193).clone());
    }
    if (!rt::truthy(&v_price) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 194 /* \\b(?:every|each|a|per)\\s+day\\b|\\bdaily\\b */).clone(), v_text.clone()], &[])?)) {
        v_a_day = V::Bool(true);
    }
    if !rt::truthy(&v_price) {
        v_price = V::Int(0);
        'l310: for x309 in rt::iter(&rt::g(n::G__GOING_RATE))? {
            let w311 = x309;
            let u311 = rt::unpack(&w311, 2)?;
            v_word = u311[0].clone();
            v_going = u311[1].clone();
            if rt::contains(&v_text, &v_word)? {
                v_price = v_going.clone();
                break 'l310;
            }
        }
        if !rt::truthy(&v_price) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&v_monthly) {
        v_year = rt::mul(&v_monthly, &V::Int(12))?;
        return Ok(rt::rem(rt::k(K + 195), &V::tuple(vec![self::_comma(&[v_monthly.clone()])?, self::_comma(&[v_year.clone()])?, self::_comma(&[rt::div(&v_year, &V::Float(2.0))?])?]))?);
    }
    if rt::truthy(&v_a_day) {
        let p312_0 = rt::mul(&v_price, &V::Int(365))?;
        let p312_1 = rt::mul(&v_price, &V::Int(7))?;
        v_year = p312_0;
        v_week = p312_1;
        v_line = rt::rem(rt::k(K + 196 /* %s a day is about £%s a year */), &V::tuple(vec![self::_pounds(&[v_price.clone()])?, self::_comma(&[v_year.clone()])?]))?;
        return Ok(rt::rem(rt::k(K + 197), &V::tuple(vec![v_line.clone(), self::_comma(&[v_week.clone()])?, self::_comma(&[rt::mul(&rt::mul(&v_price, &V::Int(2))?, &V::Int(52))?])?]))?);
    }
    if rt::truthy(&v_times) {
        v_year = rt::mul(&rt::mul(&v_price, &v_times)?, &V::Int(52))?;
        v_when = { let o313 = rt::get(&{ let mut d314 = rt::Dict::default();
rt::dict_put(&mut d314, V::Int(1), rt::k(K + 199 /* once a week */).clone())?;
rt::dict_put(&mut d314, V::Int(2), rt::k(K + 200 /* twice a week */).clone())?;
V::dict(d314) }, &v_times)?; if rt::truthy(&o313) { o313 } else { rt::rem(rt::k(K + 198 /* %s times a week */), &rt::method(&rt::g(n::G__COUNT_WORDS), "get", &[v_times.clone(), v_times.clone()], &[])?)? } };
        v_line = rt::rem(rt::k(K + 201 /* %s %s is about £%s a year */), &V::tuple(vec![self::_pounds(&[v_price.clone()])?, v_when.clone(), self::_comma(&[v_year.clone()])?]))?;
        if rt::eq(&v_times, &V::Int(1)) {
            return Ok(rt::rem(rt::k(K + 202), &V::tuple(vec![v_line.clone(), self::_comma(&[rt::mul(&v_price, &V::Int(26))?])?]))?);
        }
        if rt::eq(&v_times, &V::Int(2)) {
            return Ok(rt::rem(rt::k(K + 203), &V::tuple(vec![v_line.clone(), self::_comma(&[rt::mul(&v_price, &V::Int(52))?])?]))?);
        }
        return Ok(rt::rem(rt::k(K + 204 /* %s. Cutting two of them a week is £%s back over the year. */), &V::tuple(vec![v_line.clone(), self::_comma(&[rt::mul(&rt::mul(&v_price, &V::Int(2))?, &V::Int(52))?])?]))?);
    }
    v_year = rt::mul(&v_price, &V::Int(52))?;
    return Ok(rt::rem(rt::k(K + 205), &V::tuple(vec![self::_pounds(&[v_price.clone()])?, self::_comma(&[v_year.clone()])?, self::_comma(&[rt::div(&v_year, &V::Float(12.0))?])?, self::_comma(&[rt::mul(&v_price, &V::Int(26))?])?]))?);
}
static SIG__habit_cost: rt::Sig = rt::Sig { name: "_habit_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _comma(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    return Ok(rt::method(rt::k(K + 206 /* {:,} */), "format", &[rt::b(B::int, &[v_amount.clone()], &[])?], &[])?);
}
static SIG__comma: rt::Sig = rt::Sig { name: "_comma", params: &["amount"], positional: 1, vararg: false, kwarg: false };

/// The longest dish name in the line, with its row, or None.
///
/// The longest name wins because "chilli con carne" is a dish and "chilli" alone is mostly a
/// spice: a line that names the dish is read as the dish however many shorter names sit inside
/// it.
pub fn _the_dish_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_note = V::Undef;
    let mut v_name = V::Undef;
    let mut v_makes = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o315 = v_text.clone(); if rt::truthy(&o315) { o315 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_best = V::None;
    'l317: for x316 in rt::iter(&rt::g(n::G__DISH_COST_PORTION))? {
        let w318 = x316;
        let u318 = rt::unpack(&w318, 3)?;
        v_names = u318[0].clone();
        v_figure = u318[1].clone();
        v_note = u318[2].clone();
        'l320: for x319 in rt::iter(&v_names)? {
            v_name = x319;
            if (rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 156 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_text.clone()], &[])?) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?)) {
                v_best = V::tuple(vec![v_name.clone(), V::Bool(false), v_figure.clone(), rt::k(K + 1 /*  */).clone(), v_note.clone()]);
            }
        }
    }
    'l322: for x321 in rt::iter(&rt::g(n::G__DISH_COST_WHOLE))? {
        let w323 = x321;
        let u323 = rt::unpack(&w323, 4)?;
        v_names = u323[0].clone();
        v_figure = u323[1].clone();
        v_makes = u323[2].clone();
        v_note = u323[3].clone();
        'l325: for x324 in rt::iter(&v_names)? {
            v_name = x324;
            if (rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 156 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_text.clone()], &[])?) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?)) {
                v_best = V::tuple(vec![v_name.clone(), V::Bool(true), v_figure.clone(), v_makes.clone(), v_note.clone()]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_dish_named: rt::Sig = rt::Sig { name: "_the_dish_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// 55p rather than £0.55, and £6.50 rather than £6.5: a shopping figure as people say it.
pub fn _money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    if rt::lt(&rt::b(B::round, &[v_amount.clone(), V::Int(2)], &[])?, &V::Int(1))? {
        return Ok(rt::rem(rt::k(K + 207 /* %dp */), &rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_amount, &V::Int(100))?], &[])?], &[])?)?);
    }
    return Ok(self::_pounds(&[v_amount.clone()])?);
}
static SIG__money: rt::Sig = rt::Sig { name: "_money", params: &["amount"], positional: 1, vararg: false, kwarg: false };

/// What the shopping for a named dish costs, for the number of people the line says.
///
/// "how much does a chilli cost to make", "how much would a sunday roast cost for 6" and "what
/// does a chilli cost per portion" are one question, so one row answers all three: the figure,
/// the people in the line, and which part of it is worth cutting.
pub fn _dish_to_cook_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_makes = V::Undef;
    let mut v_note = V::Undef;
    let mut v_caveat = V::Undef;
    let mut v_people = V::Undef;
    let mut v_per_head = V::Undef;
    let mut v_total = V::Undef;
    v_text = rt::str(&{ let o329 = rt::get(&{ let o331 = v_understood.clone(); if rt::truthy(&o331) { o331 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o329) { o329 } else { { let o326 = rt::get(&{ let o328 = v_understood.clone(); if rt::truthy(&o328) { o328 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o326) { o326 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&crate::knowledge::prices::a_price_is_judged(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_named = self::_the_dish_named(&[v_text.clone()])?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    let w332 = v_named.clone();
    let u332 = rt::unpack(&w332, 5)?;
    v_name = u332[0].clone();
    v_whole = u332[1].clone();
    v_figure = u332[2].clone();
    v_makes = u332[3].clone();
    v_note = u332[4].clone();
    v_caveat = rt::k(K + 208).clone();
    if rt::truthy(&v_whole) {
        return Ok(rt::rem(rt::k(K + 209 /* Ingredients for %s come to about %s, and %s. %s */), &V::tuple(vec![v_makes.clone(), self::_money(&[v_figure.clone()])?, v_note.clone(), v_caveat.clone()]))?);
    }
    v_people = { let o333 = crate::knowledge::cooking::_crowd(&[v_text.clone()])?; if rt::truthy(&o333) { o333 } else { V::Int(4) } };
    if rt::lt(&v_people, &V::Int(2))? {
        v_people = V::Int(4);
    }
    v_per_head = rt::b(B::round, &[v_figure.clone(), V::Int(1)], &[])?;
    v_total = rt::div(&rt::b(B::round, &[rt::mul(&rt::mul(&v_per_head, &v_people)?, &V::Int(2))?, V::Int(0)], &[])?, &V::Float(2.0))?;
    if rt::eq(&v_people, &V::Int(4)) {
        return Ok(rt::rem(rt::k(K + 210 /* About %s for four, so %s a head: %s. %s */), &V::tuple(vec![self::_money(&[v_total.clone()])?, self::_money(&[v_per_head.clone()])?, v_note.clone(), v_caveat.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 211 /* About %s a head, so %s for %s: %s. %s */), &V::tuple(vec![self::_money(&[v_per_head.clone()])?, self::_money(&[v_total.clone()])?, rt::method(&rt::g(n::G__COUNT_WORDS), "get", &[v_people.clone(), v_people.clone()], &[])?, v_note.clone(), v_caveat.clone()]))?);
}
static SIG__dish_to_cook_cost: rt::Sig = rt::Sig { name: "_dish_to_cook_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The biggest sum in the answers just given: "and at 200 a month?" after "how long will it
/// take to save 5000 pounds" is still about the 5000.
pub fn _goal_already_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_sums = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_best = V::Int(0);
    'l338: for x334 in rt::iter(&{ let o335 = rt::get(&{ let o337 = v_memory.clone(); if rt::truthy(&o337) { o337 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 140 /* entry_answers */))?; if rt::truthy(&o335) { o335 } else { rt::k(K + 7).clone() } })? {
        v_record = x334;
        v_text = rt::str(&{ let o339 = rt::get(&v_record, rt::k(K + 9 /* text */))?; if rt::truthy(&o339) { o339 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::contains(&v_text, rt::k(K + 212 /* takes: */))? {
            v_sums = rt::b(B::re_findall, &[rt::k(K + 213 /* £([\\d,]+) */).clone(), v_text.clone()], &[])?;
        } else {
            v_sums = rt::b(B::re_findall, &[rt::g(n::G_AIM_FOR), v_text.clone()], &[])?;
        }
        'l341: for x340 in rt::iter(&v_sums)? {
            v_found = x340;
            let r342: Result<(), rt::Exc> = 't342: {
                v_value = rt::tr!('t342, rt::b(B::int, &[rt::tr!('t342, rt::method(&v_found, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e342) = r342 {
                if e342.is(&[rt::Kind::ValueError]) {
                    continue 'l341;
                } else
                {
                return Err(e342);
                }
            }
            v_best = rt::b(B::max, &[v_best.clone(), v_value.clone()], &[])?;
        }
    }
    return Ok(v_best.clone());
}
static SIG__goal_already_named: rt::Sig = rt::Sig { name: "_goal_already_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _rent_deposit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_amount = V::Undef;
    v_back = rt::k(K + 214).clone();
    v_amount = rt::k(K + 215).clone();
    if (rt::contains(&{ let o343 = rt::get(&v_understood, rt::k(K + 216 /* asks */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 7).clone() } }, rt::k(K + 217 /* how_much */))? || rt::contains(&rt::str(&rt::get(&v_understood, rt::k(K + 2 /* clean */))?), rt::k(K + 218 /* how many */))?) {
        return Ok(rt::add(&rt::add(&v_amount, rt::k(K + 219))?, &v_back)?);
    }
    return Ok(rt::add(rt::k(K + 220), &v_back)?);
}
static SIG__rent_deposit: rt::Sig = rt::Sig { name: "_rent_deposit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about buying or giving something for a retirement.
pub fn _not_a_gift(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o347 = rt::get(&{ let o349 = v_understood.clone(); if rt::truthy(&o349) { o349 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o347) { o347 } else { { let o344 = rt::get(&{ let o346 = v_understood.clone(); if rt::truthy(&o346) { o346 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_GIFT_OR_A_PARTY), "search", &[rt::lower(&v_said)?], &[])?)));
}
static SIG__not_a_gift: rt::Sig = rt::Sig { name: "_not_a_gift", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which retirement question this is: the pot to aim for, the dates, or the years before them.
///
/// "How much do i need to retire" wants a target, "when can i take my pension" wants the dates,
/// and "i want to retire at 62" wants both - the gap between the date they named and the date
/// each pot opens is the part people are actually asking about.
pub fn _retirement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_target = V::Undef;
    let mut v_early = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_lead = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o350 = rt::get(&{ let o352 = v_understood.clone(); if rt::truthy(&o352) { o352 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o350) { o350 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 0 /*   */), { let mut l353: Vec<V> = Vec::new();
        for x354 in rt::iter(&{ let o355 = rt::get(&{ let o357 = v_understood.clone(); if rt::truthy(&o357) { o357 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o355) { o355 } else { rt::k(K + 7).clone() } })? {
        let v_one = x354;
        l353.push(rt::str(&v_one));
        }
l353 })?;
    }
    v_target = rt::k(K + 221).clone();
    if (rt::contains(&v_text, rt::k(K + 222 /* state pension */))? && (rt::contains(&v_text, rt::k(K + 223 /* how much */))? || rt::contains(&v_text, rt::k(K + 224 /* forecast */))? || rt::contains(&v_text, rt::k(K + 225 /* check */))? || rt::contains(&v_text, rt::k(K + 226 /* record */))? || rt::contains(&v_text, rt::k(K + 227 /* how many years */))? || rt::contains(&v_text, rt::k(K + 228 /* years do i need */))? || rt::contains(&v_text, rt::k(K + 229 /* qualifying */))? || rt::contains(&v_text, rt::k(K + 230 /* voluntary */))? || rt::contains(&v_text, rt::k(K + 231 /* buy extra */))? || rt::contains(&v_text, rt::k(K + 232 /* fill a gap */))? || rt::contains(&v_text, rt::k(K + 233 /* gap in my record */))?)) {
        return Ok(rt::add(rt::k(K + 234), &rt::method(&v_target, "replace", &[rt::k(K + 235 /* on top of the state pension */).clone(), rt::k(K + 236 /* beyond the state pension */).clone()], &[])?)?);
    }
    if ((rt::contains(&v_text, rt::k(K + 237 /* when */))? || rt::contains(&v_text, rt::k(K + 238 /* what age */))? || rt::contains(&v_text, rt::k(K + 239 /* how old */))? || rt::contains(&v_text, rt::k(K + 240 /* pension age */))? || rt::contains(&v_text, rt::k(K + 241 /* take my pension */))? || rt::contains(&v_text, rt::k(K + 242 /* draw */))? || rt::contains(&v_text, rt::k(K + 243 /* claim */))?) && !rt::contains(&v_text, rt::k(K + 223 /* how much */))? && !rt::contains(&v_text, rt::k(K + 244 /* enough */))?) {
        return Ok(rt::add(rt::k(K + 245), &v_target)?);
    }
    v_early = V::Bool((rt::contains(&v_text, rt::k(K + 247 /* early */))? || rt::contains(&v_text, rt::k(K + 248 /* before i */))? || rt::contains(&v_text, rt::k(K + 246 /* as soon as */))?));
    v_ages = V::list({ let mut l358: Vec<V> = Vec::new();
    for x359 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 249 /* \\b(\\d\\d)\\b */).clone(), v_text.clone()], &[])?)? {
    let v_found = x359;
    l358.push(rt::b(B::int, &[v_found.clone()], &[])?);
    }
l358 });
    if (rt::truthy(&v_early) || { let mut r360 = false;
    'g360: for x361 in rt::iter(&v_ages)? {
    let v_age = x361;
    if rt::lt(&v_age, &V::Int(66))? { r360 = true; break 'g360; }
    }
r360 }) {
        v_lead = if rt::contains(&{ let o362 = rt::get(&v_understood, rt::k(K + 216 /* asks */))?; if rt::truthy(&o362) { o362 } else { rt::k(K + 7).clone() } }, rt::k(K + 250 /* yesno */))? { rt::k(K + 251 /* Yes, if you can bridge the gap.  */).clone() } else { rt::k(K + 1 /*  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&v_lead, rt::k(K + 252))?, &v_target)?, rt::k(K + 253))?);
    }
    return Ok(rt::add(&v_target, rt::k(K + 254))?);
}
static SIG__retirement: rt::Sig = rt::Sig { name: "_retirement", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An annuity, drawdown and a lump sum are three ways to take the same pot, and people ask
/// which - so the answer names all three and what each one is for.
pub fn _pension_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o363 = rt::get(&{ let o365 = v_understood.clone(); if rt::truthy(&o365) { o365 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o363) { o363 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 0 /*   */), { let mut l366: Vec<V> = Vec::new();
        for x367 in rt::iter(&{ let o368 = rt::get(&{ let o370 = v_understood.clone(); if rt::truthy(&o370) { o370 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o368) { o368 } else { rt::k(K + 7).clone() } })? {
        let v_one = x367;
        l366.push(rt::str(&v_one));
        }
l366 })?;
    }
    if rt::contains(&v_text, rt::k(K + 255 /* drawdown */))? {
        return Ok(rt::k(K + 256).clone());
    }
    if rt::contains(&v_text, rt::k(K + 257 /* annuit */))? {
        return Ok(rt::k(K + 258).clone());
    }
    if !{ let mut r371 = false;
    'g371: for x372 in rt::iter(rt::k(K + 259))? {
    let v_word = x372;
    if rt::contains(&v_text, &v_word)? { r371 = true; break 'g371; }
    }
r371 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 260).clone());
}
static SIG__pension_choice: rt::Sig = rt::Sig { name: "_pension_choice", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _budget_split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 261).clone());
}
static SIG__budget_split: rt::Sig = rt::Sig { name: "_budget_split", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A debt with a payment the person says they cannot meet, or one that has gone past.
pub fn _A_DEBT_IS_DUE(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_DEBT), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__DEBT_DUE), "search", &[v_said.clone()], &[])?))));
}
static SIG__A_DEBT_IS_DUE: rt::Sig = rt::Sig { name: "_A_DEBT_IS_DUE", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// False for a line that says nothing is saved and names no rate it can save.
///
/// A line with no gap phrase is the rate row's own question as before. A line with a gap
/// phrase stays only when it also names a rate it can save, which is the second half of
/// "i cant save more than 100 a month how long for 2000".
pub fn _the_rate_row_has_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    v_said = rt::rem(rt::k(K + 262 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o376 = rt::get(&{ let o378 = v_understood.clone(); if rt::truthy(&o378) { o378 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o376) { o376 } else { { let o373 = rt::get(&{ let o375 = v_understood.clone(); if rt::truthy(&o375) { o375 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?)?;
    if !{ let mut r379 = false;
    'g379: for x380 in rt::iter(&rt::g(n::G__GAP_SAYINGS))? {
    let v_phrase = x380;
    if rt::contains(&v_said, &v_phrase)? { r379 = true; break 'g379; }
    }
r379 } {
        return Ok(V::Bool(true));
    }
    'l382: for x381 in rt::iter(&rt::method(&rt::g(n::G__A_SAVING_RATE), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x381;
        v_before = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[V::Int(1)], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_match, "start", &[V::Int(1)], &[])?, &V::None)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__A_RATE_FROM_INCOME), "search", &[v_before.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_rate_row_has_a_rate: rt::Sig = rt::Sig { name: "_the_rate_row_has_a_rate", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Nothing put by, at whatever age: the first small sum, and the one question back.
pub fn _savings_gap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_age = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l383: Vec<V> = Vec::new();
    for x384 in rt::iter(&{ let o385 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o385) { o385 } else { rt::k(K + 7).clone() } })? {
    let v_word = x384;
    l383.push(rt::str(&v_word));
    }
l383 })?)?;
    v_age = rt::k(K + 1 /*  */).clone();
    'l387: for x386 in rt::iter(&rt::split(&v_said)?)? {
        v_word = x386;
        if (rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) && { let c388_0 = V::Int(16); let c388_1 = rt::b(B::int, &[v_word.clone()], &[])?; rt::le(&c388_0, &c388_1)? && { let c388_2 = V::Int(80); rt::le(&c388_1, &c388_2)? } }) {
            v_age = rt::rem(rt::k(K + 263 /*  at %s */), &v_word)?;
            break 'l387;
        }
    }
    return Ok(rt::rem(rt::k(K + 264), &v_age)?);
}
static SIG__savings_gap: rt::Sig = rt::Sig { name: "_savings_gap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a count of twice is about money, not about charging a thing up.
pub fn _a_payment_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&{ let o391 = rt::get(&{ let o393 = v_understood.clone(); if rt::truthy(&o393) { o393 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o391) { o391 } else { rt::k(K + 7).clone() } })? {
    let v_word = x390;
    l389.push(rt::str(&v_word));
    }
l389 })?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__CHARGED_A_THING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PAYMENT_SAID), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_payment_count: rt::Sig = rt::Sig { name: "_a_payment_count", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a state of the purse or a debt, not a question about an overdraft.
pub fn _a_purse_in_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l394: Vec<V> = Vec::new();
    for x395 in rt::iter(&{ let o396 = rt::get(&{ let o398 = v_understood.clone(); if rt::truthy(&o398) { o398 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o396) { o396 } else { rt::k(K + 7).clone() } })? {
    let v_word = x395;
    l394.push(rt::str(&v_word));
    }
l394 })?)?;
    if { let mut r399 = false;
    'g399: for x400 in rt::iter(&rt::g(n::G__ASKING_FOR_AN_OVERDRAFT))? {
    let v_phrase = x400;
    if rt::contains(&v_said, &v_phrase)? { r399 = true; break 'g399; }
    }
r399 } {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_debt_in_trouble(&[v_understood.clone()])?);
}
static SIG__a_purse_in_trouble: rt::Sig = rt::Sig { name: "_a_purse_in_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a debt named in the line has failed, or nothing in the line is a debt.
pub fn _a_debt_in_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l401: Vec<V> = Vec::new();
    for x402 in rt::iter(&{ let o403 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o403) { o403 } else { rt::k(K + 7).clone() } })? {
    let v_word = x402;
    l401.push(rt::str(&v_word));
    }
l401 })?)?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_DEBT), "search", &[v_said.clone()], &[])?) || rt::truthy(&self::_A_DEBT_IS_DUE(&[v_said.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SERVICING_A_DEBT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_debt_in_trouble: rt::Sig = rt::Sig { name: "_a_debt_in_trouble", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What a missed payment costs, and the call that keeps the next one off the file.
pub fn _missed_payment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l404: Vec<V> = Vec::new();
    for x405 in rt::iter(&{ let o406 = rt::get(&{ let o408 = v_understood.clone(); if rt::truthy(&o408) { o408 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o406) { o406 } else { rt::k(K + 7).clone() } })? {
    let v_word = x405;
    l404.push(rt::str(&v_word));
    }
l404 })?)?;
    if (rt::contains(&v_said, rt::k(K + 265 /* insurance */))? || rt::contains(&v_said, rt::k(K + 266 /* policy */))?) {
        return Ok(rt::k(K + 267).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 268 /* mortgage */))? && !{ let mut r409 = false;
    'g409: for x410 in rt::iter(rt::k(K + 269))? {
    let v_word = x410;
    if rt::contains(&v_said, &v_word)? { r409 = true; break 'g409; }
    }
r409 }) {
        return Ok(rt::g(n::G_MISSED_MORTGAGE));
    }
    if rt::contains(&v_said, rt::k(K + 268 /* mortgage */))? {
        return Ok(rt::k(K + 270).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 271 /* refund */))? || rt::contains(&v_said, rt::k(K + 272 /* take it back */))? || rt::contains(&v_said, rt::k(K + 273 /* get it back */))?) {
        return Ok(rt::k(K + 274).clone());
    }
    if { let mut r411 = false;
    'g411: for x412 in rt::iter(&rt::g(n::G__PAYMENT_ALREADY_MISSED))? {
    let v_phrase = x412;
    if rt::contains(&v_said, &v_phrase)? { r411 = true; break 'g411; }
    }
r411 } {
        return Ok(rt::k(K + 275).clone());
    }
    return Ok(rt::k(K + 276).clone());
}
static SIG__missed_payment: rt::Sig = rt::Sig { name: "_missed_payment", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A month where the money has run out: the two calls that free up cash in ten minutes.
pub fn _money_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l413: Vec<V> = Vec::new();
    for x414 in rt::iter(&{ let o415 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o415) { o415 } else { rt::k(K + 7).clone() } })? {
    let v_word = x414;
    l413.push(rt::str(&v_word));
    }
l413 })?)?;
    if rt::truthy(&self::_A_DEBT_IS_DUE(&[v_said.clone()])?) {
        return Ok(rt::k(K + 277).clone());
    }
    if { let mut r416 = false;
    'g416: for x417 in rt::iter(&rt::g(n::G_SPENT_UP))? {
    let v_phrase = x417;
    if rt::contains(&v_said, &v_phrase)? { r416 = true; break 'g416; }
    }
r416 } {
        return Ok(rt::k(K + 278).clone());
    }
    return Ok(rt::k(K + 279).clone());
}
static SIG__money_trouble: rt::Sig = rt::Sig { name: "_money_trouble", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The day the money has to reach, as the line says it, and the days from today.
pub fn _till_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_today = V::Undef;
    let mut v_days = V::Undef;
    let mut v_last = V::Undef;
    v_match = rt::method(&rt::g(n::G__DAY_NAMED), "search", &[{ let o418 = v_text.clone(); if rt::truthy(&o418) { o418 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 280).clone());
    }
    v_said = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::contains(rt::k(K + 281), &v_said)? {
        return Ok(V::tuple(vec![rt::rem(rt::k(K + 282 /* until %s */), &v_said)?, V::Int(1)]));
    }
    if rt::contains(&rt::g(n::G__WEEKDAYS), &v_said)? {
        v_days = rt::rem(&rt::sub(&rt::index(&rt::g(n::G__WEEKDAYS), &v_said)?, &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?;
        return Ok(V::tuple(vec![rt::rem(rt::k(K + 282 /* until %s */), &rt::method(&v_said, "capitalize", &[], &[])?)?, { let o419 = v_days.clone(); if rt::truthy(&o419) { o419 } else { V::Int(7) } }]));
    }
    if rt::contains(rt::k(K + 283), &v_said)? {
        return Ok(V::tuple(vec![rt::k(K + 284 /* until the end of the week */).clone(), { let o420 = rt::rem(&rt::sub(&V::Int(6), &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?; if rt::truthy(&o420) { o420 } else { V::Int(7) } }]));
    }
    if rt::contains(rt::k(K + 285), &v_said)? {
        return Ok(V::tuple(vec![if rt::eq_str(&v_said, "a week") { rt::k(K + 286 /* for a week */).clone() } else { rt::k(K + 287 /* for a fortnight */).clone() }, if rt::eq_str(&v_said, "a week") { V::Int(7) } else { V::Int(14) }]));
    }
    if rt::eq_str(&v_said, "next friday") {
        return Ok(V::tuple(vec![rt::k(K + 289 /* until Friday */).clone(), { let o421 = rt::rem(&rt::sub(&V::Int(4), &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?; if rt::truthy(&o421) { o421 } else { V::Int(7) } }]));
    }
    v_last = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Bool(rt::eq(&rt::getattr(&v_today, "month")?, &V::Int(12))))?, rt::add(&rt::rem(&rt::getattr(&v_today, "month")?, &V::Int(12))?, &V::Int(1))?, V::Int(1)], &[])?;
    let z422 = rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?;
    rt::isub(&mut v_last, &z422)?;
    v_days = rt::b(B::max, &[rt::getattr(&rt::sub(&v_last, &v_today)?, "days")?, V::Int(1)], &[])?;
    if rt::contains(&v_said, rt::k(K + 70 /* month */))? {
        return Ok(V::tuple(vec![rt::k(K + 290 /* until the end of the month */).clone(), v_days.clone()]));
    }
    return Ok(V::tuple(vec![rt::k(K + 291 /* until payday */).clone(), v_days.clone()]));
}
static SIG__till_when: rt::Sig = rt::Sig { name: "_till_when", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// £4, £4.20, 91p - not £4.00, not £4.203, and under a pound the way people say it.
pub fn _a_pound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    if rt::lt(&v_amount, &V::Int(1))? {
        return Ok(rt::rem(rt::k(K + 207 /* %dp */), &rt::b(B::max, &[rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_amount, &V::Int(100))?], &[])?], &[])?, V::Int(1)], &[])?)?);
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_amount, &rt::b(B::round, &[v_amount.clone()], &[])?)?], &[])?, &V::Float(0.05))? {
        return Ok(rt::rem(rt::k(K + 166 /* £%d */), &rt::b(B::round, &[v_amount.clone()], &[])?)?);
    }
    return Ok(rt::rem(rt::k(K + 165 /* £%.2f */), &v_amount)?);
}
static SIG__a_pound: rt::Sig = rt::Sig { name: "_a_pound", params: &["amount"], positional: 1, vararg: false, kwarg: false };

/// How many people the line says the money is for: 1, 2, a stated size, or 0 for "we never
/// said how many" (a family, the kids), where the reply names no number rather than guessing.
pub fn _the_mouths(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stated = V::Undef;
    let mut v_size = V::Undef;
    v_stated = rt::method(&rt::g(n::G__A_STATED_SIZE), "search", &[{ let o423 = v_text.clone(); if rt::truthy(&o423) { o423 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if rt::truthy(&v_stated) {
        v_size = rt::lower(&rt::method(&v_stated, "group", &[V::Int(1)], &[])?)?;
        return Ok({ let o424 = rt::method(&rt::g(n::G__A_COUNT), "get", &[v_size.clone(), V::Int(0)], &[])?; if rt::truthy(&o424) { o424 } else { if rt::truthy(&rt::method(&v_size, "isdigit", &[], &[])?) { rt::b(B::int, &[v_size.clone()], &[])? } else { V::Int(3) } } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TWO_OF_US), "search", &[{ let o425 = v_text.clone(); if rt::truthy(&o425) { o425 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::Int(2));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_HOUSEHOLD), "search", &[{ let o426 = v_text.clone(); if rt::truthy(&o426) { o426 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::Int(0));
    }
    return Ok(V::Int(1));
}
static SIG__the_mouths: rt::Sig = rt::Sig { name: "_the_mouths", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// 2 -> "two", and a number the table does not hold stays a number.
pub fn _the_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__NUMBER_WORDS), "get", &[rt::str(&v_count), rt::str(&v_count)], &[])?);
}
static SIG__the_number: rt::Sig = rt::Sig { name: "_the_number", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// What a sum of money buys a day until the day the line names.
pub fn _make_it_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_value = V::Undef;
    let mut v__match = V::Undef;
    let mut v_label = V::Undef;
    let mut v_days = V::Undef;
    let mut v_a_day = V::Undef;
    let mut v_food_only = V::Undef;
    let mut v_mouths = V::Undef;
    v_reading = { let o428 = v_understood.clone(); if rt::truthy(&o428) { o428 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::str(&{ let o430 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o430) { o430 } else { { let o429 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o429) { o429 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_amount = V::Float(0.0);
    'l432: for x431 in rt::iter(&self::_sums_in(&[v_text.clone()])?)? {
        let w433 = x431;
        let u433 = rt::unpack(&w433, 2)?;
        v_value = u433[0].clone();
        v__match = u433[1].clone();
        v_amount = rt::b(B::max, &[v_amount.clone(), v_value.clone()], &[])?;
    }
    let w434 = self::_till_when(&[v_text.clone()])?;
    let u434 = rt::unpack(&w434, 2)?;
    v_label = u434[0].clone();
    v_days = u434[1].clone();
    if (rt::truthy(&v_amount) && rt::truthy(&v_days) && rt::truthy(&rt::method(&rt::g(n::G__A_WEEK_DAY_NAMED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_amount) || !rt::truthy(&v_days)) {
        return Ok(V::None);
    }
    v_a_day = rt::div(&v_amount, &rt::b(B::float, &[v_days.clone()], &[])?)?;
    v_food_only = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 292 /* \\b(?:food|eat|eating|feed|meals?|groceries|shopping)\\b */).clone(), v_text.clone(), V::Int(2)], &[])?));
    if rt::truthy(&v_food_only) {
        v_mouths = self::_the_mouths(&[v_text.clone()])?;
        if rt::eq(&v_mouths, &V::Int(1)) {
            return Ok(rt::rem(rt::k(K + 293), &V::tuple(vec![self::_a_pound(&[v_amount.clone()])?, v_label.clone(), self::_a_pound(&[v_a_day.clone()])?, rt::g(n::G__CHEAP_WEEK), if rt::ge(&v_days, &V::Int(5))? { rt::k(K + 71 /* week */).clone() } else { rt::k(K + 294 /* stretch */).clone() }]))?);
        }
        if !rt::truthy(&v_mouths) {
            return Ok(rt::rem(rt::k(K + 295), &V::tuple(vec![self::_a_pound(&[v_amount.clone()])?, v_label.clone(), self::_a_pound(&[v_a_day.clone()])?, rt::g(n::G__CHEAP_WEEK), if rt::ge(&v_days, &V::Int(5))? { rt::k(K + 71 /* week */).clone() } else { rt::k(K + 294 /* stretch */).clone() }, if rt::lt(&v_a_day, &V::Int(3))? { rt::k(K + 296).clone() } else { rt::k(K + 1 /*  */).clone() }]))?);
        }
        return Ok(rt::rem(rt::k(K + 297), &V::tuple(vec![self::_a_pound(&[v_amount.clone()])?, v_label.clone(), self::_a_pound(&[v_a_day.clone()])?, self::_a_pound(&[rt::div(&v_a_day, &v_mouths)?])?, self::_the_number(&[v_mouths.clone()])?, rt::g(n::G__CHEAP_WEEK), if rt::ge(&v_days, &V::Int(5))? { rt::k(K + 71 /* week */).clone() } else { rt::k(K + 294 /* stretch */).clone() }, if rt::lt(&rt::div(&v_a_day, &v_mouths)?, &V::Int(3))? { rt::rem(rt::k(K + 298), &self::_the_number(&[v_mouths.clone()])?)? } else { rt::k(K + 1 /*  */).clone() }]))?);
    }
    if rt::lt(&v_a_day, &V::Int(2))? {
        return Ok(rt::rem(rt::k(K + 299), &V::tuple(vec![self::_a_pound(&[v_a_day.clone()])?, v_label.clone(), self::_a_pound(&[V::Int(3)])?]))?);
    }
    if rt::lt(&v_a_day, &V::Int(3))? {
        return Ok(rt::rem(rt::k(K + 300), &V::tuple(vec![self::_a_pound(&[v_a_day.clone()])?, v_label.clone(), rt::g(n::G__CHEAP_FOOD), self::_a_pound(&[V::Int(3)])?]))?);
    }
    if rt::lt(&v_a_day, &V::Int(15))? {
        return Ok(rt::rem(rt::k(K + 301), &V::tuple(vec![self::_a_pound(&[v_a_day.clone()])?, v_label.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 302), &V::tuple(vec![self::_a_pound(&[v_a_day.clone()])?, v_label.clone()]))?);
}
static SIG__make_it_last: rt::Sig = rt::Sig { name: "_make_it_last", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pension scam: what to check before signing, or what to do once money has gone.
pub fn _pension_scam(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o436 = v_understood.clone(); if rt::truthy(&o436) { o436 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&{ let o440 = rt::str(&{ let o441 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o441) { o441 } else { rt::k(K + 1 /*  */).clone() } }); if rt::truthy(&o440) { o440 } else { rt::join(rt::k(K + 0 /*   */), { let mut l437: Vec<V> = Vec::new();
    for x438 in rt::iter(&{ let o439 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o439) { o439 } else { V::list(vec![]) } })? {
    let v_w = x438;
    l437.push(rt::str(&v_w));
    }
l437 })? } })?;
    if { let mut r442 = false;
    'g442: for x443 in rt::iter(&rt::g(n::G__PENSION_MONEY_MOVED))? {
    let v_word = x443;
    if rt::contains(&v_line, &v_word)? { r442 = true; break 'g442; }
    }
r442 } {
        return Ok(rt::k(K + 303).clone());
    }
    return Ok(rt::k(K + 304).clone());
}
static SIG__pension_scam: rt::Sig = rt::Sig { name: "_pension_scam", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A council tax question, answered in the order the person asked it.
pub fn _council_tax(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o445 = v_understood.clone(); if rt::truthy(&o445) { o445 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&{ let o449 = rt::str(&{ let o450 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o450) { o450 } else { rt::k(K + 1 /*  */).clone() } }); if rt::truthy(&o449) { o449 } else { rt::join(rt::k(K + 0 /*   */), { let mut l446: Vec<V> = Vec::new();
    for x447 in rt::iter(&{ let o448 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o448) { o448 } else { V::list(vec![]) } })? {
    let v_w = x447;
    l446.push(rt::str(&v_w));
    }
l446 })? } })?;
    if { let mut r451 = false;
    'g451: for x452 in rt::iter(rt::k(K + 305))? {
    let v_w = x452;
    if rt::contains(&v_line, &v_w)? { r451 = true; break 'g451; }
    }
r451 } {
        return Ok(rt::k(K + 306).clone());
    }
    if { let mut r453 = false;
    'g453: for x454 in rt::iter(rt::k(K + 307))? {
    let v_w = x454;
    if rt::contains(&v_line, &v_w)? { r453 = true; break 'g453; }
    }
r453 } {
        return Ok(rt::k(K + 308).clone());
    }
    if { let mut r455 = false;
    'g455: for x456 in rt::iter(rt::k(K + 309))? {
    let v_w = x456;
    if rt::contains(&v_line, &v_w)? { r455 = true; break 'g455; }
    }
r455 } {
        return Ok(rt::k(K + 310).clone());
    }
    if { let mut r457 = false;
    'g457: for x458 in rt::iter(rt::k(K + 311))? {
    let v_w = x458;
    if rt::contains(&v_line, &v_w)? { r457 = true; break 'g457; }
    }
r457 } {
        return Ok(rt::k(K + 312).clone());
    }
    if { let mut r459 = false;
    'g459: for x460 in rt::iter(rt::k(K + 313))? {
    let v_w = x460;
    if rt::contains(&v_line, &v_w)? { r459 = true; break 'g459; }
    }
r459 } {
        return Ok(rt::k(K + 314).clone());
    }
    if { let mut r461 = false;
    'g461: for x462 in rt::iter(rt::k(K + 315))? {
    let v_w = x462;
    if rt::contains(&v_line, &v_w)? { r461 = true; break 'g461; }
    }
r461 } {
        return Ok(rt::k(K + 316).clone());
    }
    if { let mut r463 = false;
    'g463: for x464 in rt::iter(rt::k(K + 317))? {
    let v_w = x464;
    if rt::contains(&v_line, &v_w)? { r463 = true; break 'g463; }
    }
r463 } {
        return Ok(rt::k(K + 318).clone());
    }
    if { let mut r465 = false;
    'g465: for x466 in rt::iter(rt::k(K + 319))? {
    let v_w = x466;
    if rt::contains(&v_line, &v_w)? { r465 = true; break 'g465; }
    }
r465 } {
        return Ok(rt::k(K + 320).clone());
    }
    if { let mut r467 = false;
    'g467: for x468 in rt::iter(rt::k(K + 321))? {
    let v_w = x468;
    if rt::contains(&v_line, &v_w)? { r467 = true; break 'g467; }
    }
r467 } {
        return Ok(rt::k(K + 322).clone());
    }
    return Ok(rt::k(K + 323).clone());
}
static SIG__council_tax: rt::Sig = rt::Sig { name: "_council_tax", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The table answer, or nothing when the line is the couple's income question.
pub fn _split_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = { let o470 = v_understood.clone(); if rt::truthy(&o470) { o470 } else { V::dict(rt::Dict::default()) } };
    v_said = { let o474 = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l475: Vec<V> = Vec::new();
    for x476 in rt::iter(rt::k(K + 324))? {
    let v_key = x476;
    l475.push(rt::str(&{ let o477 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o477) { o477 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l475 })?)?; if rt::truthy(&o474) { o474 } else { rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l471: Vec<V> = Vec::new();
    for x472 in rt::iter(&{ let o473 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o473) { o473 } else { rt::k(K + 7).clone() } })? {
    let v_word = x472;
    l471.push(rt::str(&v_word));
    }
l471 })?)? } };
    if (rt::truthy(&rt::method(&rt::g(n::G__INCOME_COMPARISON), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::g(n::G_SPLIT_BILL_REPLY));
}
static SIG__split_bill: rt::Sig = rt::Sig { name: "_split_bill", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A bill split over dinner, or the bills in a shared home.
///
/// "How do we split the bills" only says which of the two it is from the conversation before
/// it: after "I've moved into a flat with two friends" it is a household question, and
/// answering it with who-had-the-wine is the wrong answer to a real question.
pub fn _split_costs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_reading = { let o479 = v_understood.clone(); if rt::truthy(&o479) { o479 } else { V::dict(rt::Dict::default()) } };
    v_line = { let o483 = rt::lower(&rt::str(&{ let o484 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o484) { o484 } else { rt::k(K + 0 /*   */).clone() } }))?; if rt::truthy(&o483) { o483 } else { rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l480: Vec<V> = Vec::new();
    for x481 in rt::iter(&{ let o482 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o482) { o482 } else { V::list(vec![]) } })? {
    let v_w = x481;
    l480.push(rt::str(&v_w));
    }
l480 })?)? } };
    if rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 325).clone());
    }
    v_said = V::list(vec![v_line.clone()]);
    'l489: for x485 in rt::iter(&{ let o486 = rt::get(&{ let o488 = v_memory.clone(); if rt::truthy(&o488) { o488 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 65 /* turns */))?; if rt::truthy(&o486) { o486 } else { rt::k(K + 7).clone() } })? {
        v_turn = x485;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o490 = rt::get(&v_turn, rt::k(K + 66 /* user */))?; if rt::truthy(&o490) { o490 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        } else {
            let _ = rt::method(&v_said, "append", &[rt::str(&v_turn)], &[])?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOME), "search", &[rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?)?], &[])?) {
        return Ok(rt::k(K + 326).clone());
    }
    return Ok(rt::k(K + 325).clone());
}
static SIG__split_costs: rt::Sig = rt::Sig { name: "_split_costs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Splitting a ride, a stay or a present: one opening sentence per subject, then the rule.
pub fn _share_a_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = { let o492 = v_understood.clone(); if rt::truthy(&o492) { o492 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l493: Vec<V> = Vec::new();
    for x494 in rt::iter(rt::k(K + 324))? {
    let v_key = x494;
    l493.push(rt::str(&{ let o495 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o495) { o495 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l493 })?)?;
    if !rt::truthy(&v_line) {
        v_line = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l496: Vec<V> = Vec::new();
        for x497 in rt::iter(&{ let o498 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o498) { o498 } else { rt::k(K + 7).clone() } })? {
        let v_word = x497;
        l496.push(rt::str(&v_word));
        }
l496 })?)?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SHARED_FUEL), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 327).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SHARED_RIDE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 328).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SHARED_STAY), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 329).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SHARED_TRIP), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 330).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SHARED_GIFT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 331).clone());
    }
    return Ok(rt::k(K + 332).clone());
}
static SIG__share_a_cost: rt::Sig = rt::Sig { name: "_share_a_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shared-cost row's guard: the line has to be about a split, not just name a taxi.
pub fn _shares_a_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = { let o500 = v_understood.clone(); if rt::truthy(&o500) { o500 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l501: Vec<V> = Vec::new();
    for x502 in rt::iter(rt::k(K + 324))? {
    let v_key = x502;
    l501.push(rt::str(&{ let o503 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o503) { o503 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l501 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l504: Vec<V> = Vec::new();
        for x505 in rt::iter(&{ let o506 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o506) { o506 } else { rt::k(K + 7).clone() } })? {
        let v_word = x505;
        l504.push(rt::str(&v_word));
        }
l504 })?)?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKING_IF_EXPECTED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SPLIT_ASK), "search", &[v_said.clone()], &[])?)));
}
static SIG__shares_a_cost: rt::Sig = rt::Sig { name: "_shares_a_cost", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Why a score moved, or how to build one: the same entry, two openings.
///
/// "My credit score has dropped" and "why has my credit rating gone down" were a shrug and the
/// free-advice line, because the entry keyed only the question shapes; the change gets its own
/// opening sentence and the steps are the same.
pub fn _credit_score(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o507 = rt::get(&{ let o509 = v_reading.clone(); if rt::truthy(&o509) { o509 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o507) { o507 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (rt::contains(&{ let o510 = rt::get(&{ let o512 = v_reading.clone(); if rt::truthy(&o512) { o512 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 216 /* asks */))?; if rt::truthy(&o510) { o510 } else { rt::k(K + 7).clone() } }, rt::k(K + 333 /* definition */))? && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 334 /* \\b(?:my|our)\\b */).clone(), v_said.clone()], &[])?)) {
        if { let mut r513 = false;
        'g513: for x514 in rt::iter(rt::k(K + 335))? {
        let v_word = x514;
        if rt::contains(&v_said, &v_word)? { r513 = true; break 'g513; }
        }
r513 } {
            return Ok(rt::g(n::G_CREDIT_SCORE_GOOD));
        }
        return Ok(rt::g(n::G_CREDIT_SCORE_IS));
    }
    if { let mut r515 = false;
    'g515: for x516 in rt::iter(rt::k(K + 336))? {
    let v_word = x516;
    if rt::contains(&v_said, &v_word)? { r515 = true; break 'g515; }
    }
r515 } {
        return Ok(rt::g(n::G_CREDIT_SCORE_UP));
    }
    if { let mut r517 = false;
    'g517: for x518 in rt::iter(rt::k(K + 337))? {
    let v_word = x518;
    if rt::contains(&v_said, &v_word)? { r517 = true; break 'g517; }
    }
r517 } {
        return Ok(rt::g(n::G_CREDIT_SCORE_MISSED));
    }
    if { let mut r519 = false;
    'g519: for x520 in rt::iter(rt::k(K + 338))? {
    let v_word = x520;
    if rt::contains(&v_said, &v_word)? { r519 = true; break 'g519; }
    }
r519 } {
        return Ok(rt::g(n::G_CREDIT_SCORE_DROP));
    }
    return Ok(rt::g(n::G_CREDIT_SCORE_STEPS));
}
static SIG__credit_score: rt::Sig = rt::Sig { name: "_credit_score", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The plan the line names, and the comparison when it names two or none.
///
/// One row, because the four are the same question - "what is an X and is it worth it" - and
/// different replies, because a person who asks about a trust deed is not asking about a debt
/// management plan. Naming a plan is what the first sentence has to do.
pub fn _debt_plans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o524 = rt::get(&{ let o526 = v_understood.clone(); if rt::truthy(&o526) { o526 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o524) { o524 } else { { let o521 = rt::get(&{ let o523 = v_understood.clone(); if rt::truthy(&o523) { o523 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o521) { o521 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_named = V::list({ let mut l527: Vec<V> = Vec::new();
    for x528 in rt::iter(&rt::g(n::G__DEBT_PLAN_ASKS))? {
    let u529 = rt::unpack(&x528, 2)?;
    let v_name = u529[0].clone();
    let v_pattern = u529[1].clone();
    if !rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { continue; }
    l527.push(v_name.clone());
    }
l527 });
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(rt::index(&rt::g(n::G__DEBT_PLANS), &rt::index(&v_named, &V::Int(0))?)?);
    }
    return Ok(rt::index(&rt::g(n::G__DEBT_PLANS), rt::k(K + 339 /* compare */))?);
}
static SIG__debt_plans: rt::Sig = rt::Sig { name: "_debt_plans", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to do with a sum the person has, for any sum large enough to plan with.
pub fn _windfall_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_size = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o533 = rt::get(&{ let o535 = v_understood.clone(); if rt::truthy(&o535) { o535 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o533) { o533 } else { { let o530 = rt::get(&{ let o532 = v_understood.clone(); if rt::truthy(&o532) { o532 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o530) { o530 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_size = self::_target(&[v_text.clone()])?;
    if (rt::truthy(&v_size) && rt::lt(&v_size, &rt::g(n::G__SMALL_SUM))?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_size) && rt::truthy(&self::_per_month(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__WINDFALL_PLAN));
}
static SIG__windfall_plan: rt::Sig = rt::Sig { name: "_windfall_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The borrowing answer for a line that is about money, or None for the other B's to borrow.
pub fn _borrow_how(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o539 = rt::get(&{ let o541 = v_understood.clone(); if rt::truthy(&o541) { o541 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o539) { o539 } else { { let o536 = rt::get(&{ let o538 = v_understood.clone(); if rt::truthy(&o538) { o538 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o536) { o536 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 340 /* [a-z\\u00a3]+ */).clone(), v_said.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__MONEY_IN_A_BORROW_LINE)], &[])?)? {
        return Ok(rt::g(n::G__BORROW_ANSWER));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 341 /* \\d{2,} */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__BORROW_ANSWER));
    }
    return Ok(V::None);
}
static SIG__borrow_how: rt::Sig = rt::Sig { name: "_borrow_how", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A line about cleaning, mending or heating the house is not a line about buying one.
pub fn _not_a_job_on_the_house(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o545 = rt::get(&{ let o547 = v_understood.clone(); if rt::truthy(&o547) { o547 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o545) { o545 } else { { let o542 = rt::get(&{ let o544 = v_understood.clone(); if rt::truthy(&o544) { o544 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o542) { o542 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 342 /* [a-z0-9']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if !{ let mut r548 = false;
    'g548: for x549 in rt::iter(&rt::g(n::G__HOUSE_JOB_WORDS))? {
    let v_word = x549;
    if rt::contains(&v_words, &v_word)? { r548 = true; break 'g548; }
    }
r548 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(({ let mut r552 = false;
    'g552: for x553 in rt::iter(&rt::g(n::G__HOUSE_BUYING_WORDS))? {
    let v_word = x553;
    if rt::contains(&v_words, &v_word)? { r552 = true; break 'g552; }
    }
r552 } || { let mut r554 = false;
    'g554: for x555 in rt::iter(&rt::g(n::G__HOUSE_BUYING_WORDS))? {
    let v_phrase = x555;
    if !rt::contains(&v_phrase, rt::k(K + 0 /*   */))? { continue; }
    if rt::contains(&v_text, &v_phrase)? { r554 = true; break 'g554; }
    }
r554 })));
}
static SIG__not_a_job_on_the_house: rt::Sig = rt::Sig { name: "_not_a_job_on_the_house", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The saving half, or the buying half, whichever the line is on.
pub fn _first_home_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o556 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o556) { o556 } else { rt::k(K + 1 /*  */).clone() } };
    if { let mut r557 = false;
    'g557: for x558 in rt::iter(&rt::g(n::G__STILL_SAVING))? {
    let v_word = x558;
    if rt::contains(&v_clean, &v_word)? { r557 = true; break 'g557; }
    }
r557 } {
        return Ok(rt::g(n::G__FIRST_HOME_STEPS_SAVING));
    }
    if { let mut r559 = false;
    'g559: for x560 in rt::iter(&rt::g(n::G__ALREADY_BUYING))? {
    let v_shape = x560;
    if rt::contains(&v_clean, &v_shape)? { r559 = true; break 'g559; }
    }
r559 } {
        return Ok(rt::g(n::G__FIRST_HOME_STEPS));
    }
    return Ok(rt::g(n::G__FIRST_HOME_STEPS_SAVING));
}
static SIG__first_home_steps: rt::Sig = rt::Sig { name: "_first_home_steps", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Nothing is due on the gift itself, said from the side of the line asking.
pub fn _the_tax_on_a_gift(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_tail = V::Undef;
    if rt::truthy(&self::_a_claim_that_asks_for_money_first(&[v_reading.clone()])?) {
        return Ok(self::_prize_answer(&[v_memory.clone(), v_reading.clone()])?);
    }
    v_clean = rt::rem(rt::k(K + 262 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o561 = rt::get(&{ let o563 = v_reading.clone(); if rt::truthy(&o563) { o563 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o561) { o561 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?)?;
    v_tail = rt::k(K + 343).clone();
    if { let mut r564 = false;
    'g564: for x565 in rt::iter(&rt::g(n::G__GIFT_FROM_WORK))? {
    let v_phrase = x565;
    if rt::contains(&v_clean, &v_phrase)? { r564 = true; break 'g564; }
    }
r564 } {
        return Ok(rt::add(rt::k(K + 344), &v_tail)?);
    }
    if { let mut r566 = false;
    'g566: for x567 in rt::iter(&rt::g(n::G__GIFT_ARRIVES))? {
    let v_phrase = x567;
    if rt::contains(&v_clean, &v_phrase)? { r566 = true; break 'g566; }
    }
r566 } {
        return Ok(rt::add(rt::k(K + 345), &v_tail)?);
    }
    return Ok(rt::add(rt::k(K + 346), &v_tail)?);
}
static SIG__the_tax_on_a_gift: rt::Sig = rt::Sig { name: "_the_tax_on_a_gift", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "pip" is an animal's name rather than the benefit.
///
/// The word is a name people give a pet - "we got a kitten called pip last week" - and the
/// payment card took it, then read the two turns after it as a claim too. An animal in the
/// line, or a naming verb before the word, is what tells the two apart.
pub fn _pip_the_benefit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o570 = rt::get(&v_said, rt::k(K + 9 /* text */))?; if rt::truthy(&o570) { o570 } else { { let o569 = rt::get(&v_said, rt::k(K + 2 /* clean */))?; if rt::truthy(&o569) { o569 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 347).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 348 /* \\b(?:called|named|name is|nickname)\\b[^.?!]{0,12}\\bpip\\b */).clone(), v_text.clone()], &[])?)));
}
static SIG__pip_the_benefit: rt::Sig = rt::Sig { name: "_pip_the_benefit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which way a debt in the line runs: "owed", "owing", or None when the line does not say.
///
/// The subject of the verb decides, because that is the word the two directions differ in: "i owe
/// my brother" and "my brother owes me" are otherwise the same sentence. `lend` flips the sense
/// (the one who lends is owed) and `borrow` does not. A verb with no subject in its clause reads
/// None, and the row keeps the answer it had.
pub fn a_debt_that_runs_one_way(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_subject = V::Undef;
    v_clauses = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o572 = v_understood.clone(); if rt::truthy(&o572) { o572 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 349 /* clauses */))? } else { V::None };
    if !rt::truthy(&v_clauses) {
        return Ok(V::None);
    }
    'l574: for x573 in rt::iter(&v_clauses)? {
        v_clause = x573;
        if !rt::truthy(&v_clause) {
            continue 'l574;
        }
        'l576: for x575 in rt::iter(&rt::b(B::enumerate, &[v_clause.clone()], &[])?)? {
            let w577 = x575;
            let u577 = rt::unpack(&w577, 2)?;
            v_i = u577[0].clone();
            v_word = u577[1].clone();
            if (!rt::contains(&rt::g(n::G__DEBT_OWING), &v_word)? && !rt::contains(&rt::g(n::G__DEBT_OWED), &v_word)?) {
                continue 'l576;
            }
            v_subject = 'n578: {             for x579 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_clause, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &V::Int(6))?], &[])?, &v_i, &V::None)?], &[])?)? {
            let v_w = x579;
            if !(rt::contains(&rt::g(n::G__DEBT_FIRST), &v_w)? || rt::contains(&rt::g(n::G__DEBT_THIRD), &v_w)?) { continue; }
            break 'n578 v_w.clone();
            }
V::None };
            if rt::is_none(&v_subject) {
                continue 'l576;
            }
            if rt::contains(&rt::g(n::G__DEBT_OWED), &v_word)? {
                return Ok(if rt::contains(&rt::g(n::G__DEBT_FIRST), &v_subject)? { rt::k(K + 350 /* owed */).clone() } else { rt::k(K + 351 /* owing */).clone() });
            }
            return Ok(if rt::contains(&rt::g(n::G__DEBT_FIRST), &v_subject)? { rt::k(K + 351 /* owing */).clone() } else { rt::k(K + 350 /* owed */).clone() });
        }
    }
    return Ok(V::None);
}
static SIG_a_debt_that_runs_one_way: rt::Sig = rt::Sig { name: "a_debt_that_runs_one_way", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The side of the debt the line is on: theirs to pay, or theirs to chase.
pub fn _the_debt_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&self::a_debt_that_runs_one_way(&[v_understood.clone()])?, "owed") {
        return Ok(rt::g(n::G__THE_CHASE_SCRIPT));
    }
    return Ok(rt::g(n::G__THE_DEBTOR_SCRIPT));
}
static SIG__the_debt_answer: rt::Sig = rt::Sig { name: "_the_debt_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The threshold, or what the claim really is when the money is asked for before it is released.
///
/// A claim that wants a fee before the money is released holds the tax words too, so it reached
/// this row and was told what the threshold is - the one answer that makes paying the "tax" look
/// reasonable. The shape is not a tax question at all, and this says so in the first sentence.
pub fn _the_inheritance_tax(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    if rt::truthy(&self::_a_claim_that_asks_for_money_first(&[v_reading.clone()])?) {
        return Ok(self::_prize_answer(&[v_memory.clone(), v_reading.clone()])?);
    }
    return Ok(rt::g(n::G__WHAT_INHERITANCE_TAX_IS));
}
static SIG__the_inheritance_tax: rt::Sig = rt::Sig { name: "_the_inheritance_tax", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is money asked for before an inheritance is released, not a tax question.
///
/// The tax rows own the words "inheritance" and "tax", so a claim that wants a fee before it pays
/// out reached the threshold figure and was told nothing is due below £325,000 - the one answer
/// that makes paying look reasonable. The scam reading already exists in this file
/// (`_a_prize_and_a_bill`), and this asks it the same question, with the probate steps held out
/// because there the money really does go out first.
pub fn _a_claim_that_asks_for_money_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o583 = rt::get(&{ let o585 = v_understood.clone(); if rt::truthy(&o585) { o585 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o583) { o583 } else { { let o580 = rt::get(&{ let o582 = v_understood.clone(); if rt::truthy(&o582) { o582 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o580) { o580 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G__THE_ESTATE_BEING_WOUND_UP), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_prize_and_a_bill(&[v_understood.clone()])?);
}
static SIG__a_claim_that_asks_for_money_first: rt::Sig = rt::Sig { name: "_a_claim_that_asks_for_money_first", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A line that names a country is the travel-money answer, not the everyday choice.
///
/// "should i take cash or card to spain" wants two cards from different banks and the local
/// currency; the envelope-and-protection comparison is the same question with nowhere to go
/// (bronze-whistle).
pub fn _no_place_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o586 = rt::get(&{ let o588 = v_understood.clone(); if rt::truthy(&o588) { o588 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o586) { o586 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::geography::_countries_said(&[v_clean.clone()])?)));
}
static SIG__no_place_named: rt::Sig = rt::Sig { name: "_no_place_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Cash or card, said as a choice: the protection is the card's, the limit is the cash's.
pub fn _cash_or_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o589 = rt::get(&{ let o591 = v_reading.clone(); if rt::truthy(&o591) { o591 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o589) { o589 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__CASH_REFUSED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 352).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CASH_ON_HAND), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 353).clone());
    }
    return Ok(rt::k(K + 354).clone());
}
static SIG__cash_or_card: rt::Sig = rt::Sig { name: "_cash_or_card", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when what has not been paid is something a supplier provides.
///
/// A line that says the supply itself stopped ("will they cut me off") passes without naming
/// it, because being cut off is only ever a supplier's doing. A bare "not paid" or "havent
/// paid" does not: the thing owed has to be named, or the line is about money owed to a person
/// and the script for that is in friends.py.
pub fn _a_bill_and_not_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l592: Vec<V> = Vec::new();
    for x593 in rt::iter(&{ let o594 = rt::get(&{ let o596 = v_understood.clone(); if rt::truthy(&o596) { o596 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* words */))?; if rt::truthy(&o594) { o594 } else { rt::k(K + 7).clone() } })? {
    let v_word = x593;
    l592.push(rt::str(&v_word));
    }
l592 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o600 = rt::get(&{ let o602 = v_understood.clone(); if rt::truthy(&o602) { o602 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o600) { o600 } else { { let o597 = rt::get(&{ let o599 = v_understood.clone(); if rt::truthy(&o599) { o599 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o597) { o597 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SUPPLY_STOPPED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SUPPLIED_THING), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_bill_and_not_a_person: rt::Sig = rt::Sig { name: "_a_bill_and_not_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict for a choice or a yes/no about a fix, the explanation for what a fix is.
pub fn _energy_tariff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_asks = V::Undef;
    v_asks = rt::b(B::set, &[{ let o603 = rt::get(&{ let o605 = v_reading.clone(); if rt::truthy(&o605) { o605 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 216 /* asks */))?; if rt::truthy(&o603) { o603 } else { rt::k(K + 7).clone() } }], &[])?;
    return Ok(if rt::meets(&v_asks, &rt::g(n::G__ENERGY_WANTS_THE_VERDICT))? { rt::g(n::G__ENERGY_VERDICT) } else { rt::g(n::G__ENERGY_EXPLANATION) });
}
static SIG__energy_tariff: rt::Sig = rt::Sig { name: "_energy_tariff", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the refund in the line is HMRC's rather than a shop's or a courier's.
pub fn _a_refund_the_tax_office_sent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    v_reading = { let o607 = v_reading.clone(); if rt::truthy(&o607) { o607 } else { V::dict(rt::Dict::default()) } };
    v_words = V::set({ let mut t608 = rt::Set::default();
    for x609 in rt::iter(&{ let o610 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o610) { o610 } else { rt::k(K + 7).clone() } })? {
    let v_w = x609;
    let y608 = rt::lower(&rt::str(&v_w))?;
    rt::set_put(&mut t608, y608)?;
    }
t608 });
    if rt::contains(&rt::lower(&rt::str(&{ let o611 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o611) { o611 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 355 /* inland revenue */))? {
        return Ok(V::Bool(true));
    }
    if rt::meets(&v_words, &rt::g(n::G__THE_TAX_OFFICE))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::meets(&v_words, &rt::g(n::G__NOT_THE_TAX_OFFICES_REFUND))?));
}
static SIG__a_refund_the_tax_office_sent: rt::Sig = rt::Sig { name: "_a_refund_the_tax_office_sent", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// What there is to claim, when that is what was asked; what the council counts, otherwise.
pub fn _care_costs_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_reading, &[B::dict]) {
        v_said = rt::lower(&rt::str(&{ let o613 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o613) { o613 } else { { let o612 = rt::get(&v_reading, rt::k(K + 9 /* text */))?; if rt::truthy(&o612) { o612 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if { let mut r614 = false;
    'g614: for x615 in rt::iter(&rt::g(n::G__CARE_HELP_WORDS))? {
    let v_word = x615;
    if rt::contains(&v_said, &v_word)? { r614 = true; break 'g614; }
    }
r614 } {
        return Ok(rt::g(n::G__CARE_COSTS_HELP));
    }
    return Ok(rt::g(n::G__CARE_COSTS_MEANS));
}
static SIG__care_costs_answer: rt::Sig = rt::Sig { name: "_care_costs_answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Reporting a scam and getting money back are the same job in two orders.
pub fn _scam_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_money = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o619 = rt::get(&{ let o621 = v_understood.clone(); if rt::truthy(&o621) { o621 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o619) { o619 } else { { let o616 = rt::get(&{ let o618 = v_understood.clone(); if rt::truthy(&o618) { o618 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o616) { o616 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_money = V::Bool({ let mut r622 = false;
    'g622: for x623 in rt::iter(rt::k(K + 356))? {
    let v_w = x623;
    if rt::contains(&v_text, &v_w)? { r622 = true; break 'g622; }
    }
r622 });
    if (!rt::truthy(&v_money) && { let mut r624 = false;
    'g624: for x625 in rt::iter(rt::k(K + 357))? {
    let v_w = x625;
    if rt::contains(&v_text, &v_w)? { r624 = true; break 'g624; }
    }
r624 }) {
        return Ok(rt::k(K + 358).clone());
    }
    return Ok(rt::k(K + 359).clone());
}
static SIG__scam_steps: rt::Sig = rt::Sig { name: "_scam_steps", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Answer the prize that arrived before the money did.
pub fn _prize_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o629 = rt::get(&{ let o631 = v_understood.clone(); if rt::truthy(&o631) { o631 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o629) { o629 } else { { let o626 = rt::get(&{ let o628 = v_understood.clone(); if rt::truthy(&o628) { o628 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o626) { o626 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if { let mut r632 = false;
    'g632: for x633 in rt::iter(rt::k(K + 360))? {
    let v_w = x633;
    if rt::contains(&v_text, &v_w)? { r632 = true; break 'g632; }
    }
r632 } {
        return Ok(rt::k(K + 361).clone());
    }
    return Ok(rt::k(K + 362).clone());
}
static SIG__prize_answer: rt::Sig = rt::Sig { name: "_prize_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the win in the line arrived with money to send before it comes in.
///
/// The key holds the words of the scam - a win, and money going out - and those are also the
/// words of ordinary questions: "inheritance" and "tax" together are what "what is inheritance
/// tax" is made of, and the row took it and answered a tax question with "Nothing genuine asks
/// you for money first" (main, #6898). So the win has to be *claimed*: in a message that
/// arrived, or named outright with money asked for beside it. A line that says only what a
/// thing is has neither, and stands down to the row that owns it.
pub fn _a_prize_and_a_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o637 = rt::get(&{ let o639 = v_understood.clone(); if rt::truthy(&o639) { o639 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o637) { o637 } else { { let o634 = rt::get(&{ let o636 = v_understood.clone(); if rt::truthy(&o636) { o636 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o634) { o634 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_WIN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_RELATIVE_TOLD_ME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TAX_ASKED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_MESSAGE_THAT_CLAIMS_A_WIN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_MESSAGE_THAT_CLAIMS_MONEY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NEVER_ENTERED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_WIN_THEN_A_MESSAGE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_SOMETHING_BACK), "search", &[v_text.clone()], &[])?)));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BANK_DETAILS_ASKED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_WIN_OR_AN_INHERITANCE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_WIN_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MONEY_LEFT_NAMED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MONEY_OUT), "search", &[v_text.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_prize_and_a_bill: rt::Sig = rt::Sig { name: "_a_prize_and_a_bill", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Answer the transfer that was asked about first: a UK one, or one going abroad.
pub fn _transfer_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o643 = rt::get(&{ let o645 = v_understood.clone(); if rt::truthy(&o645) { o645 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o643) { o643 } else { { let o640 = rt::get(&{ let o642 = v_understood.clone(); if rt::truthy(&o642) { o642 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o640) { o640 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::contains(&v_text, rt::k(K + 363 /* chaps */))? {
        return Ok(rt::k(K + 364).clone());
    }
    if { let mut r646 = false;
    'g646: for x647 in rt::iter(rt::k(K + 365))? {
    let v_w = x647;
    if rt::contains(&v_text, &v_w)? { r646 = true; break 'g646; }
    }
r646 } {
        return Ok(rt::k(K + 366).clone());
    }
    return Ok(rt::k(K + 367).clone());
}
static SIG__transfer_time: rt::Sig = rt::Sig { name: "_transfer_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The means-test sentence for a line that asks how the benefit is assessed, else "".
pub fn _the_assessment_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o651 = rt::get(&{ let o653 = v_understood.clone(); if rt::truthy(&o653) { o653 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o651) { o651 } else { { let o648 = rt::get(&{ let o650 = v_understood.clone(); if rt::truthy(&o650) { o650 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o648) { o648 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__ASKS_ABOUT_THE_ASSESSMENT), "search", &[v_said.clone()], &[])?) { rt::g(n::G__NOT_MEANS_TESTED) } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_assessment_sentence: rt::Sig = rt::Sig { name: "_the_assessment_sentence", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::facts::ID, "extract")?);
    rt::gset(n::G__a_hotel_room_or_no_home, rt::import_from(crate::knowledge::consumer::ID, "_a_hotel_room_or_no_home")?);
    rt::gset(n::G__crowd, rt::import_from(crate::knowledge::cooking::ID, "_crowd")?);
    rt::gset(n::G__countries_said, rt::import_from(crate::knowledge::geography::ID, "_countries_said")?);
    rt::gset(n::G__tipping, rt::import_from(crate::knowledge::lifeadmin::ID, "_tipping")?);
    rt::gset(n::G_a_price_is_judged, rt::import_from(crate::knowledge::prices::ID, "a_price_is_judged")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_APP_ACCOUNT_WORDS, rt::import_from(crate::knowledge::technology::ID, "APP_ACCOUNT_WORDS")?);
    rt::gset(n::G_PAID_SERVICES, rt::import_from(crate::knowledge::technology::ID, "PAID_SERVICES")?);
    rt::gset(n::G__SURVEY_ADVICE, rt::k(K + 368).clone());
    rt::gset(n::G__THE_SURVEY_ITSELF, rt::k(K + 369).clone());
    rt::gset(n::G__WHAT_IT_IS, rt::pattern(rt::k(K + 370), &V::Int(2))?);
    rt::gset(n::G__WHICH_OR_HOW_MUCH, rt::pattern(rt::k(K + 371), &V::Int(2))?);
    rt::gset(n::G__the_survey, rt::def(&SIG__the_survey, vec![], self::_the_survey));
    rt::gset(n::G_ANSWERS, rt::k(K + 372).clone());
    rt::gset(n::G__SOMETHING_TO_CARRY, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G__ASKS_WHAT_THE_WORD_MEANS, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G__not_a_customs_line, rt::def(&SIG__not_a_customs_line, vec![], self::_not_a_customs_line));
    rt::gset(n::G__a_first_meeting, rt::def(&SIG__a_first_meeting, vec![], self::_a_first_meeting));
    rt::gset(n::G__A_JUDGEMENT_WORD, rt::pattern(rt::k(K + 375), &V::Int(0))?);
    rt::gset(n::G__A_TABLE_WORD, rt::pattern(rt::k(K + 376), &V::Int(0))?);
    rt::gset(n::G__HOME_IN_THE_LINE, rt::pattern(rt::k(K + 377), &V::Int(0))?);
    rt::gset(n::G__a_manners_question_not_a_home_split, rt::def(&SIG__a_manners_question_not_a_home_split, vec![], self::_a_manners_question_not_a_home_split));
    rt::gset(n::G__PERSONAL_ALLOWANCE, V::Int(12570));
    rt::gset(n::G__BASIC_BAND, V::Int(37700));
    rt::gset(n::G__TAX_BANDS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__BASIC_BAND, "_BASIC_BAND")?, V::Float(0.2)]), V::tuple(vec![rt::sub(&rt::sub(&V::Int(125140), &rt::g_checked(n::G__PERSONAL_ALLOWANCE, "_PERSONAL_ALLOWANCE")?)?, &rt::g_checked(n::G__BASIC_BAND, "_BASIC_BAND")?)?, V::Float(0.4)])]));
    rt::gset(n::G__TAX_TOP, V::Float(0.45));
    rt::gset(n::G__NI_MAIN_TO, V::Int(50270));
    rt::gset(n::G__SALARY_NUMBER, rt::pattern(rt::k(K + 378 /* £?\\s*(\\d[\\d,]*(?:\\.\\d+)?)\\s*(k\\b|grand\\b|thousand\\b)? */), &V::Int(2))?);
    rt::gset(n::G__salary_in, rt::def(&SIG__salary_in, vec![], self::_salary_in));
    rt::gset(n::G__income_tax_and_ni, rt::def(&SIG__income_tax_and_ni, vec![], self::_income_tax_and_ni));
    rt::gset(n::G__MY_PAY, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G__a_salary_they_said_before, rt::def(&SIG__a_salary_they_said_before, vec![], self::_a_salary_they_said_before));
    rt::gset(n::G__take_home, rt::def(&SIG__take_home, vec![], self::_take_home));
    rt::gset(n::G__BODY, rt::k(K + 380).clone());
    rt::gset(n::G__A_THE_HOUSEHOLD, rt::pattern(rt::k(K + 381), &V::Int(0))?);
    rt::gset(n::G__a_week_asked, rt::def(&SIG__a_week_asked, vec![], self::_a_week_asked));
    rt::gset(n::G__a_month_asked, rt::def(&SIG__a_month_asked, vec![], self::_a_month_asked));
    rt::gset(n::G__food_bill, rt::def(&SIG__food_bill, vec![], self::_food_bill));
    rt::gset(n::G__habit_plan, rt::def(&SIG__habit_plan, vec![], self::_habit_plan));
    rt::gset(n::G__isa, rt::def(&SIG__isa, vec![], self::_isa));
    rt::gset(n::G__over_spending, rt::def(&SIG__over_spending, vec![], self::_over_spending));
    rt::gset(n::G__late_leg, rt::def(&SIG__late_leg, vec![], self::_late_leg));
    rt::gset(n::G__car_running_cost, rt::def(&SIG__car_running_cost, vec![], self::_car_running_cost));
    rt::gset(n::G__A_CAR_OR_A_DEAL, rt::pattern(rt::k(K + 382), &V::Int(2))?);
    rt::gset(n::G__a_car_or_a_deal, rt::def(&SIG__a_car_or_a_deal, vec![], self::_a_car_or_a_deal));
    rt::gset(n::G__A_PAYMENT_GONE_WRONG, rt::pattern(rt::k(K + 383), &V::Int(0))?);
    rt::gset(n::G__A_FIGURE_FOR_A_PLAN, rt::pattern(rt::k(K + 384), &V::Int(0))?);
    rt::gset(n::G__A_PLANNING_TO_MOVE, rt::pattern(rt::k(K + 385), &V::Int(0))?);
    rt::gset(n::G__a_figure_for_a_plan_is_not_a_debt, rt::def(&SIG__a_figure_for_a_plan_is_not_a_debt, vec![], self::_a_figure_for_a_plan_is_not_a_debt));
    rt::gset(n::G__a_plan_and_no_trouble, rt::def(&SIG__a_plan_and_no_trouble, vec![], self::_a_plan_and_no_trouble));
    rt::gset(n::G__A_CHILDS_POT, rt::k(K + 386).clone());
    rt::gset(n::G__pension_for_someone, rt::def(&SIG__pension_for_someone, vec![], self::_pension_for_someone));
    rt::gset(n::G__pension, rt::def(&SIG__pension, vec![], self::_pension));
    rt::gset(n::G__OWING, rt::pattern(rt::k(K + 387), &V::Int(2))?);
    rt::gset(n::G__they_owe, rt::def(&SIG__they_owe, vec![], self::_they_owe));
    rt::gset(n::G__MONEY, rt::k(K + 388 /* £?\\s*([0-9][0-9,]*(?:\\.[0-9]+)?)\\s*(k|grand|thousand)? */).clone());
    rt::gset(n::G__A_PERSON, rt::k(K + 389).clone());
    rt::gset(n::G__AGE_FRAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 390 /* (?:\\b(?:my|his|her|our|their)\\s+)?\\b(?: */), &rt::method(rt::k(K + 189 /* | */), "join", &[rt::g_checked(n::G__A_PERSON, "_A_PERSON")?], &[])?)?, rt::k(K + 391 /* )\\s*(?:is|are|was|were|am|'s|\\u2019s)?\\s*$|\\baged\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G__MONEY_AFTER, rt::pattern(rt::k(K + 392), &V::Int(2))?);
    rt::gset(n::G__AGE_AFTER, rt::pattern(rt::k(K + 393 /* \\s*(?:years?|yrs?|y/o)\\s*(?:old)?\\b|\\s*(?:st|nd|rd|th)\\b */), &V::Int(2))?);
    rt::gset(n::G__an_age, rt::def(&SIG__an_age, vec![], self::_an_age));
    rt::gset(n::G__sums_in, rt::def(&SIG__sums_in, vec![], self::_sums_in));
    rt::gset(n::G_GOING_OUT, rt::k(K + 394).clone());
    rt::gset(n::G_GOING_IN, rt::k(K + 395).clone());
    rt::gset(n::G__clause_about, rt::def(&SIG__clause_about, vec![], self::_clause_about));
    rt::gset(n::G__UNIT_WORD, rt::k(K + 396).clone());
    rt::gset(n::G_BETWEEN_THE_SUM_AND_THE_RATE, rt::add(&rt::add(rt::k(K + 397 /* \\s*(?:(?!\\d| */), &rt::g_checked(n::G__UNIT_WORD, "_UNIT_WORD")?)?, rt::k(K + 398 /* )[\\w']+\\s+){0,2} */))?);
    rt::gset(n::G__per_month, rt::def(&SIG__per_month, vec![], self::_per_month));
    rt::gset(n::G__said_a_month, rt::def(&SIG__said_a_month, vec![], self::_said_a_month));
    rt::gset(n::G__target, rt::def(&SIG__target, vec![], self::_target));
    rt::gset(n::G__rate_words, rt::def(&SIG__rate_words, vec![], self::_rate_words));
    rt::gset(n::G__months, rt::def(&SIG__months, vec![], self::_months));
    rt::gset(n::G__a_month_in_words, rt::def(&SIG__a_month_in_words, vec![], self::_a_month_in_words));
    rt::gset(n::G__how_long, rt::def(&SIG__how_long, vec![], self::_how_long));
    rt::gset(n::G_CONSOLIDATE, rt::pattern(rt::k(K + 399), &V::Int(2))?);
    rt::gset(n::G__pay_off, rt::def(&SIG__pay_off, vec![], self::_pay_off));
    rt::gset(n::G__card_months, rt::def(&SIG__card_months, vec![V::Undef, V::Undef, V::Float(20.0)], self::_card_months));
    rt::gset(n::G_HOW_LONG, rt::pattern(rt::k(K + 400), &V::Int(2))?);
    rt::gset(n::G__card_payoff, rt::def(&SIG__card_payoff, vec![], self::_card_payoff));
    rt::gset(n::G__sum_and_unit, rt::def(&SIG__sum_and_unit, vec![], self::_sum_and_unit));
    rt::gset(n::G_INCOME_BEFORE, rt::pattern(rt::k(K + 401), &V::Int(2))?);
    rt::gset(n::G_INCOME_AFTER, rt::pattern(rt::k(K + 402), &V::Int(2))?);
    rt::gset(n::G_INCOME_ON_K, rt::pattern(rt::k(K + 403 /* (?:\\band|\\bthen|\\balso|,|;)\\s+on\\s*[£$€]?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_PRICE_NEAR, rt::pattern(rt::k(K + 404), &V::Int(2))?);
    rt::gset(n::G__sum_amount, rt::def(&SIG__sum_amount, vec![], self::_sum_amount));
    rt::gset(n::G__is_income, rt::def(&SIG__is_income, vec![], self::_is_income));
    rt::gset(n::G__income_target, rt::def(&SIG__income_target, vec![], self::_income_target));
    rt::gset(n::G__price_target, rt::def(&SIG__price_target, vec![], self::_price_target));
    rt::gset(n::G__house_deposit, rt::def(&SIG__house_deposit, vec![], self::_house_deposit));
    rt::gset(n::G__SDLT, rt::k(K + 405).clone());
    rt::gset(n::G__LBTT, rt::k(K + 406).clone());
    rt::gset(n::G__LTT, rt::k(K + 407).clone());
    rt::gset(n::G__SLBTT_FIRST_NIL, V::Int(175000));
    rt::gset(n::G__duty, rt::def(&SIG__duty, vec![], self::_duty));
    rt::gset(n::G__price_named, rt::def(&SIG__price_named, vec![], self::_price_named));
    rt::gset(n::G__stamp_duty, rt::def(&SIG__stamp_duty, vec![], self::_stamp_duty));
    rt::gset(n::G__duty_said, rt::def(&SIG__duty_said, vec![], self::_duty_said));
    rt::gset(n::G__english_duty, rt::def(&SIG__english_duty, vec![], self::_english_duty));
    rt::gset(n::G__scottish_duty, rt::def(&SIG__scottish_duty, vec![], self::_scottish_duty));
    rt::gset(n::G__welsh_duty, rt::def(&SIG__welsh_duty, vec![], self::_welsh_duty));
    rt::gset(n::G__mortgage_afford, rt::def(&SIG__mortgage_afford, vec![], self::_mortgage_afford));
    rt::gset(n::G_ASKS_A_LENGTH, rt::pattern(rt::k(K + 408), &V::Int(0))?);
    rt::gset(n::G_SMALL_GOAL_MONTHS, rt::k(K + 409).clone());
    rt::gset(n::G_MONTHS_IN_WORDS, rt::k(K + 410).clone());
    rt::gset(n::G__small_goal_rates, rt::def(&SIG__small_goal_rates, vec![], self::_small_goal_rates));
    rt::gset(n::G_RATES_PEOPLE_SAVE_AT, rt::k(K + 411).clone());
    rt::gset(n::G_SMALLEST_GOAL, V::Int(20));
    rt::gset(n::G__rates_already_given, rt::def(&SIG__rates_already_given, vec![], self::_rates_already_given));
    rt::gset(n::G__DURATION, rt::pattern(rt::k(K + 412), &V::Int(2))?);
    rt::gset(n::G__DURATION_WORDS, rt::k(K + 413).clone());
    rt::gset(n::G__IN_A_YEAR, rt::k(K + 414).clone());
    rt::gset(n::G__rate_for_a_time, rt::def(&SIG__rate_for_a_time, vec![], self::_rate_for_a_time));
    rt::gset(n::G__rate_over_time, rt::def(&SIG__rate_over_time, vec![], self::_rate_over_time));
    rt::gset(n::G_length_in_words, rt::def(&SIG_length_in_words, vec![], self::length_in_words));
    rt::gset(n::G__working_out, rt::def(&SIG__working_out, vec![], self::_working_out));
    rt::gset(n::G__time_to_save, rt::def(&SIG__time_to_save, vec![], self::_time_to_save));
    rt::gset(n::G_AIM_FOR, rt::pattern(rt::k(K + 415), &V::Int(2))?);
    rt::gset(n::G__goal_from_user, rt::def(&SIG__goal_from_user, vec![], self::_goal_from_user));
    rt::gset(n::G__MONTHS, rt::k(K + 416).clone());
    rt::gset(n::G__named_month, rt::def(&SIG__named_month, vec![], self::_named_month));
    rt::gset(n::G__month_in, rt::def(&SIG__month_in, vec![], self::_month_in));
    rt::gset(n::G__save_goal, rt::def(&SIG__save_goal, vec![], self::_save_goal));
    rt::gset(n::G__MONEY_SUBJECT, rt::pattern(rt::k(K + 417), &V::Int(2))?);
    rt::gset(n::G__put_by, rt::def(&SIG__put_by, vec![], self::_put_by));
    rt::gset(n::G__share_of_pay, rt::def(&SIG__share_of_pay, vec![], self::_share_of_pay));
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 418).clone());
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 419).clone());
    rt::gset(n::G__GOING_RATE, rt::k(K + 420).clone());
    rt::gset(n::G__number, rt::def(&SIG__number, vec![], self::_number));
    rt::gset(n::G__pounds, rt::def(&SIG__pounds, vec![], self::_pounds));
    rt::gset(n::G__A_MONTH_NAMED, rt::pattern(rt::k(K + 421 /* \\b(?:this|next|every|each|a|the) month\\b|\\bmonthly\\b */), &V::Int(0))?);
    rt::gset(n::G__A_SUM_NAMED, rt::pattern(rt::k(K + 422 /* £|\\b\\d+\\b|\\bpounds?\\b|\\bquid\\b|\\btenner\\b|\\bfiver\\b */), &V::Int(0))?);
    rt::gset(n::G__A_THING_TO_COVER, rt::pattern(rt::k(K + 423), &V::Int(2))?);
    rt::gset(n::G__a_month_and_no_sum, rt::def(&SIG__a_month_and_no_sum, vec![], self::_a_month_and_no_sum));
    rt::gset(n::G_MAKE_IT_LAST, rt::k(K + 424).clone());
    rt::gset(n::G_MONEY_TO_COVER, rt::k(K + 425).clone());
    rt::gset(n::G__A_SPEND_ON_A_THING, rt::pattern(rt::k(K + 426), &V::Int(0))?);
    rt::gset(n::G__A_FOOD_WORD, rt::pattern(rt::k(K + 427), &V::Int(0))?);
    rt::gset(n::G__AN_OCCASION_OR_A_TREAT, rt::pattern(rt::k(K + 428), &V::Int(0))?);
    rt::gset(n::G__A_BIRTHDAY, rt::pattern(rt::k(K + 429 /* \\bbirthdays?\\b */), &V::Int(0))?);
    rt::gset(n::G__A_THIN_WEEK, rt::pattern(rt::k(K + 430), &V::Int(0))?);
    rt::gset(n::G__A_BIRTHDAY_WITH_LITTLE, rt::k(K + 431).clone());
    rt::gset(n::G__GIFT_BUDGET, rt::k(K + 432).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__A_CHILD, rt::pattern(rt::k(K + 433), &V::Int(0))?);
    rt::gset(n::G__a_gift_budget, rt::def(&SIG__a_gift_budget, vec![], self::_a_gift_budget));
    rt::gset(n::G__ASKS_FOR_SOMETHING_TO_DO, rt::pattern(rt::k(K + 434), &V::Int(0))?);
    rt::gset(n::G_NOT_SPENT_ON_FOOD, rt::k(K + 435).clone());
    rt::gset(n::G_ANOTHER_CURRENCY, rt::k(K + 436).clone());
    rt::gset(n::G__ASKS_WHAT_TO_COOK, rt::pattern(rt::k(K + 437), &V::Int(0))?);
    rt::gset(n::G__SAYS_NOTHING_AT_ALL, rt::pattern(rt::k(K + 438), &V::Int(0))?);
    rt::gset(n::G__A_TRIP, rt::pattern(rt::k(K + 439), &V::Int(0))?);
    rt::gset(n::G__A_STATED_BUDGET, rt::pattern(rt::k(K + 440), &V::Int(0))?);
    rt::gset(n::G__ASKS_THE_PRICE, rt::pattern(rt::k(K + 441), &V::Int(0))?);
    rt::gset(n::G__ASKS_HOW_LONG, rt::pattern(rt::k(K + 442), &V::Int(0))?);
    rt::gset(n::G__NO_MONEY, rt::pattern(rt::k(K + 443), &V::Int(0))?);
    rt::gset(n::G__CHEAP_DINNERS, rt::k(K + 444).clone());
    rt::gset(n::G__A_RECEIPT_QUESTION, rt::pattern(rt::k(K + 445), &V::Int(0))?);
    rt::gset(n::G__a_receipt_question, rt::def(&SIG__a_receipt_question, vec![], self::_a_receipt_question));
    rt::gset(n::G__CHEAP_WEEK, rt::add(&rt::add(rt::k(K + 446), &rt::g_checked(n::G__CHEAP_DINNERS, "_CHEAP_DINNERS")?)?, rt::k(K + 447))?);
    rt::gset(n::G__THE_FIGURE, rt::pattern(rt::k(K + 448), &V::Int(2))?);
    rt::gset(n::G__WORD_FIGURES, rt::k(K + 449).clone());
    rt::gset(n::G__SPANS, rt::k(K + 450).clone());
    rt::gset(n::G__DEADLINES, rt::k(K + 451).clone());
    rt::gset(n::G__WEEKDAYS, rt::k(K + 452).clone());
    rt::gset(n::G__A_MEAL, rt::pattern(rt::k(K + 453), &V::Int(0))?);
    rt::gset(n::G__A_HEADCOUNT, rt::pattern(rt::k(K + 454), &V::Int(0))?);
    rt::gset(n::G__HEAD_WORDS, rt::k(K + 455).clone());
    rt::gset(n::G__a_headcount_in, rt::def(&SIG__a_headcount_in, vec![], self::_a_headcount_in));
    rt::gset(n::G__money_to_last, rt::def(&SIG__money_to_last, vec![], self::_money_to_last));
    rt::gset(n::G__habit_cost, rt::def(&SIG__habit_cost, vec![], self::_habit_cost));
    rt::gset(n::G__comma, rt::def(&SIG__comma, vec![], self::_comma));
    rt::gset(n::G__DISH_COST_PORTION, rt::k(K + 456).clone());
    rt::gset(n::G__DISH_COST_WHOLE, rt::k(K + 457).clone());
    rt::gset(n::G__the_dish_named, rt::def(&SIG__the_dish_named, vec![], self::_the_dish_named));
    rt::gset(n::G__money, rt::def(&SIG__money, vec![], self::_money));
    rt::gset(n::G__dish_to_cook_cost, rt::def(&SIG__dish_to_cook_cost, vec![], self::_dish_to_cook_cost));
    rt::gset(n::G__goal_already_named, rt::def(&SIG__goal_already_named, vec![], self::_goal_already_named));
    rt::gset(n::G__rent_deposit, rt::def(&SIG__rent_deposit, vec![], self::_rent_deposit));
    rt::gset(n::G__A_GIFT_OR_A_PARTY, rt::pattern(rt::k(K + 458), &V::Int(0))?);
    rt::gset(n::G__not_a_gift, rt::def(&SIG__not_a_gift, vec![], self::_not_a_gift));
    rt::gset(n::G__retirement, rt::def(&SIG__retirement, vec![], self::_retirement));
    rt::gset(n::G__pension_choice, rt::def(&SIG__pension_choice, vec![], self::_pension_choice));
    rt::gset(n::G__budget_split, rt::def(&SIG__budget_split, vec![], self::_budget_split));
    rt::gset(n::G_PAY_OFF, rt::add(&V::tuple({ let mut l654: Vec<V> = Vec::new();
    for x655 in rt::iter(rt::k(K + 459))? {
    let v_thing = x655;
    l654.push(rt::rem(rt::k(K + 460 /* pay %s off */), &v_thing)?);
    }
l654 }), rt::k(K + 461))?);
    rt::gset(n::G_OR_SAVE, rt::k(K + 462).clone());
    rt::gset(n::G_MONEY_ALREADY_ON_A_CARD, rt::k(K + 463).clone());
    rt::gset(n::G_SPENT_UP, rt::k(K + 464).clone());
    rt::gset(n::G__DEBT_DUE, rt::pattern(rt::k(K + 465), &V::Int(0))?);
    rt::gset(n::G__A_DEBT, rt::pattern(rt::k(K + 466), &V::Int(0))?);
    rt::gset(n::G__A_DEBT_IS_DUE, rt::def(&SIG__A_DEBT_IS_DUE, vec![], self::_A_DEBT_IS_DUE));
    rt::gset(n::G__NO_SAVINGS, rt::k(K + 467).clone());
    rt::gset(n::G__A_SAVING_RATE, rt::pattern(rt::k(K + 468), &V::Int(2))?);
    rt::gset(n::G__A_RATE_FROM_INCOME, rt::pattern(rt::k(K + 469), &V::Int(2))?);
    rt::gset(n::G__GAP_SAYINGS, rt::k(K + 470).clone());
    rt::gset(n::G__the_rate_row_has_a_rate, rt::def(&SIG__the_rate_row_has_a_rate, vec![], self::_the_rate_row_has_a_rate));
    rt::gset(n::G__NO_SAVINGS_WRAPPER, rt::k(K + 471).clone());
    rt::gset(n::G__savings_gap, rt::def(&SIG__savings_gap, vec![], self::_savings_gap));
    rt::gset(n::G__CHARGED_A_THING, rt::pattern(rt::k(K + 472), &V::Int(2))?);
    rt::gset(n::G__PAYMENT_SAID, rt::pattern(rt::k(K + 473), &V::Int(2))?);
    rt::gset(n::G__a_payment_count, rt::def(&SIG__a_payment_count, vec![], self::_a_payment_count));
    rt::gset(n::G__SERVICING_A_DEBT, rt::pattern(rt::k(K + 474), &V::Int(0))?);
    rt::gset(n::G__ASKING_FOR_AN_OVERDRAFT, rt::k(K + 475).clone());
    rt::gset(n::G__a_purse_in_trouble, rt::def(&SIG__a_purse_in_trouble, vec![], self::_a_purse_in_trouble));
    rt::gset(n::G__a_debt_in_trouble, rt::def(&SIG__a_debt_in_trouble, vec![], self::_a_debt_in_trouble));
    rt::gset(n::G_MISSED_MORTGAGE, rt::k(K + 476).clone());
    rt::gset(n::G__missed_payment, rt::def(&SIG__missed_payment, vec![], self::_missed_payment));
    rt::gset(n::G__PAYMENT_ALREADY_MISSED, rt::k(K + 477).clone());
    rt::gset(n::G__money_trouble, rt::def(&SIG__money_trouble, vec![], self::_money_trouble));
    rt::gset(n::G__TILL_A_DAY, rt::pattern(rt::k(K + 478), &V::Int(2))?);
    rt::gset(n::G__DAY_NAMED, rt::pattern(rt::k(K + 479), &V::Int(2))?);
    rt::gset(n::G__WEEKDAYS, rt::k(K + 452).clone());
    rt::gset(n::G__till_when, rt::def(&SIG__till_when, vec![], self::_till_when));
    rt::gset(n::G__a_pound, rt::def(&SIG__a_pound, vec![], self::_a_pound));
    rt::gset(n::G__CHEAP_FOOD, rt::k(K + 480).clone());
    rt::gset(n::G__TWO_OF_US, rt::pattern(rt::k(K + 481), &V::Int(2))?);
    rt::gset(n::G__A_HOUSEHOLD, rt::pattern(rt::k(K + 482), &V::Int(2))?);
    rt::gset(n::G__A_STATED_SIZE, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 484).clone());
    rt::gset(n::G__A_COUNT, rt::k(K + 485).clone());
    rt::gset(n::G__the_mouths, rt::def(&SIG__the_mouths, vec![], self::_the_mouths));
    rt::gset(n::G__the_number, rt::def(&SIG__the_number, vec![], self::_the_number));
    rt::gset(n::G__A_WEEK_DAY_NAMED, rt::pattern(rt::k(K + 486), &V::Int(2))?);
    rt::gset(n::G__make_it_last, rt::def(&SIG__make_it_last, vec![], self::_make_it_last));
    rt::gset(n::G__PENSION_SAFE, rt::k(K + 487).clone());
    rt::gset(n::G__PENSION_MONEY_MOVED, rt::k(K + 488).clone());
    rt::gset(n::G__pension_scam, rt::def(&SIG__pension_scam, vec![], self::_pension_scam));
    rt::gset(n::G__council_tax, rt::def(&SIG__council_tax, vec![], self::_council_tax));
    rt::gset(n::G__FOOD, rt::pattern(rt::k(K + 489), &V::Int(0))?);
    rt::gset(n::G__HOME, rt::pattern(rt::k(K + 490), &V::Int(0))?);
    rt::gset(n::G__INCOME_COMPARISON, rt::pattern(rt::k(K + 491), &V::Int(0))?);
    rt::gset(n::G_SPLIT_BILL_REPLY, rt::k(K + 492).clone());
    rt::gset(n::G__split_bill, rt::def(&SIG__split_bill, vec![], self::_split_bill));
    rt::gset(n::G__split_costs, rt::def(&SIG__split_costs, vec![], self::_split_costs));
    rt::gset(n::G_CREDIT_SCORE_IS, rt::k(K + 493).clone());
    rt::gset(n::G_CREDIT_SCORE_GOOD, rt::k(K + 494).clone());
    rt::gset(n::G_CREDIT_SCORE_MISSED, rt::k(K + 495).clone());
    rt::gset(n::G__SHARED_RIDE, rt::pattern(rt::k(K + 496), &V::Int(0))?);
    rt::gset(n::G__SHARED_FUEL, rt::pattern(rt::k(K + 497), &V::Int(0))?);
    rt::gset(n::G__SHARED_STAY, rt::pattern(rt::k(K + 498), &V::Int(0))?);
    rt::gset(n::G__SHARED_TRIP, rt::pattern(rt::k(K + 499), &V::Int(0))?);
    rt::gset(n::G__SHARED_GIFT, rt::pattern(rt::k(K + 500), &V::Int(0))?);
    rt::gset(n::G__SPLIT_ASK, rt::pattern(rt::k(K + 501), &V::Int(0))?);
    rt::gset(n::G__ASKING_IF_EXPECTED, rt::pattern(rt::k(K + 502), &V::Int(0))?);
    rt::gset(n::G__share_a_cost, rt::def(&SIG__share_a_cost, vec![], self::_share_a_cost));
    rt::gset(n::G__shares_a_cost, rt::def(&SIG__shares_a_cost, vec![], self::_shares_a_cost));
    rt::gset(n::G_CREDIT_SCORE_STEPS, rt::k(K + 503).clone());
    rt::gset(n::G_CREDIT_SCORE_UP, rt::k(K + 504).clone());
    rt::gset(n::G_CREDIT_SCORE_DROP, rt::k(K + 505).clone());
    rt::gset(n::G__credit_score, rt::def(&SIG__credit_score, vec![], self::_credit_score));
    rt::gset(n::G__DEBT_PLAN_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 506 /* dro */).clone(), rt::pattern(rt::k(K + 507 /* \\b(?:debt relief orders?|debt relief|dros?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 508 /* trust deed */).clone(), rt::pattern(rt::k(K + 509 /* \\b(?:protected trust deeds?|trust deeds?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 510 /* iva */).clone(), rt::pattern(rt::k(K + 511 /* \\b(?:ivas?|individual voluntary arrangements?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 512 /* das */).clone(), rt::pattern(rt::k(K + 513 /* \\b(?:debt arrangement schemes?)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 514 /* dmp */).clone(), rt::pattern(rt::k(K + 515), &V::Int(0))?])]));
    rt::gset(n::G__DEBT_PLANS, rt::k(K + 516).clone());
    rt::gset(n::G__debt_plans, rt::def(&SIG__debt_plans, vec![], self::_debt_plans));
    rt::gset(n::G__WINDFALL_PLAN, rt::k(K + 517).clone());
    rt::gset(n::G__SMALL_SUM, V::Int(300));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__windfall_plan, rt::def(&SIG__windfall_plan, vec![], self::_windfall_plan));
    rt::gset(n::G__BORROW_ANSWER, rt::k(K + 518).clone());
    rt::gset(n::G__MONEY_IN_A_BORROW_LINE, rt::k(K + 519).clone());
    rt::gset(n::G__borrow_how, rt::def(&SIG__borrow_how, vec![], self::_borrow_how));
    rt::gset(n::G__ALREADY_BUYING, rt::k(K + 520).clone());
    rt::gset(n::G__STILL_SAVING, rt::k(K + 521).clone());
    rt::gset(n::G__FIRST_HOME_STEPS, rt::k(K + 522).clone());
    rt::gset(n::G__FIRST_HOME_STEPS_SAVING, rt::k(K + 523).clone());
    rt::gset(n::G__HOUSE_JOB_WORDS, rt::k(K + 524).clone());
    rt::gset(n::G__HOUSE_BUYING_WORDS, rt::k(K + 525).clone());
    rt::gset(n::G__not_a_job_on_the_house, rt::def(&SIG__not_a_job_on_the_house, vec![], self::_not_a_job_on_the_house));
    rt::gset(n::G__first_home_steps, rt::def(&SIG__first_home_steps, vec![], self::_first_home_steps));
    rt::gset(n::G__GIFT_FROM_WORK, rt::k(K + 526).clone());
    rt::gset(n::G__GIFT_ARRIVES, rt::k(K + 527).clone());
    rt::gset(n::G__the_tax_on_a_gift, rt::def(&SIG__the_tax_on_a_gift, vec![], self::_the_tax_on_a_gift));
    rt::gset(n::G__pip_the_benefit, rt::def(&SIG__pip_the_benefit, vec![], self::_pip_the_benefit));
    rt::gset(n::G__WHAT_INHERITANCE_TAX_IS, rt::k(K + 528).clone());
    rt::gset(n::G__DEBT_FIRST, rt::b(B::frozenset, &[rt::k(K + 529).clone()], &[])?);
    rt::gset(n::G__DEBT_THIRD, rt::b(B::frozenset, &[rt::k(K + 530).clone()], &[])?);
    rt::gset(n::G__DEBT_OWING, rt::b(B::frozenset, &[rt::k(K + 531).clone()], &[])?);
    rt::gset(n::G__DEBT_OWED, rt::b(B::frozenset, &[rt::k(K + 532).clone()], &[])?);
    rt::gset(n::G__DEBT_ME, rt::b(B::frozenset, &[rt::k(K + 533).clone()], &[])?);
    rt::gset(n::G_a_debt_that_runs_one_way, rt::def(&SIG_a_debt_that_runs_one_way, vec![], self::a_debt_that_runs_one_way));
    rt::gset(n::G__THE_DEBTOR_SCRIPT, rt::k(K + 534).clone());
    rt::gset(n::G__THE_CHASE_SCRIPT, rt::k(K + 535).clone());
    rt::gset(n::G__the_debt_answer, rt::def(&SIG__the_debt_answer, vec![], self::_the_debt_answer));
    rt::gset(n::G__the_inheritance_tax, rt::def(&SIG__the_inheritance_tax, vec![], self::_the_inheritance_tax));
    rt::gset(n::G__a_claim_that_asks_for_money_first, rt::def(&SIG__a_claim_that_asks_for_money_first, vec![], self::_a_claim_that_asks_for_money_first));
    rt::gset(n::G__CASH_ON_HAND, rt::pattern(rt::k(K + 536), &V::Int(2))?);
    rt::gset(n::G__CASH_REFUSED, rt::pattern(rt::k(K + 537), &V::Int(2))?);
    rt::gset(n::G__no_place_named, rt::def(&SIG__no_place_named, vec![], self::_no_place_named));
    rt::gset(n::G__cash_or_card, rt::def(&SIG__cash_or_card, vec![], self::_cash_or_card));
    rt::gset(n::G_NOT_PAID, rt::k(K + 538).clone());
    rt::gset(n::G_A_SUPPLIED_THING, rt::pattern(rt::k(K + 539), &V::Int(2))?);
    rt::gset(n::G_A_SUPPLY_STOPPED, rt::pattern(rt::k(K + 540), &V::Int(2))?);
    rt::gset(n::G__a_bill_and_not_a_person, rt::def(&SIG__a_bill_and_not_a_person, vec![], self::_a_bill_and_not_a_person));
    rt::gset(n::G_PAID_AND_CUT_OFF_REPLY, rt::k(K + 541).clone());
    rt::gset(n::G__ENERGY_WANTS_THE_VERDICT, rt::b(B::frozenset, &[rt::k(K + 542).clone()], &[])?);
    rt::gset(n::G__ENERGY_VERDICT, rt::k(K + 543).clone());
    rt::gset(n::G__ENERGY_EXPLANATION, rt::k(K + 544).clone());
    rt::gset(n::G__energy_tariff, rt::def(&SIG__energy_tariff, vec![], self::_energy_tariff));
    rt::gset(n::G__NOT_THE_TAX_OFFICES_REFUND, rt::b(B::frozenset, &[rt::k(K + 545).clone()], &[])?);
    rt::gset(n::G__THE_TAX_OFFICE, rt::b(B::frozenset, &[rt::k(K + 546).clone()], &[])?);
    rt::gset(n::G__a_refund_the_tax_office_sent, rt::def(&SIG__a_refund_the_tax_office_sent, vec![], self::_a_refund_the_tax_office_sent));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i656: Vec<V> = Vec::new();
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 547 /* cash-or-card */).clone(), rt::k(K + 548).clone(), rt::g(n::G__cash_or_card), rt::k(K + 549).clone(), V::Int(0), rt::k(K + 550).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__no_place_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 551 /* save-goal-time */).clone(), rt::k(K + 552).clone(), rt::g(n::G__time_to_save), rt::k(K + 553).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_rate_row_has_a_rate), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 554 /* budget-split */).clone(), rt::k(K + 555).clone(), rt::g(n::G__budget_split), rt::k(K + 556).clone(), V::Int(1), rt::k(K + 557).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 558 /* save-for-a-thing */).clone(), rt::k(K + 559).clone(), rt::g(n::G__save_goal), rt::k(K + 560).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* save-goal */).clone(), rt::k(K + 562).clone(), rt::g(n::G__save_goal), rt::k(K + 563).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 564 /* missed-payment */).clone(), rt::k(K + 565).clone(), rt::g(n::G__missed_payment), rt::k(K + 566).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 567 /* money-trouble */).clone(), rt::k(K + 568).clone(), rt::g(n::G__money_trouble), rt::add(rt::k(K + 569), &rt::g_checked(n::G_MONEY_ALREADY_ON_A_CARD, "MONEY_ALREADY_ON_A_CARD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_purse_in_trouble), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* save-small-salary */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::k(K + 573).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 574 /* make-it-last */).clone(), rt::k(K + 575).clone(), rt::g(n::G__make_it_last), rt::k(K + 576).clone(), V::Int(3), rt::k(K + 577).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 578 /* emergency-fund */).clone(), rt::k(K + 579).clone(), rt::k(K + 580).clone(), rt::k(K + 581).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 582 /* savings-gap */).clone(), V::tuple(vec![rt::g_checked(n::G__NO_SAVINGS, "_NO_SAVINGS")?, rt::g_checked(n::G__NO_SAVINGS_WRAPPER, "_NO_SAVINGS_WRAPPER")?]), rt::g(n::G__savings_gap), rt::k(K + 583).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 584 /* save-goal-week */).clone(), rt::k(K + 585).clone(), rt::g(n::G__put_by), V::tuple({ let mut i657: Vec<V> = Vec::new();
i657.push(rt::k(K + 586 /* by 30 */).clone());
i657.push(rt::k(K + 587 /* by 40 */).clone());
i657.push(rt::k(K + 588 /* by 50 */).clone());
i657.push(rt::k(K + 589 /* by 35 */).clone());
i657.push(rt::k(K + 590 /* by 25 */).clone());
i657.push(rt::k(K + 591 /* by 45 */).clone());
i657.push(rt::k(K + 592 /* by 55 */).clone());
i657.push(rt::k(K + 593 /* my age */).clone());
i657.push(rt::k(K + 594 /* behind */).clone());
i657.push(rt::k(K + 595 /* on track */).clone());
i657.push(rt::k(K + 596 /* coffee */).clone());
i657.push(rt::k(K + 597 /* latte */).clone());
i657.push(rt::k(K + 598 /* lunch */).clone());
i657.push(rt::k(K + 599 /* lunches */).clone());
i657.push(rt::k(K + 600 /* sandwich */).clone());
i657.push(rt::k(K + 601 /* meal deal */).clone());
i657.push(rt::k(K + 602 /* takeaway */).clone());
i657.push(rt::k(K + 603 /* takeaways */).clone());
i657.push(rt::k(K + 604 /* pint */).clone());
i657.push(rt::k(K + 605 /* pints */).clone());
i657.push(rt::k(K + 606 /* beer */).clone());
i657.push(rt::k(K + 607 /* cigarettes */).clone());
i657.push(rt::k(K + 608 /* fags */).clone());
i657.push(rt::k(K + 609 /* smoking */).clone());
i657.push(rt::k(K + 610 /* smoke */).clone());
i657.push(rt::k(K + 611 /* vape */).clone());
i657.push(rt::k(K + 612 /* snack */).clone());
i657.push(rt::k(K + 613 /* snacks */).clone());
i657.push(rt::k(K + 614 /* food */).clone());
i657.push(rt::k(K + 615 /* groceries */).clone());
i657.push(rt::k(K + 616 /* weekly shop */).clone());
i657.push(rt::k(K + 617 /* budget for food */).clone());
i657.push(rt::k(K + 618 /* days a week */).clone());
i657.push(rt::k(K + 619 /* times a week */).clone());
i657.push(rt::k(K + 620 /* should i run */).clone());
i657.push(rt::k(K + 621 /* should i be running */).clone());
i657.push(rt::k(K + 622 /* how many days */).clone());
i657.push(rt::k(K + 623 /* how often */).clone());
i657.push(rt::k(K + 624 /* pack */).clone());
i657.push(rt::k(K + 625 /* packing */).clone());
i657.push(rt::k(K + 626 /* packed */).clone());
i657.push(rt::k(K + 627 /* luggage */).clone());
i657.push(rt::k(K + 628 /* suitcase */).clone());
i657.push(rt::k(K + 629 /* carry on */).clone());
i657.push(rt::k(K + 630 /* hand bag */).clone());
i657.push(rt::k(K + 631 /* flight */).clone());
i657.push(rt::k(K + 632 /* fly */).clone());
i657.push(rt::k(K + 633 /* travel */).clone());
i657.push(rt::k(K + 634 /* abroad */).clone());
i657.push(rt::k(K + 635 /* wear */).clone());
i657.push(rt::k(K + 636 /* outfit */).clone());
i657.push(rt::k(K + 637 /* kit list */).clone());
i657.push(rt::k(K + 638 /* bring */).clone());
i657.push(rt::k(K + 639 /* bringing */).clone());
i657.push(rt::k(K + 640 /* brought */).clone());
i657.push(rt::k(K + 641 /* what should i take */).clone());
i657.push(rt::k(K + 642 /* what to take */).clone());
i657.push(rt::k(K + 643 /* what do i take */).clone());
i657.push(rt::k(K + 644 /* take with */).clone());
i657.push(rt::k(K + 645 /* what should i bring */).clone());
i657.push(rt::k(K + 646 /* what to bring */).clone());
i657.push(rt::k(K + 647 /* what do i bring */).clone());
i657.push(rt::k(K + 648 /* what do i need to bring */).clone());
i657.push(rt::k(K + 649 /* train */).clone());
i657.push(rt::k(K + 650 /* training */).clone());
i657.push(rt::k(K + 651 /* walk */).clone());
i657.push(rt::k(K + 652 /* walking */).clone());
i657.push(rt::k(K + 653 /* run */).clone());
i657.push(rt::k(K + 654 /* running */).clone());
i657.push(rt::k(K + 655 /* gym */).clone());
i657.push(rt::k(K + 656 /* exercise */).clone());
i657.push(rt::k(K + 657 /* swim */).clone());
i657.push(rt::k(K + 658 /* swimming */).clone());
i657.push(rt::k(K + 659 /* drink */).clone());
i657.push(rt::k(K + 660 /* drinking */).clone());
i657.push(rt::k(K + 661 /* water */).clone());
i657.push(rt::k(K + 662 /* learn */).clone());
i657.push(rt::k(K + 663 /* learning */).clone());
i657.push(rt::k(K + 664 /* language */).clone());
i657.push(rt::k(K + 665 /* languages */).clone());
i657.push(rt::k(K + 666 /* lessons */).clone());
i657.push(rt::k(K + 667 /* night shift */).clone());
i657.push(rt::k(K + 668 /* night shifts */).clone());
i657.push(rt::k(K + 669 /* nights */).clone());
i657.push(rt::k(K + 670 /* shift */).clone());
i657.push(rt::k(K + 671 /* shifts */).clone());
i657.push(rt::k(K + 672 /* study */).clone());
i657.push(rt::k(K + 673 /* studying */).clone());
i657.push(rt::k(K + 674 /* revision */).clone());
i657.push(rt::k(K + 675 /* screen time */).clone());
i657.push(rt::k(K + 676 /* episodes */).clone());
i657.push(rt::k(K + 677 /* spending money */).clone());
i657.push(rt::k(K + 678 /* holiday money */).clone());
i657.push(rt::k(K + 679 /* currency */).clone());
i657.push(rt::k(K + 680 /* euros */).clone());
i657.push(rt::k(K + 681 /* dollars */).clone());
i657.push(rt::k(K + 682 /* take out */).clone());
i657.push(rt::k(K + 683 /* to spend */).clone());
i657.push(rt::k(K + 684 /* spend a week */).clone());
i657.push(rt::k(K + 685 /* spend each week */).clone());
i657.push(rt::k(K + 686 /* week in */).clone());
i657.push(rt::k(K + 687 /* withdraw */).clone());
i657.push(rt::k(K + 688 /* withdrawal */).clone());
i657.push(rt::g_checked(n::G__BODY, "_BODY")?); i657 }), V::Int(0), rt::k(K + 689).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 690 /* currency-conversion */).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), V::Int(0), rt::k(K + 694).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* track-spending */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 698 /* lifetime-isa */).clone(), rt::k(K + 699).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 702 /* isa */).clone(), rt::k(K + 703).clone(), rt::g(n::G__isa), rt::k(K + 704).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 705 /* pension-or-savings */).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone(), rt::k(K + 708).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* savings-or-investing */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 713 /* savings-tax */).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 717 /* where-savings-go */).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 721 /* savings-account */).clone(), rt::k(K + 722).clone(), rt::k(K + 723).clone(), rt::k(K + 724).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 725 /* savings-not-growing */).clone(), rt::k(K + 726).clone(), rt::k(K + 727).clone(), rt::k(K + 728).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 729 /* credit-vs-debit */).clone(), rt::k(K + 730).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 733 /* card-rate */).clone(), rt::k(K + 734).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 737 /* credit-card-debt */).clone(), rt::k(K + 738).clone(), rt::g(n::G__card_payoff), rt::add(rt::k(K + 739), &rt::g_checked(n::G_MONEY_ALREADY_ON_A_CARD, "MONEY_ALREADY_ON_A_CARD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 740 /* consolidate-loan */).clone(), rt::k(K + 741).clone(), rt::g(n::G__pay_off), rt::k(K + 742).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 743 /* balance-transfer */).clone(), rt::k(K + 744).clone(), rt::k(K + 745).clone(), rt::g_checked(n::G_MONEY_ALREADY_ON_A_CARD, "MONEY_ALREADY_ON_A_CARD")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 746 /* overdraft-basics */).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), rt::k(K + 749).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 750 /* overdraft */).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 753 /* first-credit-card */).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), rt::k(K + 756).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* credit-score */).clone(), rt::k(K + 758).clone(), rt::g(n::G__credit_score), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* pay-later */).clone(), rt::k(K + 760).clone(), rt::k(K + 761).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 762 /* student-loan */).clone(), rt::k(K + 763).clone(), rt::k(K + 764).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 765 /* grant-not-a-loan */).clone(), rt::k(K + 766).clone(), rt::k(K + 767).clone(), rt::k(K + 768).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 769 /* free-money-advice */).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), V::Int(0), rt::k(K + 773).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 774 /* debt-priority */).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), rt::k(K + 777).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 778 /* debt-plans */).clone(), rt::k(K + 779).clone(), rt::g(n::G__debt_plans), rt::k(K + 780).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* overpay */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_PAY_OFF, "PAY_OFF")?, &rt::g_checked(n::G_OR_SAVE, "OR_SAVE")?)?, rt::k(K + 782).clone()]), rt::g(n::G__pay_off), rt::k(K + 783).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 784 /* interest-compounding */).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 787 /* pay-yourself-first */).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), rt::k(K + 790).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 791 /* cut-first */).clone(), rt::k(K + 792).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 795 /* cook-vs-takeaway */).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 799 /* dish-cost */).clone(), rt::k(K + 800).clone(), rt::g(n::G__dish_to_cook_cost), rt::k(K + 801).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 802 /* teach-kids-money */).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 806 /* impulse-buying */).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), V::Int(0), rt::k(K + 810).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 811 /* takeaway-habit */).clone(), rt::k(K + 812).clone(), rt::g(n::G__habit_plan), rt::k(K + 813).clone(), V::Int(0), rt::k(K + 814).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* spend-too-much */).clone(), rt::k(K + 816).clone(), rt::g(n::G__over_spending), rt::k(K + 817).clone(), V::Int(1), rt::k(K + 818).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 819 /* pay-no-budget */).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 823 /* payday-loans */).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* money-arguments */).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 831 /* price-per-unit */).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 835 /* money-and-partner */).clone(), rt::k(K + 836).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool((!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?) && !rt::truthy(&self::_a_manners_question_not_a_home_split(&[v_reading.clone()])?))))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 839 /* separating-money */).clone(), rt::k(K + 840).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 843 /* chip-in */).clone(), rt::k(K + 844).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 847 /* split-bill */).clone(), rt::k(K + 848).clone(), rt::g(n::G__split_bill), rt::k(K + 849).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 850 /* share-a-cost */).clone(), rt::k(K + 851).clone(), rt::g(n::G__share_a_cost), rt::k(K + 852).clone(), V::Int(1), rt::k(K + 853).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__shares_a_cost), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 854 /* card-declined */).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), rt::k(K + 857).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 858 /* card-on-transport */).clone(), rt::k(K + 859).clone(), rt::k(K + 860).clone(), rt::k(K + 861).clone(), V::Int(2), rt::k(K + 862).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 863 /* gift-budget */).clone(), rt::k(K + 864).clone(), rt::g(n::G__a_gift_budget), rt::k(K + 865).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 866 /* tax-on-a-gift */).clone(), rt::k(K + 867).clone(), rt::g(n::G__the_tax_on_a_gift), rt::k(K + 868).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 869 /* cash-vs-card */).clone(), rt::k(K + 870).clone(), rt::k(K + 871).clone(), rt::k(K + 872).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 873 /* energy-tariff */).clone(), rt::k(K + 874).clone(), rt::g(n::G__energy_tariff), rt::k(K + 875).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* energy-cost */).clone(), rt::k(K + 877).clone(), rt::k(K + 878).clone(), rt::k(K + 879).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 880 /* energy-unit-rate */).clone(), rt::k(K + 881).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 884 /* warm-home-discount */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 888 /* winter-fuel */).clone(), rt::k(K + 889).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 892 /* cold-weather-payment */).clone(), rt::k(K + 893).clone(), rt::k(K + 894).clone(), rt::k(K + 891).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 895 /* standing-charge */).clone(), rt::k(K + 896).clone(), rt::k(K + 897).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 898 /* habit-cost */).clone(), rt::k(K + 899).clone(), rt::g(n::G__habit_cost), rt::k(K + 900).clone(), V::Int(0), rt::k(K + 901).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 902 /* water-bill */).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone(), rt::k(K + 905).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 906 /* bill-dispute */).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), V::Int(1), rt::k(K + 910).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 911 /* council-tax */).clone(), rt::k(K + 912).clone(), rt::g(n::G__council_tax), rt::k(K + 913).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 914 /* rent-deposit */).clone(), rt::k(K + 915).clone(), rt::g(n::G__rent_deposit), rt::k(K + 916).clone(), V::Int(2), rt::k(K + 917).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* rent-vs-buy */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::k(K + 921).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 922 /* first-home-steps */).clone(), rt::k(K + 923).clone(), rt::g(n::G__first_home_steps), rt::k(K + 924).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_job_on_the_house), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 925 /* offer-on-a-house */).clone(), rt::k(K + 926).clone(), rt::k(K + 927).clone(), rt::k(K + 928).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 929 /* house-deposit */).clone(), rt::k(K + 930).clone(), rt::g(n::G__house_deposit), rt::k(K + 931).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 932 /* shared-ownership */).clone(), rt::k(K + 933).clone(), rt::k(K + 934).clone(), rt::k(K + 935).clone(), V::Int(0), rt::k(K + 936).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 937 /* help-to-buy */).clone(), rt::k(K + 938).clone(), rt::k(K + 939).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 940).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 941 /* buying-costs */).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone(), rt::k(K + 944).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 945 /* mortgage-afford */).clone(), rt::k(K + 946).clone(), rt::g(n::G__mortgage_afford), rt::k(K + 947).clone(), V::Int(2), rt::k(K + 948).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 949 /* mortgage-basics */).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), rt::k(K + 952).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 953 /* remortgage */).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 956 /* mortgage-offer-validity */).clone(), rt::k(K + 957).clone(), rt::k(K + 958).clone(), rt::k(K + 959).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 960 /* fix-or-track */).clone(), rt::k(K + 961).clone(), rt::k(K + 962).clone(), rt::k(K + 963).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 964 /* mortgage-rejected */).clone(), rt::k(K + 965).clone(), rt::k(K + 966).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 967 /* mortgage-broker */).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* savings-by-age */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* home-insurance */).clone(), rt::k(K + 975).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 978 /* life-insurance */).clone(), rt::k(K + 979).clone(), rt::k(K + 980).clone(), rt::k(K + 981).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 982 /* car-insurance */).clone(), rt::k(K + 983).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 986 /* car-insurance-minimum */).clone(), rt::k(K + 987).clone(), rt::k(K + 988).clone(), rt::k(K + 989).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 990 /* breakdown-cover */).clone(), rt::k(K + 991).clone(), rt::k(K + 992).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 993 /* tax-return */).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), rt::k(K + 996).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 997 /* selling-second-hand */).clone(), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::k(K + 1000).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1001 /* payslip */).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), rt::k(K + 1004).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_customs_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1005 /* payslip-copy */).clone(), rt::k(K + 1006).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1009 /* tax-code */).clone(), rt::k(K + 1010).clone(), rt::k(K + 1011).clone(), rt::k(K + 1012).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1013 /* pension */).clone(), rt::k(K + 1014).clone(), rt::g(n::G__pension), rt::k(K + 1015).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1016 /* retire-how-much */).clone(), rt::k(K + 1017).clone(), rt::g(n::G__retirement), rt::k(K + 1018).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_gift), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1019 /* pension-taking */).clone(), rt::k(K + 1020).clone(), rt::g(n::G__pension_choice), rt::k(K + 1021).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1022 /* pension-tax */).clone(), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* pension-on-death */).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* invest-starter */).clone(), rt::k(K + 1031).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1034 /* sell-shares */).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1038 /* make-a-will */).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone(), rt::k(K + 1041).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1042 /* freelance-rate */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1045 /* lend-family */).clone(), rt::k(K + 1046).clone(), rt::k(K + 1047).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* owe-family */).clone(), rt::k(K + 1049).clone(), rt::g(n::G__the_debt_answer), rt::k(K + 1050).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1051 /* payment-holiday */).clone(), rt::k(K + 1052).clone(), rt::k(K + 1053).clone(), rt::k(K + 1054).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1055 /* cant-pay */).clone(), V::tuple(vec![rt::add(rt::k(K + 1056), &rt::g_checked(n::G_NOT_PAID, "NOT_PAID")?)?, rt::k(K + 1057).clone()]), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_figure_for_a_plan_is_not_a_debt), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1060 /* money-to-last */).clone(), V::tuple(vec![rt::g_checked(n::G_MAKE_IT_LAST, "MAKE_IT_LAST")?, rt::g_checked(n::G_MONEY_TO_COVER, "MONEY_TO_COVER")?]), rt::g(n::G__money_to_last), rt::add(&rt::g_checked(n::G_NOT_SPENT_ON_FOOD, "NOT_SPENT_ON_FOOD")?, &rt::g_checked(n::G_ANOTHER_CURRENCY, "ANOTHER_CURRENCY")?)?, V::Int(2), rt::k(K + 1061).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_month_and_no_sum), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1062 /* food-bill */).clone(), rt::k(K + 1063).clone(), rt::g(n::G__food_bill), rt::k(K + 1064).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1065 /* car-lease-or-buy */).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), rt::k(K + 1068).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_car_or_a_deal), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1069 /* car-running-costs */).clone(), rt::k(K + 1070).clone(), rt::g(n::G__car_running_cost), rt::k(K + 1071).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1072 /* warranty-rights */).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), rt::k(K + 1075).clone(), V::Int(0), rt::k(K + 1076).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 271 /* refund */).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_receipt_question(&[v_u.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1080 /* cant-afford-a-bill */).clone(), rt::k(K + 1081).clone(), rt::g_checked(n::G_PAID_AND_CUT_OFF_REPLY, "PAID_AND_CUT_OFF_REPLY")?, rt::k(K + 1082).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1083 /* stopping-paying */).clone(), rt::k(K + 1084).clone(), rt::g_checked(n::G_PAID_AND_CUT_OFF_REPLY, "PAID_AND_CUT_OFF_REPLY")?, rt::k(K + 1085).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bill_and_not_a_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1086 /* paying-a-bill */).clone(), rt::k(K + 1087).clone(), rt::k(K + 1088).clone(), rt::k(K + 1089).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1090 /* pay-on-time */).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), rt::k(K + 1093).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1094 /* standing-order-vs-direct-debit */).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), rt::k(K + 1097).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1098 /* standing-order-stop */).clone(), rt::k(K + 1099).clone(), rt::k(K + 1100).clone(), rt::k(K + 1101).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1102 /* direct-debit-change */).clone(), rt::k(K + 1103).clone(), rt::k(K + 1104).clone(), rt::k(K + 1105).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1106 /* payment-bounced */).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), rt::k(K + 1109).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1110 /* card-chargeback */).clone(), rt::k(K + 1111).clone(), rt::k(K + 1112).clone(), rt::k(K + 1113).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1114 /* small-claims-online */).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), rt::k(K + 1117).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1118 /* hotel-complaint */).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), rt::k(K + 1121).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::consumer::n::G__a_hotel_room_or_no_home), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1122 /* damaged-on-delivery */).clone(), rt::k(K + 1123).clone(), rt::k(K + 1124).clone(), rt::k(K + 1125).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1126 /* refund-refused */).clone(), rt::k(K + 1127).clone(), rt::k(K + 1128).clone(), rt::k(K + 1129).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1130 /* wedding-budget */).clone(), rt::k(K + 1131).clone(), rt::k(K + 1132).clone(), rt::k(K + 1133).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1134 /* save-for-kids */).clone(), rt::k(K + 1135).clone(), rt::k(K + 1136).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* rent-afford */).clone(), rt::k(K + 1138).clone(), rt::k(K + 1139).clone(), rt::k(K + 1140).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_plan_and_no_trouble), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1141 /* eviction-notice */).clone(), rt::k(K + 1142).clone(), rt::k(K + 1143).clone(), rt::k(K + 1144).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1145 /* landlord-visit */).clone(), rt::k(K + 1146).clone(), rt::k(K + 1147).clone(), rt::k(K + 1148).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1149 /* rent-arrears */).clone(), V::tuple(vec![rt::k(K + 1150).clone(), rt::add(&rt::add(rt::k(K + 1151), &rt::g_checked(n::G_NOT_PAID, "NOT_PAID")?)?, rt::k(K + 1152))?]), rt::k(K + 1153).clone(), rt::k(K + 1154).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_figure_for_a_plan_is_not_a_debt), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1155 /* joint-mortgage-after-separation */).clone(), rt::k(K + 1156).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1159 /* ex-will-not-pay-the-bills */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), rt::k(K + 1162).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1163 /* joint-account-after-a-split */).clone(), rt::k(K + 1164).clone(), rt::k(K + 1165).clone(), rt::k(K + 1166).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1167 /* tenant-who-stops-paying */).clone(), rt::k(K + 1168).clone(), rt::k(K + 1169).clone(), rt::k(K + 1170).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1171 /* loan-shark */).clone(), rt::k(K + 1172).clone(), rt::k(K + 1173).clone(), rt::k(K + 1174).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1175 /* bailiff */).clone(), rt::k(K + 1176).clone(), rt::k(K + 1177).clone(), rt::k(K + 1178).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1179 /* gambling */).clone(), rt::k(K + 1180).clone(), rt::k(K + 1181).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1182 /* prepayment-meter */).clone(), rt::k(K + 1183).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1186 /* school-costs */).clone(), rt::k(K + 1187).clone(), rt::k(K + 1188).clone(), rt::k(K + 1189).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1190 /* food-bank */).clone(), rt::k(K + 1191).clone(), rt::k(K + 1192).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1193 /* ring-cost */).clone(), rt::k(K + 1194).clone(), rt::k(K + 1195).clone(), rt::k(K + 1196).clone(), V::Int(1), rt::k(K + 1197).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1198 /* national-insurance */).clone(), rt::k(K + 1199).clone(), rt::k(K + 1200).clone(), rt::k(K + 1201).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1202 /* ni-rate */).clone(), rt::k(K + 1203).clone(), rt::k(K + 1204).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1205 /* ni-number */).clone(), rt::k(K + 1206).clone(), rt::k(K + 1207).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1208 /* voluntary-ni */).clone(), rt::k(K + 1209).clone(), rt::k(K + 1210).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1211 /* split-house */).clone(), rt::k(K + 1212).clone(), rt::k(K + 1213).clone(), rt::k(K + 1214).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_manners_question_not_a_home_split(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1215 /* payment-jumped */).clone(), rt::k(K + 1216).clone(), rt::k(K + 1217).clone(), rt::k(K + 1218).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1219 /* p45 */).clone(), rt::k(K + 1220).clone(), rt::k(K + 1221).clone(), rt::k(K + 1222).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1223 /* p60 */).clone(), rt::k(K + 1224).clone(), rt::k(K + 1225).clone(), rt::k(K + 1226).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1227 /* tax-on-a-rise */).clone(), rt::k(K + 1228).clone(), rt::k(K + 1229).clone(), rt::k(K + 1230).clone(), V::Int(0), rt::k(K + 1231).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1232 /* bill-went-up */).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), rt::k(K + 1235).clone(), V::Int(0), rt::k(K + 1236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1237 /* tax-return-deadline */).clone(), rt::k(K + 1238).clone(), rt::k(K + 1239).clone(), rt::k(K + 1240).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1241 /* card-in-the-machine */).clone(), rt::k(K + 1242).clone(), rt::k(K + 1243).clone(), rt::k(K + 1244).clone(), V::Int(2), rt::k(K + 1245).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1246 /* card-fraud */).clone(), rt::k(K + 1247).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1250 /* frozen-account */).clone(), rt::k(K + 1251).clone(), rt::k(K + 1252).clone(), rt::k(K + 1253).clone(), V::Int(2), rt::k(K + 1254).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1255 /* investment-scam */).clone(), rt::k(K + 1256).clone(), rt::k(K + 1257).clone(), rt::k(K + 1258).clone(), V::Int(3), rt::k(K + 1259).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1260 /* student-finance-apply */).clone(), rt::k(K + 1261).clone(), rt::k(K + 1262).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1263 /* rent-rise */).clone(), rt::k(K + 1264).clone(), rt::k(K + 1265).clone(), rt::k(K + 1266).clone(), V::Int(0), rt::k(K + 1267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1268 /* paid-weekly */).clone(), rt::k(K + 1269).clone(), rt::k(K + 1270).clone(), rt::k(K + 1271).clone(), V::Int(0), rt::k(K + 1272).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1273 /* wfh-tax */).clone(), rt::k(K + 1274).clone(), rt::k(K + 1275).clone(), rt::k(K + 1276).clone(), V::Int(0), rt::k(K + 1277).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1278 /* pip-payment */).clone(), rt::k(K + 1279).clone(), rt::k(K + 1280).clone(), rt::k(K + 1281).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__pip_the_benefit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1282 /* claim-benefits */).clone(), rt::k(K + 1283).clone(), rt::k(K + 1284).clone(), rt::k(K + 1285).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1286 /* take-home-pay */).clone(), rt::k(K + 1287).clone(), rt::g(n::G__take_home), rt::k(K + 1288).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1289 /* two-jobs-tax */).clone(), rt::k(K + 1290).clone(), rt::k(K + 1291).clone(), rt::k(K + 1292).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1293 /* personal-allowance */).clone(), rt::k(K + 1294).clone(), rt::k(K + 1295).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1296).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1297 /* tax-rebate */).clone(), rt::k(K + 1298).clone(), rt::k(K + 1299).clone(), rt::k(K + 1300).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1301 /* tax-refund-scam */).clone(), rt::k(K + 1302).clone(), rt::k(K + 1303).clone(), rt::k(K + 1304).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_refund_the_tax_office_sent), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1305 /* emergency-tax */).clone(), rt::k(K + 1306).clone(), rt::k(K + 1307).clone(), rt::k(K + 1308).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1309 /* card-vs-loan */).clone(), rt::k(K + 1310).clone(), rt::k(K + 1311).clone(), rt::k(K + 1312).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1313 /* childcare-cost */).clone(), rt::k(K + 1314).clone(), rt::k(K + 1315).clone(), rt::k(K + 1316).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1317 /* student-discount */).clone(), rt::k(K + 1318).clone(), rt::k(K + 1319).clone(), rt::k(K + 1320).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1321 /* side-hustle */).clone(), rt::k(K + 1322).clone(), rt::k(K + 1323).clone(), rt::k(K + 1324).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1325 /* self-employed-pension */).clone(), rt::k(K + 1326).clone(), rt::k(K + 1327).clone(), rt::k(K + 1328).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1329 /* income-protection */).clone(), rt::k(K + 1330).clone(), rt::k(K + 1331).clone(), rt::k(K + 1332).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1333 /* bonus-money */).clone(), rt::k(K + 1334).clone(), rt::k(K + 1335).clone(), rt::k(K + 1336).clone(), V::Int(0), rt::k(K + 1337).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1338 /* card-safe-online */).clone(), rt::k(K + 1339).clone(), rt::k(K + 1340).clone(), rt::k(K + 1341).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1342 /* lodger */).clone(), rt::k(K + 1343).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1346 /* uniform-tax-relief */).clone(), rt::k(K + 1347).clone(), rt::k(K + 1348).clone(), rt::k(K + 1349).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1350 /* registry-office */).clone(), rt::k(K + 1351).clone(), rt::k(K + 1352).clone(), rt::k(K + 1353).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1354 /* charity-giving */).clone(), rt::k(K + 1355).clone(), rt::k(K + 1356).clone(), rt::k(K + 1357).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1358 /* teen-account */).clone(), rt::k(K + 1359).clone(), rt::k(K + 1360).clone(), rt::k(K + 1361).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1362 /* rent-increase */).clone(), rt::k(K + 1363).clone(), rt::k(K + 1364).clone(), rt::k(K + 1365).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1366 /* windfall-small */).clone(), rt::k(K + 1367).clone(), rt::g(n::G__windfall_plan), rt::k(K + 1368).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1369 /* haircut-price */).clone(), rt::k(K + 1370).clone(), rt::k(K + 1371).clone(), rt::k(K + 1372).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1373 /* tipping-money */).clone(), rt::k(K + 1374).clone(), rt::g(crate::knowledge::lifeadmin::n::G__tipping), rt::k(K + 1375).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1376 /* night-tariff */).clone(), rt::k(K + 1377).clone(), rt::k(K + 1378).clone(), rt::k(K + 1379).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1380 /* startup-funding */).clone(), rt::k(K + 1381).clone(), rt::k(K + 1382).clone(), rt::k(K + 1383).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1384 /* house-survey */).clone(), rt::k(K + 1385).clone(), rt::g(n::G__the_survey), rt::k(K + 1386).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1387 /* money-for-a-big-buy */).clone(), rt::k(K + 1388).clone(), rt::k(K + 1389).clone(), rt::add(&rt::g_checked(n::G_PAID_SERVICES, "PAID_SERVICES")?, rt::k(K + 1390))?, V::Int(1), rt::k(K + 1391).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1392 /* where-to-borrow */).clone(), rt::k(K + 1393).clone(), rt::k(K + 1394).clone(), rt::k(K + 1395).clone(), V::Int(0), rt::k(K + 1396).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1397 /* contract-before-signing */).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), rt::k(K + 1400).clone(), V::Int(0), rt::k(K + 1401).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1402 /* minimum-wage */).clone(), rt::k(K + 1403).clone(), rt::k(K + 1404).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1405 /* london-rent */).clone(), rt::k(K + 1406).clone(), rt::k(K + 1407).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1408 /* insurance-claim-before-fix */).clone(), rt::k(K + 1409).clone(), rt::k(K + 1410).clone(), rt::k(K + 1411).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1412 /* builder-dispute */).clone(), rt::k(K + 1413).clone(), rt::k(K + 1414).clone(), rt::k(K + 1415).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1416 /* budget-rule */).clone(), rt::k(K + 1417).clone(), rt::k(K + 1418).clone(), rt::k(K + 1419).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1420 /* car-budget */).clone(), rt::k(K + 1421).clone(), rt::k(K + 1422).clone(), rt::k(K + 1423).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1424 /* student-loan-early */).clone(), rt::k(K + 1425).clone(), rt::k(K + 1426).clone(), rt::k(K + 1427).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1428 /* train-delay */).clone(), rt::k(K + 1429).clone(), rt::g(n::G__late_leg), rt::k(K + 1430).clone(), V::Int(0), rt::k(K + 1431).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1432 /* funeral-cost */).clone(), rt::k(K + 1433).clone(), rt::k(K + 1434).clone(), rt::k(K + 1435).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1436 /* close-account */).clone(), rt::k(K + 1437).clone(), rt::k(K + 1438).clone(), rt::add(rt::k(K + 1439), &rt::g_checked(n::G_APP_ACCOUNT_WORDS, "APP_ACCOUNT_WORDS")?)?, V::Int(0), rt::k(K + 1440).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1441 /* bank-complaint */).clone(), rt::k(K + 1442).clone(), rt::k(K + 1443).clone(), rt::k(K + 1444).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1445 /* bank-charges */).clone(), rt::k(K + 1446).clone(), rt::k(K + 1447).clone(), rt::k(K + 1448).clone(), V::Int(1), rt::k(K + 1449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1450 /* credit-union */).clone(), rt::k(K + 1451).clone(), rt::k(K + 1452).clone(), rt::k(K + 1453).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1454 /* student-account */).clone(), rt::k(K + 1455).clone(), rt::k(K + 1456).clone(), rt::k(K + 1457).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1458 /* stamp-duty */).clone(), rt::k(K + 1459).clone(), rt::g(n::G__stamp_duty), rt::k(K + 1460).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1461 /* state-pension-claim */).clone(), rt::k(K + 1462).clone(), rt::k(K + 1463).clone(), rt::k(K + 1464).clone(), V::Int(3), rt::k(K + 1465).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1466 /* pension-scam */).clone(), rt::k(K + 1467).clone(), rt::g(n::G__pension_scam), rt::k(K + 1468).clone(), V::Int(2), rt::k(K + 1469).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1470 /* parent-pension-help */).clone(), rt::k(K + 1471).clone(), rt::k(K + 1472).clone(), rt::k(K + 1473).clone(), V::Int(3), rt::k(K + 1474).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1475 /* divorce-cost */).clone(), rt::k(K + 1476).clone(), rt::k(K + 1477).clone(), rt::k(K + 1478).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i656.push(crate::knowledge::lookup::entry(&[rt::k(K + 1479 /* inheritance-tax */).clone(), rt::k(K + 1480).clone(), rt::g(n::G__the_inheritance_tax), rt::k(K + 1481).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i656 }));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G__CARE_HELP_WORDS, rt::k(K + 1482).clone());
    rt::gset(n::G__CARE_COSTS_MEANS, rt::k(K + 1483).clone());
    rt::gset(n::G__CARE_COSTS_HELP, rt::k(K + 1484).clone());
    rt::gset(n::G__care_costs_answer, rt::def(&SIG__care_costs_answer, vec![], self::_care_costs_answer));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1485 /* care-costs-and-the-house */).clone(), rt::k(K + 1486).clone(), rt::g(n::G__care_costs_answer), rt::k(K + 1487).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1488 /* care-assessment */).clone(), rt::k(K + 1489).clone(), rt::k(K + 1490).clone(), rt::k(K + 1491).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1492 /* reverse-a-payment */).clone(), rt::k(K + 1493).clone(), rt::k(K + 1494).clone(), rt::k(K + 1495).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_payment_count), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1496 /* getting-a-loan */).clone(), rt::k(K + 1497).clone(), rt::k(K + 1498).clone(), rt::k(K + 1499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1500 /* borrowing-from-family */).clone(), rt::k(K + 1501).clone(), rt::k(K + 1502).clone(), rt::k(K + 1503).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1504 /* money-talk-partner */).clone(), rt::k(K + 1505).clone(), rt::k(K + 1506).clone(), rt::k(K + 1507).clone(), V::Int(1), rt::k(K + 1508).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__scam_steps, rt::def(&SIG__scam_steps, vec![], self::_scam_steps));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1509 /* money-back-from-a-scam */).clone(), rt::k(K + 1510).clone(), rt::g(n::G__scam_steps), rt::k(K + 1511).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__prize_answer, rt::def(&SIG__prize_answer, vec![], self::_prize_answer));
    rt::gset(n::G__ABOUT_THE_WIN, rt::pattern(rt::k(K + 1512), &V::Int(2))?);
    rt::gset(n::G__A_RELATIVE_TOLD_ME, rt::pattern(rt::k(K + 1513), &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__A_WIN, rt::k(K + 1514).clone());
    rt::gset(n::G__A_MEDIUM, rt::k(K + 1515).clone());
    rt::gset(n::G__A_MESSAGE_THAT_CLAIMS_A_WIN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1516 /* \\b */), &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 1517 /* \\b(?:(?! */))?, &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1518 /* ).){0,60}?\\b */))?, &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1516 /* \\b */))?, &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__A_WIN_THEN_A_MESSAGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1516 /* \\b */), &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1517 /* \\b(?:(?! */))?, &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 1518 /* ).){0,60}?\\b */))?, &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 1516 /* \\b */))?, &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__ASKS_FOR_SOMETHING_BACK, rt::pattern(rt::k(K + 1519), &V::Int(2))?);
    rt::gset(n::G__MONEY_LEFT, rt::k(K + 1520).clone());
    rt::gset(n::G__A_MESSAGE_THAT_CLAIMS_MONEY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1516 /* \\b */), &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 1517 /* \\b(?:(?! */))?, &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1518 /* ).){0,60}?\\b */))?, &rt::g_checked(n::G__MONEY_LEFT, "_MONEY_LEFT")?)?, rt::k(K + 1516 /* \\b */))?, &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__A_WIN_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 1516 /* \\b */), &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1516 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__MONEY_LEFT_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 1521 /* \\b(?: */), &rt::g_checked(n::G__MONEY_LEFT, "_MONEY_LEFT")?)?, rt::k(K + 1522 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__NEVER_ENTERED, rt::pattern(rt::k(K + 1523), &V::Int(2))?);
    rt::gset(n::G__MONEY_OUT, rt::pattern(rt::k(K + 1524), &V::Int(2))?);
    rt::gset(n::G__TAX_ASKED, rt::pattern(rt::k(K + 1525), &V::Int(2))?);
    rt::gset(n::G__BANK_DETAILS_ASKED, rt::pattern(rt::k(K + 1526), &V::Int(2))?);
    rt::gset(n::G__A_WIN_OR_AN_INHERITANCE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1521 /* \\b(?: */), &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 1527 /* |inherit\\w*)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__THE_ESTATE_BEING_WOUND_UP, rt::pattern(rt::k(K + 1528), &V::Int(2))?);
    rt::gset(n::G__a_prize_and_a_bill, rt::def(&SIG__a_prize_and_a_bill, vec![], self::_a_prize_and_a_bill));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1529 /* prize-that-wants-a-fee */).clone(), rt::k(K + 1530).clone(), rt::g(n::G__prize_answer), rt::k(K + 1531).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_prize_and_a_bill), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__transfer_time, rt::def(&SIG__transfer_time, vec![], self::_transfer_time));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1532 /* bank-transfer-time */).clone(), rt::k(K + 1533).clone(), rt::g(n::G__transfer_time), rt::k(K + 1534).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let mut y658 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z658 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1535 /* maintenance-loan */).clone(), rt::k(K + 1536).clone(), rt::k(K + 1537).clone(), rt::k(K + 1538).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1539 /* lease-purchase */).clone(), rt::k(K + 1540).clone(), rt::k(K + 1541).clone(), rt::k(K + 1542).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1543 /* borrow-how */).clone(), rt::k(K + 1544).clone(), rt::g(n::G__borrow_how), rt::k(K + 1545).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1546 /* pension-work-has-none */).clone(), rt::k(K + 1547).clone(), rt::k(K + 1548).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1549 /* pension-how-much-in */).clone(), rt::k(K + 1550).clone(), rt::k(K + 1551).clone(), rt::k(K + 1552).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1553 /* pension-pot-size */).clone(), rt::k(K + 1554).clone(), rt::k(K + 1555).clone(), rt::k(K + 1556).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1557 /* pension-sipp */).clone(), rt::k(K + 1558).clone(), rt::k(K + 1559).clone(), rt::k(K + 1560).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1561 /* pension-for-someone-else */).clone(), rt::k(K + 1562).clone(), rt::g(n::G__pension_for_someone), rt::k(K + 1563).clone(), V::Int(3), rt::k(K + 1564).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1565 /* pension-auto-enrolment */).clone(), rt::k(K + 1566).clone(), rt::k(K + 1567).clone(), rt::k(K + 1568).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1569 /* pension-must-i */).clone(), rt::k(K + 1570).clone(), rt::k(K + 1571).clone(), rt::k(K + 1572).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1573 /* pension-too-expensive */).clone(), rt::k(K + 1574).clone(), rt::k(K + 1575).clone(), rt::k(K + 1576).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1577 /* pension-statement */).clone(), rt::k(K + 1578).clone(), rt::k(K + 1579).clone(), rt::k(K + 1580).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1581 /* pension-not-growing */).clone(), rt::k(K + 1582).clone(), rt::k(K + 1583).clone(), rt::k(K + 1584).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1585 /* what-a-sole-trader-is */).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), rt::k(K + 1588).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1589 /* corporation-tax */).clone(), rt::k(K + 1590).clone(), rt::k(K + 1591).clone(), rt::k(K + 1592).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1593 /* what-an-invoice-is */).clone(), rt::k(K + 1594).clone(), rt::k(K + 1595).clone(), rt::k(K + 1596).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1597 /* self-employed-expenses */).clone(), rt::k(K + 1598).clone(), rt::k(K + 1599).clone(), rt::k(K + 1600).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1601 /* need-an-accountant */).clone(), rt::k(K + 1602).clone(), rt::k(K + 1603).clone(), rt::k(K + 1604).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1605 /* pay-yourself-from-a-company */).clone(), rt::k(K + 1606).clone(), rt::k(K + 1607).clone(), rt::k(K + 1608).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1609 /* what-is-paye */).clone(), rt::k(K + 1610).clone(), rt::k(K + 1611).clone(), rt::k(K + 1612).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1613 /* paye-on-the-payslip */).clone(), rt::k(K + 1614).clone(), rt::k(K + 1615).clone(), rt::k(K + 1616).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1617 /* website-cost */).clone(), rt::k(K + 1618).clone(), rt::k(K + 1619).clone(), rt::k(K + 1620).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1621 /* business-plan */).clone(), rt::k(K + 1622).clone(), rt::k(K + 1623).clone(), rt::k(K + 1624).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y658, &z658)?;
    rt::gset(n::G_ENTRIES, y658);
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1625 /* money-worry */).clone(), rt::k(K + 1626).clone(), rt::k(K + 1627).clone(), rt::k(K + 1628).clone(), V::Int(2), rt::k(K + 1629).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__NOT_MEANS_TESTED, rt::k(K + 1630).clone());
    rt::gset(n::G__ASKS_ABOUT_THE_ASSESSMENT, rt::pattern(rt::k(K + 1631), &V::Int(2))?);
    rt::gset(n::G__the_assessment_sentence, rt::def(&SIG__the_assessment_sentence, vec![], self::_the_assessment_sentence));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1632 /* attendance-allowance */).clone(), rt::k(K + 1633).clone(), rt::k(K + 1634).clone(), rt::k(K + 1635).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 250 /* yesno */).clone(), rt::g(n::G__the_assessment_sentence)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1636 /* p11d */).clone(), rt::k(K + 1637).clone(), rt::k(K + 1638).clone(), rt::k(K + 1639).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1640 /* carers-allowance-money */).clone(), rt::k(K + 1641).clone(), rt::k(K + 1642).clone(), rt::k(K + 1643).clone(), V::Int(0), rt::k(K + 1644).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1645 /* gap-insurance */).clone(), rt::k(K + 1646).clone(), rt::k(K + 1647).clone(), rt::k(K + 1648).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1649 /* ppi-refund */).clone(), rt::k(K + 1650).clone(), rt::k(K + 1651).clone(), rt::k(K + 1652).clone(), V::Int(2), rt::k(K + 1653).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1654 /* escrow-account */).clone(), rt::k(K + 1655).clone(), rt::k(K + 1656).clone(), rt::k(K + 1657).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1658 /* retention */).clone(), rt::k(K + 1659).clone(), rt::k(K + 1660).clone(), rt::k(K + 1661).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
