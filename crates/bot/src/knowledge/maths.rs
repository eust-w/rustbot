//! Generated from `bot/knowledge/maths.py` by tools/py2rs.py.
//!
//! Maths and numbers: fixed facts as entries, and computed answers for real questions.
//!
//! Most maths questions carry their own numbers ("what's 15% of 80", "120 miles at 60 miles an
//! hour", "how many days in February"), so a canned entry cannot answer them. This domain has
//! two halves:
//!
//! - ENTRIES for facts that never change (weeks in a year, a prime number, pi).
//! - solve(text, understood, memory) for questions that need arithmetic. It only answers when
//!   the line clearly contains a calculation, and returns None otherwise, so ordinary lines with
//!   a number in them are left to the other domains.
//!
//! bot/modules/answers.py calls solve() before looking for a static entry.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 218;
const K: u32 = 36004;

/// Where this module keeps its names.
pub mod n {
    pub const G_ast: u32 = 18412;
    pub const G_operator: u32 = 18413;
    pub const G_re: u32 = 18414;
    pub const G_Decimal: u32 = 18415;
    pub const G_ROUND_HALF_UP: u32 = 18416;
    pub const G_Fraction: u32 = 18417;
    pub const G_a_rate_put_right: u32 = 18418;
    pub const G_the_money_already_held: u32 = 18419;
    pub const G_the_pot_said_alone: u32 = 18420;
    pub const G_in_a_safety_thread: u32 = 18421;
    pub const G_units: u32 = 18422;
    pub const G_entry: u32 = 18423;
    pub const G_ANSWERS: u32 = 18424;
    pub const G_MONTHS: u32 = 18425;
    pub const G__NUMBER: u32 = 18426;
    pub const G__number: u32 = 18427;
    pub const G__parse: u32 = 18428;
    pub const G__BIN_OPS: u32 = 18429;
    pub const G__UNARY_OPS: u32 = 18430;
    pub const G__eval: u32 = 18431;
    pub const G__expression: u32 = 18432;
    pub const G__calc: u32 = 18433;
    pub const G__root: u32 = 18434;
    pub const G__roots: u32 = 18435;
    pub const G__prime: u32 = 18436;
    pub const G__FRACTIONS: u32 = 18437;
    pub const G__COUNTS: u32 = 18438;
    pub const G__COUNT: u32 = 18439;
    pub const G__PART: u32 = 18440;
    pub const G__AMOUNT: u32 = 18441;
    pub const G__FRACTION_UNITS: u32 = 18442;
    pub const G__SINGULAR: u32 = 18443;
    pub const G__CUP_IN_TBSP: u32 = 18444;
    pub const G__CUP_IN_ML: u32 = 18445;
    pub const G__FRACTION_OF_FRACTION: u32 = 18446;
    pub const G__FRACTION_OF_A_FRACTION: u32 = 18447;
    pub const G__as_fraction: u32 = 18448;
    pub const G__fraction_text: u32 = 18449;
    pub const G__fraction_of_a_fraction: u32 = 18450;
    pub const G__fraction_of: u32 = 18451;
    pub const G__share_reply: u32 = 18452;
    pub const G__A_COUNT: u32 = 18453;
    pub const G__COUNT_VALUE: u32 = 18454;
    pub const G__count_value: u32 = 18455;
    pub const G__share: u32 = 18456;
    pub const G__dec: u32 = 18457;
    pub const G__fraction_decimal: u32 = 18458;
    pub const G__exact_decimal: u32 = 18459;
    pub const G__fraction: u32 = 18460;
    pub const G__FRACTION: u32 = 18461;
    pub const G__PLACES: u32 = 18462;
    pub const G__reduced: u32 = 18463;
    pub const G__simplify: u32 = 18464;
    pub const G__add_fractions: u32 = 18465;
    pub const G__factors_in_list: u32 = 18466;
    pub const G__said_list: u32 = 18467;
    pub const G__the_factors: u32 = 18468;
    pub const G__common_factors: u32 = 18469;
    pub const G__NEAREST: u32 = 18470;
    pub const G__round_to: u32 = 18471;
    pub const G__places: u32 = 18472;
    pub const G__circle_measure: u32 = 18473;
    pub const G__box_volume: u32 = 18474;
    pub const G__MATHS_WORDS: u32 = 18475;
    pub const G__QUADRATIC_ASK: u32 = 18476;
    pub const G__FACTOR_ASK: u32 = 18477;
    pub const G__factorised: u32 = 18478;
    pub const G__gcd: u32 = 18479;
    pub const G__said: u32 = 18480;
    pub const G__quadratic: u32 = 18481;
    pub const G__equation: u32 = 18482;
    pub const G__percent: u32 = 18483;
    pub const G__percentage_change: u32 = 18484;
    pub const G__amount: u32 = 18485;
    pub const G__what_percent: u32 = 18486;
    pub const G__a_share_of_a_group: u32 = 18487;
    pub const G__percent_on: u32 = 18488;
    pub const G__PERCENT_UP: u32 = 18489;
    pub const G__PERCENT_DOWN: u32 = 18490;
    pub const G__PERCENT_ADVICE: u32 = 18491;
    pub const G__MONEY_WORD: u32 = 18492;
    pub const G__percent_rise: u32 = 18493;
    pub const G__PERCENT_ASK_TAIL: u32 = 18494;
    pub const G__PERCENT_ASK_WORD: u32 = 18495;
    pub const G__amount_in_the_chat: u32 = 18496;
    pub const G__percent_of_the_figure_in_the_chat: u32 = 18497;
    pub const G__tip: u32 = 18498;
    pub const G__YOU_LEFT: u32 = 18499;
    pub const G__YOU_LEFT_ANYWHERE: u32 = 18500;
    pub const G__BILL_WORD: u32 = 18501;
    pub const G__A_NOTE: u32 = 18502;
    pub const G__two_places: u32 = 18503;
    pub const G__left_on_the_bill: u32 = 18504;
    pub const G__save_time: u32 = 18505;
    pub const G__PAY_WORDS: u32 = 18506;
    pub const G__NOT_PAY: u32 = 18507;
    pub const G__RATE: u32 = 18508;
    pub const G__HOURS_WEEK: u32 = 18509;
    pub const G__ANNUAL: u32 = 18510;
    pub const G__MONEY_BESIDE: u32 = 18511;
    pub const G__money: u32 = 18512;
    pub const G__annual_pay: u32 = 18513;
    pub const G__wage: u32 = 18514;
    pub const G__travel: u32 = 18515;
    pub const G__PACES: u32 = 18516;
    pub const G__A_PACE_WORD: u32 = 18517;
    pub const G__DISTANCE: u32 = 18518;
    pub const G__AFTER_HALF: u32 = 18519;
    pub const G__distance_in_miles: u32 = 18520;
    pub const G__duration: u32 = 18521;
    pub const G__TO_WORK: u32 = 18522;
    pub const G__A_DISTANCE_STATED: u32 = 18523;
    pub const G__IS_THAT_TOO_MUCH: u32 = 18524;
    pub const G__the_size_of_the_trip: u32 = 18525;
    pub const G__the_way_it_is_done: u32 = 18526;
    pub const G__at_a_pace: u32 = 18527;
    pub const G__convert: u32 = 18528;
    pub const G_TIME_ASKED: u32 = 18529;
    pub const G_WHAT_IF: u32 = 18530;
    pub const G_ABOUT_ASK: u32 = 18531;
    pub const G_CLOCK: u32 = 18532;
    pub const G_TAKES: u32 = 18533;
    pub const G_A_HORIZON: u32 = 18534;
    pub const G_TIME_ELSEWHERE: u32 = 18535;
    pub const G_RATE: u32 = 18536;
    pub const G_MONEY: u32 = 18537;
    pub const G_TOWARDS: u32 = 18538;
    pub const G_CLAUSE_SPLIT: u32 = 18539;
    pub const G_SAVING_CLAUSE: u32 = 18540;
    pub const G_SPENDING_CLAUSE: u32 = 18541;
    pub const G_OWED: u32 = 18542;
    pub const G_A_DEBT_CLEARED: u32 = 18543;
    pub const G__rate_clause: u32 = 18544;
    pub const G_PERIODS: u32 = 18545;
    pub const G__user_lines: u32 = 18546;
    pub const G__a_rate_was_said: u32 = 18547;
    pub const G__rate_in_chat: u32 = 18548;
    pub const G_SAID_A_RATE: u32 = 18549;
    pub const G_WORKED: u32 = 18550;
    pub const G__worked_in_chat: u32 = 18551;
    pub const G__TENS_WORDS: u32 = 18552;
    pub const G__WORD_THOUSANDS: u32 = 18553;
    pub const G__NUMBER_THOUSANDS: u32 = 18554;
    pub const G__K_THOUSANDS_HERE: u32 = 18555;
    pub const G__MONEY_HERE: u32 = 18556;
    pub const G__sums: u32 = 18557;
    pub const G__goal_in_chat: u32 = 18558;
    pub const G__rate_and_total: u32 = 18559;
    pub const G__in_months: u32 = 18560;
    pub const G__duration_reply: u32 = 18561;
    pub const G__time_to_reach: u32 = 18562;
    pub const G__asks_a_new_sum: u32 = 18563;
    pub const G__last_takes: u32 = 18564;
    pub const G__time_at_a_new_rate: u32 = 18565;
    pub const G__time_at_a_new_total: u32 = 18566;
    pub const G__time_without_a_goal: u32 = 18567;
    pub const G__SMALLER_PERIOD: u32 = 18568;
    pub const G__each_hundred: u32 = 18569;
    pub const G_MONEY_GOAL: u32 = 18570;
    pub const G__a_saving_goal_in_chat: u32 = 18571;
    pub const G__the_plan_figure: u32 = 18572;
    pub const G_ASKED_FOR_RATE: u32 = 18573;
    pub const G__a_goal_without_a_rate: u32 = 18574;
    pub const G_ASKED_FOR_FIGURE: u32 = 18575;
    pub const G_JUST_A_TOTAL: u32 = 18576;
    pub const G__a_new_total_only: u32 = 18577;
    pub const G__figure_just_given: u32 = 18578;
    pub const G_HOW_MUCH_EACH: u32 = 18579;
    pub const G_A_BARE_RATE_ASK: u32 = 18580;
    pub const G_EACH_PERIOD: u32 = 18581;
    pub const G_PERIODS_IN_A_YEAR: u32 = 18582;
    pub const G_DEADLINE_NAMED: u32 = 18583;
    pub const G_GOAL: u32 = 18584;
    pub const G__each_month_for_a_goal: u32 = 18585;
    pub const G_HORIZON_SAID: u32 = 18586;
    pub const G_HORIZON_COUNTS: u32 = 18587;
    pub const G_PAST_REPORT: u32 = 18588;
    pub const G_DEADLINE_DAYS: u32 = 18589;
    pub const G_MONTH_NUMBERS: u32 = 18590;
    pub const G_K_THOUSANDS: u32 = 18591;
    pub const G_A_DATE_FOR_THE_THING: u32 = 18592;
    pub const G_SAVE_VERB: u32 = 18593;
    pub const G_SAVING_CUE: u32 = 18594;
    pub const G__k_as_money: u32 = 18595;
    pub const G__easter_day: u32 = 18596;
    pub const G_A_DEADLINE_DAY: u32 = 18597;
    pub const G__the_last_day_of: u32 = 18598;
    pub const G__a_named_deadline: u32 = 18599;
    pub const G__save_by_a_date: u32 = 18600;
    pub const G__a_total_by_a_date: u32 = 18601;
    pub const G__a_month_for_the_deadline_in_chat: u32 = 18602;
    pub const G__deadline_for_a_goal: u32 = 18603;
    pub const G__asked_period: u32 = 18604;
    pub const G__a_deadline_in_chat: u32 = 18605;
    pub const G__saving: u32 = 18606;
    pub const G__average: u32 = 18607;
    pub const G__LENGTH_UNIT: u32 = 18608;
    pub const G__LENGTH: u32 = 18609;
    pub const G__SIDE: u32 = 18610;
    pub const G__SIDE_BY_SIDE: u32 = 18611;
    pub const G__SQUARE_WORD: u32 = 18612;
    pub const G__AREA_ASK: u32 = 18613;
    pub const G__PERIMETER_ASK: u32 = 18614;
    pub const G__sides: u32 = 18615;
    pub const G__SHAPE: u32 = 18616;
    pub const G__AREA_TARGET: u32 = 18617;
    pub const G__METRES_SQUARED: u32 = 18618;
    pub const G__SURFACES: u32 = 18619;
    pub const G__surface: u32 = 18620;
    pub const G__square_text: u32 = 18621;
    pub const G__COUNTED_GAP: u32 = 18622;
    pub const G__COUNTED: u32 = 18623;
    pub const G__BOUGHT_BY_THE_BAG: u32 = 18624;
    pub const G__BUYING: u32 = 18625;
    pub const G__floor_area: u32 = 18626;
    pub const G__perimeter_of_a_room: u32 = 18627;
    pub const G__area: u32 = 18628;
    pub const G__MONTH_TAIL: u32 = 18629;
    pub const G__month_year: u32 = 18630;
    pub const G__leap: u32 = 18631;
    pub const G__days_in_month: u32 = 18632;
    pub const G__CHRISTMAS_TAIL: u32 = 18633;
    pub const G__CHRISTMAS_DAY: u32 = 18634;
    pub const G__christmas_name: u32 = 18635;
    pub const G__christmas_date_of: u32 = 18636;
    pub const G__CHRISTMAS_COUNTDOWN: u32 = 18637;
    pub const G__CHRISTMAS_DATE: u32 = 18638;
    pub const G__WEEKDAYS: u32 = 18639;
    pub const G__CHRISTMAS_WEEKDAY: u32 = 18640;
    pub const G__CHRISTMAS_TODAY: u32 = 18641;
    pub const G__CHRISTMAS_FIXED: u32 = 18642;
    pub const G__christmas_day: u32 = 18643;
    pub const G__wait_text: u32 = 18644;
    pub const G__months_between: u32 = 18645;
    pub const G__count_in: u32 = 18646;
    pub const G__shopping_days: u32 = 18647;
    pub const G__countdown_text: u32 = 18648;
    pub const G__days_until: u32 = 18649;
    pub const G__weekday_text: u32 = 18650;
    pub const G__EASTER_OFFSETS: u32 = 18651;
    pub const G__MONTH_NAMES: u32 = 18652;
    pub const G__ASK_DATE: u32 = 18653;
    pub const G__DATE_TAIL: u32 = 18654;
    pub const G__easter_sunday: u32 = 18655;
    pub const G__feast_year: u32 = 18656;
    pub const G__COUNT_ASK: u32 = 18657;
    pub const G__COUNTED_EVENT: u32 = 18658;
    pub const G__MONTHS_SAID: u32 = 18659;
    pub const G__MONTH_SHORT: u32 = 18660;
    pub const G__MONTH_WORD: u32 = 18661;
    pub const G__DAY_MONTH: u32 = 18662;
    pub const G__month_number: u32 = 18663;
    pub const G__DAY_ONLY: u32 = 18664;
    pub const G__day_in_a_month: u32 = 18665;
    pub const G__date_the_line_gave: u32 = 18666;
    pub const G__SMALL_NUMBER: u32 = 18667;
    pub const G__HOW_FAR: u32 = 18668;
    pub const G__month_on: u32 = 18669;
    pub const G__first_of_the_month: u32 = 18670;
    pub const G__relative_day: u32 = 18671;
    pub const G__relative_count_text: u32 = 18672;
    pub const G__days_until_a_relative_day: u32 = 18673;
    pub const G__date_counted_from_today: u32 = 18674;
    pub const G__days_until_a_named_day: u32 = 18675;
    pub const G__REST_OF_A_PERIOD_WORDS: u32 = 18676;
    pub const G__REST_OF_A_PERIOD: u32 = 18677;
    pub const G__days_left_in_the_month_or_the_year: u32 = 18678;
    pub const G__SINCE_ASK: u32 = 18679;
    pub const G__SINCE_FILLER: u32 = 18680;
    pub const G__A_YEAR_IN_THE_LINE: u32 = 18681;
    pub const G__year_the_line_gave: u32 = 18682;
    pub const G__how_long_ago: u32 = 18683;
    pub const G__WORKING_ASK: u32 = 18684;
    pub const G__WORKING_LEFT: u32 = 18685;
    pub const G__a_known_day_the_line_names_next: u32 = 18686;
    pub const G__WORKING_SHAPE: u32 = 18687;
    pub const G__a_working_week: u32 = 18688;
    pub const G__working_days_or_weekends_until: u32 = 18689;
    pub const G__a_known_day_that_has_gone: u32 = 18690;
    pub const G__days_until_easter: u32 = 18691;
    pub const G__nth_weekday: u32 = 18692;
    pub const G__NAMED_DAYS: u32 = 18693;
    pub const G__named_day_date: u32 = 18694;
    pub const G__SEASONS: u32 = 18695;
    pub const G__COUNTED_SUBJECT_TAIL: u32 = 18696;
    pub const G__THE_TURN_OF_THE_YEAR: u32 = 18697;
    pub const G__days_until_a_month_or_season: u32 = 18698;
    pub const G__BANK_HOLIDAY_TAIL: u32 = 18699;
    pub const G__BANK_HOLIDAY_NEXT: u32 = 18700;
    pub const G__BANK_HOLIDAY_COUNT: u32 = 18701;
    pub const G__BANK_HOLIDAY_LIST: u32 = 18702;
    pub const G__SAYS_WEEKDAY: u32 = 18703;
    pub const G__MONTHS_OR: u32 = 18704;
    pub const G__ordinal: u32 = 18705;
    pub const G__the_weekday_of_a_date: u32 = 18706;
    pub const G__the_wider_day: u32 = 18707;
    pub const G__last_weekday: u32 = 18708;
    pub const G__bank_holidays: u32 = 18709;
    pub const G__BANK_WHERE: u32 = 18710;
    pub const G__bank_where: u32 = 18711;
    pub const G__said_with_a_weekday: u32 = 18712;
    pub const G__next_bank_holiday: u32 = 18713;
    pub const G__POLITE: u32 = 18714;
    pub const G__FILLER: u32 = 18715;
    pub const G__WEEKDAY_WORDS: u32 = 18716;
    pub const G__MONTH_TITLE: u32 = 18717;
    pub const G__TODAY_ASK: u32 = 18718;
    pub const G__day_text: u32 = 18719;
    pub const G__short_date: u32 = 18720;
    pub const G__weekday_of: u32 = 18721;
    pub const G__today: u32 = 18722;
    pub const G__plain: u32 = 18723;
    pub const G__UNITS: u32 = 18724;
    pub const G__UNIT: u32 = 18725;
    pub const G_FACTS: u32 = 18726;
    pub const G__TAILS: u32 = 18727;
    pub const G__HOW_MUCH: u32 = 18728;
    pub const G_HOW_HEAVY: u32 = 18729;
    pub const G__HEAVY: u32 = 18730;
    pub const G__unit_pair: u32 = 18731;
    pub const G__unit_fact: u32 = 18732;
    pub const G__WAGE: u32 = 18733;
    pub const G__WAGE_UNIT: u32 = 18734;
    pub const G__AN_HOUR: u32 = 18735;
    pub const G__HOURS_WORKED: u32 = 18736;
    pub const G__WAGE_CUE: u32 = 18737;
    pub const G__WAGE_CONTEXT: u32 = 18738;
    pub const G__hours_a_week: u32 = 18739;
    pub const G__hourly_named: u32 = 18740;
    pub const G__yearly_named: u32 = 18741;
    pub const G__pounds: u32 = 18742;
    pub const G__rate: u32 = 18743;
    pub const G__a_yearline: u32 = 18744;
    pub const G__wage_rate: u32 = 18745;
    pub const G_solve: u32 = 18746;
    pub const G__AVERAGE_FILLER: u32 = 18747;
    pub const G__AVERAGE_EXPLAIN: u32 = 18748;
    pub const G__MEDIAN_EXPLAIN: u32 = 18749;
    pub const G__MODE_EXPLAIN: u32 = 18750;
    pub const G__figures: u32 = 18751;
    pub const G__short: u32 = 18752;
    pub const G__MEAN_VERB: u32 = 18753;
    pub const G__STATISTIC_WORDS: u32 = 18754;
    pub const G__OTHER_STATISTICS: u32 = 18755;
    pub const G__POINTS_AT_A_THING: u32 = 18756;
    pub const G__names_a_statistic: u32 = 18757;
    pub const G__about_words: u32 = 18758;
    pub const G__averages: u32 = 18759;
    pub const G_ROUND_IS_NOT_THE_VERB: u32 = 18760;
    pub const G__ROUND_IS_AROUND: u32 = 18761;
    pub const G_ROUNDING_NAMED: u32 = 18762;
    pub const G__a_rounding_question: u32 = 18763;
    pub const G__rounding_is_the_ask: u32 = 18764;
    pub const G__round_is_the_verb: u32 = 18765;
    pub const G__FREE_TIME_ASK: u32 = 18766;
    pub const G__A_LENGTH_OF_TIME: u32 = 18767;
    pub const G__A_PAY_WORD: u32 = 18768;
    pub const G__not_a_spare_hour: u32 = 18769;
    pub const G_PRIME_DEFINITION: u32 = 18770;
    pub const G_PRIME_TEST: u32 = 18771;
    pub const G__prime_definition: u32 = 18772;
    pub const G_ENTRIES: u32 = 18773;
    pub const G__DEFINITION_ASK: u32 = 18774;
    pub const G_MATHS_DEFINITION_ASK: u32 = 18775;
}


/// A number the way a person writes it: 12, 2.5, 1,081.
pub fn _number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_shown = V::Undef;
    let mut v_places = V::Undef;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(1e-09))? {
        return Ok({ let mut s1 = String::new(); rt::push_format(&mut s1, &rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?, &{ let mut s2 = String::new(); s2.push_str(","); V::from(s2) })?; V::from(s1) });
    }
    v_shown = { let mut s3 = String::new(); rt::push_format(&mut s3, &v_value, &{ let mut s4 = String::new(); s4.push_str(".2f"); V::from(s4) })?; V::from(s3) };
    'l6: for x5 in rt::iter(rt::k(K + 0))? {
        v_places = x5;
        if rt::lt(&rt::b(B::abs, &[rt::sub(&rt::b(B::float, &[{ let mut s7 = String::new(); rt::push_format(&mut s7, &v_value, &{ let mut s8 = String::new(); s8.push_str("."); rt::push_str(&mut s8, &v_places); s8.push_str("f"); V::from(s8) })?; V::from(s7) }], &[])?, &v_value)?], &[])?, &V::Float(1e-09))? {
            v_shown = { let mut s9 = String::new(); rt::push_format(&mut s9, &v_value, &{ let mut s10 = String::new(); s10.push_str("."); rt::push_str(&mut s10, &v_places); s10.push_str("f"); V::from(s10) })?; V::from(s9) };
            break 'l6;
        }
    }
    return Ok(rt::method(&rt::method(&v_shown, "rstrip", &[rt::k(K + 1 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?);
}
static SIG__number: rt::Sig = rt::Sig { name: "_number", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The numbers in a line, in order.
pub fn _parse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    v_found = V::list(vec![]);
    'l12: for x11 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* \\d+(?:\\.\\d+)? */).clone(), rt::method(&v_text, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?)? {
        v_raw = x11;
        let r13: Result<(), rt::Exc> = 't13: {
            let _ = rt::tr!('t13, rt::method(&v_found, "append", &[rt::tr!('t13, rt::b(B::float, &[v_raw.clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e13) = r13 {
            if e13.is(&[rt::Kind::ValueError]) {
                continue 'l12;
            } else
            {
            return Err(e13);
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__parse: rt::Sig = rt::Sig { name: "_parse", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _eval(a: &[V]) -> R {
    rt::evaluate(&a[0])
}
static SIG__eval: rt::Sig = rt::Sig { name: "_eval", params: &["node"], positional: 1, vararg: false, kwarg: false };

/// The arithmetic expression in a line, or None. Only digits and operators survive.
pub fn _expression(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = v_clean.clone();
    v_text = rt::b(B::re_sub, &[rt::k(K + 6).clone(), rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 8).clone(), rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&v_text, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 9 /* \\bmultiplied by\\b|\\btimes\\b|\\bx\\b */).clone(), rt::k(K + 10 /* * */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 11 /* \\bdivide\\b\\s+(\\d[\\d.]*)\\s+by\\s+(\\d[\\d.]*) */).clone(), rt::k(K + 12 /* \\1/\\2 */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 13 /* \\bdivided by\\b|\\bover\\b */).clone(), rt::k(K + 14 /* / */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 15 /* \\bplus\\b|\\band\\b */).clone(), rt::k(K + 16 /* + */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 17 /* \\bminus\\b|\\btake away\\b|\\bsubtract\\b */).clone(), rt::k(K + 18 /* - */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 19 /* \\bsquared\\b */).clone(), rt::k(K + 20 /* **2 */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 21 /* \\bcubed\\b */).clone(), rt::k(K + 22 /* **3 */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 23).clone(), rt::k(K + 24 /* ** */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&v_text, "replace", &[rt::k(K + 25 /* ^ */).clone(), rt::k(K + 24 /* ** */).clone()], &[])?;
    v_text = rt::strip(&rt::method(&v_text, "replace", &[rt::k(K + 26 /* ? */).clone(), rt::k(K + 7 /*   */).clone()], &[])?)?;
    if !rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 27).clone(), { let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 5 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28 /* \\d */).clone(), v_text.clone()], &[])?) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 29).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&v_text)?), &V::Int(80))? {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG__expression: rt::Sig = rt::Sig { name: "_expression", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _calc(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_expression = V::Undef;
    let mut v_value = V::Undef;
    v_expression = self::_expression(&[v_clean.clone()])?;
    if rt::is_none(&v_expression) {
        return Ok(V::None);
    }
    let r15: Result<(), rt::Exc> = 't15: {
        v_value = rt::tr!('t15, self::_eval(&[rt::tr!('t15, rt::b(B::ast_parse, &[v_expression.clone()], &[("mode", rt::k(K + 30 /* eval */).clone())]))]));
        Ok(())
    };
    if let Err(e15) = r15 {
        if e15.is(&[rt::Kind::SyntaxError, rt::Kind::ValueError, rt::Kind::ZeroDivisionError, rt::Kind::OverflowError]) {
            return Ok(V::None);
        } else
        {
        return Err(e15);
        }
    }
    if (!rt::isa(&v_value, &[B::int, B::float]) || !rt::eq(&v_value, &v_value) || rt::eq(&rt::b(B::abs, &[v_value.clone()], &[])?, &rt::b(B::float, &[rt::k(K + 31 /* inf */).clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok({ let mut s16 = String::new(); s16.push_str("That's "); rt::push_str(&mut s16, &self::_number(&[v_value.clone()])?); s16.push_str("."); V::from(s16) });
}
static SIG__calc: rt::Sig = rt::Sig { name: "_calc", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A square root: "what's the square root of 144", "sqrt 81".
pub fn _root(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut v_root = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 32 /* cube root */))? || rt::contains(&v_clean, rt::k(K + 33 /* fourth root */))?) {
        return Ok(V::None);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 34 /* (?:square root(?: of)?|sqrt|root(?: of)?)\\s*([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_value = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if rt::lt(&v_value, &V::Int(0))? {
        return Ok(rt::k(K + 35 /* A negative number has no real square root. */).clone());
    }
    v_root = rt::pow(&v_value, &V::Float(0.5))?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_root, &rt::b(B::round, &[v_root.clone()], &[])?)?], &[])?, &V::Float(1e-09))? {
        return Ok({ let mut s17 = String::new(); s17.push_str("The square root of "); rt::push_str(&mut s17, &self::_number(&[v_value.clone()])?); s17.push_str(" is "); rt::push_str(&mut s17, &self::_number(&[v_root.clone()])?); s17.push_str("."); V::from(s17) });
    }
    return Ok({ let mut s18 = String::new(); s18.push_str("The square root of "); rt::push_str(&mut s18, &self::_number(&[v_value.clone()])?); s18.push_str(" is about "); rt::push_str(&mut s18, &self::_number(&[v_root.clone()])?); s18.push_str("."); V::from(s18) });
}
static SIG__root: rt::Sig = rt::Sig { name: "_root", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A root asked for in words: "the square root of 144", "cube root of 27".
pub fn _roots(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut v_root = V::Undef;
    let mut v_exact = V::Undef;
    let mut v_name = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 36 /* (square root|cube root)\\s*(?:of|is)?\\s*(-?[\\d,.]+) */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_value = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if rt::eq_str(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "cube root") {
        v_root = rt::mul(&if rt::lt(&v_value, &V::Int(0))? { V::Int(-1) } else { V::Int(1) }, &rt::pow(&rt::b(B::abs, &[v_value.clone()], &[])?, &rt::div(&V::Int(1), &V::Int(3))?)?)?;
        v_exact = V::Bool(rt::eq(&rt::pow(&rt::b(B::round, &[v_root.clone()], &[])?, &V::Int(3))?, &v_value));
        v_name = rt::k(K + 32 /* cube root */).clone();
    } else {
        if rt::lt(&v_value, &V::Int(0))? {
            return Ok(V::None);
        }
        v_root = rt::pow(&v_value, &V::Float(0.5))?;
        v_exact = V::Bool(rt::eq(&rt::pow(&rt::b(B::round, &[v_root.clone()], &[])?, &V::Int(2))?, &v_value));
        v_name = rt::k(K + 37 /* square root */).clone();
    }
    if rt::truthy(&v_exact) {
        return Ok({ let mut s19 = String::new(); s19.push_str("The "); rt::push_str(&mut s19, &v_name); s19.push_str(" of "); rt::push_str(&mut s19, &self::_number(&[v_value.clone()])?); s19.push_str(" is "); rt::push_str(&mut s19, &self::_number(&[rt::b(B::round, &[v_root.clone()], &[])?])?); s19.push_str("."); V::from(s19) });
    }
    return Ok({ let mut s20 = String::new(); s20.push_str("The "); rt::push_str(&mut s20, &v_name); s20.push_str(" of "); rt::push_str(&mut s20, &self::_number(&[v_value.clone()])?); s20.push_str(" is about "); rt::push_str(&mut s20, &self::_number(&[rt::b(B::round, &[v_root.clone(), V::Int(4)], &[])?])?); s20.push_str("."); V::from(s20) });
}
static SIG__roots: rt::Sig = rt::Sig { name: "_roots", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "Is 91 a prime number?": a yes or no answer with the reason, since 91 looks prime.
pub fn _prime(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    let mut v_divisor = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 38 /* is\\s+(\\d+)\\s+(?:a\\s+)?prime */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_number = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    if rt::lt(&v_number, &V::Int(2))? {
        return Ok({ let mut s21 = String::new(); rt::push_str(&mut s21, &v_number); s21.push_str(" is not prime: primes start at 2."); V::from(s21) });
    }
    v_divisor = 'n22: {     for x23 in rt::iter(&rt::b(B::range, &[V::Int(2), rt::add(&rt::b(B::int, &[rt::pow(&v_number, &V::Float(0.5))?], &[])?, &V::Int(1))?], &[])?)? {
    let v_d = x23;
    if !rt::eq(&rt::rem(&v_number, &v_d)?, &V::Int(0)) { continue; }
    break 'n22 v_d.clone();
    }
V::None };
    if rt::truthy(&v_divisor) {
        return Ok({ let mut s24 = String::new(); s24.push_str("No: "); rt::push_str(&mut s24, &v_number); s24.push_str(" is "); rt::push_str(&mut s24, &v_divisor); s24.push_str(" × "); rt::push_str(&mut s24, &rt::floor_div(&v_number, &v_divisor)?); s24.push_str(", so it is not prime."); V::from(s24) });
    }
    return Ok({ let mut s25 = String::new(); s25.push_str("Yes: nothing but 1 and "); rt::push_str(&mut s25, &v_number); s25.push_str(" divides "); rt::push_str(&mut s25, &v_number); s25.push_str(", so it is prime."); V::from(s25) });
}
static SIG__prime: rt::Sig = rt::Sig { name: "_prime", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// '3/4', '1 1/2' or '1.5' as a Fraction, or None.
pub fn _as_fraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v__ = V::Undef;
    let mut v_part = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_value = V::Undef;
    v_text = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&v_text))?], &[])?;
    let w26 = rt::method(&v_text, "rpartition", &[rt::k(K + 7 /*   */).clone()], &[])?;
    let u26 = rt::unpack(&w26, 3)?;
    v_whole = u26[0].clone();
    v__ = u26[1].clone();
    v_part = u26[2].clone();
    if rt::contains(&v_part, rt::k(K + 14 /* / */))? {
        let w27 = rt::method(&v_part, "partition", &[rt::k(K + 14 /* / */).clone()], &[])?;
        let u27 = rt::unpack(&w27, 3)?;
        v_top = u27[0].clone();
        v__ = u27[1].clone();
        v_bottom = u27[2].clone();
        let r28: Result<(), rt::Exc> = 't28: {
            v_value = rt::tr!('t28, rt::b(B::fractions_Fraction, &[rt::tr!('t28, rt::b(B::int, &[v_top.clone()], &[])), rt::tr!('t28, rt::b(B::int, &[v_bottom.clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e28) = r28 {
            if e28.is(&[rt::Kind::ValueError, rt::Kind::ZeroDivisionError]) {
                return Ok(V::None);
            } else
            {
            return Err(e28);
            }
        }
        if rt::truthy(&rt::strip(&v_whole)?) {
            let r29: Result<(), rt::Exc> = 't29: {
                let z30 = rt::tr!('t29, rt::b(B::int, &[v_whole.clone()], &[]));
                rt::tr!('t29, rt::iadd(&mut v_value, &z30));
                Ok(())
            };
            if let Err(e29) = r29 {
                if e29.is(&[rt::Kind::ValueError]) {
                    return Ok(V::None);
                } else
                {
                return Err(e29);
                }
            }
        }
        return Ok(v_value.clone());
    }
    let r31: Result<(), rt::Exc> = 't31: {
        return Ok(rt::tr!('t31, rt::b(B::fractions_Fraction, &[v_part.clone()], &[])));
        Ok(())
    };
    if let Err(e31) = r31 {
        if e31.is(&[rt::Kind::ValueError, rt::Kind::ZeroDivisionError]) {
            return Ok(V::None);
        } else
        {
        return Err(e31);
        }
    }
    unreachable!();
}
static SIG__as_fraction: rt::Sig = rt::Sig { name: "_as_fraction", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A Fraction the way a recipe reads it: 3/8, 1 1/2, 2.
pub fn _fraction_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    v_value = rt::method(&rt::b(B::fractions_Fraction, &[v_value.clone()], &[])?, "limit_denominator", &[V::Int(64)], &[])?;
    if rt::eq(&rt::getattr(&v_value, "denominator")?, &V::Int(1)) {
        return Ok(rt::str(&rt::getattr(&v_value, "numerator")?));
    }
    let w32 = rt::b(B::divmod, &[rt::getattr(&v_value, "numerator")?, rt::getattr(&v_value, "denominator")?], &[])?;
    let u32 = rt::unpack(&w32, 2)?;
    v_whole = u32[0].clone();
    v_rest = u32[1].clone();
    if rt::truthy(&v_whole) {
        return Ok(rt::rem(rt::k(K + 39 /* %d %d/%d */), &V::tuple(vec![v_whole.clone(), v_rest.clone(), rt::getattr(&v_value, "denominator")?]))?);
    }
    return Ok(rt::rem(rt::k(K + 40 /* %d/%d */), &V::tuple(vec![v_rest.clone(), rt::getattr(&v_value, "denominator")?]))?);
}
static SIG__fraction_text: rt::Sig = rt::Sig { name: "_fraction_text", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A part of a fraction, or of a mixed number: "half of 3/4 cup", "2/3 of 3/8".
pub fn _fraction_of_a_fraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_count_word = V::Undef;
    let mut v_part_word = V::Undef;
    let mut v_part = V::Undef;
    let mut v_count = V::Undef;
    let mut v_amount_text = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_said_amount = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_spoons = V::Undef;
    let mut v_millilitres = V::Undef;
    let mut v_spoon_text = V::Undef;
    v_match = rt::method(&rt::g(n::G__FRACTION_OF_FRACTION), "search", &[v_clean.clone()], &[])?;
    v_bare = V::Bool(!rt::truthy(&v_match));
    if rt::truthy(&v_bare) {
        v_match = rt::method(&rt::g(n::G__FRACTION_OF_A_FRACTION), "search", &[v_clean.clone()], &[])?;
    }
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let p33_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let p33_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    v_count_word = p33_0;
    v_part_word = p33_1;
    v_part = if rt::contains(&rt::g(n::G__FRACTIONS), &v_part_word)? { rt::b(B::fractions_Fraction, &{ let mut i34: Vec<V> = Vec::new();
i34.extend(rt::collect(&rt::index(&rt::g(n::G__FRACTIONS), &v_part_word)?)?); i34 }, &[])? } else { self::_as_fraction(&[v_part_word.clone()])? };
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    if rt::truthy(&v_count_word) {
        v_count = if rt::truthy(&rt::method(&v_count_word, "isdigit", &[], &[])?) { rt::b(B::int, &[v_count_word.clone()], &[])? } else { rt::method(&rt::g(n::G__COUNTS), "get", &[v_count_word.clone(), V::Int(1)], &[])? };
        v_part = rt::mul(&v_part, &v_count)?;
    }
    v_amount_text = if !rt::truthy(&v_bare) { rt::method(&v_match, "group", &[V::Int(3)], &[])? } else { rt::index(&rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "split", &[rt::k(K + 41 /*  of  */).clone()], &[])?, &V::Int(-1))? };
    v_amount = self::_as_fraction(&[v_amount_text.clone()])?;
    if rt::is_none(&v_amount) {
        return Ok(V::None);
    }
    v_value = rt::mul(&v_part, &v_amount)?;
    v_unit = if rt::truthy(&v_bare) { rt::k(K + 5 /*  */).clone() } else { rt::method(&v_match, "group", &[V::Int(4)], &[])? };
    if rt::le(&v_value, &V::Int(1))? {
        v_unit = rt::method(&rt::g(n::G__SINGULAR), "get", &[v_unit.clone(), v_unit.clone()], &[])?;
    }
    v_said = rt::join(rt::k(K + 7 /*   */), { let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&V::tuple(vec![v_count_word.clone(), v_part_word.clone()]))? {
    let v_word = x36;
    if !rt::truthy(&v_word) { continue; }
    l35.push(v_word.clone());
    }
l35 })?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    v_said_amount = rt::add(&self::_fraction_text(&[v_amount.clone()])?, &if !rt::truthy(&v_bare) { rt::add(rt::k(K + 7 /*   */), &rt::method(&v_match, "group", &[V::Int(4)], &[])?)? } else { rt::k(K + 5 /*  */).clone() })?;
    v_answer = rt::rem(rt::k(K + 42 /* %s of %s is %s%s */), &V::tuple(vec![v_said.clone(), v_said_amount.clone(), self::_fraction_text(&[v_value.clone()])?, if rt::truthy(&v_unit) { rt::add(rt::k(K + 7 /*   */), &v_unit)? } else { rt::k(K + 5 /*  */).clone() }]))?;
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 43 /* cup */).clone()], &[])?) {
        v_spoons = rt::mul(&v_value, &rt::g(n::G__CUP_IN_TBSP))?;
        v_millilitres = rt::mul(&v_value, &rt::g(n::G__CUP_IN_ML))?;
        v_spoon_text = if rt::eq(&rt::getattr(&v_spoons, "denominator")?, &V::Int(1)) { self::_fraction_text(&[v_spoons.clone()])? } else { rt::rem(rt::k(K + 44 /* about %d */), &rt::b(B::round, &[rt::b(B::float, &[v_spoons.clone()], &[])?], &[])?)? };
        let z37 = rt::rem(rt::k(K + 45 /* , which is %s tablespoons (%d ml) */), &V::tuple(vec![v_spoon_text.clone(), rt::b(B::round, &[v_millilitres.clone()], &[])?]))?;
        rt::iadd(&mut v_answer, &z37)?;
    }
    if (rt::truthy(&v_bare) || rt::contains(&v_amount_text, rt::k(K + 14 /* / */))?) {
        if rt::eq(&v_part, &rt::b(B::fractions_Fraction, &[V::Int(1), V::Int(2)], &[])?) {
            let z38 = rt::k(K + 46 /* : halve the top number and keep the bottom one. */).clone();
            rt::iadd(&mut v_answer, &z38)?;
        } else {
            let z39 = rt::k(K + 47 /* : multiply the tops and the bottoms. */).clone();
            rt::iadd(&mut v_answer, &z39)?;
        }
    } else {
        let z40 = rt::k(K + 2 /* . */).clone();
        rt::iadd(&mut v_answer, &z40)?;
    }
    return Ok(v_answer.clone());
}
static SIG__fraction_of_a_fraction: rt::Sig = rt::Sig { name: "_fraction_of_a_fraction", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A simple fraction of an amount: "half of 96", "three quarters of 200", "2/5 of 60".
pub fn _fraction_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_kitchen = V::Undef;
    let mut v_match = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_label = V::Undef;
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    let mut v_part = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    v_kitchen = self::_fraction_of_a_fraction(&[v_clean.clone()])?;
    if rt::truthy(&v_kitchen) {
        return Ok(v_kitchen.clone());
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 48).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p41_0 = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p41_1 = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        v_top = p41_0;
        v_bottom = p41_1;
        v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        v_label = { let mut s42 = String::new(); rt::push_str(&mut s42, &self::_number(&[v_top.clone()])?); s42.push_str("/"); rt::push_str(&mut s42, &self::_number(&[v_bottom.clone()])?); V::from(s42) };
    } else {
        v_match = rt::b(B::re_search, &[rt::k(K + 49).clone(), v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
        v_said = { let o43 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o43) { o43 } else { rt::k(K + 50 /* a */).clone() } };
        v_count = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::method(&rt::g(n::G__COUNTS), "get", &[v_said.clone(), V::Int(1)], &[])? };
        if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
            v_said = 'n44: {             for x45 in rt::iter(&rt::method(&rt::g(n::G__COUNTS), "items", &[], &[])?)? {
            let u46 = rt::unpack(&x45, 2)?;
            let v_word = u46[0].clone();
            let v_number = u46[1].clone();
            if !rt::eq(&v_number, &v_count) { continue; }
            break 'n44 v_word.clone();
            }
v_said.clone() };
        }
        let w47 = rt::index(&rt::g(n::G__FRACTIONS), &rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
        let u47 = rt::unpack(&w47, 2)?;
        v_part = u47[0].clone();
        v_whole = u47[1].clone();
        let p48_0 = rt::mul(&v_part, &v_count)?;
        let p48_1 = v_whole.clone();
        v_top = p48_0;
        v_bottom = p48_1;
        v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        v_label = rt::join(rt::k(K + 7 /*   */), { let mut l49: Vec<V> = Vec::new();
        for x50 in rt::iter(&rt::method(&v_match, "group", &[V::Int(1), V::Int(2)], &[])?)? {
        let v_word = x50;
        if !rt::truthy(&v_word) { continue; }
        l49.push(v_word.clone());
        }
l49 })?;
        if (rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) || rt::truthy(&rt::method(&{ let o51 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o51) { o51 } else { rt::k(K + 5 /*  */).clone() } }, "isdigit", &[], &[])?)) {
            v_label = { let mut s52 = String::new(); rt::push_str(&mut s52, &v_said); s52.push_str(" "); rt::push_str(&mut s52, &rt::method(&v_match, "group", &[V::Int(2)], &[])?); V::from(s52) };
        }
    }
    if (!rt::truthy(&v_bottom) || !rt::truthy(&v_top)) {
        return Ok(V::None);
    }
    v_value = rt::div(&rt::mul(&v_amount, &v_top)?, &v_bottom)?;
    v_unit = rt::b(B::re_match, &[rt::k(K + 51).clone(), rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    v_said = if rt::truthy(&v_unit) { { let mut s53 = String::new(); s53.push_str(" "); rt::push_str(&mut s53, &rt::strip(&rt::method(&v_unit, "group", &[V::Int(0)], &[])?)?); V::from(s53) } } else { rt::k(K + 5 /*  */).clone() };
    return Ok({ let mut s54 = String::new(); rt::push_str(&mut s54, &rt::add(&rt::method(&rt::index(&v_label, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_label, &V::Int(1), &V::None, &V::None)?)?); s54.push_str(" of "); rt::push_str(&mut s54, &self::_number(&[v_amount.clone()])?); rt::push_str(&mut s54, &v_said); s54.push_str(" is "); rt::push_str(&mut s54, &self::_number(&[rt::b(B::round, &[v_value.clone(), V::Int(4)], &[])?])?); rt::push_str(&mut s54, &v_said); s54.push_str("."); V::from(s54) });
}
static SIG__fraction_of: rt::Sig = rt::Sig { name: "_fraction_of", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _share_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_total = a[0].clone();
    let mut v_people = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_money = V::Undef;
    let mut v_share = V::Undef;
    if rt::lt(&v_people, &V::Int(2))? {
        return Ok(V::None);
    }
    v_money = 'n55: {     for x56 in rt::iter(rt::k(K + 52))? {
    let v_sign = x56;
    if !rt::contains(&v_clean, &v_sign)? { continue; }
    break 'n55 v_sign.clone();
    }
rt::k(K + 5 /*  */).clone() };
    v_share = rt::div(&v_total, &v_people)?;
    return Ok({ let mut s57 = String::new(); s57.push_str("That's "); rt::push_str(&mut s57, &v_money); rt::push_str(&mut s57, &self::_number(&[rt::b(B::round, &[v_share.clone(), V::Int(2)], &[])?])?); s57.push_str(" each: "); rt::push_str(&mut s57, &v_money); rt::push_str(&mut s57, &self::_number(&[v_total.clone()])?); s57.push_str(" split "); rt::push_str(&mut s57, &v_people); s57.push_str(" ways."); V::from(s57) });
}
static SIG__share_reply: rt::Sig = rt::Sig { name: "_share_reply", params: &["total", "people", "clean"], positional: 3, vararg: false, kwarg: false };

pub fn _count_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::lower(&rt::strip(&rt::str(&{ let o58 = v_text.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
    return Ok(if rt::truthy(&rt::method(&v_text, "isdigit", &[], &[])?) { rt::b(B::int, &[v_text.clone()], &[])? } else { rt::get(&rt::g(n::G__COUNT_VALUE), &v_text)? });
}
static SIG__count_value: rt::Sig = rt::Sig { name: "_count_value", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "Split 84 pounds between 6 people": a sum divided among a number of people.
///
/// The ways round people say it differ only in where the count is ("between 6 people",
/// "4 ways", "5 of us"), so the sum and the count are found separately rather than with
/// one pattern per phrasing.
pub fn _share(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_between = V::Undef;
    let mut v_total = V::Undef;
    let mut v_people = V::Undef;
    let mut v_ways = V::Undef;
    let mut v_money_word = V::Undef;
    let mut v_total_text = V::Undef;
    let mut v_sign_sum = V::Undef;
    let mut v_left = V::Undef;
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 53), &rt::g(n::G__A_COUNT))?, rt::k(K + 54 /* )\\b */))?, v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::k(K + 55).clone(), v_clean.clone()], &[])?;
    }
    if !rt::truthy(&v_match) {
        v_between = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 56), &rt::g(n::G__A_COUNT))?, rt::k(K + 57 /* )\\s+(?:of\\s+us|of\\s+them|people|friends|adults|ways)\\b */))?, v_clean.clone()], &[])?;
        if rt::truthy(&v_between) {
            v_total = rt::b(B::float, &[rt::method(&rt::method(&v_between, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
            v_people = self::_count_value(&[rt::method(&v_between, "group", &[V::Int(2)], &[])?])?;
            if (rt::truthy(&v_people) && rt::ge(&v_people, &V::Int(2))?) {
                return Ok(self::_share_reply(&[v_total.clone(), v_people.clone(), v_clean.clone()])?);
            }
        }
    }
    if !rt::truthy(&v_match) {
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 58 /* \\b(?:split|splitting|share|sharing|divide|dividing)\\b */).clone(), v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        v_ways = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 59 /* ( */), &rt::g(n::G__A_COUNT))?, rt::k(K + 60 /* )\\s*(?:ways?|people|of us|friends|adults) */))?, v_clean.clone()], &[])?;
        if !rt::truthy(&v_ways) {
            return Ok(V::None);
        }
        v_money_word = rt::b(B::re_search, &[rt::k(K + 61 /* ([\\d,.]+)\\s*(?:pounds?|quid|euros?|dollars?|bucks?) */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_money_word) {
            v_total_text = rt::method(&v_money_word, "group", &[V::Int(1)], &[])?;
        } else {
            v_sign_sum = rt::b(B::re_search, &[rt::k(K + 62 /* [£$€]\\s*([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
            if rt::truthy(&v_sign_sum) {
                v_total_text = rt::method(&v_sign_sum, "group", &[V::Int(1)], &[])?;
            } else {
                v_left = V::list({ let mut l59: Vec<V> = Vec::new();
                for x60 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* \\d+(?:\\.\\d+)? */).clone(), v_clean.clone()], &[])?)? {
                let v_n = x60;
                if !!rt::eq(&v_n, &rt::method(&v_ways, "group", &[V::Int(1)], &[])?) { continue; }
                l59.push(v_n.clone());
                }
l59 });
                if !rt::truthy(&v_left) {
                    return Ok(V::None);
                }
                v_total_text = rt::b(B::max, &[v_left.clone()], &[("key", V::Builtin(B::float))])?;
            }
        }
        v_match = V::None;
        v_total = rt::b(B::float, &[rt::method(&v_total_text, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        v_people = self::_count_value(&[rt::method(&v_ways, "group", &[V::Int(1)], &[])?])?;
        if !rt::truthy(&v_people) {
            return Ok(V::None);
        }
        return Ok(self::_share_reply(&[v_total.clone(), v_people.clone(), v_clean.clone()])?);
    }
    v_total = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    v_people = self::_count_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
    if (!rt::truthy(&v_people) || rt::lt(&v_people, &V::Int(2))?) {
        return Ok(V::None);
    }
    return Ok(self::_share_reply(&[v_total.clone(), v_people.clone(), v_clean.clone()])?);
}
static SIG__share: rt::Sig = rt::Sig { name: "_share", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A decimal the way a person writes it: 0.125, 0.75, 12.
pub fn _dec(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_places = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(&rt::method(&{ let mut s61 = String::new(); rt::push_format(&mut s61, &v_value, &{ let mut s62 = String::new(); s62.push_str("."); rt::push_str(&mut s62, &v_places); s62.push_str("f"); V::from(s62) })?; V::from(s61) }, "rstrip", &[rt::k(K + 1 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
    return Ok({ let o63 = v_text.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /* 0 */).clone() } });
}
static SIG__dec: rt::Sig = rt::Sig { name: "_dec", params: &["value", "places"], positional: 2, vararg: false, kwarg: false };

/// Both directions: "3/4 as a decimal" and "0.25 as a fraction".
///
/// The number in the answer is the one the person wrote, so "0.375 as a fraction" says
/// 0.375 and not a rounded 0.38, and "1/8 as a decimal" says 0.125 rather than 0.12.
///
/// A share said as "1 in 10" is one part in ten, so it is 10% and not 1000%: the number before
/// "in" is the top of the fraction and the one after it is the bottom. Without this the line
/// was read as "10 as a percentage" and the answer was wrong by a factor of a hundred. A
/// percentage asked as a fraction or a decimal is the same sum the other way round, so
/// "25% as a fraction" is 1/4 and "25% as a decimal" is 0.25 rather than a lecture on fractions.
pub fn _fraction_decimal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_part = V::Undef;
    let mut v_written = V::Undef;
    let mut v_sign = V::Undef;
    let mut v_value = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 63).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p64_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p64_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        let p64_2 = rt::method(&v_match, "group", &[V::Int(3)], &[])?;
        v_top = p64_0;
        v_bottom = p64_1;
        v_kind = p64_2;
        if !rt::truthy(&v_bottom) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&v_kind, "startswith", &[rt::k(K + 64 /* percent */).clone()], &[])?) {
            return Ok({ let mut s65 = String::new(); rt::push_str(&mut s65, &v_top); s65.push_str(" in "); rt::push_str(&mut s65, &v_bottom); s65.push_str(" is "); rt::push_str(&mut s65, &self::_dec(&[rt::mul(&rt::div(&v_top, &v_bottom)?, &V::Int(100))?, V::Int(2)])?); s65.push_str("%."); V::from(s65) });
        }
        if rt::eq_str(&v_kind, "decimal") {
            return Ok({ let mut s66 = String::new(); rt::push_str(&mut s66, &v_top); s66.push_str(" in "); rt::push_str(&mut s66, &v_bottom); s66.push_str(" as a decimal is "); rt::push_str(&mut s66, &self::_exact_decimal(&[v_top.clone(), v_bottom.clone()])?); s66.push_str("."); V::from(s66) });
        }
        v_part = rt::method(&rt::b(B::fractions_Fraction, &[v_top.clone(), v_bottom.clone()], &[])?, "limit_denominator", &[V::Int(1000)], &[])?;
        return Ok({ let mut s67 = String::new(); rt::push_str(&mut s67, &v_top); s67.push_str(" in "); rt::push_str(&mut s67, &v_bottom); s67.push_str(" as a fraction is "); rt::push_str(&mut s67, &rt::getattr(&v_part, "numerator")?); s67.push_str("/"); rt::push_str(&mut s67, &rt::getattr(&v_part, "denominator")?); s67.push_str("."); V::from(s67) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 66).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_written = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
        v_sign = if rt::eq_str(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "%") { rt::k(K + 67 /* % */).clone() } else { rt::k(K + 68 /*  percent */).clone() };
        v_value = rt::b(B::float, &[rt::method(&v_written, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        if rt::eq_str(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "decimal") {
            return Ok({ let mut s68 = String::new(); rt::push_str(&mut s68, &v_written); rt::push_str(&mut s68, &v_sign); s68.push_str(" as a decimal is "); rt::push_str(&mut s68, &self::_dec(&[rt::div(&v_value, &V::Int(100))?, V::Int(6)])?); s68.push_str("."); V::from(s68) });
        }
        v_part = rt::method(&rt::b(B::fractions_Fraction, &[rt::div(&v_value, &V::Int(100))?], &[])?, "limit_denominator", &[V::Int(1000)], &[])?;
        if rt::eq(&rt::getattr(&v_part, "denominator")?, &V::Int(1)) {
            return Ok({ let mut s69 = String::new(); rt::push_str(&mut s69, &v_written); rt::push_str(&mut s69, &v_sign); s69.push_str(" as a fraction is "); rt::push_str(&mut s69, &rt::getattr(&v_part, "numerator")?); s69.push_str("."); V::from(s69) });
        }
        return Ok({ let mut s70 = String::new(); rt::push_str(&mut s70, &v_written); rt::push_str(&mut s70, &v_sign); s70.push_str(" as a fraction is "); rt::push_str(&mut s70, &rt::getattr(&v_part, "numerator")?); s70.push_str("/"); rt::push_str(&mut s70, &rt::getattr(&v_part, "denominator")?); s70.push_str("."); V::from(s70) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 69).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p71_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p71_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        v_top = p71_0;
        v_bottom = p71_1;
        if !rt::truthy(&v_bottom) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "startswith", &[rt::k(K + 64 /* percent */).clone()], &[])?) {
            return Ok({ let mut s72 = String::new(); rt::push_str(&mut s72, &v_top); s72.push_str("/"); rt::push_str(&mut s72, &v_bottom); s72.push_str(" is "); rt::push_str(&mut s72, &self::_dec(&[rt::mul(&rt::div(&v_top, &v_bottom)?, &V::Int(100))?, V::Int(2)])?); s72.push_str("%."); V::from(s72) });
        }
        return Ok({ let mut s73 = String::new(); rt::push_str(&mut s73, &v_top); s73.push_str("/"); rt::push_str(&mut s73, &v_bottom); s73.push_str(" as a decimal is "); rt::push_str(&mut s73, &self::_exact_decimal(&[v_top.clone(), v_bottom.clone()])?); s73.push_str("."); V::from(s73) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 70).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 71 /* \\s+of\\s+[\\d,.]+ */).clone(), rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    v_written = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
    v_value = rt::b(B::float, &[rt::method(&v_written, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if rt::eq_str(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "fraction") {
        v_part = rt::method(&rt::b(B::fractions_Fraction, &[v_value.clone()], &[])?, "limit_denominator", &[V::Int(1000)], &[])?;
        if rt::eq(&rt::getattr(&v_part, "denominator")?, &V::Int(1)) {
            return Ok({ let mut s74 = String::new(); rt::push_str(&mut s74, &v_written); s74.push_str(" is a whole number: "); rt::push_str(&mut s74, &rt::getattr(&v_part, "numerator")?); s74.push_str("."); V::from(s74) });
        }
        return Ok({ let mut s75 = String::new(); rt::push_str(&mut s75, &v_written); s75.push_str(" is "); rt::push_str(&mut s75, &rt::getattr(&v_part, "numerator")?); s75.push_str("/"); rt::push_str(&mut s75, &rt::getattr(&v_part, "denominator")?); s75.push_str("."); V::from(s75) });
    }
    return Ok({ let mut s76 = String::new(); rt::push_str(&mut s76, &v_written); s76.push_str(" as a percentage is "); rt::push_str(&mut s76, &self::_dec(&[rt::mul(&v_value, &V::Int(100))?, V::Int(2)])?); s76.push_str("%."); V::from(s76) });
}
static SIG__fraction_decimal: rt::Sig = rt::Sig { name: "_fraction_decimal", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A fraction as a decimal: 3/8 is 0.375, not 0.38, and 1/3 is 0.33 recurring.
///
/// A decimal that stops is written out in full, because "as a decimal" asks for the number
/// itself; one that never stops is rounded to two places and marked as recurring, so it does
/// not read as exact.
pub fn _exact_decimal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_top = a[0].clone();
    let mut v_bottom = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_prime = V::Undef;
    v_left = v_bottom.clone();
    'l78: for x77 in rt::iter(rt::k(K + 73))? {
        v_prime = x77;
        'l79: loop {
            if !rt::eq(&rt::rem(&v_left, &v_prime)?, &V::Int(0)) { break 'l79; }
            let mut y80 = v_left.clone();
            let z80 = v_prime.clone();
            y80 = rt::floor_div(&y80, &z80)?;
            v_left = y80;
        }
    }
    if rt::eq(&v_left, &V::Int(1)) {
        return Ok(rt::method(&rt::method(&{ let mut s81 = String::new(); rt::push_format(&mut s81, &rt::div(&v_top, &v_bottom)?, &{ let mut s82 = String::new(); s82.push_str(".6f"); V::from(s82) })?; V::from(s81) }, "rstrip", &[rt::k(K + 1 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?);
    }
    return Ok({ let mut s83 = String::new(); rt::push_str(&mut s83, &self::_number(&[rt::div(&v_top, &v_bottom)?])?); s83.push_str(" recurring"); V::from(s83) });
}
static SIG__exact_decimal: rt::Sig = rt::Sig { name: "_exact_decimal", params: &["top", "bottom"], positional: 2, vararg: false, kwarg: false };

/// A fraction as a decimal or percentage, or a fraction of a number.
pub fn _fraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_of = V::Undef;
    let mut v_total = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 74).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::k(K + 75 /* (-?\\d+)\\s+(?:over|upon)\\s+(\\d+) */).clone(), v_clean.clone()], &[])?;
    }
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let p84_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    let p84_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
    v_top = p84_0;
    v_bottom = p84_1;
    if rt::eq(&v_bottom, &V::Int(0)) {
        return Ok(V::None);
    }
    if rt::contains(&v_clean, rt::k(K + 65 /* decimal */))? {
        return Ok({ let mut s85 = String::new(); rt::push_str(&mut s85, &v_top); s85.push_str("/"); rt::push_str(&mut s85, &v_bottom); s85.push_str(" as a decimal is "); rt::push_str(&mut s85, &self::_exact_decimal(&[v_top.clone(), v_bottom.clone()])?); s85.push_str("."); V::from(s85) });
    }
    if rt::contains(&v_clean, rt::k(K + 64 /* percent */))? {
        return Ok({ let mut s86 = String::new(); rt::push_str(&mut s86, &v_top); s86.push_str("/"); rt::push_str(&mut s86, &v_bottom); s86.push_str(" is "); rt::push_str(&mut s86, &self::_number(&[rt::mul(&rt::div(&v_top, &v_bottom)?, &V::Int(100))?])?); s86.push_str("%."); V::from(s86) });
    }
    v_of = rt::b(B::re_search, &[rt::k(K + 76).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_of) {
        v_total = rt::b(B::float, &[rt::method(&rt::method(&v_of, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        return Ok({ let mut s87 = String::new(); rt::push_str(&mut s87, &v_top); s87.push_str("/"); rt::push_str(&mut s87, &v_bottom); s87.push_str(" of "); rt::push_str(&mut s87, &self::_number(&[v_total.clone()])?); s87.push_str(" is "); rt::push_str(&mut s87, &self::_number(&[rt::mul(&rt::div(&v_top, &v_bottom)?, &v_total)?])?); s87.push_str("."); V::from(s87) });
    }
    return Ok(V::None);
}
static SIG__fraction: rt::Sig = rt::Sig { name: "_fraction", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The same fraction with the common factors divided out, and what was divided out.
pub fn _reduced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_top = a[0].clone();
    let mut v_bottom = a[1].clone();
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    let p88_0 = rt::b(B::abs, &[v_top.clone()], &[])?;
    let p88_1 = rt::b(B::abs, &[v_bottom.clone()], &[])?;
    v_a = p88_0;
    v_b = p88_1;
    'l89: loop {
        if !rt::truthy(&v_b) { break 'l89; }
        let p90_0 = v_b.clone();
        let p90_1 = rt::rem(&v_a, &v_b)?;
        v_a = p90_0;
        v_b = p90_1;
    }
    if !rt::truthy(&v_a) {
        return Ok(V::tuple(vec![v_top.clone(), v_bottom.clone(), V::Int(1)]));
    }
    return Ok(V::tuple(vec![rt::floor_div(&v_top, &v_a)?, rt::floor_div(&v_bottom, &v_a)?, v_a.clone()]));
}
static SIG__reduced: rt::Sig = rt::Sig { name: "_reduced", params: &["top", "bottom"], positional: 2, vararg: false, kwarg: false };

/// "simplify 6 over 8": the same fraction with no common factor left.
pub fn _simplify(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_simple_top = V::Undef;
    let mut v_simple_bottom = V::Undef;
    let mut v_by = V::Undef;
    v_match = rt::b(B::re_search, &[rt::add(rt::k(K + 77 /* simplif(?:y|ies|ied)\\s+(?:the\\s+)?(?:fraction\\s+)? */), &rt::g(n::G__FRACTION))?, v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::add(&rt::g(n::G__FRACTION), rt::k(K + 78 /* \\s*(?:in|to)\\s+(?:its\\s+)?(?:simplest form|lowest terms) */))?, v_clean.clone()], &[])?;
    }
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let p91_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    let p91_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
    v_top = p91_0;
    v_bottom = p91_1;
    if (!rt::truthy(&v_bottom) || !rt::truthy(&v_top)) {
        return Ok(V::None);
    }
    let w92 = self::_reduced(&[v_top.clone(), v_bottom.clone()])?;
    let u92 = rt::unpack(&w92, 3)?;
    v_simple_top = u92[0].clone();
    v_simple_bottom = u92[1].clone();
    v_by = u92[2].clone();
    if rt::eq(&v_by, &V::Int(1)) {
        return Ok({ let mut s93 = String::new(); rt::push_str(&mut s93, &v_top); s93.push_str("/"); rt::push_str(&mut s93, &v_bottom); s93.push_str(" is already as simple as it goes: nothing divides both numbers."); V::from(s93) });
    }
    return Ok({ let mut s94 = String::new(); rt::push_str(&mut s94, &v_top); s94.push_str("/"); rt::push_str(&mut s94, &v_bottom); s94.push_str(" simplifies to "); rt::push_str(&mut s94, &v_simple_top); s94.push_str("/"); rt::push_str(&mut s94, &v_simple_bottom); s94.push_str(": divide the top and the bottom by "); rt::push_str(&mut s94, &v_by); s94.push_str("."); V::from(s94) });
}
static SIG__simplify: rt::Sig = rt::Sig { name: "_simplify", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "add 1/2 and 1/3": a common bottom, then the tops.
pub fn _add_fractions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_other = V::Undef;
    let mut v_top_a = V::Undef;
    let mut v_bottom_a = V::Undef;
    let mut v_sign = V::Undef;
    let mut v_top_b = V::Undef;
    let mut v_bottom_b = V::Undef;
    let mut v__ = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_top = V::Undef;
    let mut v_simple_top = V::Undef;
    let mut v_simple_bottom = V::Undef;
    let mut v_way = V::Undef;
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(&rt::g(n::G__FRACTION), rt::k(K + 79 /* \\s*(\\+|plus|and|minus|-)\\s* */))?, &rt::g(n::G__FRACTION))?, v_clean.clone()], &[])?;
    v_sentence = rt::add(&rt::add(&rt::add(rt::k(K + 80 /* (?:add|subtract|take away)\\s+(?:the fractions\\s+)? */), &rt::g(n::G__FRACTION))?, rt::k(K + 81 /* \\s+(?:and|from|to)\\s+ */))?, &rt::g(n::G__FRACTION))?;
    v_other = rt::b(B::re_search, &[v_sentence.clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p95_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p95_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        v_top_a = p95_0;
        v_bottom_a = p95_1;
        v_sign = if rt::contains(rt::k(K + 82), &rt::method(&v_match, "group", &[V::Int(3)], &[])?)? { rt::k(K + 18 /* - */).clone() } else { rt::k(K + 16 /* + */).clone() };
        let p96_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(4)], &[])?], &[])?;
        let p96_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(5)], &[])?], &[])?;
        v_top_b = p96_0;
        v_bottom_b = p96_1;
    } else {
        if rt::truthy(&v_other) {
            let p97_0 = rt::b(B::int, &[rt::method(&v_other, "group", &[V::Int(1)], &[])?], &[])?;
            let p97_1 = rt::b(B::int, &[rt::method(&v_other, "group", &[V::Int(2)], &[])?], &[])?;
            v_top_a = p97_0;
            v_bottom_a = p97_1;
            let p98_0 = rt::b(B::int, &[rt::method(&v_other, "group", &[V::Int(3)], &[])?], &[])?;
            let p98_1 = rt::b(B::int, &[rt::method(&v_other, "group", &[V::Int(4)], &[])?], &[])?;
            v_top_b = p98_0;
            v_bottom_b = p98_1;
            v_sign = if (rt::truthy(&rt::method(&v_clean, "startswith", &[rt::k(K + 83 /* subtract */).clone()], &[])?) || rt::contains(&v_clean, rt::k(K + 84 /* take away */))?) { rt::k(K + 18 /* - */).clone() } else { rt::k(K + 16 /* + */).clone() };
        } else {
            return Ok(V::None);
        }
    }
    if !(rt::truthy(&v_bottom_a) && rt::truthy(&v_bottom_b)) {
        return Ok(V::None);
    }
    let w99 = self::_reduced(&[v_bottom_a.clone(), v_bottom_b.clone()])?;
    let u99 = rt::unpack(&w99, 3)?;
    v__ = u99[0].clone();
    v__ = u99[1].clone();
    v_shared = u99[2].clone();
    v_bottom = rt::floor_div(&rt::mul(&v_bottom_a, &v_bottom_b)?, &{ let o100 = v_shared.clone(); if rt::truthy(&o100) { o100 } else { V::Int(1) } })?;
    let p101_0 = rt::floor_div(&v_bottom, &v_bottom_a)?;
    let p101_1 = rt::floor_div(&v_bottom, &v_bottom_b)?;
    v_left = p101_0;
    v_right = p101_1;
    v_top = rt::add(&rt::mul(&v_top_a, &v_left)?, &if rt::eq_str(&v_sign, "+") { rt::mul(&v_top_b, &v_right)? } else { rt::mul(&rt::neg(&v_top_b)?, &v_right)? })?;
    let w102 = self::_reduced(&[v_top.clone(), v_bottom.clone()])?;
    let u102 = rt::unpack(&w102, 3)?;
    v_simple_top = u102[0].clone();
    v_simple_bottom = u102[1].clone();
    v__ = u102[2].clone();
    v_way = if rt::eq_str(&v_sign, "+") { rt::k(K + 85 /* add the tops */).clone() } else { rt::k(K + 86 /* subtract the tops */).clone() };
    if rt::eq(&v_bottom_a, &v_bottom_b) {
        return Ok({ let mut s103 = String::new(); rt::push_str(&mut s103, &v_top_a); s103.push_str("/"); rt::push_str(&mut s103, &v_bottom_a); s103.push_str(" "); rt::push_str(&mut s103, &v_sign); s103.push_str(" "); rt::push_str(&mut s103, &v_top_b); s103.push_str("/"); rt::push_str(&mut s103, &v_bottom_b); s103.push_str(" = "); rt::push_str(&mut s103, &v_simple_top); s103.push_str("/"); rt::push_str(&mut s103, &v_simple_bottom); s103.push_str(": the bottoms are the same, so just "); rt::push_str(&mut s103, &v_way); s103.push_str("."); V::from(s103) });
    }
    return Ok({ let mut s104 = String::new(); rt::push_str(&mut s104, &v_top_a); s104.push_str("/"); rt::push_str(&mut s104, &v_bottom_a); s104.push_str(" "); rt::push_str(&mut s104, &v_sign); s104.push_str(" "); rt::push_str(&mut s104, &v_top_b); s104.push_str("/"); rt::push_str(&mut s104, &v_bottom_b); s104.push_str(" = "); rt::push_str(&mut s104, &v_simple_top); s104.push_str("/"); rt::push_str(&mut s104, &v_simple_bottom); s104.push_str(". Put both over "); rt::push_str(&mut s104, &v_bottom); s104.push_str(" ("); rt::push_str(&mut s104, &rt::mul(&v_top_a, &v_left)?); s104.push_str("/"); rt::push_str(&mut s104, &v_bottom); s104.push_str(" and "); rt::push_str(&mut s104, &rt::mul(&v_top_b, &v_right)?); s104.push_str("/"); rt::push_str(&mut s104, &v_bottom); s104.push_str("), "); rt::push_str(&mut s104, &v_way); s104.push_str(", then cancel down."); V::from(s104) });
}
static SIG__add_fractions: rt::Sig = rt::Sig { name: "_add_fractions", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The whole-number factors of one number, smallest first.
pub fn _factors_in_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_step = V::Undef;
    v_out = V::list(vec![]);
    v_step = V::Int(1);
    'l105: loop {
        if !rt::le(&rt::mul(&v_step, &v_step)?, &v_words)? { break 'l105; }
        if rt::eq(&rt::rem(&v_words, &v_step)?, &V::Int(0)) {
            let _ = rt::method(&v_out, "append", &[v_step.clone()], &[])?;
            if !rt::eq(&v_step, &rt::floor_div(&v_words, &v_step)?) {
                let _ = rt::method(&v_out, "append", &[rt::floor_div(&v_words, &v_step)?], &[])?;
            }
        }
        let z106 = V::Int(1);
        rt::iadd(&mut v_step, &z106)?;
    }
    return Ok(rt::b(B::sorted, &[v_out.clone()], &[])?);
}
static SIG__factors_in_list: rt::Sig = rt::Sig { name: "_factors_in_list", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// 1, 2, 3 and 6 - the way a list of numbers is written out loud.
pub fn _said_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_numbers = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l107: Vec<V> = Vec::new();
    for x108 in rt::iter(&v_numbers)? {
    let v_number = x108;
    l107.push(rt::str(&v_number));
    }
l107 });
    if rt::le(&V::int(rt::len(&v_said)?), &V::Int(1))? {
        return Ok(rt::method(rt::k(K + 5 /*  */), "join", &[v_said.clone()], &[])?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 87 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 88 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__said_list: rt::Sig = rt::Sig { name: "_said_list", params: &["numbers"], positional: 1, vararg: false, kwarg: false };

/// "the factors of 12", "what are the factors of 36", "list the factors of 24".
///
/// A factor is a number that divides in with nothing left over, and people ask for the list far
/// more often than they ask what the word means: "the factors of 12" reached nothing at all and
/// "what are the factors of 36" was answered with the definition of a factor. The definition is
/// kept as the second sentence, where it belongs.
pub fn _the_factors(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_times = V::Undef;
    let mut v_left = V::Undef;
    let mut v_base = V::Undef;
    let mut v_factors = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_small = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 89).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 90).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_asked = V::list(vec![rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?]);
        if rt::truthy(&rt::method(&v_found, "group", &[V::Int(2)], &[])?) {
            let _ = rt::method(&v_asked, "append", &[rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(2)], &[])?], &[])?], &[])?;
        }
        v_whole = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(3)], &[])?], &[])?;
        if (rt::lt(&v_whole, &V::Int(1))? || rt::gt(&rt::b(B::max, &[v_asked.clone()], &[])?, &V::Int(1000000))?) {
            return Ok(V::None);
        }
        v_said = V::list(vec![]);
        'l110: for x109 in rt::iter(&v_asked)? {
            v_number = x109;
            if rt::gt(&v_number, &v_whole)? {
                let _ = rt::method(&v_said, "append", &[{ let mut s111 = String::new(); rt::push_str(&mut s111, &v_number); s111.push_str(" is bigger than "); rt::push_str(&mut s111, &v_whole); s111.push_str(", so no: it cannot divide into it even once."); V::from(s111) }], &[])?;
            } else {
                if rt::eq(&rt::rem(&v_whole, &v_number)?, &V::Int(0)) {
                    let _ = rt::method(&v_said, "append", &[{ let mut s112 = String::new(); rt::push_str(&mut s112, &v_number); s112.push_str(" is a factor of "); rt::push_str(&mut s112, &v_whole); s112.push_str(": "); rt::push_str(&mut s112, &v_whole); s112.push_str(" divided by "); rt::push_str(&mut s112, &v_number); s112.push_str(" is "); rt::push_str(&mut s112, &rt::floor_div(&v_whole, &v_number)?); s112.push_str("."); V::from(s112) }], &[])?;
                } else {
                    v_times = rt::floor_div(&v_whole, &v_number)?;
                    v_left = rt::sub(&v_whole, &rt::mul(&v_times, &v_number)?)?;
                    let _ = rt::method(&v_said, "append", &[{ let mut s113 = String::new(); rt::push_str(&mut s113, &v_number); s113.push_str(" is not a factor of "); rt::push_str(&mut s113, &v_whole); s113.push_str(": "); rt::push_str(&mut s113, &v_number); s113.push_str(" goes in "); rt::push_str(&mut s113, &v_times); s113.push_str(" time"); rt::push_str(&mut s113, &if !rt::eq(&v_times, &V::Int(1)) { rt::k(K + 91 /* s */).clone() } else { rt::k(K + 5 /*  */).clone() }); s113.push_str(" with "); rt::push_str(&mut s113, &v_left); s113.push_str(" left over."); V::from(s113) }], &[])?;
                }
            }
        }
        if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
            return Ok(rt::index(&v_said, &V::Int(0))?);
        }
        return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_said.clone()], &[])?);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 92 /* \\bis\\s+(\\d+)\\s+a\\s+multiple\\s+of\\s+(\\d+)\\b */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        let p114_0 = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        let p114_1 = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(2)], &[])?], &[])?;
        v_number = p114_0;
        v_base = p114_1;
        if (!rt::truthy(&v_base) || rt::gt(&rt::b(B::max, &[v_number.clone(), v_base.clone()], &[])?, &V::Int(1000000))?) {
            return Ok(V::None);
        }
        if rt::eq(&rt::rem(&v_number, &v_base)?, &V::Int(0)) {
            return Ok({ let mut s115 = String::new(); s115.push_str("Yes: "); rt::push_str(&mut s115, &v_number); s115.push_str(" is "); rt::push_str(&mut s115, &v_base); s115.push_str(" x "); rt::push_str(&mut s115, &rt::floor_div(&v_number, &v_base)?); s115.push_str(", so it is in the "); rt::push_str(&mut s115, &v_base); s115.push_str(" times table."); V::from(s115) });
        }
        return Ok({ let mut s116 = String::new(); s116.push_str("No: "); rt::push_str(&mut s116, &v_base); s116.push_str(" x "); rt::push_str(&mut s116, &rt::floor_div(&v_number, &v_base)?); s116.push_str(" is "); rt::push_str(&mut s116, &rt::mul(&v_base, &rt::floor_div(&v_number, &v_base)?)?); s116.push_str(", and "); rt::push_str(&mut s116, &v_base); s116.push_str(" x "); rt::push_str(&mut s116, &rt::add(&rt::floor_div(&v_number, &v_base)?, &V::Int(1))?); s116.push_str(" is "); rt::push_str(&mut s116, &rt::mul(&v_base, &rt::add(&rt::floor_div(&v_number, &v_base)?, &V::Int(1))?)?); s116.push_str(", so "); rt::push_str(&mut s116, &v_number); s116.push_str(" is not in the "); rt::push_str(&mut s116, &v_base); s116.push_str(" times table."); V::from(s116) });
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 93 /* \\bfactors? of\\s+(\\d+)\\b(?!\\s*(?:and|&)\\b) */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_number = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        if (rt::lt(&v_number, &V::Int(1))? || rt::gt(&v_number, &V::Int(100000))?) {
            return Ok(V::None);
        }
        v_factors = self::_factors_in_list(&[v_number.clone()])?;
        v_pairs = V::list(vec![]);
        'l118: for x117 in rt::iter(&v_factors)? {
            v_small = x117;
            if rt::gt(&rt::mul(&v_small, &v_small)?, &v_number)? {
                break 'l118;
            }
            let _ = rt::method(&v_pairs, "append", &[{ let mut s119 = String::new(); rt::push_str(&mut s119, &v_small); s119.push_str(" x "); rt::push_str(&mut s119, &rt::floor_div(&v_number, &v_small)?); V::from(s119) }], &[])?;
        }
        v_said = { let mut s120 = String::new(); s120.push_str("The factors of "); rt::push_str(&mut s120, &v_number); s120.push_str(" are "); rt::push_str(&mut s120, &self::_said_list(&[v_factors.clone()])?); s120.push_str(": those are the numbers that divide into "); rt::push_str(&mut s120, &v_number); s120.push_str(" with nothing left over, counting 1 and "); rt::push_str(&mut s120, &v_number); s120.push_str(" itself."); V::from(s120) };
        if rt::eq(&V::int(rt::len(&v_factors)?), &V::Int(2)) {
            return Ok(rt::add(&v_said, &{ let mut s121 = String::new(); s121.push_str(" That makes "); rt::push_str(&mut s121, &v_number); s121.push_str(" a prime number."); V::from(s121) })?);
        }
        let z122 = { let mut s123 = String::new(); s123.push_str(" You only have to try up to "); rt::push_str(&mut s123, &rt::b(B::int, &[rt::pow(&v_number, &V::Float(0.5))?], &[])?); s123.push_str(" - the square root - because "); V::from(s123) };
        rt::iadd(&mut v_said, &z122)?;
        let z124 = rt::add(&rt::add(rt::k(K + 94 /* the pairs do the rest:  */), &rt::method(rt::k(K + 87 /* ,  */), "join", &[v_pairs.clone()], &[])?)?, rt::k(K + 2 /* . */))?;
        rt::iadd(&mut v_said, &z124)?;
        return Ok(v_said.clone());
    }
    return Ok(V::None);
}
static SIG__the_factors: rt::Sig = rt::Sig { name: "_the_factors", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "highest common factor of 12 and 18", "lowest common multiple of 4 and 6".
pub fn _common_factors(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_asked = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    v_asked = V::None;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 95).clone(), v_clean.clone()], &[])?) {
        v_asked = rt::k(K + 96 /* highest common factor */).clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 97 /* lowest common multiple|least common multiple|\\blcm\\b */).clone(), v_clean.clone()], &[])?) {
            v_asked = rt::k(K + 98 /* lowest common multiple */).clone();
        }
    }
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_numbers = rt::b(B::re_findall, &[rt::k(K + 99 /* \\b(\\d+)\\b */).clone(), v_clean.clone()], &[])?;
    if rt::lt(&V::int(rt::len(&v_numbers)?), &V::Int(2))? {
        return Ok(V::None);
    }
    let p125_0 = rt::b(B::int, &[rt::index(&v_numbers, &V::Int(0))?], &[])?;
    let p125_1 = rt::b(B::int, &[rt::index(&v_numbers, &V::Int(1))?], &[])?;
    v_first = p125_0;
    v_second = p125_1;
    if (!rt::truthy(&v_first) || !rt::truthy(&v_second)) {
        return Ok(V::None);
    }
    let p126_0 = v_first.clone();
    let p126_1 = v_second.clone();
    v_a = p126_0;
    v_b = p126_1;
    'l127: loop {
        if !rt::truthy(&v_b) { break 'l127; }
        let p128_0 = v_b.clone();
        let p128_1 = rt::rem(&v_a, &v_b)?;
        v_a = p128_0;
        v_b = p128_1;
    }
    if rt::eq_str(&v_asked, "highest common factor") {
        return Ok({ let mut s129 = String::new(); s129.push_str("The highest common factor of "); rt::push_str(&mut s129, &v_first); s129.push_str(" and "); rt::push_str(&mut s129, &v_second); s129.push_str(" is "); rt::push_str(&mut s129, &v_a); s129.push_str("."); V::from(s129) });
    }
    return Ok({ let mut s130 = String::new(); s130.push_str("The lowest common multiple of "); rt::push_str(&mut s130, &v_first); s130.push_str(" and "); rt::push_str(&mut s130, &v_second); s130.push_str(" is "); rt::push_str(&mut s130, &rt::mul(&rt::floor_div(&v_first, &v_a)?, &v_second)?); s130.push_str("."); V::from(s130) });
}
static SIG__common_factors: rt::Sig = rt::Sig { name: "_common_factors", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "round 3.456 to two decimal places", "round 2.5 to the nearest whole number".
pub fn _round_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_near = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_written = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_value = V::Undef;
    let mut v_why = V::Undef;
    let mut v_word = V::Undef;
    let mut v_below = V::Undef;
    let mut v_stepped = V::Undef;
    let mut v_what = V::Undef;
    let mut v_places = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_rounded = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 100).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_near = rt::b(B::re_search, &[rt::k(K + 101).clone(), v_clean.clone()], &[])?;
        if (!rt::truthy(&v_near) || !rt::contains(&rt::g(n::G__NEAREST), &rt::method(&v_near, "group", &[V::Int(2)], &[])?)?) {
            v_bare = rt::b(B::re_search, &[rt::k(K + 102 /* \\bround\\s+(-?\\d+\\.\\d+)\\s*$ */).clone(), v_clean.clone()], &[])?;
            if !rt::truthy(&v_bare) {
                return Ok(V::None);
            }
            v_written = rt::method(&v_bare, "group", &[V::Int(1)], &[])?;
            v_kept = self::_places(&[v_written.clone(), V::Int(0)])?;
            v_value = rt::b(B::decimal_Decimal, &[rt::str(&v_written)], &[])?;
            v_why = if rt::gt(&rt::method(&v_value, "quantize", &[rt::b(B::decimal_Decimal, &[V::Int(1)], &[])?], &[("rounding", rt::g(n::G_ROUND_HALF_UP))])?, &v_value)? { rt::k(K + 103 /* up */).clone() } else { rt::k(K + 104 /* down */).clone() };
            return Ok({ let mut s131 = String::new(); rt::push_str(&mut s131, &v_written); s131.push_str(" is "); rt::push_str(&mut s131, &v_kept); s131.push_str(" to the nearest whole number: the digit after the point decides it, so the whole number goes "); rt::push_str(&mut s131, &v_why); s131.push_str("."); V::from(s131) });
        }
        let p132_0 = rt::method(&v_near, "group", &[V::Int(1)], &[])?;
        let p132_1 = rt::method(&v_near, "group", &[V::Int(2)], &[])?;
        v_written = p132_0;
        v_word = p132_1;
        v_below = rt::index(&rt::g(n::G__NEAREST), &v_word)?;
        if rt::truthy(&v_below) {
            v_stepped = rt::method(&rt::b(B::decimal_Decimal, &[rt::str(&v_written)], &[])?, "quantize", &[rt::method(&rt::b(B::decimal_Decimal, &[V::Int(1)], &[])?, "scaleb", &[rt::neg(&v_below)?], &[])?], &[("rounding", rt::g(n::G_ROUND_HALF_UP))])?;
            return Ok({ let mut s133 = String::new(); rt::push_str(&mut s133, &v_written); s133.push_str(" is "); rt::push_format(&mut s133, &v_stepped, &{ let mut s134 = String::new(); s134.push_str("f"); V::from(s134) })?; s133.push_str(" to the nearest "); rt::push_str(&mut s133, &v_word); s133.push_str("."); V::from(s133) });
        }
        v_what = if rt::eq(&rt::index(&rt::g(n::G__NEAREST), &v_word)?, &V::Int(0)) { rt::k(K + 105 /* whole number */).clone() } else { v_word.clone() };
        return Ok({ let mut s135 = String::new(); rt::push_str(&mut s135, &v_written); s135.push_str(" is "); rt::push_str(&mut s135, &self::_places(&[v_written.clone(), V::Int(0)])?); s135.push_str(" to the nearest "); rt::push_str(&mut s135, &v_what); s135.push_str("."); V::from(s135) });
    }
    v_written = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    v_value = rt::b(B::float, &[v_written.clone()], &[])?;
    v_places = rt::get(&rt::g(n::G__PLACES), &rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
    if rt::is_none(&v_places) {
        return Ok(V::None);
    }
    v_plural = if !rt::eq(&v_places, &V::Int(1)) { rt::k(K + 91 /* s */).clone() } else { rt::k(K + 5 /*  */).clone() };
    if rt::contains(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, rt::k(K + 106 /* figure */))? {
        if !rt::truthy(&v_value) {
            return Ok(V::None);
        }
        v_digits = rt::sub(&rt::sub(&v_places, &rt::b(B::int, &[rt::b(B::math_floor, &[rt::b(B::math_log10, &[rt::b(B::abs, &[v_value.clone()], &[])?], &[])?], &[])?], &[])?)?, &V::Int(1))?;
        v_rounded = rt::b(B::round, &[v_value.clone(), v_digits.clone()], &[])?;
        return Ok({ let mut s136 = String::new(); rt::push_str(&mut s136, &v_written); s136.push_str(" is "); rt::push_str(&mut s136, &self::_number(&[v_rounded.clone()])?); s136.push_str(" to "); rt::push_str(&mut s136, &rt::method(&v_match, "group", &[V::Int(2)], &[])?); s136.push_str(" significant figure"); rt::push_str(&mut s136, &v_plural); s136.push_str("."); V::from(s136) });
    }
    return Ok({ let mut s137 = String::new(); rt::push_str(&mut s137, &v_written); s137.push_str(" is "); rt::push_str(&mut s137, &self::_places(&[v_written.clone(), v_places.clone()])?); s137.push_str(" to "); rt::push_str(&mut s137, &rt::method(&v_match, "group", &[V::Int(2)], &[])?); s137.push_str(" decimal place"); rt::push_str(&mut s137, &v_plural); s137.push_str("."); V::from(s137) });
}
static SIG__round_to: rt::Sig = rt::Sig { name: "_round_to", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A decimal rounded by the hand rule, so 2.675 is 2.68.
///
/// `round(2.675, 2)` gives 2.67, because 2.675 is stored just under itself in binary and the
/// half never arrives; a school answer has to round a half up, which is what Decimal does on
/// the digits as written.
pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_written = a[0].clone();
    let mut v_places = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_text = V::Undef;
    v_kept = rt::method(&rt::b(B::decimal_Decimal, &[rt::str(&v_written)], &[])?, "quantize", &[rt::method(&rt::b(B::decimal_Decimal, &[V::Int(1)], &[])?, "scaleb", &[rt::neg(&v_places)?], &[])?], &[("rounding", rt::g(n::G_ROUND_HALF_UP))])?;
    v_text = { let mut s138 = String::new(); rt::push_format(&mut s138, &v_kept, &{ let mut s139 = String::new(); s139.push_str("f"); V::from(s139) })?; V::from(s138) };
    if !rt::contains(&v_text, rt::k(K + 2 /* . */))? {
        return Ok(v_text.clone());
    }
    return Ok({ let o140 = rt::method(&rt::method(&v_text, "rstrip", &[rt::k(K + 1 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?; if rt::truthy(&o140) { o140 } else { rt::k(K + 1 /* 0 */).clone() } });
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &["written", "places"], positional: 2, vararg: false, kwarg: false };

/// The circumference of a circle, from its radius or its diameter.
pub fn _circle_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_radius = V::Undef;
    let mut v_around = V::Undef;
    if !rt::contains(&v_clean, rt::k(K + 107 /* circumference */))? {
        return Ok(V::None);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 108 /* radius\\s*(?:of\\s*)?(\\d+(?:\\.\\d+)?) */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_radius = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    } else {
        v_match = rt::b(B::re_search, &[rt::k(K + 109 /* diameter\\s*(?:of\\s*)?(\\d+(?:\\.\\d+)?) */).clone(), v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
        v_radius = rt::div(&rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(2))?;
    }
    v_around = rt::mul(&rt::mul(&V::Int(2), &V::Float(3.141592653589793))?, &v_radius)?;
    return Ok({ let mut s141 = String::new(); s141.push_str("The circumference is 2 x pi x radius, so about "); rt::push_str(&mut s141, &self::_number(&[rt::b(B::round, &[v_around.clone(), V::Int(2)], &[])?])?); s141.push_str(" (3.14 x "); rt::push_str(&mut s141, &self::_number(&[rt::b(B::round, &[rt::mul(&V::Int(2), &v_radius)?, V::Int(2)], &[])?])?); s141.push_str(")."); V::from(s141) });
}
static SIG__circle_measure: rt::Sig = rt::Sig { name: "_circle_measure", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "volume of a box 10cm by 5cm by 2cm": length x width x height.
pub fn _box_volume(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_numbers = V::Undef;
    let mut v_length = V::Undef;
    let mut v_width = V::Undef;
    let mut v_height = V::Undef;
    let mut v_volume = V::Undef;
    let mut v_unit = V::Undef;
    if !rt::contains(&v_clean, rt::k(K + 110 /* volume */))? {
        return Ok(V::None);
    }
    v_numbers = rt::b(B::re_findall, &[rt::k(K + 111).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_numbers) {
        return Ok(V::None);
    }
    let w144 = rt::generator({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::index(&v_numbers, &V::Int(0))?)? {
    let v_size = x143;
    l142.push(rt::b(B::float, &[v_size.clone()], &[])?);
    }
l142 });
    let u144 = rt::unpack(&w144, 3)?;
    v_length = u144[0].clone();
    v_width = u144[1].clone();
    v_height = u144[2].clone();
    v_volume = rt::mul(&rt::mul(&v_length, &v_width)?, &v_height)?;
    v_unit = if rt::contains(&v_clean, rt::k(K + 112 /* cm */))? { rt::k(K + 112 /* cm */).clone() } else { if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 113 /* \\bmetres?\\b|\\bm\\b */).clone(), v_clean.clone()], &[])?) { rt::k(K + 114 /* m */).clone() } else { rt::k(K + 5 /*  */).clone() } };
    return Ok({ let mut s145 = String::new(); rt::push_str(&mut s145, &self::_number(&[v_length.clone()])?); s145.push_str(" x "); rt::push_str(&mut s145, &self::_number(&[v_width.clone()])?); s145.push_str(" x "); rt::push_str(&mut s145, &self::_number(&[v_height.clone()])?); s145.push_str(" is "); rt::push_str(&mut s145, &self::_number(&[rt::b(B::round, &[v_volume.clone(), V::Int(2)], &[])?])?); rt::push_str(&mut s145, &if rt::truthy(&v_unit) { rt::add(&rt::add(rt::k(K + 7 /*   */), &v_unit)?, rt::k(K + 115 /* 3 */))? } else { rt::k(K + 5 /*  */).clone() }); s145.push_str("."); V::from(s145) });
}
static SIG__box_volume: rt::Sig = rt::Sig { name: "_box_volume", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// (m, (p, q, r, s)) for m(px + q)(rx + s) in whole numbers, or None.
///
/// The common factor comes out first: 2x squared minus 8 is 2(x - 2)(x + 2), and searching
/// the brackets alone found (x - 2)(2x + 4), which is right but not the way it is written.
pub fn _factorised(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a = a[0].clone();
    let mut v_b = a[1].clone();
    let mut v_c = a[2].clone();
    let mut v_common = V::Undef;
    let mut v_number = V::Undef;
    let mut v_reach = V::Undef;
    let mut v_p = V::Undef;
    let mut v_r = V::Undef;
    let mut v_q = V::Undef;
    let mut v_top = V::Undef;
    let mut v_s = V::Undef;
    if (!rt::eq(&v_a, &rt::b(B::int, &[v_a.clone()], &[])?) || !rt::eq(&v_b, &rt::b(B::int, &[v_b.clone()], &[])?) || !rt::eq(&v_c, &rt::b(B::int, &[v_c.clone()], &[])?) || rt::lt(&v_a, &V::Int(1))?) {
        return Ok(V::None);
    }
    let p146_0 = rt::b(B::int, &[v_a.clone()], &[])?;
    let p146_1 = rt::b(B::int, &[v_b.clone()], &[])?;
    let p146_2 = rt::b(B::int, &[v_c.clone()], &[])?;
    v_a = p146_0;
    v_b = p146_1;
    v_c = p146_2;
    v_common = V::Int(0);
    'l148: for x147 in rt::iter(&V::tuple(vec![v_a.clone(), v_b.clone(), v_c.clone()]))? {
        v_number = x147;
        v_common = self::_gcd(&[v_common.clone(), v_number.clone()])?;
    }
    if rt::lt(&v_common, &V::Int(1))? {
        v_common = V::Int(1);
    }
    let p149_0 = rt::floor_div(&v_a, &v_common)?;
    let p149_1 = rt::floor_div(&v_b, &v_common)?;
    let p149_2 = rt::floor_div(&v_c, &v_common)?;
    v_a = p149_0;
    v_b = p149_1;
    v_c = p149_2;
    v_reach = rt::add(&rt::add(&rt::b(B::abs, &[v_b.clone()], &[])?, &rt::b(B::abs, &[v_c.clone()], &[])?)?, &V::Int(1))?;
    'l151: for x150 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&v_a, &V::Int(1))?], &[])?)? {
        v_p = x150;
        if rt::truthy(&rt::rem(&v_a, &v_p)?) {
            continue 'l151;
        }
        v_r = rt::floor_div(&v_a, &v_p)?;
        'l153: for x152 in rt::iter(&rt::b(B::range, &[rt::neg(&v_reach)?, rt::add(&v_reach, &V::Int(1))?], &[])?)? {
            v_q = x152;
            v_top = rt::sub(&v_b, &rt::mul(&v_r, &v_q)?)?;
            if rt::truthy(&rt::rem(&v_top, &v_p)?) {
                continue 'l153;
            }
            v_s = rt::floor_div(&v_top, &v_p)?;
            if rt::eq(&rt::mul(&v_q, &v_s)?, &v_c) {
                return Ok(V::tuple(vec![v_common.clone(), V::tuple(vec![v_p.clone(), v_q.clone(), v_r.clone(), v_s.clone()])]));
            }
        }
    }
    return Ok(V::None);
}
static SIG__factorised: rt::Sig = rt::Sig { name: "_factorised", params: &["a", "b", "c"], positional: 3, vararg: false, kwarg: false };

pub fn _gcd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    'l154: loop {
        if !rt::truthy(&v_other) { break 'l154; }
        let p155_0 = v_other.clone();
        let p155_1 = rt::rem(&v_one, &v_other)?;
        v_one = p155_0;
        v_other = p155_1;
    }
    return Ok(rt::b(B::abs, &[v_one.clone()], &[])?);
}
static SIG__gcd: rt::Sig = rt::Sig { name: "_gcd", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// (1, 3, 1, 4) said as (x + 3)(x + 4), and twice the same bracket as (x + 1)^2.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_common = V::Undef;
    let mut v_p = V::Undef;
    let mut v_q = V::Undef;
    let mut v_r = V::Undef;
    let mut v_s = V::Undef;
    let mut v_bracket = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_said = V::Undef;
    let w156 = v_found.clone();
    let u156 = rt::unpack(&w156, 2)?;
    v_common = u156[0].clone();
    let w157 = u156[1].clone();
    let u157 = rt::unpack(&w157, 4)?;
    v_p = u157[0].clone();
    v_q = u157[1].clone();
    v_r = u157[2].clone();
    v_s = u157[3].clone();
    v_bracket = { static SIG: rt::Sig = rt::Sig { name: "bracket", params: &["lead", "tail"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_tail = a[1].clone();
    let mut v_left = V::Undef;
    v_left = if rt::eq(&v_lead, &V::Int(1)) { rt::k(K + 116 /* x */).clone() } else { { let mut s158 = String::new(); rt::push_str(&mut s158, &v_lead); s158.push_str("x"); V::from(s158) } };
    if !rt::truthy(&v_tail) {
        return Ok({ let mut s159 = String::new(); s159.push_str("("); rt::push_str(&mut s159, &v_left); s159.push_str(")"); V::from(s159) });
    }
    return Ok(if rt::gt(&v_tail, &V::Int(0))? { { let mut s160 = String::new(); s160.push_str("("); rt::push_str(&mut s160, &v_left); s160.push_str(" + "); rt::push_str(&mut s160, &v_tail); s160.push_str(")"); V::from(s160) } } else { { let mut s161 = String::new(); s161.push_str("("); rt::push_str(&mut s161, &v_left); s161.push_str(" - "); rt::push_str(&mut s161, &rt::b(B::abs, &[v_tail.clone()], &[])?); s161.push_str(")"); V::from(s161) } });
}) };
    let p162_0 = rt::call(&v_bracket.clone(), &[v_p.clone(), v_q.clone()], &[])?;
    let p162_1 = rt::call(&v_bracket.clone(), &[v_r.clone(), v_s.clone()], &[])?;
    v_first = p162_0;
    v_second = p162_1;
    if (!rt::eq(&v_common, &V::Int(1)) && rt::eq_str(&v_first, "(x)")) {
        return Ok({ let mut s163 = String::new(); rt::push_str(&mut s163, &v_common); s163.push_str("x"); rt::push_str(&mut s163, &v_second); V::from(s163) });
    }
    v_said = if rt::eq(&v_first, &v_second) { { let mut s164 = String::new(); rt::push_str(&mut s164, &v_first); s164.push_str("^2"); V::from(s164) } } else { rt::add(&v_first, &v_second)? };
    return Ok(if rt::eq(&v_common, &V::Int(1)) { v_said.clone() } else { { let mut s165 = String::new(); rt::push_str(&mut s165, &v_common); rt::push_str(&mut s165, &v_said); V::from(s165) } });
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// A quadratic equation with x squared in it, worked out: "x squared + 5x + 6 = 0".
pub fn _quadratic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_b = V::Undef;
    let mut v_linear = V::Undef;
    let mut v_size = V::Undef;
    let mut v_c = V::Undef;
    let mut v_constant = V::Undef;
    let mut v_right = V::Undef;
    let mut v_side = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_a = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_discriminant = V::Undef;
    let mut v_factorised = V::Undef;
    let mut v_wants_brackets = V::Undef;
    let mut v_root = V::Undef;
    let mut v_said = V::Undef;
    let mut v_roots = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_left = V::Undef;
    let mut v_high = V::Undef;
    let mut v_exact = V::Undef;
    v_text = v_clean.clone();
    'l167: for x166 in rt::iter(&rt::g(n::G__MATHS_WORDS))? {
        let w168 = x166;
        let u168 = rt::unpack(&w168, 2)?;
        v_pattern = u168[0].clone();
        v_swap = u168[1].clone();
        v_text = rt::b(B::re_sub, &[v_pattern.clone(), v_swap.clone(), v_text.clone()], &[])?;
    }
    v_text = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 118 /* \\s+ */).clone(), rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?)?;
    v_lead = rt::b(B::re_search, &[rt::k(K + 119 /* (?:^|\\s)([+-]?\\d*\\.?\\d*)\\s*\\*?\\s*x\\s*\\^\\s*2 */).clone(), v_text.clone()], &[])?;
    if !rt::truthy(&v_lead) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::slice(&v_text, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_b = V::Float(0.0);
    v_linear = rt::b(B::re_match, &[rt::k(K + 120 /* ([+-])\\s*(\\d*\\.?\\d*)\\s*\\*?\\s*x(?![\\w^]) */).clone(), v_rest.clone()], &[])?;
    if rt::truthy(&v_linear) {
        v_size = if rt::truthy(&rt::method(&v_linear, "group", &[V::Int(2)], &[])?) { rt::b(B::float, &[rt::method(&v_linear, "group", &[V::Int(2)], &[])?], &[])? } else { V::Float(1.0) };
        v_b = if rt::eq_str(&rt::method(&v_linear, "group", &[V::Int(1)], &[])?, "+") { v_size.clone() } else { rt::neg(&v_size)? };
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_linear, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_c = V::Float(0.0);
    v_constant = rt::b(B::re_match, &[rt::k(K + 121 /* ([+-])\\s*(\\d*\\.?\\d*) */).clone(), v_rest.clone()], &[])?;
    if rt::truthy(&v_constant) {
        v_size = if rt::truthy(&rt::method(&v_constant, "group", &[V::Int(2)], &[])?) { rt::b(B::float, &[rt::method(&v_constant, "group", &[V::Int(2)], &[])?], &[])? } else { V::Float(1.0) };
        v_c = if rt::eq_str(&rt::method(&v_constant, "group", &[V::Int(1)], &[])?, "+") { v_size.clone() } else { rt::neg(&v_size)? };
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_constant, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_right = V::Float(0.0);
    if rt::truthy(&rt::method(&v_rest, "startswith", &[rt::k(K + 122 /* = */).clone()], &[])?) {
        v_side = rt::strip(&rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)?;
        if !rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 123 /* [+-]?\\d+\\.?\\d* */).clone(), v_side.clone()], &[])?) {
            return Ok(V::None);
        }
        v_right = rt::b(B::float, &[v_side.clone()], &[])?;
        v_rest = rt::k(K + 5 /*  */).clone();
    }
    if rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_raw = rt::method(&v_lead, "group", &[V::Int(1)], &[])?;
    v_a = if rt::contains(rt::k(K + 124), &v_raw)? { V::Float(1.0) } else { if rt::eq_str(&v_raw, "-") { V::Float(-1.0) } else { rt::b(B::float, &[v_raw.clone()], &[])? } };
    if !rt::truthy(&v_a) {
        return Ok(V::None);
    }
    v_asked = rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 125 /* ^2 */).clone(), rt::k(K + 7 /*   */).clone()], &[])?)?;
    if (rt::eq(&v_right, &V::Int(0)) && !{ let mut r169 = false;
    'g169: for x170 in rt::iter(&rt::g(n::G__QUADRATIC_ASK))? {
    let v_word = x170;
    if rt::contains(&v_asked, &v_word)? { r169 = true; break 'g169; }
    }
r169 }) {
        return Ok(V::None);
    }
    let z171 = v_right.clone();
    rt::isub(&mut v_c, &z171)?;
    v_discriminant = rt::sub(&rt::mul(&v_b, &v_b)?, &rt::mul(&rt::mul(&V::Int(4), &v_a)?, &v_c)?)?;
    v_factorised = self::_factorised(&[v_a.clone(), v_b.clone(), v_c.clone()])?;
    v_wants_brackets = V::Bool({ let mut r172 = false;
    'g172: for x173 in rt::iter(&rt::g(n::G__FACTOR_ASK))? {
    let v_word = x173;
    if rt::contains(&v_asked, &v_word)? { r172 = true; break 'g172; }
    }
r172 });
    if rt::lt(&v_discriminant, &V::Float(-1e-09))? {
        if rt::truthy(&v_wants_brackets) {
            return Ok({ let mut s174 = String::new(); s174.push_str("It does not factorise with whole numbers, and no real number solves it either: the square of a number is never negative, so the formula stops at the square root of a negative number."); V::from(s174) });
        }
        return Ok({ let mut s175 = String::new(); s175.push_str("No real number solves that: the square of a number is never negative, so there is no real answer. (The formula gives the square root of a negative number here.)"); V::from(s175) });
    }
    if rt::lt(&rt::b(B::abs, &[v_discriminant.clone()], &[])?, &V::Float(1e-09))? {
        v_root = rt::div(&rt::neg(&v_b)?, &rt::mul(&V::Int(2), &v_a)?)?;
        if (rt::truthy(&v_wants_brackets) && rt::truthy(&v_factorised)) {
            return Ok({ let mut s176 = String::new(); s176.push_str("It factorises as "); rt::push_str(&mut s176, &self::_said(&[v_factorised.clone()])?); s176.push_str(", so x = "); rt::push_str(&mut s176, &self::_number(&[v_root.clone()])?); s176.push_str(" is the only answer: both brackets are the same, which is why there is one root, not two."); V::from(s176) });
        }
        v_said = { let mut s177 = String::new(); s177.push_str("x = "); rt::push_str(&mut s177, &self::_number(&[v_root.clone()])?); s177.push_str(". There is one answer, not two, because both roots of the formula are the same."); V::from(s177) };
        if rt::truthy(&v_factorised) {
            let z178 = { let mut s179 = String::new(); s179.push_str(" The factorised form is "); rt::push_str(&mut s179, &self::_said(&[v_factorised.clone()])?); s179.push_str("."); V::from(s179) };
            rt::iadd(&mut v_said, &z178)?;
        }
        return Ok(v_said.clone());
    }
    v_roots = rt::b(B::sorted, &[V::tuple(vec![rt::div(&rt::add(&rt::neg(&v_b)?, &rt::pow(&v_discriminant, &V::Float(0.5))?)?, &rt::mul(&V::Int(2), &v_a)?)?, rt::div(&rt::sub(&rt::neg(&v_b)?, &rt::pow(&v_discriminant, &V::Float(0.5))?)?, &rt::mul(&V::Int(2), &v_a)?)?])], &[])?;
    v_whole = V::Bool({ let mut r180 = true;
    'g180: for x181 in rt::iter(&v_roots)? {
    let v_root = x181;
    if !rt::lt(&rt::b(B::abs, &[rt::sub(&v_root, &rt::b(B::round, &[v_root.clone()], &[])?)?], &[])?, &V::Float(1e-09))? { r180 = false; break 'g180; }
    }
r180 });
    if rt::truthy(&v_wants_brackets) {
        if rt::truthy(&v_factorised) {
            v_said = { let mut s182 = String::new(); s182.push_str("It factorises as "); rt::push_str(&mut s182, &self::_said(&[v_factorised.clone()])?); s182.push_str(", so x = "); rt::push_str(&mut s182, &self::_number(&[rt::index(&v_roots, &V::Int(0))?])?); s182.push_str(" or x = "); rt::push_str(&mut s182, &self::_number(&[rt::index(&v_roots, &V::Int(1))?])?); s182.push_str("."); V::from(s182) };
            if rt::gt(&rt::b(B::abs, &[rt::sub(&rt::index(&v_roots, &V::Int(0))?, &rt::index(&v_roots, &V::Int(1))?)?], &[])?, &V::Float(1e-09))? {
                return Ok(rt::add(&v_said, rt::k(K + 126))?);
            }
            return Ok(v_said.clone());
        }
        return Ok({ let mut s183 = String::new(); s183.push_str("It does not factorise with whole numbers, so put a = "); rt::push_str(&mut s183, &self::_number(&[v_a.clone()])?); s183.push_str(", b = "); rt::push_str(&mut s183, &self::_number(&[v_b.clone()])?); s183.push_str(" and c = "); rt::push_str(&mut s183, &self::_number(&[v_c.clone()])?); s183.push_str(" into x = (-b +/- the square root of b squared - 4ac) / 2a: that gives x = "); rt::push_str(&mut s183, &self::_number(&[rt::b(B::round, &[rt::index(&v_roots, &V::Int(0))?, V::Int(2)], &[])?])?); s183.push_str(" or x = "); rt::push_str(&mut s183, &self::_number(&[rt::b(B::round, &[rt::index(&v_roots, &V::Int(1))?, V::Int(2)], &[])?])?); s183.push_str("."); V::from(s183) });
    }
    if rt::truthy(&v_whole) {
        let p184_0 = rt::b(B::int, &[rt::b(B::round, &[rt::index(&v_roots, &V::Int(0))?], &[])?], &[])?;
        let p184_1 = rt::b(B::int, &[rt::b(B::round, &[rt::index(&v_roots, &V::Int(1))?], &[])?], &[])?;
        v_left = p184_0;
        v_high = p184_1;
        v_said = { let mut s185 = String::new(); s185.push_str("x = "); rt::push_str(&mut s185, &v_left); s185.push_str(" or x = "); rt::push_str(&mut s185, &v_high); s185.push_str(". Put either one back in and the equation comes to zero, which is the check."); V::from(s185) };
        if rt::truthy(&v_factorised) {
            let z186 = { let mut s187 = String::new(); s187.push_str(" The factorised form is "); rt::push_str(&mut s187, &self::_said(&[v_factorised.clone()])?); s187.push_str("."); V::from(s187) };
            rt::iadd(&mut v_said, &z186)?;
        }
        return Ok(v_said.clone());
    }
    v_exact = V::Bool({ let mut r188 = true;
    'g188: for x189 in rt::iter(&v_roots)? {
    let v_root = x189;
    if !rt::lt(&rt::b(B::abs, &[rt::sub(&v_root, &rt::b(B::round, &[v_root.clone(), V::Int(2)], &[])?)?], &[])?, &V::Float(1e-09))? { r188 = false; break 'g188; }
    }
r188 });
    if rt::truthy(&v_factorised) {
        return Ok({ let mut s190 = String::new(); s190.push_str("x = "); rt::push_str(&mut s190, &self::_number(&[rt::index(&v_roots, &V::Int(0))?])?); s190.push_str(" or x = "); rt::push_str(&mut s190, &self::_number(&[rt::index(&v_roots, &V::Int(1))?])?); s190.push_str(", and both are exact: the factorised form is "); rt::push_str(&mut s190, &self::_said(&[v_factorised.clone()])?); s190.push_str(". Put either one back in and the equation comes to zero."); V::from(s190) });
    }
    if rt::truthy(&v_exact) {
        return Ok({ let mut s191 = String::new(); s191.push_str("x = "); rt::push_str(&mut s191, &self::_number(&[rt::index(&v_roots, &V::Int(0))?])?); s191.push_str(" or x = "); rt::push_str(&mut s191, &self::_number(&[rt::index(&v_roots, &V::Int(1))?])?); s191.push_str(". Put either one back in and the equation comes to zero, which is the check."); V::from(s191) });
    }
    return Ok({ let mut s192 = String::new(); s192.push_str("x = "); rt::push_str(&mut s192, &self::_number(&[rt::b(B::round, &[rt::index(&v_roots, &V::Int(0))?, V::Int(2)], &[])?])?); s192.push_str(" or x = "); rt::push_str(&mut s192, &self::_number(&[rt::b(B::round, &[rt::index(&v_roots, &V::Int(1))?, V::Int(2)], &[])?])?); s192.push_str(", to two decimal places: it does not factor with whole numbers, so use the formula x = (-b +/- the square root of b squared - 4ac) / 2a."); V::from(s192) });
}
static SIG__quadratic: rt::Sig = rt::Sig { name: "_quadratic", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A one-variable equation with x: "solve 2x + 3 = 11".
pub fn _equation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_coefficient = V::Undef;
    let mut v_add = V::Undef;
    let mut v_right = V::Undef;
    let mut v_x = V::Undef;
    if (!rt::contains(&v_clean, rt::k(K + 122 /* = */))? || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 127 /* (?<![a-z])x(?![a-z]) */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !({ let mut r193 = false;
    'g193: for x194 in rt::iter(rt::k(K + 128))? {
    let v_word = x194;
    if rt::contains(&v_clean, &v_word)? { r193 = true; break 'g193; }
    }
r193 } || rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 129 /* [\\s0-9x+\\-=*.]* */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 130).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_coefficient = if !rt::contains(rt::k(K + 131), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? { rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])? } else { V::Float(1.0) };
    if rt::eq_str(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "-") {
        v_coefficient = V::Float(-1.0);
    }
    v_add = if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "replace", &[rt::k(K + 7 /*   */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])? } else { V::Float(0.0) };
    v_right = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 7 /*   */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_coefficient) {
        return Ok(V::None);
    }
    v_x = rt::div(&rt::sub(&v_right, &v_add)?, &v_coefficient)?;
    return Ok({ let mut s195 = String::new(); s195.push_str("x = "); rt::push_str(&mut s195, &self::_number(&[v_x.clone()])?); s195.push_str("."); V::from(s195) });
}
static SIG__equation: rt::Sig = rt::Sig { name: "_equation", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _percent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_after = V::Undef;
    let mut v_total = V::Undef;
    let mut v_part = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 132 /* (?:%|percent|per cent)\\s*(?:tip|gratuity)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_after = rt::b(B::re_search, &[rt::k(K + 133).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_after) {
        let p196_0 = self::_amount(&[rt::method(&v_after, "group", &[V::Int(1)], &[])?])?;
        let p196_1 = self::_amount(&[rt::method(&v_after, "group", &[V::Int(2)], &[])?])?;
        v_total = p196_0;
        v_part = p196_1;
        v_amount = rt::div(&rt::mul(&v_total, &v_part)?, &V::Int(100))?;
        return Ok({ let mut s197 = String::new(); rt::push_str(&mut s197, &self::_number(&[v_part.clone()])?); s197.push_str("% off "); rt::push_str(&mut s197, &self::_number(&[v_total.clone()])?); s197.push_str(" leaves "); rt::push_str(&mut s197, &self::_number(&[rt::sub(&v_total, &v_amount)?])?); s197.push_str(" (you save "); rt::push_str(&mut s197, &self::_number(&[v_amount.clone()])?); s197.push_str(")."); V::from(s197) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 134).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::k(K + 135 /* what(?:'s| is)\\s*(\\d+(?:\\.\\d+)?)\\s*(of|off)\\s*([\\d,.]+)\\s*% */).clone(), v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
        let p198_0 = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p198_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
        let p198_2 = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        v_part = p198_0;
        v_kind = p198_1;
        v_total = p198_2;
    } else {
        let p199_0 = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p199_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
        let p199_2 = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        v_part = p199_0;
        v_kind = p199_1;
        v_total = p199_2;
    }
    v_amount = rt::div(&rt::mul(&v_total, &v_part)?, &V::Int(100))?;
    if rt::eq_str(&v_kind, "off") {
        return Ok({ let mut s200 = String::new(); rt::push_str(&mut s200, &self::_number(&[v_part.clone()])?); s200.push_str("% off "); rt::push_str(&mut s200, &self::_number(&[v_total.clone()])?); s200.push_str(" leaves "); rt::push_str(&mut s200, &self::_number(&[rt::sub(&v_total, &v_amount)?])?); s200.push_str(" (you save "); rt::push_str(&mut s200, &self::_number(&[v_amount.clone()])?); s200.push_str(")."); V::from(s200) });
    }
    return Ok({ let mut s201 = String::new(); rt::push_str(&mut s201, &self::_number(&[v_part.clone()])?); s201.push_str("% of "); rt::push_str(&mut s201, &self::_number(&[v_total.clone()])?); s201.push_str(" is "); rt::push_str(&mut s201, &self::_number(&[v_amount.clone()])?); s201.push_str("."); V::from(s201) });
}
static SIG__percent: rt::Sig = rt::Sig { name: "_percent", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _percentage_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_change = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 137).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_start = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    v_end = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_start) {
        return Ok(V::None);
    }
    v_change = rt::mul(&rt::div(&rt::sub(&v_end, &v_start)?, &v_start)?, &V::Int(100))?;
    v_word = if rt::ge(&v_change, &V::Int(0))? { rt::k(K + 138 /* increase */).clone() } else { rt::k(K + 139 /* decrease */).clone() };
    return Ok({ let mut s202 = String::new(); s202.push_str("That's a "); rt::push_str(&mut s202, &self::_number(&[rt::b(B::abs, &[v_change.clone()], &[])?])?); s202.push_str("% "); rt::push_str(&mut s202, &v_word); s202.push_str("."); V::from(s202) });
}
static SIG__percentage_change: rt::Sig = rt::Sig { name: "_percentage_change", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The number a short phrase gives, as a float.
pub fn _amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::float, &[rt::method(&v_text, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?);
}
static SIG__amount: rt::Sig = rt::Sig { name: "_amount", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One number as a percentage of another: "what percentage is 15 of 80".
pub fn _what_percent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_total = V::Undef;
    let mut v_match = V::Undef;
    let mut v_share = V::Undef;
    let mut v_said = V::Undef;
    let mut v_exact = V::Undef;
    let q203 = V::None;
    v_part = q203.clone();
    v_total = q203.clone();
    v_match = rt::b(B::re_search, &[rt::k(K + 140 /* what (?:percentage|percent) of ([\\d,.]+) is ([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p204_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p204_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_total = p204_0;
        v_part = p204_1;
    }
    if rt::is_none(&v_part) {
        v_match = rt::b(B::re_search, &[rt::k(K + 141).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let p205_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p205_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_part = p205_0;
            v_total = p205_1;
        }
    }
    if rt::is_none(&v_part) {
        v_match = rt::b(B::re_search, &[rt::k(K + 142).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let p206_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p206_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_part = p206_0;
            v_total = p206_1;
        }
    }
    if rt::is_none(&v_part) {
        v_match = rt::b(B::re_search, &[rt::k(K + 143).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let p207_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p207_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_part = p207_0;
            v_total = p207_1;
        }
    }
    if rt::is_none(&v_part) {
        v_match = rt::b(B::re_search, &[rt::k(K + 144 /* ([\\d,.]+) as a (?:percentage|percent) of ([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let p208_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p208_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_part = p208_0;
            v_total = p208_1;
        }
    }
    if (rt::is_none(&v_part) || !rt::truthy(&v_total)) {
        return Ok(V::None);
    }
    v_share = rt::mul(&rt::div(&v_part, &v_total)?, &V::Int(100))?;
    v_said = self::_number(&[rt::b(B::round, &[v_share.clone(), V::Int(1)], &[])?])?;
    v_exact = V::Bool(rt::lt(&rt::b(B::abs, &[rt::sub(&v_share, &rt::b(B::round, &[v_share.clone()], &[])?)?], &[])?, &V::Float(1e-09))?);
    return Ok({ let mut s209 = String::new(); rt::push_str(&mut s209, &self::_number(&[v_part.clone()])?); s209.push_str(" is "); rt::push_str(&mut s209, &if rt::truthy(&v_exact) { rt::k(K + 145 /* exactly  */).clone() } else { rt::k(K + 146 /* about  */).clone() }); rt::push_str(&mut s209, &v_said); s209.push_str("% of "); rt::push_str(&mut s209, &self::_number(&[v_total.clone()])?); s209.push_str("."); V::from(s209) });
}
static SIG__what_percent: rt::Sig = rt::Sig { name: "_what_percent", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A share scaled to a bigger group: "1 in 5 of 200" is 40 people.
///
/// "if 1 in 5 people do it how many in 200" is the commonest way this turns up, and nothing
/// answered it: the line was only noted back to the person. The share can be said in words
/// ("one in five people") and the group can come before the question ("out of 200 people how
/// many if 1 in 5"), so the two numbers are read separately: first the share, then the size of
/// the group, from whatever wording carries it.
pub fn _a_share_of_a_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_share = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_size = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_count = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_said = V::Undef;
    v_bare = rt::method(&rt::g(n::G__COUNT), "strip", &[rt::k(K + 147 /* () */).clone()], &[])?;
    v_share = rt::b(B::re_search, &[rt::rem(rt::k(K + 148 /* \\b(%s)\\s+in\\s+(%s)\\b */), &V::tuple(vec![v_bare.clone(), v_bare.clone()]))?, v_clean.clone()], &[])?;
    if !rt::truthy(&v_share) {
        return Ok(V::None);
    }
    v_top = rt::get(&rt::g(n::G__COUNTS), &rt::method(&v_share, "group", &[V::Int(1)], &[])?)?;
    v_bottom = rt::get(&rt::g(n::G__COUNTS), &rt::method(&v_share, "group", &[V::Int(2)], &[])?)?;
    if (rt::is_none(&v_top) || rt::is_none(&v_bottom)) {
        let r210: Result<(), rt::Exc> = 't210: {
            let p211_0 = rt::tr!('t210, rt::b(B::int, &[rt::tr!('t210, rt::method(&v_share, "group", &[V::Int(1)], &[]))], &[]));
            let p211_1 = rt::tr!('t210, rt::b(B::int, &[rt::tr!('t210, rt::method(&v_share, "group", &[V::Int(2)], &[]))], &[]));
            v_top = p211_0;
            v_bottom = p211_1;
            Ok(())
        };
        if let Err(e210) = r210 {
            if e210.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e210);
            }
        }
    }
    if (!rt::truthy(&v_bottom) || rt::gt(&v_top, &v_bottom)?) {
        return Ok(V::None);
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_share, "start", &[], &[])?, &V::None)?, rt::k(K + 7 /*   */))?, &rt::slice(&v_clean, &rt::method(&v_share, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_size = V::None;
    'l213: for x212 in rt::iter(rt::k(K + 149))? {
        v_pattern = x212;
        v_match = rt::b(B::re_search, &[v_pattern.clone(), v_rest.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_size = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
            break 'l213;
        }
    }
    if (!rt::truthy(&v_size) || rt::lt(&v_size, &V::Int(2))?) {
        return Ok(V::None);
    }
    v_count = rt::div(&rt::mul(&v_top, &v_size)?, &v_bottom)?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &rt::b(B::round, &[v_count.clone()], &[])?)?], &[])?, &V::Float(1e-09))? {
        v_answer = self::_number(&[rt::b(B::int, &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?])?;
    } else {
        v_answer = rt::add(rt::k(K + 146 /* about  */), &self::_number(&[rt::b(B::round, &[v_count.clone(), V::Int(1)], &[])?])?)?;
    }
    v_said = rt::rem(rt::k(K + 150 /* %s in %s */), &V::tuple(vec![self::_number(&[v_top.clone()])?, self::_number(&[v_bottom.clone()])?]))?;
    if rt::eq(&v_top, &V::Int(1)) {
        v_said = rt::rem(rt::k(K + 151 /* 1 in %s */), &self::_number(&[v_bottom.clone()])?)?;
    }
    return Ok(rt::add(&{ let mut s214 = String::new(); rt::push_str(&mut s214, &v_said); s214.push_str(" of "); rt::push_str(&mut s214, &self::_number(&[v_size.clone()])?); s214.push_str(" is "); rt::push_str(&mut s214, &v_answer); s214.push_str(". That is the share times the group: "); rt::push_str(&mut s214, &self::_number(&[v_size.clone()])?); s214.push_str(" divided by "); rt::push_str(&mut s214, &self::_number(&[v_bottom.clone()])?); V::from(s214) }, &if rt::gt(&v_top, &V::Int(1))? { { let mut s215 = String::new(); s215.push_str(", times "); rt::push_str(&mut s215, &self::_number(&[v_top.clone()])?); s215.push_str("."); V::from(s215) } } else { rt::k(K + 2 /* . */).clone() })?);
}
static SIG__a_share_of_a_group: rt::Sig = rt::Sig { name: "_a_share_of_a_group", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A percentage added to an amount: "add 20% to 40", "40 plus VAT", "add VAT to 240".
pub fn _percent_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_total = V::Undef;
    let mut v_part = V::Undef;
    let mut v_going_down = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_way = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 152).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p216_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        let p216_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(3)], &[])?])?;
        v_total = p216_0;
        v_part = p216_1;
        v_going_down = V::Bool(rt::contains(rt::k(K + 153), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
        v_changed = rt::mul(&v_total, &if rt::truthy(&v_going_down) { rt::sub(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)? } else { rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)? })?;
        return Ok({ let mut s217 = String::new(); rt::push_str(&mut s217, &self::_number(&[v_total.clone()])?); s217.push_str(" "); rt::push_str(&mut s217, &if rt::truthy(&v_going_down) { rt::k(K + 154 /* decreased */).clone() } else { rt::k(K + 155 /* increased */).clone() }); s217.push_str(" by "); rt::push_str(&mut s217, &self::_number(&[v_part.clone()])?); s217.push_str("% is "); rt::push_str(&mut s217, &self::_number(&[rt::b(B::round, &[v_changed.clone(), V::Int(2)], &[])?])?); s217.push_str("."); V::from(s217) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 156).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p218_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p218_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_part = p218_0;
        v_total = p218_1;
        return Ok({ let mut s219 = String::new(); rt::push_str(&mut s219, &self::_number(&[v_total.clone()])?); s219.push_str(" plus "); rt::push_str(&mut s219, &self::_number(&[v_part.clone()])?); s219.push_str("% is "); rt::push_str(&mut s219, &self::_number(&[rt::mul(&v_total, &rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s219.push_str("."); V::from(s219) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 157).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p220_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p220_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
        let p220_2 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(3)], &[])?])?;
        v_part = p220_0;
        v_way = p220_1;
        v_total = p220_2;
        if rt::contains(rt::k(K + 158), &v_way)? {
            return Ok({ let mut s221 = String::new(); rt::push_str(&mut s221, &self::_number(&[v_total.clone()])?); s221.push_str(" plus "); rt::push_str(&mut s221, &self::_number(&[v_part.clone()])?); s221.push_str("% is "); rt::push_str(&mut s221, &self::_number(&[rt::mul(&v_total, &rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s221.push_str("."); V::from(s221) });
        }
        return Ok({ let mut s222 = String::new(); rt::push_str(&mut s222, &self::_number(&[v_total.clone()])?); s222.push_str(" less "); rt::push_str(&mut s222, &self::_number(&[v_part.clone()])?); s222.push_str("% is "); rt::push_str(&mut s222, &self::_number(&[rt::mul(&v_total, &rt::sub(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s222.push_str("."); V::from(s222) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 159).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 160).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p223_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p223_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_total = p223_0;
        v_part = p223_1;
        return Ok({ let mut s224 = String::new(); rt::push_str(&mut s224, &self::_number(&[v_total.clone()])?); s224.push_str(" less "); rt::push_str(&mut s224, &self::_number(&[v_part.clone()])?); s224.push_str("% is "); rt::push_str(&mut s224, &self::_number(&[rt::mul(&v_total, &rt::sub(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s224.push_str("."); V::from(s224) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 161).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p225_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p225_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_part = p225_0;
        v_total = p225_1;
        return Ok({ let mut s226 = String::new(); rt::push_str(&mut s226, &self::_number(&[v_total.clone()])?); s226.push_str(" plus "); rt::push_str(&mut s226, &self::_number(&[v_part.clone()])?); s226.push_str("% is "); rt::push_str(&mut s226, &self::_number(&[rt::mul(&v_total, &rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s226.push_str("."); V::from(s226) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 162).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 163).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p227_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p227_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_part = p227_0;
        v_total = p227_1;
        return Ok({ let mut s228 = String::new(); rt::push_str(&mut s228, &self::_number(&[v_total.clone()])?); s228.push_str(" less "); rt::push_str(&mut s228, &self::_number(&[v_part.clone()])?); s228.push_str("% is "); rt::push_str(&mut s228, &self::_number(&[rt::mul(&v_total, &rt::sub(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s228.push_str("."); V::from(s228) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 164).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p229_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p229_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_total = p229_0;
        v_part = p229_1;
        return Ok({ let mut s230 = String::new(); rt::push_str(&mut s230, &self::_number(&[v_total.clone()])?); s230.push_str(" less "); rt::push_str(&mut s230, &self::_number(&[v_part.clone()])?); s230.push_str("% is "); rt::push_str(&mut s230, &self::_number(&[rt::mul(&v_total, &rt::sub(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s230.push_str("."); V::from(s230) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 165).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p231_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p231_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_total = p231_0;
        v_part = p231_1;
        return Ok({ let mut s232 = String::new(); rt::push_str(&mut s232, &self::_number(&[v_total.clone()])?); s232.push_str(" plus "); rt::push_str(&mut s232, &self::_number(&[v_part.clone()])?); s232.push_str("% is "); rt::push_str(&mut s232, &self::_number(&[rt::mul(&v_total, &rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s232.push_str("."); V::from(s232) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 166 /* ([\\d,.]+)\\s*(?:plus|with|including|before)\\s+vat */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_total = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        return Ok({ let mut s233 = String::new(); rt::push_str(&mut s233, &self::_number(&[v_total.clone()])?); s233.push_str(" plus VAT at 20% is "); rt::push_str(&mut s233, &self::_number(&[rt::mul(&v_total, &V::Float(1.2))?])?); s233.push_str("."); V::from(s233) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 167).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_part = if rt::truthy(&rt::method(&v_match, "group", &[V::Int(1)], &[])?) { self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])? } else { V::Float(20.0) };
        v_total = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        return Ok({ let mut s234 = String::new(); rt::push_str(&mut s234, &self::_number(&[v_total.clone()])?); s234.push_str(" plus VAT at "); rt::push_str(&mut s234, &self::_number(&[v_part.clone()])?); s234.push_str("% is "); rt::push_str(&mut s234, &self::_number(&[rt::mul(&v_total, &rt::add(&V::Int(1), &rt::div(&v_part, &V::Int(100))?)?)?])?); s234.push_str("."); V::from(s234) });
    }
    v_match = rt::b(B::re_search, &[rt::k(K + 168).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::k(K + 169 /* ([\\d,.]+)\\s*(?:minus|less|without|excluding|ex)\\s+vat */).clone(), v_clean.clone()], &[])?;
    }
    if rt::truthy(&v_match) {
        v_total = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        return Ok({ let mut s235 = String::new(); rt::push_str(&mut s235, &self::_number(&[v_total.clone()])?); s235.push_str(" with VAT taken off is "); rt::push_str(&mut s235, &self::_number(&[rt::div(&v_total, &V::Float(1.2))?])?); s235.push_str(", and the VAT in it is "); rt::push_str(&mut s235, &self::_number(&[rt::sub(&v_total, &rt::div(&v_total, &V::Float(1.2))?)?])?); s235.push_str("."); V::from(s235) });
    }
    return Ok(V::None);
}
static SIG__percent_on: rt::Sig = rt::Sig { name: "_percent_on", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The money a percentage adds to or takes off: "rent 800 going up 5 percent".
pub fn _percent_rise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_percents = V::Undef;
    let mut v_part = V::Undef;
    let mut v_money_word = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_number = V::Undef;
    let mut v_up = V::Undef;
    let mut v_down = V::Undef;
    let mut v_change = V::Undef;
    v_percents = rt::b(B::re_findall, &[rt::k(K + 170 /* (\\d+(?:\\.\\d+)?)\\s*(?:%|percent|per cent) */).clone(), v_clean.clone()], &[])?;
    if !rt::eq(&V::int(rt::len(&v_percents)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_part = rt::b(B::float, &[rt::index(&v_percents, &V::Int(0))?], &[])?;
    if !{ let c236_0 = V::Int(0); let c236_1 = v_part.clone(); rt::lt(&c236_0, &c236_1)? && { let c236_2 = V::Int(100); rt::le(&c236_1, &c236_2)? } } {
        return Ok(V::None);
    }
    v_money_word = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MONEY_WORD), "search", &[v_clean.clone()], &[])?));
    v_amount = V::None;
    'l238: for x237 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 171 /* (?:£|\\$|€)?\\s*(\\d[\\d,]*(?:\\.\\d+)?) */).clone(), v_clean.clone()], &[])?)? {
        v_raw = x237;
        v_number = self::_amount(&[rt::method(&v_raw, "group", &[V::Int(1)], &[])?])?;
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_number, &v_part)?], &[])?, &V::Float(1e-09))? {
            continue 'l238;
        }
        if (rt::contains(rt::k(K + 172 /* £$€ */), &rt::slice(&rt::strip(&rt::method(&v_raw, "group", &[V::Int(0)], &[])?)?, &V::None, &V::Int(1), &V::None)?)? || rt::ge(&v_number, &V::Int(100))? || rt::truthy(&v_money_word)) {
            v_amount = v_number.clone();
            break 'l238;
        }
    }
    if rt::is_none(&v_amount) {
        return Ok(V::None);
    }
    if { let mut r239 = false;
    'g239: for x240 in rt::iter(&rt::g(n::G__PERCENT_ADVICE))? {
    let v_phrase = x240;
    if rt::contains(&v_clean, &v_phrase)? { r239 = true; break 'g239; }
    }
r239 } {
        return Ok(V::None);
    }
    v_up = rt::b(B::re_search, &[rt::rem(rt::k(K + 173 /* \\b(?:%s)\\b */), &rt::g(n::G__PERCENT_UP))?, v_clean.clone()], &[])?;
    v_down = rt::b(B::re_search, &[rt::rem(rt::k(K + 173 /* \\b(?:%s)\\b */), &rt::g(n::G__PERCENT_DOWN))?, v_clean.clone()], &[])?;
    if rt::eq(&V::Bool(rt::truthy(&v_up)), &V::Bool(rt::truthy(&v_down))) {
        return Ok(V::None);
    }
    v_change = rt::div(&rt::mul(&v_amount, &v_part)?, &V::Int(100))?;
    if rt::truthy(&v_up) {
        return Ok({ let mut s241 = String::new(); rt::push_str(&mut s241, &self::_number(&[v_part.clone()])?); s241.push_str("% of "); rt::push_str(&mut s241, &self::_number(&[v_amount.clone()])?); s241.push_str(" is "); rt::push_str(&mut s241, &self::_number(&[v_change.clone()])?); s241.push_str(", so it goes up to "); rt::push_str(&mut s241, &self::_number(&[rt::add(&v_amount, &v_change)?])?); s241.push_str("."); V::from(s241) });
    }
    return Ok({ let mut s242 = String::new(); rt::push_str(&mut s242, &self::_number(&[v_part.clone()])?); s242.push_str("% of "); rt::push_str(&mut s242, &self::_number(&[v_amount.clone()])?); s242.push_str(" is "); rt::push_str(&mut s242, &self::_number(&[v_change.clone()])?); s242.push_str(", so it comes down to "); rt::push_str(&mut s242, &self::_number(&[rt::sub(&v_amount, &v_change)?])?); s242.push_str("."); V::from(s242) });
}
static SIG__percent_rise: rt::Sig = rt::Sig { name: "_percent_rise", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The last amount the person said, skipping the percentages in what they said.
pub fn _amount_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_value = V::Undef;
    'l245: for x243 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o244 = rt::get(&v_memory, rt::k(K + 174 /* turns */))?; if rt::truthy(&o244) { o244 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_said = x243;
        if !rt::isa(&v_said, &[B::dict]) {
            continue 'l245;
        }
        v_text = rt::b(B::re_sub, &[rt::k(K + 175 /* \\d+(?:\\.\\d+)?\\s*(?:%|percent|per cent) */).clone(), rt::k(K + 7 /*   */).clone(), rt::lower(&rt::str(&{ let o246 = rt::get(&v_said, rt::k(K + 176 /* user */))?; if rt::truthy(&o246) { o246 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
        v_numbers = rt::b(B::re_findall, &[rt::k(K + 177 /* \\d[\\d,]*(?:\\.\\d+)? */).clone(), v_text.clone()], &[])?;
        if !rt::truthy(&v_numbers) {
            continue 'l245;
        }
        v_value = self::_amount(&[rt::index(&v_numbers, &V::Int(-1))?])?;
        if rt::ge(&v_value, &V::Int(10))? {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__amount_in_the_chat: rt::Sig = rt::Sig { name: "_amount_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A percentage of the amount the chat already holds: "and 20 percent of that".
pub fn _percent_of_the_figure_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_percents = V::Undef;
    let mut v_reference = V::Undef;
    let mut v_off_reference = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_part = V::Undef;
    let mut v_change = V::Undef;
    v_percents = rt::b(B::re_findall, &[rt::k(K + 170 /* (\\d+(?:\\.\\d+)?)\\s*(?:%|percent|per cent) */).clone(), v_clean.clone()], &[])?;
    if !rt::eq(&V::int(rt::len(&v_percents)?), &V::Int(1)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28 /* \\d */).clone(), rt::b(B::re_sub, &[rt::k(K + 175 /* \\d+(?:\\.\\d+)?\\s*(?:%|percent|per cent) */).clone(), rt::k(K + 7 /*   */).clone(), v_clean.clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    v_reference = rt::b(B::re_search, &[rt::k(K + 178).clone(), v_clean.clone()], &[])?;
    v_off_reference = rt::b(B::re_search, &[rt::k(K + 179 /* \\b(?:off)\\s+(?:that|it|this|those|them)\\b */).clone(), v_clean.clone()], &[])?;
    v_asked = { let o247 = rt::method(&rt::g(n::G__PERCENT_ASK_WORD), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o247) { o247 } else { rt::b(B::re_search, &[rt::k(K + 180 /* \\b(?:be|come\\s+to|work\\s+out\\s+to)\\b[\\s?.!]*$ */).clone(), v_clean.clone()], &[])? } };
    if !(rt::truthy(&v_reference) || rt::truthy(&v_off_reference) || rt::truthy(&v_asked)) {
        return Ok(V::None);
    }
    v_amount = self::_amount_in_the_chat(&[v_memory.clone()])?;
    if rt::is_none(&v_amount) {
        return Ok(V::None);
    }
    v_part = rt::b(B::float, &[rt::index(&v_percents, &V::Int(0))?], &[])?;
    if !{ let c248_0 = V::Int(0); let c248_1 = v_part.clone(); rt::lt(&c248_0, &c248_1)? && { let c248_2 = V::Int(100); rt::le(&c248_1, &c248_2)? } } {
        return Ok(V::None);
    }
    v_change = rt::div(&rt::mul(&v_amount, &v_part)?, &V::Int(100))?;
    if rt::truthy(&v_off_reference) {
        return Ok({ let mut s249 = String::new(); rt::push_str(&mut s249, &self::_number(&[v_part.clone()])?); s249.push_str("% off "); rt::push_str(&mut s249, &self::_number(&[v_amount.clone()])?); s249.push_str(" leaves "); rt::push_str(&mut s249, &self::_number(&[rt::sub(&v_amount, &v_change)?])?); s249.push_str(" (you save "); rt::push_str(&mut s249, &self::_number(&[v_change.clone()])?); s249.push_str(")."); V::from(s249) });
    }
    return Ok({ let mut s250 = String::new(); rt::push_str(&mut s250, &self::_number(&[v_part.clone()])?); s250.push_str("% of "); rt::push_str(&mut s250, &self::_number(&[v_amount.clone()])?); s250.push_str(" is "); rt::push_str(&mut s250, &self::_number(&[v_change.clone()])?); s250.push_str("."); V::from(s250) });
}
static SIG__percent_of_the_figure_in_the_chat: rt::Sig = rt::Sig { name: "_percent_of_the_figure_in_the_chat", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A tip on a bill: "15% tip on 45", "tip on 80 at 15 percent".
pub fn _tip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_part = V::Undef;
    let mut v_total = V::Undef;
    let mut v_tip = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 181).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p251_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p251_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_part = p251_0;
        v_total = p251_1;
    } else {
        v_match = rt::b(B::re_search, &[rt::k(K + 182).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let p252_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p252_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_part = p252_0;
            v_total = p252_1;
        } else {
            v_match = rt::b(B::re_search, &[rt::k(K + 183).clone(), v_clean.clone()], &[])?;
            if !rt::truthy(&v_match) {
                return Ok(V::None);
            }
            let p253_0 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p253_1 = self::_amount(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_total = p253_0;
            v_part = p253_1;
        }
    }
    v_tip = rt::div(&rt::mul(&v_total, &v_part)?, &V::Int(100))?;
    return Ok({ let mut s254 = String::new(); s254.push_str("A "); rt::push_str(&mut s254, &self::_number(&[v_part.clone()])?); s254.push_str("% tip on "); rt::push_str(&mut s254, &self::_number(&[v_total.clone()])?); s254.push_str(" is "); rt::push_str(&mut s254, &self::_number(&[v_tip.clone()])?); s254.push_str(", so "); rt::push_str(&mut s254, &self::_number(&[rt::add(&v_total, &v_tip)?])?); s254.push_str(" in total."); V::from(s254) });
}
static SIG__tip: rt::Sig = rt::Sig { name: "_tip", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Money in a card's shape: 4.80 rather than 4.8, and 6 rather than 6.00.
pub fn _two_places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let mut s255 = String::new(); rt::push_format(&mut s255, &v_value, &{ let mut s256 = String::new(); s256.push_str(".2f"); V::from(s256) })?; V::from(s255) };
    return Ok(if rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 184 /* .00 */).clone()], &[])?) { rt::slice(&v_text, &V::None, &V::Int(-3), &V::None)? } else { v_text.clone() });
}
static SIG__two_places: rt::Sig = rt::Sig { name: "_two_places", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The percentage somebody left on a bill, and the usual tip on that bill.
pub fn _left_on_the_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_left_text = V::Undef;
    let mut v_bill_text = V::Undef;
    let mut v_loose = V::Undef;
    let mut v_left = V::Undef;
    let mut v_bill = V::Undef;
    let mut v_percent = V::Undef;
    let mut v_money = V::Undef;
    let mut v_usual = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G__YOU_LEFT), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p257_0 = rt::method(&v_match, "group", &[rt::k(K + 185 /* left */).clone()], &[])?;
        let p257_1 = rt::method(&v_match, "group", &[rt::k(K + 186 /* bill */).clone()], &[])?;
        v_left_text = p257_0;
        v_bill_text = p257_1;
    } else {
        v_loose = rt::method(&rt::g(n::G__YOU_LEFT_ANYWHERE), "search", &[v_clean.clone()], &[])?;
        if !(rt::truthy(&v_loose) && rt::truthy(&rt::method(&rt::g(n::G__BILL_WORD), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        let p258_0 = rt::method(&v_loose, "group", &[V::Int(1)], &[])?;
        let p258_1 = rt::method(&v_loose, "group", &[V::Int(2)], &[])?;
        v_left_text = p258_0;
        v_bill_text = p258_1;
    }
    v_left = { let o259 = rt::get(&rt::g(n::G__A_NOTE), &v_left_text)?; if rt::truthy(&o259) { o259 } else { self::_amount(&[v_left_text.clone()])? } };
    v_bill = self::_amount(&[v_bill_text.clone()])?;
    if (!rt::truthy(&v_left) || !rt::truthy(&v_bill) || rt::le(&v_left, &V::Int(0))? || rt::le(&v_bill, &V::Int(0))?) {
        return Ok(V::None);
    }
    v_percent = rt::mul(&rt::div(&v_left, &v_bill)?, &V::Int(100))?;
    v_money = 'n260: {     for x261 in rt::iter(rt::k(K + 52))? {
    let v_sign = x261;
    if !rt::contains(&v_clean, &v_sign)? { continue; }
    break 'n260 v_sign.clone();
    }
rt::k(K + 187 /* £ */).clone() };
    v_usual = { let mut s262 = String::new(); rt::push_str(&mut s262, &v_money); rt::push_str(&mut s262, &self::_two_places(&[rt::b(B::round, &[rt::mul(&v_bill, &V::Float(0.1))?, V::Int(2)], &[])?])?); s262.push_str(" to "); rt::push_str(&mut s262, &v_money); rt::push_str(&mut s262, &self::_two_places(&[rt::b(B::round, &[rt::mul(&v_bill, &V::Float(0.125))?, V::Int(2)], &[])?])?); V::from(s262) };
    v_said = self::_number(&[rt::b(B::round, &[v_percent.clone(), V::Int(1)], &[])?])?;
    if rt::ge(&v_percent, &V::Int(10))? {
        return Ok({ let mut s263 = String::new(); s263.push_str("That's "); rt::push_str(&mut s263, &v_said); s263.push_str("% of the "); rt::push_str(&mut s263, &v_money); rt::push_str(&mut s263, &self::_number(&[v_bill.clone()])?); s263.push_str(" - the usual tip is ten to twelve and a half ("); rt::push_str(&mut s263, &v_usual); s263.push_str("), so it's enough."); V::from(s263) });
    }
    return Ok({ let mut s264 = String::new(); s264.push_str("That's "); rt::push_str(&mut s264, &v_said); s264.push_str("% of the "); rt::push_str(&mut s264, &v_money); rt::push_str(&mut s264, &self::_number(&[v_bill.clone()])?); s264.push_str(", under the usual ten to twelve and a half ("); rt::push_str(&mut s264, &v_usual); s264.push_str("). Check the bill for a service charge first, since that is the tip already on it."); V::from(s264) });
}
static SIG__left_on_the_bill: rt::Sig = rt::Sig { name: "_left_on_the_bill", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How long a regular amount takes to reach a goal: "save 50 a month for 1000".
pub fn _save_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_per = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_total = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_count = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_length = V::Undef;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 188 /* how long|how many (?:months|weeks|years)|when will */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_per = rt::b(B::re_search, &[rt::k(K + 189).clone(), v_clean.clone()], &[])?;
    v_goal = rt::b(B::re_search, &[rt::k(K + 190).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_per) || !rt::truthy(&v_goal)) {
        return Ok(V::None);
    }
    v_amount = self::_amount(&[rt::method(&v_per, "group", &[V::Int(1)], &[])?])?;
    v_total = self::_amount(&[rt::method(&v_goal, "group", &[V::Int(1)], &[])?])?;
    v_unit = rt::method(&v_per, "group", &[V::Int(2)], &[])?;
    if (rt::le(&v_amount, &V::Int(0))? || rt::le(&v_total, &V::Int(0))?) {
        return Ok(V::None);
    }
    v_count = rt::div(&v_total, &v_amount)?;
    v_whole = rt::b(B::int, &[v_count.clone()], &[])?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &v_whole)?], &[])?, &V::Float(1e-09))? {
        v_length = { let mut s265 = String::new(); rt::push_str(&mut s265, &v_whole); s265.push_str(" "); rt::push_str(&mut s265, &v_unit); rt::push_str(&mut s265, &if rt::eq(&v_whole, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); V::from(s265) };
    } else {
        v_length = { let mut s266 = String::new(); s266.push_str("about "); rt::push_str(&mut s266, &self::_number(&[rt::b(B::round, &[v_count.clone(), V::Int(1)], &[])?])?); s266.push_str(" "); rt::push_str(&mut s266, &v_unit); s266.push_str("s"); V::from(s266) };
    }
    return Ok({ let mut s267 = String::new(); s267.push_str("Saving "); rt::push_str(&mut s267, &self::_number(&[v_amount.clone()])?); s267.push_str(" a "); rt::push_str(&mut s267, &v_unit); s267.push_str(", you get to "); rt::push_str(&mut s267, &self::_number(&[v_total.clone()])?); s267.push_str(" in "); rt::push_str(&mut s267, &v_length); s267.push_str("."); V::from(s267) });
}
static SIG__save_time: rt::Sig = rt::Sig { name: "_save_time", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The amount with the currency the person used, so a dollar question stays in dollars.
pub fn _money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_amount = a[1].clone();
    let mut v_sign = V::Undef;
    let mut v_text = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 191 /* € */))? || rt::contains(&v_clean, rt::k(K + 192 /* euro */))?) {
        v_sign = rt::k(K + 191 /* € */).clone();
    } else {
        if (rt::contains(&v_clean, rt::k(K + 193 /* $ */))? || rt::contains(&v_clean, rt::k(K + 194 /* dollar */))?) {
            v_sign = rt::k(K + 193 /* $ */).clone();
        } else {
            v_sign = rt::k(K + 187 /* £ */).clone();
        }
    }
    v_text = { let mut s268 = String::new(); rt::push_format(&mut s268, &v_amount, &{ let mut s269 = String::new(); s269.push_str(",.2f"); V::from(s269) })?; V::from(s268) };
    if rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 184 /* .00 */).clone()], &[])?) {
        v_text = rt::slice(&v_text, &V::None, &V::Int(-3), &V::None)?;
    }
    return Ok({ let mut s270 = String::new(); rt::push_str(&mut s270, &v_sign); rt::push_str(&mut s270, &v_text); V::from(s270) });
}
static SIG__money: rt::Sig = rt::Sig { name: "_money", params: &["clean", "amount"], positional: 2, vararg: false, kwarg: false };

/// The yearly figure in the line, or None when the number is an age or a length of time.
///
/// Every part of _ANNUAL is optional, which is what lets "30000 a year" and "30k a year" both
/// read as a salary; the price is that a bare "3 year" reads as one too. So a figure with no
/// currency, no unit, no "k" and fewer than four digits has to be carried by the language of pay
/// somewhere in the line ("i earn 40 a year" is odd but it is a wage question; "my 3 year old"
/// is not).
pub fn _annual_pay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_digits = V::Undef;
    v_match = rt::method(&rt::g(n::G__ANNUAL), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
        return Ok(v_match.clone());
    }
    v_digits = rt::b(B::re_sub, &[rt::k(K + 195 /* [.,] */).clone(), rt::k(K + 5 /*  */).clone(), rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    if rt::ge(&V::int(rt::len(&v_digits)?), &V::Int(4))? {
        return Ok(v_match.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MONEY_BESIDE), "search", &[v_clean.clone()], &[])?) {
        return Ok(v_match.clone());
    }
    return Ok(V::None);
}
static SIG__annual_pay: rt::Sig = rt::Sig { name: "_annual_pay", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Pay worked out from an hourly rate, or an hourly rate from a yearly salary.
///
/// The line has to be about pay: "120 miles at 60 miles an hour" is travel, not a wage.
/// Hours default to 40 a week because that is the assumption most people mean, and it is
/// said in the reply. Tax is deliberately left out: the answer is the gross figure, and a
/// question that asks for take-home is passed on rather than answered with a guess.
pub fn _wage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_hours_match = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_annual = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_asks_year = V::Undef;
    let mut v_asks_month = V::Undef;
    let mut v_asks_week = V::Undef;
    let mut v_asks_hour = V::Undef;
    let mut v_hourly = V::Undef;
    let mut v_weekly = V::Undef;
    let mut v_yearly = V::Undef;
    let mut v_value = V::Undef;
    let mut v_per_hour = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_PAY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_hours_match = rt::method(&rt::g(n::G__HOURS_WEEK), "search", &[v_clean.clone()], &[])?;
    v_hours = if rt::truthy(&v_hours_match) { rt::b(B::float, &[rt::method(&v_hours_match, "group", &[V::Int(1)], &[])?], &[])? } else { V::Float(40.0) };
    if (rt::le(&v_hours, &V::Int(0))? || rt::gt(&v_hours, &V::Int(100))?) {
        return Ok(V::None);
    }
    v_rate = rt::method(&rt::g(n::G__RATE), "search", &[v_clean.clone()], &[])?;
    v_annual = self::_annual_pay(&[v_clean.clone()])?;
    v_asked = rt::method(&rt::g(n::G__HOURS_WEEK), "sub", &[rt::k(K + 7 /*   */).clone(), v_clean.clone()], &[])?;
    v_asks_year = rt::b(B::re_search, &[rt::k(K + 196 /* \\b(?:a|per|each|/)\\s*(?:year|annum)|\\bannual(?:ly)?\\b */).clone(), v_asked.clone()], &[])?;
    v_asks_month = rt::b(B::re_search, &[rt::k(K + 197 /* \\b(?:a|per|each|/)\\s*month|\\bmonthly\\b */).clone(), v_asked.clone()], &[])?;
    v_asks_week = rt::b(B::re_search, &[rt::k(K + 198 /* \\b(?:a|per|each|/)\\s*week|\\bweekly\\b */).clone(), v_asked.clone()], &[])?;
    v_asks_hour = rt::b(B::re_search, &[rt::k(K + 199 /* \\b(?:an|a|per|each|/)\\s*hour|\\bhourly\\b */).clone(), v_asked.clone()], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G__PAY_WORDS), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&v_rate) && (rt::truthy(&v_hours_match) || rt::truthy(&v_asks_year) || rt::truthy(&v_asks_month) || rt::truthy(&v_asks_week))) || (rt::truthy(&v_annual) && rt::truthy(&v_asks_hour))) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_rate) && !rt::truthy(&v_annual)) {
        v_hourly = rt::b(B::float, &[rt::method(&v_rate, "group", &[V::Int(1)], &[])?], &[])?;
        v_weekly = rt::mul(&v_hourly, &v_hours)?;
        v_yearly = rt::mul(&v_weekly, &V::Int(52))?;
        if (rt::truthy(&v_asks_month) && !rt::truthy(&v_asks_year)) {
            return Ok({ let mut s271 = String::new(); rt::push_str(&mut s271, &self::_money(&[v_clean.clone(), v_hourly.clone()])?); s271.push_str(" an hour at "); rt::push_str(&mut s271, &self::_number(&[v_hours.clone()])?); s271.push_str(" hours a week is about "); rt::push_str(&mut s271, &self::_money(&[v_clean.clone(), rt::div(&v_yearly, &V::Int(12))?])?); s271.push_str(" a month before tax."); V::from(s271) });
        }
        if (rt::truthy(&v_asks_week) && !(rt::truthy(&v_asks_year) || rt::truthy(&v_asks_month))) {
            return Ok({ let mut s272 = String::new(); rt::push_str(&mut s272, &self::_money(&[v_clean.clone(), v_hourly.clone()])?); s272.push_str(" an hour at "); rt::push_str(&mut s272, &self::_number(&[v_hours.clone()])?); s272.push_str(" hours a week is "); rt::push_str(&mut s272, &self::_money(&[v_clean.clone(), v_weekly.clone()])?); s272.push_str(" a week."); V::from(s272) });
        }
        if rt::truthy(&v_asks_year) {
            return Ok({ let mut s273 = String::new(); rt::push_str(&mut s273, &self::_money(&[v_clean.clone(), v_hourly.clone()])?); s273.push_str(" an hour at "); rt::push_str(&mut s273, &self::_number(&[v_hours.clone()])?); s273.push_str(" hours a week is about "); rt::push_str(&mut s273, &self::_money(&[v_clean.clone(), v_yearly.clone()])?); s273.push_str(" a year before tax."); V::from(s273) });
        }
        if rt::truthy(&rt::method(&rt::g(n::G__PAY_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok({ let mut s274 = String::new(); rt::push_str(&mut s274, &self::_money(&[v_clean.clone(), v_hourly.clone()])?); s274.push_str(" an hour at "); rt::push_str(&mut s274, &self::_number(&[v_hours.clone()])?); s274.push_str(" hours a week is "); rt::push_str(&mut s274, &self::_money(&[v_clean.clone(), v_weekly.clone()])?); s274.push_str(" a week, about "); rt::push_str(&mut s274, &self::_money(&[v_clean.clone(), v_yearly.clone()])?); s274.push_str(" a year before tax."); V::from(s274) });
        }
        if rt::truthy(&v_hours_match) {
            return Ok({ let mut s275 = String::new(); rt::push_str(&mut s275, &self::_money(&[v_clean.clone(), v_hourly.clone()])?); s275.push_str(" an hour at "); rt::push_str(&mut s275, &self::_number(&[v_hours.clone()])?); s275.push_str(" hours a week is "); rt::push_str(&mut s275, &self::_money(&[v_clean.clone(), v_weekly.clone()])?); s275.push_str(" a week, about "); rt::push_str(&mut s275, &self::_money(&[v_clean.clone(), v_yearly.clone()])?); s275.push_str(" a year before tax."); V::from(s275) });
        }
        return Ok(V::None);
    }
    if (rt::truthy(&v_annual) && (rt::truthy(&v_asks_hour) || rt::contains(&v_clean, rt::k(K + 200 /* hourly rate */))?)) {
        v_value = rt::b(B::float, &[rt::method(&rt::method(&v_annual, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        if rt::truthy(&rt::method(&v_annual, "group", &[V::Int(2)], &[])?) {
            let mut y276 = v_value.clone();
            let z276 = V::Int(1000);
            y276 = rt::mul(&y276, &z276)?;
            v_value = y276;
        }
        v_per_hour = rt::div(&v_value, &rt::mul(&v_hours, &V::Int(52))?)?;
        return Ok({ let mut s277 = String::new(); rt::push_str(&mut s277, &self::_money(&[v_clean.clone(), v_value.clone()])?); s277.push_str(" a year at "); rt::push_str(&mut s277, &self::_number(&[v_hours.clone()])?); s277.push_str(" hours a week is about "); rt::push_str(&mut s277, &self::_money(&[v_clean.clone(), v_per_hour.clone()])?); s277.push_str(" an hour before tax."); V::from(s277) });
    }
    if (rt::contains(&v_clean, rt::k(K + 200 /* hourly rate */))? && (rt::contains(&v_clean, rt::k(K + 201 /* salary */))? || rt::contains(&v_clean, rt::k(K + 202 /* annual */))?) && !rt::truthy(&self::_parse(&[v_clean.clone()])?)) {
        return Ok(rt::k(K + 203).clone());
    }
    return Ok(V::None);
}
static SIG__wage: rt::Sig = rt::Sig { name: "_wage", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _travel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_distance = V::Undef;
    let mut v_speed = V::Undef;
    let mut v_hours = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 204).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_distance = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    v_speed = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_speed) {
        return Ok(V::None);
    }
    v_hours = rt::div(&v_distance, &v_speed)?;
    if rt::lt(&v_hours, &V::Int(1))? {
        return Ok({ let mut s278 = String::new(); s278.push_str("About "); rt::push_str(&mut s278, &self::_number(&[rt::mul(&v_hours, &V::Int(60))?])?); s278.push_str(" minutes at "); rt::push_str(&mut s278, &self::_number(&[v_speed.clone()])?); s278.push_str(" miles an hour."); V::from(s278) });
    }
    return Ok({ let mut s279 = String::new(); s279.push_str("About "); rt::push_str(&mut s279, &self::_number(&[v_hours.clone()])?); s279.push_str(" hours at "); rt::push_str(&mut s279, &self::_number(&[v_speed.clone()])?); s279.push_str(" miles an hour."); V::from(s279) });
}
static SIG__travel: rt::Sig = rt::Sig { name: "_travel", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The distance in the line as miles. "half a mile" and "a mile and a half" are both said.
pub fn _distance_in_miles(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_units = V::Undef;
    let mut v_value = V::Undef;
    v_word = rt::method(&v_match, "group", &[rt::k(K + 205 /* num */).clone()], &[])?;
    v_units = rt::method(&v_match, "group", &[rt::k(K + 206 /* unit */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__AFTER_HALF), "search", &[v_clean.clone()], &[])?) {
        v_value = V::Float(0.5);
    } else {
        if rt::eq_str(&v_word, "half") {
            v_value = V::Float(0.5);
        } else {
            v_value = if rt::truthy(&rt::method(&rt::index(&v_word, &V::Int(0))?, "isdigit", &[], &[])?) { rt::b(B::float, &[v_word.clone()], &[])? } else { rt::b(B::float, &[rt::method(&rt::g(n::G__COUNTS), "get", &[v_word.clone(), V::Int(0)], &[])?], &[])? };
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 208 /* \\band a half\\b */).clone(), v_clean.clone()], &[])?) {
        let z280 = V::Float(0.5);
        rt::iadd(&mut v_value, &z280)?;
    }
    if rt::truthy(&rt::method(&v_units, "startswith", &[rt::k(K + 209).clone()], &[])?) {
        return Ok(rt::mul(&v_value, &V::Float(0.621371))?);
    }
    if rt::truthy(&rt::method(&v_units, "startswith", &[rt::k(K + 210 /* met */).clone()], &[])?) {
        return Ok(rt::div(&v_value, &V::Float(1609.34))?);
    }
    return Ok(v_value.clone());
}
static SIG__distance_in_miles: rt::Sig = rt::Sig { name: "_distance_in_miles", params: &["match", "clean"], positional: 2, vararg: false, kwarg: false };

/// An hour and a bit the way a person says it: 75 minutes, or two hours 15 minutes.
pub fn _duration(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_minutes = V::Undef;
    let mut v_hours_ = V::Undef;
    let mut v_mins = V::Undef;
    let mut v_hour_word = V::Undef;
    v_minutes = rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_hours, &V::Int(60))?], &[])?], &[])?;
    if rt::lt(&v_minutes, &V::Int(60))? {
        return Ok({ let mut s281 = String::new(); rt::push_str(&mut s281, &v_minutes); s281.push_str(" minutes"); V::from(s281) });
    }
    let w282 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u282 = rt::unpack(&w282, 2)?;
    v_hours_ = u282[0].clone();
    v_mins = u282[1].clone();
    if rt::le(&v_mins, &V::Int(2))? {
        return Ok(if rt::eq(&v_hours_, &V::Int(1)) { rt::k(K + 211 /* an hour */).clone() } else { { let mut s283 = String::new(); rt::push_str(&mut s283, &v_hours_); s283.push_str(" hours"); V::from(s283) } });
    }
    if rt::ge(&v_mins, &V::Int(58))? {
        let z284 = V::Int(1);
        rt::iadd(&mut v_hours_, &z284)?;
        return Ok(if rt::eq(&v_hours_, &V::Int(1)) { rt::k(K + 211 /* an hour */).clone() } else { { let mut s285 = String::new(); rt::push_str(&mut s285, &v_hours_); s285.push_str(" hours"); V::from(s285) } });
    }
    v_hour_word = if rt::eq(&v_hours_, &V::Int(1)) { rt::k(K + 211 /* an hour */).clone() } else { { let mut s286 = String::new(); rt::push_str(&mut s286, &v_hours_); s286.push_str(" hours"); V::from(s286) } };
    return Ok({ let mut s287 = String::new(); rt::push_str(&mut s287, &v_hour_word); s287.push_str(" "); rt::push_str(&mut s287, &v_mins); s287.push_str(" minutes"); V::from(s287) });
}
static SIG__duration: rt::Sig = rt::Sig { name: "_duration", params: &["hours"], positional: 1, vararg: false, kwarg: false };

/// What a friend says about a trip of that length - the verdict, not the arithmetic.
pub fn _the_size_of_the_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes_there_and_back = a[0].clone();
    if rt::le(&v_minutes_there_and_back, &V::Int(45))? {
        return Ok(rt::k(K + 212 /* That is a short trip - easy to do every day. */).clone());
    }
    if rt::le(&v_minutes_there_and_back, &V::Int(100))? {
        return Ok(rt::k(K + 213 /* That is a real part of the day, but plenty of people do it. */).clone());
    }
    return Ok(rt::k(K + 214).clone());
}
static SIG__the_size_of_the_trip: rt::Sig = rt::Sig { name: "_the_size_of_the_trip", params: &["minutes_there_and_back"], positional: 1, vararg: false, kwarg: false };

/// What the person said on the last few turns, newest first: the way they mean to travel.
///
/// Only the person's own lines count. The bot's answer names every way it can think of - the
/// running plan says "one minute of easy jogging, two minutes of walking" - and a distance said
/// after it would be timed at the bot's walking pace rather than the running the person asked
/// about. Newest first, because the last way named is the one the chat is on.
pub fn _the_way_it_is_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![]);
    'l292: for x288 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o289 = rt::get(&{ let o291 = v_memory.clone(); if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 174 /* turns */))?; if rt::truthy(&o289) { o289 } else { V::list(vec![]) } }, &rt::neg(&v_back)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x288;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o293 = rt::get(&v_turn, rt::k(K + 176 /* user */))?; if rt::truthy(&o293) { o293 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_way_it_is_done: rt::Sig = rt::Sig { name: "_the_way_it_is_done", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// How long a walk, a ride or a run takes when the line gives the distance, not the speed.
pub fn _at_a_pace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_a_verdict = a[2].clone();
    let mut v_asked_time = V::Undef;
    let mut v_asked_far = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_line = V::Undef;
    let mut v_pace = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_speed = V::Undef;
    let mut v_said = V::Undef;
    let mut v_per_mile = V::Undef;
    let mut v_far_said = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_far_tail = V::Undef;
    let mut v_match = V::Undef;
    let mut v_miles = V::Undef;
    let mut v_each_way = V::Undef;
    let mut v_car = V::Undef;
    let mut v_bike = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_tail_said = V::Undef;
    let mut v_hour = V::Undef;
    v_asked_time = rt::b(B::re_search, &[rt::k(K + 215).clone(), v_clean.clone()], &[])?;
    v_asked_far = rt::b(B::re_search, &[rt::k(K + 216 /* \\bhow far\\b */).clone(), v_clean.clone()], &[])?;
    v_stated = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_DISTANCE_STATED), "match", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::b(B::re_search, &[rt::g(n::G__A_PACE_WORD), rt::add(&rt::add(&v_clean, rt::k(K + 7 /*   */))?, &rt::method(rt::k(K + 7 /*   */), "join", &[self::_the_way_it_is_done(&[v_memory.clone(), V::Int(4)])?], &[])?)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TO_WORK), "search", &[v_clean.clone()], &[])?))));
    if !(rt::truthy(&v_asked_time) || rt::truthy(&v_asked_far) || rt::truthy(&v_stated)) {
        if rt::truthy(&rt::method(&rt::g(n::G__IS_THAT_TOO_MUCH), "search", &[v_clean.clone()], &[])?) {
            v_said_before = self::_the_way_it_is_done(&[v_memory.clone(), V::Int(4)])?;
            'l295: for x294 in rt::iter(&v_said_before)? {
                v_line = x294;
                if rt::truthy(&rt::method(&rt::g(n::G__A_DISTANCE_STATED), "match", &[rt::strip(&v_line)?], &[])?) {
                    return Ok(self::_at_a_pace(&[rt::strip(&v_line)?, v_memory.clone(), V::Bool(true)])?);
                }
            }
        }
        return Ok(V::None);
    }
    v_pace = V::None;
    'l297: for x296 in rt::iter(&rt::g(n::G__PACES))? {
        let w298 = x296;
        let u298 = rt::unpack(&w298, 7)?;
        v_pattern = u298[0].clone();
        v_speed = u298[1].clone();
        v_said = u298[2].clone();
        v_per_mile = u298[3].clone();
        v_far_said = u298[4].clone();
        v_tail = u298[5].clone();
        v_far_tail = u298[6].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_clean.clone()], &[])?) {
            v_pace = V::tuple(vec![v_speed.clone(), v_said.clone(), v_per_mile.clone(), v_far_said.clone(), v_tail.clone(), v_far_tail.clone()]);
            break 'l297;
        }
    }
    if (!rt::truthy(&v_pace) && rt::truthy(&v_stated) && rt::truthy(&rt::method(&rt::g(n::G__TO_WORK), "search", &[v_clean.clone()], &[])?)) {
        v_match = rt::method(&rt::g(n::G__DISTANCE), "search", &[v_clean.clone()], &[])?;
        v_miles = if rt::truthy(&v_match) { self::_distance_in_miles(&[v_match.clone(), v_clean.clone()])? } else { V::Int(0) };
        if (rt::truthy(&v_miles) && rt::gt(&v_miles, &V::Int(0))?) {
            v_each_way = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 217 /* \\beach way\\b|\\bboth ways\\b */).clone(), v_clean.clone()], &[])?));
            v_car = rt::mul(&rt::div(&v_miles, &V::Float(50.0))?, &V::Int(60))?;
            v_bike = rt::mul(&rt::div(&v_miles, &V::Float(12.0))?, &V::Int(60))?;
            if rt::truthy(&v_each_way) {
                return Ok(rt::add(&{ let mut s299 = String::new(); s299.push_str("About "); rt::push_str(&mut s299, &self::_duration(&[rt::div(&v_car, &V::Int(60))?])?); s299.push_str(" in the car and "); rt::push_str(&mut s299, &self::_duration(&[rt::div(&v_bike, &V::Int(60))?])?); s299.push_str(" on a bike, each way - so around "); rt::push_str(&mut s299, &self::_duration(&[rt::div(&rt::mul(&V::Int(2), &v_car)?, &V::Int(60))?])?); s299.push_str(" to "); rt::push_str(&mut s299, &self::_duration(&[rt::div(&rt::mul(&V::Int(2), &v_bike)?, &V::Int(60))?])?); s299.push_str(" there and back. "); V::from(s299) }, &if rt::truthy(&v_a_verdict) { self::_the_size_of_the_trip(&[rt::mul(&V::Int(2), &v_car)?])? } else { rt::k(K + 218).clone() })?);
            }
            return Ok({ let mut s300 = String::new(); s300.push_str("About "); rt::push_str(&mut s300, &self::_duration(&[rt::div(&v_car, &V::Int(60))?])?); s300.push_str(" in the car and "); rt::push_str(&mut s300, &self::_duration(&[rt::div(&v_bike, &V::Int(60))?])?); s300.push_str(" on a bike - the ride is the one that saves the money at that distance."); V::from(s300) });
        }
    }
    if (!rt::truthy(&v_pace) && rt::truthy(&v_stated)) {
        'l302: for x301 in rt::iter(&self::_the_way_it_is_done(&[v_memory.clone(), V::Int(4)])?)? {
            v_line = x301;
            'l304: for x303 in rt::iter(&rt::g(n::G__PACES))? {
                let w305 = x303;
                let u305 = rt::unpack(&w305, 7)?;
                v_pattern = u305[0].clone();
                v_speed = u305[1].clone();
                v_said = u305[2].clone();
                v_per_mile = u305[3].clone();
                v_far_said = u305[4].clone();
                v_tail = u305[5].clone();
                v_far_tail = u305[6].clone();
                if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_line.clone()], &[])?) {
                    v_pace = V::tuple(vec![v_speed.clone(), v_said.clone(), v_per_mile.clone(), v_far_said.clone(), v_tail.clone(), v_far_tail.clone()]);
                    break 'l304;
                }
            }
            if rt::truthy(&v_pace) {
                break 'l302;
            }
        }
    }
    if !rt::truthy(&v_pace) {
        return Ok(V::None);
    }
    let w306 = v_pace.clone();
    let u306 = rt::unpack(&w306, 6)?;
    v_speed = u306[0].clone();
    v_said = u306[1].clone();
    v_per_mile = u306[2].clone();
    v_far_said = u306[3].clone();
    v_tail = u306[4].clone();
    v_far_tail = u306[5].clone();
    v_match = rt::method(&rt::g(n::G__DISTANCE), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_miles = self::_distance_in_miles(&[v_match.clone(), v_clean.clone()])?;
        if (!rt::truthy(&v_miles) || rt::le(&v_miles, &V::Int(0))?) {
            return Ok(V::None);
        }
        v_minutes = rt::mul(&rt::div(&v_miles, &v_speed)?, &V::Int(60))?;
        if (rt::truthy(&v_asked_far) && !rt::truthy(&v_asked_time)) {
            return Ok(V::None);
        }
        if rt::truthy(&v_stated) {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 217 /* \\beach way\\b|\\bboth ways\\b */).clone(), v_clean.clone()], &[])?) {
                v_tail_said = if rt::truthy(&v_a_verdict) { rt::add(rt::k(K + 7 /*   */), &self::_the_size_of_the_trip(&[rt::mul(&V::Int(2), &v_minutes)?])?)? } else { rt::k(K + 5 /*  */).clone() };
                return Ok({ let mut s307 = String::new(); s307.push_str("About "); rt::push_str(&mut s307, &self::_duration(&[rt::div(&v_minutes, &V::Int(60))?])?); s307.push_str(" "); rt::push_str(&mut s307, &v_said); s307.push_str(", so roughly "); rt::push_str(&mut s307, &self::_duration(&[rt::div(&rt::mul(&V::Int(2), &v_minutes)?, &V::Int(60))?])?); s307.push_str(" there and back - "); rt::push_format(&mut s307, &v_speed, &{ let mut s308 = String::new(); s308.push_str("g"); V::from(s308) })?; s307.push_str(" miles an hour, so "); rt::push_str(&mut s307, &v_per_mile); s307.push_str("."); rt::push_str(&mut s307, &v_tail_said); V::from(s307) });
            }
            return Ok({ let mut s309 = String::new(); s309.push_str("About "); rt::push_str(&mut s309, &self::_duration(&[rt::div(&v_minutes, &V::Int(60))?])?); s309.push_str(" "); rt::push_str(&mut s309, &v_said); s309.push_str(" - "); rt::push_format(&mut s309, &v_speed, &{ let mut s310 = String::new(); s310.push_str("g"); V::from(s310) })?; s309.push_str(" miles an hour, so "); rt::push_str(&mut s309, &v_per_mile); s309.push_str(". "); rt::push_str(&mut s309, &v_tail); V::from(s309) });
        }
        return Ok({ let mut s311 = String::new(); s311.push_str("About "); rt::push_str(&mut s311, &self::_duration(&[rt::div(&v_miles, &v_speed)?])?); s311.push_str(" "); rt::push_str(&mut s311, &v_said); s311.push_str(" - "); rt::push_format(&mut s311, &v_speed, &{ let mut s312 = String::new(); s312.push_str("g"); V::from(s312) })?; s311.push_str(" miles an hour, so "); rt::push_str(&mut s311, &v_per_mile); s311.push_str(". "); rt::push_str(&mut s311, &v_tail); V::from(s311) });
    }
    v_hour = rt::b(B::re_search, &[rt::k(K + 219 /* \\b(?:in|within|for)\\s+(?:an?|one|1)\\s+hour\\b|\\ban hour\\b */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_hour) && rt::truthy(&v_asked_far)) {
        return Ok({ let mut s313 = String::new(); s313.push_str("About "); rt::push_format(&mut s313, &v_speed, &{ let mut s314 = String::new(); s314.push_str("g"); V::from(s314) })?; s313.push_str(" miles in an hour "); rt::push_str(&mut s313, &v_far_said); s313.push_str(" - "); rt::push_str(&mut s313, &v_per_mile); s313.push_str(". "); rt::push_str(&mut s313, &v_far_tail); V::from(s313) });
    }
    return Ok(V::None);
}
static SIG__at_a_pace: rt::Sig = rt::Sig { name: "_at_a_pace", params: &["clean", "memory", "a_verdict"], positional: 3, vararg: false, kwarg: false };

/// A unit conversion, from the one table of units (bot/knowledge/units.py).
///
/// A plain pair of units may already have a hand-written fact in _unit_fact() with a
/// second useful measure in it ("16 ounces in a pound, and 14 pounds in a stone"), and
/// that wording is kept. Everything else - a named food's cups and grams, an oven heat,
/// every pair nobody wrote a fact for - comes from the table.
pub fn _convert(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_fact = V::Undef;
    let mut v_table = V::Undef;
    v_fact = self::_unit_fact(&[v_clean.clone()])?;
    v_table = crate::knowledge::units::convert(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_fact) && !rt::truthy(&crate::knowledge::units::answers_more_than_a_pair(&[v_clean.clone()])?)) {
        return Ok(v_fact.clone());
    }
    return Ok({ let o315 = v_table.clone(); if rt::truthy(&o315) { o315 } else { v_fact.clone() } });
}
static SIG__convert: rt::Sig = rt::Sig { name: "_convert", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The part of the line the rate sits in, so its direction can be read on its own.
pub fn _rate_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_part = V::Undef;
    let mut v_end = V::Undef;
    v_start = V::Int(0);
    'l317: for x316 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_SPLIT), "split", &[v_line.clone()], &[])?)? {
        v_part = x316;
        v_end = rt::add(&v_start, &V::int(rt::len(&v_part)?))?;
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &rt::add(&v_end, &V::Int(1))?)?) {
            return Ok(v_part.clone());
        }
        v_start = rt::add(&v_end, &V::Int(1))?;
    }
    return Ok(v_line.clone());
}
static SIG__rate_clause: rt::Sig = rt::Sig { name: "_rate_clause", params: &["line", "match"], positional: 2, vararg: false, kwarg: false };

/// What the user said on the last few turns, oldest first.
pub fn _user_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_lines = V::list(vec![]);
    'l320: for x318 in rt::iter(&rt::slice(&{ let o319 = rt::get(&v_memory, rt::k(K + 174 /* turns */))?; if rt::truthy(&o319) { o319 } else { V::list(vec![]) } }, &rt::neg(&v_back)?, &V::None, &V::None)?)? {
        v_turn = x318;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l320;
        }
        v_text = rt::get(&v_turn, rt::k(K + 176 /* user */))?;
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::strip(&v_text)?)) {
            let _ = rt::method(&v_lines, "append", &[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?], &[])?;
        }
    }
    return Ok(v_lines.clone());
}
static SIG__user_lines: rt::Sig = rt::Sig { name: "_user_lines", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// True when one of these lines puts money by at a rate ("put away 250 a month").
pub fn _a_rate_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    'l322: for x321 in rt::iter(&v_lines)? {
        v_line = x321;
        'l324: for x323 in rt::iter(&rt::method(&rt::g(n::G_RATE), "finditer", &[v_line.clone()], &[])?)? {
            v_match = x323;
            v_clause = self::_rate_clause(&[v_line.clone(), v_match.clone()])?;
            if (rt::truthy(&rt::method(&rt::g(n::G_SAVING_CLAUSE), "search", &[v_clause.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SPENDING_CLAUSE), "search", &[v_clause.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_rate_was_said: rt::Sig = rt::Sig { name: "_a_rate_was_said", params: &["lines"], positional: 1, vararg: false, kwarg: false };

/// The most recent rate per period in the chat, when the money is going towards something.
///
/// A rate put right counts as the most recent one. "i can put away 250 a month" and then
/// "actually i can do 300 now ive paid the car off" is one rate written twice, and the second
/// line has no "a month" on it because the month never changed - so it matched nothing here, and
/// the length of the saving was worked out at the rate the person had already left behind.
pub fn _rate_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_index = V::Undef;
    let mut v_line = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_amount = V::Undef;
    v_lines = self::_user_lines(&[v_memory.clone(), V::Int(8)])?;
    'l326: for x325 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_lines)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x325;
        v_line = rt::index(&v_lines, &v_index)?;
        v_put_right = crate::memory::saving::a_rate_put_right(&[v_line.clone(), if rt::truthy(&v_index) { rt::index(&v_lines, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 5 /*  */).clone() }])?;
        if (rt::truthy(&v_put_right) && rt::truthy(&self::_a_rate_was_said(&[rt::slice(&v_lines, &V::None, &v_index, &V::None)?])?)) {
            return Ok(V::tuple(vec![rt::b(B::float, &[v_put_right.clone()], &[])?, rt::k(K + 220 /* month */).clone()]));
        }
        'l328: for x327 in rt::iter(&rt::method(&rt::g(n::G_RATE), "finditer", &[v_line.clone()], &[])?)? {
            v_match = x327;
            v_clause = self::_rate_clause(&[v_line.clone(), v_match.clone()])?;
            if (!rt::truthy(&rt::method(&rt::g(n::G_SAVING_CLAUSE), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SPENDING_CLAUSE), "search", &[v_clause.clone()], &[])?)) {
                continue 'l328;
            }
            v_amount = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[rt::k(K + 221 /* amount */).clone()], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
            if rt::gt(&v_amount, &V::Int(0))? {
                return Ok(V::tuple(vec![v_amount.clone(), rt::method(&v_match, "group", &[rt::k(K + 222 /* period */).clone()], &[])?]));
            }
        }
    }
    return Ok(rt::k(K + 223).clone());
}
static SIG__rate_in_chat: rt::Sig = rt::Sig { name: "_rate_in_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The total this chat has already worked a time for, read from the bot's own answer.
///
/// "we can put away 400 a month" is answered "£20,000 at £400 a month is 50 months", so the
/// "how long would that take" that follows is a question about the 20,000 the chat itself
/// divided - and a total named beside a rate is the plan's own figure, not an example or an
/// aim. Only a reply that did the division counts: the one before it says what to aim for and
/// no rate, so its figure is never taken as the plan.
pub fn _worked_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_total = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_value = V::Undef;
    v_total = V::None;
    'l331: for x329 in rt::iter(&rt::slice(&{ let o330 = rt::get(&v_memory, rt::k(K + 174 /* turns */))?; if rt::truthy(&o330) { o330 } else { V::list(vec![]) } }, &V::Int(-8), &V::None, &V::None)?)? {
        v_turn = x329;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l331;
        }
        v_text = rt::get(&v_turn, rt::k(K + 224 /* bot */))?;
        if !rt::isa(&v_text, &[B::str]) {
            continue 'l331;
        }
        'l333: for x332 in rt::iter(&rt::method(&rt::g(n::G_WORKED), "findall", &[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_text)?], &[])?], &[])?)? {
            v_found = x332;
            v_raw = 'n334: {             for x335 in rt::iter(&v_found)? {
            let v_part = x335;
            if !rt::truthy(&v_part) { continue; }
            break 'n334 v_part.clone();
            }
rt::k(K + 5 /*  */).clone() };
            let r336: Result<(), rt::Exc> = 't336: {
                v_value = rt::tr!('t336, rt::b(B::int, &[rt::tr!('t336, rt::method(&v_raw, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e336) = r336 {
                if e336.is(&[rt::Kind::ValueError]) {
                    continue 'l333;
                } else
                {
                return Err(e336);
                }
            }
            if (rt::truthy(&v_rate) && rt::lt(&v_value, &rt::mul(&v_rate, &V::Int(2))?)?) {
                continue 'l333;
            }
            if rt::ge(&v_value, &V::Int(50))? {
                v_total = v_value.clone();
            }
        }
    }
    return Ok(v_total.clone());
}
static SIG__worked_in_chat: rt::Sig = rt::Sig { name: "_worked_in_chat", params: &["memory", "rate"], positional: 2, vararg: false, kwarg: false };

/// The sums in a line, with a scale word read as thousands: "20 grand" is 20,000.
pub fn _sums(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::str(&{ let o337 = v_text.clone(); if rt::truthy(&o337) { o337 } else { rt::k(K + 5 /*  */).clone() } });
    v_text = rt::method(&rt::g(n::G__WORD_THOUSANDS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::str(&rt::mul(&rt::index(&rt::g(n::G__TENS_WORDS), &rt::lower(&rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)?, &V::Int(1000))?))
}) }, v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G__NUMBER_THOUSANDS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::str(&rt::b(B::int, &[rt::mul(&rt::b(B::float, &[rt::method(&v_m, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(1000))?], &[])?))
}) }, v_text.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__MONEY_HERE), "search", &[v_text.clone()], &[])?) {
        v_text = rt::method(&rt::g(n::G__K_THOUSANDS_HERE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_m = a[0].clone();
        Ok(rt::str(&rt::b(B::int, &[rt::mul(&rt::b(B::float, &[rt::method(&v_m, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(1000))?], &[])?))
}) }, v_text.clone()], &[])?;
    }
    return Ok(self::_parse(&[v_text.clone()])?);
}
static SIG__sums: rt::Sig = rt::Sig { name: "_sums", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The biggest figure earlier in the chat that is a goal rather than a bill or a wage.
pub fn _goal_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_total = V::Undef;
    let mut v_a_goal_is_named = V::Undef;
    let mut v_owed = V::Undef;
    let mut v_line = V::Undef;
    let mut v_value = V::Undef;
    v_lines = self::_user_lines(&[v_memory.clone(), V::Int(8)])?;
    v_total = V::None;
    v_a_goal_is_named = V::Bool((!rt::is_none(&v_rate) && { let mut r340 = false;
    'g340: for x341 in rt::iter(&v_lines)? {
    let v_line = x341;
    if rt::truthy(&rt::method(&rt::g(n::G_GOAL), "search", &[v_line.clone()], &[])?) { r340 = true; break 'g340; }
    }
r340 }));
    v_owed = V::None;
    'l343: for x342 in rt::iter(&v_lines)? {
        v_line = x342;
        if (!rt::truthy(&rt::method(&rt::g(n::G_GOAL), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_a_goal_is_named)) {
            continue 'l343;
        }
        if (!rt::truthy(&rt::method(&rt::g(n::G_GOAL), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SPENDING_CLAUSE), "search", &[v_line.clone()], &[])?)) {
            continue 'l343;
        }
        if rt::truthy(&crate::memory::saving::the_pot_said_alone(&[v_line.clone()])?) {
            continue 'l343;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_OWED), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_DEBT_CLEARED), "search", &[v_line.clone()], &[])?)) {
            'l345: for x344 in rt::iter(&self::_sums(&[rt::method(&rt::g(n::G_SAID_A_RATE), "sub", &[rt::k(K + 7 /*   */).clone(), v_line.clone()], &[])?])?)? {
                v_value = x344;
                if (rt::truthy(&v_rate) && rt::lt(&v_value, &rt::mul(&v_rate, &V::Int(2))?)?) {
                    continue 'l345;
                }
                if (rt::ge(&v_value, &V::Int(50))? && (rt::is_none(&v_owed) || rt::gt(&v_value, &v_owed)?)) {
                    v_owed = v_value.clone();
                }
            }
            continue 'l343;
        }
        'l347: for x346 in rt::iter(&self::_sums(&[rt::method(&rt::g(n::G_SAID_A_RATE), "sub", &[rt::k(K + 7 /*   */).clone(), v_line.clone()], &[])?])?)? {
            v_value = x346;
            if (rt::truthy(&v_rate) && rt::lt(&v_value, &rt::mul(&v_rate, &V::Int(2))?)?) {
                continue 'l347;
            }
            if (rt::ge(&v_value, &V::Int(50))? && (rt::is_none(&v_total) || rt::gt(&v_value, &v_total)?)) {
                v_total = v_value.clone();
            }
        }
    }
    if rt::is_none(&v_total) {
        v_total = self::_worked_in_chat(&[v_memory.clone(), v_rate.clone()])?;
    }
    return Ok(if !rt::is_none(&v_total) { v_total.clone() } else { v_owed.clone() });
}
static SIG__goal_in_chat: rt::Sig = rt::Sig { name: "_goal_in_chat", params: &["memory", "rate"], positional: 2, vararg: false, kwarg: false };

/// A rate per period and a total to reach, both stated in the chat, or (None, None, None).
pub fn _rate_and_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    let mut v_total = V::Undef;
    let mut v_held = V::Undef;
    let w348 = self::_rate_in_chat(&[v_memory.clone()])?;
    let u348 = rt::unpack(&w348, 2)?;
    v_rate = u348[0].clone();
    v_period = u348[1].clone();
    if rt::is_none(&v_rate) {
        return Ok(rt::k(K + 225).clone());
    }
    v_total = self::_goal_in_chat(&[v_memory.clone(), v_rate.clone()])?;
    v_held = crate::memory::saving::the_money_already_held(&[v_memory.clone()])?;
    if (rt::truthy(&v_total) && { let c349_0 = V::Int(0); let c349_1 = v_held.clone(); rt::lt(&c349_0, &c349_1)? && { let c349_2 = v_total.clone(); rt::lt(&c349_1, &c349_2)? } }) {
        v_total = rt::sub(&v_total, &v_held)?;
    }
    return Ok(V::tuple(vec![v_rate.clone(), v_period.clone(), v_total.clone()]));
}
static SIG__rate_and_total: rt::Sig = rt::Sig { name: "_rate_and_total", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A count of one period said in months, for the parenthesis in the reply.
pub fn _in_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_period = a[1].clone();
    return Ok(rt::mul(&v_count, &rt::index(&rt::g(n::G_PERIODS), &v_period)?)?);
}
static SIG__in_months: rt::Sig = rt::Sig { name: "_in_months", params: &["count", "period"], positional: 2, vararg: false, kwarg: false };

/// The sentence for "X a month for Y": the count, and how long that is in years.
pub fn _duration_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rate = a[0].clone();
    let mut v_period = a[1].clone();
    let mut v_total = a[2].clone();
    let mut v_count = V::Undef;
    let mut v_nearest = V::Undef;
    let mut v_said_count = V::Undef;
    let mut v_about = V::Undef;
    let mut v_name = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_months = V::Undef;
    let mut v_years = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_loose = V::Undef;
    v_count = rt::div(&v_total, &v_rate)?;
    if (rt::lt(&v_count, &V::Int(1))? || rt::gt(&v_count, &V::Int(1200))?) {
        return Ok(V::None);
    }
    v_nearest = rt::b(B::int, &[rt::add(&v_count, &V::Float(0.5))?], &[])?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &v_nearest)?], &[])?, &V::Float(0.05))? {
        let p350_0 = self::_number(&[v_nearest.clone()])?;
        let p350_1 = rt::k(K + 5 /*  */).clone();
        v_said_count = p350_0;
        v_about = p350_1;
    } else {
        let p351_0 = self::_number(&[if rt::lt(&v_count, &V::Int(3))? { rt::b(B::round, &[v_count.clone(), V::Int(1)], &[])? } else { v_nearest.clone() }])?;
        let p351_1 = rt::k(K + 146 /* about  */).clone();
        v_said_count = p351_0;
        v_about = p351_1;
    }
    v_name = if rt::eq(&v_count, &V::Int(1)) { v_period.clone() } else { rt::add(&v_period, rt::k(K + 91 /* s */))? };
    v_reply = { let mut s352 = String::new(); s352.push_str("At "); rt::push_str(&mut s352, &self::_number(&[v_rate.clone()])?); s352.push_str(" a "); rt::push_str(&mut s352, &v_period); s352.push_str(", "); rt::push_str(&mut s352, &self::_number(&[v_total.clone()])?); s352.push_str(" takes "); rt::push_str(&mut s352, &v_about); rt::push_str(&mut s352, &v_said_count); s352.push_str(" "); rt::push_str(&mut s352, &v_name); V::from(s352) };
    v_months = self::_in_months(&[v_count.clone(), v_period.clone()])?;
    if (!rt::eq_str(&v_period, "year") && rt::ge(&v_months, &V::Int(12))?) {
        let w353 = rt::b(B::divmod, &[rt::b(B::int, &[rt::b(B::round, &[v_months.clone()], &[])?], &[])?, V::Int(12)], &[])?;
        let u353 = rt::unpack(&w353, 2)?;
        v_years = u353[0].clone();
        v_rest = u353[1].clone();
        v_said = rt::add(&{ let mut s354 = String::new(); rt::push_str(&mut s354, &v_years); s354.push_str(" year"); V::from(s354) }, &if rt::eq(&v_years, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() })?;
        if rt::truthy(&v_rest) {
            let z355 = rt::add(&{ let mut s356 = String::new(); s356.push_str(" and "); rt::push_str(&mut s356, &v_rest); s356.push_str(" month"); V::from(s356) }, &if rt::eq(&v_rest, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() })?;
            rt::iadd(&mut v_said, &z355)?;
        }
        v_loose = if (rt::truthy(&v_about) || rt::ge(&rt::b(B::abs, &[rt::sub(&v_months, &rt::b(B::round, &[v_months.clone()], &[])?)?], &[])?, &V::Float(0.05))?) { rt::k(K + 146 /* about  */).clone() } else { rt::k(K + 5 /*  */).clone() };
        let z357 = { let mut s358 = String::new(); s358.push_str(" ("); rt::push_str(&mut s358, &v_loose); rt::push_str(&mut s358, &v_said); s358.push_str(")"); V::from(s358) };
        rt::iadd(&mut v_reply, &z357)?;
    }
    return Ok(rt::add(&v_reply, rt::k(K + 2 /* . */))?);
}
static SIG__duration_reply: rt::Sig = rt::Sig { name: "_duration_reply", params: &["rate", "period", "total"], positional: 3, vararg: false, kwarg: false };

/// How long it takes to reach a total at a rate, when the chat said both and the line asks.
pub fn _time_to_reach(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    let mut v_total = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_TIME_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_parse(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    let w359 = self::_rate_and_total(&[v_memory.clone()])?;
    let u359 = rt::unpack(&w359, 3)?;
    v_rate = u359[0].clone();
    v_period = u359[1].clone();
    v_total = u359[2].clone();
    if (!rt::truthy(&v_rate) || !rt::truthy(&v_total)) {
        return Ok(V::None);
    }
    return Ok(self::_duration_reply(&[v_rate.clone(), v_period.clone(), v_total.clone()])?);
}
static SIG__time_to_reach: rt::Sig = rt::Sig { name: "_time_to_reach", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line that proposes its own numbers for the sum the chat already holds.
pub fn _asks_a_new_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_IF), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ABOUT_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CLOCK), "search", &[v_clean.clone()], &[])?))));
}
static SIG__asks_a_new_sum: rt::Sig = rt::Sig { name: "_asks_a_new_sum", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The rate and period the bot worked out on the turn before, when it worked one out.
pub fn _last_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_found = V::Undef;
    v_turns = { let o360 = rt::get(&v_memory, rt::k(K + 174 /* turns */))?; if rt::truthy(&o360) { o360 } else { V::list(vec![]) } };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_TAKES), "search", &[{ let o361 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 224 /* bot */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 5 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 221 /* amount */).clone()], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?, rt::method(&rt::method(&v_found, "group", &[rt::k(K + 222 /* period */).clone()], &[])?, "rstrip", &[rt::k(K + 91 /* s */).clone()], &[])?]));
}
static SIG__last_takes: rt::Sig = rt::Sig { name: "_last_takes", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A rate the line itself proposes for the same total: "what if we do 700?"
///
/// The question is implied, the way people ask it straight after an answer: the chat holds the
/// total, the bot has just said how long it takes, and this line changes the rate.
pub fn _time_at_a_new_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    let mut v_total = V::Undef;
    let mut v_match = V::Undef;
    let mut v_numbers = V::Undef;
    if (!rt::truthy(&self::_asks_a_new_sum(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_before = self::_last_takes(&[v_memory.clone()])?;
    if rt::is_none(&v_before) {
        return Ok(V::None);
    }
    let w362 = self::_rate_and_total(&[v_memory.clone()])?;
    let u362 = rt::unpack(&w362, 3)?;
    v_rate = u362[0].clone();
    v_period = u362[1].clone();
    v_total = u362[2].clone();
    if !rt::truthy(&v_total) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_RATE), "search", &[v_clean.clone()], &[])?;
    v_numbers = self::_parse(&[v_clean.clone()])?;
    if rt::truthy(&v_match) {
        let p363_0 = rt::b(B::float, &[rt::method(&rt::method(&v_match, "group", &[rt::k(K + 221 /* amount */).clone()], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
        let p363_1 = rt::method(&v_match, "group", &[rt::k(K + 222 /* period */).clone()], &[])?;
        v_rate = p363_0;
        v_period = p363_1;
    } else {
        if (rt::eq(&V::int(rt::len(&v_numbers)?), &V::Int(1)) && rt::lt(&rt::index(&v_numbers, &V::Int(0))?, &v_total)?) {
            if rt::truthy(&rt::method(&rt::g(n::G_A_HORIZON), "search", &[v_clean.clone()], &[])?) {
                return Ok(V::None);
            }
            let p364_0 = rt::index(&v_numbers, &V::Int(0))?;
            let p364_1 = rt::index(&v_before, &V::Int(1))?;
            v_rate = p364_0;
            v_period = p364_1;
        } else {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&v_rate) || !rt::truthy(&v_period)) {
        return Ok(V::None);
    }
    return Ok(self::_duration_reply(&[v_rate.clone(), v_period.clone(), v_total.clone()])?);
}
static SIG__time_at_a_new_rate: rt::Sig = rt::Sig { name: "_time_at_a_new_rate", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A bigger price for the same saving rate: "and what if i find one for 6000, is that daft?"
///
/// Same shape as the rate change, the other way round: the person keeps the money they can put
/// away and asks about a dearer thing, which is a question about how much longer it takes.
pub fn _time_at_a_new_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    let mut v_total = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_dearer = V::Undef;
    let mut v_count = V::Undef;
    let mut v_old = V::Undef;
    let mut v_nearest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_more = V::Undef;
    if (!rt::truthy(&self::_asks_a_new_sum(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_before = self::_last_takes(&[v_memory.clone()])?;
    if rt::is_none(&v_before) {
        return Ok(V::None);
    }
    let w365 = self::_rate_and_total(&[v_memory.clone()])?;
    let u365 = rt::unpack(&w365, 3)?;
    v_rate = u365[0].clone();
    v_period = u365[1].clone();
    v_total = u365[2].clone();
    if (!rt::truthy(&v_rate) || !rt::truthy(&v_total)) {
        return Ok(V::None);
    }
    v_numbers = self::_parse(&[v_clean.clone()])?;
    if (!rt::eq(&V::int(rt::len(&v_numbers)?), &V::Int(1)) || rt::le(&rt::index(&v_numbers, &V::Int(0))?, &v_total)?) {
        return Ok(V::None);
    }
    v_dearer = rt::index(&v_numbers, &V::Int(0))?;
    v_count = rt::div(&v_dearer, &v_rate)?;
    v_old = rt::div(&v_total, &v_rate)?;
    v_nearest = rt::b(B::round, &[v_count.clone()], &[])?;
    v_said = self::_number(&[if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &v_nearest)?], &[])?, &V::Float(0.05))? { v_nearest.clone() } else { rt::b(B::round, &[v_count.clone(), V::Int(1)], &[])? }])?;
    v_name = if rt::eq(&v_count, &V::Int(1)) { v_period.clone() } else { rt::add(&v_period, rt::k(K + 91 /* s */))? };
    v_extra = rt::b(B::round, &[rt::sub(&v_count, &v_old)?], &[])?;
    v_more = if rt::ge(&v_extra, &V::Int(1))? { { let mut s366 = String::new(); s366.push_str(", so "); rt::push_str(&mut s366, &self::_number(&[v_extra.clone()])?); s366.push_str(" "); rt::push_str(&mut s366, &v_name); s366.push_str(" more than "); rt::push_str(&mut s366, &self::_number(&[v_total.clone()])?); V::from(s366) } } else { rt::k(K + 5 /*  */).clone() };
    return Ok({ let mut s367 = String::new(); s367.push_str("At "); rt::push_str(&mut s367, &self::_number(&[v_rate.clone()])?); s367.push_str(" a "); rt::push_str(&mut s367, &v_period); s367.push_str(", "); rt::push_str(&mut s367, &self::_number(&[v_dearer.clone()])?); s367.push_str(" takes "); rt::push_str(&mut s367, &v_said); s367.push_str(" "); rt::push_str(&mut s367, &v_name); rt::push_str(&mut s367, &v_more); s367.push_str(". Only you know if the dearer one is worth the wait."); V::from(s367) });
}
static SIG__time_at_a_new_total: rt::Sig = rt::Sig { name: "_time_at_a_new_total", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A rate without a figure to reach yet: "how long would that take?"
///
/// There is nothing to divide, so the answer says what the rate comes to in a year, what one
/// hundred of the price costs in weeks at that rate, and asks for the one number that is missing.
/// Better than a shrug, and it is the question they will ask next: "i put 20 by every week
/// towards a bike" then "so how many weeks until i can buy it" was a search hedge, when 20 a
/// week is five weeks for every 100 of the bike.
pub fn _time_without_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    let mut v_yearly = V::Undef;
    let mut v_said = V::Undef;
    let mut v_each_hundred = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_TIME_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_parse(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    let w368 = self::_rate_in_chat(&[v_memory.clone()])?;
    let u368 = rt::unpack(&w368, 2)?;
    v_rate = u368[0].clone();
    v_period = u368[1].clone();
    if !rt::truthy(&v_rate) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_goal_in_chat(&[v_memory.clone(), v_rate.clone()])?) {
        return Ok(V::None);
    }
    v_yearly = rt::div(&rt::mul(&v_rate, &V::Int(12))?, &rt::index(&rt::g(n::G_PERIODS), &v_period)?)?;
    v_said = { let mut s369 = String::new(); s369.push_str("At "); rt::push_str(&mut s369, &self::_number(&[v_rate.clone()])?); s369.push_str(" a "); rt::push_str(&mut s369, &v_period); s369.push_str(" that's about "); rt::push_str(&mut s369, &self::_number(&[rt::b(B::round, &[v_yearly.clone()], &[])?])?); s369.push_str(" a year"); V::from(s369) };
    v_each_hundred = self::_each_hundred(&[v_rate.clone(), v_period.clone()])?;
    if rt::truthy(&v_each_hundred) {
        let z370 = { let mut s371 = String::new(); s371.push_str(", so every 100 of the price takes "); rt::push_str(&mut s371, &v_each_hundred); V::from(s371) };
        rt::iadd(&mut v_said, &z370)?;
    }
    return Ok(rt::add(&v_said, rt::k(K + 227))?);
}
static SIG__time_without_a_goal: rt::Sig = rt::Sig { name: "_time_without_a_goal", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// How long 100 of the price takes at a rate: "five weeks", "eight days", "2.5 months".
///
/// The figure that makes an empty sum useful without inventing a price: it is the rate read the
/// other way round, and a price can then be done in the head in steps of one hundred. The unit
/// follows the count down, so a rate of 300 a month answers in days rather than in "a third of a
/// month", and the count is rounded to the half that a person would say.
pub fn _each_hundred(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rate = a[0].clone();
    let mut v_period = a[1].clone();
    let mut v_count = V::Undef;
    let mut v_many = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    if (!rt::truthy(&v_rate) || rt::le(&v_rate, &V::Int(0))?) {
        return Ok(V::None);
    }
    v_count = rt::div(&V::Float(100.0), &v_rate)?;
    'l372: loop {
        if !(rt::lt(&v_count, &V::Int(1))? && rt::contains(&rt::g(n::G__SMALLER_PERIOD), &v_period)?) { break 'l372; }
        let w373 = rt::index(&rt::g(n::G__SMALLER_PERIOD), &v_period)?;
        let u373 = rt::unpack(&w373, 2)?;
        v_period = u373[0].clone();
        v_many = u373[1].clone();
        let mut y374 = v_count.clone();
        let z374 = v_many.clone();
        y374 = rt::mul(&y374, &z374)?;
        v_count = y374;
    }
    if rt::lt(&v_count, &V::Int(1))? {
        return Ok(V::None);
    }
    'l375: loop {
        if !(rt::ge(&v_count, &V::Int(13))? && rt::contains(rt::k(K + 228), &v_period)?) { break 'l375; }
        let w376 = rt::index(&rt::g(n::G__SMALLER_PERIOD), &v_period)?;
        let u376 = rt::unpack(&w376, 2)?;
        v_period = u376[0].clone();
        v_many = u376[1].clone();
        let mut y377 = v_count.clone();
        let z377 = v_many.clone();
        y377 = rt::div(&y377, &z377)?;
        v_count = y377;
    }
    if (rt::eq_str(&v_period, "hour") && rt::ge(&v_count, &V::Int(12))?) {
        return Ok(V::None);
    }
    if rt::lt(&v_count, &V::Int(3))? {
        v_value = rt::div(&rt::b(B::round, &[rt::mul(&v_count, &V::Int(2))?], &[])?, &V::Int(2))?;
        v_said = self::_number(&[if rt::eq(&v_value, &rt::b(B::int, &[v_value.clone()], &[])?) { rt::b(B::int, &[v_value.clone()], &[])? } else { v_value.clone() }])?;
    } else {
        v_value = rt::b(B::round, &[v_count.clone()], &[])?;
        v_said = self::_number(&[rt::b(B::int, &[v_value.clone()], &[])?])?;
        if rt::ge(&rt::b(B::abs, &[rt::sub(&v_count, &v_value)?], &[])?, &V::Float(0.5))? {
            v_said = { let mut s378 = String::new(); s378.push_str("about "); rt::push_str(&mut s378, &v_said); V::from(s378) };
        }
    }
    v_name = if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &V::Int(1))?], &[])?, &V::Float(0.05))? { v_period.clone() } else { rt::add(&v_period, rt::k(K + 91 /* s */))? };
    return Ok({ let mut s379 = String::new(); rt::push_str(&mut s379, &v_said); s379.push_str(" "); rt::push_str(&mut s379, &v_name); V::from(s379) });
}
static SIG__each_hundred: rt::Sig = rt::Sig { name: "_each_hundred", params: &["rate", "period"], positional: 2, vararg: false, kwarg: false };

/// The biggest figure on a line that says money is being put by.
pub fn _a_saving_goal_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_line = V::Undef;
    let mut v_value = V::Undef;
    v_best = V::None;
    'l381: for x380 in rt::iter(&self::_user_lines(&[v_memory.clone(), V::Int(8)])?)? {
        v_line = x380;
        if (!rt::truthy(&rt::method(&rt::g(n::G_MONEY_GOAL), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SPENDING_CLAUSE), "search", &[v_line.clone()], &[])?)) {
            continue 'l381;
        }
        'l383: for x382 in rt::iter(&self::_sums(&[rt::method(&rt::g(n::G_SAID_A_RATE), "sub", &[rt::k(K + 7 /*   */).clone(), v_line.clone()], &[])?])?)? {
            v_value = x382;
            if (rt::ge(&v_value, &V::Int(50))? && (rt::is_none(&v_best) || rt::gt(&v_value, &v_best)?)) {
                v_best = v_value.clone();
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__a_saving_goal_in_chat: rt::Sig = rt::Sig { name: "_a_saving_goal_in_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The figure the **newest** plan names, if that plan is about money.
///
/// "im trying to save 2000 for a used car" then "actually its 3000" leaves the plan reading
/// "Save 3000 for a used car" (bot/memory/topics.py writes the correction), while the old sum is
/// still on the first line of the chat. Reading the lines alone answered a later ask with 2,000.
///
/// Only the newest plan, because a later plan is a new subject: "i want to run 100 miles" after the
/// car leaves the store holding both, and the goal in hand is the run. A plan with no money word in
/// it is not money at all, so this is also the fence that keeps 100 miles from being read as £100.
pub fn _the_plan_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_newest = V::Undef;
    let mut v_sums = V::Undef;
    v_user = { let o385 = rt::get(&v_memory, rt::k(K + 176 /* user */))?; if rt::truthy(&o385) { o385 } else { V::dict(rt::Dict::default()) } };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(V::None);
    }
    v_plans = V::list({ let mut l386: Vec<V> = Vec::new();
    for x387 in rt::iter(&rt::b(B::list, &[{ let o388 = rt::get(&v_user, rt::k(K + 230 /* plans */))?; if rt::truthy(&o388) { o388 } else { V::list(vec![]) } }], &[])?)? {
    let v_plan = x387;
    if !rt::truthy(&v_plan) { continue; }
    l386.push(v_plan.clone());
    }
l386 });
    v_newest = if rt::truthy(&v_plans) { rt::index(&v_plans, &V::Int(-1))? } else { rt::get(&v_user, rt::k(K + 231 /* plan */))? };
    if (!rt::truthy(&v_newest) || !rt::truthy(&rt::method(&rt::g(n::G_MONEY_GOAL), "search", &[rt::lower(&rt::str(&v_newest))?], &[])?)) {
        return Ok(V::None);
    }
    v_sums = V::list({ let mut l389: Vec<V> = Vec::new();
    for x390 in rt::iter(&self::_sums(&[rt::str(&v_newest)])?)? {
    let v_value = x390;
    if !rt::ge(&v_value, &V::Int(50))? { continue; }
    l389.push(v_value.clone());
    }
l389 });
    return Ok(if rt::truthy(&v_sums) { rt::b(B::max, &[v_sums.clone()], &[])? } else { V::None });
}
static SIG__the_plan_figure: rt::Sig = rt::Sig { name: "_the_plan_figure", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A figure to reach but no rate to reach it at: "im trying to save 2000 for a used car" then
/// "how long will it take".
///
/// _time_without_a_goal is the same sum the other way round: with a rate and no figure, the answer
/// says what the rate comes to in a year and asks for the figure. With a figure and no rate there
/// is nothing to divide either, and the missing half is the one a friend asks for. Nothing said it,
/// so the question was answered from the card for the thing being saved for - "ask how long they've
/// owned it and why they're selling" - which is a question to put to a stranger about the car,
/// not an answer about time.
pub fn _a_goal_without_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_rate = V::Undef;
    let mut v__period = V::Undef;
    let mut v_total = V::Undef;
    let mut v_user = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_TIME_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_parse(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    let w391 = self::_rate_in_chat(&[v_memory.clone()])?;
    let u391 = rt::unpack(&w391, 2)?;
    v_rate = u391[0].clone();
    v__period = u391[1].clone();
    if rt::truthy(&v_rate) {
        return Ok(V::None);
    }
    v_total = self::_the_plan_figure(&[v_memory.clone()])?;
    if rt::is_none(&v_total) {
        v_user = { let o393 = rt::get(&v_memory, rt::k(K + 176 /* user */))?; if rt::truthy(&o393) { o393 } else { V::dict(rt::Dict::default()) } };
        if (rt::isa(&v_user, &[B::dict]) && (rt::truthy(&rt::get(&v_user, rt::k(K + 231 /* plan */))?) || rt::truthy(&rt::get(&v_user, rt::k(K + 230 /* plans */))?))) {
            return Ok(V::None);
        }
        v_total = self::_a_saving_goal_in_chat(&[v_memory.clone()])?;
    }
    if !rt::truthy(&v_total) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::money::ID, "_time_to_save")?;
    return Ok({ let o395 = crate::knowledge::money::_time_to_save(&[v_memory.clone(), { let mut d396 = rt::Dict::default();
rt::dict_put(&mut d396, rt::k(K + 232 /* clean */).clone(), v_clean.clone())?;
rt::dict_put(&mut d396, rt::k(K + 233 /* text */).clone(), v_clean.clone())?;
V::dict(d396) }])?; if rt::truthy(&o395) { o395 } else { { let mut s394 = String::new(); s394.push_str("Getting to "); rt::push_str(&mut s394, &self::_number(&[v_total.clone()])?); s394.push_str(" depends on what you can put by - "); rt::push_str(&mut s394, &rt::g(n::G_ASKED_FOR_RATE)); V::from(s394) } } });
}
static SIG__a_goal_without_a_rate: rt::Sig = rt::Sig { name: "_a_goal_without_a_rate", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the whole line is a swap of the total: "say i need 12000".
pub fn _a_new_total_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_JUST_A_TOTAL), "search", &[rt::strip(&{ let o397 = v_clean.clone(); if rt::truthy(&o397) { o397 } else { rt::k(K + 5 /*  */).clone() } })?], &[])?)));
}
static SIG__a_new_total_only: rt::Sig = rt::Sig { name: "_a_new_total_only", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The total, given on the next line: "say i need 12000".
///
/// _time_without_a_goal asked for one number, and when it arrives the question it stood in for
/// ("how long will that take") is answered now that both numbers are in the chat. A chat that
/// worked a time for its own total ("£20,000 at £200 a month is 100 months, about 8 years and
/// 4 months") is the same case without the asking: "say i need 12000" is that question again
/// about 12,000, and asking for a figure the chat is already holding would be the worse answer.
pub fn _figure_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_period = V::Undef;
    v_turns = { let o398 = rt::get(&v_memory, rt::k(K + 174 /* turns */))?; if rt::truthy(&o398) { o398 } else { V::list(vec![]) } };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_said = { let o399 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 224 /* bot */))?; if rt::truthy(&o399) { o399 } else { rt::k(K + 5 /*  */).clone() } };
    if (!rt::contains(&v_said, &rt::g(n::G_ASKED_FOR_FIGURE))? && !(rt::truthy(&self::_a_new_total_only(&[v_clean.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_WORKED), "search", &[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_said)?], &[])?], &[])?))) {
        return Ok(V::None);
    }
    v_numbers = self::_parse(&[v_clean.clone()])?;
    let w400 = self::_rate_in_chat(&[v_memory.clone()])?;
    let u400 = rt::unpack(&w400, 2)?;
    v_rate = u400[0].clone();
    v_period = u400[1].clone();
    if (!rt::eq(&V::int(rt::len(&v_numbers)?), &V::Int(1)) || !rt::truthy(&v_rate) || rt::lt(&rt::index(&v_numbers, &V::Int(0))?, &rt::mul(&v_rate, &V::Int(2))?)?) {
        return Ok(V::None);
    }
    return Ok(self::_duration_reply(&[v_rate.clone(), v_period.clone(), rt::index(&v_numbers, &V::Int(0))?])?);
}
static SIG__figure_just_given: rt::Sig = rt::Sig { name: "_figure_just_given", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A figure to reach but no date: how much to put by each month.
pub fn _each_month_for_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_bare = V::Undef;
    let mut v_total = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_period = V::Undef;
    let mut v_per_year = V::Undef;
    let mut v_year = V::Undef;
    let mut v_two = V::Undef;
    v_bare = rt::method(&rt::g(n::G_A_BARE_RATE_ASK), "search", &[v_clean.clone()], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH_EACH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_bare)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_parse(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_total = self::_goal_in_chat(&[v_memory.clone(), V::None])?;
    if !rt::truthy(&v_total) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DEADLINE_NAMED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_a_deadline_in_chat(&[v_memory.clone()])?)) {
        v_dated = self::_a_month_for_the_deadline_in_chat(&[v_total.clone(), v_memory.clone()])?;
        if !rt::truthy(&v_dated) {
            return Ok(V::None);
        }
        return Ok(v_dated.clone());
    }
    v_period = self::_asked_period(&[v_clean.clone()])?;
    v_per_year = rt::index(&rt::g(n::G_PERIODS_IN_A_YEAR), &v_period)?;
    let p401_0 = rt::div(&v_total, &v_per_year)?;
    let p401_1 = rt::div(&v_total, &rt::mul(&v_per_year, &V::Int(2))?)?;
    v_year = p401_0;
    v_two = p401_1;
    return Ok({ let mut s402 = String::new(); s402.push_str("Saving "); rt::push_str(&mut s402, &self::_number(&[v_total.clone()])?); s402.push_str(" over a year is about "); rt::push_str(&mut s402, &self::_number(&[rt::b(B::round, &[v_year.clone()], &[])?])?); s402.push_str(" a "); rt::push_str(&mut s402, &v_period); s402.push_str("; over two years, about "); rt::push_str(&mut s402, &self::_number(&[rt::b(B::round, &[v_two.clone()], &[])?])?); s402.push_str(" a "); rt::push_str(&mut s402, &v_period); s402.push_str("."); V::from(s402) });
}
static SIG__each_month_for_a_goal: rt::Sig = rt::Sig { name: "_each_month_for_a_goal", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure in a line that writes 10k, read as 10,000 when the line is about money.
///
/// Only used by the goal arithmetic below, so a race stays a race: "how far is a 10k" has no
/// goal word in it and is never read here.
pub fn _k_as_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_amount = V::Undef;
    v_found = rt::method(&rt::g(n::G_K_THOUSANDS), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_found) || !rt::truthy(&rt::method(&rt::g(n::G_SAVING_CUE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_amount = rt::mul(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(1000))?;
    return Ok(if rt::ge(&v_amount, &V::Int(100))? { v_amount.clone() } else { V::None });
}
static SIG__k_as_money: rt::Sig = rt::Sig { name: "_k_as_money", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The date of Easter Sunday, so "save 3000 by easter" has a date to count back from.
///
/// The Gregorian rule in eight lines rather than a table: Easter is the first Sunday after the
/// first full moon on or after 21 March, and the arithmetic below is the standard way to get
/// that without a calendar lookup.
pub fn _easter_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    let mut v_c = V::Undef;
    let mut v_d = V::Undef;
    let mut v_e = V::Undef;
    let mut v_f = V::Undef;
    let mut v_g = V::Undef;
    let mut v_h = V::Undef;
    let mut v_i = V::Undef;
    let mut v_k = V::Undef;
    let mut v_l = V::Undef;
    let mut v_m = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let p403_0 = rt::rem(&v_year, &V::Int(19))?;
    let p403_1 = rt::floor_div(&v_year, &V::Int(100))?;
    let p403_2 = rt::rem(&v_year, &V::Int(100))?;
    v_a = p403_0;
    v_b = p403_1;
    v_c = p403_2;
    let p404_0 = rt::floor_div(&v_b, &V::Int(4))?;
    let p404_1 = rt::rem(&v_b, &V::Int(4))?;
    v_d = p404_0;
    v_e = p404_1;
    v_f = rt::floor_div(&rt::add(&v_b, &V::Int(8))?, &V::Int(25))?;
    v_g = rt::floor_div(&rt::add(&rt::sub(&v_b, &v_f)?, &V::Int(1))?, &V::Int(3))?;
    v_h = rt::rem(&rt::add(&rt::sub(&rt::sub(&rt::add(&rt::mul(&V::Int(19), &v_a)?, &v_b)?, &v_d)?, &v_g)?, &V::Int(15))?, &V::Int(30))?;
    let p405_0 = rt::floor_div(&v_c, &V::Int(4))?;
    let p405_1 = rt::rem(&v_c, &V::Int(4))?;
    v_i = p405_0;
    v_k = p405_1;
    v_l = rt::rem(&rt::sub(&rt::sub(&rt::add(&rt::add(&V::Int(32), &rt::mul(&V::Int(2), &v_e)?)?, &rt::mul(&V::Int(2), &v_i)?)?, &v_h)?, &v_k)?, &V::Int(7))?;
    v_m = rt::floor_div(&rt::add(&rt::add(&v_a, &rt::mul(&V::Int(11), &v_h)?)?, &rt::mul(&V::Int(22), &v_l)?)?, &V::Int(451))?;
    v_month = rt::floor_div(&rt::add(&rt::sub(&rt::add(&v_h, &v_l)?, &rt::mul(&V::Int(7), &v_m)?)?, &V::Int(114))?, &V::Int(31))?;
    v_day = rt::add(&rt::rem(&rt::add(&rt::sub(&rt::add(&v_h, &v_l)?, &rt::mul(&V::Int(7), &v_m)?)?, &V::Int(114))?, &V::Int(31))?, &V::Int(1))?;
    return Ok(V::tuple(vec![v_month.clone(), v_day.clone()]));
}
static SIG__easter_day: rt::Sig = rt::Sig { name: "_easter_day", params: &["year"], positional: 1, vararg: false, kwarg: false };

/// The day the month ends on: 31 for December, 30 for June, 28 or 29 for February.
pub fn _the_last_day_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_year = V::Undef;
    v_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::lt(&v_month, &rt::getattr(&v_today, "month")?)? { V::Int(1) } else { V::Int(0) })?;
    return Ok(rt::index(&rt::b(B::calendar_monthrange, &[v_year.clone(), v_month.clone()], &[])?, &V::Int(1))?);
}
static SIG__the_last_day_of: rt::Sig = rt::Sig { name: "_the_last_day_of", params: &["month", "today"], positional: 2, vararg: false, kwarg: false };

/// The date a line names for the money already in it: ("christmas", date) or None.
///
/// The months and days left are what a per-month figure is for, so a date that can be read
/// exactly is taken; a movable feast like Easter is left alone rather than guessed at.
pub fn _a_named_deadline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_a_day = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_at_the_end = V::Undef;
    let mut v_year = V::Undef;
    let mut v_step = V::Undef;
    let mut v_when = V::Undef;
    v_today = { let o406 = v_today.clone(); if rt::truthy(&o406) { o406 } else { rt::b(B::datetime_today, &[], &[])? } };
    v_found = rt::method(&rt::g(n::G_DEADLINE_NAMED), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
    v_name = rt::index(&rt::split(&v_said)?, &V::Int(-1))?;
    v_a_day = rt::method(&rt::g(n::G_A_DEADLINE_DAY), "search", &[v_said.clone()], &[])?;
    'l408: for x407 in rt::iter(rt::k(K + 234))? {
        v_phrase = x407;
        if rt::contains(&v_said, &v_phrase)? {
            v_name = v_phrase.clone();
            break 'l408;
        }
    }
    if (rt::truthy(&v_a_day) && rt::contains(&rt::g(n::G_MONTH_NUMBERS), &rt::method(&v_a_day, "group", &[V::Int(2)], &[])?)?) {
        let p409_0 = rt::index(&rt::g(n::G_MONTH_NUMBERS), &rt::method(&v_a_day, "group", &[V::Int(2)], &[])?)?;
        let p409_1 = rt::b(B::int, &[rt::method(&v_a_day, "group", &[V::Int(1)], &[])?], &[])?;
        v_month = p409_0;
        v_day = p409_1;
        v_name = rt::add(rt::k(K + 235 /* the  */), &rt::lower(&rt::method(&v_a_day, "group", &[V::Int(0)], &[])?)?)?;
        if !{ let c410_0 = V::Int(1); let c410_1 = v_day.clone(); rt::le(&c410_0, &c410_1)? && { let c410_2 = V::Int(31); rt::le(&c410_1, &c410_2)? } } {
            return Ok(V::None);
        }
    } else {
        if rt::contains(&rt::g(n::G_MONTH_NUMBERS), &v_name)? {
            v_month = rt::index(&rt::g(n::G_MONTH_NUMBERS), &v_name)?;
            v_at_the_end = V::Bool(rt::contains(&rt::add(&rt::add(&v_said, rt::k(K + 7 /*   */))?, &rt::slice(&v_clean, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &V::Int(12))?], &[])?, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?, rt::k(K + 236 /* end of */))?);
            v_day = if rt::truthy(&v_at_the_end) { self::_the_last_day_of(&[v_month.clone(), v_today.clone()])? } else { V::Int(1) };
            v_name = if rt::truthy(&v_at_the_end) { rt::add(rt::k(K + 237 /* the end of  */), &v_name)? } else { v_name.clone() };
        } else {
            if rt::contains(rt::k(K + 238), &v_name)? {
                let w412 = { let o411 = rt::index(&rt::g(n::G_DEADLINE_DAYS), &rt::method(&v_name, "replace", &[rt::k(K + 240 /* next  */).clone(), rt::k(K + 5 /*  */).clone()], &[])?)?; if rt::truthy(&o411) { o411 } else { rt::k(K + 239).clone() } };
                let u412 = rt::unpack(&w412, 2)?;
                v_month = u412[0].clone();
                v_day = u412[1].clone();
            } else {
                if rt::eq_str(&v_name, "easter") {
                    let w413 = self::_easter_day(&[rt::getattr(&v_today, "year")?])?;
                    let u413 = rt::unpack(&w413, 2)?;
                    v_month = u413[0].clone();
                    v_day = u413[1].clone();
                } else {
                    if (rt::contains(&rt::g(n::G_DEADLINE_DAYS), &v_name)? && rt::truthy(&rt::index(&rt::g(n::G_DEADLINE_DAYS), &v_name)?)) {
                        let w414 = rt::index(&rt::g(n::G_DEADLINE_DAYS), &v_name)?;
                        let u414 = rt::unpack(&w414, 2)?;
                        v_month = u414[0].clone();
                        v_day = u414[1].clone();
                    } else {
                        if rt::eq_str(&v_name, "next month") {
                            let p415_0 = rt::add(&rt::getattr(&v_today, "year")?, &V::Bool(rt::eq(&rt::getattr(&v_today, "month")?, &V::Int(12))))?;
                            let p415_1 = rt::add(&rt::rem(&rt::getattr(&v_today, "month")?, &V::Int(12))?, &V::Int(1))?;
                            v_year = p415_0;
                            v_month = p415_1;
                            return Ok(V::tuple(vec![v_name.clone(), rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), V::Int(1)], &[])?]));
                        } else {
                            if rt::eq_str(&v_name, "next week") {
                                return Ok(V::tuple(vec![v_name.clone(), rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(7))])?)?]));
                            } else {
                                if rt::contains(rt::k(K + 244), &v_name)? {
                                    return Ok(V::tuple(vec![v_name.clone(), rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, rt::getattr(&v_today, "month")?, self::_the_last_day_of(&[rt::getattr(&v_today, "month")?, v_today.clone()])?], &[])?]));
                                } else {
                                    if rt::contains(rt::k(K + 245), &v_name)? {
                                        return Ok(V::tuple(vec![v_name.clone(), rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::sub(&V::Int(7), &rt::method(&v_today, "weekday", &[], &[])?)?)])?)?]));
                                    } else {
                                        if rt::contains(rt::k(K + 246), &v_name)? {
                                            v_step = if rt::contains(&v_name, rt::k(K + 247 /* next */))? { V::Int(1) } else { V::Int(0) };
                                            v_month = rt::add(&rt::getattr(&v_today, "month")?, &v_step)?;
                                            let p416_0 = rt::add(&rt::getattr(&v_today, "year")?, &rt::floor_div(&rt::sub(&v_month, &V::Int(1))?, &V::Int(12))?)?;
                                            let p416_1 = rt::add(&rt::rem(&rt::sub(&v_month, &V::Int(1))?, &V::Int(12))?, &V::Int(1))?;
                                            v_year = p416_0;
                                            v_month = p416_1;
                                            return Ok(V::tuple(vec![v_name.clone(), rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), rt::index(&rt::b(B::calendar_monthrange, &[v_year.clone(), v_month.clone()], &[])?, &V::Int(1))?], &[])?]));
                                        } else {
                                            if rt::contains(rt::k(K + 248), &v_name)? {
                                                return Ok(V::tuple(vec![v_name.clone(), rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &if rt::contains(&v_name, rt::k(K + 247 /* next */))? { V::Int(1) } else { V::Int(0) })?, V::Int(12), V::Int(31)], &[])?]));
                                            } else {
                                                if rt::contains(rt::k(K + 249), &v_name)? {
                                                    return Ok(V::tuple(vec![v_name.clone(), rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::add(&rt::sub(&V::Int(7), &rt::method(&v_today, "weekday", &[], &[])?)?, &if rt::contains(&v_name, rt::k(K + 247 /* next */))? { V::Int(7) } else { V::Int(0) })?)])?)?]));
                                                } else {
                                                    return Ok(V::None);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let r417: Result<(), rt::Exc> = 't417: {
        v_when = rt::tr!('t417, rt::b(B::datetime_date, &[rt::tr!('t417, rt::getattr(&v_today, "year")), v_month.clone(), v_day.clone()], &[]));
        if rt::tr!('t417, rt::le(&v_when, &v_today)) {
            v_when = rt::tr!('t417, rt::b(B::datetime_date, &[rt::tr!('t417, rt::add(&rt::tr!('t417, rt::getattr(&v_today, "year")), &V::Int(1))), v_month.clone(), v_day.clone()], &[]));
        }
        Ok(())
    };
    if let Err(e417) = r417 {
        if e417.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e417);
        }
    }
    return Ok(V::tuple(vec![v_name.clone(), v_when.clone()]));
}
static SIG__a_named_deadline: rt::Sig = rt::Sig { name: "_a_named_deadline", params: &["clean", "today"], positional: 2, vararg: false, kwarg: false };

/// A goal and a named date: what has to go by each month, and each week when it is close.
pub fn _save_by_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_today = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_name = V::Undef;
    let mut v_when = V::Undef;
    let mut v_total = V::Undef;
    let mut v_numbers = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_dated = self::_a_named_deadline(&[v_clean.clone(), v_today.clone()])?;
    if !rt::truthy(&v_dated) {
        return Ok(V::None);
    }
    let w418 = v_dated.clone();
    let u418 = rt::unpack(&w418, 2)?;
    v_name = u418[0].clone();
    v_when = u418[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_PAST_REPORT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_total = self::_k_as_money(&[v_clean.clone()])?;
    if !rt::truthy(&v_total) {
        v_numbers = V::list({ let mut l419: Vec<V> = Vec::new();
        for x420 in rt::iter(&self::_parse(&[v_clean.clone()])?)? {
        let v_number = x420;
        if !rt::ge(&v_number, &V::Int(50))? { continue; }
        l419.push(v_number.clone());
        }
l419 });
        v_total = if rt::eq(&V::int(rt::len(&v_numbers)?), &V::Int(1)) { rt::index(&v_numbers, &V::Int(0))? } else { V::None };
    }
    if !rt::truthy(&v_total) {
        if (!rt::truthy(&rt::method(&rt::g(n::G_SAVE_VERB), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_DATE_FOR_THE_THING), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        v_total = self::_goal_in_chat(&[v_memory.clone(), V::None])?;
    }
    if !rt::truthy(&v_total) {
        return Ok(V::None);
    }
    return Ok(self::_a_total_by_a_date(&[v_total.clone(), v_name.clone(), v_when.clone(), v_today.clone()])?);
}
static SIG__save_by_a_date: rt::Sig = rt::Sig { name: "_save_by_a_date", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A total and a date: the figure that comes out of each pay packet, or None.
pub fn _a_total_by_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_total = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_when = a[2].clone();
    let mut v_today = a[3].clone();
    let mut v_days = V::Undef;
    let mut v_months = V::Undef;
    let mut v_said = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_a_week = V::Undef;
    v_today = { let o421 = v_today.clone(); if rt::truthy(&o421) { o421 } else { rt::b(B::datetime_today, &[], &[])? } };
    v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
    if rt::lt(&v_days, &V::Int(1))? {
        return Ok(V::None);
    }
    v_months = rt::div(&v_days, &V::Float(30.44))?;
    if rt::lt(&v_months, &V::Float(1.2))? {
        v_said = { let mut s422 = String::new(); s422.push_str("£"); rt::push_str(&mut s422, &self::_number(&[v_total.clone()])?); s422.push_str(" by "); rt::push_str(&mut s422, &v_name); s422.push_str(" is "); rt::push_str(&mut s422, &v_days); s422.push_str(" days away, so it is one pay packet: put the £"); rt::push_str(&mut s422, &self::_number(&[rt::b(B::round, &[v_total.clone()], &[])?])?); s422.push_str(" aside on payday before anything else"); V::from(s422) };
    } else {
        v_said = { let mut s423 = String::new(); s423.push_str("£"); rt::push_str(&mut s423, &self::_number(&[v_total.clone()])?); s423.push_str(" by "); rt::push_str(&mut s423, &v_name); s423.push_str(" is "); rt::push_str(&mut s423, &v_days); s423.push_str(" days away, so about £"); rt::push_str(&mut s423, &self::_number(&[rt::b(B::round, &[rt::div(&v_total, &v_months)?], &[])?])?); s423.push_str(" a month"); V::from(s423) };
        if rt::le(&v_days, &V::Int(120))? {
            v_weeks = rt::neg(&rt::floor_div(&rt::neg(&v_days)?, &V::Int(7))?)?;
            v_a_week = rt::neg(&rt::floor_div(&rt::neg(&rt::b(B::int, &[rt::b(B::round, &[v_total.clone()], &[])?], &[])?)?, &v_weeks)?)?;
            let z424 = { let mut s425 = String::new(); s425.push_str(" - about £"); rt::push_str(&mut s425, &self::_number(&[v_a_week.clone()])?); s425.push_str(" a week over the "); rt::push_str(&mut s425, &v_weeks); s425.push_str(" weeks left, which is the number that actually comes out of a pay packet"); V::from(s425) };
            rt::iadd(&mut v_said, &z424)?;
        }
    }
    return Ok(rt::add(&v_said, rt::k(K + 250))?);
}
static SIG__a_total_by_a_date: rt::Sig = rt::Sig { name: "_a_total_by_a_date", params: &["total", "name", "when", "today"], positional: 4, vararg: false, kwarg: false };

/// The figure to the date the chat named: "how much a month" after a goal with a deadline.
///
/// "im saving for a car" / "i need about 4000" / "i want it by next summer" / "how much a
/// month" is one sum, and every number of it is already in the chat. The date is worked out the
/// same way as when the person says it on the same line, so the two routes cannot disagree.
pub fn _a_month_for_the_deadline_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_total = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_today = V::Undef;
    let mut v_line = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_name = V::Undef;
    let mut v_when = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    'l427: for x426 in rt::iter(&rt::b(B::reversed, &[self::_user_lines(&[v_memory.clone(), V::Int(8)])?], &[])?)? {
        v_line = x426;
        v_dated = self::_a_named_deadline(&[v_line.clone(), v_today.clone()])?;
        if !rt::truthy(&v_dated) {
            continue 'l427;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PAST_REPORT), "search", &[v_line.clone()], &[])?) {
            return Ok(V::None);
        }
        let w428 = v_dated.clone();
        let u428 = rt::unpack(&w428, 2)?;
        v_name = u428[0].clone();
        v_when = u428[1].clone();
        return Ok(self::_a_total_by_a_date(&[v_total.clone(), v_name.clone(), v_when.clone(), v_today.clone()])?);
    }
    return Ok(V::None);
}
static SIG__a_month_for_the_deadline_in_chat: rt::Sig = rt::Sig { name: "_a_month_for_the_deadline_in_chat", params: &["total", "memory"], positional: 2, vararg: false, kwarg: false };

/// A date on its own for a figure already in the chat: "i want it in a year".
///
/// When both the goal and the time to reach it are known, the one number left is what it
/// takes each month: 5,000 in a year is 417 a month. Without this the follow-up after "im
/// saving for a car hoping to spend about 5000" was answered as small talk, and the person
/// still had to do the division themselves. The line has to carry the date and nothing else:
/// a line with its own figure or rate is a different sum, and the forms above answer it.
pub fn _deadline_for_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_count = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_short_hand = V::Undef;
    let mut v_total = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_months = V::Undef;
    let mut v_per = V::Undef;
    let mut v_when = V::Undef;
    v_said = rt::method(&rt::g(n::G_HORIZON_SAID), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_TIME_ELSEWHERE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEADLINE_NAMED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(if !rt::truthy(&rt::method(&rt::g(n::G_DEADLINE_NAMED), "search", &[v_clean.clone()], &[])?) { V::None } else { self::_save_by_a_date(&[v_clean.clone(), v_memory.clone()])? });
    }
    v_raw = rt::method(&v_said, "group", &[rt::k(K + 251 /* count */).clone()], &[])?;
    v_count = if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::float, &[v_raw.clone()], &[])? } else { rt::get(&rt::g(n::G_HORIZON_COUNTS), &rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_raw)?], &[])?)? };
    if (!rt::truthy(&v_count) || rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::add(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?, rt::k(K + 7 /*   */))?, &rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    v_numbers = self::_parse(&[v_rest.clone()])?;
    v_short_hand = self::_k_as_money(&[v_clean.clone()])?;
    if rt::truthy(&v_short_hand) {
        v_numbers = V::list(vec![v_short_hand.clone()]);
    }
    if rt::truthy(&v_numbers) {
        if (!rt::eq(&V::int(rt::len(&v_numbers)?), &V::Int(1)) || !rt::truthy(&rt::method(&rt::g(n::G_GOAL), "search", &[v_rest.clone()], &[])?) || rt::lt(&rt::index(&v_numbers, &V::Int(0))?, &V::Int(50))?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PAST_REPORT), "search", &[v_rest.clone()], &[])?) {
            return Ok(V::None);
        }
        v_total = rt::index(&v_numbers, &V::Int(0))?;
    } else {
        v_total = self::_goal_in_chat(&[v_memory.clone(), V::None])?;
    }
    if !rt::truthy(&v_total) {
        return Ok(V::None);
    }
    v_unit = rt::method(&rt::method(&v_said, "group", &[rt::k(K + 206 /* unit */).clone()], &[])?, "rstrip", &[rt::k(K + 91 /* s */).clone()], &[])?;
    v_months = rt::mul(&v_count, &rt::index(&rt::g(n::G_PERIODS), &v_unit)?)?;
    if (rt::lt(&v_months, &V::Int(1))? || rt::gt(&v_months, &V::Int(600))?) {
        return Ok(V::None);
    }
    v_per = rt::div(&v_total, &v_months)?;
    if rt::lt(&v_per, &V::Int(1))? {
        return Ok(V::None);
    }
    v_when = if rt::eq(&v_count, &V::Int(1)) { rt::add(rt::k(K + 252 /* a  */), &v_unit)? } else { { let mut s429 = String::new(); rt::push_str(&mut s429, &self::_number(&[v_count.clone()])?); s429.push_str(" "); rt::push_str(&mut s429, &v_unit); s429.push_str("s"); V::from(s429) } };
    return Ok({ let mut s430 = String::new(); rt::push_str(&mut s430, &self::_number(&[v_total.clone()])?); s430.push_str(" in "); rt::push_str(&mut s430, &v_when); s430.push_str(" is "); rt::push_str(&mut s430, &self::_number(&[rt::b(B::round, &[v_per.clone()], &[])?])?); s430.push_str(" a month. Set the transfer for the day after payday so the money goes before you can spend it."); V::from(s430) });
}
static SIG__deadline_for_a_goal: rt::Sig = rt::Sig { name: "_deadline_for_a_goal", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The period the line asks about, month when it names none.
pub fn _asked_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_asked = V::Undef;
    v_asked = rt::method(&rt::g(n::G_EACH_PERIOD), "search", &[{ let o431 = v_clean.clone(); if rt::truthy(&o431) { o431 } else { rt::k(K + 5 /*  */).clone() } }], &[])?;
    return Ok(if rt::truthy(&v_asked) { rt::method(&v_asked, "group", &[V::Int(1)], &[])? } else { rt::k(K + 220 /* month */).clone() });
}
static SIG__asked_period: rt::Sig = rt::Sig { name: "_asked_period", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat named a deadline ("by december") that a per-month figure would ignore.
pub fn _a_deadline_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 174 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r432 = false;
    'g432: for x433 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x433;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    if rt::truthy(&rt::method(&rt::g(n::G_DEADLINE_NAMED), "search", &[{ let o434 = rt::get(&v_turn, rt::k(K + 176 /* user */))?; if rt::truthy(&o434) { o434 } else { rt::k(K + 5 /*  */).clone() } }], &[])?) { r432 = true; break 'g432; }
    }
r432 }));
}
static SIG__a_deadline_in_chat: rt::Sig = rt::Sig { name: "_a_deadline_in_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A monthly or weekly amount from "save 480 pounds in 6 months".
pub fn _saving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_amount = V::Undef;
    let mut v_when = V::Undef;
    let mut v_total = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_per = V::Undef;
    if !{ let mut r435 = false;
    'g435: for x436 in rt::iter(rt::k(K + 253))? {
    let v_word = x436;
    if rt::contains(&v_clean, &v_word)? { r435 = true; break 'g435; }
    }
r435 } {
        return Ok(V::None);
    }
    v_amount = rt::b(B::re_search, &[rt::k(K + 254 /* (?:save|saving|saved)\\s+(?:up\\s+)?[£$€]?\\s*([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
    v_when = rt::b(B::re_search, &[rt::k(K + 255 /* (?:in|over|within)\\s+(\\d+)\\s*(month|week|year)s? */).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_amount) || !rt::truthy(&v_when)) {
        return Ok(V::None);
    }
    v_total = rt::b(B::float, &[rt::method(&rt::method(&v_amount, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
    v_count = rt::b(B::int, &[rt::method(&v_when, "group", &[V::Int(1)], &[])?], &[])?;
    v_unit = rt::method(&v_when, "group", &[V::Int(2)], &[])?;
    if rt::eq_str(&v_unit, "year") {
        let p437_0 = rt::mul(&v_count, &V::Int(12))?;
        let p437_1 = rt::k(K + 220 /* month */).clone();
        v_count = p437_0;
        v_unit = p437_1;
    }
    if rt::lt(&v_count, &V::Int(1))? {
        return Ok(V::None);
    }
    v_per = rt::div(&v_total, &v_count)?;
    return Ok({ let mut s438 = String::new(); s438.push_str("Saving "); rt::push_str(&mut s438, &self::_number(&[v_total.clone()])?); s438.push_str(" over "); rt::push_str(&mut s438, &v_count); s438.push_str(" "); rt::push_str(&mut s438, &v_unit); s438.push_str("s is "); rt::push_str(&mut s438, &self::_number(&[v_per.clone()])?); s438.push_str(" a "); rt::push_str(&mut s438, &v_unit); s438.push_str("."); V::from(s438) });
}
static SIG__saving: rt::Sig = rt::Sig { name: "_saving", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _average(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_mean = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 256 /* average(?: of)?\\s+(.+) */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_numbers = self::_parse(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
    if (rt::lt(&V::int(rt::len(&v_numbers)?), &V::Int(2))? || { let mut r439 = false;
    'g439: for x440 in rt::iter(rt::k(K + 257))? {
    let v_word = x440;
    if rt::contains(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, &v_word)? { r439 = true; break 'g439; }
    }
r439 }) {
        return Ok(V::None);
    }
    v_mean = rt::div(&rt::b(B::sum, &[v_numbers.clone()], &[])?, &V::int(rt::len(&v_numbers)?))?;
    return Ok({ let mut s441 = String::new(); s441.push_str("The average is "); rt::push_str(&mut s441, &self::_number(&[v_mean.clone()])?); s441.push_str("."); V::from(s441) });
}
static SIG__average: rt::Sig = rt::Sig { name: "_average", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The side lengths named in a line as (value, unit, unit_from_the_line), or None.
///
/// "a 4m by 3m room" gives 4m and 3m; "12ft x 10ft" gives 12ft and 10ft; "a 4 by 3"
/// gives two bare numbers and no unit at all, which is still a rectangle somebody drew.
pub fn _sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sizes = V::Undef;
    let mut v_value_at = V::Undef;
    let mut v_unit_at = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_named = V::Undef;
    v_found = rt::method(&rt::g(n::G__SIDE_BY_SIDE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_sizes = V::list(vec![]);
    'l443: for x442 in rt::iter(rt::k(K + 258))? {
        let w444 = x442;
        let u444 = rt::unpack(&w444, 2)?;
        v_value_at = u444[0].clone();
        v_unit_at = u444[1].clone();
        v_raw = rt::method(&v_found, "group", &[v_value_at.clone()], &[])?;
        if rt::is_none(&v_raw) {
            continue 'l443;
        }
        v_unit = rt::method(&rt::g(n::G__LENGTH_UNIT), "get", &[{ let o445 = rt::method(&v_found, "group", &[v_unit_at.clone()], &[])?; if rt::truthy(&o445) { o445 } else { rt::k(K + 5 /*  */).clone() } }, V::None], &[])?;
        let _ = rt::method(&v_sizes, "append", &[V::tuple(vec![rt::b(B::float, &[v_raw.clone()], &[])?, v_unit.clone()])], &[])?;
    }
    if rt::lt(&V::int(rt::len(&v_sizes)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_named = 'n446: {     for x447 in rt::iter(&v_sizes)? {
    let u448 = rt::unpack(&x447, 2)?;
    let v__ = u448[0].clone();
    let v_unit = u448[1].clone();
    if !rt::truthy(&v_unit) { continue; }
    break 'n446 v_unit.clone();
    }
V::None };
    if rt::is_none(&v_named) {
        return Ok(V::tuple(vec![v_sizes.clone(), V::None]));
    }
    return Ok(V::tuple(vec![V::list({ let mut l449: Vec<V> = Vec::new();
    for x450 in rt::iter(&v_sizes)? {
    let u451 = rt::unpack(&x450, 2)?;
    let v_value = u451[0].clone();
    let v_unit = u451[1].clone();
    l449.push(V::tuple(vec![v_value.clone(), { let o452 = v_unit.clone(); if rt::truthy(&o452) { o452 } else { v_named.clone() } }]));
    }
l449 }), v_named.clone()]));
}
static SIG__sides: rt::Sig = rt::Sig { name: "_sides", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The word for the thing whose size was asked, or "floor" when the line names none.
pub fn _surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_label = V::Undef;
    'l454: for x453 in rt::iter(&rt::g(n::G__SURFACES))? {
        let w455 = x453;
        let u455 = rt::unpack(&w455, 2)?;
        v_word = u455[0].clone();
        v_label = u455[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s456 = String::new(); s456.push_str("\\b"); rt::push_str(&mut s456, &v_word); s456.push_str("\\b"); V::from(s456) }, v_clean.clone()], &[])?) {
            return Ok(v_label.clone());
        }
    }
    return Ok(rt::k(K + 259 /* floor */).clone());
}
static SIG__surface: rt::Sig = rt::Sig { name: "_surface", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _square_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_word = V::Undef;
    v_word = rt::method(&rt::g(n::G__SQUARE_WORD), "get", &[v_unit.clone(), rt::k(K + 260 /* square units */).clone()], &[])?;
    return Ok({ let mut s457 = String::new(); rt::push_str(&mut s457, &self::_number(&[rt::b(B::round, &[v_value.clone(), V::Int(2)], &[])?])?); s457.push_str(" "); rt::push_str(&mut s457, &v_word); V::from(s457) });
}
static SIG__square_text: rt::Sig = rt::Sig { name: "_square_text", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// "a 4m by 3m room": the two sides of a surface, multiplied.
pub fn _floor_area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sizes = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_area = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_sides = V::Undef;
    let mut v_target = V::Undef;
    let mut v_wanted = V::Undef;
    if !{ let mut r458 = false;
    'g458: for x459 in rt::iter(&rt::g(n::G__AREA_ASK))? {
    let v_phrase = x459;
    if rt::contains(&v_clean, &v_phrase)? { r458 = true; break 'g458; }
    }
r458 } {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BUYING), "search", &[v_clean.clone()], &[])?) && { let mut r460 = false;
    'g460: for x461 in rt::iter(&rt::g(n::G__BOUGHT_BY_THE_BAG))? {
    let v_word = x461;
    if rt::contains(&v_clean, &v_word)? { r460 = true; break 'g460; }
    }
r460 }) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COUNTED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SHAPE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = self::_sides(&[v_clean.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w462 = v_found.clone();
    let u462 = rt::unpack(&w462, 2)?;
    v_sizes = u462[0].clone();
    v_unit = u462[1].clone();
    v_area = rt::mul(&rt::index(&rt::index(&v_sizes, &V::Int(0))?, &V::Int(0))?, &rt::index(&rt::index(&v_sizes, &V::Int(1))?, &V::Int(0))?)?;
    v_thing = self::_surface(&[v_clean.clone()])?;
    if rt::is_none(&v_unit) {
        return Ok({ let mut s463 = String::new(); s463.push_str("A "); rt::push_str(&mut s463, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(0))?, &V::Int(0))?])?); s463.push_str(" by "); rt::push_str(&mut s463, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(1))?, &V::Int(0))?])?); s463.push_str(" "); rt::push_str(&mut s463, &v_thing); s463.push_str(" is "); rt::push_str(&mut s463, &self::_number(&[rt::b(B::round, &[v_area.clone(), V::Int(2)], &[])?])?); s463.push_str(" square metres if those are metres, "); rt::push_str(&mut s463, &self::_number(&[rt::b(B::round, &[v_area.clone(), V::Int(2)], &[])?])?); s463.push_str(" square feet if they are feet."); V::from(s463) });
    }
    v_sides = rt::join(rt::k(K + 261 /*  by  */), { let mut l464: Vec<V> = Vec::new();
    for x465 in rt::iter(&rt::slice(&v_sizes, &V::None, &V::Int(2), &V::None)?)? {
    let u466 = rt::unpack(&x465, 2)?;
    let v_value = u466[0].clone();
    let v__ = u466[1].clone();
    l464.push({ let mut s467 = String::new(); rt::push_str(&mut s467, &self::_number(&[v_value.clone()])?); rt::push_str(&mut s467, &v_unit); V::from(s467) });
    }
l464 })?;
    v_target = 'n468: {     for x469 in rt::iter(&rt::g(n::G__AREA_TARGET))? {
    let u470 = rt::unpack(&x469, 2)?;
    let v_word = u470[0].clone();
    let v_to = u470[1].clone();
    if !rt::contains(&v_clean, &v_word)? { continue; }
    break 'n468 v_to.clone();
    }
v_unit.clone() };
    if (!rt::eq(&v_target, &v_unit) && rt::contains(&rt::g(n::G__METRES_SQUARED), &v_target)? && rt::contains(&rt::g(n::G__METRES_SQUARED), &v_unit)?) {
        v_wanted = rt::b(B::round, &[rt::div(&rt::mul(&v_area, &rt::index(&rt::g(n::G__METRES_SQUARED), &v_unit)?)?, &rt::index(&rt::g(n::G__METRES_SQUARED), &v_target)?)?, V::Int(2)], &[])?;
        return Ok({ let mut s471 = String::new(); s471.push_str("A "); rt::push_str(&mut s471, &v_sides); s471.push_str(" "); rt::push_str(&mut s471, &v_thing); s471.push_str(" is "); rt::push_str(&mut s471, &self::_square_text(&[v_wanted.clone(), v_target.clone()])?); s471.push_str(", which is "); rt::push_str(&mut s471, &self::_square_text(&[v_area.clone(), v_unit.clone()])?); s471.push_str(". That is the two sides multiplied: "); rt::push_str(&mut s471, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(0))?, &V::Int(0))?])?); s471.push_str(" x "); rt::push_str(&mut s471, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(1))?, &V::Int(0))?])?); s471.push_str("."); V::from(s471) });
    }
    return Ok({ let mut s472 = String::new(); s472.push_str("A "); rt::push_str(&mut s472, &v_sides); s472.push_str(" "); rt::push_str(&mut s472, &v_thing); s472.push_str(" is "); rt::push_str(&mut s472, &self::_square_text(&[v_area.clone(), v_unit.clone()])?); s472.push_str(". That is the two sides multiplied: "); rt::push_str(&mut s472, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(0))?, &V::Int(0))?])?); s472.push_str(" x "); rt::push_str(&mut s472, &self::_number(&[rt::index(&rt::index(&v_sizes, &V::Int(1))?, &V::Int(0))?])?); s472.push_str("."); V::from(s472) });
}
static SIG__floor_area: rt::Sig = rt::Sig { name: "_floor_area", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "the skirting for a 4m by 3m room": the two sides added, then doubled.
pub fn _perimeter_of_a_room(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sizes = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_length = V::Undef;
    let mut v_width = V::Undef;
    let mut v_around = V::Undef;
    let mut v_thing = V::Undef;
    if !{ let mut r473 = false;
    'g473: for x474 in rt::iter(&rt::g(n::G__PERIMETER_ASK))? {
    let v_phrase = x474;
    if rt::contains(&v_clean, &v_phrase)? { r473 = true; break 'g473; }
    }
r473 } {
        return Ok(V::None);
    }
    v_found = self::_sides(&[v_clean.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w475 = v_found.clone();
    let u475 = rt::unpack(&w475, 2)?;
    v_sizes = u475[0].clone();
    v_unit = u475[1].clone();
    let p476_0 = rt::index(&rt::index(&v_sizes, &V::Int(0))?, &V::Int(0))?;
    let p476_1 = rt::index(&rt::index(&v_sizes, &V::Int(1))?, &V::Int(0))?;
    v_length = p476_0;
    v_width = p476_1;
    if rt::truthy(&rt::method(&rt::g(n::G__SHAPE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 262 /* \\b(?:how many|how much)\\s+(?:\\w+\\s+){0,2}skirting\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_around = rt::mul(&V::Int(2), &rt::add(&v_length, &v_width)?)?;
    v_thing = self::_surface(&[v_clean.clone()])?;
    if rt::is_none(&v_unit) {
        return Ok({ let mut s477 = String::new(); s477.push_str("A "); rt::push_str(&mut s477, &self::_number(&[v_length.clone()])?); s477.push_str(" by "); rt::push_str(&mut s477, &self::_number(&[v_width.clone()])?); s477.push_str(" "); rt::push_str(&mut s477, &v_thing); s477.push_str(" has a perimeter of "); rt::push_str(&mut s477, &self::_number(&[rt::b(B::round, &[v_around.clone(), V::Int(2)], &[])?])?); s477.push_str(" metres if those are metres: twice ("); rt::push_str(&mut s477, &self::_number(&[v_length.clone()])?); s477.push_str(" + "); rt::push_str(&mut s477, &self::_number(&[v_width.clone()])?); s477.push_str(")."); V::from(s477) });
    }
    return Ok({ let mut s478 = String::new(); s478.push_str("A "); rt::push_str(&mut s478, &self::_number(&[v_length.clone()])?); rt::push_str(&mut s478, &v_unit); s478.push_str(" by "); rt::push_str(&mut s478, &self::_number(&[v_width.clone()])?); rt::push_str(&mut s478, &v_unit); s478.push_str(" "); rt::push_str(&mut s478, &v_thing); s478.push_str(" has a perimeter of "); rt::push_str(&mut s478, &self::_number(&[rt::b(B::round, &[v_around.clone(), V::Int(2)], &[])?])?); rt::push_str(&mut s478, &v_unit); s478.push_str(": twice ("); rt::push_str(&mut s478, &self::_number(&[v_length.clone()])?); s478.push_str(" + "); rt::push_str(&mut s478, &self::_number(&[v_width.clone()])?); s478.push_str("). That is how much skirting, edging or border it takes."); V::from(s478) });
}
static SIG__perimeter_of_a_room: rt::Sig = rt::Sig { name: "_perimeter_of_a_room", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_sized = V::Undef;
    let mut v_radius = V::Undef;
    let mut v_r = V::Undef;
    let mut v_diameter = V::Undef;
    let mut v_numbers = V::Undef;
    v_sized = self::_floor_area(&[v_clean.clone()])?;
    if rt::truthy(&v_sized) {
        return Ok(v_sized.clone());
    }
    if !{ let mut r479 = false;
    'g479: for x480 in rt::iter(rt::k(K + 263))? {
    let v_phrase = x480;
    if rt::contains(&v_clean, &v_phrase)? { r479 = true; break 'g479; }
    }
r479 } {
        return Ok(V::None);
    }
    if rt::contains(&v_clean, rt::k(K + 264 /* circle */))? {
        v_radius = rt::b(B::re_search, &[rt::k(K + 265 /* radius(?: of| is)?\\s*([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_radius) {
            v_r = rt::b(B::float, &[rt::method(&rt::method(&v_radius, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?;
            return Ok({ let mut s481 = String::new(); s481.push_str("A circle with radius "); rt::push_str(&mut s481, &self::_number(&[v_r.clone()])?); s481.push_str(" has an area of "); rt::push_str(&mut s481, &self::_number(&[rt::mul(&rt::mul(&V::Float(3.14159265), &v_r)?, &v_r)?])?); s481.push_str("."); V::from(s481) });
        }
        v_diameter = rt::b(B::re_search, &[rt::k(K + 266 /* diameter(?: of| is)?\\s*([\\d,.]+) */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_diameter) {
            v_r = rt::div(&rt::b(B::float, &[rt::method(&rt::method(&v_diameter, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[])?], &[])?, &V::Int(2))?;
            return Ok({ let mut s482 = String::new(); s482.push_str("A circle with diameter "); rt::push_str(&mut s482, &self::_number(&[rt::mul(&v_r, &V::Int(2))?])?); s482.push_str(" has an area of "); rt::push_str(&mut s482, &self::_number(&[rt::mul(&rt::mul(&V::Float(3.14159265), &v_r)?, &v_r)?])?); s482.push_str("."); V::from(s482) });
        }
        return Ok(rt::k(K + 267).clone());
    }
    if rt::contains(&v_clean, rt::k(K + 268 /* triangle */))? {
        v_numbers = self::_parse(&[v_clean.clone()])?;
        if rt::ge(&V::int(rt::len(&v_numbers)?), &V::Int(2))? {
            return Ok({ let mut s483 = String::new(); s483.push_str("That triangle's area is "); rt::push_str(&mut s483, &self::_number(&[rt::div(&rt::mul(&rt::index(&v_numbers, &V::Int(0))?, &rt::index(&v_numbers, &V::Int(1))?)?, &V::Int(2))?])?); s483.push_str("."); V::from(s483) });
        }
        return Ok(rt::k(K + 269 /* The area of a triangle is ½ × base × height. */).clone());
    }
    if (rt::contains(&v_clean, rt::k(K + 270 /* rectangle */))? || rt::contains(&v_clean, rt::k(K + 271 /* square */))?) {
        v_numbers = self::_parse(&[v_clean.clone()])?;
        if rt::ge(&V::int(rt::len(&v_numbers)?), &V::Int(2))? {
            return Ok({ let mut s484 = String::new(); s484.push_str("That rectangle's area is "); rt::push_str(&mut s484, &self::_number(&[rt::mul(&rt::index(&v_numbers, &V::Int(0))?, &rt::index(&v_numbers, &V::Int(1))?)?])?); s484.push_str("."); V::from(s484) });
        }
        return Ok(rt::k(K + 272 /* The area of a rectangle is length × width. */).clone());
    }
    return Ok(V::None);
}
static SIG__area: rt::Sig = rt::Sig { name: "_area", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The year a month question names, if it names one ("this year" is the current one).
pub fn _month_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_found = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 273 /* \\bnext year\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 274 /* \\b(?:this year|this time)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::getattr(&v_today, "year")?);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 275 /* \\b(?:in |of )?((?:19|20)\\d\\d)\\b */).clone(), v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?);
    }
    return Ok(V::None);
}
static SIG__month_year: rt::Sig = rt::Sig { name: "_month_year", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether February has 29 days in that year (the rule, not a table).
pub fn _leap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    return Ok({ let o485 = V::Bool(rt::eq(&rt::rem(&v_year, &V::Int(4))?, &V::Int(0))); if !rt::truthy(&o485) { o485 } else { V::Bool((!rt::eq(&rt::rem(&v_year, &V::Int(100))?, &V::Int(0)) || rt::eq(&rt::rem(&v_year, &V::Int(400))?, &V::Int(0)))) } });
}
static SIG__leap: rt::Sig = rt::Sig { name: "_leap", params: &["year"], positional: 1, vararg: false, kwarg: false };

/// How long one month is, when that is the whole question.
///
/// The month has to be the thing asked about: "how many days in February" and "how
/// many days does August have" are questions about a month, while "how many days
/// should I take off in August" is a question about leave that happens to name a
/// month, and "August has 31 days" would be a wrong answer to it.
pub fn _days_in_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_month = V::Undef;
    let mut v_days = V::Undef;
    let mut v_year = V::Undef;
    let mut v_longer = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    'l487: for x486 in rt::iter(&rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?)? {
        let w488 = x486;
        let u488 = rt::unpack(&w488, 2)?;
        v_month = u488[0].clone();
        v_days = u488[1].clone();
        if rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&{ let mut s489 = String::new(); s489.push_str("(?:how many days (?:are there )?in (?:the month of )?"); rt::push_str(&mut s489, &v_month); s489.push_str("|how many days (?:does|do) "); rt::push_str(&mut s489, &v_month); s489.push_str(" have|how many days (?:do i have|have i got|are left) in "); rt::push_str(&mut s489, &v_month); s489.push_str("|"); rt::push_str(&mut s489, &v_month); s489.push_str(" has how many days)"); V::from(s489) }, &rt::g(n::G__MONTH_TAIL))?, v_text.clone()], &[])?) {
            v_year = self::_month_year(&[v_text.clone()])?;
            if rt::eq_str(&v_month, "february") {
                if !rt::is_none(&v_year) {
                    v_longer = self::_leap(&[v_year.clone()])?;
                    return Ok({ let mut s490 = String::new(); s490.push_str("February "); rt::push_str(&mut s490, &v_year); s490.push_str(" has "); rt::push_str(&mut s490, &if rt::truthy(&v_longer) { V::Int(29) } else { V::Int(28) }); s490.push_str(" days: "); rt::push_str(&mut s490, &v_year); s490.push_str(" is "); rt::push_str(&mut s490, &if rt::truthy(&v_longer) { rt::k(K + 277 /* a leap year */).clone() } else { rt::k(K + 278 /* not a leap year */).clone() }); s490.push_str("."); V::from(s490) });
                }
                return Ok(rt::k(K + 279).clone());
            }
            if !rt::is_none(&v_year) {
                return Ok({ let mut s491 = String::new(); rt::push_str(&mut s491, &rt::method(&v_month, "capitalize", &[], &[])?); s491.push_str(" "); rt::push_str(&mut s491, &v_year); s491.push_str(" has "); rt::push_str(&mut s491, &v_days); s491.push_str(" days."); V::from(s491) });
            }
            return Ok({ let mut s492 = String::new(); rt::push_str(&mut s492, &rt::method(&v_month, "capitalize", &[], &[])?); s492.push_str(" has "); rt::push_str(&mut s492, &v_days); s492.push_str(" days."); V::from(s492) });
        }
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[{ let mut s493 = String::new(); s493.push_str("(?:how many |how long )(?:days? )?(?:are there |does |is |has )?(?:in )?(?:a |one |the )?leap year(?: have| last| long| then| again)?"); rt::push_str(&mut s493, &rt::g(n::G__MONTH_TAIL)); V::from(s493) }, v_text.clone()], &[])?) {
        return Ok(rt::k(K + 280).clone());
    }
    return Ok(V::None);
}
static SIG__days_in_month: rt::Sig = rt::Sig { name: "_days_in_month", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The day the line asked about: "Christmas Eve" when it said eve, else Christmas.
pub fn _christmas_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o494 = v_text.clone(); if rt::truthy(&o494) { o494 } else { rt::k(K + 5 /*  */).clone() } });
    return Ok(if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 281 /* \\b(?:christmas|xmas) eve\\b */).clone(), v_said.clone()], &[])?) { rt::k(K + 282 /* Christmas Eve */).clone() } else { rt::k(K + 283 /* Christmas */).clone() });
}
static SIG__christmas_name: rt::Sig = rt::Sig { name: "_christmas_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Christmas Day or Christmas Eve in `year`, whichever the line named.
pub fn _christmas_date_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_year = a[1].clone();
    return Ok(rt::b(B::datetime_date, &[v_year.clone(), V::Int(12), if rt::eq_str(&self::_christmas_name(&[v_text.clone()])?, "Christmas Eve") { V::Int(24) } else { V::Int(25) }], &[])?);
}
static SIG__christmas_date_of: rt::Sig = rt::Sig { name: "_christmas_date_of", params: &["text", "year"], positional: 2, vararg: false, kwarg: false };

/// The Christmas Day the line means, and how many days away it is (negative once past).
///
/// A word that names the year decides which Christmas is meant: "until christmas next year"
/// is twelve months after the one "until christmas" counts, so answering it with this year's
/// number is a year out and said with confidence. "this year" in late December has already
/// gone, and the countdown says so instead of quietly counting next year's.
pub fn _christmas_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_said = V::Undef;
    let mut v_christmas = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_said = rt::str(&{ let o495 = v_text.clone(); if rt::truthy(&o495) { o495 } else { rt::k(K + 5 /*  */).clone() } });
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 284 /* \\bnext (?:year|christmas)\\b */).clone(), v_said.clone()], &[])?) {
        v_christmas = self::_christmas_date_of(&[v_said.clone(), rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?])?;
    } else {
        v_christmas = self::_christmas_date_of(&[v_said.clone(), rt::getattr(&v_today, "year")?])?;
        if (rt::lt(&v_christmas, &v_today)? && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 285 /* \\bthis (?:year|christmas)\\b */).clone(), v_said.clone()], &[])?)) {
            v_christmas = self::_christmas_date_of(&[v_said.clone(), rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?])?;
        }
    }
    return Ok(V::tuple(vec![v_christmas.clone(), rt::getattr(&rt::sub(&v_christmas, &v_today)?, "days")?]));
}
static SIG__christmas_day: rt::Sig = rt::Sig { name: "_christmas_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How the wait reads: ahead of us, today, or already gone this year.
pub fn _wait_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_ago = V::Undef;
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok({ let mut s496 = String::new(); rt::push_str(&mut s496, &v_name); s496.push_str(" is today."); V::from(s496) });
    }
    if rt::lt(&v_days, &V::Int(0))? {
        v_ago = rt::neg(&v_days)?;
        return Ok({ let mut s497 = String::new(); rt::push_str(&mut s497, &v_name); s497.push_str(" this year was "); rt::push_str(&mut s497, &v_ago); s497.push_str(" day"); rt::push_str(&mut s497, &if rt::eq(&v_ago, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s497.push_str(" ago."); V::from(s497) });
    }
    return Ok({ let mut s498 = String::new(); rt::push_str(&mut s498, &v_days); s498.push_str(" days until "); rt::push_str(&mut s498, &v_name); s498.push_str("."); V::from(s498) });
}
static SIG__wait_text: rt::Sig = rt::Sig { name: "_wait_text", params: &["days", "name"], positional: 2, vararg: false, kwarg: false };

/// Whole months from one day to another on the calendar, and the days left over.
///
/// A month is a calendar month, not thirty days: from 9 November to 25 December is one month
/// and sixteen days, and thirty-day arithmetic would call it one month and two weeks. The
/// month is taken with the day clamped (`_month_on`), so 31 January plus a month is the end of
/// February rather than something that does not exist.
pub fn _months_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_start = a[0].clone();
    let mut v_when = a[1].clone();
    let mut v_months = V::Undef;
    v_months = rt::add(&rt::mul(&rt::sub(&rt::getattr(&v_when, "year")?, &rt::getattr(&v_start, "year")?)?, &V::Int(12))?, &rt::sub(&rt::getattr(&v_when, "month")?, &rt::getattr(&v_start, "month")?)?)?;
    if (rt::gt(&v_months, &V::Int(0))? && rt::gt(&self::_month_on(&[v_start.clone(), v_months.clone()])?, &v_when)?) {
        let z499 = V::Int(1);
        rt::isub(&mut v_months, &z499)?;
    }
    return Ok(V::tuple(vec![v_months.clone(), rt::getattr(&rt::sub(&v_when, &self::_month_on(&[v_start.clone(), v_months.clone()])?)?, "days")?]));
}
static SIG__months_between: rt::Sig = rt::Sig { name: "_months_between", params: &["start", "when"], positional: 2, vararg: false, kwarg: false };

/// The count in the unit the line asked for, so "in weeks" comes back in weeks.
///
/// `when` is the date being counted to, when the line asked for months: that unit is counted
/// on the calendar, so the answer says how many months and days away it is rather than
/// dividing by thirty.
pub fn _count_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_days = a[1].clone();
    let mut v_when = a[2].clone();
    let mut v_weeks = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_start = V::Undef;
    let mut v_months = V::Undef;
    v_unit = rt::lower(&{ let o500 = v_unit.clone(); if rt::truthy(&o500) { o500 } else { rt::k(K + 286 /* days */).clone() } })?;
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 287 /* sleep */).clone()], &[])?) {
        return Ok({ let mut s501 = String::new(); rt::push_str(&mut s501, &v_days); s501.push_str(" sleeps"); V::from(s501) });
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 288 /* week */).clone()], &[])?) {
        let w502 = rt::b(B::divmod, &[v_days.clone(), V::Int(7)], &[])?;
        let u502 = rt::unpack(&w502, 2)?;
        v_weeks = u502[0].clone();
        v_spare = u502[1].clone();
        if !rt::truthy(&v_spare) {
            return Ok({ let mut s503 = String::new(); rt::push_str(&mut s503, &v_weeks); s503.push_str(" weeks"); V::from(s503) });
        }
        return Ok(rt::add(&{ let mut s504 = String::new(); rt::push_str(&mut s504, &v_weeks); s504.push_str(" weeks and "); rt::push_str(&mut s504, &v_spare); s504.push_str(" day"); V::from(s504) }, &if rt::eq(&v_spare, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() })?);
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 220 /* month */).clone()], &[])?) {
        if (!rt::is_none(&v_when) && rt::gt(&v_days, &V::Int(0))?) {
            v_start = rt::sub(&v_when, &rt::b(B::datetime_timedelta, &[], &[("days", v_days.clone())])?)?;
            let w505 = self::_months_between(&[v_start.clone(), v_when.clone()])?;
            let u505 = rt::unpack(&w505, 2)?;
            v_months = u505[0].clone();
            v_spare = u505[1].clone();
        } else {
            let w506 = rt::b(B::divmod, &[v_days.clone(), V::Int(30)], &[])?;
            let u506 = rt::unpack(&w506, 2)?;
            v_months = u506[0].clone();
            v_spare = u506[1].clone();
        }
        if (rt::truthy(&v_months) && rt::truthy(&v_spare)) {
            return Ok({ let mut s507 = String::new(); rt::push_str(&mut s507, &v_months); s507.push_str(" month"); rt::push_str(&mut s507, &if rt::eq(&v_months, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s507.push_str(" and "); rt::push_str(&mut s507, &v_spare); s507.push_str(" day"); rt::push_str(&mut s507, &if rt::eq(&v_spare, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); V::from(s507) });
        }
        if rt::truthy(&v_months) {
            return Ok({ let mut s508 = String::new(); rt::push_str(&mut s508, &v_months); s508.push_str(" month"); rt::push_str(&mut s508, &if rt::eq(&v_months, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); V::from(s508) });
        }
        return Ok({ let mut s509 = String::new(); rt::push_str(&mut s509, &v_spare); s509.push_str(" day"); rt::push_str(&mut s509, &if rt::eq(&v_spare, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); V::from(s509) });
    }
    return Ok({ let mut s510 = String::new(); rt::push_str(&mut s510, &v_days); s510.push_str(" days"); V::from(s510) });
}
static SIG__count_in: rt::Sig = rt::Sig { name: "_count_in", params: &["unit", "days", "when"], positional: 3, vararg: false, kwarg: false };

/// How many of the days before Christmas are days the shops are open.
///
/// Sundays do not count: the big shops in Britain are shut or on short hours, so the number
/// people mean by "shopping days" is the count without them. It is always given with the
/// plain number of days, because the two are different and both are useful.
pub fn _shopping_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_sundays = V::Undef;
    let mut v_step = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_sundays = V::Int(0);
    'l512: for x511 in rt::iter(&rt::b(B::range, &[V::Int(1), v_days.clone()], &[])?)? {
        v_step = x511;
        if rt::eq(&rt::method(&rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", v_step.clone())])?)?, "weekday", &[], &[])?, &V::Int(6)) {
            let z513 = V::Int(1);
            rt::iadd(&mut v_sundays, &z513)?;
        }
    }
    return Ok(rt::sub(&v_days, &v_sundays)?);
}
static SIG__shopping_days: rt::Sig = rt::Sig { name: "_shopping_days", params: &["days"], positional: 1, vararg: false, kwarg: false };

/// The countdown in the unit that was asked for, and for the year that was named.
pub fn _countdown_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_groups = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_year = V::Undef;
    let mut v_name = V::Undef;
    let mut v_christmas = V::Undef;
    let mut v_days = V::Undef;
    let mut v_ago = V::Undef;
    v_groups = rt::method(&v_found, "groupdict", &[], &[])?;
    v_unit = { let o514 = rt::get(&v_groups, rt::k(K + 289 /* unit2 */))?; if rt::truthy(&o514) { o514 } else { rt::get(&v_groups, rt::k(K + 206 /* unit */))? } };
    v_year = rt::get(&v_groups, rt::k(K + 226 /* year */))?;
    v_name = self::_christmas_name(&[v_text.clone()])?;
    let w515 = self::_christmas_day(&[v_text.clone()])?;
    let u515 = rt::unpack(&w515, 2)?;
    v_christmas = u515[0].clone();
    v_days = u515[1].clone();
    if rt::truthy(&v_year) {
        v_christmas = self::_christmas_date_of(&[v_text.clone(), rt::b(B::int, &[v_year.clone()], &[])?])?;
        v_days = rt::getattr(&rt::sub(&v_christmas, &rt::b(B::datetime_today, &[], &[])?)?, "days")?;
        if rt::lt(&v_days, &V::Int(0))? {
            v_ago = rt::neg(&v_days)?;
            return Ok({ let mut s516 = String::new(); rt::push_str(&mut s516, &v_name); s516.push_str(" "); rt::push_str(&mut s516, &v_year); s516.push_str(" was "); rt::push_str(&mut s516, &v_ago); s516.push_str(" day"); rt::push_str(&mut s516, &if rt::eq(&v_ago, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s516.push_str(" ago."); V::from(s516) });
        }
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s517 = String::new(); rt::push_str(&mut s517, &v_name); s517.push_str(" "); rt::push_str(&mut s517, &v_year); s517.push_str(" is today."); V::from(s517) });
        }
        return Ok({ let mut s518 = String::new(); rt::push_str(&mut s518, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_christmas.clone()])?); s518.push_str(" until "); rt::push_str(&mut s518, &v_name); s518.push_str(" "); rt::push_str(&mut s518, &v_year); s518.push_str("."); V::from(s518) });
    }
    if rt::lt(&v_days, &V::Int(0))? {
        return Ok(self::_wait_text(&[v_days.clone(), v_name.clone()])?);
    }
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok({ let mut s519 = String::new(); rt::push_str(&mut s519, &v_name); s519.push_str(" is today."); V::from(s519) });
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 290 /* is it\\b */).clone(), v_text.clone()], &[])?) {
        return Ok({ let mut s520 = String::new(); s520.push_str("Not yet - "); rt::push_str(&mut s520, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_christmas.clone()])?); s520.push_str(" until "); rt::push_str(&mut s520, &v_name); s520.push_str("."); V::from(s520) });
    }
    if rt::contains(&v_text, rt::k(K + 291 /* shopping day */))? {
        return Ok({ let mut s521 = String::new(); rt::push_str(&mut s521, &v_days); s521.push_str(" days until "); rt::push_str(&mut s521, &v_name); s521.push_str(" - "); rt::push_str(&mut s521, &self::_shopping_days(&[v_days.clone()])?); s521.push_str(" of them shopping days."); V::from(s521) });
    }
    return Ok({ let mut s522 = String::new(); rt::push_str(&mut s522, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_christmas.clone()])?); s522.push_str(" until "); rt::push_str(&mut s522, &v_name); s522.push_str("."); V::from(s522) });
}
static SIG__countdown_text: rt::Sig = rt::Sig { name: "_countdown_text", params: &["found", "text"], positional: 2, vararg: false, kwarg: false };

/// A countdown to Christmas, only when the line asks for one.
///
/// "How many days until Christmas" is a countdown; "what should I buy my sister for
/// Christmas" is a shopping question that must not be answered with a number. The whole
/// cleaned line has to be that question, so a mention in passing never counts, and the ask
/// is spelled out in the pattern rather than guessed at with a second list of phrases.
pub fn _days_until(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v__ = V::Undef;
    let mut v_days = V::Undef;
    let mut v_name = V::Undef;
    let mut v_when = V::Undef;
    let mut v_found = V::Undef;
    let mut v_guessing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_day = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::g(n::G__CHRISTMAS_TODAY), v_text.clone()], &[])?) {
        let w523 = self::_christmas_day(&[rt::k(K + 5 /*  */).clone()])?;
        let u523 = rt::unpack(&w523, 2)?;
        v__ = u523[0].clone();
        v_days = u523[1].clone();
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok(rt::k(K + 292 /* Yes - it's Christmas Day today. */).clone());
        }
        return Ok({ let mut s524 = String::new(); s524.push_str("Not yet - "); rt::push_str(&mut s524, &v_days); s524.push_str(" days until Christmas."); V::from(s524) });
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::g(n::G__CHRISTMAS_FIXED), v_text.clone()], &[])?) {
        v_name = self::_christmas_name(&[v_text.clone()])?;
        let w525 = self::_christmas_day(&[v_text.clone()])?;
        let u525 = rt::unpack(&w525, 2)?;
        v_when = u525[0].clone();
        v_days = u525[1].clone();
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s526 = String::new(); rt::push_str(&mut s526, &v_name); s526.push_str(" is today, 25 December, the same date every year."); V::from(s526) });
        }
        if rt::lt(&v_days, &V::Int(0))? {
            return Ok({ let mut s527 = String::new(); rt::push_str(&mut s527, &v_name); s527.push_str(" is always 25 December, so it is neither early nor late: it was on "); rt::push_str(&mut s527, &rt::getattr(&v_when, "day")?); s527.push_str(" "); rt::push_str(&mut s527, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); s527.push_str(" "); rt::push_str(&mut s527, &rt::getattr(&v_when, "year")?); s527.push_str("."); V::from(s527) });
        }
        return Ok({ let mut s528 = String::new(); rt::push_str(&mut s528, &v_name); s528.push_str(" is always 25 December, so it is neither early nor late: it is "); rt::push_str(&mut s528, &v_days); s528.push_str(" days away."); V::from(s528) });
    }
    v_found = rt::b(B::re_fullmatch, &[rt::add(&rt::g(n::G__CHRISTMAS_COUNTDOWN), &rt::g(n::G__CHRISTMAS_TAIL))?, v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(self::_countdown_text(&[v_found.clone(), v_text.clone()])?);
    }
    v_guessing = rt::b(B::re_fullmatch, &[rt::add(&rt::g(n::G__CHRISTMAS_WEEKDAY), &rt::g(n::G__CHRISTMAS_TAIL))?, v_text.clone()], &[])?;
    if rt::truthy(&v_guessing) {
        return Ok(self::_weekday_text(&[v_text.clone(), rt::get(&rt::method(&v_guessing, "groupdict", &[], &[])?, rt::k(K + 293 /* guess */))?])?);
    }
    v_found = rt::b(B::re_fullmatch, &[rt::add(&rt::g(n::G__CHRISTMAS_DATE), &rt::g(n::G__CHRISTMAS_TAIL))?, v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        let w529 = self::_christmas_day(&[v_text.clone()])?;
        let u529 = rt::unpack(&w529, 2)?;
        v_when = u529[0].clone();
        v_days = u529[1].clone();
        v_name = self::_christmas_name(&[v_text.clone()])?;
        v_named = if rt::eq_str(&v_name, "Christmas Eve") { v_name.clone() } else { rt::k(K + 294 /* Christmas Day */).clone() };
        if rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 226 /* year */).clone()], &[])?) {
            return Ok({ let mut s530 = String::new(); rt::push_str(&mut s530, &v_named); s530.push_str(" is on "); rt::push_str(&mut s530, &rt::getattr(&v_when, "day")?); s530.push_str(" December "); rt::push_str(&mut s530, &rt::method(&v_found, "group", &[rt::k(K + 226 /* year */).clone()], &[])?); s530.push_str("."); V::from(s530) });
        }
        if rt::lt(&v_days, &V::Int(0))? {
            return Ok(self::_wait_text(&[v_days.clone(), v_named.clone()])?);
        }
        v_day = if rt::eq(&v_days, &V::Int(0)) { rt::k(K + 295 /* today */).clone() } else { { let mut s531 = String::new(); s531.push_str("on "); rt::push_str(&mut s531, &rt::getattr(&v_when, "day")?); s531.push_str(" December, "); rt::push_str(&mut s531, &v_days); s531.push_str(" days away"); V::from(s531) } };
        return Ok({ let mut s532 = String::new(); rt::push_str(&mut s532, &v_named); s532.push_str(" is "); rt::push_str(&mut s532, &v_day); s532.push_str("."); V::from(s532) });
    }
    return Ok(V::None);
}
static SIG__days_until: rt::Sig = rt::Sig { name: "_days_until", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "Is christmas on a friday this year", "what day of the week is christmas", answered
/// from the calendar. A guess in the line is answered yes or no rather than repeated.
pub fn _weekday_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_guess = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_days = V::Undef;
    let mut v_name = V::Undef;
    let mut v_weekday = V::Undef;
    let mut v_date = V::Undef;
    let w533 = self::_christmas_day(&[v_text.clone()])?;
    let u533 = rt::unpack(&w533, 2)?;
    v_when = u533[0].clone();
    v_days = u533[1].clone();
    v_name = self::_christmas_name(&[v_text.clone()])?;
    v_weekday = rt::method(&v_when, "strftime", &[rt::k(K + 296 /* %A */).clone()], &[])?;
    v_date = { let mut s534 = String::new(); rt::push_str(&mut s534, &rt::getattr(&v_when, "day")?); s534.push_str(" December "); rt::push_str(&mut s534, &rt::getattr(&v_when, "year")?); V::from(s534) };
    if rt::truthy(&v_guess) {
        if rt::eq(&rt::lower(&v_guess)?, &rt::lower(&v_weekday)?) {
            return Ok({ let mut s535 = String::new(); s535.push_str("Yes - "); rt::push_str(&mut s535, &v_name); s535.push_str(" is on a "); rt::push_str(&mut s535, &v_weekday); s535.push_str(" this year, "); rt::push_str(&mut s535, &v_date); s535.push_str("."); V::from(s535) });
        }
        return Ok({ let mut s536 = String::new(); s536.push_str("No - "); rt::push_str(&mut s536, &v_name); s536.push_str(" is on a "); rt::push_str(&mut s536, &v_weekday); s536.push_str(" this year, "); rt::push_str(&mut s536, &v_date); s536.push_str(", not a "); rt::push_str(&mut s536, &rt::method(&v_guess, "capitalize", &[], &[])?); s536.push_str("."); V::from(s536) });
    }
    return Ok({ let mut s537 = String::new(); rt::push_str(&mut s537, &v_name); s537.push_str(" is on a "); rt::push_str(&mut s537, &v_weekday); s537.push_str(" this year, "); rt::push_str(&mut s537, &v_date); s537.push_str(". That is "); rt::push_str(&mut s537, &v_days); s537.push_str(" days away."); V::from(s537) });
}
static SIG__weekday_text: rt::Sig = rt::Sig { name: "_weekday_text", params: &["text", "guess"], positional: 2, vararg: false, kwarg: false };

/// Easter Sunday in the Gregorian calendar: the computus, in ten lines, no table.
pub fn _easter_sunday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    let mut v_c = V::Undef;
    let mut v_d = V::Undef;
    let mut v_e = V::Undef;
    let mut v_f = V::Undef;
    let mut v_g = V::Undef;
    let mut v_h = V::Undef;
    let mut v_i = V::Undef;
    let mut v_k = V::Undef;
    let mut v_l = V::Undef;
    let mut v_m = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    v_a = rt::rem(&v_year, &V::Int(19))?;
    let w538 = rt::b(B::divmod, &[v_year.clone(), V::Int(100)], &[])?;
    let u538 = rt::unpack(&w538, 2)?;
    v_b = u538[0].clone();
    v_c = u538[1].clone();
    let w539 = rt::b(B::divmod, &[v_b.clone(), V::Int(4)], &[])?;
    let u539 = rt::unpack(&w539, 2)?;
    v_d = u539[0].clone();
    v_e = u539[1].clone();
    v_f = rt::floor_div(&rt::add(&v_b, &V::Int(8))?, &V::Int(25))?;
    v_g = rt::floor_div(&rt::add(&rt::sub(&v_b, &v_f)?, &V::Int(1))?, &V::Int(3))?;
    v_h = rt::rem(&rt::add(&rt::sub(&rt::sub(&rt::add(&rt::mul(&V::Int(19), &v_a)?, &v_b)?, &v_d)?, &v_g)?, &V::Int(15))?, &V::Int(30))?;
    let w540 = rt::b(B::divmod, &[v_c.clone(), V::Int(4)], &[])?;
    let u540 = rt::unpack(&w540, 2)?;
    v_i = u540[0].clone();
    v_k = u540[1].clone();
    v_l = rt::rem(&rt::sub(&rt::sub(&rt::add(&rt::add(&V::Int(32), &rt::mul(&V::Int(2), &v_e)?)?, &rt::mul(&V::Int(2), &v_i)?)?, &v_h)?, &v_k)?, &V::Int(7))?;
    v_m = rt::floor_div(&rt::add(&rt::add(&v_a, &rt::mul(&V::Int(11), &v_h)?)?, &rt::mul(&V::Int(22), &v_l)?)?, &V::Int(451))?;
    let w541 = rt::b(B::divmod, &[rt::add(&rt::sub(&rt::add(&v_h, &v_l)?, &rt::mul(&V::Int(7), &v_m)?)?, &V::Int(114))?, V::Int(31)], &[])?;
    let u541 = rt::unpack(&w541, 2)?;
    v_month = u541[0].clone();
    v_day = u541[1].clone();
    return Ok(rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), rt::add(&v_day, &V::Int(1))?], &[])?);
}
static SIG__easter_sunday: rt::Sig = rt::Sig { name: "_easter_sunday", params: &["year"], positional: 1, vararg: false, kwarg: false };

/// The year the line means, and whether it named one itself.
pub fn _feast_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_four_digits = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_four_digits = rt::b(B::re_search, &[rt::k(K + 297 /* \\b(20\\d{2})\\b */).clone(), v_text.clone()], &[])?;
    if (rt::truthy(&v_four_digits) && { let c542_0 = V::Int(2000); let c542_1 = rt::b(B::int, &[rt::method(&v_four_digits, "group", &[V::Int(1)], &[])?], &[])?; rt::le(&c542_0, &c542_1)? && { let c542_2 = V::Int(2100); rt::le(&c542_1, &c542_2)? } }) {
        return Ok(V::tuple(vec![rt::b(B::int, &[rt::method(&v_four_digits, "group", &[V::Int(1)], &[])?], &[])?, V::Bool(true), v_today.clone()]));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 298 /* \\bnext (?:year|easter)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Bool(false), v_today.clone()]));
    }
    return Ok(V::tuple(vec![rt::getattr(&v_today, "year")?, V::Bool(false), v_today.clone()]));
}
static SIG__feast_year: rt::Sig = rt::Sig { name: "_feast_year", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The month a name or short spelling stands for, or None.
pub fn _month_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&{ let o543 = v_word.clone(); if rt::truthy(&o543) { o543 } else { rt::k(K + 5 /*  */).clone() } })?)?;
    if rt::contains(&rt::g(n::G__MONTHS_SAID), &v_word)? {
        return Ok(rt::add(&rt::method(&rt::g(n::G__MONTHS_SAID), "index", &[v_word.clone()], &[])?, &V::Int(1))?);
    }
    return Ok(rt::get(&rt::g(n::G__MONTH_SHORT), &v_word)?);
}
static SIG__month_number: rt::Sig = rt::Sig { name: "_month_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// That day in that month, the next time it comes round.
///
/// Trying the years in turn is what makes "how many days until 29 february" countable: the date
/// is not on the calendar this year or next, and answering "I do not know" for a date that
/// exists every fourth year is the wrong kind of honesty.
pub fn _day_in_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_month_number = a[1].clone();
    let mut v_today = a[2].clone();
    let mut v_year = V::Undef;
    let mut v_when = V::Undef;
    'l545: for x544 in rt::iter(&rt::b(B::range, &[rt::getattr(&v_today, "year")?, rt::add(&rt::getattr(&v_today, "year")?, &V::Int(9))?], &[])?)? {
        v_year = x544;
        let r546: Result<(), rt::Exc> = 't546: {
            v_when = rt::tr!('t546, rt::b(B::datetime_date, &[v_year.clone(), v_month_number.clone(), v_day.clone()], &[]));
            Ok(())
        };
        if let Err(e546) = r546 {
            if e546.is(&[rt::Kind::ValueError]) {
                continue 'l545;
            } else
            {
            return Err(e546);
            }
        }
        if rt::ge(&v_when, &v_today)? {
            return Ok(v_when.clone());
        }
    }
    return Ok(V::None);
}
static SIG__day_in_a_month: rt::Sig = rt::Sig { name: "_day_in_a_month", params: &["day", "month_number", "today"], positional: 3, vararg: false, kwarg: false };

/// The day and month the line names, as the next date it falls, and how to say it.
pub fn _date_the_line_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_found = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_when = V::Undef;
    let mut v_bare_day = V::Undef;
    let mut v_step = V::Undef;
    let mut v_month_index = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_found = rt::b(B::re_search, &[rt::g(n::G__DAY_MONTH), v_text.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_found) {
        v_day = { let o547 = rt::method(&v_found, "group", &[rt::k(K + 300 /* day */).clone()], &[])?; if rt::truthy(&o547) { o547 } else { rt::method(&v_found, "group", &[rt::k(K + 299 /* day2 */).clone()], &[])? } };
        v_month = rt::lower(&{ let o549 = rt::method(&v_found, "group", &[rt::k(K + 220 /* month */).clone()], &[])?; if rt::truthy(&o549) { o549 } else { { let o548 = rt::method(&v_found, "group", &[rt::k(K + 301 /* month2 */).clone()], &[])?; if rt::truthy(&o548) { o548 } else { rt::k(K + 5 /*  */).clone() } } } })?;
        let r550: Result<(), rt::Exc> = 't550: {
            v_when = rt::tr!('t550, self::_day_in_a_month(&[rt::tr!('t550, rt::b(B::int, &[v_day.clone()], &[])), rt::tr!('t550, self::_month_number(&[v_month.clone()])), v_today.clone()]));
            Ok(())
        };
        if let Err(e550) = r550 {
            if e550.is(&[rt::Kind::ValueError, rt::Kind::TypeError]) {
                return Ok(rt::k(K + 223).clone());
            } else
            {
            return Err(e550);
            }
        }
        return Ok(if rt::truthy(&v_when) { V::tuple(vec![v_when.clone(), { let mut s551 = String::new(); rt::push_str(&mut s551, &rt::getattr(&v_when, "day")?); s551.push_str(" "); rt::push_str(&mut s551, &rt::method(&v_when, "strftime", &[rt::k(K + 302 /* %B */).clone()], &[])?); V::from(s551) }]) } else { rt::k(K + 223).clone() });
    }
    v_bare_day = rt::method(&rt::g(n::G__DAY_ONLY), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_bare_day) {
        return Ok(rt::k(K + 223).clone());
    }
    v_day = rt::b(B::int, &[rt::method(&v_bare_day, "group", &[rt::k(K + 300 /* day */).clone()], &[])?], &[])?;
    'l553: for x552 in rt::iter(&rt::b(B::range, &[V::Int(13)], &[])?)? {
        v_step = x552;
        v_month_index = rt::add(&rt::sub(&rt::getattr(&v_today, "month")?, &V::Int(1))?, &v_step)?;
        let r554: Result<(), rt::Exc> = 't554: {
            v_when = rt::tr!('t554, rt::b(B::datetime_date, &[rt::tr!('t554, rt::add(&rt::tr!('t554, rt::getattr(&v_today, "year")), &rt::tr!('t554, rt::floor_div(&v_month_index, &V::Int(12))))), rt::tr!('t554, rt::add(&rt::tr!('t554, rt::rem(&v_month_index, &V::Int(12))), &V::Int(1))), v_day.clone()], &[]));
            Ok(())
        };
        if let Err(e554) = r554 {
            if e554.is(&[rt::Kind::ValueError]) {
                continue 'l553;
            } else
            {
            return Err(e554);
            }
        }
        if rt::ge(&v_when, &v_today)? {
            return Ok(V::tuple(vec![v_when.clone(), { let mut s555 = String::new(); rt::push_str(&mut s555, &rt::getattr(&v_when, "day")?); s555.push_str(" "); rt::push_str(&mut s555, &rt::method(&v_when, "strftime", &[rt::k(K + 302 /* %B */).clone()], &[])?); V::from(s555) }]));
        }
    }
    return Ok(rt::k(K + 223).clone());
}
static SIG__date_the_line_gave: rt::Sig = rt::Sig { name: "_date_the_line_gave", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same day that many months on, in the month that has it.
pub fn _month_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_months_ahead = a[1].clone();
    let mut v_month_index = V::Undef;
    let mut v_year = V::Undef;
    let mut v_month = V::Undef;
    let mut v_last = V::Undef;
    v_month_index = rt::add(&rt::sub(&rt::getattr(&v_day, "month")?, &V::Int(1))?, &v_months_ahead)?;
    v_year = rt::add(&rt::getattr(&v_day, "year")?, &rt::floor_div(&v_month_index, &V::Int(12))?)?;
    v_month = rt::add(&rt::rem(&v_month_index, &V::Int(12))?, &V::Int(1))?;
    v_last = rt::index(&rt::b(B::calendar_monthrange, &[v_year.clone(), v_month.clone()], &[])?, &V::Int(1))?;
    return Ok(rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), rt::b(B::min, &[rt::getattr(&v_day, "day")?, v_last.clone()], &[])?], &[])?);
}
static SIG__month_on: rt::Sig = rt::Sig { name: "_month_on", params: &["day", "months_ahead"], positional: 2, vararg: false, kwarg: false };

/// The 1st of the month that many months on: the turn of the month, not a day inside it.
pub fn _first_of_the_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_months_ahead = a[1].clone();
    let mut v_month_index = V::Undef;
    let mut v_year = V::Undef;
    let mut v_month = V::Undef;
    v_month_index = rt::add(&rt::sub(&rt::getattr(&v_day, "month")?, &V::Int(1))?, &v_months_ahead)?;
    v_year = rt::add(&rt::getattr(&v_day, "year")?, &rt::floor_div(&v_month_index, &V::Int(12))?)?;
    v_month = rt::add(&rt::rem(&v_month_index, &V::Int(12))?, &V::Int(1))?;
    return Ok(rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), V::Int(1)], &[])?);
}
static SIG__first_of_the_month: rt::Sig = rt::Sig { name: "_first_of_the_month", params: &["day", "months_ahead"], positional: 2, vararg: false, kwarg: false };

/// The date a phrase counted from today points at, and how to say it.
///
/// The phrase is turned into a date rather than into a rule about adding days, so every way of
/// saying the same day lands on one date: "tomorrow", "in a day" and "a day from now" are the
/// same count, and a month is a month on the calendar rather than thirty days.
pub fn _relative_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_said = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o556 = v_text.clone(); if rt::truthy(&o556) { o556 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 303 /*  .!? */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 304 /* (?:today|tonight|this day) */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![v_today.clone(), rt::k(K + 295 /* today */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 305 /* tomorrow */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?)?, rt::k(K + 305 /* tomorrow */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 306 /* (?:the )?day after tomorrow */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(2))])?)?, rt::k(K + 307 /* the day after tomorrow */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 308 /* (?:the|this) weekend */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::rem(&rt::sub(&V::Int(5), &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?)])?)?, rt::k(K + 309 /* the weekend */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 310 /* next weekend */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::add(&rt::rem(&rt::sub(&V::Int(5), &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?, &V::Int(7))?)])?)?, rt::k(K + 310 /* next weekend */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 243 /* next week */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", { let o557 = rt::rem(&rt::sub(&V::Int(7), &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?; if rt::truthy(&o557) { o557 } else { V::Int(7) } })])?)?, rt::k(K + 243 /* next week */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 242 /* next month */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![self::_first_of_the_month(&[v_today.clone(), V::Int(1)])?, rt::k(K + 242 /* next month */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 311 /* next year */).clone(), v_said.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(1), V::Int(1)], &[])?, rt::k(K + 311 /* next year */).clone()]));
    }
    v_found = rt::method(&rt::g(n::G__HOW_FAR), "fullmatch", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 223).clone());
    }
    v_raw = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 205 /* num */).clone()], &[])?)?;
    v_count = if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::int, &[v_raw.clone()], &[])? } else { rt::get(&rt::g(n::G__SMALL_NUMBER), &v_raw)? };
    if (!rt::truthy(&v_count) || rt::gt(&v_count, &V::Int(999))?) {
        return Ok(rt::k(K + 223).clone());
    }
    v_unit = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 206 /* unit */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 300 /* day */).clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", v_count.clone())])?)?, V::None]));
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 288 /* week */).clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::mul(&V::Int(7), &v_count)?)])?)?, V::None]));
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 220 /* month */).clone()], &[])?) {
        return Ok(V::tuple(vec![self::_month_on(&[v_today.clone(), v_count.clone()])?, V::None]));
    }
    return Ok(V::tuple(vec![self::_month_on(&[v_today.clone(), rt::mul(&V::Int(12), &v_count)?])?, V::None]));
}
static SIG__relative_day: rt::Sig = rt::Sig { name: "_relative_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The count in the unit the line asked for, in the singular when it is one.
pub fn _relative_count_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_days = a[1].clone();
    let mut v_counted = V::Undef;
    v_unit = rt::lower(&{ let o558 = v_unit.clone(); if rt::truthy(&o558) { o558 } else { rt::k(K + 286 /* days */).clone() } })?;
    v_counted = if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 312).clone()], &[])?) { rt::k(K + 313 /* sleeps */).clone() } else { v_unit.clone() };
    if rt::eq(&v_days, &V::Int(1)) {
        return Ok(if rt::truthy(&rt::method(&v_counted, "endswith", &[rt::k(K + 91 /* s */).clone()], &[])?) { rt::slice(&v_counted, &V::None, &V::Int(-1), &V::None)? } else { v_counted.clone() });
    }
    return Ok(v_counted.clone());
}
static SIG__relative_count_text: rt::Sig = rt::Sig { name: "_relative_count_text", params: &["unit", "days"], positional: 2, vararg: false, kwarg: false };

/// A countdown to a day counted from today: "how many sleeps until the weekend".
pub fn _days_until_a_relative_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_one = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_found = rt::b(B::re_fullmatch, &[rt::g(n::G__COUNT_ASK), v_text.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&{ let o560 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 315 /* rest */))?; if rt::truthy(&o560) { o560 } else { { let o559 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 314 /* rest2 */))?; if rt::truthy(&o559) { o559 } else { rt::k(K + 5 /*  */).clone() } } } })?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    let w561 = self::_relative_day(&[v_rest.clone()])?;
    let u561 = rt::unpack(&w561, 2)?;
    v_when = u561[0].clone();
    v_said = u561[1].clone();
    if rt::is_none(&v_when) {
        return Ok(V::None);
    }
    v_days = rt::getattr(&rt::sub(&v_when, &rt::b(B::datetime_today, &[], &[])?)?, "days")?;
    v_unit = rt::lower(&{ let o562 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 206 /* unit */))?; if rt::truthy(&o562) { o562 } else { rt::k(K + 286 /* days */).clone() } })?;
    v_one = self::_relative_count_text(&[v_unit.clone(), v_days.clone()])?;
    if rt::le(&v_days, &V::Int(0))? {
        return Ok({ let mut s563 = String::new(); s563.push_str("That is today - no "); rt::push_str(&mut s563, &self::_relative_count_text(&[v_unit.clone(), V::Int(2)])?); s563.push_str(" left to wait."); V::from(s563) });
    }
    if rt::eq(&v_days, &V::Int(1)) {
        if rt::eq_str(&v_said, "tomorrow") {
            return Ok({ let mut s564 = String::new(); s564.push_str("Tomorrow, so one "); rt::push_str(&mut s564, &v_one); s564.push_str("."); V::from(s564) });
        }
        return Ok({ let mut s565 = String::new(); s565.push_str("One "); rt::push_str(&mut s565, &v_one); s565.push_str(" until "); rt::push_str(&mut s565, &v_said); s565.push_str("."); V::from(s565) });
    }
    return Ok({ let mut s566 = String::new(); rt::push_str(&mut s566, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_when.clone()])?); s566.push_str(" until "); rt::push_str(&mut s566, &{ let o567 = v_said.clone(); if rt::truthy(&o567) { o567 } else { self::_short_date(&[v_when.clone()])? } }); s566.push_str("."); V::from(s566) });
}
static SIG__days_until_a_relative_day: rt::Sig = rt::Sig { name: "_days_until_a_relative_day", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "what date is it in two weeks": the calendar arithmetic, said as a date.
pub fn _date_counted_from_today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_when = V::Undef;
    let mut v__ = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_rest = V::None;
    'l569: for x568 in rt::iter(rt::k(K + 316))? {
        v_pattern = x568;
        v_found = rt::b(B::re_fullmatch, &[v_pattern.clone(), v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_rest = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 315 /* rest */).clone()], &[])?)?;
            break 'l569;
        }
    }
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    let w570 = self::_relative_day(&[v_rest.clone()])?;
    let u570 = rt::unpack(&w570, 2)?;
    v_when = u570[0].clone();
    v__ = u570[1].clone();
    if rt::is_none(&v_when) {
        return Ok(V::None);
    }
    if rt::eq(&v_when, &rt::b(B::datetime_today, &[], &[])?) {
        return Ok({ let mut s571 = String::new(); s571.push_str("That is today, "); rt::push_str(&mut s571, &self::_short_date(&[v_when.clone()])?); s571.push_str("."); V::from(s571) });
    }
    return Ok({ let mut s572 = String::new(); s572.push_str("That is "); rt::push_str(&mut s572, &self::_day_text(&[v_when.clone()])?); s572.push_str("."); V::from(s572) });
}
static SIG__date_counted_from_today: rt::Sig = rt::Sig { name: "_date_counted_from_today", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A countdown to an event whose date the bot cannot know: ask for the day, then count.
///
/// "How many sleeps until my birthday" used to reach the sleep-needs entry and come back with
/// seven to nine hours a night (#1519), which is a different question about a different thing.
/// "How many sleeps till christmas" works because Christmas is a known date; a birthday, a
/// holiday or a wedding is not, so the honest answer is to ask for it and say how the count
/// works. A date said in the line is counted rather than asked for again.
pub fn _days_until_a_named_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_event = V::Undef;
    let mut v_named = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_asked = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::g(n::G__CHRISTMAS_DAY), rt::k(K + 317 /* \\b */))?, v_text.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 318 /* \\beaster\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_fullmatch, &[rt::g(n::G__COUNT_ASK), v_text.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&{ let o574 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 315 /* rest */))?; if rt::truthy(&o574) { o574 } else { { let o573 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 314 /* rest2 */))?; if rt::truthy(&o573) { o573 } else { rt::k(K + 5 /*  */).clone() } } } })?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 319).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_unit = rt::lower(&{ let o575 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 206 /* unit */))?; if rt::truthy(&o575) { o575 } else { rt::k(K + 286 /* days */).clone() } })?;
    v_counted = if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 287 /* sleep */).clone()], &[])?) || rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 320 /* night */).clone()], &[])?)) { rt::k(K + 313 /* sleeps */).clone() } else { v_unit.clone() };
    v_event = rt::b(B::re_fullmatch, &[rt::add(&rt::g(n::G__COUNTED_EVENT), rt::k(K + 321 /* (?:\\s+(?:please|thanks|now|yet))? */))?, v_rest.clone(), V::Int(2)], &[])?;
    v_named = V::Bool(rt::truthy(&v_event));
    if (!rt::truthy(&v_named) && !rt::truthy(&rt::index(&self::_date_the_line_gave(&[v_rest.clone()])?, &V::Int(0))?)) {
        return Ok(V::None);
    }
    let w576 = self::_date_the_line_gave(&[v_rest.clone()])?;
    let u576 = rt::unpack(&w576, 2)?;
    v_when = u576[0].clone();
    v_said = u576[1].clone();
    if !rt::is_none(&v_when) {
        v_days = rt::getattr(&rt::sub(&v_when, &rt::b(B::datetime_today, &[], &[])?)?, "days")?;
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s577 = String::new(); s577.push_str("That is today - no "); rt::push_str(&mut s577, &v_counted); s577.push_str(" left to wait."); V::from(s577) });
        }
        return Ok({ let mut s578 = String::new(); rt::push_str(&mut s578, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_when.clone()])?); s578.push_str(" until "); rt::push_str(&mut s578, &v_said); s578.push_str("."); V::from(s578) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 322 /* \\bpay ?day\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok({ let mut s579 = String::new(); s579.push_str("I can't see your payday from here, so tell me the date it lands on and I'll count the "); rt::push_str(&mut s579, &v_counted); s579.push_str(" to it."); V::from(s579) });
    }
    v_asked = { let mut s580 = String::new(); s580.push_str("I can't see a calendar from here, so tell me the date - the day and the month - and I'll count it: how many "); rt::push_str(&mut s580, &v_counted); s580.push_str(" from today."); V::from(s580) };
    if rt::truthy(&rt::method(&v_counted, "startswith", &[rt::k(K + 220 /* month */).clone()], &[])?) {
        return Ok(v_asked.clone());
    }
    return Ok(rt::add(&v_asked, rt::k(K + 323))?);
}
static SIG__days_until_a_named_day: rt::Sig = rt::Sig { name: "_days_until_a_named_day", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How much of the month or the year is still to come, counted from today.
///
/// The count starts tomorrow, because that is what "left" means to someone looking at a
/// calendar, and the answer says both numbers: "21 days left in November after today, 22
/// counting today". Saying only the first would be short by one for anyone counting today in.
/// A month that has not begun yet is counted to its last day instead, because "how many days
/// left in December" said in November is a wait, not the length of a month that is not here.
pub fn _days_left_in_the_month_or_the_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_today = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_month = V::Undef;
    let mut v_number = V::Undef;
    let mut v_name = V::Undef;
    let mut v_waiting = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_end = V::Undef;
    let mut v_said = V::Undef;
    let mut v_year = V::Undef;
    let mut v_days = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__REST_OF_A_PERIOD), "search", &[v_text.clone()], &[])?) || !rt::contains(&rt::split(&v_text)?, rt::k(K + 324 /* how */))?) {
        return Ok(V::None);
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 325 /* [a-z0-9]+ */).clone(), v_text.clone()], &[])?;
    if { let mut r581 = false;
    'g581: for x582 in rt::iter(&v_words)? {
    let v_word = x582;
    if !rt::contains(&rt::g(n::G__REST_OF_A_PERIOD_WORDS), &v_word)? { r581 = true; break 'g581; }
    }
r581 } {
        return Ok(V::None);
    }
    if !rt::meets(&rt::const_set(rt::k(K + 326), true), &rt::b(B::set, &[v_words.clone()], &[])?)? {
        return Ok(V::None);
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_unit = if (rt::contains(&v_words, rt::k(K + 327 /* weeks */))? || rt::contains(&v_words, rt::k(K + 288 /* week */))?) { rt::k(K + 327 /* weeks */).clone() } else { rt::k(K + 286 /* days */).clone() };
    v_month = V::None;
    'l584: for x583 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G__MONTH_NAMES)], &[("start", V::Int(1))])?)? {
        let w585 = x583;
        let u585 = rt::unpack(&w585, 2)?;
        v_number = u585[0].clone();
        v_name = u585[1].clone();
        if (rt::contains(&v_words, &rt::lower(&v_name)?)? || rt::contains(&v_words, &rt::lower(&rt::slice(&v_name, &V::None, &V::Int(3), &V::None)?)?)?) {
            v_month = v_number.clone();
        }
    }
    v_waiting = V::Bool(false);
    v_extra = rt::k(K + 5 /*  */).clone();
    if rt::contains(&v_words, rt::k(K + 328 /* tax */))? {
        v_end = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(4), V::Int(5)], &[])?;
        if rt::lt(&v_end, &v_today)? {
            v_end = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(4), V::Int(5)], &[])?;
        }
        v_said = rt::k(K + 329 /* the tax year */).clone();
        v_extra = { let mut s586 = String::new(); s586.push_str(" It ends on "); rt::push_str(&mut s586, &self::_said_with_a_weekday(&[v_end.clone()])?); s586.push_str("."); V::from(s586) };
    } else {
        if rt::contains(&v_words, rt::k(K + 226 /* year */))? {
            v_end = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(12), V::Int(31)], &[])?;
            v_said = { let mut s587 = String::new(); rt::push_str(&mut s587, &rt::getattr(&v_today, "year")?); V::from(s587) };
        } else {
            if (!rt::is_none(&v_month) && !rt::eq(&v_month, &rt::getattr(&v_today, "month")?)) {
                v_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::lt(&v_month, &rt::getattr(&v_today, "month")?)? { V::Int(1) } else { V::Int(0) })?;
                v_end = rt::sub(&rt::b(B::datetime_date, &[rt::add(&v_year, &rt::floor_div(&v_month, &V::Int(12))?)?, rt::add(&rt::rem(&v_month, &V::Int(12))?, &V::Int(1))?, V::Int(1)], &[])?, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?)?;
                v_said = { let mut s588 = String::new(); rt::push_str(&mut s588, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_end, "month")?, &V::Int(1))?)?); s588.push_str(": the last day of it is "); rt::push_str(&mut s588, &self::_said_with_a_weekday(&[v_end.clone()])?); V::from(s588) };
                v_waiting = V::Bool(true);
            } else {
                v_end = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &rt::floor_div(&rt::getattr(&v_today, "month")?, &V::Int(12))?)?, rt::add(&rt::rem(&rt::getattr(&v_today, "month")?, &V::Int(12))?, &V::Int(1))?, V::Int(1)], &[])?;
                let z589 = rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?;
                rt::isub(&mut v_end, &z589)?;
                v_said = { let mut s590 = String::new(); rt::push_str(&mut s590, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_end, "month")?, &V::Int(1))?)?); V::from(s590) };
            }
        }
    }
    v_days = rt::getattr(&rt::sub(&v_end, &v_today)?, "days")?;
    if rt::le(&v_days, &V::Int(0))? {
        return Ok({ let mut s591 = String::new(); s591.push_str("That is today - nothing left of "); rt::push_str(&mut s591, &v_said); s591.push_str(" after today, and "); rt::push_str(&mut s591, &self::_count_in(&[v_unit.clone(), V::Int(1), V::None])?); s591.push_str(" in all if you count it."); V::from(s591) });
    }
    if rt::truthy(&v_waiting) {
        return Ok({ let mut s592 = String::new(); rt::push_str(&mut s592, &self::_count_in(&[v_unit.clone(), v_days.clone(), V::None])?); s592.push_str(" until the end of "); rt::push_str(&mut s592, &v_said); s592.push_str(". That is "); rt::push_str(&mut s592, &self::_count_in(&[v_unit.clone(), rt::add(&v_days, &V::Int(1))?, V::None])?); s592.push_str(" counting today."); V::from(s592) });
    }
    return Ok(rt::add(&{ let mut s593 = String::new(); rt::push_str(&mut s593, &self::_count_in(&[v_unit.clone(), v_days.clone(), V::None])?); s593.push_str(" left in "); rt::push_str(&mut s593, &v_said); s593.push_str(" after today, "); rt::push_str(&mut s593, &self::_count_in(&[v_unit.clone(), rt::add(&v_days, &V::Int(1))?, V::None])?); s593.push_str(" counting today."); V::from(s593) }, &v_extra)?);
}
static SIG__days_left_in_the_month_or_the_year: rt::Sig = rt::Sig { name: "_days_left_in_the_month_or_the_year", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "How long ago was 3 March 2020" names a year, and the year is half the question.
///
/// Without it the count runs back to the last time the day came round, which for a date years
/// back is a confident number about the wrong year - worse than saying nothing. So a year in
/// the line is read, used, and put in the answer.
pub fn _year_the_line_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G__A_YEAR_IN_THE_LINE), "search", &[{ let o594 = v_text.clone(); if rt::truthy(&o594) { o594 } else { rt::k(K + 5 /*  */).clone() } }], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])? } else { V::None });
}
static SIG__year_the_line_gave: rt::Sig = rt::Sig { name: "_year_the_line_gave", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The days between a date the line gives and today, counting backwards.
///
/// "How long ago was 3 March" is the same arithmetic as a countdown with the sign turned
/// round, and the answer says which weekday it was, because that is how people place a date
/// they half remember.
pub fn _how_long_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_year = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    let mut v_today = V::Undef;
    let mut v_days = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_count = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_found = rt::method(&rt::g(n::G__SINCE_ASK), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 7 /*   */))?, &rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    v_rest = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__SINCE_FILLER), "sub", &[rt::k(K + 7 /*   */).clone(), v_rest.clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_year = self::_year_the_line_gave(&[v_rest.clone()])?;
    let w595 = self::_date_the_line_gave(&[v_rest.clone()])?;
    let u595 = rt::unpack(&w595, 2)?;
    v_when = u595[0].clone();
    v_said = u595[1].clone();
    if rt::is_none(&v_when) {
        let w596 = self::_a_known_day_that_has_gone(&[v_rest.clone(), v_year.clone()])?;
        let u596 = rt::unpack(&w596, 2)?;
        v_when = u596[0].clone();
        v_said = u596[1].clone();
    } else {
        if !rt::is_none(&v_year) {
            let r597: Result<(), rt::Exc> = 't597: {
                v_when = rt::tr!('t597, rt::method(&v_when, "replace", &[], &[("year", v_year.clone())]));
                Ok(())
            };
            if let Err(e597) = r597 {
                if e597.is(&[rt::Kind::ValueError]) {
                    return Ok(V::None);
                } else
                {
                return Err(e597);
                }
            }
            v_said = { let mut s598 = String::new(); rt::push_str(&mut s598, &v_said); s598.push_str(" "); rt::push_str(&mut s598, &v_year); V::from(s598) };
        }
    }
    if rt::is_none(&v_when) {
        return Ok(V::None);
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::gt(&v_when, &v_today)? {
        if !rt::is_none(&v_year) {
            return Ok(V::None);
        }
        let r599: Result<(), rt::Exc> = 't599: {
            v_when = rt::tr!('t599, rt::method(&v_when, "replace", &[], &[("year", rt::tr!('t599, rt::sub(&rt::tr!('t599, rt::getattr(&v_when, "year")), &V::Int(1))))]));
            Ok(())
        };
        if let Err(e599) = r599 {
            if e599.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e599);
            }
        }
    }
    v_days = rt::getattr(&rt::sub(&v_today, &v_when)?, "days")?;
    v_unit = rt::lower(&{ let o600 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 206 /* unit */))?; if rt::truthy(&o600) { o600 } else { rt::k(K + 286 /* days */).clone() } })?;
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok({ let mut s601 = String::new(); s601.push_str("That was today - "); rt::push_str(&mut s601, &v_said); s601.push_str(" is today, so no days ago at all."); V::from(s601) });
    }
    v_count = self::_count_in(&[v_unit.clone(), v_days.clone(), V::None])?;
    if (rt::ge(&v_days, &V::Int(1000))? && rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 300 /* day */).clone()], &[])?)) {
        v_count = { let mut s602 = String::new(); rt::push_format(&mut s602, &v_days, &{ let mut s603 = String::new(); s603.push_str(","); V::from(s603) })?; s602.push_str(" days"); V::from(s602) };
    }
    return Ok({ let mut s604 = String::new(); rt::push_str(&mut s604, &v_count); s604.push_str(" since "); rt::push_str(&mut s604, &v_said); s604.push_str(" - that was a "); rt::push_str(&mut s604, &rt::index(&rt::g(n::G__WEEKDAYS), &rt::method(&v_when, "weekday", &[], &[])?)?); s604.push_str("."); V::from(s604) });
}
static SIG__how_long_ago: rt::Sig = rt::Sig { name: "_how_long_ago", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The next time the day the line names comes round, as a date and how to say it.
pub fn _a_known_day_the_line_names_next(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_eve = V::Undef;
    let mut v_when = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::g(n::G__CHRISTMAS_DAY), rt::k(K + 317 /* \\b */))?, v_text.clone()], &[])?) {
        v_eve = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 330 /* \\beve\\b */).clone(), v_text.clone()], &[])?));
        v_when = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(12), if rt::truthy(&v_eve) { V::Int(24) } else { V::Int(25) }], &[])?;
        if rt::lt(&v_when, &v_today)? {
            v_when = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(12), if rt::truthy(&v_eve) { V::Int(24) } else { V::Int(25) }], &[])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), if rt::truthy(&v_eve) { rt::k(K + 282 /* Christmas Eve */).clone() } else { rt::k(K + 283 /* Christmas */).clone() }]));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 331 /* \\bnew year(?:'s|s')? (?:day|eve)\\b|\\bnew year\\b */).clone(), v_text.clone()], &[])?) {
        v_when = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(1), V::Int(1)], &[])?;
        if rt::lt(&v_when, &v_today)? {
            v_when = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(1), V::Int(1)], &[])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), rt::k(K + 332 /* New Year's Day */).clone()]));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 318 /* \\beaster\\b */).clone(), v_text.clone()], &[])?) {
        v_when = self::_easter_sunday(&[rt::getattr(&v_today, "year")?])?;
        if rt::lt(&v_when, &v_today)? {
            v_when = self::_easter_sunday(&[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), rt::k(K + 333 /* Easter Sunday */).clone()]));
    }
    return Ok(self::_date_the_line_gave(&[v_text.clone()])?);
}
static SIG__a_known_day_the_line_names_next: rt::Sig = rt::Sig { name: "_a_known_day_the_line_names_next", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _a_working_week(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_span = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::method(&rt::strip(&rt::lower(&rt::str(&{ let o605 = v_clean.clone(); if rt::truthy(&o605) { o605 } else { rt::k(K + 5 /*  */).clone() } }))?)?, "strip", &[rt::k(K + 334 /* ?.! */).clone()], &[])?)?], &[])?;
    v_found = rt::method(&rt::g(n::G__WORKING_SHAPE), "fullmatch", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let p606_0 = rt::method(&v_found, "group", &[rt::k(K + 206 /* unit */).clone()], &[])?;
    let p606_1 = rt::method(&v_found, "group", &[rt::k(K + 288 /* week */).clone()], &[])?;
    v_unit = p606_0;
    v_span = p606_1;
    if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 229 /* hour */).clone()], &[])?) && rt::eq_str(&v_span, "week")) {
        return Ok(rt::k(K + 335).clone());
    }
    if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 229 /* hour */).clone()], &[])?) && rt::eq_str(&v_span, "day")) {
        return Ok(rt::k(K + 336).clone());
    }
    if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 300 /* day */).clone()], &[])?) && rt::eq_str(&v_span, "week")) {
        return Ok(rt::k(K + 337).clone());
    }
    return Ok(V::None);
}
static SIG__a_working_week: rt::Sig = rt::Sig { name: "_a_working_week", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The weekdays, or the whole weekends, between tomorrow and the day the line names.
///
/// A bank holiday is not a working day, so the England and Wales calendar comes out of it (the
/// line can say Scotland or Northern Ireland, and then that list is used). Weekends are counted
/// whole: a Saturday whose Sunday is the day itself is not a weekend off before it.
pub fn _working_days_or_weekends_until(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_today = V::Undef;
    let mut v_found = V::Undef;
    let mut v_weekends = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_period = V::Undef;
    let mut v_end = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_span = V::Undef;
    let mut v_count = V::Undef;
    let mut v_first = V::Undef;
    let mut v_where = V::Undef;
    let mut v__ = V::Undef;
    let mut v_holidays = V::Undef;
    let mut v_year = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 338 /* how many (?:working|work|business) days? (?:in|per) a year */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 339).clone());
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 340).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 341).clone());
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 342 /* how many weekends (?:in|per) a year */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 343).clone());
    }
    v_found = { let o607 = rt::method(&rt::g(n::G__WORKING_ASK), "fullmatch", &[v_text.clone()], &[])?; if rt::truthy(&o607) { o607 } else { rt::method(&rt::g(n::G__WORKING_LEFT), "fullmatch", &[v_text.clone()], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_weekends = V::Bool(rt::contains(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 251 /* count */).clone()], &[])?)?, rt::k(K + 344 /* weekend */))?);
    v_rest = rt::strip(&{ let o608 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 315 /* rest */))?; if rt::truthy(&o608) { o608 } else { rt::k(K + 5 /*  */).clone() } })?;
    v_period = { let o609 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 222 /* period */))?; if rt::truthy(&o609) { o609 } else { rt::k(K + 5 /*  */).clone() } };
    if rt::truthy(&v_rest) {
        let w610 = self::_a_known_day_the_line_names_next(&[v_rest.clone()])?;
        let u610 = rt::unpack(&w610, 2)?;
        v_end = u610[0].clone();
        v_said = u610[1].clone();
        if rt::is_none(&v_end) {
            if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 345 /* \\b(?:the\\s+|this\\s+)?(year|month)\\b */).clone(), v_rest.clone(), V::Int(2)], &[])?) {
                return Ok(V::None);
            }
            v_period = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 346 /* \\bmonth\\b */).clone(), v_rest.clone(), V::Int(2)], &[])?) { rt::k(K + 220 /* month */).clone() } else { rt::k(K + 226 /* year */).clone() };
        }
    }
    if (!rt::truthy(&v_rest) || (rt::is_none(&rt::bound(&v_end, "end")?) && rt::truthy(&v_period))) {
        if rt::eq_str(&v_period, "month") {
            v_end = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &rt::floor_div(&rt::getattr(&v_today, "month")?, &V::Int(12))?)?, rt::add(&rt::rem(&rt::getattr(&v_today, "month")?, &V::Int(12))?, &V::Int(1))?, V::Int(1)], &[])?;
            let z611 = rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?;
            rt::isub(&mut v_end, &z611)?;
            v_said = { let mut s612 = String::new(); s612.push_str("the end of "); rt::push_str(&mut s612, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_end, "month")?, &V::Int(1))?)?); V::from(s612) };
        } else {
            v_end = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(12), V::Int(31)], &[])?;
            v_said = { let mut s613 = String::new(); s613.push_str("the end of "); rt::push_str(&mut s613, &rt::getattr(&v_today, "year")?); V::from(s613) };
        }
    }
    v_days = rt::getattr(&rt::sub(&rt::bound(&v_end, "end")?, &v_today)?, "days")?;
    if rt::le(&v_days, &V::Int(0))? {
        return Ok(V::None);
    }
    v_span = V::list({ let mut l614: Vec<V> = Vec::new();
    for x615 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&v_days, &V::Int(1))?], &[])?)? {
    let v_step = x615;
    l614.push(rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", v_step.clone())])?)?);
    }
l614 });
    if rt::truthy(&v_weekends) {
        v_count = rt::b(B::sum, &[rt::generator({ let mut l616: Vec<V> = Vec::new();
        for x617 in rt::iter(&v_span)? {
        let v_day = x617;
        if !(rt::eq(&rt::method(&v_day, "weekday", &[], &[])?, &V::Int(5)) && rt::lt(&rt::add(&v_day, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?)?, &rt::bound(&v_end, "end")?)?) { continue; }
        l616.push(V::Int(1));
        }
l616 })], &[])?;
        if !rt::truthy(&v_count) {
            return Ok({ let mut s618 = String::new(); s618.push_str("There is no whole weekend between today and "); rt::push_str(&mut s618, &rt::bound(&v_said, "said")?); s618.push_str(" - the next Saturday falls on "); rt::push_str(&mut s618, &self::_said_with_a_weekday(&[rt::bound(&v_end, "end")?])?); s618.push_str(" or later."); V::from(s618) });
        }
        v_first = 'n619: {         for x620 in rt::iter(&v_span)? {
        let v_day = x620;
        if !rt::eq(&rt::method(&v_day, "weekday", &[], &[])?, &V::Int(5)) { continue; }
        break 'n619 v_day.clone();
        }
rt::exhausted()? };
        return Ok({ let mut s621 = String::new(); rt::push_str(&mut s621, &v_count); s621.push_str(" weekend"); rt::push_str(&mut s621, &if rt::eq(&v_count, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s621.push_str(" until "); rt::push_str(&mut s621, &rt::bound(&v_said, "said")?); s621.push_str(", the first starting on "); rt::push_str(&mut s621, &self::_said_with_a_weekday(&[v_first.clone()])?); s621.push_str("."); V::from(s621) });
    }
    let w623 = self::_bank_where(&[{ let o622 = v_rest.clone(); if rt::truthy(&o622) { o622 } else { v_text.clone() } }])?;
    let u623 = rt::unpack(&w623, 2)?;
    v_where = u623[0].clone();
    v__ = u623[1].clone();
    v_holidays = rt::b(B::set, &[], &[])?;
    'l627: for x624 in rt::iter(&rt::bit_or(&V::set({ let mut t625 = rt::Set::default();
    for x626 in rt::iter(&v_span)? {
    let v_day = x626;
    let y625 = rt::getattr(&v_day, "year")?;
    rt::set_put(&mut t625, y625)?;
    }
t625 }), &rt::set(vec![rt::getattr(&rt::bound(&v_end, "end")?, "year")?])?)?)? {
        v_year = x624;
        let z628 = V::set({ let mut t629 = rt::Set::default();
        for x630 in rt::iter(&self::_bank_holidays(&[v_year.clone(), v_where.clone()])?)? {
        let u631 = rt::unpack(&x630, 2)?;
        let v__name = u631[0].clone();
        let v_day = u631[1].clone();
        let y629 = v_day.clone();
        rt::set_put(&mut t629, y629)?;
        }
t629 });
        rt::ior(&mut v_holidays, &z628)?;
    }
    v_count = rt::b(B::sum, &[rt::generator({ let mut l632: Vec<V> = Vec::new();
    for x633 in rt::iter(&v_span)? {
    let v_day = x633;
    if !(rt::lt(&rt::method(&v_day, "weekday", &[], &[])?, &V::Int(5))? && !rt::contains(&v_holidays, &v_day)?) { continue; }
    l632.push(V::Int(1));
    }
l632 })], &[])?;
    return Ok({ let mut s634 = String::new(); rt::push_str(&mut s634, &v_count); s634.push_str(" working days until "); rt::push_str(&mut s634, &rt::bound(&v_said, "said")?); s634.push_str(", out of "); rt::push_str(&mut s634, &v_days); s634.push_str(" days in all."); V::from(s634) });
}
static SIG__working_days_or_weekends_until: rt::Sig = rt::Sig { name: "_working_days_or_weekends_until", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The last time a day the bot knows came round, for a count backwards.
///
/// "How long ago was Christmas" names a fixed date, so it can be counted the same way as a date
/// the line gives. Easter moves, so it is worked out from its own rule. A year in the line
/// ("Christmas 2019") is that year's Christmas, not the last one.
pub fn _a_known_day_that_has_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_year = a[1].clone();
    let mut v_today = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_named = V::Undef;
    let mut v_when = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_tail = if rt::truthy(&v_year) { { let mut s635 = String::new(); s635.push_str(" "); rt::push_str(&mut s635, &v_year); V::from(s635) } } else { rt::k(K + 5 /*  */).clone() };
    v_named = rt::b(B::re_search, &[rt::add(&rt::g(n::G__CHRISTMAS_DAY), rt::k(K + 317 /* \\b */))?, v_text.clone()], &[])?;
    if rt::truthy(&v_named) {
        v_when = rt::b(B::datetime_date, &[{ let o636 = v_year.clone(); if rt::truthy(&o636) { o636 } else { rt::getattr(&v_today, "year")? } }, V::Int(12), V::Int(25)], &[])?;
        if (rt::is_none(&v_year) && rt::gt(&v_when, &v_today)?) {
            v_when = rt::b(B::datetime_date, &[rt::sub(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(12), V::Int(25)], &[])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), { let mut s637 = String::new(); s637.push_str("Christmas Day"); rt::push_str(&mut s637, &v_tail); V::from(s637) }]));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 331 /* \\bnew year(?:'s|s')? (?:day|eve)\\b|\\bnew year\\b */).clone(), v_text.clone()], &[])?) {
        v_when = rt::b(B::datetime_date, &[{ let o638 = v_year.clone(); if rt::truthy(&o638) { o638 } else { rt::getattr(&v_today, "year")? } }, V::Int(1), V::Int(1)], &[])?;
        if (rt::is_none(&v_year) && rt::gt(&v_when, &v_today)?) {
            v_when = rt::b(B::datetime_date, &[rt::sub(&rt::getattr(&v_today, "year")?, &V::Int(1))?, V::Int(1), V::Int(1)], &[])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), { let mut s639 = String::new(); s639.push_str("New Year's Day"); rt::push_str(&mut s639, &v_tail); V::from(s639) }]));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 347 /* \\beaster (?:sunday|day)\\b|\\beaster\\b */).clone(), v_text.clone()], &[])?) {
        v_when = self::_easter_sunday(&[{ let o640 = v_year.clone(); if rt::truthy(&o640) { o640 } else { rt::getattr(&v_today, "year")? } }])?;
        if (rt::is_none(&v_year) && rt::gt(&v_when, &v_today)?) {
            v_when = self::_easter_sunday(&[rt::sub(&rt::getattr(&v_today, "year")?, &V::Int(1))?])?;
        }
        return Ok(V::tuple(vec![v_when.clone(), { let mut s641 = String::new(); s641.push_str("Easter Sunday"); rt::push_str(&mut s641, &v_tail); V::from(s641) }]));
    }
    return Ok(rt::k(K + 223).clone());
}
static SIG__a_known_day_that_has_gone: rt::Sig = rt::Sig { name: "_a_known_day_that_has_gone", params: &["text", "year"], positional: 2, vararg: false, kwarg: false };

/// When Easter and the days around it fall, only when the line asks for the date.
///
/// "When is Easter" is a date question; "what should I cook for Easter" is a cooking one.
/// "Is Easter late this year" asks where the date falls rather than for the day itself, so it
/// gets the day and the judgement together: Easter can fall anywhere from 22 March to 25 April,
/// and "late" means nothing without that range. The whole cleaned line has to be the date
/// question, so a mention in passing never counts. Because the day moves, it is worked out from
/// the rule each time rather than typed in.
pub fn _days_until_easter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_offset = V::Undef;
    let mut v_name = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_waiting = V::Undef;
    let mut v_judging = V::Undef;
    let mut v_counting = V::Undef;
    let mut v_where = V::Undef;
    let mut v_year = V::Undef;
    let mut v_named = V::Undef;
    let mut v_today = V::Undef;
    let mut v_day = V::Undef;
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    let mut v_span = V::Undef;
    let mut v_tense = V::Undef;
    let mut v_sense = V::Undef;
    let mut v_days = V::Undef;
    let mut v_ago = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    'l643: for x642 in rt::iter(&rt::g(n::G__EASTER_OFFSETS))? {
        let w644 = x642;
        let u644 = rt::unpack(&w644, 3)?;
        v_subject = u644[0].clone();
        v_offset = u644[1].clone();
        v_name = u644[2].clone();
        v_asked = { let mut s645 = String::new(); s645.push_str("(?:(?:"); rt::push_str(&mut s645, &rt::g(n::G__ASK_DATE)); s645.push_str(")\\s+(?:the\\s+)?(?:"); rt::push_str(&mut s645, &v_subject); s645.push_str(")(?:\\s+(?:start|starts|begin|begins))?|(?:"); rt::push_str(&mut s645, &v_subject); s645.push_str(")\\s+(?:date|dates|20\\d{2}))"); V::from(s645) };
        v_waiting = { let mut s646 = String::new(); s646.push_str("(?:how many |how long |how much longer )?(?:days?|weeks?|sleeps?) (?:is it |are there |left |to go |still )?(?:until|till|to|before) (?:the\\s+)?(?:"); rt::push_str(&mut s646, &v_subject); s646.push_str(")"); V::from(s646) };
        v_judging = { let mut s647 = String::new(); s647.push_str("(?:(?:is|was|will)|(?:"); rt::push_str(&mut s647, &rt::g(n::G__ASK_DATE)); s647.push_str("))\\s*(?:the\\s+)?(?:"); rt::push_str(&mut s647, &v_subject); s647.push_str(")\\s+(?:going to be\\s+)?(?:(?:next year|this year|next easter|this easter|(?:in )?20\\d{2})\\s+)?(?:(?:early|late)\\s+or\\s+(?:early|late)|early|late|on the early side|on the late side)"); V::from(s647) };
        v_counting = V::Bool(rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&v_waiting, &rt::g(n::G__DATE_TAIL))?, v_text.clone()], &[])?));
        v_where = V::Bool(rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&v_judging, &rt::g(n::G__DATE_TAIL))?, v_text.clone()], &[])?));
        if (!rt::truthy(&v_counting) && !rt::truthy(&v_where) && !rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&v_asked, &rt::g(n::G__DATE_TAIL))?, v_text.clone()], &[])?)) {
            continue 'l643;
        }
        let w648 = self::_feast_year(&[v_text.clone()])?;
        let u648 = rt::unpack(&w648, 3)?;
        v_year = u648[0].clone();
        v_named = u648[1].clone();
        v_today = u648[2].clone();
        v_day = rt::add(&self::_easter_sunday(&[v_year.clone()])?, &rt::b(B::datetime_timedelta, &[], &[("days", v_offset.clone())])?)?;
        if (rt::lt(&v_day, &v_today)? && !rt::truthy(&v_named) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 348 /* \\bthis (?:year|easter)\\b */).clone(), v_text.clone()], &[])?)) {
            v_day = rt::add(&self::_easter_sunday(&[rt::add(&v_year, &V::Int(1))?])?, &rt::b(B::datetime_timedelta, &[], &[("days", v_offset.clone())])?)?;
        }
        v_said = { let mut s649 = String::new(); rt::push_str(&mut s649, &rt::getattr(&v_day, "day")?); s649.push_str(" "); rt::push_str(&mut s649, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_day, "month")?, &V::Int(1))?)?); V::from(s649) };
        if rt::truthy(&v_where) {
            v_first = rt::add(&rt::b(B::datetime_date, &[rt::getattr(&v_day, "year")?, V::Int(3), V::Int(22)], &[])?, &rt::b(B::datetime_timedelta, &[], &[("days", v_offset.clone())])?)?;
            v_last = rt::add(&rt::b(B::datetime_date, &[rt::getattr(&v_day, "year")?, V::Int(4), V::Int(25)], &[])?, &rt::b(B::datetime_timedelta, &[], &[("days", v_offset.clone())])?)?;
            v_span = { let mut s650 = String::new(); rt::push_str(&mut s650, &rt::getattr(&v_first, "day")?); s650.push_str(" "); rt::push_str(&mut s650, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_first, "month")?, &V::Int(1))?)?); s650.push_str(" to "); rt::push_str(&mut s650, &rt::getattr(&v_last, "day")?); s650.push_str(" "); rt::push_str(&mut s650, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_last, "month")?, &V::Int(1))?)?); V::from(s650) };
            v_tense = if rt::lt(&v_day, &v_today)? { rt::k(K + 349 /* was */).clone() } else { rt::k(K + 350 /* is */).clone() };
            if rt::le(&v_day, &rt::add(&v_first, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(9))])?)?)? {
                v_sense = rt::k(K + 351 /* early */).clone();
            } else {
                if rt::ge(&v_day, &rt::sub(&v_last, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(9))])?)?)? {
                    v_sense = rt::k(K + 352 /* late */).clone();
                } else {
                    return Ok({ let mut s651 = String::new(); rt::push_str(&mut s651, &v_name); s651.push_str(" "); rt::push_str(&mut s651, &v_tense); s651.push_str(" on "); rt::push_str(&mut s651, &v_said); s651.push_str(", which is about the middle of the range it can fall in ("); rt::push_str(&mut s651, &v_span); s651.push_str(") - neither early nor late."); V::from(s651) });
                }
            }
            return Ok({ let mut s652 = String::new(); rt::push_str(&mut s652, &v_name); s652.push_str(" "); rt::push_str(&mut s652, &v_tense); s652.push_str(" on "); rt::push_str(&mut s652, &v_said); s652.push_str(", which is "); rt::push_str(&mut s652, &v_sense); s652.push_str(": it can fall anywhere from "); rt::push_str(&mut s652, &v_span); s652.push_str("."); V::from(s652) });
        }
        if (rt::truthy(&v_counting) && !rt::truthy(&v_named) && rt::ge(&v_day, &v_today)?) {
            v_days = rt::getattr(&rt::sub(&v_day, &v_today)?, "days")?;
            if rt::eq(&v_days, &V::Int(0)) {
                return Ok({ let mut s653 = String::new(); rt::push_str(&mut s653, &v_name); s653.push_str(" is today."); V::from(s653) });
            }
            return Ok({ let mut s654 = String::new(); rt::push_str(&mut s654, &v_days); s654.push_str(" days until "); rt::push_str(&mut s654, &v_name); s654.push_str("."); V::from(s654) });
        }
        if rt::truthy(&v_named) {
            return Ok({ let mut s655 = String::new(); rt::push_str(&mut s655, &v_name); s655.push_str(" is on "); rt::push_str(&mut s655, &v_said); s655.push_str(" "); rt::push_str(&mut s655, &rt::getattr(&v_day, "year")?); s655.push_str("."); V::from(s655) });
        }
        v_days = rt::getattr(&rt::sub(&v_day, &v_today)?, "days")?;
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s656 = String::new(); rt::push_str(&mut s656, &v_name); s656.push_str(" is today."); V::from(s656) });
        }
        if rt::lt(&v_days, &V::Int(0))? {
            v_ago = rt::neg(&v_days)?;
            return Ok({ let mut s657 = String::new(); rt::push_str(&mut s657, &v_name); s657.push_str(" this year was on "); rt::push_str(&mut s657, &v_said); s657.push_str(", "); rt::push_str(&mut s657, &v_ago); s657.push_str(" day"); rt::push_str(&mut s657, &if rt::eq(&v_ago, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s657.push_str(" ago."); V::from(s657) });
        }
        return Ok({ let mut s658 = String::new(); rt::push_str(&mut s658, &v_name); s658.push_str(" is on "); rt::push_str(&mut s658, &v_said); s658.push_str(", "); rt::push_str(&mut s658, &v_days); s658.push_str(" days away."); V::from(s658) });
    }
    return Ok(V::None);
}
static SIG__days_until_easter: rt::Sig = rt::Sig { name: "_days_until_easter", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The nth weekday of a month: Father's Day is the third Sunday in June.
pub fn _nth_weekday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_weekday = a[2].clone();
    let mut v_nth = a[3].clone();
    let mut v_day = V::Undef;
    v_day = rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), V::Int(1)], &[])?;
    let z659 = rt::b(B::datetime_timedelta, &[], &[("days", rt::rem(&rt::sub(&v_weekday, &rt::method(&v_day, "weekday", &[], &[])?)?, &V::Int(7))?)])?;
    rt::iadd(&mut v_day, &z659)?;
    return Ok(rt::add(&v_day, &rt::b(B::datetime_timedelta, &[], &[("days", rt::mul(&V::Int(7), &rt::sub(&v_nth, &V::Int(1))?)?)])?)?);
}
static SIG__nth_weekday: rt::Sig = rt::Sig { name: "_nth_weekday", params: &["year", "month", "weekday", "nth"], positional: 4, vararg: false, kwarg: false };

/// When one of the days above falls: "when is mothers day", "how many days until halloween".
///
/// The whole cleaned line has to be the date question for that day, so "what do i write in a
/// mothers day card" and "do bank holidays count towards my holiday" never land here. A year in
/// the line is answered with that year's date; without one, a day that has already gone this year
/// is answered as next year's, the way the Christmas countdown does it.
pub fn _named_day_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_name = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_waiting = V::Undef;
    let mut v_counting = V::Undef;
    let mut v_year = V::Undef;
    let mut v_named_year = V::Undef;
    let mut v_today = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    'l661: for x660 in rt::iter(&rt::g(n::G__NAMED_DAYS))? {
        let w662 = x660;
        let u662 = rt::unpack(&w662, 4)?;
        v_words = u662[0].clone();
        v_rule = u662[1].clone();
        v_name = u662[2].clone();
        v_extra = u662[3].clone();
        v_subject = rt::method(rt::k(K + 353 /* | */), "join", &[v_words.clone()], &[])?;
        v_asked = { let mut s663 = String::new(); s663.push_str("(?:"); rt::push_str(&mut s663, &rt::g(n::G__ASK_DATE)); s663.push_str(")\\s+(?:the\\s+)?(?:"); rt::push_str(&mut s663, &v_subject); s663.push_str(")"); V::from(s663) };
        v_waiting = { let mut s664 = String::new(); s664.push_str("(?:how many |how long )?(?:days?|weeks?|sleeps?) (?:is it |are there |left |to go )?(?:until|till|to|before) (?:the\\s+)?(?:"); rt::push_str(&mut s664, &v_subject); s664.push_str(")"); V::from(s664) };
        v_counting = V::Bool(rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&v_waiting, &rt::g(n::G__DATE_TAIL))?, v_text.clone()], &[])?));
        if (!rt::truthy(&v_counting) && !rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&v_asked, &rt::g(n::G__DATE_TAIL))?, v_text.clone()], &[])?)) {
            continue 'l661;
        }
        let w665 = self::_feast_year(&[v_text.clone()])?;
        let u665 = rt::unpack(&w665, 3)?;
        v_year = u665[0].clone();
        v_named_year = u665[1].clone();
        v_today = u665[2].clone();
        if rt::eq_str(&rt::index(&v_rule, &V::Int(0))?, "fixed") {
            v_when = rt::b(B::datetime_date, &[v_year.clone(), rt::index(&v_rule, &V::Int(1))?, rt::index(&v_rule, &V::Int(2))?], &[])?;
        } else {
            if rt::eq_str(&rt::index(&v_rule, &V::Int(0))?, "easter") {
                v_when = rt::add(&self::_easter_sunday(&[v_year.clone()])?, &rt::b(B::datetime_timedelta, &[], &[("days", rt::index(&v_rule, &V::Int(1))?)])?)?;
            } else {
                v_when = self::_nth_weekday(&[v_year.clone(), rt::index(&v_rule, &V::Int(1))?, rt::index(&v_rule, &V::Int(2))?, rt::index(&v_rule, &V::Int(3))?])?;
            }
        }
        if (rt::lt(&v_when, &v_today)? && !rt::truthy(&v_named_year) && !rt::contains(&v_text, rt::k(K + 355 /* this year */))?) {
            if rt::eq_str(&rt::index(&v_rule, &V::Int(0))?, "fixed") {
                v_when = rt::b(B::datetime_date, &[rt::add(&v_year, &V::Int(1))?, rt::index(&v_rule, &V::Int(1))?, rt::index(&v_rule, &V::Int(2))?], &[])?;
            } else {
                if rt::eq_str(&rt::index(&v_rule, &V::Int(0))?, "easter") {
                    v_when = rt::add(&self::_easter_sunday(&[rt::add(&v_year, &V::Int(1))?])?, &rt::b(B::datetime_timedelta, &[], &[("days", rt::index(&v_rule, &V::Int(1))?)])?)?;
                } else {
                    v_when = self::_nth_weekday(&[rt::add(&v_year, &V::Int(1))?, rt::index(&v_rule, &V::Int(1))?, rt::index(&v_rule, &V::Int(2))?, rt::index(&v_rule, &V::Int(3))?])?;
                }
            }
        }
        v_said = { let mut s666 = String::new(); rt::push_str(&mut s666, &rt::getattr(&v_when, "day")?); s666.push_str(" "); rt::push_str(&mut s666, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); V::from(s666) };
        if rt::truthy(&v_named_year) {
            return Ok({ let mut s667 = String::new(); rt::push_str(&mut s667, &v_name); s667.push_str(" is on "); rt::push_str(&mut s667, &v_said); s667.push_str(" "); rt::push_str(&mut s667, &rt::getattr(&v_when, "year")?); s667.push_str("."); rt::push_str(&mut s667, &v_extra); V::from(s667) });
        }
        v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s668 = String::new(); rt::push_str(&mut s668, &v_name); s668.push_str(" is today."); rt::push_str(&mut s668, &v_extra); V::from(s668) });
        }
        if rt::truthy(&v_counting) {
            return Ok({ let mut s669 = String::new(); rt::push_str(&mut s669, &v_days); s669.push_str(" days until "); rt::push_str(&mut s669, &v_name); s669.push_str("."); V::from(s669) });
        }
        if rt::lt(&v_days, &V::Int(0))? {
            return Ok({ let mut s670 = String::new(); rt::push_str(&mut s670, &v_name); s670.push_str(" this year was on "); rt::push_str(&mut s670, &v_said); s670.push_str(", "); rt::push_str(&mut s670, &rt::neg(&v_days)?); s670.push_str(" days ago."); rt::push_str(&mut s670, &v_extra); V::from(s670) });
        }
        return Ok({ let mut s671 = String::new(); rt::push_str(&mut s671, &v_name); s671.push_str(" is on "); rt::push_str(&mut s671, &v_said); s671.push_str(", "); rt::push_str(&mut s671, &v_days); s671.push_str(" days away."); rt::push_str(&mut s671, &v_extra); V::from(s671) });
    }
    return Ok(V::None);
}
static SIG__named_day_date: rt::Sig = rt::Sig { name: "_named_day_date", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The countdown to a bare month, a season, or New Year, or None.
///
/// The count is to the first day of what was named - December starts on 1 December, summer on
/// 1 June - and it is said in the unit the line asked for, the same way the Christmas countdown
/// replies in weeks when it is asked in weeks. A month or season that has already started this
/// year counts to the next turn of it, because "how many days until december" asked on the 4th
/// of December is about the next December and not about a date three days behind.
pub fn _days_until_a_month_or_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_today = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_eve = V::Undef;
    let mut v_when = V::Undef;
    let mut v_days = V::Undef;
    let mut v_name = V::Undef;
    let mut v_said = V::Undef;
    let mut v_after = V::Undef;
    let mut v_words = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_last_month = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_year_said = V::Undef;
    let mut v_year = V::Undef;
    let mut v_next_year = V::Undef;
    let mut v_label = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_found = rt::b(B::re_fullmatch, &[rt::g(n::G__COUNT_ASK), v_text.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&{ let o673 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 315 /* rest */))?; if rt::truthy(&o673) { o673 } else { { let o672 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 314 /* rest2 */))?; if rt::truthy(&o672) { o672 } else { rt::k(K + 5 /*  */).clone() } } } })?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 356 /* ^(?:the|my|our)\\s+ */).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 357 /* \\s+(?:please|then|now|exactly|roughly|again|yet)$ */).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 358).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 359).clone(), v_rest.clone(), V::Int(2)], &[])?)) {
        return Ok(V::None);
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_unit = rt::lower(&{ let o674 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 206 /* unit */))?; if rt::truthy(&o674) { o674 } else { rt::k(K + 286 /* days */).clone() } })?;
    if rt::contains(&rt::g(n::G__THE_TURN_OF_THE_YEAR), &v_rest)? {
        v_eve = V::Bool(rt::contains(&v_rest, rt::k(K + 360 /* eve */))?);
        v_when = if rt::truthy(&v_eve) { rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(12), V::Int(31)], &[])? } else { rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, V::Int(1), V::Int(1)], &[])? };
        if rt::lt(&v_when, &v_today)? {
            v_when = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_when, "year")?, &V::Int(1))?, rt::getattr(&v_when, "month")?, rt::getattr(&v_when, "day")?], &[])?;
        }
        v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
        v_name = if rt::truthy(&v_eve) { rt::k(K + 361 /* New Year's Eve */).clone() } else { rt::k(K + 332 /* New Year's Day */).clone() };
        v_said = { let mut s675 = String::new(); rt::push_str(&mut s675, &rt::getattr(&v_when, "day")?); s675.push_str(" "); rt::push_str(&mut s675, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); V::from(s675) };
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s676 = String::new(); rt::push_str(&mut s676, &v_name); s676.push_str(" is today, "); rt::push_str(&mut s676, &v_said); s676.push_str("."); V::from(s676) });
        }
        v_after = if !rt::truthy(&v_eve) { rt::k(K + 362 /*  New Year's Eve is the night before it. */).clone() } else { rt::k(K + 5 /*  */).clone() };
        return Ok({ let mut s677 = String::new(); rt::push_str(&mut s677, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_when.clone()])?); s677.push_str(" until "); rt::push_str(&mut s677, &v_name); s677.push_str(" - it is "); rt::push_str(&mut s677, &v_said); s677.push_str("."); rt::push_str(&mut s677, &v_after); V::from(s677) });
    }
    'l679: for x678 in rt::iter(&rt::g(n::G__SEASONS))? {
        let w680 = x678;
        let u680 = rt::unpack(&w680, 3)?;
        v_words = u680[0].clone();
        let w681 = u680[1].clone();
        let u681 = rt::unpack(&w681, 2)?;
        v_month = u681[0].clone();
        v_day = u681[1].clone();
        v_last_month = u680[2].clone();
        if !rt::contains(&v_words, &v_rest)? {
            continue 'l679;
        }
        v_start = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, v_month.clone(), v_day.clone()], &[])?;
        v_end = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, v_last_month.clone(), rt::index(&rt::g(n::G_MONTHS), &rt::lower(&rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&v_last_month, &V::Int(1))?)?)?)?], &[])?;
        if rt::lt(&v_end, &v_start)? {
            v_end = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, v_last_month.clone(), rt::index(&rt::g(n::G_MONTHS), &rt::lower(&rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&v_last_month, &V::Int(1))?)?)?)?], &[])?;
        }
        v_name = rt::method(&v_rest, "capitalize", &[], &[])?;
        if { let c682_0 = v_start.clone(); let c682_1 = v_today.clone(); rt::le(&c682_0, &c682_1)? && { let c682_2 = v_end.clone(); rt::le(&c682_1, &c682_2)? } } {
            return Ok({ let mut s683 = String::new(); rt::push_str(&mut s683, &v_name); s683.push_str(" is here now - it runs to the end of "); rt::push_str(&mut s683, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_end, "month")?, &V::Int(1))?)?); s683.push_str(". The next one starts on "); rt::push_str(&mut s683, &rt::getattr(&v_start, "day")?); s683.push_str(" "); rt::push_str(&mut s683, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_start, "month")?, &V::Int(1))?)?); s683.push_str(" next year."); V::from(s683) });
        }
        if rt::lt(&v_start, &v_today)? {
            v_start = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, v_month.clone(), v_day.clone()], &[])?;
        }
        v_days = rt::getattr(&rt::sub(&v_start, &v_today)?, "days")?;
        return Ok({ let mut s684 = String::new(); rt::push_str(&mut s684, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_start.clone()])?); s684.push_str(" until "); rt::push_str(&mut s684, &v_name); s684.push_str(" - it starts on "); rt::push_str(&mut s684, &rt::getattr(&v_start, "day")?); s684.push_str(" "); rt::push_str(&mut s684, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_start, "month")?, &V::Int(1))?)?); s684.push_str("."); V::from(s684) });
    }
    v_year_said = rt::b(B::re_fullmatch, &[rt::k(K + 363 /* (?:(?:the\\s+)?year\\s+)?(20\\d{2}|21\\d{2}) */).clone(), v_rest.clone()], &[])?;
    if rt::truthy(&v_year_said) {
        v_year = rt::b(B::int, &[rt::method(&v_year_said, "group", &[V::Int(1)], &[])?], &[])?;
        v_when = rt::b(B::datetime_date, &[v_year.clone(), V::Int(1), V::Int(1)], &[])?;
        if rt::le(&v_when, &v_today)? {
            return Ok(V::None);
        }
        v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
        return Ok({ let mut s685 = String::new(); rt::push_str(&mut s685, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_when.clone()])?); s685.push_str(" until "); rt::push_str(&mut s685, &v_year); s685.push_str(" - it starts on "); rt::push_str(&mut s685, &rt::getattr(&v_when, "day")?); s685.push_str(" "); rt::push_str(&mut s685, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); s685.push_str(" "); rt::push_str(&mut s685, &v_year); s685.push_str("."); V::from(s685) });
    }
    v_month = self::_month_number(&[v_rest.clone()])?;
    if (rt::is_none(&v_month) && rt::contains(&V::list({ let mut l686: Vec<V> = Vec::new();
    for x687 in rt::iter(&rt::g(n::G__MONTHS_SAID))? {
    let v_name = x687;
    l686.push(rt::slice(&v_name, &V::None, &V::Int(3), &V::None)?);
    }
l686 }), &v_rest)?) {
        v_month = rt::add(&rt::method(&V::list({ let mut l688: Vec<V> = Vec::new();
        for x689 in rt::iter(&rt::g(n::G__MONTHS_SAID))? {
        let v_name = x689;
        l688.push(rt::slice(&v_name, &V::None, &V::Int(3), &V::None)?);
        }
l688 }), "index", &[v_rest.clone()], &[])?, &V::Int(1))?;
    }
    if rt::is_none(&v_month) {
        return Ok(V::None);
    }
    v_when = rt::b(B::datetime_date, &[rt::getattr(&v_today, "year")?, v_month.clone(), V::Int(1)], &[])?;
    v_next_year = V::Bool(false);
    if rt::lt(&v_when, &v_today)? {
        v_when = rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, v_month.clone(), V::Int(1)], &[])?;
        v_next_year = V::Bool(true);
    }
    v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
    v_label = rt::add(&rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&v_month, &V::Int(1))?)?, &if rt::truthy(&v_next_year) { rt::k(K + 364 /*  next year */).clone() } else { rt::k(K + 5 /*  */).clone() })?;
    return Ok({ let mut s690 = String::new(); rt::push_str(&mut s690, &self::_count_in(&[v_unit.clone(), v_days.clone(), v_when.clone()])?); s690.push_str(" until "); rt::push_str(&mut s690, &v_label); s690.push_str(" - it starts on "); rt::push_str(&mut s690, &rt::getattr(&v_when, "day")?); s690.push_str(" "); rt::push_str(&mut s690, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); rt::push_str(&mut s690, &if rt::truthy(&v_next_year) { rt::add(rt::k(K + 7 /*   */), &rt::str(&rt::getattr(&v_when, "year")?))? } else { rt::k(K + 5 /*  */).clone() }); s690.push_str("."); V::from(s690) });
}
static SIG__days_until_a_month_or_season: rt::Sig = rt::Sig { name: "_days_until_a_month_or_season", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// 24 -> "24th", 1 -> "1st", 22 -> "22nd".
pub fn _ordinal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    if { let c691_0 = V::Int(11); let c691_1 = rt::rem(&v_number, &V::Int(100))?; rt::le(&c691_0, &c691_1)? && { let c691_2 = V::Int(13); rt::le(&c691_1, &c691_2)? } } {
        return Ok({ let mut s692 = String::new(); rt::push_str(&mut s692, &v_number); s692.push_str("th"); V::from(s692) });
    }
    return Ok({ let mut s693 = String::new(); rt::push_str(&mut s693, &v_number); rt::push_str(&mut s693, &if rt::lt(&rt::rem(&v_number, &V::Int(10))?, &V::Int(4))? { rt::index(rt::k(K + 365), &rt::rem(&rt::b(B::min, &[rt::rem(&v_number, &V::Int(10))?, V::Int(4)], &[])?, &V::Int(4))?)? } else { rt::k(K + 366 /* th */).clone() }); V::from(s693) });
}
static SIG__ordinal: rt::Sig = rt::Sig { name: "_ordinal", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// The weekday a date falls on: "what day is the 24th of december".
///
/// Only the whole line counts, so "i get paid on the 24th" stays a plan. A line that names a
/// weekday as well ("is the 24th a friday") is a yes or no question and is left alone, as is a
/// line asking how many days it is until a date, which the countdown answers.
pub fn _the_weekday_of_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_today = V::Undef;
    let mut v_said = V::Undef;
    let mut v_backwards = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_year_said = V::Undef;
    let mut v_year_found = V::Undef;
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_when = V::Undef;
    let mut v_years_back = V::Undef;
    let mut v_guess = V::Undef;
    let mut v_days = V::Undef;
    let mut v_ago = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_this_month = V::Undef;
    let mut v_step = V::Undef;
    let mut v_shift = V::Undef;
    let mut v_year = V::Undef;
    let mut v_next_month = V::Undef;
    let mut v_next_year = V::Undef;
    let mut v_following = V::Undef;
    let mut v_said_next = V::Undef;
    let mut v_month_said = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_said = rt::b(B::re_match, &[rt::k(K + 367).clone(), v_text.clone()], &[])?;
    if !rt::truthy(&v_said) {
        v_said = rt::b(B::re_match, &[rt::k(K + 368 /* ^what\\s+day\\s+does\\s+(?:the\\s+)? */).clone(), v_text.clone()], &[])?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_backwards = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 369 /* \\bwas\\b */).clone(), rt::method(&v_said, "group", &[V::Int(0)], &[])?], &[])?));
    v_rest = rt::strip(&rt::slice(&v_text, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 370 /* \\s+(?:fall|falls|land|lands)\\s+on$ */).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[])?;
    v_year_said = V::None;
    v_year_found = rt::b(B::re_search, &[rt::k(K + 371 /* \\s+(?:in\\s+)?(20\\d{2})$ */).clone(), v_rest.clone()], &[])?;
    if rt::truthy(&v_year_found) {
        v_year_said = rt::b(B::int, &[rt::method(&v_year_found, "group", &[V::Int(1)], &[])?], &[])?;
        v_rest = rt::strip(&rt::slice(&v_rest, &V::None, &rt::method(&v_year_found, "start", &[], &[])?, &V::None)?)?;
    }
    v_rest = rt::b(B::re_sub, &[rt::k(K + 372 /* \\s+(?:this|next)\\s+year$ */).clone(), rt::k(K + 5 /*  */).clone(), v_rest.clone()], &[])?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G__SAYS_WEEKDAY), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = { let o695 = rt::b(B::re_fullmatch, &[{ let mut s696 = String::new(); s696.push_str("(\\d{1,2})(?:st|nd|rd|th)?\\s+(?:of\\s+)?("); rt::push_str(&mut s696, &rt::g(n::G__MONTHS_OR)); s696.push_str(")"); V::from(s696) }, v_rest.clone()], &[])?; if rt::truthy(&o695) { o695 } else { rt::b(B::re_fullmatch, &[{ let mut s694 = String::new(); s694.push_str("("); rt::push_str(&mut s694, &rt::g(n::G__MONTHS_OR)); s694.push_str(")\\s+(\\d{1,2})(?:st|nd|rd|th)?"); V::from(s694) }, v_rest.clone()], &[])? } };
    if rt::truthy(&v_found) {
        let p697_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        let p697_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
        v_first = p697_0;
        v_second = p697_1;
        let w698 = if rt::truthy(&rt::method(&v_first, "isdigit", &[], &[])?) { V::tuple(vec![rt::b(B::int, &[v_first.clone()], &[])?, v_second.clone()]) } else { V::tuple(vec![rt::b(B::int, &[v_second.clone()], &[])?, v_first.clone()]) };
        let u698 = rt::unpack(&w698, 2)?;
        v_day = u698[0].clone();
        v_month = u698[1].clone();
        if rt::is_none(&self::_month_number(&[v_month.clone()])?) {
            return Ok(V::None);
        }
        if rt::truthy(&v_year_said) {
            let r699: Result<(), rt::Exc> = 't699: {
                v_when = rt::tr!('t699, rt::b(B::datetime_date, &[v_year_said.clone(), rt::tr!('t699, self::_month_number(&[v_month.clone()])), v_day.clone()], &[]));
                Ok(())
            };
            if let Err(e699) = r699 {
                if e699.is(&[rt::Kind::ValueError]) {
                    return Ok(V::None);
                } else
                {
                return Err(e699);
                }
            }
            return Ok({ let mut s700 = String::new(); rt::push_str(&mut s700, &rt::getattr(&v_when, "day")?); s700.push_str(" "); rt::push_format(&mut s700, &v_when, &{ let mut s701 = String::new(); s701.push_str("%B"); V::from(s701) })?; s700.push_str(" "); rt::push_str(&mut s700, &rt::getattr(&v_when, "year")?); s700.push_str(" is a "); rt::push_format(&mut s700, &v_when, &{ let mut s702 = String::new(); s702.push_str("%A"); V::from(s702) })?; s700.push_str("."); V::from(s700) });
        }
        if rt::truthy(&v_backwards) {
            v_when = V::None;
            'l704: for x703 in rt::iter(&rt::b(B::range, &[V::Int(2)], &[])?)? {
                v_years_back = x703;
                let r705: Result<(), rt::Exc> = 't705: {
                    v_guess = rt::tr!('t705, rt::b(B::datetime_date, &[rt::tr!('t705, rt::sub(&rt::tr!('t705, rt::getattr(&v_today, "year")), &v_years_back)), rt::tr!('t705, self::_month_number(&[v_month.clone()])), v_day.clone()], &[]));
                    Ok(())
                };
                if let Err(e705) = r705 {
                    if e705.is(&[rt::Kind::ValueError]) {
                        continue 'l704;
                    } else
                    {
                    return Err(e705);
                    }
                }
                if rt::le(&v_guess, &v_today)? {
                    v_when = v_guess.clone();
                    break 'l704;
                }
            }
        } else {
            v_when = self::_day_in_a_month(&[v_day.clone(), self::_month_number(&[v_month.clone()])?, v_today.clone()])?;
        }
        if rt::is_none(&v_when) {
            return Ok(V::None);
        }
        v_days = rt::getattr(&rt::sub(&v_when, &v_today)?, "days")?;
        if rt::lt(&v_days, &V::Int(0))? {
            v_ago = rt::neg(&v_days)?;
            return Ok({ let mut s706 = String::new(); rt::push_str(&mut s706, &rt::getattr(&v_when, "day")?); s706.push_str(" "); rt::push_format(&mut s706, &v_when, &{ let mut s707 = String::new(); s707.push_str("%B"); V::from(s707) })?; s706.push_str(" was a "); rt::push_format(&mut s706, &v_when, &{ let mut s708 = String::new(); s708.push_str("%A"); V::from(s708) })?; s706.push_str(", "); rt::push_str(&mut s706, &v_ago); s706.push_str(" day"); rt::push_str(&mut s706, &if rt::eq(&v_ago, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s706.push_str(" ago."); V::from(s706) });
        }
        if rt::eq(&v_days, &V::Int(0)) {
            return Ok({ let mut s709 = String::new(); rt::push_str(&mut s709, &rt::getattr(&v_when, "day")?); s709.push_str(" "); rt::push_format(&mut s709, &v_when, &{ let mut s710 = String::new(); s710.push_str("%B"); V::from(s710) })?; s709.push_str(" is today, a "); rt::push_format(&mut s709, &v_when, &{ let mut s711 = String::new(); s711.push_str("%A"); V::from(s711) })?; s709.push_str("."); V::from(s709) });
        }
        if rt::eq(&v_days, &V::Int(1)) {
            return Ok({ let mut s712 = String::new(); rt::push_str(&mut s712, &rt::getattr(&v_when, "day")?); s712.push_str(" "); rt::push_format(&mut s712, &v_when, &{ let mut s713 = String::new(); s713.push_str("%B"); V::from(s713) })?; s712.push_str(" is tomorrow, a "); rt::push_format(&mut s712, &v_when, &{ let mut s714 = String::new(); s714.push_str("%A"); V::from(s714) })?; s712.push_str("."); V::from(s712) });
        }
        return Ok({ let mut s715 = String::new(); rt::push_str(&mut s715, &rt::getattr(&v_when, "day")?); s715.push_str(" "); rt::push_format(&mut s715, &v_when, &{ let mut s716 = String::new(); s716.push_str("%B"); V::from(s716) })?; s715.push_str(" is a "); rt::push_format(&mut s715, &v_when, &{ let mut s717 = String::new(); s717.push_str("%A"); V::from(s717) })?; s715.push_str(", "); rt::push_str(&mut s715, &v_days); s715.push_str(" days away."); V::from(s715) });
    }
    v_bare = rt::b(B::re_fullmatch, &[{ let mut s718 = String::new(); s718.push_str("(\\d{1,2})(?:st|nd|rd|th)?"); V::from(s718) }, v_rest.clone()], &[])?;
    if !rt::truthy(&v_bare) {
        return Ok(V::None);
    }
    v_day = rt::b(B::int, &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?;
    v_this_month = V::None;
    'l720: for x719 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v_step = x719;
        v_shift = if rt::truthy(&v_backwards) { rt::neg(&v_step)? } else { v_step.clone() };
        v_month = rt::add(&rt::rem(&rt::add(&rt::sub(&rt::getattr(&v_today, "month")?, &V::Int(1))?, &v_shift)?, &V::Int(12))?, &V::Int(1))?;
        v_year = rt::add(&rt::getattr(&v_today, "year")?, &rt::floor_div(&rt::add(&rt::sub(&rt::getattr(&v_today, "month")?, &V::Int(1))?, &v_shift)?, &V::Int(12))?)?;
        let r721: Result<(), rt::Exc> = 't721: {
            v_guess = rt::tr!('t721, rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), v_day.clone()], &[]));
            Ok(())
        };
        if let Err(e721) = r721 {
            if e721.is(&[rt::Kind::ValueError]) {
                continue 'l720;
            } else
            {
            return Err(e721);
            }
        }
        if (rt::truthy(&v_backwards) && rt::gt(&v_guess, &v_today)?) {
            continue 'l720;
        }
        if (!rt::truthy(&v_backwards) && rt::lt(&v_guess, &v_today)?) {
            continue 'l720;
        }
        v_this_month = v_guess.clone();
        break 'l720;
    }
    if rt::is_none(&v_this_month) {
        return Ok(V::None);
    }
    v_next_month = rt::add(&rt::rem(&rt::getattr(&v_today, "month")?, &V::Int(12))?, &V::Int(1))?;
    v_next_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::eq(&rt::getattr(&v_today, "month")?, &V::Int(12)) { V::Int(1) } else { V::Int(0) })?;
    let r722: Result<(), rt::Exc> = 't722: {
        v_following = rt::tr!('t722, rt::b(B::datetime_date, &[v_next_year.clone(), v_next_month.clone(), v_day.clone()], &[]));
        Ok(())
    };
    if let Err(e722) = r722 {
        if e722.is(&[rt::Kind::ValueError]) {
            v_following = V::None;
        } else
        {
        return Err(e722);
        }
    }
    if (rt::truthy(&v_backwards) || rt::is_none(&v_following) || (rt::eq(&rt::getattr(&v_following, "month")?, &rt::getattr(&v_this_month, "month")?) && rt::eq(&rt::getattr(&v_following, "year")?, &rt::getattr(&v_this_month, "year")?))) {
        v_said_next = rt::k(K + 5 /*  */).clone();
    } else {
        v_said_next = { let mut s723 = String::new(); s723.push_str(", and the "); rt::push_str(&mut s723, &self::_ordinal(&[v_day.clone()])?); s723.push_str(" of next month is a "); rt::push_format(&mut s723, &v_following, &{ let mut s724 = String::new(); s724.push_str("%A"); V::from(s724) })?; V::from(s723) };
    }
    v_days = rt::getattr(&rt::sub(&v_this_month, &v_today)?, "days")?;
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok({ let mut s725 = String::new(); s725.push_str("Today is the "); rt::push_str(&mut s725, &self::_ordinal(&[v_day.clone()])?); s725.push_str(", a "); rt::push_format(&mut s725, &v_this_month, &{ let mut s726 = String::new(); s726.push_str("%A"); V::from(s726) })?; rt::push_str(&mut s725, &v_said_next); s725.push_str("."); V::from(s725) });
    }
    v_month_said = if rt::eq(&rt::getattr(&v_this_month, "month")?, &rt::getattr(&v_today, "month")?) { rt::k(K + 373 /* this month */).clone() } else { rt::method(&v_this_month, "strftime", &[rt::k(K + 302 /* %B */).clone()], &[])? };
    if rt::lt(&v_days, &V::Int(0))? {
        v_ago = rt::neg(&v_days)?;
        return Ok({ let mut s727 = String::new(); s727.push_str("The "); rt::push_str(&mut s727, &self::_ordinal(&[v_day.clone()])?); s727.push_str(" of "); rt::push_str(&mut s727, &v_month_said); s727.push_str(" was a "); rt::push_format(&mut s727, &v_this_month, &{ let mut s728 = String::new(); s728.push_str("%A"); V::from(s728) })?; s727.push_str(", "); rt::push_str(&mut s727, &v_ago); s727.push_str(" day"); rt::push_str(&mut s727, &if rt::eq(&v_ago, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s727.push_str(" ago."); V::from(s727) });
    }
    return Ok({ let mut s729 = String::new(); s729.push_str("The "); rt::push_str(&mut s729, &self::_ordinal(&[v_day.clone()])?); s729.push_str(" of "); rt::push_str(&mut s729, &v_month_said); s729.push_str(" is a "); rt::push_format(&mut s729, &v_this_month, &{ let mut s730 = String::new(); s730.push_str("%A"); V::from(s730) })?; s729.push_str(", "); rt::push_str(&mut s729, &v_days); s729.push_str(" days away"); rt::push_str(&mut s729, &v_said_next); s729.push_str("."); V::from(s729) });
}
static SIG__the_weekday_of_a_date: rt::Sig = rt::Sig { name: "_the_weekday_of_a_date", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A fixed bank holiday that lands at the weekend is taken on the next free weekday.
pub fn _the_wider_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_taken = a[1].clone();
    'l731: loop {
        if !(rt::gt(&rt::method(&v_day, "weekday", &[], &[])?, &V::Int(4))? || rt::contains(&v_taken, &v_day)?) { break 'l731; }
        let z732 = rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?;
        rt::iadd(&mut v_day, &z732)?;
    }
    return Ok(v_day.clone());
}
static SIG__the_wider_day: rt::Sig = rt::Sig { name: "_the_wider_day", params: &["day", "taken"], positional: 2, vararg: false, kwarg: false };

/// The last weekday of a month: the summer bank holiday is the last Monday in August.
pub fn _last_weekday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_weekday = a[2].clone();
    let mut v_last = V::Undef;
    if rt::eq(&v_month, &V::Int(12)) {
        v_last = rt::b(B::datetime_date, &[v_year.clone(), V::Int(12), V::Int(31)], &[])?;
    } else {
        v_last = rt::sub(&rt::b(B::datetime_date, &[v_year.clone(), rt::add(&v_month, &V::Int(1))?, V::Int(1)], &[])?, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?)?;
    }
    return Ok(rt::sub(&v_last, &rt::b(B::datetime_timedelta, &[], &[("days", rt::rem(&rt::sub(&rt::method(&v_last, "weekday", &[], &[])?, &v_weekday)?, &V::Int(7))?)])?)?);
}
static SIG__last_weekday: rt::Sig = rt::Sig { name: "_last_weekday", params: &["year", "month", "weekday"], positional: 3, vararg: false, kwarg: false };

/// Every bank holiday in one year, as (name, date), in order.
///
/// The three calendars are not the same list: Scotland has 2 January, St Andrew's Day and the
/// first Monday of August rather than the last, and Northern Ireland has St Patrick's Day and the
/// Battle of the Boyne. All of them are computable from the same pieces: the fixed dates (moved to
/// the next free weekday when they land at a weekend), the two that hang off Easter, and the
/// Mondays of a named week of a month.
pub fn _bank_holidays(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_where = a[1].clone();
    let mut v_easter = V::Undef;
    let mut v_fixed_days = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_name = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_moved = V::Undef;
    v_easter = self::_easter_sunday(&[v_year.clone()])?;
    if rt::eq_str(&v_where, "scotland") {
        v_fixed_days = rt::k(K + 375).clone();
    } else {
        if rt::eq_str(&v_where, "northern ireland") {
            v_fixed_days = rt::k(K + 377).clone();
        } else {
            v_fixed_days = rt::k(K + 378).clone();
        }
    }
    v_taken = rt::b(B::set, &[], &[])?;
    v_rows = V::list(vec![]);
    'l734: for x733 in rt::iter(&v_fixed_days)? {
        let w735 = x733;
        let u735 = rt::unpack(&w735, 3)?;
        v_name = u735[0].clone();
        v_month = u735[1].clone();
        v_day = u735[2].clone();
        v_moved = self::_the_wider_day(&[rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), v_day.clone()], &[])?, v_taken.clone()])?;
        let _ = rt::method(&v_taken, "add", &[v_moved.clone()], &[])?;
        let _ = rt::method(&v_rows, "append", &[V::tuple(vec![v_name.clone(), v_moved.clone()])], &[])?;
    }
    let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 379 /* Good Friday */).clone(), rt::sub(&v_easter, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(2))])?)?])], &[])?;
    if !rt::eq_str(&v_where, "scotland") {
        let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 380 /* Easter Monday */).clone(), rt::add(&v_easter, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(1))])?)?])], &[])?;
    }
    let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 381 /* the early May bank holiday */).clone(), self::_nth_weekday(&[v_year.clone(), V::Int(5), V::Int(0), V::Int(1)])?])], &[])?;
    let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 382 /* the spring bank holiday */).clone(), self::_last_weekday(&[v_year.clone(), V::Int(5), V::Int(0)])?])], &[])?;
    if rt::eq_str(&v_where, "scotland") {
        let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 383 /* the summer bank holiday */).clone(), self::_nth_weekday(&[v_year.clone(), V::Int(8), V::Int(0), V::Int(1)])?])], &[])?;
    } else {
        let _ = rt::method(&v_rows, "append", &[V::tuple(vec![rt::k(K + 383 /* the summer bank holiday */).clone(), self::_last_weekday(&[v_year.clone(), V::Int(8), V::Int(0)])?])], &[])?;
    }
    return Ok(rt::b(B::sorted, &[v_rows.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    Ok(rt::index(&v_row, &V::Int(1))?)
}) })])?);
}
static SIG__bank_holidays: rt::Sig = rt::Sig { name: "_bank_holidays", params: &["year", "where"], positional: 2, vararg: false, kwarg: false };

pub fn _bank_where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_where = V::Undef;
    let mut v_said = V::Undef;
    'l737: for x736 in rt::iter(&rt::g(n::G__BANK_WHERE))? {
        let w738 = x736;
        let u738 = rt::unpack(&w738, 3)?;
        v_pattern = u738[0].clone();
        v_where = u738[1].clone();
        v_said = u738[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(V::tuple(vec![v_where.clone(), v_said.clone()]));
        }
    }
    return Ok(rt::k(K + 384).clone());
}
static SIG__bank_where: rt::Sig = rt::Sig { name: "_bank_where", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _said_with_a_weekday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    return Ok({ let mut s739 = String::new(); rt::push_str(&mut s739, &rt::index(&rt::g(n::G__WEEKDAYS), &rt::method(&v_when, "weekday", &[], &[])?)?); s739.push_str(" "); rt::push_str(&mut s739, &rt::getattr(&v_when, "day")?); s739.push_str(" "); rt::push_str(&mut s739, &rt::index(&rt::g(n::G__MONTH_NAMES), &rt::sub(&rt::getattr(&v_when, "month")?, &V::Int(1))?)?); V::from(s739) });
}
static SIG__said_with_a_weekday: rt::Sig = rt::Sig { name: "_said_with_a_weekday", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The next bank holiday, its countdown, or the year's list: "when is the next bank holiday".
pub fn _next_bank_holiday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_counting = V::Undef;
    let mut v_listing = V::Undef;
    let mut v_year = V::Undef;
    let mut v_named_year = V::Undef;
    let mut v_today = V::Undef;
    let mut v_where = V::Undef;
    let mut v_told_where = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_when = V::Undef;
    let mut v_after = V::Undef;
    let mut v_days = V::Undef;
    let mut v_left = V::Undef;
    let mut v_said = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_asking = rt::method(&rt::g(n::G__BANK_HOLIDAY_NEXT), "fullmatch", &[v_text.clone()], &[])?;
    v_counting = rt::method(&rt::g(n::G__BANK_HOLIDAY_COUNT), "fullmatch", &[v_text.clone()], &[])?;
    v_listing = rt::method(&rt::g(n::G__BANK_HOLIDAY_LIST), "fullmatch", &[v_text.clone()], &[])?;
    if !(rt::truthy(&v_asking) || rt::truthy(&v_counting) || rt::truthy(&v_listing)) {
        return Ok(V::None);
    }
    let w740 = self::_feast_year(&[v_text.clone()])?;
    let u740 = rt::unpack(&w740, 3)?;
    v_year = u740[0].clone();
    v_named_year = u740[1].clone();
    v_today = u740[2].clone();
    let w741 = self::_bank_where(&[v_text.clone()])?;
    let u741 = rt::unpack(&w741, 2)?;
    v_where = u741[0].clone();
    v_told_where = u741[1].clone();
    v_rows = self::_bank_holidays(&[v_year.clone(), v_where.clone()])?;
    v_ahead = V::list({ let mut l742: Vec<V> = Vec::new();
    for x743 in rt::iter(&v_rows)? {
    let v_row = x743;
    if !rt::ge(&rt::index(&v_row, &V::Int(1))?, &v_today)? { continue; }
    l742.push(v_row.clone());
    }
l742 });
    if !rt::truthy(&v_ahead) {
        let z744 = V::Int(1);
        rt::iadd(&mut v_year, &z744)?;
        v_rows = self::_bank_holidays(&[v_year.clone(), v_where.clone()])?;
        v_ahead = v_rows.clone();
    }
    v_when = rt::index(&v_ahead, &V::Int(0))?;
    v_after = if rt::gt(&V::int(rt::len(&v_ahead)?), &V::Int(1))? { rt::index(&v_ahead, &V::Int(1))? } else { rt::index(&self::_bank_holidays(&[rt::add(&v_year, &V::Int(1))?, v_where.clone()])?, &V::Int(0))? };
    v_days = rt::getattr(&rt::sub(&rt::index(&v_when, &V::Int(1))?, &v_today)?, "days")?;
    if (rt::truthy(&v_listing) && !rt::truthy(&v_asking) && !rt::truthy(&v_counting)) {
        v_left = V::list({ let mut l745: Vec<V> = Vec::new();
        for x746 in rt::iter(&v_rows)? {
        let v_row = x746;
        if !rt::ge(&rt::index(&v_row, &V::Int(1))?, &v_today)? { continue; }
        l745.push(v_row.clone());
        }
l745 });
        v_said = rt::join(rt::k(K + 87 /* ,  */), { let mut l747: Vec<V> = Vec::new();
        for x748 in rt::iter(&v_left)? {
        let u749 = rt::unpack(&x748, 2)?;
        let v_name = u749[0].clone();
        let v_day = u749[1].clone();
        l747.push({ let mut s750 = String::new(); rt::push_str(&mut s750, &v_name); s750.push_str(" on "); rt::push_str(&mut s750, &self::_said_with_a_weekday(&[v_day.clone()])?); V::from(s750) });
        }
l747 })?;
        if !rt::eq_str(&v_where, "england") {
            return Ok({ let mut s751 = String::new(); rt::push_str(&mut s751, &rt::method(&rt::slice(&v_told_where, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?); rt::push_str(&mut s751, &rt::slice(&v_told_where, &V::Int(1), &V::None, &V::None)?); s751.push_str(" the bank holidays left this year are "); rt::push_str(&mut s751, &v_said); s751.push_str("."); V::from(s751) });
        }
        return Ok({ let mut s752 = String::new(); s752.push_str("In England and Wales the bank holidays left this year are "); rt::push_str(&mut s752, &v_said); s752.push_str(". Scotland and Northern Ireland keep a few of their own as well."); V::from(s752) });
    }
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok({ let mut s753 = String::new(); s753.push_str("Today is a bank holiday "); rt::push_str(&mut s753, &v_told_where); s753.push_str(": "); rt::push_str(&mut s753, &rt::method(&rt::slice(&rt::index(&v_when, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?); rt::push_str(&mut s753, &rt::slice(&rt::index(&v_when, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?); s753.push_str(", "); rt::push_str(&mut s753, &self::_said_with_a_weekday(&[rt::index(&v_when, &V::Int(1))?])?); s753.push_str(". The next one after that is "); rt::push_str(&mut s753, &rt::index(&v_after, &V::Int(0))?); s753.push_str(" on "); rt::push_str(&mut s753, &self::_said_with_a_weekday(&[rt::index(&v_after, &V::Int(1))?])?); s753.push_str("."); V::from(s753) });
    }
    if rt::truthy(&v_counting) {
        return Ok({ let mut s754 = String::new(); rt::push_str(&mut s754, &v_days); s754.push_str(" day"); rt::push_str(&mut s754, &if rt::eq(&v_days, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s754.push_str(" until the next bank holiday "); rt::push_str(&mut s754, &v_told_where); s754.push_str(": "); rt::push_str(&mut s754, &rt::index(&v_when, &V::Int(0))?); s754.push_str(" on "); rt::push_str(&mut s754, &self::_said_with_a_weekday(&[rt::index(&v_when, &V::Int(1))?])?); s754.push_str("."); V::from(s754) });
    }
    return Ok({ let mut s755 = String::new(); s755.push_str("The next bank holiday "); rt::push_str(&mut s755, &v_told_where); s755.push_str(" is "); rt::push_str(&mut s755, &rt::index(&v_when, &V::Int(0))?); s755.push_str(" on "); rt::push_str(&mut s755, &self::_said_with_a_weekday(&[rt::index(&v_when, &V::Int(1))?])?); s755.push_str(", "); rt::push_str(&mut s755, &v_days); s755.push_str(" day"); rt::push_str(&mut s755, &if rt::eq(&v_days, &V::Int(1)) { rt::k(K + 5 /*  */).clone() } else { rt::k(K + 91 /* s */).clone() }); s755.push_str(" away. After that it is "); rt::push_str(&mut s755, &rt::index(&v_after, &V::Int(0))?); s755.push_str(" on "); rt::push_str(&mut s755, &self::_said_with_a_weekday(&[rt::index(&v_after, &V::Int(1))?])?); s755.push_str("."); V::from(s755) });
}
static SIG__next_bank_holiday: rt::Sig = rt::Sig { name: "_next_bank_holiday", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A date the way a friend says it: the weekday first, then the day and the month.
pub fn _day_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    return Ok({ let mut s756 = String::new(); rt::push_format(&mut s756, &v_day, &{ let mut s757 = String::new(); s757.push_str("%A"); V::from(s757) })?; s756.push_str(", "); rt::push_str(&mut s756, &rt::getattr(&v_day, "day")?); s756.push_str(" "); rt::push_str(&mut s756, &rt::index(&rt::g(n::G__MONTH_TITLE), &rt::sub(&rt::getattr(&v_day, "month")?, &V::Int(1))?)?); V::from(s756) });
}
static SIG__day_text: rt::Sig = rt::Sig { name: "_day_text", params: &["day"], positional: 1, vararg: false, kwarg: false };

/// Just the day and the month, for when the weekday is already in the sentence.
pub fn _short_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    return Ok({ let mut s758 = String::new(); rt::push_str(&mut s758, &rt::getattr(&v_day, "day")?); s758.push_str(" "); rt::push_str(&mut s758, &rt::index(&rt::g(n::G__MONTH_TITLE), &rt::sub(&rt::getattr(&v_day, "month")?, &V::Int(1))?)?); V::from(s758) });
}
static SIG__short_date: rt::Sig = rt::Sig { name: "_short_date", params: &["day"], positional: 1, vararg: false, kwarg: false };

/// The weekday the line names, its index, and whether it said "next".
pub fn _weekday_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_tail = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_name = V::Undef;
    'l760: for x759 in rt::iter(&rt::g(n::G__WEEKDAY_WORDS))? {
        let w761 = x759;
        let u761 = rt::unpack(&w761, 3)?;
        v_words = u761[0].clone();
        v_index = u761[1].clone();
        v_name = u761[2].clone();
        if rt::truthy(&rt::b(B::re_fullmatch, &[{ let mut s762 = String::new(); rt::push_str(&mut s762, &v_tail); s762.push_str("(?:(?:the|this|next|coming|on|a week on)\\s+)*(?:"); rt::push_str(&mut s762, &v_words); s762.push_str(")(?:\\s+(?:today|now|already|yet))*"); V::from(s762) }, v_text.clone()], &[])?) {
            return Ok(V::tuple(vec![v_name.clone(), v_index.clone(), V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 386 /* \\bnext\\b */).clone(), v_text.clone()], &[])?))]));
        }
    }
    return Ok(rt::k(K + 387).clone());
}
static SIG__weekday_of: rt::Sig = rt::Sig { name: "_weekday_of", params: &["text", "tail"], positional: 2, vararg: false, kwarg: false };

/// Today's date, and when the next Monday is.
///
/// "What day is it today" is arithmetic on the clock, not knowledge, so it is worked out
/// rather than guessed: the bot already counts days to Christmas the same way. The whole
/// cleaned line has to be the question, so "what day is christmas" stays a date question
/// about Christmas and "what day suits you" stays a plan.
pub fn _today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_today = V::Undef;
    let mut v_name = V::Undef;
    let mut v_index = V::Undef;
    let mut v__ = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_next_one = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_when = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::g(n::G__TODAY_ASK), v_text.clone()], &[])?) {
        return Ok({ let mut s763 = String::new(); s763.push_str("It's "); rt::push_str(&mut s763, &self::_day_text(&[v_today.clone()])?); s763.push_str("."); V::from(s763) });
    }
    let w764 = self::_weekday_of(&[v_text.clone(), rt::k(K + 388 /* is (?:it|today) (?:still )? */).clone()])?;
    let u764 = rt::unpack(&w764, 3)?;
    v_name = u764[0].clone();
    v_index = u764[1].clone();
    v__ = u764[2].clone();
    if rt::truthy(&v_name) {
        if rt::eq(&v_index, &rt::method(&v_today, "weekday", &[], &[])?) {
            return Ok({ let mut s765 = String::new(); s765.push_str("Yes, it's "); rt::push_str(&mut s765, &self::_day_text(&[v_today.clone()])?); s765.push_str("."); V::from(s765) });
        }
        return Ok({ let mut s766 = String::new(); s766.push_str("No, it's "); rt::push_str(&mut s766, &self::_day_text(&[v_today.clone()])?); s766.push_str("."); V::from(s766) });
    }
    v_ask = rt::k(K + 389).clone();
    let w767 = self::_weekday_of(&[v_text.clone(), v_ask.clone()])?;
    let u767 = rt::unpack(&w767, 3)?;
    v_name = u767[0].clone();
    v_index = u767[1].clone();
    v_next_one = u767[2].clone();
    if rt::truthy(&v_name) {
        v_ahead = rt::rem(&rt::sub(&v_index, &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?;
        if (rt::eq(&v_ahead, &V::Int(0)) && rt::truthy(&v_next_one)) {
            v_ahead = V::Int(7);
        }
        v_when = rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", v_ahead.clone())])?)?;
        if rt::eq(&v_ahead, &V::Int(0)) {
            return Ok({ let mut s768 = String::new(); rt::push_str(&mut s768, &v_name); s768.push_str(" is today, "); rt::push_str(&mut s768, &self::_short_date(&[v_when.clone()])?); s768.push_str("."); V::from(s768) });
        }
        if rt::eq(&v_ahead, &V::Int(1)) {
            return Ok({ let mut s769 = String::new(); rt::push_str(&mut s769, &v_name); s769.push_str(" is tomorrow, "); rt::push_str(&mut s769, &self::_short_date(&[v_when.clone()])?); s769.push_str("."); V::from(s769) });
        }
        if rt::eq(&v_ahead, &V::Int(7)) {
            return Ok({ let mut s770 = String::new(); rt::push_str(&mut s770, &v_name); s770.push_str(" is a week away, on "); rt::push_str(&mut s770, &self::_short_date(&[v_when.clone()])?); s770.push_str("."); V::from(s770) });
        }
        return Ok({ let mut s771 = String::new(); rt::push_str(&mut s771, &v_name); s771.push_str(" is "); rt::push_str(&mut s771, &v_ahead); s771.push_str(" days away, on "); rt::push_str(&mut s771, &self::_short_date(&[v_when.clone()])?); s771.push_str("."); V::from(s771) });
    }
    return Ok(V::None);
}
static SIG__today: rt::Sig = rt::Sig { name: "_today", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line without politeness and filler, so a question can be matched whole.
pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(&rt::strip(&rt::str(&{ let o772 = v_clean.clone(); if rt::truthy(&o772) { o772 } else { rt::k(K + 5 /*  */).clone() } }))?, "strip", &[rt::k(K + 334 /* ?.! */).clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 390 /* \\s*[,;]\\s* */).clone(), rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[{ let mut s773 = String::new(); s773.push_str("^(?:"); rt::push_str(&mut s773, &rt::g(n::G__POLITE)); s773.push_str("\\b[\\s]+)+"); V::from(s773) }, rt::k(K + 5 /*  */).clone(), v_text.clone()], &[])?;
    v_text = rt::b(B::re_sub, &[{ let mut s774 = String::new(); s774.push_str("\\b"); rt::push_str(&mut s774, &rt::g(n::G__FILLER)); s774.push_str("\\b"); V::from(s774) }, rt::k(K + 7 /*   */).clone(), v_text.clone()], &[])?;
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_text)?], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The fact for this pair, whichever way round the question asked it.
pub fn _unit_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_counted = a[0].clone();
    let mut v_of_unit = a[1].clone();
    return Ok({ let o775 = rt::get(&rt::g(n::G_FACTS), &V::tuple(vec![v_counted.clone(), v_of_unit.clone()]))?; if rt::truthy(&o775) { o775 } else { rt::get(&rt::g(n::G_FACTS), &V::tuple(vec![v_of_unit.clone(), v_counted.clone()]))? } });
}
static SIG__unit_pair: rt::Sig = rt::Sig { name: "_unit_pair", params: &["counted", "of_unit"], positional: 2, vararg: false, kwarg: false };

/// How many of one unit make another, when that is the question asked.
///
/// The question has to be the whole line: "how many hours in a week" is the fact, and
/// "how many hours a week should I work out" is a training plan that must not be
/// answered with 168. This is why these facts are computed here instead of being
/// entries: an entry matches words anywhere in a line, and words like "hours" and
/// "week" turn up in questions that are not about arithmetic at all.
pub fn _unit_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_of_unit = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_tail = V::Undef;
    v_text = self::_plain(&[v_clean.clone()])?;
    v_match = rt::b(B::re_fullmatch, &[rt::g(n::G__HEAVY), v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::get(&rt::g(n::G_HOW_HEAVY), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
    }
    v_match = rt::b(B::re_fullmatch, &[rt::g(n::G__HOW_MUCH), v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p776_0 = rt::get(&rt::g(n::G__UNIT), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        let p776_1 = rt::get(&rt::g(n::G__UNIT), &rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
        v_counted = p776_0;
        v_of_unit = p776_1;
        if (rt::truthy(&v_counted) && rt::truthy(&v_of_unit)) {
            return Ok(self::_unit_pair(&[v_counted.clone(), v_of_unit.clone()])?);
        }
        return Ok(V::None);
    }
    v_match = rt::b(B::re_fullmatch, &[rt::g(n::G__AMOUNT), v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_counted = rt::get(&rt::g(n::G__UNIT), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if !rt::truthy(&v_counted) {
        return Ok(V::None);
    }
    'l778: for x777 in rt::iter(&rt::g(n::G__TAILS))? {
        v_pattern = x777;
        v_tail = rt::b(B::re_fullmatch, &[v_pattern.clone(), rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        if rt::truthy(&v_tail) {
            v_of_unit = rt::get(&rt::g(n::G__UNIT), &rt::method(&v_tail, "group", &[V::Int(1)], &[])?)?;
            if rt::truthy(&v_of_unit) {
                return Ok(self::_unit_pair(&[v_counted.clone(), v_of_unit.clone()])?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__unit_fact: rt::Sig = rt::Sig { name: "_unit_fact", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The hours the line says they work: "37.5 hours a week", "40 hours". 0 when it says none.
pub fn _hours_a_week(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    'l780: for x779 in rt::iter(&rt::method(&rt::g(n::G__HOURS_WORKED), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x779;
        let r781: Result<(), rt::Exc> = 't781: {
            v_value = rt::tr!('t781, rt::b(B::float, &[rt::tr!('t781, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[]));
            Ok(())
        };
        if let Err(e781) = r781 {
            if e781.is(&[rt::Kind::ValueError]) {
                continue 'l780;
            } else
            {
            return Err(e781);
            }
        }
        if { let c782_0 = V::Int(5); let c782_1 = v_value.clone(); rt::le(&c782_0, &c782_1)? && { let c782_2 = V::Int(70); rt::le(&c782_1, &c782_2)? } } {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::Float(0.0));
}
static SIG__hours_a_week: rt::Sig = rt::Sig { name: "_hours_a_week", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The rate the line states, in pounds and pence: "12.50 an hour" is not £12.
pub fn _hourly_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_amount = V::Undef;
    'l784: for x783 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::g(n::G__WAGE), rt::k(K + 391 /* \\s*([^.;!?]{0,18}) */))?, v_text.clone()], &[])?)? {
        v_match = x783;
        v_tail = rt::add(rt::k(K + 7 /*   */), &rt::lower(&{ let o785 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o785) { o785 } else { rt::k(K + 5 /*  */).clone() } })?)?;
        if { let mut r786 = false;
        'g786: for x787 in rt::iter(&rt::g(n::G__AN_HOUR))? {
        let v_unit = x787;
        if rt::contains(&v_tail, &v_unit)? { r786 = true; break 'g786; }
        }
r786 } {
            let r788: Result<(), rt::Exc> = 't788: {
                v_amount = rt::tr!('t788, rt::b(B::float, &[rt::tr!('t788, rt::method(&rt::tr!('t788, rt::method(&v_match, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e788) = r788 {
                if e788.is(&[rt::Kind::ValueError]) {
                    continue 'l784;
                } else
                {
                return Err(e788);
                }
            }
            return Ok(if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { rt::mul(&v_amount, &V::Int(1000))? } else { v_amount.clone() });
        }
    }
    return Ok(V::Float(0.0));
}
static SIG__hourly_named: rt::Sig = rt::Sig { name: "_hourly_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A bare salary: "on 25k", "i earn 45000". A figure with a rate unit after it is not one.
pub fn _yearly_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    let mut v_amount = V::Undef;
    v_best = V::Float(0.0);
    'l790: for x789 in rt::iter(&rt::b(B::re_finditer, &[rt::g(n::G__WAGE), v_text.clone()], &[])?)? {
        v_match = x789;
        let r791: Result<(), rt::Exc> = 't791: {
            v_amount = rt::tr!('t791, rt::b(B::float, &[rt::tr!('t791, rt::method(&rt::tr!('t791, rt::method(&v_match, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e791) = r791 {
            if e791.is(&[rt::Kind::ValueError]) {
                continue 'l790;
            } else
            {
            return Err(e791);
            }
        }
        if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
            let mut y792 = v_amount.clone();
            let z792 = V::Int(1000);
            y792 = rt::mul(&y792, &z792)?;
            v_amount = y792;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__WAGE_UNIT), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(16))?, &V::None)?], &[])?) {
            continue 'l790;
        }
        if (rt::ge(&v_amount, &V::Int(1000))? && rt::gt(&v_amount, &v_best)?) {
            v_best = v_amount.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__yearly_named: rt::Sig = rt::Sig { name: "_yearly_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok({ let mut s793 = String::new(); rt::push_format(&mut s793, &rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?, &{ let mut s794 = String::new(); s794.push_str(","); V::from(s794) })?; V::from(s793) });
}
static SIG__pounds: rt::Sig = rt::Sig { name: "_pounds", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// 37.5 stays 37.5 and 12.50 stays 12.50: pence in a rate are not noise.
pub fn _rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    return Ok(if rt::gt(&rt::b(B::abs, &[rt::sub(&v_hours, &rt::b(B::round, &[v_hours.clone()], &[])?)?], &[])?, &V::Float(1e-09))? { { let mut s795 = String::new(); rt::push_format(&mut s795, &v_hours, &{ let mut s796 = String::new(); s796.push_str(".2f"); V::from(s796) })?; V::from(s795) } } else { rt::str(&rt::b(B::int, &[rt::b(B::round, &[v_hours.clone()], &[])?], &[])?) });
}
static SIG__rate: rt::Sig = rt::Sig { name: "_rate", params: &["hours"], positional: 1, vararg: false, kwarg: false };

/// The yearly figure the line names, from "30000 a year", "2200 a month" or a bare "25k".
pub fn _a_yearline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_scale = V::Undef;
    let mut v_match = V::Undef;
    let mut v_amount = V::Undef;
    'l798: for x797 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::add(&rt::g(n::G__WAGE), rt::k(K + 392 /* \\s*(?:a|per|each|every)\\s*year */))?, V::Int(1)]), V::tuple(vec![rt::add(&rt::g(n::G__WAGE), rt::k(K + 393 /* \\s*(?:a|per|each|every)\\s*month */))?, V::Int(12)])]))? {
        let w799 = x797;
        let u799 = rt::unpack(&w799, 2)?;
        v_pattern = u799[0].clone();
        v_scale = u799[1].clone();
        'l801: for x800 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_text.clone()], &[])?)? {
            v_match = x800;
            let r802: Result<(), rt::Exc> = 't802: {
                v_amount = rt::tr!('t802, rt::b(B::float, &[rt::tr!('t802, rt::method(&rt::tr!('t802, rt::method(&v_match, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e802) = r802 {
                if e802.is(&[rt::Kind::ValueError]) {
                    continue 'l801;
                } else
                {
                return Err(e802);
                }
            }
            if rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) {
                let mut y803 = v_amount.clone();
                let z803 = V::Int(1000);
                y803 = rt::mul(&y803, &z803)?;
                v_amount = y803;
            }
            return Ok(rt::mul(&v_amount, &v_scale)?);
        }
    }
    return Ok(V::Float(0.0));
}
static SIG__a_yearline: rt::Sig = rt::Sig { name: "_a_yearline", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A salary in hours, or an hourly rate in a year. None when the line is not that sum.
pub fn _wage_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_yearly = V::Undef;
    let mut v_asks_a_year = V::Undef;
    let mut v_year = V::Undef;
    let mut v_hourly = V::Undef;
    let mut v_said = V::Undef;
    v_hours = { let o804 = self::_hours_a_week(&[v_text.clone()])?; if rt::truthy(&o804) { o804 } else { V::Float(37.5) } };
    v_rate = self::_hourly_named(&[v_text.clone()])?;
    v_yearly = { let o805 = self::_a_yearline(&[v_text.clone()])?; if rt::truthy(&o805) { o805 } else { self::_yearly_named(&[v_text.clone()])? } };
    v_asks_a_year = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 394 /* \\b(?:a year|per year|annual|annually|yearly|salary)\\b */).clone(), v_text.clone()], &[])?));
    if (rt::truthy(&v_rate) && !rt::truthy(&v_yearly) && rt::le(&v_rate, &V::Int(500))?) {
        v_year = rt::mul(&rt::mul(&v_rate, &v_hours)?, &V::Int(52))?;
        return Ok({ let mut s806 = String::new(); s806.push_str("£"); rt::push_str(&mut s806, &self::_rate(&[v_rate.clone()])?); s806.push_str(" an hour over "); rt::push_str(&mut s806, &self::_rate(&[v_hours.clone()])?); s806.push_str(" hours a week is about £"); rt::push_str(&mut s806, &self::_pounds(&[v_year.clone()])?); s806.push_str(" a year before tax, £"); rt::push_str(&mut s806, &self::_pounds(&[rt::div(&v_year, &V::Int(12))?])?); s806.push_str(" a month. Over 40 hours a week the same rate is £"); rt::push_str(&mut s806, &self::_pounds(&[rt::mul(&rt::mul(&v_rate, &V::Int(40))?, &V::Int(52))?])?); s806.push_str(", and paid holiday is already in the 52 weeks."); V::from(s806) });
    }
    if rt::ge(&v_yearly, &V::Int(1000))? {
        v_hourly = rt::div(&v_yearly, &rt::mul(&v_hours, &V::Int(52))?)?;
        v_said = { let mut s807 = String::new(); s807.push_str("£"); rt::push_str(&mut s807, &self::_pounds(&[v_yearly.clone()])?); s807.push_str(" a year over "); rt::push_str(&mut s807, &self::_rate(&[v_hours.clone()])?); s807.push_str(" hours a week is about £"); rt::push_str(&mut s807, &self::_number(&[rt::b(B::round, &[v_hourly.clone(), V::Int(2)], &[])?])?); s807.push_str(" an hour before tax, £"); rt::push_str(&mut s807, &self::_pounds(&[rt::div(&v_yearly, &V::Int(12))?])?); s807.push_str(" a month, £"); rt::push_str(&mut s807, &self::_pounds(&[rt::div(&v_yearly, &V::Int(52))?])?); s807.push_str(" a week."); V::from(s807) };
        if rt::gt(&rt::b(B::abs, &[rt::sub(&v_hours, &V::Int(40))?], &[])?, &V::Float(0.01))? {
            let z808 = { let mut s809 = String::new(); s809.push_str(" Over 40 hours a week it is £"); rt::push_str(&mut s809, &self::_number(&[rt::b(B::round, &[rt::div(&v_yearly, &rt::mul(&V::Int(40), &V::Int(52))?)?, V::Int(2)], &[])?])?); s809.push_str("."); V::from(s809) };
            rt::iadd(&mut v_said, &z808)?;
        }
        return Ok(rt::add(&v_said, rt::k(K + 395))?);
    }
    if (rt::truthy(&v_asks_a_year) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 396 /* \\b(?:hourly|hour rate|an hour|per hour)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 397).clone());
    }
    return Ok(V::None);
}
static SIG__wage_rate: rt::Sig = rt::Sig { name: "_wage_rate", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A computed maths reply, or None when the line is not a calculation.
pub fn solve(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_answer = V::Undef;
    v_clean = { let o810 = rt::get(&{ let o812 = v_understood.clone(); if rt::truthy(&o812) { o812 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 232 /* clean */))?; if rt::truthy(&o810) { o810 } else { rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])? } };
    if rt::truthy(&crate::memory::topics::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WAGE_CUE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__WAGE_CONTEXT), "search", &[v_clean.clone()], &[])?)) {
        v_said = { let o813 = self::_wage(&[v_clean.clone()])?; if rt::truthy(&o813) { o813 } else { self::_wage_rate(&[v_clean.clone()])? } };
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    'l816: for x814 in rt::iter(&V::tuple({ let mut i815: Vec<V> = Vec::new();
i815.push(self::_quadratic(&[v_clean.clone()])?);
i815.push(self::_simplify(&[v_clean.clone()])?);
i815.push(self::_add_fractions(&[v_clean.clone()])?);
i815.push(self::_the_factors(&[v_clean.clone()])?);
i815.push(self::_common_factors(&[v_clean.clone()])?);
i815.push(self::_round_to(&[v_clean.clone()])?);
i815.push(self::_circle_measure(&[v_clean.clone()])?);
i815.push(self::_box_volume(&[v_clean.clone()])?);
i815.push(self::_equation(&[v_clean.clone()])?);
i815.push(self::_root(&[v_clean.clone()])?);
i815.push(self::_roots(&[v_clean.clone()])?);
i815.push(self::_prime(&[v_clean.clone()])?);
i815.push(self::_what_percent(&[v_clean.clone()])?);
i815.push(self::_percent_on(&[v_clean.clone()])?);
i815.push(self::_a_share_of_a_group(&[v_clean.clone()])?);
i815.push(self::_fraction_decimal(&[v_clean.clone()])?);
i815.push(self::_fraction(&[v_clean.clone()])?);
i815.push(self::_fraction_of(&[v_clean.clone()])?);
i815.push(self::_share(&[v_clean.clone()])?);
i815.push(self::_percent(&[v_clean.clone()])?);
i815.push(self::_percentage_change(&[v_clean.clone()])?);
i815.push(self::_percent_rise(&[v_clean.clone()])?);
i815.push(self::_percent_of_the_figure_in_the_chat(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_tip(&[v_clean.clone()])?);
i815.push(self::_left_on_the_bill(&[v_clean.clone()])?);
i815.push(self::_wage(&[v_clean.clone()])?);
i815.push(self::_travel(&[v_clean.clone()])?);
i815.push(self::_at_a_pace(&[v_clean.clone(), v_memory.clone(), V::Bool(false)])?);
i815.push(self::_save_by_a_date(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_save_time(&[v_clean.clone()])?);
i815.push(self::_saving(&[v_clean.clone()])?);
i815.push(self::_time_to_reach(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_a_goal_without_a_rate(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_time_at_a_new_rate(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_time_at_a_new_total(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_time_without_a_goal(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_figure_just_given(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_deadline_for_a_goal(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_save_by_a_date(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_each_month_for_a_goal(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_a_working_week(&[v_clean.clone()])?);
i815.push(self::_convert(&[v_clean.clone(), v_memory.clone()])?);
i815.push(self::_unit_fact(&[v_clean.clone()])?);
i815.push(self::_average(&[v_clean.clone()])?);
i815.push(self::_area(&[v_clean.clone()])?);
i815.push(self::_perimeter_of_a_room(&[v_clean.clone()])?);
i815.push(self::_days_in_month(&[v_clean.clone()])?);
i815.push(self::_today(&[v_clean.clone()])?);
i815.push(self::_days_until(&[v_clean.clone()])?);
i815.push(self::_date_counted_from_today(&[v_clean.clone()])?);
i815.push(self::_days_until_easter(&[v_clean.clone()])?);
i815.push(self::_named_day_date(&[v_clean.clone()])?);
i815.push(self::_the_weekday_of_a_date(&[v_clean.clone()])?);
i815.push(self::_next_bank_holiday(&[v_clean.clone()])?);
i815.push(self::_days_until_a_relative_day(&[v_clean.clone()])?);
i815.push(self::_days_until_a_named_day(&[v_clean.clone()])?);
i815.push(self::_days_until_a_month_or_season(&[v_clean.clone()])?);
i815.push(self::_days_left_in_the_month_or_the_year(&[v_clean.clone()])?);
i815.push(self::_working_days_or_weekends_until(&[v_clean.clone()])?);
i815.push(self::_how_long_ago(&[v_clean.clone()])?); i815 }))? {
        v_answer = x814;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    return Ok(self::_calc(&[v_clean.clone()])?);
}
static SIG_solve: rt::Sig = rt::Sig { name: "solve", params: &["text", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// The numbers the line types out, in order: "the median of 3, 5 and 10" is 3, 5 and 10.
pub fn _figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_findall, &[rt::k(K + 398 /* (?<![\\w.])\\d+(?:\\.\\d+)? */).clone(), v_clean.clone()], &[])?;
    return Ok(V::list({ let mut l817: Vec<V> = Vec::new();
    for x818 in rt::iter(&v_found)? {
    let v_number = x818;
    l817.push(rt::b(B::fractions_Fraction, &[v_number.clone()], &[])?);
    }
l817 }));
}
static SIG__figures: rt::Sig = rt::Sig { name: "_figures", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::eq(&rt::getattr(&v_value, "denominator")?, &V::Int(1)) {
        return Ok(rt::str(&rt::getattr(&v_value, "numerator")?));
    }
    return Ok(rt::method(&rt::method(&{ let mut s819 = String::new(); rt::push_format(&mut s819, &rt::b(B::float, &[v_value.clone()], &[])?, &{ let mut s820 = String::new(); s820.push_str(".2f"); V::from(s820) })?; V::from(s819) }, "rstrip", &[rt::k(K + 1 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?);
}
static SIG__short: rt::Sig = rt::Sig { name: "_short", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names the statistic it asks about, rather than pointing at a thing.
pub fn _names_a_statistic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    v_words = V::list({ let mut l821: Vec<V> = Vec::new();
    for x822 in rt::iter(&rt::split(&v_asked)?)? {
    let v_word = x822;
    l821.push(rt::method(&v_word, "strip", &[rt::k(K + 399 /* ?.!, */).clone()], &[])?);
    }
l821 });
    'l824: for x823 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w825 = x823;
        let u825 = rt::unpack(&w825, 2)?;
        v_index = u825[0].clone();
        v_word = u825[1].clone();
        if !rt::contains(&rt::g(n::G__STATISTIC_WORDS), &v_word)? {
            continue 'l824;
        }
        if rt::contains(&rt::g(n::G__MEAN_VERB), &v_word)? {
            v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 5 /*  */).clone() };
            if rt::contains(&rt::g(n::G__POINTS_AT_A_THING), &v_before)? {
                continue 'l824;
            }
            if { let mut r826 = false;
            'g826: for x827 in rt::iter(&v_words)? {
            let v_other = x827;
            if rt::contains(&rt::g(n::G__OTHER_STATISTICS), &v_other)? { r826 = true; break 'g826; }
            }
r826 } {
                continue 'l824;
            }
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_statistic: rt::Sig = rt::Sig { name: "_names_a_statistic", params: &["asked"], positional: 1, vararg: false, kwarg: false };

pub fn _about_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    v_words = rt::split(&v_asked)?;
    v_i = rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?;
    'l828: loop {
        if !(rt::gt(&v_i, &V::Int(0))? && rt::contains(&rt::g(n::G__AVERAGE_FILLER), &rt::method(&rt::index(&v_words, &v_i)?, "strip", &[rt::k(K + 399 /* ?.!, */).clone()], &[])?)? && !rt::contains(&rt::g(n::G__MEAN_VERB), &rt::method(&rt::index(&v_words, &v_i)?, "strip", &[rt::k(K + 399 /* ?.!, */).clone()], &[])?)?) { break 'l828; }
        let z829 = V::Int(1);
        rt::isub(&mut v_i, &z829)?;
    }
    if (rt::gt(&v_i, &V::Int(0))? && rt::contains(&rt::g(n::G__MEAN_VERB), &rt::method(&rt::index(&v_words, &v_i)?, "strip", &[rt::k(K + 399 /* ?.!, */).clone()], &[])?)?) {
        v_words = rt::add(&rt::slice(&v_words, &V::None, &v_i, &V::None)?, &rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?;
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__about_words: rt::Sig = rt::Sig { name: "_about_words", params: &["asked"], positional: 1, vararg: false, kwarg: false };

pub fn _averages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_about = V::Undef;
    let mut v_words = V::Undef;
    let mut v_ordered = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_mean = V::Undef;
    let mut v_middle = V::Undef;
    let mut v_median = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_top = V::Undef;
    let mut v_mode = V::Undef;
    let mut v_total = V::Undef;
    v_clean = { let o833 = rt::get(&{ let o835 = v_understood.clone(); if rt::truthy(&o835) { o835 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 232 /* clean */))?; if rt::truthy(&o833) { o833 } else { { let o830 = rt::get(&{ let o832 = v_understood.clone(); if rt::truthy(&o832) { o832 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 233 /* text */))?; if rt::truthy(&o830) { o830 } else { rt::k(K + 5 /*  */).clone() } } } };
    v_figures = self::_figures(&[v_clean.clone()])?;
    v_asked = rt::lower(&v_clean)?;
    v_about = self::_about_words(&[v_asked.clone()])?;
    if rt::lt(&V::int(rt::len(&v_figures)?), &V::Int(2))? {
        v_words = V::list({ let mut l836: Vec<V> = Vec::new();
        for x837 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 400 /* [a-z']+ */).clone(), v_asked.clone()], &[])?)? {
        let v_word = x837;
        l836.push(v_word.clone());
        }
l836 });
        if ({ let mut r838 = true;
        'g838: for x839 in rt::iter(&v_words)? {
        let v_word = x839;
        if !rt::contains(&rt::g(n::G__AVERAGE_FILLER), &v_word)? { r838 = false; break 'g838; }
        }
r838 } && rt::truthy(&self::_names_a_statistic(&[v_asked.clone()])?)) {
            if ((rt::contains(&v_asked, rt::k(K + 401 /* median */))? && rt::contains(&v_about, rt::k(K + 402 /* mean */))?) || rt::contains(&v_asked, rt::k(K + 403 /* difference */))?) {
                return Ok(rt::g(n::G__AVERAGE_EXPLAIN));
            }
            if rt::contains(&v_asked, rt::k(K + 401 /* median */))? {
                return Ok(rt::g(n::G__MEDIAN_EXPLAIN));
            }
            if rt::contains(&v_asked, rt::k(K + 404 /* mode */))? {
                return Ok(rt::g(n::G__MODE_EXPLAIN));
            }
            return Ok(rt::g(n::G__AVERAGE_EXPLAIN));
        }
        return Ok(V::None);
    }
    v_ordered = rt::b(B::sorted, &[v_figures.clone()], &[])?;
    v_listed = rt::join(rt::k(K + 87 /* ,  */), { let mut l840: Vec<V> = Vec::new();
    for x841 in rt::iter(&v_ordered)? {
    let v_figure = x841;
    l840.push(self::_short(&[v_figure.clone()])?);
    }
l840 })?;
    v_mean = rt::div(&rt::b(B::sum, &[v_ordered.clone()], &[])?, &V::int(rt::len(&v_ordered)?))?;
    v_middle = rt::floor_div(&V::int(rt::len(&v_ordered)?), &V::Int(2))?;
    if rt::truthy(&rt::rem(&V::int(rt::len(&v_ordered)?), &V::Int(2))?) {
        v_median = rt::index(&v_ordered, &v_middle)?;
    } else {
        v_median = rt::div(&rt::add(&rt::index(&v_ordered, &rt::sub(&v_middle, &V::Int(1))?)?, &rt::index(&v_ordered, &v_middle)?)?, &V::Int(2))?;
    }
    v_counts = V::dict(rt::Dict::default());
    'l844: for x843 in rt::iter(&v_ordered)? {
        v_figure = x843;
        let w845 = rt::add(&rt::method(&v_counts, "get", &[v_figure.clone(), V::Int(0)], &[])?, &V::Int(1))?;
        rt::set_index(&v_counts, &v_figure, w845)?;
    }
    v_top = rt::b(B::max, &[rt::method(&v_counts, "values", &[], &[])?], &[])?;
    if rt::contains(&v_asked, rt::k(K + 401 /* median */))? {
        return Ok({ let mut s846 = String::new(); s846.push_str("The median of "); rt::push_str(&mut s846, &v_listed); s846.push_str(" is "); rt::push_str(&mut s846, &self::_short(&[v_median.clone()])?); s846.push_str(": in order, that is the middle one."); V::from(s846) });
    }
    if rt::contains(&v_asked, rt::k(K + 404 /* mode */))? {
        if rt::eq(&v_top, &V::Int(1)) {
            return Ok({ let mut s847 = String::new(); s847.push_str("No number in "); rt::push_str(&mut s847, &v_listed); s847.push_str(" repeats, so there is no mode. The mean is "); rt::push_str(&mut s847, &self::_short(&[v_mean.clone()])?); s847.push_str(" and the median is "); rt::push_str(&mut s847, &self::_short(&[v_median.clone()])?); s847.push_str("."); V::from(s847) });
        }
        v_mode = rt::index(&V::list({ let mut l848: Vec<V> = Vec::new();
        for x849 in rt::iter(&rt::method(&v_counts, "items", &[], &[])?)? {
        let u850 = rt::unpack(&x849, 2)?;
        let v_figure = u850[0].clone();
        let v_count = u850[1].clone();
        if !rt::eq(&v_count, &v_top) { continue; }
        l848.push(v_figure.clone());
        }
l848 }), &V::Int(0))?;
        return Ok({ let mut s851 = String::new(); s851.push_str("The mode of "); rt::push_str(&mut s851, &v_listed); s851.push_str(" is "); rt::push_str(&mut s851, &self::_short(&[v_mode.clone()])?); s851.push_str(", the number that appears most often."); V::from(s851) });
    }
    v_total = rt::b(B::sum, &[v_ordered.clone()], &[])?;
    return Ok({ let mut s852 = String::new(); s852.push_str("The mean of "); rt::push_str(&mut s852, &v_listed); s852.push_str(" is "); rt::push_str(&mut s852, &self::_short(&[v_mean.clone()])?); s852.push_str(": they add to "); rt::push_str(&mut s852, &self::_short(&[v_total.clone()])?); s852.push_str(" and "); rt::push_str(&mut s852, &self::_short(&[v_total.clone()])?); s852.push_str(" ÷ "); rt::push_str(&mut s852, &V::int(rt::len(&v_ordered)?)); s852.push_str(" = "); rt::push_str(&mut s852, &self::_short(&[v_mean.clone()])?); s852.push_str("."); V::from(s852) });
}
static SIG__averages: rt::Sig = rt::Sig { name: "_averages", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about rounding a number, not about working round something.
///
/// A digit anywhere in the line is the plain sign of it - "round 3.456 to two decimal places",
/// "what is 2.5 rounded to the nearest whole number", "round 47 to the nearest ten". Without one
/// the line has to name the thing: "how do you round numbers", "what are the rules for rounding".
pub fn _a_rounding_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o856 = rt::get(&{ let o858 = v_understood.clone(); if rt::truthy(&o858) { o858 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 232 /* clean */))?; if rt::truthy(&o856) { o856 } else { { let o853 = rt::get(&{ let o855 = v_understood.clone(); if rt::truthy(&o855) { o855 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 233 /* text */))?; if rt::truthy(&o853) { o853 } else { rt::k(K + 5 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28 /* \\d */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_ROUNDING_NAMED), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_rounding_question: rt::Sig = rt::Sig { name: "_a_rounding_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The card needs the verb and needs a number or the name: "round work" is neither.
pub fn _rounding_is_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o859 = self::_round_is_the_verb(&[v_understood.clone()])?; if !rt::truthy(&o859) { o859 } else { self::_a_rounding_question(&[v_understood.clone()])? } });
}
static SIG__rounding_is_the_ask: rt::Sig = rt::Sig { name: "_rounding_is_the_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when "round" in the line is the maths verb rather than a way of saying "around".
pub fn _round_is_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 7 /*   */), { let mut l860: Vec<V> = Vec::new();
    for x861 in rt::iter(rt::k(K + 405))? {
    let v_key = x861;
    l860.push(rt::str(&{ let o862 = rt::get(&{ let o864 = v_understood.clone(); if rt::truthy(&o864) { o864 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o862) { o862 } else { rt::k(K + 5 /*  */).clone() } }));
    }
l860 })?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ROUND_IS_AROUND), "search", &[v_said.clone()], &[])?)));
}
static SIG__round_is_the_verb: rt::Sig = rt::Sig { name: "_round_is_the_verb", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks what to do with the hour rather than what it pays.
pub fn _not_a_spare_hour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o867 = rt::get(&v_said, rt::k(K + 232 /* clean */))?; if rt::truthy(&o867) { o867 } else { { let o866 = rt::get(&v_said, rt::k(K + 233 /* text */))?; if rt::truthy(&o866) { o866 } else { rt::k(K + 5 /*  */).clone() } } } }))?;
    if { let mut r868 = false;
    'g868: for x869 in rt::iter(&rt::g(n::G__FREE_TIME_ASK))? {
    let v_phrase = x869;
    if rt::contains(&v_line, &v_phrase)? { r868 = true; break 'g868; }
    }
r868 } {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_OF_TIME), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PAY_WORD), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_spare_hour: rt::Sig = rt::Sig { name: "_not_a_spare_hour", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The definition, with the test of a number added only when the line asks how to test one.
pub fn _prime_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o873 = rt::get(&{ let o875 = v_understood.clone(); if rt::truthy(&o875) { o875 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 232 /* clean */))?; if rt::truthy(&o873) { o873 } else { { let o870 = rt::get(&{ let o872 = v_understood.clone(); if rt::truthy(&o872) { o872 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 233 /* text */))?; if rt::truthy(&o870) { o870 } else { rt::k(K + 5 /*  */).clone() } } } }))?)?], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 406 /* \\b\\d+\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 407 /* \\b(how|work out|check|test|tell|know)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::add(&rt::g(n::G_PRIME_DEFINITION), &rt::g(n::G_PRIME_TEST))?);
    }
    return Ok(rt::g(n::G_PRIME_DEFINITION));
}
static SIG__prime_definition: rt::Sig = rt::Sig { name: "_prime_definition", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_rate_put_right, rt::import_from(crate::memory::saving::ID, "a_rate_put_right")?);
    rt::gset(n::G_the_money_already_held, rt::import_from(crate::memory::saving::ID, "the_money_already_held")?);
    rt::gset(n::G_the_pot_said_alone, rt::import_from(crate::memory::saving::ID, "the_pot_said_alone")?);
    rt::gset(n::G_in_a_safety_thread, rt::import_from(crate::memory::topics::ID, "in_a_safety_thread")?);
    rt::gset(n::G_units, rt::import_from(crate::knowledge::ID, "units")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 408).clone());
    rt::gset(n::G_MONTHS, rt::k(K + 409).clone());
    rt::gset(n::G__NUMBER, rt::k(K + 410 /* -?\\d+(?:[.,]\\d+)? */).clone());
    rt::gset(n::G__number, rt::def(&SIG__number, vec![], self::_number));
    rt::gset(n::G__parse, rt::def(&SIG__parse, vec![], self::_parse));
    rt::gset(n::G__eval, rt::def(&SIG__eval, vec![], self::_eval));
    rt::gset(n::G__expression, rt::def(&SIG__expression, vec![], self::_expression));
    rt::gset(n::G__calc, rt::def(&SIG__calc, vec![], self::_calc));
    rt::gset(n::G__root, rt::def(&SIG__root, vec![], self::_root));
    rt::gset(n::G__roots, rt::def(&SIG__roots, vec![], self::_roots));
    rt::gset(n::G__prime, rt::def(&SIG__prime, vec![], self::_prime));
    rt::gset(n::G__FRACTIONS, rt::k(K + 411).clone());
    rt::gset(n::G__COUNTS, rt::k(K + 412).clone());
    rt::gset(n::G__COUNT, rt::k(K + 413).clone());
    rt::gset(n::G__PART, rt::k(K + 414).clone());
    rt::gset(n::G__AMOUNT, rt::k(K + 415).clone());
    rt::gset(n::G__FRACTION_UNITS, rt::k(K + 416).clone());
    rt::gset(n::G__SINGULAR, rt::k(K + 417).clone());
    rt::gset(n::G__CUP_IN_TBSP, V::Int(16));
    rt::gset(n::G__CUP_IN_ML, V::Int(240));
    rt::gset(n::G__FRACTION_OF_FRACTION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 418 /* \\b(?:(?: */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 419 /* )\\s+)? */))?, &rt::g_checked(n::G__PART, "_PART")?)?, rt::k(K + 420 /* \\s+of\\s+(?:a\\s+|an\\s+)? */))?, &rt::g_checked(n::G__AMOUNT, "_AMOUNT")?)?, rt::k(K + 421 /* (?:\\s+of)?\\s+(?:a\\s+|an\\s+)? */))?, &rt::g_checked(n::G__FRACTION_UNITS, "_FRACTION_UNITS")?)?, rt::k(K + 317 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G__FRACTION_OF_A_FRACTION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 418 /* \\b(?:(?: */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 419 /* )\\s+)? */))?, &rt::g_checked(n::G__PART, "_PART")?)?, rt::k(K + 422))?, &V::Int(0))?);
    rt::gset(n::G__as_fraction, rt::def(&SIG__as_fraction, vec![], self::_as_fraction));
    rt::gset(n::G__fraction_text, rt::def(&SIG__fraction_text, vec![], self::_fraction_text));
    rt::gset(n::G__fraction_of_a_fraction, rt::def(&SIG__fraction_of_a_fraction, vec![], self::_fraction_of_a_fraction));
    rt::gset(n::G__fraction_of, rt::def(&SIG__fraction_of, vec![], self::_fraction_of));
    rt::gset(n::G__share_reply, rt::def(&SIG__share_reply, vec![], self::_share_reply));
    rt::gset(n::G__A_COUNT, rt::k(K + 423 /* (?:\\d+|two|three|four|five|six|seven|eight|nine|ten) */).clone());
    rt::gset(n::G__COUNT_VALUE, rt::k(K + 424).clone());
    rt::gset(n::G__count_value, rt::def(&SIG__count_value, vec![], self::_count_value));
    rt::gset(n::G__share, rt::def(&SIG__share, vec![], self::_share));
    rt::gset(n::G__dec, rt::def(&SIG__dec, vec![V::Undef, V::Int(6)], self::_dec));
    rt::gset(n::G__fraction_decimal, rt::def(&SIG__fraction_decimal, vec![], self::_fraction_decimal));
    rt::gset(n::G__exact_decimal, rt::def(&SIG__exact_decimal, vec![], self::_exact_decimal));
    rt::gset(n::G__fraction, rt::def(&SIG__fraction, vec![], self::_fraction));
    rt::gset(n::G__FRACTION, rt::k(K + 425 /* (\\d+)\\s*(?:/|over|upon)\\s*(\\d+) */).clone());
    rt::gset(n::G__PLACES, rt::k(K + 426).clone());
    rt::gset(n::G__reduced, rt::def(&SIG__reduced, vec![], self::_reduced));
    rt::gset(n::G__simplify, rt::def(&SIG__simplify, vec![], self::_simplify));
    rt::gset(n::G__add_fractions, rt::def(&SIG__add_fractions, vec![], self::_add_fractions));
    rt::gset(n::G__factors_in_list, rt::def(&SIG__factors_in_list, vec![], self::_factors_in_list));
    rt::gset(n::G__said_list, rt::def(&SIG__said_list, vec![], self::_said_list));
    rt::gset(n::G__the_factors, rt::def(&SIG__the_factors, vec![], self::_the_factors));
    rt::gset(n::G__common_factors, rt::def(&SIG__common_factors, vec![], self::_common_factors));
    rt::gset(n::G__NEAREST, rt::k(K + 427).clone());
    rt::gset(n::G__round_to, rt::def(&SIG__round_to, vec![], self::_round_to));
    rt::gset(n::G__places, rt::def(&SIG__places, vec![], self::_places));
    rt::gset(n::G__circle_measure, rt::def(&SIG__circle_measure, vec![], self::_circle_measure));
    rt::gset(n::G__box_volume, rt::def(&SIG__box_volume, vec![], self::_box_volume));
    rt::gset(n::G__MATHS_WORDS, rt::k(K + 428).clone());
    rt::gset(n::G__QUADRATIC_ASK, rt::k(K + 429).clone());
    rt::gset(n::G__FACTOR_ASK, rt::k(K + 430).clone());
    rt::gset(n::G__factorised, rt::def(&SIG__factorised, vec![], self::_factorised));
    rt::gset(n::G__gcd, rt::def(&SIG__gcd, vec![], self::_gcd));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__quadratic, rt::def(&SIG__quadratic, vec![], self::_quadratic));
    rt::gset(n::G__equation, rt::def(&SIG__equation, vec![], self::_equation));
    rt::gset(n::G__percent, rt::def(&SIG__percent, vec![], self::_percent));
    rt::gset(n::G__percentage_change, rt::def(&SIG__percentage_change, vec![], self::_percentage_change));
    rt::gset(n::G__amount, rt::def(&SIG__amount, vec![], self::_amount));
    rt::gset(n::G__what_percent, rt::def(&SIG__what_percent, vec![], self::_what_percent));
    rt::gset(n::G__a_share_of_a_group, rt::def(&SIG__a_share_of_a_group, vec![], self::_a_share_of_a_group));
    rt::gset(n::G__percent_on, rt::def(&SIG__percent_on, vec![], self::_percent_on));
    rt::gset(n::G__PERCENT_UP, rt::k(K + 431).clone());
    rt::gset(n::G__PERCENT_DOWN, rt::k(K + 432).clone());
    rt::gset(n::G__PERCENT_ADVICE, rt::k(K + 433).clone());
    rt::gset(n::G__MONEY_WORD, rt::pattern(rt::k(K + 434), &V::Int(0))?);
    rt::gset(n::G__percent_rise, rt::def(&SIG__percent_rise, vec![], self::_percent_rise));
    rt::gset(n::G__PERCENT_ASK_TAIL, rt::pattern(rt::k(K + 435), &V::Int(0))?);
    rt::gset(n::G__PERCENT_ASK_WORD, rt::pattern(rt::k(K + 436), &V::Int(0))?);
    rt::gset(n::G__amount_in_the_chat, rt::def(&SIG__amount_in_the_chat, vec![], self::_amount_in_the_chat));
    rt::gset(n::G__percent_of_the_figure_in_the_chat, rt::def(&SIG__percent_of_the_figure_in_the_chat, vec![], self::_percent_of_the_figure_in_the_chat));
    rt::gset(n::G__tip, rt::def(&SIG__tip, vec![], self::_tip));
    rt::gset(n::G__YOU_LEFT, rt::pattern(rt::k(K + 437), &V::Int(0))?);
    rt::gset(n::G__YOU_LEFT_ANYWHERE, rt::pattern(rt::k(K + 438), &V::Int(0))?);
    rt::gset(n::G__BILL_WORD, rt::pattern(rt::k(K + 439 /* \\b(?:bill|tip|meal|dinner|lunch|check|tab|round|service)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_NOTE, rt::k(K + 440).clone());
    rt::gset(n::G__two_places, rt::def(&SIG__two_places, vec![], self::_two_places));
    rt::gset(n::G__left_on_the_bill, rt::def(&SIG__left_on_the_bill, vec![], self::_left_on_the_bill));
    rt::gset(n::G__save_time, rt::def(&SIG__save_time, vec![], self::_save_time));
    rt::gset(n::G__PAY_WORDS, rt::pattern(rt::k(K + 441), &V::Int(0))?);
    rt::gset(n::G__NOT_PAY, rt::pattern(rt::k(K + 442), &V::Int(0))?);
    rt::gset(n::G__RATE, rt::pattern(rt::k(K + 443), &V::Int(0))?);
    rt::gset(n::G__HOURS_WEEK, rt::pattern(rt::k(K + 444), &V::Int(0))?);
    rt::gset(n::G__ANNUAL, rt::pattern(rt::k(K + 445), &V::Int(0))?);
    rt::gset(n::G__MONEY_BESIDE, rt::pattern(rt::k(K + 446), &V::Int(2))?);
    rt::gset(n::G__money, rt::def(&SIG__money, vec![], self::_money));
    rt::gset(n::G__annual_pay, rt::def(&SIG__annual_pay, vec![], self::_annual_pay));
    rt::gset(n::G__wage, rt::def(&SIG__wage, vec![], self::_wage));
    rt::gset(n::G__travel, rt::def(&SIG__travel, vec![], self::_travel));
    rt::gset(n::G__PACES, rt::k(K + 447).clone());
    rt::gset(n::G__A_PACE_WORD, rt::pattern(&rt::join(rt::k(K + 353 /* | */), { let mut l876: Vec<V> = Vec::new();
    for x877 in rt::iter(&rt::g_checked(n::G__PACES, "_PACES")?)? {
    let u878 = rt::unpack_star(&x877, 1, 0)?;
    let v_pattern = u878[0].clone();
    let v__ = u878[1].clone();
    l876.push(v_pattern.clone());
    }
l876 })?, &V::Int(0))?);
    rt::gset(n::G__DISTANCE, rt::pattern(rt::k(K + 448), &V::Int(0))?);
    rt::gset(n::G__AFTER_HALF, rt::pattern(rt::k(K + 449 /* \\bhalf (?:a|an|one)\\s*(?:mile|km|kilometre|kilometer)\\b */), &V::Int(0))?);
    rt::gset(n::G__distance_in_miles, rt::def(&SIG__distance_in_miles, vec![], self::_distance_in_miles));
    rt::gset(n::G__duration, rt::def(&SIG__duration, vec![], self::_duration));
    rt::gset(n::G__TO_WORK, rt::pattern(rt::k(K + 450), &V::Int(0))?);
    rt::gset(n::G__A_DISTANCE_STATED, rt::pattern(rt::k(K + 451), &V::Int(0))?);
    rt::gset(n::G__IS_THAT_TOO_MUCH, rt::pattern(rt::k(K + 452), &V::Int(0))?);
    rt::gset(n::G__the_size_of_the_trip, rt::def(&SIG__the_size_of_the_trip, vec![], self::_the_size_of_the_trip));
    rt::gset(n::G__the_way_it_is_done, rt::def(&SIG__the_way_it_is_done, vec![V::Undef, V::Int(4)], self::_the_way_it_is_done));
    rt::gset(n::G__at_a_pace, rt::def(&SIG__at_a_pace, vec![V::Undef, V::None, V::Bool(false)], self::_at_a_pace));
    rt::gset(n::G__convert, rt::def(&SIG__convert, vec![V::Undef, V::None], self::_convert));
    rt::gset(n::G_TIME_ASKED, rt::pattern(rt::k(K + 453), &V::Int(0))?);
    rt::gset(n::G_WHAT_IF, rt::pattern(rt::k(K + 454 /* \\bwhat if (?:i|we)\\b|\\band if (?:i|we)\\b */), &V::Int(0))?);
    rt::gset(n::G_ABOUT_ASK, rt::pattern(rt::k(K + 455 /* \\b(?:what|how) about\\b */), &V::Int(0))?);
    rt::gset(n::G_CLOCK, rt::pattern(rt::k(K + 456), &V::Int(0))?);
    rt::gset(n::G_TAKES, rt::pattern(rt::k(K + 457), &V::Int(0))?);
    rt::gset(n::G_A_HORIZON, rt::pattern(rt::k(K + 458), &V::Int(0))?);
    rt::gset(n::G_TIME_ELSEWHERE, rt::pattern(rt::k(K + 459), &V::Int(0))?);
    rt::gset(n::G_RATE, rt::pattern(rt::k(K + 460), &V::Int(0))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 461), &V::Int(0))?);
    rt::gset(n::G_TOWARDS, rt::pattern(rt::k(K + 462), &V::Int(0))?);
    rt::gset(n::G_CLAUSE_SPLIT, rt::pattern(rt::k(K + 463 /* [,;.]|\\band\\b|\\bbut\\b|\\bthen\\b|\\bso\\b */), &V::Int(0))?);
    rt::gset(n::G_SAVING_CLAUSE, rt::pattern(rt::k(K + 464), &V::Int(0))?);
    rt::gset(n::G_SPENDING_CLAUSE, rt::pattern(rt::k(K + 465), &V::Int(0))?);
    rt::gset(n::G_OWED, rt::pattern(rt::k(K + 466), &V::Int(2))?);
    rt::gset(n::G_A_DEBT_CLEARED, rt::pattern(rt::k(K + 467), &V::Int(2))?);
    rt::gset(n::G__rate_clause, rt::def(&SIG__rate_clause, vec![], self::_rate_clause));
    rt::gset(n::G_PERIODS, { let mut d879 = rt::Dict::default();
rt::dict_put(&mut d879, rt::k(K + 300 /* day */).clone(), rt::div(&V::Int(1), &V::Float(30.44))?)?;
rt::dict_put(&mut d879, rt::k(K + 288 /* week */).clone(), rt::div(&V::Int(1), &V::Float(4.345))?)?;
rt::dict_put(&mut d879, rt::k(K + 468 /* fortnight */).clone(), rt::div(&V::Int(1), &V::Float(2.17))?)?;
rt::dict_put(&mut d879, rt::k(K + 220 /* month */).clone(), V::Int(1))?;
rt::dict_put(&mut d879, rt::k(K + 226 /* year */).clone(), V::Int(12))?;
V::dict(d879) });
    rt::gset(n::G__user_lines, rt::def(&SIG__user_lines, vec![V::Undef, V::Int(8)], self::_user_lines));
    rt::gset(n::G__a_rate_was_said, rt::def(&SIG__a_rate_was_said, vec![], self::_a_rate_was_said));
    rt::gset(n::G__rate_in_chat, rt::def(&SIG__rate_in_chat, vec![], self::_rate_in_chat));
    rt::gset(n::G_SAID_A_RATE, rt::pattern(rt::k(K + 469), &V::Int(2))?);
    rt::gset(n::G_WORKED, rt::pattern(rt::k(K + 470), &V::Int(2))?);
    rt::gset(n::G__worked_in_chat, rt::def(&SIG__worked_in_chat, vec![V::Undef, V::None], self::_worked_in_chat));
    rt::gset(n::G__TENS_WORDS, rt::k(K + 471).clone());
    rt::gset(n::G__WORD_THOUSANDS, rt::pattern(&rt::add(&rt::add(rt::k(K + 472 /* \\b( */), &rt::method(rt::k(K + 353 /* | */), "join", &[rt::g_checked(n::G__TENS_WORDS, "_TENS_WORDS")?], &[])?)?, rt::k(K + 473 /* )\\s+(?:grand|thousand)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__NUMBER_THOUSANDS, rt::pattern(rt::k(K + 474 /* (?<![\\w.])(\\d+(?:\\.\\d+)?)\\s*(?:grand|thousand)\\b */), &V::Int(2))?);
    rt::gset(n::G__K_THOUSANDS_HERE, rt::pattern(rt::k(K + 475 /* (?<![\\w.])(\\d+(?:\\.\\d+)?)\\s*k\\b */), &V::Int(2))?);
    rt::gset(n::G__MONEY_HERE, rt::pattern(rt::k(K + 476), &V::Int(2))?);
    rt::gset(n::G__sums, rt::def(&SIG__sums, vec![], self::_sums));
    rt::gset(n::G__goal_in_chat, rt::def(&SIG__goal_in_chat, vec![V::Undef, V::None], self::_goal_in_chat));
    rt::gset(n::G__rate_and_total, rt::def(&SIG__rate_and_total, vec![], self::_rate_and_total));
    rt::gset(n::G__in_months, rt::def(&SIG__in_months, vec![], self::_in_months));
    rt::gset(n::G__duration_reply, rt::def(&SIG__duration_reply, vec![], self::_duration_reply));
    rt::gset(n::G__time_to_reach, rt::def(&SIG__time_to_reach, vec![], self::_time_to_reach));
    rt::gset(n::G__asks_a_new_sum, rt::def(&SIG__asks_a_new_sum, vec![], self::_asks_a_new_sum));
    rt::gset(n::G__last_takes, rt::def(&SIG__last_takes, vec![], self::_last_takes));
    rt::gset(n::G__time_at_a_new_rate, rt::def(&SIG__time_at_a_new_rate, vec![], self::_time_at_a_new_rate));
    rt::gset(n::G__time_at_a_new_total, rt::def(&SIG__time_at_a_new_total, vec![], self::_time_at_a_new_total));
    rt::gset(n::G__time_without_a_goal, rt::def(&SIG__time_without_a_goal, vec![], self::_time_without_a_goal));
    rt::gset(n::G__SMALLER_PERIOD, rt::k(K + 477).clone());
    rt::gset(n::G__each_hundred, rt::def(&SIG__each_hundred, vec![], self::_each_hundred));
    rt::gset(n::G_MONEY_GOAL, rt::pattern(rt::k(K + 478), &V::Int(0))?);
    rt::gset(n::G__a_saving_goal_in_chat, rt::def(&SIG__a_saving_goal_in_chat, vec![], self::_a_saving_goal_in_chat));
    rt::gset(n::G__the_plan_figure, rt::def(&SIG__the_plan_figure, vec![], self::_the_plan_figure));
    rt::gset(n::G_ASKED_FOR_RATE, rt::k(K + 479 /* how much could you set aside each month? */).clone());
    rt::gset(n::G__a_goal_without_a_rate, rt::def(&SIG__a_goal_without_a_rate, vec![], self::_a_goal_without_a_rate));
    rt::gset(n::G_ASKED_FOR_FIGURE, rt::k(K + 480 /* the figure you are saving towards */).clone());
    rt::gset(n::G_JUST_A_TOTAL, rt::pattern(rt::k(K + 481), &V::Int(0))?);
    rt::gset(n::G__a_new_total_only, rt::def(&SIG__a_new_total_only, vec![], self::_a_new_total_only));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__figure_just_given, rt::def(&SIG__figure_just_given, vec![], self::_figure_just_given));
    rt::gset(n::G_HOW_MUCH_EACH, rt::pattern(rt::k(K + 482), &V::Int(0))?);
    rt::gset(n::G_A_BARE_RATE_ASK, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G_EACH_PERIOD, rt::pattern(rt::k(K + 484 /* \\b(?:each|a|per|every|once a)\\s+(day|week|fortnight|month)\\b */), &V::Int(0))?);
    rt::gset(n::G_PERIODS_IN_A_YEAR, rt::k(K + 485).clone());
    rt::gset(n::G_DEADLINE_NAMED, rt::pattern(rt::k(K + 486), &V::Int(0))?);
    rt::gset(n::G_GOAL, rt::pattern(rt::k(K + 487), &V::Int(0))?);
    rt::gset(n::G__each_month_for_a_goal, rt::def(&SIG__each_month_for_a_goal, vec![], self::_each_month_for_a_goal));
    rt::gset(n::G_HORIZON_SAID, rt::pattern(rt::k(K + 488), &V::Int(0))?);
    rt::gset(n::G_HORIZON_COUNTS, rt::k(K + 489).clone());
    rt::gset(n::G_PAST_REPORT, rt::pattern(rt::k(K + 490), &V::Int(0))?);
    rt::gset(n::G_DEADLINE_DAYS, rt::k(K + 491).clone());
    rt::gset(n::G_MONTH_NUMBERS, rt::k(K + 492).clone());
    rt::gset(n::G_K_THOUSANDS, rt::pattern(rt::k(K + 475 /* (?<![\\w.])(\\d+(?:\\.\\d+)?)\\s*k\\b */), &V::Int(0))?);
    rt::gset(n::G_A_DATE_FOR_THE_THING, rt::pattern(rt::k(K + 493), &V::Int(2))?);
    rt::gset(n::G_SAVE_VERB, rt::pattern(rt::k(K + 494), &V::Int(0))?);
    rt::gset(n::G_SAVING_CUE, rt::pattern(rt::k(K + 495), &V::Int(0))?);
    rt::gset(n::G__k_as_money, rt::def(&SIG__k_as_money, vec![], self::_k_as_money));
    rt::gset(n::G__easter_day, rt::def(&SIG__easter_day, vec![], self::_easter_day));
    rt::gset(n::G_A_DEADLINE_DAY, rt::pattern(rt::k(K + 496 /* \\b(\\d{1,2})(?:st|nd|rd|th)\\s+(?:of\\s+)?([a-z]+)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_last_day_of, rt::def(&SIG__the_last_day_of, vec![], self::_the_last_day_of));
    rt::gset(n::G__a_named_deadline, rt::def(&SIG__a_named_deadline, vec![V::Undef, V::None], self::_a_named_deadline));
    rt::gset(n::G__save_by_a_date, rt::def(&SIG__save_by_a_date, vec![], self::_save_by_a_date));
    rt::gset(n::G__a_total_by_a_date, rt::def(&SIG__a_total_by_a_date, vec![V::Undef, V::Undef, V::Undef, V::None], self::_a_total_by_a_date));
    rt::gset(n::G__a_month_for_the_deadline_in_chat, rt::def(&SIG__a_month_for_the_deadline_in_chat, vec![], self::_a_month_for_the_deadline_in_chat));
    rt::gset(n::G__deadline_for_a_goal, rt::def(&SIG__deadline_for_a_goal, vec![], self::_deadline_for_a_goal));
    rt::gset(n::G__asked_period, rt::def(&SIG__asked_period, vec![], self::_asked_period));
    rt::gset(n::G__a_deadline_in_chat, rt::def(&SIG__a_deadline_in_chat, vec![], self::_a_deadline_in_chat));
    rt::gset(n::G__saving, rt::def(&SIG__saving, vec![], self::_saving));
    rt::gset(n::G__average, rt::def(&SIG__average, vec![], self::_average));
    rt::gset(n::G__LENGTH_UNIT, rt::k(K + 497).clone());
    rt::gset(n::G__LENGTH, rt::k(K + 498).clone());
    rt::gset(n::G__SIDE, { let mut s880 = String::new(); s880.push_str("(\\d+(?:\\.\\d+)?)\\s*("); rt::push_str(&mut s880, &rt::g_checked(n::G__LENGTH, "_LENGTH")?); s880.push_str(")?"); V::from(s880) });
    rt::gset(n::G__SIDE_BY_SIDE, rt::pattern(&{ let mut s881 = String::new(); rt::push_str(&mut s881, &rt::g_checked(n::G__SIDE, "_SIDE")?); s881.push_str("\\s*(?:by|x|×|\\*)\\s*(\\d+(?:\\.\\d+)?)\\s*("); rt::push_str(&mut s881, &rt::g_checked(n::G__LENGTH, "_LENGTH")?); s881.push_str(")?(?:\\s*(?:by|x|×|\\*)\\s*(\\d+(?:\\.\\d+)?)\\s*("); rt::push_str(&mut s881, &rt::g_checked(n::G__LENGTH, "_LENGTH")?); s881.push_str(")?)?"); V::from(s881) }, &V::Int(0))?);
    rt::gset(n::G__SQUARE_WORD, rt::k(K + 499).clone());
    rt::gset(n::G__AREA_ASK, rt::k(K + 500).clone());
    rt::gset(n::G__PERIMETER_ASK, rt::k(K + 501).clone());
    rt::gset(n::G__sides, rt::def(&SIG__sides, vec![], self::_sides));
    rt::gset(n::G__SHAPE, rt::pattern(rt::k(K + 502), &V::Int(0))?);
    rt::gset(n::G__AREA_TARGET, rt::k(K + 503).clone());
    rt::gset(n::G__METRES_SQUARED, rt::k(K + 504).clone());
    rt::gset(n::G__SURFACES, rt::k(K + 505).clone());
    rt::gset(n::G__surface, rt::def(&SIG__surface, vec![], self::_surface));
    rt::gset(n::G__square_text, rt::def(&SIG__square_text, vec![], self::_square_text));
    rt::gset(n::G__COUNTED_GAP, rt::k(K + 506).clone());
    rt::gset(n::G__COUNTED, rt::pattern(&rt::add(&rt::add(rt::k(K + 507 /* \\bhow many\\s+ */), &rt::g_checked(n::G__COUNTED_GAP, "_COUNTED_GAP")?)?, rt::k(K + 508))?, &V::Int(0))?);
    rt::gset(n::G__BOUGHT_BY_THE_BAG, rt::k(K + 509).clone());
    rt::gset(n::G__BUYING, rt::pattern(rt::k(K + 510 /* \\bhow (?:much|many)\\b */), &V::Int(0))?);
    rt::gset(n::G__floor_area, rt::def(&SIG__floor_area, vec![], self::_floor_area));
    rt::gset(n::G__perimeter_of_a_room, rt::def(&SIG__perimeter_of_a_room, vec![], self::_perimeter_of_a_room));
    rt::gset(n::G__area, rt::def(&SIG__area, vec![], self::_area));
    rt::gset(n::G__MONTH_TAIL, rt::k(K + 511).clone());
    rt::gset(n::G__month_year, rt::def(&SIG__month_year, vec![], self::_month_year));
    rt::gset(n::G__leap, rt::def(&SIG__leap, vec![], self::_leap));
    rt::gset(n::G__days_in_month, rt::def(&SIG__days_in_month, vec![], self::_days_in_month));
    rt::gset(n::G__CHRISTMAS_TAIL, rt::k(K + 512).clone());
    rt::gset(n::G__CHRISTMAS_DAY, rt::k(K + 513 /* (?:christmas(?: day| eve)?|xmas(?: day| eve)?|crimbo) */).clone());
    rt::gset(n::G__christmas_name, rt::def(&SIG__christmas_name, vec![], self::_christmas_name));
    rt::gset(n::G__christmas_date_of, rt::def(&SIG__christmas_date_of, vec![], self::_christmas_date_of));
    rt::gset(n::G__CHRISTMAS_COUNTDOWN, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 514), &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 515 /* |(?:days|weeks) (?:until|'?till?|to|before)  */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 516))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 517 /* |how long (?:is it )?to go until  */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 518 /* |countdown to  */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 519 /* |(?:how many )?shopping days (?:are )?(?:left|to go) */))?, rt::k(K + 520 /* |is it (?:almost|nearly|close to)  */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 521 /* (?: yet)?|is it  */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 522 /* (?: (?:today|yet|this year))?|(?:the )? */))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 523 /*  countdown) */))?);
    rt::gset(n::G__CHRISTMAS_DATE, rt::k(K + 524).clone());
    rt::gset(n::G__WEEKDAYS, rt::k(K + 525).clone());
    rt::gset(n::G__CHRISTMAS_WEEKDAY, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 526), &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 527))?, &rt::g_checked(n::G__CHRISTMAS_DAY, "_CHRISTMAS_DAY")?)?, rt::k(K + 528 /* (?: this year| this christmas)? on a (?P<guess> */))?, &rt::method(rt::k(K + 353 /* | */), "join", &[rt::g_checked(n::G__WEEKDAYS, "_WEEKDAYS")?], &[])?)?, rt::k(K + 529 /* ) */))?);
    rt::gset(n::G__CHRISTMAS_TODAY, rt::k(K + 530).clone());
    rt::gset(n::G__CHRISTMAS_FIXED, rt::k(K + 531).clone());
    rt::gset(n::G__christmas_day, rt::def(&SIG__christmas_day, vec![rt::k(K + 5 /*  */).clone()], self::_christmas_day));
    rt::gset(n::G__wait_text, rt::def(&SIG__wait_text, vec![V::Undef, rt::k(K + 283 /* Christmas */).clone()], self::_wait_text));
    rt::gset(n::G__months_between, rt::def(&SIG__months_between, vec![], self::_months_between));
    rt::gset(n::G__count_in, rt::def(&SIG__count_in, vec![V::Undef, V::Undef, V::None], self::_count_in));
    rt::gset(n::G__shopping_days, rt::def(&SIG__shopping_days, vec![], self::_shopping_days));
    rt::gset(n::G__countdown_text, rt::def(&SIG__countdown_text, vec![], self::_countdown_text));
    rt::gset(n::G__days_until, rt::def(&SIG__days_until, vec![], self::_days_until));
    rt::gset(n::G__weekday_text, rt::def(&SIG__weekday_text, vec![V::Undef, V::None], self::_weekday_text));
    rt::gset(n::G__EASTER_OFFSETS, rt::k(K + 532).clone());
    rt::gset(n::G__MONTH_NAMES, rt::k(K + 533).clone());
    rt::gset(n::G__ASK_DATE, rt::k(K + 534).clone());
    rt::gset(n::G__DATE_TAIL, rt::k(K + 535).clone());
    rt::gset(n::G__easter_sunday, rt::def(&SIG__easter_sunday, vec![], self::_easter_sunday));
    rt::gset(n::G__feast_year, rt::def(&SIG__feast_year, vec![], self::_feast_year));
    rt::gset(n::G__COUNT_ASK, rt::k(K + 536).clone());
    rt::gset(n::G__COUNTED_EVENT, rt::k(K + 537).clone());
    rt::gset(n::G__MONTHS_SAID, rt::k(K + 538).clone());
    rt::gset(n::G__MONTH_SHORT, rt::k(K + 539).clone());
    rt::gset(n::G__MONTH_WORD, rt::k(K + 540).clone());
    rt::gset(n::G__DAY_MONTH, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 541 /* \\b(?P<day>\\d{1,2})(?:st|nd|rd|th)?\\s+(?:of\\s+)?(?P<month> */), &rt::g_checked(n::G__MONTH_WORD, "_MONTH_WORD")?)?, rt::k(K + 542 /* )\\b|\\b(?P<month2> */))?, &rt::g_checked(n::G__MONTH_WORD, "_MONTH_WORD")?)?, rt::k(K + 543 /* )\\s+(?P<day2>\\d{1,2})(?:st|nd|rd|th)?\\b */))?);
    rt::gset(n::G__month_number, rt::def(&SIG__month_number, vec![], self::_month_number));
    rt::gset(n::G__DAY_ONLY, rt::pattern(rt::k(K + 544), &V::Int(2))?);
    rt::gset(n::G__day_in_a_month, rt::def(&SIG__day_in_a_month, vec![], self::_day_in_a_month));
    rt::gset(n::G__date_the_line_gave, rt::def(&SIG__date_the_line_gave, vec![], self::_date_the_line_gave));
    rt::gset(n::G__SMALL_NUMBER, rt::k(K + 545).clone());
    rt::gset(n::G__HOW_FAR, rt::pattern(rt::k(K + 546), &V::Int(2))?);
    rt::gset(n::G__month_on, rt::def(&SIG__month_on, vec![], self::_month_on));
    rt::gset(n::G__first_of_the_month, rt::def(&SIG__first_of_the_month, vec![], self::_first_of_the_month));
    rt::gset(n::G__relative_day, rt::def(&SIG__relative_day, vec![], self::_relative_day));
    rt::gset(n::G__relative_count_text, rt::def(&SIG__relative_count_text, vec![], self::_relative_count_text));
    rt::gset(n::G__days_until_a_relative_day, rt::def(&SIG__days_until_a_relative_day, vec![], self::_days_until_a_relative_day));
    rt::gset(n::G__date_counted_from_today, rt::def(&SIG__date_counted_from_today, vec![], self::_date_counted_from_today));
    rt::gset(n::G__days_until_a_named_day, rt::def(&SIG__days_until_a_named_day, vec![], self::_days_until_a_named_day));
    rt::gset(n::G__REST_OF_A_PERIOD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 547))?], &[])?);
    rt::gset(n::G__REST_OF_A_PERIOD, rt::pattern(rt::k(K + 548), &V::Int(2))?);
    rt::gset(n::G__days_left_in_the_month_or_the_year, rt::def(&SIG__days_left_in_the_month_or_the_year, vec![], self::_days_left_in_the_month_or_the_year));
    rt::gset(n::G__SINCE_ASK, rt::pattern(rt::k(K + 549), &V::Int(2))?);
    rt::gset(n::G__SINCE_FILLER, rt::pattern(rt::k(K + 550 /* \\b(?:was|is|it|the|on|of|now|already|today|date|day)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_YEAR_IN_THE_LINE, rt::pattern(rt::k(K + 551 /* \\b(1[89]\\d{2}|20\\d{2})\\b */), &V::Int(0))?);
    rt::gset(n::G__year_the_line_gave, rt::def(&SIG__year_the_line_gave, vec![], self::_year_the_line_gave));
    rt::gset(n::G__how_long_ago, rt::def(&SIG__how_long_ago, vec![], self::_how_long_ago));
    rt::gset(n::G__WORKING_ASK, rt::pattern(rt::k(K + 552), &V::Int(2))?);
    rt::gset(n::G__WORKING_LEFT, rt::pattern(rt::k(K + 553), &V::Int(2))?);
    rt::gset(n::G__a_known_day_the_line_names_next, rt::def(&SIG__a_known_day_the_line_names_next, vec![], self::_a_known_day_the_line_names_next));
    rt::gset(n::G__WORKING_SHAPE, rt::pattern(rt::k(K + 554), &V::Int(2))?);
    rt::gset(n::G__a_working_week, rt::def(&SIG__a_working_week, vec![], self::_a_working_week));
    rt::gset(n::G__working_days_or_weekends_until, rt::def(&SIG__working_days_or_weekends_until, vec![], self::_working_days_or_weekends_until));
    rt::gset(n::G__a_known_day_that_has_gone, rt::def(&SIG__a_known_day_that_has_gone, vec![V::Undef, V::None], self::_a_known_day_that_has_gone));
    rt::gset(n::G__days_until_easter, rt::def(&SIG__days_until_easter, vec![], self::_days_until_easter));
    rt::gset(n::G__nth_weekday, rt::def(&SIG__nth_weekday, vec![], self::_nth_weekday));
    rt::gset(n::G__NAMED_DAYS, rt::k(K + 555).clone());
    rt::gset(n::G__named_day_date, rt::def(&SIG__named_day_date, vec![], self::_named_day_date));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__SEASONS, rt::k(K + 556).clone());
    rt::gset(n::G__COUNTED_SUBJECT_TAIL, rt::k(K + 557).clone());
    rt::gset(n::G__THE_TURN_OF_THE_YEAR, rt::k(K + 558).clone());
    rt::gset(n::G__days_until_a_month_or_season, rt::def(&SIG__days_until_a_month_or_season, vec![], self::_days_until_a_month_or_season));
    rt::gset(n::G__BANK_HOLIDAY_TAIL, rt::k(K + 559).clone());
    rt::gset(n::G__BANK_HOLIDAY_NEXT, rt::pattern(&{ let mut s882 = String::new(); s882.push_str("(?:when|what|whats|what's|which)(?:'s| is|s| are| will it be)?\\s+(?:the\\s+)?(?:next|coming|nearest|first)\\s+(?:bank|public)\\s+holiday(?:s)?(?:\\s+(?:after this one|after that|after|next))?"); rt::push_str(&mut s882, &rt::g_checked(n::G__BANK_HOLIDAY_TAIL, "_BANK_HOLIDAY_TAIL")?); V::from(s882) }, &V::Int(0))?);
    rt::gset(n::G__BANK_HOLIDAY_COUNT, rt::pattern(&{ let mut s883 = String::new(); s883.push_str("(?:how many|how long)\\s+(?:days?|weeks?|sleeps?)\\s+(?:is it |are there |left |to go )?(?:until|till|to|before)\\s+(?:the\\s+)?(?:next\\s+)?(?:bank|public)\\s+holiday"); rt::push_str(&mut s883, &rt::g_checked(n::G__BANK_HOLIDAY_TAIL, "_BANK_HOLIDAY_TAIL")?); V::from(s883) }, &V::Int(0))?);
    rt::gset(n::G__BANK_HOLIDAY_LIST, rt::pattern(&{ let mut s884 = String::new(); s884.push_str("(?:when|what)(?:'s| are| is)?\\s+(?:the\\s+|all\\s+the\\s+)?(?:bank|public)\\s+holidays?(?:\\s+(?:this year|next year|in\\s+20\\d\\d|left|left this year|this coming year|which are left|are left|coming up))?"); rt::push_str(&mut s884, &rt::g_checked(n::G__BANK_HOLIDAY_TAIL, "_BANK_HOLIDAY_TAIL")?); V::from(s884) }, &V::Int(0))?);
    rt::gset(n::G__SAYS_WEEKDAY, rt::pattern(rt::k(K + 560), &V::Int(2))?);
    rt::gset(n::G__MONTHS_OR, rt::method(rt::k(K + 353 /* | */), "join", &[rt::b(B::sorted, &[rt::add(&rt::b(B::list, &[rt::g_checked(n::G__MONTHS_SAID, "_MONTHS_SAID")?], &[])?, &rt::b(B::list, &[rt::g_checked(n::G__MONTH_SHORT, "_MONTH_SHORT")?], &[])?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__ordinal, rt::def(&SIG__ordinal, vec![], self::_ordinal));
    rt::gset(n::G__the_weekday_of_a_date, rt::def(&SIG__the_weekday_of_a_date, vec![], self::_the_weekday_of_a_date));
    rt::gset(n::G__the_wider_day, rt::def(&SIG__the_wider_day, vec![], self::_the_wider_day));
    rt::gset(n::G__last_weekday, rt::def(&SIG__last_weekday, vec![], self::_last_weekday));
    rt::gset(n::G__bank_holidays, rt::def(&SIG__bank_holidays, vec![V::Undef, rt::k(K + 385 /* england */).clone()], self::_bank_holidays));
    rt::gset(n::G__BANK_WHERE, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 561 /* \\bscotland\\b|\\bscottish\\b|\\bedinburgh\\b|\\bglasgow\\b */), &V::Int(0))?, rt::k(K + 374 /* scotland */).clone(), rt::k(K + 562 /* in Scotland */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 563 /* \\bnorthern ireland\\b|\\bbelfast\\b|\\bderry\\b */), &V::Int(0))?, rt::k(K + 376 /* northern ireland */).clone(), rt::k(K + 564 /* in Northern Ireland */).clone()])]));
    rt::gset(n::G__bank_where, rt::def(&SIG__bank_where, vec![], self::_bank_where));
    rt::gset(n::G__said_with_a_weekday, rt::def(&SIG__said_with_a_weekday, vec![], self::_said_with_a_weekday));
    rt::gset(n::G__WEEKDAYS, rt::k(K + 565).clone());
    rt::gset(n::G__next_bank_holiday, rt::def(&SIG__next_bank_holiday, vec![], self::_next_bank_holiday));
    rt::gset(n::G__POLITE, rt::k(K + 566).clone());
    rt::gset(n::G__FILLER, rt::k(K + 567).clone());
    rt::gset(n::G__WEEKDAY_WORDS, rt::k(K + 568).clone());
    rt::gset(n::G__MONTH_TITLE, rt::k(K + 533).clone());
    rt::gset(n::G__TODAY_ASK, rt::k(K + 569).clone());
    rt::gset(n::G__day_text, rt::def(&SIG__day_text, vec![], self::_day_text));
    rt::gset(n::G__short_date, rt::def(&SIG__short_date, vec![], self::_short_date));
    rt::gset(n::G__weekday_of, rt::def(&SIG__weekday_of, vec![], self::_weekday_of));
    rt::gset(n::G__today, rt::def(&SIG__today, vec![], self::_today));
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__UNITS, rt::k(K + 570).clone());
    rt::gset(n::G__UNIT, { let mut d885 = rt::Dict::default();
    for x886 in rt::iter(&rt::method(&rt::g_checked(n::G__UNITS, "_UNITS")?, "items", &[], &[])?)? {
    let u887 = rt::unpack(&x886, 2)?;
    let v_name = u887[0].clone();
    let v_aliases = u887[1].clone();
    for x888 in rt::iter(&v_aliases)? {
    let v_alias = x888;
    let (a885, b885) = (v_alias.clone(), v_name.clone());
    rt::dict_put(&mut d885, a885, b885)?;
    }
    }
V::dict(d885) });
    rt::gset(n::G_FACTS, rt::k(K + 571).clone());
    rt::gset(n::G__AMOUNT, rt::k(K + 572 /* (?:how many|number of)\\s+([a-z']+)\\s+(.*) */).clone());
    rt::gset(n::G__TAILS, rt::k(K + 573).clone());
    rt::gset(n::G__HOW_MUCH, rt::k(K + 574).clone());
    rt::gset(n::G_HOW_HEAVY, rt::k(K + 575).clone());
    rt::gset(n::G__HEAVY, rt::pattern(rt::k(K + 576), &V::Int(0))?);
    rt::gset(n::G__unit_pair, rt::def(&SIG__unit_pair, vec![], self::_unit_pair));
    rt::gset(n::G__unit_fact, rt::def(&SIG__unit_fact, vec![], self::_unit_fact));
    rt::gset(n::G__WAGE, rt::k(K + 577 /* £?\\s*(\\d[\\d,]*(?:\\.\\d+)?)\\s*(k|grand|thousand)? */).clone());
    rt::gset(n::G__WAGE_UNIT, rt::pattern(rt::k(K + 578), &V::Int(2))?);
    rt::gset(n::G__AN_HOUR, rt::k(K + 579).clone());
    rt::gset(n::G__HOURS_WORKED, rt::pattern(rt::k(K + 580), &V::Int(2))?);
    rt::gset(n::G__WAGE_CUE, rt::pattern(rt::k(K + 581 /* \\b(?:hourly|hour rate|rate an hour|per hour|an hour)\\b */), &V::Int(0))?);
    rt::gset(n::G__WAGE_CONTEXT, rt::pattern(rt::k(K + 582), &V::Int(0))?);
    rt::gset(n::G__hours_a_week, rt::def(&SIG__hours_a_week, vec![], self::_hours_a_week));
    rt::gset(n::G__hourly_named, rt::def(&SIG__hourly_named, vec![], self::_hourly_named));
    rt::gset(n::G__yearly_named, rt::def(&SIG__yearly_named, vec![], self::_yearly_named));
    rt::gset(n::G__pounds, rt::def(&SIG__pounds, vec![], self::_pounds));
    rt::gset(n::G__rate, rt::def(&SIG__rate, vec![], self::_rate));
    rt::gset(n::G__a_yearline, rt::def(&SIG__a_yearline, vec![], self::_a_yearline));
    rt::gset(n::G__wage_rate, rt::def(&SIG__wage_rate, vec![], self::_wage_rate));
    rt::gset(n::G_solve, rt::def(&SIG_solve, vec![], self::solve));
    rt::gset(n::G__AVERAGE_FILLER, rt::const_set(rt::k(K + 583), true));
    rt::gset(n::G__AVERAGE_EXPLAIN, rt::k(K + 584).clone());
    rt::gset(n::G__MEDIAN_EXPLAIN, rt::k(K + 585).clone());
    rt::gset(n::G__MODE_EXPLAIN, rt::k(K + 586).clone());
    rt::gset(n::G__figures, rt::def(&SIG__figures, vec![], self::_figures));
    rt::gset(n::G__short, rt::def(&SIG__short, vec![], self::_short));
    rt::gset(n::G__MEAN_VERB, rt::k(K + 587).clone());
    rt::gset(n::G__STATISTIC_WORDS, rt::k(K + 588).clone());
    rt::gset(n::G__OTHER_STATISTICS, rt::k(K + 589).clone());
    rt::gset(n::G__POINTS_AT_A_THING, rt::k(K + 590).clone());
    rt::gset(n::G__names_a_statistic, rt::def(&SIG__names_a_statistic, vec![], self::_names_a_statistic));
    rt::gset(n::G__about_words, rt::def(&SIG__about_words, vec![], self::_about_words));
    rt::gset(n::G__averages, rt::def(&SIG__averages, vec![], self::_averages));
    rt::gset(n::G_ROUND_IS_NOT_THE_VERB, rt::k(K + 591).clone());
    rt::gset(n::G__ROUND_IS_AROUND, rt::pattern(rt::k(K + 592), &V::Int(0))?);
    rt::gset(n::G_ROUNDING_NAMED, rt::pattern(rt::k(K + 593), &V::Int(0))?);
    rt::gset(n::G__a_rounding_question, rt::def(&SIG__a_rounding_question, vec![], self::_a_rounding_question));
    rt::gset(n::G__rounding_is_the_ask, rt::def(&SIG__rounding_is_the_ask, vec![], self::_rounding_is_the_ask));
    rt::gset(n::G__round_is_the_verb, rt::def(&SIG__round_is_the_verb, vec![], self::_round_is_the_verb));
    rt::gset(n::G__FREE_TIME_ASK, rt::k(K + 594).clone());
    rt::gset(n::G__A_LENGTH_OF_TIME, rt::pattern(rt::k(K + 595 /* \\bhours?\\b|\\bminutes?\\b|\\bseconds?\\b */), &V::Int(0))?);
    rt::gset(n::G__A_PAY_WORD, rt::pattern(rt::k(K + 596), &V::Int(0))?);
    rt::gset(n::G__not_a_spare_hour, rt::def(&SIG__not_a_spare_hour, vec![], self::_not_a_spare_hour));
    rt::gset(n::G_PRIME_DEFINITION, rt::k(K + 597).clone());
    rt::gset(n::G_PRIME_TEST, rt::k(K + 598).clone());
    rt::gset(n::G__prime_definition, rt::def(&SIG__prime_definition, vec![], self::_prime_definition));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i889: Vec<V> = Vec::new();
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 599 /* pi */).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 602 /* prime-number */).clone(), rt::k(K + 603).clone(), rt::g(n::G__prime_definition), rt::k(K + 604).clone(), V::Int(0), rt::k(K + 605).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 606 /* percent-how */).clone(), rt::k(K + 607).clone(), rt::k(K + 608).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 609).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 610 /* quadratic-formula */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 613).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 614 /* bodmas */).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 617).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 618 /* area-formula */).clone(), rt::k(K + 619).clone(), rt::k(K + 620).clone(), rt::k(K + 621).clone(), V::Int(0), rt::k(K + 622).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 623 /* leap-year-why */).clone(), rt::k(K + 624).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 627 /* fraction-decimal */).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 630).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 631 /* average-mean */).clone(), rt::k(K + 632).clone(), rt::g(n::G__averages), rt::k(K + 633).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 634 /* vat-how */).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 639 /* hourly-rate */).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), V::Int(0), rt::k(K + 643).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_spare_hour), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 644 /* compound-interest */).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 648 /* half-of-a-number */).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), V::Int(0), rt::k(K + 652).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 653 /* ratio-how */).clone(), rt::k(K + 654).clone(), rt::k(K + 655).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 656).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 657 /* standard-form */).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 660).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 661 /* simultaneous-equations */).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 664).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 665 /* factors-and-multiples */).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 668).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 669 /* negative-numbers */).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 672).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 673 /* rounding-how */).clone(), rt::k(K + 674).clone(), rt::k(K + 675).clone(), rt::add(&rt::g_checked(n::G_ROUND_IS_NOT_THE_VERB, "ROUND_IS_NOT_THE_VERB")?, rt::k(K + 676))?, V::Int(0), rt::k(K + 677).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__rounding_is_the_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 678 /* triangle-angles */).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 681).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 682 /* reading-a-graph */).clone(), rt::k(K + 683).clone(), rt::k(K + 684).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 685).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 686 /* fractions-how */).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 689).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 690 /* volume-how */).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), V::Int(0), rt::k(K + 694).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* circumference-how */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 698).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* simplify-fraction-how */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 702).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i889.push(crate::knowledge::lookup::entry(&[rt::k(K + 703 /* decimals-how */).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 706).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i889 }));
    rt::gset(n::G__DEFINITION_ASK, rt::k(K + 707).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 708 /* decimal-what */).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 712 /* percentage-what */).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 716 /* area-what */).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 720 /* perimeter-what */).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), rt::k(K + 723).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 724 /* variable-what */).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), rt::k(K + 727).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 728 /* probability-what */).clone(), rt::k(K + 729).clone(), rt::k(K + 730).clone(), rt::k(K + 731).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 732 /* square-number-what */).clone(), rt::k(K + 733).clone(), rt::k(K + 734).clone(), rt::k(K + 735).clone(), V::Int(0), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 736 /* numerator-denominator-what */).clone(), rt::k(K + 737).clone(), rt::k(K + 738).clone(), rt::k(K + 739).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_MATHS_DEFINITION_ASK, rt::k(K + 740).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 741 /* angle-what */).clone(), rt::k(K + 742).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 745 /* integer-what */).clone(), rt::k(K + 746).clone(), rt::k(K + 747).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 748 /* power-maths-what */).clone(), rt::k(K + 749).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 752 /* expression-maths-what */).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 756 /* coefficient-what */).clone(), rt::k(K + 757).clone(), rt::k(K + 758).clone(), rt::k(K + 759).clone(), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 760 /* term-maths-what */).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), rt::k(K + 763).clone(), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 764 /* symmetry-what */).clone(), rt::k(K + 765).clone(), rt::k(K + 766).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 767 /* polygon-what */).clone(), rt::k(K + 768).clone(), rt::k(K + 769).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_MATHS_DEFINITION_ASK, "MATHS_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 770 /* equation-what */).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 774 /* algebra-what */).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), rt::k(K + 777).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 778 /* ratio-what */).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), rt::k(K + 781).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 782 /* parallelogram-what */).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), rt::k(K + 785).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 786 /* rhombus-what */).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 790 /* trapezium-what */).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), rt::k(K + 793).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 794 /* cube-what */).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 798 /* cuboid-what */).clone(), rt::k(K + 799).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 802 /* sphere-what */).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 806 /* cylinder-what */).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 810 /* cone-what */).clone(), rt::k(K + 811).clone(), rt::k(K + 812).clone(), rt::k(K + 813).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 814 /* prism-what */).clone(), rt::k(K + 815).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 818 /* pyramid-what */).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 822 /* vertex-what */).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 826 /* cube-number-what */).clone(), rt::k(K + 827).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), V::Int(3), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 830 /* range-maths-what */).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 834 /* place-value-what */).clone(), rt::k(K + 835).clone(), rt::k(K + 836).clone(), rt::k(K + 837).clone(), V::Int(2), rt::g_checked(n::G__DEFINITION_ASK, "_DEFINITION_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
