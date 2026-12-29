//! Generated from `bot/knowledge/travel.py` by tools/py2rs.py.
//!
//! Travel: capitals, city guides, weather by month, jet lag, packing and the airport.
//!
//! The answers lane owns this domain. City knowledge is a table keyed by the city name, so
//! "what shouldn't I miss in Lisbon" and "lisbon in may, three days" reach the same facts;
//! the replies say what to book or avoid as well as what to see.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 275;
const K: u32 = 51111;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 21941;
    pub const G_math: u32 = 21942;
    pub const G_re: u32 = 21943;
    pub const G_string: u32 = 21944;
    pub const G_the_plan: u32 = 21945;
    pub const G_carries_it_out_of_britain: u32 = 21946;
    pub const G_country_extreme: u32 = 21947;
    pub const G_crosses_a_border: u32 = 21948;
    pub const G_region_extreme: u32 = 21949;
    pub const G_pick: u32 = 21950;
    pub const G_a_price_not_a_loan: u32 = 21951;
    pub const G_a_weight: u32 = 21952;
    pub const G_entry: u32 = 21953;
    pub const G_not_the_flat_of_something_made: u32 = 21954;
    pub const G_not_the_flat_you_live_in: u32 = 21955;
    pub const G_tokens: u32 = 21956;
    pub const G_ANSWERS: u32 = 21957;
    pub const G_REGIONS: u32 = 21958;
    pub const G_FLIGHT: u32 = 21959;
    pub const G_FLIGHT_THREAD: u32 = 21960;
    pub const G_FLIGHT_FOOD: u32 = 21961;
    pub const G_FLIGHT_LIQUIDS: u32 = 21962;
    pub const G__TICKET_LOST: u32 = 21963;
    pub const G__TICKET_CHANGE: u32 = 21964;
    pub const G__TICKET_VALID: u32 = 21965;
    pub const G__TICKET_PRINT: u32 = 21966;
    pub const G__a_ticket_already_bought: u32 = 21967;
    pub const G_JOURNEY_MODES: u32 = 21968;
    pub const G__FERRY_ASK: u32 = 21969;
    pub const G__COACH_ASK: u32 = 21970;
    pub const G__SEAT_ASK: u32 = 21971;
    pub const G__book_a_journey: u32 = 21972;
    pub const G__the_booking_is_behind_them: u32 = 21973;
    pub const G__THE_TRIP_IN_THE_LINE: u32 = 21974;
    pub const G__a_trip_to_arrange: u32 = 21975;
    pub const G__in_a_flight_thread: u32 = 21976;
    pub const G_TIP_US: u32 = 21977;
    pub const G_TIP_EUROPE: u32 = 21978;
    pub const G_TIP_TAXI: u32 = 21979;
    pub const G_TIP_JAPAN: u32 = 21980;
    pub const G_TIP_ELSEWHERE: u32 = 21981;
    pub const G__travel_advice: u32 = 21982;
    pub const G__US_PLACE: u32 = 21983;
    pub const G__EUROPE_PLACE: u32 = 21984;
    pub const G__tipping: u32 = 21985;
    pub const G_LONDON_AIRPORTS: u32 = 21986;
    pub const G_A_DEADLINE_NEED: u32 = 21987;
    pub const G_GROUND_TRANSPORT: u32 = 21988;
    pub const G_AIRPORT_WORD: u32 = 21989;
    pub const G__london_airport: u32 = 21990;
    pub const G__flight_followup: u32 = 21991;
    pub const G_CAPITALS: u32 = 21992;
    pub const G_CITIES: u32 = 21993;
    pub const G_WHERE_TO_GO: u32 = 21994;
    pub const G_COUNTRY_ALIASES: u32 = 21995;
    pub const G_COUNTS_AS_A_THING: u32 = 21996;
    pub const G_COUNTS_AS_A_TRIP: u32 = 21997;
    pub const G_ALSO_A_THING: u32 = 21998;
    pub const G__a_thing_not_a_place: u32 = 21999;
    pub const G_TRIP_WORDS: u32 = 22000;
    pub const G_A_FACT_OF_THE_COUNTRY: u32 = 22001;
    pub const G__the_country_was_the_question: u32 = 22002;
    pub const G__where_to_go: u32 = 22003;
    pub const G__US_AS_A_PLACE: u32 = 22004;
    pub const G__us_is_a_pronoun: u32 = 22005;
    pub const G__country_trip: u32 = 22006;
    pub const G_COUNTRY_TRIP_WORDS: u32 = 22007;
    pub const G_PACKING_WORDS: u32 = 22008;
    pub const G_NOT_A_COUNTRY_TRIP: u32 = 22009;
    pub const G_CLIMATES: u32 = 22010;
    pub const G_CITY_CLIMATE: u32 = 22011;
    pub const G_MONTHS: u32 = 22012;
    pub const G_CITY_COUNTRY: u32 = 22013;
    pub const G_CITY_BEST_TIME: u32 = 22014;
    pub const G_REGION_BEST_TIME: u32 = 22015;
    pub const G_WHEN_TO_GO: u32 = 22016;
    pub const G_BEST_TIME: u32 = 22017;
    pub const G_AIRPORT_TRANSFER: u32 = 22018;
    pub const G_AIRPORT_NAME: u32 = 22019;
    pub const G_DAY_TRIPS: u32 = 22020;
    pub const G_DAY_TRIP_PLACES: u32 = 22021;
    pub const G_SITE_NOTES: u32 = 22022;
    pub const G_SITE_ALIASES: u32 = 22023;
    pub const G_ROUTE_BETWEEN: u32 = 22024;
    pub const G_GET_TO: u32 = 22025;
    pub const G_CITY_TRANSIT: u32 = 22026;
    pub const G_DAILY_BUDGET: u32 = 22027;
    pub const G_TRIP_UNITS: u32 = 22028;
    pub const G_CITY_DAYS: u32 = 22029;
    pub const G__PLUG_GROUPS: u32 = 22030;
    pub const G_PLUG_TYPES: u32 = 22031;
    pub const G_WATER_OK: u32 = 22032;
    pub const G_WATER_NO: u32 = 22033;
    pub const G_WATER: u32 = 22034;
    pub const G_TAP_WATER_HOME: u32 = 22035;
    pub const G_TAP_WATER_HOME_BROWN: u32 = 22036;
    pub const G_TAP_WATER_HOME_TASTE: u32 = 22037;
    pub const G_TAP_WATER_GENERAL: u32 = 22038;
    pub const G_JET_EAST: u32 = 22039;
    pub const G_JET_WEST: u32 = 22040;
    pub const G_JET_EAST_KEYS: u32 = 22041;
    pub const G_JET_WEST_KEYS: u32 = 22042;
    pub const G_TIME_ZONES: u32 = 22043;
    pub const G_MULTI_ZONES: u32 = 22044;
    pub const G__TIME_ZONE_SHAPE: u32 = 22045;
    pub const G_CITY_AREA: u32 = 22046;
    pub const G_WHERE_TO_STAY: u32 = 22047;
    pub const G_AMBIGUOUS_PLACES: u32 = 22048;
    pub const G__PLACE_SHAPE: u32 = 22049;
    pub const G__worth_a_visit: u32 = 22050;
    pub const G__names_place: u32 = 22051;
    pub const G__find_in: u32 = 22052;
    pub const G_CAPITAL_WORD: u32 = 22053;
    pub const G__capital: u32 = 22054;
    pub const G__place_in: u32 = 22055;
    pub const G_SEASON_MONTHS: u32 = 22056;
    pub const G_SEASON_NOUNS: u32 = 22057;
    pub const G__MONTH_IN_TEXT: u32 = 22058;
    pub const G__SEASON_IN_TEXT: u32 = 22059;
    pub const G_AMBIGUOUS_MONTHS: u32 = 22060;
    pub const G__time_terms: u32 = 22061;
    pub const G__MONTH_RANGE: u32 = 22062;
    pub const G__between: u32 = 22063;
    pub const G__when_said: u32 = 22064;
    pub const G__season_fits: u32 = 22065;
    pub const G__without_the_season: u32 = 22066;
    pub const G__WORTH_ASK: u32 = 22067;
    pub const G__EAT_ASK: u32 = 22068;
    pub const G_FOLLOW_MARKS: u32 = 22069;
    pub const G_CHEAP_EATS: u32 = 22070;
    pub const G__place_in_the_plan: u32 = 22071;
    pub const G__cheap_eats: u32 = 22072;
    pub const G__guide: u32 = 22073;
    pub const G_NOT_THE_ASK_WORDS: u32 = 22074;
    pub const G__the_ask_words: u32 = 22075;
    pub const G__said_before_in_the_chat: u32 = 22076;
    pub const G__the_plan_words: u32 = 22077;
    pub const G_STAYS_THERE: u32 = 22078;
    pub const G__the_lines_said: u32 = 22079;
    pub const G__lines_about: u32 = 22080;
    pub const G__a_trip_to: u32 = 22081;
    pub const G_A_JOURNEY_OR_A_BAG: u32 = 22082;
    pub const G_ASKS_A_LENGTH: u32 = 22083;
    pub const G__lives_in: u32 = 22084;
    pub const G__stay_length: u32 = 22085;
    pub const G__the_places_the_country_card_names: u32 = 22086;
    pub const G__country_stay_length: u32 = 22087;
    pub const G__full_days: u32 = 22088;
    pub const G__stay_days: u32 = 22089;
    pub const G__stay_there: u32 = 22090;
    pub const G__adapter: u32 = 22091;
    pub const G__HILL: u32 = 22092;
    pub const G__city_pack: u32 = 22093;
    pub const G__hike_day: u32 = 22094;
    pub const G__tap_water: u32 = 22095;
    pub const G__CLOCK_AFTER: u32 = 22096;
    pub const G__CLOCK_MERIDIEM: u32 = 22097;
    pub const G__LENGTH_SAID: u32 = 22098;
    pub const G__LENGTH_MINS: u32 = 22099;
    pub const G__LEAVE_SAID: u32 = 22100;
    pub const G__FLIGHT_SAID: u32 = 22101;
    pub const G__DRIVE_SAID: u32 = 22102;
    pub const G__SMALL_COUNT: u32 = 22103;
    pub const G__clock_pairs: u32 = 22104;
    pub const G__nearest: u32 = 22105;
    pub const G__length_said: u32 = 22106;
    pub const G__NUMBER_WORD: u32 = 22107;
    pub const G__long_said: u32 = 22108;
    pub const G__at_a_time: u32 = 22109;
    pub const G__a_flight: u32 = 22110;
    pub const G__a_clock: u32 = 22111;
    pub const G__airport_early: u32 = 22112;
    pub const G_FLIGHT_HOURS: u32 = 22113;
    pub const G_AIR_HOURS_CITY: u32 = 22114;
    pub const G__FLIGHT_LENGTH_ASK: u32 = 22115;
    pub const G__STARTS_AT: u32 = 22116;
    pub const G__a_place_the_flight_starts_at: u32 = 22117;
    pub const G__a_place_said_after: u32 = 22118;
    pub const G__the_destination_in_the_turns: u32 = 22119;
    pub const G__flight_length: u32 = 22120;
    pub const G__flight_hours_said: u32 = 22121;
    pub const G__my_flight_time: u32 = 22122;
    pub const G__DAY_SAID: u32 = 22123;
    pub const G__flight_told: u32 = 22124;
    pub const G__the_plan_told: u32 = 22125;
    pub const G__clock: u32 = 22126;
    pub const G__uk_summer: u32 = 22127;
    pub const G__now_there: u32 = 22128;
    pub const G__WHEN_IT_IS: u32 = 22129;
    pub const G__TIME_OF_DAY: u32 = 22130;
    pub const G__HOW_OFTEN: u32 = 22131;
    pub const G__TIME_TO_DO_SOMETHING: u32 = 22132;
    pub const G__clock_here_doc: u32 = 22133;
    pub const G__the_clock_here: u32 = 22134;
    pub const G__NOT_WHERE_ASKS: u32 = 22135;
    pub const G__asks_where: u32 = 22136;
    pub const G__where_to_stay: u32 = 22137;
    pub const G_TOWN_STAY: u32 = 22138;
    pub const G__A_CAR_NIGHT: u32 = 22139;
    pub const G__A_SHIFT_WORK: u32 = 22140;
    pub const G__A_FLIGHT_WORD: u32 = 22141;
    pub const G__A_STAY_ASK: u32 = 22142;
    pub const G__A_STAY_PLACE_ASK: u32 = 22143;
    pub const G__a_night_near_the_airport: u32 = 22144;
    pub const G__a_town_stay: u32 = 22145;
    pub const G__a_town_stay_line: u32 = 22146;
    pub const G__time_zone: u32 = 22147;
    pub const G_BOOK_ASK: u32 = 22148;
    pub const G_BOOK_NOT_THE_TRIP: u32 = 22149;
    pub const G__LONG_MONTH: u32 = 22150;
    pub const G__plan_month: u32 = 22151;
    pub const G__when_to_book: u32 = 22152;
    pub const G__best_time: u32 = 22153;
    pub const G_REGION_DAYS: u32 = 22154;
    pub const G_REGION_BEACHES: u32 = 22155;
    pub const G_REGION_NAMES: u32 = 22156;
    pub const G__region_lead: u32 = 22157;
    pub const G_REGION_TOWNS: u32 = 22158;
    pub const G_REGION_PLACES: u32 = 22159;
    pub const G__DAYS_ASK: u32 = 22160;
    pub const G__A_BEACH: u32 = 22161;
    pub const G__region_days: u32 = 22162;
    pub const G__ARRIVAL_KINDS: u32 = 22163;
    pub const G__ARRIVING_ASK: u32 = 22164;
    pub const G__ARRIVAL_LATE: u32 = 22165;
    pub const G__ARRIVAL_ABOUT: u32 = 22166;
    pub const G__ARRIVAL_FARE_ASK: u32 = 22167;
    pub const G__ARRIVAL_FARE: u32 = 22168;
    pub const G__ARRIVAL_PICK: u32 = 22169;
    pub const G__ARRIVAL_TOWN: u32 = 22170;
    pub const G__ARRIVAL_LATE_NOTE: u32 = 22171;
    pub const G__ARRIVAL_ABOUT_NOTE: u32 = 22172;
    pub const G__ARRIVAL_PICK_NOTE: u32 = 22173;
    pub const G__FARES_ASK: u32 = 22174;
    pub const G__FARES_GOING_SOMEWHERE: u32 = 22175;
    pub const G__arriving: u32 = 22176;
    pub const G__AIRPORT_TO_THE_AIRPORT: u32 = 22177;
    pub const G__AIRPORT_CHEAPEST: u32 = 22178;
    pub const G__AIRPORT_FASTEST: u32 = 22179;
    pub const G__AIRPORT_TRAIN: u32 = 22180;
    pub const G__AIRPORT_HOTEL: u32 = 22181;
    pub const G__AIRPORT_PORT: u32 = 22182;
    pub const G__AIRPORT_WAY_IN: u32 = 22183;
    pub const G__AIRPORT_CHEAPEST_REPLY: u32 = 22184;
    pub const G__AIRPORT_FASTEST_REPLY: u32 = 22185;
    pub const G__AIRPORT_TRAIN_REPLY: u32 = 22186;
    pub const G__AIRPORT_HOTEL_REPLY: u32 = 22187;
    pub const G__AIRPORT_PORT_REPLY: u32 = 22188;
    pub const G__AIRPORT_EARLY_REPLY: u32 = 22189;
    pub const G__AIRPORT_SLEEP_REPLY: u32 = 22190;
    pub const G__airport_without_a_city: u32 = 22191;
    pub const G__airport: u32 = 22192;
    pub const G__TAXI_TROUBLE: u32 = 22193;
    pub const G__TAXI_WARNING: u32 = 22194;
    pub const G__taxi_abroad: u32 = 22195;
    pub const G__city_airport: u32 = 22196;
    pub const G__two_places: u32 = 22197;
    pub const G__route_between: u32 = 22198;
    pub const G__get_to: u32 = 22199;
    pub const G_SITE_WORDS: u32 = 22200;
    pub const G__site_note: u32 = 22201;
    pub const G__day_trip: u32 = 22202;
    pub const G__clauses: u32 = 22203;
    pub const G__day_trip_clause: u32 = 22204;
    pub const G__place_named_in_the_chat: u32 = 22205;
    pub const G__day_trip_place: u32 = 22206;
    pub const G_TRANSIT_CARDS: u32 = 22207;
    pub const G__TRANSIT_WORDS: u32 = 22208;
    pub const G_CITY_TELLS: u32 = 22209;
    pub const G_CARD_WORDS: u32 = 22210;
    pub const G_CARD_NAMES: u32 = 22211;
    pub const G_GENERAL_CARD: u32 = 22212;
    pub const G__TRANSIT_NOT: u32 = 22213;
    pub const G__transit: u32 = 22214;
    pub const G__already_guided: u32 = 22215;
    pub const G__asked_for_the_guide_before: u32 = 22216;
    pub const G__guided_off_a_question: u32 = 22217;
    pub const G_DETAIL_PARTS: u32 = 22218;
    pub const G_ASKING_ONLY: u32 = 22219;
    pub const G__EATING_WORDS: u32 = 22220;
    pub const G__detail_line: u32 = 22221;
    pub const G__A_QUESTION_OPENS: u32 = 22222;
    pub const G_WHICH_FIRST: u32 = 22223;
    pub const G__IN_A_CITY: u32 = 22224;
    pub const G_a_city_card_is_in_front: u32 = 22225;
    pub const G_WHICH_ONE_FIRST: u32 = 22226;
    pub const G__A_PLACE_OPENS: u32 = 22227;
    pub const G_asks_which_one_first: u32 = 22228;
    pub const G__the_first_thing: u32 = 22229;
    pub const G__about_city: u32 = 22230;
    pub const G_MORE_PLACES: u32 = 22231;
    pub const G_SEEING: u32 = 22232;
    pub const G__wants_more_places: u32 = 22233;
    pub const G__the_stay_is_long: u32 = 22234;
    pub const G__said_in_this_chat: u32 = 22235;
    pub const G__the_next_card_about: u32 = 22236;
    pub const G__guide_followup: u32 = 22237;
    pub const G_SIGHTSEEING_ASK: u32 = 22238;
    pub const G__the_place_held: u32 = 22239;
    pub const G__guide_next: u32 = 22240;
    pub const G_GOING_TO_A_PLACE: u32 = 22241;
    pub const G__city_they_are_going_to: u32 = 22242;
    pub const G__CARRY_MONEY: u32 = 22243;
    pub const G__KEEP_SAFE: u32 = 22244;
    pub const G__CARRY_SHORT: u32 = 22245;
    pub const G__money_abroad: u32 = 22246;
    pub const G__trip_budget: u32 = 22247;
    pub const G__month_in_the_chat: u32 = 22248;
    pub const G__weather: u32 = 22249;
    pub const G__cheap_trains: u32 = 22250;
    pub const G__suitcase_protect: u32 = 22251;
    pub const G__flight_extras: u32 = 22252;
    pub const G__passport_lost: u32 = 22253;
    pub const G__CABIN_RULES: u32 = 22254;
    pub const G__CABIN_NOT_ALLOWED: u32 = 22255;
    pub const G__CABIN_YES: u32 = 22256;
    pub const G__CABIN_LIST: u32 = 22257;
    pub const G__IN_THE_HOLD_ITSELF: u32 = 22258;
    pub const G__IN_THE_HOLD: u32 = 22259;
    pub const G__cabin_named: u32 = 22260;
    pub const G__cabin_guard: u32 = 22261;
    pub const G__A_PAY_ASK_AT_HOME: u32 = 22262;
    pub const G__A_GOODS_WORD: u32 = 22263;
    pub const G__A_CUSTOMS_WORD: u32 = 22264;
    pub const G__not_a_wage: u32 = 22265;
    pub const G_GUARD_FOLDS: u32 = 22266;
    pub const G__cabin_rules: u32 = 22267;
    pub const G__MONTH_PICKS: u32 = 22268;
    pub const G__MONTH_SUN: u32 = 22269;
    pub const G__MONTH_SUN_ASK: u32 = 22270;
    pub const G__MONTH_VERDICT: u32 = 22271;
    pub const G__MONTH_ASK: u32 = 22272;
    pub const G__MONTH_NOT_A_PLACE: u32 = 22273;
    pub const G__MONTH_NOT_A_PLACE_RE: u32 = 22274;
    pub const G__WHERE_IN_THE_LINE: u32 = 22275;
    pub const G__SAYS_THEIR_OWN_PLAN: u32 = 22276;
    pub const G__ABOUT_A_TRIP: u32 = 22277;
    pub const G__a_report_of_their_own: u32 = 22278;
    pub const G__named_place: u32 = 22279;
    pub const G__MONTH_WORSE: u32 = 22280;
    pub const G__MONTH_ASKED: u32 = 22281;
    pub const G__A_CLAUSE_VERB: u32 = 22282;
    pub const G__a_month_for_a_place: u32 = 22283;
    pub const G__AN_OPEN_ASK: u32 = 22284;
    pub const G__the_place_in_the_chat: u32 = 22285;
    pub const G__AT_HOME: u32 = 22286;
    pub const G__UK_NATIONS: u32 = 22287;
    pub const G__WEEKS_AT_HOME: u32 = 22288;
    pub const G__BY_KIND: u32 = 22289;
    pub const G__MONTH_SEASON: u32 = 22290;
    pub const G__a_week_at_home: u32 = 22291;
    pub const G__A_TRIP_NAMED: u32 = 22292;
    pub const G__month_destination: u32 = 22293;
    pub const G__month_names: u32 = 22294;
    pub const G__A_MONTH_POINTED_AT: u32 = 22295;
    pub const G__A_MONTH_FAULT_ASK: u32 = 22296;
    pub const G__A_TIME_VERDICT_ASK: u32 = 22297;
    pub const G__A_VERDICT_FILLER: u32 = 22298;
    pub const G__MONTH_LOOKS_BACK: u32 = 22299;
    pub const G__A_MONTH_OF_A_TRIP: u32 = 22300;
    pub const G__the_month_named_in: u32 = 22301;
    pub const G__the_month_in_the_chat: u32 = 22302;
    pub const G__the_verdict_on: u32 = 22303;
    pub const G__a_month_verdict_pointed_at: u32 = 22304;
    pub const G__PLAN_TALK: u32 = 22305;
    pub const G__PLAN_SHAPE: u32 = 22306;
    pub const G__TRIP_LENGTH: u32 = 22307;
    pub const G__TRIP_WORD: u32 = 22308;
    pub const G__DAYS_WORD: u32 = 22309;
    pub const G__trip_plan: u32 = 22310;
    pub const G_HOLIDAY_ASK: u32 = 22311;
    pub const G_HOLIDAY_SHAPE: u32 = 22312;
    pub const G_HOLIDAY_WANTS: u32 = 22313;
    pub const G_HOLIDAY_NOT: u32 = 22314;
    pub const G_CHEAPER_TRIP: u32 = 22315;
    pub const G__TRIP_IN_LINE: u32 = 22316;
    pub const G__holiday_costs: u32 = 22317;
    pub const G__A_LENGTH_ONLY: u32 = 22318;
    pub const G__A_VAGUE_ASK: u32 = 22319;
    pub const G__A_PRICE: u32 = 22320;
    pub const G__a_shortlist_question: u32 = 22321;
    pub const G__where_no_place: u32 = 22322;
    pub const G__WANT_TRIP_SAID: u32 = 22323;
    pub const G__PLACE_FILLER: u32 = 22324;
    pub const G__NOT_A_PLACE: u32 = 22325;
    pub const G__PLACE_ENDS: u32 = 22326;
    pub const G__SOMEONE_ELSE: u32 = 22327;
    pub const G__SOMEONE_WANTS: u32 = 22328;
    pub const G__NOT_A_TRIP_EVENT: u32 = 22329;
    pub const G__NO_TRIP_WANTED: u32 = 22330;
    pub const G__TRIP_GO: u32 = 22331;
    pub const G__trip_place: u32 = 22332;
    pub const G__WANT_TRIP_SHAPE: u32 = 22333;
    pub const G__TRIP_SHAPE: u32 = 22334;
    pub const G__TRIP_OTHER_ROW: u32 = 22335;
    pub const G__STAG_DO: u32 = 22336;
    pub const G__A_REFUSAL: u32 = 22337;
    pub const G__a_trip_is_wanted: u32 = 22338;
    pub const G__want_a_trip: u32 = 22339;
    pub const G__WARM_WEEK: u32 = 22340;
    pub const G__FOOD_TO_CARRY: u32 = 22341;
    pub const G__not_a_food_to_carry: u32 = 22342;
    pub const G__warm_week_pack: u32 = 22343;
    pub const G__cold_drinks: u32 = 22344;
    pub const G__YES_THE_WINDOW: u32 = 22345;
    pub const G__NO_THE_WINDOW: u32 = 22346;
    pub const G__the_window_is_read: u32 = 22347;
    pub const G__the_same_verdict_was_given: u32 = 22348;
    pub const G__a_month_verdict_once: u32 = 22349;
    pub const G__the_month_of: u32 = 22350;
    pub const G__A_WAY_THERE: u32 = 22351;
    pub const G__AN_EATING: u32 = 22352;
    pub const G__VALUE_EATING: u32 = 22353;
    pub const G__a_way_there_needs_no_eating: u32 = 22354;
    pub const G__a_weight_is_the_kitchen: u32 = 22355;
    pub const G__A_PLANE: u32 = 22356;
    pub const G__A_WAY_ON_THE_GROUND: u32 = 22357;
    pub const G__a_comparison_needs_two_ways: u32 = 22358;
    pub const G__a_place_it_might_not_be_safe: u32 = 22359;
    pub const G__TRAINS_FOR: u32 = 22360;
    pub const G__A_TREATMENT_AT_HOME: u32 = 22361;
    pub const G__A_JOURNEY_SAID: u32 = 22362;
    pub const G__a_journey_not_a_treatment: u32 = 22363;
    pub const G__a_journey_not_training: u32 = 22364;
    pub const G__a_coach_is_a_journey: u32 = 22365;
    pub const G__the_journey_in_the_line: u32 = 22366;
    pub const G__TRAFFIC_SITUATIONS: u32 = 22367;
    pub const G__JAM_REPLY: u32 = 22368;
    pub const G__drive_in_traffic: u32 = 22369;
    pub const G_FOOD_IN: u32 = 22370;
    pub const G__FOOD_WORDS: u32 = 22371;
    pub const G__FOOD_SHAPE: u32 = 22372;
    pub const G__FOOD_NOT_A_TRIP: u32 = 22373;
    pub const G_FOOD_ADJECTIVES: u32 = 22374;
    pub const G__A_COUNTRY: u32 = 22375;
    pub const G__not_a_plate: u32 = 22376;
    pub const G__food_there: u32 = 22377;
    pub const G__ESSENTIALS_ASK: u32 = 22378;
    pub const G__trip_essentials: u32 = 22379;
    pub const G__A_WALK_IS_SAID: u32 = 22380;
    pub const G__not_the_flat_the_ground: u32 = 22381;
    pub const G__a_visit_to_a_home: u32 = 22382;
    pub const G__A_TIME_LEFT: u32 = 22383;
    pub const G__A_VALIDITY_WORD: u32 = 22384;
    pub const G__UNDER_SIX: u32 = 22385;
    pub const G__ABOUT_THE_PASSPORT: u32 = 22386;
    pub const G__ABOUT_THE_JOURNEY: u32 = 22387;
    pub const G__NEAR_ENOUGH: u32 = 22388;
    pub const G__NUMBER_WORDS: u32 = 22389;
    pub const G__the_time_left: u32 = 22390;
    pub const G__the_passport_verdict: u32 = 22391;
    pub const G_ENTRIES: u32 = 22392;
    pub const G__read_timetable: u32 = 22393;
    pub const G_FAMILY_VERDICT: u32 = 22394;
    pub const G_FAMILY_ASK: u32 = 22395;
    pub const G__GUIDE_ASK: u32 = 22396;
    pub const G__a_verdict_not_a_guide: u32 = 22397;
    pub const G__the_family_verdict: u32 = 22398;
    pub const G__comes_across_a_border: u32 = 22399;
    pub const G__EARLY_FLIGHT: u32 = 22400;
    pub const G__TO_THE_AIRPORT: u32 = 22401;
    pub const G__to_the_airport: u32 = 22402;
    pub const G__PLACE: u32 = 22403;
    pub const G__FAR_ASKED: u32 = 22404;
    pub const G__ROAD_SPEED: u32 = 22405;
    pub const G__ROAD_FACTOR: u32 = 22406;
    pub const G__ROAD_ALLOWANCE: u32 = 22407;
    pub const G__NETWORK_NAME: u32 = 22408;
    pub const G__NETWORK_FIX: u32 = 22409;
    pub const G__network: u32 = 22410;
    pub const G__places_named: u32 = 22411;
    pub const G__km: u32 = 22412;
    pub const G__nearest_five: u32 = 22413;
    pub const G__miles: u32 = 22414;
    pub const G__drive_time: u32 = 22415;
    pub const G__duration: u32 = 22416;
    pub const G__distance_between: u32 = 22417;
}


/// What to do with the ticket in hand, read off the line.
pub fn _a_ticket_already_bought(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 2 /*   */))?, &rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__TICKET_LOST), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 4).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TICKET_CHANGE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 5).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TICKET_PRINT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 6).clone());
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__a_ticket_already_bought: rt::Sig = rt::Sig { name: "_a_ticket_already_bought", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How far ahead the ferry, the train or the coach is booked, in that order.
pub fn _book_a_journey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 2 /*   */))?, &rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__FERRY_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COACH_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 9).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SEAT_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__FERRY_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 10).clone());
    }
    return Ok(rt::k(K + 11).clone());
}
static SIG__book_a_journey: rt::Sig = rt::Sig { name: "_book_a_journey", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line says the booking has already happened.
///
/// "ive booked a flight to rome" is news, and "we booked the flights and now i wish we hadnt" is
/// a person with a feeling about something they have already done. The avoid words "just" and
/// "already" were the only ones that said so, and a past tense needs no such word: every one of
/// those lines was told to compare fares on a search site. The row's whole answer is how to
/// book one, so it stands down on the word that says the booking is behind them.
pub fn _the_booking_is_behind_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 12 /* words */))? } else { V::None };
    if (rt::isa(&v_words, &[B::list, B::tuple]) && rt::truthy(&v_words)) {
        v_low = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l13: Vec<V> = Vec::new();
        for x14 in rt::iter(&v_words)? {
        let v_word = x14;
        l13.push(rt::str(&v_word));
        }
l13 })?)?)?, rt::k(K + 2 /*   */))?;
    } else {
        v_low = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    }
    return Ok(V::Bool(!rt::contains(&v_low, rt::k(K + 13 /*  booked  */))?));
}
static SIG__the_booking_is_behind_them: rt::Sig = rt::Sig { name: "_the_booking_is_behind_them", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless "do it myself" is about a job rather than a trip.
///
/// A package holiday against booking it yourself is a real trade - protection and transfers
/// against price - and the row is good at it. The same words are ordinary for a bathroom or a
/// wardrobe, where the trade is a guarantee against an afternoon's work and the holiday card is
/// no answer at all. So the words the line names have to include the trip.
pub fn _a_trip_to_arrange(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = { let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::truthy(&v_text) {
        v_words = { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* words */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 14).clone() } };
        v_text = rt::join(rt::k(K + 2 /*   */), { let mut l24: Vec<V> = Vec::new();
        for x25 in rt::iter(&v_words)? {
        let v_word = x25;
        l24.push(rt::str(&v_word));
        }
l24 })?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_TRIP_IN_THE_LINE), "search", &[rt::lower(&rt::str(&v_text))?], &[])?)));
}
static SIG__a_trip_to_arrange: rt::Sig = rt::Sig { name: "_a_trip_to_arrange", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the last exchange was about a flight, so a short follow-up belongs to it.
///
/// The understanding engine resets a topic as soon as a line changes the subject, so this
/// reads the previous turn (and the user's line in it) rather than memory["topic"].
pub fn _in_a_flight_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::join(rt::k(K + 2 /*   */), { let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(rt::k(K + 16))? {
    let v_key = x27;
    l26.push(rt::str(&{ let o28 = rt::get(&v_last, &v_key)?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l26 })?;
    return Ok(V::Bool({ let mut r29 = false;
    'g29: for x30 in rt::iter(&crate::knowledge::lookup::tokens(&[v_said.clone()])?)? {
    let v_word = x30;
    if rt::contains(&rt::g(n::G_FLIGHT_THREAD), &v_word)? { r29 = true; break 'g29; }
    }
r29 }));
}
static SIG__in_a_flight_thread: rt::Sig = rt::Sig { name: "_in_a_flight_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "Is it safe to travel to X" - the Foreign Office page, named, for the country asked about.
pub fn _travel_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_place = V::Undef;
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_WATER)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    return Ok({ let mut s31 = String::new(); s31.push_str("For "); rt::push_str(&mut s31, &rt::method(&v_place, "title", &[], &[])?); s31.push_str(" the Foreign Office travel advice is the page to read before you book: it says which areas to avoid and what has changed lately, and it is the page your insurer reads too. Insurance can be void in an area it advises against. Take the embassy number with you."); V::from(s31) });
}
static SIG__travel_advice: rt::Sig = rt::Sig { name: "_travel_advice", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The country the line names decides the answer; a general tip line when it names none.
pub fn _tipping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if { let mut r32 = false;
    'g32: for x33 in rt::iter(rt::k(K + 17))? {
    let v_word = x33;
    if rt::contains(&v_clean, &v_word)? { r32 = true; break 'g32; }
    }
r32 } {
        return Ok(rt::g(n::G_TIP_TAXI));
    }
    if { let mut r34 = false;
    'g34: for x35 in rt::iter(rt::k(K + 18))? {
    let v_word = x35;
    if rt::contains(&v_clean, &v_word)? { r34 = true; break 'g34; }
    }
r34 } {
        return Ok(rt::add(&rt::g(n::G_TIP_JAPAN), rt::k(K + 19 /*  In the US it is the opposite, 18 to 20%. */))?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::g(n::G__US_PLACE), v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\bin (the )?us\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::add(&rt::g(n::G_TIP_US), rt::k(K + 21 /*  Most of Europe includes service instead. */))?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::g(n::G__EUROPE_PLACE), v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::g(n::G_TIP_EUROPE), rt::k(K + 22 /*  The US is the big exception. */))?);
    }
    if { let mut r36 = false;
    'g36: for x37 in rt::iter(rt::k(K + 23))? {
    let v_word = x37;
    if rt::contains(&v_clean, &v_word)? { r36 = true; break 'g36; }
    }
r36 } {
        let _ = rt::import_from(crate::knowledge::lifeadmin::ID, "_tipping")?;
        v_said = crate::knowledge::lifeadmin::_tipping(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::g(n::G_TIP_ELSEWHERE));
}
static SIG__tipping: rt::Sig = rt::Sig { name: "_tipping", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The airport the line names gets its own route; otherwise the closest-airport answer.
pub fn _london_airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_GROUND_TRANSPORT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AIRPORT_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DEADLINE_NEED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    'l39: for x38 in rt::iter(&rt::g(n::G_LONDON_AIRPORTS))? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_names = u40[0].clone();
        v_answer = u40[1].clone();
        if { let mut r41 = false;
        'g41: for x42 in rt::iter(&v_names)? {
        let v_name = x42;
        if rt::contains(&v_clean, &v_name)? { r41 = true; break 'g41; }
        }
r41 } {
            return Ok(rt::add(&v_answer, rt::k(K + 24))?);
        }
    }
    return Ok(rt::k(K + 25).clone());
}
static SIG__london_airport: rt::Sig = rt::Sig { name: "_london_airport", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Answer a short food or drink follow-up only inside a flight thread, else pass.
pub fn _flight_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_answer = v_answer.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(if rt::truthy(&self::_in_a_flight_thread(&[v_memory.clone()])?) { v_answer.clone() } else { V::None });
}) };
    return Ok(v_reply.clone());
}
static SIG__flight_followup: rt::Sig = rt::Sig { name: "_flight_followup", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Whether the place word in this line is preceded by a word that makes it a thing.
///
/// Every mention of the name has to be the thing: "a turkey for christmas, then two weeks in
/// turkey" names the country as well, and the country is what the line is about. A mention with
/// a travel word behind it is the place too, so one of those is enough to keep the country.
pub fn _a_thing_not_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_found_a_thing = V::Undef;
    let mut v_match = V::Undef;
    if !rt::contains(&rt::g(n::G_ALSO_A_THING), &rt::lower(&rt::strip(&rt::str(&{ let o43 = v_name.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?)?)? {
        return Ok(V::Bool(false));
    }
    v_low = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o44 = v_clean.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 2 /*   */))?;
    v_found_a_thing = V::Bool(false);
    'l46: for x45 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 26 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_name)?], &[])?)?, rt::k(K + 26 /* \\b */))?, v_low.clone()], &[])?)? {
        v_match = x45;
        if rt::truthy(&rt::method(&rt::g(n::G_COUNTS_AS_A_THING), "search", &[rt::slice(&v_low, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            if rt::truthy(&rt::method(&rt::g(n::G_COUNTS_AS_A_TRIP), "match", &[rt::slice(&v_low, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                return Ok(V::Bool(false));
            }
            v_found_a_thing = V::Bool(true);
        } else {
            return Ok(V::Bool(false));
        }
    }
    return Ok(v_found_a_thing.clone());
}
static SIG__a_thing_not_a_place: rt::Sig = rt::Sig { name: "_a_thing_not_a_place", params: &["clean", "name"], positional: 2, vararg: false, kwarg: false };

/// Whether the place named here is the subject of the question before it.
///
/// "whats the capital of australia" then "and what about canada" is the capital of Canada, and
/// the picks answered it with "Canada: Toronto and Montreal for cities". A country named in a
/// follow-up belongs to the line before it when that line was a fact question about a
/// country; the picks are for a line that says, in words of its own, that it is about going
/// somewhere.
pub fn _the_country_was_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_before = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 27 /* user */))? } else { V::None };
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TRIP_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_FACT_OF_THE_COUNTRY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_before = { let o47 = self::_find_in(&[v_said.clone(), rt::g(n::G_WHERE_TO_GO)])?; if rt::truthy(&o47) { o47 } else { self::_find_in(&[v_said.clone(), rt::g(n::G_COUNTRY_ALIASES)])? } };
    if (!rt::truthy(&v_before) || rt::eq(&v_before, &v_name)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_country_was_the_question: rt::Sig = rt::Sig { name: "_the_country_was_the_question", params: &["memory", "name"], positional: 2, vararg: false, kwarg: false };

/// "Where should i go in spain": the picks, and the reason for each one.
pub fn _where_to_go(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    let mut v_country = V::Undef;
    let mut v_label = V::Undef;
    let mut v_body = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_name = { let o48 = self::_find_in(&[v_clean.clone(), rt::g(n::G_WHERE_TO_GO)])?; if rt::truthy(&o48) { o48 } else { self::_find_in(&[v_clean.clone(), rt::g(n::G_COUNTRY_ALIASES)])? } };
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_thing_not_a_place(&[v_clean.clone(), v_name.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_us_is_a_pronoun(&[v_clean.clone(), v_name.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_TRIP_WORDS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_the_country_was_the_question(&[v_memory.clone(), v_name.clone()])?)) {
        return Ok(V::None);
    }
    v_country = rt::method(&rt::g(n::G_COUNTRY_ALIASES), "get", &[v_name.clone(), v_name.clone()], &[])?;
    let w49 = rt::index(&rt::g(n::G_WHERE_TO_GO), &v_country)?;
    let u49 = rt::unpack(&w49, 2)?;
    v_label = u49[0].clone();
    v_body = u49[1].clone();
    return Ok({ let mut s50 = String::new(); rt::push_str(&mut s50, &v_label); s50.push_str(": "); rt::push_str(&mut s50, &v_body); V::from(s50) });
}
static SIG__where_to_go: rt::Sig = rt::Sig { name: "_where_to_go", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the "us" this line found is the country or the people in it.
pub fn _us_is_a_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_name = a[1].clone();
    if !rt::eq_str(&rt::lower(&rt::strip(&rt::str(&{ let o51 = v_name.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } }))?)?, "us") {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__US_AS_A_PLACE), "search", &[rt::str(&{ let o52 = v_clean.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__us_is_a_pronoun: rt::Sig = rt::Sig { name: "_us_is_a_pronoun", params: &["clean", "name"], positional: 2, vararg: false, kwarg: false };

/// "We are going to greece in july": the country's picks, since nowhere in it is named.
///
/// The country table is the same one the "where should i go in spain" line reads, so a bare
/// mention of the country gets the three places rather than an acknowledgement of the news.
pub fn _country_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    let mut v_label = V::Undef;
    let mut v_body = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_name = { let o53 = self::_find_in(&[v_clean.clone(), rt::g(n::G_WHERE_TO_GO)])?; if rt::truthy(&o53) { o53 } else { self::_find_in(&[v_clean.clone(), rt::g(n::G_COUNTRY_ALIASES)])? } };
    if rt::truthy(&self::_us_is_a_pronoun(&[v_clean.clone(), v_name.clone()])?) {
        return Ok(V::None);
    }
    let w54 = rt::index(&rt::g(n::G_WHERE_TO_GO), &rt::method(&rt::g(n::G_COUNTRY_ALIASES), "get", &[v_name.clone(), v_name.clone()], &[])?)?;
    let u54 = rt::unpack(&w54, 2)?;
    v_label = u54[0].clone();
    v_body = u54[1].clone();
    return Ok({ let mut s55 = String::new(); rt::push_str(&mut s55, &v_label); s55.push_str(": "); rt::push_str(&mut s55, &v_body); V::from(s55) });
}
static SIG__country_trip: rt::Sig = rt::Sig { name: "_country_trip", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks whether the place is worth the journey, naming it as a place.
pub fn _worth_a_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = a[1].clone();
    v_name = rt::b(B::re_escape, &[v_name.clone()], &[])?;
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z]) */), &v_name)?, rt::k(K + 30 /* \\s+(?:is\\s+)?worth|\\bis\\s+ */))?, &v_name)?, rt::k(K + 31 /* \\s+worth|\\bworth\\s+(?:visiting|seeing|going to)\\s+ */))?, &v_name)?, rt::k(K + 26 /* \\b */))?, v_text.clone()], &[])?)));
}
static SIG__worth_a_visit: rt::Sig = rt::Sig { name: "_worth_a_visit", params: &["text", "name"], positional: 2, vararg: false, kwarg: false };

/// True when the word is being used as a place and not as the everyday word it shares.
pub fn _names_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = a[1].clone();
    if !rt::contains(&rt::g(n::G_AMBIGUOUS_PLACES), &v_name)? {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&rt::b(B::re_search, &[rt::rem(&rt::g(n::G__PLACE_SHAPE), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_worth_a_visit(&[v_text.clone(), v_name.clone()])?);
}
static SIG__names_place: rt::Sig = rt::Sig { name: "_names_place", params: &["text", "name"], positional: 2, vararg: false, kwarg: false };

/// The key of table the line names, longest first, or None.
///
/// The whole word has to be there: a key is a name, and a name that sits inside a longer word
/// is a different word. ``oman`` is inside ``roman`` and ``german``, ``us`` inside ``business``,
/// ``mali`` inside ``malian`` - matching those answered "capital of the roman empire" with
/// Muscat. The boundary is only on letters, so a key followed by a full stop still matches.
pub fn _find_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_name = V::Undef;
    'l57: for x56 in rt::iter(&rt::b(B::sorted, &[v_table.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x56;
        if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 32 /* (?![a-z]) */))?, v_text.clone()], &[])?) && rt::truthy(&self::_names_place(&[v_text.clone(), v_name.clone()])?)) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__find_in: rt::Sig = rt::Sig { name: "_find_in", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

pub fn _capital(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_country = V::Undef;
    v_said = { let o58 = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o58) { o58 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G_CAPITAL_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_country = self::_find_in(&[v_said.clone(), rt::g(n::G_CAPITALS)])?;
    if !rt::truthy(&v_country) {
        return Ok(V::None);
    }
    return Ok({ let mut s59 = String::new(); rt::push_str(&mut s59, &rt::index(&rt::g(n::G_CAPITALS), &v_country)?); V::from(s59) });
}
static SIG__capital: rt::Sig = rt::Sig { name: "_capital", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The place the line names, or the one the last turn or two named: "what should we do
/// there" is about the city from the turn before.
pub fn _place_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_table = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_name = self::_find_in(&[v_clean.clone(), v_table.clone()])?;
    if rt::truthy(&v_name) {
        if (rt::is(&v_table, &rt::g(n::G_WHERE_TO_GO)) && rt::truthy(&self::_a_thing_not_a_place(&[v_clean.clone(), v_name.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(v_name.clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l61: for x60 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x60;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l61;
        }
        v_name = self::_find_in(&[rt::lower(&rt::str(&{ let o62 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } }))?, v_table.clone()])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__place_in: rt::Sig = rt::Sig { name: "_place_in", params: &["memory", "understood", "table"], positional: 3, vararg: false, kwarg: false };

/// The months and seasons a piece of text names: (set of month numbers, set of seasons).
///
/// Loose reads a bare month word ("october", "oct"), which is how a person types the month they
/// are going. Both readings still add a month the sentence puts in time ("in May", "from June to
/// September") and a month written with a capital, so "we may go to Edinburgh" is not May while
/// "Edinburgh in May" is.
pub fn _time_terms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_loose = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_months = V::Undef;
    let mut v_word = V::Undef;
    let mut v_number = V::Undef;
    let mut v_seasons = V::Undef;
    let mut v_match = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::tuple(vec![rt::b(B::set, &[], &[])?, rt::b(B::set, &[], &[])?]));
    }
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    v_words = rt::b(B::set, &[crate::knowledge::lookup::tokens(&[v_low.clone()])?], &[])?;
    v_months = V::set({ let mut t63 = rt::Set::default();
    for x64 in rt::iter(&rt::method(&rt::g(n::G__MONTH_IN_TEXT), "finditer", &[v_low.clone()], &[])?)? {
    let v_match = x64;
    let y63 = rt::index(&rt::g(n::G_MONTHS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    rt::set_put(&mut t63, y63)?;
    }
t63 });
    if rt::truthy(&v_loose) {
        let z65 = V::set({ let mut t66 = rt::Set::default();
        for x67 in rt::iter(&rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?)? {
        let u68 = rt::unpack(&x67, 2)?;
        let v_word = u68[0].clone();
        let v_number = u68[1].clone();
        if !(rt::contains(&v_words, &v_word)? && !rt::contains(&rt::g(n::G_AMBIGUOUS_MONTHS), &v_word)?) { continue; }
        let y66 = v_number.clone();
        rt::set_put(&mut t66, y66)?;
        }
t66 });
        rt::ior(&mut v_months, &z65)?;
    }
    'l70: for x69 in rt::iter(&rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?)? {
        let w71 = x69;
        let u71 = rt::unpack(&w71, 2)?;
        v_word = u71[0].clone();
        v_number = u71[1].clone();
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::method(&v_word, "capitalize", &[], &[])?)?, v_text.clone()], &[])?)) {
            let _ = rt::method(&v_months, "add", &[v_number.clone()], &[])?;
        }
    }
    v_seasons = V::set({ let mut t72 = rt::Set::default();
    for x73 in rt::iter(&rt::method(&rt::g(n::G__SEASON_IN_TEXT), "finditer", &[v_low.clone()], &[])?)? {
    let v_match = x73;
    let y72 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    rt::set_put(&mut t72, y72)?;
    }
t72 });
    if rt::contains(&v_low, rt::k(K + 34 /* high summer */))? {
        let _ = rt::method(&v_seasons, "add", &[rt::k(K + 34 /* high summer */).clone()], &[])?;
    }
    'l75: for x74 in rt::iter(&rt::method(&rt::g(n::G__MONTH_RANGE), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x74;
        let z76 = self::_between(&[rt::index(&rt::g(n::G_MONTHS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, rt::index(&rt::g(n::G_MONTHS), &rt::method(&v_match, "group", &[V::Int(2)], &[])?)?])?;
        rt::ior(&mut v_months, &z76)?;
    }
    return Ok(V::tuple(vec![v_months.clone(), v_seasons.clone()]));
}
static SIG__time_terms: rt::Sig = rt::Sig { name: "_time_terms", params: &["text", "loose"], positional: 2, vararg: false, kwarg: false };

/// Every month number from first to last, round the year when it wraps ("November to March").
pub fn _between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_months = V::Undef;
    let mut v_number = V::Undef;
    let mut v__ = V::Undef;
    let p77_0 = rt::b(B::set, &[], &[])?;
    let p77_1 = v_first.clone();
    v_months = p77_0;
    v_number = p77_1;
    'l79: for x78 in rt::iter(&rt::b(B::range, &[V::Int(12)], &[])?)? {
        v__ = x78;
        let _ = rt::method(&v_months, "add", &[v_number.clone()], &[])?;
        if rt::eq(&v_number, &v_last) {
            break 'l79;
        }
        v_number = rt::add(&rt::rem(&v_number, &V::Int(12))?, &V::Int(1))?;
    }
    return Ok(v_months.clone());
}
static SIG__between: rt::Sig = rt::Sig { name: "_between", params: &["first", "last"], positional: 2, vararg: false, kwarg: false };

/// The months and seasons named by this line or one just before it: what they are planning.
///
/// A plan the store is holding is read first, because the store rewrites it when the person
/// takes part of it back: "i'm going to lisbon in may" then "sorry, june" leaves the plan as
/// June, and reading the older line as well would keep May in the answer ("May is warm and
/// busy" for a June trip). The turns are still read when the plan carries no time in it.
pub fn _when_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_months = V::Undef;
    let mut v_seasons = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_planned_months = V::Undef;
    let mut v_planned_seasons = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_more_months = V::Undef;
    let mut v_more_seasons = V::Undef;
    let w80 = self::_time_terms(&[rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, V::Bool(true)])?;
    let u80 = rt::unpack(&w80, 2)?;
    v_months = u80[0].clone();
    v_seasons = u80[1].clone();
    v_planned = crate::memory::when::the_plan(&[v_memory.clone()])?;
    if rt::truthy(&v_planned) {
        let w81 = self::_time_terms(&[v_planned.clone(), V::Bool(true)])?;
        let u81 = rt::unpack(&w81, 2)?;
        v_planned_months = u81[0].clone();
        v_planned_seasons = u81[1].clone();
        if (rt::truthy(&v_planned_months) || rt::truthy(&v_planned_seasons)) {
            return Ok(V::tuple(vec![rt::bit_or(&v_months, &v_planned_months)?, rt::bit_or(&v_seasons, &v_planned_seasons)?]));
        }
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if rt::isa(&v_turns, &[B::list]) {
        'l83: for x82 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
            v_turn = x82;
            if rt::isa(&v_turn, &[B::dict]) {
                let w85 = self::_time_terms(&[rt::str(&{ let o84 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } }), V::Bool(true)])?;
                let u85 = rt::unpack(&w85, 2)?;
                v_more_months = u85[0].clone();
                v_more_seasons = u85[1].clone();
                let z86 = v_more_months.clone();
                rt::ior(&mut v_months, &z86)?;
                let z87 = v_more_seasons.clone();
                rt::ior(&mut v_seasons, &z87)?;
            }
        }
    }
    return Ok(V::tuple(vec![v_months.clone(), v_seasons.clone()]));
}
static SIG__when_said: rt::Sig = rt::Sig { name: "_when_said", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a guide's last sentence is about the time they said, or says no time at all.
pub fn _season_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_when = a[1].clone();
    let mut v_stated_months = V::Undef;
    let mut v_stated_seasons = V::Undef;
    let mut v_months = V::Undef;
    let mut v_seasons = V::Undef;
    let mut v_season = V::Undef;
    let w88 = v_when.clone();
    let u88 = rt::unpack(&w88, 2)?;
    v_stated_months = u88[0].clone();
    v_stated_seasons = u88[1].clone();
    if (!rt::truthy(&v_stated_months) && !rt::truthy(&v_stated_seasons)) {
        return Ok(V::Bool(true));
    }
    let w89 = self::_time_terms(&[v_sentence.clone(), V::Bool(false)])?;
    let u89 = rt::unpack(&w89, 2)?;
    v_months = u89[0].clone();
    v_seasons = u89[1].clone();
    if (!rt::truthy(&v_months) && !rt::truthy(&v_seasons)) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&v_months, &v_stated_months)? {
        return Ok(V::Bool(true));
    }
    'l91: for x90 in rt::iter(&v_seasons)? {
        v_season = x90;
        if rt::meets(&rt::index(&rt::g(n::G_SEASON_MONTHS), &v_season)?, &v_stated_months)? {
            return Ok(V::Bool(true));
        }
        if (!rt::truthy(&v_stated_months) && rt::contains(&v_stated_seasons, &v_season)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__season_fits: rt::Sig = rt::Sig { name: "_season_fits", params: &["sentence", "when"], positional: 2, vararg: false, kwarg: false };

/// The guide with a last sentence about another month or season taken off.
pub fn _without_the_season(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_when = a[1].clone();
    let mut v_sentences = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(v_text.clone());
    }
    v_sentences = rt::b(B::re_split, &[rt::k(K + 35 /* (?<=[.!?])  */).clone(), rt::strip(&v_text)?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? || rt::truthy(&self::_season_fits(&[rt::index(&v_sentences, &V::Int(-1))?, v_when.clone()])?)) {
        return Ok(v_text.clone());
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_sentences, &V::None, &V::Int(-1), &V::None)?], &[])?);
}
static SIG__without_the_season: rt::Sig = rt::Sig { name: "_without_the_season", params: &["text", "when"], positional: 2, vararg: false, kwarg: false };

/// The place the chat's plan names, when the last turn or two have moved off it.
///
/// "im taking my wife to lisbon in may" is kept as the plan for the whole chat, so a follow-up
/// three turns later ("what should we eat there") still knows the city even though no line
/// since has said it. Only the plan's own words are read, newest first - and the newest of all
/// is "the_plan", the one line the store rewrites when the person takes a detail back, so
/// "sorry not lisbon, porto" cannot leave the older city being used.
pub fn _place_in_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_user = V::Undef;
    let mut v_current = V::Undef;
    let mut v_name = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_plan = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(V::None);
    }
    v_current = crate::memory::when::the_plan(&[v_memory.clone()])?;
    if (rt::isa(&v_current, &[B::str]) && rt::truthy(&rt::strip(&v_current)?)) {
        v_name = self::_find_in(&[rt::lower(&v_current)?, v_table.clone()])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
        if rt::truthy(&self::_find_in(&[rt::lower(&v_current)?, rt::g(n::G_CITIES)])?) {
            return Ok(V::None);
        }
    }
    v_plans = rt::get(&v_user, rt::k(K + 36 /* plans */))?;
    if !rt::isa(&v_plans, &[B::list]) {
        v_plans = V::list(vec![rt::get(&v_user, rt::k(K + 37 /* plan */))?]);
    }
    'l95: for x92 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&v_plans)? {
    let v_one = x94;
    if !(rt::isa(&v_one, &[B::str]) && rt::truthy(&rt::strip(&v_one)?)) { continue; }
    l93.push(v_one.clone());
    }
l93 })], &[])?)? {
        v_plan = x92;
        v_name = self::_find_in(&[rt::lower(&v_plan)?, v_table.clone()])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__place_in_the_plan: rt::Sig = rt::Sig { name: "_place_in_the_plan", params: &["memory", "table"], positional: 2, vararg: false, kwarg: false };

/// The cheap meal in the city named or planned, or the habits that work in any city.
pub fn _cheap_eats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    v_clean = rt::lower(&{ let o97 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o97) { o97 } else { { let o96 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_city = 'n98: {     for x99 in rt::iter(&rt::g(n::G_CHEAP_EATS))? {
    let v_one = x99;
    if !rt::contains(&v_clean, &v_one)? { continue; }
    break 'n98 v_one.clone();
    }
V::None };
    if !rt::truthy(&v_city) {
        v_city = self::_place_in_the_plan(&[v_memory.clone(), rt::g(n::G_CHEAP_EATS)])?;
    }
    if rt::truthy(&v_city) {
        return Ok(rt::index(&rt::g(n::G_CHEAP_EATS), &v_city)?);
    }
    if rt::contains(&v_clean, rt::k(K + 38 /* eat there */))? {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 39).clone());
}
static SIG__cheap_eats: rt::Sig = rt::Sig { name: "_cheap_eats", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _guide(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let mut v_body = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__WORTH_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::any, &[self::_time_terms(&[v_clean.clone(), V::Bool(true)])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BOOK_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__EAT_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CHEAP_EATS)])?)) {
        return Ok(V::None);
    }
    v_city = self::_find_in(&[v_clean.clone(), rt::g(n::G_CITIES)])?;
    if !rt::truthy(&v_city) {
        if rt::truthy(&rt::method(&rt::g(n::G_SIGHTSEEING_ASK), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_guide_next(&[v_memory.clone(), v_understood.clone()])?);
        }
        return Ok(V::None);
    }
    v_body = self::_without_the_season(&[rt::index(&rt::g(n::G_CITIES), &v_city)?, self::_when_said(&[v_memory.clone(), v_understood.clone()])?])?;
    if (rt::truthy(&self::_already_guided(&[v_memory.clone(), v_city.clone()])?) && rt::truthy(&rt::get(&v_understood, rt::k(K + 40 /* asks */))?)) {
        v_said = rt::lower(&{ let o101 = rt::get(&v_understood, rt::k(K + 41 /* plain */))?; if rt::truthy(&o101) { o101 } else { { let o100 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o100) { o100 } else { v_clean.clone() } } } })?;
        if rt::truthy(&self::_said_before_in_the_chat(&[v_memory.clone(), v_clean.clone(), v_understood.clone()])?) {
            return Ok({ let mut s102 = String::new(); s102.push_str("In "); rt::push_str(&mut s102, &rt::method(&v_city, "title", &[], &[])?); s102.push_str(": "); rt::push_str(&mut s102, &v_body); V::from(s102) });
        }
        if (rt::eq(&self::_find_in(&[v_said.clone(), rt::g(n::G_CITIES)])?, &v_city) && rt::truthy(&self::_asked_for_the_guide_before(&[v_memory.clone(), v_city.clone(), v_clean.clone()])?)) {
            return Ok({ let mut s103 = String::new(); s103.push_str("In "); rt::push_str(&mut s103, &rt::method(&v_city, "title", &[], &[])?); s103.push_str(": "); rt::push_str(&mut s103, &v_body); V::from(s103) });
        }
        return Ok(self::_about_city(&[v_city.clone(), v_memory.clone(), v_clean.clone(), v_understood.clone()])?);
    }
    return Ok({ let mut s104 = String::new(); s104.push_str("In "); rt::push_str(&mut s104, &rt::method(&v_city, "title", &[], &[])?); s104.push_str(": "); rt::push_str(&mut s104, &v_body); V::from(s104) });
}
static SIG__guide: rt::Sig = rt::Sig { name: "_guide", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words of a line that say what is being asked, with the city and the grammar out.
pub fn _the_ask_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l107: for x105 in rt::iter(&rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o106 = v_text.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 42 /* ? */).clone(), rt::k(K + 2 /*   */).clone()], &[])?, "replace", &[rt::k(K + 43 /* , */).clone(), rt::k(K + 2 /*   */).clone()], &[])?)?)? {
        v_word = x105;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 44 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
            continue 'l107;
        }
        if (rt::contains(&rt::g(n::G_NOT_THE_ASK_WORDS), &v_word)? || rt::contains(&rt::g(n::G_CITIES), &v_word)?) {
            continue 'l107;
        }
        let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__the_ask_words: rt::Sig = rt::Sig { name: "_the_ask_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this is a line they typed earlier, not a new way of asking.
///
/// The line the guide is read on is not the line they typed: "what should i see" in a chat whose
/// plan named Lisbon arrives here as "and what should i see husband planning trip lisbon", with
/// the plan's own words written into it and its grammar left out. So the comparison is between
/// the words that are the ask on both sides, with the city, the plan and the grammar taken out;
/// comparing the lines themselves would only ever match a repeat that named the city.
pub fn _said_before_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_mine = rt::sub(&self::_the_ask_words(&[{ let o110 = rt::get(&v_said, rt::k(K + 3 /* text */))?; if rt::truthy(&o110) { o110 } else { { let o109 = rt::get(&v_said, rt::k(K + 41 /* plain */))?; if rt::truthy(&o109) { o109 } else { v_clean.clone() } } } }])?, &self::_the_plan_words(&[v_memory.clone()])?)?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l113: for x111 in rt::iter(&{ let o112 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o112) { o112 } else { V::list(vec![]) } })? {
        v_turn = x111;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::get(&v_turn, rt::k(K + 45 /* bot */))?)) {
            continue 'l113;
        }
        if rt::eq(&rt::sub(&self::_the_ask_words(&[rt::get(&v_turn, rt::k(K + 27 /* user */))?])?, &self::_the_plan_words(&[v_memory.clone()])?)?, &v_mine) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before_in_the_chat: rt::Sig = rt::Sig { name: "_said_before_in_the_chat", params: &["memory", "clean", "understood"], positional: 3, vararg: false, kwarg: false };

/// The words of the trip the chat is planned around, which are not what a line asks.
pub fn _the_plan_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_words = V::Undef;
    let mut v_plan = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_plans = V::list({ let mut l114: Vec<V> = Vec::new();
    for x115 in rt::iter(&rt::add(&V::list(vec![rt::get(&v_user, rt::k(K + 37 /* plan */))?]), &rt::b(B::list, &[{ let o116 = rt::get(&v_user, rt::k(K + 36 /* plans */))?; if rt::truthy(&o116) { o116 } else { V::list(vec![]) } }], &[])?)?)? {
    let v_one = x115;
    if !rt::truthy(&v_one) { continue; }
    l114.push(rt::str(&v_one));
    }
l114 });
    v_words = rt::b(B::frozenset, &[], &[])?;
    'l118: for x117 in rt::iter(&v_plans)? {
        v_plan = x117;
        v_words = rt::bit_or(&v_words, &self::_the_ask_words(&[v_plan.clone()])?)?;
    }
    return Ok(v_words.clone());
}
static SIG__the_plan_words: rt::Sig = rt::Sig { name: "_the_plan_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the chat has said, newest first, the line itself first.
pub fn _the_lines_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![{ let o119 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 0 /*  */).clone() } }]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    'l122: for x120 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o121 = v_turns.clone(); if rt::truthy(&o121) { o121 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x120;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o123 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_lines_said: rt::Sig = rt::Sig { name: "_the_lines_said", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Only a line that names the place can say anything about it.
pub fn _lines_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_said = a[1].clone();
    return Ok(V::list({ let mut l124: Vec<V> = Vec::new();
    for x125 in rt::iter(&v_said)? {
    let v_line = x125;
    if !(rt::truthy(&v_line) && rt::contains(&rt::lower(&v_line)?, &rt::str(&v_place))?) { continue; }
    l124.push(rt::lower(&v_line)?);
    }
l124 }));
}
static SIG__lines_about: rt::Sig = rt::Sig { name: "_lines_about", params: &["place", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether the chat says they are going to the place, rather than living there or back from it.
///
/// A city the chat named is not a stay: "i live in edinburgh" then "how many days" is a person
/// who lives there, "my sister lives in lisbon" is their sister's home, and "i went to
/// edinburgh last year" is behind them. A holiday length is a confident wrong answer to all
/// three, so the city has to be one the chat is going to.
pub fn _a_trip_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_since = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "LIVES_THERE")?;
    let _ = rt::import_from(crate::memory::topics::ID, "going_there")?;
    v_said = self::_the_lines_said(&[v_memory.clone(), v_understood.clone()])?;
    v_low = self::_lines_about(&[v_place.clone(), v_said.clone()])?;
    if { let mut r126 = false;
    'g126: for x127 in rt::iter(&v_low)? {
    let v_line = x127;
    if rt::truthy(&self::_lives_in(&[v_place.clone(), v_line.clone()])?) { r126 = true; break 'g126; }
    }
r126 } {
        return Ok(V::Bool(false));
    }
    if { let mut r128 = false;
    'g128: for x129 in rt::iter(&v_low)? {
    let v_line = x129;
    if rt::truthy(&rt::method(&rt::g(n::G_STAYS_THERE), "search", &[v_line.clone()], &[])?) { r128 = true; break 'g128; }
    }
r128 } {
        return Ok(V::Bool(true));
    }
    if { let mut r130 = false;
    'g130: for x131 in rt::iter(&v_said)? {
    let v_line = x131;
    if !(rt::truthy(&v_line) && rt::contains(&rt::lower(&v_line)?, &rt::str(&v_place))?) { continue; }
    if rt::truthy(&crate::memory::topics::going_there(&[v_place.clone(), v_line.clone()])?) { r130 = true; break 'g130; }
    }
r130 } {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::memory::topics::ID, "LIVES_THERE")?;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH), "search", &[{ let o132 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o132) { o132 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
        v_since = V::list({ let mut l133: Vec<V> = Vec::new();
        for x134 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o135 = v_turns.clone(); if rt::truthy(&o135) { o135 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        let v_turn = x134;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l133.push(rt::lower(&rt::str(&{ let o136 = rt::get(&{ let o138 = v_turn.clone(); if rt::truthy(&o138) { o138 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 27 /* user */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } }))?);
        }
l133 });
        if ({ let mut r139 = false;
        'g139: for x140 in rt::iter(&v_since)? {
        let v_line = x140;
        if rt::contains(&v_line, &rt::str(&v_place))? { r139 = true; break 'g139; }
        }
r139 } && !{ let mut r141 = false;
        'g141: for x142 in rt::iter(&v_since)? {
        let v_line = x142;
        for x143 in rt::iter(&rt::method(&rt::g(crate::memory::topics::n::G_LIVES_THERE), "finditer", &[v_line.clone()], &[])?)? {
        let v_found = x143;
        if rt::contains(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &V::Int(40))?, &V::None)?, &rt::str(&v_place))? { r141 = true; break 'g141; }
        }
        }
r141 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_trip_to: rt::Sig = rt::Sig { name: "_a_trip_to", params: &["place", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// Whether the line gives the place as where the person lives, as "i live in edinburgh" does.
///
/// The word has to be the thing they live in: "how long should i stay in rome to see the works"
/// is about a holiday, so only a place just after the verb counts, as topics.going_there reads it.
pub fn _lives_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_match = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "LIVES_THERE")?;
    'l146: for x144 in rt::iter(&rt::method(&rt::g(crate::memory::topics::n::G_LIVES_THERE), "finditer", &[rt::lower(&rt::str(&{ let o145 = v_line.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        v_match = x144;
        if rt::contains(&rt::slice(&rt::lower(&rt::str(&{ let o147 = v_line.clone(); if rt::truthy(&o147) { o147 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(40))?, &V::None)?, &rt::str(&v_place))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__lives_in: rt::Sig = rt::Sig { name: "_lives_in", params: &["place", "line"], positional: 2, vararg: false, kwarg: false };

/// How many days the city is worth. A journey takes minutes, so those words are not this.
pub fn _stay_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_JOURNEY_OR_A_BAG), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_stated = rt::b(B::re_search, &[rt::k(K + 46).clone(), v_clean.clone()], &[])?;
    v_asking = rt::b(B::re_search, &[rt::k(K + 47).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_stated) && !rt::truthy(&v_asking)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_asking) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48 /* \\b(?:how long|how many days|how many nights|how much time)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_DAYS)])?;
    if !rt::truthy(&v_place) {
        return Ok(self::_country_stay_length(&[v_memory.clone(), v_understood.clone()])?);
    }
    if !rt::truthy(&self::_a_trip_to(&[v_place.clone(), v_memory.clone(), v_understood.clone()])?) {
        if !(rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CITY_DAYS)])?) && rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 49 /* \\b(?:in|at|to see|to visit|around|for)\\s+ */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        v_said = self::_the_lines_said(&[v_memory.clone(), v_understood.clone()])?;
        if { let mut r148 = false;
        'g148: for x149 in rt::iter(&self::_lines_about(&[v_place.clone(), v_said.clone()])?)? {
        let v_line = x149;
        if rt::truthy(&self::_lives_in(&[v_place.clone(), v_line.clone()])?) { r148 = true; break 'g148; }
        }
r148 } {
            return Ok(V::None);
        }
    }
    return Ok(self::_stay_days(&[v_place.clone()])?);
}
static SIG__stay_length: rt::Sig = rt::Sig { name: "_stay_length", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The cities of the where-to-go card for a country, in the order the card puts them.
///
/// The card is prose ("Lisbon for trams, tarts and the river. Porto for the port cellars"), but
/// the cities it names are the ones with a guide row of their own, so the days-per-city table is
/// what turns the card into a length: Portugal is Lisbon, then Porto, and the Algarve has no row.
pub fn _the_places_the_country_card_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_country = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found_at = V::Undef;
    v_body = rt::lower(&rt::index(&rt::method(&rt::g(n::G_WHERE_TO_GO), "get", &[v_country.clone(), rt::k(K + 50).clone()], &[])?, &V::Int(1))?)?;
    v_found = V::list(vec![]);
    'l151: for x150 in rt::iter(&rt::g(n::G_CITY_DAYS))? {
        v_name = x150;
        v_found_at = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 32 /* (?![a-z]) */))?, v_body.clone()], &[])?;
        if rt::truthy(&v_found_at) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_found_at, "start", &[], &[])?, v_name.clone()])], &[])?;
        }
    }
    return Ok(V::list({ let mut l152: Vec<V> = Vec::new();
    for x153 in rt::iter(&rt::b(B::sorted, &[v_found.clone()], &[])?)? {
    let u154 = rt::unpack(&x153, 2)?;
    let v__ = u154[0].clone();
    let v_name = u154[1].clone();
    l152.push(v_name.clone());
    }
l152 }));
}
static SIG__the_places_the_country_card_names: rt::Sig = rt::Sig { name: "_the_places_the_country_card_names", params: &["country"], positional: 1, vararg: false, kwarg: false };

/// How long to give a country the card named three places in.
///
/// "how many days should i spend in portugal" was answered with the daily budget (the money row
/// is keyed on the country and the word "spend"), and "how long should we go for" after the
/// Portugal card was a search hedge, because the days table is keyed on cities and Portugal is
/// not one. The length of a country trip is the length of the cities the card itself named, so
/// the answer is built from the same table rather than guessed.
pub fn _country_stay_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_country = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_places = V::Undef;
    let mut v_label = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_text = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_JOURNEY_OR_A_BAG), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_country = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_WHERE_TO_GO)])?;
    if !rt::truthy(&v_country) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_DAYS)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 51 /* \\b(?:there|that city|this city|the city)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    v_typed = rt::lower(&rt::str(&{ let o155 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::truthy(&v_typed) && !rt::contains(&v_typed, &rt::str(&v_country))?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_a_trip_to(&[v_country.clone(), v_memory.clone(), v_understood.clone()])?) || (rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH), "search", &[v_clean.clone()], &[])?) && rt::contains(&rt::lower(&v_clean)?, &rt::str(&v_country))?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::topics::ID, "LIVES_THERE")?;
    if { let mut r156 = false;
    'g156: for x157 in rt::iter(&rt::method(&rt::g(crate::memory::topics::n::G_LIVES_THERE), "finditer", &[v_clean.clone()], &[])?)? {
    let v_found = x157;
    if rt::contains(&rt::slice(&v_clean, &rt::method(&v_found, "end", &[], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &V::Int(40))?, &V::None)?, &rt::str(&v_country))? { r156 = true; break 'g156; }
    }
r156 } {
        return Ok(V::None);
    }
    v_places = self::_the_places_the_country_card_names(&[v_country.clone()])?;
    if !rt::truthy(&v_places) {
        return Ok(V::None);
    }
    v_label = rt::index(&rt::index(&rt::g(n::G_WHERE_TO_GO), &v_country)?, &V::Int(0))?;
    if rt::eq(&V::int(rt::len(&v_places)?), &V::Int(1)) {
        return Ok(self::_stay_days(&[rt::index(&v_places, &V::Int(0))?])?);
    }
    v_words = rt::k(K + 52).clone();
    let p158_0 = rt::index(&v_places, &V::Int(0))?;
    let p158_1 = rt::index(&v_places, &V::Int(1))?;
    v_first = p158_0;
    v_second = p158_1;
    v_text = { let mut s159 = String::new(); rt::push_str(&mut s159, &v_label); s159.push_str(": "); rt::push_str(&mut s159, &rt::method(&v_first, "title", &[], &[])?); s159.push_str(" "); rt::push_str(&mut s159, &self::_full_days(&[rt::index(&rt::g(n::G_CITY_DAYS), &v_first)?])?); s159.push_str(", "); rt::push_str(&mut s159, &rt::method(&v_second, "title", &[], &[])?); s159.push_str(" "); rt::push_str(&mut s159, &rt::index(&v_words, &rt::sub(&rt::index(&rt::g(n::G_CITY_DAYS), &v_second)?, &V::Int(1))?)?); s159.push_str(", so "); rt::push_str(&mut s159, &rt::index(&v_words, &rt::sub(&rt::b(B::sum, &[rt::generator({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&V::tuple(vec![v_first.clone(), v_second.clone()]))? {
    let v_name = x161;
    l160.push(rt::index(&rt::g(n::G_CITY_DAYS), &v_name)?);
    }
l160 })], &[])?, &V::Int(1))?)?); s159.push_str(" days in all with the journey between them"); V::from(s159) };
    if (rt::gt(&V::int(rt::len(&v_places)?), &V::Int(2))? && rt::contains(&rt::g(n::G_CITY_DAYS), &rt::index(&v_places, &V::Int(2))?)?) {
        let z162 = { let mut s163 = String::new(); s163.push_str(", and a day or two more for "); rt::push_str(&mut s163, &rt::method(&rt::index(&v_places, &V::Int(2))?, "title", &[], &[])?); V::from(s163) };
        rt::iadd(&mut v_text, &z162)?;
    }
    return Ok(rt::add(&v_text, rt::k(K + 53 /* . */))?);
}
static SIG__country_stay_length: rt::Sig = rt::Sig { name: "_country_stay_length", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A number of days said the way a friend says it: "three full days", "one full day".
pub fn _full_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::k(K + 52).clone();
    if rt::eq(&v_count, &V::Int(1)) {
        return Ok(rt::k(K + 54 /* one full day */).clone());
    }
    if rt::lt(&v_count, &V::int(rt::len(&v_words)?))? {
        return Ok(rt::add(&rt::index(&v_words, &rt::sub(&v_count, &V::Int(1))?)?, rt::k(K + 55 /*  full days */))?);
    }
    return Ok(rt::add(&rt::str(&v_count), rt::k(K + 55 /*  full days */))?);
}
static SIG__full_days: rt::Sig = rt::Sig { name: "_full_days", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// The number of days for one city, said as a full sentence.
pub fn _stay_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_days = V::Undef;
    let mut v_words = V::Undef;
    let mut v_length = V::Undef;
    let mut v_text = V::Undef;
    v_days = rt::index(&rt::g(n::G_CITY_DAYS), &v_place)?;
    v_words = rt::k(K + 52).clone();
    v_length = if rt::eq(&v_days, &V::Int(1)) { rt::k(K + 56 /* One full day */).clone() } else { { let mut s164 = String::new(); rt::push_str(&mut s164, &rt::method(&rt::index(&v_words, &rt::sub(&v_days, &V::Int(1))?)?, "title", &[], &[])?); s164.push_str(" full days"); V::from(s164) } };
    v_text = { let mut s165 = String::new(); rt::push_str(&mut s165, &v_length); s165.push_str(" in "); rt::push_str(&mut s165, &rt::method(&v_place, "title", &[], &[])?); s165.push_str(", not counting the day you arrive or the day you fly home: that covers the main sights at a normal pace, with time to sit down for lunch"); V::from(s165) };
    if rt::contains(&rt::g(n::G_DAY_TRIPS), &v_place)? {
        let z166 = rt::k(K + 57 /* , and a day more if you want one of the day trips */).clone();
        rt::iadd(&mut v_text, &z166)?;
    }
    return Ok(rt::add(&v_text, rt::k(K + 53 /* . */))?);
}
static SIG__stay_days: rt::Sig = rt::Sig { name: "_stay_days", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// "How long should i spend there" - the city is the one the last turn or two named.
pub fn _stay_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CITY_DAYS)])?) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_DAYS)])?;
    if (!rt::truthy(&v_place) || !rt::truthy(&self::_a_trip_to(&[v_place.clone(), v_memory.clone(), v_understood.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(self::_stay_days(&[v_place.clone()])?);
}
static SIG__stay_there: rt::Sig = rt::Sig { name: "_stay_there", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The plug question, answered for the country the line names.
pub fn _adapter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_letter = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_note = V::Undef;
    let mut v_text = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_PLUG_TYPES)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    let w167 = rt::index(&rt::g(n::G_PLUG_TYPES), &v_place)?;
    let u167 = rt::unpack(&w167, 3)?;
    v_letter = u167[0].clone();
    v_shape = u167[1].clone();
    v_note = u167[2].clone();
    if rt::eq_str(&v_letter, "G") {
        return Ok({ let mut s168 = String::new(); rt::push_str(&mut s168, &rt::method(&v_place, "title", &[], &[])?); s168.push_str(" uses the same three square pins as the UK, so what you bring from home fits. Take an adapter only for anything with a European plug on it, and check that the voltage is the same, which it is in most of these places."); V::from(s168) });
    }
    v_text = { let mut s169 = String::new(); s169.push_str("In "); rt::push_str(&mut s169, &rt::method(&v_place, "title", &[], &[])?); s169.push_str(" the sockets are type "); rt::push_str(&mut s169, &v_letter); s169.push_str(", "); rt::push_str(&mut s169, &v_shape); s169.push_str(", so a UK plug needs an adapter"); V::from(s169) };
    if rt::truthy(&v_note) {
        let z170 = rt::add(rt::k(K + 59 /* .  */), &v_note)?;
        rt::iadd(&mut v_text, &z170)?;
    }
    return Ok(rt::add(&rt::method(&v_text, "rstrip", &[rt::k(K + 53 /* . */).clone()], &[])?, rt::k(K + 60))?);
}
static SIG__adapter: rt::Sig = rt::Sig { name: "_adapter", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What goes in the bag for a city break, colder the more the line says about the weather.
pub fn _city_pack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 61).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 62).clone());
    }
    return Ok(rt::k(K + 63).clone());
}
static SIG__city_pack: rt::Sig = rt::Sig { name: "_city_pack", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A day on a hill: lead with the food when the line asks what to eat, water otherwise.
pub fn _hike_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_water = V::Undef;
    let mut v_food = V::Undef;
    let mut v_kit = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 64 /* \\b(?:every day|everyday|daily|most days|each day)\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__HILL), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_water = rt::k(K + 65).clone();
    v_food = rt::k(K + 66).clone();
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 67 /* \\b(?:how much|how many|how long)\\b */).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 68).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* \\b(?:what|which|anything|need|should)\\b */).clone(), v_clean.clone()], &[])?)) {
        v_kit = rt::k(K + 70).clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 71).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::add(&v_kit, rt::k(K + 72 /*  Leave the jeans and the cotton at home. */))?);
        }
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 74 /* \\b(?:water|drink|drinking|liquid|litre|litres)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_food, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_food, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 75 /* . For the drink,  */))?, &v_water)?, rt::k(K + 53 /* . */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_water, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_water, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 76 /* . For food, aim at  */))?, &v_food)?, rt::k(K + 53 /* . */))?);
}
static SIG__hike_day: rt::Sig = rt::Sig { name: "_hike_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the water out of the tap is drinkable, where the answer is stable.
pub fn _tap_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_city = V::Undef;
    let mut v_country = V::Undef;
    let mut v_label = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 77).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 78 /* \\b(?:tap|safe|drink|drinking|ice|okay|ok|fine|stomach|ill)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_WATER)])?;
    v_city = V::None;
    if !rt::truthy(&v_place) {
        v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_COUNTRY)])?;
        v_country = rt::method(&rt::g(n::G_CITY_COUNTRY), "get", &[{ let o171 = v_city.clone(); if rt::truthy(&o171) { o171 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_WATER), &v_country)? {
            v_place = v_country.clone();
        }
    }
    if !rt::truthy(&v_place) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 79).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_TAP_WATER_GENERAL));
        }
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 80).clone(), v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81 /* \\b(?:brown|yellow|orange|rust|rusty|gritty)\\b */).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_TAP_WATER_HOME_BROWN));
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 82).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_TAP_WATER_HOME_TASTE));
        }
        return Ok(rt::g(n::G_TAP_WATER_HOME));
    }
    v_label = rt::method(&{ let o172 = v_city.clone(); if rt::truthy(&o172) { o172 } else { v_place.clone() } }, "title", &[], &[])?;
    if rt::truthy(&rt::index(&rt::g(n::G_WATER), &v_place)?) {
        return Ok({ let mut s173 = String::new(); s173.push_str("Tap water in "); rt::push_str(&mut s173, &v_label); s173.push_str(" is safe to drink: it is treated, the restaurants serve it, and a refillable bottle saves money all week. Bottled is only worth it if the plumbing in an old building makes the taste odd."); V::from(s173) });
    }
    return Ok({ let mut s174 = String::new(); s174.push_str("In "); rt::push_str(&mut s174, &v_label); s174.push_str(", drink bottled or filtered water, and skip the ice from street stalls: the local water upsets visitors far more than locals. Use bottled for brushing your teeth, and eat fruit you peel yourself for the first few days."); V::from(s174) });
}
static SIG__tap_water: rt::Sig = rt::Sig { name: "_tap_water", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every clock time in the line, with the side of the trip it belongs to.
///
/// A line can carry two - "i leave at 5 for a 7am flight" - and which is which is read from the
/// nearest word that names it: the leaving words on one side, the flight words on the other.
pub fn _clock_pairs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_minute = V::Undef;
    let mut v_meridiem = V::Undef;
    let mut v_key = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_near_head = V::Undef;
    let mut v_role = V::Undef;
    let p175_0 = V::list(vec![]);
    let p175_1 = rt::b(B::set, &[], &[])?;
    v_found = p175_0;
    v_seen = p175_1;
    'l177: for x176 in rt::iter(&V::tuple(vec![rt::g(n::G__CLOCK_AFTER), rt::g(n::G__CLOCK_MERIDIEM)]))? {
        v_pattern = x176;
        'l179: for x178 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x178;
            let p180_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
            let p180_1 = rt::b(B::int, &[{ let o181 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o181) { o181 } else { V::Int(0) } }], &[])?;
            v_hour = p180_0;
            v_minute = p180_1;
            v_meridiem = rt::lower(&{ let o182 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o182) { o182 } else { rt::k(K + 0 /*  */).clone() } })?;
            if (rt::gt(&v_hour, &V::Int(23))? || rt::gt(&v_minute, &V::Int(59))? || (rt::gt(&v_hour, &V::Int(12))? && !rt::truthy(&v_meridiem) && !rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?))) {
                continue 'l179;
            }
            if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 83 /* \\s*(?:hours?|minutes?|mins?|days?|weeks?|nights?)\\b */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                continue 'l179;
            }
            v_key = V::tuple(vec![v_hour.clone(), v_minute.clone(), v_meridiem.clone()]);
            if rt::contains(&v_seen, &v_key)? {
                continue 'l179;
            }
            let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
            v_head = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(34))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
            v_tail = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(26))?, &V::None)?;
            v_near_head = rt::slice(&v_head, &V::Int(-16), &V::None, &V::None)?;
            if (rt::truthy(&rt::method(&rt::g(n::G__LEAVE_SAID), "search", &[v_near_head.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84 /* \\b(?:miss|make|catch)\\b */).clone(), v_near_head.clone()], &[])?)) {
                v_role = rt::k(K + 85 /* leave */).clone();
            } else {
                if (rt::truthy(&rt::method(&rt::g(n::G__FLIGHT_SAID), "search", &[v_near_head.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__FLIGHT_SAID), "search", &[rt::slice(&v_tail, &V::None, &V::Int(16), &V::None)?], &[])?)) {
                    v_role = rt::k(K + 86 /* flight */).clone();
                } else {
                    v_role = if rt::ge(&self::_nearest(&[rt::g(n::G__LEAVE_SAID), v_head.clone(), v_tail.clone()])?, &V::Int(0))? { rt::k(K + 85 /* leave */).clone() } else { rt::k(K + 86 /* flight */).clone() };
                }
            }
            if rt::truthy(&v_meridiem) {
                v_hour = rt::add(&rt::rem(&v_hour, &V::Int(12))?, &if rt::eq_str(&v_meridiem, "pm") { V::Int(12) } else { V::Int(0) })?;
            }
            let _ = rt::method(&v_found, "append", &[{ let mut d183 = rt::Dict::default();
rt::dict_put(&mut d183, rt::k(K + 88 /* hour */).clone(), v_hour.clone())?;
rt::dict_put(&mut d183, rt::k(K + 89 /* minute */).clone(), v_minute.clone())?;
rt::dict_put(&mut d183, rt::k(K + 90 /* meridiem */).clone(), v_meridiem.clone())?;
rt::dict_put(&mut d183, rt::k(K + 91 /* role */).clone(), v_role.clone())?;
rt::dict_put(&mut d183, rt::k(K + 92 /* sep */).clone(), if rt::contains(&{ let o184 = rt::method(&v_match, "group", &[V::Int(0)], &[])?; if rt::truthy(&o184) { o184 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 93 /* : */))? { rt::k(K + 93 /* : */).clone() } else { rt::k(K + 53 /* . */).clone() })?;
V::dict(d183) }], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__clock_pairs: rt::Sig = rt::Sig { name: "_clock_pairs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How far the nearest word of a pattern is from the clock, either side; -1 for none.
pub fn _nearest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pattern = a[0].clone();
    let mut v_head = a[1].clone();
    let mut v_tail = a[2].clone();
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    let mut v_distance = V::Undef;
    v_best = V::Int(-1);
    'l186: for x185 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_head.clone()], &[])?)? {
        v_match = x185;
        v_distance = rt::sub(&V::int(rt::len(&v_head)?), &rt::method(&v_match, "start", &[], &[])?)?;
        if (rt::lt(&v_best, &V::Int(0))? || rt::lt(&v_distance, &v_best)?) {
            v_best = v_distance.clone();
        }
    }
    'l188: for x187 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_tail.clone()], &[])?)? {
        v_match = x187;
        v_distance = rt::add(&rt::method(&v_match, "start", &[], &[])?, &V::Int(1))?;
        if (rt::lt(&v_best, &V::Int(0))? || rt::lt(&v_distance, &v_best)?) {
            v_best = v_distance.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__nearest: rt::Sig = rt::Sig { name: "_nearest", params: &["pattern", "head", "tail"], positional: 3, vararg: false, kwarg: false };

/// A length of time a line gives, in minutes: "an hour and a half", "40 minutes", "90".
pub fn _length_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_word = V::Undef;
    let mut v_count = V::Undef;
    let mut v_after = V::Undef;
    let mut v_more = V::Undef;
    let mut v_minutes = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 94 /* \\b(?:an?\\s+hour|hour)\\s+and\\s+a\\s+half\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Int(90));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 95 /* \\bhalf\\s+an?\\s+hour\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Int(30));
    }
    v_hours = rt::method(&rt::g(n::G__LENGTH_SAID), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_hours) {
        v_word = rt::method(&v_hours, "group", &[V::Int(1)], &[])?;
        v_count = if rt::contains(rt::k(K + 96), &v_word)? { V::Int(1) } else { if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { rt::b(B::int, &[v_word.clone()], &[])? } else { rt::method(&rt::g(n::G__SMALL_COUNT), "get", &[v_word.clone(), V::Int(0)], &[])? } };
        if rt::truthy(&v_count) {
            v_after = rt::slice(&v_text, &rt::method(&v_hours, "end", &[], &[])?, &rt::add(&rt::method(&v_hours, "end", &[], &[])?, &V::Int(20))?, &V::None)?;
            v_more = rt::b(B::re_search, &[rt::k(K + 97 /* \\b(?:and\\s*)?(\\d{1,2})\\s*(?:minutes?|mins?)\\b */).clone(), v_after.clone()], &[])?;
            return Ok(rt::add(&rt::mul(&v_count, &V::Int(60))?, &if rt::truthy(&v_more) { rt::b(B::int, &[rt::method(&v_more, "group", &[V::Int(1)], &[])?], &[])? } else { V::Int(0) })?);
        }
    }
    v_minutes = rt::method(&rt::g(n::G__LENGTH_MINS), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_minutes) {
        return Ok(rt::b(B::int, &[rt::method(&v_minutes, "group", &[V::Int(1)], &[])?], &[])?);
    }
    return Ok(V::None);
}
static SIG__length_said: rt::Sig = rt::Sig { name: "_length_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A length of time as people say it: "an hour", "two and a half hours", "40 minutes".
pub fn _long_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_base = V::Undef;
    if rt::lt(&v_minutes, &V::Int(60))? {
        return Ok({ let mut s189 = String::new(); rt::push_str(&mut s189, &v_minutes); s189.push_str(" minutes"); V::from(s189) });
    }
    let w190 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u190 = rt::unpack(&w190, 2)?;
    v_hours = u190[0].clone();
    v_extra = u190[1].clone();
    v_base = if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 98 /* an hour */).clone() } else { { let mut s191 = String::new(); rt::push_str(&mut s191, &if rt::le(&v_hours, &V::Int(12))? { rt::index(&rt::g(n::G__NUMBER_WORD), &rt::sub(&v_hours, &V::Int(1))?)? } else { v_hours.clone() }); s191.push_str(" hours"); V::from(s191) } };
    if !rt::truthy(&v_extra) {
        return Ok(v_base.clone());
    }
    if rt::eq(&v_extra, &V::Int(30)) {
        return Ok(if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 99 /* an hour and a half */).clone() } else { { let mut s192 = String::new(); rt::push_str(&mut s192, &rt::index(&rt::g(n::G__NUMBER_WORD), &rt::sub(&v_hours, &V::Int(1))?)?); s192.push_str(" and a half hours"); V::from(s192) } });
    }
    if rt::eq(&v_extra, &V::Int(15)) {
        return Ok(if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 100 /* an hour and a quarter */).clone() } else { { let mut s193 = String::new(); rt::push_str(&mut s193, &rt::index(&rt::g(n::G__NUMBER_WORD), &rt::sub(&v_hours, &V::Int(1))?)?); s193.push_str(" and a quarter hours"); V::from(s193) } });
    }
    return Ok({ let mut s194 = String::new(); rt::push_str(&mut s194, &v_base); s194.push_str(" and "); rt::push_str(&mut s194, &v_extra); s194.push_str(" minutes"); V::from(s194) });
}
static SIG__long_said: rt::Sig = rt::Sig { name: "_long_said", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

/// The clock time a length of minutes before (a negative number) or after a stated time.
pub fn _at_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clock = a[0].clone();
    let mut v_minutes = a[1].clone();
    let mut v_total = V::Undef;
    v_total = rt::rem(&rt::add(&rt::add(&rt::mul(&rt::b(B::int, &[rt::index(&v_clock, rt::k(K + 88 /* hour */))?], &[])?, &V::Int(60))?, &rt::b(B::int, &[rt::index(&v_clock, rt::k(K + 89 /* minute */))?], &[])?)?, &v_minutes)?, &rt::mul(&V::Int(24), &V::Int(60))?)?;
    return Ok(V::tuple(vec![rt::floor_div(&v_total, &V::Int(60))?, rt::rem(&v_total, &V::Int(60))?]));
}
static SIG__at_a_time: rt::Sig = rt::Sig { name: "_at_a_time", params: &["clock", "minutes"], positional: 2, vararg: false, kwarg: false };

/// "a 7am flight", "an 8.30 flight": the article the spoken clock takes, and the noun.
///
/// Say it out loud and the hour decides: eight, eleven and eighteen start with a vowel sound
/// while seven, four and sixteen do not.
pub fn _a_flight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clock_said = a[0].clone();
    let mut v_noun = a[1].clone();
    let mut v_digits = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_article = V::Undef;
    v_digits = rt::b(B::re_match, &[rt::k(K + 101 /* \\d+ */).clone(), rt::str(&v_clock_said)], &[])?;
    v_hour = if rt::truthy(&v_digits) { rt::b(B::int, &[rt::method(&v_digits, "group", &[V::Int(0)], &[])?], &[])? } else { V::Int(0) };
    v_article = if rt::contains(rt::k(K + 102), &v_hour)? { rt::k(K + 103 /* an */).clone() } else { rt::k(K + 104 /* a */).clone() };
    return Ok(rt::add(&{ let mut s195 = String::new(); rt::push_str(&mut s195, &v_article); s195.push_str(" "); rt::push_str(&mut s195, &v_clock_said); V::from(s195) }, &if rt::truthy(&v_noun) { { let mut s196 = String::new(); s196.push_str(" "); rt::push_str(&mut s196, &v_noun); V::from(s196) } } else { rt::k(K + 0 /*  */).clone() })?);
}
static SIG__a_flight: rt::Sig = rt::Sig { name: "_a_flight", params: &["clock_said", "noun"], positional: 2, vararg: false, kwarg: false };

/// A time said the way the line said its own: "4am" for "6am", "5" for "7", "16:40".
///
/// Nobody types a meridiem and wants a bare number back, and a plain "at 7" is read and answered
/// in the same plain form rather than guessed into "4am" or "4pm".
pub fn _a_clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    let mut v_minute = a[1].clone();
    let mut v_clock = a[2].clone();
    let mut v_tail = V::Undef;
    if rt::truthy(&rt::get(&v_clock, rt::k(K + 90 /* meridiem */))?) {
        return Ok(self::_clock(&[v_hour.clone(), v_minute.clone()])?);
    }
    if rt::eq_str(&rt::get(&v_clock, rt::k(K + 92 /* sep */))?, ":") {
        return Ok({ let mut s197 = String::new(); rt::push_format(&mut s197, &rt::rem(&v_hour, &V::Int(24))?, &{ let mut s198 = String::new(); s198.push_str("02d"); V::from(s198) })?; s197.push_str(":"); rt::push_format(&mut s197, &v_minute, &{ let mut s199 = String::new(); s199.push_str("02d"); V::from(s199) })?; V::from(s197) });
    }
    v_tail = if rt::truthy(&v_minute) { { let mut s200 = String::new(); s200.push_str("."); rt::push_format(&mut s200, &v_minute, &{ let mut s201 = String::new(); s201.push_str("02d"); V::from(s201) })?; V::from(s200) } } else { rt::k(K + 0 /*  */).clone() };
    return Ok({ let mut s202 = String::new(); rt::push_str(&mut s202, &{ let o203 = rt::rem(&v_hour, &V::Int(24))?; if rt::truthy(&o203) { o203 } else { V::Int(12) } }); rt::push_str(&mut s202, &v_tail); V::from(s202) });
}
static SIG__a_clock: rt::Sig = rt::Sig { name: "_a_clock", params: &["hour", "minute", "clock"], positional: 3, vararg: false, kwarg: false };

/// How long before the flight to be there, and the clock that comes of it.
///
/// The rule is the same for everyone; what changes is the line. "my flight is at 6am what time
/// should i leave" wants the two hours taken off 6, "will i miss my flight if i leave at 5"
/// wants it added on, "how long before boarding should i be at the gate" is the gate's own
/// clock, and "is 2 hours enough before a flight" is the rule asked as a yes or a no.
pub fn _airport_early(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_text = V::Undef;
    let mut v_long_haul = V::Undef;
    let mut v_bag = V::Undef;
    let mut v_hand = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_lead_said = V::Undef;
    let mut v_closes = V::Undef;
    let mut v_shuts = V::Undef;
    let mut v_clocks = V::Undef;
    let mut v_leaving = V::Undef;
    let mut v_flying = V::Undef;
    let mut v_drive = V::Undef;
    let mut v_says_before = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shut = V::Undef;
    let mut v_board = V::Undef;
    let mut v_road = V::Undef;
    let mut v_leave_at = V::Undef;
    let mut v_fly_at = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_said_flight = V::Undef;
    let mut v_there = V::Undef;
    let mut v_sides = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_head = V::Undef;
    let mut v_suits = V::Undef;
    let mut v_home = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_text = rt::lower(&v_clean)?;
    v_long_haul = rt::b(B::re_search, &[rt::k(K + 105).clone(), v_text.clone()], &[])?;
    v_bag = rt::b(B::re_search, &[rt::k(K + 106).clone(), v_text.clone()], &[])?;
    v_hand = rt::b(B::re_search, &[rt::k(K + 107).clone(), v_text.clone()], &[])?;
    if rt::truthy(&v_long_haul) {
        let p204_0 = V::Int(180);
        let p204_1 = rt::k(K + 108 /* three hours before departure */).clone();
        v_lead = p204_0;
        v_lead_said = p204_1;
    } else {
        if (rt::truthy(&v_hand) && !rt::truthy(&v_bag)) {
            let p205_0 = V::Int(90);
            let p205_1 = rt::k(K + 109 /* ninety minutes before departure */).clone();
            v_lead = p205_0;
            v_lead_said = p205_1;
        } else {
            let p206_0 = V::Int(120);
            let p206_1 = rt::k(K + 110 /* two hours before departure */).clone();
            v_lead = p206_0;
            v_lead_said = p206_1;
        }
    }
    if (rt::truthy(&v_hand) && !rt::truthy(&v_bag)) {
        v_closes = rt::k(K + 111).clone();
        v_shuts = rt::k(K + 112 /* The gate shuts 20 to 30 minutes before the flight. */).clone();
    } else {
        v_closes = rt::k(K + 113).clone();
        v_shuts = rt::k(K + 114).clone();
    }
    v_clocks = self::_clock_pairs(&[v_text.clone()])?;
    v_leaving = 'n207: {     for x208 in rt::iter(&v_clocks)? {
    let v_one = x208;
    if !rt::eq_str(&rt::index(&v_one, rt::k(K + 91 /* role */))?, "leave") { continue; }
    break 'n207 v_one.clone();
    }
V::None };
    v_flying = 'n209: {     for x210 in rt::iter(&v_clocks)? {
    let v_one = x210;
    if !!rt::eq_str(&rt::index(&v_one, rt::k(K + 91 /* role */))?, "leave") { continue; }
    break 'n209 v_one.clone();
    }
V::None };
    v_drive = if rt::truthy(&rt::method(&rt::g(n::G__DRIVE_SAID), "search", &[v_text.clone()], &[])?) { self::_length_said(&[v_text.clone()])? } else { V::None };
    v_says_before = rt::b(B::re_search, &[rt::k(K + 115 /* (?:before|ahead of)\\s+(?:my|the|our|a|departure|boarding)\\b */).clone(), v_text.clone()], &[])?;
    v_planned = if (!rt::is_none(&v_drive) || !rt::truthy(&v_says_before)) { V::None } else { self::_length_said(&[v_text.clone()])? };
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 116 /* \\b(?:land|lands|landing|arrive at the other|get in at)\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 117 /* \\b(?:airport|before|leave|early)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FLIGHT_LENGTH_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(self::_flight_length(&[v_memory.clone(), v_understood.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 118).clone(), v_text.clone()], &[])?) {
        if !rt::is_none(&v_planned) {
            v_said = self::_long_said(&[v_planned.clone()])?;
            if rt::ge(&v_planned, &V::Int(90))? {
                return Ok({ let mut s211 = String::new(); rt::push_str(&mut s211, &rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?); s211.push_str(" at Heathrow is comfortable if both flights are on one ticket: the bag goes through and the walk and security again are 30 to 60 minutes. The shortest connection airlines sell there is 60 to 90 minutes."); V::from(s211) });
            }
            return Ok({ let mut s212 = String::new(); rt::push_str(&mut s212, &rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?); s212.push_str(" is under what I would want between flights at Heathrow: 60 to 90 minutes is the usual minimum on one ticket, and that leaves nothing for a late first leg. If the first flight is late the airline has to move you on, but only when both legs are on one booking."); V::from(s212) });
        }
        return Ok(rt::k(K + 119).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 120).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 121).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 122).clone(), v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 123 /* \\b(?:take|bring|carry|pack|eat)\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 124).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&v_clocks) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 125 /* \\b(?:miss|missed|missing|misses)\\b.*\\b(?:flight|plane)\\b */).clone(), v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 126).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 127 /* \\b(?:gate|gates|boarding)\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 128 /* \\bboarding (?:pass|passes|card)\\b */).clone(), v_text.clone()], &[])?)) {
        if !rt::is_none(&v_flying) {
            v_shut = rt::call(&rt::g(n::G__a_clock), &{ let mut i213: Vec<V> = Vec::new();
i213.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), V::Int(-25)])?)?);
i213.push(v_flying.clone()); i213 }, &[])?;
            v_board = rt::call(&rt::g(n::G__a_clock), &{ let mut i214: Vec<V> = Vec::new();
i214.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), V::Int(-40)])?)?);
i214.push(v_flying.clone()); i214 }, &[])?;
            return Ok({ let mut s215 = String::new(); s215.push_str("For "); rt::push_str(&mut s215, &self::_a_flight(&[self::_a_clock(&[rt::index(&v_flying, rt::k(K + 88 /* hour */))?, rt::index(&v_flying, rt::k(K + 89 /* minute */))?, v_flying.clone()])?, rt::k(K + 86 /* flight */).clone()])?); s215.push_str(" the gate shuts about "); rt::push_str(&mut s215, &v_shut); s215.push_str(" and boarding starts around "); rt::push_str(&mut s215, &v_board); s215.push_str(": be in the departure lounge before that, which means through security an hour ahead."); V::from(s215) });
        }
        return Ok(rt::k(K + 129).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 130 /* \\bcheck(?:ing)?[ -]?in\\b|\\bcheckin\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 131 /* \\b(?:what time should i leave|leave home)\\b */).clone(), v_text.clone()], &[])?)) {
        if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 132 /* \\bhow long\\b */).clone(), v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 133 /* \\b(?:take|takes|queue|wait)\\b */).clone(), v_text.clone()], &[])?)) {
            return Ok(rt::k(K + 134).clone());
        }
        return Ok(rt::k(K + 135).clone());
    }
    if !rt::is_none(&v_planned) {
        v_said = self::_long_said(&[v_planned.clone()])?;
        if rt::ge(&v_planned, &rt::add(&v_lead, &V::Int(45))?)? {
            return Ok({ let mut s216 = String::new(); s216.push_str("That is plenty: "); rt::push_str(&mut s216, &v_lead_said); s216.push_str(" is the safe rule, so "); rt::push_str(&mut s216, &v_said); s216.push_str(" leaves room for the bag queue and a coffee. "); rt::push_str(&mut s216, &v_shuts); V::from(s216) });
        }
        if rt::ge(&v_planned, &v_lead)? {
            return Ok({ let mut s217 = String::new(); s217.push_str("That is about right: "); rt::push_str(&mut s217, &v_lead_said); s217.push_str(" is the rule, and "); rt::push_str(&mut s217, &if rt::eq(&v_planned, &v_lead) { rt::k(K + 136 /* that */).clone() } else { v_said.clone() }); s217.push_str(" works as long as the bag queue is short. "); rt::push_str(&mut s217, &v_shuts); V::from(s217) });
        }
        if rt::ge(&v_planned, &rt::sub(&v_lead, &V::Int(30))?)? {
            return Ok({ let mut s218 = String::new(); s218.push_str("That is tight: "); rt::push_str(&mut s218, &v_said); s218.push_str(" is under the "); rt::push_str(&mut s218, &self::_long_said(&[v_lead.clone()])?); s218.push_str(" I would allow, so a queue at the bags or at security is what makes you late. "); rt::push_str(&mut s218, &v_shuts); V::from(s218) });
        }
        return Ok({ let mut s219 = String::new(); s219.push_str("Too tight unless you have no bag to drop and a boarding pass already: "); rt::push_str(&mut s219, &v_said); s219.push_str(" leaves nothing for the queue at security, and "); rt::push_str(&mut s219, &v_lead_said); s219.push_str(" is the safe rule. "); rt::push_str(&mut s219, &v_shuts); V::from(s219) });
    }
    if (!rt::is_none(&v_leaving) && !rt::is_none(&v_flying)) {
        v_road = if !rt::is_none(&v_drive) { v_drive.clone() } else { V::Int(30) };
        v_leave_at = rt::add(&rt::mul(&rt::index(&v_leaving, rt::k(K + 88 /* hour */))?, &V::Int(60))?, &rt::index(&v_leaving, rt::k(K + 89 /* minute */))?)?;
        v_fly_at = rt::add(&rt::mul(&rt::index(&v_flying, rt::k(K + 88 /* hour */))?, &V::Int(60))?, &rt::index(&v_flying, rt::k(K + 89 /* minute */))?)?;
        if (!rt::truthy(&rt::index(&v_leaving, rt::k(K + 90 /* meridiem */))?) && rt::truthy(&rt::index(&v_flying, rt::k(K + 90 /* meridiem */))?)) {
            'l220: loop {
                if !rt::gt(&rt::sub(&rt::sub(&v_fly_at, &v_leave_at)?, &v_road)?, &rt::mul(&V::Int(12), &V::Int(60))?)? { break 'l220; }
                let z221 = rt::mul(&V::Int(12), &V::Int(60))?;
                rt::iadd(&mut v_leave_at, &z221)?;
            }
            v_leaving = rt::b(B::dict, &[v_leaving.clone()], &[("hour", rt::rem(&rt::floor_div(&v_leave_at, &V::Int(60))?, &V::Int(24))?), ("meridiem", if rt::lt(&rt::rem(&rt::floor_div(&v_leave_at, &V::Int(60))?, &V::Int(24))?, &V::Int(12))? { rt::k(K + 137 /* am */).clone() } else { rt::k(K + 87 /* pm */).clone() })])?;
        }
        v_gap = rt::sub(&rt::sub(&v_fly_at, &v_leave_at)?, &v_road)?;
        if rt::lt(&v_gap, &V::Int(-720))? {
            let z222 = rt::mul(&V::Int(24), &V::Int(60))?;
            rt::iadd(&mut v_gap, &z222)?;
        }
        v_said_flight = self::_a_clock(&[rt::index(&v_flying, rt::k(K + 88 /* hour */))?, rt::index(&v_flying, rt::k(K + 89 /* minute */))?, v_flying.clone()])?;
        v_there = rt::call(&rt::g(n::G__a_clock), &{ let mut i223: Vec<V> = Vec::new();
i223.extend(rt::collect(&self::_at_a_time(&[v_leaving.clone(), v_road.clone()])?)?);
i223.push(v_leaving.clone()); i223 }, &[])?;
        v_sides = if !rt::is_none(&v_drive) { { let mut s224 = String::new(); s224.push_str("with "); rt::push_str(&mut s224, &self::_long_said(&[v_road.clone()])?); s224.push_str(" on the road"); V::from(s224) } } else { rt::k(K + 138 /* with a half-hour drive */).clone() };
        if rt::ge(&v_gap, &rt::add(&v_lead, &V::Int(60))?)? {
            v_earlier = rt::call(&rt::g(n::G__a_clock), &{ let mut i225: Vec<V> = Vec::new();
i225.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), rt::neg(&rt::add(&v_lead, &v_road)?)?])?)?);
i225.push(v_flying.clone()); i225 }, &[])?;
            return Ok({ let mut s226 = String::new(); s226.push_str("You are early: leaving at "); rt::push_str(&mut s226, &self::_a_clock(&[rt::index(&v_leaving, rt::k(K + 88 /* hour */))?, rt::index(&v_leaving, rt::k(K + 89 /* minute */))?, v_leaving.clone()])?); s226.push_str(" "); rt::push_str(&mut s226, &v_sides); s226.push_str(" puts you at the airport for "); rt::push_str(&mut s226, &v_there); s226.push_str(", "); rt::push_str(&mut s226, &self::_long_said(&[v_gap.clone()])?); s226.push_str(" before "); rt::push_str(&mut s226, &self::_a_flight(&[v_said_flight.clone(), rt::k(K + 86 /* flight */).clone()])?); s226.push_str(", so "); rt::push_str(&mut s226, &v_earlier); s226.push_str(" would still be there "); rt::push_str(&mut s226, &self::_long_said(&[v_lead.clone()])?); s226.push_str(" ahead. "); rt::push_str(&mut s226, &v_shuts); V::from(s226) });
        }
        if rt::ge(&v_gap, &v_lead)? {
            return Ok({ let mut s227 = String::new(); s227.push_str("That works: leaving at "); rt::push_str(&mut s227, &self::_a_clock(&[rt::index(&v_leaving, rt::k(K + 88 /* hour */))?, rt::index(&v_leaving, rt::k(K + 89 /* minute */))?, v_leaving.clone()])?); s227.push_str(" "); rt::push_str(&mut s227, &v_sides); s227.push_str(" gets you there for "); rt::push_str(&mut s227, &v_there); s227.push_str(", "); rt::push_str(&mut s227, &self::_long_said(&[v_gap.clone()])?); s227.push_str(" before "); rt::push_str(&mut s227, &self::_a_flight(&[v_said_flight.clone(), rt::k(K + 86 /* flight */).clone()])?); s227.push_str(". "); rt::push_str(&mut s227, &v_shuts); V::from(s227) });
        }
        if rt::ge(&v_gap, &rt::sub(&v_lead, &V::Int(30))?)? {
            return Ok({ let mut s228 = String::new(); s228.push_str("Cutting it fine: "); rt::push_str(&mut s228, &v_there); s228.push_str(" is only "); rt::push_str(&mut s228, &self::_long_said(&[v_gap.clone()])?); s228.push_str(" before "); rt::push_str(&mut s228, &self::_a_flight(&[v_said_flight.clone(), rt::k(K + 86 /* flight */).clone()])?); s228.push_str(" and I would allow "); rt::push_str(&mut s228, &self::_long_said(&[v_lead.clone()])?); s228.push_str(". Leave half an hour earlier if you have a bag to drop. "); rt::push_str(&mut s228, &v_shuts); V::from(s228) });
        }
        return Ok({ let mut s229 = String::new(); s229.push_str("That is too late for "); rt::push_str(&mut s229, &self::_a_flight(&[v_said_flight.clone(), rt::k(K + 86 /* flight */).clone()])?); s229.push_str(": "); rt::push_str(&mut s229, &v_there); s229.push_str(" leaves "); rt::push_str(&mut s229, &self::_long_said(&[v_gap.clone()])?); s229.push_str(" at the airport, and bag drop shuts 45 to 60 minutes before departure. Leave by "); rt::push_str(&mut s229, &rt::call(&rt::g(n::G__a_clock), &{ let mut i230: Vec<V> = Vec::new();
i230.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), rt::neg(&rt::add(&v_lead, &v_road)?)?])?)?);
i230.push(v_flying.clone()); i230 }, &[])?); s229.push_str(" at the latest."); V::from(s229) });
    }
    if !rt::is_none(&v_leaving) {
        if !rt::is_none(&v_drive) {
            v_there = rt::call(&rt::g(n::G__a_clock), &{ let mut i231: Vec<V> = Vec::new();
i231.extend(rt::collect(&self::_at_a_time(&[v_leaving.clone(), v_drive.clone()])?)?);
i231.push(v_leaving.clone()); i231 }, &[])?;
            v_head = { let mut s232 = String::new(); s232.push_str("Leaving at "); rt::push_str(&mut s232, &self::_a_clock(&[rt::index(&v_leaving, rt::k(K + 88 /* hour */))?, rt::index(&v_leaving, rt::k(K + 89 /* minute */))?, v_leaving.clone()])?); s232.push_str(" with "); rt::push_str(&mut s232, &self::_long_said(&[v_drive.clone()])?); s232.push_str(" on the road puts you at the airport for "); rt::push_str(&mut s232, &v_there); s232.push_str(", "); V::from(s232) };
        } else {
            v_there = rt::call(&rt::g(n::G__a_clock), &{ let mut i233: Vec<V> = Vec::new();
i233.extend(rt::collect(&self::_at_a_time(&[v_leaving.clone(), V::Int(30)])?)?);
i233.push(v_leaving.clone()); i233 }, &[])?;
            v_head = { let mut s234 = String::new(); s234.push_str("Leaving at "); rt::push_str(&mut s234, &self::_a_clock(&[rt::index(&v_leaving, rt::k(K + 88 /* hour */))?, rt::index(&v_leaving, rt::k(K + 89 /* minute */))?, v_leaving.clone()])?); s234.push_str(" puts you at the airport for "); rt::push_str(&mut s234, &v_there); s234.push_str(" if the drive is about half an hour, "); V::from(s234) };
        }
        v_suits = rt::call(&rt::g(n::G__a_clock), &{ let mut i235: Vec<V> = Vec::new();
i235.extend(rt::collect(&self::_at_a_time(&[v_leaving.clone(), rt::add(&if !rt::is_none(&v_drive) { v_drive.clone() } else { V::Int(30) }, &v_lead)?])?)?);
i235.push(v_leaving.clone()); i235 }, &[])?;
        return Ok({ let mut s236 = String::new(); rt::push_str(&mut s236, &v_head); s236.push_str("which is "); rt::push_str(&mut s236, &self::_long_said(&[v_lead.clone()])?); s236.push_str(" before "); rt::push_str(&mut s236, &self::_a_flight(&[v_suits.clone(), rt::k(K + 86 /* flight */).clone()])?); s236.push_str(" - about right. A longer drive needs a later flight. "); rt::push_str(&mut s236, &v_shuts); V::from(s236) });
    }
    if !rt::is_none(&v_flying) {
        v_said = self::_a_clock(&[rt::index(&v_flying, rt::k(K + 88 /* hour */))?, rt::index(&v_flying, rt::k(K + 89 /* minute */))?, v_flying.clone()])?;
        v_there = rt::call(&rt::g(n::G__a_clock), &{ let mut i237: Vec<V> = Vec::new();
i237.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), rt::neg(&v_lead)?])?)?);
i237.push(v_flying.clone()); i237 }, &[])?;
        if !rt::is_none(&v_drive) {
            v_home = rt::call(&rt::g(n::G__a_clock), &{ let mut i238: Vec<V> = Vec::new();
i238.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), rt::neg(&rt::add(&v_lead, &v_drive)?)?])?)?);
i238.push(v_flying.clone()); i238 }, &[])?;
            return Ok({ let mut s239 = String::new(); s239.push_str("For "); rt::push_str(&mut s239, &self::_a_flight(&[v_said.clone(), rt::k(K + 86 /* flight */).clone()])?); s239.push_str(", be at the airport by "); rt::push_str(&mut s239, &v_there); s239.push_str(": "); rt::push_str(&mut s239, &v_lead_said); s239.push_str(" is the safe rule, and with "); rt::push_str(&mut s239, &self::_long_said(&[v_drive.clone()])?); s239.push_str(" on the road that means leaving home around "); rt::push_str(&mut s239, &v_home); s239.push_str(". "); rt::push_str(&mut s239, &v_shuts); V::from(s239) });
        }
        v_home = rt::call(&rt::g(n::G__a_clock), &{ let mut i240: Vec<V> = Vec::new();
i240.extend(rt::collect(&self::_at_a_time(&[v_flying.clone(), rt::neg(&rt::add(&v_lead, &V::Int(30))?)?])?)?);
i240.push(v_flying.clone()); i240 }, &[])?;
        return Ok({ let mut s241 = String::new(); s241.push_str("For "); rt::push_str(&mut s241, &self::_a_flight(&[v_said.clone(), rt::k(K + 86 /* flight */).clone()])?); s241.push_str(", be at the airport by "); rt::push_str(&mut s241, &v_there); s241.push_str(": "); rt::push_str(&mut s241, &v_lead_said); s241.push_str(" is the safe rule. Work back from that for the drive - half an hour on the road means leaving home around "); rt::push_str(&mut s241, &v_home); s241.push_str(". "); rt::push_str(&mut s241, &v_shuts); V::from(s241) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 139).clone(), v_text.clone()], &[])?) {
        return Ok({ let mut s242 = String::new(); rt::push_str(&mut s242, &rt::add(&rt::method(&rt::index(&v_lead_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_lead_said, &V::Int(1), &V::None, &V::None)?)?); s242.push_str(" at the airport, and the drive comes on top: half an hour on the road means leaving home "); rt::push_str(&mut s242, &self::_long_said(&[rt::add(&v_lead, &V::Int(30))?])?); s242.push_str(" before the flight. "); rt::push_str(&mut s242, &v_shuts); V::from(s242) });
    }
    return Ok({ let mut s243 = String::new(); rt::push_str(&mut s243, &rt::add(&rt::method(&rt::index(&v_lead_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_lead_said, &V::Int(1), &V::None, &V::None)?)?); s243.push_str(" is the safe rule. "); rt::push_str(&mut s243, &v_closes); s243.push_str(" Add half an hour at a big airport in the early morning or on a Friday."); V::from(s243) });
}
static SIG__airport_early: rt::Sig = rt::Sig { name: "_airport_early", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the conversation names this place as where the flight starts from.
///
/// A line can say it ("is it a long flight from manchester"), and so can the turn before it
/// ("we fly from manchester", then "how long is the flight"). The lookup that guards the first
/// shape only read the line it was answering, so a departure airport said on a turn of its own
/// became the place the flight was measured to: a trip to Rome came back "about an hour in the
/// air from the UK to Manchester", and a trip to Florida the same. The store had the
/// destination all along (`user.places` is Rome, the plan is "Rome in june"); what was missing
/// was knowing that Manchester in the turn before was the airport and not the holiday.
pub fn _a_place_the_flight_starts_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_texts = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_texts = V::list(vec![v_clean.clone()]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    'l246: for x244 in rt::iter(&rt::slice(&{ let o245 = v_turns.clone(); if rt::truthy(&o245) { o245 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x244;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_texts, "append", &[rt::lower(&rt::str(&{ let o247 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o247) { o247 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        }
    }
    'l249: for x248 in rt::iter(&v_texts)? {
        v_text = x248;
        v_match = rt::b(B::re_search, &[rt::add(rt::k(K + 140 /* (.{0,24})\\b */), &rt::b(B::re_escape, &[v_named.clone()], &[])?)?, v_text.clone()], &[])?;
        if (rt::truthy(&v_match) && rt::truthy(&rt::method(&rt::g(n::G__STARTS_AT), "search", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_place_the_flight_starts_at: rt::Sig = rt::Sig { name: "_a_place_the_flight_starts_at", params: &["named", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// A second place in the same line, once the start has been said: "from dublin to new york".
pub fn _a_place_said_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_clean = a[1].clone();
    return Ok(self::_find_in(&[rt::index(&rt::method(&v_clean, "split", &[v_named.clone(), V::Int(1)], &[])?, &V::Int(-1))?, rt::g(n::G_AIR_HOURS_CITY)])?);
}
static SIG__a_place_said_after: rt::Sig = rt::Sig { name: "_a_place_said_after", params: &["named", "clean"], positional: 2, vararg: false, kwarg: false };

/// The last place named in a turn or two, skipping one said as where the flight starts.
pub fn _the_destination_in_the_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_found = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    'l252: for x250 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o251 = v_turns.clone(); if rt::truthy(&o251) { o251 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x250;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l252;
        }
        v_found = self::_find_in(&[rt::lower(&rt::str(&{ let o253 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::g(n::G_AIR_HOURS_CITY)])?;
        if (rt::truthy(&v_found) && !rt::truthy(&self::_a_place_the_flight_starts_at(&[v_found.clone(), rt::k(K + 0 /*  */).clone(), { let mut d254 = rt::Dict::default();
rt::dict_put(&mut d254, rt::k(K + 15 /* turns */).clone(), V::list(vec![v_turn.clone()]))?;
V::dict(d254) }])?)) {
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_destination_in_the_turns: rt::Sig = rt::Sig { name: "_the_destination_in_the_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How many hours in the air, for the place the line names.
pub fn _flight_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    let mut v_country = V::Undef;
    let mut v_city = V::Undef;
    let mut v_place = V::Undef;
    v_clean = { let o255 = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o255) { o255 } else { rt::k(K + 0 /*  */).clone() } };
    v_named = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_AIR_HOURS_CITY)])?;
    if (rt::truthy(&v_named) && rt::truthy(&self::_a_place_the_flight_starts_at(&[v_named.clone(), v_clean.clone(), v_memory.clone()])?)) {
        v_named = { let o257 = self::_a_place_said_after(&[v_named.clone(), v_clean.clone()])?; if rt::truthy(&o257) { o257 } else { { let o256 = self::_place_in_the_plan(&[v_memory.clone(), rt::g(n::G_AIR_HOURS_CITY)])?; if rt::truthy(&o256) { o256 } else { self::_the_destination_in_the_turns(&[v_memory.clone()])? } } } };
    }
    v_country = rt::method(&rt::g(n::G_AIR_HOURS_CITY), "get", &[{ let o258 = v_named.clone(); if rt::truthy(&o258) { o258 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_FLIGHT_HOURS), &v_country)? {
        return Ok(self::_flight_hours_said(&[rt::method(&v_named, "title", &[], &[])?, rt::index(&rt::g(n::G_FLIGHT_HOURS), &v_country)?])?);
    }
    v_city = { let o259 = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_COUNTRY)])?; if rt::truthy(&o259) { o259 } else { self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITIES)])? } };
    v_country = rt::method(&rt::g(n::G_CITY_COUNTRY), "get", &[{ let o260 = v_city.clone(); if rt::truthy(&o260) { o260 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_FLIGHT_HOURS), &v_country)? {
        return Ok(self::_flight_hours_said(&[rt::method(&v_city, "title", &[], &[])?, rt::index(&rt::g(n::G_FLIGHT_HOURS), &v_country)?])?);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_FLIGHT_HOURS)])?;
    if rt::contains(&rt::g(n::G_FLIGHT_HOURS), &v_place)? {
        return Ok(self::_flight_hours_said(&[rt::method(&v_place, "title", &[], &[])?, rt::index(&rt::g(n::G_FLIGHT_HOURS), &v_place)?])?);
    }
    return Ok(rt::k(K + 141).clone());
}
static SIG__flight_length: rt::Sig = rt::Sig { name: "_flight_length", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The air time to a place, said with the airport at each end counted in.
pub fn _flight_hours_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_hours = a[1].clone();
    let mut v_in_the_air = V::Undef;
    v_in_the_air = self::_long_said(&[rt::b(B::int, &[rt::mul(&v_hours, &V::Int(60))?], &[])?])?;
    if rt::ge(&v_hours, &V::Int(20))? {
        return Ok({ let mut s261 = String::new(); s261.push_str("To "); rt::push_str(&mut s261, &v_name); s261.push_str(" it is "); rt::push_str(&mut s261, &v_in_the_air); s261.push_str(" in the air from the UK even non-stop, and a day of it with a stop: book a night flight if you can sleep on a plane, and the return leg is longer still."); V::from(s261) });
    }
    return Ok({ let mut s262 = String::new(); s262.push_str("About "); rt::push_str(&mut s262, &v_in_the_air); s262.push_str(" in the air from the UK to "); rt::push_str(&mut s262, &v_name); s262.push_str(", plus the airport at both ends, so half a day door to door. The booking shows the exact time."); V::from(s262) });
}
static SIG__flight_hours_said: rt::Sig = rt::Sig { name: "_flight_hours_said", params: &["name", "hours"], positional: 2, vararg: false, kwarg: false };

/// Where the time of their own flight is, for a bot that cannot see the booking.
pub fn _my_flight_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_told = V::Undef;
    let mut v_clock = V::Undef;
    let mut v_day = V::Undef;
    let mut v_said = V::Undef;
    let mut v_there = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 142 /* \\b(?:land|lands|landing)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 143).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 144 /* \\b(?:gate|terminal)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 145).clone());
    }
    v_told = self::_flight_told(&[v_memory.clone()])?;
    if rt::truthy(&v_told) {
        let w263 = v_told.clone();
        let u263 = rt::unpack(&w263, 2)?;
        v_clock = u263[0].clone();
        v_day = u263[1].clone();
        v_said = self::_a_clock(&[rt::index(&v_clock, rt::k(K + 88 /* hour */))?, rt::index(&v_clock, rt::k(K + 89 /* minute */))?, v_clock.clone()])?;
        v_there = rt::call(&rt::g(n::G__a_clock), &{ let mut i264: Vec<V> = Vec::new();
i264.extend(rt::collect(&self::_at_a_time(&[v_clock.clone(), V::Int(-120)])?)?);
i264.push(v_clock.clone()); i264 }, &[])?;
        return Ok({ let mut s265 = String::new(); s265.push_str("You told me your flight is at "); rt::push_str(&mut s265, &v_said); rt::push_str(&mut s265, &v_day); s265.push_str(", so be at the airport by "); rt::push_str(&mut s265, &v_there); s265.push_str(": two hours before departure is the safe rule. The drive comes on top, so half an hour on the road means leaving home at "); rt::push_str(&mut s265, &rt::call(&rt::g(n::G__a_clock), &{ let mut i266: Vec<V> = Vec::new();
i266.extend(rt::collect(&self::_at_a_time(&[v_clock.clone(), V::Int(-150)])?)?);
i266.push(v_clock.clone()); i266 }, &[])?); s265.push_str("."); V::from(s265) });
    }
    return Ok(rt::k(K + 146).clone());
}
static SIG__my_flight_time: rt::Sig = rt::Sig { name: "_my_flight_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The flight time they gave a turn or two ago, with the day if they named one.
///
/// "my flight is at 7 on friday" then "what time is my flight" is a question the conversation
/// already answered: repeating it back is better than saying the booking cannot be seen. The
/// plan the store keeps is asked first, because it is where a correction has already landed:
/// "my flight is at 6am" then "sorry, its at 8pm" is a plan at 8pm, and reading the turns for it
/// would quote the 6am back and send them to the airport two hours early.
pub fn _flight_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clock = V::Undef;
    let mut v_day = V::Undef;
    v_held = self::_the_plan_told(&[v_memory.clone()])?;
    if rt::truthy(&v_held) {
        return Ok(v_held.clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    'l269: for x267 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o268 = v_turns.clone(); if rt::truthy(&o268) { o268 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x267;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l269;
        }
        v_said = rt::lower(&rt::str(&{ let o270 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o270) { o270 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&rt::method(&rt::g(n::G__FLIGHT_SAID), "search", &[v_said.clone()], &[])?) {
            continue 'l269;
        }
        v_clock = 'n271: {         for x272 in rt::iter(&self::_clock_pairs(&[v_said.clone()])?)? {
        let v_one = x272;
        if !rt::eq_str(&rt::index(&v_one, rt::k(K + 91 /* role */))?, "flight") { continue; }
        break 'n271 v_one.clone();
        }
V::None };
        if rt::is_none(&v_clock) {
            continue 'l269;
        }
        v_day = rt::method(&rt::g(n::G__DAY_SAID), "search", &[v_said.clone()], &[])?;
        return Ok(V::tuple(vec![v_clock.clone(), if rt::truthy(&v_day) { { let mut s273 = String::new(); s273.push_str(" on "); rt::push_str(&mut s273, &rt::method(&rt::method(&v_day, "group", &[V::Int(1)], &[])?, "title", &[], &[])?); V::from(s273) } } else { rt::k(K + 0 /*  */).clone() }]));
    }
    return Ok(V::None);
}
static SIG__flight_told: rt::Sig = rt::Sig { name: "_flight_told", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The flight clock the store keeps as a plan, with its day, or None.
///
/// A plan is one sentence the store has already put right ("my flight is at 6am" corrected to
/// "flight at 8pm"), so it is read the same way a turn is: the clock that belongs to the flight
/// in it, and the day if the sentence has one.
pub fn _the_plan_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_low = V::Undef;
    let mut v_clock = V::Undef;
    let mut v_day = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(V::None);
    }
    v_plans = rt::get(&v_user, rt::k(K + 36 /* plans */))?;
    if !rt::isa(&v_plans, &[B::list]) {
        v_plans = V::list(vec![rt::get(&v_user, rt::k(K + 37 /* plan */))?]);
    }
    'l277: for x274 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l275: Vec<V> = Vec::new();
    for x276 in rt::iter(&v_plans)? {
    let v_one = x276;
    if !(rt::isa(&v_one, &[B::str]) && rt::truthy(&rt::strip(&v_one)?)) { continue; }
    l275.push(v_one.clone());
    }
l275 })], &[])?)? {
        v_plan = x274;
        v_low = rt::lower(&v_plan)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__FLIGHT_SAID), "search", &[v_low.clone()], &[])?) {
            continue 'l277;
        }
        v_clock = 'n278: {         for x279 in rt::iter(&self::_clock_pairs(&[v_low.clone()])?)? {
        let v_one = x279;
        if !rt::eq_str(&rt::index(&v_one, rt::k(K + 91 /* role */))?, "flight") { continue; }
        break 'n278 v_one.clone();
        }
V::None };
        if rt::is_none(&v_clock) {
            continue 'l277;
        }
        v_day = rt::method(&rt::g(n::G__DAY_SAID), "search", &[v_low.clone()], &[])?;
        return Ok(V::tuple(vec![v_clock.clone(), if rt::truthy(&v_day) { { let mut s280 = String::new(); s280.push_str(" on "); rt::push_str(&mut s280, &rt::method(&rt::method(&v_day, "group", &[V::Int(1)], &[])?, "title", &[], &[])?); V::from(s280) } } else { rt::k(K + 0 /*  */).clone() }]));
    }
    return Ok(V::None);
}
static SIG__the_plan_told: rt::Sig = rt::Sig { name: "_the_plan_told", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A 24-hour time as people say it: "9am", "4pm", "7.30pm".
pub fn _clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    let mut v_minute = a[1].clone();
    let mut v_hanging = V::Undef;
    let mut v_twelve = V::Undef;
    let mut v_tail = V::Undef;
    v_hanging = if rt::lt(&rt::rem(&v_hour, &V::Int(24))?, &V::Int(12))? { rt::k(K + 137 /* am */).clone() } else { rt::k(K + 87 /* pm */).clone() };
    v_twelve = { let o281 = rt::rem(&v_hour, &V::Int(12))?; if rt::truthy(&o281) { o281 } else { V::Int(12) } };
    v_tail = if rt::truthy(&v_minute) { { let mut s282 = String::new(); s282.push_str("."); rt::push_format(&mut s282, &v_minute, &{ let mut s283 = String::new(); s283.push_str("02d"); V::from(s283) })?; V::from(s282) } } else { rt::k(K + 0 /*  */).clone() };
    return Ok({ let mut s284 = String::new(); rt::push_str(&mut s284, &v_twelve); rt::push_str(&mut s284, &v_tail); rt::push_str(&mut s284, &v_hanging); V::from(s284) });
}
static SIG__clock: rt::Sig = rt::Sig { name: "_clock", params: &["hour", "minute"], positional: 2, vararg: false, kwarg: false };

/// True when the UK is on summer time. The clocks go forward on the last Sunday of March and
/// back on the last Sunday of October.
pub fn _uk_summer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_last = V::Undef;
    let mut v_last_sunday = V::Undef;
    v_day = { let o285 = v_day.clone(); if rt::truthy(&o285) { o285 } else { rt::method(&rt::b(B::datetime_now, &[V::None], &[])?, "date", &[], &[])? } };
    if { let c286_0 = V::Int(4); let c286_1 = rt::getattr(&v_day, "month")?; rt::le(&c286_0, &c286_1)? && { let c286_2 = V::Int(9); rt::le(&c286_1, &c286_2)? } } {
        return Ok(V::Bool(true));
    }
    if rt::contains(rt::k(K + 147), &rt::getattr(&v_day, "month")?)? {
        v_last = rt::add(&rt::method(&v_day, "replace", &[], &[("day", V::Int(28))])?, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(4))])?)?;
        v_last_sunday = rt::sub(&v_last, &rt::b(B::datetime_timedelta, &[], &[("days", rt::add(&rt::method(&v_last, "weekday", &[], &[])?, &V::Int(1))?)])?)?;
        return Ok(if rt::eq(&rt::getattr(&v_day, "month")?, &V::Int(3)) { V::Bool(rt::ge(&v_day, &v_last_sunday)?) } else { V::Bool(rt::lt(&v_day, &v_last_sunday)?) });
    }
    return Ok(V::Bool(false));
}
static SIG__uk_summer: rt::Sig = rt::Sig { name: "_uk_summer", params: &["day"], positional: 1, vararg: false, kwarg: false };

/// The clock on the wall at the other end, given the hours it is ahead of the UK.
pub fn _now_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_here = V::Undef;
    let mut v_there = V::Undef;
    v_here = rt::add(&rt::b(B::datetime_now, &[V::None], &[])?, &rt::b(B::datetime_timedelta, &[], &[("hours", if rt::truthy(&self::_uk_summer(&[V::None])?) { V::Int(1) } else { V::Int(0) })])?)?;
    v_there = rt::add(&v_here, &rt::b(B::datetime_timedelta, &[], &[("hours", v_hours.clone())])?)?;
    return Ok(V::tuple(vec![self::_clock(&[rt::getattr(&v_there, "hour")?, rt::getattr(&v_there, "minute")?])?, self::_clock(&[rt::getattr(&v_here, "hour")?, rt::getattr(&v_here, "minute")?])?]));
}
static SIG__now_there: rt::Sig = rt::Sig { name: "_now_there", params: &["hours"], positional: 1, vararg: false, kwarg: false };

/// "What time is it" with no place named: the clock on the wall the bot reads. Else None.
pub fn _the_clock_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_here = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__WHEN_IT_IS), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOW_OFTEN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TIME_TO_DO_SOMETHING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TIME_OF_DAY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_TIME_ZONES)])?) || rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_MULTI_ZONES)])?)) {
        return Ok(V::None);
    }
    v_here = rt::add(&rt::b(B::datetime_now, &[V::None], &[])?, &rt::b(B::datetime_timedelta, &[], &[("hours", if rt::truthy(&self::_uk_summer(&[V::None])?) { V::Int(1) } else { V::Int(0) })])?)?;
    return Ok({ let mut s287 = String::new(); s287.push_str("It is "); rt::push_str(&mut s287, &self::_clock(&[rt::getattr(&v_here, "hour")?, rt::getattr(&v_here, "minute")?])?); s287.push_str(" here, on the UK clock - if you are somewhere else your own clock is the one to trust."); V::from(s287) });
}
static SIG__the_clock_here: rt::Sig = rt::Sig { name: "_the_clock_here", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks where to stay rather than when, how much or whether to.
pub fn _asks_where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_asks = V::Undef;
    v_asks = { let o288 = rt::get(&{ let o290 = v_understood.clone(); if rt::truthy(&o290) { o290 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* asks */))?; if rt::truthy(&o288) { o288 } else { rt::k(K + 14).clone() } };
    return Ok(V::Bool(!{ let mut r291 = false;
    'g291: for x292 in rt::iter(&v_asks)? {
    let v_ask = x292;
    if rt::contains(&rt::g(n::G__NOT_WHERE_ASKS), &v_ask)? { r291 = true; break 'g291; }
    }
r291 }));
}
static SIG__asks_where: rt::Sig = rt::Sig { name: "_asks_where", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "Best area to stay in paris" - the three areas a city is worth splitting between.
pub fn _where_to_stay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_place = V::Undef;
    if !rt::truthy(&self::_asks_where(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_AREA)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    return Ok({ let mut s293 = String::new(); s293.push_str("Stay in "); rt::push_str(&mut s293, &rt::index(&rt::g(n::G_CITY_AREA), &v_place)?); s293.push_str("."); V::from(s293) });
}
static SIG__where_to_stay: rt::Sig = rt::Sig { name: "_where_to_stay", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a booking for the night, not an airport chore.
///
/// "Where should i stay near heathrow", "a hotel by the terminal", "where do i sleep before an
/// early flight" are the booking. A security queue, a lost bag and a coffee price name the same
/// airport and are not.
pub fn _a_night_near_the_airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o294 = rt::method(&{ let o296 = v_understood.clone(); if rt::truthy(&o296) { o296 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o294) { o294 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_STAY_ASK), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_night_near_the_airport: rt::Sig = rt::Sig { name: "_a_night_near_the_airport", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The paragraph for a town nobody has a card for, or nothing when a city is in the chat.
///
/// "We are thinking about tokyo in april" then "where should we stay" names no city in the
/// second line, and the city is what the person means: the row that reads it out of the
/// conversation answers with its three areas, and this paragraph must stand aside for it.
pub fn _a_town_stay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_AREA)])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_TOWN_STAY));
}
static SIG__a_town_stay: rt::Sig = rt::Sig { name: "_a_town_stay", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks where to stay, and names no city the table knows.
///
/// The city rows answer their own cities, so this paragraph stands down the moment one of them
/// is named: it is the answer for a town nobody has written a card for. It also stands down on a
/// line that asks when, how much or whether, because the same three words are in those lines.
pub fn _a_town_stay_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if { let mut r297 = false;
    'g297: for x298 in rt::iter(&{ let o299 = rt::get(&{ let o301 = v_understood.clone(); if rt::truthy(&o301) { o301 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* asks */))?; if rt::truthy(&o299) { o299 } else { rt::k(K + 14).clone() } })? {
    let v_ask = x298;
    if rt::contains(&rt::g(n::G__NOT_WHERE_ASKS), &v_ask)? { r297 = true; break 'g297; }
    }
r297 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_FLIGHT_WORD), "search", &[{ let o302 = rt::method(&{ let o304 = v_understood.clone(); if rt::truthy(&o304) { o304 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o302) { o302 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_CAR_NIGHT), "search", &[{ let o305 = rt::method(&{ let o307 = v_understood.clone(); if rt::truthy(&o307) { o307 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o305) { o305 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SHIFT_WORK), "search", &[{ let o308 = rt::method(&{ let o310 = v_understood.clone(); if rt::truthy(&o310) { o310 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o308) { o308 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_STAY_PLACE_ASK), "search", &[{ let o311 = rt::method(&{ let o313 = v_understood.clone(); if rt::truthy(&o313) { o313 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o311) { o311 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&self::_find_in(&[{ let o314 = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?; if rt::truthy(&o314) { o314 } else { rt::k(K + 0 /*  */).clone() } }, rt::g(n::G_CITY_AREA)])?)));
}
static SIG__a_town_stay_line: rt::Sig = rt::Sig { name: "_a_town_stay_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "What time is it in tokyo" - the clock there, or the difference to here.
pub fn _time_zone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_wide = V::Undef;
    let mut v_winter = V::Undef;
    let mut v_summer = V::Undef;
    let mut v_name = V::Undef;
    let mut v_size = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_given = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_minute = V::Undef;
    let mut v_there_given = V::Undef;
    let mut v_there = V::Undef;
    let mut v_here = V::Undef;
    let mut v_asked_how_far = V::Undef;
    let mut v_way = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 148).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_TIME_ZONES)])?;
    if rt::is_none(&v_place) {
        v_wide = self::_find_in(&[v_clean.clone(), rt::g(n::G_MULTI_ZONES)])?;
        if rt::is_none(&v_wide) {
            return Ok(V::None);
        }
        return Ok({ let mut s315 = String::new(); rt::push_str(&mut s315, &rt::method(&v_wide, "title", &[], &[])?); s315.push_str(" has more than one clock: "); rt::push_str(&mut s315, &rt::index(&rt::g(n::G_MULTI_ZONES), &v_wide)?); s315.push_str("."); V::from(s315) });
    }
    let w316 = rt::index(&rt::g(n::G_TIME_ZONES), &v_place)?;
    let u316 = rt::unpack(&w316, 2)?;
    v_winter = u316[0].clone();
    v_summer = u316[1].clone();
    v_name = rt::method(&v_place, "title", &[], &[])?;
    v_size = { static SIG: rt::Sig = rt::Sig { name: "size", params: &["hours"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_word = V::Undef;
    v_whole = rt::b(B::int, &[rt::b(B::abs, &[v_hours.clone()], &[])?], &[])?;
    v_word = rt::k(K + 149).clone();
    if !rt::eq(&rt::b(B::abs, &[v_hours.clone()], &[])?, &v_whole) {
        return Ok({ let mut s317 = String::new(); rt::push_str(&mut s317, &rt::index(&v_word, &rt::sub(&v_whole, &V::Int(1))?)?); s317.push_str(" and a half hours"); V::from(s317) });
    }
    return Ok(if rt::eq(&v_whole, &V::Int(1)) { { let mut s318 = String::new(); rt::push_str(&mut s318, &rt::index(&v_word, &rt::sub(&v_whole, &V::Int(1))?)?); s318.push_str(" hour"); V::from(s318) } } else { { let mut s319 = String::new(); rt::push_str(&mut s319, &rt::index(&v_word, &rt::sub(&v_whole, &V::Int(1))?)?); s319.push_str(" hours"); V::from(s319) } });
}) };
    v_gap = if rt::truthy(&self::_uk_summer(&[V::None])?) { v_summer.clone() } else { v_winter.clone() };
    v_given = rt::b(B::re_search, &[rt::k(K + 150 /* \\b(\\d{1,2})(?:[:.](\\d{2}))?\\s*(am|pm)\\b */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_given) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 151 /* \\bhere\\b */).clone(), v_clean.clone()], &[])?)) {
        v_hour = rt::add(&rt::rem(&rt::b(B::int, &[rt::method(&v_given, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(12))?, &if rt::eq_str(&rt::method(&v_given, "group", &[V::Int(3)], &[])?, "pm") { V::Int(12) } else { V::Int(0) })?;
        v_minute = rt::b(B::int, &[{ let o320 = rt::method(&v_given, "group", &[V::Int(2)], &[])?; if rt::truthy(&o320) { o320 } else { V::Int(0) } }], &[])?;
        v_there_given = self::_clock(&[rt::add(&v_hour, &rt::b(B::int, &[v_gap.clone()], &[])?)?, rt::add(&v_minute, &if rt::truthy(&rt::rem(&v_gap, &V::Int(1))?) { V::Int(30) } else { V::Int(0) })?])?;
        return Ok({ let mut s321 = String::new(); rt::push_str(&mut s321, &rt::method(&v_given, "group", &[V::Int(1)], &[])?); rt::push_str(&mut s321, &if rt::truthy(&rt::method(&v_given, "group", &[V::Int(2)], &[])?) { rt::add(rt::k(K + 93 /* : */), &rt::method(&v_given, "group", &[V::Int(2)], &[])?)? } else { rt::k(K + 0 /*  */).clone() }); rt::push_str(&mut s321, &rt::method(&v_given, "group", &[V::Int(3)], &[])?); s321.push_str(" here is "); rt::push_str(&mut s321, &v_there_given); s321.push_str(" in "); rt::push_str(&mut s321, &v_name); s321.push_str("."); V::from(s321) });
    }
    let w322 = self::_now_there(&[v_gap.clone()])?;
    let u322 = rt::unpack(&w322, 2)?;
    v_there = u322[0].clone();
    v_here = u322[1].clone();
    if (rt::eq(&v_winter, &V::Int(0)) && rt::eq(&v_summer, &V::Int(0))) {
        if rt::contains(rt::k(K + 152), &v_place)? {
            return Ok({ let mut s323 = String::new(); s323.push_str("It is "); rt::push_str(&mut s323, &v_here); s323.push_str(" here, and the same clock in the UK."); V::from(s323) });
        }
        return Ok({ let mut s324 = String::new(); rt::push_str(&mut s324, &v_name); s324.push_str(" runs on the same clock as the UK, so it is "); rt::push_str(&mut s324, &v_there); s324.push_str(" there now and "); rt::push_str(&mut s324, &v_here); s324.push_str(" here."); V::from(s324) });
    }
    v_asked_how_far = rt::b(B::re_search, &[rt::k(K + 153 /* hours|difference|ahead|behind|zone */).clone(), v_clean.clone()], &[])?;
    if rt::eq(&v_winter, &v_summer) {
        if rt::truthy(&v_asked_how_far) {
            return Ok({ let mut s325 = String::new(); rt::push_str(&mut s325, &v_name); s325.push_str(" is "); rt::push_str(&mut s325, &rt::call(&v_size.clone(), &[v_winter.clone()], &[])?); s325.push_str(" "); rt::push_str(&mut s325, &if rt::gt(&v_winter, &V::Int(0))? { rt::k(K + 154 /* ahead of */).clone() } else { rt::k(K + 155 /* behind */).clone() }); s325.push_str(" the UK all year, so it is "); rt::push_str(&mut s325, &v_there); s325.push_str(" there now and "); rt::push_str(&mut s325, &v_here); s325.push_str(" here."); V::from(s325) });
        }
        return Ok({ let mut s326 = String::new(); s326.push_str("It is "); rt::push_str(&mut s326, &v_there); s326.push_str(" in "); rt::push_str(&mut s326, &v_name); s326.push_str(" now, and "); rt::push_str(&mut s326, &v_here); s326.push_str(" here."); V::from(s326) });
    }
    if rt::truthy(&v_asked_how_far) {
        return Ok({ let mut s327 = String::new(); rt::push_str(&mut s327, &v_name); s327.push_str(" is "); rt::push_str(&mut s327, &rt::call(&v_size.clone(), &[v_winter.clone()], &[])?); s327.push_str(" ahead of the UK in winter and "); rt::push_str(&mut s327, &rt::call(&v_size.clone(), &[v_summer.clone()], &[])?); s327.push_str(" in summer, because its clocks do not move when ours do: it is "); rt::push_str(&mut s327, &v_there); s327.push_str(" there now and "); rt::push_str(&mut s327, &v_here); s327.push_str(" here."); V::from(s327) });
    }
    v_way = if rt::gt(&v_winter, &V::Int(0))? { rt::k(K + 154 /* ahead of */).clone() } else { rt::k(K + 155 /* behind */).clone() };
    return Ok({ let mut s328 = String::new(); s328.push_str("It is "); rt::push_str(&mut s328, &v_there); s328.push_str(" in "); rt::push_str(&mut s328, &v_name); s328.push_str(" now, and "); rt::push_str(&mut s328, &v_here); s328.push_str(" here: "); rt::push_str(&mut s328, &v_name); s328.push_str(" is "); rt::push_str(&mut s328, &if rt::truthy(&self::_uk_summer(&[V::None])?) { rt::call(&v_size.clone(), &[v_summer.clone()], &[])? } else { rt::call(&v_size.clone(), &[v_winter.clone()], &[])? }); s328.push_str(" "); rt::push_str(&mut s328, &v_way); s328.push_str(" us at the moment."); V::from(s328) });
}
static SIG__time_zone: rt::Sig = rt::Sig { name: "_time_zone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The month of the trip they said they are taking, when they gave one.
pub fn _plan_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_mine = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_name = V::Undef;
    v_mine = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* user */))? } else { V::None };
    v_plan = rt::lower(&rt::str(&{ let o329 = rt::get(&{ let o331 = v_mine.clone(); if rt::truthy(&o331) { o331 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* plan */))?; if rt::truthy(&o329) { o329 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l333: for x332 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MONTHS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x332;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 26 /* \\b */), &v_name)?, rt::k(K + 26 /* \\b */))?, v_plan.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G__LONG_MONTH), &rt::sub(&rt::index(&rt::g(n::G_MONTHS), &v_name)?, &V::Int(1))?)?);
        }
    }
    return Ok(V::None);
}
static SIG__plan_month: rt::Sig = rt::Sig { name: "_plan_month", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How far ahead to book, dated to the trip when the chat knows the month.
///
/// "six to eight weeks ahead" is the answer to the booking question; a trip in May is booked by
/// March, so the plan they gave turns the general window into the date it means for them.
pub fn _when_to_book(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_window = V::Undef;
    let mut v_month = V::Undef;
    let mut v_earlier = V::Undef;
    v_window = rt::k(K + 156).clone();
    v_month = self::_plan_month(&[v_memory.clone()])?;
    if !rt::truthy(&v_month) {
        return Ok(rt::add(&rt::add(rt::k(K + 157 /* Book  */), &v_window)?, rt::k(K + 53 /* . */))?);
    }
    v_earlier = rt::index(&rt::g(n::G__LONG_MONTH), &rt::rem(&rt::sub(&rt::index(&rt::g(n::G_MONTHS), &v_month)?, &V::Int(3))?, &V::Int(12))?)?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 158 /* For a trip in  */), &rt::method(&v_month, "title", &[], &[])?)?, rt::k(K + 159 /* , book by mid- */))?, &rt::method(&v_earlier, "title", &[], &[])?)?, rt::k(K + 160 /* :  */))?, &v_window)?, rt::k(K + 53 /* . */))?);
}
static SIG__when_to_book: rt::Sig = rt::Sig { name: "_when_to_book", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _best_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let mut v_place = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__WORTH_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::any, &[self::_time_terms(&[v_clean.clone(), V::Bool(true)])?], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BOOK_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BOOK_NOT_THE_TRIP), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_when_to_book(&[v_memory.clone()])?);
    }
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_WHEN_TO_GO)])?;
    if rt::truthy(&v_city) {
        return Ok({ let mut s334 = String::new(); s334.push_str("For "); rt::push_str(&mut s334, &rt::method(&v_city, "title", &[], &[])?); s334.push_str(": "); rt::push_str(&mut s334, &rt::index(&rt::g(n::G_WHEN_TO_GO), &v_city)?); V::from(s334) });
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_BEST_TIME)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    return Ok({ let mut s335 = String::new(); s335.push_str("For "); rt::push_str(&mut s335, &rt::method(&v_place, "title", &[], &[])?); s335.push_str(": "); rt::push_str(&mut s335, &rt::index(&rt::g(n::G_BEST_TIME), &v_place)?); V::from(s335) });
}
static SIG__best_time: rt::Sig = rt::Sig { name: "_best_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The name in a sentence: "In Cornwall", "In the Peak District", "On the Isle of Wight".
pub fn _region_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_region = a[0].clone();
    let mut v_named = V::Undef;
    v_named = rt::get(&rt::g(n::G_REGION_NAMES), &v_region)?;
    if rt::truthy(&v_named) {
        return Ok(if rt::truthy(&rt::method(&v_named, "startswith", &[rt::k(K + 161 /* on */).clone()], &[])?) { rt::add(&rt::method(&rt::index(&v_named, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?)? } else { { let mut s336 = String::new(); s336.push_str("In "); rt::push_str(&mut s336, &v_named); V::from(s336) } });
    }
    return Ok({ let mut s337 = String::new(); s337.push_str("In "); rt::push_str(&mut s337, &rt::method(&v_region, "title", &[], &[])?); V::from(s337) });
}
static SIG__region_lead: rt::Sig = rt::Sig { name: "_region_lead", params: &["region"], positional: 1, vararg: false, kwarg: false };

/// What there is to do in a named region, or the beach answer when that is the ask.
pub fn _region_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    let mut v_region = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o338 = rt::get(&{ let o340 = v_understood.clone(); if rt::truthy(&o340) { o340 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o338) { o338 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r341 = false;
    'g341: for x342 in rt::iter(&rt::g(n::G_MONTHS))? {
    let v_name = x342;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_clean.clone()], &[])?) { r341 = true; break 'g341; }
    }
r341 } {
        return Ok(V::None);
    }
    v_named = self::_find_in(&[v_clean.clone(), rt::g(n::G_REGION_PLACES)])?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_region = rt::index(&rt::g(n::G_REGION_PLACES), &v_named)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_BEACH), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::get(&rt::g(n::G_REGION_BEACHES), &v_region)?);
    }
    return Ok({ let mut s343 = String::new(); rt::push_str(&mut s343, &self::_region_lead(&[v_region.clone()])?); s343.push_str(": "); rt::push_str(&mut s343, &rt::index(&rt::g(n::G_REGION_DAYS), &v_region)?); V::from(s343) });
}
static SIG__region_days: rt::Sig = rt::Sig { name: "_region_days", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _arriving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o344 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 0 /*  */).clone() } })?;
    if ({ let mut r345 = false;
    'g345: for x346 in rt::iter(&rt::g(n::G__FARES_ASK))? {
    let v_w = x346;
    if rt::contains(&v_clean, &v_w)? { r345 = true; break 'g345; }
    }
r345 } && !{ let mut r347 = false;
    'g347: for x348 in rt::iter(&rt::g(n::G__FARES_GOING_SOMEWHERE))? {
    let v_w = x348;
    if rt::contains(&v_clean, &v_w)? { r347 = true; break 'g347; }
    }
r347 }) {
        return Ok(V::None);
    }
    if (rt::contains(&v_clean, rt::k(K + 162 /* airport */))? || rt::contains(&v_clean, rt::k(K + 86 /* flight */))? || rt::contains(&v_clean, rt::k(K + 163 /* fly */))?) {
        return Ok(V::None);
    }
    if { let mut r349 = false;
    'g349: for x350 in rt::iter(&rt::g(n::G__ARRIVAL_FARE_ASK))? {
    let v_k = x350;
    if rt::contains(&v_clean, &v_k)? { r349 = true; break 'g349; }
    }
r349 } {
        return Ok(rt::g(n::G__ARRIVAL_FARE));
    }
    if { let mut r351 = false;
    'g351: for x352 in rt::iter(&rt::g(n::G__ARRIVAL_PICK))? {
    let v_k = x352;
    if rt::contains(&v_clean, &v_k)? { r351 = true; break 'g351; }
    }
r351 } {
        return Ok(rt::g(n::G__ARRIVAL_PICK_NOTE));
    }
    if { let mut r353 = false;
    'g353: for x354 in rt::iter(&rt::g(n::G__ARRIVAL_ABOUT))? {
    let v_k = x354;
    if rt::contains(&v_clean, &v_k)? { r353 = true; break 'g353; }
    }
r353 } {
        return Ok(rt::g(n::G__ARRIVAL_ABOUT_NOTE));
    }
    if { let mut r355 = false;
    'g355: for x356 in rt::iter(&rt::g(n::G__ARRIVAL_LATE))? {
    let v_k = x356;
    if rt::contains(&v_clean, &v_k)? { r355 = true; break 'g355; }
    }
r355 } {
        return Ok(rt::g(n::G__ARRIVAL_LATE_NOTE));
    }
    return Ok(rt::g(n::G__ARRIVAL_TOWN));
}
static SIG__arriving: rt::Sig = rt::Sig { name: "_arriving", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An airport question with no airport named: the method, by the shape of the ask.
pub fn _airport_without_a_city(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l357: Vec<V> = Vec::new();
    for x358 in rt::iter(&{ let o359 = rt::get(&v_understood, rt::k(K + 12 /* words */))?; if rt::truthy(&o359) { o359 } else { rt::k(K + 14).clone() } })? {
    let v_word = x358;
    l357.push(rt::lower(&rt::str(&v_word))?);
    }
l357 });
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &["options"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    return Ok(V::Bool({ let mut r360 = false;
    'g360: for x361 in rt::iter(&v_options)? {
    let v_option = x361;
    if (rt::contains(&v_words, &v_option)? || rt::contains(&v_text, &v_option)?) { r360 = true; break 'g360; }
    }
r360 }));
}) };
    if (rt::contains(&v_text, rt::k(K + 164 /* to the airport */))? || rt::contains(&v_text, rt::k(K + 165 /* to the terminal */))?) {
        if !rt::contains(&v_text, rt::k(K + 166 /* from the airport */))? {
            return Ok(V::None);
        }
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__AIRPORT_PORT)], &[])?) {
        return Ok(rt::g(n::G__AIRPORT_PORT_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__AIRPORT_HOTEL)], &[])?) {
        return Ok(rt::g(n::G__AIRPORT_HOTEL_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__AIRPORT_CHEAPEST)], &[])?) {
        return Ok(rt::g(n::G__AIRPORT_CHEAPEST_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__AIRPORT_TRAIN)], &[])?) {
        return Ok(rt::g(n::G__AIRPORT_TRAIN_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__AIRPORT_FASTEST)], &[])?) {
        return Ok(rt::g(n::G__AIRPORT_FASTEST_REPLY));
    }
    return Ok(rt::g(n::G__AIRPORT_WAY_IN));
}
static SIG__airport_without_a_city: rt::Sig = rt::Sig { name: "_airport_without_a_city", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_general = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_AIRPORT_TRANSFER)])?;
    if (!rt::truthy(&v_place) && rt::contains(&v_clean, rt::k(K + 162 /* airport */))?) {
        'l363: for x362 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_AIRPORT_TRANSFER)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
            v_name = x362;
            if rt::contains(&v_clean, &rt::method(&v_name, "replace", &[rt::k(K + 167 /*  airport */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)? {
                v_place = v_name.clone();
                break 'l363;
            }
        }
    }
    if !rt::truthy(&v_place) {
        return Ok(if rt::truthy(&v_general) { self::_airport_without_a_city(&[v_understood.clone()])? } else { V::None });
    }
    return Ok({ let mut s364 = String::new(); s364.push_str("From "); rt::push_str(&mut s364, &rt::method(&v_place, "title", &[], &[])?); s364.push_str(": "); rt::push_str(&mut s364, &rt::index(&rt::g(n::G_AIRPORT_TRANSFER), &v_place)?); V::from(s364) });
}
static SIG__airport: rt::Sig = rt::Sig { name: "_airport", params: &["memory", "understood", "general"], positional: 3, vararg: false, kwarg: false };

/// What a cab costs at a named airport is the transfer note's answer; the warning is the rest.
///
/// "how much is a taxi from Dublin airport to the centre" is a price question about a city whose
/// bus and taxi fares are known, so it takes that note; "is a taxi from the airport expensive"
/// names no city, and the warning about ranks and meters is all there is to say.
pub fn _taxi_abroad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o365 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o365) { o365 } else { rt::k(K + 0 /*  */).clone() } };
    if { let mut r366 = false;
    'g366: for x367 in rt::iter(&rt::g(n::G__TAXI_TROUBLE))? {
    let v_word = x367;
    if rt::contains(&v_clean, &v_word)? { r366 = true; break 'g366; }
    }
r366 } {
        return Ok(rt::g(n::G__TAXI_WARNING));
    }
    return Ok({ let o368 = self::_airport(&[v_memory.clone(), v_understood.clone(), V::Bool(false)])?; if rt::truthy(&o368) { o368 } else { rt::g(n::G__TAXI_WARNING) } });
}
static SIG__taxi_abroad: rt::Sig = rt::Sig { name: "_taxi_abroad", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "what airport is closest to Lisbon": the airport by name, then the way in.
pub fn _city_airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_city = V::Undef;
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_AIRPORT_NAME)])?;
    if !rt::truthy(&v_city) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_AIRPORT_NAME), &v_city)?);
}
static SIG__city_airport: rt::Sig = rt::Sig { name: "_city_airport", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The places a route line names, longest name first so "amalfi coast" is not "amalfi".
pub fn _two_places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_names = V::Undef;
    v_names = rt::b(B::sorted, &[V::set({ let mut t369 = rt::Set::default();
    for x370 in rt::iter(&rt::g(n::G_ROUTE_BETWEEN))? {
    let v_pair = x370;
    for x371 in rt::iter(&v_pair)? {
    let v_name = x371;
    let y369 = v_name.clone();
    rt::set_put(&mut t369, y369)?;
    }
    }
t369 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?;
    return Ok(V::list({ let mut l372: Vec<V> = Vec::new();
    for x373 in rt::iter(&v_names)? {
    let v_name = x373;
    if !rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_clean.clone()], &[])?) { continue; }
    l372.push(v_name.clone());
    }
l372 }));
}
static SIG__two_places: rt::Sig = rt::Sig { name: "_two_places", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A journey between two named places: the pair is the key, either order.
pub fn _route_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_pair = V::Undef;
    v_names = self::_two_places(&[rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?])?;
    'l375: for x374 in rt::iter(&v_names)? {
        v_first = x374;
        'l377: for x376 in rt::iter(&v_names)? {
            v_second = x376;
            if rt::eq(&v_first, &v_second) {
                continue 'l377;
            }
            'l379: for x378 in rt::iter(&V::tuple(vec![V::tuple(vec![v_first.clone(), v_second.clone()]), V::tuple(vec![v_second.clone(), v_first.clone()])]))? {
                v_pair = x378;
                if rt::contains(&rt::g(n::G_ROUTE_BETWEEN), &v_pair)? {
                    return Ok(rt::index(&rt::g(n::G_ROUTE_BETWEEN), &v_pair)?);
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__route_between: rt::Sig = rt::Sig { name: "_route_between", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// One place named and no starting point: the way in rather than a comparison.
pub fn _get_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    'l381: for x380 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_GET_TO)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_place = x380;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, v_clean.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_GET_TO), &v_place)?);
        }
    }
    return Ok(V::None);
}
static SIG__get_to: rt::Sig = rt::Sig { name: "_get_to", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _site_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_site = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    'l383: for x382 in rt::iter(&rt::g(n::G_SITE_WORDS))? {
        v_site = x382;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_site.clone()], &[])?)?, v_clean.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_SITE_NOTES), &rt::method(&rt::g(n::G_SITE_ALIASES), "get", &[v_site.clone(), v_site.clone()], &[])?)?);
        }
    }
    return Ok(V::None);
}
static SIG__site_note: rt::Sig = rt::Sig { name: "_site_note", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _day_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_city = V::Undef;
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_DAY_TRIPS)])?;
    if !rt::truthy(&v_city) {
        return Ok(V::None);
    }
    return Ok({ let mut s384 = String::new(); s384.push_str("Day trips from "); rt::push_str(&mut s384, &rt::method(&v_city, "title", &[], &[])?); s384.push_str(": "); rt::push_str(&mut s384, &rt::index(&rt::g(n::G_DAY_TRIPS), &v_city)?); V::from(s384) });
}
static SIG__day_trip: rt::Sig = rt::Sig { name: "_day_trip", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The day-trip line split at its commas and its "and", but never inside a bracket.
///
/// Each place in the line is one clause ("Sintra for the palaces (40 minutes by train)"), and a
/// clause is what a person who names that place is answered with. Splitting on every comma cut
/// through the bracket when a place's own directions had one in it - "Obidos for the walled town
/// (an hour by bus from Lisbon's Campo Grande, and no train goes there)" became "and no train
/// goes there)" - so a bracket is read as one word of the clause it belongs to. An "and" only
/// starts a new place when a place name follows it, which keeps "Oxford and Cambridge" together
/// as one clause with one time.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_depth = V::Undef;
    let mut v_text = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_join = V::Undef;
    let mut v_after = V::Undef;
    let mut v_tidy = V::Undef;
    let p385_0 = V::list(vec![]);
    let p385_1 = rt::k(K + 0 /*  */).clone();
    let p385_2 = V::Int(0);
    v_pieces = p385_0;
    v_piece = p385_1;
    v_depth = p385_2;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &v_line)?, rt::k(K + 2 /*   */))?;
    v_at = V::Int(0);
    'l386: loop {
        if !rt::lt(&v_at, &V::int(rt::len(&v_text)?))? { break 'l386; }
        v_word = rt::index(&v_text, &v_at)?;
        let z387 = rt::sub(&V::Bool(rt::eq_str(&v_word, "(")), &V::Bool(rt::eq_str(&v_word, ")")))?;
        rt::iadd(&mut v_depth, &z387)?;
        if (rt::eq_str(&v_word, ",") && rt::le(&v_depth, &V::Int(0))?) {
            let _ = rt::method(&v_pieces, "append", &[v_piece.clone()], &[])?;
            v_piece = rt::k(K + 0 /*  */).clone();
            let z388 = V::Int(1);
            rt::iadd(&mut v_at, &z388)?;
            continue 'l386;
        }
        v_join = rt::lower(&rt::slice(&v_text, &v_at, &rt::add(&v_at, &V::Int(5))?, &V::None)?)?;
        if (rt::eq_str(&v_join, " and ") && rt::le(&v_depth, &V::Int(0))?) {
            v_after = rt::lower(&rt::method(&rt::slice(&v_text, &rt::add(&v_at, &V::Int(5))?, &rt::add(&v_at, &V::Int(30))?, &V::None)?, "strip", &[rt::k(K + 171 /*  , */).clone()], &[])?)?;
            v_after = rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&rt::split(&v_after)?, &V::None, &V::Int(2), &V::None)?], &[])?;
            if { let mut r389 = false;
            'g389: for x390 in rt::iter(&rt::g(n::G_DAY_TRIP_PLACES))? {
            let v_name = x390;
            if (rt::eq(&v_after, &v_name) || rt::truthy(&rt::method(&v_after, "startswith", &[rt::add(&v_name, rt::k(K + 2 /*   */))?], &[])?)) { r389 = true; break 'g389; }
            }
r389 } {
                let _ = rt::method(&v_pieces, "append", &[v_piece.clone()], &[])?;
                v_piece = rt::k(K + 0 /*  */).clone();
                let z391 = V::Int(5);
                rt::iadd(&mut v_at, &z391)?;
                continue 'l386;
            }
        }
        let z392 = v_word.clone();
        rt::iadd(&mut v_piece, &z392)?;
        let z393 = V::Int(1);
        rt::iadd(&mut v_at, &z393)?;
    }
    let _ = rt::method(&v_pieces, "append", &[v_piece.clone()], &[])?;
    v_tidy = V::list(vec![]);
    'l395: for x394 in rt::iter(&v_pieces)? {
        v_piece = x394;
        v_piece = rt::method(&rt::b(B::re_sub, &[rt::k(K + 172 /* ^\\s*(?:and|plus)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_piece.clone()], &[])?, "strip", &[rt::k(K + 171 /*  , */).clone()], &[])?;
        if rt::truthy(&v_piece) {
            let _ = rt::method(&v_tidy, "append", &[v_piece.clone()], &[])?;
        }
    }
    return Ok(v_tidy.clone());
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The clause of a day-trip line about one place, with the words that explain it.
///
/// A place can be named with nothing after it ("Oxford and Cambridge (about an hour)" was one
/// clause before the "and" was split on), so the clause grows to the next piece until it holds
/// what the place is for or how far it is - otherwise the answer to "is oxford worth it" is
/// "From London: Oxford", which says nothing at all.
pub fn _day_trip_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_pieces = V::Undef;
    let mut v_place_at = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_said = V::Undef;
    let mut v_more = V::Undef;
    v_pieces = self::_clauses(&[v_line.clone()])?;
    'l397: for x396 in rt::iter(&rt::b(B::enumerate, &[v_pieces.clone()], &[])?)? {
        let w398 = x396;
        let u398 = rt::unpack(&w398, 2)?;
        v_place_at = u398[0].clone();
        v_piece = u398[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, rt::k(K + 32 /* (?![a-z]) */))?, rt::lower(&v_piece)?], &[])?) {
            continue 'l397;
        }
        v_said = v_piece.clone();
        'l400: for x399 in rt::iter(&rt::slice(&v_pieces, &rt::add(&v_place_at, &V::Int(1))?, &V::None, &V::None)?)? {
            v_more = x399;
            if (rt::contains(&rt::lower(&v_said)?, rt::k(K + 173 /*  for  */))? || rt::contains(&v_said, rt::k(K + 168 /* ( */))?) {
                break 'l400;
            }
            let z401 = rt::add(rt::k(K + 170 /*  and  */), &v_more)?;
            rt::iadd(&mut v_said, &z401)?;
        }
        return Ok(v_said.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__day_trip_clause: rt::Sig = rt::Sig { name: "_day_trip_clause", params: &["line", "place"], positional: 2, vararg: false, kwarg: false };

/// The day trip the last turn or two was about, for the follow-up that does not repeat it.
///
/// "and how do we get there" and "is it worth it then" are about the place the turn before
/// named; the place itself is only in that line, not in this one.
pub fn _place_named_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_place = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l403: for x402 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x402;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l403;
        }
        v_place = self::_find_in(&[rt::lower(&rt::str(&{ let o404 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o404) { o404 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::g(n::G_DAY_TRIP_PLACES)])?;
        if rt::truthy(&v_place) {
            return Ok(v_place.clone());
        }
    }
    return Ok(V::None);
}
static SIG__place_named_in_the_chat: rt::Sig = rt::Sig { name: "_place_named_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The one day trip the line names, and what it costs them in time.
///
/// "is sintra worth it" is about Sintra, not about Lisbon: the clause the city's line already
/// has says what it is for and how far it is, and the advice after it is the part that changes
/// the day ("Buy the train ticket at the machine and go before 9am"). Nothing here calls a place
/// worth it in someone else's taste - it says what the visit costs in time, so they can decide.
pub fn _day_trip_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_way = V::Undef;
    let mut v_place = V::Undef;
    let mut v_city = V::Undef;
    let mut v_in_hand = V::Undef;
    let mut v_first = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_how_long = V::Undef;
    let mut v_journey = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_way = rt::b(B::re_search, &[rt::k(K + 174).clone(), v_clean.clone()], &[])?;
    v_place = self::_find_in(&[v_clean.clone(), rt::g(n::G_DAY_TRIP_PLACES)])?;
    if (!rt::truthy(&v_place) && rt::truthy(&v_way)) {
        v_place = self::_place_named_in_the_chat(&[v_memory.clone()])?;
    }
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    v_city = rt::index(&rt::g(n::G_DAY_TRIP_PLACES), &v_place)?;
    v_in_hand = { let o405 = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITIES)])?; if rt::truthy(&o405) { o405 } else { self::_place_in_the_plan(&[v_memory.clone(), rt::g(n::G_CITIES)])? } };
    if (rt::truthy(&v_in_hand) && !rt::eq(&v_in_hand, &v_city)) {
        return Ok(V::None);
    }
    let w406 = rt::method(&rt::index(&rt::g(n::G_DAY_TRIPS), &v_city)?, "partition", &[rt::k(K + 59 /* .  */).clone()], &[])?;
    let u406 = rt::unpack(&w406, 3)?;
    v_first = u406[0].clone();
    v__ = u406[1].clone();
    v_rest = u406[2].clone();
    v_clause = self::_day_trip_clause(&[v_first.clone(), v_place.clone()])?;
    if !rt::truthy(&v_clause) {
        return Ok(V::None);
    }
    v_how_long = rt::b(B::re_search, &[rt::k(K + 175 /* \\(([^)]*)\\) */).clone(), v_clause.clone()], &[])?;
    if (rt::truthy(&v_way) && !rt::truthy(&v_how_long)) {
        return Ok(self::_without_the_season(&[{ let mut s407 = String::new(); s407.push_str("Day trips from "); rt::push_str(&mut s407, &rt::method(&v_city, "title", &[], &[])?); s407.push_str(": "); rt::push_str(&mut s407, &rt::index(&rt::g(n::G_DAY_TRIPS), &v_city)?); V::from(s407) }, self::_when_said(&[v_memory.clone(), v_understood.clone()])?])?);
    }
    if rt::truthy(&v_way) {
        v_journey = rt::strip(&rt::index(&rt::method(&rt::method(&v_how_long, "group", &[V::Int(1)], &[])?, "split", &[rt::k(K + 43 /* , */).clone()], &[])?, &V::Int(0))?)?;
        if rt::contains(&rt::lower(&v_journey)?, rt::k(K + 176 /*  from  */))? {
            v_said = { let mut s408 = String::new(); rt::push_str(&mut s408, &rt::method(&v_place, "title", &[], &[])?); s408.push_str(": "); rt::push_str(&mut s408, &v_journey); s408.push_str("."); V::from(s408) };
        } else {
            v_said = { let mut s409 = String::new(); rt::push_str(&mut s409, &rt::method(&v_place, "title", &[], &[])?); s409.push_str(": "); rt::push_str(&mut s409, &v_journey); s409.push_str(" from "); rt::push_str(&mut s409, &rt::method(&v_city, "title", &[], &[])?); s409.push_str("."); V::from(s409) };
        }
    } else {
        v_said = { let mut s410 = String::new(); s410.push_str("Day trips from "); rt::push_str(&mut s410, &rt::method(&v_city, "title", &[], &[])?); s410.push_str(": "); rt::push_str(&mut s410, &v_clause); s410.push_str("."); V::from(s410) };
    }
    if (rt::truthy(&v_rest) && !rt::truthy(&v_way) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 177 /* \\b(bus|coach|car|drive|ferry)\\b */).clone(), v_clause.clone()], &[])?)) {
        let z411 = rt::add(rt::k(K + 2 /*   */), &v_rest)?;
        rt::iadd(&mut v_said, &z411)?;
    }
    return Ok(self::_without_the_season(&[v_said.clone(), self::_when_said(&[v_memory.clone(), v_understood.clone()])?])?);
}
static SIG__day_trip_place: rt::Sig = rt::Sig { name: "_day_trip_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _transit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let mut v_tell = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if { let mut r412 = false;
    'g412: for x413 in rt::iter(&rt::g(n::G__TRANSIT_NOT))? {
    let v_word = x413;
    if rt::contains(&v_clean, &v_word)? { r412 = true; break 'g412; }
    }
r412 } {
        return Ok(V::None);
    }
    if (!{ let mut r414 = false;
    'g414: for x415 in rt::iter(&rt::g(n::G__TRANSIT_WORDS))? {
    let v_word = x415;
    if rt::contains(&v_clean, &v_word)? { r414 = true; break 'g414; }
    }
r414 } && !rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_TRANSIT_CARDS)])?)) {
        return Ok(V::None);
    }
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_TRANSIT)])?;
    if !rt::truthy(&v_city) {
        v_city = self::_place_in_the_plan(&[v_memory.clone(), rt::g(n::G_CITY_TRANSIT)])?;
    }
    if !rt::truthy(&v_city) {
        v_city = self::_find_in(&[v_clean.clone(), rt::g(n::G_TRANSIT_CARDS)])?;
        v_city = if rt::truthy(&v_city) { rt::index(&rt::g(n::G_TRANSIT_CARDS), &v_city)? } else { V::None };
    }
    if !rt::truthy(&v_city) {
        v_tell = self::_find_in(&[v_clean.clone(), rt::g(n::G_CITY_TELLS)])?;
        v_city = if rt::truthy(&v_tell) { rt::index(&rt::g(n::G_CITY_TELLS), &v_tell)? } else { V::None };
    }
    if (!rt::truthy(&v_city) || !rt::contains(&rt::g(n::G_CITY_TRANSIT), &v_city)?) {
        if rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CARD_WORDS)])?) {
            return Ok(rt::g(n::G_GENERAL_CARD));
        }
        return Ok(V::None);
    }
    return Ok({ let mut s416 = String::new(); s416.push_str("In "); rt::push_str(&mut s416, &rt::method(&v_city, "title", &[], &[])?); s416.push_str(": "); rt::push_str(&mut s416, &rt::index(&rt::g(n::G_CITY_TRANSIT), &v_city)?); V::from(s416) });
}
static SIG__transit: rt::Sig = rt::Sig { name: "_transit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the guide for this city is already in the conversation.
///
/// A chat can leave the plan for several turns and come back to it ("what about a day trip",
/// then "is sintra worth it"): the guide was given before the digression, so the next Lisbon
/// line wants the day trips, not the same paragraph. The mark is the guide's own opening
/// sentence, not "In {city}:", because the transport card and the airport note begin that way
/// too - a chat that has only had the metro card has not been round the city yet.
pub fn _already_guided(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_city = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_guide = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = { let o417 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o417) { o417 } else { V::list(vec![]) } };
    v_guide = rt::lower(&rt::slice(&{ let o418 = rt::get(&rt::g(n::G_CITIES), &v_city)?; if rt::truthy(&o418) { o418 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &V::Int(40), &V::None)?)?;
    'l420: for x419 in rt::iter(&v_turns)? {
        v_turn = x419;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l420;
        }
        if (rt::truthy(&v_guide) && rt::contains(&rt::lower(&{ let o421 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o421) { o421 } else { rt::k(K + 0 /*  */).clone() } })?, &v_guide)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_guided: rt::Sig = rt::Sig { name: "_already_guided", params: &["memory", "city"], positional: 2, vararg: false, kwarg: false };

/// True when an earlier line asked this city's guide and the guide answered it.
///
/// A person who types the same question twice wants the same answer, not the day trips. A new
/// ask after a digression ("what should we do in lisbon" after a day-trip question) has no
/// earlier guide ask behind it, so it still gets the next thing.
pub fn _asked_for_the_guide_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_city = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_body = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_body = rt::lower(&rt::slice(&{ let o422 = rt::get(&rt::g(n::G_CITIES), &v_city)?; if rt::truthy(&o422) { o422 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &V::Int(40), &V::None)?)?;
    'l425: for x423 in rt::iter(&{ let o424 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o424) { o424 } else { V::list(vec![]) } })? {
        v_turn = x423;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l425;
        }
        v_said = rt::lower(&{ let o426 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o426) { o426 } else { rt::k(K + 0 /*  */).clone() } })?;
        if !rt::truthy(&v_said) {
            continue 'l425;
        }
        if !rt::eq(&self::_find_in(&[v_said.clone(), rt::g(n::G_CITIES)])?, &v_city) {
            continue 'l425;
        }
        if (rt::truthy(&v_body) && rt::contains(&rt::lower(&{ let o427 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o427) { o427 } else { rt::k(K + 0 /*  */).clone() } })?, &v_body)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asked_for_the_guide_before: rt::Sig = rt::Sig { name: "_asked_for_the_guide_before", params: &["memory", "city", "clean"], positional: 3, vararg: false, kwarg: false };

/// True when the guide in this chat answered a question, not a statement naming the trip.
///
/// "im going to edinburgh in june" takes the guide because naming the trip is enough to want it,
/// but it did not ask for it. The sightseeing question after it ("what should i see") is new, so
/// it wants what comes after the guide, not the guide again under "same as before". Only a line
/// that asked (a question word or a question mark) counts as having asked.
pub fn _guided_off_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_city = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_body = rt::lower(&rt::slice(&{ let o428 = rt::get(&rt::g(n::G_CITIES), &v_city)?; if rt::truthy(&o428) { o428 } else { rt::k(K + 0 /*  */).clone() } }, &V::None, &V::Int(40), &V::None)?)?;
    'l431: for x429 in rt::iter(&{ let o430 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o430) { o430 } else { V::list(vec![]) } })? {
        v_turn = x429;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l431;
        }
        v_said = rt::strip(&rt::lower(&{ let o432 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o432) { o432 } else { rt::k(K + 0 /*  */).clone() } })?)?;
        if (!rt::truthy(&v_said) || !rt::eq(&self::_find_in(&[v_said.clone(), rt::g(n::G_CITIES)])?, &v_city)) {
            continue 'l431;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G__A_QUESTION_OPENS), "match", &[v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 42 /* ? */))?) {
            continue 'l431;
        }
        if (rt::truthy(&v_body) && rt::contains(&rt::lower(&{ let o433 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o433) { o433 } else { rt::k(K + 0 /*  */).clone() } })?, &v_body)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__guided_off_a_question: rt::Sig = rt::Sig { name: "_guided_off_a_question", params: &["memory", "city"], positional: 2, vararg: false, kwarg: false };

/// The part of the guide about the thing they named, or None when they named no part.
pub fn _detail_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_city = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    v_words = rt::b(B::set, &[rt::split(&v_clean)?], &[])?;
    if (rt::meets(&v_words, &rt::g(n::G__EATING_WORDS))? && rt::contains(&rt::g(n::G_CHEAP_EATS), &v_city)?) {
        return Ok(rt::index(&rt::g(n::G_CHEAP_EATS), &v_city)?);
    }
    'l435: for x434 in rt::iter(&rt::g(n::G_DETAIL_PARTS))? {
        let w436 = x434;
        let u436 = rt::unpack(&w436, 2)?;
        v_asked = u436[0].clone();
        v_said = u436[1].clone();
        if !rt::truthy(&rt::sub(&rt::bit_and(&v_words, &rt::b(B::set, &[v_asked.clone()], &[])?)?, &rt::g(n::G_ASKING_ONLY))?) {
            continue 'l435;
        }
        'l438: for x437 in rt::iter(&rt::method(&rt::index(&rt::g(n::G_CITIES), &v_city)?, "split", &[rt::k(K + 59 /* .  */).clone()], &[])?)? {
            v_sentence = x437;
            if rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_sentence)?)?], &[])?, &rt::b(B::set, &[v_said.clone()], &[])?)? {
                v_sentence = rt::method(&v_sentence, "rstrip", &[rt::k(K + 53 /* . */).clone()], &[])?;
                return Ok({ let mut s439 = String::new(); s439.push_str("In "); rt::push_str(&mut s439, &rt::method(&v_city, "title", &[], &[])?); s439.push_str(": "); rt::push_str(&mut s439, &v_sentence); s439.push_str("."); V::from(s439) });
            }
        }
    }
    return Ok(V::None);
}
static SIG__detail_line: rt::Sig = rt::Sig { name: "_detail_line", params: &["city", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the answer in hand is a city guide whose list of places it opens with.
pub fn a_city_card_is_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_card = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G__IN_A_CITY), "match", &[rt::str(&{ let o440 = v_card.clone(); if rt::truthy(&o440) { o440 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_CITIES), &rt::lower(&rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?)?));
}
static SIG_a_city_card_is_in_front: rt::Sig = rt::Sig { name: "a_city_card_is_in_front", params: &["card"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which of the things already named to do first.
pub fn asks_which_one_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHICH_ONE_FIRST), "search", &[rt::str(&{ let o441 = v_text.clone(); if rt::truthy(&o441) { o441 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_which_one_first: rt::Sig = rt::Sig { name: "asks_which_one_first", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The one to do first, from the city's own sights: "Start with the Colosseum, then ...".
///
/// The sights are one sentence in `CITIES`, written as a list of two or three, so the first two
/// are the first comma-separated parts of it. The rest of the card - the ticket note, the water
/// bottle - is not an answer to which one comes first.
pub fn _the_first_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_city = a[0].clone();
    let mut v_sights = V::Undef;
    let mut v_head = V::Undef;
    let mut v_items = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    v_sights = { let o442 = rt::get(&rt::g(n::G_CITIES), &v_city)?; if rt::truthy(&o442) { o442 } else { rt::k(K + 0 /*  */).clone() } };
    v_head = rt::method(&rt::index(&rt::method(&v_sights, "split", &[rt::k(K + 59 /* .  */).clone()], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 53 /* . */).clone()], &[])?;
    v_items = V::list({ let mut l443: Vec<V> = Vec::new();
    for x444 in rt::iter(&rt::method(&v_head, "split", &[rt::k(K + 43 /* , */).clone()], &[])?)? {
    let v_part = x444;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l443.push(rt::strip(&v_part)?);
    }
l443 });
    v_items = V::list({ let mut l445: Vec<V> = Vec::new();
    for x446 in rt::iter(&v_items)? {
    let v_part = x446;
    l445.push(if rt::truthy(&rt::method(&rt::lower(&v_part)?, "startswith", &[rt::k(K + 178 /* and  */).clone()], &[])?) { rt::slice(&v_part, &V::Int(4), &V::None, &V::None)? } else { v_part.clone() });
    }
l445 });
    if !rt::truthy(&v_items) {
        return Ok(V::None);
    }
    v_rest = if rt::gt(&V::int(rt::len(&v_items)?), &V::Int(1))? { { let mut s447 = String::new(); s447.push_str(", then "); rt::push_str(&mut s447, &rt::index(&v_items, &V::Int(1))?); V::from(s447) } } else { rt::k(K + 0 /*  */).clone() };
    v_first = rt::index(&v_items, &V::Int(0))?;
    if (rt::truthy(&rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) || rt::truthy(&rt::method(&rt::lower(&v_first)?, "startswith", &[rt::g(n::G__A_PLACE_OPENS)], &[])?)) {
        return Ok({ let mut s448 = String::new(); s448.push_str("Start with "); rt::push_str(&mut s448, &v_first); rt::push_str(&mut s448, &v_rest); s448.push_str("."); V::from(s448) });
    }
    return Ok({ let mut s449 = String::new(); rt::push_str(&mut s449, &rt::add(&rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_first, &V::Int(1), &V::None, &V::None)?)?); rt::push_str(&mut s449, &v_rest); s449.push_str("."); V::from(s449) });
}
static SIG__the_first_thing: rt::Sig = rt::Sig { name: "_the_first_thing", params: &["city"], positional: 1, vararg: false, kwarg: false };

/// The next thing to say about a city the conversation already named.
pub fn _about_city(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_city = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_first = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_next_thing = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_WHICH_FIRST), "search", &[v_clean.clone()], &[])?) {
        v_first = self::_the_first_thing(&[v_city.clone()])?;
        if rt::truthy(&v_first) {
            return Ok(v_first.clone());
        }
    }
    v_detail = self::_detail_line(&[v_city.clone(), v_clean.clone()])?;
    if rt::truthy(&v_detail) {
        return Ok(v_detail.clone());
    }
    if rt::truthy(&self::_already_guided(&[v_memory.clone(), v_city.clone()])?) {
        if (!rt::is_none(&v_understood) && !rt::truthy(&rt::get(&v_understood, rt::k(K + 40 /* asks */))?) && !rt::truthy(&rt::method(&rt::g(n::G__A_QUESTION_OPENS), "match", &[v_clean.clone()], &[])?)) {
            return Ok(rt::rem(rt::k(K + 179 /* In %s: %s */), &V::tuple(vec![rt::method(&v_city, "title", &[], &[])?, self::_without_the_season(&[rt::index(&rt::g(n::G_CITIES), &v_city)?, self::_when_said(&[v_memory.clone(), { let o451 = v_understood.clone(); if rt::truthy(&o451) { o451 } else { V::dict(rt::Dict::default()) } }])?])?]))?);
        }
        v_next_thing = self::_the_next_card_about(&[v_city.clone(), v_memory.clone(), v_clean.clone()])?;
        if rt::truthy(&v_next_thing) {
            return Ok(v_next_thing.clone());
        }
        return Ok(V::None);
    }
    return Ok({ let mut s452 = String::new(); s452.push_str("In "); rt::push_str(&mut s452, &rt::method(&v_city, "title", &[], &[])?); s452.push_str(": "); rt::push_str(&mut s452, &rt::index(&rt::g(n::G_CITIES), &v_city)?); V::from(s452) });
}
static SIG__about_city: rt::Sig = rt::Sig { name: "_about_city", params: &["city", "memory", "clean", "understood"], positional: 4, vararg: false, kwarg: false };

/// True when the line asks what is around the city rather than what is in it.
pub fn _wants_more_places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::split(&v_clean)?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_MORE_PLACES))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 180 /* \\bday\\s+(?:trip|trips|out)\\b */).clone(), v_clean.clone()], &[])?)));
}
static SIG__wants_more_places: rt::Sig = rt::Sig { name: "_wants_more_places", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the stay is more days than the city fills, which is when the day trips fit.
///
/// A city that fills a day (Bath) has days to spare on a weekend, and one that fills four
/// (Paris) does not have them in a week: the room a person has for a day out is the length of
/// the stay next to how long the city itself takes, not a fixed number of days.
pub fn _the_stay_is_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_city = a[1].clone();
    let mut v_fills = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_more = V::Undef;
    let mut v_word = V::Undef;
    v_fills = rt::method(&rt::g(n::G_CITY_DAYS), "get", &[v_city.clone(), V::Int(3)], &[])?;
    'l455: for x453 in rt::iter(&{ let o454 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o454) { o454 } else { V::list(vec![]) } })? {
        v_turn = x453;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l455;
        }
        v_said = rt::lower(&{ let o456 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o456) { o456 } else { rt::k(K + 0 /*  */).clone() } })?;
        v_days = 'n457: {         for x458 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_TRIP_UNITS)], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?)? {
        let u459 = rt::unpack(&x458, 2)?;
        let v_phrase = u459[0].clone();
        let v_count = u459[1].clone();
        if !rt::contains(&v_said, &v_phrase)? { continue; }
        break 'n457 v_count.clone();
        }
V::None };
        if rt::is_none(&v_days) {
            v_more = rt::b(B::re_search, &[rt::rem(rt::k(K + 181 /* \\b(\\d{1,2}|%s)\\s+(?:days|nights)\\b */), &rt::method(rt::k(K + 182 /* | */), "join", &[rt::g(n::G__NUMBER_WORD)], &[])?)?, v_said.clone()], &[])?;
            if rt::truthy(&v_more) {
                v_word = rt::method(&v_more, "group", &[V::Int(1)], &[])?;
                v_days = if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) { rt::b(B::int, &[v_word.clone()], &[])? } else { rt::add(&rt::method(&rt::g(n::G__NUMBER_WORD), "index", &[v_word.clone()], &[])?, &V::Int(1))? };
            }
        }
        if (rt::truthy(&v_days) && rt::ge(&v_days, &rt::b(B::max, &[V::Int(2), rt::mul(&V::Int(2), &v_fills)?], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_stay_is_long: rt::Sig = rt::Sig { name: "_the_stay_is_long", params: &["memory", "city"], positional: 2, vararg: false, kwarg: false };

/// True when the bot has already said this, so saying it again is the repeat to avoid.
pub fn _said_in_this_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_turn = V::Undef;
    v_head = rt::lower(&rt::slice(&v_text, &V::None, &V::Int(40), &V::None)?)?;
    'l462: for x460 in rt::iter(&{ let o461 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o461) { o461 } else { V::list(vec![]) } })? {
        v_turn = x460;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&v_head) && rt::contains(&rt::lower(&{ let o463 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o463) { o463 } else { rt::k(K + 0 /*  */).clone() } })?, &v_head)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_in_this_chat: rt::Sig = rt::Sig { name: "_said_in_this_chat", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The next thing about the city this chat has not had, in the order a person wants them.
pub fn _the_next_card_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_city = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_place = V::Undef;
    let mut v_cards = V::Undef;
    let mut v_areas = V::Undef;
    let mut v_day_trips = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_note = V::Undef;
    let mut v_card = V::Undef;
    v_place = rt::method(&rt::g(n::G_CITY_COUNTRY), "get", &[v_city.clone(), v_city.clone()], &[])?;
    v_cards = V::list(vec![]);
    v_areas = if rt::contains(&rt::g(n::G_CITY_AREA), &v_city)? { { let mut s464 = String::new(); s464.push_str("In "); rt::push_str(&mut s464, &rt::method(&v_city, "title", &[], &[])?); s464.push_str(": by area, "); rt::push_str(&mut s464, &rt::index(&rt::g(n::G_CITY_AREA), &v_city)?); s464.push_str("."); V::from(s464) } } else { V::None };
    v_day_trips = if rt::contains(&rt::g(n::G_DAY_TRIPS), &v_city)? { { let mut s465 = String::new(); s465.push_str("Day trips from "); rt::push_str(&mut s465, &rt::method(&v_city, "title", &[], &[])?); s465.push_str(": "); rt::push_str(&mut s465, &rt::index(&rt::g(n::G_DAY_TRIPS), &v_city)?); V::from(s465) } } else { V::None };
    if (rt::truthy(&self::_wants_more_places(&[v_clean.clone()])?) || rt::truthy(&self::_the_stay_is_long(&[v_memory.clone(), v_city.clone()])?)) {
        let z466 = V::list(vec![v_day_trips.clone(), v_areas.clone()]);
        rt::iadd(&mut v_cards, &z466)?;
    } else {
        if rt::meets(&rt::b(B::set, &[rt::split(&v_clean)?], &[])?, &rt::g(n::G_SEEING))? {
            let z467 = V::list(vec![v_areas.clone(), v_day_trips.clone()]);
            rt::iadd(&mut v_cards, &z467)?;
        } else {
            let z468 = V::list(vec![v_day_trips.clone(), v_areas.clone()]);
            rt::iadd(&mut v_cards, &z468)?;
        }
    }
    if rt::contains(&rt::g(n::G_CITY_TRANSIT), &v_city)? {
        let _ = rt::method(&v_cards, "append", &[{ let mut s469 = String::new(); s469.push_str("In "); rt::push_str(&mut s469, &rt::method(&v_city, "title", &[], &[])?); s469.push_str(": "); rt::push_str(&mut s469, &rt::index(&rt::g(n::G_CITY_TRANSIT), &v_city)?); V::from(s469) }], &[])?;
    }
    if rt::contains(&rt::g(n::G_WHEN_TO_GO), &v_city)? {
        let _ = rt::method(&v_cards, "append", &[{ let mut s470 = String::new(); s470.push_str("For "); rt::push_str(&mut s470, &rt::method(&v_city, "title", &[], &[])?); s470.push_str(": "); rt::push_str(&mut s470, &rt::index(&rt::g(n::G_WHEN_TO_GO), &v_city)?); V::from(s470) }], &[])?;
    } else {
        if rt::contains(&rt::g(n::G_BEST_TIME), &v_place)? {
            let _ = rt::method(&v_cards, "append", &[{ let mut s471 = String::new(); s471.push_str("For "); rt::push_str(&mut s471, &rt::method(&v_city, "title", &[], &[])?); s471.push_str(": "); rt::push_str(&mut s471, &rt::index(&rt::g(n::G_BEST_TIME), &v_place)?); V::from(s471) }], &[])?;
        }
    }
    if (rt::contains(&rt::g(n::G_CITY_CLIMATE), &v_city)? && rt::contains(&rt::g(n::G_CLIMATES), &v_city)?) {
        let _ = rt::method(&v_cards, "append", &[{ let mut s472 = String::new(); s472.push_str("For "); rt::push_str(&mut s472, &rt::method(&v_city, "title", &[], &[])?); s472.push_str(": "); rt::push_str(&mut s472, &rt::index(&rt::g(n::G_CLIMATES), &rt::index(&rt::g(n::G_CITY_CLIMATE), &v_city)?)?); V::from(s472) }], &[])?;
    }
    if rt::contains(&rt::g(n::G_DAILY_BUDGET), &v_city)? {
        let w473 = rt::index(&rt::g(n::G_DAILY_BUDGET), &v_city)?;
        let u473 = rt::unpack(&w473, 3)?;
        v_low = u473[0].clone();
        v_high = u473[1].clone();
        v_note = u473[2].clone();
        let _ = rt::method(&v_cards, "append", &[{ let mut s474 = String::new(); rt::push_str(&mut s474, &rt::method(&v_city, "title", &[], &[])?); s474.push_str(" is about £"); rt::push_str(&mut s474, &v_low); s474.push_str(" to £"); rt::push_str(&mut s474, &v_high); s474.push_str(" a day per person on the ground, room aside. "); rt::push_str(&mut s474, &rt::add(&rt::method(&rt::index(&v_note, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_note, &V::Int(1), &V::None, &V::None)?)?); s474.push_str("."); V::from(s474) }], &[])?;
    }
    'l476: for x475 in rt::iter(&v_cards)? {
        v_card = x475;
        if (rt::truthy(&v_card) && !rt::truthy(&self::_said_in_this_chat(&[v_memory.clone(), v_card.clone()])?)) {
            return Ok(v_card.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_next_card_about: rt::Sig = rt::Sig { name: "_the_next_card_about", params: &["city", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// "What should we do there": the city is in the turn before, not in this line.
pub fn _guide_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CITIES)])?) {
        return Ok(V::None);
    }
    if !{ let mut r477 = false;
    'g477: for x478 in rt::iter(&rt::g(n::G_FOLLOW_MARKS))? {
    let v_mark = x478;
    if rt::contains(&v_clean, &v_mark)? { r477 = true; break 'g477; }
    }
r477 } {
        return Ok(V::None);
    }
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITIES)])?;
    if (!rt::truthy(&v_city) && rt::truthy(&rt::method(&rt::g(n::G_SIGHTSEEING_ASK), "search", &[v_clean.clone()], &[])?)) {
        v_city = self::_the_place_held(&[v_memory.clone()])?;
    }
    if !rt::truthy(&v_city) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_already_guided(&[v_memory.clone(), v_city.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_SIGHTSEEING_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_guided_off_a_question(&[v_memory.clone(), v_city.clone()])?)) {
        return Ok({ let mut s479 = String::new(); s479.push_str("In "); rt::push_str(&mut s479, &rt::method(&v_city, "title", &[], &[])?); s479.push_str(": "); rt::push_str(&mut s479, &rt::index(&rt::g(n::G_CITIES), &v_city)?); V::from(s479) });
    }
    return Ok(self::_about_city(&[v_city.clone(), v_memory.clone(), v_clean.clone(), v_understood.clone()])?);
}
static SIG__guide_followup: rt::Sig = rt::Sig { name: "_guide_followup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The place the trip is in: what the store holds for it, or the place they just said.
///
/// "im going to rome in june" files "Rome", and the store is the first place to look. A stay
/// files nothing - "three days in edinburgh next month" names the trip and the store has no
/// place in it - so the city named in the two lines they said last is read as well. Both are
/// narrow: a name in the store, or a name with a going word or a length of stay in front of it.
pub fn _the_place_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_newest = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o481 = rt::get(&v_memory, rt::k(K + 27 /* user */))?; if rt::truthy(&o481) { o481 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 183 /* places */))? } else { V::None };
    if (rt::isa(&v_held, &[B::list]) && rt::truthy(&v_held)) {
        v_newest = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o482 = rt::index(&v_held, &V::Int(-1))?; if rt::truthy(&o482) { o482 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if rt::contains(&rt::g(n::G_CITIES), &v_newest)? {
            return Ok(v_newest.clone());
        }
    }
    return Ok(self::_city_they_are_going_to(&[v_memory.clone()])?);
}
static SIG__the_place_held: rt::Sig = rt::Sig { name: "_the_place_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short "what should we see" straight after the guide: the city is the one just guided.
///
/// "we're going to rome in may" then "what should we see" is the same city, and the line has no
/// place word in it at all, so nothing else reads it. The guide in the reply before is what
/// proves the city, so a line with a place in it or a line two moves later is left alone.
pub fn _guide_next(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_city = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&V::list({ let mut l483: Vec<V> = Vec::new();
    for x484 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x484;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { continue; }
    l483.push(v_word.clone());
    }
l483 }))?), &V::Int(8))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CITIES)])?) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o486 = rt::get(&v_last, rt::k(K + 45 /* bot */))?; if rt::truthy(&o486) { o486 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l488: for x487 in rt::iter(&rt::g(n::G_CITIES))? {
        v_city = x487;
        if rt::contains(&v_said, &{ let mut s489 = String::new(); s489.push_str("in "); rt::push_str(&mut s489, &v_city); s489.push_str(":"); V::from(s489) })? {
            return Ok(self::_about_city(&[v_city.clone(), v_memory.clone(), v_clean.clone(), v_understood.clone()])?);
        }
    }
    v_city = self::_city_they_are_going_to(&[v_memory.clone()])?;
    if (!rt::truthy(&v_city) && rt::truthy(&rt::method(&rt::g(n::G_SIGHTSEEING_ASK), "search", &[v_clean.clone()], &[])?)) {
        v_city = self::_the_place_held(&[v_memory.clone()])?;
    }
    if (rt::truthy(&v_city) && !rt::truthy(&self::_already_guided(&[v_memory.clone(), v_city.clone()])?)) {
        return Ok({ let mut s490 = String::new(); s490.push_str("In "); rt::push_str(&mut s490, &rt::method(&v_city, "title", &[], &[])?); s490.push_str(": "); rt::push_str(&mut s490, &rt::index(&rt::g(n::G_CITIES), &v_city)?); V::from(s490) });
    }
    if rt::truthy(&v_city) {
        return Ok(self::_about_city(&[v_city.clone(), v_memory.clone(), v_clean.clone(), v_understood.clone()])?);
    }
    return Ok(V::None);
}
static SIG__guide_next: rt::Sig = rt::Sig { name: "_guide_next", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The city named in the last two of the person's own lines, when a line says they go there.
pub fn _city_they_are_going_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_city = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l492: for x491 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x491;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l492;
        }
        v_said = rt::lower(&rt::str(&{ let o493 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o493) { o493 } else { rt::k(K + 0 /*  */).clone() } }))?;
        v_city = self::_find_in(&[v_said.clone(), rt::g(n::G_CITIES)])?;
        if (rt::truthy(&v_city) && rt::truthy(&rt::method(&rt::g(n::G_GOING_TO_A_PLACE), "search", &[v_said.clone()], &[])?)) {
            return Ok(v_city.clone());
        }
    }
    return Ok(V::None);
}
static SIG__city_they_are_going_to: rt::Sig = rt::Sig { name: "_city_they_are_going_to", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "How much money should i take to spain" asks two things at once: an amount and how to carry
/// it. The day rate in DAILY_BUDGET answers the amount, the cards advice answers the carrying, so
/// the line gets both instead of the cards advice alone.
pub fn _money_abroad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_rate = V::Undef;
    v_clean = rt::lower(&{ let o494 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o494) { o494 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 184).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__KEEP_SAFE));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 185 /* \\bhow much\\b */).clone(), v_clean.clone()], &[])?) {
        v_rate = self::_trip_budget(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_rate) {
            return Ok(rt::add(&rt::add(&v_rate, rt::k(K + 2 /*   */))?, &rt::g(n::G__CARRY_SHORT))?);
        }
    }
    return Ok(rt::g(n::G__CARRY_MONEY));
}
static SIG__money_abroad: rt::Sig = rt::Sig { name: "_money_abroad", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Is a stated amount enough for the trip, or what a trip costs: arithmetic over
/// DAILY_BUDGET, not an opinion.
pub fn _trip_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_cost_word = V::Undef;
    let mut v_quality = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_place = V::Undef;
    let mut v_days = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_note = V::Undef;
    let mut v_low_total = V::Undef;
    let mut v_high_total = V::Undef;
    let mut v_verdict = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_cost_word = rt::b(B::re_search, &[rt::k(K + 186).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 187).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_quality = rt::b(B::re_search, &[rt::k(K + 188).clone(), v_clean.clone()], &[])?;
    v_amount = rt::b(B::re_search, &[rt::k(K + 189 /* [\\u00a3$\\u20ac]|\\b\\d{2,}\\b */).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_cost_word) && !rt::truthy(&v_amount) && (rt::truthy(&v_quality) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 190 /* \\benough\\b */).clone(), v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_cost_word) && !rt::truthy(&v_amount) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 191 /* \\b(?:days|nights|how long|too long|too short)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_DAILY_BUDGET)])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    v_days = 'n495: {     for x496 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_TRIP_UNITS)], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?)? {
    let u497 = rt::unpack(&x496, 2)?;
    let v_phrase = u497[0].clone();
    let v_count = u497[1].clone();
    if !rt::contains(&v_clean, &v_phrase)? { continue; }
    break 'n495 v_count.clone();
    }
V::None };
    let w498 = rt::index(&rt::g(n::G_DAILY_BUDGET), &v_place)?;
    let u498 = rt::unpack(&w498, 3)?;
    v_low = u498[0].clone();
    v_high = u498[1].clone();
    v_note = u498[2].clone();
    if rt::is_none(&v_days) {
        return Ok({ let mut s499 = String::new(); rt::push_str(&mut s499, &rt::method(&v_place, "title", &[], &[])?); s499.push_str(" is about £"); rt::push_str(&mut s499, &v_low); s499.push_str(" to £"); rt::push_str(&mut s499, &v_high); s499.push_str(" a day per person on the ground, room aside. "); rt::push_str(&mut s499, &rt::add(&rt::method(&rt::index(&v_note, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_note, &V::Int(1), &V::None, &V::None)?)?); s499.push_str("."); V::from(s499) });
    }
    let p500_0 = rt::mul(&v_low, &v_days)?;
    let p500_1 = rt::mul(&v_high, &v_days)?;
    v_low_total = p500_0;
    v_high_total = p500_1;
    v_amount = 'n501: {     for x502 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 192 /* \\d[\\d,]* */).clone(), v_clean.clone()], &[])?)? {
    let v_m = x502;
    if !{ let c503_0 = V::Int(50); let c503_1 = rt::b(B::int, &[rt::method(&v_m, "replace", &[rt::k(K + 43 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?; rt::le(&c503_0, &c503_1)? && { let c503_2 = V::Int(20000); rt::le(&c503_1, &c503_2)? } } { continue; }
    break 'n501 rt::b(B::int, &[rt::method(&v_m, "replace", &[rt::k(K + 43 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
    }
V::None };
    if rt::is_none(&v_amount) {
        return Ok({ let mut s504 = String::new(); rt::push_str(&mut s504, &v_days); s504.push_str(" days in "); rt::push_str(&mut s504, &rt::method(&v_place, "title", &[], &[])?); s504.push_str(" usually costs about £"); rt::push_str(&mut s504, &v_low_total); s504.push_str(" to £"); rt::push_str(&mut s504, &v_high_total); s504.push_str(" per person on the ground, room aside. "); rt::push_str(&mut s504, &rt::add(&rt::method(&rt::index(&v_note, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_note, &V::Int(1), &V::None, &V::None)?)?); s504.push_str("."); V::from(s504) });
    }
    if rt::ge(&v_amount, &v_high_total)? {
        v_verdict = rt::k(K + 193 /* That is comfortable */).clone();
    } else {
        if rt::ge(&v_amount, &v_low_total)? {
            v_verdict = rt::k(K + 194 /* That works if you are careful */).clone();
        } else {
            v_verdict = rt::k(K + 195 /* That is tight */).clone();
        }
    }
    return Ok({ let mut s505 = String::new(); rt::push_str(&mut s505, &v_verdict); s505.push_str(": "); rt::push_str(&mut s505, &v_days); s505.push_str(" days in "); rt::push_str(&mut s505, &rt::method(&v_place, "title", &[], &[])?); s505.push_str(" usually costs about £"); rt::push_str(&mut s505, &v_low_total); s505.push_str(" to £"); rt::push_str(&mut s505, &v_high_total); s505.push_str(" per person on the ground, room aside, and you have £"); rt::push_str(&mut s505, &v_amount); s505.push_str(". "); rt::push_str(&mut s505, &rt::add(&rt::method(&rt::index(&v_note, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_note, &V::Int(1), &V::None, &V::None)?)?); s505.push_str("."); V::from(s505) });
}
static SIG__trip_budget: rt::Sig = rt::Sig { name: "_trip_budget", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The month the chat has settled on, when this line does not name one.
///
/// "im planning a trip to edinburgh in march" and then, two turns on, "do you think march is too
/// cold": the month was read off the line only, so the judging frame got a shrug.
pub fn _month_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_texts = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* user */))? } else { V::None };
    v_texts = V::list(vec![]);
    if rt::isa(&v_user, &[B::dict]) {
        let _ = rt::method(&v_texts, "append", &[rt::str(&{ let o506 = rt::get(&v_user, rt::k(K + 196 /* the_plan */))?; if rt::truthy(&o506) { o506 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if rt::isa(&v_turns, &[B::list]) {
        'l508: for x507 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
            v_turn = x507;
            if rt::isa(&v_turn, &[B::dict]) {
                let _ = rt::method(&v_texts, "append", &[rt::str(&{ let o509 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o509) { o509 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            }
        }
    }
    'l511: for x510 in rt::iter(&v_texts)? {
        v_text = x510;
        v_text = rt::lower(&v_text)?;
        v_found = 'n512: {         for x513 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?)? {
        let u514 = rt::unpack(&x513, 2)?;
        let v_name = u514[0].clone();
        let v_number = u514[1].clone();
        if !rt::contains(&v_text, &v_name)? { continue; }
        break 'n512 v_number.clone();
        }
V::None };
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG__month_in_the_chat: rt::Sig = rt::Sig { name: "_month_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _weather(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let mut v_month = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_city = { let o516 = self::_find_in(&[v_clean.clone(), rt::g(n::G_CITY_CLIMATE)])?; if rt::truthy(&o516) { o516 } else { { let o515 = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_CLIMATE)])?; if rt::truthy(&o515) { o515 } else { self::_place_in_the_plan(&[v_memory.clone(), rt::g(n::G_CITY_CLIMATE)])? } } } };
    v_month = 'n517: {     for x518 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?)? {
    let u519 = rt::unpack(&x518, 2)?;
    let v_name = u519[0].clone();
    let v_number = u519[1].clone();
    if !rt::contains(&v_clean, &v_name)? { continue; }
    break 'n517 v_number.clone();
    }
V::None };
    if rt::is_none(&v_month) {
        v_month = self::_month_in_the_chat(&[v_memory.clone()])?;
    }
    if (!rt::truthy(&v_city) || !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    let w520 = rt::index(&rt::index(&rt::g(n::G_CLIMATES), &rt::index(&rt::g(n::G_CITY_CLIMATE), &v_city)?)?, &v_month)?;
    let u520 = rt::unpack(&w520, 2)?;
    v_low = u520[0].clone();
    v_high = u520[1].clone();
    v_name = 'n521: {     for x522 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G_MONTHS), "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?)? {
    let u523 = rt::unpack(&x522, 2)?;
    let v_word = u523[0].clone();
    let v_number = u523[1].clone();
    if !(rt::eq(&v_number, &v_month) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) { continue; }
    break 'n521 v_word.clone();
    }
rt::k(K + 197 /* May */).clone() };
    return Ok({ let mut s524 = String::new(); rt::push_str(&mut s524, &rt::method(&v_name, "title", &[], &[])?); s524.push_str(" in "); rt::push_str(&mut s524, &rt::method(&v_city, "title", &[], &[])?); s524.push_str(" is usually about "); rt::push_str(&mut s524, &v_low); s524.push_str(" to "); rt::push_str(&mut s524, &v_high); s524.push_str("C, and I can't see a live forecast from here. Take a layer either way: evenings are cooler than the afternoon, and a light rain jacket covers most days."); V::from(s524) });
}
static SIG__weather: rt::Sig = rt::Sig { name: "_weather", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A railcard question is about the card itself; anything else is about the fares.
pub fn _cheap_trains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o525 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o525) { o525 } else { rt::k(K + 0 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 198 /* \\brail ?cards?\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 199).clone());
    }
    return Ok(rt::k(K + 200).clone());
}
static SIG__cheap_trains: rt::Sig = rt::Sig { name: "_cheap_trains", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Packing so it survives the hold, or claiming for one that did not.
pub fn _suitcase_protect(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_broken = V::Undef;
    let mut v_keeping = V::Undef;
    v_text = rt::lower(&{ let o526 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o526) { o526 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_broken = rt::k(K + 201).clone();
    v_keeping = rt::k(K + 202).clone();
    if ({ let mut r527 = false;
    'g527: for x528 in rt::iter(&v_broken)? {
    let v_word = x528;
    if rt::contains(&v_text, &v_word)? { r527 = true; break 'g527; }
    }
r527 } && !{ let mut r529 = false;
    'g529: for x530 in rt::iter(&v_keeping)? {
    let v_word = x530;
    if rt::contains(&v_text, &v_word)? { r529 = true; break 'g529; }
    }
r529 }) {
        return Ok(rt::k(K + 203).clone());
    }
    return Ok(rt::k(K + 204).clone());
}
static SIG__suitcase_protect: rt::Sig = rt::Sig { name: "_suitcase_protect", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which paid extra is worth it depends on which one the line names.
pub fn _flight_extras(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o531 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o531) { o531 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::contains(&v_text, rt::k(K + 205 /* legroom */))? || rt::contains(&v_text, rt::k(K + 206 /* leg room */))? || rt::contains(&v_text, rt::k(K + 207 /* exit row */))?) {
        return Ok(rt::k(K + 208).clone());
    }
    if (rt::contains(&v_text, rt::k(K + 209 /* priority */))? || rt::contains(&v_text, rt::k(K + 210 /* speedy */))?) {
        return Ok(rt::k(K + 211).clone());
    }
    return Ok(rt::k(K + 212).clone());
}
static SIG__flight_extras: rt::Sig = rt::Sig { name: "_flight_extras", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Today's emergency, or a passport that went missing long ago and needs replacing.
pub fn _passport_lost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o532 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o532) { o532 } else { rt::k(K + 0 /*  */).clone() } };
    if ({ let mut r533 = false;
    'g533: for x534 in rt::iter(rt::k(K + 213))? {
    let v_phrase = x534;
    if rt::contains(&v_text, &v_phrase)? { r533 = true; break 'g533; }
    }
r533 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 214 /* \\b(?:19|20)\\d{2}\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 215).clone());
    }
    return Ok(rt::k(K + 216).clone());
}
static SIG__passport_lost: rt::Sig = rt::Sig { name: "_passport_lost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sentence for the thing the line names, or None when it names nothing this row knows.
pub fn _cabin_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_sentence = V::Undef;
    'l536: for x535 in rt::iter(&rt::g(n::G__CABIN_RULES))? {
        let w537 = x535;
        let u537 = rt::unpack(&w537, 2)?;
        v_pattern = u537[0].clone();
        v_sentence = u537[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(V::None);
}
static SIG__cabin_named: rt::Sig = rt::Sig { name: "_cabin_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Keep this row off the packing question, so `pack-hand-luggage` keeps the turn it has.
///
/// "how do i pack for a week in hand luggage" names a bag and a verb this row keys on, and the
/// answer it wants is a list of clothes. A line that names a thing - "can i pack a razor in hand
/// luggage" - is still this row's, so only the packing line without a thing stands it down.
pub fn _cabin_guard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o538 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o538) { o538 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 217 /* \\b(?:pack|packs|packing|packed)\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&self::_cabin_named(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__cabin_guard: rt::Sig = rt::Sig { name: "_cabin_guard", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A pay question is not a customs question, even when both say "take home".
///
/// "what does take home mean" is net pay and "what does that mean for my take home" is the same
/// question with the phrase at the end; neither carries a pay word, so the fence above cannot see
/// them and the customs table answered both. A line that names something to carry, or says
/// customs at all, is still this row's: "how much wine can i take home from france" keeps its
/// table, and nothing but the pay shapes is stood down.
pub fn _not_a_wage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o539 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o539) { o539 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PAY_ASK_AT_HOME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_GOODS_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_CUSTOMS_WORD), "search", &[v_text.clone()], &[])?))));
}
static SIG__not_a_wage: rt::Sig = rt::Sig { name: "_not_a_wage", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which named thing the line is about decides the sentence; a bare rule line gets the list.
pub fn _cabin_rules(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_hold = V::Undef;
    let mut v_banned = V::Undef;
    v_text = rt::lower(&{ let o540 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o540) { o540 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 218).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_FLIGHT_LIQUIDS));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 219).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 220).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_named = self::_cabin_named(&[v_text.clone()])?;
    if (rt::truthy(&v_named) && rt::truthy(&rt::method(&v_named, "startswith", &[rt::k(K + 221).clone()], &[])?)) {
        return Ok(v_named.clone());
    }
    v_hold = rt::b(B::re_search, &[rt::k(K + 222).clone(), v_text.clone()], &[])?;
    if (rt::truthy(&v_hold) && !rt::truthy(&v_named)) {
        return Ok(rt::g(n::G__IN_THE_HOLD_ITSELF));
    }
    if rt::truthy(&v_hold) {
        return Ok(rt::g(n::G__IN_THE_HOLD));
    }
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    v_banned = rt::b(B::re_search, &[rt::k(K + 223).clone(), v_text.clone()], &[])?;
    if rt::truthy(&v_banned) {
        return Ok(rt::method(&rt::g(n::G__CABIN_NOT_ALLOWED), "format", &[], &[("yes", rt::index(&rt::g(n::G__CABIN_LIST), &V::Int(0))?)])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 224).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&rt::g(n::G__CABIN_NOT_ALLOWED), "format", &[], &[("yes", rt::index(&rt::g(n::G__CABIN_YES), &V::Int(0))?)])?);
}
static SIG__cabin_rules: rt::Sig = rt::Sig { name: "_cabin_rules", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the month sits in a clause that speaks about the person's own plan.
///
/// Only the clause the month is in counts: "we are going in june" is a report and gets the
/// question back, and "we are flexible, a holiday in october" is the row's own question because
/// the month is in the second clause and nothing in that clause is about a plan already made.
pub fn _a_report_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_start = V::Undef;
    let mut v_edge = V::Undef;
    v_at = rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_month.clone()], &[])?)?, v_clean.clone()], &[])?;
    if !rt::truthy(&v_at) {
        return Ok(V::Bool(false));
    }
    v_start = V::Int(0);
    'l542: for x541 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 225 /* [,;:!?](?:\\s|$)|\\.(?:\\s|$) */).clone(), v_clean.clone()], &[])?)? {
        v_edge = x541;
        if rt::le(&rt::method(&v_edge, "end", &[], &[])?, &rt::method(&v_at, "start", &[], &[])?)? {
            v_start = rt::method(&v_edge, "end", &[], &[])?;
        } else {
            if rt::ge(&rt::method(&v_edge, "start", &[], &[])?, &rt::method(&v_at, "end", &[], &[])?)? {
                return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAYS_THEIR_OWN_PLAN), "search", &[rt::slice(&v_clean, &v_start, &rt::method(&v_edge, "start", &[], &[])?, &V::None)?], &[])?)));
            }
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAYS_THEIR_OWN_PLAN), "search", &[rt::slice(&v_clean, &v_start, &V::None, &V::None)?], &[])?)));
}
static SIG__a_report_of_their_own: rt::Sig = rt::Sig { name: "_a_report_of_their_own", params: &["clean", "month"], positional: 2, vararg: false, kwarg: false };

/// The keys of table the line names as whole words, longest first.
pub fn _named_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    v_found = V::list(vec![]);
    'l544: for x543 in rt::iter(&rt::b(B::sorted, &[v_table.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x543;
        if (rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_text.clone()], &[])?) && rt::truthy(&self::_names_place(&[v_text.clone(), v_name.clone()])?)) {
            let _ = rt::method(&v_found, "append", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__named_place: rt::Sig = rt::Sig { name: "_named_place", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

/// What a month means for one place: a yes, a no, or the window itself.
///
/// Shared by a place named in the line and a place the chat is already on, so the two cannot
/// answer the same question differently.
///
/// "is cornwall good in august" wants the verdict. The same words said to somebody who only
/// told you the plan - "were planning a week in cornwall in august" - get the window without
/// the verdict word in front, because the window is the whole of the answer either way and only
/// the "No," is held back.
pub fn _a_month_for_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_window = a[1].clone();
    let mut v_month = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_label = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_short = V::Undef;
    let mut v_month_here = V::Undef;
    let mut v_verdict = V::Undef;
    v_asked = rt::g(n::G__MONTH_ASKED);
    if rt::isa(&v_window, &[B::tuple]) {
        v_window = rt::index(&v_window, &V::Int(-1))?;
    }
    v_label = if rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { v_name.clone() } else { rt::method(&v_name, "capitalize", &[], &[])? };
    v_clauses = V::list({ let mut l545: Vec<V> = Vec::new();
    for x546 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 226 /* (?<=[.;])\\s+ */).clone(), v_window.clone()], &[])?)? {
    let v_part = x546;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l545.push(v_part.clone());
    }
l545 });
    v_short = rt::slice(&v_month, &V::None, &V::Int(3), &V::None)?;
    v_month_here = rt::b(B::re_compile, &[rt::rem(rt::k(K + 227 /* \\b(?:%s|%s)\\b */), &V::tuple(vec![rt::b(B::re_escape, &[v_month.clone()], &[])?, rt::b(B::re_escape, &[v_short.clone()], &[])?]))?, V::Int(2)], &[])?;
    v_verdict = if rt::truthy(&v_asked) { rt::k(K + 228).clone() } else { rt::k(K + 50).clone() };
    if (rt::truthy(&v_clauses) && rt::truthy(&rt::method(&v_month_here, "search", &[rt::index(&v_clauses, &V::Int(0))?], &[])?)) {
        return Ok({ let mut s547 = String::new(); rt::push_str(&mut s547, &rt::index(&v_verdict, &V::Int(0))?); rt::push_str(&mut s547, &rt::method(&v_month, "capitalize", &[], &[])?); s547.push_str(" is in the good window for "); rt::push_str(&mut s547, &v_label); s547.push_str(": "); rt::push_str(&mut s547, &v_window); V::from(s547) });
    }
    if { let mut r548 = false;
    'g548: for x549 in rt::iter(&rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)?)? {
    let v_part = x549;
    if (rt::truthy(&rt::method(&v_month_here, "search", &[v_part.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MONTH_WORSE), "search", &[v_part.clone()], &[])?)) { r548 = true; break 'g548; }
    }
r548 } {
        if rt::truthy(&rt::method(&rt::g(n::G__A_CLAUSE_VERB), "search", &[rt::index(&rt::b(B::re_split, &[rt::k(K + 229 /* [;.:] */).clone(), v_window.clone()], &[])?, &V::Int(0))?], &[])?) {
            return Ok({ let mut s550 = String::new(); rt::push_str(&mut s550, &rt::index(&v_verdict, &V::Int(1))?); rt::push_str(&mut s550, &rt::method(&v_month, "capitalize", &[], &[])?); s550.push_str(" is not the best month for "); rt::push_str(&mut s550, &v_label); s550.push_str(". "); rt::push_str(&mut s550, &v_window); V::from(s550) });
        }
        return Ok({ let mut s551 = String::new(); rt::push_str(&mut s551, &rt::index(&v_verdict, &V::Int(1))?); rt::push_str(&mut s551, &rt::method(&v_month, "capitalize", &[], &[])?); s551.push_str(" is not the best month for "); rt::push_str(&mut s551, &v_label); s551.push_str(". The window is "); rt::push_str(&mut s551, &v_window); V::from(s551) });
    }
    return Ok({ let mut s552 = String::new(); rt::push_str(&mut s552, &v_label); s552.push_str(": "); rt::push_str(&mut s552, &v_window); V::from(s552) });
}
static SIG__a_month_for_a_place: rt::Sig = rt::Sig { name: "_a_month_for_a_place", params: &["name", "window", "month"], positional: 3, vararg: false, kwarg: false };

/// The place the chat is already on, from the plan or the places the person stated, or None.
///
/// "we are thinking about portugal in august" then "what if we go in late september instead"
/// names no place of its own, and the month tables answered it with Greece, Croatia and Italy -
/// three places worth going to then, which is a different trip from the one on the table.
pub fn _the_place_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_user = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_text = V::Undef;
    v_said = V::list(vec![]);
    v_user = { let o554 = rt::get(&v_memory, rt::k(K + 27 /* user */))?; if rt::truthy(&o554) { o554 } else { V::dict(rt::Dict::default()) } };
    'l556: for x555 in rt::iter(rt::k(K + 230))? {
        v_key = x555;
        v_value = rt::get(&v_user, &v_key)?;
        if rt::isa(&v_value, &[B::str]) {
            let _ = rt::method(&v_said, "append", &[v_value.clone()], &[])?;
        } else {
            if rt::isa(&v_value, &[B::list, B::tuple]) {
                let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l557: Vec<V> = Vec::new();
                for x558 in rt::iter(&v_value)? {
                let v_item = x558;
                if !rt::truthy(&v_item) { continue; }
                l557.push(rt::str(&v_item));
                }
l557 })], &[])?;
            }
        }
    }
    v_text = rt::lower(&rt::method(rt::k(K + 2 /*   */), "join", &[v_said.clone()], &[])?)?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    return Ok(self::_find_in(&[v_text.clone(), v_table.clone()])?);
}
static SIG__the_place_in_the_chat: rt::Sig = rt::Sig { name: "_the_place_in_the_chat", params: &["memory", "table"], positional: 2, vararg: false, kwarg: false };

/// A week the person has already chosen, at home, in the month they named.
pub fn _a_week_at_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_kind = a[2].clone();
    let mut v_label = V::Undef;
    let mut v_season = V::Undef;
    let mut v_said = V::Undef;
    v_label = rt::join(rt::k(K + 2 /*   */), { let mut l559: Vec<V> = Vec::new();
    for x560 in rt::iter(&rt::split(&v_name)?)? {
    let v_word = x560;
    l559.push(rt::method(&v_word, "capitalize", &[], &[])?);
    }
l559 })?;
    v_season = rt::method(&rt::g(n::G__MONTH_SEASON), "get", &[v_month.clone(), rt::k(K + 231 /* shoulder */).clone()], &[])?;
    v_said = V::list(vec![{ let mut s561 = String::new(); rt::push_str(&mut s561, &v_label); s561.push_str(" in "); rt::push_str(&mut s561, &rt::method(&v_month, "capitalize", &[], &[])?); s561.push_str(": "); rt::push_str(&mut s561, &rt::index(&rt::g(n::G__WEEKS_AT_HOME), &v_season)?); V::from(s561) }]);
    if rt::eq_str(&v_kind, "coast") {
        let _ = rt::method(&v_said, "append", &[rt::index(&rt::g(n::G__BY_KIND), rt::k(K + 232 /* coast */))?], &[])?;
        if rt::eq_str(&v_month, "september") {
            let _ = rt::method(&v_said, "append", &[rt::k(K + 234 /* The sea is at its warmest of the year in September. */).clone()], &[])?;
        }
    } else {
        let _ = rt::method(&v_said, "append", &[rt::index(&rt::g(n::G__BY_KIND), rt::k(K + 235 /* country */))?], &[])?;
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__a_week_at_home: rt::Sig = rt::Sig { name: "_a_week_at_home", params: &["name", "month", "kind"], positional: 3, vararg: false, kwarg: false };

/// The three places a month is good for, when no place is named.
///
/// A place in the line is a different question and the rest of this file answers it better -
/// "is spain good in october" wants Spain in October, not three places October suits - so a
/// named place leaves this row alone.
pub fn _month_destination(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_asks_a_place = V::Undef;
    let mut v_ask_clause = V::Undef;
    let mut v_asks_the_month = V::Undef;
    let mut v_month = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_match = V::Undef;
    let mut v_between = V::Undef;
    let mut v_table = V::Undef;
    let mut v_in_hand = V::Undef;
    let mut v_picks = V::Undef;
    v_clean = rt::method(&v_understood, "get", &[rt::k(K + 1 /* clean */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    v_topics = rt::sub(&rt::b(B::set, &[{ let o562 = rt::get(&{ let o564 = v_understood.clone(); if rt::truthy(&o564) { o564 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 236 /* topics */))?; if rt::truthy(&o562) { o562 } else { rt::k(K + 14).clone() } }], &[])?, &rt::const_set(rt::k(K + 237), false))?;
    v_asks_a_place = V::Bool({ let mut r565 = false;
    'g565: for x566 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x566;
    if rt::contains(&rt::g(n::G__AN_OPEN_ASK), &v_word)? { r565 = true; break 'g565; }
    }
r565 });
    v_ask_clause = rt::method(rt::k(K + 2 /*   */), "join", &[{ let o567 = rt::get(&{ let o569 = v_understood.clone(); if rt::truthy(&o569) { o569 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 238 /* focus */))?; if rt::truthy(&o567) { o567 } else { rt::k(K + 14).clone() } }], &[])?;
    v_asks_the_month = V::Bool((rt::truthy(&v_ask_clause) && { let mut r572 = false;
    'g572: for x573 in rt::iter(&rt::g(n::G_MONTHS))? {
    let v_name = x573;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_ask_clause.clone()], &[])?) { r572 = true; break 'g572; }
    }
r572 }));
    if (rt::truthy(&v_topics) && !rt::meets(&v_topics, &rt::b(B::set, &[rt::g(n::G_ANSWERS)], &[])?)? && !rt::truthy(&v_asks_a_place) && !rt::truthy(&v_asks_the_month) && !rt::truthy(&rt::method(&rt::g(n::G__A_TRIP_NAMED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    rt::gset(n::G__MONTH_ASKED, V::Bool((rt::eq_str(&rt::get(&{ let o575 = v_understood.clone(); if rt::truthy(&o575) { o575 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 240 /* kind */))?, "question") || rt::contains(&v_clean, rt::k(K + 42 /* ? */))?)));
    v_month = V::None;
    v_found = V::list(vec![]);
    'l577: for x576 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MONTHS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x576;
        v_match = rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?, v_name.clone()])], &[])?;
            if rt::is_none(&v_month) {
                v_month = v_name.clone();
            }
        }
    }
    if !rt::truthy(&v_month) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MONTH_NOT_A_PLACE_RE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    if rt::gt(&V::int(rt::len(&v_found)?), &V::Int(1))? {
        v_between = rt::slice(&v_clean, &rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?, &rt::index(&rt::index(&v_found, &V::Int(1))?, &V::Int(0))?, &V::None)?;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 241 /* \\bor\\b|\\bvs\\b|versus|/ */).clone(), v_between.clone()], &[])?) {
            return Ok(V::None);
        }
    }
    'l579: for x578 in rt::iter(&V::tuple(vec![rt::g(n::G_WHEN_TO_GO), rt::g(n::G_BEST_TIME)]))? {
        v_table = x578;
        'l581: for x580 in rt::iter(&self::_named_place(&[v_clean.clone(), v_table.clone()])?)? {
            v_name = x580;
            return Ok(self::_a_month_for_a_place(&[v_name.clone(), rt::index(&v_table, &v_name)?, v_month.clone()])?);
        }
    }
    if !{ let mut r582 = false;
    'g582: for x583 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x583;
    if rt::contains(&rt::g(n::G__AN_OPEN_ASK), &v_word)? { r582 = true; break 'g582; }
    }
r582 } {
        'l585: for x584 in rt::iter(&V::tuple(vec![rt::g(n::G_BEST_TIME), rt::g(n::G_WHEN_TO_GO)]))? {
            v_table = x584;
            v_in_hand = self::_the_place_in_the_chat(&[v_memory.clone(), v_table.clone()])?;
            if rt::truthy(&v_in_hand) {
                return Ok(self::_a_month_for_a_place(&[v_in_hand.clone(), rt::index(&v_table, &v_in_hand)?, v_month.clone()])?);
            }
        }
    }
    'l587: for x586 in rt::iter(&self::_named_place(&[v_clean.clone(), rt::g(n::G__AT_HOME)])?)? {
        v_name = x586;
        return Ok(self::_a_week_at_home(&[v_name.clone(), v_month.clone(), rt::index(&rt::g(n::G__AT_HOME), &v_name)?])?);
    }
    'l589: for x588 in rt::iter(&V::tuple(vec![rt::g(n::G_CITY_COUNTRY), rt::g(n::G_AIR_HOURS_CITY)]))? {
        v_table = x588;
        'l591: for x590 in rt::iter(&self::_named_place(&[v_clean.clone(), v_table.clone()])?)? {
            v_name = x590;
            if rt::contains(&rt::g(n::G__UK_NATIONS), &rt::index(&v_table, &v_name)?)? {
                return Ok(self::_a_week_at_home(&[v_name.clone(), v_month.clone(), rt::k(K + 235 /* country */).clone()])?);
            }
        }
    }
    if !{ let mut r592 = false;
    'g592: for x593 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x593;
    if rt::contains(&rt::g(n::G__AN_OPEN_ASK), &v_word)? { r592 = true; break 'g592; }
    }
r592 } {
        v_in_hand = self::_the_place_in_the_chat(&[v_memory.clone(), rt::g(n::G__AT_HOME)])?;
        if rt::truthy(&v_in_hand) {
            return Ok(self::_a_week_at_home(&[v_in_hand.clone(), v_month.clone(), rt::index(&rt::g(n::G__AT_HOME), &v_in_hand)?])?);
        }
        'l595: for x594 in rt::iter(&V::tuple(vec![rt::g(n::G_CITY_COUNTRY), rt::g(n::G_AIR_HOURS_CITY)]))? {
            v_table = x594;
            v_in_hand = self::_the_place_in_the_chat(&[v_memory.clone(), v_table.clone()])?;
            if (rt::truthy(&v_in_hand) && rt::contains(&rt::g(n::G__UK_NATIONS), &rt::index(&v_table, &v_in_hand)?)?) {
                return Ok(self::_a_week_at_home(&[v_in_hand.clone(), v_month.clone(), rt::k(K + 235 /* country */).clone()])?);
            }
        }
    }
    'l597: for x596 in rt::iter(&V::tuple(vec![rt::g(n::G_WHERE_TO_GO), rt::g(n::G_COUNTRY_ALIASES), rt::g(n::G_CITIES), rt::g(n::G_CAPITALS)]))? {
        v_table = x596;
        if rt::truthy(&self::_named_place(&[v_clean.clone(), v_table.clone()])?) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&self::_a_report_of_their_own(&[v_clean.clone(), v_month.clone()])?) && !{ let mut r598 = false;
    'g598: for x599 in rt::iter(&rt::g(n::G__WHERE_IN_THE_LINE))? {
    let v_word = x599;
    if rt::contains(&v_clean, &v_word)? { r598 = true; break 'g598; }
    }
r598 }) {
        if !rt::truthy(&rt::method(&rt::g(n::G__ABOUT_A_TRIP), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok({ let mut s600 = String::new(); s600.push_str("Where are you going in "); rt::push_str(&mut s600, &rt::method(&v_month, "capitalize", &[], &[])?); s600.push_str("? Tell me the place and I'll say what the weather does there and what a day costs."); V::from(s600) });
    }
    if (rt::contains(&v_clean, rt::k(K + 242 /* ski */))? || rt::contains(&v_clean, rt::k(K + 243 /* snow */))?) {
        return Ok({ let mut s601 = String::new(); s601.push_str("In "); rt::push_str(&mut s601, &rt::method(&v_month, "capitalize", &[], &[])?); s601.push_str(": the Alps for snow, with a resort at 1,500m or above for the best chance of it, and book the transfer with the room."); V::from(s601) });
    }
    if (rt::contains(&rt::g(n::G__MONTH_SUN), &v_month)? && { let mut r602 = false;
    'g602: for x603 in rt::iter(&rt::g(n::G__MONTH_SUN_ASK))? {
    let v_word = x603;
    if rt::contains(&rt::split(&v_clean)?, &v_word)? { r602 = true; break 'g602; }
    }
r602 }) {
        return Ok({ let mut s604 = String::new(); rt::push_str(&mut s604, &rt::method(&v_month, "capitalize", &[], &[])?); s604.push_str(": "); rt::push_str(&mut s604, &rt::index(&rt::g(n::G__MONTH_SUN), &v_month)?); s604.push_str("."); V::from(s604) });
    }
    v_picks = rt::index(&rt::g(n::G__MONTH_PICKS), &v_month)?;
    return Ok({ let mut s605 = String::new(); rt::push_str(&mut s605, &rt::method(&v_month, "capitalize", &[], &[])?); s605.push_str(": "); rt::push_str(&mut s605, &v_picks); s605.push_str("."); V::from(s605) });
}
static SIG__month_destination: rt::Sig = rt::Sig { name: "_month_destination", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _month_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g(n::G_MONTHS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
}
static SIG__month_names: rt::Sig = rt::Sig { name: "_month_names", params: &[], positional: 0, vararg: false, kwarg: false };

/// The month a piece of text names, read the way _time_terms reads one, or None.
///
/// "may" and "march" are ordinary words as well as months, so a bare one is not a date and
/// only a month the sentence puts in time ("in May", "early March") counts.
pub fn _the_month_named_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o606 = v_text.clone(); if rt::truthy(&o606) { o606 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::split(&v_low)?], &[])?;
    'l608: for x607 in rt::iter(&rt::method(&rt::g(n::G__MONTH_IN_TEXT), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x607;
        return Ok(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
    }
    'l610: for x609 in rt::iter(&self::_month_names(&[])?)? {
        v_name = x609;
        if rt::contains(&rt::g(n::G_AMBIGUOUS_MONTHS), &v_name)? {
            continue 'l610;
        }
        if rt::contains(&v_words, &v_name)? {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_month_named_in: rt::Sig = rt::Sig { name: "_the_month_named_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The month the person named a turn or two ago about a trip, or None.
///
/// Only a month in a turn that is about a trip counts. "i moved in january" then "is that a good
/// idea" is not a travel question, and the trip word is what tells the two apart.
pub fn _the_month_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_month = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_said = V::list(vec![]);
    'l612: for x611 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G__MONTH_LOOKS_BACK))?, &V::None, &V::None)?)? {
        v_turn = x611;
        v_text = rt::lower(&rt::str(&{ let o613 = rt::get(&if rt::isa(&v_turn, &[B::dict]) { v_turn.clone() } else { V::dict(rt::Dict::default()) }, rt::k(K + 27 /* user */))?; if rt::truthy(&o613) { o613 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if rt::truthy(&v_text) {
            let _ = rt::method(&v_said, "append", &[v_text.clone()], &[])?;
        }
    }
    'l616: for x615 in rt::iter(&rt::b(B::reversed, &[v_said.clone()], &[])?)? {
        v_text = x615;
        if !rt::truthy(&rt::method(&rt::g(n::G__A_MONTH_OF_A_TRIP), "search", &[v_text.clone()], &[])?) {
            continue 'l616;
        }
        v_month = self::_the_month_named_in(&[v_text.clone()])?;
        if rt::truthy(&v_month) {
            return Ok(v_month.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_month_in_the_chat: rt::Sig = rt::Sig { name: "_the_month_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a month is a good time, for the place the chat is on or in general.
pub fn _the_verdict_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_table = V::Undef;
    let mut v_in_hand = V::Undef;
    'l618: for x617 in rt::iter(&V::tuple(vec![rt::g(n::G_BEST_TIME), rt::g(n::G_WHEN_TO_GO)]))? {
        v_table = x617;
        v_in_hand = self::_the_place_in_the_chat(&[v_memory.clone(), v_table.clone()])?;
        if rt::truthy(&v_in_hand) {
            return Ok(self::_a_month_for_a_place(&[v_in_hand.clone(), rt::index(&v_table, &v_in_hand)?, v_month.clone()])?);
        }
    }
    v_in_hand = self::_the_place_in_the_chat(&[v_memory.clone(), rt::g(n::G__AT_HOME)])?;
    if rt::truthy(&v_in_hand) {
        return Ok(self::_a_week_at_home(&[v_in_hand.clone(), v_month.clone(), rt::index(&rt::g(n::G__AT_HOME), &v_in_hand)?])?);
    }
    if { let mut r619 = false;
    'g619: for x620 in rt::iter(&rt::g(n::G__MONTH_SUN_ASK))? {
    let v_word = x620;
    if rt::contains(&rt::split(&rt::str(&{ let o621 = v_clean.clone(); if rt::truthy(&o621) { o621 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_word)? { r619 = true; break 'g619; }
    }
r619 } {
        return Ok({ let mut s622 = String::new(); rt::push_str(&mut s622, &rt::method(&v_month, "capitalize", &[], &[])?); s622.push_str(": "); rt::push_str(&mut s622, &rt::index(&rt::g(n::G__MONTH_SUN), &v_month)?); s622.push_str("."); V::from(s622) });
    }
    if { let mut r623 = false;
    'g623: for x624 in rt::iter(&rt::g(n::G__A_MONTH_FAULT_ASK))? {
    let v_ask = x624;
    if rt::contains(&rt::lower(&rt::str(&{ let o625 = v_clean.clone(); if rt::truthy(&o625) { o625 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_ask)? { r623 = true; break 'g623; }
    }
r623 } {
        return Ok({ let mut s626 = String::new(); rt::push_str(&mut s626, &rt::method(&v_month, "capitalize", &[], &[])?); s626.push_str(" is "); rt::push_str(&mut s626, &rt::index(&rt::g(n::G__MONTH_VERDICT), &v_month)?); s626.push_str("."); V::from(s626) });
    }
    return Ok({ let mut s627 = String::new(); s627.push_str("Yes, for the place it suits. "); rt::push_str(&mut s627, &rt::method(&v_month, "capitalize", &[], &[])?); s627.push_str(" is "); rt::push_str(&mut s627, &rt::index(&rt::g(n::G__MONTH_VERDICT), &v_month)?); s627.push_str("."); V::from(s627) });
}
static SIG__the_verdict_on: rt::Sig = rt::Sig { name: "_the_verdict_on", params: &["month", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The verdict on the month the chat is on, when the line points back at it.
pub fn _a_month_verdict_pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_month = V::Undef;
    v_clean = rt::str(&{ let o628 = rt::get(&{ let o630 = v_understood.clone(); if rt::truthy(&o630) { o630 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o628) { o628 } else { rt::k(K + 0 /*  */).clone() } });
    if { let mut r631 = false;
    'g631: for x632 in rt::iter(&rt::g(n::G_MONTHS))? {
    let v_name = x632;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::lower(&v_clean)?], &[])?) { r631 = true; break 'g631; }
    }
r631 } {
        return Ok(V::None);
    }
    if { let mut r633 = false;
    'g633: for x634 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x634;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G__A_VERDICT_FILLER), &rt::method(&v_word, "strip", &[rt::k(K + 244 /* .,!?' */).clone()], &[])?)?) { continue; }
    if rt::truthy(&v_word) { r633 = true; break 'g633; }
    }
r633 } {
        return Ok(V::None);
    }
    v_month = self::_the_month_in_the_chat(&[v_memory.clone()])?;
    if !rt::truthy(&v_month) {
        return Ok(V::None);
    }
    return Ok(self::_the_verdict_on(&[v_month.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG__a_month_verdict_pointed_at: rt::Sig = rt::Sig { name: "_a_month_verdict_pointed_at", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A trip planned by the shape of it, with the place's window when the file knows it.
pub fn _trip_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_city = V::Undef;
    let mut v_length = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    let mut v__nights = V::Undef;
    let mut v_place = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_days = V::Undef;
    let mut v_window = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o636 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o636) { o636 } else { { let o635 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o635) { o635 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_city = self::_find_in(&[v_text.clone(), rt::g(n::G_CITY_DAYS)])?;
    v_length = V::None;
    'l638: for x637 in rt::iter(&rt::g(n::G__TRIP_LENGTH))? {
        let w639 = x637;
        let u639 = rt::unpack(&w639, 3)?;
        v_pattern = u639[0].clone();
        v_name = u639[1].clone();
        v__nights = u639[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            v_length = v_name.clone();
            break 'l638;
        }
    }
    v_place = self::_find_in(&[v_text.clone(), rt::g(n::G_BEST_TIME)])?;
    if (rt::truthy(&v_length) && !rt::truthy(&v_place) && !rt::truthy(&rt::method(&rt::g(n::G__TRIP_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if ((rt::contains(&v_text, rt::k(K + 245 /* holiday */))? || rt::contains(&v_text, rt::k(K + 246 /* holidays */))?) && !rt::truthy(&v_length) && !rt::truthy(&v_place)) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_length, "three weeks") {
        v_shape = rt::k(K + 248).clone();
    } else {
        if rt::eq_str(&v_length, "two weeks") {
            v_shape = rt::k(K + 250).clone();
        } else {
            if rt::eq_str(&v_length, "a weekend") {
                v_shape = rt::k(K + 252).clone();
            } else {
                if rt::eq_str(&v_length, "a week") {
                    v_shape = rt::k(K + 254).clone();
                } else {
                    v_shape = rt::k(K + 255).clone();
                }
            }
        }
    }
    v_rest = rt::k(K + 256).clone();
    if rt::truthy(&v_city) {
        v_days = rt::index(&rt::g(n::G_CITY_DAYS), &v_city)?;
        return Ok({ let mut s640 = String::new(); rt::push_str(&mut s640, &rt::method(&v_city, "capitalize", &[], &[])?); s640.push_str(" wants about "); rt::push_str(&mut s640, &rt::index(&rt::g(n::G__DAYS_WORD), &v_days)?); s640.push_str(" full days. "); rt::push_str(&mut s640, &v_rest); V::from(s640) });
    }
    if rt::truthy(&v_place) {
        v_window = rt::method(&rt::index(&rt::method(&rt::index(&rt::g(n::G_BEST_TIME), &v_place)?, "split", &[rt::k(K + 59 /* .  */).clone()], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 53 /* . */).clone()], &[])?;
        return Ok({ let mut s641 = String::new(); rt::push_str(&mut s641, &v_shape); s641.push_str(" For "); rt::push_str(&mut s641, &rt::method(&v_place, "capitalize", &[], &[])?); s641.push_str(" the window is "); rt::push_str(&mut s641, &v_window); s641.push_str(". "); rt::push_str(&mut s641, &v_rest); V::from(s641) });
    }
    return Ok({ let mut s642 = String::new(); rt::push_str(&mut s642, &v_shape); s642.push_str(" "); rt::push_str(&mut s642, &v_rest); V::from(s642) });
}
static SIG__trip_plan: rt::Sig = rt::Sig { name: "_trip_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "How do i keep the cost of the trip down" - the week's price, not a live quote.
///
/// The line has to name the trip as well as the cost: a bare "cheaper" or a budget with a figure
/// in it is a narrowing question the other rows ask better, so this one leaves those alone.
pub fn _holiday_costs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o646 = rt::get(&{ let o648 = v_understood.clone(); if rt::truthy(&o648) { o648 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o646) { o646 } else { { let o643 = rt::get(&{ let o645 = v_understood.clone(); if rt::truthy(&o645) { o645 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o643) { o643 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !{ let mut r649 = false;
    'g649: for x650 in rt::iter(&rt::g(n::G__TRIP_IN_LINE))? {
    let v_word = x650;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_clean.clone()], &[])?) { r649 = true; break 'g649; }
    }
r649 } {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_CHEAPER_TRIP));
}
static SIG__holiday_costs: rt::Sig = rt::Sig { name: "_holiday_costs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line is a vague ask that names only a length of trip.
///
/// The length-of-trip questions have their own answer up the file ("give each place at least
/// three nights"), and a price in the line keeps this row, because a sum with no place is exactly
/// the shortlist question: "i have 200 quid and a few days off where can i go" is this row's.
pub fn _a_shortlist_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o654 = rt::get(&{ let o656 = v_understood.clone(); if rt::truthy(&o656) { o656 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o654) { o654 } else { { let o651 = rt::get(&{ let o653 = v_understood.clone(); if rt::truthy(&o653) { o653 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o651) { o651 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if { let mut r657 = false;
    'g657: for x658 in rt::iter(&rt::g(n::G__A_PRICE))? {
    let v_word = x658;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 26 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 26 /* \\b */))?, v_clean.clone()], &[])?) { r657 = true; break 'g657; }
    }
r657 } {
        return Ok(V::Bool(true));
    }
    if !{ let mut r659 = false;
    'g659: for x660 in rt::iter(&rt::g(n::G__A_VAGUE_ASK))? {
    let v_word = x660;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 26 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 26 /* \\b */))?, v_clean.clone()], &[])?) { r659 = true; break 'g659; }
    }
r659 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r661 = false;
    'g661: for x662 in rt::iter(&rt::g(n::G__A_LENGTH_ONLY))? {
    let v_word = x662;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 26 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 26 /* \\b */))?, v_clean.clone()], &[])?) { r661 = true; break 'g661; }
    }
r661 }));
}
static SIG__a_shortlist_question: rt::Sig = rt::Sig { name: "_a_shortlist_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A holiday with no month and no country named: the shortlist that fits what was asked.
pub fn _where_no_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_clean = rt::lower(&{ let o664 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o664) { o664 } else { { let o663 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o663) { o663 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    'l666: for x665 in rt::iter(&rt::g(n::G_HOLIDAY_WANTS))? {
        let w667 = x665;
        let u667 = rt::unpack(&w667, 2)?;
        v_words = u667[0].clone();
        v_reply = u667[1].clone();
        if { let mut r668 = false;
        'g668: for x669 in rt::iter(&v_words)? {
        let v_word = x669;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_clean.clone()], &[])?) { r668 = true; break 'g668; }
        }
r668 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 257).clone());
}
static SIG__where_no_place: rt::Sig = rt::Sig { name: "_where_no_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The place a wanted trip is to ("benidorm", "lake district"), or "".
pub fn _trip_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G__TRIP_GO), "search", &[rt::lower(&rt::str(&{ let o670 = v_clean.clone(); if rt::truthy(&o670) { o670 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_tail = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    'l672: for x671 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_AIR_HOURS_CITY)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_place = x671;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, v_tail.clone()], &[])?) {
            return Ok(v_place.clone());
        }
    }
    v_words = V::list({ let mut l673: Vec<V> = Vec::new();
    for x674 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 258 /* [a-z][a-z-]* */).clone(), v_tail.clone()], &[])?)? {
    let v_word = x674;
    if !!rt::contains(&rt::g(n::G__PLACE_FILLER), &v_word)? { continue; }
    l673.push(v_word.clone());
    }
l673 });
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G__NOT_A_PLACE), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(&rt::g(n::G__TRIP_SHAPE), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_name = V::list(vec![rt::index(&v_words, &V::Int(0))?]);
    'l676: for x675 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::Int(3), &V::None)?)? {
        v_word = x675;
        if (rt::contains(&rt::g(n::G__PLACE_ENDS), &v_word)? || rt::contains(&rt::g(n::G__NOT_A_PLACE), &v_word)?) {
            break 'l676;
        }
        let _ = rt::method(&v_name, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_name.clone()], &[])?);
}
static SIG__trip_place: rt::Sig = rt::Sig { name: "_trip_place", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a trip wanted, rather than a want with a place that is not a trip.
pub fn _a_trip_is_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_place = V::Undef;
    let mut v_known = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o680 = rt::get(&{ let o682 = v_understood.clone(); if rt::truthy(&o682) { o682 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o680) { o680 } else { { let o677 = rt::get(&{ let o679 = v_understood.clone(); if rt::truthy(&o679) { o679 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o677) { o677 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 259 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_REFUSAL), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 260 /* \\bstag\\b|\\bhen (?:do|weekend|night)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__SOMEONE_ELSE)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_WANTS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NO_TRIP_WANTED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__NOT_A_PLACE)], &[])?) || rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__NOT_A_TRIP_EVENT)], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_place = self::_trip_place(&[v_clean.clone()])?;
    v_known = rt::add(&rt::add(&rt::b(B::list, &[rt::g(n::G_WHERE_TO_GO)], &[])?, &rt::b(B::list, &[rt::g(n::G_COUNTRY_ALIASES)], &[])?)?, &rt::b(B::list, &[rt::g(n::G_CITIES)], &[])?)?;
    if (rt::truthy(&v_place) && !{ let mut r683 = false;
    'g683: for x684 in rt::iter(&v_known)? {
    let v_word = x684;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_clean.clone()], &[])?) { r683 = true; break 'g683; }
    }
r683 }) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__TRIP_SHAPE)], &[])?) {
        return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 261 /* \\b(?:go|going|get|getting)\\s+(?:home|back|in|out)\\b */).clone(), v_clean.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_trip_is_wanted: rt::Sig = rt::Sig { name: "_a_trip_is_wanted", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A trip somebody wants, rather than a question about where to go.
pub fn _want_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_known = V::Undef;
    let mut v_place = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o688 = rt::get(&{ let o690 = v_understood.clone(); if rt::truthy(&o690) { o690 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o688) { o688 } else { { let o685 = rt::get(&{ let o687 = v_understood.clone(); if rt::truthy(&o687) { o687 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o685) { o685 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_REFUSAL), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 260 /* \\bstag\\b|\\bhen (?:do|weekend|night)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__STAG_DO));
    }
    v_known = rt::add(&rt::add(&rt::b(B::list, &[rt::g(n::G_WHERE_TO_GO)], &[])?, &rt::b(B::list, &[rt::g(n::G_COUNTRY_ALIASES)], &[])?)?, &rt::b(B::list, &[rt::g(n::G_CITIES)], &[])?)?;
    if { let mut r691 = false;
    'g691: for x692 in rt::iter(&v_known)? {
    let v_word = x692;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_clean.clone()], &[])?) { r691 = true; break 'g691; }
    }
r691 } {
        return Ok(V::None);
    }
    v_place = self::_trip_place(&[v_clean.clone()])?;
    if rt::truthy(&v_place) {
        v_name = rt::method(&v_place, "title", &[], &[])?;
        return Ok(rt::add(&v_name, rt::k(K + 262))?);
    }
    return Ok(self::_where_no_place(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__want_a_trip: rt::Sig = rt::Sig { name: "_want_a_trip", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks what food to take or cook for a place, not what kit to pack.
///
/// The kit rows in this file own "what should i take to the beach", "what do i need to take
/// camping" and "what should i pack for spain", and a food word in the same line is the picnic's
/// or the guest's-dish question, not the kit's: "what food should i bring to the beach" came back
/// as a warm-week clothes list and "what food should i bring camping" as a tent. A line that
/// names food and asks what to carry or cook is answered by the food rows, so the kit stands
/// aside - the same way the guest's dish stands aside for a cook ask.
pub fn _not_a_food_to_carry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_carry = V::Undef;
    v_line = { let o694 = v_understood.clone(); if rt::truthy(&o694) { o694 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::lower(&rt::str(&{ let o696 = rt::get(&v_line, rt::k(K + 1 /* clean */))?; if rt::truthy(&o696) { o696 } else { { let o695 = rt::get(&v_line, rt::k(K + 3 /* text */))?; if rt::truthy(&o695) { o695 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 259 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if !rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__FOOD_TO_CARRY)], &[])?) {
        return Ok(V::Bool(true));
    }
    v_carry = rt::k(K + 263).clone();
    return Ok(V::Bool(!{ let mut r697 = false;
    'g697: for x698 in rt::iter(&v_carry)? {
    let v_word = x698;
    if rt::contains(&v_words, &v_word)? { r697 = true; break 'g697; }
    }
r697 }));
}
static SIG__not_a_food_to_carry: rt::Sig = rt::Sig { name: "_not_a_food_to_carry", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What goes in the bag for a warm week, with the reason the weather gives for it.
pub fn _warm_week_pack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_months = V::Undef;
    let mut v_seasons = V::Undef;
    v_clean = rt::str(&{ let o702 = rt::get(&{ let o704 = v_understood.clone(); if rt::truthy(&o704) { o704 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o702) { o702 } else { { let o699 = rt::get(&{ let o701 = v_understood.clone(); if rt::truthy(&o701) { o701 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o699) { o699 } else { rt::k(K + 0 /*  */).clone() } } } });
    let w705 = self::_time_terms(&[v_clean.clone(), V::Bool(true)])?;
    let u705 = rt::unpack(&w705, 2)?;
    v_months = u705[0].clone();
    v_seasons = u705[1].clone();
    if (rt::meets(&v_months, &rt::const_set(rt::k(K + 264), true))? || rt::meets(&v_seasons, &rt::const_set(rt::k(K + 265), false))?) {
        return Ok(rt::add(rt::k(K + 266 /* For a warm summer week:  */), &rt::method(&rt::g(n::G__WARM_WEEK), "replace", &[rt::k(K + 267 /* one long-sleeved layer and a light waterproof, plus */).clone(), rt::k(K + 268).clone()], &[])?)?);
    }
    if rt::meets(&v_months, &rt::const_set(rt::k(K + 269), true))? {
        return Ok(rt::add(rt::k(K + 270 /* For a warm week out of high summer:  */), &rt::method(&rt::g(n::G__WARM_WEEK), "replace", &[rt::k(K + 267 /* one long-sleeved layer and a light waterproof, plus */).clone(), rt::k(K + 271).clone()], &[])?)?);
    }
    return Ok(rt::add(rt::k(K + 272 /* For a warm week:  */), &rt::g(n::G__WARM_WEEK))?);
}
static SIG__warm_week_pack: rt::Sig = rt::Sig { name: "_warm_week_pack", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cold_drinks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o707 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o707) { o707 } else { { let o706 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o706) { o706 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if { let mut r708 = false;
    'g708: for x709 in rt::iter(rt::k(K + 273))? {
    let v_word = x709;
    if rt::contains(&v_said, &v_word)? { r708 = true; break 'g708; }
    }
r708 } {
        return Ok(rt::k(K + 274).clone());
    }
    return Ok(rt::k(K + 275).clone());
}
static SIG__cold_drinks: rt::Sig = rt::Sig { name: "_cold_drinks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the chat has already been given this window, or the part of it that carries.
pub fn _the_window_is_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_window = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o710 = v_window.clone(); if rt::truthy(&o710) { o710 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_first = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 276 /* ,? when |,? and (?:the|it) |\\.  */).clone(), v_said.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 277 /*  .;, */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_first)?)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l711: Vec<V> = Vec::new();
    for x712 in rt::iter(&{ let o713 = rt::get(&{ let o715 = v_memory.clone(); if rt::truthy(&o715) { o715 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* turns */))?; if rt::truthy(&o713) { o713 } else { V::list(vec![]) } })? {
    let v_turn = x712;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l711.push(v_turn.clone());
    }
l711 });
    'l717: for x716 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
        v_turn = x716;
        if rt::contains(&rt::lower(&rt::str(&{ let o718 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o718) { o718 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_first)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_window_is_read: rt::Sig = rt::Sig { name: "_the_window_is_read", params: &["memory", "window"], positional: 2, vararg: false, kwarg: false };

/// Whether a verdict in this shape about this place is already on the screen.
///
/// Asked for one month after another, "No, December is not in the window for Spain: April to
/// June and September to October" says the window a second time for nothing: "either" is the
/// whole of what the third month adds.
pub fn _the_same_verdict_was_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_tail = a[1].clone();
    let mut v_said_tail = V::Undef;
    let mut v_turns = V::Undef;
    v_said_tail = rt::lower(&rt::strip(&rt::str(&{ let o719 = v_tail.clone(); if rt::truthy(&o719) { o719 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_said_tail) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l720: Vec<V> = Vec::new();
    for x721 in rt::iter(&{ let o722 = rt::get(&{ let o724 = v_memory.clone(); if rt::truthy(&o724) { o724 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* turns */))?; if rt::truthy(&o722) { o722 } else { V::list(vec![]) } })? {
    let v_turn = x721;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l720.push(v_turn.clone());
    }
l720 });
    return Ok(V::Bool({ let mut r725 = false;
    'g725: for x726 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
    let v_turn = x726;
    if rt::contains(&rt::lower(&rt::str(&{ let o727 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o727) { o727 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_said_tail)? { r725 = true; break 'g725; }
    }
r725 }));
}
static SIG__the_same_verdict_was_given: rt::Sig = rt::Sig { name: "_the_same_verdict_was_given", params: &["memory", "tail"], positional: 2, vararg: false, kwarg: false };

/// The month row, answering with the verdict alone when the window is already read.
pub fn _a_month_verdict_once(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_month = V::Undef;
    let mut v_said = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_window = V::Undef;
    let mut v_label = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_marker = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    let mut v_names_a_month = V::Undef;
    let mut v_outside = V::Undef;
    v_here = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_memory, &[B::dict]) {
        v_here = rt::str(&{ let o728 = rt::get(&{ let o730 = rt::get(&v_memory, rt::k(K + 278 /* understood */))?; if rt::truthy(&o730) { o730 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o728) { o728 } else { rt::k(K + 0 /*  */).clone() } });
    }
    if (rt::truthy(&v_here) && rt::is_none(&self::_the_month_of(&[{ let mut d731 = rt::Dict::default();
rt::dict_put(&mut d731, rt::k(K + 1 /* clean */).clone(), v_here.clone())?;
V::dict(d731) }])?) && { let mut r732 = false;
    'g732: for x733 in rt::iter(&rt::g(n::G__A_TIME_VERDICT_ASK))? {
    let v_ask = x733;
    if rt::contains(&v_here, &v_ask)? { r732 = true; break 'g732; }
    }
r732 }) {
        v_month = self::_the_month_of(&[v_understood.clone()])?;
        if rt::truthy(&v_month) {
            return Ok(self::_the_verdict_on(&[v_month.clone(), v_memory.clone(), v_here.clone()])?);
        }
    }
    v_said = self::_month_destination(&[v_memory.clone(), v_understood.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 279 /* Yes,  */).clone()], &[])?) && rt::contains(&v_said, &rt::g(n::G__YES_THE_WINDOW))?) {
        let w734 = rt::method(&v_said, "partition", &[rt::k(K + 160 /* :  */).clone()], &[])?;
        let u734 = rt::unpack(&w734, 3)?;
        v_head = u734[0].clone();
        v__ = u734[1].clone();
        v_window = u734[2].clone();
        if !rt::truthy(&self::_the_window_is_read(&[v_memory.clone(), v_window.clone()])?) {
            return Ok(v_said.clone());
        }
        v_label = rt::index(&rt::method(&v_head, "split", &[rt::g(n::G__YES_THE_WINDOW), V::Int(1)], &[])?, &V::Int(1))?;
        v_tail = rt::add(&rt::g(n::G__YES_THE_WINDOW), &v_label)?;
        return Ok(rt::add(&v_head, &if rt::truthy(&self::_the_same_verdict_was_given(&[v_memory.clone(), v_tail.clone()])?) { rt::k(K + 280 /*  too. */).clone() } else { rt::k(K + 53 /* . */).clone() })?);
    }
    if (rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 281 /* No,  */).clone()], &[])?) && rt::contains(&v_said, &rt::g(n::G__NO_THE_WINDOW))?) {
        v_marker = 'n735: {         for x736 in rt::iter(rt::k(K + 282))? {
        let v_one = x736;
        if !rt::contains(&v_said, &v_one)? { continue; }
        break 'n735 v_one.clone();
        }
rt::k(K + 0 /*  */).clone() };
        let w737 = if rt::truthy(&v_marker) { rt::method(&v_said, "partition", &[v_marker.clone()], &[])? } else { V::tuple(vec![v_said.clone(), rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()]) };
        let u737 = rt::unpack(&w737, 3)?;
        v_head = u737[0].clone();
        v__ = u737[1].clone();
        v_rest = u737[2].clone();
        if (!rt::truthy(&v_rest) || !rt::truthy(&self::_the_window_is_read(&[v_memory.clone(), v_rest.clone()])?)) {
            return Ok(v_said.clone());
        }
        v_label = rt::index(&rt::method(&v_head, "split", &[rt::g(n::G__NO_THE_WINDOW), V::Int(1)], &[])?, &V::Int(1))?;
        v_tail = rt::add(&rt::g(n::G__NO_THE_WINDOW), &v_label)?;
        return Ok(rt::add(&v_head, &if rt::truthy(&self::_the_same_verdict_was_given(&[v_memory.clone(), v_tail.clone()])?) { rt::k(K + 283 /*  either. */).clone() } else { rt::k(K + 53 /* . */).clone() })?);
    }
    let w738 = rt::method(&v_said, "partition", &[rt::k(K + 160 /* :  */).clone()], &[])?;
    let u738 = rt::unpack(&w738, 3)?;
    v_label = u738[0].clone();
    v__ = u738[1].clone();
    v_window = u738[2].clone();
    if (!rt::truthy(&v_window) || !rt::truthy(&self::_the_window_is_read(&[v_memory.clone(), v_window.clone()])?)) {
        return Ok(v_said.clone());
    }
    v_month = self::_the_month_of(&[v_understood.clone()])?;
    v_first = rt::method(&rt::index(&rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 284 /* ,? when |\\.  */).clone(), v_window.clone()], &[])?, &V::Int(0))?, "split", &[rt::k(K + 93 /* : */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 277 /*  .;, */).clone()], &[])?;
    v_names_a_month = V::Bool({ let mut r739 = false;
    'g739: for x740 in rt::iter(&rt::g(n::G_MONTHS))? {
    let v_name = x740;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::lower(&v_first)?], &[])?) { r739 = true; break 'g739; }
    }
r739 });
    if (rt::truthy(&v_month) && rt::truthy(&v_names_a_month)) {
        v_outside = rt::add(rt::k(K + 285 /* is not in the window for  */), &v_label)?;
        if rt::truthy(&self::_the_same_verdict_was_given(&[v_memory.clone(), v_outside.clone()])?) {
            return Ok({ let mut s741 = String::new(); s741.push_str("No, "); rt::push_str(&mut s741, &rt::method(&v_month, "capitalize", &[], &[])?); s741.push_str(" "); rt::push_str(&mut s741, &v_outside); s741.push_str(" either."); V::from(s741) });
        }
        return Ok({ let mut s742 = String::new(); s742.push_str("No, "); rt::push_str(&mut s742, &rt::method(&v_month, "capitalize", &[], &[])?); s742.push_str(" "); rt::push_str(&mut s742, &v_outside); s742.push_str(": "); rt::push_str(&mut s742, &v_first); s742.push_str("."); V::from(s742) });
    }
    return Ok(v_said.clone());
}
static SIG__a_month_verdict_once: rt::Sig = rt::Sig { name: "_a_month_verdict_once", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The month the line names, the longest name first, or None.
pub fn _the_month_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o746 = rt::get(&{ let o748 = v_understood.clone(); if rt::truthy(&o748) { o748 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o746) { o746 } else { { let o743 = rt::get(&{ let o745 = v_understood.clone(); if rt::truthy(&o745) { o745 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o743) { o743 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    'l750: for x749 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MONTHS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x749;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_clean.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_month_of: rt::Sig = rt::Sig { name: "_the_month_of", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line that does not mention eating.
///
/// It began as a fence for a line about getting somewhere, because "how do i get from the
/// airport to the centre of rome" has a city and a "cheap"-like word in no sense at all. Then
/// "is budapest cheap" reached this row on the word "cheap" alone and was told three habits for
/// eating cheaply in any city, when the question was what a day there costs: the same shape,
/// with the way there replaced by the cost. So the row now wants an eating word in the line,
/// which is the one thing both of those lines lack.
pub fn _a_way_there_needs_no_eating(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o751 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o751) { o751 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__AN_EATING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__VALUE_EATING), "search", &[v_clean.clone()], &[])?))));
}
static SIG__a_way_there_needs_no_eating: rt::Sig = rt::Sig { name: "_a_way_there_needs_no_eating", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line with a weight in it: "how long does a 5kg turkey take".
///
/// Turkey is a country, so the stay-length rows read a bird for the oven as a holiday and
/// answered "three full days in Istanbul, not counting the day you arrive". A weight is the
/// one thing a stay is never asked with, so the row stands down and the cooking row gets it.
pub fn _a_weight_is_the_kitchen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_weight(&[v_understood.clone()])?)));
}
static SIG__a_weight_is_the_kitchen: rt::Sig = rt::Sig { name: "_a_weight_is_the_kitchen", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line names a plane and no way to get there on the ground.
pub fn _a_comparison_needs_two_ways(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o752 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o752) { o752 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PLANE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_WAY_ON_THE_GROUND), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_comparison_needs_two_ways: rt::Sig = rt::Sig { name: "_a_comparison_needs_two_ways", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "Is it safe there", "is lisbon safe": the habits, for the city the chat is on.
///
/// No entry says a place is safe or unsafe, because nobody can: the answer is the habits that
/// work anywhere and the hotel desk, which knows this week's streets. The city comes from the
/// line or from the last few turns, so a question with no place in it ("i left the chicken out
/// overnight" / "is it safe") is left to the entry that owns it.
pub fn _a_place_it_might_not_be_safe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_city = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o753 = rt::get(&{ let o755 = v_understood.clone(); if rt::truthy(&o755) { o755 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o753) { o753 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_city = self::_find_in(&[v_clean.clone(), rt::g(n::G_CITIES)])?;
    if !rt::truthy(&v_city) {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
        'l758: for x756 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { rt::slice(&{ let o757 = v_turns.clone(); if rt::truthy(&o757) { o757 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
            v_turn = x756;
            if !rt::isa(&v_turn, &[B::dict]) {
                continue 'l758;
            }
            v_city = { let o760 = self::_find_in(&[rt::lower(&rt::str(&{ let o761 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o761) { o761 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::g(n::G_CITIES)])?; if rt::truthy(&o760) { o760 } else { self::_find_in(&[rt::lower(&rt::str(&{ let o759 = rt::get(&v_turn, rt::k(K + 45 /* bot */))?; if rt::truthy(&o759) { o759 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::g(n::G_CITIES)])? } };
            if rt::truthy(&v_city) {
                break 'l758;
            }
        }
    }
    if !rt::truthy(&v_city) {
        return Ok(V::None);
    }
    return Ok({ let mut s762 = String::new(); s762.push_str("Nobody can promise "); rt::push_str(&mut s762, &rt::method(&v_city, "title", &[], &[])?); s762.push_str(" is safe, and anyone selling that is selling something. What keeps you out of trouble there is the ordinary kit: busy, lit streets, more so after dark, the metro or a licensed taxi rather than a shortcut, the phone out of sight and the bag in front of you, and the two or three streets the hotel desk tells you to avoid - they know this week's answer better than any guide. Keep the hotel's address on you and the local emergency number in your phone."); V::from(s762) });
}
static SIG__a_place_it_might_not_be_safe: rt::Sig = rt::Sig { name: "_a_place_it_might_not_be_safe", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line is about an illness in the house and names no journey at all.
pub fn _a_journey_not_a_treatment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o766 = rt::get(&{ let o768 = v_understood.clone(); if rt::truthy(&o768) { o768 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o766) { o766 } else { { let o763 = rt::get(&{ let o765 = v_understood.clone(); if rt::truthy(&o765) { o765 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o763) { o763 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_JOURNEY_SAID), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_TREATMENT_AT_HOME), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_journey_not_a_treatment: rt::Sig = rt::Sig { name: "_a_journey_not_a_treatment", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless "train" in the line is the verb: training for something, not a rail trip.
pub fn _a_journey_not_training(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o769 = rt::get(&{ let o771 = v_understood.clone(); if rt::truthy(&o771) { o771 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o769) { o769 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__TRAINS_FOR), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_journey_not_training: rt::Sig = rt::Sig { name: "_a_journey_not_training", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the "coach" in the line is a person who runs sessions, or a sofa.
///
/// "i need a new coach for the living room" matched this row on "coach for" and was given a
/// packing list for a long journey. A coach is three things and the rest of the sentence says
/// which (bot/understanding/senses.py): a vehicle, the person who takes a session, and the old
/// word for a sofa the line wants a new one of.
pub fn _a_coach_is_a_journey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_sense = V::Undef;
    v_sense = { let o773 = rt::get(&{ let o775 = v_understood.clone(); if rt::truthy(&o775) { o775 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 286 /* sense */))?; if rt::truthy(&o773) { o773 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(!rt::contains(rt::k(K + 287), &rt::get(&v_sense, rt::k(K + 288 /* coach */))?)?));
}
static SIG__a_coach_is_a_journey: rt::Sig = rt::Sig { name: "_a_coach_is_a_journey", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row's one guard: a rail trip rather than training, and a coach that is a vehicle.
pub fn _the_journey_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o776 = self::_a_journey_not_training(&[v_understood.clone()])?; if !rt::truthy(&o776) { o776 } else { self::_a_coach_is_a_journey(&[v_understood.clone()])? } });
}
static SIG__the_journey_in_the_line: rt::Sig = rt::Sig { name: "_the_journey_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The situation the line named opens the reply, so aquaplaning is not given the jam advice.
pub fn _drive_in_traffic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::add(&V::list(vec![rt::lower(&rt::str(&{ let o777 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o777) { o777 } else { rt::k(K + 0 /*  */).clone() } }))?]), &V::list({ let mut l778: Vec<V> = Vec::new();
    for x779 in rt::iter(&{ let o780 = rt::get(&v_understood, rt::k(K + 12 /* words */))?; if rt::truthy(&o780) { o780 } else { V::list(vec![]) } })? {
    let v_word = x779;
    l778.push(rt::lower(&rt::str(&v_word))?);
    }
l778 }))?], &[])?;
    'l782: for x781 in rt::iter(&rt::g(n::G__TRAFFIC_SITUATIONS))? {
        let w783 = x781;
        let u783 = rt::unpack(&w783, 2)?;
        v_words = u783[0].clone();
        v_reply = u783[1].clone();
        if { let mut r784 = false;
        'g784: for x785 in rt::iter(&v_words)? {
        let v_word = x785;
        if rt::contains(&v_text, &v_word)? { r784 = true; break 'g784; }
        }
r784 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::g(n::G__JAM_REPLY));
}
static SIG__drive_in_traffic: rt::Sig = rt::Sig { name: "_drive_in_traffic", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a word in the line says it is about something other than the plate.
///
/// The row is chosen on the country and an ask word, which is narrow enough for a line that
/// names the country itself: "is the food safe in mexico", "what should i avoid eating in
/// india", "can i take food into the eu" and "i'm from portugal, what should i eat" all name
/// the country, so no fence on the row's choosing keeps the dish card off them. The same words
/// that stand the row down at choosing time are read again here, in the one place every dish
/// reply comes from, so a line the row should not answer gets its own answer back.
pub fn _not_a_plate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r786 = false;
    'g786: for x787 in rt::iter(&rt::g(n::G__FOOD_NOT_A_TRIP))? {
    let v_word = x787;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 32 /* (?![a-z]) */))?, v_clean.clone()], &[])?) { r786 = true; break 'g786; }
    }
r786 }));
}
static SIG__not_a_plate: rt::Sig = rt::Sig { name: "_not_a_plate", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What to eat in the country the line names, or the one the chat is going to.
pub fn _food_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_place = V::Undef;
    let mut v_city = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o789 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o789) { o789 } else { { let o788 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o788) { o788 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&self::_not_a_plate(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_find_in(&[v_clean.clone(), rt::g(n::G_CHEAP_EATS)])?) {
        return Ok(V::None);
    }
    v_place = self::_find_in(&[v_clean.clone(), rt::g(n::G_FOOD_IN)])?;
    if !rt::truthy(&v_place) {
        v_place = rt::method(&rt::g(n::G_FOOD_ADJECTIVES), "get", &[{ let o790 = self::_find_in(&[v_clean.clone(), rt::g(n::G_FOOD_ADJECTIVES)])?; if rt::truthy(&o790) { o790 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
    }
    if !rt::truthy(&v_place) {
        v_city = self::_find_in(&[v_clean.clone(), rt::g(n::G_CITY_COUNTRY)])?;
        v_place = rt::method(&rt::g(n::G_CITY_COUNTRY), "get", &[{ let o791 = v_city.clone(); if rt::truthy(&o791) { o791 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
    }
    if !rt::truthy(&v_place) {
        v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_CITY_COUNTRY)])?;
        v_place = rt::method(&rt::g(n::G_CITY_COUNTRY), "get", &[{ let o792 = v_city.clone(); if rt::truthy(&o792) { o792 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 0 /*  */).clone()], &[])?;
        if !rt::truthy(&v_place) {
            v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_FOOD_IN)])?;
        }
        if (rt::truthy(&v_place) && !rt::truthy(&self::_a_trip_to(&[v_place.clone(), v_memory.clone(), v_understood.clone()])?)) {
            return Ok(V::None);
        }
    }
    if !rt::contains(&rt::g(n::G_FOOD_IN), &v_place)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 289), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_name = if rt::eq_str(&v_place, "usa") { rt::k(K + 291 /* the USA */).clone() } else { rt::method(&v_place, "title", &[], &[])? };
    return Ok({ let mut s793 = String::new(); s793.push_str("In "); rt::push_str(&mut s793, &v_name); s793.push_str(": "); rt::push_str(&mut s793, &rt::index(&rt::g(n::G_FOOD_IN), &v_place)?); V::from(s793) });
}
static SIG__food_there: rt::Sig = rt::Sig { name: "_food_there", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to have with you before a trip, and the plug and water for the place they name.
pub fn _trip_essentials(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_place = V::Undef;
    let mut v_letter = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_note = V::Undef;
    let mut v_bits = V::Undef;
    v_text = rt::k(K + 292).clone();
    v_place = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_PLUG_TYPES)])?;
    if rt::truthy(&v_place) {
        let w794 = rt::index(&rt::g(n::G_PLUG_TYPES), &v_place)?;
        let u794 = rt::unpack(&w794, 3)?;
        v_letter = u794[0].clone();
        v_shape = u794[1].clone();
        v_note = u794[2].clone();
        v_bits = V::list(vec![]);
        if !rt::eq_str(&v_letter, "G") {
            let _ = rt::method(&v_bits, "append", &[{ let mut s795 = String::new(); rt::push_str(&mut s795, &rt::method(&v_place, "title", &[], &[])?); s795.push_str(" uses type "); rt::push_str(&mut s795, &v_letter); s795.push_str(" sockets, so British plugs need an adapter"); V::from(s795) }], &[])?;
        }
        if rt::contains(&rt::g(n::G_WATER), &v_place)? {
            if rt::truthy(&rt::index(&rt::g(n::G_WATER), &v_place)?) {
                let _ = rt::method(&v_bits, "append", &[rt::k(K + 293 /* the tap water is fine to drink */).clone()], &[])?;
            } else {
                let _ = rt::method(&v_bits, "append", &[rt::k(K + 294 /* the tap water is not safe to drink, so bottled or filtered */).clone()], &[])?;
            }
        }
        if rt::truthy(&v_bits) {
            let z796 = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::method(rt::k(K + 295 /* ;  */), "join", &[v_bits.clone()], &[])?)?, rt::k(K + 53 /* . */))?;
            rt::iadd(&mut v_text, &z796)?;
        }
    }
    return Ok(v_text.clone());
}
static SIG__trip_essentials: rt::Sig = rt::Sig { name: "_trip_essentials", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "flat" is the home it lives in, or a thing that came out that way.
pub fn _not_the_flat_the_ground(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = { let o798 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o798) { o798 } else { { let o797 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o797) { o797 } else { rt::k(K + 0 /*  */).clone() } } } };
        if !rt::truthy(&v_said) {
            v_said = rt::method(rt::k(K + 2 /*   */), "join", &[{ let o799 = rt::get(&v_understood, rt::k(K + 12 /* words */))?; if rt::truthy(&o799) { o799 } else { rt::k(K + 14).clone() } }], &[])?;
        }
        if !rt::truthy(&crate::knowledge::lookup::not_the_flat_of_something_made(&[v_understood.clone()])?) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_WALK_IS_SAID), "search", &[rt::str(&v_said)], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(crate::knowledge::lookup::not_the_flat_you_live_in(&[v_understood.clone()])?);
}
static SIG__not_the_flat_the_ground: rt::Sig = rt::Sig { name: "_not_the_flat_the_ground", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the reading has placed the line at somebody's care home rather than a border.
pub fn _a_visit_to_a_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_care = V::Undef;
    v_care = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o801 = v_understood.clone(); if rt::truthy(&o801) { o801 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 296 /* care_home */))? } else { V::None };
    return Ok(V::Bool((rt::isa(&v_care, &[B::dict]) && rt::eq_str(&rt::str(&{ let o803 = rt::get(&v_care, rt::k(K + 298 /* shape */))?; if rt::truthy(&o803) { o803 } else { rt::k(K + 0 /*  */).clone() } }), "bring"))));
}
static SIG__a_visit_to_a_home: rt::Sig = rt::Sig { name: "_a_visit_to_a_home", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The (count, unit) the passport has left, or None when no length is about the passport.
///
/// Every length in the line is weighed by how close it sits to a word about the passport running
/// out ("passport", "valid", "expires", "left", "enough"); the nearest one wins, and a line
/// whose only lengths sit far from any of those has said nothing about the time left. A journey
/// word is the fallback set, so "can i fly with 2 months" is still read, and the trip's own
/// length ("my trip is 10 days", "travel for 2 weeks") is never the one that counts.
pub fn _the_time_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_marks = V::Undef;
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    let mut v_away = V::Undef;
    v_words = rt::split(&v_said)?;
    v_marks = V::list({ let mut l804: Vec<V> = Vec::new();
    for x805 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u806 = rt::unpack(&x805, 2)?;
    let v_i = u806[0].clone();
    let v_word = u806[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_PASSPORT), "search", &[v_word.clone()], &[])?) { continue; }
    l804.push(v_i.clone());
    }
l804 });
    if !rt::truthy(&v_marks) {
        v_marks = V::list({ let mut l807: Vec<V> = Vec::new();
        for x808 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let u809 = rt::unpack(&x808, 2)?;
        let v_i = u809[0].clone();
        let v_word = u809[1].clone();
        if !rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_JOURNEY), "search", &[v_word.clone()], &[])?) { continue; }
        l807.push(v_i.clone());
        }
l807 });
    }
    if !rt::truthy(&v_marks) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l811: for x810 in rt::iter(&rt::method(&rt::g(n::G__A_TIME_LEFT), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x810;
        v_first = V::int(rt::len(&rt::split(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)?);
        v_last = rt::sub(&rt::add(&v_first, &V::int(rt::len(&rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?))?, &V::Int(1))?;
        v_away = rt::b(B::min, &[rt::generator({ let mut l812: Vec<V> = Vec::new();
        for x813 in rt::iter(&v_marks)? {
        let v_mark = x813;
        for x814 in rt::iter(&V::tuple(vec![v_first.clone(), v_last.clone()]))? {
        let v_word = x814;
        l812.push(rt::b(B::abs, &[rt::sub(&v_mark, &v_word)?], &[])?);
        }
        }
l812 })], &[])?;
        if rt::gt(&v_away, &rt::g(n::G__NEAR_ENOUGH))? {
            continue 'l811;
        }
        if (rt::is_none(&v_best) || rt::lt(&v_away, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_away.clone(), rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?]);
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![rt::index(&v_best, &V::Int(1))?, rt::index(&v_best, &V::Int(2))?]));
}
static SIG__the_time_left: rt::Sig = rt::Sig { name: "_the_time_left", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// No when the line says less than six months is left, and nothing it does not decide.
pub fn _the_passport_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_too_little = V::Undef;
    let mut v_match = V::Undef;
    let mut v_token = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_count = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { { let o816 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o816) { o816 } else { { let o815 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o815) { o815 } else { rt::k(K + 0 /*  */).clone() } } } } } else { rt::k(K + 0 /*  */).clone() };
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&v_said))?, "replace", &[rt::k(K + 299 /* ’ */).clone(), rt::k(K + 300 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_VALIDITY_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_too_little = rt::k(K + 301 /* No - that is too little time left */).clone();
    if rt::truthy(&rt::method(&rt::g(n::G__UNDER_SIX), "search", &[v_said.clone()], &[])?) {
        return Ok(v_too_little.clone());
    }
    v_match = self::_the_time_left(&[v_said.clone()])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w817 = v_match.clone();
    let u817 = rt::unpack(&w817, 2)?;
    v_token = u817[0].clone();
    v_unit = u817[1].clone();
    v_count = if rt::truthy(&rt::method(&v_token, "isdigit", &[], &[])?) { rt::b(B::int, &[v_token.clone()], &[])? } else { rt::method(&rt::g(n::G__NUMBER_WORDS), "get", &[v_token.clone(), V::Int(99)], &[])? };
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 302 /* day */).clone()], &[])?) {
        return Ok(v_too_little.clone());
    }
    if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 303 /* week */).clone()], &[])?) && rt::lt(&v_count, &V::Int(26))?) {
        return Ok(v_too_little.clone());
    }
    if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 304 /* month */).clone()], &[])?) && rt::lt(&v_count, &V::Int(6))?) {
        return Ok(v_too_little.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_passport_verdict: rt::Sig = rt::Sig { name: "_the_passport_verdict", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The two wordings of the same answer, picked per conversation.
pub fn _read_timetable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 305).clone(), rt::k(K + 306).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__read_timetable: rt::Sig = rt::Sig { name: "_read_timetable", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks what to see, which is the city guide's line.
pub fn _a_verdict_not_a_guide(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o818 = rt::get(&{ let o820 = v_understood.clone(); if rt::truthy(&o820) { o820 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o818) { o818 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 2 /*   */))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__GUIDE_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_verdict_not_a_guide: rt::Sig = rt::Sig { name: "_a_verdict_not_a_guide", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict for the city the line names, or the one the last turn or two named.
pub fn _the_family_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_city = V::Undef;
    v_city = self::_place_in(&[v_memory.clone(), v_understood.clone(), rt::g(n::G_FAMILY_VERDICT)])?;
    if !rt::truthy(&v_city) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_FAMILY_VERDICT), &v_city)?);
}
static SIG__the_family_verdict: rt::Sig = rt::Sig { name: "_the_family_verdict", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _comes_across_a_border(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o822 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o822) { o822 } else { { let o821 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o821) { o821 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok({ let o823 = crate::knowledge::geography::crosses_a_border(&[v_line.clone()])?; if !rt::truthy(&o823) { o823 } else { V::Bool(!rt::truthy(&crate::knowledge::geography::carries_it_out_of_britain(&[v_line.clone()])?)) } });
}
static SIG__comes_across_a_border: rt::Sig = rt::Sig { name: "_comes_across_a_border", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Getting to the airport: the early-flight problem when the line says early.
pub fn _to_the_airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::list({ let mut l824: Vec<V> = Vec::new();
    for x825 in rt::iter(&{ let o826 = rt::get(&v_understood, rt::k(K + 12 /* words */))?; if rt::truthy(&o826) { o826 } else { rt::k(K + 14).clone() } })? {
    let v_word = x825;
    l824.push(rt::lower(&rt::str(&v_word))?);
    }
l824 });
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r827 = false;
    'g827: for x828 in rt::iter(&rt::g(n::G__EARLY_FLIGHT))? {
    let v_key = x828;
    if (rt::contains(&v_words, &v_key)? || rt::contains(&v_text, &v_key)?) { r827 = true; break 'g827; }
    }
r827 } {
        return Ok(rt::g(n::G__AIRPORT_EARLY_REPLY));
    }
    return Ok(rt::g(n::G__TO_THE_AIRPORT));
}
static SIG__to_the_airport: rt::Sig = rt::Sig { name: "_to_the_airport", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _network(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_code = V::Undef;
    if rt::contains(&rt::g(n::G__NETWORK_FIX), &v_place)? {
        return Ok(rt::index(&rt::g(n::G__NETWORK_FIX), &v_place)?);
    }
    v_code = rt::index(&rt::index(&rt::g(n::G__PLACE), &v_place)?, &V::Int(2))?;
    if rt::eq_str(&v_code, "other") {
        return Ok(v_place.clone());
    }
    return Ok(rt::method(&rt::g(n::G__NETWORK_NAME), "get", &[v_code.clone(), v_code.clone()], &[])?);
}
static SIG__network: rt::Sig = rt::Sig { name: "_network", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The place names in the line, longest first, so "new york" is not also "york".
pub fn _places_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_start = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_overlaps = V::Undef;
    v_found = V::list(vec![]);
    'l830: for x829 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G__PLACE)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x829;
        v_start = V::Int(0);
        'l831: loop {
            v_at = rt::method(&v_said, "find", &[v_name.clone(), v_start.clone()], &[])?;
            if rt::lt(&v_at, &V::Int(0))? {
                break 'l831;
            }
            v_before = if rt::truthy(&v_at) { rt::index(&v_said, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 2 /*   */).clone() };
            v_after = rt::slice(&v_said, &rt::add(&v_at, &V::int(rt::len(&v_name)?))?, &rt::add(&rt::add(&v_at, &V::int(rt::len(&v_name)?))?, &V::Int(1))?, &V::None)?;
            v_whole = V::Bool((!rt::truthy(&rt::method(&v_before, "isalnum", &[], &[])?) && !rt::truthy(&rt::method(&v_after, "isalnum", &[], &[])?)));
            v_overlaps = V::Bool({ let mut r832 = false;
            'g832: for x833 in rt::iter(&v_found)? {
            let u834 = rt::unpack(&x833, 3)?;
            let v_lo = u834[0].clone();
            let v_hi = u834[1].clone();
            let v__ = u834[2].clone();
            if (rt::lt(&v_lo, &rt::add(&v_at, &V::int(rt::len(&v_name)?))?)? && rt::lt(&v_at, &v_hi)?) { r832 = true; break 'g832; }
            }
r832 });
            if (rt::truthy(&v_whole) && !rt::truthy(&v_overlaps)) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_at.clone(), rt::add(&v_at, &V::int(rt::len(&v_name)?))?, v_name.clone()])], &[])?;
            }
            v_start = rt::add(&v_at, &V::Int(1))?;
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    return Ok(V::list({ let mut l835: Vec<V> = Vec::new();
    for x836 in rt::iter(&v_found)? {
    let u837 = rt::unpack(&x836, 3)?;
    let v__ = u837[0].clone();
    let v__ = u837[1].clone();
    let v_name = u837[2].clone();
    l835.push(v_name.clone());
    }
l835 }));
}
static SIG__places_named: rt::Sig = rt::Sig { name: "_places_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _km(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_second = a[1].clone();
    let mut v_lat1 = V::Undef;
    let mut v_lon1 = V::Undef;
    let mut v__ = V::Undef;
    let mut v_lat2 = V::Undef;
    let mut v_lon2 = V::Undef;
    let mut v_dlat = V::Undef;
    let mut v_dlon = V::Undef;
    let mut v_h = V::Undef;
    let w838 = rt::index(&rt::g(n::G__PLACE), &v_first)?;
    let u838 = rt::unpack(&w838, 3)?;
    v_lat1 = u838[0].clone();
    v_lon1 = u838[1].clone();
    v__ = u838[2].clone();
    let w839 = rt::index(&rt::g(n::G__PLACE), &v_second)?;
    let u839 = rt::unpack(&w839, 3)?;
    v_lat2 = u839[0].clone();
    v_lon2 = u839[1].clone();
    v__ = u839[2].clone();
    v_dlat = rt::b(B::math_radians, &[rt::sub(&v_lat2, &v_lat1)?], &[])?;
    v_dlon = rt::b(B::math_radians, &[rt::sub(&v_lon2, &v_lon1)?], &[])?;
    v_h = rt::add(&rt::pow(&rt::b(B::math_sin, &[rt::div(&v_dlat, &V::Int(2))?], &[])?, &V::Int(2))?, &rt::mul(&rt::mul(&rt::b(B::math_cos, &[rt::b(B::math_radians, &[v_lat1.clone()], &[])?], &[])?, &rt::b(B::math_cos, &[rt::b(B::math_radians, &[v_lat2.clone()], &[])?], &[])?)?, &rt::pow(&rt::b(B::math_sin, &[rt::div(&v_dlon, &V::Int(2))?], &[])?, &V::Int(2))?)?)?;
    return Ok(rt::mul(&rt::mul(&V::Int(2), &V::Int(6371))?, &rt::b(B::math_asin, &[rt::b(B::math_sqrt, &[v_h.clone()], &[])?], &[])?)?);
}
static SIG__km: rt::Sig = rt::Sig { name: "_km", params: &["first", "second"], positional: 2, vararg: false, kwarg: false };

pub fn _nearest_five(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    return Ok(rt::b(B::int, &[rt::mul(&rt::b(B::round, &[rt::div(&v_number, &V::Float(5.0))?], &[])?, &V::Int(5))?], &[])?);
}
static SIG__nearest_five: rt::Sig = rt::Sig { name: "_nearest_five", params: &["number"], positional: 1, vararg: false, kwarg: false };

pub fn _miles(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_km = a[0].clone();
    let mut v_miles = V::Undef;
    v_miles = rt::mul(&v_km, &V::Float(0.62137))?;
    return Ok(if rt::ge(&v_miles, &V::Int(20))? { self::_nearest_five(&[v_miles.clone()])? } else { rt::b(B::int, &[rt::b(B::round, &[v_miles.clone()], &[])?], &[])? });
}
static SIG__miles: rt::Sig = rt::Sig { name: "_miles", params: &["km"], positional: 1, vararg: false, kwarg: false };

pub fn _drive_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_km = a[0].clone();
    let mut v_group = a[1].clone();
    return Ok(self::_duration(&[rt::div(&v_km, &rt::b(B::float, &[rt::method(&rt::g(n::G__ROAD_SPEED), "get", &[v_group.clone(), V::Int(80)], &[])?], &[])?)?])?);
}
static SIG__drive_time: rt::Sig = rt::Sig { name: "_drive_time", params: &["km", "group"], positional: 2, vararg: false, kwarg: false };

pub fn _duration(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_unit = V::Undef;
    v_whole = rt::b(B::int, &[v_hours.clone()], &[])?;
    v_minutes = rt::b(B::int, &[rt::mul(&rt::b(B::round, &[rt::div(&rt::mul(&rt::sub(&v_hours, &v_whole)?, &V::Int(60))?, &V::Float(5.0))?], &[])?, &V::Int(5))?], &[])?;
    if rt::eq(&v_minutes, &V::Int(60)) {
        let p840_0 = rt::add(&v_whole, &V::Int(1))?;
        let p840_1 = V::Int(0);
        v_whole = p840_0;
        v_minutes = p840_1;
    }
    if rt::eq(&v_whole, &V::Int(0)) {
        return Ok(rt::rem(rt::k(K + 308 /* %d minutes */), &v_minutes)?);
    }
    v_unit = if rt::eq(&v_whole, &V::Int(1)) { rt::k(K + 88 /* hour */).clone() } else { rt::k(K + 309 /* hours */).clone() };
    if rt::eq(&v_minutes, &V::Int(0)) {
        return Ok(rt::rem(rt::k(K + 310 /* %d %s */), &V::tuple(vec![v_whole.clone(), v_unit.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 311 /* %d %s %d minutes */), &V::tuple(vec![v_whole.clone(), v_unit.clone(), v_minutes.clone()]))?);
}
static SIG__duration: rt::Sig = rt::Sig { name: "_duration", params: &["hours"], positional: 1, vararg: false, kwarg: false };

pub fn _distance_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_km = V::Undef;
    let mut v_miles = V::Undef;
    let mut v_said_km = V::Undef;
    let mut v_net_one = V::Undef;
    let mut v_net_two = V::Undef;
    let mut v_there = V::Undef;
    let mut v_road = V::Undef;
    let mut v_how = V::Undef;
    let mut v_crossing = V::Undef;
    let mut v_air = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o842 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o842) { o842 } else { { let o841 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o841) { o841 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !{ let mut r843 = false;
    'g843: for x844 in rt::iter(&rt::g(n::G__FAR_ASKED))? {
    let v_word = x844;
    if rt::contains(&v_said, &v_word)? { r843 = true; break 'g843; }
    }
r843 } {
        return Ok(V::None);
    }
    v_names = V::list({ let mut l845: Vec<V> = Vec::new();
    for x846 in rt::iter(&self::_places_named(&[v_said.clone()])?)? {
    let v_name = x846;
    if !!rt::eq_str(&v_name, "belfast city") { continue; }
    l845.push(v_name.clone());
    }
l845 });
    if rt::lt(&V::int(rt::len(&v_names)?), &V::Int(2))? {
        return Ok(V::None);
    }
    let p847_0 = rt::index(&v_names, &V::Int(0))?;
    let p847_1 = rt::index(&v_names, &V::Int(1))?;
    v_first = p847_0;
    v_second = p847_1;
    if rt::eq(&v_first, &v_second) {
        return Ok(V::None);
    }
    v_km = self::_km(&[v_first.clone(), v_second.clone()])?;
    v_miles = self::_miles(&[v_km.clone()])?;
    v_said_km = self::_nearest_five(&[v_km.clone()])?;
    let p848_0 = self::_network(&[v_first.clone()])?;
    let p848_1 = self::_network(&[v_second.clone()])?;
    v_net_one = p848_0;
    v_net_two = p848_1;
    v_there = rt::rem(rt::k(K + 313 /* %s to %s */), &V::tuple(vec![rt::method(&v_first, "title", &[], &[])?, rt::method(&v_second, "title", &[], &[])?]))?;
    v_road = self::_nearest_five(&[rt::add(&rt::mul(&v_km, &rt::g(n::G__ROAD_FACTOR))?, &rt::g(n::G__ROAD_ALLOWANCE))?])?;
    if rt::lt(&v_said_km, &V::Int(40))? {
        v_how = rt::k(K + 314 /* a taxi or a bus */).clone();
        if rt::le(&v_said_km, &V::Int(10))? {
            v_how = rt::rem(rt::k(K + 315 /* a taxi, a bus or about %s on a bike */), &self::_duration(&[rt::div(&v_km, &V::Float(16.0))?])?)?;
        }
        return Ok(rt::rem(rt::k(K + 316), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), v_how.clone()]))?);
    }
    if (rt::eq(&v_net_one, &v_net_two) && rt::contains(&rt::g(n::G__ROAD_SPEED), &v_net_one)? && rt::le(&v_km, &V::Int(1200))?) {
        return Ok(rt::rem(rt::k(K + 317), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), v_road.clone(), self::_miles(&[v_road.clone()])?, self::_drive_time(&[v_road.clone(), v_net_one.clone()])?]))?);
    }
    if (rt::le(&v_km, &V::Int(1200))? && !rt::eq(&v_net_one, &v_net_two)) {
        v_crossing = rt::set(vec![v_net_one.clone(), v_net_two.clone()])?;
        v_air = self::_duration(&[rt::add(&rt::div(&v_km, &V::Float(700.0))?, &V::Float(0.8))?])?;
        if rt::eq(&v_crossing, &rt::const_set(rt::k(K + 318), false)) {
            return Ok(rt::rem(rt::k(K + 319), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), v_air.clone()]))?);
        }
        if rt::eq(&v_crossing, &rt::const_set(rt::k(K + 320), false)) {
            return Ok(rt::rem(rt::k(K + 321), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), v_air.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 322), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), v_air.clone()]))?);
    }
    if rt::le(&v_km, &V::Int(1200))? {
        return Ok(rt::rem(rt::k(K + 323), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), self::_drive_time(&[v_road.clone(), rt::k(K + 324 /* eu */).clone()])?]))?);
    }
    if rt::lt(&v_km, &V::Int(3500))? {
        return Ok(rt::rem(rt::k(K + 325), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), self::_duration(&[rt::add(&rt::div(&v_km, &V::Float(800.0))?, &V::Int(1))?])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 326), &V::tuple(vec![v_there.clone(), v_said_km.clone(), v_miles.clone(), rt::add(&rt::div(&v_km, &V::Float(850.0))?, &V::Int(2))?]))?);
}
static SIG__distance_between: rt::Sig = rt::Sig { name: "_distance_between", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_the_plan, rt::import_from(crate::memory::when::ID, "the_plan")?);
    rt::gset(n::G_carries_it_out_of_britain, rt::import_from(crate::knowledge::geography::ID, "carries_it_out_of_britain")?);
    rt::gset(n::G_country_extreme, rt::import_from(crate::knowledge::geography::ID, "country_extreme")?);
    rt::gset(n::G_crosses_a_border, rt::import_from(crate::knowledge::geography::ID, "crosses_a_border")?);
    rt::gset(n::G_region_extreme, rt::import_from(crate::knowledge::geography::ID, "region_extreme")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_a_price_not_a_loan, rt::import_from(crate::knowledge::lookup::ID, "a_price_not_a_loan")?);
    rt::gset(n::G_a_weight, rt::import_from(crate::knowledge::lookup::ID, "a_weight")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_the_flat_of_something_made, rt::import_from(crate::knowledge::lookup::ID, "not_the_flat_of_something_made")?);
    rt::gset(n::G_not_the_flat_you_live_in, rt::import_from(crate::knowledge::lookup::ID, "not_the_flat_you_live_in")?);
    rt::gset(n::G_tokens, rt::import_from(crate::knowledge::lookup::ID, "tokens")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 327).clone());
    rt::gset(n::G_REGIONS, rt::k(K + 328).clone());
    rt::gset(n::G_FLIGHT, rt::k(K + 329).clone());
    rt::gset(n::G_FLIGHT_THREAD, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 330), true)], &[])?);
    rt::gset(n::G_FLIGHT_FOOD, rt::k(K + 331).clone());
    rt::gset(n::G_FLIGHT_LIQUIDS, rt::k(K + 332).clone());
    rt::gset(n::G__TICKET_LOST, rt::pattern(rt::k(K + 333 /* \\b(lost|lose|losing|left|left it|forgot|forgotten)\\b */), &V::Int(0))?);
    rt::gset(n::G__TICKET_CHANGE, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G__TICKET_VALID, rt::pattern(rt::k(K + 335), &V::Int(0))?);
    rt::gset(n::G__TICKET_PRINT, rt::pattern(rt::k(K + 336), &V::Int(0))?);
    rt::gset(n::G__a_ticket_already_bought, rt::def(&SIG__a_ticket_already_bought, vec![], self::_a_ticket_already_bought));
    rt::gset(n::G_JOURNEY_MODES, rt::k(K + 337).clone());
    rt::gset(n::G__FERRY_ASK, rt::pattern(rt::k(K + 338), &V::Int(0))?);
    rt::gset(n::G__COACH_ASK, rt::pattern(rt::k(K + 339 /* \\b(coach|coaches|megabus|national express|bus|buses)\\b */), &V::Int(0))?);
    rt::gset(n::G__SEAT_ASK, rt::pattern(rt::k(K + 340 /* \\b(seat|seats|reservation|reserve)\\b */), &V::Int(0))?);
    rt::gset(n::G__book_a_journey, rt::def(&SIG__book_a_journey, vec![], self::_book_a_journey));
    rt::gset(n::G__the_booking_is_behind_them, rt::def(&SIG__the_booking_is_behind_them, vec![], self::_the_booking_is_behind_them));
    rt::gset(n::G__THE_TRIP_IN_THE_LINE, rt::pattern(rt::k(K + 341), &V::Int(2))?);
    rt::gset(n::G__a_trip_to_arrange, rt::def(&SIG__a_trip_to_arrange, vec![], self::_a_trip_to_arrange));
    rt::gset(n::G__in_a_flight_thread, rt::def(&SIG__in_a_flight_thread, vec![], self::_in_a_flight_thread));
    rt::gset(n::G_TIP_US, rt::k(K + 342).clone());
    rt::gset(n::G_TIP_EUROPE, rt::k(K + 343).clone());
    rt::gset(n::G_TIP_TAXI, rt::k(K + 344).clone());
    rt::gset(n::G_TIP_JAPAN, rt::k(K + 345).clone());
    rt::gset(n::G_TIP_ELSEWHERE, rt::k(K + 346).clone());
    rt::gset(n::G__travel_advice, rt::def(&SIG__travel_advice, vec![], self::_travel_advice));
    rt::gset(n::G__US_PLACE, rt::k(K + 347).clone());
    rt::gset(n::G__EUROPE_PLACE, rt::k(K + 348).clone());
    rt::gset(n::G__tipping, rt::def(&SIG__tipping, vec![], self::_tipping));
    rt::gset(n::G_LONDON_AIRPORTS, rt::k(K + 349).clone());
    rt::gset(n::G_A_DEADLINE_NEED, rt::pattern(rt::k(K + 350), &V::Int(2))?);
    rt::gset(n::G_GROUND_TRANSPORT, rt::pattern(rt::k(K + 351), &V::Int(0))?);
    rt::gset(n::G_AIRPORT_WORD, rt::pattern(rt::k(K + 352), &V::Int(0))?);
    rt::gset(n::G__london_airport, rt::def(&SIG__london_airport, vec![], self::_london_airport));
    rt::gset(n::G__flight_followup, rt::def(&SIG__flight_followup, vec![], self::_flight_followup));
    rt::gset(n::G_CAPITALS, rt::k(K + 353).clone());
    rt::gset(n::G_CITIES, rt::k(K + 354).clone());
    rt::gset(n::G_WHERE_TO_GO, rt::k(K + 355).clone());
    rt::gset(n::G_COUNTRY_ALIASES, rt::k(K + 356).clone());
    rt::gset(n::G_COUNTS_AS_A_THING, rt::pattern(rt::k(K + 357), &V::Int(2))?);
    rt::gset(n::G_COUNTS_AS_A_TRIP, rt::pattern(rt::k(K + 358), &V::Int(2))?);
    rt::gset(n::G_ALSO_A_THING, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 359), true)], &[])?);
    rt::gset(n::G__a_thing_not_a_place, rt::def(&SIG__a_thing_not_a_place, vec![], self::_a_thing_not_a_place));
    rt::gset(n::G_TRIP_WORDS, rt::pattern(rt::k(K + 360), &V::Int(2))?);
    rt::gset(n::G_A_FACT_OF_THE_COUNTRY, rt::pattern(rt::k(K + 361 /* \\bcapital\\b */), &V::Int(2))?);
    rt::gset(n::G__the_country_was_the_question, rt::def(&SIG__the_country_was_the_question, vec![], self::_the_country_was_the_question));
    rt::gset(n::G__where_to_go, rt::def(&SIG__where_to_go, vec![], self::_where_to_go));
    rt::gset(n::G__US_AS_A_PLACE, rt::pattern(rt::k(K + 362 /* \\bthe\\s+us\\b */), &V::Int(2))?);
    rt::gset(n::G__us_is_a_pronoun, rt::def(&SIG__us_is_a_pronoun, vec![], self::_us_is_a_pronoun));
    rt::gset(n::G__country_trip, rt::def(&SIG__country_trip, vec![], self::_country_trip));
    rt::gset(n::G_COUNTRY_TRIP_WORDS, rt::k(K + 363).clone());
    rt::gset(n::G_PACKING_WORDS, rt::k(K + 364).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NOT_A_COUNTRY_TRIP, rt::k(K + 365).clone());
    let mut y849 = rt::g_checked(n::G_NOT_A_COUNTRY_TRIP, "NOT_A_COUNTRY_TRIP")?;
    let z849 = rt::g_checked(n::G_PACKING_WORDS, "PACKING_WORDS")?;
    rt::iadd(&mut y849, &z849)?;
    rt::gset(n::G_NOT_A_COUNTRY_TRIP, y849);
    rt::gset(n::G_CLIMATES, rt::k(K + 366).clone());
    rt::gset(n::G_CITY_CLIMATE, rt::k(K + 367).clone());
    rt::gset(n::G_MONTHS, rt::k(K + 368).clone());
    rt::gset(n::G_CITY_COUNTRY, rt::k(K + 369).clone());
    rt::gset(n::G_CITY_BEST_TIME, rt::k(K + 370).clone());
    rt::gset(n::G_REGION_BEST_TIME, rt::k(K + 371).clone());
    rt::gset(n::G_WHEN_TO_GO, { let mut d850 = rt::Dict::default();
rt::dict_update(&mut d850, &rt::g_checked(n::G_CITY_BEST_TIME, "CITY_BEST_TIME")?)?;
rt::dict_update(&mut d850, &rt::g_checked(n::G_REGION_BEST_TIME, "REGION_BEST_TIME")?)?;
V::dict(d850) });
    rt::gset(n::G_BEST_TIME, rt::k(K + 372).clone());
    rt::gset(n::G_AIRPORT_TRANSFER, rt::k(K + 373).clone());
    rt::gset(n::G_AIRPORT_NAME, rt::k(K + 374).clone());
    rt::gset(n::G_DAY_TRIPS, rt::k(K + 375).clone());
    rt::gset(n::G_DAY_TRIP_PLACES, rt::k(K + 376).clone());
    rt::gset(n::G_SITE_NOTES, rt::k(K + 377).clone());
    rt::gset(n::G_SITE_ALIASES, rt::k(K + 378).clone());
    rt::gset(n::G_ROUTE_BETWEEN, rt::k(K + 379).clone());
    rt::gset(n::G_GET_TO, rt::k(K + 380).clone());
    rt::gset(n::G_CITY_TRANSIT, rt::k(K + 381).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_DAILY_BUDGET, rt::k(K + 382).clone());
    rt::gset(n::G_TRIP_UNITS, rt::k(K + 383).clone());
    rt::gset(n::G_CITY_DAYS, rt::k(K + 384).clone());
    rt::gset(n::G__PLUG_GROUPS, rt::k(K + 385).clone());
    rt::gset(n::G_PLUG_TYPES, { let mut d851 = rt::Dict::default();
    for x852 in rt::iter(&rt::g_checked(n::G__PLUG_GROUPS, "_PLUG_GROUPS")?)? {
    let u853 = rt::unpack(&x852, 2)?;
    let v_plug = u853[0].clone();
    let v_places = u853[1].clone();
    for x854 in rt::iter(&v_places)? {
    let v_place = x854;
    let (a851, b851) = (v_place.clone(), v_plug.clone());
    rt::dict_put(&mut d851, a851, b851)?;
    }
    }
V::dict(d851) });
    rt::gset(n::G_WATER_OK, rt::k(K + 386).clone());
    rt::gset(n::G_WATER_NO, rt::k(K + 387).clone());
    rt::gset(n::G_WATER, { let mut d855 = rt::Dict::default();
    for x856 in rt::iter(&rt::g_checked(n::G_WATER_OK, "WATER_OK")?)? {
    let v_place = x856;
    let (a855, b855) = (v_place.clone(), V::Bool(true));
    rt::dict_put(&mut d855, a855, b855)?;
    }
V::dict(d855) });
    let _ = rt::method(&rt::g_checked(n::G_WATER, "WATER")?, "update", &[{ let mut d857 = rt::Dict::default();
    for x858 in rt::iter(&rt::g_checked(n::G_WATER_NO, "WATER_NO")?)? {
    let v_place = x858;
    let (a857, b857) = (v_place.clone(), V::Bool(false));
    rt::dict_put(&mut d857, a857, b857)?;
    }
V::dict(d857) }], &[])?;
    rt::gset(n::G_TAP_WATER_HOME, rt::k(K + 388).clone());
    rt::gset(n::G_TAP_WATER_HOME_BROWN, rt::k(K + 389).clone());
    rt::gset(n::G_TAP_WATER_HOME_TASTE, rt::k(K + 390).clone());
    rt::gset(n::G_TAP_WATER_GENERAL, rt::k(K + 391).clone());
    rt::gset(n::G_JET_EAST, rt::k(K + 392).clone());
    rt::gset(n::G_JET_WEST, rt::k(K + 393).clone());
    rt::gset(n::G_JET_EAST_KEYS, rt::add(rt::k(K + 394), &rt::g_checked(n::G_JET_EAST, "JET_EAST")?)?);
    rt::gset(n::G_JET_WEST_KEYS, rt::add(rt::k(K + 395), &rt::g_checked(n::G_JET_WEST, "JET_WEST")?)?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_TIME_ZONES, rt::k(K + 396).clone());
    rt::gset(n::G_MULTI_ZONES, rt::k(K + 397).clone());
    rt::gset(n::G__TIME_ZONE_SHAPE, rt::k(K + 398).clone());
    rt::gset(n::G_CITY_AREA, rt::k(K + 399).clone());
    rt::gset(n::G_WHERE_TO_STAY, rt::k(K + 400).clone());
    rt::gset(n::G_AMBIGUOUS_PLACES, rt::k(K + 401).clone());
    rt::gset(n::G__PLACE_SHAPE, rt::k(K + 402).clone());
    rt::gset(n::G__worth_a_visit, rt::def(&SIG__worth_a_visit, vec![], self::_worth_a_visit));
    rt::gset(n::G__names_place, rt::def(&SIG__names_place, vec![], self::_names_place));
    rt::gset(n::G__find_in, rt::def(&SIG__find_in, vec![], self::_find_in));
    rt::gset(n::G_CAPITAL_WORD, rt::pattern(rt::k(K + 403 /* \\bcapitals?\\b */), &V::Int(0))?);
    rt::gset(n::G__capital, rt::def(&SIG__capital, vec![], self::_capital));
    rt::gset(n::G__place_in, rt::def(&SIG__place_in, vec![], self::_place_in));
    rt::gset(n::G_SEASON_MONTHS, { let mut d859 = rt::Dict::default();
rt::dict_put(&mut d859, rt::k(K + 404 /* spring */).clone(), rt::const_set(rt::k(K + 405), true))?;
rt::dict_put(&mut d859, rt::k(K + 406 /* summer */).clone(), rt::const_set(rt::k(K + 264), true))?;
rt::dict_put(&mut d859, rt::k(K + 34 /* high summer */).clone(), rt::const_set(rt::k(K + 407), false))?;
rt::dict_put(&mut d859, rt::k(K + 408 /* autumn */).clone(), rt::const_set(rt::k(K + 409), true))?;
rt::dict_put(&mut d859, rt::k(K + 410 /* fall */).clone(), rt::const_set(rt::k(K + 409), true))?;
rt::dict_put(&mut d859, rt::k(K + 411 /* winter */).clone(), rt::const_set(rt::k(K + 412), true))?;
V::dict(d859) });
    rt::gset(n::G_SEASON_NOUNS, rt::k(K + 413).clone());
    rt::gset(n::G__MONTH_IN_TEXT, rt::pattern(&rt::rem(rt::k(K + 414), &rt::method(rt::k(K + 182 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, &V::Int(0))?);
    rt::gset(n::G__SEASON_IN_TEXT, rt::pattern(&rt::rem(rt::k(K + 415 /* \\b(%s)\\b */), &rt::method(rt::k(K + 182 /* | */), "join", &[rt::g_checked(n::G_SEASON_NOUNS, "SEASON_NOUNS")?], &[])?)?, &V::Int(0))?);
    rt::gset(n::G_AMBIGUOUS_MONTHS, rt::b(B::frozenset, &[rt::k(K + 416).clone()], &[])?);
    rt::gset(n::G__time_terms, rt::def(&SIG__time_terms, vec![V::Undef, V::Bool(false)], self::_time_terms));
    rt::gset(n::G__MONTH_RANGE, rt::pattern(&rt::rem(rt::k(K + 417 /* \\b(%s)\\s*(?:to|-|–|until|till|through)\\s*(%s)\\b */), &V::tuple(vec![rt::method(rt::k(K + 182 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?, rt::method(rt::k(K + 182 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?]))?, &V::Int(0))?);
    rt::gset(n::G__between, rt::def(&SIG__between, vec![], self::_between));
    rt::gset(n::G__when_said, rt::def(&SIG__when_said, vec![], self::_when_said));
    rt::gset(n::G__season_fits, rt::def(&SIG__season_fits, vec![], self::_season_fits));
    rt::gset(n::G__without_the_season, rt::def(&SIG__without_the_season, vec![], self::_without_the_season));
    rt::gset(n::G__WORTH_ASK, rt::pattern(rt::k(K + 418 /* \\bworth (?:visiting|going|a visit|it)\\b */), &V::Int(0))?);
    rt::gset(n::G__EAT_ASK, rt::pattern(rt::k(K + 419), &V::Int(2))?);
    rt::gset(n::G_FOLLOW_MARKS, rt::k(K + 420).clone());
    rt::gset(n::G_CHEAP_EATS, rt::k(K + 421).clone());
    rt::gset(n::G__place_in_the_plan, rt::def(&SIG__place_in_the_plan, vec![], self::_place_in_the_plan));
    rt::gset(n::G__cheap_eats, rt::def(&SIG__cheap_eats, vec![], self::_cheap_eats));
    rt::gset(n::G__guide, rt::def(&SIG__guide, vec![], self::_guide));
    rt::gset(n::G_NOT_THE_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 422))?], &[])?);
    rt::gset(n::G__the_ask_words, rt::def(&SIG__the_ask_words, vec![], self::_the_ask_words));
    rt::gset(n::G__said_before_in_the_chat, rt::def(&SIG__said_before_in_the_chat, vec![V::Undef, V::Undef, V::None], self::_said_before_in_the_chat));
    rt::gset(n::G__the_plan_words, rt::def(&SIG__the_plan_words, vec![], self::_the_plan_words));
    rt::gset(n::G_STAYS_THERE, rt::pattern(rt::k(K + 423 /* \\b(?:stay|stays|staying|stayed|nights?|days?)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_lines_said, rt::def(&SIG__the_lines_said, vec![], self::_the_lines_said));
    rt::gset(n::G__lines_about, rt::def(&SIG__lines_about, vec![], self::_lines_about));
    rt::gset(n::G__a_trip_to, rt::def(&SIG__a_trip_to, vec![], self::_a_trip_to));
    rt::gset(n::G_A_JOURNEY_OR_A_BAG, rt::pattern(rt::k(K + 424), &V::Int(0))?);
    rt::gset(n::G_ASKS_A_LENGTH, rt::pattern(rt::k(K + 425), &V::Int(2))?);
    rt::gset(n::G__lives_in, rt::def(&SIG__lives_in, vec![], self::_lives_in));
    rt::gset(n::G__stay_length, rt::def(&SIG__stay_length, vec![], self::_stay_length));
    rt::gset(n::G__the_places_the_country_card_names, rt::def(&SIG__the_places_the_country_card_names, vec![], self::_the_places_the_country_card_names));
    rt::gset(n::G__country_stay_length, rt::def(&SIG__country_stay_length, vec![], self::_country_stay_length));
    rt::gset(n::G__full_days, rt::def(&SIG__full_days, vec![], self::_full_days));
    rt::gset(n::G__stay_days, rt::def(&SIG__stay_days, vec![], self::_stay_days));
    rt::gset(n::G__stay_there, rt::def(&SIG__stay_there, vec![], self::_stay_there));
    rt::gset(n::G__adapter, rt::def(&SIG__adapter, vec![], self::_adapter));
    rt::gset(n::G__HILL, rt::pattern(rt::k(K + 426), &V::Int(0))?);
    rt::gset(n::G__city_pack, rt::def(&SIG__city_pack, vec![], self::_city_pack));
    rt::gset(n::G__hike_day, rt::def(&SIG__hike_day, vec![], self::_hike_day));
    rt::gset(n::G__tap_water, rt::def(&SIG__tap_water, vec![], self::_tap_water));
    rt::gset(n::G__CLOCK_AFTER, rt::pattern(rt::k(K + 427), &V::Int(0))?);
    rt::gset(n::G__CLOCK_MERIDIEM, rt::pattern(rt::k(K + 150 /* \\b(\\d{1,2})(?:[:.](\\d{2}))?\\s*(am|pm)\\b */), &V::Int(0))?);
    rt::gset(n::G__LENGTH_SAID, rt::pattern(rt::k(K + 428 /* \\b(\\d{1,2}|an?|one|two|three|four)\\s*(?:hours?|hrs?)\\b */), &V::Int(0))?);
    rt::gset(n::G__LENGTH_MINS, rt::pattern(rt::k(K + 429 /* \\b(\\d{1,3})\\s*(?:minutes?|mins?)\\b */), &V::Int(0))?);
    rt::gset(n::G__LEAVE_SAID, rt::pattern(rt::k(K + 430), &V::Int(0))?);
    rt::gset(n::G__FLIGHT_SAID, rt::pattern(rt::k(K + 431), &V::Int(0))?);
    rt::gset(n::G__DRIVE_SAID, rt::pattern(rt::k(K + 432), &V::Int(0))?);
    rt::gset(n::G__SMALL_COUNT, rt::k(K + 433).clone());
    rt::gset(n::G__clock_pairs, rt::def(&SIG__clock_pairs, vec![], self::_clock_pairs));
    rt::gset(n::G__nearest, rt::def(&SIG__nearest, vec![], self::_nearest));
    rt::gset(n::G__length_said, rt::def(&SIG__length_said, vec![], self::_length_said));
    rt::gset(n::G__NUMBER_WORD, rt::k(K + 434).clone());
    rt::gset(n::G__long_said, rt::def(&SIG__long_said, vec![], self::_long_said));
    rt::gset(n::G__at_a_time, rt::def(&SIG__at_a_time, vec![], self::_at_a_time));
    rt::gset(n::G__a_flight, rt::def(&SIG__a_flight, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_a_flight));
    rt::gset(n::G__a_clock, rt::def(&SIG__a_clock, vec![], self::_a_clock));
    rt::gset(n::G__airport_early, rt::def(&SIG__airport_early, vec![], self::_airport_early));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_FLIGHT_HOURS, rt::k(K + 435).clone());
    rt::gset(n::G_AIR_HOURS_CITY, rt::k(K + 436).clone());
    rt::gset(n::G__FLIGHT_LENGTH_ASK, rt::pattern(rt::k(K + 437), &V::Int(0))?);
    rt::gset(n::G__STARTS_AT, rt::pattern(rt::k(K + 438), &V::Int(0))?);
    rt::gset(n::G__a_place_the_flight_starts_at, rt::def(&SIG__a_place_the_flight_starts_at, vec![], self::_a_place_the_flight_starts_at));
    rt::gset(n::G__a_place_said_after, rt::def(&SIG__a_place_said_after, vec![], self::_a_place_said_after));
    rt::gset(n::G__the_destination_in_the_turns, rt::def(&SIG__the_destination_in_the_turns, vec![], self::_the_destination_in_the_turns));
    rt::gset(n::G__flight_length, rt::def(&SIG__flight_length, vec![], self::_flight_length));
    rt::gset(n::G__flight_hours_said, rt::def(&SIG__flight_hours_said, vec![], self::_flight_hours_said));
    rt::gset(n::G__my_flight_time, rt::def(&SIG__my_flight_time, vec![], self::_my_flight_time));
    rt::gset(n::G__DAY_SAID, rt::pattern(rt::k(K + 439), &V::Int(0))?);
    rt::gset(n::G__flight_told, rt::def(&SIG__flight_told, vec![], self::_flight_told));
    rt::gset(n::G__the_plan_told, rt::def(&SIG__the_plan_told, vec![], self::_the_plan_told));
    rt::gset(n::G__clock, rt::def(&SIG__clock, vec![V::Undef, V::Int(0)], self::_clock));
    rt::gset(n::G__uk_summer, rt::def(&SIG__uk_summer, vec![V::None], self::_uk_summer));
    rt::gset(n::G__now_there, rt::def(&SIG__now_there, vec![], self::_now_there));
    rt::gset(n::G__WHEN_IT_IS, rt::pattern(rt::k(K + 440), &V::Int(0))?);
    rt::gset(n::G__TIME_OF_DAY, rt::pattern(rt::k(K + 441), &V::Int(0))?);
    rt::gset(n::G__HOW_OFTEN, rt::pattern(rt::k(K + 442), &V::Int(2))?);
    rt::gset(n::G__TIME_TO_DO_SOMETHING, rt::pattern(rt::k(K + 443 /* \\bthe\\s+time\\s+to\\s+\\w+ */), &V::Int(0))?);
    rt::gset(n::G__clock_here_doc, V::None);
    rt::gset(n::G__the_clock_here, rt::def(&SIG__the_clock_here, vec![], self::_the_clock_here));
    rt::gset(n::G__NOT_WHERE_ASKS, rt::b(B::frozenset, &[rt::k(K + 444).clone()], &[])?);
    rt::gset(n::G__asks_where, rt::def(&SIG__asks_where, vec![], self::_asks_where));
    rt::gset(n::G__where_to_stay, rt::def(&SIG__where_to_stay, vec![], self::_where_to_stay));
    rt::gset(n::G_TOWN_STAY, rt::k(K + 445).clone());
    rt::gset(n::G__NOT_WHERE_ASKS, rt::b(B::frozenset, &[rt::k(K + 444).clone()], &[])?);
    rt::gset(n::G__A_CAR_NIGHT, rt::pattern(rt::k(K + 446), &V::Int(0))?);
    rt::gset(n::G__A_SHIFT_WORK, rt::pattern(rt::k(K + 447), &V::Int(0))?);
    rt::gset(n::G__A_FLIGHT_WORD, rt::pattern(rt::k(K + 448), &V::Int(0))?);
    rt::gset(n::G__A_STAY_ASK, rt::pattern(rt::k(K + 449), &V::Int(0))?);
    rt::gset(n::G__A_STAY_PLACE_ASK, rt::pattern(rt::k(K + 450), &V::Int(0))?);
    rt::gset(n::G__a_night_near_the_airport, rt::def(&SIG__a_night_near_the_airport, vec![], self::_a_night_near_the_airport));
    rt::gset(n::G__a_town_stay, rt::def(&SIG__a_town_stay, vec![], self::_a_town_stay));
    rt::gset(n::G__a_town_stay_line, rt::def(&SIG__a_town_stay_line, vec![], self::_a_town_stay_line));
    rt::gset(n::G__time_zone, rt::def(&SIG__time_zone, vec![], self::_time_zone));
    rt::gset(n::G_BOOK_ASK, rt::pattern(rt::k(K + 451 /* \\b(?:book|booking|booked|reserve|reserving|reservation)\\b */), &V::Int(2))?);
    rt::gset(n::G_BOOK_NOT_THE_TRIP, rt::pattern(rt::k(K + 452), &V::Int(2))?);
    rt::gset(n::G__LONG_MONTH, rt::k(K + 453).clone());
    rt::gset(n::G__plan_month, rt::def(&SIG__plan_month, vec![], self::_plan_month));
    rt::gset(n::G__when_to_book, rt::def(&SIG__when_to_book, vec![], self::_when_to_book));
    rt::gset(n::G__best_time, rt::def(&SIG__best_time, vec![], self::_best_time));
    rt::gset(n::G_REGION_DAYS, rt::k(K + 454).clone());
    rt::gset(n::G_REGION_BEACHES, rt::k(K + 455).clone());
    rt::gset(n::G_REGION_NAMES, rt::k(K + 456).clone());
    rt::gset(n::G__region_lead, rt::def(&SIG__region_lead, vec![], self::_region_lead));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_REGION_TOWNS, rt::k(K + 457).clone());
    rt::gset(n::G_REGION_TOWNS, { let mut d860 = rt::Dict::default();
    for x861 in rt::iter(&rt::method(&rt::g_checked(n::G_REGION_TOWNS, "REGION_TOWNS")?, "items", &[], &[])?)? {
    let u862 = rt::unpack(&x861, 2)?;
    let v_name = u862[0].clone();
    let v_region = u862[1].clone();
    if !rt::truthy(&v_region) { continue; }
    let (a860, b860) = (v_name.clone(), v_region.clone());
    rt::dict_put(&mut d860, a860, b860)?;
    }
V::dict(d860) });
    rt::gset(n::G_REGION_PLACES, rt::b(B::dict, &[{ let mut d863 = rt::Dict::default();
    for x864 in rt::iter(&rt::g_checked(n::G_REGION_DAYS, "REGION_DAYS")?)? {
    let v_name = x864;
    let (a863, b863) = (v_name.clone(), v_name.clone());
    rt::dict_put(&mut d863, a863, b863)?;
    }
V::dict(d863) }], &{ let mut w865: Vec<(&'static str, V)> = Vec::new(); w865.extend(rt::keywords(&rt::g_checked(n::G_REGION_TOWNS, "REGION_TOWNS")?)?); w865 })?);
    rt::gset(n::G__DAYS_ASK, rt::k(K + 458).clone());
    rt::gset(n::G__A_BEACH, rt::pattern(rt::k(K + 459 /* \\bbeach(?:es)?\\b */), &V::Int(2))?);
    rt::gset(n::G__region_days, rt::def(&SIG__region_days, vec![], self::_region_days));
    rt::gset(n::G__ARRIVAL_KINDS, rt::k(K + 460).clone());
    rt::gset(n::G__ARRIVING_ASK, rt::k(K + 461).clone());
    rt::gset(n::G__ARRIVAL_LATE, rt::k(K + 462).clone());
    rt::gset(n::G__ARRIVAL_ABOUT, rt::k(K + 463).clone());
    rt::gset(n::G__ARRIVAL_FARE_ASK, rt::k(K + 464).clone());
    rt::gset(n::G__ARRIVAL_FARE, rt::k(K + 465).clone());
    rt::gset(n::G__ARRIVAL_PICK, rt::k(K + 466).clone());
    rt::gset(n::G__ARRIVAL_TOWN, rt::k(K + 467).clone());
    rt::gset(n::G__ARRIVAL_LATE_NOTE, rt::k(K + 468).clone());
    rt::gset(n::G__ARRIVAL_ABOUT_NOTE, rt::k(K + 469).clone());
    rt::gset(n::G__ARRIVAL_PICK_NOTE, rt::k(K + 470).clone());
    rt::gset(n::G__FARES_ASK, rt::k(K + 471).clone());
    rt::gset(n::G__FARES_GOING_SOMEWHERE, rt::k(K + 472).clone());
    rt::gset(n::G__arriving, rt::def(&SIG__arriving, vec![], self::_arriving));
    rt::gset(n::G__AIRPORT_TO_THE_AIRPORT, rt::k(K + 473).clone());
    rt::gset(n::G__AIRPORT_CHEAPEST, rt::k(K + 474).clone());
    rt::gset(n::G__AIRPORT_FASTEST, rt::k(K + 475).clone());
    rt::gset(n::G__AIRPORT_TRAIN, rt::k(K + 476).clone());
    rt::gset(n::G__AIRPORT_HOTEL, rt::k(K + 477).clone());
    rt::gset(n::G__AIRPORT_PORT, rt::k(K + 478).clone());
    rt::gset(n::G__AIRPORT_WAY_IN, rt::k(K + 479).clone());
    rt::gset(n::G__AIRPORT_CHEAPEST_REPLY, rt::k(K + 480).clone());
    rt::gset(n::G__AIRPORT_FASTEST_REPLY, rt::k(K + 481).clone());
    rt::gset(n::G__AIRPORT_TRAIN_REPLY, rt::k(K + 482).clone());
    rt::gset(n::G__AIRPORT_HOTEL_REPLY, rt::k(K + 483).clone());
    rt::gset(n::G__AIRPORT_PORT_REPLY, rt::k(K + 484).clone());
    rt::gset(n::G__AIRPORT_EARLY_REPLY, rt::k(K + 485).clone());
    rt::gset(n::G__AIRPORT_SLEEP_REPLY, rt::k(K + 486).clone());
    rt::gset(n::G__airport_without_a_city, rt::def(&SIG__airport_without_a_city, vec![], self::_airport_without_a_city));
    rt::gset(n::G__airport, rt::def(&SIG__airport, vec![V::Undef, V::Undef, V::Bool(true)], self::_airport));
    rt::gset(n::G__TAXI_TROUBLE, rt::k(K + 487).clone());
    rt::gset(n::G__TAXI_WARNING, rt::k(K + 488).clone());
    rt::gset(n::G__taxi_abroad, rt::def(&SIG__taxi_abroad, vec![], self::_taxi_abroad));
    rt::gset(n::G__city_airport, rt::def(&SIG__city_airport, vec![], self::_city_airport));
    rt::gset(n::G__two_places, rt::def(&SIG__two_places, vec![], self::_two_places));
    rt::gset(n::G__route_between, rt::def(&SIG__route_between, vec![], self::_route_between));
    rt::gset(n::G__get_to, rt::def(&SIG__get_to, vec![], self::_get_to));
    rt::gset(n::G_SITE_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G_SITE_NOTES, "SITE_NOTES")?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G_SITE_ALIASES, "SITE_ALIASES")?], &[])?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__site_note, rt::def(&SIG__site_note, vec![], self::_site_note));
    rt::gset(n::G__day_trip, rt::def(&SIG__day_trip, vec![], self::_day_trip));
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G__day_trip_clause, rt::def(&SIG__day_trip_clause, vec![], self::_day_trip_clause));
    rt::gset(n::G__place_named_in_the_chat, rt::def(&SIG__place_named_in_the_chat, vec![], self::_place_named_in_the_chat));
    rt::gset(n::G__day_trip_place, rt::def(&SIG__day_trip_place, vec![], self::_day_trip_place));
    rt::gset(n::G_TRANSIT_CARDS, rt::k(K + 489).clone());
    rt::gset(n::G__TRANSIT_WORDS, rt::k(K + 490).clone());
    rt::gset(n::G_CITY_TELLS, rt::k(K + 491).clone());
    rt::gset(n::G_CARD_WORDS, rt::k(K + 492).clone());
    rt::gset(n::G_CARD_NAMES, rt::k(K + 493).clone());
    rt::gset(n::G_GENERAL_CARD, rt::k(K + 494).clone());
    rt::gset(n::G__TRANSIT_NOT, rt::k(K + 495).clone());
    rt::gset(n::G__transit, rt::def(&SIG__transit, vec![], self::_transit));
    rt::gset(n::G__already_guided, rt::def(&SIG__already_guided, vec![], self::_already_guided));
    rt::gset(n::G__asked_for_the_guide_before, rt::def(&SIG__asked_for_the_guide_before, vec![], self::_asked_for_the_guide_before));
    rt::gset(n::G__guided_off_a_question, rt::def(&SIG__guided_off_a_question, vec![], self::_guided_off_a_question));
    rt::gset(n::G_DETAIL_PARTS, rt::k(K + 496).clone());
    rt::gset(n::G_ASKING_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 497))?], &[])?);
    rt::gset(n::G__EATING_WORDS, rt::b(B::frozenset, &[rt::index(&rt::index(&rt::g_checked(n::G_DETAIL_PARTS, "DETAIL_PARTS")?, &V::Int(0))?, &V::Int(0))?], &[])?);
    rt::gset(n::G__detail_line, rt::def(&SIG__detail_line, vec![], self::_detail_line));
    rt::gset(n::G__A_QUESTION_OPENS, rt::pattern(rt::k(K + 498), &V::Int(0))?);
    rt::gset(n::G_WHICH_FIRST, rt::pattern(rt::k(K + 499), &V::Int(2))?);
    rt::gset(n::G__IN_A_CITY, rt::pattern(rt::k(K + 500 /* ^\\s*in ([a-z][a-z .'-]{1,20}): */), &V::Int(2))?);
    rt::gset(n::G_a_city_card_is_in_front, rt::def(&SIG_a_city_card_is_in_front, vec![], self::a_city_card_is_in_front));
    rt::gset(n::G_WHICH_ONE_FIRST, rt::pattern(rt::k(K + 501 /* \\b(?:see|do|visit)\\b[^.?!]{0,20}\\bfirst\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PLACE_OPENS, rt::k(K + 502).clone());
    rt::gset(n::G_asks_which_one_first, rt::def(&SIG_asks_which_one_first, vec![], self::asks_which_one_first));
    rt::gset(n::G__the_first_thing, rt::def(&SIG__the_first_thing, vec![], self::_the_first_thing));
    rt::gset(n::G__about_city, rt::def(&SIG__about_city, vec![V::Undef, V::Undef, V::Undef, V::None], self::_about_city));
    rt::gset(n::G_MORE_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 503))?], &[])?);
    rt::gset(n::G_SEEING, rt::b(B::frozenset, &[rt::split(rt::k(K + 504))?], &[])?);
    rt::gset(n::G__wants_more_places, rt::def(&SIG__wants_more_places, vec![], self::_wants_more_places));
    rt::gset(n::G__the_stay_is_long, rt::def(&SIG__the_stay_is_long, vec![], self::_the_stay_is_long));
    rt::gset(n::G__said_in_this_chat, rt::def(&SIG__said_in_this_chat, vec![], self::_said_in_this_chat));
    rt::gset(n::G__the_next_card_about, rt::def(&SIG__the_next_card_about, vec![], self::_the_next_card_about));
    rt::gset(n::G__guide_followup, rt::def(&SIG__guide_followup, vec![], self::_guide_followup));
    rt::gset(n::G_SIGHTSEEING_ASK, rt::pattern(rt::k(K + 505), &V::Int(0))?);
    rt::gset(n::G__the_place_held, rt::def(&SIG__the_place_held, vec![], self::_the_place_held));
    rt::gset(n::G__guide_next, rt::def(&SIG__guide_next, vec![], self::_guide_next));
    rt::gset(n::G_GOING_TO_A_PLACE, rt::pattern(rt::k(K + 506), &V::Int(0))?);
    rt::gset(n::G__city_they_are_going_to, rt::def(&SIG__city_they_are_going_to, vec![], self::_city_they_are_going_to));
    rt::gset(n::G__CARRY_MONEY, rt::k(K + 507).clone());
    rt::gset(n::G__KEEP_SAFE, rt::k(K + 508).clone());
    rt::gset(n::G__CARRY_SHORT, rt::k(K + 509).clone());
    rt::gset(n::G__money_abroad, rt::def(&SIG__money_abroad, vec![], self::_money_abroad));
    rt::gset(n::G__trip_budget, rt::def(&SIG__trip_budget, vec![], self::_trip_budget));
    rt::gset(n::G__month_in_the_chat, rt::def(&SIG__month_in_the_chat, vec![], self::_month_in_the_chat));
    rt::gset(n::G__weather, rt::def(&SIG__weather, vec![], self::_weather));
    rt::gset(n::G__cheap_trains, rt::def(&SIG__cheap_trains, vec![], self::_cheap_trains));
    rt::gset(n::G__suitcase_protect, rt::def(&SIG__suitcase_protect, vec![], self::_suitcase_protect));
    rt::gset(n::G__flight_extras, rt::def(&SIG__flight_extras, vec![], self::_flight_extras));
    rt::gset(n::G__passport_lost, rt::def(&SIG__passport_lost, vec![], self::_passport_lost));
    rt::gset(n::G__CABIN_RULES, rt::k(K + 510).clone());
    rt::gset(n::G__CABIN_NOT_ALLOWED, rt::k(K + 511).clone());
    rt::gset(n::G__CABIN_YES, rt::k(K + 512).clone());
    rt::gset(n::G__CABIN_LIST, rt::k(K + 513).clone());
    rt::gset(n::G__IN_THE_HOLD_ITSELF, rt::k(K + 514).clone());
    rt::gset(n::G__IN_THE_HOLD, rt::k(K + 515).clone());
    rt::gset(n::G__cabin_named, rt::def(&SIG__cabin_named, vec![], self::_cabin_named));
    rt::gset(n::G__cabin_guard, rt::def(&SIG__cabin_guard, vec![], self::_cabin_guard));
    rt::gset(n::G__A_PAY_ASK_AT_HOME, rt::pattern(rt::k(K + 516), &V::Int(2))?);
    rt::gset(n::G__A_GOODS_WORD, rt::pattern(rt::k(K + 517), &V::Int(2))?);
    rt::gset(n::G__A_CUSTOMS_WORD, rt::pattern(rt::k(K + 518), &V::Int(2))?);
    rt::gset(n::G__not_a_wage, rt::def(&SIG__not_a_wage, vec![], self::_not_a_wage));
    rt::gset(n::G_GUARD_FOLDS, { let mut d866 = rt::Dict::default();
rt::dict_put(&mut d866, rt::k(K + 519 /* duty-free */).clone(), rt::g(n::G__not_a_wage))?;
V::dict(d866) });
    rt::gset(n::G__cabin_rules, rt::def(&SIG__cabin_rules, vec![], self::_cabin_rules));
    rt::gset(n::G__MONTH_PICKS, rt::k(K + 520).clone());
    rt::gset(n::G__MONTH_SUN, rt::k(K + 521).clone());
    rt::gset(n::G__MONTH_SUN_ASK, rt::k(K + 522).clone());
    rt::gset(n::G__MONTH_VERDICT, rt::k(K + 523).clone());
    rt::gset(n::G__MONTH_ASK, rt::k(K + 524).clone());
    rt::gset(n::G__MONTH_NOT_A_PLACE, rt::k(K + 525).clone());
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G__MONTH_NOT_A_PLACE_RE, rt::pattern(&rt::rem(rt::k(K + 526 /* \\b(?:%s)\\b */), &rt::join(rt::k(K + 182 /* | */), { let mut l867: Vec<V> = Vec::new();
    for x868 in rt::iter(&rt::g_checked(n::G__MONTH_NOT_A_PLACE, "_MONTH_NOT_A_PLACE")?)? {
    let v_word = x868;
    l867.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l867 })?)?, &V::Int(0))?);
    rt::gset(n::G__WHERE_IN_THE_LINE, rt::k(K + 527).clone());
    rt::gset(n::G__SAYS_THEIR_OWN_PLAN, rt::pattern(rt::k(K + 528), &V::Int(2))?);
    rt::gset(n::G__ABOUT_A_TRIP, rt::pattern(rt::k(K + 529), &V::Int(2))?);
    rt::gset(n::G__a_report_of_their_own, rt::def(&SIG__a_report_of_their_own, vec![], self::_a_report_of_their_own));
    rt::gset(n::G__named_place, rt::def(&SIG__named_place, vec![], self::_named_place));
    rt::gset(n::G__MONTH_WORSE, rt::pattern(rt::k(K + 530), &V::Int(2))?);
    rt::gset(n::G__MONTH_ASKED, V::Bool(true));
    rt::gset(n::G__A_CLAUSE_VERB, rt::pattern(rt::k(K + 531), &V::Int(0))?);
    rt::gset(n::G__a_month_for_a_place, rt::def(&SIG__a_month_for_a_place, vec![], self::_a_month_for_a_place));
    rt::gset(n::G__AN_OPEN_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 532))?], &[])?);
    rt::gset(n::G__the_place_in_the_chat, rt::def(&SIG__the_place_in_the_chat, vec![], self::_the_place_in_the_chat));
    rt::gset(n::G__AT_HOME, rt::k(K + 533).clone());
    rt::gset(n::G__UK_NATIONS, rt::k(K + 534).clone());
    rt::gset(n::G__WEEKS_AT_HOME, rt::k(K + 535).clone());
    rt::gset(n::G__BY_KIND, rt::k(K + 536).clone());
    rt::gset(n::G__MONTH_SEASON, rt::k(K + 537).clone());
    rt::gset(n::G__a_week_at_home, rt::def(&SIG__a_week_at_home, vec![], self::_a_week_at_home));
    rt::gset(n::G__A_TRIP_NAMED, rt::pattern(rt::k(K + 538), &V::Int(2))?);
    rt::gset(n::G__month_destination, rt::def(&SIG__month_destination, vec![], self::_month_destination));
    rt::gset(n::G__month_names, rt::def(&SIG__month_names, vec![], self::_month_names));
    rt::gset(n::G__A_MONTH_POINTED_AT, rt::k(K + 539).clone());
    rt::gset(n::G__A_MONTH_FAULT_ASK, rt::k(K + 540).clone());
    rt::gset(n::G__A_TIME_VERDICT_ASK, rt::k(K + 541).clone());
    rt::gset(n::G__A_VERDICT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 542))?], &[])?);
    rt::gset(n::G__MONTH_LOOKS_BACK, V::Int(4));
    rt::gset(n::G__A_MONTH_OF_A_TRIP, rt::pattern(rt::k(K + 543), &V::Int(2))?);
    rt::gset(n::G__the_month_named_in, rt::def(&SIG__the_month_named_in, vec![], self::_the_month_named_in));
    rt::gset(n::G__the_month_in_the_chat, rt::def(&SIG__the_month_in_the_chat, vec![], self::_the_month_in_the_chat));
    rt::gset(n::G__the_verdict_on, rt::def(&SIG__the_verdict_on, vec![], self::_the_verdict_on));
    rt::gset(n::G__a_month_verdict_pointed_at, rt::def(&SIG__a_month_verdict_pointed_at, vec![], self::_a_month_verdict_pointed_at));
    rt::gset(n::G__PLAN_TALK, rt::k(K + 544).clone());
    rt::gset(n::G__PLAN_SHAPE, rt::k(K + 545).clone());
    rt::gset(n::G__TRIP_LENGTH, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 546 /* \\b(?:three|3)\\s+weeks?\\b|\\b(?:20|21)\\s+days\\b */), &V::Int(0))?, rt::k(K + 247 /* three weeks */).clone(), V::Int(21)]), V::tuple(vec![rt::pattern(rt::k(K + 547), &V::Int(0))?, rt::k(K + 249 /* two weeks */).clone(), V::Int(14)]), V::tuple(vec![rt::pattern(rt::k(K + 548), &V::Int(0))?, rt::k(K + 253 /* a week */).clone(), V::Int(7)]), V::tuple(vec![rt::pattern(rt::k(K + 549 /* \\bweekend\\b|\\b(?:two|2|three|3)\\s+nights\\b */), &V::Int(0))?, rt::k(K + 251 /* a weekend */).clone(), V::Int(3)])]));
    rt::gset(n::G__TRIP_WORD, rt::pattern(rt::k(K + 550), &V::Int(2))?);
    rt::gset(n::G__DAYS_WORD, rt::k(K + 551).clone());
    rt::gset(n::G__trip_plan, rt::def(&SIG__trip_plan, vec![], self::_trip_plan));
    rt::gset(n::G_HOLIDAY_ASK, rt::k(K + 552).clone());
    rt::gset(n::G_HOLIDAY_SHAPE, rt::k(K + 553).clone());
    rt::gset(n::G_HOLIDAY_WANTS, rt::k(K + 554).clone());
    rt::gset(n::G_HOLIDAY_NOT, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_WHERE_TO_GO, "WHERE_TO_GO")?], &[])?)?, &V::tuple({ let mut l869: Vec<V> = Vec::new();
    for x870 in rt::iter(&rt::g_checked(n::G_COUNTRY_ALIASES, "COUNTRY_ALIASES")?)? {
    let v_word = x870;
    if !!rt::contains(rt::k(K + 555), &v_word)? { continue; }
    l869.push(v_word.clone());
    }
l869 }))?, &rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?)?, rt::k(K + 556))?, rt::k(K + 557))?, rt::k(K + 558))?);
    rt::gset(n::G_CHEAPER_TRIP, rt::k(K + 559).clone());
    rt::gset(n::G__TRIP_IN_LINE, rt::k(K + 560).clone());
    rt::gset(n::G__holiday_costs, rt::def(&SIG__holiday_costs, vec![], self::_holiday_costs));
    rt::gset(n::G__A_LENGTH_ONLY, rt::k(K + 561).clone());
    rt::gset(n::G__A_VAGUE_ASK, rt::k(K + 562).clone());
    rt::gset(n::G__A_PRICE, rt::k(K + 563).clone());
    rt::gset(n::G__a_shortlist_question, rt::def(&SIG__a_shortlist_question, vec![], self::_a_shortlist_question));
    rt::gset(n::G__where_no_place, rt::def(&SIG__where_no_place, vec![], self::_where_no_place));
    rt::gset(n::G__WANT_TRIP_SAID, rt::k(K + 564).clone());
    rt::gset(n::G__PLACE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 565))?], &[])?);
    rt::gset(n::G__NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 566))?], &[])?);
    rt::gset(n::G__PLACE_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 567))?], &[])?);
    rt::gset(n::G__SOMEONE_ELSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 568 /* her his their she he */))?], &[])?);
    rt::gset(n::G__SOMEONE_WANTS, rt::pattern(rt::k(K + 569), &V::Int(0))?);
    rt::gset(n::G__NOT_A_TRIP_EVENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 570))?], &[])?);
    rt::gset(n::G__NO_TRIP_WANTED, rt::pattern(rt::k(K + 571), &V::Int(0))?);
    rt::gset(n::G__TRIP_GO, rt::pattern(rt::k(K + 572), &V::Int(0))?);
    rt::gset(n::G__trip_place, rt::def(&SIG__trip_place, vec![], self::_trip_place));
    rt::gset(n::G__WANT_TRIP_SHAPE, rt::k(K + 573).clone());
    rt::gset(n::G__TRIP_SHAPE, rt::b(B::frozenset, &[rt::split(rt::k(K + 574))?], &[])?);
    rt::gset(n::G__TRIP_OTHER_ROW, rt::add(rt::k(K + 575), &rt::b(B::tuple, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[])?)?);
    rt::gset(n::G__STAG_DO, rt::k(K + 576).clone());
    rt::gset(n::G__A_REFUSAL, rt::pattern(rt::k(K + 577), &V::Int(2))?);
    rt::gset(n::G__a_trip_is_wanted, rt::def(&SIG__a_trip_is_wanted, vec![], self::_a_trip_is_wanted));
    rt::gset(n::G__want_a_trip, rt::def(&SIG__want_a_trip, vec![], self::_want_a_trip));
    rt::gset(n::G__WARM_WEEK, rt::k(K + 578).clone());
    rt::gset(n::G__FOOD_TO_CARRY, rt::k(K + 579).clone());
    rt::gset(n::G__not_a_food_to_carry, rt::def(&SIG__not_a_food_to_carry, vec![], self::_not_a_food_to_carry));
    rt::gset(n::G__warm_week_pack, rt::def(&SIG__warm_week_pack, vec![], self::_warm_week_pack));
    rt::gset(n::G__cold_drinks, rt::def(&SIG__cold_drinks, vec![], self::_cold_drinks));
    rt::gset(n::G__YES_THE_WINDOW, rt::k(K + 580 /*  is in the good window for  */).clone());
    rt::gset(n::G__NO_THE_WINDOW, rt::k(K + 581 /*  is not the best month for  */).clone());
    rt::gset(n::G__the_window_is_read, rt::def(&SIG__the_window_is_read, vec![], self::_the_window_is_read));
    rt::gset(n::G__the_same_verdict_was_given, rt::def(&SIG__the_same_verdict_was_given, vec![], self::_the_same_verdict_was_given));
    rt::gset(n::G__a_month_verdict_once, rt::def(&SIG__a_month_verdict_once, vec![], self::_a_month_verdict_once));
    rt::gset(n::G__the_month_of, rt::def(&SIG__the_month_of, vec![], self::_the_month_of));
    rt::gset(n::G__A_WAY_THERE, rt::pattern(rt::k(K + 582), &V::Int(0))?);
    rt::gset(n::G__AN_EATING, rt::pattern(rt::k(K + 583), &V::Int(0))?);
    rt::gset(n::G__VALUE_EATING, rt::pattern(rt::k(K + 584 /* \\b(?:good value|value for money|cheap eats|cheapest eats)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_way_there_needs_no_eating, rt::def(&SIG__a_way_there_needs_no_eating, vec![], self::_a_way_there_needs_no_eating));
    rt::gset(n::G__a_weight_is_the_kitchen, rt::def(&SIG__a_weight_is_the_kitchen, vec![], self::_a_weight_is_the_kitchen));
    rt::gset(n::G__A_PLANE, rt::pattern(rt::k(K + 585), &V::Int(0))?);
    rt::gset(n::G__A_WAY_ON_THE_GROUND, rt::pattern(rt::k(K + 586), &V::Int(0))?);
    rt::gset(n::G__a_comparison_needs_two_ways, rt::def(&SIG__a_comparison_needs_two_ways, vec![], self::_a_comparison_needs_two_ways));
    rt::gset(n::G__a_place_it_might_not_be_safe, rt::def(&SIG__a_place_it_might_not_be_safe, vec![], self::_a_place_it_might_not_be_safe));
    rt::gset(n::G__TRAINS_FOR, rt::pattern(rt::k(K + 587), &V::Int(0))?);
    rt::gset(n::G__A_TREATMENT_AT_HOME, rt::pattern(rt::k(K + 588), &V::Int(0))?);
    rt::gset(n::G__A_JOURNEY_SAID, rt::pattern(rt::k(K + 589), &V::Int(0))?);
    rt::gset(n::G__a_journey_not_a_treatment, rt::def(&SIG__a_journey_not_a_treatment, vec![], self::_a_journey_not_a_treatment));
    rt::gset(n::G__a_journey_not_training, rt::def(&SIG__a_journey_not_training, vec![], self::_a_journey_not_training));
    rt::gset(n::G__a_coach_is_a_journey, rt::def(&SIG__a_coach_is_a_journey, vec![], self::_a_coach_is_a_journey));
    rt::gset(n::G__the_journey_in_the_line, rt::def(&SIG__the_journey_in_the_line, vec![], self::_the_journey_in_the_line));
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G__TRAFFIC_SITUATIONS, rt::k(K + 590).clone());
    rt::gset(n::G__JAM_REPLY, rt::k(K + 591).clone());
    rt::gset(n::G__drive_in_traffic, rt::def(&SIG__drive_in_traffic, vec![], self::_drive_in_traffic));
    rt::gset(n::G_FOOD_IN, rt::k(K + 592).clone());
    rt::gset(n::G__FOOD_WORDS, rt::k(K + 593).clone());
    rt::gset(n::G__FOOD_SHAPE, rt::k(K + 594).clone());
    rt::gset(n::G__FOOD_NOT_A_TRIP, rt::k(K + 595).clone());
    rt::gset(n::G_FOOD_ADJECTIVES, rt::k(K + 596).clone());
    rt::gset(n::G__A_COUNTRY, rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_FOOD_IN, "FOOD_IN")?], &[])?, rt::k(K + 597))?, &rt::b(B::tuple, &[rt::g_checked(n::G_FOOD_ADJECTIVES, "FOOD_ADJECTIVES")?], &[])?)?);
    rt::gset(n::G__not_a_plate, rt::def(&SIG__not_a_plate, vec![], self::_not_a_plate));
    rt::gset(n::G__food_there, rt::def(&SIG__food_there, vec![], self::_food_there));
    rt::gset(n::G__ESSENTIALS_ASK, rt::k(K + 598).clone());
    rt::gset(n::G__trip_essentials, rt::def(&SIG__trip_essentials, vec![], self::_trip_essentials));
    rt::gset(n::G__A_WALK_IS_SAID, rt::pattern(rt::k(K + 599), &V::Int(2))?);
    rt::gset(n::G__not_the_flat_the_ground, rt::def(&SIG__not_the_flat_the_ground, vec![], self::_not_the_flat_the_ground));
    rt::gset(n::G__a_visit_to_a_home, rt::def(&SIG__a_visit_to_a_home, vec![], self::_a_visit_to_a_home));
    rt::gset(n::G__A_TIME_LEFT, rt::pattern(rt::k(K + 600), &V::Int(2))?);
    rt::gset(n::G__A_VALIDITY_WORD, rt::pattern(rt::k(K + 601), &V::Int(2))?);
    rt::gset(n::G__UNDER_SIX, rt::pattern(rt::k(K + 602), &V::Int(2))?);
    rt::gset(n::G__ABOUT_THE_PASSPORT, rt::pattern(rt::k(K + 603), &V::Int(2))?);
    rt::gset(n::G__ABOUT_THE_JOURNEY, rt::pattern(rt::k(K + 604), &V::Int(2))?);
    rt::gset(n::G__NEAR_ENOUGH, V::Int(6));
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 605).clone());
    rt::gset(n::G__the_time_left, rt::def(&SIG__the_time_left, vec![], self::_the_time_left));
    rt::gset(n::G__the_passport_verdict, rt::def(&SIG__the_passport_verdict, vec![], self::_the_passport_verdict));
    Ok(())
}

fn init_8() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i871: Vec<V> = Vec::new();
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 606 /* food-in-the-country */).clone(), V::tuple(vec![rt::g_checked(n::G__FOOD_WORDS, "_FOOD_WORDS")?, rt::add(&rt::g_checked(n::G__FOOD_SHAPE, "_FOOD_SHAPE")?, &rt::g_checked(n::G__A_COUNTRY, "_A_COUNTRY")?)?]), rt::g(n::G__food_there), rt::g_checked(n::G__FOOD_NOT_A_TRIP, "_FOOD_NOT_A_TRIP")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 607 /* where-in-month */).clone(), V::tuple(vec![self::_month_names(&[])?, rt::g_checked(n::G__MONTH_ASK, "_MONTH_ASK")?]), rt::g(n::G__a_month_verdict_once), rt::k(K + 608).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 609 /* month-verdict-followup */).clone(), V::tuple(vec![rt::g_checked(n::G__A_MONTH_POINTED_AT, "_A_MONTH_POINTED_AT")?, rt::g_checked(n::G__A_TIME_VERDICT_ASK, "_A_TIME_VERDICT_ASK")?]), rt::g(n::G__a_month_verdict_pointed_at), rt::k(K + 610).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 611 /* plan-a-trip */).clone(), V::tuple(vec![rt::g_checked(n::G__PLAN_TALK, "_PLAN_TALK")?, rt::g_checked(n::G__PLAN_SHAPE, "_PLAN_SHAPE")?]), rt::g(n::G__trip_plan), rt::k(K + 612).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 613 /* capital-city */).clone(), V::tuple(vec![rt::k(K + 614).clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CAPITALS, "CAPITALS")?], &[])?, rt::k(K + 615))?]), rt::g(n::G__capital), rt::k(K + 616).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 617 /* city-guide */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?, rt::k(K + 618).clone()]), rt::g(n::G__guide), rt::k(K + 619).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* city-cheap-eats */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CHEAP_EATS, "CHEAP_EATS")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?)?, rt::k(K + 621))?, rt::k(K + 622).clone()]), rt::g(n::G__cheap_eats), rt::k(K + 623).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_way_there_needs_no_eating), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* airport-parking */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 628 /* country-trip */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_WHERE_TO_GO, "WHERE_TO_GO")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_COUNTRY_ALIASES, "COUNTRY_ALIASES")?], &[])?)?, rt::g_checked(n::G_COUNTRY_TRIP_WORDS, "COUNTRY_TRIP_WORDS")?]), rt::g(n::G__country_trip), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?, &rt::g_checked(n::G_NOT_A_COUNTRY_TRIP, "NOT_A_COUNTRY_TRIP")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 629 /* country-where-to-go */).clone(), V::tuple(vec![rt::k(K + 630).clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_WHERE_TO_GO, "WHERE_TO_GO")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_COUNTRY_ALIASES, "COUNTRY_ALIASES")?], &[])?)?]), rt::g(n::G__where_to_go), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?, rt::k(K + 631))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 632 /* holiday-costs */).clone(), rt::k(K + 633).clone(), rt::g(n::G__holiday_costs), rt::k(K + 634).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_a_price_not_a_loan), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 635 /* where-no-place */).clone(), V::tuple(vec![rt::g_checked(n::G_HOLIDAY_ASK, "HOLIDAY_ASK")?, rt::g_checked(n::G_HOLIDAY_SHAPE, "HOLIDAY_SHAPE")?]), rt::g(n::G__where_no_place), rt::g_checked(n::G_HOLIDAY_NOT, "HOLIDAY_NOT")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_shortlist_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 636 /* want-a-trip */).clone(), V::tuple(vec![rt::g_checked(n::G__WANT_TRIP_SAID, "_WANT_TRIP_SAID")?, rt::g_checked(n::G__WANT_TRIP_SHAPE, "_WANT_TRIP_SHAPE")?]), rt::g(n::G__want_a_trip), rt::g_checked(n::G__TRIP_OTHER_ROW, "_TRIP_OTHER_ROW")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_trip_is_wanted), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* city-followup */).clone(), rt::k(K + 638).clone(), rt::g(n::G__guide_followup), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 639 /* city-next */).clone(), rt::k(K + 640).clone(), rt::g(n::G__guide_next), rt::k(K + 641).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 642 /* city-detail */).clone(), rt::k(K + 643).clone(), rt::g(n::G__guide_followup), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 644 /* city-best-time */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_BEST_TIME, "BEST_TIME")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_CITY_COUNTRY, "CITY_COUNTRY")?], &[])?)?, &rt::b(B::tuple, &[rt::g_checked(n::G_WHEN_TO_GO, "WHEN_TO_GO")?], &[])?)?, rt::k(K + 645).clone()]), rt::g(n::G__best_time), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 646 /* region-days */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_REGION_PLACES, "REGION_PLACES")?], &[])?, rt::g_checked(n::G__DAYS_ASK, "_DAYS_ASK")?]), rt::g(n::G__region_days), rt::k(K + 647).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 648 /* city-stay */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_CITY_DAYS, "CITY_DAYS")?], &[])?, rt::k(K + 649).clone()]), rt::g(n::G__stay_length), rt::k(K + 650).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_weight_is_the_kitchen), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 651 /* country-stay-length */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_WHERE_TO_GO, "WHERE_TO_GO")?], &[])?, rt::k(K + 652).clone()]), rt::g(n::G__country_stay_length), rt::k(K + 653).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_weight_is_the_kitchen), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 654 /* city-stay-followup */).clone(), rt::k(K + 655).clone(), rt::g(n::G__stay_there), rt::k(K + 656).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 657 /* airport-arrival */).clone(), rt::k(K + 658).clone(), rt::g(n::G__airport_early), rt::k(K + 659).clone(), V::Int(0), rt::k(K + 660).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 661 /* my-flight-time */).clone(), rt::k(K + 662).clone(), rt::g(n::G__my_flight_time), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 663 /* airport-to-city */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_AIRPORT_TRANSFER, "AIRPORT_TRANSFER")?], &[])?, rt::k(K + 664))?, rt::k(K + 665).clone()]), rt::g(n::G__airport), rt::k(K + 666).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 667 /* arriving-into-town */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G__ARRIVAL_KINDS, "_ARRIVAL_KINDS")?], &[])?, rt::k(K + 668))?, rt::b(B::tuple, &[rt::g_checked(n::G__ARRIVING_ASK, "_ARRIVING_ASK")?], &[])?]), rt::g(n::G__arriving), rt::k(K + 669).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 670 /* city-airport */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_AIRPORT_NAME, "AIRPORT_NAME")?], &[])?, rt::k(K + 671).clone()]), rt::g(n::G__city_airport), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 672 /* city-day-trip */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_DAY_TRIPS, "DAY_TRIPS")?], &[])?, rt::k(K + 673).clone()]), rt::g(n::G__day_trip), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 674 /* city-transit */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CITY_TRANSIT, "CITY_TRANSIT")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_TRANSIT_CARDS, "TRANSIT_CARDS")?], &[])?)?, &rt::g_checked(n::G_CARD_NAMES, "CARD_NAMES")?)?, rt::k(K + 675).clone()]), rt::g(n::G__transit), rt::k(K + 676).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 677 /* trip-budget */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_DAILY_BUDGET, "DAILY_BUDGET")?], &[])?, rt::k(K + 678).clone()]), rt::g(n::G__trip_budget), rt::k(K + 679).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 680 /* pack-cold-city */).clone(), rt::k(K + 681).clone(), rt::k(K + 63).clone(), rt::k(K + 682).clone(), V::Int(1), rt::k(K + 683).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 684 /* pack-city-break */).clone(), rt::k(K + 685).clone(), rt::g(n::G__city_pack), rt::k(K + 686).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 687 /* train-journey-packing */).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), rt::k(K + 690).clone(), V::Int(0), rt::k(K + 691).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_journey_in_the_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 692 /* city-weather */).clone(), rt::k(K + 693).clone(), rt::g(n::G__weather), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 694 /* jet-lag-east */).clone(), V::tuple(vec![rt::k(K + 695).clone(), rt::g_checked(n::G_JET_EAST_KEYS, "JET_EAST_KEYS")?]), rt::k(K + 696).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 697 /* jet-lag-west */).clone(), V::tuple(vec![rt::k(K + 695).clone(), rt::g_checked(n::G_JET_WEST_KEYS, "JET_WEST_KEYS")?]), rt::k(K + 698).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* jet-lag-baby */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 702 /* time-there */).clone(), V::tuple(vec![rt::k(K + 703).clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_TIME_ZONES, "TIME_ZONES")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_MULTI_ZONES, "MULTI_ZONES")?], &[])?)?]), rt::g(n::G__time_zone), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 704 /* time-here */).clone(), rt::k(K + 705).clone(), rt::g(n::G__the_clock_here), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 706 /* body-clock-travel */).clone(), rt::k(K + 707).clone(), rt::k(K + 708).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* jet-lag */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 712 /* eiffel-steps */).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* airport-security */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 719 /* flight-food */).clone(), V::tuple(vec![rt::k(K + 720).clone(), rt::g_checked(n::G_FLIGHT, "FLIGHT")?]), rt::g_checked(n::G_FLIGHT_FOOD, "FLIGHT_FOOD")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 721 /* flight-liquids */).clone(), V::tuple(vec![rt::k(K + 722).clone(), rt::g_checked(n::G_FLIGHT, "FLIGHT")?]), rt::g_checked(n::G_FLIGHT_LIQUIDS, "FLIGHT_LIQUIDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 723 /* flight-food-followup */).clone(), rt::k(K + 724).clone(), self::_flight_followup(&[rt::g_checked(n::G_FLIGHT_FOOD, "FLIGHT_FOOD")?])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(-2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 725 /* flight-liquids-followup */).clone(), rt::k(K + 726).clone(), self::_flight_followup(&[rt::g_checked(n::G_FLIGHT_LIQUIDS, "FLIGHT_LIQUIDS")?])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(-2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 727 /* flight-nervous */).clone(), rt::k(K + 728).clone(), rt::k(K + 729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 730 /* plane-recline */).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 733 /* flight-extras */).clone(), rt::k(K + 734).clone(), rt::g(n::G__flight_extras), rt::k(K + 735).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 736 /* long-flight */).clone(), rt::k(K + 737).clone(), rt::k(K + 738).clone(), rt::k(K + 739).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 740 /* flight-tips */).clone(), rt::k(K + 741).clone(), rt::k(K + 742).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 743 /* cheap-trains */).clone(), rt::k(K + 744).clone(), rt::g(n::G__cheap_trains), rt::k(K + 745).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 746 /* passport-lost */).clone(), rt::k(K + 747).clone(), rt::g(n::G__passport_lost), rt::k(K + 748).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 749 /* passport-left-behind */).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 752 /* passport-valid */).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 756 /* yesno */).clone(), rt::g(n::G__the_passport_verdict)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* passport-safe */).clone(), rt::k(K + 758).clone(), rt::k(K + 759).clone(), rt::k(K + 760).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 761 /* suitcase-protect */).clone(), rt::k(K + 762).clone(), rt::g(n::G__suitcase_protect), rt::k(K + 763).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 764 /* packing-a-car-journey */).clone(), rt::k(K + 765).clone(), rt::k(K + 766).clone(), rt::k(K + 767).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 768 /* packing-a-flight */).clone(), rt::k(K + 769).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 772 /* packing-weekend */).clone(), V::tuple(vec![rt::k(K + 773).clone(), rt::add(rt::k(K + 774), &rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?)?]), rt::k(K + 775).clone(), rt::k(K + 776).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* packing-week */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* keep-drinks-cold */).clone(), rt::k(K + 782).clone(), rt::g(n::G__cold_drinks), rt::k(K + 783).clone(), V::Int(3), rt::k(K + 784).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 785 /* camping-kit */).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_food_to_carry), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 789 /* camping-with-kids */).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), V::Int(2), rt::k(K + 793).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 794 /* camping-with-children */).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), V::Int(2), rt::k(K + 798).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 799 /* festival-kit */).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 803 /* car-journey-kids */).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), rt::k(K + 806).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 807 /* car-sick */).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 810 /* where-to-stay-there */).clone(), rt::k(K + 811).clone(), rt::g(n::G__where_to_stay), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 812 /* where-to-stay */).clone(), V::tuple(vec![rt::g_checked(n::G_WHERE_TO_STAY, "WHERE_TO_STAY")?, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CITY_AREA, "CITY_AREA")?], &[])?, rt::k(K + 813))?]), rt::g(n::G__where_to_stay), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 814 /* where-to-stay-anywhere */).clone(), V::tuple(vec![rt::g_checked(n::G_WHERE_TO_STAY, "WHERE_TO_STAY")?, rt::k(K + 815).clone()]), rt::g(n::G__a_town_stay), rt::k(K + 816).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_town_stay_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 817 /* a-night-near-the-airport */).clone(), rt::k(K + 818).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_night_near_the_airport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 821 /* trip-essentials */).clone(), V::tuple(vec![rt::g_checked(n::G__ESSENTIALS_ASK, "_ESSENTIALS_ASK")?, rt::k(K + 822).clone()]), rt::g(n::G__trip_essentials), rt::k(K + 823).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 824 /* plug-country */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_PLUG_TYPES, "PLUG_TYPES")?], &[])?, rt::k(K + 825).clone()]), rt::g(n::G__adapter), rt::k(K + 826).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* travel-adapter */).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 830 /* travel-insurance */).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 834 /* japan-rail-pass */).clone(), rt::k(K + 835).clone(), rt::k(K + 836).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 837 /* japan-blossom */).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), rt::k(K + 840).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 841 /* edinburgh-winter */).clone(), rt::k(K + 842).clone(), rt::k(K + 843).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 844 /* pack-it-tight */).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), V::Int(1), rt::k(K + 848).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 849 /* packing-light */).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* rail-ticket-help */).clone(), rt::k(K + 853).clone(), rt::g(n::G__a_ticket_already_bought), rt::k(K + 854).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 855 /* book-a-journey */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_JOURNEY_MODES, "JOURNEY_MODES")?, rt::k(K + 856))?, rt::k(K + 857).clone()]), rt::g(n::G__book_a_journey), rt::k(K + 858).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 859 /* book-a-flight */).clone(), rt::k(K + 860).clone(), rt::k(K + 861).clone(), rt::k(K + 862).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_booking_is_behind_them), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 863 /* cheap-flights */).clone(), rt::k(K + 864).clone(), rt::k(K + 865).clone(), rt::k(K + 866).clone(), V::Int(0), rt::k(K + 867).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 868 /* longest-river */).clone(), rt::k(K + 869).clone(), crate::knowledge::geography::region_extreme(&[rt::k(K + 870 /* river */).clone(), rt::k(K + 871).clone()])?, rt::k(K + 872).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 873 /* biggest-country */).clone(), rt::k(K + 874).clone(), crate::knowledge::geography::country_extreme(&[rt::k(K + 875 /* area */).clone(), rt::k(K + 876).clone()])?, rt::k(K + 877).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 878 /* altitude-sickness */).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 881 /* driving-abroad */).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 884 /* driving-in-traffic */).clone(), rt::k(K + 885).clone(), rt::g(n::G__drive_in_traffic), rt::k(K + 886).clone(), V::Int(0), rt::k(K + 887).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 888 /* fly-with-medicine */).clone(), rt::k(K + 889).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 892 /* pack-hand-luggage */).clone(), rt::k(K + 893).clone(), rt::k(K + 894).clone(), rt::k(K + 895).clone(), V::Int(0), rt::k(K + 896).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 897 /* pack-cool-country */).clone(), rt::k(K + 898).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 901 /* pack-warm-week */).clone(), rt::k(K + 902).clone(), rt::g(n::G__warm_week_pack), rt::k(K + 903).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_food_to_carry), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 904 /* london-airport */).clone(), rt::k(K + 905).clone(), rt::g(n::G__london_airport), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 906 /* london-car-or-train */).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 910 /* tipping-abroad */).clone(), rt::k(K + 911).clone(), rt::g(n::G__tipping), rt::k(K + 912).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 913 /* money-abroad */).clone(), rt::k(K + 914).clone(), rt::g(n::G__money_abroad), rt::k(K + 915).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 916 /* send-money-abroad */).clone(), rt::k(K + 917).clone(), rt::k(K + 918).clone(), rt::k(K + 919).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 920 /* taxi-abroad */).clone(), rt::k(K + 921).clone(), rt::g(n::G__taxi_abroad), rt::k(K + 922).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 923 /* visa-check */).clone(), rt::k(K + 924).clone(), rt::k(K + 925).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 926 /* baby-on-plane */).clone(), rt::k(K + 927).clone(), rt::k(K + 928).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 929 /* delay-repay */).clone(), rt::k(K + 930).clone(), rt::k(K + 931).clone(), rt::k(K + 932).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 933 /* flight-delay-claim */).clone(), rt::k(K + 934).clone(), rt::k(K + 935).clone(), rt::k(K + 936).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 937 /* denied-boarding */).clone(), rt::k(K + 938).clone(), rt::k(K + 939).clone(), rt::k(K + 940).clone(), V::Int(0), rt::k(K + 941).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 942 /* hotel-refund */).clone(), rt::k(K + 943).clone(), rt::k(K + 944).clone(), rt::k(K + 945).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 946 /* train-refund */).clone(), rt::k(K + 947).clone(), rt::k(K + 948).clone(), rt::k(K + 949).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 950 /* event-ticket-refund */).clone(), rt::k(K + 951).clone(), rt::k(K + 952).clone(), rt::k(K + 953).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 954 /* ticket-refund-general */).clone(), rt::k(K + 955).clone(), rt::k(K + 956).clone(), rt::k(K + 957).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* resell-ticket */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* flight-cancelled-refund */).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 966 /* flight-change */).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* missed-flight */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* flight-not-taken */).clone(), rt::k(K + 975).clone(), rt::k(K + 976).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 977 /* missed-connection */).clone(), rt::k(K + 978).clone(), rt::k(K + 979).clone(), rt::k(K + 980).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 981 /* plane-seat */).clone(), rt::k(K + 982).clone(), rt::k(K + 983).clone(), rt::k(K + 984).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 985 /* sleep-on-a-plane */).clone(), rt::k(K + 986).clone(), rt::k(K + 987).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* business-class */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 992 /* travel-advice-abroad */).clone(), V::tuple(vec![rt::k(K + 993).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_WATER, "WATER")?], &[])?], &[])?]), rt::g(n::G__travel_advice), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 994 /* vape-on-a-plane */).clone(), rt::k(K + 995).clone(), rt::k(K + 996).clone(), rt::k(K + 997).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* duty-free */).clone(), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::k(K + 1000).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_visit_to_a_home(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1001 /* weekend-away */).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), rt::k(K + 1004).clone(), V::Int(0), rt::k(K + 1005).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1006 /* cheap-accommodation */).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), rt::k(K + 1009).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1010 /* hotel-booking-when */).clone(), rt::k(K + 1011).clone(), rt::k(K + 1012).clone(), rt::k(K + 1013).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1014 /* tap-water-abroad */).clone(), rt::k(K + 1015).clone(), rt::g(n::G__tap_water), rt::k(K + 1016).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1017 /* baggage-allowance */).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), rt::k(K + 1020).clone(), V::Int(0), rt::k(K + 1021).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1022 /* cabin-bag-rules */).clone(), rt::k(K + 1023).clone(), rt::g(n::G__cabin_rules), rt::k(K + 1024).clone(), V::Int(2), rt::k(K + 1025).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__cabin_guard), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1026 /* flight-bag-fee */).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1030 /* car-hire */).clone(), rt::k(K + 1031).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1034 /* an-easy-walk */).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone(), V::Int(2), rt::k(K + 1038).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_flat_the_ground), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1039 /* hike-day */).clone(), rt::k(K + 1040).clone(), rt::g(n::G__hike_day), rt::k(K + 1041).clone(), V::Int(1), rt::k(K + 1042).clone(), rt::k(K + 1043).clone(), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1044 /* ill-on-a-plane */).clone(), rt::k(K + 1045).clone(), rt::k(K + 1046).clone(), rt::k(K + 1047).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* lost-luggage */).clone(), rt::k(K + 1049).clone(), rt::k(K + 1050).clone(), rt::k(K + 1051).clone(), V::Int(0), rt::k(K + 1052).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1053 /* travel-sickness */).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1057 /* coach-travel */).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), rt::k(K + 1060).clone(), V::Int(0), rt::k(K + 1061).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1062 /* stay-well-abroad */).clone(), rt::k(K + 1063).clone(), rt::k(K + 1064).clone(), rt::k(K + 1065).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1066 /* departure-check-in */).clone(), rt::k(K + 1067).clone(), rt::k(K + 1068).clone(), rt::k(K + 1069).clone(), V::Int(0), rt::k(K + 1070).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1071 /* flight-check-in */).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), V::Int(0), rt::k(K + 1075).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1076 /* stopover-jet-lag */).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1080 /* layover-meaning */).clone(), rt::k(K + 1081).clone(), rt::k(K + 1082).clone(), rt::k(K + 1083).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1084 /* flexible-ticket */).clone(), rt::k(K + 1085).clone(), rt::k(K + 1086).clone(), rt::k(K + 1087).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1088 /* visa-timing */).clone(), rt::k(K + 1089).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1092 /* package-or-diy */).clone(), rt::k(K + 1093).clone(), rt::k(K + 1094).clone(), rt::k(K + 1095).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_trip_to_arrange), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1096 /* pram-on-a-plane */).clone(), rt::k(K + 1097).clone(), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1100 /* pushchair-on-the-bus */).clone(), rt::k(K + 1101).clone(), rt::k(K + 1102).clone(), rt::k(K + 1103).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1104 /* travel-with-a-baby */).clone(), rt::k(K + 1105).clone(), rt::k(K + 1106).clone(), rt::k(K + 1107).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1108 /* family-trip */).clone(), rt::k(K + 1109).clone(), rt::k(K + 1110).clone(), rt::k(K + 1111).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_journey_not_a_treatment), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1112 /* pet-travel */).clone(), rt::k(K + 1113).clone(), rt::k(K + 1114).clone(), rt::k(K + 1115).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1116 /* intercity-cheapest */).clone(), rt::k(K + 1117).clone(), rt::k(K + 1118).clone(), rt::k(K + 1119).clone(), V::Int(1), rt::k(K + 1120).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_comparison_needs_two_ways), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1121 /* route-between */).clone(), V::tuple(vec![rt::k(K + 1122).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t872 = rt::Set::default();
    for x873 in rt::iter(&rt::g_checked(n::G_ROUTE_BETWEEN, "ROUTE_BETWEEN")?)? {
    let v_pair = x873;
    for x874 in rt::iter(&v_pair)? {
    let v_name = x874;
    let y872 = v_name.clone();
    rt::set_put(&mut t872, y872)?;
    }
    }
t872 })], &[])?], &[])?]), rt::g(n::G__route_between), rt::k(K + 1123).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1124 /* get-to-place */).clone(), V::tuple(vec![rt::k(K + 1125).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_GET_TO, "GET_TO")?], &[])?], &[])?]), rt::g(n::G__get_to), rt::k(K + 1126).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1127 /* site-worth-visiting */).clone(), V::tuple(vec![rt::g_checked(n::G_SITE_WORDS, "SITE_WORDS")?, rt::k(K + 1128).clone()]), rt::g(n::G__site_note), rt::add(&rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?], &[])?, rt::k(K + 1129))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1130 /* city-safe-in-the-day */).clone(), V::tuple(vec![rt::k(K + 1131).clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?, rt::k(K + 1132))?]), rt::g(n::G__a_place_it_might_not_be_safe), rt::k(K + 1133).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1134 /* day-trip-place */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_DAY_TRIP_PLACES, "DAY_TRIP_PLACES")?], &[])?], &[])?, rt::k(K + 1135).clone()]), rt::g(n::G__day_trip_place), rt::add(&rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?], &[])?, rt::k(K + 1136))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* day-trip-way */).clone(), rt::k(K + 1138).clone(), rt::g(n::G__day_trip_place), rt::add(&rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_CITIES, "CITIES")?], &[])?], &[])?, rt::k(K + 1139))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1140 /* city-night-safety */).clone(), rt::k(K + 1141).clone(), rt::k(K + 1142).clone(), rt::k(K + 1143).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1144 /* child-bus-travel */).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), rt::k(K + 1147).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i871.push(crate::knowledge::lookup::entry(&[rt::k(K + 1148 /* travel-cheaply */).clone(), rt::k(K + 1149).clone(), rt::k(K + 1150).clone(), rt::k(K + 1151).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i871 }));
    Ok(())
}

fn init_9() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1152 /* pick-a-hotel */).clone(), rt::k(K + 1153).clone(), rt::k(K + 1154).clone(), rt::k(K + 1155).clone(), V::Int(0), rt::k(K + 1156).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__read_timetable, rt::def(&SIG__read_timetable, vec![], self::_read_timetable));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1157 /* read-a-timetable */).clone(), rt::k(K + 1158).clone(), rt::g(n::G__read_timetable), rt::k(K + 1159).clone(), V::Int(1), rt::k(K + 1160).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1161 /* left-luggage */).clone(), rt::k(K + 1162).clone(), rt::k(K + 1163).clone(), rt::k(K + 1164).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1165 /* cabin-bag */).clone(), rt::k(K + 1166).clone(), rt::k(K + 1167).clone(), rt::k(K + 1168).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1169 /* extra-bag-cost */).clone(), rt::k(K + 1170).clone(), rt::k(K + 1171).clone(), rt::k(K + 1172).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1173 /* pickpockets-abroad */).clone(), rt::k(K + 1174).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1177 /* away-with-someone-who-cannot-walk-far */).clone(), rt::k(K + 1178).clone(), rt::k(K + 1179).clone(), rt::k(K + 1180).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_FAMILY_VERDICT, rt::k(K + 1181).clone());
    rt::gset(n::G_FAMILY_ASK, rt::k(K + 1182).clone());
    rt::gset(n::G__GUIDE_ASK, rt::pattern(rt::k(K + 1183), &V::Int(2))?);
    rt::gset(n::G__a_verdict_not_a_guide, rt::def(&SIG__a_verdict_not_a_guide, vec![], self::_a_verdict_not_a_guide));
    rt::gset(n::G__the_family_verdict, rt::def(&SIG__the_family_verdict, vec![], self::_the_family_verdict));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1184 /* a-city-good-for-families */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_FAMILY_VERDICT, "FAMILY_VERDICT")?], &[])?, rt::g_checked(n::G_FAMILY_ASK, "FAMILY_ASK")?]), rt::g(n::G__the_family_verdict), rt::k(K + 1185).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_verdict_not_a_guide), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1186 /* is-it-good-for-families */).clone(), V::tuple(vec![rt::k(K + 1187).clone(), rt::g_checked(n::G_FAMILY_ASK, "FAMILY_ASK")?]), rt::g(n::G__the_family_verdict), rt::k(K + 1188).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_verdict_not_a_guide), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1189 /* hotel-overbooked-steps */).clone(), rt::k(K + 1190).clone(), rt::k(K + 1191).clone(), rt::k(K + 1192).clone(), V::Int(2), rt::k(K + 1193).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__comes_across_a_border, rt::def(&SIG__comes_across_a_border, vec![], self::_comes_across_a_border));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1194 /* customs-food */).clone(), rt::k(K + 1195).clone(), rt::k(K + 1196).clone(), rt::k(K + 1197).clone(), V::Int(3), rt::k(K + 1198).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__comes_across_a_border), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1199 /* food-into-the-eu */).clone(), rt::k(K + 1200).clone(), rt::k(K + 1201).clone(), rt::k(K + 1202).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__EARLY_FLIGHT, rt::k(K + 1203).clone());
    rt::gset(n::G__TO_THE_AIRPORT, rt::k(K + 1204).clone());
    rt::gset(n::G__to_the_airport, rt::def(&SIG__to_the_airport, vec![], self::_to_the_airport));
    Ok(())
}

fn init_10() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1205 /* to-the-airport */).clone(), rt::k(K + 1206).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_to_the_airport(&[v_understood.clone()])?)
}) }, rt::k(K + 1207).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1208 /* sleep-at-the-airport */).clone(), rt::k(K + 1209).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(rt::g(n::G__AIRPORT_SLEEP_REPLY))
}) }, rt::k(K + 1210).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_11() -> R<()> {
    rt::gset(n::G__PLACE, rt::k(K + 1211).clone());
    Ok(())
}

fn init_12() -> R<()> {
    rt::gset(n::G__FAR_ASKED, rt::k(K + 1212).clone());
    rt::gset(n::G__ROAD_SPEED, rt::k(K + 1213).clone());
    let p875_0 = V::Float(1.25);
    let p875_1 = V::Int(15);
    rt::gset(n::G__ROAD_FACTOR, p875_0);
    rt::gset(n::G__ROAD_ALLOWANCE, p875_1);
    rt::gset(n::G__NETWORK_NAME, rt::k(K + 1214).clone());
    rt::gset(n::G__NETWORK_FIX, rt::k(K + 1215).clone());
    rt::gset(n::G__network, rt::def(&SIG__network, vec![], self::_network));
    rt::gset(n::G__places_named, rt::def(&SIG__places_named, vec![], self::_places_named));
    rt::gset(n::G__km, rt::def(&SIG__km, vec![], self::_km));
    rt::gset(n::G__nearest_five, rt::def(&SIG__nearest_five, vec![], self::_nearest_five));
    rt::gset(n::G__miles, rt::def(&SIG__miles, vec![], self::_miles));
    rt::gset(n::G__drive_time, rt::def(&SIG__drive_time, vec![], self::_drive_time));
    rt::gset(n::G__duration, rt::def(&SIG__duration, vec![], self::_duration));
    rt::gset(n::G__distance_between, rt::def(&SIG__distance_between, vec![], self::_distance_between));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1216 /* far-between-places */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__FAR_ASKED, "_FAR_ASKED")?, rt::k(K + 1217))?, rt::add(&rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G__PLACE, "_PLACE")?], &[])?], &[])?, rt::k(K + 1218))?]), rt::g(n::G__distance_between), rt::k(K + 1219).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1220 /* using-an-adaptor */).clone(), rt::k(K + 1221).clone(), rt::k(K + 1222).clone(), rt::k(K + 1223).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    init_12()?;
    Ok(())
}
